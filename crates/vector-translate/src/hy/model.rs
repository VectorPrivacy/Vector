//! Hunyuan-dense on ggml: RMSNorm blocks with grouped-query attention (NeoX RoPE, then a
//! per-head RMSNorm on Q and K), SwiGLU feed-forward, and the embedding tied as the output.

use std::ffi::{CStr, CString, c_void};
use std::hash::{Hash as _, Hasher as _};
use std::path::Path;
use std::ptr::{null, null_mut};
use std::sync::Arc;

use vector_ai::gguf::Gguf;
use vector_ai::q4;
use whisper_rs_sys as g;

use super::bpe::{Bpe, Pre};
use super::ops::{Graph, Weight};
use super::{memory, tiles};

/// Models alive now: ggml's Metal teardown at exit aborts while any of their buffers live.
static LIVE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

pub fn live() -> usize {
    LIVE.load(std::sync::atomic::Ordering::Acquire)
}

type ExtraBufts = unsafe extern "C" fn(g::ggml_backend_dev_t) -> *mut g::ggml_backend_buffer_type_t;

const ROPE_NEOX: i32 = 2;
const F16_NEG_INF: u16 = 0xFC00;
/// Tokens of context the cache holds: a long message and its translation.
pub const N_CTX: usize = 2048;

#[derive(Clone, Copy, Debug)]
pub struct HParams {
    pub n_embd: i64,
    pub n_layer: usize,
    pub n_head: i64,
    pub n_head_kv: i64,
    pub head_dim: i64,
    pub n_vocab: i64,
    pub eps: f32,
    pub rope_base: f32,
    pub n_ctx_train: i32,
}

struct Layer {
    attn_norm: *mut g::ggml_tensor,
    wq: Weight,
    wk: Weight,
    wv: Weight,
    wo: Weight,
    q_norm: *mut g::ggml_tensor,
    k_norm: *mut g::ggml_tensor,
    ffn_norm: *mut g::ggml_tensor,
    gate: Weight,
    up: Weight,
    down: Weight,
}

/// One sequence's attention cache: K and V per layer, and the tokens they hold.
struct Cache {
    layers: Vec<(*mut g::ggml_tensor, *mut g::ggml_tensor)>,
    len: usize,
    held: Vec<u32>,
}

/// What the cache holds after an instruction, which is the same for every message in its
/// direction. Kept when the model is unloaded, as it is small and slow to work out again.
struct Prefix {
    model: u64,
    tokens: Vec<u32>,
    /// Each layer's K then V.
    kv: Vec<u8>,
}

/// The latest used last. About 1.5 MB each for the 1.8B.
static PREFIXES: std::sync::Mutex<Vec<Prefix>> = std::sync::Mutex::new(Vec::new());
const PREFIXES_KEPT: usize = 8;

fn prefixes() -> std::sync::MutexGuard<'static, Vec<Prefix>> {
    PREFIXES.lock().unwrap_or_else(|e| e.into_inner())
}

/// The context of each sequence decoded beside the first; a longer prompt waits for that one.
pub const BATCH_CTX: usize = 512;

/// Where the model runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Device {
    Cpu { threads: usize },
    Gpu,
}

pub struct Model {
    pub hp: HParams,
    pub bpe: Bpe,
    pub bos: u32,
    pub eos: u32,
    pub special_from: u32,
    /// Opens the user's turn, after `bos`, in models that mark it.
    user: Option<u32>,
    assistant: u32,
    backend: g::ggml_backend_t,
    pool: *mut g::ggml_threadpool,
    galloc: g::ggml_gallocr_t,
    ctxs: Vec<*mut g::ggml_context>,
    bufs: Vec<g::ggml_backend_buffer_t>,
    tok_embd: Weight,
    out_norm: *mut g::ggml_tensor,
    layers: Vec<Layer>,
    /// The tokens whose keys and values the cache holds, in order.
    /// The first is the whole context; [`Model::widen`] adds shorter ones for batches.
    caches: Vec<Cache>,
    pub device: Device,
    pub weight_bytes: usize,
    /// The weights it reads in place from the file rather than a copy.
    pub mapped: bool,
    /// Which weights these are, for what outlives the model.
    id: u64,
    /// Kept while `bufs` point into it; dropped after them.
    _map: Option<Arc<memmap2::Mmap>>,
    /// ggml's own layouts, where tensors read them from the file beside the model.
    _packed: Option<memmap2::Mmap>,
}

/// What a load has allocated so far, freed if it fails partway: a GPU out of memory must
/// get back what it did give.
struct Loading {
    backend: g::ggml_backend_t,
    pool: *mut g::ggml_threadpool,
    bufs: Vec<g::ggml_backend_buffer_t>,
    ctxs: Vec<*mut g::ggml_context>,
}

impl Drop for Loading {
    fn drop(&mut self) {
        // SAFETY: each handle was allocated by this load and nothing else holds it.
        unsafe { release(self.backend, self.pool, &self.bufs, &self.ctxs) }
    }
}

unsafe fn release(backend: g::ggml_backend_t, pool: *mut g::ggml_threadpool, bufs: &[g::ggml_backend_buffer_t], ctxs: &[*mut g::ggml_context]) {
    unsafe {
        for &b in bufs {
            g::ggml_backend_buffer_free(b);
        }
        for &c in ctxs {
            g::ggml_free(c);
        }
        g::ggml_backend_free(backend);
        if !pool.is_null() {
            g::ggml_threadpool_free(pool);
        }
    }
}

