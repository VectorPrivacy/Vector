use crate::{DevicePixels, Pixels, Result, SharedString, Size, size};
use smallvec::SmallVec;

use image::{Delay, Frame};
use std::{
    borrow::Cow,
    fmt,
    hash::Hash,
    sync::atomic::{AtomicUsize, Ordering::SeqCst},
};

/// A source of assets for this app to use.
pub trait AssetSource: 'static + Send + Sync {
    /// Load the given asset from the source path.
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>>;

    /// List the assets at the given path.
    fn list(&self, path: &str) -> Result<Vec<SharedString>>;
}

impl AssetSource for () {
    fn load(&self, _path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(None)
    }

    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok(vec![])
    }
}

/// A unique identifier for the image cache
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct ImageId(pub usize);

#[derive(PartialEq, Eq, Hash, Clone)]
#[expect(missing_docs)]
pub struct RenderImageParams {
    pub image_id: ImageId,
    pub frame_index: usize,
}

/// One frame of a [`RenderImage`]: BGRA pixels, or indices into a palette of them.
pub enum ImageFrame {
    /// BGRA pixels.
    Bgra(Frame),
    /// At most 256 distinct BGRA pixels, a byte each.
    Indexed(IndexedFrame),
    /// Opaque pixels without their alpha byte: three quarters of the bytes.
    Bgr(BgrFrame),
    /// One of an animation's frames, packed together without loss: see [`crate::pack_frames`].
    Packed(crate::packed::PackedFrame),
    /// A decoder's 4:2:0 picture, converted by the GPU straight into the atlas.
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    Yuv(YuvFrame),
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
static YUV_ON_GPU: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether the renderer converts [`YuvFrame`]s: on GPUs sharing memory with the CPU, whose atlas
/// it writes in place. Elsewhere a producer converts on the CPU.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub fn yuv_on_gpu() -> bool {
    YUV_ON_GPU.load(std::sync::atomic::Ordering::Relaxed)
}

