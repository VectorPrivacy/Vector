//! `kernels [threads]`: ggml's Q4_0 product as Hy runs it on the CPU, against vector-ai's.

use std::ffi::c_void;
use std::ptr::null_mut;
use std::time::{Duration, Instant};

use whisper_rs_sys as g;

fn best(mut f: impl FnMut()) -> Duration {
    let start = Instant::now();
    let mut best = Duration::MAX;
    while start.elapsed() < Duration::from_millis(600) {
        let t = Instant::now();
        f();
        best = best.min(t.elapsed());
    }
    best
}

fn main() {
    let threads: usize = std::env::args().nth(1).map_or(4, |s| s.parse().unwrap());
    for (cols, rows) in [(2048usize, 6144usize), (6144, 2048), (2048, 2048)] {
        for n in [1usize, 32] {
            // SAFETY: every tensor lives in a context and buffer freed at the end.
            unsafe { run(cols, rows, n, threads) }
        }
    }
}

unsafe fn run(cols: usize, rows: usize, n: usize, threads: usize) {
    unsafe {
        let mut seed = 1u64;
        let mut noise = |len: usize| -> Vec<f32> {
            (0..len)
                .map(|_| {
                    seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                    ((seed >> 40) as f32 / 16777216.0) - 0.5
                })
                .collect()
        };
        let weights = noise(cols * rows);
        let x = noise(cols * n);
        let q4_type = g::ggml_type_GGML_TYPE_Q4_0;
        let mut q4 = vec![0u8; g::ggml_row_size(q4_type, cols as i64) * rows];
        g::ggml_quantize_chunk(q4_type, weights.as_ptr(), q4.as_mut_ptr().cast(), 0, rows as i64, cols as i64, std::ptr::null());

        let backend = g::ggml_backend_cpu_init();
        g::ggml_backend_cpu_set_n_threads(backend, threads as i32);
        let dev = g::ggml_backend_get_device(backend);
        let reg = g::ggml_backend_dev_backend_reg(dev);
        let get = g::ggml_backend_reg_get_proc_address(reg, c"ggml_backend_dev_get_extra_bufts".as_ptr());
        type Extra = unsafe extern "C" fn(g::ggml_backend_dev_t) -> *mut g::ggml_backend_buffer_type_t;
        let extra = std::mem::transmute::<*mut c_void, Extra>(get)(dev);
        let repack = if std::env::var_os("PLAIN").is_some() || extra.is_null() || (*extra).is_null() { g::ggml_backend_get_default_buffer_type(backend) } else { *extra };
        let ctx = |_| g::ggml_init(g::ggml_init_params { mem_size: g::ggml_tensor_overhead() * 16, mem_buffer: null_mut(), no_alloc: true });
        let (wctx, ictx) = (ctx(()), ctx(()));
        let w = g::ggml_new_tensor_2d(wctx, q4_type, cols as i64, rows as i64);
        let input = g::ggml_new_tensor_2d(ictx, g::ggml_type_GGML_TYPE_F32, cols as i64, n as i64);
        let wbuf = g::ggml_backend_alloc_ctx_tensors_from_buft(wctx, repack);
        g::ggml_backend_tensor_set(w, q4.as_ptr().cast(), 0, q4.len());
        let gctx = g::ggml_init(g::ggml_init_params { mem_size: g::ggml_tensor_overhead() * 8 + g::ggml_graph_overhead(), mem_buffer: null_mut(), no_alloc: true });
        let out = g::ggml_mul_mat(gctx, w, input);
        let graph = g::ggml_new_graph(gctx);
        g::ggml_build_forward_expand(graph, out);
        let ibuf = g::ggml_backend_alloc_ctx_tensors(ictx, backend);
        g::ggml_backend_tensor_set(input, x.as_ptr().cast(), 0, x.len() * 4);
        let galloc = g::ggml_gallocr_new(g::ggml_backend_get_default_buffer_type(backend));
        assert!(g::ggml_gallocr_alloc_graph(galloc, graph));
        let theirs = best(|| {
            g::ggml_backend_graph_compute(backend, graph);
        });
        let mut want = vec![0f32; rows * n];
        g::ggml_backend_tensor_get(out, want.as_mut_ptr().cast(), 0, want.len() * 4);

        let ours = if vector_ai::q4::supported() {
            let m = vector_ai::q4::Matrix::pack(&q4, cols, rows).unwrap();
            let pool = vector_ai::pool::Pool::new(threads);
            let mut got = vec![0f32; rows * n];
            let mut q = vector_ai::q4::Vectors::default();
            let took = best(|| {
                q.set(&x, cols);
                let at = got.as_mut_ptr() as usize;
                let jobs = threads * 4;
                pool.run(jobs, |j| {
                    let tiles = m.tiles() * j / jobs..m.tiles() * (j + 1) / jobs;
                    // SAFETY: each job writes its own rows of `got`.
                    m.mul(&q, tiles, at as *mut f32);
                });
            });
            let worst = want.iter().zip(&got).map(|(a, b)| (a - b).abs()).fold(0f32, f32::max);
            let scale = want.iter().map(|a| a.abs()).fold(0f32, f32::max);
            Some((took, worst / scale))
        } else {
            None
        };
        let ms = |d: Duration| d.as_secs_f64() * 1e3;
        match ours {
            Some((t, off)) => println!("{cols}x{rows} n={n} threads={threads}: ggml {:.3} ms, vector-ai {:.3} ms ({:.2}x), differ {off:.1e}", ms(theirs), ms(t), ms(theirs) / ms(t)),
            None => println!("{cols}x{rows} n={n} threads={threads}: ggml {:.3} ms", ms(theirs)),
        }
        g::ggml_gallocr_free(galloc);
        g::ggml_backend_buffer_free(wbuf);
        g::ggml_backend_buffer_free(ibuf);
        for c in [wctx, ictx, gctx] {
            g::ggml_free(c);
        }
        g::ggml_backend_free(backend);
    }
}
