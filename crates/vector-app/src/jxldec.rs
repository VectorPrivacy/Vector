//! JPEG XL pictures decoded by jxl-rs straight into the pixels asked for: it renders a few group
//! rows at a time, so nothing near the size of the picture is held beside the result.

use image::error::{DecodingError, ImageFormatHint, LimitError, LimitErrorKind};
use image::{ColorType, ImageError, ImageResult};
use jxl::api::{
    AlphaMode, Event, ExtraChannel, JxlColorType, JxlDataFormat, JxlDecoder, JxlDecoderOptions, JxlOutputBuffer,
    JxlParallelRunner, JxlParallelRunnerFun, JxlPixelFormat, ProfileLevel, TileSink,
};
use rayon::prelude::*;
use std::sync::{Mutex, MutexGuard};

const CODESTREAM: [u8; 2] = [0xff, 0x0a];
const CONTAINER: [u8; 12] = [0x00, 0x00, 0x00, 0x0c, b'J', b'X', b'L', b' ', 0x0d, 0x0a, 0x87, 0x0a];

/// The image crate's own allocation limit, for a small file that claims a huge canvas.
const MOST_BYTES: u64 = 512 << 20;

// i18n-exempt: logged, never shown
const NO_HEADER: &str = "no JPEG XL header";
// i18n-exempt: logged, never shown
const WRONG_SIZE: &str = "wrong JPEG XL buffer size";
// i18n-exempt: logged, never shown
const CUT_SHORT: &str = "JPEG XL cut short";

pub fn sniff(bytes: &[u8]) -> bool {
    bytes.starts_with(&CODESTREAM) || bytes.starts_with(&CONTAINER)
}

struct Shared;

impl JxlParallelRunner for Shared {
    fn num_threads(&self) -> usize {
        rayon::current_num_threads()
    }

    fn run(&mut self, num: usize, fun: &JxlParallelRunnerFun<'_>) -> jxl::error::Result<()> {
        if num <= 1 {
            return (0..num).try_for_each(fun);
        }
        (0..num).into_par_iter().try_for_each(fun)
    }
}

/// A picture whose header has been read.
pub struct Picture<B> {
    bytes: B,
    at: usize,
    decoder: JxlDecoder,
    pub width: u32,
    pub height: u32,
    pub alpha: bool,
}

impl<B: AsRef<[u8]>> Picture<B> {
    pub fn open(bytes: B) -> ImageResult<Self> {
        let mut options = JxlDecoderOptions::default();
        options.max_profile_level = ProfileLevel::Main10;
        options.alpha_mode = AlphaMode::Unpremultiplied;
        options.sample_limit = Some(MOST_BYTES as usize);
        let mut decoder = JxlDecoder::new(options);
        let mut rest = bytes.as_ref();
        if decoder.process(&mut rest, None, Some(&mut Shared)).map_err(failed)? != Event::BasicInfo {
            return Err(failed(NO_HEADER));
        }
        let at = bytes.as_ref().len() - rest.len();
        let info = decoder.basic_info().ok_or_else(|| failed(NO_HEADER))?;
        let too_large = || ImageError::Limits(LimitError::from_kind(LimitErrorKind::InsufficientMemory));
        let (width, height) = info.size;
        if width as u64 * height as u64 * 4 > MOST_BYTES {
            return Err(too_large());
        }
        let alpha = info.extra_channels.iter().any(|c| c.ec_type == ExtraChannel::Alpha);
        Ok(Self { at, decoder, width: width as u32, height: height as u32, alpha, bytes })
    }

    /// At a half or a quarter of its size, the smaller that still covers `to`, for a photo the
    /// decoder can render that way: far less work than rendering it all.
    pub fn shrink_to(mut self, to: (u32, u32)) -> ImageResult<Self> {
        let halved = |len: u32, by: u32| len.div_ceil(1 << by);
        let covers = |by: &u32| halved(self.width, *by) >= to.0 && halved(self.height, *by) >= to.1;
        let Some(by) = (1..=2).rev().find(covers) else { return Ok(self) };
        self.asks_for(self.blue_first())?;
        self.decoder.set_shrink(by);
        let mut rest = &self.bytes.as_ref()[self.at..];
        if self.decoder.process(&mut rest, None, Some(&mut Shared)).map_err(failed)? != Event::FrameHeader {
            return Err(failed(CUT_SHORT));
        }
        self.at = self.bytes.as_ref().len() - rest.len();
        let by = self.decoder.shrunk();
        (self.width, self.height) = (halved(self.width, by), halved(self.height, by));
        Ok(self)
    }