// The ggml handles are owned by this value and used from one thread at a time.
unsafe impl Send for Model {}

fn cs(s: &str) -> CString {
    CString::new(s).unwrap()
}

/// A context holding the shape of every tensor in `gg`, in file order. ggml aborts on a shape
/// it can't hold, so each is checked first.
fn tensor_headers(gg: &Gguf) -> Result<*mut g::ggml_context, String> {
    let room = gg.tensors.len() + 8;
    // SAFETY: a context sized for the tensors, which only ever get a shape and a name.
    unsafe {
        let ctx = g::ggml_init(g::ggml_init_params { mem_size: g::ggml_tensor_overhead() * room, mem_buffer: null_mut(), no_alloc: true });
        for t in &gg.tensors {
            let known = i64::from(t.kind) < i64::from(g::ggml_type_GGML_TYPE_COUNT);
            let kind = t.kind as g::ggml_type;
            // Numbers ggml has retired report no size.
            let block = if known { g::ggml_blck_size(kind) } else { 0 };
            let name = CString::new(t.name);
            match name {
                Ok(name) if block > 0 && g::ggml_type_size(kind) > 0 && t.dims[0] % block as u64 == 0 && t.dims.iter().all(|&d| d > 0) => {
                    let ne = t.dims.map(|d| d as i64);
                    let tensor = g::ggml_new_tensor(ctx, kind, t.n_dims as i32, ne.as_ptr());
                    g::ggml_set_name(tensor, name.as_ptr());
                }
                _ => {
                    g::ggml_free(ctx);
                    return Err("unsupported tensor in the model file".into());
                }
            }
        }
        Ok(ctx)
    }
}

impl Model {
    pub fn load(path: &Path, device: Device) -> Result<Model, String> {
        Model::load_keeping(path, device, true)
    }

    /// [`Model::load`]; `keep` lets the weights be kept on disk as `device` reads them.
    pub fn load_keeping(path: &Path, device: Device, keep: bool) -> Result<Model, String> {
        let asked = device;
        let device = if device == Device::Gpu && gpu().is_none() { Device::Cpu { threads: super::cpu_threads(false) } } else { device };
        // A graphics card away for now finds the file as it reads it when it is back.
        let keep = keep && device == asked;
        let order = if device == Device::Gpu { None } else { tiles::own() };
        if matches!(device, Device::Cpu { .. }) && !memory::holds(path) {
            return Err("short of memory".into());
        }
        let map = Arc::new(tiles::open(path, order, keep)?);
        let (gg, _) = tiles::read(&map)?;
        let meta_ctx = tensor_headers(&gg)?;
        // Counted from before the first GPU allocation, so a quit waits on a load under way.
        LIVE.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
        // SAFETY: `meta_ctx` lists `gg`'s tensors and outlives the call.
        let r = unsafe { Self::from_gguf(&gg, meta_ctx, &map, order, device, path, keep) };
        if r.is_err() {
            LIVE.fetch_sub(1, std::sync::atomic::Ordering::AcqRel);
        }
        unsafe { g::ggml_free(meta_ctx) };
        let mut model = r?;
        drop(gg);
        model._map = model.mapped.then_some(map);
        let mut id = std::hash::DefaultHasher::new();
        (path, std::fs::metadata(path).and_then(|m| m.modified()).ok()).hash(&mut id);
        model.id = id.finish();
        Ok(model)
    }

