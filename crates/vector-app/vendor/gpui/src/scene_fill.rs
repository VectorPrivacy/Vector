//! Takes apart what shades far more pixels than it needs to. A rounded card is one flat colour
//! inside a thin rim, and a picture hides whatever it is drawn on: drawn in pieces, each middle
//! needs neither the full shader nor blending, and what lies under it isn't drawn at all.

use std::sync::atomic::{AtomicU32, Ordering};

use smallvec::SmallVec;

use crate::{
    BorderStyle, Bounds, ContentMask, Corners, DrawOrder, Edges, Hsla, PolychromeSprite, Quad, Rgba, ScaledPixels, Scene, Shading, Shadow,
    TransformationMatrix, point,
    scene::{area_of, encloses},
    size,
};

/// Rounded and bordered cards are drawn as a rim and a flat middle.
pub const FILL_SLICE: u32 = 1;
/// A see-through fill on one opaque colour takes the colour the two make.
pub const FILL_FLATTEN: u32 = 2;
/// The middle of an opaque picture is drawn unblended, and hides what is under it.
pub const FILL_PICTURES: u32 = 4;
/// What a cover hides is cut out of any quad, not only a flat one.
pub const FILL_TRIM: u32 = 8;
/// Cards whose middle stays see-through are sliced too: only for telling costs apart.
pub const FILL_SLICE_CLEAR: u32 = 16;
/// A shadow is shaded only where it can show: round its element, and clear of what covers it.
pub const FILL_SHADOWS: u32 = 32;
/// The middle of a gradient is drawn by a shader of its own.
pub const FILL_GRADIENTS: u32 = 64;
/// A black shade over a picture's middle darkens the picture instead. Only a renderer that draws
/// [`Shading::Opaque`] pictures by a shader of their own can: [`dim_pictures`].
pub const FILL_DIM: u32 = 128;
/// A card is cut at its corners where that leaves less to the full shader than a rim does.
pub const FILL_CORNERS: u32 = 256;
/// Still shadows are drawn from a small picture of their blur. Only a renderer that leaves
/// [`crate::EXACT`] tiles uncorrected can: [`soften_shadows`].
pub const FILL_SOFT: u32 = 1024;
/// [`FILL_FLATTEN`] over several flat colours side by side, a piece on each.
pub const FILL_TILES: u32 = 512;
/// A see-through picture, or its middle, is drawn by the pictures' plain shader, blended.
pub const FILL_CLEAR_PICTURES: u32 = 2048;

static FILL: AtomicU32 = AtomicU32::new(
    FILL_SLICE | FILL_FLATTEN | FILL_PICTURES | FILL_TRIM | FILL_SHADOWS | FILL_GRADIENTS | FILL_CORNERS | FILL_TILES | FILL_CLEAR_PICTURES,
);

/// The renderer multiplies a solid picture's colours by its opacity.
pub fn dim_pictures() {
    FILL.fetch_or(FILL_DIM, Ordering::Relaxed);
}

/// The renderer draws an [`crate::EXACT`] tile's coverage as it is.
pub fn soften_shadows() {
    FILL.fetch_or(FILL_SOFT, Ordering::Relaxed);
}

/// Chooses which of the `FILL_*` savings scenes make, for comparing them on a device.
pub fn set_fill_savings(bits: u32) {
    FILL.store(bits, Ordering::Relaxed);
}

#[cfg(any(test, feature = "test-support"))]
thread_local!(static TESTED: std::cell::Cell<Option<u32>> = const { std::cell::Cell::new(None) });

/// Chooses the savings of this thread's scenes alone.
#[cfg(any(test, feature = "test-support"))]
pub fn test_fill_savings(bits: Option<u32>) {
    TESTED.set(bits);
}

/// Which `FILL_*` savings scenes make now.
pub fn fill_savings() -> u32 {
    #[cfg(any(test, feature = "test-support"))]
    if let Some(bits) = TESTED.get() {
        return bits;
    }
    FILL.load(Ordering::Relaxed)
}

pub(crate) fn fill_saves(bit: u32) -> bool {
    fill_savings() & bit != 0
}

/// Rounding too small to show, for a square piece that must be antialiased.
const SOFT: f32 = 1e-3;
/// The most pieces a see-through fill is cut into over what it lies on, and the least of one.
const MOST_TILES: usize = 8;
const TILE_WORTH: f32 = 32. * 32.;
/// How many device pixels cutting at the corners must take off the full shader for its pieces.
const CORNERS_WORTH: f32 = 48. * 48.;
/// Below this many device pixels, pieces cost more than their shader saves.
const WORTH: f32 = 96. * 96.;
/// [`Shadow::inset`] of one drawn inside its element, and of one drawn only outside it.
pub(crate) const INSET: u32 = 1;
const OUTSIDE: u32 = 2;
/// The most cards or pictures one frame takes apart.
const MOST: usize = 48;

type Area = Bounds<ScaledPixels>;

fn edges(b: &Area) -> [f32; 4] {
    [b.origin.x.0, b.origin.y.0, b.origin.x.0 + b.size.width.0, b.origin.y.0 + b.size.height.0]
}

fn area([x0, y0, x1, y1]: [f32; 4]) -> Area {
    Bounds { origin: point(ScaledPixels(x0), ScaledPixels(y0)), size: size(ScaledPixels(x1 - x0), ScaledPixels(y1 - y0)) }
}

fn radii(c: &Corners<ScaledPixels>) -> [f32; 4] {
    [c.top_left.0, c.top_right.0, c.bottom_right.0, c.bottom_left.0]
}

/// How far in from an edge between corners of these radii the fill is whole: the shaders'
/// `round_inset`, and nothing for a square edge on a pixel boundary.
fn inset(edge: f32, r0: f32, r1: f32, border: f32) -> f32 {
    let r = r0.max(r1);
    let round = if r > 0. {
        0.2929 * r + 1.
    } else if edge.fract() == 0. {
        0.
    } else {
        0.5
    };
    round + if border > 0. { border + 0.5 } else { 0. }
}