    fn blue_first(&self) -> JxlColorType {
        if self.alpha { JxlColorType::Bgra } else { JxlColorType::Bgr }
    }

    fn asks_for(&mut self, kind: JxlColorType) -> ImageResult<()> {
        let extra = self.decoder.basic_info().map_or(0, |i| i.extra_channels.len());
        let format = JxlPixelFormat {
            color_type: kind,
            color_data_format: Some(JxlDataFormat::U8 { bit_depth: 8 }),
            extra_channel_format: vec![None; extra],
        };
        self.decoder.set_pixel_format(format).map_err(failed)
    }

    /// The first frame as 8-bit pixels of `kind`, as much of it as a cut-short file holds.
    fn read(mut self, kind: JxlColorType, out: &mut [u8]) -> ImageResult<()> {
        self.asks_for(kind)?;
        let line = self.width as usize * kind.samples_per_pixel();
        if out.is_empty() || out.len() != line * self.height as usize {
            return Err(failed(WRONG_SIZE));
        }
        let mut rows = [JxlOutputBuffer::new(out, self.height as usize, line)];
        let mut rest = &self.bytes.as_ref()[self.at..];
        let mut started = false;
        loop {
            match self.decoder.process(&mut rest, Some(&mut rows), Some(&mut Shared)).map_err(failed)? {
                Event::FrameHeader => started = true,
                Event::FrameComplete { .. } => return Ok(()),
                Event::NeedMoreInput { .. } if started => {
                    self.decoder.flush_pixels(&mut rows, Some(&mut Shared)).map_err(failed)?;
                    break;
                }
                _ => return Err(failed(CUT_SHORT)),
            }
        }
        if out.iter().all(|b| *b == 0) {
            return Err(failed(CUT_SHORT));
        }
        Ok(())
    }

    /// The first frame as the tiles it is rendered in, blue first, of four bytes a pixel for a
    /// picture with transparency and three without. An error for a picture that isn't whole.
    pub fn tiles(mut self, sink: &dyn TileSink) -> ImageResult<()> {
        let kind = self.blue_first();
        self.asks_for(kind)?;
        let mut out = [JxlOutputBuffer::from_sink(sink, self.height as usize, self.width as usize * kind.samples_per_pixel())];
        let mut rest = &self.bytes.as_ref()[self.at..];
        loop {
            match self.decoder.process(&mut rest, Some(&mut out), Some(&mut Shared)).map_err(failed)? {
                Event::FrameHeader => {}
                Event::FrameComplete { .. } => return Ok(()),
                _ => return Err(failed(CUT_SHORT)),
            }
        }
    }

    /// Every row of the first frame in order, a few at a time as they are finished, blue first:
    /// `take` gets the number of the first and the rows, of four bytes a pixel for a picture with
    /// transparency and three without. An error for a picture that isn't whole.
    pub fn rows(mut self, take: impl FnMut(usize, &[u8]) + Send) -> ImageResult<()> {
        let kind = self.blue_first();
        self.asks_for(kind)?;
        let (line, height) = (self.width as usize * kind.samples_per_pixel(), self.height as usize);
        let strips = Strips::new(line, height, take);
        let mut out = [JxlOutputBuffer::from_sink(&strips, height, line)];
        let mut rest = &self.bytes.as_ref()[self.at..];
        loop {
            match self.decoder.process(&mut rest, Some(&mut out), Some(&mut Shared)).map_err(failed)? {
                Event::FrameHeader => {}
                Event::FrameComplete { .. } => break,
                _ => return Err(failed(CUT_SHORT)),
            }
        }
        if strips.whole() { Ok(()) } else { Err(failed(CUT_SHORT)) }
    }

    /// Blue first, four bytes a pixel.
    pub fn bgra(self) -> ImageResult<image::RgbaImage> {
        let (w, h) = (self.width, self.height);
        let mut out = vec![0u8; w as usize * h as usize * 4];
        self.read(JxlColorType::Bgra, &mut out)?;
        image::RgbaImage::from_raw(w, h, out).ok_or_else(|| failed(WRONG_SIZE))
    }