    unsafe fn from_gguf(gg: &Gguf, meta: *mut g::ggml_context, map: &Arc<memmap2::Mmap>, order: Option<q4::Order>, device: Device, path: &Path, keep: bool) -> Result<Model, String> {
        unsafe {
            let u32k = |k: &str| gg.u32(k).ok_or_else(|| format!("missing {k}"));
            let f32k = |k: &str| gg.f32(k).ok_or_else(|| format!("missing {k}"));
            if gg.str("general.architecture") != Some(b"hunyuan-dense") {
                return Err("not a Hunyuan dense model".into());
            }
            let a = "hunyuan-dense";
            let n_embd = u32k(&format!("{a}.embedding_length"))? as i64;
            let n_head = u32k(&format!("{a}.attention.head_count"))? as i64;
            let (Some(tokens), Some(merges)) = (gg.strings("tokenizer.ggml.tokens"), gg.strings("tokenizer.ggml.merges")) else {
                return Err("no tokenizer".into());
            };
            let tokens: Vec<Box<str>> = tokens.into_iter().map(|t| String::from_utf8_lossy(t).into()).collect();
            let merges: Vec<String> = merges.into_iter().map(|m| String::from_utf8_lossy(m).into_owned()).collect();
            let hp = HParams {
                n_embd,
                n_layer: u32k(&format!("{a}.block_count"))? as usize,
                n_head,
                n_head_kv: u32k(&format!("{a}.attention.head_count_kv"))? as i64,
                head_dim: u32k(&format!("{a}.attention.key_length")).map(|v| v as i64).unwrap_or(n_embd / n_head),
                n_vocab: tokens.len() as i64,
                eps: f32k(&format!("{a}.attention.layer_norm_rms_epsilon"))?,
                rope_base: f32k(&format!("{a}.rope.freq_base"))?,
                n_ctx_train: u32k(&format!("{a}.context_length"))? as i32,
            };
            let special = |name: &str| tokens.iter().position(|t| &**t == name).map(|i| i as u32);
            let bos = u32k("tokenizer.ggml.bos_token_id")?;
            let eos = u32k("tokenizer.ggml.eos_token_id")?;
            // The 7B has no user token: its turn is <|startoftext|> text <|extra_0|>.
            let user = special("<｜hy_User｜>");
            let assistant = special("<｜hy_Assistant｜>").or_else(|| special("<|extra_0|>")).ok_or("no assistant token")?;
            // Some 7B conversions name an ordinary token as its end; the turn's real end has a name.
            let eos = if user.is_none() { special("<|eos|>").unwrap_or(eos) } else { eos };
            let special_from = bos.min(user.unwrap_or(bos)).min(assistant).min(eos);
            let pre = gg.str("tokenizer.ggml.pre").and_then(|p| std::str::from_utf8(p).ok()).and_then(Pre::named);
            let pre = pre.ok_or("unknown pre-tokenizer")?;
            // The vocabulary's tables are built beside the weights being packed.
            let bpe = std::thread::spawn(move || Bpe::new(tokens, &merges.iter().map(String::as_str).collect::<Vec<_>>(), pre));

            quiet_logs();
            let mut device = device;
            let mut backend = null_mut();
            if device == Device::Gpu {
                if let Some((d, _, _)) = gpu() {
                    backend = g::ggml_backend_dev_init(d, null());
                }
                if backend.is_null() {
                    device = Device::Cpu { threads: super::cpu_threads(false) };
                }
            }
            if backend.is_null() {
                backend = g::ggml_backend_cpu_init();
            }
            if backend.is_null() {
                return Err("no compute device".into());
            }
            let mut held = Loading { backend, pool: null_mut(), bufs: Vec::new(), ctxs: Vec::new() };
            let mut pool = null_mut();
            if let Device::Cpu { threads } = device {
                let n = threads.max(1) as i32;
                g::ggml_backend_cpu_set_n_threads(backend, n);
                // No spinning between ops. Normal priority: macOS keeps low-priority threads on
                // the efficiency cores, 11-300x slower; the thread count leaves cores for the UI.
                let mut p = g::ggml_threadpool_params_default(n);
                p.prio = g::ggml_sched_priority_GGML_SCHED_PRIO_NORMAL;
                p.poll = 0;
                pool = g::ggml_threadpool_new(&mut p);
                if !pool.is_null() {
                    g::ggml_backend_cpu_set_threadpool(backend, pool);
                }
                held.pool = pool;
            }
            let dev = g::ggml_backend_get_device(backend);
            let plain = g::ggml_backend_get_default_buffer_type(backend);
            let extra: Vec<g::ggml_backend_buffer_type_t> = if matches!(device, Device::Cpu { .. }) {
                let reg = g::ggml_backend_dev_backend_reg(dev);
                let f = g::ggml_backend_reg_get_proc_address(reg, cs("ggml_backend_dev_get_extra_bufts").as_ptr());
                if f.is_null() {
                    vec![]
                } else {
                    let f: ExtraBufts = std::mem::transmute(f);
                    let mut p = f(dev);
                    let mut v = vec![];
                    while !p.is_null() && !(*p).is_null() {
                        v.push(*p);
                        p = p.add(1);
                    }
                    v
                }
            } else {
                vec![]
            };

            let offsets: std::collections::HashMap<&[u8], u64> = gg.tensors.iter().map(|t| (t.name.as_bytes(), t.offset)).collect();
            // One context per buffer type: the matrices the CPU repacks, and everything else.
            let n_tensors = {
                let mut n = 0;
                let mut t = g::ggml_get_first_tensor(meta);
                while !t.is_null() {
                    n += 1;
                    t = g::ggml_get_next_tensor(meta, t);
                }
                n
            };
            let mk = || g::ggml_init(g::ggml_init_params { mem_size: g::ggml_tensor_overhead() * (n_tensors + 8), mem_buffer: null_mut(), no_alloc: true });
            let mut groups: Vec<(g::ggml_backend_buffer_type_t, *mut g::ggml_context)> = vec![(plain, mk())];
            let probes: Vec<g::ggml_backend_buffer_t> = extra.iter().map(|&b| g::ggml_backend_buft_alloc_buffer(b, 0)).collect();
            let mut placed: Vec<(*mut g::ggml_tensor, *mut g::ggml_tensor)> = Vec::with_capacity(n_tensors);
            // Four-bit matrices our own kernel reads, kept out of ggml's buffers.
            let store: q4::Store = map.clone();
            let wants = if order.is_some() { tiles::matrices(gg, map.len()) } else { Vec::new() };
            let mut ours_bytes = 0;
            let mut ours = std::collections::HashMap::new();
            for w in wants {
                ours_bytes += w.at.len();
                ours.insert(w.name, q4::Matrix::held(store.clone(), w.at, w.cols, w.rows).ok_or("the model's weights are the wrong size")?);
            }
            let mut t = g::ggml_get_first_tensor(meta);
            while !t.is_null() {
                let name = CStr::from_ptr(g::ggml_get_name(t)).to_string_lossy().into_owned();
                if ours.contains_key(&*name) {
                    t = g::ggml_get_next_tensor(meta, t);
                    continue;
                }
                let matrix = name.starts_with("blk.") && name.ends_with(".weight") && (*t).ne[1] > 1;
                let mut target = 0usize;
                if matrix {
                    for (i, &b) in extra.iter().enumerate() {
                        let probe_ctx = g::ggml_init(g::ggml_init_params { mem_size: g::ggml_tensor_overhead() * 4, mem_buffer: null_mut(), no_alloc: true });
                        let w = g::ggml_dup_tensor(probe_ctx, t);
                        (*w).buffer = probes[i];
                        let x = g::ggml_new_tensor_2d(probe_ctx, g::ggml_type_GGML_TYPE_F32, (*t).ne[0], 512);
                        let op = g::ggml_mul_mat(probe_ctx, w, x);
                        let ok = g::ggml_backend_dev_supports_op(dev, op);
                        g::ggml_free(probe_ctx);
                        if ok {
                            target = match groups.iter().position(|&(gb, _)| gb == b) {
                                Some(k) => k,
                                None => {
                                    groups.push((b, mk()));
                                    groups.len() - 1
                                }
                            };
                            break;
                        }
                    }
                }
                let nt = g::ggml_dup_tensor(groups[target].1, t);
                g::ggml_set_name(nt, g::ggml_get_name(t));
                placed.push((t, nt));
                t = g::ggml_get_next_tensor(meta, t);
            }
            for p in probes {
                g::ggml_backend_buffer_free(p);
            }

            let at = |src: *mut g::ggml_tensor| -> Result<(usize, usize), String> {
                let name = CStr::from_ptr(g::ggml_get_name(src)).to_bytes();
                let t = offsets.get(name).ok_or("lost a tensor")?;
                let n = g::ggml_nbytes(src);
                let off = usize::try_from(*t).ok().and_then(|o| o.checked_add(gg.data_offset)).filter(|o| o.checked_add(n).is_some_and(|end| end <= map.len()));
                off.map(|off| (off, n)).ok_or("truncated model file".into())
            };
            // Where the device reads host memory (the CPU, Apple's unified memory), what it does not
            // repack is used where it lies in the file's pages: nothing is copied, and the system
            // can drop those pages when memory is short.
            let mut props: g::ggml_backend_dev_props = std::mem::zeroed();
            g::ggml_backend_dev_get_props(dev, &mut props);
            let mapped = if props.caps.buffer_from_host_ptr {
                let largest = placed.iter().map(|&(src, _)| g::ggml_nbytes(src)).max().unwrap_or(0);
                let b = g::ggml_backend_dev_buffer_from_host_ptr(dev, map.as_ptr() as *mut c_void, map.len(), largest);
                (!b.is_null()).then_some(b)
            } else {
                None
            };
            if let Some(m) = mapped {
                held.bufs.push(m);
            }
            let mut weight_bytes = ours_bytes;
            // What ggml lays out its own way for this processor.
            let mut repacked: Vec<(*mut g::ggml_tensor, usize, usize, usize)> = Vec::new();
            for &(b, c) in &groups {
                if g::ggml_get_first_tensor(c).is_null() {
                    g::ggml_free(c);
                    continue;
                }
                held.ctxs.push(c);
                if b == plain && let Some(m) = mapped {
                    let mut t = g::ggml_get_first_tensor(c);
                    while !t.is_null() {
                        let src = placed.iter().find(|&&(_, d)| d == t).map(|&(s, _)| s).ok_or("lost a tensor")?;
                        let (off, n) = at(src)?;
                        if g::ggml_backend_tensor_alloc(m, t, map.as_ptr().add(off) as *mut c_void) != g::ggml_status_GGML_STATUS_SUCCESS {
                            return Err("could not map the model".into());
                        }
                        weight_bytes += n;
                        t = g::ggml_get_next_tensor(c, t);
                    }
                    continue;
                }
                let buf = g::ggml_backend_alloc_ctx_tensors_from_buft(c, b);
                if buf.is_null() {
                    return Err("out of memory for the model".into());
                }
                g::ggml_backend_buffer_set_usage(buf, g::ggml_backend_buffer_usage_GGML_BACKEND_BUFFER_USAGE_WEIGHTS);
                held.bufs.push(buf);
                let mut t = g::ggml_get_first_tensor(c);
                while !t.is_null() {
                    let src = placed.iter().find(|&&(_, d)| d == t).map(|&(s, _)| s).ok_or("lost a tensor")?;
                    let (off, n) = at(src)?;
                    if b == plain {
                        g::ggml_backend_tensor_set(t, map.as_ptr().add(off) as *const c_void, 0, n);
                    } else {
                        repacked.push((t, off, n, g::ggml_backend_buft_get_alloc_size(b, t)));
                    }
                    weight_bytes += n;
                    t = g::ggml_get_next_tensor(c, t);
                }
            }
            let packed = lay_out(path, map, &repacked, keep);
            if let Some(m) = mapped {
                g::ggml_backend_buffer_set_usage(m, g::ggml_backend_buffer_usage_GGML_BACKEND_BUFFER_USAGE_WEIGHTS);
            }
            let get = |n: &str| -> Result<*mut g::ggml_tensor, String> {
                let c = cs(n);
                held.ctxs.iter().map(|&c2| g::ggml_get_tensor(c2, c.as_ptr())).find(|t| !t.is_null()).ok_or(format!("missing tensor {n}"))
            };

            let mut weight = |n: &str| match ours.remove(n) {
                Some(m) => Ok(Weight::Ours(m)),
                None => get(n).map(Weight::Ggml),
            };
            let tok_embd = weight("token_embd.weight")?;
            let out_norm = get("output_norm.weight")?;
            let mut layers = Vec::with_capacity(hp.n_layer);
            for l in 0..hp.n_layer {
                let p = |s: &str| get(&format!("blk.{l}.{s}.weight"));
                let mut w = |s: &str| weight(&format!("blk.{l}.{s}.weight"));
                layers.push(Layer {
                    attn_norm: p("attn_norm")?,
                    wq: w("attn_q")?,
                    wk: w("attn_k")?,
                    wv: w("attn_v")?,
                    wo: w("attn_output")?,
                    q_norm: p("attn_q_norm")?,
                    k_norm: p("attn_k_norm")?,
                    ffn_norm: p("ffn_norm")?,
                    gate: w("ffn_gate")?,
                    up: w("ffn_up")?,
                    down: w("ffn_down")?,
                });
            }
            let (cache, kv_ctx, kv_buf) = new_cache(&hp, plain, N_CTX)?;
            held.bufs.push(kv_buf);
            held.ctxs.push(kv_ctx);

            let bpe = bpe.join().map_err(|_| "could not read the vocabulary")?;
            let galloc = g::ggml_gallocr_new(plain);
            let (bufs, ctxs) = (std::mem::take(&mut held.bufs), std::mem::take(&mut held.ctxs));
            std::mem::forget(held);
            Ok(Model {
                hp,
                bpe,
                bos,
                eos,
                special_from,
                user,
                assistant,
                backend,
                pool,
                galloc,
                ctxs,
                bufs,
                tok_embd,
                out_norm,
                layers,
                caches: vec![cache],
                device,
                weight_bytes,
                mapped: mapped.is_some(),
                id: 0,
                _map: None,
                _packed: packed,
            })
        }
    }