/// The device pixels of a box that are all fill: clear of its corners and borders, and of the
/// mask's own corners and fades. `texel` is how far a picture's edge texels reach in.
fn middle(bounds: &Area, corners: &Corners<ScaledPixels>, borders: [f32; 4], mask: &ContentMask<ScaledPixels>, texel: [f32; 2]) -> Option<Area> {
    let (b, m, c, f) = (edges(bounds), edges(&mask.bounds), radii(corners), &mask.fade);
    let mask_radius = radii(&mask.corner_radii).into_iter().fold(0f32, f32::max);
    let mask_inset = if mask_radius > 0. { 0.2929 * mask_radius + 1.5 } else { 0. };
    let mut lo = [b[0] + inset(b[0], c[0], c[3], borders[0]).max(texel[0]), b[1] + inset(b[1], c[0], c[1], borders[1]).max(texel[1])];
    let mut hi = [b[2] - inset(b[2], c[1], c[2], borders[2]).max(texel[0]), b[3] - inset(b[3], c[2], c[3], borders[3]).max(texel[1])];
    for i in 0..2 {
        lo[i] = lo[i].max(m[i] + mask_inset);
        hi[i] = hi[i].min(m[i + 2] - mask_inset);
    }
    if f.top_len.0 > 0. {
        lo[1] = lo[1].max(f.top.0 + f.top_len.0);
    }
    if f.bottom_len.0 > 0. {
        hi[1] = hi[1].min(f.bottom.0 - f.bottom_len.0);
    }
    if f.left_len.0 > 0. {
        lo[0] = lo[0].max(f.left.0 + f.left_len.0);
    }
    if f.right_len.0 > 0. {
        hi[0] = hi[0].min(f.right.0 - f.right_len.0);
    }
    let (lo, hi) = (lo.map(f32::ceil), hi.map(f32::floor));
    (hi[0] > lo[0] && hi[1] > lo[1]).then(|| area([lo[0], lo[1], hi[0], hi[1]]))
}

/// The masks of what `mask` shows of `bounds` around `cut`, whole device pixels inside it: at most
/// the bands above and below, and the sides between them. `None` where the mask's own corners
/// reach the box, as a narrower mask would move them.
fn around(bounds: &Area, mask: &ContentMask<ScaledPixels>, cut: &Area) -> Option<SmallVec<[ContentMask<ScaledPixels>; 4]>> {
    let square = ContentMask { fade: Default::default(), ..mask.clone() };
    if !square.is_square_over(bounds) {
        return None;
    }
    let bands = bands(&bounds.intersect(&mask.bounds), cut);
    Some(bands.map(|bounds| ContentMask { bounds, corner_radii: Corners::default(), ..mask.clone() }).collect())
}

/// What `mask` shows of `bounds`, cut clear of both their corners: at most three strips no corner
/// reaches, and a mask for each corner that rounds as `mask` does there. `radii` and `borders` are
/// the box's own. `None` where a fade reaches the box, corners meet, or a rounded mask is off
/// whole pixels, which it antialiases.
fn corner_cells(
    bounds: &Area,
    own: [f32; 4],
    borders: [f32; 4],
    mask: &ContentMask<ScaledPixels>,
) -> Option<(SmallVec<[Area; 3]>, SmallVec<[ContentMask<ScaledPixels>; 4]>)> {
    let (b, m, clip) = (edges(bounds), edges(&mask.bounds), radii(&mask.corner_radii));
    let [x0, y0, x1, y1] = edges(&bounds.intersect(&mask.bounds));
    let fades = ContentMask { corner_radii: Corners::default(), ..mask.clone() };
    let round = clip.iter().any(|r| 2. * r > (m[2] - m[0]).min(m[3] - m[1]));
    if round || m.iter().any(|v| v.fract() != 0.) || !fades.is_square_over(bounds) {
        return None;
    }
    // How far in from side `side` corner `corner` reaches. A box rounds by at most half of itself,
    // so a corner's piece of the mask is at least twice its radius.
    let depth = |corner: usize, side: usize, shown: f32| {
        let into = if side < 2 { 1. } else { -1. };
        let own = if own[corner] > 0. { b[side] + into * own[corner].max(borders[side]) } else { shown };
        let clip = if clip[corner] > 0. { m[side] + into * 2. * clip[corner] } else { shown };
        if side < 2 { shown.max(own).max(clip).ceil() } else { shown.min(own).min(clip).floor() }
    };
    let (tl, tr, br, bl) = (depth(0, 0, x0), depth(1, 2, x1), depth(2, 2, x1), depth(3, 0, x0));
    let (top, bottom) = (depth(0, 1, y0).max(depth(1, 1, y0)), depth(2, 3, y1).min(depth(3, 3, y1)));
    if tl > tr || bl > br || top > bottom {
        return None;
    }
    let some = |b: &[f32; 4]| b[2] > b[0] && b[3] > b[1];
    let strips = [[x0, top, x1, bottom], [tl, y0, tr, top], [bl, bottom, br, y1]].into_iter().filter(some).map(area).collect();
    let (r, none) = (&mask.corner_radii, Corners::<ScaledPixels>::default());
    let cells = [
        ([m[0], m[1], tl, top], Corners { top_left: r.top_left, ..none }),
        ([tr, m[1], m[2], top], Corners { top_right: r.top_right, ..none }),
        ([br, bottom, m[2], m[3]], Corners { bottom_right: r.bottom_right, ..none }),
        ([m[0], bottom, bl, m[3]], Corners { bottom_left: r.bottom_left, ..none }),
    ]
    .into_iter()
    .filter(|(cell, _)| some(&[cell[0].max(x0), cell[1].max(y0), cell[2].min(x1), cell[3].min(y1)]))
    .map(|(cell, corner_radii)| ContentMask { bounds: area(cell), corner_radii, ..mask.clone() })
    .collect();
    Some((strips, cells))
}

fn bands(whole: &Area, cut: &Area) -> impl Iterator<Item = Area> + use<> {
    let ([x0, y0, x1, y1], [cx0, cy0, cx1, cy1]) = (edges(whole), edges(cut));
    [[x0, y0, x1, cy0], [x0, cy1, x1, y1], [x0, cy0, cx0, cy1], [cx1, cy0, x1, cy1]]
        .into_iter()
        .filter(|b| b[2] > b[0] && b[3] > b[1])
        .map(area)
}

/// `over` blended on `under` in 8 bits a channel, as the target holds it.
fn blended(over: Hsla, under: Hsla) -> Hsla {
    let ([r, g, b, a], [ur, ug, ub, _]) = (over.shader_rgba(), under.shader_rgba());
    let mix = |o: f32, u: f32| {
        let u = (u * 255.).round() / 255.;
        ((o * a + u * (1. - a)) * 255.).round() / 255.
    };
    Rgba { r: mix(r, ur), g: mix(g, ug), b: mix(b, ub), a: 1. }.into()
}

impl Quad {
    /// This quad in pieces round `cut`, each drawing just what it drew there.
    fn rim(&self, cut: &Area) -> Option<SmallVec<[Quad; 4]>> {
        match around(&self.bounds, &self.content_mask, cut) {
            Some(masks) => Some(masks.into_iter().map(|content_mask| Quad { content_mask, ..*self }).collect()),
            // Without corners or borders of its own, its bounds can be cut and its mask kept.
            None if self.is_plain_fill() => Some(bands(&self.bounds, cut).map(|bounds| Quad { bounds, ..*self }).collect()),
            None => None,
        }
    }

