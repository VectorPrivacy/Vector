//! Bulk emoji import's picture work: what to take in, what to call it, and how each one is
//! squared. Everything here is pure and runs off the main thread.

use std::collections::HashSet;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use image::{Rgba, RgbaImage, imageops};
use vector_core::image_crop::CropRect;

use crate::backend::packs::IMPORT_EXTS;

/// Files one import looks at; far past any pack's cap, and a bound on a mistaken folder.
pub const MAX_FILES: usize = 400;
const MAX_DEPTH: usize = 3;
/// A zip from a stranger: its own size, its entry count, and what its pictures unpack to.
const MAX_ZIP: u64 = 200 * 1024 * 1024;
const MAX_ENTRIES: usize = 4000;
const MAX_UNPACKED: u64 = 512 * 1024 * 1024;
/// A canvas past this is refused rather than decoded frame by frame.
const MAX_PIXELS: u64 = 5000 * 5000;
const MAX_FRAMES: usize = 600;
/// The widest a re-drawn emoji is kept: what a static one uploads at.
const OUT_SIDE: u32 = 256;
/// Alpha at or under this is empty space.
const CLEAR: u8 = 8;
/// How far a channel may stray from an opaque background and still be it.
const NEAR: u8 = 16;
/// Content this much longer one way than the other looks small once squared.
const WIDE: f32 = 2.2;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// Empty edges trimmed, the drawing centred.
    Fill,
    /// The whole canvas, padded square.
    Keep,
}