    /// Tencent's 7B, told apart by having no user token.
    pub fn is_7b(&self) -> bool {
        self.user.is_none()
    }

    /// `text` as the one user turn the model answers.
    pub fn prompt_ids(&self, text: &str) -> Vec<u32> {
        let mut ids = vec![self.bos];
        ids.extend(self.user);
        self.bpe.encode(text, &mut ids);
        ids.push(self.assistant);
        ids
    }

    pub fn reset(&mut self) {
        self.caches[0].held.clear();
    }

    pub fn n_past(&self) -> usize {
        self.caches[0].held.len()
    }

    /// How many sequences can be fed at once.
    pub fn slots(&self) -> usize {
        self.caches.len()
    }

    /// Room for `n` sequences, those after the first [`BATCH_CTX`] long. Kept until the model is
    /// dropped.
    pub fn widen(&mut self, n: usize) -> Result<(), String> {
        while self.caches.len() < n {
            // SAFETY: the context and buffer are released with the model's others.
            unsafe {
                let plain = g::ggml_backend_get_default_buffer_type(self.backend);
                let (cache, ctx, buf) = new_cache(&self.hp, plain, BATCH_CTX)?;
                self.ctxs.push(ctx);
                self.bufs.push(buf);
                self.caches.push(cache);
            }
        }
        Ok(())
    }