    /// This solid card in pieces cut at its corners: flat fills, flat strips of its border, and the
    /// corners themselves, which keep the full shader, as do the slivers of a side off whole
    /// pixels. `None` where the corners meet, or a border is off whole pixels.
    fn corner_cut(&self, inner: Option<&Area>) -> Option<SmallVec<[Quad; 13]>> {
        let w = &self.border_widths;
        let widths = [w.left.0, w.top.0, w.right.0, w.bottom.0];
        let [x0, y0, x1, y1] = edges(&self.bounds);
        let whole = [x0, y0, x1, y1].iter().chain(&widths).all(|v| v.fract() == 0.);
        let bordered = widths != [0.; 4];
        if self.border_style != BorderStyle::Solid || self.background.pad != 0 || (bordered && !whole) {
            return None;
        }
        // Under a mask of its own rounding, a corner can only be cut out by its bounds, and a box
        // rounds by at most half of itself.
        let square = self.content_mask.is_square_over(&self.bounds);
        let r = radii(&self.corner_radii);
        // The shader antialiases a box with any rounding at all, and no other.
        if !whole && r == [0.; 4] {
            return None;
        }
        // Beside a rounded corner, a square one's border would end short.
        let uneven = (r[0] > 0.) != (r[1] > 0.) || (r[2] > 0.) != (r[3] > 0.);
        if bordered && (uneven || !square) {
            return None;
        }
        let [tl, tr, br, bl] = r.map(|r| if square { r } else { 2. * r });
        // A border thicker than its corner rounds square inside, past the corner.
        let (across, down) = (widths[0].max(widths[2]), widths[1].max(widths[3]));
        let reach = |r: f32, least: f32| if r > 0. { r.max(least) } else { 0. };
        // Every cut lies on whole pixels.
        let (left, right) = (|r| (x0 + reach(r, across)).ceil(), |r| (x1 - reach(r, across)).floor());
        let (tl, tr, br, bl, top, bottom) =
            (left(tl), right(tr), right(br), left(bl), (y0 + reach(tl.max(tr), down)).ceil(), (y1 - reach(bl.max(br), down)).floor());
        let (ox0, oy0, ox1, oy1) = (x0.ceil(), y0.ceil(), x1.floor(), y1.floor());
        if top > bottom || tl > tr || bl > br {
            return None;
        }
        let flat = Quad { corner_radii: Corners::default(), border_widths: Edges::default(), ..*self };
        let mut out = SmallVec::new();
        let put = |out: &mut SmallVec<[Quad; 13]>, of: &Quad, b: [f32; 4]| {
            if b[2] > b[0] && b[3] > b[1] {
                out.push(Quad { bounds: area(b), ..*of });
            }
        };
        let fill = self.background.as_solid().map_or(0., |c| c.a);
        // The mask can hold the middle back past a corner, where these would leave a gap.
        let meets = |[ix0, iy0, ix1, iy1]: &[f32; 4]| *iy0 <= top && *iy1 >= bottom && *ix0 <= tl.min(bl) && *ix1 >= tr.max(br);
        if let Some([ix0, iy0, ix1, iy1]) = inner.filter(|_| whole && square && fill >= 1.).map(edges).filter(meets) {
            // Opaque pieces may overlap where no mask thins them, so the middle keeps all it can
            // hide something under.
            put(&mut out, &flat, [ix0, iy0, ix1, iy1]);
            put(&mut out, &flat, [tl, y0, tr, iy0]);
            put(&mut out, &flat, [bl, iy1, br, y1]);
            put(&mut out, &flat, [x0, top, ix0, bottom]);
            put(&mut out, &flat, [ix1, top, x1, bottom]);
        } else if fill > 0. {
            put(&mut out, &flat, [ox0, top, ox1, bottom]);
            put(&mut out, &flat, [tl, oy0, tr, top]);
            put(&mut out, &flat, [bl, bottom, br, oy1]);
        }
        if bordered {
            let line = Quad { background: self.border_color.into(), ..flat };
            put(&mut out, &line, [tl, y0, tr, y0 + widths[1]]);
            put(&mut out, &line, [bl, y1 - widths[3], br, y1]);
            let (from, to) = (top.max(if r[0].max(r[1]) > 0. { y0 } else { y0 + widths[1] }), bottom.min(if r[2].max(r[3]) > 0. { y1 } else { y1 - widths[3] }));
            put(&mut out, &line, [x0, from, x0 + widths[0], to]);
            put(&mut out, &line, [x1 - widths[2], from, x1, to]);
        } else if fill > 0. && !whole {
            let edge = Quad { corner_radii: Corners::all(ScaledPixels(SOFT)), ..flat };
            put(&mut out, &edge, [x0, top, ox0, bottom]);
            put(&mut out, &edge, [ox1, top, x1, bottom]);
            put(&mut out, &edge, [tl, y0, tr, oy0]);
            put(&mut out, &edge, [bl, oy1, br, y1]);
        }
        let r = self.corner_radii.map(|r| if whole { *r } else { ScaledPixels(r.0.max(SOFT)) });
        let none = Corners::<ScaledPixels>::default();
        for (b, corner_radii) in [
            ([x0, y0, tl, top], Corners { top_left: r.top_left, ..none }),
            ([tr, y0, x1, top], Corners { top_right: r.top_right, ..none }),
            ([br, bottom, x1, y1], Corners { bottom_right: r.bottom_right, ..none }),
            ([x0, bottom, bl, y1], Corners { bottom_left: r.bottom_left, ..none }),
        ] {
            if square && b[2] > b[0] && b[3] > b[1] {
                let content_mask = ContentMask::new(area(b).intersect(&self.content_mask.bounds));
                out.push(Quad { content_mask, ..*self });
            } else {
                put(&mut out, &Quad { corner_radii, ..flat }, b);
            }
        }
        Some(out)
    }

