//! Compares app-payload packers: size, pack time and unpack time (best of 3).
use std::io::{Read, Write};
use std::time::Instant;

fn best<T>(mut f: impl FnMut() -> T) -> (T, f64) {
    let mut out = None;
    let mut t = f64::MAX;
    for _ in 0..3 {
        let s = Instant::now();
        let v = f();
        t = t.min(s.elapsed().as_secs_f64());
        out = Some(v);
    }
    (out.unwrap(), t)
}

fn zstd_pack(exe: &[u8], level: i32, window_log: Option<u32>) -> Vec<u8> {
    let mut c = zstd::bulk::Compressor::new(level).unwrap();
    if let Some(w) = window_log {
        c.set_parameter(zstd::zstd_safe::CParameter::WindowLog(w)).unwrap();
        c.set_parameter(zstd::zstd_safe::CParameter::EnableLongDistanceMatching(true)).unwrap();
    }
    c.compress(exe).unwrap()
}

fn zstd_unpack(packed: &[u8], len: usize, window_log: Option<u32>) -> Vec<u8> {
    let mut d = zstd::bulk::Decompressor::new().unwrap();
    if let Some(w) = window_log {
        d.set_parameter(zstd::zstd_safe::DParameter::WindowLogMax(w)).unwrap();
    }
    d.decompress(packed, len).unwrap()
}

fn xz_filters(bcj: bool, extreme: bool, dict_mb: u32) -> xz2::stream::Filters {
    let mut opts = xz2::stream::LzmaOptions::new_preset(9 | if extreme { 0x8000_0000 } else { 0 }).unwrap();
    opts.dict_size(dict_mb << 20);
    let mut f = xz2::stream::Filters::new();
    if bcj {
        f.x86();
    }
    f.lzma2(&opts);
    f
}

fn xz_pack(exe: &[u8], bcj: bool, extreme: bool, dict_mb: u32) -> Vec<u8> {
    let stream = xz2::stream::Stream::new_stream_encoder(&xz_filters(bcj, extreme, dict_mb), xz2::stream::Check::None).unwrap();
    let mut e = xz2::write::XzEncoder::new_stream(Vec::new(), stream);
    e.write_all(exe).unwrap();
    e.finish().unwrap()
}

fn xz_unpack(packed: &[u8], len: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(len);
    xz2::read::XzDecoder::new(packed).read_to_end(&mut out).unwrap();
    out
}

fn brotli_pack(exe: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let params = brotli::enc::BrotliEncoderParams { quality: 11, lgwin: 24, large_window: true, ..Default::default() };
    brotli::BrotliCompress(&mut &exe[..], &mut out, &params).unwrap();
    out
}

fn brotli_unpack(packed: &[u8], len: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(len);
    brotli::BrotliDecompress(&mut &packed[..], &mut out).unwrap();
    out
}

fn main() {
    let path = std::env::args().nth(1).expect("usage: packbench <exe> [only]");
    let only = std::env::args().nth(2);
    let exe = std::fs::read(&path).unwrap();
    let n = exe.len();
    println!("{path}: {n} bytes");
    println!("{:<28} {:>12} {:>7} {:>9} {:>9}", "method", "bytes", "ratio", "pack s", "unpack s");
    let row = |name: &str, pack: &dyn Fn() -> Vec<u8>, unpack: &dyn Fn(&[u8]) -> Vec<u8>| {
        if only.as_deref().is_some_and(|o| !name.contains(o)) {
            return;
        }
        let s = Instant::now();
        let packed = pack();
        let pt = s.elapsed().as_secs_f64();
        let (back, ut) = best(|| unpack(&packed));
        assert!(back == exe, "{name}: round trip differs");
        println!("{:<28} {:>12} {:>6.2}% {:>9.1} {:>9.2}", name, packed.len(), packed.len() as f64 * 100. / n as f64, pt, ut);
    };
    row("zstd 19", &|| zstd_pack(&exe, 19, None), &|p| zstd_unpack(p, n, None));
    row("zstd 22", &|| zstd_pack(&exe, 22, None), &|p| zstd_unpack(p, n, None));
    row("zstd 22 long w27", &|| zstd_pack(&exe, 22, Some(27)), &|p| zstd_unpack(p, n, Some(27)));
    row("zstd 22 long w30", &|| zstd_pack(&exe, 22, Some(30)), &|p| zstd_unpack(p, n, Some(30)));
    row("xz 9", &|| xz_pack(&exe, false, false, 64), &|p| xz_unpack(p, n));
    row("xz 9e", &|| xz_pack(&exe, false, true, 64), &|p| xz_unpack(p, n));
    row("xz 9e + x86 bcj d64", &|| xz_pack(&exe, true, true, 64), &|p| xz_unpack(p, n));
    row("xz 9e + x86 bcj d256", &|| xz_pack(&exe, true, true, 256), &|p| xz_unpack(p, n));
    row("brotli 11 w24", &|| brotli_pack(&exe), &|p| brotli_unpack(p, n));
}