    /// Blue first, three bytes a pixel, whatever transparency it has dropped.
    pub fn bgr(self) -> ImageResult<image::RgbImage> {
        let (w, h) = (self.width, self.height);
        let mut out = vec![0u8; w as usize * h as usize * 3];
        self.read(JxlColorType::Bgr, &mut out)?;
        image::RgbImage::from_raw(w, h, out).ok_or_else(|| failed(WRONG_SIZE))
    }
}

/// Rows handed on together.
const STRIP: usize = 32;

struct Strip {
    rows: Vec<u8>,
    /// Bytes no tile has brought yet.
    missing: usize,
}

struct Gathered<F> {
    /// By number; None before its first tile and after it was handed on.
    strips: Vec<Option<Strip>>,
    next: usize,
    /// Away while a thread hands strips on.
    take: Option<F>,
    /// Buffers to use again.
    strips_spare: Vec<Vec<u8>>,
    tiles_spare: Vec<Vec<u8>>,
    /// A tile brought pixels that were there already.
    twice: bool,
}

/// Gathers a picture's tiles, which finish in roughly their order, into strips handed on from top
/// to bottom. Only strips with tiles still missing, and those after them, wait in memory.
struct Strips<F> {
    line: usize,
    height: usize,
    gathered: Mutex<Gathered<F>>,
}

impl<F: FnMut(usize, &[u8]) + Send> Strips<F> {
    fn new(line: usize, height: usize, take: F) -> Self {
        let strips = std::iter::repeat_with(|| None).take(height.div_ceil(STRIP)).collect();
        let gathered = Gathered { strips, next: 0, take: Some(take), strips_spare: vec![], tiles_spare: vec![], twice: false };
        Self { line, height, gathered: Mutex::new(gathered) }
    }

    fn gathered(&self) -> MutexGuard<'_, Gathered<F>> {
        self.gathered.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn whole(&self) -> bool {
        let g = self.gathered();
        g.next == g.strips.len() && !g.twice
    }

    fn bytes_in(&self, strip: usize) -> usize {
        STRIP.min(self.height - strip * STRIP) * self.line
    }
}

impl<F> std::fmt::Debug for Strips<F> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Strips").finish_non_exhaustive() // i18n-exempt: diagnostic
    }
}

impl<F: FnMut(usize, &[u8]) + Send> TileSink for Strips<F> {
    fn tile(&self, bytes: usize) -> Vec<u8> {
        let mut tile = self.gathered().tiles_spare.pop().unwrap_or_default();
        tile.resize(bytes, 0);
        tile
    }

    fn put(&self, (x, y): (usize, usize), (width, height): (usize, usize), tile: Vec<u8>) {
        let mut g = self.gathered();
        for (row, y) in tile.chunks_exact(width).zip(y..y + height) {
            let (at, bytes) = (y / STRIP, self.bytes_in(y / STRIP));
            if at < g.next {
                g.twice = true;
                continue;
            }
            if g.strips[at].is_none() {
                let mut rows = g.strips_spare.pop().unwrap_or_default();
                rows.resize(bytes, 0);
                g.strips[at] = Some(Strip { rows, missing: bytes });
            }
            let Some(strip) = &mut g.strips[at] else { continue };
            strip.rows[y % STRIP * self.line + x..][..width].copy_from_slice(row);
            match strip.missing.checked_sub(width) {
                Some(missing) => strip.missing = missing,
                None => g.twice = true,
            }
        }
        g.tiles_spare.push(tile);
        // One thread hands on at a time, with the others free to go on rendering.
        let Some(mut take) = g.take.take() else { return };
        loop {
            let next = g.next;
            let Some(strip) = g.strips.get_mut(next).and_then(|s| s.take_if(|s| s.missing == 0)) else { break };
            g.next += 1;
            drop(g);
            take(next * STRIP, &strip.rows);
            g = self.gathered();
            g.strips_spare.push(strip.rows);
        }
        g.take = Some(take);
    }
}

impl<B: AsRef<[u8]>> image::ImageDecoder for Picture<B> {
    fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    fn color_type(&self) -> ColorType {
        if self.alpha { ColorType::Rgba8 } else { ColorType::Rgb8 }
    }

    fn set_limits(&mut self, limits: image::Limits) -> ImageResult<()> {
        limits.check_support(&image::LimitSupport::default())?;
        limits.check_dimensions(self.width, self.height)?;
        // The result, and what rendering holds beside it.
        let need = self.total_bytes() + u64::from(self.width) * u64::from(self.height);
        if limits.max_alloc.is_some_and(|max| need > max) {
            return Err(ImageError::Limits(LimitError::from_kind(LimitErrorKind::InsufficientMemory)));
        }
        Ok(())
    }

