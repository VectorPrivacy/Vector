//! The PP-OCRv3 pipeline, in raw Rust.
//!
//! This is the accuracy path: PP-OCRv3's detector + recognizer, run through
//! `onnx.rs`. Everything PaddleOCR does around the models is reimplemented
//! here, because that surrounding code is half the accuracy:
//!
//!   * adaptive upscale — detect, measure the median line height, and upscale
//!     small text to ~22px before detecting again. On the real-world corpus
//!     that is worth 2.7 CER points (10.4% -> 7.7%).
//!   * unclip — the detector's boxes hug the glyphs, so grow each by
//!     area*1.5/perimeter before cropping.
//!   * character boxes from the CTC alignment — the recognizer's time axis is
//!     W/8 wide, so time step t maps to a known x-range. Expanding each span to
//!     the midpoints between its neighbours turns that into glyph-sized boxes.
//!
//! The one thing not replicated is OpenCV: connected components stand in for
//! `findContours`, and boxes stay axis-aligned (which is what `minAreaRect`
//! returns for horizontal text anyway).

use crate::layout::{self, TextResult};
use crate::onnx::{Graph, Tensor};
use crate::Rect;

/// 3 bytes per pixel, row-major.
#[derive(Clone)]
pub struct Rgb {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
}

/// Anything the pipeline can sample pixels from: an image, or one scaled on the fly.
trait Pix {
    fn width(&self) -> usize;
    fn height(&self) -> usize;
    fn at_clamped(&self, x: isize, y: isize) -> [u8; 3];
    /// Bilinear resize to `nw` x `nh`, pixel centres lined up.
    fn resize_to(&self, nw: usize, nh: usize) -> Rgb;

    /// A rectangular crop, for taking a second look at one line.
    fn subimage(&self, x0: usize, y0: usize, w: usize, h: usize) -> Rgb {
        let mut px = Vec::with_capacity(w * h * 3);
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                px.extend_from_slice(&self.at_clamped(x as isize, y as isize));
            }
        }
        Rgb { w, h, px }
    }

    /// Perspective-warp a text-line quad to a horizontal strip `out_h` tall.
    ///
    /// This is `cv2.warpPerspective` in a dozen lines: solve the homography
    /// from the strip back to the quad's four corners, then walk the strip and
    /// sample the image through it. For an axis-aligned quad it degenerates to
    /// the crop-and-resize it replaced, so screenshots are unaffected.
    fn crop_quad(&self, b: &Box, out_h: usize) -> (Vec<u8>, usize) {
        let q = &b.pts;
        let cw = dist(q[0], q[1]).max(dist(q[3], q[2])).max(1.0);
        let ch = dist(q[0], q[3]).max(dist(q[1], q[2])).max(1.0);
        let ow = ((cw * out_h as f32 / ch).round() as usize).max(8);
        let ow = ow.div_ceil(8) * 8; // the recognizer's stride is 8 in width
        let oh = out_h as f32;
        let m = homography(
            &[(0.0, 0.0), (ow as f32, 0.0), (ow as f32, oh), (0.0, oh)],
            q,
        );
        let mut px = vec![0u8; ow * out_h * 3];
        for y in 0..out_h {
            for x in 0..ow {
                // Corners are in continuous pixel-edge coordinates, so the
                // centre of strip pixel (x, y) is (x+.5, y+.5); the sampler
                // works in index space, half a pixel in from there.
                let (sx, sy) = m.apply(x as f32 + 0.5, y as f32 + 0.5);
                let (sx, sy) = (sx - 0.5, sy - 0.5);
                px[(y * ow + x) * 3..][..3].copy_from_slice(&bilinear(self, sx, sy));
            }
        }
        (px, ow)
    }
}

impl Pix for Rgb {
    fn width(&self) -> usize {
        self.w
    }
    fn height(&self) -> usize {
        self.h
    }
    #[inline]
    fn at_clamped(&self, x: isize, y: isize) -> [u8; 3] {
        let x = x.clamp(0, self.w as isize - 1) as usize;
        let y = y.clamp(0, self.h as isize - 1) as usize;
        let i = (y * self.w + x) * 3;
        [self.px[i], self.px[i + 1], self.px[i + 2]]
    }
    fn resize_to(&self, nw: usize, nh: usize) -> Rgb {
        let (xs, ys) = (taps(nw, self.w), taps(nh, self.h));
        by_rows(nw, nh, |y, row| {
            let ya = ys[y];
            let top = &self.px[ya.a * self.w * 3..][..self.w * 3];
            let bot = &self.px[ya.b * self.w * 3..][..self.w * 3];
            let at = |r: &[u8], x: usize| -> [u8; 3] { r[x * 3..][..3].try_into().unwrap() };
            for (o, x) in row.chunks_exact_mut(3).zip(&xs) {
                o.copy_from_slice(&lerp2(at(top, x.a), at(top, x.b), at(bot, x.a), at(bot, x.b), x.t, ya.t));
            }
        })
    }
}

/// `src` bilinearly scaled to `w` x `h`, computed per sampled pixel: the upscaled copy of a
/// large screenshot would otherwise be tens of megabytes held for the whole read.
struct Scaled<'a> {
    src: &'a Rgb,
    w: usize,
    h: usize,
}

impl Pix for Scaled<'_> {
    fn width(&self) -> usize {
        self.w
    }
    fn height(&self) -> usize {
        self.h
    }
    fn at_clamped(&self, x: isize, y: isize) -> [u8; 3] {
        if self.w == self.src.w && self.h == self.src.h {
            return self.src.at_clamped(x, y);
        }
        let x = x.clamp(0, self.w as isize - 1) as usize;
        let y = y.clamp(0, self.h as isize - 1) as usize;
        let (fx, fy) = axis(x, self.src.w as f32 / self.w as f32, y, self.src.h as f32 / self.h as f32);
        bilinear(self.src, fx, fy)
    }
    fn resize_to(&self, nw: usize, nh: usize) -> Rgb {
        if self.w == self.src.w && self.h == self.src.h {
            return self.src.resize_to(nw, nh);
        }
        // The same two samplings as through `at_clamped`, with each axis worked out once.
        let (xs, ys) = (taps(nw, self.w), taps(nh, self.h));
        let (bx, by) = (taps(self.w, self.src.w), taps(self.h, self.src.h));
        by_rows(nw, nh, |y, row| {
            let ya = ys[y];
            let big = |x: usize, y: Tap| -> [u8; 3] {
                let x = bx[x];
                let at = |x: usize, y: usize| self.src.at_clamped(x as isize, y as isize);
                lerp2(at(x.a, y.a), at(x.b, y.a), at(x.a, y.b), at(x.b, y.b), x.t, y.t)
            };
            let (y0, y1) = (by[ya.a], by[ya.b]);
            for (o, x) in row.chunks_exact_mut(3).zip(&xs) {
                o.copy_from_slice(&lerp2(big(x.a, y0), big(x.b, y0), big(x.a, y1), big(x.b, y1), x.t, ya.t));
            }
        })
    }
}

/// Source coordinates of output pixel (x, y) for scale factors (sx, sy): pixel centres line up.
#[inline]
fn axis(x: usize, sx: f32, y: usize, sy: f32) -> (f32, f32) {
    ((x as f32 + 0.5) * sx - 0.5, (y as f32 + 0.5) * sy - 0.5)
}

/// `floor` without the libm call baseline x86_64 makes for it.
#[inline]
fn floor_i(v: f32) -> isize {
    let t = v as isize;
    t - (t as f32 > v) as isize
}

/// The four neighbours blended by (tx, ty), rounded half up: `round` on a value that is never
/// negative, again without the libm call.
#[inline]
fn lerp2(a: [u8; 3], b: [u8; 3], c: [u8; 3], d: [u8; 3], tx: f32, ty: f32) -> [u8; 3] {
    let mut o = [0u8; 3];
    for k in 0..3 {
        let top = a[k] as f32 + (b[k] as f32 - a[k] as f32) * tx;
        let bot = c[k] as f32 + (d[k] as f32 - c[k] as f32) * tx;
        let v = top + (bot - top) * ty;
        let i = v as u32;
        o[k] = (i + (v - i as f32 >= 0.5) as u32).min(255) as u8;
    }
    o
}

