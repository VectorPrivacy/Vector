//! A self-contained OCR engine. No dependencies.
//!
//! Pipeline: image -> line detection -> line recognition -> layout (chars,
//! words, lines, blocks). Plain Rust, no dependencies; the detector and
//! recognizer graphs are compiled in.

pub mod layout;
pub mod onnx;
pub mod simd;
pub mod ppocr;

pub use layout::{TextResult, Word};

/// A model file (PP-OCRv3's detector or recognizer, converted from ONNX; both Apache-2.0) held
/// where its weights are read in place: the owner's bytes must be 8-aligned, as a memory map or
/// [`Model::copy`] makes them, and stay put while the model lives.
pub struct Model {
    bytes: &'static [u8],
    _owner: Box<dyn Send + Sync>,
}

impl Model {
    /// Takes `owner`'s bytes as they are. Refuses a file that is not a version 2 graph or whose
    /// bytes are not 8-aligned.
    pub fn new<T: AsRef<[u8]> + Send + Sync + 'static>(owner: T) -> Result<Model, &'static str> {
        let b = owner.as_ref();
        if b.len() < 8 || &b[..8] != b"TGNN\x00\x00\x00\x02" {
            return Err("not a version 2 model file");
        }
        if b.as_ptr() as usize % 8 != 0 {
            return Err("model bytes are not 8-aligned");
        }
        // SAFETY: the slice points into memory `owner` keeps in place (a map or a heap buffer,
        // neither moves when `owner` does), and `owner` is held beside it for the model's life.
        let bytes: &'static [u8] = unsafe { std::slice::from_raw_parts(b.as_ptr(), b.len()) };
        Ok(Model { bytes, _owner: Box::new(owner) })
    }

    /// A model copied into aligned memory, for a source that cannot be mapped.
    pub fn copy(bytes: &[u8]) -> Result<Model, &'static str> {
        struct Words(Vec<u64>, usize);
        impl AsRef<[u8]> for Words {
            fn as_ref(&self) -> &[u8] {
                // SAFETY: `u64`s are plain bytes and `self.1` is the length copied in.
                unsafe { std::slice::from_raw_parts(self.0.as_ptr() as *const u8, self.1) }
            }
        }
        let mut words = vec![0u64; bytes.len().div_ceil(8)];
        // SAFETY: the buffer has at least `bytes.len()` bytes.
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), words.as_mut_ptr() as *mut u8, bytes.len()) };
        Model::new(Words(words, bytes.len()))
    }
}

/// The two PP-OCRv3 graphs, parsed once.
pub struct Engine {
    det: onnx::Graph,
    rec: onnx::Graph,
    // Last: the graphs read their weights out of these.
    _models: (Model, Model),
}

impl Engine {
    pub fn new(det: Model, rec: Model) -> Engine {
        Engine { det: onnx::Graph::load(det.bytes), rec: onnx::Graph::load(rec.bytes), _models: (det, rec) }
    }

    /// The accuracy path: PP-OCRv3 det + rec, with the adaptive upscale.
    ///
    /// This is the call an app makes. It is CPU-bound and takes 80-300 ms on a
    /// desktop core for a chat screenshot up to a 2400x1600 photo, so run it
    /// off the UI thread. There is no cancellation: the call returns when it
    /// returns.
    pub fn recognize(&self, img: &ppocr::Rgb) -> TextResult {
        ppocr::recognize(img, &self.det, &self.rec)
    }

    /// The same thing from the bytes a window toolkit already has: 8-bit RGBA
    /// row-major, `w * h * 4` long. Alpha is ignored — a screenshot's
    /// transparent background is treated as whatever colour it carries.
    ///
    /// The caller owns orientation: an image straight off a phone is usually
    /// rotated by an EXIF tag that the decoder did not apply, and this engine
    /// reads what it is given.
    pub fn recognize_rgba(&self, w: usize, h: usize, rgba: &[u8]) -> TextResult {
        debug_assert_eq!(rgba.len(), w * h * 4);
        self.recognize(&ppocr::Rgb::from_rgba(w, h, rgba))
    }

    pub fn detect(&self, img: &ppocr::Rgb) -> Vec<ppocr::Box> {
        ppocr::detect_auto(&self.det, img).1
    }
}

/// Lets the shared worker threads exit; call once the last engine is dropped.
pub use onnx::release_workers;

/// A grayscale image, 8 bits per pixel, row-major.
#[derive(Clone, Debug)]
pub struct Gray {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
}