    fn read_image(self, buf: &mut [u8]) -> ImageResult<()> {
        let kind = if self.alpha { JxlColorType::Rgba } else { JxlColorType::Rgb };
        self.read(kind, buf)
    }

    fn read_image_boxed(self: Box<Self>, buf: &mut [u8]) -> ImageResult<()> {
        (*self).read_image(buf)
    }
}

/// JPEG XL for every `image` crate reader in the process.
pub fn register() {
    use image::hooks::{register_decoding_hook, register_format_detection_hook};
    let added = register_decoding_hook(
        "jxl".into(),
        Box::new(|mut reader| {
            let mut bytes = Vec::new();
            std::io::Read::read_to_end(&mut reader, &mut bytes)?;
            Ok(Box::new(Picture::open(bytes)?))
        }),
    );
    if added {
        register_format_detection_hook("jxl".into(), &CODESTREAM, None);
        register_format_detection_hook("jxl".into(), &CONTAINER, None);
    }
}

fn failed(why: impl Into<Box<dyn std::error::Error + Send + Sync>>) -> ImageError {
    ImageError::Decoding(DecodingError::new(ImageFormatHint::PathExtension("jxl".into()), why))
}

#[cfg(test)]
mod tests {
    use super::*;

    const STRIPE: &[u8] = include_bytes!("testdata/stripe.jxl");
    /// A 48 x 32 JPEG repacked, its header asking for a quarter turn clockwise.
    const TURNED: &[u8] = include_bytes!("testdata/turned.jxl");

    #[test]
    fn every_reader_sees_the_same_pixels() {
        let bgra = Picture::open(STRIPE).unwrap().bgra().unwrap();
        let bgr = Picture::open(STRIPE).unwrap().bgr().unwrap();
        register();
        let rgb = image::load_from_memory(STRIPE).unwrap().into_rgb8();
        for ((a, b), c) in bgra.pixels().zip(bgr.pixels()).zip(rgb.pixels()) {
            assert_eq!([a[0], a[1], a[2], a[3]], [b[0], b[1], b[2], 255]);
            assert_eq!([c[2], c[1], c[0]], b.0);
        }
    }

    #[test]
    fn rows_come_in_order_and_hold_the_same_pixels() {
        for file in [STRIPE, TURNED] {
            let pic = Picture::open(file).unwrap();
            let (line, alpha) = (pic.width as usize * if pic.alpha { 4 } else { 3 }, pic.alpha);
            let mut all = vec![];
            pic.rows(|y, rows| {
                assert_eq!(y * line, all.len());
                all.extend_from_slice(rows);
            })
            .unwrap();
            let pic = Picture::open(file).unwrap();
            let whole = if alpha { pic.bgra().unwrap().into_raw() } else { pic.bgr().unwrap().into_raw() };
            assert!(all == whole);
            assert!(Picture::open(&file[..file.len() - 9]).is_ok_and(|p| p.rows(|_, _| {}).is_err()), "cut short");
        }
    }

    #[test]
    fn a_turned_photo_is_turned_once() {
        let (img, w, h) = crate::media::decode(TURNED, "jxl", (1000, 1000)).expect("decodes");
        assert_eq!((w, h), (32, 48));
        let frame = img.as_bytes(0).unwrap();
        let blue = |x: usize, y: usize| frame[(y * 32 + x) * 4] > 200 && frame[(y * 32 + x) * 4 + 2] < 60;
        assert!(blue(28, 4) && !blue(4, 4) && !blue(28, 44));
        let (small, w, h) = crate::media::decode(TURNED, "jxl", (16, 16)).expect("decodes");
        assert_eq!((w, h), (32, 48));
        assert_eq!((small.size(0).width.0, small.size(0).height.0), (11, 16));
    }

    #[test]
    fn a_screenshot_is_sent_exactly_and_reads_back() {
        // Lettering on flat panels, wide enough for two groups.
        let (w, h) = (1500u32, 900u32);
        let shot = image::RgbImage::from_fn(w, h, |x, y| {
            let ink = y % 64 >= 8 && y % 64 < 16 && (x / 3 * 7 + y / 64 * 11) % 5 < 2;
            if ink { image::Rgb([30, 30, 40]) } else { image::Rgb([240, 240, 236]) }
        });
        for file in [crate::jxl::photo(&shot, w, h), crate::jxl::lossless(&shot, w, h, false)] {
            let back = Picture::open(&file.expect("encodes")[..]).unwrap().bgr().unwrap();
            assert!(back.pixels().zip(shot.pixels()).all(|(b, s)| [b[2], b[1], b[0]] == s.0));
        }
    }