    /// Tokens sequence `slot` can hold.
    pub fn capacity(&self, slot: usize) -> usize {
        self.caches[slot].len
    }

    /// Keeps the cache as far as it matches the start of `tokens` and returns how far that is.
    /// The last token is always fed again, for its logits.
    pub fn reuse(&mut self, tokens: &[u32]) -> usize {
        self.reuse_in(0, tokens)
    }

    pub fn reuse_in(&mut self, slot: usize, tokens: &[u32]) -> usize {
        // A GPU rounds a shorter batch differently. On Apple's, with the 1.8B (2048 wide), that
        // rewords a rare line without changing its sense; check any other before adding it.
        let checked = match self.device {
            Device::Cpu { .. } => true,
            Device::Gpu => cfg!(all(target_os = "macos", target_arch = "aarch64")) && self.hp.n_embd == 2048,
        };
        let held = &mut self.caches[slot].held;
        let same = if checked { held.iter().zip(tokens).take_while(|(a, b)| a == b).count() } else { 0 };
        held.truncate(same.min(tokens.len().saturating_sub(1)));
        self.recall(slot, tokens);
        self.caches[slot].held.len()
    }

    /// The bytes a cache keeps for `n` tokens of each layer's K and V, on the processor.
    fn kept(&self, slot: usize, n: usize) -> impl Iterator<Item = &mut [u8]> {
        let bytes = n * (self.hp.head_dim * self.hp.n_head_kv) as usize * 2;
        // SAFETY: the processor's caches are in memory, a row of this size to a token, and only
        // the model's one user reads or writes them.
        self.caches[slot].layers.iter().flat_map(|&(k, v)| [k, v]).map(move |t| unsafe { std::slice::from_raw_parts_mut((*t).data.cast::<u8>(), bytes) })
    }

