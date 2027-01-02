//! A still shadow drawn from a small picture of its blur, kept in the atlas and stretched. Blurring
//! per pixel costs a tiled GPU more than anything else a scene holds.

use std::borrow::Cow;

use smallvec::SmallVec;

use crate::{
    AtlasKey, AtlasTile, Bounds, Corners, DevicePixels, PlatformAtlas, ScaledPixels, Shadow, Size,
    point, size,
};

/// [`AtlasTile::padding`] of a tile whose coverage is drawn as it is, not corrected as text is.
pub const EXACT: u32 = 1;

/// Blurs under this many device pixels are as cheap to draw as to look up.
const LEAST_BLUR: f32 = 4.;
/// The most texels one takes, each a byte.
const MOST_TEXELS: usize = 128 * 128;
/// The most blurs one window makes.
const MOST_MADE: usize = 256;

/// Texels to a blur radius: a straight line between them stays within a quarter of an 8-bit step.
const FINE: f32 = 4.;
/// Steps to a blur radius a box's size and rounding are told apart by.
const STEPS: f32 = 64.;

/// What tells one shadow's blur from another's: its box and rounding, in [`STEPS`]. A shadow that
/// grows is the same one drawn larger, and any side long enough to be solid midway counts as 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SoftShadowParams {
    size: [u32; 2],
    radius: u32,
}

/// The blurs of one window's shadows.
pub(crate) struct SoftShadows {
    atlas: std::sync::Arc<dyn PlatformAtlas>,
    last: SmallVec<[SoftShadowParams; 8]>,
    now: SmallVec<[SoftShadowParams; 8]>,
    made: usize,
}

/// A piece of a blur: where it lies in the scene, and its tile.
pub(crate) type Piece = (Bounds<ScaledPixels>, AtlasTile);

/// How a blur is laid out along one axis.
struct Axis {
    /// The box as the tile holds it, in blur radii.
    len: f32,
    texels: usize,
    /// How many texels lie before the one that is stretched, if the box is long enough.
    ends: Option<usize>,
}

impl SoftShadowParams {
    fn of(shadow: &Shadow) -> Option<Self> {
        let blur = shadow.blur_radius.0;
        let (r, s) = (&shadow.corner_radii, &shadow.bounds.size);
        let round = r.top_left.0;
        // Unlike corners meet in a step down the middle, which a tile would smear.
        if blur < LEAST_BLUR || [r.top_right.0, r.bottom_right.0, r.bottom_left.0] != [round; 3] {
            return None;
        }
        let steps = |v: f32| (v / blur * STEPS).round() as u32;
        let radius = steps(round);
        let solid = Self::corner(radius) * 2. + 3. / FINE;
        let side = |v: f32| if v / blur > solid { 0 } else { steps(v).max(1) };
        let params = Self { size: [side(s.width.0), side(s.height.0)], radius };
        let [x, y] = params.axes();
        (s.width.0 > 0. && s.height.0 > 0. && x.texels * y.texels <= MOST_TEXELS).then_some(params)
    }

    /// How far in from a side its corners and its blur reach, whole texels, in blur radii.
    fn corner(radius: u32) -> f32 {
        ((3. + radius as f32 / STEPS) * FINE).ceil() / FINE
    }

    fn axes(&self) -> [Axis; 2] {
        self.size.map(|side| {
            if side == 0 {
                let corner = Self::corner(self.radius);
                let ends = ((3. + corner) * FINE) as usize + 1;
                Axis { len: 2. * corner + 3. / FINE, texels: 2 * ends + 1, ends: Some(ends) }
            } else {
                let len = side as f32 / STEPS;
                Axis { len, texels: ((len + 6.) * FINE).ceil() as usize, ends: None }
            }
        })
    }

    fn render(&self, [x, y]: &[Axis; 2]) -> Vec<u8> {
        let half = [x.len / 2., y.len / 2.];
        // No two corners can round more than the box they share.
        let radii = Corners::all(ScaledPixels((self.radius as f32 / STEPS).min(half[0].min(half[1]))));
        let at = |i: usize, half: f32| (i as f32 + 0.5) / FINE - 3. - half;
        let mut out = Vec::with_capacity(x.texels * y.texels);
        for v in 0..y.texels {
            for u in 0..x.texels {
                let alpha = coverage([at(u, half[0]), at(v, half[1])], half, &radii, 1.);
                out.push((alpha.clamp(0., 1.) * 255.).round() as u8);
            }
        }
        out
    }
}

impl Axis {
    /// Each piece's span: where it starts and ends in the scene, and in the tile.
    fn spans(&self, blur: f32, start: f32, len: f32) -> SmallVec<[(f32, f32, usize, usize); 3]> {
        let texel = blur / FINE;
        match self.ends {
            Some(ends) => {
                let (from, to, side) = (start - 3. * blur, start + len + 3. * blur, ends as f32 * texel);
                SmallVec::from_iter([
                    (from, from + side, 0, ends),
                    (from + side, to - side, ends, ends + 1),
                    (to - side, to, ends + 1, self.texels),
                ])
            }
            None => {
                let from = start + (len - self.len * blur) / 2. - 3. * blur;
                SmallVec::from_iter([(from, from + self.texels as f32 * texel, 0, self.texels)])
            }
        }
    }
}