    /// This card in pieces cut at its corners and its mask's, where [`Self::corner_cut`] has no
    /// way: a gradient, or a border under a rounded mask. The flat strips come first, with how
    /// many of them are fill; then the corners, which keep the full shader. `None` where an edge
    /// is off whole pixels, or little is saved.
    fn cell_cut(&self) -> Option<(usize, SmallVec<[Quad; 13]>)> {
        let w = &self.border_widths;
        let widths = [w.left.0, w.top.0, w.right.0, w.bottom.0];
        let (b, r) = (edges(&self.bounds), radii(&self.corner_radii));
        let whole = b.iter().chain(&widths).all(|v| v.fract() == 0.);
        let fits = r.iter().all(|r| 2. * r <= (b[2] - b[0]).min(b[3] - b[1]));
        if !whole || !fits || self.background.pad != 0 || self.border_style != BorderStyle::Solid {
            return None;
        }
        let (strips, cells) = corner_cells(&self.bounds, r, widths, &self.content_mask)?;
        if strips.iter().map(area_of).sum::<f32>() < CORNERS_WORTH {
            return None;
        }
        let flat = Quad { corner_radii: Corners::default(), border_widths: Edges::default(), ..*self };
        let mut out = SmallVec::<[Quad; 13]>::new();
        let solid = self.background.as_solid();
        if solid.is_none_or(|c| c.a > 0.) {
            // A gradient's bounds place its colours.
            let bounds = |strip| if solid.is_some() { strip } else { self.bounds };
            out.extend(strips.iter().map(|strip| Quad { bounds: bounds(*strip), content_mask: ContentMask::new(*strip), ..flat }));
        }
        let fills = out.len();
        if widths != [0.; 4] {
            let line = Quad { background: self.border_color.into(), ..flat };
            let hollow = [b[0] + widths[0], b[1] + widths[1], b[2] - widths[2], b[3] - widths[3]];
            if hollow[0] > hollow[2] || hollow[1] > hollow[3] {
                return None;
            }
            for side in bands(&self.bounds, &area(hollow)) {
                let parts = strips.iter().map(|strip| side.intersect(strip)).filter(|b| b.size.width.0 > 0. && b.size.height.0 > 0.);
                out.extend(parts.map(|bounds| Quad { bounds, content_mask: ContentMask::new(bounds), ..line }));
            }
        }
        out.extend(cells.into_iter().map(|content_mask| Quad { content_mask, ..*self }));
        Some((fills, out))
    }

    /// The device pixels a card leaves to the full shader, cut at its corners and as a rim.
    fn left_to_full(&self, inner: Option<&Area>, pieces: &[Quad]) -> (f32, f32) {
        let shown = |q: &Quad| area_of(&q.bounds.intersect(&q.content_mask.bounds)).max(0.);
        let cut = pieces.iter().filter(|q| q.shading() == Shading::Full).map(shown).sum();
        (cut, shown(self) - inner.map_or(0., area_of))
    }

    /// A square outline on whole pixels, as the flat strips its border is.
    fn border_lines(&self) -> Option<SmallVec<[Quad; 4]>> {
        let w = &self.border_widths;
        let widths = [w.left.0, w.top.0, w.right.0, w.bottom.0];
        let [x0, y0, x1, y1] = edges(&self.bounds);
        let whole = [x0, y0, x1, y1].iter().chain(&widths).all(|v| v.fract() == 0.);
        if !whole || self.border_style != BorderStyle::Solid || self.background.pad != 0 || radii(&self.corner_radii) != [0.; 4] {
            return None;
        }
        let inner = [x0 + widths[0], y0 + widths[1], x1 - widths[2], y1 - widths[3]];
        if inner[0] > inner[2] || inner[1] > inner[3] {
            return None;
        }
        let line = Quad { background: self.border_color.into(), border_widths: Edges::default(), ..*self };
        Some(bands(&self.bounds, &area(inner)).map(|bounds| Quad { bounds, ..line }).collect())
    }

    /// A plain fill draws the pixels whose centres it holds, so bounds on those pixels' edges draw
    /// the same, and tell which quads lie flat on which.
    fn fill_whole_pixels(&mut self) {
        let shown = edges(&self.bounds.intersect(&self.content_mask.bounds));
        if shown.iter().any(|v| v.fract() != 0.) && matches!(self.shading(), Shading::Plain | Shading::Opaque) {
            let [x0, y0, x1, y1] = shown.map(|v| (v - 0.5).ceil());
            self.bounds = area([x0, y0, x1.max(x0), y1.max(y0)]);
            self.content_mask = ContentMask::new(self.bounds);
        }
    }

    /// A clear square box with a border on one side alone, shrunk to about that border: the shader
    /// takes a pixel's border from the half of the box it is in.
    fn divider(&self) -> Option<Quad> {
        let w = &self.border_widths;
        let widths = [w.left.0, w.top.0, w.right.0, w.bottom.0];
        let side = widths.iter().position(|w| *w > 0.)?;
        if widths.iter().filter(|w| **w > 0.).count() > 1 || self.border_style != BorderStyle::Solid || radii(&self.corner_radii) != [0.; 4] {
            return None;
        }
        let (mut b, deep) = (edges(&self.bounds), 2. * (widths[side] + 2.));
        let (near, far) = (side, (side + 2) % 4);
        let to = if side < 2 { (b[near] + deep).ceil() } else { (b[near] - deep).floor() };
        let shorter = if side < 2 { to < b[far] } else { to > b[far] };
        shorter.then(|| {
            b[far] = to;
            Quad { bounds: area(b), ..*self }
        })
    }

    /// The parts of this quad `cover` leaves showing, this one keeping the first: for one that
    /// isn't a flat fill, whose bounds shape it, so the mask is what is cut.
    pub(crate) fn trim_masked(&mut self, covers: &[(DrawOrder, Area)]) -> SmallVec<[Quad; 3]> {
        let mut rest = SmallVec::new();
        if self.background.pad != 0 || !fill_saves(FILL_TRIM) {
            return rest;
        }
        let shown = self.bounds.intersect(&self.content_mask.bounds);
        let most = covers
            .iter()
            .filter(|(above, _)| *above > self.order)
            .map(|(_, cover)| cover.intersect(&shown))
            .filter(|cut| cut.size.width.0 > 0. && cut.size.height.0 > 0. && area_of(cut) >= WORTH)
            .max_by(|a, b| area_of(a).total_cmp(&area_of(b)));
        let Some(masks) = most.and_then(|cut| around(&self.bounds, &self.content_mask, &cut)) else { return rest };
        let mut pieces = masks.into_iter().map(|content_mask| Quad { content_mask, ..*self }).collect::<SmallVec<[Quad; 4]>>().into_iter();
        if let Some(first) = pieces.next() {
            *self = first;
            rest.extend(pieces);
        }
        rest
    }
}

impl Shadow {
    /// The whole pixels this can change. Its tail runs out at three blur radii, and sooner to the
    /// eye the fainter it is: under half of an 8-bit step, blending rounds to what was there.
    pub(crate) fn shows(&self) -> Area {
        const STEP: f32 = 0.125;
        // How much of a blurred edge is left `x` radii out, by the shader's own curve.
        let left = |x: f32| {
            let v = x * std::f32::consts::FRAC_1_SQRT_2;
            0.5 / (1. + (0.278393 + (0.230389 + (0.000972 + 0.078108 * v) * v) * v) * v).powi(4)
        };
        let mut far = 3.;
        while far > 0. && self.color.a * left(far - STEP) < 0.5 / 256. {
            far -= STEP;
        }
        let [x0, y0, x1, y1] = edges(&self.bounds.dilate(ScaledPixels(far * self.blur_radius.0)));
        area([x0.floor(), y0.floor(), x1.ceil(), y1.ceil()])
    }
}