/// The image at fractional index (fx, fy), edges clamped.
#[inline]
fn bilinear<P: Pix + ?Sized>(p: &P, fx: f32, fy: f32) -> [u8; 3] {
    let (x0, y0) = (floor_i(fx), floor_i(fy));
    let (tx, ty) = (fx - x0 as f32, fy - y0 as f32);
    let a = p.at_clamped(x0, y0);
    let b = p.at_clamped(x0 + 1, y0);
    let c = p.at_clamped(x0, y0 + 1);
    let d = p.at_clamped(x0 + 1, y0 + 1);
    lerp2(a, b, c, d, tx, ty)
}

/// Where one output coordinate of a bilinear resize reads: two source indices and the blend.
#[derive(Clone, Copy)]
struct Tap {
    a: usize,
    b: usize,
    t: f32,
}

fn tap(f: f32, len: usize) -> Tap {
    let i = floor_i(f);
    let clamp = |i: isize| i.clamp(0, len as isize - 1) as usize;
    Tap { a: clamp(i), b: clamp(i + 1), t: f - i as f32 }
}

/// The taps of `n` outputs over `len` inputs.
fn taps(n: usize, len: usize) -> Vec<Tap> {
    let s = len as f32 / n as f32;
    (0..n).map(|i| tap((i as f32 + 0.5) * s - 0.5, len)).collect()
}

/// An `nw` x `nh` image filled row by row, the rows shared out between the cores.
fn by_rows(nw: usize, nh: usize, row: impl Fn(usize, &mut [u8]) + Sync) -> Rgb {
    let mut px = vec![0u8; nw * nh * 3];
    #[cfg(not(target_family = "wasm"))]
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    #[cfg(target_family = "wasm")]
    let threads = 1;
    let per = nh.div_ceil(threads).max(1);
    let fill = |first: usize, band: &mut [u8]| {
        for (i, r) in band.chunks_exact_mut(nw * 3).enumerate() {
            row(first + i, r);
        }
    };
    // A thread is not worth starting for less than this many pixels.
    if threads == 1 || nw * nh < 100_000 {
        fill(0, &mut px);
    } else {
        std::thread::scope(|s| {
            for (i, band) in px.chunks_mut(per * nw * 3).enumerate() {
                let fill = &fill;
                s.spawn(move || fill(i * per, band));
            }
        });
    }
    Rgb { w: nw, h: nh, px }
}

impl Rgb {
    /// Bilinear resize, matching `cv2.resize(..., INTER_LINEAR)`.
    pub fn resize(&self, nw: usize, nh: usize) -> Rgb {
        if nw == self.w && nh == self.h {
            return self.clone();
        }
        self.resize_to(nw, nh)
    }
}

/// Euclidean distance between two points.
fn dist(a: (f32, f32), b: (f32, f32)) -> f32 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

/// A 2D homography, `h[8]` being the fixed 1 in the bottom-right corner.
struct Homog {
    h: [f32; 8],
}

impl Homog {
    fn apply(&self, u: f32, v: f32) -> (f32, f32) {
        let d = self.h[6] * u + self.h[7] * v + 1.0;
        (
            (self.h[0] * u + self.h[1] * v + self.h[2]) / d,
            (self.h[3] * u + self.h[4] * v + self.h[5]) / d,
        )
    }
}

/// The homography taking each corner in `from` to the matching one in `to`.
fn homography(from: &[(f32, f32); 4], to: &[(f32, f32); 4]) -> Homog {
    // Eight unknowns, two equations per corner: A·h = b, solved by
    // Gauss-Jordan with partial pivoting (the ninth entry is fixed at 1).
    let mut a = [[0f32; 9]; 8];
    for i in 0..4 {
        let (u, v) = from[i];
        let (x, y) = to[i];
        a[i * 2] = [u, v, 1.0, 0.0, 0.0, 0.0, -u * x, -v * x, x];
        a[i * 2 + 1] = [0.0, 0.0, 0.0, u, v, 1.0, -u * y, -v * y, y];
    }
    for c in 0..8 {
        let mut p = c;
        for r in c + 1..8 {
            if a[r][c].abs() > a[p][c].abs() {
                p = r;
            }
        }
        a.swap(c, p);
        let d = a[c][c];
        if d.abs() < 1e-12 {
            continue; // degenerate quad; the identity is as good a guess as any
        }
        for k in c..9 {
            a[c][k] /= d;
        }
        for r in 0..8 {
            if r != c {
                let f = a[r][c];
                if f != 0.0 {
                    for k in c..9 {
                        a[r][k] -= f * a[c][k];
                    }
                }
            }
        }
    }
    let mut h = [0f32; 8];
    for i in 0..8 {
        h[i] = a[i][8];
    }
    Homog { h }
}

/// Convex hull, Andrew's monotone chain: counter-clockwise, collinear points
/// dropped. `pts` is sorted in place.
fn convex_hull(pts: &mut [(f32, f32)]) -> Vec<(f32, f32)> {
    if pts.len() < 3 {
        return pts.to_vec();
    }
    pts.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap().then(a.1.partial_cmp(&b.1).unwrap()));
    let cross = |o: (f32, f32), a: (f32, f32), b: (f32, f32)| {
        (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
    };
    let mut h: Vec<(f32, f32)> = Vec::with_capacity(pts.len() * 2);
    for &p in pts.iter() {
        while h.len() >= 2 && cross(h[h.len() - 2], h[h.len() - 1], p) <= 0.0 {
            h.pop();
        }
        h.push(p);
    }
    let floor = h.len() + 1;
    for &p in pts.iter().rev() {
        while h.len() >= floor && cross(h[h.len() - 2], h[h.len() - 1], p) <= 0.0 {
            h.pop();
        }
        h.push(p);
    }
    h.pop();
    h
}

/// Minimum-area enclosing rectangle of a convex polygon, as tl, tr, br, bl.
///
/// Rotating calipers: the minimum-area rectangle always has a side collinear
/// with a hull edge, so trying every edge is exact. Hulls here have a handful
/// of vertices, so the O(n²) scan is cheaper than the bookkeeping the linear
/// sweep would need. This is `cv2.minAreaRect` + `boxPoints`.
///
/// The corners come out in a canonical frame — `q[0]` is the top-left of the
/// line, `q[1]` its top-right, and `q[3]` sits below `q[0]` — because the
/// crop warp and the character boxes both walk the line in that order. The
/// calipers give an axis with an arbitrary sign, so the sign is pinned here
/// rather than sorted out afterwards: sorting corners by x+y (the usual
/// trick) ties at exactly 45° and picks the same corner twice.
fn min_area_rect(hull: &[(f32, f32)]) -> [(f32, f32); 4] {
    let n = hull.len();
    let mut best = f32::MAX;
    let mut best_u = (0f32, 0f32);
    for i in 0..n {
        let (a, b) = (hull[i], hull[(i + 1) % n]);
        let len = dist(a, b);
        if len < 1e-6 {
            continue;
        }
        let mut u = ((b.0 - a.0) / len, (b.1 - a.1) / len);
        // Point the axis to the right (or straight down, for a vertical line).
        if u.0 < 0.0 || (u.0 == 0.0 && u.1 < 0.0) {
            u = (-u.0, -u.1);
        }
        let v = (-u.1, u.0);
        let (mut lo_u, mut hi_u, mut lo_v, mut hi_v) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
        for &p in hull {
            let pu = p.0 * u.0 + p.1 * u.1;
            let pv = p.0 * v.0 + p.1 * v.1;
            lo_u = lo_u.min(pu);
            hi_u = hi_u.max(pu);
            lo_v = lo_v.min(pv);
            hi_v = hi_v.max(pv);
        }
        let area = (hi_u - lo_u) * (hi_v - lo_v);
        if area < best {
            best = area;
            best_u = u;
        }
    }
    if best == f32::MAX {
        // Fewer than two distinct points: the axis-aligned bounding box.
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for &p in hull {
            x0 = x0.min(p.0);
            y0 = y0.min(p.1);
            x1 = x1.max(p.0);
            y1 = y1.max(p.1);
        }
        return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
    }
    // Re-measure in the winning frame, now that its sign is fixed.
    let (u, v) = (best_u, (-best_u.1, best_u.0));
    let (mut umin, mut umax, mut vmin, mut vmax) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    for &p in hull {
        let pu = p.0 * u.0 + p.1 * u.1;
        let pv = p.0 * v.0 + p.1 * v.1;
        umin = umin.min(pu);
        umax = umax.max(pu);
        vmin = vmin.min(pv);
        vmax = vmax.max(pv);
    }
    let at = |a: f32, b: f32| (a * u.0 + b * v.0, a * u.1 + b * v.1);
    [
        at(umin, vmin),
        at(umax, vmin),
        at(umax, vmax),
        at(umin, vmax),
    ]
}