impl Mode {
    pub fn index(self) -> usize {
        match self {
            Mode::Fill => 0,
            Mode::Keep => 1,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Analysis {
    pub size: (u32, u32),
    /// Where anything is drawn, across every frame: left, top, right, bottom (exclusive).
    pub content: (u32, u32, u32, u32),
    /// The opaque colour the four corners share, if they do.
    pub background: Option<Rgba<u8>>,
    pub frames: usize,
    /// Few colours: scaled without smoothing.
    pub flat: bool,
}

impl Analysis {
    pub fn wide(&self, mode: Mode) -> bool {
        let (w, h) = match mode {
            Mode::Fill => (self.content.2 - self.content.0, self.content.3 - self.content.1),
            Mode::Keep => self.size,
        };
        w.max(h) as f32 >= w.min(h).max(1) as f32 * WIDE
    }
}

/// Every frame composited whole, stills turned upright.
fn each_frame(bytes: &[u8], mut f: impl FnMut(&RgbaImage, u32)) -> Option<()> {
    if bytes.starts_with(b"GIF8") || crate::crop::is_apng(bytes) {
        return crate::media::each_frame(bytes, f);
    }
    if vector_core::crypto::mime_from_magic_bytes(bytes) == "image/webp" {
        for (img, ms) in crate::crop::decode_webp_frames(bytes).ok()? {
            f(&img, ms);
        }
        return Some(());
    }
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().ok()?;
    reader.limits(vector_core::crypto::bounded_image_limits());
    let mut decoder = reader.into_decoder().ok()?;
    let turn = image::ImageDecoder::orientation(&mut decoder).ok();
    let mut img = image::DynamicImage::from_decoder(decoder).ok()?;
    if let Some(turn) = turn {
        img.apply_orientation(turn);
    }
    f(&img.into_rgba8(), 0);
    Some(())
}

fn near(a: &Rgba<u8>, b: &Rgba<u8>) -> bool {
    a.0.iter().zip(b.0).all(|(&a, b)| a.abs_diff(b) <= NEAR)
}

fn background(img: &RgbaImage) -> Option<Rgba<u8>> {
    let (w, h) = img.dimensions();
    let first = *img.get_pixel(0, 0);
    let corners = [(w - 1, 0), (0, h - 1), (w - 1, h - 1)];
    (first[3] >= 250 && corners.iter().all(|&(x, y)| near(img.get_pixel(x, y), &first))).then_some(first)
}

pub fn analyse(bytes: &[u8]) -> Result<Analysis, Refused> {
    let (w, h) = crate::backend::packs::dims(bytes).ok_or(Refused::Unreadable)?;
    if w == 0 || h == 0 {
        return Err(Refused::Unreadable);
    }
    if u64::from(w) * u64::from(h) > MAX_PIXELS {
        return Err(Refused::TooLarge);
    }
    let mut size = (0, 0);
    let mut bg = None;
    let mut frames = 0;
    let mut flat = false;
    let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
    each_frame(bytes, |img, _| {
        frames += 1;
        if frames > MAX_FRAMES {
            return;
        }
        if frames == 1 {
            size = img.dimensions();
            bg = background(img);
            let mut seen = HashSet::new();
            flat = img.pixels().all(|p| {
                seen.insert(p.0);
                seen.len() <= 32
            });
        }
        for (x, y, p) in img.enumerate_pixels() {
            if p[3] > CLEAR && bg.is_none_or(|bg| !near(p, &bg)) {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x + 1);
                y1 = y1.max(y + 1);
            }
        }
    })
    .ok_or(Refused::Unreadable)?;
    if frames > MAX_FRAMES {
        return Err(Refused::TooLong);
    }
    let content = if x0 < x1 && y0 < y1 { (x0, y0, x1, y1) } else { (0, 0, size.0, size.1) };
    Ok(Analysis { size, content, background: bg, frames, flat })
}

/// The square each mode cuts, in the picture's pixels; it may hang off the canvas.
pub fn square(a: &Analysis, mode: Mode) -> (i64, i64, u32) {
    let (w, h) = a.size;
    let (x0, y0, x1, y1) = match mode {
        Mode::Fill => a.content,
        Mode::Keep => (0, 0, w, h),
    };
    let mut side = (x1 - x0).max(y1 - y0);
    // A drawing on a solid backdrop keeps a sliver of it, so it doesn't butt against the edge.
    if mode == Mode::Fill && a.background.is_some() {
        side = (side + 2 * (side * 4).div_ceil(100)).min(w.max(h));
    }
    let centre = |lo: u32, hi: u32| (i64::from(lo) + i64::from(hi) - i64::from(side)).div_euclid(2);
    (centre(x0, x1), centre(y0, y1), side)
}

/// The picture squared for `mode` and brought under `max` bytes, moving ones still moving.
pub fn fit(bytes: Vec<u8>, a: &Analysis, mode: Mode, max: usize) -> Result<Vec<u8>, Refused> {
    let (w, h) = a.size;
    let (x, y, side) = square(a, mode);
    let inside = x >= 0 && y >= 0 && x + i64::from(side) <= i64::from(w) && y + i64::from(side) <= i64::from(h);
    let under = |out: Vec<u8>| if out.len() <= max { Ok(out) } else { Err(Refused::TooBig) };
    if (x, y) == (0, 0) && w == side && h == side && bytes.len() <= max {
        return Ok(bytes);
    }
    // A cut inside the canvas keeps the file's own frames and palette.
    if inside {
        let (x, y) = (x as u32, y as u32);
        if a.frames == 1 || side <= OUT_SIDE {
            let rect = CropRect { x, y, w: side, h: side, sw: Some(w), sh: Some(h) };
            return under(crate::crop::crop_emoji(bytes, rect, max).map_err(|_| Refused::Unreadable)?);
        }
        if let Some(out) = vector_core::image_crop::crop_gif(&bytes, x, y, side, side).filter(|o| o.len() <= max) {
            return Ok(out);
        }
    }
    under(redraw(&bytes, a, (x, y, side), max)?)
}

/// Each frame onto its own square, scaled as it is read so no full-size frame is held.
fn redraw(bytes: &[u8], a: &Analysis, (x, y, side): (i64, i64, u32), max: usize) -> Result<Vec<u8>, Refused> {
    let out_side = side.min(OUT_SIDE);
    let k = f64::from(out_side) / f64::from(side);
    let fill = a.background.unwrap_or(Rgba([0; 4]));
    let filter = if a.flat { imageops::FilterType::Nearest } else { imageops::FilterType::Lanczos3 };
    // The part of the canvas the square covers, and where it lands.
    let (cx, cy) = (x.max(0) as u32, y.max(0) as u32);
    let cw = (x + i64::from(side)).min(i64::from(a.size.0)) - i64::from(cx);
    let ch = (y + i64::from(side)).min(i64::from(a.size.1)) - i64::from(cy);
    let scale = |v: i64| (v as f64 * k).round() as i64;
    let (dx, dy) = (scale(i64::from(cx) - x), scale(i64::from(cy) - y));
    let (dw, dh) = (scale(cw).max(1) as u32, scale(ch).max(1) as u32);
    let mut frames = Vec::new();
    each_frame(bytes, |img, ms| {
        let part = imageops::crop_imm(img, cx, cy, cw as u32, ch as u32).to_image();
        let part = if (dw, dh) == part.dimensions() { part } else { imageops::resize(&part, dw, dh, filter) };
        let mut canvas = RgbaImage::from_pixel(out_side, out_side, fill);
        imageops::replace(&mut canvas, &part, dx, dy);
        frames.push((canvas, ms));
    })
    .ok_or(Refused::Unreadable)?;
    let mime = vector_core::crypto::mime_from_magic_bytes(bytes);
    let out = crate::crop::encode_within_budget(&frames, Some(max), |frames| {
        let first = &frames[0].0;
        if mime == "image/gif" {
            crate::crop::encode_gif(frames)
        } else if frames.len() == 1 {
            // Lossy WebP keeps a photo small and, unlike JPEG, keeps the clear padding.
            crate::crop::encode_static(first, if mime == "image/png" { "png" } else { "webp" })
        } else if mime == "image/png" {
            crate::crop::encode_apng_indexed(frames, 0)
        } else {
            let mut encoder = crate::shared::animated_webp::Encoder::lossy(first.width(), first.height(), 80.0)?;
            for (img, ms) in frames {
                encoder.add(img.as_raw(), *ms)?;
            }
            encoder.finish()
        }
    });
    out.map_err(|_| Refused::Unreadable)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refused {
    Unreadable,
    /// The file or its canvas is over what is taken in.
    TooLarge,
    TooLong,
    /// Still over the upload cap after shrinking.
    TooBig,
}

/// A shortcode from a file's name, unique among `taken`; true when a number had to be added.
pub fn shortcode(stem: &str, taken: &HashSet<String>, max: usize) -> (String, bool) {
    let mut code = String::new();
    for ch in stem.chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' {
            code.push(ch);
        } else if !code.is_empty() && !code.ends_with('_') {
            code.push('_');
        }
    }
    code.truncate(max);
    let code = match code.trim_end_matches('_') {
        "" => "emoji",
        c => c,
    };
    if !taken.contains(code) {
        return (code.to_string(), false);
    }
    let mut n = 2;
    loop {
        let tail = format!("_{n}");
        let head = &code[..code.len().min(max - tail.len())];
        let next = format!("{}{tail}", head.trim_end_matches('_'));
        if !taken.contains(&next) {
            return (next, true);
        }
        n += 1;
    }
}

fn importable(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, e)| IMPORT_EXTS.contains(&e.to_ascii_lowercase().as_str()))
}