impl PolychromeSprite {
    /// A still picture of `texels`, for scenes built by hand.
    #[doc(hidden)]
    pub fn picture(
        bounds: Area,
        content_mask: ContentMask<ScaledPixels>,
        corner_radii: Corners<ScaledPixels>,
        texels: crate::Size<crate::DevicePixels>,
        opacity: f32,
        opaque: bool,
    ) -> Self {
        let texture_id = crate::AtlasTextureId { index: 0, kind: crate::AtlasTextureKind::Polychrome };
        let tile = crate::AtlasTile { texture_id, tile_id: crate::TileId(0), padding: 0, bounds: Bounds { origin: Default::default(), size: texels } };
        Self { order: 0, hole: 0, tile, grayscale: crate::PaddedBool32::picture(false, opaque), opacity, bounds, content_mask, corner_radii }
    }

    /// This, as a picture a compositor layer may take over.
    #[doc(hidden)]
    pub fn for_a_layer(mut self) -> Self {
        self.grayscale.keep_whole();
        self
    }

    /// This, showing `tile`.
    #[doc(hidden)]
    pub fn with_tile(self, tile: &crate::AtlasTile) -> Self {
        Self { tile: tile.clone(), ..self }
    }

    /// The device pixels this is known to paint whole and unblended, if it is a picture's middle,
    /// whose opacity is then how dark a shade over it leaves it.
    pub(crate) fn solid_rect(&self) -> Option<Area> {
        self.grayscale.is_solid().then_some(self.content_mask.bounds)
    }

    /// How little it needs from its shader.
    pub(crate) fn shading(&self) -> Shading {
        match () {
            _ if self.hole != 0 => Shading::Full,
            _ if self.grayscale.is_solid() => Shading::Opaque,
            _ if fill_saves(FILL_CLEAR_PICTURES) && self.is_plain() => Shading::Plain,
            _ => Shading::Full,
        }
    }

    /// In colour, drawn flat, and with every device pixel it shows wholly inside its square box.
    fn is_plain(&self) -> bool {
        let (b, m) = (edges(&self.bounds), edges(&self.content_mask.bounds));
        // A side its mask cuts off needs no antialiasing.
        let sharp = |i: usize, cut: f32| cut >= 0.5 || (b[i] - b[i].round()).abs() < 1e-3;
        !self.grayscale.is_set()
            && self.grayscale.projection() == 0
            && radii(&self.corner_radii) == [0.; 4]
            && self.content_mask.is_square_over(&self.bounds)
            && sharp(0, m[0] - b[0])
            && sharp(1, m[1] - b[1])
            && sharp(2, b[2] - m[2])
            && sharp(3, b[3] - m[3])
    }
}

impl Scene {
    /// Splits a batch of pictures into runs one pipeline draws; holes are left to the caller.
    pub fn picture_runs(&self, range: std::ops::Range<usize>) -> SmallVec<[(Shading, std::ops::Range<usize>); 8]> {
        /// The least device pixels worth a change of pipeline.
        const WORTH: f32 = 64. * 64.;
        let shown = |s: &PolychromeSprite| area_of(&s.bounds.intersect(&s.content_mask.bounds));
        crate::scene::runs(
            &self.polychrome_sprites[range.clone()],
            range.start,
            |s| s.shading(),
            |run| run[0].grayscale.is_solid() || run.iter().map(shown).sum::<f32>() >= WORTH,
        )
    }

    /// Splits cards and pictures into middles and rims, once everything is in drawing order.
    pub(crate) fn slice_fills(&mut self) {
        if fill_saves(FILL_PICTURES) {
            self.slice_pictures();
        }
        if fill_saves(FILL_SLICE | FILL_FLATTEN) {
            self.slice_quads();
        }
        if fill_saves(FILL_DIM) {
            self.shade_pictures();
        }
    }

    /// Takes a black shade over the middle of a picture into the picture: a wallpaper is dimmed by
    /// one, over the whole window.
    fn shade_pictures(&mut self) {
        let (mut at, mut shaded) = (0, 0);
        while at < self.quads.len() && shaded < MOST {
            let quad = self.quads[at];
            at += 1;
            let shade = quad.background.as_solid().filter(|c| c.l <= 0. && c.a > 0. && c.a < 1.);
            let shown = quad.bounds.intersect(&quad.content_mask.bounds);
            let Some(shade) = shade.filter(|_| area_of(&shown) >= WORTH && quad.shading() == Shading::Plain) else { continue };
            let pictures = &self.polychrome_sprites[..self.polychrome_sprites.partition_point(|s| s.order < quad.order)];
            // Its rim shares its order and lies beside it, so this looks for the middle alone.
            let middle = pictures.iter().rposition(|s| s.hole == 0 && s.solid_rect().is_some_and(|r| r.intersects(&shown)));
            let Some((ix, picture)) = middle.map(|ix| (ix, pictures[ix])) else { continue };
            let cut = picture.content_mask.bounds.intersect(&shown);
            let over = |s: &PolychromeSprite| s.grayscale.projection() != 0 || s.bounds.intersect(&s.content_mask.bounds).intersects(&cut);
            if area_of(&cut) < WORTH
                || edges(&cut).iter().any(|v| v.fract() != 0.)
                || pictures[ix + 1..].iter().any(over)
                || self.under(at - 1, &cut).is_some_and(|q| q.order > picture.order)
                || self.drawn_between(picture.order + 1, quad.order, &cut)
                || self.shadows.iter().any(|s| s.order == picture.order + 1)
                || self.surfaces.iter().any(|s| s.order == picture.order)
                || self.backdrops.iter().any(|b| b.order >= picture.order && b.order < quad.order)
            {
                continue;
            }
            let piece = |bounds| PolychromeSprite { content_mask: ContentMask::new(bounds), ..picture };
            let dimmed = PolychromeSprite { opacity: picture.opacity * (1. - shade.a), ..piece(cut) };
            let rest: SmallVec<[PolychromeSprite; 5]> =
                std::iter::once(dimmed).chain(bands(&picture.content_mask.bounds, &cut).map(piece)).collect();
            self.polychrome_sprites.splice(ix..=ix, rest);
            let left: SmallVec<[Quad; 4]> = bands(&shown, &cut).map(|bounds| Quad { bounds, ..quad }).collect();
            at = at - 1 + left.len();
            self.quads.splice(at - left.len()..=at - left.len(), left);
            shaded += 1;
        }
    }

