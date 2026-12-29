//! Call video through a machine's own codecs, then through OpenH264: what comes out, how good, how
//! late and at what cost, with no app needed. `hard` or `soft` runs only the one, and `steps` after
//! it only a screen's rate steps.
//!
//!     cp ../../Cargo.lock .
//!     cargo run --release                                        (Windows; the Mac has its own timing test, in hw/mac.rs)
//!     FFMPEG_DIR=... cargo run --release --features video        (Linux)
//!     cargo build --release --target aarch64-linux-android       (a phone, through adb:)
//!     adb push target/aarch64-linux-android/release/hwcheck $NDK/.../libc++_shared.so /data/local/tmp/
//!     adb shell 'cd /data/local/tmp && LD_LIBRARY_PATH=. ./hwcheck'
//!
//! `HWCHECK_SAVE=<folder>` keeps the encoded streams. `VECTOR_HW_VIDEO=any` takes Android's software codecs too, which is all an emulator has.

#![allow(dead_code)]
#[path = "../../src/headers.rs"]
mod headers;
#[path = "../../src/callvideo/hw/mod.rs"]
mod hw;
#[path = "../../src/callvideo/yuv.rs"]
mod yuv;
/// The app's encoders sit under instant replay, which this has no use for.
#[cfg(windows)]
#[path = "../../src/capture/mf_enc.rs"]
pub mod mf_enc;
#[cfg(all(target_os = "linux", feature = "video"))]
#[path = "../../src/capture/ff_enc.rs"]
pub mod ff_enc;
#[cfg(windows)]
mod capture {
    pub mod replay {
        pub use crate::{Frame, mf_enc};
    }
}
#[cfg(all(target_os = "linux", feature = "video"))]
mod capture {
    pub mod replay {
        pub use crate::ff_enc;
    }
}
#[cfg(windows)]
pub struct Frame {
    pub data: std::sync::Arc<[u8]>,
    pub at_us: u64,
    pub key: bool,
}
#[cfg(windows)]
fn nals(au: &[u8]) -> Vec<&[u8]> {
    headers::annexb(au).collect()
}
/// What the app's worker names for these two.
mod worker {
    pub const MAX_DECODE_PX: usize = 4096 * 2304;
}

use std::time::{Duration, Instant};

use openh264::formats::YUVSource;
use vector_core::calls::h264::{Encoder, Gate, Rate, Sender};
use vector_core::calls::wire::{VIDEO_HEADER_LEN, VideoCodec, VideoHeader, VideoKind};

struct Log;
impl log::Log for Log {
    fn enabled(&self, _: &log::Metadata) -> bool {
        true
    }
    fn log(&self, r: &log::Record) {
        println!("  [{}] {}", r.level(), r.args());
    }
    fn flush(&self) {}
}

/// Codec services call back over binder, which an app has running and a bare program hasn't.
#[cfg(target_os = "android")]
fn binder() {
    unsafe {
        let lib = libc::dlopen(c"libbinder_ndk.so".as_ptr(), libc::RTLD_NOW);
        if lib.is_null() {
            println!("no libbinder_ndk");
            return;
        }
        let max = libc::dlsym(lib, c"ABinderProcess_setThreadPoolMaxThreadCount".as_ptr());
        let start = libc::dlsym(lib, c"ABinderProcess_startThreadPool".as_ptr());
        if max.is_null() || start.is_null() {
            println!("no binder pool calls");
            return;
        }
        std::mem::transmute::<_, extern "C" fn(u32) -> bool>(max)(2);
        std::mem::transmute::<_, extern "C" fn()>(start)();
    }
}
#[cfg(not(target_os = "android"))]
fn binder() {}

#[cfg(unix)]
fn own_cpu() -> f64 {
    unsafe {
        let mut u: libc::rusage = std::mem::zeroed();
        libc::getrusage(libc::RUSAGE_SELF, &mut u);
        let s = |t: libc::timeval| t.tv_sec as f64 * 1e3 + t.tv_usec as f64 / 1e3;
        s(u.ru_utime) + s(u.ru_stime)
    }
}