fn zipped(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, e)| e.eq_ignore_ascii_case("zip"))
}

fn name_of(path: &Path) -> &str {
    path.file_name().and_then(|n| n.to_str()).unwrap_or_default()
}

/// Dot files, and the resource forks a Mac zips alongside everything.
fn junk(part: &str) -> bool {
    part.starts_with('.') || part == "__MACOSX" || part.eq_ignore_ascii_case("Thumbs.db") || part.eq_ignore_ascii_case("desktop.ini")
}

/// Digits compare as numbers, so `frame_2` sorts before `frame_10`.
fn natural_key(name: &str) -> Vec<(u64, String)> {
    let name = name.to_lowercase();
    let mut out = Vec::new();
    let mut chars = name.chars().peekable();
    while let Some(&ch) = chars.peek() {
        let digits = ch.is_ascii_digit();
        let mut run = String::new();
        while let Some(&ch) = chars.peek().filter(|c| c.is_ascii_digit() == digits) {
            run.push(ch);
            chars.next();
        }
        out.push(if digits { (run.parse().unwrap_or(u64::MAX), String::new()) } else { (u64::MAX, run) });
    }
    out
}

/// One picture to take in, read only when its turn comes.
#[derive(Clone)]
pub struct Source {
    /// The file's own name, without any folders.
    pub name: String,
    data: Data,
}

#[derive(Clone)]
enum Data {
    File(PathBuf),
    /// An entry of an archive held in memory: nothing is ever unpacked to disk.
    Zipped(Arc<Vec<u8>>, usize),
}

