//! Times the fast lossy mode on a PPM: `lossyfast <in.ppm> <out.jxl> [distance] [threads] [repeats]`.

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let data = std::fs::read(&a[1]).expect("readable");
    let mut at = 0;
    let fields: Vec<String> = (0..4)
        .map(|_| {
            while data[at].is_ascii_whitespace() {
                at += 1;
            }
            let start = at;
            while !data[at].is_ascii_whitespace() {
                at += 1;
            }
            String::from_utf8_lossy(&data[start..at]).into_owned()
        })
        .collect();
    let (w, h): (u32, u32) = (fields[1].parse().unwrap(), fields[2].parse().unwrap());
    let pixels = &data[at + 1..];
    let distance = a.get(3).map_or(1.0, |t| t.parse().unwrap());
    let threads = a.get(4).map_or(1, |t| t.parse().unwrap());
    let repeats: u32 = a.get(5).map_or(1, |t| t.parse().unwrap());
    let mut best = f64::MAX;
    let mut out = Vec::new();
    for _ in 0..repeats {
        let start = std::time::Instant::now();
        out = vector_jxl::encode_lossy_fast(pixels, w, h, distance, threads).expect("encodes");
        best = best.min(start.elapsed().as_secs_f64());
    }
    println!(
        "{:.1} ms {:.0} MP/s {} bytes",
        best * 1000.0,
        f64::from(w) * f64::from(h) / 1e6 / best,
        out.len()
    );
    std::fs::write(&a[2], out).expect("writable");
}