impl SoftShadows {
    pub(crate) fn new(atlas: std::sync::Arc<dyn PlatformAtlas>) -> Self {
        Self { atlas, last: SmallVec::new(), now: SmallVec::new(), made: 0 }
    }

    /// Whether `shadow` is a still one whose blur is worth keeping.
    pub(crate) fn takes(shadow: &Shadow) -> bool {
        shadow.pad == 0 && shadow.inset != crate::scene_fill::INSET && shadow.blur_radius.0 >= LEAST_BLUR
    }

    /// A frame's scenes are all finished.
    pub(crate) fn turn(&mut self) {
        std::mem::swap(&mut self.last, &mut self.now);
        self.now.clear();
    }

    /// `shadow` in pieces of its blur, which is made once a second frame running asks for it: one
    /// whose shape changes would leave a tile behind for every frame.
    pub(crate) fn pieces(&mut self, shadow: &Shadow) -> Option<SmallVec<[Piece; 9]>> {
        let params = SoftShadowParams::of(shadow)?;
        let axes = params.axes();
        let stays = self.last.contains(&params) && self.made < MOST_MADE;
        if !self.now.contains(&params) {
            self.now.push(params);
        }
        let made = &mut self.made;
        let texels = size(DevicePixels(axes[0].texels as i32), DevicePixels(axes[1].texels as i32));
        let tile = self
            .atlas
            .get_or_insert_padded_with(AtlasKey::SoftShadow(params), &mut || {
                *made += stays as usize;
                Ok(stays.then(|| (texels, Cow::Owned(params.render(&axes)))))
            })
            .ok()??;
        let (b, blur) = (&shadow.bounds, shadow.blur_radius.0);
        let columns = axes[0].spans(blur, b.origin.x.0, b.size.width.0);
        let rows = axes[1].spans(blur, b.origin.y.0, b.size.height.0);
        let piece = |&(x0, x1, u0, u1): &(f32, f32, usize, usize), &(y0, y1, v0, v1): &(f32, f32, usize, usize)| {
            let bounds = Bounds { origin: point(ScaledPixels(x0), ScaledPixels(y0)), size: size(ScaledPixels(x1 - x0), ScaledPixels(y1 - y0)) };
            let at = tile.bounds.origin;
            let part = Bounds {
                origin: point(DevicePixels(at.x.0 + u0 as i32), DevicePixels(at.y.0 + v0 as i32)),
                size: Size { width: DevicePixels((u1 - u0) as i32), height: DevicePixels((v1 - v0) as i32) },
            };
            (bounds, AtlasTile { padding: EXACT, bounds: part, ..tile })
        };
        Some(rows.iter().flat_map(|row| columns.iter().map(move |column| piece(column, row))).collect())
    }
}

fn erf(x: f32) -> f32 {
    let a = x.abs();
    let r = 1. + (0.278393 + (0.230389 + (0.000972 + 0.078108 * a) * a) * a) * a;
    x.signum() * (1. - 1. / r.powi(4))
}

/// `fs_shadow`'s own arithmetic at `p` from the middle of a box of `half` its size, so the parts it
/// still draws meet these without a seam.
#[doc(hidden)]
pub fn coverage(p: [f32; 2], half: [f32; 2], radii: &Corners<ScaledPixels>, blur: f32) -> f32 {
    let r = [radii.top_left.0, radii.top_right.0, radii.bottom_right.0, radii.bottom_left.0];
    let corner = r[match (p[0] < 0., p[1] < 0.) {
        (true, true) => 0,
        (false, true) => 1,
        (false, false) => 2,
        (true, false) => 3,
    }];
    let most = r.iter().fold(0f32, |a, b| a.max(*b));
    let clear = [0, 1].map(|i| p[i].abs() < half[i] - (3. * blur + most));
    let scale = std::f32::consts::FRAC_1_SQRT_2 / blur;
    if clear == [true; 2] {
        return 1.;
    }
    if clear != [false; 2] {
        let edge = |i: usize| 0.5 * (erf((p[i] + half[i]) * scale) - erf((p[i] - half[i]) * scale));
        return edge(0) * edge(1);
    }
    let (low, high) = (p[1] - half[1], p[1] + half[1]);
    let (start, end) = ((-3. * blur).clamp(low, high), (3. * blur).clamp(low, high));
    let step = (end - start) / 4.;
    (0..4)
        .map(|i| {
            let y = start + step * (i as f32 + 0.5);
            let delta = (half[1] - corner - (p[1] - y).abs()).min(0.);
            let curved = half[0] - corner + (corner * corner - delta * delta).max(0.).sqrt();
            let across = 0.5 * (erf((p[0] + curved) * scale) - erf((p[0] - curved) * scale));
            let bell = (-(y * y) / (2. * blur * blur)).exp() / (std::f32::consts::TAU.sqrt() * blur);
            across * bell * step
        })
        .sum()
}
