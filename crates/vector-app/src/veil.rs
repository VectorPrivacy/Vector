//! The cover over a hidden `||spoiler||`: stand-in letters as long as its words, and its emoji,
//! blurred and lit by light flowing through them. The hidden letters are never drawn, so no
//! sharpening brings them back. Composited on the CPU at a pixel to two points (little finer
//! survives the blur) and swapped into the presented frame, so nothing renders while it flows.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{App, Bounds, Corners, LiveImage, Pixels, RenderImage, ShapedLine, Window, WindowId, point, px, size};

/// Room around the line for the blur and glow to fade out in.
const PAD: usize = 12;
/// What a hidden word is written in, picked by position and never by the word.
pub const STAND_INS: &str = "nobascerudhimpolkewatgevs";
/// Redrawn less often than the display is: the light is slow and soft enough not to show it, and on a
/// phone each present costs the driver several times what the light does.
const PACE: std::time::Duration = std::time::Duration::from_millis(if cfg!(target_os = "android") { 45 } else { 25 });
/// How long the cover takes to clear from where it was pressed.
pub const REVEAL: f32 = 0.5;

/// What goes under the blur, placed from the cover's top left.
pub enum Piece<'a> {
    /// `line` shaped from `text`; `stand_ins` is [`STAND_INS`] in the same look.
    Text { line: &'a ShapedLine, text: &'a str, stand_ins: ShapedLine, x: f32, baseline: f32, size: f32 },
    Picture { image: Arc<RenderImage>, x: f32, y: f32, size: f32 },
}

/// The blurred layers of one line of a spoiler.
pub struct Layers {
    /// A pixel to a point, for the reveal, which sharpens.
    full: Planes,
    /// Halfway back to sharp.
    near: Vec<u8>,
    /// A pixel to two, for the cover as it flows.
    half: Planes,
}

struct Planes {
    w: usize,
    h: usize,
    text: Vec<u8>,
    glow: Vec<u8>,
    /// Emoji in their own colours, premultiplied BGRA.
    color: Vec<[u8; 4]>,
    /// The dark backing, its edges soft.
    back: Vec<u8>,
}

/// Averages each two by two of a `w` by `h` plane, both even.
fn halved<T: Copy, const N: usize>(px: &[T], w: usize, h: usize, split: impl Fn(T) -> [u8; N], make: impl Fn([u8; N]) -> T) -> Vec<T> {
    let mut out = Vec::with_capacity(w * h / 4);
    for y in (0..h).step_by(2) {
        for x in (0..w).step_by(2) {
            let i = y * w + x;
            let four = [i, i + 1, i + w, i + w + 1].map(|i| split(px[i]));
            out.push(make(std::array::from_fn(|c| ((four.iter().map(|p| p[c] as u32).sum::<u32>() + 2) / 4) as u8)));
        }
    }
    out
}

impl Planes {
    fn halved(&self) -> Planes {
        let (w, h) = (self.w, self.h);
        let one = |p: &[u8]| halved(p, w, h, |v| [v], |[v]| v);
        Planes { w: w / 2, h: h / 2, text: one(&self.text), glow: one(&self.glow), color: halved(&self.color, w, h, |c| c, |c| c), back: one(&self.back) }
    }
}