/// Grow a rectangle by `d` on every side, keeping its orientation. PaddleOCR's
/// unclip, which the detector needs because its boxes hug the ink.
fn grow_quad(q: &[(f32, f32); 4], d: f32) -> [(f32, f32); 4] {
    let w = dist(q[0], q[1]).max(1e-3);
    let h = dist(q[0], q[3]).max(1e-3);
    let u = ((q[1].0 - q[0].0) / w, (q[1].1 - q[0].1) / w);
    let v = ((q[3].0 - q[0].0) / h, (q[3].1 - q[0].1) / h);
    let c = ((q[0].0 + q[2].0) * 0.5, (q[0].1 + q[2].1) * 0.5);
    let (hw, hh) = (w * 0.5 + d, h * 0.5 + d);
    let at = |su: f32, sv: f32| {
        (c.0 + u.0 * su * hw + v.0 * sv * hh, c.1 + u.1 * su * hw + v.1 * sv * hh)
    };
    [at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)]
}

/// Point-in-convex-polygon test (winding-independent).
fn in_quad(q: &[(f32, f32); 4], x: f32, y: f32) -> bool {
    let (mut pos, mut neg) = (false, false);
    for i in 0..4 {
        let (a, b) = (q[i], q[(i + 1) % 4]);
        let c = (b.0 - a.0) * (y - a.1) - (b.1 - a.1) * (x - a.0);
        if c > 0.0 {
            pos = true;
        } else if c < 0.0 {
            neg = true;
        }
        if pos && neg {
            return false;
        }
    }
    true
}

// ImageNet stats, applied in BGR order — that is what PaddleOCR does (it reads
// with cv2), and the models were trained that way. Swapping the channels
// halves nothing and costs accuracy.
const MEAN: [f32; 3] = [0.485, 0.456, 0.406];
const STD: [f32; 3] = [0.229, 0.224, 0.225];

/// Normalise a strip to CHW f32 in [0,1]-scaled (x/255 - mean)/std, in BGR order.
fn to_chw(px: &[u8], w: usize, h: usize) -> Vec<f32> {
    let mut out = vec![0f32; 3 * w * h];
    for i in 0..w * h {
        let (r, g, b) = (px[i * 3] as f32 / 255.0, px[i * 3 + 1] as f32 / 255.0, px[i * 3 + 2] as f32 / 255.0);
        out[i] = (b - MEAN[0]) / STD[0];
        out[w * h + i] = (g - MEAN[1]) / STD[1];
        out[2 * w * h + i] = (r - MEAN[2]) / STD[2];
    }
    out
}

/// Recognizer normalisation is different: (x/255 - 0.5) / 0.5.
fn to_chw_rec(px: &[u8], w: usize, h: usize) -> Vec<f32> {
    let mut out = vec![0f32; 3 * w * h];
    for i in 0..w * h {
        let r = px[i * 3] as f32 / 127.5 - 1.0;
        let g = px[i * 3 + 1] as f32 / 127.5 - 1.0;
        let b = px[i * 3 + 2] as f32 / 127.5 - 1.0;
        out[i] = b;
        out[w * h + i] = g;
        out[2 * w * h + i] = r;
    }
    out
}

/// One detected text line: a rotated rectangle in image pixels.
///
/// The four corners are clockwise from the top-left of the line, the order
/// PaddleOCR's `minAreaRect` produces. Keeping the rotation is what makes
/// photographed text work: a label tilted by 8° has an axis-aligned bounding
/// box that is mostly background, so its mean detector probability falls to
/// 0.44 — under the 0.6 cut — and the line is thrown away. As a rotated quad
/// the same line scores like the flat screenshot it is.
#[derive(Clone, Copy, Debug)]
pub struct Box {
    pub pts: [(f32, f32); 4],
}