#[doc(hidden)]
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub fn set_yuv_on_gpu(on: bool) {
    YUV_ON_GPU.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// A bi-planar 4:2:0 picture and how to turn it into `width`×`height` BGRA: the converter's
/// own taps and matrix, so the GPU writes the texels the CPU would.
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[derive(Clone)]
pub struct YuvFrame {
    /// Luma, then interleaved CbCr; 8-bit, or 10-bit in the high bits of 16.
    pub buffer: objc2_core_foundation::CFRetained<objc2_core_video::CVPixelBuffer>,
    pub width: u32,
    pub height: u32,
    pub ten_bit: bool,
    /// `(y, crv, cgu, cgv, cbu)` at 2^12, and the luma offset, both for 10-bit samples.
    pub matrix: [i32; 5],
    pub y_off: i32,
    /// Per output column, then row: both luma taps, the weight in 256ths, the chroma sample.
    pub cols: std::sync::Arc<[[u32; 4]]>,
    pub rows: std::sync::Arc<[[u32; 4]]>,
}

// SAFETY: CoreVideo buffers are reference counted thread-safely and only read once decoded.
#[cfg(any(target_os = "macos", target_os = "ios"))]
unsafe impl Send for YuvFrame {}
#[cfg(any(target_os = "macos", target_os = "ios"))]
unsafe impl Sync for YuvFrame {}

impl From<Frame> for ImageFrame {
    fn from(frame: Frame) -> Self {
        ImageFrame::Bgra(frame)
    }
}

impl ImageFrame {
    /// `frame` held as palette indices when it has at most 256 distinct pixels, else without
    /// its alpha byte when every pixel is opaque.
    pub fn compact(frame: Frame) -> Self {
        let (w, h) = frame.buffer().dimensions();
        if let Some(indexed) = IndexedFrame::from_bgra(w, h, frame.buffer().as_raw(), frame.delay()) {
            return ImageFrame::Indexed(indexed);
        }
        Self::opaque_compact(frame)
    }

    /// `frame` without its alpha byte when every pixel is opaque; as it is otherwise.
    pub fn opaque_compact(frame: Frame) -> Self {
        match BgrFrame::from_frame(frame) {
            Ok(bgr) => ImageFrame::Bgr(bgr),
            Err(frame) => ImageFrame::Bgra(frame),
        }
    }

    /// The frame cut along `rects` (`[x0, y0, x1, y1]`, covering it without overlap), each piece
    /// held as the frame is. The frame's own pixels are given back as the pieces fill, so the two
    /// never stand whole side by side. The frame itself where it is held some other way.
    pub fn into_tiles(self, rects: &[[u32; 4]]) -> Result<Vec<Self>, Self> {
        let (width, _) = self.dimensions();
        let delay = self.delay();
        let sized = |r: &[u32; 4]| (r[2] - r[0], r[3] - r[1]);
        Ok(match self {
            ImageFrame::Bgr(f) => cut_rows(f.pixels.into_vec(), width, 3, rects)
                .into_iter()
                .zip(rects)
                .map(|(pixels, r)| ImageFrame::Bgr(BgrFrame { width: sized(r).0, height: sized(r).1, delay, pixels: pixels.into() }))
                .collect(),
            ImageFrame::Indexed(f) => cut_rows(f.indices.into_vec(), width, 1, rects)
                .into_iter()
                .zip(rects)
                .map(|(indices, r)| {
                    ImageFrame::Indexed(IndexedFrame { width: sized(r).0, height: sized(r).1, delay, palette: f.palette.clone(), indices: indices.into() })
                })
                .collect(),
            ImageFrame::Bgra(f) => cut_rows(f.into_buffer().into_raw(), width, 4, rects)
                .into_iter()
                .zip(rects)
                .filter_map(|(pixels, r)| image::RgbaImage::from_raw(sized(r).0, sized(r).1, pixels))
                .map(|buf| Self::compact(Frame::from_parts(buf, 0, 0, delay)))
                .collect(),
            other => return Err(other),
        })
    }

    /// Width and height in pixels.
    pub fn dimensions(&self) -> (u32, u32) {
        match self {
            ImageFrame::Bgra(f) => f.buffer().dimensions(),
            ImageFrame::Indexed(f) => (f.width, f.height),
            ImageFrame::Bgr(f) => (f.width, f.height),
            ImageFrame::Packed(f) => (f.strip.width, f.strip.height),
            #[cfg(any(target_os = "macos", target_os = "ios"))]
            ImageFrame::Yuv(f) => (f.width, f.height),
        }
    }

    /// How long the frame shows.
    pub fn delay(&self) -> Delay {
        match self {
            ImageFrame::Bgra(f) => f.delay(),
            ImageFrame::Indexed(f) => f.delay,
            ImageFrame::Bgr(f) => f.delay,
            ImageFrame::Packed(f) => f.delay,
            #[cfg(any(target_os = "macos", target_os = "ios"))]
            ImageFrame::Yuv(_) => Delay::from_numer_denom_ms(0, 1),
        }
    }

    /// Shows for `delay` instead.
    pub fn set_delay(&mut self, delay: Delay) {
        match self {
            ImageFrame::Bgra(f) => *f = Frame::from_parts(std::mem::take(f.buffer_mut()), 0, 0, delay),
            ImageFrame::Indexed(f) => f.delay = delay,
            ImageFrame::Bgr(f) => f.delay = delay,
            ImageFrame::Packed(f) => f.delay = delay,
            #[cfg(any(target_os = "macos", target_os = "ios"))]
            ImageFrame::Yuv(_) => {}
        }
    }

    /// Whether every pixel is opaque.
    pub fn is_opaque(&self) -> bool {
        match self {
            ImageFrame::Bgra(f) => opaque(f.buffer().as_raw()),
            ImageFrame::Indexed(f) => f.palette.iter().all(|c| c.to_ne_bytes()[3] == 0xff),
            ImageFrame::Bgr(_) => true,
            ImageFrame::Packed(f) => f.strip.is_opaque(),
            #[cfg(any(target_os = "macos", target_os = "ios"))]
            ImageFrame::Yuv(_) => true,
        }
    }

    /// Bytes the frame holds.
    pub fn held_bytes(&self) -> usize {
        match self {
            ImageFrame::Bgra(f) => f.buffer().as_raw().len(),
            ImageFrame::Indexed(f) => f.indices.len() + f.palette.len() * 4,
            ImageFrame::Bgr(f) => f.pixels.len(),
            ImageFrame::Packed(f) => f.strip.held_bytes(f.index),
            #[cfg(any(target_os = "macos", target_os = "ios"))]
            // Both planes, at the decoder's size whatever size it draws at.
            ImageFrame::Yuv(f) => (0..2)
                .map(|p| {
                    objc2_core_video::CVPixelBufferGetBytesPerRowOfPlane(&f.buffer, p)
                        * objc2_core_video::CVPixelBufferGetHeightOfPlane(&f.buffer, p)
                })
                .sum(),
        }
    }

    /// A frame out of its strip, held on its own; any other as it is.
    pub fn repack(self) -> Self {
        match &self {
            ImageFrame::Packed(f) => {
                let (w, h) = self.dimensions();
                match image::RgbaImage::from_raw(w, h, f.strip.unpack_bgra(f.index)) {
                    Some(buf) => Self::compact(Frame::from_parts(buf, 0, 0, f.delay)),
                    None => self,
                }
            }
            _ => self,
        }
    }

    /// Whether the frame can join a packed strip.
    pub(crate) fn packs(&self) -> bool {
        matches!(self, ImageFrame::Bgra(_) | ImageFrame::Indexed(_) | ImageFrame::Bgr(_))
    }

    /// The frame's BGRA pixels; `None` for one only the GPU converts.
    pub(crate) fn bgra(&self) -> Option<Cow<'_, [u8]>> {
        match self {
            ImageFrame::Bgra(f) => Some(Cow::Borrowed(f.buffer().as_raw().as_slice())),
            ImageFrame::Indexed(f) => Some(Cow::Owned(f.expand())),
            ImageFrame::Bgr(f) => Some(Cow::Owned(f.expand())),
            ImageFrame::Packed(f) => Some(Cow::Owned(f.strip.unpack_bgra(f.index))),
            #[cfg(any(target_os = "macos", target_os = "ios"))]
            ImageFrame::Yuv(_) => None,
        }
    }
}