impl Source {
    pub fn stem(&self) -> &str {
        self.name.rsplit_once('.').map_or(&self.name, |(stem, _)| stem)
    }

    pub fn read(&self, max: usize) -> Result<Vec<u8>, Refused> {
        let read = |from: &mut dyn Read| {
            let mut out = Vec::new();
            from.take(max as u64 + 1).read_to_end(&mut out).map_err(|_| Refused::Unreadable)?;
            if out.len() > max { Err(Refused::TooLarge) } else { Ok(out) }
        };
        match &self.data {
            Data::File(path) => read(&mut std::fs::File::open(path).map_err(|_| Refused::Unreadable)?),
            Data::Zipped(zip, at) => {
                let mut zip = vector_core::zip::ZipArchive::new(Cursor::new(zip.as_slice())).map_err(|_| Refused::Unreadable)?;
                read(&mut zip.by_index(*at).map_err(|_| Refused::Unreadable)?)
            }
        }
    }
}

#[derive(Default)]
pub struct Gathered {
    pub files: Vec<Source>,
    /// Files passed over: not pictures.
    pub skipped: usize,
    /// More than [`MAX_FILES`] were there.
    pub cut: bool,
    /// An archive that couldn't be opened, or was over [`MAX_ZIP`].
    pub bad_zips: usize,
}

impl Gathered {
    fn walk(&mut self, dir: &Path, depth: usize) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        let mut entries: Vec<_> = entries.filter_map(|e| e.ok()).collect();
        entries.sort_by_cached_key(|e| natural_key(&e.file_name().to_string_lossy()));
        for entry in entries {
            let path = entry.path();
            if junk(name_of(&path)) {
                continue;
            }
            // A link could lead anywhere, and in a circle.
            let Ok(kind) = entry.file_type() else { continue };
            if kind.is_dir() {
                if depth < MAX_DEPTH {
                    self.walk(&path, depth + 1);
                }
            } else {
                self.file(path);
            }
        }
    }

    fn file(&mut self, path: PathBuf) {
        let name = name_of(&path);
        if !importable(name) {
            self.skipped += 1;
        } else if self.files.len() == MAX_FILES {
            self.cut = true;
        } else {
            self.files.push(Source { name: name.to_string(), data: Data::File(path) });
        }
    }

    fn archive(&mut self, path: &Path) {
        let bytes = std::fs::metadata(path)
            .ok()
            .filter(|m| m.len() <= MAX_ZIP)
            .and_then(|_| std::fs::read(path).ok())
            .map(Arc::new);
        let Some(bytes) = bytes else {
            self.bad_zips += 1;
            return;
        };
        let Ok(mut zip) = vector_core::zip::ZipArchive::new(Cursor::new(bytes.as_slice())) else {
            self.bad_zips += 1;
            return;
        };
        if zip.len() > MAX_ENTRIES {
            self.bad_zips += 1;
            return;
        }
        let mut found = Vec::new();
        let mut unpacked = 0u64;
        for at in 0..zip.len() {
            let Some(entry) = zip.entry(at) else { continue };
            let parts: Vec<&str> = entry.name().split(['/', '\\']).filter(|p| !p.is_empty()).collect();
            let Some(name) = parts.last() else { continue };
            if entry.is_dir() || parts.iter().any(|p| junk(p)) {
                continue;
            }
            if !importable(name) || parts.len() > MAX_DEPTH + 1 {
                self.skipped += 1;
                continue;
            }
            unpacked = unpacked.saturating_add(entry.size());
            if unpacked > MAX_UNPACKED || found.len() == MAX_FILES {
                self.cut = true;
                break;
            }
            found.push(Source { name: name.to_string(), data: Data::Zipped(bytes.clone(), at) });
        }
        found.sort_by_cached_key(|s| natural_key(&s.name));
        let room = MAX_FILES - self.files.len();
        self.cut |= found.len() > room;
        self.files.extend(found.into_iter().take(room));
    }
}

/// Whether `paths` are one plain file, which keeps the one-at-a-time flow.
pub fn single(paths: &[PathBuf]) -> bool {
    matches!(paths, [p] if !p.is_dir() && !zipped(name_of(p)))
}

