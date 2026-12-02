//! Which animated pictures the platform can show on compositor layers, and what the window
//! draws over each: plain fills drawn over one are evaluated here, once per draw, as the quad
//! shader would, and blended into each frame shown, so the picture can step with no render pass.

use crate::color::BackgroundTag;
use crate::{
    Background, Bounds, ColorSpace, ContentMask, DevicePixels, Hsla, MediaCover, MediaLayer, Quad, Scene, ScaledPixels,
    point, size,
};

/// Past this many pixels a fill drawn over a picture is cheaper left to the GPU.
const MAX_COVER_PIXELS: i32 = 1 << 18;

/// Where an animated picture is drawn and what the window draws over it.
pub(crate) struct Placed {
    pub layer: MediaLayer,
    /// Something is drawn over it: the picture must not show through its own transparent
    /// pixels, where the window's drawing already holds that fill.
    pub covered: bool,
    /// Pictures drawn over it, by sprite index: it shows as drawn only while each of them is
    /// a layer stacked above it.
    pub above: Vec<usize>,
    /// The last of its covers in draw order: a picture above must be drawn after it.
    pub last_cover: Option<crate::DrawOrder>,
}

/// Sprite `ix` as a compositor layer, or `None` when only the window's drawing can show it as
/// drawn: greyscale, a mask edge or fade across it, or something drawn over it that is not a
/// plain fill.
pub(crate) fn place(
    scene: &Scene,
    ix: usize,
    id: u64,
    image: Bounds<ScaledPixels>,
    shown: Bounds<ScaledPixels>,
    frame_size: crate::Size<DevicePixels>,
) -> Option<Placed> {
    let s = &scene.polychrome_sprites[ix];
    if s.grayscale != crate::PaddedBool32::from(false)
        || s.opacity <= 0.
        || frame_size.width.0 <= 0
        || frame_size.height.0 <= 0
    {
        return None;
    }
    let c = s.corner_radii;
    if c.top_right != c.top_left || c.bottom_right != c.top_left || c.bottom_left != c.top_left {
        return None;
    }
    let mask = &s.content_mask;
    let visible = s.bounds.intersect(&mask.bounds);
    if visible.is_empty() {
        return None;
    }
    let (top, bottom) = (visible.origin.y, visible.origin.y + visible.size.height);
    let (left, right) = (visible.origin.x, visible.origin.x + visible.size.width);
    let f = &mask.fade;
    let zero = ScaledPixels(0.);
    if (f.top_len > zero && top < f.top + f.top_len)
        || (f.bottom_len > zero && bottom > f.bottom - f.bottom_len)
        || (f.left_len > zero && left < f.left + f.left_len)
        || (f.right_len > zero && right > f.right - f.right_len)
    {
        return None;
    }
    let m = mask.corner_radii;
    let round = m.top_left.max(m.top_right).max(m.bottom_left).max(m.bottom_right);
    if round > zero {
        let b = mask.bounds;
        let clear_x = left >= b.origin.x + round && right <= b.origin.x + b.size.width - round;
        let clear_y = top >= b.origin.y + round && bottom <= b.origin.y + b.size.height - round;
        if !clear_x && !clear_y {
            return None;
        }
    }
    let source = shown_part(image, shown);
    // Frame pixels land one to one on the window's: fills blend into them as into its own.
    let (fw, fh) = (frame_size.width.0 as f32, frame_size.height.0 as f32);
    let (sx0, sy0) = (source.origin.x * fw, source.origin.y * fh);
    // Only so does the blend land on the very pixels, and the shader's dither on the very
    // positions, that the window's drawing would give them.
    let whole = |v: f32| (v - v.round()).abs() < 0.001;
    let one_to_one = (s.bounds.size.width.0 - source.size.width * fw).abs() < 0.01
        && (s.bounds.size.height.0 - source.size.height * fh).abs() < 0.01
        && whole(s.bounds.origin.x.0 - sx0)
        && whole(s.bounds.origin.y.0 - sy0);
    let scale = [
        s.bounds.size.width.0 / (source.size.width * fw).max(f32::EPSILON),
        s.bounds.size.height.0 / (source.size.height * fh).max(f32::EPSILON),
    ];
    let grid = Grid {
        origin: [s.bounds.origin.x.0 - sx0 * scale[0], s.bounds.origin.y.0 - sy0 * scale[1]],
        scale,
        size: [frame_size.width.0, frame_size.height.0],
        one_to_one,
    };
    let Over { covers, above, last_cover } = covers(scene, ix, visible, &grid)?;
    // A fill blended into the frame fades with it.
    if !covers.is_empty() && s.opacity < 1. {
        return None;
    }
    let covered = !covers.is_empty();
    Some(Placed {
        layer: MediaLayer {
            id,
            bounds: s.bounds,
            source,
            clip: mask.bounds,
            corner_radius: c.top_left.0,
            opacity: s.opacity,
            size: frame_size,
            covers,
        },
        covered,
        above,
        last_cover,
    })
}