/// `pixels` (rows of `width` at `size` bytes a pixel) copied out along `rects`, last row first so
/// the source can shrink behind the copy.
fn cut_rows(mut pixels: Vec<u8>, width: u32, size: usize, rects: &[[u32; 4]]) -> Vec<Vec<u8>> {
    const STEP: usize = 512;
    let line = width as usize * size;
    // Zeroed pages take no memory until a row lands in them.
    let mut out: Vec<Vec<u8>> =
        rects.iter().map(|r| vec![0u8; (r[2] - r[0]) as usize * (r[3] - r[1]) as usize * size]).collect();
    let mut end = pixels.len() / line.max(1);
    while end > 0 {
        let start = end.saturating_sub(STEP);
        for (r, out) in rects.iter().zip(&mut out) {
            let (x0, y0, y1) = (r[0] as usize * size, r[1] as usize, r[3] as usize);
            let row = (r[2] - r[0]) as usize * size;
            for y in start.max(y0)..end.min(y1) {
                out[(y - y0) * row..][..row].copy_from_slice(&pixels[y * line + x0..][..row]);
            }
        }
        pixels.truncate(start * line);
        pixels.shrink_to_fit();
        end = start;
    }
    out
}

/// Whether every BGRA pixel in `bgra` is opaque.
pub fn opaque(bgra: &[u8]) -> bool {
    bgra.chunks_exact(4).all(|px| px[3] == 0xff)
}

/// A frame of at most 256 distinct pixels, one byte each naming its BGRA value in `palette`:
/// a quarter of the bytes, expanded to exactly the pixels it was made from when uploaded.
pub struct IndexedFrame {
    width: u32,
    height: u32,
    delay: Delay,
    palette: Box<[u32]>,
    indices: Box<[u8]>,
}