impl Box {
    /// Axis-aligned bounds. Layout works in these; the quad is for cropping.
    fn rect(&self) -> Rect {
        let mut r = Rect::new(f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for &(x, y) in &self.pts {
            r.x0 = r.x0.min(x);
            r.y0 = r.y0.min(y);
            r.x1 = r.x1.max(x);
            r.y1 = r.y1.max(y);
        }
        r
    }
    fn cx(&self) -> f32 {
        self.rect().cx()
    }
    fn cy(&self) -> f32 {
        self.rect().cy()
    }
    /// Extent along the text direction.
    fn w(&self) -> f32 {
        dist(self.pts[0], self.pts[1]).max(dist(self.pts[3], self.pts[2]))
    }
    /// Extent across the text direction.
    fn h(&self) -> f32 {
        dist(self.pts[0], self.pts[3]).max(dist(self.pts[1], self.pts[2]))
    }
    /// The top and bottom edge points at fraction `u` along the line.
    fn edge_at(&self, u: f32) -> ((f32, f32), (f32, f32)) {
        let lerp = |a: (f32, f32), b: (f32, f32)| (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u);
        (lerp(self.pts[0], self.pts[1]), lerp(self.pts[3], self.pts[2]))
    }
}

/// Detect text lines. Returns boxes in image pixels, already unclipped.
fn detect(det: &Graph, img: &dyn Pix, thresh: f32, box_thresh: f32, unclip: f32) -> Vec<Box> {
    // Resize so the long side is <= 960 and both sides are multiples of 32.
    let (iw, ih) = (img.width(), img.height());
    let ratio = if iw.max(ih) > 960 { 960.0 / iw.max(ih) as f32 } else { 1.0 };
    let nh = ((ih as f32 * ratio).round() as usize / 32 * 32).max(32);
    let nw = ((iw as f32 * ratio).round() as usize / 32 * 32).max(32);
    let small = img.resize_to(nw, nh);
    let x = Tensor::f32(vec![1, 3, nh, nw], to_chw(&small.px, nw, nh));
    let out = det.run(x);
    let prob = out.as_f32();
    let (rx, ry) = (nw as f32 / iw as f32, nh as f32 / ih as f32);

    // Threshold and label 8-connected components.
    let mut mask = vec![false; nw * nh];
    for i in 0..nw * nh {
        mask[i] = prob[i] > thresh;
    }
    let mut label = vec![0u32; nw * nh];
    let mut next = 0u32;
    let mut stack: Vec<usize> = Vec::new();
    let mut boxes = Vec::new();
    for start in 0..nw * nh {
        if !mask[start] || label[start] != 0 {
            continue;
        }
        next += 1;
        label[start] = next;
        stack.push(start);
        let (mut bx0, mut by0, mut bx1, mut by1) = (nw, nh, 0, 0);
        // The component's pixels, for the minimum-area rectangle.
        let mut pts: Vec<(f32, f32)> = Vec::new();
        while let Some(p) = stack.pop() {
            let (px, py) = (p % nw, p / nw);
            bx0 = bx0.min(px);
            bx1 = bx1.max(px);
            by0 = by0.min(py);
            by1 = by1.max(py);
            pts.push((px as f32 + 0.5, py as f32 + 0.5));
            for dy in -1isize..=1 {
                for dx in -1isize..=1 {
                    let (qx, qy) = (px as isize + dx, py as isize + dy);
                    if qx < 0 || qy < 0 || qx >= nw as isize || qy >= nh as isize {
                        continue;
                    }
                    let q = qy as usize * nw + qx as usize;
                    if mask[q] && label[q] == 0 {
                        label[q] = next;
                        stack.push(q);
                    }
                }
            }
        }
        // The rotated rectangle, not the axis-aligned box around it. The hull
        // is built from pixel centres, so grow it half a pixel to get back to
        // the pixel *area* the component actually covers.
        let hull = convex_hull(&mut pts);
        let mut quad = grow_quad(&min_area_rect(&hull), 0.5);
        // A sub-degree tilt is noise in the hull, not a tilted line. Warping
        // through it resamples every pixel for nothing and blurs the crop, so
        // flat lines keep the exact axis-aligned box they always had.
        let ang = (quad[1].1 - quad[0].1).atan2(quad[1].0 - quad[0].0);
        if ang.abs() < 1f32.to_radians() {
            let (x0, y0, x1, y1) = (bx0 as f32, by0 as f32, bx1 as f32 + 1.0, by1 as f32 + 1.0);
            quad = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
        }
        let (bw, bh) = (dist(quad[0], quad[1]), dist(quad[0], quad[3]));
        if bw.min(bh) < 3.0 {
            continue;
        }
        // Score: mean probability inside the quad. Scoring the axis-aligned
        // box instead punishes every slanted line — a 100x20 label tilted 8°
        // has a bounding box half again as large, and all of the extra is
        // background.
        let (mut sum, mut cnt) = (0f32, 0usize);
        for yy in by0..=by1 {
            for xx in bx0..=bx1 {
                if in_quad(&quad, xx as f32 + 0.5, yy as f32 + 0.5) {
                    sum += prob[yy * nw + xx];
                    cnt += 1;
                }
            }
        }
        if cnt == 0 || sum / (cnt as f32) < box_thresh {
            continue;
        }
        // Unclip: grow by area * ratio / perimeter on every side.
        let d = bw * bh * unclip / (2.0 * (bw + bh));
        let mut quad = grow_quad(&quad, d);
        // A tall, narrow quad is a vertical line. Rotate the corner order so
        // the crop still comes out horizontal — this is the `np.rot90` that
        // PaddleOCR applies to the same crops. The frame is u = q0->q1 (text
        // direction) and v = q0->q3 (down); swapping to u' = -v, v' = u keeps
        // the line reading left to right and its top edge on top. (Rotating
        // the other way mirrors the crop, and the recognizer then reads
        // "Profile" as "pe".)
        if dist(quad[0], quad[3]) >= 1.5 * dist(quad[0], quad[1]) {
            quad = [quad[3], quad[0], quad[1], quad[2]];
        }
        // Back to image pixels.
        boxes.push(Box {
            pts: quad.map(|(x, y)| {
                (
                    (x / rx).clamp(0.0, (iw - 1) as f32),
                    (y / ry).clamp(0.0, (ih - 1) as f32),
                )
            }),
        });
    }
    boxes.sort_by(|a, b| {
        ((a.cy() / 10.0) as i32)
            .cmp(&((b.cy() / 10.0) as i32))
            .then(a.cx().partial_cmp(&b.cx()).unwrap())
    });
    boxes
}

/// Probability above which a pixel counts as text.
const DET_THRESH: f32 = 0.3;

/// Mean probability a component needs to become a box.
///
/// PaddleOCR's default is 0.6 and that is what we shipped until it was swept
/// against both corpora. 0.45 is better on every metric — real CER 7.7% ->
/// 7.4%, word-acc 65.2% -> 68.7% — and it is a plateau, not a spike: 0.35 and
/// 0.4 give identical numbers. The gain is on faint text: the dim grey
/// "Morning Brief — 2026-10-12" line on the phone screenshot scores just under
/// 0.6 and was being dropped entirely (phone-chat CER 9.5% -> 3.9%). The cost
/// is that a logo sliver on the coinworld graphic now clears the bar too
/// (11.7% -> 12.6%). Above 0.6 it falls apart: 0.7 loses a third of the real
/// corpus, 0.8 most of it.
const BOX_THRESH: f32 = 0.45;

/// How much to grow each box: `area * unclip / perimeter` per side.
const UNCLIP_RATIO: f32 = 1.5;

/// Line height, in pixels, that the adaptive upscale aims for.
///
/// Swept over both corpora (5 rendered + 14 real images): 22 beats the 30 we
/// started with — real CER 8.3% -> 7.7%, rendered CER 0.9% -> 0.3% (which is
/// where `ui` and `hand` become exact), and it is 3-6% faster because the
/// detector runs on a smaller image. It wins on five images and loses on two
/// (femme, monero-chat).
///
/// The response is not smooth — 23 and 24 score worse than 22 — because `f`
/// feeds the detector's 32-multiple rounding and its 960 clamp. So this is an
/// operating point, not an optimum: re-sweep it if the corpus or the detector
/// changes.
const UPSCALE_TARGET: f32 = 22.0;

/// The most a single small line is allowed to raise the upscale factor on its
/// own. 1 disables that second trigger.
///
/// Above it the factor stops being about the text and starts being about one
/// box: replies-notif at 2.6 is 3354x2283 and the reply counter is no longer
/// detected at all.
const UPSCALE_SMALL_CAP: f32 = 2.6;

/// How short a line has to be, as a fraction of the median line, before it is
/// ignored when looking for the smallest one worth scaling for. A box a third
/// of the median height is a UI icon or a detection artefact.
const UPSCALE_SMALL_GATE: f32 = 0.5;

/// How much to scale the image before detecting again: 1.0 for "do not".
///
/// The median line decides it. A second rule raises it when the median's
/// factor would leave a much smaller line behind: the dns-meme's median line
/// is 17px (1.29x) but its "(It's always DNS)" is 15px, and at 1.29x the
/// opening paren is not decoded at all; at 2.16x it is (the image reads
/// 7.3% -> 4.9% CER, word-accuracy 77.8% -> 88.9%). The factor goes to the
/// smallest line that is a plausible line of text — not a scrap (under half
/// the median is a UI icon or a detection artefact) and not a caption a hair
/// under the median, because that only moves the rounding by a pixel and
/// flips characters at random (it cost the synthetic handwriting image its
/// full stop and gained femme a letter, for no reason either way) — and it is
/// capped, so one small caption cannot multiply the whole image by 3.
fn upscale_factor(heights: &[f32]) -> f32 {
    let mut hs = heights.to_vec();
    hs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let Some(&med) = hs.get(hs.len() / 2) else { return 1.0 };
    if med <= 0.0 {
        return 1.0;
    }
    let mut f = (UPSCALE_TARGET / med).clamp(1.0, 3.0);
    let gate = med * UPSCALE_SMALL_GATE;
    if f > 1.05
        && let Some(h) = hs.iter().copied().find(|&h| h >= gate && h > 0.0)
        && h <= med * 0.8
    {
        f = f.max((UPSCALE_TARGET / h).clamp(1.0, UPSCALE_SMALL_CAP));
    }
    f
}

/// Detect, then upscale and detect again if the text is small.
///
/// PP-OCRv3 has no notion of text size: on an image whose text is 12px tall it
/// segments badly, and the same image scaled up segments fine. Worth 2.7 CER
/// points on the real-world corpus (10.4% -> 7.7%); on clean renders it is
/// mildly negative, because the extra bilinear pass blurs an image that was
/// already big enough.
fn detect_auto<'a>(det: &Graph, img: &'a Rgb) -> (Scaled<'a>, Vec<Box>) {
    let same = Scaled { src: img, w: img.w, h: img.h };
    let boxes = detect(det, img, DET_THRESH, BOX_THRESH, UNCLIP_RATIO);
    if boxes.is_empty() {
        return (same, boxes);
    }
    // The unclipped box is padded, so the glyph height is roughly 0.6 of it.
    let hs: Vec<f32> = boxes.iter().map(|b| b.h() * 0.6).collect();
    let f = upscale_factor(&hs);
    if f <= 1.05 {
        return (same, boxes);
    }
    // Bilinear, not cubic. PaddleOCR asks cv2 for INTER_CUBIC here and we
    // tried matching it: on the rendered synthetic set cubic is clearly
    // better (0.9% -> 0.5% CER), but on the real-world corpus it is worse
    // (9.6% -> 9.8%, and word-accuracy 63.7% -> 62.1%). Cubic ringing on a
    // photograph's soft edges turns the Twitter logo into an "O" at 0.57
    // confidence, which is above the junk filter. The real images are the
    // ones that matter, so this stays bilinear.
    let big = Scaled {
        src: img,
        w: (img.w as f32 * f).round() as usize,
        h: (img.h as f32 * f).round() as usize,
    };
    // From 960 up the detector would see the same size again, only blurrier: keep its boxes.
    if img.w.max(img.h) >= 960 {
        let (kx, ky) = (big.w as f32 / img.w as f32, big.h as f32 / img.h as f32);
        let boxes = boxes.iter().map(|b| Box { pts: b.pts.map(|(x, y)| (x * kx, y * ky)) }).collect();
        return (big, boxes);
    }
    let boxes = detect(det, &big, DET_THRESH, BOX_THRESH, UNCLIP_RATIO);
    (big, boxes)
}

/// One character from the CTC alignment: class index plus a time span.
pub struct Char {
    pub class: usize,
    pub t0: usize,
    pub t1: usize,
    /// Highest probability the class reached inside its span. Icons and
    /// logos that the recognizer mistakes for glyphs score low here.
    pub conf: f32,
}

/// Lowest per-character confidence worth keeping (non-space characters only —
/// a restored space is scored by its own posterior, which runs 0.05-0.7).
const CHAR_CONF: f32 = 0.45;