/// The pictures among `paths`, folders and zips opened, in name order.
pub fn gather(mut paths: Vec<PathBuf>) -> Gathered {
    let mut out = Gathered::default();
    paths.sort_by_cached_key(|p| natural_key(name_of(p)));
    for path in paths {
        if path.is_dir() {
            out.walk(&path, 0);
        } else if zipped(name_of(&path)) {
            out.archive(&path);
        } else {
            out.file(path);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Rgba<u8> = Rgba([200, 60, 40, 255]);
    const CLEARED: Rgba<u8> = Rgba([0; 4]);
    const WHITE: Rgba<u8> = Rgba([255; 4]);
    const MAX: usize = 256 * 1024;

    fn drawn(w: u32, h: u32, back: Rgba<u8>, x: u32, y: u32, side: u32) -> RgbaImage {
        let mut img = RgbaImage::from_pixel(w, h, back);
        imageops::replace(&mut img, &RgbaImage::from_pixel(side, side, RED), i64::from(x), i64::from(y));
        img
    }

    fn png(img: &RgbaImage) -> Vec<u8> {
        let mut out = Vec::new();
        img.write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png).unwrap();
        out
    }

    fn gif(frames: &[RgbaImage]) -> Vec<u8> {
        let frames: Vec<_> = frames.iter().map(|f| (f.clone(), 100)).collect();
        crate::crop::encode_gif(&frames).unwrap()
    }

    fn decoded(bytes: &[u8]) -> Vec<RgbaImage> {
        let mut out = Vec::new();
        each_frame(bytes, |f, _| out.push(f.clone())).unwrap();
        out
    }

    fn run(bytes: Vec<u8>, mode: Mode) -> Vec<RgbaImage> {
        let a = analyse(&bytes).unwrap();
        decoded(&fit(bytes, &a, mode, MAX).unwrap())
    }

    #[test]
    fn filling_trims_clear_space_and_centres_the_drawing() {
        let out = run(png(&drawn(100, 100, CLEARED, 10, 50, 20)), Mode::Fill);
        assert_eq!(out[0].dimensions(), (20, 20));
        assert!(out[0].pixels().all(|p| *p == RED));
    }

    #[test]
    fn a_moving_picture_is_trimmed_to_what_any_frame_draws() {
        let frames = [drawn(100, 100, CLEARED, 10, 40, 20), drawn(100, 100, CLEARED, 50, 40, 20)];
        let bytes = gif(&frames);
        let a = analyse(&bytes).unwrap();
        assert_eq!(a.content, (10, 40, 70, 60));
        let out = decoded(&fit(bytes, &a, Mode::Fill, MAX).unwrap());
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].dimensions(), (60, 60));
        assert_eq!(*out[0].get_pixel(0, 20), RED);
        assert_eq!(*out[1].get_pixel(59, 20), RED);
        assert_eq!(out[0].get_pixel(0, 0)[3], 0);
    }

    #[test]
    fn a_square_past_the_canvas_is_padded_rather_than_cut() {
        let mut img = RgbaImage::from_pixel(100, 40, CLEARED);
        imageops::replace(&mut img, &RgbaImage::from_pixel(80, 40, RED), 10, 0);
        let out = run(png(&img), Mode::Fill);
        assert_eq!(out[0].dimensions(), (80, 80));
        assert_eq!(out[0].get_pixel(40, 5)[3], 0);
        assert_eq!(*out[0].get_pixel(0, 40), RED);
        assert_eq!(*out[0].get_pixel(79, 40), RED);
    }

    #[test]
    fn a_solid_backdrop_is_trimmed_to_a_margin_and_padded_with_itself() {
        let a = analyse(&png(&drawn(200, 200, WHITE, 20, 20, 50))).unwrap();
        assert_eq!(a.background, Some(WHITE));
        assert_eq!(a.content, (20, 20, 70, 70));
        let out = run(png(&drawn(200, 200, WHITE, 20, 20, 50)), Mode::Fill);
        assert_eq!(out[0].dimensions(), (54, 54));
        assert_eq!(*out[0].get_pixel(0, 0), WHITE);
        assert_eq!(*out[0].get_pixel(2, 2), RED);
    }

    #[test]
    fn white_inside_a_drawing_on_white_survives() {
        let mut img = drawn(100, 100, WHITE, 20, 20, 60);
        imageops::replace(&mut img, &RgbaImage::from_pixel(10, 10, WHITE), 45, 45);
        let out = run(png(&img), Mode::Fill);
        let mid = out[0].width() / 2;
        assert_eq!(*out[0].get_pixel(mid, mid), WHITE);
        assert_eq!(*out[0].get_pixel(mid, 10), RED);
    }

    #[test]
    fn keeping_the_framing_leaves_a_square_file_untouched() {
        let bytes = png(&drawn(64, 64, CLEARED, 1, 1, 8));
        let a = analyse(&bytes).unwrap();
        assert_eq!(fit(bytes.clone(), &a, Mode::Keep, MAX).unwrap(), bytes);
    }

    #[test]
    fn a_large_moving_picture_is_scaled_to_the_cap_side() {
        let frames = [drawn(600, 300, CLEARED, 0, 0, 300), drawn(600, 300, CLEARED, 300, 0, 300)];
        let out = run(gif(&frames), Mode::Keep);
        assert_eq!(out[0].dimensions(), (256, 256));
        assert_eq!(*out[0].get_pixel(10, 128), RED);
        assert_eq!(*out[1].get_pixel(245, 128), RED);
        assert_eq!(out[0].get_pixel(128, 5)[3], 0);
    }

    #[test]
    fn a_blank_picture_keeps_its_canvas() {
        let a = analyse(&png(&RgbaImage::from_pixel(30, 30, CLEARED))).unwrap();
        assert_eq!(a.content, (0, 0, 30, 30));
    }

    #[test]
    fn shortcodes_come_from_the_name_and_never_collide() {
        let mut taken = HashSet::new();
        assert_eq!(shortcode("Party Parrot (final).v2", &taken, 22), ("Party_Parrot_final_v2".into(), false));
        assert_eq!(shortcode("🎉", &taken, 22).0, "emoji");
        let long = "clawd_looking_around_eyes_only";
        let first = shortcode(long, &taken, 22).0;
        assert_eq!(first, "clawd_looking_around_e");
        taken.insert(first);
        let (second, renamed) = shortcode(long, &taken, 22);
        assert!(renamed && second.len() <= 22 && !taken.contains(&second), "{second}");
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("vector-emojifit-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn names(found: &Gathered) -> Vec<&str> {
        found.files.iter().map(|s| s.name.as_str()).collect()
    }

    #[test]
    fn a_folder_is_opened_in_name_order_without_its_clutter() {
        let dir = scratch("folder");
        std::fs::create_dir_all(dir.join("more")).unwrap();
        for name in ["a_10.png", "a_2.GIF", ".DS_Store", "notes.txt", "more/b.webp"] {
            std::fs::write(dir.join(name), b"x").unwrap();
        }
        let found = gather(vec![dir.clone()]);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(names(&found), ["a_2.GIF", "a_10.png", "b.webp"]);
        assert_eq!((found.skipped, found.cut), (1, false));
    }

    #[test]
    fn a_zip_is_read_in_place_past_a_macs_clutter_and_wrapping_folder() {
        use std::io::Write;
        let dir = scratch("zip");
        let path = dir.join("pack 2.zip");
        let mut zip = vector_core::zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        let options = vector_core::zip::Options::deflated();
        for name in ["pack 2/", "pack 2/b.png", "pack 2/a.gif", "pack 2/.DS_Store", "__MACOSX/pack 2/._a.gif", "pack 2/readme.txt", "../../escape.png"] {
            if name.ends_with('/') {
                zip.add_directory(name, options).unwrap();
            } else {
                zip.start_file(name, options).unwrap();
                zip.write_all(name.as_bytes()).unwrap();
            }
        }
        zip.finish().unwrap();
        std::fs::write(dir.join("broken.zip"), b"not a zip").unwrap();
        assert!(!single(std::slice::from_ref(&path)));
        let found = gather(vec![path, dir.join("broken.zip")]);
        let read = found.files[0].read(1024).unwrap();
        let refused = found.files[0].read(4).unwrap_err();
        std::fs::remove_dir_all(&dir).unwrap();
        // The entry climbing out of the archive is passed over with the other junk.
        assert_eq!(names(&found), ["a.gif", "b.png"]);
        assert_eq!(read, b"pack 2/a.gif");
        assert_eq!(refused, Refused::TooLarge);
        assert_eq!((found.skipped, found.bad_zips), (1, 1));
    }
}
