//! `read img.pgm`: prints each line of recognised text and the time taken.
fn main() {
    let path = std::env::args().nth(1).expect("a binary PGM (P5)");
    let b = std::fs::read(path).unwrap();
    let mut it = b.splitn(4, |&c| c == b'\n');
    it.next();
    let dims = String::from_utf8_lossy(it.next().unwrap()).to_string();
    it.next();
    let px = it.next().unwrap();
    let mut d = dims.split_whitespace().map(|n| n.parse::<usize>().unwrap());
    let (w, h) = (d.next().unwrap(), d.next().unwrap());
    let g = ocr::Gray { w, h, px: px.to_vec() };
    let dir = std::env::var("OCR_MODELS").expect("OCR_MODELS: the folder with the model files");
    let load = |n: &str| ocr::Model::copy(&std::fs::read(format!("{dir}/{n}")).unwrap()).unwrap();
    let eng = ocr::Engine::new(load("vision-det-v2.tgnn"), load("vision-rec-v2.tgnn"));
    let t = std::time::Instant::now();
    let r = eng.recognize(&ocr::ppocr::Rgb::from_gray(&g));
    println!("{}\n{} words in {:?}", r.full_text(), r.words.len(), t.elapsed());
    let mut best = std::time::Duration::MAX;
    for _ in 0..6 {
        let t = std::time::Instant::now();
        eng.recognize(&ocr::ppocr::Rgb::from_gray(&g));
        best = best.min(t.elapsed());
    }
    println!("warm: {best:?}");
}