    /// Fills a cache with the longest instruction known to open `tokens`, if that is further than
    /// it already reaches.
    fn recall(&mut self, slot: usize, tokens: &[u32]) {
        if !matches!(self.device, Device::Cpu { .. }) {
            return;
        }
        let mut known = prefixes();
        let reach = self.caches[slot].held.len();
        let opens = |p: &Prefix| p.model == self.id && p.tokens.len() > reach && p.tokens.len() < tokens.len() && tokens.starts_with(&p.tokens);
        let Some(at) = known.iter().position(opens) else { return };
        let prefix = known.remove(at);
        let mut from = &prefix.kv[..];
        for to in self.kept(slot, prefix.tokens.len()) {
            let (own, rest) = from.split_at(to.len());
            to.copy_from_slice(own);
            from = rest;
        }
        self.caches[slot].held.clone_from(&prefix.tokens);
        known.push(prefix);
    }

    /// Keeps what a cache holds of its prompt's instruction, which ends at the first line break.
    fn remember(&self, slot: usize) {
        let held = &self.caches[slot].held;
        let Some(n) = held.iter().position(|&t| self.bpe.breaks_line(t)).map(|at| at + 1) else { return };
        let mut known = prefixes();
        if known.iter().any(|p| p.model == self.id && p.tokens == held[..n]) {
            return;
        }
        if known.len() == PREFIXES_KEPT {
            known.remove(0);
        }
        let kv = self.kept(slot, n).flat_map(|b| b.iter().copied()).collect();
        known.push(Prefix { model: self.id, tokens: held[..n].to_vec(), kv });
    }

    /// Feeds `tokens` after what the cache holds and returns the next token's logits.
    pub fn eval(&mut self, tokens: &[u32], logits: &mut Vec<f32>) -> Result<(), String> {
        self.eval_batch(&[(0, tokens)], logits)
    }