/// Sprite `ix` as a compositor layer below the window, which punches the sprite's hole for
/// it: whatever the window draws over it, and its rounding, mask and fade, then show as drawn.
/// Only opaque frames can, which the caller checks: a transparent pixel would show through the
/// window to what is behind it. The part shown must start and end on whole multiples of `unit`
/// device pixels, where the compositor can place a surface.
pub(crate) fn place_below(
    scene: &Scene,
    ix: usize,
    id: u64,
    image: Bounds<ScaledPixels>,
    shown: Bounds<ScaledPixels>,
    frame_size: crate::Size<DevicePixels>,
    unit: f32,
) -> Option<Placed> {
    let s = &scene.polychrome_sprites[ix];
    let visible = s.bounds.intersect(&s.content_mask.bounds);
    let whole = |v: ScaledPixels| ((v.0 / unit) - (v.0 / unit).round()).abs() < 0.01;
    if s.grayscale != crate::PaddedBool32::from(false)
        || s.opacity <= 0.
        || frame_size.width.0 <= 0
        || frame_size.height.0 <= 0
        || visible.is_empty()
        || !whole(visible.origin.x)
        || !whole(visible.origin.y)
        || !whole(visible.origin.x + visible.size.width)
        || !whole(visible.origin.y + visible.size.height)
    {
        return None;
    }
    Some(Placed {
        layer: MediaLayer {
            id,
            bounds: s.bounds,
            source: shown_part(image, shown),
            clip: s.content_mask.bounds,
            corner_radius: s.corner_radii.top_left.0,
            opacity: s.opacity,
            size: frame_size,
            covers: Vec::new(),
        },
        covered: true,
        above: Vec::new(),
        last_cover: None,
    })
}

/// The part of `image` that `shown` is, as fractions of it.
fn shown_part(image: Bounds<ScaledPixels>, shown: Bounds<ScaledPixels>) -> Bounds<f32> {
    Bounds {
        origin: point(
            (shown.origin.x - image.origin.x).0 / image.size.width.0.max(f32::EPSILON),
            (shown.origin.y - image.origin.y).0 / image.size.height.0.max(f32::EPSILON),
        ),
        size: size(
            shown.size.width.0 / image.size.width.0.max(f32::EPSILON),
            shown.size.height.0 / image.size.height.0.max(f32::EPSILON),
        ),
    }
}

/// Where a frame's pixels land in the window: pixel (x, y) is centred on
/// `origin + ((x + 0.5) * scale.0, (y + 0.5) * scale.1)`.
struct Grid {
    origin: [f32; 2],
    /// Window pixels per frame pixel.
    scale: [f32; 2],
    size: [i32; 2],
    /// Frame pixels land one to one on whole window pixels: fills blend into them exactly.
    /// Otherwise the compositor scales the frame, and a fill blended into it first matches the
    /// window's own blend only where it varies little from one pixel to the next.
    one_to_one: bool,
}

struct Over {
    covers: Vec<MediaCover>,
    above: Vec<usize>,
    last_cover: Option<crate::DrawOrder>,
}

