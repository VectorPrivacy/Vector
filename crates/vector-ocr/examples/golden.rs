//! `golden img.pgm...`: FNV hash of the words and box bits per image, and of raw graph outputs.
use std::time::Instant;
fn fnv(h: &mut u64, b: &[u8]) { for &x in b { *h ^= x as u64; *h = h.wrapping_mul(0x100000001b3); } }
fn leak(path: &str) -> &'static [u8] {
    let b = std::fs::read(path).unwrap();
    let mut w = vec![0u64; b.len().div_ceil(8)];
    unsafe { std::ptr::copy_nonoverlapping(b.as_ptr(), w.as_mut_ptr() as *mut u8, b.len()) };
    let l = w.leak();
    unsafe { std::slice::from_raw_parts(l.as_ptr() as *const u8, b.len()) }
}
fn main() {
    let dir = std::env::var("OCR_MODELS").unwrap();
    let load = |n: &str| ocr::Model::copy(&std::fs::read(format!("{dir}/{n}")).unwrap()).unwrap();
    let eng = ocr::Engine::new(load("vision-det-v2.tgnn"), load("vision-rec-v2.tgnn"));
    let det = ocr::onnx::Graph::load(leak(&format!("{dir}/vision-det-v2.tgnn")));
    let rec = ocr::onnx::Graph::load(leak(&format!("{dir}/vision-rec-v2.tgnn")));
    let mut seed = 12345u64;
    let mut rnd = |n: usize| -> Vec<f32> { (0..n).map(|_| { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((seed >> 40) as f32 / 16777216.0) * 2.0 - 1.0 }).collect() };
    if std::env::var("OCR_ONCE").is_err() { for (g, name, shape) in [(&det, "det", vec![1usize, 3, 256, 320]), (&rec, "rec", vec![1, 3, 48, 320])] {
        let n: usize = shape.iter().product();
        let t = Instant::now();
        let o = g.run(ocr::onnx::Tensor::f32(shape, rnd(n)));
        let mut h = 0xcbf29ce484222325u64;
        for v in o.as_f32() { fnv(&mut h, &v.to_bits().to_le_bytes()); }
        println!("{name} raw {h:016x} {:?}", t.elapsed());
    } }
    let (mut tot, mut cnt) = (0f64, 0);
    for p in std::env::args().skip(1) {
        let b = std::fs::read(&p).unwrap();
        let mut it = b.splitn(4, |&c| c == b'\n');
        it.next();
        let dims = String::from_utf8_lossy(it.next().unwrap()).to_string();
        it.next();
        let px = it.next().unwrap();
        let mut d = dims.split_whitespace().map(|n| n.parse::<usize>().unwrap());
        let (w, h) = (d.next().unwrap(), d.next().unwrap());
        let rgb = ocr::ppocr::Rgb { w, h, px: px.iter().flat_map(|&v| [v, v, v]).collect() };
        let r = eng.recognize(&rgb);
        let mut best = f64::MAX;
        for _ in 0..(if std::env::var("OCR_ONCE").is_ok() {0} else {5}) { let t = Instant::now(); eng.recognize(&rgb); best = best.min(t.elapsed().as_secs_f64()); }
        let mut hh = 0xcbf29ce484222325u64;
        for wd in &r.words {
            fnv(&mut hh, wd.text.as_bytes());
            for v in [wd.rect.x0, wd.rect.y0, wd.rect.x1, wd.rect.y1] { fnv(&mut hh, &v.to_bits().to_le_bytes()); }
            fnv(&mut hh, &wd.line.to_le_bytes()); fnv(&mut hh, &wd.block.to_le_bytes());
        }
        println!("{p} {}x{} words={} hash={hh:016x} warm={:.1}ms", w, h, r.words.len(), best * 1e3);
        tot += best; cnt += 1;
    }
    println!("TOTAL warm {:.1}ms over {cnt}", tot * 1e3);
}