    #[test]
    fn a_photo_rendered_smaller_looks_like_the_whole_one_shrunk() {
        // Waves, hard edges and flat colour.
        let picture = |w, h| image::RgbImage::from_fn(w, h, |x, y| {
            let wave = |v: u32, by: f32| ((v as f32 / by).sin() * 90. + 128.) as u8;
            if (x / 90 + y / 70) % 3 == 0 { image::Rgb([200, 60, 40]) } else { image::Rgb([wave(x, 23.), wave(y, 31.), wave(x + y, 40.)]) }
        });
        let photo = |w, h| crate::jxl::photo(&picture(w, h), w, h).expect("encodes");
        let odd = photo(643, 517);
        let pic = Picture::open(&odd[..]).unwrap().shrink_to((100, 100)).unwrap();
        assert_eq!((pic.width, pic.height), (161, 130));
        let mut held = 0;
        pic.rows(|_, rows| held += rows.len()).unwrap();
        assert_eq!(held, 161 * 130 * 3);
        let photo = photo(640, 512);
        // A camera's soft detail and grain, which is sent the fast way and unblurred.
        let grainy = image::RgbImage::from_fn(640, 512, |x, y| {
            let wave = |v: u32, by: f32| (v as f32 / by).sin() * 80. + 120.;
            let grain = (x.wrapping_mul(2_654_435_761) ^ y.wrapping_mul(40_503)) >> 13;
            let at = |v: f32| (v + (grain % 12) as f32) as u8;
            image::Rgb([at(wave(x, 23.)), at(wave(y, 31.)), at(wave(x + y, 40.))])
        });
        assert!(vector_jxl::photographic(&grainy, 640, 512));
        let grainy = crate::jxl::photo(&grainy, 640, 512).expect("encodes");
        for (file, off) in [(&photo[..], 2.), (&grainy[..], 3.), (TURNED, 4.)] {
            let whole = Picture::open(file).unwrap();
            let (w, h) = (whole.width, whole.height);
            let whole = whole.bgr().unwrap();
            for by in [2u32, 4] {
                let to = (w.div_ceil(by), h.div_ceil(by));
                let pic = Picture::open(file).unwrap().shrink_to(to).unwrap();
                assert_eq!((pic.width, pic.height), to, "rendered at its size over {by}");
                let mut small = vec![];
                pic.rows(|_, rows| small.extend_from_slice(rows)).unwrap();
                let want = image::imageops::resize(&whole, to.0, to.1, image::imageops::FilterType::CatmullRom);
                let sum: u64 = want.iter().zip(&small).map(|(a, b)| u64::from(a.abs_diff(*b))).sum();
                assert!(small.len() == want.len() && sum as f32 / (small.len() as f32) < off, "{by}: {}", sum as f32 / small.len() as f32);
            }
            assert!(Picture::open(&file[..file.len() - 9]).unwrap().shrink_to((1, 1)).is_ok_and(|p| p.rows(|_, _| {}).is_err()), "cut short");
        }
        // Lossless pictures are drawn another way.
        let pic = Picture::open(STRIPE).unwrap();
        let size = (pic.width, pic.height);
        let pic = pic.shrink_to((1, 1)).unwrap();
        assert_eq!((pic.width, pic.height), size);
        pic.rows(|_, _| {}).unwrap();
    }

    #[test]
    fn a_broken_file_is_an_error_never_a_panic() {
        for file in [STRIPE, TURNED] {
            for cut in 0..file.len() {
                let _ = Picture::open(&file[..cut]).map(|p| p.bgra());
                let _ = Picture::open(&file[..cut]).and_then(|p| p.shrink_to((1, 1))?.rows(|_, _| {}));
            }
            for at in 0..file.len() {
                for bit in [1u8, 0x10, 0x80] {
                    let mut bad = file.to_vec();
                    bad[at] ^= bit;
                    let _ = Picture::open(&bad[..]).map(|p| p.bgra());
                    let _ = Picture::open(&bad[..]).and_then(|p| p.shrink_to((1, 1))?.rows(|_, _| {}));
                }
            }
        }
    }
}