    /// Feeds each sequence its tokens in one graph, so the weights are read once for all of them.
    /// `logits` gets a vocabulary's worth per sequence, in the order given, which must name each
    /// slot once.
    pub fn eval_batch(&mut self, seqs: &[(usize, &[u32])], logits: &mut Vec<f32>) -> Result<(), String> {
        /// Where one sequence sits in the batch and in its cache.
        struct Seq {
            slot: usize,
            at: usize,
            n: usize,
            past: usize,
            mask: *mut g::ggml_tensor,
        }
        let hp = self.hp;
        let n: usize = seqs.iter().map(|s| s.1.len()).sum();
        if seqs.iter().any(|&(slot, t)| t.is_empty() || self.caches[slot].held.len() + t.len() > self.caches[slot].len) || n == 0 {
            return Err("message too long".into());
        }
        unsafe {
            let graph_nodes = (64 + 16 * seqs.len()) * hp.n_layer + 64 + 8 * seqs.len();
            let ctx = g::ggml_init(g::ggml_init_params {
                mem_size: g::ggml_tensor_overhead() * graph_nodes + g::ggml_graph_overhead_custom(graph_nodes, false),
                mem_buffer: null_mut(),
                no_alloc: true,
            });
            let gf = g::ggml_new_graph_custom(ctx, graph_nodes, false);

            let inp = g::ggml_new_tensor_1d(ctx, g::ggml_type_GGML_TYPE_I32, n as i64);
            g::ggml_set_input(inp);
            let pos = g::ggml_new_tensor_1d(ctx, g::ggml_type_GGML_TYPE_I32, n as i64);
            g::ggml_set_input(pos);
            let mut at = 0;
            let batch: Vec<Seq> = seqs
                .iter()
                .map(|&(slot, t)| {
                    let past = self.caches[slot].held.len();
                    let mask = g::ggml_new_tensor_2d(ctx, g::ggml_type_GGML_TYPE_F16, (past + t.len()) as i64, t.len() as i64);
                    g::ggml_set_input(mask);
                    let seq = Seq { slot, at, n: t.len(), past, mask };
                    at += t.len();
                    seq
                })
                .collect();

            let (hd, nh, nkv) = (hp.head_dim, hp.n_head, hp.n_head_kv);
            let kv_dim = hd * nkv;
            let scale = 1.0 / (hd as f32).sqrt();
            let f16 = g::ggml_type_GGML_TYPE_F16;
            let ids: Vec<i32> = seqs.iter().flat_map(|s| s.1.iter().map(|&t| t as i32)).collect();
            let mut ops = Graph::new(ctx);
            let mut x = ops.rows(&self.tok_embd, inp, &ids);
            for (l, layer) in self.layers.iter().enumerate() {
                let cur = g::ggml_mul(ctx, g::ggml_rms_norm(ctx, x, hp.eps), layer.attn_norm);
                let q = g::ggml_reshape_3d(ctx, ops.mul(&layer.wq, cur), hd, nh, n as i64);
                let k = g::ggml_reshape_3d(ctx, ops.mul(&layer.wk, cur), hd, nkv, n as i64);
                let v = ops.mul(&layer.wv, cur);
                let rope = |t| g::ggml_rope_ext(ctx, t, pos, null_mut(), hd as i32, ROPE_NEOX, hp.n_ctx_train, hp.rope_base, 1.0, 0.0, 1.0, 32.0, 1.0);
                let q = g::ggml_mul(ctx, g::ggml_rms_norm(ctx, rope(q), hp.eps), layer.q_norm);
                let k = g::ggml_mul(ctx, g::ggml_rms_norm(ctx, rope(k), hp.eps), layer.k_norm);
                let k = g::ggml_reshape_2d(ctx, k, kv_dim, n as i64);

                // Each sequence attends to its own cache.
                let row = g::ggml_row_size(f16, kv_dim);
                let head = g::ggml_row_size(f16, hd);
                let mut att: *mut g::ggml_tensor = null_mut();
                for s in &batch {
                    let (k_cache, v_cache) = self.caches[s.slot].layers[l];
                    let of = |t: *mut g::ggml_tensor| if seqs.len() == 1 { t } else { g::ggml_view_2d(ctx, t, kv_dim, s.n as i64, (*t).nb[1], (*t).nb[1] * s.at) };
                    let k_dst = g::ggml_view_2d(ctx, k_cache, kv_dim, s.n as i64, row, row * s.past);
                    let v_dst = g::ggml_view_2d(ctx, v_cache, kv_dim, s.n as i64, row, row * s.past);
                    g::ggml_build_forward_expand(gf, g::ggml_cpy(ctx, of(k), k_dst));
                    g::ggml_build_forward_expand(gf, g::ggml_cpy(ctx, of(v), v_dst));

                    let n_kv = (s.past + s.n) as i64;
                    let kk = g::ggml_view_3d(ctx, k_cache, hd, n_kv, nkv, row, head, 0);
                    let vv = g::ggml_view_3d(ctx, v_cache, hd, n_kv, nkv, row, head, 0);
                    let own = if seqs.len() == 1 { q } else { g::ggml_view_3d(ctx, q, hd, nh, s.n as i64, (*q).nb[1], (*q).nb[2], (*q).nb[2] * s.at) };
                    let qq = g::ggml_permute(ctx, own, 0, 2, 1, 3);
                    let a = g::ggml_flash_attn_ext(ctx, qq, kk, vv, s.mask, scale, 0.0, 0.0);
                    g::ggml_prec_set_acc(a, g::ggml_prec_GGML_PREC_F32);
                    let a = g::ggml_reshape_2d(ctx, a, hd * nh, s.n as i64);
                    att = if att.is_null() { a } else { g::ggml_concat(ctx, att, a, 1) };
                }
                x = g::ggml_add(ctx, ops.mul(&layer.wo, att), x);

                let cur = g::ggml_mul(ctx, g::ggml_rms_norm(ctx, x, hp.eps), layer.ffn_norm);
                let ff = g::ggml_swiglu_split(ctx, ops.mul(&layer.gate, cur), ops.mul(&layer.up, cur));
                x = g::ggml_add(ctx, ops.mul(&layer.down, ff), x);
            }
            let mut last: *mut g::ggml_tensor = null_mut();
            for s in &batch {
                let one = g::ggml_view_2d(ctx, x, hp.n_embd, 1, (*x).nb[1], (*x).nb[1] * (s.at + s.n - 1));
                last = if last.is_null() { one } else { g::ggml_concat(ctx, last, one, 1) };
            }
            let last = g::ggml_mul(ctx, g::ggml_rms_norm(ctx, last, hp.eps), self.out_norm);
            let out = ops.mul(&self.tok_embd, last);
            g::ggml_set_output(out);
            g::ggml_build_forward_expand(gf, out);

            if !g::ggml_gallocr_alloc_graph(self.galloc, gf) {
                g::ggml_free(ctx);
                return Err("out of memory for the graph".into());
            }
            g::ggml_backend_tensor_set(inp, ids.as_ptr() as *const c_void, 0, n * 4);
            let ps: Vec<i32> = batch.iter().flat_map(|s| (s.past..s.past + s.n).map(|p| p as i32)).collect();
            g::ggml_backend_tensor_set(pos, ps.as_ptr() as *const c_void, 0, n * 4);
            for s in &batch {
                let n_kv = s.past + s.n;
                let mut m = vec![0u16; n_kv * s.n];
                for i in 0..s.n {
                    for j in (s.past + i + 1)..n_kv {
                        m[i * n_kv + j] = F16_NEG_INF;
                    }
                }
                g::ggml_backend_tensor_set(s.mask, m.as_ptr() as *const c_void, 0, m.len() * 2);
            }

            let st = g::ggml_backend_graph_compute(self.backend, gf);
            if st != g::ggml_status_GGML_STATUS_SUCCESS {
                g::ggml_free(ctx);
                return Err(format!("compute failed ({st})"));
            }
            logits.resize(hp.n_vocab as usize * batch.len(), 0.0);
            g::ggml_backend_tensor_get(out, logits.as_mut_ptr() as *mut c_void, 0, logits.len() * 4);
            g::ggml_free(ctx);
        }
        for &(slot, tokens) in seqs {
            self.caches[slot].held.extend_from_slice(tokens);
            // A single token is an answer's.
            if tokens.len() > 1 && matches!(self.device, Device::Cpu { .. }) {
                self.remember(slot);
            }
        }
        Ok(())
    }
}