impl IndexedFrame {
    /// `bgra` as indices into its own colours, or `None` past 256 of them.
    pub fn from_bgra(width: u32, height: u32, bgra: &[u8], delay: Delay) -> Option<Self> {
        const SLOTS: usize = 1024;
        let count = width as usize * height as usize;
        if count == 0 || bgra.len() != count * 4 {
            return None;
        }
        // Open addressing at a quarter full at most: short probes.
        let mut keys = [0u32; SLOTS];
        let mut vals = [0u16; SLOTS];
        let mut palette: Vec<u32> = Vec::with_capacity(256);
        let mut indices = vec![0u8; count];
        let first = u32::from_ne_bytes([bgra[0], bgra[1], bgra[2], bgra[3]]);
        let (mut last, mut last_ix) = (!first, 0u8);
        for (px, out) in bgra.chunks_exact(4).zip(indices.iter_mut()) {
            let c = u32::from_ne_bytes([px[0], px[1], px[2], px[3]]);
            if c != last {
                let mut slot = (c.wrapping_mul(0x9E37_79B1) >> 22) as usize;
                last_ix = loop {
                    let v = vals[slot];
                    if v == 0 {
                        if palette.len() == 256 {
                            return None;
                        }
                        palette.push(c);
                        keys[slot] = c;
                        vals[slot] = palette.len() as u16;
                        break (palette.len() - 1) as u8;
                    }
                    if keys[slot] == c {
                        break (v - 1) as u8;
                    }
                    slot = (slot + 1) & (SLOTS - 1);
                };
                last = c;
            }
            *out = last_ix;
        }
        Some(Self { width, height, delay, palette: palette.into(), indices: indices.into() })
    }

    /// The BGRA pixels this frame was made from.
    pub fn expand(&self) -> Vec<u8> {
        let mut lut = [0u32; 256];
        lut[..self.palette.len()].copy_from_slice(&self.palette);
        let mut out = vec![0u8; self.indices.len() * 4];
        for (px, &i) in out.chunks_exact_mut(4).zip(self.indices.iter()) {
            px.copy_from_slice(&lut[i as usize].to_ne_bytes());
        }
        out
    }
}

/// An opaque frame held as B, G, R, expanded to BGRA as it uploads.
pub struct BgrFrame {
    width: u32,
    height: u32,
    delay: Delay,
    pixels: Box<[u8]>,
}

impl BgrFrame {
    /// `frame` without its alpha bytes, packed within its own buffer, or `frame` back if any
    /// pixel is not opaque.
    pub fn from_frame(frame: Frame) -> Result<Self, Frame> {
        let (width, height) = frame.buffer().dimensions();
        let count = width as usize * height as usize;
        if count == 0 || frame.buffer().as_raw().len() != count * 4 || !opaque(frame.buffer().as_raw()) {
            return Err(frame);
        }
        let delay = frame.delay();
        let mut pixels = frame.into_buffer().into_raw();
        pack_opaque(&mut pixels);
        pixels.truncate(count * 3);
        Ok(Self { width, height, delay, pixels: pixels.into() })
    }

    /// The BGRA pixels this frame was made from.
    pub fn expand(&self) -> Vec<u8> {
        let mut out = vec![0u8; self.pixels.len() / 3 * 4];
        crate::bgr_to_bgra(&self.pixels, &mut out);
        out
    }
}

/// BGRA pixels moved down over their alpha bytes, B, G, R, from the start of the same buffer.
fn pack_opaque(px: &mut [u8]) {
    let count = px.len() / 4;
    let whole = count / 4;
    for i in 0..whole {
        let s: [u8; 16] = px[i * 16..][..16].try_into().unwrap_or_default();
        let w = |i: usize| u32::from_le_bytes([s[i], s[i + 1], s[i + 2], s[i + 3]]) & 0x00ff_ffff;
        let (a, b, c, d) = (w(0), w(4), w(8), w(12));
        let mut o = [0u8; 12];
        o[..4].copy_from_slice(&(a | (b << 24)).to_le_bytes());
        o[4..8].copy_from_slice(&((b >> 8) | (c << 16)).to_le_bytes());
        o[8..].copy_from_slice(&((c >> 16) | (d << 8)).to_le_bytes());
        px[i * 12..][..12].copy_from_slice(&o);
    }
    for i in whole * 4..count {
        px.copy_within(i * 4..i * 4 + 3, i * 3);
    }
}