/// Three box blurs, which come within a few percent of a Gaussian of `sigma`.
fn blur<const N: usize>(px: &mut [[u8; N]], w: usize, h: usize, sigma: f32) {
    let r = ((((12. * sigma * sigma / 3. + 1.).sqrt() - 1.) / 2.).round() as usize).max(1);
    let mut line = vec![[0u8; N]; w.max(h)];
    let mut pass = |px: &mut [[u8; N]], start: usize, step: usize, len: usize| {
        for (i, v) in line[..len].iter_mut().enumerate() {
            *v = px[start + i * step];
        }
        let n = (2 * r + 1) as u32;
        let at = |i: isize| if i < 0 || i >= len as isize { [0; N] } else { line[i as usize] };
        let mut sum = [0u32; N];
        for i in 0..=r as isize {
            for c in 0..N {
                sum[c] += at(i)[c] as u32;
            }
        }
        for i in 0..len {
            for c in 0..N {
                px[start + i * step][c] = ((sum[c] + n / 2) / n) as u8;
            }
            let (add, sub) = (at((i + r + 1) as isize), at(i as isize - r as isize));
            for c in 0..N {
                sum[c] = sum[c] + add[c] as u32 - sub[c] as u32;
            }
        }
    };
    for _ in 0..3 {
        for y in 0..h {
            pass(px, y * w, 1, w);
        }
        for x in 0..w {
            pass(px, x, w, h);
        }
    }
}

fn blurred(mask: &[u8], w: usize, h: usize, sigma: f32, gain: f32) -> Vec<u8> {
    let mut m: Vec<[u8; 1]> = mask.iter().map(|&v| [v]).collect();
    blur(&mut m, w, h, sigma);
    m.iter().map(|v| (v[0] as f32 * gain).min(255.) as u8).collect()
}