    fn slice_quads(&mut self) {
        let (mut at, mut sliced) = (0, 0);
        while at < self.quads.len() && sliced < MOST {
            if fill_saves(FILL_FLATTEN) {
                self.quads[at].fill_whole_pixels();
            }
            let quad = self.quads[at];
            at += 1;
            let shown = quad.bounds.intersect(&quad.content_mask.bounds);
            let Some(color) = quad.background.as_solid() else {
                if quad.background.pad == 0 && quad.shading() == Shading::Full && area_of(&shown) >= WORTH {
                    if let Some(added) = self.slice_gradient(at - 1) {
                        at += added;
                        sliced += 1;
                    } else if quad.background.is_srgb_gradient()
                        && fill_saves(FILL_CORNERS)
                        && fill_saves(FILL_GRADIENTS)
                        && let Some((_, pieces)) = quad.cell_cut()
                    {
                        let left = pieces.len();
                        self.quads.splice(at - 1..at, pieces);
                        at = at - 1 + left;
                        sliced += 1;
                    }
                }
                continue;
            };
            let w = &quad.border_widths;
            let borders = [w.left.0, w.top.0, w.right.0, w.bottom.0];
            // An outline is a clear fill in a border: only the border draws anything.
            let clear = color.a <= 0.;
            if clear && borders == [0.; 4] {
                at -= 1;
                self.quads.remove(at);
                continue;
            }
            if clear && fill_saves(FILL_SLICE) && area_of(&shown) >= WORTH && let Some(lines) = quad.border_lines() {
                let left = lines.len();
                self.quads.splice(at - 1..at, lines);
                at = at - 1 + left;
                continue;
            }
            if clear && fill_saves(FILL_SLICE) && let Some(divider) = quad.divider() {
                self.quads[at - 1] = divider;
                continue;
            }
            if quad.background.pad != 0 || quad.shading() == Shading::Opaque || area_of(&shown) < WORTH {
                continue;
            }
            if quad.shading() == Shading::Plain {
                at += self.flatten_quad(at - 1);
                continue;
            }
            if !fill_saves(FILL_SLICE) {
                continue;
            }
            let inner = middle(&quad.bounds, &quad.corner_radii, borders, &quad.content_mask, [0.; 2]);
            if fill_saves(FILL_CORNERS) && let Some(pieces) = quad.corner_cut(inner.as_ref()) {
                // A rim only pays round a middle that ends up flat, which a see-through one may not.
                let can_rim = inner.filter(|inner| (clear || color.a >= 1.) && area_of(inner) >= WORTH && quad.rim(inner).is_some());
                let (cut, rim) = quad.left_to_full(can_rim.as_ref(), &pieces);
                if cut + CORNERS_WORTH < rim {
                    let flats = pieces.iter().take_while(|q| q.background == quad.background && radii(&q.corner_radii) == [0.; 4]).count();
                    let left = pieces.len();
                    self.quads.splice(at - 1..at, pieces);
                    // Back to front, as each split moves those after it.
                    let mut more = 0;
                    for ix in (at - 1..at - 1 + flats).rev() {
                        more += self.flatten_quad(ix);
                    }
                    at = at - 1 + left + more;
                    sliced += 1;
                    continue;
                }
            }
            let under_rounding = borders != [0.; 4] && !quad.content_mask.is_square_over(&quad.bounds);
            if fill_saves(FILL_CORNERS) && under_rounding && let Some((fills, pieces)) = quad.cell_cut() {
                let left = pieces.len();
                self.quads.splice(at - 1..at, pieces);
                // Back to front, as each split moves those after it.
                let more: usize = (at - 1..at - 1 + fills).rev().map(|ix| self.flatten_quad(ix)).sum();
                at = at - 1 + left + more;
                sliced += 1;
                continue;
            }
            let Some(inner) = inner else { continue };
            if area_of(&inner) < WORTH {
                continue;
            }
            if clear {
                let Some(rim) = quad.rim(&inner) else { continue };
                let left = rim.len();
                self.quads.splice(at - 1..at, rim);
                at = at - 1 + left;
                sliced += 1;
                continue;
            }
            let parts = if color.a >= 1. { SmallVec::from_iter([(inner, color)]) } else { self.flat_parts(at - 1, &inner, color) };
            if parts.iter().all(|(_, c)| c.a < 1.) && !fill_saves(FILL_SLICE_CLEAR) {
                continue;
            }
            let Some(rim) = quad.rim(&inner) else { continue };
            let flat = parts.into_iter().map(|(bounds, color)| Quad {
                bounds,
                content_mask: ContentMask::new(bounds),
                background: color.into(),
                corner_radii: Corners::default(),
                border_widths: Edges::default(),
                ..quad
            });
            let pieces: SmallVec<[Quad; 8]> = flat.chain(rim).collect();
            let left = pieces.len();
            self.quads.splice(at - 1..at, pieces);
            at = at - 1 + left;
            sliced += 1;
        }
    }

    /// Gives plain quad `ix` the opaque colours it makes on what is under it, returning how many
    /// pieces that adds.
    fn flatten_quad(&mut self, ix: usize) -> usize {
        let quad = self.quads[ix];
        let Some(color) = quad.background.as_solid().filter(|c| c.a < 1. && quad.shading() == Shading::Plain) else { return 0 };
        let shown = quad.bounds.intersect(&quad.content_mask.bounds);
        let parts = self.flat_parts(ix, &shown, color);
        if parts.len() < 2 {
            if let Some((_, color)) = parts.first() {
                self.quads[ix].background = (*color).into();
            }
            return 0;
        }
        let added = parts.len() - 1;
        self.quads.splice(ix..=ix, parts.into_iter().map(|(bounds, color)| Quad { bounds, background: color.into(), ..quad }));
        added
    }

    /// `area` in pieces, each with the opaque colour quad `ix`'s `color` makes there, or `color`
    /// itself where what is under it isn't flat.
    fn flat_parts(&self, ix: usize, area: &Area, color: Hsla) -> SmallVec<[(Area, Hsla); 4]> {
        let whole = |out: SmallVec<[(Area, Hsla); 4]>| if out.iter().any(|(_, c)| c.a >= 1.) { out } else { SmallVec::from_iter([(*area, color)]) };
        if let Some(flat) = self.flattened(ix, area, color) {
            return SmallVec::from_iter([(*area, flat)]);
        }
        let mut out = SmallVec::<[(Area, Hsla); 4]>::new();
        if !fill_saves(FILL_TILES) || edges(area).iter().any(|v| v.fract() != 0.) {
            return whole(out);
        }
        let mut left = SmallVec::<[Area; 8]>::from_iter([*area]);
        while let Some(part) = left.pop() {
            // Past this, pieces cost more than they save.
            if out.len() + left.len() >= MOST_TILES || area_of(&part) < TILE_WORTH {
                out.push((part, color));
                continue;
            }
            let under = self.under(ix, &part).and_then(|q| q.opaque_rect()).map(|r| r.intersect(&part));
            match under.filter(|cut| cut.size.width.0 > 0. && cut.size.height.0 > 0.) {
                Some(cut) => {
                    out.push((cut, self.flattened(ix, &cut, color).unwrap_or(color)));
                    left.extend(bands(&part, &cut));
                }
                None => out.push((part, color)),
            }
        }
        whole(out)
    }