/// Opaque B, G, R pixels in `src` written to `dst` as BGRA.
pub fn bgr_to_bgra(src: &[u8], dst: &mut [u8]) {
    // Four pixels per step as whole words: about a quarter faster than per pixel.
    let mut s = src.chunks_exact(12);
    let mut d = dst.chunks_exact_mut(16);
    for (si, di) in (&mut s).zip(&mut d) {
        let w = |i: usize| u32::from_le_bytes([si[i], si[i + 1], si[i + 2], si[i + 3]]);
        let (w0, w1, w2) = (w(0), w(4), w(8));
        let px = [w0, (w0 >> 24) | (w1 << 8), (w1 >> 16) | (w2 << 16), w2 >> 8];
        for (out, p) in di.chunks_exact_mut(4).zip(px) {
            out.copy_from_slice(&(p | 0xff00_0000).to_le_bytes());
        }
    }
    for (out, px) in d.into_remainder().chunks_exact_mut(4).zip(s.remainder().chunks_exact(3)) {
        out.copy_from_slice(&[px[0], px[1], px[2], 255]);
    }
}

/// A cached and processed image, in BGRA format
pub struct RenderImage {
    /// The ID associated with this image
    pub id: ImageId,
    /// The scale factor of this image on render.
    pub(crate) scale_factor: f32,
    data: SmallVec<[ImageFrame; 1]>,
    /// Only the first frame of an animation was decoded; the source holds more.
    pub(crate) partial: bool,
    /// Kept once asked for: telling reads every pixel.
    opaque: std::sync::OnceLock<bool>,
    cut_out: std::sync::OnceLock<bool>,
}

impl PartialEq for RenderImage {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for RenderImage {}

impl RenderImage {
    /// Create a new image from the given data.
    pub fn new(data: impl Into<SmallVec<[Frame; 1]>>) -> Self {
        Self::from_frames(data.into().into_iter().map(ImageFrame::Bgra).collect())
    }

    /// An image of frames each held BGRA or palette-indexed.
    pub fn from_frames(data: SmallVec<[ImageFrame; 1]>) -> Self {
        static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

        Self {
            id: ImageId(NEXT_ID.fetch_add(1, SeqCst)),
            scale_factor: 1.0,
            data,
            partial: false,
            opaque: std::sync::OnceLock::new(),
            cut_out: std::sync::OnceLock::new(),
        }
    }

    /// An animation's frames, held packed where that is well worth it.
    pub fn animation(frames: Vec<ImageFrame>) -> Self {
        Self::from_frames(crate::packed::pack(frames).into())
    }

    /// `show` given a frame as held, for a compositor layer to write out in one pass.
    pub fn with_media_frame<R>(&self, frame_index: usize, show: impl FnOnce(crate::MediaFrame<'_>) -> R) -> Option<R> {
        Some(match self.data.get(frame_index)? {
            ImageFrame::Bgra(f) => show(crate::MediaFrame::Bgra(f.buffer().as_raw().as_slice())),
            ImageFrame::Indexed(f) => show(crate::MediaFrame::Indexed { palette: &f.palette, indices: &f.indices }),
            ImageFrame::Bgr(f) => show(crate::MediaFrame::Bgr(&f.pixels)),
            ImageFrame::Packed(f) => {
                let mut pixels = crate::packed::frame_buffer();
                f.strip.unpack(f.index, &mut pixels);
                let shown = show(if f.strip.is_opaque() { crate::MediaFrame::Bgr(&pixels) } else { crate::MediaFrame::Bgra(&pixels) });
                crate::packed::keep_frame_buffer(pixels);
                shown
            }
            #[cfg(any(target_os = "macos", target_os = "ios"))]
            ImageFrame::Yuv(_) => return None,
        })
    }

    /// The frame nearest before `frame_index` that shows without unpacking others first.
    pub fn quick_frame(&self, frame_index: usize) -> usize {
        match self.data.get(frame_index) {
            Some(ImageFrame::Packed(f)) if f.strip.rests() => frame_index - f.index,
            _ => frame_index,
        }
    }

    /// A frame's BGRA pixels: borrowed when held so, expanded otherwise. None for one only the
    /// GPU converts.
    pub fn as_bytes(&self, frame_index: usize) -> Option<Cow<'_, [u8]>> {
        self.data.get(frame_index)?.bgra()
    }