/// Busy milliseconds of every core, which counts the codec's own process too.
#[cfg(unix)]
fn all_cpu() -> f64 {
    let Ok(s) = std::fs::read_to_string("/proc/stat") else { return 0.0 };
    let n: Vec<f64> = s
        .lines()
        .next()
        .unwrap_or("")
        .split_whitespace()
        .skip(1)
        .filter_map(|v| v.parse().ok())
        .collect();
    if n.len() < 8 {
        return 0.0;
    }
    (n[0] + n[1] + n[2] + n[5] + n[6] + n[7]) * 10.0
}

#[cfg(windows)]
fn times(read: impl FnOnce([*mut windows::Win32::Foundation::FILETIME; 4])) -> [f64; 4] {
    let mut t = [windows::Win32::Foundation::FILETIME::default(); 4];
    let p = t.as_mut_ptr();
    read(std::array::from_fn(|i| p.wrapping_add(i)));
    t.map(|t| ((t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64) as f64 / 1e4)
}

#[cfg(windows)]
fn own_cpu() -> f64 {
    use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
    let t = times(|[a, b, c, d]| unsafe { GetProcessTimes(GetCurrentProcess(), a, b, c, d) }.unwrap());
    t[2] + t[3]
}

/// Kernel time counts the idle time in it.
#[cfg(windows)]
fn all_cpu() -> f64 {
    let t = times(|[idle, kernel, user, _]| unsafe { windows::Win32::System::Threading::GetSystemTimes(Some(idle), Some(kernel), Some(user)) }.unwrap());
    t[1] + t[2] - t[0]
}

fn picture(w: usize, h: usize, t: usize) -> Vec<u8> {
    let mut p = Vec::with_capacity(w * h * 3 / 2);
    for y in 0..h {
        for x in 0..w {
            let (cx, cy) = (x + t * 4, y + t);
            let tex = ((cx * 7) ^ (cy * 5)) & 15;
            p.push((40 + (cx / 5 + cy / 3) % 160 + tex) as u8);
        }
    }
    for plane in 0..2 {
        for y in 0..h / 2 {
            for x in 0..w / 2 {
                p.push((70 + plane * 40 + ((x + t * 2) / 4 + y / 4) % 60) as u8);
            }
        }
    }
    p
}

fn psnr(a: impl Iterator<Item = u8>, b: impl Iterator<Item = u8>) -> f64 {
    let (s, n) = a
        .zip(b)
        .fold((0f64, 0f64), |(s, n), (a, b)| (s + (a as f64 - b as f64).powi(2), n + 1.0));
    10.0 * (255.0f64 * 255.0 / (s / n).max(1e-9)).log10()
}

fn mid(v: &mut [f64], q: f64) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(f64::total_cmp);
    v[((v.len() - 1) as f64 * q) as usize]
}

fn idle() -> f64 {
    let a = all_cpu();
    std::thread::sleep(Duration::from_secs(1));
    all_cpu() - a
}