/// What the render draws after sprite `ix` on `area`: plain fills as covers and pictures by
/// index, or `None` if any of it is something else.
fn covers(scene: &Scene, ix: usize, area: Bounds<ScaledPixels>, grid: &Grid) -> Option<Over> {
    let order = scene.polychrome_sprites[ix].order;
    let lands = |bounds: Bounds<ScaledPixels>, mask: &ContentMask<ScaledPixels>| bounds.intersect(&mask.bounds).intersects(&area);
    macro_rules! after {
        ($list:expr, $later_on_tie:expr) => {
            $list.iter().any(|p| (p.order > order || (p.order == order && $later_on_tie)) && lands(p.bounds, &p.content_mask))
        };
    }
    let shadows = scene.shadows.iter().any(|p| {
        let blur = ScaledPixels(p.blur_radius.0 * 2.);
        p.order > order && lands(p.bounds.dilate(blur), &p.content_mask)
    });
    let other = shadows
        || after!(scene.paths, false)
        || after!(scene.underlines, false)
        || after!(scene.monochrome_sprites, false)
        || after!(scene.subpixel_sprites, false)
        || after!(scene.surfaces, true)
        || after!(scene.backdrops, true);
    if other {
        return None;
    }
    let above = scene
        .polychrome_sprites
        .iter()
        .enumerate()
        .filter(|&(i, p)| i != ix && (p.order > order || (p.order == order && i > ix)) && lands(p.bounds, &p.content_mask))
        .map(|(i, _)| i)
        .collect();
    // Quads at one order draw in list order, which is the order covers stack in.
    let mut covers = Vec::new();
    let mut last_cover = None;
    for q in scene.quads.iter().filter(|q| q.order > order && lands(q.bounds, &q.content_mask)) {
        if let Some(cover) = cover(q, area, grid)? {
            covers.push(cover);
            last_cover = last_cover.max(Some(q.order));
        }
    }
    Some(Over { covers, above, last_cover })
}