    /// The frame as a decoder's picture, where the GPU converts it.
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    pub fn yuv(&self, frame_index: usize) -> Option<&YuvFrame> {
        match self.data.get(frame_index)? {
            ImageFrame::Yuv(f) => Some(f),
            _ => None,
        }
    }

    /// The frames, a packed strip by its first alone: what shows in any of them is the strip's.
    fn distinct(&self) -> impl Iterator<Item = &ImageFrame> {
        self.data.iter().filter(|f| !matches!(f, ImageFrame::Packed(p) if p.index > 0))
    }

    /// Bytes the frames hold.
    pub fn held_bytes(&self) -> usize {
        self.data.iter().map(ImageFrame::held_bytes).sum()
    }

    /// Whether every frame is fully transparent over pixels `[x0, x1) × [y0, y1)`, clamped to
    /// the frame.
    pub fn clear_in(&self, x0: i32, y0: i32, x1: i32, y1: i32) -> bool {
        self.distinct().all(|frame| {
            let (w, h) = frame.dimensions();
            let (x0, x1) = (x0.clamp(0, w as i32) as usize, x1.clamp(0, w as i32) as usize);
            let (y0, y1) = (y0.clamp(0, h as i32) as usize, y1.clamp(0, h as i32) as usize);
            let w = w as usize;
            match frame {
                ImageFrame::Bgra(f) => {
                    let raw = f.buffer().as_raw();
                    (y0..y1).all(|y| (x0..x1).all(|x| raw[(y * w + x) * 4 + 3] == 0))
                }
                ImageFrame::Indexed(f) => (y0..y1).all(|y| {
                    (x0..x1).all(|x| f.palette[f.indices[y * w + x] as usize].to_ne_bytes()[3] == 0)
                }),
                ImageFrame::Bgr(_) => x0 >= x1 || y0 >= y1,
                ImageFrame::Packed(f) => (y0..y1).all(|y| (x0..x1).all(|x| f.strip.clear(x, y))),
                #[cfg(any(target_os = "macos", target_os = "ios"))]
                ImageFrame::Yuv(_) => x0 >= x1 || y0 >= y1,
            }
        })
    }

    /// The smallest rectangle, in pixels of the first frame, that holds every pixel of every
    /// frame that is not fully transparent, as `[left, top, right, bottom)`; `None` if none is.
    pub fn ink(&self) -> Option<[u32; 4]> {
        let mut ink: Option<[u32; 4]> = None;
        for frame in self.distinct() {
            let (w, h) = frame.dimensions();
            let clear: Box<dyn Fn(u32, u32) -> bool + '_> = match frame {
                ImageFrame::Bgra(f) => {
                    let raw = f.buffer().as_raw();
                    Box::new(move |x, y| raw[(y as usize * w as usize + x as usize) * 4 + 3] == 0)
                }
                ImageFrame::Indexed(f) => {
                    let mut clear = [false; 256];
                    for (i, c) in f.palette.iter().enumerate() {
                        clear[i] = c.to_ne_bytes()[3] == 0;
                    }
                    let indices = &f.indices;
                    Box::new(move |x, y| clear[indices[y as usize * w as usize + x as usize] as usize])
                }
                ImageFrame::Bgr(_) => Box::new(|_, _| false),
                ImageFrame::Packed(f) => Box::new(move |x, y| f.strip.clear(x as usize, y as usize)),
                #[cfg(any(target_os = "macos", target_os = "ios"))]
                ImageFrame::Yuv(_) => Box::new(|_, _| false),
            };
            let row_clear = |y: u32| (0..w).all(|x| clear(x, y));
            let Some(top) = (0..h).find(|&y| !row_clear(y)) else { continue };
            let bottom = (top..h).rev().find(|&y| !row_clear(y)).unwrap_or(top) + 1;
            let [mut l, mut r] = ink.map_or([w, 0], |i| [i[0], i[2]]);
            for y in top..bottom {
                if l == 0 && r == w {
                    break;
                }
                if let Some(x) = (0..l).find(|&x| !clear(x, y)) {
                    l = x;
                }
                if let Some(x) = (r..w).rev().find(|&x| !clear(x, y)) {
                    r = x + 1;
                }
            }
            ink = Some(match ink {
                Some(i) => [l.min(i[0]), top.min(i[1]), r.max(i[2]), bottom.max(i[3])],
                None => [l, top, r, bottom],
            });
            if ink.is_some_and(|i| i == [0, 0, w, h]) {
                break;
            }
        }
        ink
    }