    /// The last quad drawn under quad `ix` that reaches `area`.
    fn under(&self, ix: usize, area: &Area) -> Option<&Quad> {
        self.quads[..ix].iter().rfind(|q| q.background.pad != 0 || q.bounds.intersect(&q.content_mask.bounds).intersects(area))
    }

    /// Splits gradient `ix` into its middle and a rim, returning how many pieces the rim has. The
    /// middle keeps its bounds, which place the colours, and is cut by its mask.
    fn slice_gradient(&mut self, ix: usize) -> Option<usize> {
        let quad = self.quads[ix];
        if !fill_saves(FILL_GRADIENTS) || !quad.background.is_srgb_gradient() {
            return None;
        }
        let w = &quad.border_widths;
        let borders = [w.left.0, w.top.0, w.right.0, w.bottom.0];
        let inner = middle(&quad.bounds, &quad.corner_radii, borders, &quad.content_mask, [0.; 2])?;
        if area_of(&inner) < WORTH {
            return None;
        }
        let rim = quad.rim(&inner)?;
        self.quads[ix] =
            Quad { content_mask: ContentMask::new(inner), corner_radii: Corners::default(), border_widths: Edges::default(), ..quad };
        let added = rim.len();
        self.quads.splice(ix + 1..ix + 1, rim);
        Some(added)
    }

    /// The opaque colour quad `ix`'s `color` makes over `area`, if all it lies on there is one
    /// opaque flat fill.
    fn flattened(&self, ix: usize, area: &Area, color: Hsla) -> Option<Hsla> {
        if !fill_saves(FILL_FLATTEN) {
            return None;
        }
        let under = self.under(ix, area)?;
        if under.shading() != Shading::Opaque || !under.opaque_rect().is_some_and(|r| encloses(&r, area)) {
            return None;
        }
        let covered = self.drawn_between(under.order, self.quads[ix].order, area);
        (!covered).then(|| blended(color, under.background.as_solid().unwrap_or_default()))
    }

    /// Whether anything but quads reaches `area` between a quad of order `low` and one of order
    /// `high`.
    fn drawn_between(&self, low: DrawOrder, high: DrawOrder, area: &Area) -> bool {
        let touches = |b: &Area| b.intersects(area);
        // Shadows draw before the quads of their order, everything else after them.
        fn between<T>(items: &[T], low: DrawOrder, high: DrawOrder, order: impl Fn(&T) -> DrawOrder) -> &[T] {
            let start = items.partition_point(|i| order(i) < low);
            let end = items.partition_point(|i| order(i) < high);
            &items[start.min(end)..end]
        }
        let glyph = |pad: u32, bounds: &Area, mask: &Area, by: &TransformationMatrix| {
            pad != 0 || touches(&if *by == TransformationMatrix::unit() { bounds.intersect(mask) } else { *mask })
        };
        between(&self.shadows, low + 1, high + 1, |s| s.order).iter().any(|s| {
            let reach = s.bounds.dilate(ScaledPixels(3. * s.blur_radius.0)).union(&s.element_bounds);
            touches(&reach.intersect(&s.content_mask.bounds))
        }) || between(&self.paths, low, high, |p| p.order).iter().any(|p| touches(&p.bounds))
            || between(&self.underlines, low, high, |u| u.order).iter().any(|u| touches(&u.bounds))
            || between(&self.monochrome_sprites, low, high, |g| g.order)
                .iter()
                .any(|g| glyph(g.pad, &g.bounds, &g.content_mask.bounds, &g.transformation))
            || between(&self.subpixel_sprites, low, high, |g| g.order)
                .iter()
                .any(|g| glyph(g.pad, &g.bounds, &g.content_mask.bounds, &g.transformation))
            || between(&self.polychrome_sprites, low, high, |s| s.order)
                .iter()
                .any(|s| s.grayscale.projection() != 0 || touches(&s.bounds.intersect(&s.content_mask.bounds)))
            || between(&self.surfaces, low, high, |s| s.order).iter().any(|s| touches(&s.bounds))
            || between(&self.backdrops, low, high, |b| b.order).iter().any(|b| touches(&b.bounds))
    }

    fn slice_pictures(&mut self) {
        let (mut at, mut sliced) = (0, 0);
        while at < self.polychrome_sprites.len() && sliced < MOST {
            let sprite = self.polychrome_sprites[at];
            at += 1;
            let opaque = sprite.grayscale.is_still_opaque() && sprite.opacity >= 1.;
            let clear = !opaque && !sprite.grayscale.is_set() && sprite.grayscale.projection() == 0 && fill_saves(FILL_CLEAR_PICTURES);
            if sprite.hole != 0 || sprite.grayscale.is_whole() || !(opaque || clear) || sprite.shading() == Shading::Plain && !opaque {
                continue;
            }
            // Within half a texel of its edge, a stretched picture mixes in what the atlas has
            // round it.
            let reach = |shown: f32, texels: i32| 0.5 * shown / texels.max(1) as f32 - 0.5;
            let (b, t) = (sprite.bounds.size, sprite.tile.bounds.size);
            let texel = if opaque { [reach(b.width.0, t.width.0), reach(b.height.0, t.height.0)] } else { [0.; 2] };
            let Some(inner) = middle(&sprite.bounds, &sprite.corner_radii, [0.; 4], &sprite.content_mask, texel) else { continue };
            if area_of(&inner) < WORTH {
                continue;
            }
            let Some(rim) = around(&sprite.bounds, &sprite.content_mask, &inner) else { continue };
            let mut inside = PolychromeSprite { content_mask: ContentMask::new(inner), corner_radii: Corners::default(), ..sprite };
            if opaque {
                inside.grayscale.set_solid();
            }
            let added = rim.len();
            self.polychrome_sprites[at - 1] = inside;
            self.polychrome_sprites.splice(at..at, rim.into_iter().map(|content_mask| PolychromeSprite { content_mask, ..sprite }));
            at += added;
            sliced += 1;
        }
    }

    /// Spreads the orders of a scene with shadows to soften, so that a blur has one of its own just
    /// before its shadow's: a layer draws all it holds in one order, shadows first and glyphs last.
    pub(crate) fn leaves_room_for_blurs(&mut self) -> bool {
        if !fill_saves(FILL_SOFT) || !fill_saves(FILL_SHADOWS) || !self.shadows.iter().any(crate::SoftShadows::takes) {
            return false;
        }
        let spread = |order: &mut DrawOrder| *order = *order * 2 + 1;
        self.shadows.iter_mut().for_each(|p| spread(&mut p.order));
        self.quads.iter_mut().for_each(|p| spread(&mut p.order));
        self.paths.iter_mut().for_each(|p| spread(&mut p.order));
        self.underlines.iter_mut().for_each(|p| spread(&mut p.order));
        self.monochrome_sprites.iter_mut().for_each(|p| spread(&mut p.order));
        self.subpixel_sprites.iter_mut().for_each(|p| spread(&mut p.order));
        self.polychrome_sprites.iter_mut().for_each(|p| spread(&mut p.order));
        self.surfaces.iter_mut().for_each(|p| spread(&mut p.order));
        self.backdrops.iter_mut().for_each(|p| spread(&mut p.order));
        true
    }

