//! Picture decode timings: `cargo bench --features bench --bench pictures -- <files>`, best of
//! several runs each. AVIF files also time their primary AV1 unit alone at 1 to 8 threads.
//! `VT=on` or `VT=off` sends every picture to the media engine on macOS, or none.

use std::time::Instant;

fn best(runs: usize, mut f: impl FnMut()) -> f64 {
    f();
    (0..runs)
        .map(|_| {
            let t = Instant::now();
            f();
            t.elapsed().as_secs_f64() * 1000.
        })
        .fold(f64::MAX, f64::min)
}

fn main() {
    match std::env::var("VT").as_deref() {
        Ok("on") => vector_gpui::bench::set_vt(Some(true)),
        Ok("off") => vector_gpui::bench::set_vt(Some(false)),
        _ => {}
    }
    let files: Vec<String> = std::env::args().skip(1).filter(|a| !a.starts_with("--")).collect();
    for path in files {
        let bytes = std::fs::read(&path).expect("readable file");
        let name = std::path::Path::new(&path).file_name().unwrap().to_string_lossy().to_string();
        let Some(whole) = vector_gpui::bench::heif(&bytes, (16384, 16384)) else {
            println!("{name}: does not decode");
            continue;
        };
        println!("{name} ({}x{}, {} KB)", whole.0, whole.1, bytes.len() / 1024);
        for threads in [1, 2, 4, 8] {
            if vector_gpui::bench::av1_primary(&bytes, threads).is_some() {
                let ms = best(5, || {
                    vector_gpui::bench::av1_primary(&bytes, threads);
                });
                println!("  av1 unit alone, {threads} threads: {ms:8.1} ms");
            }
        }
        for (label, max) in [("whole", (16384, 16384)), ("to 1200", (1200, 1200)), ("to 400", (400, 400))] {
            let ms = best(5, || {
                vector_gpui::bench::heif(&bytes, max);
            });
            println!("  decoded {label:>8}: {ms:8.1} ms");
        }
    }
}