impl Layers {
    /// `width` by `height` is the spoiler's box on its line; `font` its text size.
    pub fn new(width: f32, height: f32, font: f32, pieces: &[Piece], window: &Window) -> Self {
        let [w, h] = [width, height].map(|v| (v.ceil() as usize).next_multiple_of(2) + 2 * PAD);
        let mut mask = vec![0u8; w * h];
        let mut color = vec![[0u8; 4]; w * h];
        let mut put = |x: i32, y: i32, v: u8| {
            if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
                let m = &mut mask[y as usize * w + x as usize];
                *m = (*m).max(v);
            }
        };
        for piece in pieces {
            match piece {
                Piece::Text { line, text, stand_ins, x, baseline, size } => {
                    let Some(run) = stand_ins.runs.first() else { continue };
                    let step = f32::from(stand_ins.width) / run.glyphs.len().max(1) as f32;
                    let mut nth = x.to_bits() as usize % 7;
                    for (from, to) in words(line, text) {
                        let count = (((to - from) / step).round() as usize).max(1);
                        for k in 0..count {
                            let g = &run.glyphs[nth % run.glyphs.len()];
                            nth += 1;
                            let at = point(PAD as f32 + x + from + k as f32 * (to - from) / count as f32, PAD as f32 + baseline);
                            let Some((o, s, bytes)) = window.glyph_mask(at, run.font_id, g.id, px(*size)) else { continue };
                            // A colour glyph comes four bytes a pixel: its alpha is the shape.
                            let each = (bytes.len() / (s.width * s.height).max(1) as usize).max(1);
                            for (i, p) in bytes.chunks_exact(each).enumerate() {
                                let i = i as i32;
                                put(o.x + i % s.width, o.y + i / s.width, p[p.len() - 1]);
                            }
                        }
                    }
                }
                Piece::Picture { image, x, y, size } => {
                    // Each picture is blurred by its own size, a big emoji by a big blur, in a
                    // patch of its own: the cost stays with the picture, not the line.
                    let sigma = size * 0.24;
                    let reach = (sigma * 3.).ceil() as usize;
                    let side = size.ceil() as usize + 2 * reach;
                    let mut one = vec![[0u8; 4]; side * side];
                    stamp(&mut one, side, side, image, reach as f32, reach as f32, *size);
                    blur(&mut one, side, side, sigma);
                    let left = (PAD as f32 + x).round() as isize - reach as isize;
                    let top = (PAD as f32 + y).round() as isize - reach as isize;
                    for (i, p) in one.iter().enumerate() {
                        let (tx, ty) = (left + (i % side) as isize, top + (i / side) as isize);
                        if tx < 0 || ty < 0 || tx as usize >= w || ty as usize >= h {
                            continue;
                        }
                        let into = &mut color[ty as usize * w + tx as usize];
                        let a = p[3] as u32;
                        *into = std::array::from_fn(|k| (p[k] as u32 + into[k] as u32 * (255 - a) / 255).min(255) as u8);
                    }
                }
            }
        }
        let sigma = font * 0.3;
        let back = {
            let mut b = vec![0u8; w * h];
            for y in PAD..(PAD + height.ceil() as usize).min(h) {
                b[y * w + PAD..y * w + (PAD + width.ceil() as usize).min(w)].fill(90);
            }
            blurred(&b, w, h, sigma, 1.)
        };
        let near = blurred(&mask, w, h, sigma * 0.4, 1.15);
        let text = blurred(&mask, w, h, sigma, 1.7);
        let glow = blurred(&mask, w, h, sigma * 1.7, 1.6);
        let full = Planes { w, h, text, glow, color, back };
        Layers { near, half: full.halved(), full }
    }

    /// The cover's bounds for a box at `at`.
    pub fn bounds(&self, at: gpui::Point<Pixels>) -> Bounds<Pixels> {
        Bounds::new(at - point(px(PAD as f32), px(PAD as f32)), size(px(self.full.w as f32), px(self.full.h as f32)))
    }

    /// The cover at `t` seconds. `cleared` answers how far a point of it has been revealed.
    fn frame(&self, t: f32, accent: [f32; 3], cleared: Option<&dyn Fn(f32, f32) -> f32>) -> Arc<RenderImage> {
        let (planes, step) = if cleared.is_some() { (&self.full, 1.) } else { (&self.half, 2.) };
        let Planes { w, h, text, glow, color, back } = planes;
        let (w, h) = (*w, *h);
        let deep = [accent[0] * 0.45, accent[1] * 0.45 + 0.03, accent[2] * 0.45 + 0.02];
        // Two waves of unrelated length, so the light never visibly repeats.
        let lit: Vec<([u32; 3], u32)> = (0..w)
            .map(|x| {
                let x = (x as f32 + 0.5) * step - 0.5;
                let tau = std::f32::consts::TAU;
                let a = 0.5 + 0.5 * (tau * (x / 230. - t / 2.6)).cos();
                let b = 0.5 + 0.5 * (tau * (x / 89. + t / 4.3)).cos();
                let v = a * 0.72 + b * 0.28;
                let mix = |i: usize| ((deep[i] + (accent[i] - deep[i]) * v) * 255.) as u32;
                // BGRA, as the atlas takes it.
                ([mix(2), mix(1), mix(0)], (110. + 120. * v) as u32)
            })
            .collect();
        let shadow = [(accent[2] * 255.) as u32, (accent[1] * 255.) as u32, (accent[0] * 255.) as u32];
        let mut out = image::RgbaImage::new(w as u32, h as u32);
        for (i, p) in out.pixels_mut().enumerate() {
            if back[i] == 0 && text[i] == 0 && glow[i] == 0 && color[i][3] == 0 {
                continue;
            }
            let (x, y) = (i % w, i / w);
            let (ink, strength) = lit[x];
            let (left, shape) = match cleared {
                None => (255, text[i] as u32),
                Some(f) => {
                    let c = f(x as f32 - PAD as f32, y as f32 - PAD as f32);
                    let c = (c * 255.) as u32;
                    ((255 - c), (text[i] as u32 * (255 - c) + self.near[i] as u32 * c) / 255)
                }
            };
            // Premultiplied, each layer over the last.
            let mut c = [0u32; 3];
            let mut a = back[i] as u32 * left / 255;
            let mut over = |rgb: [u32; 3], alpha: u32| {
                for k in 0..3 {
                    c[k] = (rgb[k] * alpha + c[k] * (255 - alpha)) / 255;
                }
                a = alpha + a * (255 - alpha) / 255;
            };
            over(shadow, glow[i] as u32 * strength / 255 * left / 255);
            over(ink, shape * left / 255);
            let e = color[i];
            if e[3] > 0 {
                let ea = e[3] as u32 * left / 255;
                for k in 0..3 {
                    c[k] = e[k] as u32 * left / 255 + c[k] * (255 - ea) / 255;
                }
                a = ea + a * (255 - ea) / 255;
            }
            if a > 0 {
                let un = |v: u32| (v * 255 / a).min(255) as u8;
                p.0 = [un(c[0]), un(c[1]), un(c[2]), a.min(255) as u8];
            }
        }
        Arc::new(RenderImage::new(vec![image::Frame::new(out)]))
    }
}