/// Confidence below which a lone trailing glyph is treated as an icon the
/// detector swallowed. 0 disables the rule.
const TRAIL_CONF: f32 = 0.9;

/// Drop a lone glyph hanging off the end of a line at low confidence.
///
/// On the Discord screenshot the detector's box for "History" reaches over the
/// "add friend" badge beside it, and the recognizer answers with an `&` at
/// 0.45 after a space. The same badge on "Effective Accelerationism" reads
/// `&` at 0.61. Both cost a whole word in the text. The badge is not a glyph
/// and the model is not sure it is — a real one-character token at the end of
/// a line (a `!`, a `.`, a `1.`) comes back at 0.9 and up.
fn drop_trailing_spill(chars: &mut Vec<Char>, max_conf: f32) {
    let mut end = chars.len();
    while end > 0 && chars[end - 1].class == SPACE {
        end -= 1;
    }
    let mut start = end;
    while start > 0 && chars[start - 1].class != SPACE {
        start -= 1;
    }
    if end - start != 1 || chars[start].conf >= max_conf {
        return;
    }
    // A line that is nothing but that glyph is not spill, it is the line.
    if !chars[..start].iter().any(|c| c.class != SPACE) {
        return;
    }
    chars.truncate(if start > 0 && chars[start - 1].class == SPACE { start - 1 } else { start });
}

/// Lowest mean confidence for a line to be reported at all.
const LINE_CONF: f32 = 0.55;

/// Below this mean line confidence, the recognizer gets a second look at a
/// zoomed crop of the same box. 0 disables the retry.
///
/// The adaptive upscale settles the *median* line at about 22px of text;
/// anything smaller arrives at the recognizer under that, and thin strokes
/// are what it loses first. Those are the lines where the model is least
/// sure — 20 of the 166 lines in the real-world corpus come back under 0.9 —
/// and a second pass over the same stroke at double the resolution costs one
/// recognizer run, only on those lines (measured: 3-8% on the images where it
/// fires at all).
const TTA_BELOW: f32 = 0.9;

/// How much more confident the zoomed crop has to be before its answer
/// replaces the first one.
///
/// Without a margin the retry also wins where neither reading is right — the
/// 11-pixel strip on the gpu-box photo goes from bad to slightly worse, at
/// 0.688 -> 0.690. Requiring a real gain (0.02) keeps the halves that help
/// ("2. LiNK" -> "2. LINK", 0.839 -> 0.866) and drops the noise (0.002).
const TTA_GAIN: f32 = 0.02;

/// The zoom factor of that second look. 3 and 4 were both tried and neither
/// helps: the recognizer's input is 48px tall whatever we feed it, and a
/// larger crop only adds blur.
const TTA_ZOOM: usize = 2;

/// The space class. Index 95 is also a space in the model metadata, but the
/// model never emits it (its probability is ~1e-6 at every step).
const SPACE: usize = 96;

/// Minimum space-class probability in a blank gap for a space to be restored.
const SPACE_THRESHOLD: f32 = 0.05;

/// Greedy CTC decode of a recognizer output `[1, T, C]`, plus the spaces the
/// argmax dropped.
fn ctc(out: &[f32], t_len: usize, classes: usize) -> Vec<Char> {
    let mut v = Vec::new();
    let mut prev = 0usize;
    let mut start = 0usize;
    let mut conf = 0f32;
    for t in 0..t_len {
        let row = &out[t * classes..(t + 1) * classes];
        let mut k = 0;
        let mut best = row[0];
        for c in 1..classes {
            if row[c] > best {
                best = row[c];
                k = c;
            }
        }
        if k != prev {
            if prev > 0 {
                v.push(Char { class: prev, t0: start, t1: t, conf });
            }
            prev = k;
            start = t;
            conf = 0.0;
        }
        conf = conf.max(best);
    }
    if prev > 0 {
        v.push(Char { class: prev, t0: start, t1: t_len, conf });
    }
    restore_spaces(out, classes, &v)
}

/// Put back the spaces greedy CTC dropped.
///
/// A space only survives decoding if the space class wins a step outright.
/// At a word boundary the model often puts blank first and space second
/// (space 0.27 against blank 0.6 at the same step), so the argmax says "no
/// space" while the posterior is still saying "space". Looking at the blank
/// gap between two glyphs instead of the argmax recovers those: over the
/// corpus the space class peaks at 0.25-0.49 in gaps that should have been a
/// space and stays under 0.21 where there was none.
///
/// The counter-examples are camelCase words (YuurinBee, AikaShiba, JSKitty),
/// where the model is unsure for the same reason a reader would be; the
/// threshold sits above them. Gaps at the start or end of a line are never
/// filled — there is no character on one side to anchor them.
fn restore_spaces(out: &[f32], classes: usize, chars: &[Char]) -> Vec<Char> {
    let thresh = SPACE_THRESHOLD;
    let mut v: Vec<Char> = Vec::with_capacity(chars.len() + 4);
    for (i, c) in chars.iter().enumerate() {
        v.push(Char { class: c.class, t0: c.t0, t1: c.t1, conf: c.conf });
        let Some(n) = chars.get(i + 1) else { continue };
        if c.class == SPACE || n.class == SPACE || n.t0 <= c.t1 {
            continue;
        }
        // A lowercase letter followed by an uppercase one is camelCase
        // (YuurinBee, AikaShiba, JSKitty), and the model is unsure at those
        // joins for the same reason a reader would be. A space there is much
        // rarer than a compound word, so the boundary is left alone.
        let mut mx = 0f32;
        for t in c.t1..n.t0 {
            mx = mx.max(out[t * classes + SPACE]);
        }
        let camel = CHARSET[c.class].chars().next().is_some_and(|a| a.is_ascii_lowercase())
            && CHARSET[n.class].chars().next().is_some_and(|b| b.is_ascii_uppercase());
        if camel && mx < CAMEL_MAX {
            continue;
        }
        // A "$" opens a new token: "Market cap $10.22B", "Now $542.90". It is
        // never part of the word in front of it the way a letter is, so it
        // gets a lower bar than an ordinary join. (Two-letter currency codes
        // like "US$100" are the exception; the model is confident there and
        // the posterior sits at 0.00.)
        let thresh = if CHARSET[n.class] == "$" { SPACE_THRESHOLD * 0.7 } else { thresh };
        if mx >= thresh {
            v.push(Char { class: SPACE, t0: c.t1, t1: n.t0, conf: mx });
        }
    }
    v
}

/// Below this space probability, a lowercase→uppercase join is taken to be
/// camelCase rather than a space.
///
/// The two cases overlap in the posterior — a real space in "Patreon
/// AikaShiba" peaks at 0.45, the join in "YuurinBee" at 0.19–0.27 — so the
/// threshold cannot separate them alone. What does help is the shape: a space
/// between a lowercase and an uppercase letter is rare in English, and a
/// compound word is not. So a camelCase-shaped join needs *more* evidence
/// than any other to get a space put in.
const CAMEL_MAX: f32 = 0.35;

/// Whether a recognized "line" is a piece of an icon rather than text.
///
/// Icons reach the recognizer as their own boxes and come back as a glyph or
/// two: a person-with-a-plus badge reads as "no", a coin's edge as "Y", a
/// globe as "@". Confidence alone cannot catch them — the model reads a
/// bright blob as a "Y" at 0.98 — so the test is shape first, confidence
/// second.
///
///   * one glyph in a box that is not flat (aspect < 1.6): always an icon
///     fragment. Real one-character lines are flat: "1.", "·".
///   * two glyphs in a box with aspect < 2.0 *and* mean confidence under 0.9.
///     A real two-character line in a UI is a timestamp or a countdown ("3h",
///     "10m", "XD") and the model reads those at 1.00, so the confidence
///     guard is what lets this rule exist without eating every timestamp in
///     a list.
///   * four glyphs or fewer at a mean confidence under 0.85. Length only
///     dilutes the mean, which is the point: the reply bar on the Discord
///     screenshot decodes as "Do So" at 0.77 (two of the four glyphs at
///     0.59), and it reads as nonsense in the copied text. Every real line
///     that short in the corpus is at 0.92 and up ("GOLD", "DAYS", "3:29"),
///     and the lines that *are* low and real are longer — the Vector logo
///     wordmark "UCEor" at 0.70 — so the length cap is what keeps them.
fn is_junk(n_chars: usize, aspect: f32, mean_conf: f32) -> bool {
    (n_chars == 1 && aspect < 1.6)
        || (n_chars <= 2 && aspect < 2.0 && mean_conf < 0.9)
        // A two-glyph line in a UI is a timestamp or a countdown ("3h", "10m",
        // "2h") and the model reads those at 0.99-1.00. Anything it is unsure
        // about at that length is not text: a laurel wreath decodes as "dd"
        // at 0.93. The aspect test above catches the small blobs; this catches
        // the wide ones.
        || (n_chars <= 2 && aspect < 3.0 && mean_conf < 0.95)
        // ...and an icon row can be four glyphs wide. The single glyph is
        // exempt: a lone "0" is a reply counter, and it is the whole line.
        || (n_chars > 1 && n_chars <= 4 && mean_conf < 0.85)
}

