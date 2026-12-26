//! Hunyuan-dense on ggml: RMSNorm blocks with grouped-query attention (NeoX RoPE, then a
//! per-head RMSNorm on Q and K), SwiGLU feed-forward, and the embedding tied as the output.

use std::ffi::{CStr, CString, c_void};
use std::path::Path;
use std::ptr::{null, null_mut};

use vector_ai::gguf::Gguf;
use vector_ai::q4;
use whisper_rs_sys as g;

use super::bpe::{Bpe, Pre};
use super::ops::{Graph, Weight};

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
    k_cache: *mut g::ggml_tensor,
    v_cache: *mut g::ggml_tensor,
}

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
    held: Vec<u32>,
    pub device: Device,
    pub weight_bytes: usize,
    /// The weights it reads in place from the file rather than a copy.
    pub mapped: bool,
    /// Kept while `bufs` point into it; dropped after them.
    _map: Option<memmap2::Mmap>,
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
        let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
        // SAFETY: the model file is only ever replaced whole, never written in place; the map
        // lives as long as the weights that may point into it.
        let map = unsafe { memmap2::Mmap::map(&file) }.map_err(|e| e.to_string())?;
        let gg = Gguf::read(&map)?;
        let meta_ctx = tensor_headers(&gg)?;
        // Counted from before the first GPU allocation, so a quit waits on a load under way.
        LIVE.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
        // SAFETY: `meta_ctx` lists `gg`'s tensors and outlives the call.
        let r = unsafe { Self::from_gguf(&gg, meta_ctx, &map, device) };
        if r.is_err() {
            LIVE.fetch_sub(1, std::sync::atomic::Ordering::AcqRel);
        }
        unsafe { g::ggml_free(meta_ctx) };
        let mut model = r?;
        drop(gg);
        model._map = model.mapped.then_some(map);
        Ok(model)
    }

    unsafe fn from_gguf(gg: &Gguf, meta: *mut g::ggml_context, map: &memmap2::Mmap, device: Device) -> Result<Model, String> {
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
            let ours_here = matches!(device, Device::Cpu { .. }) && q4::supported();
            let mut ours: std::collections::HashMap<String, q4::Matrix> = Default::default();
            let mut ours_bytes = 0;
            let mut t = g::ggml_get_first_tensor(meta);
            while !t.is_null() {
                let name = CStr::from_ptr(g::ggml_get_name(t)).to_string_lossy().into_owned();
                let multiplied = name == "token_embd.weight" || (name.starts_with("blk.") && name.ends_with(".weight") && (*t).ne[1] > 1);
                if ours_here && multiplied && (*t).type_ == g::ggml_type_GGML_TYPE_Q4_0 {
                    let n = g::ggml_nbytes(t);
                    let at = offsets.get(name.as_bytes()).and_then(|&o| usize::try_from(o).ok()?.checked_add(gg.data_offset));
                    let bytes = at.and_then(|at| map.get(at..at.checked_add(n)?)).ok_or("truncated model file")?;
                    if let Some(m) = q4::Matrix::pack(bytes, (*t).ne[0] as usize, (*t).ne[1] as usize) {
                        ours.insert(name, m);
                        ours_bytes += n;
                        t = g::ggml_get_next_tensor(meta, t);
                        continue;
                    }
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
            // A GPU that reads host memory (Apple's unified memory) uses the weights where they
            // lie in the file's pages: nothing copied, and a reload after an idle unload is the
            // page cache. The CPU repacks most matrices anyway, so it copies.
            let mut props: g::ggml_backend_dev_props = std::mem::zeroed();
            g::ggml_backend_dev_get_props(dev, &mut props);
            let mapped = if device == Device::Gpu && props.caps.buffer_from_host_ptr {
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
                    g::ggml_backend_tensor_set(t, map.as_ptr().add(off) as *const c_void, 0, n);
                    weight_bytes += n;
                    t = g::ggml_get_next_tensor(c, t);
                }
            }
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
            // The cache: K and V per layer, rows of n_head_kv × head_dim, F16.
            let kv_dim = hp.head_dim * hp.n_head_kv;
            let kv_ctx = g::ggml_init(g::ggml_init_params { mem_size: g::ggml_tensor_overhead() * (2 * hp.n_layer + 4), mem_buffer: null_mut(), no_alloc: true });
            let mut layers = Vec::with_capacity(hp.n_layer);
            for l in 0..hp.n_layer {
                let k_cache = g::ggml_new_tensor_2d(kv_ctx, g::ggml_type_GGML_TYPE_F16, kv_dim, N_CTX as i64);
                let v_cache = g::ggml_new_tensor_2d(kv_ctx, g::ggml_type_GGML_TYPE_F16, kv_dim, N_CTX as i64);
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
                    k_cache,
                    v_cache,
                });
            }
            let kv_buf = g::ggml_backend_alloc_ctx_tensors_from_buft(kv_ctx, plain);
            if kv_buf.is_null() {
                g::ggml_free(kv_ctx);
                return Err("out of memory for the cache".into());
            }
            g::ggml_backend_buffer_clear(kv_buf, 0);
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
                held: Vec::new(),
                device,
                weight_bytes,
                mapped: mapped.is_some(),
                _map: None,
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
        self.held.clear();
    }

    pub fn n_past(&self) -> usize {
        self.held.len()
    }

    /// Keeps the cache as far as it matches the start of `tokens` and returns how far that is.
    /// The last token is always fed again, for its logits.
    pub fn reuse(&mut self, tokens: &[u32]) -> usize {
        // A GPU rounds a shorter batch differently. On Apple's, with the 1.8B (2048 wide), that
        // rewords a rare line without changing its sense; check any other before adding it.
        let checked = match self.device {
            Device::Cpu { .. } => true,
            Device::Gpu => cfg!(all(target_os = "macos", target_arch = "aarch64")) && self.hp.n_embd == 2048,
        };
        let same = if checked { self.held.iter().zip(tokens).take_while(|(a, b)| a == b).count() } else { 0 };
        self.held.truncate(same.min(tokens.len().saturating_sub(1)));
        self.held.len()
    }

    /// Feeds `tokens` after what the cache holds and returns the next token's logits.
    pub fn eval(&mut self, tokens: &[u32], logits: &mut Vec<f32>) -> Result<(), String> {
        let n = tokens.len();
        let n_past = self.held.len();
        if n == 0 || n_past + n > N_CTX {
            return Err("message too long".into());
        }
        let hp = self.hp;
        let n_kv = n_past + n;
        unsafe {
            let graph_nodes = 64 * hp.n_layer + 64;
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
            let mask = g::ggml_new_tensor_2d(ctx, g::ggml_type_GGML_TYPE_F16, n_kv as i64, n as i64);
            g::ggml_set_input(mask);

            let (hd, nh, nkv) = (hp.head_dim, hp.n_head, hp.n_head_kv);
            let kv_dim = hd * nkv;
            let scale = 1.0 / (hd as f32).sqrt();
            let f16 = g::ggml_type_GGML_TYPE_F16;
            let ids: Vec<i32> = tokens.iter().map(|&t| t as i32).collect();
            let mut ops = Graph::new(ctx);
            let mut x = ops.rows(&self.tok_embd, inp, &ids);
            for l in &self.layers {
                let cur = g::ggml_mul(ctx, g::ggml_rms_norm(ctx, x, hp.eps), l.attn_norm);
                let q = g::ggml_reshape_3d(ctx, ops.mul(&l.wq, cur), hd, nh, n as i64);
                let k = g::ggml_reshape_3d(ctx, ops.mul(&l.wk, cur), hd, nkv, n as i64);
                let v = ops.mul(&l.wv, cur);
                let rope = |t| g::ggml_rope_ext(ctx, t, pos, null_mut(), hd as i32, ROPE_NEOX, hp.n_ctx_train, hp.rope_base, 1.0, 0.0, 1.0, 32.0, 1.0);
                let q = g::ggml_mul(ctx, g::ggml_rms_norm(ctx, rope(q), hp.eps), l.q_norm);
                let k = g::ggml_mul(ctx, g::ggml_rms_norm(ctx, rope(k), hp.eps), l.k_norm);

                let row = g::ggml_row_size(f16, kv_dim);
                let k_dst = g::ggml_view_2d(ctx, l.k_cache, kv_dim, n as i64, row, row * n_past);
                let v_dst = g::ggml_view_2d(ctx, l.v_cache, kv_dim, n as i64, row, row * n_past);
                g::ggml_build_forward_expand(gf, g::ggml_cpy(ctx, g::ggml_reshape_2d(ctx, k, kv_dim, n as i64), k_dst));
                g::ggml_build_forward_expand(gf, g::ggml_cpy(ctx, v, v_dst));

                let head = g::ggml_row_size(f16, hd);
                let kk = g::ggml_view_3d(ctx, l.k_cache, hd, n_kv as i64, nkv, row, head, 0);
                let vv = g::ggml_view_3d(ctx, l.v_cache, hd, n_kv as i64, nkv, row, head, 0);
                let qq = g::ggml_permute(ctx, q, 0, 2, 1, 3);
                let att = g::ggml_flash_attn_ext(ctx, qq, kk, vv, mask, scale, 0.0, 0.0);
                g::ggml_prec_set_acc(att, g::ggml_prec_GGML_PREC_F32);
                let att = g::ggml_reshape_2d(ctx, att, hd * nh, n as i64);
                x = g::ggml_add(ctx, ops.mul(&l.wo, att), x);

                let cur = g::ggml_mul(ctx, g::ggml_rms_norm(ctx, x, hp.eps), l.ffn_norm);
                let ff = g::ggml_swiglu_split(ctx, ops.mul(&l.gate, cur), ops.mul(&l.up, cur));
                x = g::ggml_add(ctx, ops.mul(&l.down, ff), x);
            }
            let last = g::ggml_view_2d(ctx, x, hp.n_embd, 1, (*x).nb[1], (*x).nb[1] * (n - 1));
            let last = g::ggml_mul(ctx, g::ggml_rms_norm(ctx, last, hp.eps), self.out_norm);
            let out = ops.mul(&self.tok_embd, last);
            g::ggml_set_output(out);
            g::ggml_build_forward_expand(gf, out);

            if !g::ggml_gallocr_alloc_graph(self.galloc, gf) {
                g::ggml_free(ctx);
                return Err("out of memory for the graph".into());
            }
            g::ggml_backend_tensor_set(inp, ids.as_ptr() as *const c_void, 0, n * 4);
            let ps: Vec<i32> = (n_past..n_kv).map(|p| p as i32).collect();
            g::ggml_backend_tensor_set(pos, ps.as_ptr() as *const c_void, 0, n * 4);
            let mut m = vec![0u16; n_kv * n];
            for i in 0..n {
                for j in (n_past + i + 1)..n_kv {
                    m[i * n_kv + j] = F16_NEG_INF;
                }
            }
            g::ggml_backend_tensor_set(mask, m.as_ptr() as *const c_void, 0, m.len() * 2);

            let st = g::ggml_backend_graph_compute(self.backend, gf);
            if st != g::ggml_status_GGML_STATUS_SUCCESS {
                g::ggml_free(ctx);
                return Err(format!("compute failed ({st})"));
            }
            logits.resize(hp.n_vocab as usize, 0.0);
            g::ggml_backend_tensor_get(out, logits.as_mut_ptr() as *mut c_void, 0, logits.len() * 4);
            g::ggml_free(ctx);
        }
        self.held.extend_from_slice(tokens);
        Ok(())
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