    /// Whether all four corners are clear, so the picture has a shape of its own. Only the
    /// corners are read, once.
    pub fn is_cut_out(&self) -> bool {
        *self.cut_out.get_or_init(|| {
            if self.data.is_empty() {
                return false;
            }
            let size = self.size(0);
            let (w, h) = (size.width.0, size.height.0);
            let (cw, ch) = ((w / 16).max(1), (h / 16).max(1));
            [(0, 0), (w - cw, 0), (0, h - ch), (w - cw, h - ch)].iter().all(|&(x, y)| self.clear_in(x, y, x + cw, y + ch))
        })
    }

    /// Whether every pixel of every frame is opaque.
    pub fn is_opaque(&self) -> bool {
        *self.opaque.get_or_init(|| self.data.iter().all(ImageFrame::is_opaque))
    }

    /// [`Self::is_opaque`] where the answer is at hand: no whole frame is read to find it.
    pub(crate) fn is_known_opaque(&self) -> bool {
        self.opaque.get().copied().unwrap_or_else(|| {
            !self.data.iter().any(|f| matches!(f, ImageFrame::Bgra(_))) && self.is_opaque()
        })
    }

    /// Get the size of this image, in pixels.
    pub fn size(&self, frame_index: usize) -> Size<DevicePixels> {
        self.data
            .get(frame_index)
            .map(|frame| {
                let (width, height) = frame.dimensions();
                size(width.into(), height.into())
            })
            .unwrap_or_default()
    }

    /// Get the size of this image, in pixels for display, adjusted for the scale factor.
    pub(crate) fn render_size(&self, frame_index: usize) -> Size<Pixels> {
        self.size(frame_index)
            .map(|v| (v.0 as f32 / self.scale_factor).into())
    }

    /// Get the delay of this frame from the previous
    pub fn delay(&self, frame_index: usize) -> Delay {
        self.data
            .get(frame_index)
            .map(|frame| frame.delay())
            .unwrap_or(Delay::from_numer_denom_ms(100, 1))
    }

    /// Get the number of frames for this image.
    pub fn frame_count(&self) -> usize {
        self.data.len()
    }

    /// A still cut along `rects`, as `ImageFrame::into_tiles` cuts it, or the image back.
    pub fn into_tiles(mut self, rects: &[[u32; 4]]) -> Result<Vec<Self>, Self> {
        if self.data.len() != 1 {
            return Err(self);
        }
        match self.data.remove(0).into_tiles(rects) {
            Ok(tiles) => Ok(tiles.into_iter().map(|f| Self::from_frames(SmallVec::from_iter([f]))).collect()),
            Err(frame) => {
                self.data.push(frame);
                Err(self)
            }
        }
    }

    /// The frames' BGRA pixel buffers, for a producer to fill again.
    pub fn into_buffers(self) -> Vec<Vec<u8>> {
        self.data
            .into_iter()
            .filter_map(|f| match f {
                ImageFrame::Bgra(f) => Some(f.into_buffer().into_raw()),
                _ => None,
            })
            .collect()
    }
}

impl fmt::Debug for RenderImage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ImageData")
            .field("id", &self.id)
            .field("size", &self.data.first().map(|f| f.dimensions()))
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smallvec::SmallVec;

    #[test]
    fn empty_render_image_does_not_panic() {
        let image = RenderImage::new(SmallVec::new());
        assert_eq!(image.frame_count(), 0);
        assert_eq!(image.size(0), Size::default());
        assert_eq!(image.as_bytes(0), None);
        assert_eq!(image.render_size(0), Size::default());
        assert_eq!(image.delay(0), Delay::from_numer_denom_ms(100, 1));
        let _ = format!("{image:?}");
    }
}