/// Where each word of a line runs from and to.
fn words(line: &ShapedLine, text: &str) -> Vec<(f32, f32)> {
    let mut glyphs: Vec<(f32, bool)> = line
        .runs
        .iter()
        .flat_map(|r| &r.glyphs)
        .map(|g| (f32::from(g.position.x), text.get(g.index..).is_some_and(|t| t.starts_with(char::is_whitespace))))
        .collect();
    glyphs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = Vec::new();
    let mut from = None;
    for (x, space) in glyphs {
        match (space, from) {
            (false, None) => from = Some(x),
            (true, Some(f)) => {
                out.push((f, x));
                from = None;
            }
            _ => {}
        }
    }
    if let Some(f) = from {
        out.push((f, f32::from(line.width)));
    }
    out
}

/// `image` averaged down to `side` points, its colours premultiplied.
fn stamp(into: &mut [[u8; 4]], w: usize, h: usize, image: &RenderImage, x: f32, y: f32, side: f32) {
    let Some(bytes) = image.as_bytes(0) else { return };
    let from = image.size(0);
    let (sw, sh) = (from.width.0.max(1) as usize, from.height.0.max(1) as usize);
    let fit = side / sw.max(sh) as f32;
    let (dw, dh) = ((sw as f32 * fit).round().max(1.) as usize, (sh as f32 * fit).round().max(1.) as usize);
    let (x, y) = ((x + (side - dw as f32) / 2.).round() as isize, (y + (side - dh as f32) / 2.).round() as isize);
    for dy in 0..dh {
        for dx in 0..dw {
            let (tx, ty) = (x + dx as isize, y + dy as isize);
            if tx < 0 || ty < 0 || tx as usize >= w || ty as usize >= h {
                continue;
            }
            let (x0, x1) = (dx * sw / dw, ((dx + 1) * sw / dw).max(dx * sw / dw + 1).min(sw));
            let (y0, y1) = (dy * sh / dh, ((dy + 1) * sh / dh).max(dy * sh / dh + 1).min(sh));
            let mut sum = [0u32; 4];
            for sy in y0..y1 {
                for p in bytes[(sy * sw + x0) * 4..(sy * sw + x1) * 4].chunks_exact(4) {
                    let a = p[3] as u32;
                    for k in 0..3 {
                        sum[k] += p[k] as u32 * a / 255;
                    }
                    sum[3] += a;
                }
            }
            let n = ((x1 - x0) * (y1 - y0)).max(1) as u32;
            into[ty as usize * w + tx as usize] = sum.map(|v| (v / n) as u8);
        }
    }
}

struct Cover {
    layers: Rc<Layers>,
    live: LiveImage,
    /// When it was last drawn clearing, which no frame's record says.
    cleared: Option<web_time::Instant>,
}

thread_local! {
    static COVERS: RefCell<HashMap<(WindowId, u64), Cover>> = RefCell::default();
    static ARMED: RefCell<Vec<WindowId>> = RefCell::default();
    static EPOCH: web_time::Instant = web_time::Instant::now();
    static ACCENT: Cell<[f32; 3]> = const { Cell::new([0.; 3]) };
}

fn clock() -> f32 {
    EPOCH.with(|e| e.elapsed().as_secs_f32())
}

