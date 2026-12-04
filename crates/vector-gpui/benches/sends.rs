//! Compressed photo sends, JPEG q85 repacked as JPEG XL against lossy JPEG XL from the pixels:
//! `cargo bench --features bench --bench sends -- <files>`, best of three encodes each.

use std::time::Instant;

fn best<T>(mut f: impl FnMut() -> T) -> (T, f64) {
    let mut out = f();
    let mut ms = f64::MAX;
    for _ in 0..3 {
        let t = Instant::now();
        out = f();
        ms = ms.min(t.elapsed().as_secs_f64() * 1000.);
    }
    (out, ms)
}

fn main() {
    let files: Vec<String> = std::env::args().skip(1).filter(|a| !a.starts_with("--")).collect();
    let (mut old_total, mut new_total, mut old_ms, mut new_ms) = (0usize, 0usize, 0f64, 0f64);
    for path in &files {
        let bytes = std::fs::read(path).expect("readable file");
        let name = std::path::Path::new(path).file_name().unwrap().to_string_lossy().to_string();
        let Some(img) = vector_gpui::bench::send_fit(&bytes) else {
            println!("{name}: does not decode");
            continue;
        };
        let ((old, old_ext), o) = best(|| vector_gpui::bench::send_encode_jpeg_repack(&img).expect("encodes"));
        let ((new, new_ext), n) = best(|| vector_gpui::bench::send_encode(&img).expect("encodes"));
        println!(
            "{name} {}x{}: {old_ext} {:6} KB {o:7.1} ms -> {new_ext} {:6} KB {n:7.1} ms ({:+.1}%)",
            img.width(),
            img.height(),
            old / 1024,
            new / 1024,
            (new as f64 / old as f64 - 1.) * 100.
        );
        (old_total, new_total, old_ms, new_ms) = (old_total + old, new_total + new, old_ms + o, new_ms + n);
    }
    if files.len() > 1 {
        println!(
            "total: {} KB {old_ms:.0} ms -> {} KB {new_ms:.0} ms ({:+.1}% bytes)",
            old_total / 1024,
            new_total / 1024,
            (new_total as f64 / old_total as f64 - 1.) * 100.
        );
    }
}
