use std::io::{Read, Write};

/// `ppm2jxl <in.ppm> <out.jxl> [distance] [threads] [repeats]`: prints size and speed.
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let number = |i: usize, or: f32| args.get(i).map_or(or, |a| a.parse().expect("a number"));
    let mut data = Vec::new();
    std::fs::File::open(&args[0])
        .expect("input")
        .read_to_end(&mut data)
        .expect("read");
    // "P6\n<width> <height>\n255\n"
    let mut fields = Vec::new();
    let mut at = 0;
    while fields.len() < 4 {
        while data[at].is_ascii_whitespace() {
            at += 1;
        }
        let start = at;
        while !data[at].is_ascii_whitespace() {
            at += 1;
        }
        fields.push(
            std::str::from_utf8(&data[start..at])
                .expect("header")
                .to_owned(),
        );
    }
    let (width, height): (u32, u32) = (
        fields[1].parse().expect("width"),
        fields[2].parse().expect("height"),
    );
    let pixels = &data[at + 1..];
    let (distance, threads, repeats) = (
        number(2, 1.2),
        number(3, 4.0) as usize,
        number(4, 1.0) as u32,
    );
    let mut best = f64::MAX;
    let mut out = Vec::new();
    for _ in 0..repeats {
        let start = std::time::Instant::now();
        out = vector_jxl::encode_lossy(pixels, width, height, distance, threads).expect("encode");
        best = best.min(start.elapsed().as_secs_f64());
    }
    std::fs::File::create(&args[1])
        .expect("output")
        .write_all(&out)
        .expect("write");
    let mp = f64::from(width) * f64::from(height) / 1e6;
    println!("{} {:.1} MP/s", out.len(), mp / best);
}