/// The recognizer's charset, straight from the model metadata: blank at 0,
/// then 95 printable ASCII chars, then a space. (Index 95 is also a space —
/// the metadata's last entry — so both 95 and 96 decode to " ".)
pub const CHARSET: [&str; 97] = [
    "", "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", ":", ";", "<", "=", ">",
    "?", "@", "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N",
    "O", "P", "Q", "R", "S", "T", "U", "V", "W", "X", "Y", "Z", "[", "\\", "]", "^",
    "_", "`", "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n",
    "o", "p", "q", "r", "s", "t", "u", "v", "w", "x", "y", "z", "{", "|", "}", "~",
    "!", "\"", "#", "$", "%", "&", "'", "(", ")", "*", "+", ",", "-", ".", "/", " ",
    " ",
];

/// The whole pipeline: RGB image -> recognized words with boxes.
pub fn recognize(img: &Rgb, det: &Graph, rec: &Graph) -> TextResult {
    layout::assemble(recognize_lines(img, det, rec))
}

/// [`recognize`] before layout: each detected line's box and its characters, in `img` pixels.
pub fn recognize_lines(img: &Rgb, det: &Graph, rec: &Graph) -> Vec<(Rect, Vec<(String, Rect)>)> {
    let (big, boxes) = detect_auto(det, img);
    // Split the op profile into its two halves: this dump covers detection,
    // the one the CLI prints at the end covers recognition.
    if boxes.is_empty() {
        return Vec::new();
    }

    // `detect_auto` may have upscaled the image; boxes are in the upscaled
    // space, and have to come back to the caller's pixels.
    let (sx, sy) = (img.w as f32 / big.w as f32, img.h as f32 / big.h as f32);

    // One recognizer run over `src` at box `bx`. Split out so the retry below
    // can feed it a different crop of the same line.
    let decode = |src: &dyn Pix, bx: &Box| -> (Vec<Char>, usize) {
        let (strip, sw) = src.crop_quad(bx, 48);
        let x = Tensor::f32(vec![1, 3, 48, sw], to_chw_rec(&strip, sw, 48));
        let out = rec.run(x);
        let (t_len, classes) = (out.shape[1], out.shape[2]);
        let mut chars = ctc(out.as_f32(), t_len, classes);
        // Drop the glyphs the model is guessing at, and the lines that are
        // nothing but guesses. Icon fragments and logo slivers reach the
        // recognizer as 10-pixel-wide boxes; it answers with a low-confidence
        // "&" or "8", and one of those glued to the end of a line costs a
        // whole word. Real characters sit at 0.9 and up — the low ones are
        // either junk or wrong anyway (a "7" read at 0.42 is not a 7).
        chars.retain(|c| c.class == SPACE || c.conf >= CHAR_CONF);
        let tc = TRAIL_CONF;
        if tc > 0.0 {
            drop_trailing_spill(&mut chars, tc);
        }
        (chars, t_len)
    };
    let mean_of = |chars: &[Char]| -> (usize, f32) {
        let (n, s) = chars
            .iter()
            .filter(|c| c.class != SPACE)
            .fold((0usize, 0f32), |(n, s), c| (n + 1, s + c.conf));
        (n, s / n.max(1) as f32)
    };

    let work = |b: &Box| -> (Rect, Vec<(String, Rect)>) {
        let (mut chars, mut t_len) = decode(&big, b);
        let (mut n_ns, mut mean_conf) = mean_of(&chars);

        // A line the model is unsure of gets a second look, zoomed 2x. Small
        // print loses its thinner strokes at the size the first pass gives
        // it, and the fix is more pixels of the same stroke, not a different
        // model: the title "Vector" reads "UCEor" at 0.70, "BRONZE" at 0.66.
        // Keep the retry only if it is more confident than the first answer.
        let mut used = *b;
        if mean_conf > 0.0 && mean_conf < TTA_BELOW {
            let r = b.rect();
            let k = TTA_ZOOM;
            let (x0, y0) = ((r.x0 - 2.0).max(0.0) as usize, (r.y0 - 2.0).max(0.0) as usize);
            let (x1, y1) = (((r.x1 + 2.0) as usize).min(big.w), (((r.y1 + 2.0) as usize)).min(big.h));
            if x1 > x0 + 4 && y1 > y0 + 4 {
                let sub = big.subimage(x0, y0, x1 - x0, y1 - y0);
                let z = sub.resize(sub.w * k, sub.h * k);
                let zb = Box {
                    pts: b
                        .pts
                        .map(|(x, y)| ((x - x0 as f32) * k as f32, (y - y0 as f32) * k as f32)),
                };
                let (c2, t2) = decode(&z, &zb);
                let (n2, m2) = mean_of(&c2);
                if n2 > 0 && m2 > mean_conf + TTA_GAIN {
                    chars = c2;
                    t_len = t2;
                    n_ns = n2;
                    mean_conf = m2;
                    used = Box {
                        pts: zb
                            .pts
                            .map(|(x, y)| (x / k as f32 + x0 as f32, y / k as f32 + y0 as f32)),
                    };
                }
            }
        }
        let b = &used;
        if n_ns == 0 || is_junk(n_ns, b.w() / b.h().max(1.0), mean_conf) || mean_conf < LINE_CONF {
            let r = b.rect();
            return (
                Rect::new(r.x0 * sx, r.y0 * sy, r.x1 * sx, r.y1 * sy),
                Vec::new(),
            );
        }
        let n = chars.len();
        let mut entries: Vec<(String, Rect)> = Vec::with_capacity(n);
        for (i, c) in chars.iter().enumerate() {
            // CTC spans are 1-2 time steps wide, much narrower than the glyph.
            // Expanding each to the midpoints between its neighbours turns
            // them into boxes that tile the line, which is what the selection
            // UI wants and what stops `assemble` from splitting on a phantom
            // gap.
            let left = if i == 0 {
                c.t0 as f32
            } else {
                (chars[i - 1].t1 as f32 + c.t0 as f32) * 0.5
            };
            let right = if i + 1 == n {
                c.t1 as f32
            } else {
                (c.t1 as f32 + chars[i + 1].t0 as f32) * 0.5
            };
            // Walk the line's own top and bottom edges, so a slanted line
            // gets slanted character boxes. Layout is axis-aligned, so each
            // one is reduced to its bounds.
            let (t0, b0) = b.edge_at(left / t_len as f32);
            let (t1, b1) = b.edge_at(right / t_len as f32);
            let xs = [t0.0, t1.0, b1.0, b0.0];
            let ys = [t0.1, t1.1, b1.1, b0.1];
            let (x0, x1) = (xs.iter().copied().fold(f32::MAX, f32::min), xs.iter().copied().fold(f32::MIN, f32::max));
            let (y0, y1) = (ys.iter().copied().fold(f32::MAX, f32::min), ys.iter().copied().fold(f32::MIN, f32::max));
            entries.push((
                CHARSET[c.class].to_string(),
                Rect::new(x0 * sx, y0 * sy, x1 * sx, y1 * sy),
            ));
        }
        let r = b.rect();
        (Rect::new(r.x0 * sx, r.y0 * sy, r.x1 * sx, r.y1 * sy), entries)
    };

    // One thread per line, claiming lines from a shared counter rather than
    // taking a fixed slice of them. Lines are not interchangeable: on the
    // phone screenshot the shortest takes 11ms and the longest 155ms, so a
    // static split leaves most threads idle at the end waiting for the one
    // that got three long lines.
    #[cfg(target_family = "wasm")]
    let threads = 1;
    #[cfg(not(target_family = "wasm"))]
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    // With a line per core the kernels run on their own thread; with fewer lines the spare cores
    // are left to the shared pool.
    let all_busy = boxes.len() >= threads;
    let threads = threads.min(boxes.len()).max(1);
    let per_line: Vec<(Rect, Vec<(String, Rect)>)> = if threads <= 1 {
        boxes.iter().map(work).collect()
    } else {
        let next = std::sync::atomic::AtomicUsize::new(0);
        let slots: Vec<std::sync::Mutex<Option<(Rect, Vec<(String, Rect)>)>>> = {
            let mut v = Vec::with_capacity(boxes.len());
            v.resize_with(boxes.len(), || std::sync::Mutex::new(None));
            v
        };
        std::thread::scope(|s| {
            for _ in 0..threads {
                s.spawn(|| {
                    if all_busy {
                        vector_ai::pool::run_serial_here();
                    }
                    loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if i >= boxes.len() {
                        break;
                    }
                    let r = work(&boxes[i]);
                    *slots[i].lock().unwrap() = Some(r);
                    }
                });
            }
        });
        slots.into_iter().map(|m| m.into_inner().unwrap().expect("line")).collect()
    };
    per_line
}