/// Quad `q` where it lands on `area`, evaluated as the quad shader draws it at each frame pixel
/// under it: `None` if it is more than an unrounded, unbordered fill, `Some(None)` if it covers
/// no pixel there.
fn cover(q: &Quad, area: Bounds<ScaledPixels>, grid: &Grid) -> Option<Option<MediaCover>> {
    let square = |c: &crate::Corners<ScaledPixels>| {
        c.top_left.0 == 0. && c.top_right.0 == 0. && c.bottom_right.0 == 0. && c.bottom_left.0 == 0.
    };
    let b = &q.border_widths;
    if !square(&q.corner_radii)
        || !square(&q.content_mask.corner_radii)
        || b.top.0 != 0.
        || b.right.0 != 0.
        || b.bottom.0 != 0.
        || b.left.0 != 0.
    {
        return None;
    }
    let bg = &q.background;
    let gradient = match bg.tag {
        BackgroundTag::Solid => false,
        BackgroundTag::LinearGradient if bg.color_space == ColorSpace::Srgb => true,
        _ => return None,
    };
    let clip = q.bounds.intersect(&q.content_mask.bounds).intersect(&area);
    let lit = |lo: f32, hi: f32| (hi - 0.5).ceil() > (lo - 0.5).ceil();
    if !lit(clip.origin.x.0, (clip.origin.x + clip.size.width).0) || !lit(clip.origin.y.0, (clip.origin.y + clip.size.height).0) {
        return Some(None);
    }
    let f = &q.content_mask.fade;
    let faded = f.top_len.0 > 0. || f.bottom_len.0 > 0. || f.left_len.0 > 0. || f.right_len.0 > 0.;
    let (solid, c0, c1) = (rgba(bg.solid), rgba(bg.colors[0].color), rgba(bg.colors[1].color));
    let scaled = !grid.one_to_one;
    // Scaled, each window pixel mixes neighbouring frame pixels: the fill's edges must fall
    // outside the picture shown or where the fill is all but clear, and its dither, drawn per
    // window pixel, can't be reproduced.
    let mut clip = clip;
    if scaled {
        if grid.scale[0] < 0.999 || grid.scale[1] < 0.999 {
            return None;
        }
        let alpha = |p: [f32; 2]| {
            let c = if gradient { fill_gradient(bg, p, &q.bounds, c0, c1, false) } else { solid };
            c[3] * fade_alpha(p, &q.content_mask)
        };
        let lit = q.bounds.intersect(&q.content_mask.bounds);
        let (l, t) = (area.origin.x.0, area.origin.y.0);
        let (r, b) = (l + area.size.width.0, t + area.size.height.0);
        let (xs, ys) = ([l, (l + r) / 2., r], [t, (t + b) / 2., b]);
        let clear = |edge: f32, lo: f32, hi: f32, at: &dyn Fn(f32) -> [f32; 2], along: &[f32; 3]| {
            edge <= lo || edge >= hi || along.iter().all(|&v| alpha(at(v)) * 255. <= 2.)
        };
        let (ll, lt) = (lit.origin.x.0, lit.origin.y.0);
        let (lr, lb) = (ll + lit.size.width.0, lt + lit.size.height.0);
        if !clear(ll, l, r, &|v| [ll, v], &ys)
            || !clear(lr, l, r, &|v| [lr, v], &ys)
            || !clear(lt, t, b, &|v| [v, lt], &xs)
            || !clear(lb, t, b, &|v| [v, lb], &xs)
        {
            return None;
        }
        // Frame pixels just past the picture shown still mix into its edge pixels: the fill
        // carries on over them where it ends beyond the picture.
        let reach = |edge: f32, lo: f32, hi: f32, k: f32, out: f32| if edge <= lo || edge >= hi { edge + out * k } else { edge };
        let (cl, ct) = (reach(ll, l, r, grid.scale[0], -1.), reach(lt, t, b, grid.scale[1], -1.));
        let (cr, cb) = (reach(lr, l, r, grid.scale[0], 1.), reach(lb, t, b, grid.scale[1], 1.));
        clip = Bounds { origin: point(ScaledPixels(cl), ScaledPixels(ct)), size: size(ScaledPixels(cr - cl), ScaledPixels(cb - ct)) };
    }
    // Frame pixels whose centres the quad covers, as the rasteriser picks window pixels.
    let first = |edge: f32, origin: f32, scale: f32, len: i32| ((((edge - origin) / scale) - 0.5).ceil() as i32).clamp(0, len);
    let [ox, oy] = grid.origin;
    let [kx, ky] = grid.scale;
    let (x0, x1) = (first(clip.origin.x.0, ox, kx, grid.size[0]), first((clip.origin.x + clip.size.width).0, ox, kx, grid.size[0]));
    let (y0, y1) = (first(clip.origin.y.0, oy, ky, grid.size[1]), first((clip.origin.y + clip.size.height).0, oy, ky, grid.size[1]));
    let (w, h) = (x1 - x0, y1 - y0);
    if w <= 0 || h <= 0 {
        return Some(None);
    }
    let rect = Bounds { origin: point(DevicePixels(x0), DevicePixels(y0)), size: size(DevicePixels(w), DevicePixels(h)) };
    // One colour for all: the shader dithers only gradients.
    if !gradient && !faded {
        return Some(Some(MediaCover { rect, blend: vec![blend(rgba(bg.solid))] }));
    }
    if w.saturating_mul(h) > MAX_COVER_PIXELS {
        return None;
    }
    let mut out = Vec::with_capacity(w as usize * h as usize);
    for y in y0..y1 {
        for x in x0..x1 {
            let p = [ox + (x as f32 + 0.5) * kx, oy + (y as f32 + 0.5) * ky];
            let mut color = if gradient { fill_gradient(bg, p, &q.bounds, c0, c1, !scaled) } else { solid };
            color[3] *= fade_alpha(p, &q.content_mask);
            out.push(blend(color));
        }
    }
    Some(Some(MediaCover { rect, blend: out }))
}

