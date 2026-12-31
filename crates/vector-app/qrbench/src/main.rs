//! `qrbench [frames]`: what one scanner frame costs, at the size the camera delivers.

#[allow(dead_code)]
#[path = "../../src/qrdecode.rs"]
mod qrdecode;
#[allow(dead_code)]
#[path = "../../src/qrlock.rs"]
mod qrlock;
#[allow(dead_code)]
#[path = "../../src/qrread.rs"]
mod qrread;

use std::time::Instant;

const W: usize = 1280;
const H: usize = 720;

struct Rng(u32);
impl Rng {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }
}

/// A code turned a little, with sensor grain. `dim` needs a repair to read.
fn frame(text: Option<&str>, dim: bool, k: usize, rng: &mut Rng) -> Vec<u8> {
    let qr = text.map(|t| qrcodegen::QrCode::encode_text(t, qrcodegen::QrCodeEcc::Quartile).unwrap());
    let (sin, cos) = ((k % 9) as f32 * 0.02 - 0.08).sin_cos();
    let side = 500.0;
    let mut out = Vec::with_capacity(W * H);
    for y in 0..H {
        for x in 0..W {
            let (dx, dy) = (x as f32 - W as f32 / 2.0, y as f32 - H as f32 / 2.0);
            let (u, v) = ((dx * cos + dy * sin) / side + 0.5, (dy * cos - dx * sin) / side + 0.5);
            let mut level = 45 + ((x / 97 + y / 61 + k) % 4) as u32 * 30;
            if let Some(qr) = &qr
                && (-0.06..1.06).contains(&u)
                && (-0.06..1.06).contains(&v)
            {
                let n = qr.size() as f32;
                let dark = (0.0..1.0).contains(&u) && (0.0..1.0).contains(&v) && qr.get_module((u * n) as i32, (v * n) as i32);
                level = if dark { 20 } else { 230 };
            }
            level = if dim { level / 11 + rng.next() % 9 } else { (level + rng.next() % 13).saturating_sub(6).min(255) };
            out.push(level as u8);
        }
    }
    out
}

fn report(name: &str, mut ms: Vec<f64>, read: usize) {
    ms.sort_by(f64::total_cmp);
    let at = |q: f64| ms[((ms.len() - 1) as f64 * q) as usize];
    println!("{name:<22} p50 {:7.1} ms  p95 {:7.1} ms  worst {:7.1} ms  read {read}/{}", at(0.5), at(0.95), at(1.0), ms.len());
}

fn main() {
    let frames = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(300);
    let transfer = "Vector transfer code: 7-orbit-lemon-stage";
    // As long as a signer pairing link, the densest code Vector shows.
    let signer = format!("nostrconnect://{}", "a7f3".repeat(163));
    let cases = [
        ("transfer code", Some(transfer), false),
        ("signer code", Some(signer.as_str()), false),
        ("transfer code, dim", Some(transfer), true),
        ("signer code, dim", Some(signer.as_str()), true),
        ("no code", None, false),
        ("no code, dim", None, true),
    ];
    for (name, text, dim) in cases {
        let mut rng = Rng(0x2545_f491);
        let set: Vec<Vec<u8>> = (0..9).map(|k| frame(text, dim, k, &mut rng)).collect();
        // One reader across frames, as the scanner holds it, so the repairs take their turns.
        let mut reader = qrread::Reader::default();
        let mut ms = Vec::with_capacity(frames);
        let mut read = 0;
        for i in 0..frames {
            let start = Instant::now();
            read += reader.read(&set[i % set.len()], W, H).is_some() as usize;
            ms.push(start.elapsed().as_secs_f64() * 1000.0);
            // The app offers a frame every 100 ms at most: the rest after a slow one needs real time.
            std::thread::sleep(std::time::Duration::from_millis(100).saturating_sub(start.elapsed()));
        }
        let busy = ms.iter().sum::<f64>() / ms.iter().map(|m| m.max(100.0)).sum::<f64>();
        println!("{name:<22} one core {:.0}% busy", busy * 100.0);
        report(name, ms, read);
    }
}