impl Gray {
    pub fn new(w: usize, h: usize) -> Self {
        Self { w, h, px: vec![0; w * h] }
    }

    pub fn from_rgba(w: usize, h: usize, rgba: &[u8]) -> Self {
        debug_assert_eq!(rgba.len(), w * h * 4);
        let mut px = Vec::with_capacity(w * h);
        for c in rgba.chunks_exact(4) {
            // Rec. 601 luma, integer weights. Alpha is ignored: we want the ink,
            // not the compositing.
            let y = (77 * c[0] as u32 + 150 * c[1] as u32 + 29 * c[2] as u32) >> 8;
            px.push(y as u8);
        }
        Self { w, h, px }
    }

    #[inline]
    pub fn at(&self, x: usize, y: usize) -> u8 {
        self.px[y * self.w + x]
    }

    #[inline]
    pub fn at_clamped(&self, x: isize, y: isize) -> u8 {
        let x = x.clamp(0, self.w as isize - 1) as usize;
        let y = y.clamp(0, self.h as isize - 1) as usize;
        self.px[y * self.w + x]
    }

    /// Bilinear resize. Used to bring a detection crop to a fixed height.
    pub fn resize(&self, nw: usize, nh: usize) -> Self {
        if nw == self.w && nh == self.h {
            return self.clone();
        }
        let mut out = vec![0u8; nw * nh];
        let sx = self.w as f32 / nw as f32;
        let sy = self.h as f32 / nh as f32;
        for y in 0..nh {
            let fy = (y as f32 + 0.5) * sy - 0.5;
            let y0 = fy.floor() as isize;
            let ty = fy - y0 as f32;
            for x in 0..nw {
                let fx = (x as f32 + 0.5) * sx - 0.5;
                let x0 = fx.floor() as isize;
                let tx = fx - x0 as f32;
                let a = self.at_clamped(x0, y0) as f32;
                let b = self.at_clamped(x0 + 1, y0) as f32;
                let c = self.at_clamped(x0, y0 + 1) as f32;
                let d = self.at_clamped(x0 + 1, y0 + 1) as f32;
                let top = a + (b - a) * tx;
                let bot = c + (d - c) * tx;
                out[y * nw + x] = (top + (bot - top) * ty).round().clamp(0.0, 255.0) as u8;
            }
        }
        Self { w: nw, h: nh, px: out }
    }

    /// Crop with clamping at the edges (so a box that overhangs is fine).
    pub fn crop(&self, x0: isize, y0: isize, w: usize, h: usize) -> Self {
        let mut px = Vec::with_capacity(w * h);
        for y in 0..h {
            for x in 0..w {
                px.push(self.at_clamped(x0 + x as isize, y0 + y as isize));
            }
        }
        Self { w, h, px }
    }
}

/// A rectangle in image pixels. Half-open: `[x0, x1) x [y0, y1)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

impl Rect {
    pub fn new(x0: f32, y0: f32, x1: f32, y1: f32) -> Self {
        Self { x0, y0, x1, y1 }
    }

    pub fn from_xywh(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x0: x, y0: y, x1: x + w, y1: y + h }
    }

    pub fn w(&self) -> f32 {
        self.x1 - self.x0
    }

    pub fn h(&self) -> f32 {
        self.y1 - self.y0
    }

    pub fn cx(&self) -> f32 {
        (self.x0 + self.x1) * 0.5
    }

    pub fn cy(&self) -> f32 {
        (self.y0 + self.y1) * 0.5
    }

    pub fn union(&self, o: &Rect) -> Rect {
        Rect {
            x0: self.x0.min(o.x0),
            y0: self.y0.min(o.y0),
            x1: self.x1.max(o.x1),
            y1: self.y1.max(o.y1),
        }
    }

    pub fn intersects(&self, o: &Rect) -> bool {
        self.x0 < o.x1 && o.x0 < self.x1 && self.y0 < o.y1 && o.y0 < self.y1
    }

    /// Vertical overlap of two rects, in pixels.
    pub fn v_overlap(&self, o: &Rect) -> f32 {
        (self.y1.min(o.y1) - self.y0.max(o.y0)).max(0.0)
    }

    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x0 && x <= self.x1 && y >= self.y0 && y <= self.y1
    }

    /// Grow by `d` on every side.
    pub fn expand(&self, d: f32) -> Rect {
        Rect { x0: self.x0 - d, y0: self.y0 - d, x1: self.x1 + d, y1: self.y1 + d }
    }
}