fn accent() -> [f32; 3] {
    let c = crate::theme::c(crate::theme::ACCENT).to_rgb();
    let rgb = [c.r, c.g, c.b];
    ACCENT.set(rgb);
    rgb
}

fn with<R>(key: u64, build: impl FnOnce(&Window) -> Layers, window: &Window, f: impl FnOnce(&mut Cover) -> R) -> R {
    let id = window.window_handle().window_id();
    COVERS.with_borrow_mut(|covers| {
        f(covers.entry((id, key)).or_insert_with(|| {
            let layers = Rc::new(build(window));
            let live = Rc::new(RefCell::new(layers.frame(clock(), accent(), None)));
            Cover { layers, live, cleared: None }
        }))
    })
}

/// Paints the flowing cover for `key`, building its layers the first time.
pub fn paint(key: u64, at: gpui::Point<Pixels>, build: impl FnOnce(&Window) -> Layers, window: &mut Window) {
    accent();
    let (live, bounds) = with(key, build, window, |c| (c.live.clone(), c.layers.bounds(at)));
    let _ = window.paint_live_image(bounds, Corners::default(), live);
    // Woken even when nothing may move: the step also lets go of covers no longer drawn.
    wake(window);
}

/// Paints the cover for `key` part way through clearing: `cleared` answers for a point of the box.
pub fn paint_clearing(key: u64, at: gpui::Point<Pixels>, build: impl FnOnce(&Window) -> Layers, cleared: &dyn Fn(f32, f32) -> f32, window: &mut Window) {
    let layers = with(key, build, window, |c| {
        c.cleared = Some(web_time::Instant::now());
        c.layers.clone()
    });
    let frame = layers.frame(clock(), accent(), Some(cleared));
    let _ = window.paint_image(layers.bounds(at), layers.bounds(at), Corners::default(), frame.clone(), 0, false);
    window.on_next_frame(move |window, _| {
        window.on_next_frame(move |window, _| {
            let _ = window.drop_image(frame);
        });
    });
    wake(window);
}

/// Keeps this window's covers flowing while any is on screen and the window is being watched.
pub fn wake(window: &mut Window) {
    let id = window.window_handle().window_id();
    if ARMED.with_borrow(|a| a.contains(&id)) || !COVERS.with_borrow(|c| c.keys().any(|k| k.0 == id)) {
        return;
    }
    ARMED.with_borrow_mut(|a| a.push(id));
    window.on_next_frame(step);
}

fn step(window: &mut Window, cx: &mut App) {
    let id = window.window_handle().window_id();
    ARMED.with_borrow_mut(|a| a.retain(|w| *w != id));
    let moving = window.animations_run() && !cx.reduce_motion() && gpui::animations_held().is_none();
    let (t, accent) = (clock(), ACCENT.get());
    let mut retired = Vec::new();
    let mut shown = false;
    let any = COVERS.with_borrow_mut(|covers| {
        covers.retain(|k, cover| {
            if k.0 != id {
                return true;
            }
            // Only the frames that show a cover hold its picture besides this map.
            if Rc::strong_count(&cover.live) == 1 && cover.cleared.is_none_or(|at| at.elapsed().as_secs_f32() > REVEAL) {
                retired.push(cover.live.borrow().clone());
                return false;
            }
            if moving && window.live_shown(&cover.live) {
                shown = true;
                retired.push(cover.live.replace(cover.layers.frame(t, accent, None)));
            }
            true
        });
        covers.keys().any(|k| k.0 == id)
    });
    window.present_live();
    for old in retired {
        let _ = window.drop_image(old);
    }
    if !any || !moving {
        return;
    }
    ARMED.with_borrow_mut(|a| a.push(id));
    // Scrolled away: look again now and then rather than at the display's rate.
    let wait = if shown { PACE } else { std::time::Duration::from_millis(100) };
    window
        .spawn(cx, async move |cx| {
            cx.background_executor().timer(wait).await;
            cx.update(|window, _| window.on_next_frame(step)).ok();
        })
        .detach();
}