    /// Draws what still shadows show outside the elements that cast them from their blurs, leaving
    /// the full shader the part along an element's own edge.
    fn soften_shadows(&mut self, covers: &[(DrawOrder, Area)], soft: &mut crate::SoftShadows) {
        let mut at = 0;
        while at < self.shadows.len() {
            let shadow = self.shadows[at];
            at += 1;
            let reach = shadow.shows();
            let shown = reach.intersect(&shadow.content_mask.bounds);
            if !crate::SoftShadows::takes(&shadow) || area_of(&shown) < WORTH || !shadow.content_mask.is_square_over(&shown) {
                continue;
            }
            let element = (shadow.inset == OUTSIDE).then(|| {
                let [x0, y0, x1, y1] = edges(&shadow.element_bounds.intersect(&shown));
                area([x0.floor(), y0.floor(), x1.ceil(), y1.ceil()])
            });
            let element = element.filter(|e| e.size.width.0 > 0. && e.size.height.0 > 0.);
            let outside: SmallVec<[Area; 4]> = match &element {
                Some(element) => bands(&shown, element).collect(),
                None => SmallVec::from_iter([shown]),
            };
            // A shadow draws before anything else of its order.
            let mut parts = SmallVec::<[Area; 16]>::new();
            for part in outside {
                let over = covers.iter().filter(|(order, _)| *order >= shadow.order).map(|(_, cover)| cover.intersect(&part));
                let cut = over.filter(|c| c.size.width.0 > 0. && c.size.height.0 > 0.).max_by(|a, b| area_of(a).total_cmp(&area_of(b)));
                match cut {
                    Some(cut) => parts.extend(bands(&part, &cut)),
                    None => parts.push(part),
                }
            }
            if parts.iter().map(area_of).sum::<f32>() < WORTH {
                continue;
            }
            let Some(pieces) = soft.pieces(&shadow) else { continue };
            let order = shadow.order - 1;
            let sprites = parts.iter().flat_map(|part| {
                pieces.iter().filter(|(bounds, _)| bounds.intersects(part)).map(|(bounds, tile)| crate::MonochromeSprite {
                    order,
                    pad: 0,
                    tile: *tile,
                    bounds: *bounds,
                    content_mask: ContentMask::new(*part),
                    color: shadow.color,
                    transformation: TransformationMatrix::unit(),
                })
            });
            let to = self.monochrome_sprites.partition_point(|s| s.order <= order);
            self.monochrome_sprites.splice(to..to, sprites);
            match element {
                Some(element) => self.shadows[at - 1].content_mask = ContentMask::new(element.intersect(&shown)),
                None => {
                    at -= 1;
                    self.shadows.remove(at);
                }
            }
        }
    }

    /// Cuts each shadow under a rounded mask clear of the mask's corners: only a square one can be
    /// drawn from its blur, or cut round what covers it.
    fn square_shadows(&mut self) {
        let mut at = 0;
        while at < self.shadows.len() {
            let shadow = self.shadows[at];
            at += 1;
            let reach = shadow.shows();
            let shown = reach.intersect(&shadow.content_mask.bounds);
            if shadow.inset == INSET || shadow.pad != 0 || area_of(&shown) < WORTH || shadow.content_mask.is_square_over(&reach) {
                continue;
            }
            let Some((strips, cells)) = corner_cells(&reach, [0.; 4], [0.; 4], &shadow.content_mask) else { continue };
            let pieces: SmallVec<[Shadow; 7]> =
                strips.into_iter().map(ContentMask::new).chain(cells).map(|content_mask| Shadow { content_mask, ..shadow }).collect();
            let left = pieces.len();
            self.shadows.splice(at - 1..at, pieces);
            at = at - 1 + left;
        }
    }

    /// Cuts each shadow round the element that casts it, where it draws nothing, or round the
    /// largest cover over it. Shadows cost the most of anything per pixel. A live one (`pad`)
    /// stays whole, as its glow is restyled in place.
    pub(crate) fn slice_shadows(&mut self, covers: &[(DrawOrder, Area)], soft: Option<&mut crate::SoftShadows>) {
        if !fill_saves(FILL_SHADOWS) {
            return;
        }
        self.square_shadows();
        if let Some(soft) = soft {
            self.soften_shadows(covers, soft);
        }
        let mut at = 0;
        while at < self.shadows.len() {
            let mut shadow = self.shadows[at];
            at += 1;
            if shadow.inset == INSET || shadow.pad != 0 {
                continue;
            }
            let reach = shadow.shows();
            if shadow.content_mask.is_square_over(&reach) {
                shadow.content_mask = ContentMask::new(reach.intersect(&shadow.content_mask.bounds));
                self.shadows[at - 1] = shadow;
            }
            let shown = reach.intersect(&shadow.content_mask.bounds);
            if area_of(&shown) < WORTH {
                continue;
            }
            let element = (shadow.inset == OUTSIDE)
                .then(|| middle(&shadow.element_bounds, &shadow.element_corner_radii, [0.; 4], &ContentMask::new(shadow.element_bounds), [0.; 2]))
                .flatten();
            // A shadow draws before anything else of its order.
            let over = covers.iter().filter(|(order, _)| *order >= shadow.order).map(|(_, cover)| *cover);
            let Some(cut) = over
                .chain(element)
                .map(|cut| cut.intersect(&shown))
                .filter(|cut| cut.size.width.0 > 0. && cut.size.height.0 > 0. && area_of(cut) >= WORTH)
                .max_by(|a, b| area_of(a).total_cmp(&area_of(b)))
            else {
                continue;
            };
            let Some(masks) = around(&reach, &shadow.content_mask, &cut) else { continue };
            let left = masks.len();
            self.shadows.splice(at - 1..at, masks.into_iter().map(|content_mask| Shadow { content_mask, ..shadow }));
            at = at - 1 + left;
        }
    }

    /// Whether a blurred backdrop drawn before `order` may read what `area` would hide.
    pub(crate) fn blurred_under(&self, order: DrawOrder, area: &Area) -> bool {
        self.backdrops
            .iter()
            .take_while(|b| b.order < order)
            .any(|b| b.bounds.dilate(ScaledPixels(3. * b.blur_radius.0)).intersects(area))
    }
}