/// A shader colour as the blend unit takes it into a render target of 8 bits a channel:
/// clamped, its blue, green and red times its alpha out of 255, and one less its alpha.
fn blend(color: [f32; 4]) -> [f32; 4] {
    let a = color[3].clamp(0., 1.);
    let c = |v: f32| v.clamp(0., 1.) * a * 255.;
    [c(color[2]), c(color[1]), c(color[0]), 1. - a]
}

/// The shader's `hsla_to_rgba`.
fn rgba(c: Hsla) -> [f32; 4] {
    let h = c.h * 6.;
    let chroma = (1. - (2. * c.l - 1.).abs()) * c.s;
    let x = chroma * (1. - ((h % 2.) - 1.).abs());
    let m = c.l - chroma / 2.;
    let (r, g, b) = match h {
        h if (0. ..1.).contains(&h) => (chroma, x, 0.),
        h if (1. ..2.).contains(&h) => (x, chroma, 0.),
        h if (2. ..3.).contains(&h) => (0., chroma, x),
        h if (3. ..4.).contains(&h) => (0., x, chroma),
        h if (4. ..5.).contains(&h) => (x, 0., chroma),
        _ => (chroma, 0., x),
    };
    [r + m, g + m, b + m, c.a]
}

/// The shader's sRGB linear gradient at pixel centre `p`, with its dither when `dither`.
fn fill_gradient(bg: &Background, p: [f32; 2], bounds: &Bounds<ScaledPixels>, c0: [f32; 4], c1: [f32; 4], dither: bool) -> [f32; 4] {
    let radians = ((bg.gradient_angle_or_pattern_height % 360.) - 90.) * (std::f32::consts::PI / 180.);
    let mut dir = [radians.cos(), radians.sin()];
    let (bw, bh) = (bounds.size.width.0, bounds.size.height.0);
    if bw > bh {
        dir[1] *= bh / bw;
    } else {
        dir[0] *= bw / bh;
    }
    let half = [bw / 2., bh / 2.];
    let to = [p[0] - (bounds.origin.x.0 + half[0]), p[1] - (bounds.origin.y.0 + half[1])];
    let mut t = (to[0] * dir[0] + to[1] * dir[1]) / (dir[0] * dir[0] + dir[1] * dir[1]).sqrt();
    t = if dir[0].abs() > dir[1].abs() { (t + half[0]) / bw } else { (t + half[1]) / bh };
    let (s0, s1) = (bg.colors[0].percentage, bg.colors[1].percentage);
    t = ((t - s0) / (s1 - s0)).clamp(0., 1.);
    let mut color = [0.; 4];
    for i in 0..4 {
        color[i] = c0[i] + (c1[i] - c0[i]) * t;
    }
    if !dither {
        return color;
    }
    let fract = |v: f32| v - v.floor();
    let seed = [p[0] * 0.618_034, p[1] * 0.618_034];
    let r1 = fract((seed[0] * 12.9898 + seed[1] * 78.233).sin() * 43758.547);
    let r2 = fract((seed[0] * 39.346 + seed[1] * 11.135).sin() * 24634.635);
    let tri = r1 + r2 - 1.;
    for c in &mut color[..3] {
        *c += tri * 2. / 255.;
    }
    color[3] += tri * 3. / 255.;
    color
}

/// The shader's `mask_alpha` for an unrounded mask: its fades.
fn fade_alpha(p: [f32; 2], mask: &ContentMask<ScaledPixels>) -> f32 {
    let f = &mask.fade;
    let mut alpha = 1.;
    if f.top_len.0 > 0. {
        alpha *= ((p[1] - f.top.0) / f.top_len.0).clamp(0., 1.);
    }
    if f.bottom_len.0 > 0. {
        alpha *= ((f.bottom.0 - p[1]) / f.bottom_len.0).clamp(0., 1.);
    }
    if f.left_len.0 > 0. {
        alpha *= ((p[0] - f.left.0) / f.left_len.0).clamp(0., 1.);
    }
    if f.right_len.0 > 0. {
        alpha *= ((f.right.0 - p[0]) / f.right_len.0).clamp(0., 1.);
    }
    alpha
}
