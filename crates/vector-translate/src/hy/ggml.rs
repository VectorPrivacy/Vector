//! Hunyuan-dense on ggml: the graphics card's path, and the processor's where
//! [`super::network`] has no kernels for it.

use std::ffi::{CStr, CString, c_void};
use std::path::Path;
use std::ptr::{null, null_mut};
use std::sync::Arc;

use vector_ai::gguf::Gguf;
use vector_ai::q4;
use whisper_rs_sys as g;

use super::model::{Device, HParams, N_CTX};
use super::ops::{Graph, Weight};
use super::tiles;

type ExtraBufts = unsafe extern "C" fn(g::ggml_backend_dev_t) -> *mut g::ggml_backend_buffer_type_t;

const ROPE_NEOX: i32 = 2;
const F16_NEG_INF: u16 = 0xFC00;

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

/// One sequence's attention cache: K and V per layer.
struct Cache {
    layers: Vec<(*mut g::ggml_tensor, *mut g::ggml_tensor)>,
    len: usize,
}

pub struct Ggml {
    hp: HParams,
    backend: g::ggml_backend_t,
    pool: *mut g::ggml_threadpool,
    galloc: g::ggml_gallocr_t,
    ctxs: Vec<*mut g::ggml_context>,
    bufs: Vec<g::ggml_backend_buffer_t>,
    tok_embd: Weight,
    out_norm: *mut g::ggml_tensor,
    layers: Vec<Layer>,
    /// The first is the whole context; [`Ggml::add_slot`] adds shorter ones for batches.
    caches: Vec<Cache>,
    pub device: Device,
    pub weight_bytes: usize,
    /// The weights it reads in place from the file rather than a copy.
    pub mapped: bool,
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
unsafe impl Send for Ggml {}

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

impl Ggml {
    /// The model in `gg` on `device`, or on the processor where that has none.
    pub fn load(gg: &Gguf, map: &Arc<memmap2::Mmap>, order: Option<q4::Order>, hp: HParams, device: Device, path: &Path, keep: bool) -> Result<Ggml, String> {
        let meta = tensor_headers(gg)?;
        // SAFETY: `meta` lists `gg`'s tensors and outlives the call.
        let loaded = unsafe { Self::build(gg, meta, map, order, hp, device, path, keep) };
        unsafe { g::ggml_free(meta) };
        loaded
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn build(gg: &Gguf, meta: *mut g::ggml_context, map: &Arc<memmap2::Mmap>, order: Option<q4::Order>, hp: HParams, device: Device, path: &Path, keep: bool) -> Result<Ggml, String> {
        unsafe {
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

            let galloc = g::ggml_gallocr_new(plain);
            let (bufs, ctxs) = (std::mem::take(&mut held.bufs), std::mem::take(&mut held.ctxs));
            std::mem::forget(held);
            Ok(Ggml {
                hp,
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
                _map: mapped.is_some().then(|| map.clone()),
                _packed: packed,
            })
        }
    }

    pub fn slots(&self) -> usize {
        self.caches.len()
    }

    pub fn capacity(&self, slot: usize) -> usize {
        self.caches[slot].len
    }

    pub fn add_slot(&mut self, len: usize) -> Result<(), String> {
        // SAFETY: the context and buffer are released with the model's others.
        unsafe {
            let plain = g::ggml_backend_get_default_buffer_type(self.backend);
            let (cache, ctx, buf) = new_cache(&self.hp, plain, len)?;
            self.ctxs.push(ctx);
            self.bufs.push(buf);
            self.caches.push(cache);
        }
        Ok(())
    }

    /// The bytes that hold the first `n` tokens of each layer's K, then V, on the processor.
    pub fn kept(&mut self, slot: usize, n: usize) -> Vec<&mut [u8]> {
        let bytes = n * (self.hp.head_dim * self.hp.n_head_kv) as usize * 2;
        // SAFETY: the processor's caches are in memory, a row of this size to a token, and only
        // the model's one user reads or writes them.
        self.caches[slot].layers.iter().flat_map(|&(k, v)| [k, v]).map(move |t| unsafe { std::slice::from_raw_parts_mut((*t).data.cast::<u8>(), bytes) }).collect()
    }

    /// Feeds each `(slot, past, tokens)` its tokens after the `past` its cache holds, in one
    /// graph, so the weights are read once for all of them. `logits` gets a vocabulary's worth
    /// per sequence.
    pub fn eval(&mut self, seqs: &[(usize, usize, &[u32])], logits: &mut Vec<f32>) -> Result<(), String> {
        /// Where one sequence sits in the batch and in its cache.
        struct Seq {
            slot: usize,
            at: usize,
            n: usize,
            past: usize,
            mask: *mut g::ggml_tensor,
        }
        let hp = self.hp;
        let n: usize = seqs.iter().map(|s| s.2.len()).sum();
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
                .map(|&(slot, past, t)| {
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
            let ids: Vec<i32> = seqs.iter().flat_map(|s| s.2.iter().map(|&t| t as i32)).collect();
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
        Ok((Cache { layers, len }, ctx, buf))
    }
}

impl Drop for Ggml {
    fn drop(&mut self) {
        unsafe {
            g::ggml_gallocr_free(self.galloc);
            release(self.backend, self.pool, &self.bufs, &self.ctxs);
        }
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