fn encode((w, h): (usize, usize), kbps: u32, n: usize, hard: bool) {
    let pics: Vec<_> = (0..n).map(|t| picture(w, h, t)).collect();
    let base = idle();
    let mut s = Sender::new(VideoKind::Camera);
    s.set_rate(Rate {
        kbps,
        width: w as u32,
        height: h as u32,
        fps: 30,
    });
    s.start(30, kbps);
    let gate = Gate {
        codec: Some(VideoCodec::H264),
        paused: false,
        held: false,
    };
    let mut start = 0u64;
    // OpenH264 carries the first pictures while the hardware opens: those aren't what is measured.
    if hard {
        let (from, mut held, mut t) = (Instant::now(), 0f64, 0u64);
        while !s.on_hardware() && t < 90 {
            let b = Instant::now();
            s.frame(&pics[t as usize % 30], w, h, from.elapsed().as_micros() as u64, gate);
            held = held.max(b.elapsed().as_secs_f64() * 1e3);
            t += 1;
            std::thread::sleep(Duration::from_millis(33));
        }
        println!("  {w}x{h} hardware {} after {:.0} ms, longest hold {held:.1} ms", if s.on_hardware() { "ready" } else { "NEVER ready" }, from.elapsed().as_secs_f64() * 1e3);
        if s.on_hardware() {
            while s.waiting() && from.elapsed() < Duration::from_secs(4) {
                s.poll();
                std::thread::sleep(Duration::from_millis(2));
            }
        }
        s.want_key();
        // A stream's times run on: a jump upsets an encoder's rate control.
        start = from.elapsed().as_micros() as u64;
    }
    let (mut sent, mut late) = (Vec::new(), Vec::new());
    let (own, all, t0) = (own_cpu(), all_cpu(), Instant::now());
    let mut blocked = 0f64;
    for (t, pic) in pics.iter().enumerate() {
        let at = t0 + Duration::from_micros(t as u64 * 33_333);
        while Instant::now() < at {
            if s.waiting() {
                while let Some(f) = s.poll() {
                    sent.push(f);
                    late.push(
                        (t0.elapsed().as_micros() as u64 - (VideoHeader::parse(&sent.last().unwrap()[1..]).unwrap().ts_us - start)) as f64 / 1e3,
                    );
                }
            }
            std::thread::sleep(Duration::from_millis(3).min(at.saturating_duration_since(Instant::now())));
        }
        if t == n / 2 {
            s.set_rate(Rate {
                kbps: kbps / 2,
                width: w as u32,
                height: h as u32,
                fps: 30,
            });
        }
        if t == n * 3 / 4 {
            s.want_key();
        }
        let b = Instant::now();
        let got = s.frame(pic, w, h, start + t as u64 * 33_333, gate);
        blocked = blocked.max(b.elapsed().as_secs_f64() * 1e3);
        if let Some(f) = got {
            late.push((t0.elapsed().as_micros() as f64 - (VideoHeader::parse(&f[1..]).unwrap().ts_us - start) as f64) / 1e3);
            sent.push(f);
        }
    }
    let until = Instant::now() + Duration::from_millis(300);
    while s.waiting() && Instant::now() < until {
        if let Some(f) = s.poll() {
            sent.push(f);
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    let secs = t0.elapsed().as_secs_f64();
    let (own, all) = ((own_cpu() - own) / n as f64, (all_cpu() - all - base * secs) / n as f64);
    // The generated picture's stream, for a look at what an encoder really makes.
    if let Some(dir) = std::env::var_os("HWCHECK_SAVE") {
        let name = format!("{}-{w}x{h}.h264", if hard { "hard" } else { "soft" });
        let all: Vec<u8> = sent.iter().flat_map(|f| &f[1 + VIDEO_HEADER_LEN..]).copied().collect();
        if let Err(e) = std::fs::write(std::path::Path::new(&dir).join(name), all) {
            println!("  not saved: {e}");
        }
    }
    if let Some(sps) = sent.first().and_then(|f| headers::annexb(&f[1 + VIDEO_HEADER_LEN..]).find(|n| n[0] & 0x1F == 7)) {
        println!("  {w}x{h} profile {} level {}", sps[1], sps[3]);
    }
    let mut dec = openh264::decoder::Decoder::new().unwrap();
    let mut sizes = vec![".".to_string(); n];
    let (mut q, mut keys, mut bytes) = (Vec::new(), Vec::new(), [0usize; 2]);
    for f in &sent {
        let hd = VideoHeader::parse(&f[1..]).unwrap();
        let t = ((hd.ts_us - start) as usize + 10) / 33_333;
        sizes[t] = format!("{}{}", f.len() / 100, if hd.is_key() { "k" } else { "" });
        bytes[usize::from(t >= n / 2)] += f.len();
        if hd.is_key() {
            keys.push((t, f.len()));
        }
        match dec.decode(&f[1 + VIDEO_HEADER_LEN..]) {
            Ok(Some(p)) if p.dimensions() == (w, h) => q.push(psnr(
                p.y().chunks(p.strides().0).take(h).flat_map(|r| r[..w].iter().copied()),
                pics[t][..w * h].iter().copied(),
            )),
            Ok(Some(p)) => println!("  frame {t}: came out {:?}", p.dimensions()),
            Ok(None) => println!("  frame {t}: nothing out"),
            Err(e) => println!("  frame {t}: {e}"),
        }
    }
    if hard {
        println!("  {} {} sent; hundreds of bytes a picture: {}", if s.on_hardware() { "still in hardware," } else { "LEFT HARDWARE," }, sent.len(), sizes.join(" "));
    }
    let half = n as f64 / 60.0;
    println!(
        "ENC {w}x{h} sent {}/{n} keys {keys:?} kbps {:.0}->{:.0} (asked {kbps}->{}) psnr min {:.1} med {:.1} | late med {:.1} p95 {:.1} ms, longest hold {blocked:.1} ms | own cpu {own:.2} ms, whole machine {all:.2} ms a frame",
        sent.len(),
        bytes[0] as f64 * 8.0 / 1e3 / half,
        bytes[1] as f64 * 8.0 / 1e3 / half,
        kbps / 2,
        mid(&mut q, 0.0),
        mid(&mut q, 0.5),
        mid(&mut late, 0.5),
        mid(&mut late, 0.95)
    );
}

/// A screen's rate steps on the running encoder, in real time: what each comes to, how it looks,
/// and what broke its flow. The picture jumps as each begins, as a screen does when a window opens.
fn steps((w, h): (usize, usize)) {
    let pics: Vec<_> = (0..60).map(|t| picture(w, h, t)).collect();
    let (gate, mut s) = (Gate { codec: Some(VideoCodec::H264), paused: false, held: false }, Sender::new(VideoKind::Screen));
    let rate = |kbps, fps| Rate { kbps, width: 0, height: 0, fps };
    s.start(15, 1500);
    let zero = Instant::now();
    let now = || zero.elapsed().as_micros() as u64;
    for pic in &pics {
        if s.on_hardware() {
            break;
        }
        s.frame(pic, w, h, now(), gate);
        std::thread::sleep(Duration::from_millis(50));
    }
    let mut dec = openh264::decoder::Decoder::new().unwrap();
    for (kbps, fps, secs) in [(1500, 15, 4), (600, 8, 6), (2500, 30, 4), (6000, 60, 4)] {
        s.set_rate(rate(kbps, fps));
        let gap = 1_000_000 / u64::from(fps);
        let (from, n) = (now(), u64::from(fps) * secs);
        let (mut out, mut taken) = (Vec::new(), std::collections::HashMap::new());
        let mut i = 0;
        while i < n {
            while now() < from + i * gap {
                out.extend(s.poll());
                std::thread::sleep(Duration::from_millis(1));
            }
            let ts = now();
            taken.insert(ts, i as usize % pics.len());
            out.extend(s.frame(&pics[i as usize % pics.len()], w, h, ts, gate));
            // What came while the last was at the encoder is gone, as a capture would be.
            i = (i + 1).max((now() - from) / gap);
        }
        std::thread::sleep(Duration::from_millis(100));
        while let Some(f) = s.poll() {
            out.push(f);
        }
        let (mut q, mut sizes, mut keys, mut undecoded) = (Vec::new(), Vec::new(), 0, 0);
        for f in &out {
            let hd = VideoHeader::parse(&f[1..]).unwrap();
            keys += usize::from(hd.is_key());
            let Ok(Some(p)) = dec.decode(&f[1 + VIDEO_HEADER_LEN..]) else {
                undecoded += 1;
                continue;
            };
            if sizes.last() != Some(&p.dimensions()) {
                sizes.push(p.dimensions());
            }
            if let Some(&t) = taken.get(&hd.ts_us).filter(|_| p.dimensions() == (w, h)) {
                q.push(psnr(p.y().chunks(p.strides().0).take(h).flat_map(|r| r[..w].iter().copied()), pics[t][..w * h].iter().copied()));
            }
        }
        let bytes: usize = out.iter().map(Vec::len).sum();
        println!(
            "STEP {w}x{h} asked {kbps} kbps at {fps}: {:.0} kbps, {}/{n} pictures, psnr med {:.1}, {keys} keys, {undecoded} undecoded, sizes {sizes:?}{}",
            bytes as f64 * 8.0 / 1e3 / secs as f64,
            out.len(),
            mid(&mut q, 0.5),
            if s.on_hardware() { ", in hardware" } else { "" }
        );
        println!("  hundreds of bytes a picture: {}", out.iter().map(|f| (f.len() / 100).to_string()).collect::<Vec<_>>().join(" "));
    }
}

fn decode((w, h): (usize, usize), kbps: u32, n: usize, hard: bool) {
    let mut enc = Encoder::new(VideoKind::Camera, (w, h), kbps, 30).unwrap();
    let mut aus = Vec::new();
    for t in 0..n {
        let mut au = Vec::new();
        if t == n / 2 {
            enc.force_key();
        }
        if enc.encode(&picture(w, h, t), t as u64 * 33_333, &mut au).unwrap().is_some() {
            aus.push((t, au));
        }
    }
    let base = idle();
    let mut soft = openh264::decoder::Decoder::new().unwrap();
    let mut chip = if hard {
        match hw::Chip::open(&aus[0].1) {
            Some(c) => Some(c),
            None => {
                println!("DEC {w}x{h}: no hardware");
                return;
            }
        }
    } else {
        None
    };
    let mut shown: Vec<(u64, Vec<u8>)> = Vec::new();
    let mut late = Vec::new();
    let (own, all, t0) = (own_cpu(), all_cpu(), Instant::now());
    let now = || t0.elapsed().as_micros() as u64;
    let mut blocked = 0f64;
    let mut count = 0;
    let keep = [5usize, n / 2, n - 5];
    let mut show = |ts: u64, bgra: Vec<u8>, late: &mut Vec<f64>| {
        late.push((now() as f64 - ts as f64) / 1e3);
        count += 1;
        if keep.contains(&((ts as usize + 10) / 33_333)) {
            shown.push((ts, bgra));
        }
    };
    'all: for (i, (t, au)) in aus.iter().enumerate() {
        let at = t0 + Duration::from_micros(*t as u64 * 33_333);
        while Instant::now() < at {
            if let Some(c) = chip.as_mut().filter(|c| c.waiting()) {
                match c.newest(now()) {
                    Ok(Some(p)) => show(p.ts_us, p.bgra, &mut late),
                    Ok(None) => {}
                    Err(e) => {
                        println!("DEC {w}x{h} frame {i}: {e}");
                        break 'all;
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(3).min(at.saturating_duration_since(Instant::now())));
        }
        let ts = *t as u64 * 33_333;
        let b = Instant::now();
        match chip.as_mut() {
            Some(c) => {
                if let Err(e) = c.push(au, ts, i == 0 || *t == n / 2, now()) {
                    println!("DEC {w}x{h} frame {i}: {e}");
                    break 'all;
                }
            }
            None => {
                let p = soft.decode(au).unwrap().unwrap();
                let (ys, cs, _) = p.strides();
                let bgra = yuv::to_bgra(p.y(), p.u(), p.v(), (ys, cs), w, h);
                show(ts, bgra, &mut late);
            }
        }
        blocked = blocked.max(b.elapsed().as_secs_f64() * 1e3);
    }
    let until = Instant::now() + Duration::from_millis(300);
    while let Some(c) = chip.as_mut().filter(|c| c.waiting() && Instant::now() < until) {
        if let Ok(Some(p)) = c.newest(now()) {
            show(p.ts_us, p.bgra, &mut late);
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    let secs = t0.elapsed().as_secs_f64();
    let (own, all) = (
        (own_cpu() - own) / aus.len() as f64,
        (all_cpu() - all - base * secs) / aus.len() as f64,
    );
    // What OpenH264 makes of the same bytes.
    let mut soft = openh264::decoder::Decoder::new().unwrap();
    let mut q = Vec::new();
    for (t, au) in &aus {
        let p = soft.decode(au).unwrap().unwrap();
        if let Some((_, got)) = shown.iter().find(|(ts, _)| *ts == *t as u64 * 33_333) {
            let (ys, cs, _) = p.strides();
            q.push(psnr(
                yuv::to_bgra(p.y(), p.u(), p.v(), (ys, cs), w, h).into_iter(),
                got.iter().copied(),
            ));
        }
    }
    println!(
        "DEC {w}x{h} shown {count}/{} vs OpenH264 {:.1} dB over {} | late med {:.1} p95 {:.1} ms, longest hold {blocked:.1} ms | own cpu {own:.2} ms, whole machine {all:.2} ms a frame",
        aus.len(),
        mid(&mut q, 0.0),
        q.len(),
        mid(&mut late, 0.5),
        mid(&mut late, 0.95)
    );
}

/// An overlay recording's encoder, which on Linux is this app's own to open.
#[cfg(all(target_os = "linux", feature = "video"))]
fn record((w, h): (usize, usize), kbps: u32, fps: u32, n: usize) {
    let pics: Vec<_> = (0..n).map(|t| picture(w, h, t)).collect();
    let from = Instant::now();
    let Some(mut e) = capture::replay::ff_enc::Encoder::new((w, h), kbps, fps, Some(2.)) else {
        println!("REC {w}x{h}: no hardware");
        return;
    };
    let (open, mut out, mut slowest) = (from.elapsed(), Vec::new(), 0f64);
    let (own, t0) = (own_cpu(), Instant::now());
    for (t, pic) in pics.iter().enumerate() {
        let b = Instant::now();
        let us = t as u64 * 1_000_000 / u64::from(fps);
        if e.push(pic, us, t % (2 * fps as usize) == 0).is_none() {
            println!("REC {w}x{h}: failed at picture {t}");
            return;
        }
        while let Some(Some(f)) = e.pull() {
            out.push(f);
        }
        slowest = slowest.max(b.elapsed().as_secs_f64() * 1e3);
        std::thread::sleep((t0 + Duration::from_micros(us)).saturating_duration_since(Instant::now()));
    }
    let own = (own_cpu() - own) / n as f64;
    let mut dec = openh264::decoder::Decoder::new().unwrap();
    let mut q = Vec::new();
    for f in &out {
        let t = ((f.ts_us * u64::from(fps) + 500_000) / 1_000_000) as usize;
        match dec.decode(&f.au) {
            Ok(Some(p)) => q.push(psnr(p.y().chunks(p.strides().0).take(h).flat_map(|r| r[..w].iter().copied()), pics[t][..w * h].iter().copied())),
            Ok(None) => println!("  picture {t}: nothing out"),
            Err(e) => println!("  picture {t}: {e}"),
        }
    }
    let bytes: usize = out.iter().map(|f| f.au.len()).sum();
    println!(
        "REC {w}x{h} at {fps} made {}/{n}, {} keys, {:.0} kbps (asked {kbps}), psnr min {:.1} med {:.1} | opened in {:.0} ms, slowest picture {slowest:.1} ms, own cpu {own:.2} ms a frame",
        out.len(),
        out.iter().filter(|f| f.key).count(),
        bytes as f64 * 8.0 / 1e3 / (n as f64 / f64::from(fps)),
        mid(&mut q, 0.0),
        mid(&mut q, 0.5),
        open.as_secs_f64() * 1e3
    );
}

fn main() {
    let Some(mode) = std::env::args().nth(1) else { return both() };
    static LOG: Log = Log;
    log::set_logger(&LOG).unwrap();
    log::set_max_level(log::LevelFilter::Info);
    let hard = mode != "soft";
    println!("== {}", if hard { "hardware first" } else { "OpenH264" });
    binder();
    if hard {
        hw::register();
    }
    if std::env::args().nth(2).as_deref() == Some("steps") {
        return steps((1904, 1072));
    }
    for (size, kbps) in [((640, 352), 800), ((352, 640), 800), ((1280, 720), 2000), ((1904, 1072), 4000)] {
        encode(size, kbps, 120, hard);
    }
    steps((1904, 1072));
    for (size, kbps) in [((640, 360), 800), ((360, 640), 800), ((1280, 720), 2000), ((1920, 1080), 4000)] {
        decode(size, kbps, 120, hard);
    }
    #[cfg(all(target_os = "linux", feature = "video"))]
    if hard {
        record((1280, 720), 5000, 30, 120);
        record((1920, 1080), 12000, 60, 240);
    }
}

/// The hardware, then OpenH264 beside it, each in a process of its own.
fn both() {
    let me = std::env::current_exe().unwrap();
    for mode in ["hard", "soft"] {
        let _ = std::process::Command::new(&me).arg(mode).status();
    }
    // Opened with a double click, its window goes as soon as it ends.
    if cfg!(windows) {
        println!("Done. Copy the text above, then press Enter to close.");
        let _ = std::io::stdin().read_line(&mut String::new());
    }
}