/// Fills the weights ggml rearranges for this processor: each points into the file that keeps
/// ggml's layout of them, or is rearranged in memory where there is none. `keep` makes the file.
/// `repacked` is each tensor with where its bytes lie in the model and how long ggml's layout of
/// it is.
///
/// # Safety
/// Every tensor is allocated in a host buffer of at least its layout's length.
unsafe fn lay_out(path: &Path, map: &[u8], repacked: &[(*mut g::ggml_tensor, usize, usize, usize)], keep: bool) -> Option<memmap2::Mmap> {
    let lens: Vec<usize> = repacked.iter().map(|r| r.3).collect();
    let set = |&(t, off, n, len): &(*mut g::ggml_tensor, usize, usize, usize)| unsafe {
        // Zeroed first: ggml leaves gaps unwritten, and a kept layout is compared byte for byte.
        std::ptr::write_bytes((*t).data as *mut u8, 0, len);
        g::ggml_backend_tensor_set(t, map[off..off + n].as_ptr() as *const c_void, 0, n);
    };
    let bytes = |r: &(*mut g::ggml_tensor, usize, usize, usize)| unsafe { std::slice::from_raw_parts((*r.0).data as *const u8, r.3) };
    let point = |file: &memmap2::Mmap, places: Vec<std::ops::Range<usize>>| {
        for (r, place) in repacked.iter().zip(places) {
            // ggml only reads weights once they are set.
            unsafe { (*r.0).data = file[place].as_ptr() as *mut c_void };
        }
    };
    let smallest = repacked.iter().min_by_key(|r| r.3)?;
    if let Some((file, places)) = tiles::packed(path, &lens) {
        // Another build of ggml may lay weights out differently in the same length.
        set(smallest);
        let at = repacked.iter().position(|r| r.0 == smallest.0)?;
        if bytes(smallest) == &file[places[at].clone()] {
            point(&file, places);
            return Some(file);
        }
    }
    if keep {
        // All in the largest one's memory, one after another: together they take a gigabyte.
        let room = unsafe { (*repacked.iter().max_by_key(|r| r.3)?.0).data };
        let kept = tiles::keep_packed(path, &lens, |i, out| {
            let r = &repacked[i];
            let own = unsafe { std::mem::replace(&mut (*r.0).data, room) };
            set(r);
            let written = out(bytes(r));
            unsafe { (*r.0).data = own };
            written
        });
        if kept.is_ok()
            && let Some((file, places)) = tiles::packed(path, &lens)
        {
            point(&file, places);
            return Some(file);
        }
    }
    repacked.iter().for_each(set);
    None
}

/// A cache of `len` tokens with its context and buffer: K and V per layer, rows of
/// n_head_kv × head_dim, F16.
unsafe fn new_cache(hp: &HParams, buft: g::ggml_backend_buffer_type_t, len: usize) -> Result<(Cache, *mut g::ggml_context, g::ggml_backend_buffer_t), String> {
    unsafe {
        let kv_dim = hp.head_dim * hp.n_head_kv;
        let ctx = g::ggml_init(g::ggml_init_params { mem_size: g::ggml_tensor_overhead() * (2 * hp.n_layer + 4), mem_buffer: null_mut(), no_alloc: true });
        let new = || g::ggml_new_tensor_2d(ctx, g::ggml_type_GGML_TYPE_F16, kv_dim, len as i64);
        let layers = (0..hp.n_layer).map(|_| (new(), new())).collect();
        let buf = g::ggml_backend_alloc_ctx_tensors_from_buft(ctx, buft);
        if buf.is_null() {
            g::ggml_free(ctx);
            return Err("out of memory for the cache".into());
        }
        g::ggml_backend_buffer_clear(buf, 0);
        Ok((Cache { layers, len, held: Vec::new() }, ctx, buf))
    }
}

impl Drop for Model {
    fn drop(&mut self) {
        unsafe {
            g::ggml_gallocr_free(self.galloc);
            release(self.backend, self.pool, &self.bufs, &self.ctxs);
        }
        LIVE.fetch_sub(1, std::sync::atomic::Ordering::AcqRel);
    }
}

/// The GPU Hy would run on, a discrete one before an integrated one, with its free and total
/// memory in bytes.
pub fn gpu() -> Option<(g::ggml_backend_dev_t, usize, usize)> {
    unsafe {
        let devs: Vec<g::ggml_backend_dev_t> = (0..g::ggml_backend_dev_count()).map(|i| g::ggml_backend_dev_get(i)).collect();
        let of = |kind| devs.iter().copied().find(|&d| g::ggml_backend_dev_type(d) == kind);
        let d = of(g::ggml_backend_dev_type_GGML_BACKEND_DEVICE_TYPE_GPU).or_else(|| of(g::ggml_backend_dev_type_GGML_BACKEND_DEVICE_TYPE_IGPU))?;
        let (mut free, mut total) = (0usize, 0usize);
        g::ggml_backend_dev_memory(d, &mut free, &mut total);
        Some((d, free, total))
    }
}

/// Whether [`gpu`] is a card with memory of its own rather than the processor's.
pub fn discrete_gpu() -> bool {
    // SAFETY: a device ggml lists stays valid for the process.
    gpu().is_some_and(|(d, _, _)| unsafe { g::ggml_backend_dev_type(d) == g::ggml_backend_dev_type_GGML_BACKEND_DEVICE_TYPE_GPU })
}

/// ggml reports every repacked tensor at info level; only warnings and errors are worth a line.
fn quiet_logs() {
    unsafe extern "C" fn log(level: g::ggml_log_level, text: *const std::os::raw::c_char, _: *mut std::os::raw::c_void) {
        if level >= g::ggml_log_level_GGML_LOG_LEVEL_WARN && level != g::ggml_log_level_GGML_LOG_LEVEL_CONT && !text.is_null() {
            let t = unsafe { CStr::from_ptr(text) }.to_string_lossy();
            eprint!("[Hy] {t}");
        }
    }
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| unsafe { g::ggml_log_set(Some(log), null_mut()) });
}