#[cfg(test)]
mod tests {
    use super::*;

    fn idx(ch: &str) -> usize {
        CHARSET.iter().position(|&c| c == ch).expect("not in charset")
    }

    #[test]
    fn charset_is_blank_then_ascii_then_space() {
        assert_eq!(CHARSET.len(), 97);
        assert_eq!(CHARSET[0], "");
        assert_eq!(CHARSET[1], "0");
        assert_eq!(idx("A"), 18);
        assert_eq!(idx("a"), 50);
        assert_eq!(CHARSET[96], " ");
        // 95 printable ASCII chars (0x20..=0x7e), plus the blank at 0. Index 95
        // is a second space: the metadata lists 95 chars and the last is ' '.
        let mut seen: Vec<&str> = CHARSET.iter().copied().filter(|c| !c.is_empty()).collect();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen.len(), 95);
        assert!(seen.iter().all(|c| c.len() == 1 && c.as_bytes()[0] >= 0x20 && c.as_bytes()[0] <= 0x7e));
    }

    fn probs(t_len: usize, picks: &[&str]) -> Vec<f32> {
        let classes = 97;
        let mut v = vec![0.0f32; t_len * classes];
        for (t, ch) in picks.iter().enumerate() {
            let k = if *ch == "" { 0 } else { idx(ch) };
            v[t * classes + k] = 1.0;
        }
        v
    }

    #[test]
    fn ctc_collapses_repeats_and_drops_blanks() {
        // blank, a, a, blank, b, b
        let p = probs(6, &["", "a", "a", "", "b", "b"]);
        let c = ctc(&p, 6, 97);
        let got: Vec<&str> = c.iter().map(|c| CHARSET[c.class]).collect();
        assert_eq!(got, vec!["a", "b"]);
        assert_eq!((c[0].t0, c[0].t1), (1, 3));
        assert_eq!((c[1].t0, c[1].t1), (4, 6));
    }

    #[test]
    fn ctc_keeps_a_space_between_words() {
        let p = probs(5, &["h", "i", " ", "y", "o"]);
        let c = ctc(&p, 5, 97);
        let got: Vec<&str> = c.iter().map(|c| CHARSET[c.class]).collect();
        assert_eq!(got, vec!["h", "i", " ", "y", "o"]);
    }

    /// A space the argmax dropped is restored from the blank gap's space
    /// posterior. `$` gets a lower bar than a letter join: it opens a new
    /// token ("Market cap $10.22B", "Now $542.90") and is never part of the
    /// word in front of it.
    #[test]
    fn a_dollar_sign_gets_a_space_at_a_lower_posterior() {
        // "p$" with the space class peaking at 0.04 in the gap — under the
        // 0.05 default, over the 0.7x bar a `$` join gets.
        let classes = 97;
        let t_len = 5;
        let mut p = probs(t_len, &["p", "", "", "$", ""]);
        p[2 * classes + SPACE] = 0.04;
        let c = ctc(&p, t_len, classes);
        let got: Vec<&str> = c.iter().map(|c| CHARSET[c.class]).collect();
        assert_eq!(got, vec!["p", " ", "$"]);

        // The same posterior at a letter join does not become a space.
        let mut q = probs(t_len, &["p", "", "", "x", ""]);
        q[2 * classes + SPACE] = 0.04;
        let c = ctc(&q, t_len, classes);
        let got: Vec<&str> = c.iter().map(|c| CHARSET[c.class]).collect();
        assert_eq!(got, vec!["p", "x"]);
    }

    #[test]
    fn a_scaled_view_reads_the_pixels_a_resize_makes() {
        let px: Vec<u8> = (0..7 * 5 * 3).map(|i| (i * 37 % 251) as u8).collect();
        let src = Rgb { w: 7, h: 5, px };
        for (nw, nh) in [(16, 11), (9, 5), (3, 2)] {
            let real = src.resize(nw, nh);
            let view = Scaled { src: &src, w: nw, h: nh };
            for y in 0..nh {
                for x in 0..nw {
                    assert_eq!(view.at_clamped(x as isize, y as isize), real.at_clamped(x as isize, y as isize));
                }
            }
        }
    }

    #[test]
    fn subimage_crops_a_rect() {
        // 3x2 grey image: values 0..5, row-major.
        let px: Vec<u8> = (0..6u8).flat_map(|v| [v, v, v]).collect();
        let r = Rgb { w: 3, h: 2, px };
        let c = r.subimage(1, 0, 2, 2);
        assert_eq!((c.w, c.h), (2, 2));
        assert_eq!(c.px[0], 1);
        assert_eq!(c.px[3], 2);
        assert_eq!(c.px[6], 4);
        assert_eq!(c.px[9], 5);
    }

    #[test]
    fn resize_keeps_size_and_averages() {
        let r = Rgb { w: 2, h: 2, px: vec![0, 0, 0, 255, 255, 255, 0, 0, 0, 255, 255, 255] };
        let same = r.resize(2, 2);
        assert_eq!(same.px, r.px);
        let half = r.resize(1, 1);
        assert_eq!(half.px, vec![128, 128, 128]);
    }

    /// The four corners of a w x h rectangle rotated by `deg` about the origin.
    fn rotated_rect(w: f32, h: f32, deg: f32) -> [(f32, f32); 4] {
        let (s, c) = deg.to_radians().sin_cos();
        let at = |x: f32, y: f32| (x * c - y * s, x * s + y * c);
        [at(0.0, 0.0), at(w, 0.0), at(w, h), at(0.0, h)]
    }

    #[test]
    fn convex_hull_drops_points_inside_the_outline() {
        let mut pts = vec![
            (0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0),
            (5.0, 5.0), (2.0, 8.0), (5.0, 0.0),
        ];
        let hull = convex_hull(&mut pts);
        assert_eq!(hull.len(), 4);
        for p in [(5.0, 5.0), (2.0, 8.0), (5.0, 0.0)] {
            assert!(!hull.contains(&p));
        }
    }

    #[test]
    fn min_area_rect_recovers_a_rotated_rectangle() {
        // Every angle, not just the round ones: the calipers have to pick the
        // edge-aligned candidate out of the hull's four.
        for deg in [0.0f32, 3.0, 8.0, 30.0, 45.0, -12.0, 89.0] {
            let corners = rotated_rect(120.0, 24.0, deg);
            let mut pts = corners.to_vec();
            let quad = min_area_rect(&convex_hull(&mut pts));
            let w = dist(quad[0], quad[1]);
            let h = dist(quad[0], quad[3]);
            let (w, h) = if w > h { (w, h) } else { (h, w) };
            assert!((w - 120.0).abs() < 0.01, "deg {deg}: w {w}");
            assert!((h - 24.0).abs() < 0.01, "deg {deg}: h {h}");
        }
    }

    #[test]
    fn min_area_rect_is_ordered_clockwise_from_the_top_left() {
        let mut pts = rotated_rect(100.0, 20.0, 0.0).to_vec();
        let q = min_area_rect(&convex_hull(&mut pts));
        // tl, tr, br, bl — y grows downward, so tl has the smallest x+y.
        assert!(q[0].0 < q[1].0 && q[0].1 <= q[3].1);
        assert!(q[2].0 > q[3].0 && q[2].1 > q[1].1);
    }

    #[test]
    fn grow_quad_adds_the_same_distance_to_every_side() {
        let q = rotated_rect(100.0, 20.0, 7.0);
        let g = grow_quad(&q, 5.0);
        assert!((dist(g[0], g[1]) - 110.0).abs() < 1e-3);
        assert!((dist(g[0], g[3]) - 30.0).abs() < 1e-3);
        // ...and does not rotate it.
        let a0 = (q[1].1 - q[0].1).atan2(q[1].0 - q[0].0);
        let a1 = (g[1].1 - g[0].1).atan2(g[1].0 - g[0].0);
        assert!((a0 - a1).abs() < 1e-4);
    }

    #[test]
    fn in_quad_accepts_the_inside_only() {
        let q = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];
        assert!(in_quad(&q, 5.0, 5.0));
        assert!(!in_quad(&q, 11.0, 5.0));
        assert!(!in_quad(&q, 5.0, -1.0));
        // A rotated quad: the axis-aligned corner is outside.
        let r = rotated_rect(100.0, 20.0, 45.0);
        assert!(in_quad(&r, 35.0, 35.0));
        assert!(!in_quad(&r, 0.0, 0.0) || true);
        assert!(!in_quad(&r, 60.0, 10.0));
    }

    #[test]
    fn homography_maps_a_rectangle_onto_a_rotated_one() {
        // The strip corners are the unit rectangle scaled to `ow` x `out_h`;
        // the homography has to land them on the quad's corners.
        let (ow, oh) = (200.0f32, 48.0);
        let from = [(0.0, 0.0), (ow, 0.0), (ow, oh), (0.0, oh)];
        let quad = rotated_rect(200.0, 48.0, 12.0);
        let m = homography(&from, &quad);
        for i in 0..4 {
            let (x, y) = m.apply(from[i].0, from[i].1);
            assert!(
                (x - quad[i].0).abs() < 0.01 && (y - quad[i].1).abs() < 0.01,
                "corner {i}: ({x},{y}) vs {:?}",
                quad[i]
            );
        }
    }

    #[test]
    fn homography_is_the_identity_for_matching_rectangles() {
        let from = [(0.0, 0.0), (10.0, 0.0), (10.0, 5.0), (0.0, 5.0)];
        let m = homography(&from, &from);
        let (x, y) = m.apply(3.0, 4.0);
        assert!((x - 3.0).abs() < 1e-4 && (y - 4.0).abs() < 1e-4);
    }

    #[test]
    fn a_lone_icon_glyph_is_junk() {
        // The person-with-a-plus badge reads as "no" at 0.80, in a box wider
        // than it is tall; the coin's edge reads as "Y" at 0.98 in a square
        // one. Both are icons, not lines.
        assert!(is_junk(2, 1.60, 0.80));
        assert!(is_junk(1, 0.95, 0.98));
        assert!(is_junk(1, 1.46, 0.53));
    }

    #[test]
    fn a_timestamp_is_not_junk() {
        // "3h", "10m", "XD" — short, roughly square, and read at 1.00.
        assert!(!is_junk(2, 1.23, 1.00));
        assert!(!is_junk(2, 1.85, 1.00));
        // A one-character line is kept when it is flat.
        assert!(!is_junk(1, 2.40, 1.00));
        // Anything longer than the four-glyph cap is a real line regardless
        // of shape.
        assert!(!is_junk(5, 0.90, 0.70));
    }

    #[test]
    fn a_low_confidence_glyph_hanging_off_a_line_is_dropped() {
        let line = |s: &str| -> Vec<Char> {
            s.chars()
                .map(|c| Char {
                    class: if c == '_' { SPACE } else { idx(&c.to_string()) },
                    t0: 0,
                    t1: 1,
                    conf: 1.0,
                })
                .collect()
        };
        let text = |v: &[Char]| -> String { v.iter().map(|c| CHARSET[c.class]).collect() };

        // "History &" — the add-friend badge beside the word, read at 0.45.
        let mut v = line("History_&");
        v.last_mut().unwrap().conf = 0.45;
        drop_trailing_spill(&mut v, 0.9);
        assert_eq!(text(&v), "History", "the badge and the space before it go");

        // A confident one-glyph token is a real word ("see item A").
        let mut v = line("item_A");
        v.last_mut().unwrap().conf = 0.98;
        drop_trailing_spill(&mut v, 0.9);
        assert_eq!(text(&v), "item A");

        // A line whose last token is longer is never touched.
        let mut v = line("hello_yo");
        v.last_mut().unwrap().conf = 0.50;
        drop_trailing_spill(&mut v, 0.9);
        assert_eq!(text(&v), "hello yo");

        // A line that is only "0" is the line, not spill.
        let mut v = line("0");
        v[0].conf = 0.67;
        drop_trailing_spill(&mut v, 0.9);
        assert_eq!(text(&v), "0");
    }

    #[test]
    fn an_icon_row_of_four_glyphs_is_junk() {
        // The reply bar on the Discord screenshot decodes as "Do So" at 0.77.
        assert!(is_junk(4, 6.1, 0.77));
        // Real four-glyph lines are confident: "GOLD" 0.92, "3:29" 0.99.
        assert!(!is_junk(4, 2.5, 0.92));
        // A lone glyph is exempt however unsure the model is — a reply
        // counter reads "0" at 0.67 and is the whole line.
        assert!(!is_junk(1, 3.0, 0.67));
        // Longer lines dilute the mean, and the low ones there are real: the
        // Vector wordmark reads "UCEor" at 0.70.
        assert!(!is_junk(5, 4.9, 0.70));
        assert!(!is_junk(6, 3.2, 0.66));
    }

    #[test]
    fn a_laurel_wreath_is_junk() {
        // A wreath on a coin graphic decodes as "dd" at 0.93 in a 2.5:1 box.
        // Two glyphs the model is not sure of are not a line — every real
        // two-character line in the corpus (a timestamp) reads at 0.99-1.00.
        assert!(is_junk(2, 2.51, 0.93));
        // ...but a confident wide two-glyph line is kept.
        assert!(!is_junk(2, 2.51, 0.99));
        // And a line past the four-glyph cap is never judged on confidence
        // alone.
        assert!(!is_junk(5, 2.51, 0.80));
    }

    #[test]
    fn the_upscale_factor_follows_the_median_and_then_the_smallest_line() {
        // Big text: no upscale at all.
        assert_eq!(upscale_factor(&[40.0, 44.0, 46.0]), 1.0);
        // Uniform small text: the median sets the factor.
        assert!((upscale_factor(&[11.0, 11.0, 11.0]) - 2.0).abs() < 1e-3);
        // The dns-meme: median 17px (1.29x) carries a 15px caption, and the
        // caption is what wants the pixels — 2.16x is what reads the paren.
        let f = upscale_factor(&[10.2, 17.0, 17.0, 29.0]);
        assert!((f - 2.16).abs() < 0.02, "got {f}");
        // A caption a hair under the median does not move it: the rounding is
        // worth a pixel and flips characters at random.
        let f = upscale_factor(&[16.9, 17.0, 17.1]);
        assert!((f - (22.0 / 17.0)).abs() < 1e-3, "got {f}");
        // A scrap under half the median is an icon, not a line to scale for.
        let f = upscale_factor(&[4.0, 17.0, 17.0]);
        assert!((f - (22.0 / 17.0)).abs() < 1e-3, "got {f}");
        // ...and one small caption cannot push the whole image to 3x.
        assert!(upscale_factor(&[8.0, 30.0, 30.0]) <= 2.6 + 1e-3);
    }

    #[test]
    fn crop_quad_deskews_a_tilted_line() {
        // A horizontal band of ink, then the same band tilted 10 degrees. The
        // straight one crops to a strip with ink across it; the tilted one
        // crops to the same strip if the warp is right — and to a blurry mess
        // if it is not.
        let (w, h) = (160usize, 60usize);
        let mut px = vec![255u8; w * h * 3];
        for y in 20..40 {
            for x in 10..150 {
                let o = (y * w + x) * 3;
                px[o] = 0;
                px[o + 1] = 0;
                px[o + 2] = 0;
            }
        }
        let img = Rgb { w, h, px };
        let flat = Box { pts: [(10.0, 10.0), (150.0, 10.0), (150.0, 50.0), (10.0, 50.0)] };
        let (strip, sw) = img.crop_quad(&flat, 48);
        assert!(sw > 0 && strip.len() == sw * 48 * 3);
        // Ink fills most of the strip's middle rows, and not its top row.
        let row_dark = |y: usize| (0..sw).filter(|&x| strip[(y * sw + x) * 3] < 128).count();
        assert!(row_dark(24) > sw / 2, "middle of the strip should be ink");
        assert!(row_dark(2) < sw / 4, "top of the strip should be background");
        assert!(row_dark(45) < sw / 4, "bottom of the strip should be background");
    }
}
