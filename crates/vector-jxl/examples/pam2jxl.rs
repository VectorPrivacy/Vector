//! Encodes a PPM (P6) or PAM (P7) file: `pam2jxl <in> <out> [threads] [repeats]`.

use vector_jxl::{Layout, encode_lossless};

fn parse(data: &[u8]) -> Option<(u32, u32, Layout, &[u8])> {
    let text = |a: &[u8]| std::str::from_utf8(a).ok().map(str::to_owned);
    let mut lines = data.split(|&b| b == b'\n');
    let magic = lines.next()?;
    let mut used = magic.len() + 1;
    let (mut w, mut h, mut depth) = (0, 0, 3);
    if magic == b"P7" {
        for line in lines {
            used += line.len() + 1;
            let line = text(line)?;
            let mut words = line.split_whitespace();
            match (words.next(), words.next()) {
                (Some("WIDTH"), Some(v)) => w = v.parse().ok()?,
                (Some("HEIGHT"), Some(v)) => h = v.parse().ok()?,
                (Some("DEPTH"), Some(v)) => depth = v.parse().ok()?,
                (Some("ENDHDR"), _) => break,
                _ => {}
            }
        }
    } else {
        let size = lines.next()?;
        let max = lines.next()?;
        used += size.len() + max.len() + 2;
        let size = text(size)?;
        let mut words = size.split_whitespace();
        (w, h) = (words.next()?.parse().ok()?, words.next()?.parse().ok()?);
    }
    let layout = match depth {
        3 => Layout::Rgb,
        4 => Layout::Rgba,
        _ => return None,
    };
    Some((w, h, layout, data.get(used..)?))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let [_, input, output, rest @ ..] = args.as_slice() else {
        eprintln!("usage: pam2jxl <in.ppm|in.pam> <out.jxl> [threads] [repeats]");
        std::process::exit(2);
    };
    let number = |i: usize, or: usize| rest.get(i).and_then(|v| v.parse().ok()).unwrap_or(or);
    let data = std::fs::read(input).expect("reads");
    let (w, h, layout, pixels) = parse(&data).expect("an 8-bit PPM or PAM");
    let (threads, repeats) = (number(0, 1), number(1, 1));
    let mut best = f64::MAX;
    let mut out = Vec::new();
    for _ in 0..repeats.max(1) {
        let began = std::time::Instant::now();
        out = encode_lossless(pixels, w, h, layout, threads).expect("encodes");
        best = best.min(began.elapsed().as_secs_f64());
    }
    println!(
        "{} {:.1} MP/s",
        out.len(),
        f64::from(w) * f64::from(h) / best / 1e6
    );
    std::fs::write(output, out).expect("writes");
}
