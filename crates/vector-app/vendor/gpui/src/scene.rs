// todo("windows"): remove
#![cfg_attr(windows, allow(dead_code))]

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{
    AtlasTextureId, AtlasTile, Background, Bounds, ContentMask, Corners, Edges, Hsla, Pixels,
    Point, Radians, ScaledPixels, Size, bounds_tree::BoundsTree, point, size,
};
use std::{
    fmt::{self, Debug},
    iter::Peekable,
    ops::{Add, Range, Sub},
    rc::Rc,
    slice,
    sync::Arc,
};

#[allow(non_camel_case_types, unused)]
#[expect(missing_docs)]
pub type PathVertex_ScaledPixels = PathVertex<ScaledPixels>;

#[expect(missing_docs)]
pub type DrawOrder = u32;

/// A boolean stored as a `u32` so that GPU-facing structs contain no
/// compiler-inserted padding bytes, which would be undefined behavior to
/// reinterpret as `&[u8]` when writing instance buffers. Guaranteed to be
/// `0` or `1` by construction; shaders read it as a `u32`/`uint`.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct PaddedBool32(pub(crate) u32);

impl PaddedBool32 {
    /// The projection slot a polychrome sprite draws through, kept above its flag.
    pub fn projection(&self) -> u32 {
        self.0 >> 8
    }

    /// A polychrome sprite's flags, coloured: `opaque` for a still picture with no clear pixel.
    /// The shaders read only the lowest bit and the slot.
    pub(crate) fn picture(grayscale: bool, opaque: bool) -> Self {
        PaddedBool32(grayscale as u32 | if opaque { 2 } else { 0 })
    }

    /// Whether the lowest bit, the flag itself, is set.
    pub(crate) fn is_set(&self) -> bool {
        self.0 & 1 != 0
    }

    /// An opaque still picture, in colour and drawn flat.
    pub(crate) fn is_still_opaque(&self) -> bool {
        self.0 == 2
    }

    /// Marks the middle of a picture, which needs no blending.
    pub(crate) fn set_solid(&mut self) {
        self.0 = 4;
    }

    pub(crate) fn is_solid(&self) -> bool {
        self.0 == 4
    }

    /// Marks a picture a compositor layer may take over, which must stay one sprite.
    pub(crate) fn keep_whole(&mut self) {
        self.0 |= 8;
    }

    pub(crate) fn is_whole(&self) -> bool {
        self.0 & 8 != 0
    }
}

impl From<bool> for PaddedBool32 {
    fn from(value: bool) -> Self {
        PaddedBool32(value as u32)
    }
}

#[derive(Default)]
#[expect(missing_docs)]
pub struct Scene {
    pub(crate) paint_operations: Vec<PaintOperation>,
    pub(crate) recorded: Recorded,
    primitive_bounds: BoundsTree,
    layer_stack: Vec<DrawOrder>,
    pub shadows: Vec<Shadow>,
    pub quads: Vec<Quad>,
    pub paths: Vec<Path<ScaledPixels>>,
    pub underlines: Vec<Underline>,
    pub monochrome_sprites: Vec<MonochromeSprite>,
    pub subpixel_sprites: Vec<SubpixelSprite>,
    pub polychrome_sprites: Vec<PolychromeSprite>,
    pub surfaces: Vec<PaintSurface>,
    pub backdrops: Vec<Backdrop>,
    /// Sort keys with each primitive's index, and how many share each: kept between frames so
    /// sorting allocates nothing.
    sort_keys: Vec<(u64, u32)>,
    sort_counts: Vec<u32>,
    /// While a zoomed subtree paints: `p -> a + p * k` on every primitive's geometry, in device
    /// pixels. Content masks are mapped where they are pushed, so outer clips stay put.
    pub(crate) zoom: Option<(Point<ScaledPixels>, f32)>,
    /// Clips that hold over a keyed subtree, which records its primitives clipped by its own
    /// masks alone, so it can be replayed elsewhere.
    outer: Vec<Outer>,
    /// The slot primitives inserted now are drawn through: [`crate::Window::with_projection`].
    pub(crate) projecting: u8,
    /// Each slot's homography and lighting, copied in as the frame is presented.
    pub projections: [Projection; PROJECTION_SLOTS],
    /// The window's device pixels, for a scene that fills one.
    pub(crate) target: Size<ScaledPixels>,
    /// An opaque colour under everything else, which the renderer clears to rather than shade.
    pub base: Option<Hsla>,
}

/// Runs of `items` shaded alike, numbered from `start`; one not `worth` a change of pipeline is
/// drawn with whatever surrounds it.
pub(crate) fn runs<T>(
    items: &[T],
    start: usize,
    shading: impl Fn(&T) -> Shading,
    worth: impl Fn(&[T]) -> bool,
) -> smallvec::SmallVec<[(Shading, Range<usize>); 8]> {
    let mut out = smallvec::SmallVec::<[(Shading, Range<usize>); 8]>::new();
    let mut at = 0;
    while at < items.len() {
        let kind = shading(&items[at]);
        let len = 1 + items[at + 1..].iter().take_while(|item| shading(item) == kind).count();
        let run = at..at + len;
        at = run.end;
        let kind = if kind == Shading::Full || worth(&items[run.clone()]) { kind } else { Shading::Full };
        match out.last_mut() {
            Some((last, range)) if *last == kind => range.end = start + run.end,
            _ => out.push((kind, start + run.start..start + run.end)),
        }
    }
    out
}

/// How little a run of quads or glyphs needs from its shader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shading {
    /// Anything the primitive can be.
    Full,
    /// Its colour, or its glyph's coverage, clipped to a square: no corners, borders or fades.
    Plain,
    /// [`Self::Plain`], and opaque: nothing under it shows, so it need not blend.
    Opaque,
    /// A linear gradient clipped to a square, with no corners or borders.
    Gradient,
    /// [`Self::Gradient`], and opaque.
    OpaqueGradient,
}

/// How many perspective layers a frame can draw through at once.
pub const PROJECTION_SLOTS: usize = 8;

/// A plane drawn in perspective: quads, glyphs and pictures painted in its slot go through `h`,
/// a homography on device pixels, and the fragment stage reads them back through `inverse`.
/// `light` drives the slot's [`crate::projected_sheen`] quads: the highlight's centre (0..1 of
/// the quad), its strength, and the rim's lean (-1..1 on each axis).
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct Projection {
    /// Rows of the homography, then rows of its inverse; each `w` carries one `light` value.
    pub rows: [[f32; 4]; 6],
}

impl Default for Projection {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Projection {
    /// Draws as if flat.
    pub const IDENTITY: Self = Self {
        rows: [
            [1., 0., 0., 0.], [0., 1., 0., 0.], [0., 0., 1., 0.],
            [1., 0., 0., 0.], [0., 1., 0., 0.], [0., 0., 1., 0.],
        ],
    };

    /// From a homography (row-major, device pixels) and the slot's light.
    pub fn new(h: [[f32; 3]; 3], light: [f32; 6]) -> Self {
        let inv = invert3(h).unwrap_or([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]);
        let mut rows = [[0f32; 4]; 6];
        for i in 0..3 {
            rows[i] = [h[i][0], h[i][1], h[i][2], light[i]];
            rows[i + 3] = [inv[i][0], inv[i][1], inv[i][2], light[i + 3]];
        }
        Self { rows }
    }

    /// A plane `z` device pixels above one through `center`, turned by `rx` about the
    /// horizontal axis then `ry` about the vertical (radians, CSS `rotateX(rx) rotateY(ry)`),
    /// seen from `distance` away (CSS `perspective`). Scaled so the plane at rest maps to
    /// itself: a raised layer keeps its parallax but not the blur of a magnified one.
    pub fn tilt(center: Point<ScaledPixels>, rx: f32, ry: f32, z: f32, distance: f32, light: [f32; 6]) -> Self {
        let (sx, cx) = rx.sin_cos();
        let (sy, cy) = ry.sin_cos();
        // R = Rx * Ry, columns.
        let c0 = [cy, sx * sy, -cx * sy];
        let c1 = [0., cx, sx];
        let c2 = [sy, -sx * cy, cx * cy];
        let d = distance;
        let (ox, oy) = (center.x.0, center.y.0);
        // (X, Y, Z) over (x, y, 1), x and y from the centre.
        let xr = [c0[0], c1[0], c2[0] * z];
        let yr = [c0[1], c1[1], c2[1] * z];
        let zr = [c0[2], c1[2], c2[2] * z];
        let wr = [-zr[0], -zr[1], d - zr[2]];
        // At rest the plane sits z nearer, magnified by d / (d - z): undo that.
        let k = (d - z) / d;
        let mut a = [[0f32; 3]; 3];
        for j in 0..3 {
            a[0][j] = d * k * xr[j] + ox * wr[j];
            a[1][j] = d * k * yr[j] + oy * wr[j];
            a[2][j] = wr[j];
        }
        // Then over device pixels: x = px - ox, y = py - oy.
        let mut h = [[0f32; 3]; 3];
        for i in 0..3 {
            h[i] = [a[i][0], a[i][1], a[i][2] - a[i][0] * ox - a[i][1] * oy];
        }
        let n = h[2][2];
        for row in &mut h {
            for v in row.iter_mut() {
                *v /= n;
            }
        }
        Self::new(h, light)
    }

    /// Where `p` lands.
    pub fn apply(&self, p: Point<ScaledPixels>) -> Point<ScaledPixels> {
        let r = &self.rows;
        let w = r[2][0] * p.x.0 + r[2][1] * p.y.0 + r[2][2];
        point(
            ScaledPixels((r[0][0] * p.x.0 + r[0][1] * p.y.0 + r[0][2]) / w),
            ScaledPixels((r[1][0] * p.x.0 + r[1][1] * p.y.0 + r[1][2]) / w),
        )
    }

    /// The device bounds `b` covers once drawn through this.
    pub fn bounds(&self, b: Bounds<ScaledPixels>) -> Bounds<ScaledPixels> {
        let (x0, y0) = (b.origin.x.0, b.origin.y.0);
        let (x1, y1) = (x0 + b.size.width.0, y0 + b.size.height.0);
        let pts = [(x0, y0), (x1, y0), (x0, y1), (x1, y1)].map(|(x, y)| self.apply(point(ScaledPixels(x), ScaledPixels(y))));
        let (mut lo, mut hi) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
        for p in pts {
            lo = (lo.0.min(p.x.0), lo.1.min(p.y.0));
            hi = (hi.0.max(p.x.0), hi.1.max(p.y.0));
        }
        Bounds { origin: point(ScaledPixels(lo.0), ScaledPixels(lo.1)), size: size(ScaledPixels(hi.0 - lo.0), ScaledPixels(hi.1 - lo.1)) }
    }
}

fn invert3(m: [[f32; 3]; 3]) -> Option<[[f32; 3]; 3]> {
    let [[a, b, c], [d, e, f], [g, h, i]] = m.map(|r| r.map(|v| v as f64));
    let (ca, cb, cc) = (e * i - f * h, f * g - d * i, d * h - e * g);
    let det = a * ca + b * cb + c * cc;
    if det.abs() < 1e-12 {
        return None;
    }
    let r = 1. / det;
    Some([
        [ca * r, (c * h - b * i) * r, (b * f - c * e) * r],
        [cb * r, (a * i - c * g) * r, (c * d - a * f) * r],
        [cc * r, (b * g - a * h) * r, (a * e - b * d) * r],
    ].map(|row| row.map(|v| v as f32)))
}

fn overdraw_report() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VECTOR_OVERDRAW").is_some())
}

/// Sorts `items` by `key`, a draw order above 32 bits of texture index, keeping insertion order
/// among equal keys (a layer's primitives share one order and must draw as painted). Both halves
/// run from 0 to a few dozen, so items are counted into place rather than compared.
fn sort_stable<T>(items: &mut [T], keys: &mut Vec<(u64, u32)>, counts: &mut Vec<u32>, key: impl Fn(&T) -> u64) {
    keys.clear();
    let (mut sorted, mut last, mut high, mut low) = (true, 0, 0, 0);
    keys.extend(items.iter().map(|item| {
        let k = key(item);
        sorted &= last <= k;
        last = k;
        high = high.max(k >> 32);
        low = low.max(k & u32::MAX as u64);
        (k, 0)
    }));
    if sorted {
        return;
    }
    let width = low as usize + 1;
    let places = (high as usize + 1).saturating_mul(width);
    if places <= items.len() * 4 + 1024 {
        let place = |k: u64| (k >> 32) as usize * width + (k & u32::MAX as u64) as usize;
        counts.clear();
        counts.resize(places, 0);
        for (k, _) in keys.iter() {
            counts[place(*k)] += 1;
        }
        let mut before = 0;
        for count in counts.iter_mut() {
            before += std::mem::replace(count, before);
        }
        for i in 0..keys.len() {
            let next = &mut counts[place(keys[i].0)];
            keys[*next as usize].1 = i as u32;
            *next += 1;
        }
    } else {
        for (i, k) in keys.iter_mut().enumerate() {
            k.1 = i as u32;
        }
        keys.sort_unstable();
    }
    // Position `j` takes the item from `keys[j].1`: follow each cycle once, marking it done.
    const DONE: u32 = u32::MAX;
    for start in 0..items.len() {
        if keys[start].1 == DONE || keys[start].1 as usize == start {
            continue;
        }
        // SAFETY: the indices are a permutation of `items`, so each cycle comes back to `start`,
        // whose item is held aside meanwhile; every slot is written once from another in bounds,
        // and nothing between the read and the last write can panic or drop.
        unsafe {
            let base = items.as_mut_ptr();
            let held = std::mem::ManuallyDrop::new(std::ptr::read(base.add(start)));
            let mut at = start;
            loop {
                let from = std::mem::replace(&mut keys.get_unchecked_mut(at).1, DONE) as usize;
                if from == start {
                    std::ptr::copy_nonoverlapping(&*held, base.add(at), 1);
                    break;
                }
                std::ptr::copy_nonoverlapping(base.add(from), base.add(at), 1);
                at = from;
            }
        }
    }
}

/// Drops the items `hidden` holds for, of those ordered under `top`: `items` sort by `order`,
/// and nothing hides the rest.
fn drop_hidden<T>(items: &mut Vec<T>, top: DrawOrder, order: impl Fn(&T) -> DrawOrder, hidden: impl Fn(&T) -> bool) {
    let under = items.partition_point(|item| order(item) < top);
    let Some(first) = items[..under].iter().position(&hidden) else { return };
    let mut at = 0;
    items.retain(|item| {
        let i = at;
        at += 1;
        i < first || i >= under || !hidden(item)
    });
}

#[expect(missing_docs)]
impl Scene {
    /// Points every picture, drawn or recorded for a replay, at where `moves` put its tile.
    pub(crate) fn follow_atlas(&mut self, moves: &crate::AtlasMoves) {
        for sprite in &mut self.polychrome_sprites {
            moves.follow(&mut sprite.tile);
        }
        for sprite in &mut self.recorded.polychrome_sprites {
            moves.follow(&mut sprite.tile);
        }
    }

    /// Pixels each kind of primitive covers, clipped to its mask and the target, in targets:
    /// quads, shadows, glyphs, pictures (and surfaces), paths, backdrops.
    pub fn fill(&self, target: Size<ScaledPixels>) -> [f32; 6] {
        let screen = Bounds { origin: Point::default(), size: target };
        let whole = (target.width.0 * target.height.0).max(1.);
        let area = |b: &Bounds<ScaledPixels>, m: &ContentMask<ScaledPixels>| {
            let v = b.intersect(&m.bounds).intersect(&screen);
            (v.size.width.0.max(0.) * v.size.height.0.max(0.)) / whole
        };
        let mut out = [0f32; 6];
        out[0] = self.quads.iter().map(|q| area(&q.bounds, &q.content_mask)).sum::<f32>()
            + self.underlines.iter().map(|u| area(&u.bounds, &u.content_mask)).sum::<f32>();
        out[1] = self.shadows.iter().map(|s| area(&s.bounds.dilate(s.blur_radius * 2.), &s.content_mask)).sum();
        out[2] = self.monochrome_sprites.iter().map(|g| area(&g.bounds, &g.content_mask)).sum::<f32>()
            + self.subpixel_sprites.iter().map(|g| area(&g.bounds, &g.content_mask)).sum::<f32>();
        out[3] = self.polychrome_sprites.iter().map(|p| area(&p.bounds, &p.content_mask)).sum::<f32>()
            + self.surfaces.iter().map(|p| area(&p.bounds, &p.content_mask)).sum::<f32>();
        out[4] = self.paths.iter().map(|p| area(&p.bounds, &p.content_mask)).sum();
        out[5] = self.backdrops.iter().map(|b| area(&b.bounds, &b.content_mask)).sum();
        out
    }

    /// Draws every live path as it is now. Whether the scene shows any, and whether it holds any
    /// at all: a replay may yet show one its clip hides.
    pub(crate) fn step_live_paths(&mut self) -> (bool, bool) {
        let step = |paths: &mut [Path<ScaledPixels>]| paths.iter_mut().fold(false, |any, path| path.step_live() || any);
        (step(&mut self.paths), step(&mut self.recorded.paths))
    }

    /// Splits a batch of quads where a cheaper shader can take over, in drawing order.
    pub fn quad_runs(&self, range: Range<usize>) -> smallvec::SmallVec<[(Shading, Range<usize>); 8]> {
        // Below this many device pixels, a pipeline change costs more than its shader saves.
        const WORTH: f32 = 96. * 96.;
        runs(&self.quads[range.clone()], range.start, |q| q.shading(), |run| {
            run.iter().map(|q| area_of(&q.bounds.intersect(&q.content_mask.bounds))).sum::<f32>() >= WORTH
        })
    }

    /// Splits a batch of glyphs as [`Self::quad_runs`] does quads.
    pub fn glyph_runs(&self, range: Range<usize>) -> smallvec::SmallVec<[(Shading, Range<usize>); 8]> {
        const WORTH: usize = 8;
        let shading = |g: &MonochromeSprite| {
            if g.pad == 0 && g.content_mask.is_square_over(&g.bounds) && g.transformation == TransformationMatrix::unit() {
                Shading::Plain
            } else {
                Shading::Full
            }
        };
        let worth = |run: &[MonochromeSprite]| run.len() >= WORTH || run.iter().any(|g| g.tile.padding == crate::EXACT);
        runs(&self.monochrome_sprites[range.clone()], range.start, shading, worth)
    }

    /// Lets go of what a cleared scene holds for the next frame's primitives; returns how much
    /// room it had, for [`Scene::reserve`].
    pub(crate) fn shed(&mut self) -> SceneRoom {
        let r = &self.recorded;
        let room = [
            self.paint_operations.capacity(),
            self.layer_stack.capacity(),
            self.shadows.capacity(),
            self.quads.capacity(),
            self.paths.capacity(),
            self.underlines.capacity(),
            self.monochrome_sprites.capacity(),
            self.subpixel_sprites.capacity(),
            self.polychrome_sprites.capacity(),
            self.surfaces.capacity(),
            self.backdrops.capacity(),
            self.sort_keys.capacity(),
            r.shadows.capacity(),
            r.quads.capacity(),
            r.paths.capacity(),
            r.underlines.capacity(),
            r.monochrome_sprites.capacity(),
            r.subpixel_sprites.capacity(),
            r.polychrome_sprites.capacity(),
            r.surfaces.capacity(),
            r.backdrops.capacity(),
            r.layers.capacity(),
            r.outers.capacity(),
        ];
        let projections = self.projections;
        *self = Self::default();
        self.projections = projections;
        room
    }

    /// Takes back the room [`Scene::shed`] gave, in one allocation each.
    pub(crate) fn reserve(&mut self, room: &SceneRoom) {
        self.paint_operations.reserve(room[0]);
        self.layer_stack.reserve(room[1]);
        self.shadows.reserve(room[2]);
        self.quads.reserve(room[3]);
        self.paths.reserve(room[4]);
        self.underlines.reserve(room[5]);
        self.monochrome_sprites.reserve(room[6]);
        self.subpixel_sprites.reserve(room[7]);
        self.polychrome_sprites.reserve(room[8]);
        self.surfaces.reserve(room[9]);
        self.backdrops.reserve(room[10]);
        self.sort_keys.reserve(room[11]);
        let r = &mut self.recorded;
        r.shadows.reserve(room[12]);
        r.quads.reserve(room[13]);
        r.paths.reserve(room[14]);
        r.underlines.reserve(room[15]);
        r.monochrome_sprites.reserve(room[16]);
        r.subpixel_sprites.reserve(room[17]);
        r.polychrome_sprites.reserve(room[18]);
        r.surfaces.reserve(room[19]);
        r.backdrops.reserve(room[20]);
        r.layers.reserve(room[21]);
        r.outers.reserve(room[22]);
    }

    pub fn clear(&mut self) {
        self.base = None;
        self.paint_operations.clear();
        self.recorded.clear();
        self.primitive_bounds.clear();
        self.layer_stack.clear();
        self.paths.clear();
        self.shadows.clear();
        self.quads.clear();
        self.underlines.clear();
        self.monochrome_sprites.clear();
        self.subpixel_sprites.clear();
        self.polychrome_sprites.clear();
        self.surfaces.clear();
        self.backdrops.clear();
        self.outer.clear();
        self.projecting = 0;
    }

    pub fn len(&self) -> usize {
        self.paint_operations.len()
    }

    pub fn push_layer(&mut self, bounds: Bounds<ScaledPixels>) {
        let drawn = match self.outer.last() {
            Some(Outer { look, scale, .. }) if look.moves() => zoomed(bounds, look.at.scale(*scale), look.k),
            _ => bounds,
        };
        let order = self.primitive_bounds.insert(drawn);
        self.layer_stack.push(order);
        self.paint_operations.push(PaintOperation::StartLayer(self.recorded.layers.len() as u32));
        self.recorded.layers.push(bounds);
    }

    pub fn pop_layer(&mut self) {
        self.layer_stack.pop();
        self.paint_operations.push(PaintOperation::EndLayer);
    }

    pub(crate) fn push_outer(&mut self, mask: ContentMask<Pixels>, scale: f32, look: Look) {
        self.paint_operations.push(PaintOperation::PushOuter(self.recorded.outers.len() as u32));
        self.recorded.outers.push(Outer { mask, scale, look });
        let (mask, look) = match self.outer.last() {
            Some(o) => (o.look.of_mask(mask).intersect(&o.mask), look.within(&o.look)),
            None => (mask, look),
        };
        self.outer.push(Outer { mask, scale, look });
    }

    pub(crate) fn pop_outer(&mut self) {
        self.outer.pop();
        self.paint_operations.push(PaintOperation::PopOuter);
    }

    /// Replays `range` of `prev` moved by `by` device pixels: geometry and the subtree's own
    /// masks move, while the clips around it are this frame's.
    pub(crate) fn replay_shifted(&mut self, range: Range<usize>, prev: &Scene, by: Point<Pixels>, scale: f32) {
        let d = point(ScaledPixels(by.x.0 * scale), ScaledPixels(by.y.0 * scale));
        self.replay_by(range, prev, Some((by, d)));
    }

    pub fn replay(&mut self, range: Range<usize>, prev_scene: &Scene) {
        let _timed = crate::draw_stats::Stage::start(crate::draw_stats::REPLAY, range.len());
        self.replay_by(range, prev_scene, None);
    }

    fn replay_by(&mut self, range: Range<usize>, prev: &Scene, by: Option<(Point<Pixels>, Point<ScaledPixels>)>) {
        let ops = &prev.paint_operations[range];
        let old = &prev.recorded;
        let d = by.map(|(_, d)| d);
        let mut i = 0;
        while let Some(op) = ops.get(i) {
            i += 1;
            match *op {
                PaintOperation::Primitive(kind, at) => {
                    // Neighbours of one kind sit side by side in its list.
                    let more = ops[i..].iter().take_while(|op| matches!(op, PaintOperation::Primitive(k, _) if *k == kind)).count();
                    i += more;
                    let run = at as usize..at as usize + 1 + more;
                    match kind {
                        PrimitiveKind::Shadow => self.replay_run(&old.shadows[run], d),
                        PrimitiveKind::Quad => self.replay_run(&old.quads[run], d),
                        PrimitiveKind::Path => self.replay_run(&old.paths[run], d),
                        PrimitiveKind::Underline => self.replay_run(&old.underlines[run], d),
                        PrimitiveKind::MonochromeSprite => self.replay_run(&old.monochrome_sprites[run], d),
                        PrimitiveKind::SubpixelSprite => self.replay_run(&old.subpixel_sprites[run], d),
                        PrimitiveKind::PolychromeSprite => self.replay_run(&old.polychrome_sprites[run], d),
                        PrimitiveKind::Surface => self.replay_run(&old.surfaces[run], d),
                        PrimitiveKind::Backdrop => self.replay_run(&old.backdrops[run], d),
                    }
                }
                PaintOperation::StartLayer(at) => {
                    let mut bounds = old.layers[at as usize];
                    if let Some(d) = d {
                        bounds.origin = point(bounds.origin.x + d.x, bounds.origin.y + d.y);
                    }
                    self.push_layer(bounds);
                }
                PaintOperation::EndLayer => self.pop_layer(),
                PaintOperation::PushOuter(at) => {
                    let Outer { mut mask, scale, mut look } = old.outers[at as usize];
                    if let Some((by, _)) = by {
                        mask.shift(by);
                        look.shift(by);
                    }
                    self.push_outer(mask, scale, look);
                }
                PaintOperation::PopOuter => self.pop_outer(),
            }
        }
    }

    fn replay_run<T: ScenePrimitive>(&mut self, run: &[T], d: Option<Point<ScaledPixels>>) {
        T::recorded(&mut self.recorded).reserve(run.len());
        T::drawn(self).reserve(run.len());
        self.paint_operations.reserve(run.len());
        let mut clip = OuterClip::default();
        for primitive in run {
            let mut primitive = primitive.clone();
            if let Some(d) = d {
                primitive.zoom(d, 1.);
                primitive.mask_mut().shift(d);
            }
            self.insert(primitive, &mut clip);
        }
    }

    pub fn insert_primitive<T: ScenePrimitive>(&mut self, primitive: T) {
        self.insert(primitive, &mut OuterClip::default());
    }

    #[inline]
    fn insert<T: ScenePrimitive>(&mut self, mut primitive: T, clip: &mut OuterClip) {
        if let Some((a, k)) = self.zoom {
            primitive.zoom(a, k);
        }
        if self.projecting != 0 {
            primitive.project(self.projecting);
        }
        // Recorded clipped by its own masks only, so a shifted replay can clip it afresh.
        let clipped = self.outer.last().map(|outer| clip.of(primitive.mask(), outer));
        let mask = clipped.as_ref().unwrap_or(primitive.mask());
        // Its look, too, is of the drawn copy alone.
        let looked = self.outer.last().filter(|outer| !outer.look.is_plain()).map(|outer| {
            let mut drawn = primitive.clone();
            if outer.look.moves() {
                drawn.zoom(outer.look.at.scale(outer.scale), outer.look.k);
            }
            drawn.fade(outer.look.opacity);
            drawn
        });
        let bounds = looked.as_ref().unwrap_or(&primitive).bounds().intersect(&mask.bounds);
        let shown = !bounds.is_empty();
        if !shown && clipped.is_none() {
            return;
        }
        if shown {
            let order = match self.layer_stack.last() {
                Some(order) => *order,
                None => self.primitive_bounds.insert(bounds),
            };
            let mut drawn = looked.unwrap_or_else(|| primitive.clone());
            if let Some(mask) = clipped {
                *drawn.mask_mut() = mask;
            }
            let list = T::drawn(self);
            drawn.place(order, list.len());
            list.push(drawn);
        }
        let recorded = T::recorded(&mut self.recorded);
        let at = recorded.len() as u32;
        recorded.push(primitive);
        self.paint_operations.push(PaintOperation::Primitive(T::KIND, at));
    }

    pub fn finish(&mut self) {
        self.finish_with(None);
    }

    /// [`Self::finish`] as the second frame running that holds these shadows.
    #[cfg(any(test, feature = "test-support"))]
    pub fn finish_softly(&mut self, atlas: std::sync::Arc<dyn crate::PlatformAtlas>) {
        let mut soft = crate::SoftShadows::new(atlas);
        for shadow in &self.shadows {
            soft.pieces(shadow);
        }
        soft.turn();
        self.finish_with(Some(&mut soft));
    }

    /// [`Self::finish`], drawing still shadows from the blurs `soft` keeps.
    pub(crate) fn finish_with(&mut self, soft: Option<&mut crate::SoftShadows>) {
        let _timed = crate::draw_stats::Stage::start(crate::draw_stats::FINISH, self.paint_operations.len());
        let (keys, counts) = (&mut self.sort_keys, &mut self.sort_counts);
        let order = |order: DrawOrder| (order as u64) << 32;
        sort_stable(&mut self.shadows, keys, counts, |shadow| order(shadow.order));
        sort_stable(&mut self.quads, keys, counts, |quad| order(quad.order));
        sort_stable(&mut self.paths, keys, counts, |path| order(path.order));
        sort_stable(&mut self.underlines, keys, counts, |underline| order(underline.order));
        sort_stable(&mut self.monochrome_sprites, keys, counts, |sprite| {
            order(sprite.order) | sprite.tile.texture_id.index as u64
        });
        sort_stable(&mut self.subpixel_sprites, keys, counts, |sprite| {
            order(sprite.order) | sprite.tile.texture_id.index as u64
        });
        sort_stable(&mut self.polychrome_sprites, keys, counts, |sprite| {
            order(sprite.order) | sprite.tile.texture_id.index as u64
        });
        sort_stable(&mut self.surfaces, keys, counts, |surface| order(surface.order));
        sort_stable(&mut self.backdrops, keys, counts, |backdrop| order(backdrop.order));
        let soft = soft.filter(|_| self.leaves_room_for_blurs());
        self.slice_fills();
        self.cull_covered(soft);
        if overdraw_report() {
            self.report_overdraw();
        }
    }

    /// `VECTOR_OVERDRAW=1`: each frame's blended area by kind, and its largest quads, to stderr.
    fn report_overdraw(&self) {
        let area = |b: &Bounds<ScaledPixels>| (b.size.width.0.max(0.) * b.size.height.0.max(0.)) as f64;
        let quads: Vec<(f64, &Quad)> = self.quads.iter().map(|q| (area(&q.bounds.intersect(&q.content_mask.bounds)), q)).collect();
        let shadows: f64 = self.shadows.iter().map(|s| area(&s.bounds.dilate(ScaledPixels(3.0 * s.blur_radius.0)).intersect(&s.content_mask.bounds))).sum();
        let mono: f64 = self.monochrome_sprites.iter().map(|g| area(&g.bounds.intersect(&g.content_mask.bounds))).sum();
        let poly: f64 = self.polychrome_sprites.iter().map(|g| area(&g.bounds.intersect(&g.content_mask.bounds))).sum();
        let paths: f64 = self.paths.iter().map(|p| area(&p.clipped_bounds())).sum();
        let total_q: f64 = quads.iter().map(|q| q.0).sum();
        let blended_q: f64 = quads.iter().filter(|q| !matches!(q.1.shading(), Shading::Opaque | Shading::OpaqueGradient)).map(|q| q.0).sum();
        let blended_i: f64 = self
            .polychrome_sprites
            .iter()
            .filter(|s| s.shading() != Shading::Opaque)
            .map(|g| area(&g.bounds.intersect(&g.content_mask.bounds)))
            .sum();
        eprintln!(
            "overdraw: quads {} {:.0}k px, shadows {:.0}k, glyphs {:.0}k, images {:.0}k, paths {:.0}k, blended quads {:.0}k, images {:.0}k, full shader quads {:.0}k",
            quads.len(), total_q / 1e3, shadows / 1e3, mono / 1e3, poly / 1e3, paths / 1e3, blended_q / 1e3, blended_i / 1e3,
            quads.iter().filter(|q| q.1.shading() == Shading::Full).map(|q| q.0).sum::<f64>() / 1e3
        );
        for s in &self.shadows {
            let b = s.bounds.dilate(ScaledPixels(3.0 * s.blur_radius.0)).intersect(&s.content_mask.bounds);
            eprintln!(
                "  shadow {:.0}k px order {} at {:.2},{:.2} {:.2}x{:.2} of {:?} blur {} r {} {:?} inset {} live {}",
                area(&b) / 1e3, s.order, b.origin.x.0, b.origin.y.0, b.size.width.0, b.size.height.0,
                s.bounds, s.blur_radius.0, s.corner_radii.top_left.0, s.color, s.inset, s.pad
            );
        }
        let mut big = quads;
        // The full shader costs several times a flat one, so its quads lead.
        big.sort_by(|a, b| (b.1.shading() == Shading::Full).cmp(&(a.1.shading() == Shading::Full)).then(b.0.total_cmp(&a.0)));
        for (a, q) in big.iter().take(12) {
            let b = q.bounds.intersect(&q.content_mask.bounds);
            eprintln!(
                "  {:.0}k px {:?} order {} at {:.2},{:.2} {:.2}x{:.2} bg {:?} opaque {} r {:?} mr {:?} fade {:?}",
                a / 1e3, q.shading(), q.order, b.origin.x.0, b.origin.y.0, b.size.width.0, b.size.height.0,
                q.background, q.opaque_rect().is_some(), q.corner_radii, q.content_mask.corner_radii, q.content_mask.fade
            );
        }
    }

    /// Drops what a later opaque rectangle hides whole. Everything draws blended, so a tiled
    /// GPU can't discard hidden pixels itself, and each stacked full-window background costs a
    /// window of fill.
    fn cull_covered(&mut self, soft: Option<&mut crate::SoftShadows>) {
        let mut covers = Covers::new();
        for quad in &self.quads {
            let Some(rect) = quad.opaque_rect() else { continue };
            let area = rect.size.width.0 * rect.size.height.0;
            // Small covers hide little and cost a check per primitive.
            if area < 128.0 * 128.0 {
                continue;
            }
            add_cover(&mut covers, quad.order, rect);
        }
        for picture in &self.polychrome_sprites {
            let Some(rect) = picture.solid_rect() else { continue };
            if area_of(&rect) >= 128.0 * 128.0 && !self.blurred_under(picture.order, &rect) {
                add_cover(&mut covers, picture.order, rect);
            }
        }
        // A quad is cut round the first of these it meets.
        covers.sort_unstable_by(|a, b| area_of(&b.1).total_cmp(&area_of(&a.1)));
        self.slice_shadows(&covers, soft);
        if covers.is_empty() {
            return;
        }
        let target = Bounds { origin: Point::default(), size: self.target };
        let top = covers.iter().map(|c| c.0).max().unwrap_or_default();
        let base = (!target.is_empty())
            .then(|| self.quads.iter().rposition(|q| q.is_plain_fill() && q.opaque_rect().is_some_and(|r| encloses(&r, &target))))
            .flatten();
        let hidden = |order: DrawOrder, bounds: Bounds<ScaledPixels>| {
            covers.iter().any(|(above, cover)| order < *above && encloses(cover, &bounds))
        };
        drop_hidden(&mut self.shadows, top, |s| s.order, |s| {
            let reach = s.bounds.dilate(ScaledPixels(3.0 * s.blur_radius.0)).union(&s.element_bounds);
            hidden(s.order, reach.intersect(&s.content_mask.bounds))
        });
        let base_order = base.map(|i| self.quads[i].order);
        let mut pieces = smallvec::SmallVec::<[(usize, smallvec::SmallVec<[Quad; 3]>); 2]>::new();
        for (i, q) in self.quads.iter_mut().enumerate() {
            if q.order >= top {
                break;
            }
            // Cleared to, it costs nothing whole.
            if Some(i) == base {
                continue;
            }
            let rest = q.trim_under(&covers);
            if !rest.is_empty() {
                pieces.push((i + 1, rest));
            }
        }
        // Next to their quad, from the back: the order sort still holds.
        for (at, rest) in pieces.into_iter().rev() {
            self.quads.splice(at..at, rest);
        }
        drop_hidden(&mut self.quads, top, |q| q.order, |q| {
            q.background.pad == 0 && hidden(q.order, q.bounds.intersect(&q.content_mask.bounds))
        });
        // Paths and surfaces may ignore their mask: only their own bounds are safe.
        drop_hidden(&mut self.paths, top, |p| p.order, |p| hidden(p.order, p.bounds));
        // A transformed glyph can leave its bounds; its mask still clips it.
        let extent = |bounds: &Bounds<ScaledPixels>, mask: &ContentMask<ScaledPixels>, by: &TransformationMatrix| {
            if *by == TransformationMatrix::unit() { bounds.intersect(&mask.bounds) } else { mask.bounds }
        };
        drop_hidden(&mut self.monochrome_sprites, top, |g| g.order, |g| {
            g.pad == 0 && hidden(g.order, extent(&g.bounds, &g.content_mask, &g.transformation))
        });
        drop_hidden(&mut self.subpixel_sprites, top, |g| g.order, |g| {
            g.pad == 0 && hidden(g.order, extent(&g.bounds, &g.content_mask, &g.transformation))
        });
        drop_hidden(&mut self.polychrome_sprites, top, |i| i.order, |i| {
            i.grayscale.0 >> 8 == 0 && hidden(i.order, i.bounds.intersect(&i.content_mask.bounds))
        });
        drop_hidden(&mut self.surfaces, top, |v| v.order, |v| hidden(v.order, v.bounds));
        drop_hidden(&mut self.backdrops, top, |b| b.order, |b| hidden(b.order, b.bounds.intersect(&b.content_mask.bounds)));
        if let Some(order) = base_order {
            self.take_base(order, target);
        }
    }

    /// Turns the lowest quad into [`Self::base`] if it fills the window and nothing draws under it.
    fn take_base(&mut self, order: DrawOrder, target: Bounds<ScaledPixels>) {
        let above = [
            self.shadows.first().map(|p| p.order),
            self.paths.first().map(|p| p.order),
            self.underlines.first().map(|p| p.order),
            self.monochrome_sprites.first().map(|p| p.order),
            self.subpixel_sprites.first().map(|p| p.order),
            self.polychrome_sprites.first().map(|p| p.order),
            self.surfaces.first().map(|p| p.order),
            self.backdrops.first().map(|p| p.order),
        ]
        .into_iter()
        .flatten()
        .all(|o| o > order);
        let first = self.quads.first().filter(|q| {
            above && q.order == order && q.is_plain_fill() && q.opaque_rect().is_some_and(|r| encloses(&r, &target))
        });
        if let Some(color) = first.and_then(|q| q.background.as_solid()) {
            self.base = Some(color);
            self.quads.remove(0);
        }
    }

    /// Splits a batch of paths into runs that all need a texture or all don't.
    pub fn path_runs(&self, range: Range<usize>) -> impl Iterator<Item = (bool, Range<usize>)> + '_ {
        let mut start = range.start;
        self.paths[range].chunk_by(|a, b| a.needs_texture() == b.needs_texture()).map(move |run| {
            let at = start..start + run.len();
            start = at.end;
            (run[0].needs_texture(), at)
        })
    }

    /// Whether no two path batches overlap, so a renderer can rasterize every path into one
    /// intermediate before compositing: a tiled GPU then never breaks its main pass for paths.
    pub fn path_batches_disjoint(&self) -> bool {
        self.disjoint(self.batches().filter_map(|batch| match batch {
            PrimitiveBatch::Paths(range) => Some(range),
            _ => None,
        }))
    }

    /// [`Self::path_batches_disjoint`] for a renderer that draws a run needing no texture directly.
    pub fn textured_runs_disjoint(&self) -> bool {
        let batches = self.batches().filter_map(|batch| match batch {
            PrimitiveBatch::Paths(range) => Some(range),
            _ => None,
        });
        self.disjoint(batches.flat_map(|range| self.path_runs(range)).filter(|(textured, _)| *textured).map(|(_, run)| run))
    }

    fn disjoint(&self, batches: impl Iterator<Item = Range<usize>>) -> bool {
        let mut seen = smallvec::SmallVec::<[Bounds<ScaledPixels>; 16]>::new();
        for range in batches {
            let mut paths = self.paths[range].iter();
            let Some(first) = paths.next() else { continue };
            let bounds = paths
                .fold(first.clipped_bounds(), |bounds, path| bounds.union(&path.clipped_bounds()))
                .dilate(ScaledPixels(1.));
            if seen.iter().any(|other| other.intersects(&bounds)) {
                return false;
            }
            seen.push(bounds);
        }
        true
    }

    #[cfg_attr(
        all(
            any(target_os = "linux", target_os = "freebsd"),
            not(any(feature = "x11", feature = "wayland"))
        ),
        allow(dead_code)
    )]
    pub fn batches(&self) -> impl Iterator<Item = PrimitiveBatch> + '_ {
        BatchIterator {
            shadows_start: 0,
            shadows_iter: self.shadows.iter().peekable(),
            quads_start: 0,
            quads_iter: self.quads.iter().peekable(),
            paths_start: 0,
            paths_iter: self.paths.iter().peekable(),
            underlines_start: 0,
            underlines_iter: self.underlines.iter().peekable(),
            monochrome_sprites_start: 0,
            monochrome_sprites_iter: self.monochrome_sprites.iter().peekable(),
            subpixel_sprites_start: 0,
            subpixel_sprites_iter: self.subpixel_sprites.iter().peekable(),
            polychrome_sprites_start: 0,
            polychrome_sprites_iter: self.polychrome_sprites.iter().peekable(),
            surfaces_start: 0,
            surfaces_iter: self.surfaces.iter().peekable(),
            backdrops_start: 0,
            backdrops_iter: self.backdrops.iter().peekable(),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Default)]
#[cfg_attr(
    all(
        any(target_os = "linux", target_os = "freebsd"),
        not(any(feature = "x11", feature = "wayland"))
    ),
    allow(dead_code)
)]
pub(crate) enum PrimitiveKind {
    Shadow,
    #[default]
    Quad,
    Path,
    Underline,
    MonochromeSprite,
    SubpixelSprite,
    PolychromeSprite,
    Surface,
    Backdrop,
}

/// One step of painting, as a cached subtree's next frame replays it. Each index is into
/// [`Recorded`].
#[derive(Clone, Copy)]
pub(crate) enum PaintOperation {
    Primitive(PrimitiveKind, u32),
    StartLayer(u32),
    EndLayer,
    /// The clip a keyed subtree's primitives take on top of their own masks.
    PushOuter(u32),
    PopOuter,
}

/// What [`PaintOperation`]s refer to, each kind in the order it was painted.
#[derive(Default)]
pub(crate) struct Recorded {
    pub(crate) shadows: Vec<Shadow>,
    quads: Vec<Quad>,
    paths: Vec<Path<ScaledPixels>>,
    underlines: Vec<Underline>,
    monochrome_sprites: Vec<MonochromeSprite>,
    subpixel_sprites: Vec<SubpixelSprite>,
    pub(crate) polychrome_sprites: Vec<PolychromeSprite>,
    surfaces: Vec<PaintSurface>,
    backdrops: Vec<Backdrop>,
    layers: Vec<Bounds<ScaledPixels>>,
    outers: Vec<Outer>,
}

impl Recorded {
    fn clear(&mut self) {
        self.shadows.clear();
        self.quads.clear();
        self.paths.clear();
        self.underlines.clear();
        self.monochrome_sprites.clear();
        self.subpixel_sprites.clear();
        self.polychrome_sprites.clear();
        self.surfaces.clear();
        self.backdrops.clear();
        self.layers.clear();
        self.outers.clear();
    }
}

/// The capacity of each of a scene's lists.
pub(crate) type SceneRoom = [usize; 23];

/// How a sliding view shows its drawing: moved and scaled, `p -> at + p * k`, and faded.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Look {
    pub(crate) at: Point<Pixels>,
    pub(crate) k: f32,
    pub(crate) opacity: f32,
}

impl Look {
    pub(crate) const PLAIN: Self = Self { at: point(Pixels::ZERO, Pixels::ZERO), k: 1., opacity: 1. };

    pub(crate) fn new(zoom: Option<(Point<Pixels>, f32)>, opacity: f32) -> Self {
        let (at, k) = zoom.unwrap_or((Point::default(), 1.));
        Self { at, k, opacity }
    }

    /// The zoom an element drawn in it takes, itself under `zoom`.
    pub(crate) fn zoom(&self, zoom: Option<(Point<Pixels>, f32)>) -> Option<(Point<Pixels>, f32)> {
        let own = Self::new(zoom, 1.).within(self);
        if own.moves() { Some((own.at, own.k)) } else { zoom }
    }

    pub(crate) fn is_plain(&self) -> bool {
        *self == Self::PLAIN
    }

    fn moves(&self) -> bool {
        self.k != 1. || self.at != Point::default()
    }

    /// This look of a drawing that `outer` shows in turn.
    pub(crate) fn within(&self, outer: &Self) -> Self {
        let at = point(outer.at.x + self.at.x * outer.k, outer.at.y + self.at.y * outer.k);
        Self { at, k: self.k * outer.k, opacity: self.opacity * outer.opacity }
    }

    /// The same look of a drawing recorded `by` further on.
    fn shift(&mut self, by: Point<Pixels>) {
        self.at = point(self.at.x + by.x * (1. - self.k), self.at.y + by.y * (1. - self.k));
    }

    fn of_mask(&self, mut mask: ContentMask<Pixels>) -> ContentMask<Pixels> {
        if self.moves() {
            mask.zoom(self.at, self.k);
        }
        mask
    }
}

/// What surrounds a subtree that is recorded on its own terms.
#[derive(Clone, Copy)]
struct Outer {
    mask: ContentMask<Pixels>,
    scale: f32,
    look: Look,
}

/// The last mask clipped by the outer one: a run of glyphs shares its mask.
#[derive(Default)]
struct OuterClip(Option<(ContentMask<ScaledPixels>, ContentMask<ScaledPixels>)>);

impl OuterClip {
    #[inline]
    fn of(&mut self, mask: &ContentMask<ScaledPixels>, outer: &Outer) -> ContentMask<ScaledPixels> {
        match &self.0 {
            Some((from, to)) if from == mask => *to,
            _ => {
                let to = outer.look.of_mask(mask.unscale(outer.scale)).intersect(&outer.mask).scale(outer.scale);
                self.0 = Some((*mask, to));
                to
            }
        }
    }
}

/// A primitive a [`Scene`] takes.
#[doc(hidden)]
#[allow(private_interfaces)]
pub trait ScenePrimitive: Clone + 'static {
    const KIND: PrimitiveKind;
    fn drawn(scene: &mut Scene) -> &mut Vec<Self>;
    fn recorded(recorded: &mut Recorded) -> &mut Vec<Self>;
    fn bounds(&self) -> &Bounds<ScaledPixels>;
    fn mask(&self) -> &ContentMask<ScaledPixels>;
    fn mask_mut(&mut self) -> &mut ContentMask<ScaledPixels>;
    /// Its draw order, and where it sits in its list.
    fn place(&mut self, order: DrawOrder, at: usize);
    /// Maps the geometry through `p -> a + p * k`.
    fn zoom(&mut self, a: Point<ScaledPixels>, k: f32);
    /// Draws it this much fainter.
    fn fade(&mut self, by: f32);
    /// Draws it through projection `slot` (1-based). Shadows, underlines, paths and surfaces
    /// draw flat.
    fn project(&mut self, _slot: u8) {}
}

fn zoomed(r: Bounds<ScaledPixels>, a: Point<ScaledPixels>, k: f32) -> Bounds<ScaledPixels> {
    Bounds { origin: point(a.x + r.origin.x * k, a.y + r.origin.y * k), size: size(r.size.width * k, r.size.height * k) }
}

fn zoomed_corners(r: Corners<ScaledPixels>, k: f32) -> Corners<ScaledPixels> {
    Corners { top_left: r.top_left * k, top_right: r.top_right * k, bottom_right: r.bottom_right * k, bottom_left: r.bottom_left * k }
}

macro_rules! scene_primitive {
    ($ty:ty, $kind:ident, $list:ident, |$x:ident, $a:ident, $k:ident| $zoom:block, fade |$f:ident, $by:ident| $fade:block $(, bounds |$s:ident| $bounds:block)? $(, project |$p:ident, $slot:ident| $project:block)? $(, id |$i:ident, $at:ident| $id:block)?) => {
        #[allow(private_interfaces)]
        impl ScenePrimitive for $ty {
            const KIND: PrimitiveKind = PrimitiveKind::$kind;
            #[inline]
            fn drawn(scene: &mut Scene) -> &mut Vec<Self> {
                &mut scene.$list
            }
            #[inline]
            fn recorded(recorded: &mut Recorded) -> &mut Vec<Self> {
                &mut recorded.$list
            }
            #[inline]
            #[allow(unreachable_code)]
            fn bounds(&self) -> &Bounds<ScaledPixels> {
                $({
                    let $s = self;
                    return $bounds;
                })?
                &self.bounds
            }
            #[inline]
            fn mask(&self) -> &ContentMask<ScaledPixels> {
                &self.content_mask
            }
            #[inline]
            fn mask_mut(&mut self) -> &mut ContentMask<ScaledPixels> {
                &mut self.content_mask
            }
            #[inline]
            fn place(&mut self, order: DrawOrder, _at: usize) {
                self.order = order;
                $(let ($i, $at) = (self, _at); $id)?
            }
            #[inline]
            fn zoom(&mut self, $a: Point<ScaledPixels>, $k: f32) {
                let $x = self;
                $x.bounds = zoomed($x.bounds, $a, $k);
                $zoom
            }
            #[inline]
            fn fade(&mut self, $by: f32) {
                let $f = self;
                $fade
            }
            $(#[inline]
            fn project(&mut self, $slot: u8) {
                let $p = self;
                $project
            })?
        }
    };
}

scene_primitive!(Shadow, Shadow, shadows, |x, a, k| {
    x.blur_radius = x.blur_radius * k;
    x.corner_radii = zoomed_corners(x.corner_radii, k);
    x.element_bounds = zoomed(x.element_bounds, a, k);
    x.element_corner_radii = zoomed_corners(x.element_corner_radii, k);
}, fade |x, by| { x.color = x.color.opacity(by); }, bounds |s| {
    // An inset shadow draws across its element: its hole may lie wholly outside, and ordering
    // or clipping by the hole would put it under what it covers, or drop it.
    if s.inset == 1 { &s.element_bounds } else { &s.bounds }
});
scene_primitive!(Quad, Quad, quads, |x, _a, k| {
    x.corner_radii = zoomed_corners(x.corner_radii, k);
    let w = x.border_widths;
    x.border_widths = Edges { top: w.top * k, right: w.right * k, bottom: w.bottom * k, left: w.left * k };
}, fade |x, by| {
    x.background = x.background.opacity(by);
    x.border_color = x.border_color.opacity(by);
}, project |x, slot| { x.background.pad = slot as u32; });
scene_primitive!(Path<ScaledPixels>, Path, paths, |x, a, k| {
    for v in Arc::make_mut(&mut x.vertices) {
        let p = v.xy_position;
        v.xy_position = point(a.x + p.x * k, a.y + p.y * k);
    }
    if let Some(live) = &mut x.live {
        live.moved = point(a.x + live.moved.x * k, a.y + live.moved.y * k);
        live.zoomed *= k;
    }
}, fade |x, by| { x.color = x.color.opacity(by); }, id |x, at| { x.id = PathId(at); });
scene_primitive!(Underline, Underline, underlines, |x, _a, k| {
    x.thickness = x.thickness * k;
}, fade |x, by| { x.color = x.color.opacity(by); });
scene_primitive!(MonochromeSprite, MonochromeSprite, monochrome_sprites, |x, _a, _k| {}, fade |x, by| { x.color = x.color.opacity(by); }, project |x, slot| { x.pad = slot as u32; });
scene_primitive!(SubpixelSprite, SubpixelSprite, subpixel_sprites, |x, _a, _k| {}, fade |x, by| { x.color = x.color.opacity(by); }, project |x, slot| { x.pad = slot as u32; });
scene_primitive!(PolychromeSprite, PolychromeSprite, polychrome_sprites, |x, _a, k| {
    x.corner_radii = zoomed_corners(x.corner_radii, k);
}, fade |x, by| { x.opacity *= by; }, project |x, slot| { x.grayscale.0 = (x.grayscale.0 & 11) | (slot as u32) << 8; });
scene_primitive!(PaintSurface, Surface, surfaces, |x, _a, _k| {}, fade |_x, _by| {});
scene_primitive!(Backdrop, Backdrop, backdrops, |x, _a, k| {
    x.corner_radii = zoomed_corners(x.corner_radii, k);
    x.blur_radius = x.blur_radius * k;
}, fade |_x, _by| {});

#[cfg_attr(
    all(
        any(target_os = "linux", target_os = "freebsd"),
        not(any(feature = "x11", feature = "wayland"))
    ),
    allow(dead_code)
)]
struct BatchIterator<'a> {
    shadows_start: usize,
    shadows_iter: Peekable<slice::Iter<'a, Shadow>>,
    quads_start: usize,
    quads_iter: Peekable<slice::Iter<'a, Quad>>,
    paths_start: usize,
    paths_iter: Peekable<slice::Iter<'a, Path<ScaledPixels>>>,
    underlines_start: usize,
    underlines_iter: Peekable<slice::Iter<'a, Underline>>,
    monochrome_sprites_start: usize,
    monochrome_sprites_iter: Peekable<slice::Iter<'a, MonochromeSprite>>,
    subpixel_sprites_start: usize,
    subpixel_sprites_iter: Peekable<slice::Iter<'a, SubpixelSprite>>,
    polychrome_sprites_start: usize,
    polychrome_sprites_iter: Peekable<slice::Iter<'a, PolychromeSprite>>,
    surfaces_start: usize,
    surfaces_iter: Peekable<slice::Iter<'a, PaintSurface>>,
    backdrops_start: usize,
    backdrops_iter: Peekable<slice::Iter<'a, Backdrop>>,
}

impl<'a> Iterator for BatchIterator<'a> {
    type Item = PrimitiveBatch;

    fn next(&mut self) -> Option<Self::Item> {
        let mut orders_and_kinds = [
            (
                self.shadows_iter.peek().map(|s| s.order),
                PrimitiveKind::Shadow,
            ),
            (self.quads_iter.peek().map(|q| q.order), PrimitiveKind::Quad),
            (self.paths_iter.peek().map(|q| q.order), PrimitiveKind::Path),
            (
                self.underlines_iter.peek().map(|u| u.order),
                PrimitiveKind::Underline,
            ),
            (
                self.monochrome_sprites_iter.peek().map(|s| s.order),
                PrimitiveKind::MonochromeSprite,
            ),
            (
                self.subpixel_sprites_iter.peek().map(|s| s.order),
                PrimitiveKind::SubpixelSprite,
            ),
            (
                self.polychrome_sprites_iter.peek().map(|s| s.order),
                PrimitiveKind::PolychromeSprite,
            ),
            (
                self.surfaces_iter.peek().map(|s| s.order),
                PrimitiveKind::Surface,
            ),
            (
                self.backdrops_iter.peek().map(|b| b.order),
                PrimitiveKind::Backdrop,
            ),
        ];
        orders_and_kinds.sort_by_key(|(order, kind)| (order.unwrap_or(u32::MAX), *kind));

        let first = orders_and_kinds[0];
        let second = orders_and_kinds[1];
        let (batch_kind, max_order_and_kind) = if first.0.is_some() {
            (first.1, (second.0.unwrap_or(u32::MAX), second.1))
        } else {
            return None;
        };

        match batch_kind {
            PrimitiveKind::Shadow => {
                let shadows_start = self.shadows_start;
                let mut shadows_end = shadows_start + 1;
                self.shadows_iter.next();
                while self
                    .shadows_iter
                    .next_if(|shadow| (shadow.order, batch_kind) < max_order_and_kind)
                    .is_some()
                {
                    shadows_end += 1;
                }
                self.shadows_start = shadows_end;
                Some(PrimitiveBatch::Shadows(shadows_start..shadows_end))
            }
            PrimitiveKind::Quad => {
                let quads_start = self.quads_start;
                let mut quads_end = quads_start + 1;
                self.quads_iter.next();
                while self
                    .quads_iter
                    .next_if(|quad| (quad.order, batch_kind) < max_order_and_kind)
                    .is_some()
                {
                    quads_end += 1;
                }
                self.quads_start = quads_end;
                Some(PrimitiveBatch::Quads(quads_start..quads_end))
            }
            PrimitiveKind::Path => {
                let paths_start = self.paths_start;
                let mut paths_end = paths_start + 1;
                self.paths_iter.next();
                while self
                    .paths_iter
                    .next_if(|path| (path.order, batch_kind) < max_order_and_kind)
                    .is_some()
                {
                    paths_end += 1;
                }
                self.paths_start = paths_end;
                Some(PrimitiveBatch::Paths(paths_start..paths_end))
            }
            PrimitiveKind::Underline => {
                let underlines_start = self.underlines_start;
                let mut underlines_end = underlines_start + 1;
                self.underlines_iter.next();
                while self
                    .underlines_iter
                    .next_if(|underline| (underline.order, batch_kind) < max_order_and_kind)
                    .is_some()
                {
                    underlines_end += 1;
                }
                self.underlines_start = underlines_end;
                Some(PrimitiveBatch::Underlines(underlines_start..underlines_end))
            }
            PrimitiveKind::MonochromeSprite => {
                let texture_id = self.monochrome_sprites_iter.peek().unwrap().tile.texture_id;
                let sprites_start = self.monochrome_sprites_start;
                let mut sprites_end = sprites_start + 1;
                self.monochrome_sprites_iter.next();
                while self
                    .monochrome_sprites_iter
                    .next_if(|sprite| {
                        (sprite.order, batch_kind) < max_order_and_kind
                            && sprite.tile.texture_id == texture_id
                    })
                    .is_some()
                {
                    sprites_end += 1;
                }
                self.monochrome_sprites_start = sprites_end;
                Some(PrimitiveBatch::MonochromeSprites {
                    texture_id,
                    range: sprites_start..sprites_end,
                })
            }
            PrimitiveKind::SubpixelSprite => {
                let texture_id = self.subpixel_sprites_iter.peek().unwrap().tile.texture_id;
                let sprites_start = self.subpixel_sprites_start;
                let mut sprites_end = sprites_start + 1;
                self.subpixel_sprites_iter.next();
                while self
                    .subpixel_sprites_iter
                    .next_if(|sprite| {
                        (sprite.order, batch_kind) < max_order_and_kind
                            && sprite.tile.texture_id == texture_id
                    })
                    .is_some()
                {
                    sprites_end += 1;
                }
                self.subpixel_sprites_start = sprites_end;
                Some(PrimitiveBatch::SubpixelSprites {
                    texture_id,
                    range: sprites_start..sprites_end,
                })
            }
            PrimitiveKind::PolychromeSprite => {
                let texture_id = self.polychrome_sprites_iter.peek().unwrap().tile.texture_id;
                let sprites_start = self.polychrome_sprites_start;
                let mut sprites_end = sprites_start + 1;
                self.polychrome_sprites_iter.next();
                while self
                    .polychrome_sprites_iter
                    .next_if(|sprite| {
                        (sprite.order, batch_kind) < max_order_and_kind
                            && sprite.tile.texture_id == texture_id
                    })
                    .is_some()
                {
                    sprites_end += 1;
                }
                self.polychrome_sprites_start = sprites_end;
                Some(PrimitiveBatch::PolychromeSprites {
                    texture_id,
                    range: sprites_start..sprites_end,
                })
            }
            PrimitiveKind::Surface => {
                let surfaces_start = self.surfaces_start;
                let mut surfaces_end = surfaces_start + 1;
                self.surfaces_iter.next();
                while self
                    .surfaces_iter
                    .next_if(|surface| (surface.order, batch_kind) < max_order_and_kind)
                    .is_some()
                {
                    surfaces_end += 1;
                }
                self.surfaces_start = surfaces_end;
                Some(PrimitiveBatch::Surfaces(surfaces_start..surfaces_end))
            }
            PrimitiveKind::Backdrop => {
                // One at a time: each blurs what is drawn below it, which may hold the last.
                let start = self.backdrops_start;
                self.backdrops_iter.next();
                self.backdrops_start = start + 1;
                Some(PrimitiveBatch::Backdrops(start..start + 1))
            }
        }
    }
}

#[derive(Debug)]
#[cfg_attr(
    all(
        any(target_os = "linux", target_os = "freebsd"),
        not(any(feature = "x11", feature = "wayland"))
    ),
    allow(dead_code)
)]
#[allow(missing_docs)]
pub enum PrimitiveBatch {
    Shadows(Range<usize>),
    Quads(Range<usize>),
    Paths(Range<usize>),
    Underlines(Range<usize>),
    MonochromeSprites {
        texture_id: AtlasTextureId,
        range: Range<usize>,
    },
    #[cfg_attr(target_os = "macos", allow(dead_code))]
    SubpixelSprites {
        texture_id: AtlasTextureId,
        range: Range<usize>,
    },
    PolychromeSprites {
        texture_id: AtlasTextureId,
        range: Range<usize>,
    },
    Surfaces(Range<usize>),
    /// Blur what is drawn so far under each backdrop's shape, as CSS `backdrop-filter: blur()`.
    Backdrops(Range<usize>),
}

impl PrimitiveBatch {
    #[expect(missing_docs)]
    pub fn label(&self) -> String {
        match self {
            Self::Shadows(range) => format!("shadows ({})", range.len()),
            Self::Quads(range) => format!("quads ({})", range.len()),
            Self::Paths(range) => format!("paths ({})", range.len()),
            Self::Underlines(range) => format!("underlines ({})", range.len()),
            Self::MonochromeSprites { texture_id, range } => {
                format!(
                    "monochrome sprites ({}) on atlas {}",
                    range.len(),
                    texture_id.index
                )
            }
            Self::SubpixelSprites { texture_id, range } => {
                format!(
                    "subpixel sprites ({}) on atlas {}",
                    range.len(),
                    texture_id.index
                )
            }
            Self::PolychromeSprites { texture_id, range } => {
                format!(
                    "polychrome sprites ({}) on atlas {}",
                    range.len(),
                    texture_id.index
                )
            }
            Self::Surfaces(range) => format!("surfaces ({})", range.len()),
            Self::Backdrops(range) => format!("backdrops ({})", range.len()),
        }
    }
}

#[derive(Default, Debug, Copy, Clone)]
#[repr(C)]
#[expect(missing_docs)]
pub struct Quad {
    pub order: DrawOrder,
    pub border_style: BorderStyle,
    pub bounds: Bounds<ScaledPixels>,
    pub content_mask: ContentMask<ScaledPixels>,
    pub background: Background,
    pub border_color: Hsla,
    pub corner_radii: Corners<ScaledPixels>,
    pub border_widths: Edges<ScaledPixels>,
}

impl Quad {
    /// The whole device pixels this quad paints fully opaque, if it is an opaque fill its mask
    /// leaves whole there. A border blends over an opaque fill and stays opaque.
    pub(crate) fn opaque_rect(&self) -> Option<Bounds<ScaledPixels>> {
        let mask = &self.content_mask;
        if self.background.pad != 0 || !self.background.is_opaque() {
            return None;
        }
        // Rounded corners leave the full-width band between them opaque.
        let r = &self.corner_radii;
        let (top, bottom) = (r.top_left.0.max(r.top_right.0), r.bottom_left.0.max(r.bottom_right.0));
        let band = Bounds {
            origin: point(self.bounds.origin.x, ScaledPixels(self.bounds.origin.y.0 + top)),
            size: size(self.bounds.size.width, ScaledPixels(self.bounds.size.height.0 - top - bottom)),
        };
        // Edge pixels a fractional bound only partly covers are antialiased, so not opaque.
        let clip = band.intersect(&mask.bounds);
        let (x0, y0) = (clip.origin.x.0.ceil(), clip.origin.y.0.ceil());
        let (x1, y1) = ((clip.origin.x.0 + clip.size.width.0).floor(), (clip.origin.y.0 + clip.size.height.0).floor());
        let rect = Bounds {
            origin: point(ScaledPixels(x0), ScaledPixels(y0)),
            size: size(ScaledPixels(x1 - x0), ScaledPixels(y1 - y0)),
        };
        (x1 > x0 && y1 > y0 && mask.is_square_over(&rect)).then_some(rect)
    }
}

impl Quad {
    /// One colour, square, borderless and drawn flat.
    pub(crate) fn is_plain_fill(&self) -> bool {
        self.background.as_solid().is_some() && self.is_plain_box()
    }

    /// Square, borderless and drawn flat.
    fn is_plain_box(&self) -> bool {
        let (r, b) = (&self.corner_radii, &self.border_widths);
        self.background.pad == 0
            && [r.top_left, r.top_right, r.bottom_right, r.bottom_left, b.top, b.right, b.bottom, b.left].iter().all(|v| v.0 == 0.0)
    }

    pub(crate) fn shading(&self) -> Shading {
        match self.background.as_solid() {
            Some(color) if self.is_plain_fill() && self.content_mask.is_square_over(&self.bounds) => {
                if color.a >= 1. { Shading::Opaque } else { Shading::Plain }
            }
            None if self.background.is_srgb_gradient()
                && self.is_plain_box()
                && self.content_mask.is_square_over(&self.bounds)
                && crate::scene_fill::fill_saves(crate::FILL_GRADIENTS) =>
            {
                if self.background.is_opaque() { Shading::OpaqueGradient } else { Shading::Gradient }
            }
            _ => Shading::Full,
        }
    }

    /// A plain fill (solid, square, borderless) paints every pixel its bounds hold alike, so the
    /// part a later cover hides can be cut out: a backdrop left showing only round a pane shades
    /// that margin, not the window. This quad keeps one piece of what is left and returns the
    /// others, at most three, for a cover inside it.
    fn trim_under(&mut self, covers: &[(DrawOrder, Bounds<ScaledPixels>)]) -> smallvec::SmallVec<[Quad; 3]> {
        let mut rest = smallvec::SmallVec::new();
        if !self.is_plain_fill() {
            return self.trim_masked(covers);
        }
        let piece = |q: &Quad, x0: f32, y0: f32, x1: f32, y1: f32| Quad {
            bounds: Bounds {
                origin: point(ScaledPixels(x0), ScaledPixels(y0)),
                size: size(ScaledPixels(x1 - x0), ScaledPixels(y1 - y0)),
            },
            ..q.clone()
        };
        for (above, cover) in covers {
            let (x0, y0) = (self.bounds.origin.x.0, self.bounds.origin.y.0);
            let (x1, y1) = (x0 + self.bounds.size.width.0, y0 + self.bounds.size.height.0);
            let (cx0, cy0) = (cover.origin.x.0.max(x0), cover.origin.y.0.max(y0));
            let (cx1, cy1) = ((cover.origin.x.0 + cover.size.width.0).min(x1), (cover.origin.y.0 + cover.size.height.0).min(y1));
            if *above <= self.order || cx1 <= cx0 || cy1 <= cy0 {
                continue;
            }
            // What is left: the full-width bands above and below, then the sides between them.
            let mut left = smallvec::SmallVec::<[Quad; 4]>::new();
            for (px0, py0, px1, py1) in [(x0, y0, x1, cy0), (x0, cy1, x1, y1), (x0, cy0, cx0, cy1), (cx1, cy0, x1, cy1)] {
                if px1 > px0 && py1 > py0 {
                    left.push(piece(self, px0, py0, px1, py1));
                }
            }
            // Pieces of an earlier split stay as they are: one cut per quad keeps this cheap.
            let pieces_allowed = rest.is_empty() || left.len() <= 1;
            if !pieces_allowed {
                continue;
            }
            let mut left = left.into_iter();
            match left.next() {
                Some(first) => *self = first,
                // Covered whole: the cull drops it.
                None => {
                    self.bounds.size = Size::default();
                    break;
                }
            }
            rest.extend(left);
        }
        rest
    }
}

/// The largest opaque rectangles of a frame, with what each is drawn over.
type Covers = smallvec::SmallVec<[(DrawOrder, Bounds<ScaledPixels>); MAX_COVERS]>;
const MAX_COVERS: usize = 12;

fn add_cover(covers: &mut Covers, order: DrawOrder, rect: Bounds<ScaledPixels>) {
    if covers.len() < MAX_COVERS {
        return covers.push((order, rect));
    }
    let smallest = covers.iter_mut().min_by(|a, b| area_of(&a.1).total_cmp(&area_of(&b.1)));
    if let Some(smallest) = smallest.filter(|c| area_of(&c.1) < area_of(&rect)) {
        *smallest = (order, rect);
    }
}

pub(crate) fn area_of(b: &Bounds<ScaledPixels>) -> f32 {
    b.size.width.0 * b.size.height.0
}

/// Whether `inner` lies inside `outer`; an empty `inner` draws nothing and counts as inside.
pub(crate) fn encloses(outer: &Bounds<ScaledPixels>, inner: &Bounds<ScaledPixels>) -> bool {
    if inner.size.width.0 <= 0.0 || inner.size.height.0 <= 0.0 {
        return true;
    }
    inner.origin.x.0 >= outer.origin.x.0
        && inner.origin.y.0 >= outer.origin.y.0
        && inner.origin.x.0 + inner.size.width.0 <= outer.origin.x.0 + outer.size.width.0
        && inner.origin.y.0 + inner.size.height.0 <= outer.origin.y.0 + outer.size.height.0
}

#[derive(Debug, Copy, Clone)]
#[repr(C)]
#[expect(missing_docs)]
pub struct Underline {
    pub order: DrawOrder,
    pub pad: u32, // align to 8 bytes
    pub bounds: Bounds<ScaledPixels>,
    pub content_mask: ContentMask<ScaledPixels>,
    pub color: Hsla,
    pub thickness: ScaledPixels,
    pub wavy: PaddedBool32,
}

#[derive(Debug, Copy, Clone)]
#[repr(C)]
#[expect(missing_docs)]
pub struct Shadow {
    pub order: DrawOrder,
    pub blur_radius: ScaledPixels,
    pub bounds: Bounds<ScaledPixels>,
    pub corner_radii: Corners<ScaledPixels>,
    pub content_mask: ContentMask<ScaledPixels>,
    pub color: Hsla,
    pub element_bounds: Bounds<ScaledPixels>,
    pub element_corner_radii: Corners<ScaledPixels>,
    /// 0 = drop shadow, 1 = inset shadow (rendered inside the element), 2 = drop shadow
    /// rendered outside the element only.
    pub inset: u32,
    pub pad: u32, // align to 8 bytes
}

/// The style of a border.
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[repr(C)]
pub enum BorderStyle {
    /// A solid border.
    #[default]
    Solid = 0,
    /// A dashed border.
    Dashed = 1,
}

/// A data type representing a 2 dimensional transformation that can be applied to an element.
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
pub struct TransformationMatrix {
    /// 2x2 matrix containing rotation and scale,
    /// stored row-major
    pub rotation_scale: [[f32; 2]; 2],
    /// translation vector
    pub translation: [f32; 2],
}

impl Eq for TransformationMatrix {}

impl TransformationMatrix {
    /// The unit matrix, has no effect.
    pub fn unit() -> Self {
        Self {
            rotation_scale: [[1.0, 0.0], [0.0, 1.0]],
            translation: [0.0, 0.0],
        }
    }

    /// Move the origin by a given point
    pub fn translate(self, point: Point<ScaledPixels>) -> Self {
        self.compose(Self {
            rotation_scale: [[1.0, 0.0], [0.0, 1.0]],
            translation: [point.x.0, point.y.0],
        })
    }

    /// Clockwise rotation in radians around the origin
    pub fn rotate(self, angle: Radians) -> Self {
        self.compose(Self {
            rotation_scale: [
                [angle.0.cos(), -angle.0.sin()],
                [angle.0.sin(), angle.0.cos()],
            ],
            translation: [0.0, 0.0],
        })
    }

    /// Scale around the origin
    pub fn scale(self, size: Size<f32>) -> Self {
        self.compose(Self {
            rotation_scale: [[size.width, 0.0], [0.0, size.height]],
            translation: [0.0, 0.0],
        })
    }

    /// Perform matrix multiplication with another transformation
    /// to produce a new transformation that is the result of
    /// applying both transformations: first, `other`, then `self`.
    #[inline]
    pub fn compose(self, other: TransformationMatrix) -> TransformationMatrix {
        if other == Self::unit() {
            return self;
        }
        // Perform matrix multiplication
        TransformationMatrix {
            rotation_scale: [
                [
                    self.rotation_scale[0][0] * other.rotation_scale[0][0]
                        + self.rotation_scale[0][1] * other.rotation_scale[1][0],
                    self.rotation_scale[0][0] * other.rotation_scale[0][1]
                        + self.rotation_scale[0][1] * other.rotation_scale[1][1],
                ],
                [
                    self.rotation_scale[1][0] * other.rotation_scale[0][0]
                        + self.rotation_scale[1][1] * other.rotation_scale[1][0],
                    self.rotation_scale[1][0] * other.rotation_scale[0][1]
                        + self.rotation_scale[1][1] * other.rotation_scale[1][1],
                ],
            ],
            translation: [
                self.translation[0]
                    + self.rotation_scale[0][0] * other.translation[0]
                    + self.rotation_scale[0][1] * other.translation[1],
                self.translation[1]
                    + self.rotation_scale[1][0] * other.translation[0]
                    + self.rotation_scale[1][1] * other.translation[1],
            ],
        }
    }

    /// Apply transformation to a point, mainly useful for debugging
    pub fn apply(&self, point: Point<Pixels>) -> Point<Pixels> {
        let input = [point.x.0, point.y.0];
        let mut output = self.translation;
        for (i, output_cell) in output.iter_mut().enumerate() {
            for (k, input_cell) in input.iter().enumerate() {
                *output_cell += self.rotation_scale[i][k] * *input_cell;
            }
        }
        Point::new(output[0].into(), output[1].into())
    }
}

impl Default for TransformationMatrix {
    fn default() -> Self {
        Self::unit()
    }
}

#[derive(Copy, Clone, Debug)]
#[repr(C)]
#[expect(missing_docs)]
pub struct MonochromeSprite {
    pub order: DrawOrder,
    pub pad: u32,
    pub tile: AtlasTile,
    pub bounds: Bounds<ScaledPixels>,
    pub content_mask: ContentMask<ScaledPixels>,
    pub color: Hsla,
    pub transformation: TransformationMatrix,
}

#[derive(Copy, Clone, Debug)]
#[repr(C)]
#[expect(missing_docs)]
pub struct SubpixelSprite {
    pub order: DrawOrder,
    pub pad: u32, // align to 8 bytes
    pub tile: AtlasTile,
    pub bounds: Bounds<ScaledPixels>,
    pub content_mask: ContentMask<ScaledPixels>,
    pub color: Hsla,
    pub transformation: TransformationMatrix,
}

#[derive(Copy, Clone, Debug)]
#[repr(C)]
#[expect(missing_docs)]
pub struct PolychromeSprite {
    pub order: DrawOrder,
    /// Non-zero: drawn as a hole its coverage deep, for a compositor picture below the window
    /// to show through ([`crate::PlatformWindow::media_layers_below`]).
    pub hole: u32,
    pub tile: AtlasTile,
    pub grayscale: PaddedBool32,
    pub opacity: f32,
    pub bounds: Bounds<ScaledPixels>,
    pub content_mask: ContentMask<ScaledPixels>,
    pub corner_radii: Corners<ScaledPixels>,
}

#[derive(Clone, Debug)]
#[allow(missing_docs)]
pub struct PaintSurface {
    pub order: DrawOrder,
    pub bounds: Bounds<ScaledPixels>,
    pub content_mask: ContentMask<ScaledPixels>,
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    pub image_buffer: objc2_core_foundation::CFRetained<objc2_core_video::CVPixelBuffer>,
}

/// A blur of what lies below `bounds`, rounded at `corner_radii`: CSS `backdrop-filter: blur()`.
/// `blur_radius` is the blur's standard deviation in device pixels. A renderer that can't read
/// back what it drew skips it, leaving the element's own fill over a sharp backdrop.
#[derive(Clone, Debug, Default)]
#[allow(missing_docs)]
pub struct Backdrop {
    pub order: DrawOrder,
    pub bounds: Bounds<ScaledPixels>,
    pub corner_radii: Corners<ScaledPixels>,
    pub content_mask: ContentMask<ScaledPixels>,
    pub blur_radius: ScaledPixels,
    /// Blurred once when it first shows and kept while it stays in place, so later frames
    /// draw no blur and keep their pass whole; what changes beneath it shows on its next showing.
    pub held: bool,
    /// Draws the region torn, split and eaten away in place of a blur; `blur_radius` is unused.
    pub glitch: Option<Glitch>,
}

/// A frame coming apart under a [`Backdrop`]: rows shifted sideways, colour channels pulled
/// apart, blocks dropped, and rectangles removed. Where `holes` is set and the surface can carry
/// alpha they are transparent; otherwise black.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Glitch {
    /// 0 (untouched) to 1 (nothing readable).
    pub amount: f32,
    /// Which frame of the flicker this is: the same seed draws the same mess.
    pub seed: u32,
    /// Holes are see-through (alpha 0) rather than black.
    pub holes: bool,
}

impl Backdrop {
    /// What a held blur is kept against: the same shape, clip and radius in consecutive frames.
    pub fn key(&self) -> [u32; 13] {
        let b = |v: ScaledPixels| v.0.to_bits();
        let m = &self.content_mask.bounds;
        let c = &self.corner_radii;
        [
            b(self.bounds.origin.x), b(self.bounds.origin.y), b(self.bounds.size.width), b(self.bounds.size.height),
            b(m.origin.x), b(m.origin.y), b(m.size.width), b(m.size.height),
            b(c.top_left), b(c.top_right), b(c.bottom_right), b(c.bottom_left),
            b(self.blur_radius),
        ]
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[expect(missing_docs)]
pub struct PathId(pub usize);

/// A path drawn again each frame from what it is made by: [`crate::Window::paint_live_path`].
#[derive(Clone)]
pub(crate) struct LivePath {
    pub(crate) make: Rc<dyn Fn(Bounds<Pixels>) -> Option<Path<Pixels>>>,
    /// Where it was painted, then device pixels per logical one.
    pub(crate) bounds: Bounds<Pixels>,
    pub(crate) scale: f32,
    /// What replays and zooms have done to it since: `p -> moved + p * zoomed`.
    pub(crate) moved: Point<ScaledPixels>,
    pub(crate) zoomed: f32,
}

impl Debug for LivePath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LivePath").field("bounds", &self.bounds).field("moved", &self.moved).finish_non_exhaustive()
    }
}

/// A line made up of a series of vertices and control points.
#[derive(Clone, Debug)]
#[expect(missing_docs)]
pub struct Path<P: Clone + Debug + Default + PartialEq> {
    pub id: PathId,
    pub order: DrawOrder,
    pub bounds: Bounds<P>,
    pub content_mask: ContentMask<P>,
    /// Shared by the drawn path and its recorded copy, and by each frame that replays it.
    pub vertices: Arc<Vec<PathVertex<P>>>,
    pub color: Background,
    pub(crate) live: Option<LivePath>,
    /// Whether its edges fade by themselves: see [`Path::feathered`].
    pub feathered: bool,
    start: Point<P>,
    current: Point<P>,
    contour_count: usize,
}

impl Path<Pixels> {
    /// Create a new path with the given starting point.
    pub fn new(start: Point<Pixels>) -> Self {
        Self {
            id: PathId(0),
            order: DrawOrder::default(),
            vertices: Arc::default(),
            live: None,
            feathered: false,
            start,
            current: start,
            bounds: Bounds {
                origin: start,
                size: Default::default(),
            },
            content_mask: Default::default(),
            color: Default::default(),
            contour_count: 0,
        }
    }

    /// Scale this path by the given factor.
    pub fn scale(&self, factor: f32) -> Path<ScaledPixels> {
        Path {
            id: self.id,
            order: self.order,
            bounds: self.bounds.scale(factor),
            content_mask: self.content_mask.scale(factor),
            vertices: Arc::new(self.vertices.iter().map(|vertex| vertex.scale(factor)).collect()),
            live: None,
            feathered: self.feathered,
            start: self.start.map(|start| start.scale(factor)),
            current: self.current.scale(factor),
            contour_count: self.contour_count,
            color: self.color,
        }
    }

    /// Marks a path whose triangles reach past its edges and carry, as `x² - y` of their st
    /// positions, how far outside each point is: their shader fades the edges, so a renderer
    /// may draw it straight into the frame, with no multisampled texture between.
    pub fn feathered(mut self) -> Self {
        self.feathered = true;
        self
    }

    /// Move the start, current point to the given point.
    pub fn move_to(&mut self, to: Point<Pixels>) {
        self.contour_count += 1;
        self.start = to;
        self.current = to;
    }

    /// Draw a straight line from the current point to the given point.
    pub fn line_to(&mut self, to: Point<Pixels>) {
        self.contour_count += 1;
        if self.contour_count > 1 {
            self.push_triangle(
                (self.start, self.current, to),
                (point(0., 1.), point(0., 1.), point(0., 1.)),
            );
        }
        self.current = to;
    }

    /// Draw a curve from the current point to the given point, using the given control point.
    pub fn curve_to(&mut self, to: Point<Pixels>, ctrl: Point<Pixels>) {
        self.contour_count += 1;
        if self.contour_count > 1 {
            self.push_triangle(
                (self.start, self.current, to),
                (point(0., 1.), point(0., 1.), point(0., 1.)),
            );
        }

        self.push_triangle(
            (self.current, ctrl, to),
            (point(0., 0.), point(0.5, 0.), point(1., 1.)),
        );
        self.current = to;
    }

    /// Push a triangle to the Path.
    pub fn push_triangle(
        &mut self,
        xy: (Point<Pixels>, Point<Pixels>, Point<Pixels>),
        st: (Point<f32>, Point<f32>, Point<f32>),
    ) {
        self.bounds = self
            .bounds
            .union(&Bounds {
                origin: xy.0,
                size: Default::default(),
            })
            .union(&Bounds {
                origin: xy.1,
                size: Default::default(),
            })
            .union(&Bounds {
                origin: xy.2,
                size: Default::default(),
            });

        Arc::make_mut(&mut self.vertices).extend([
            PathVertex { xy_position: xy.0, st_position: st.0 },
            PathVertex { xy_position: xy.1, st_position: st.1 },
            PathVertex { xy_position: xy.2, st_position: st.2 },
        ]);
    }
}

impl Path<ScaledPixels> {
    /// Whether a texture must smooth its edges: not a feathered path's, nor an empty one's.
    pub fn needs_texture(&self) -> bool {
        !self.feathered && !self.vertices.is_empty()
    }

    /// Draws a live path as it is now, where it was painted; whether it is one.
    pub(crate) fn step_live(&mut self) -> bool {
        let Some(live) = &self.live else { return false };
        let vertices = (live.make)(live.bounds).map(|path| {
            self.feathered = path.feathered;
            let at = |p: Point<Pixels>| {
                let p = p.scale(live.scale);
                point(live.moved.x + p.x * live.zoomed, live.moved.y + p.y * live.zoomed)
            };
            path.vertices.iter().map(|v| PathVertex { xy_position: at(v.xy_position), st_position: v.st_position }).collect()
        });
        self.vertices = Arc::new(vertices.unwrap_or_default());
        true
    }
}

impl<T> Path<T>
where
    T: Clone + Debug + Default + PartialEq + PartialOrd + Add<T, Output = T> + Sub<Output = T>,
{
    #[allow(unused)]
    #[expect(missing_docs)]
    pub fn clipped_bounds(&self) -> Bounds<T> {
        self.bounds.intersect(&self.content_mask.bounds)
    }
}

#[derive(Clone, Debug)]
#[repr(C)]
#[expect(missing_docs)]
pub struct PathVertex<P: Clone + Debug + Default + PartialEq> {
    pub xy_position: Point<P>,
    pub st_position: Point<f32>,
}

#[expect(missing_docs)]
impl PathVertex<Pixels> {
    pub fn scale(&self, factor: f32) -> PathVertex<ScaledPixels> {
        PathVertex {
            xy_position: self.xy_position.scale(factor),
            st_position: self.st_position,
        }
    }
}

/// A scene drawn into a layer of its own above the window's: [`crate::Window`]'s overlay.
impl Scene {
    /// Whether it draws nothing.
    pub fn is_empty(&self) -> bool {
        self.base.is_none()
            && self.shadows.is_empty()
            && self.quads.is_empty()
            && self.paths.is_empty()
            && self.underlines.is_empty()
            && self.monochrome_sprites.is_empty()
            && self.subpixel_sprites.is_empty()
            && self.polychrome_sprites.is_empty()
            && self.surfaces.is_empty()
            && self.backdrops.is_empty()
    }

    /// What only the window's own drawing can draw: paths rasterize through a texture the
    /// window's size, a backdrop blurs what is under it, a surface needs the frame's video.
    pub fn needs_window(&self) -> bool {
        !self.paths.is_empty() || !self.surfaces.is_empty() || !self.backdrops.is_empty()
    }

    /// The device pixels its primitives can touch, a shadow's gaussian reach included, each
    /// within its mask.
    pub fn drawn_bounds(&self) -> Option<Bounds<ScaledPixels>> {
        let mut out: Option<Bounds<ScaledPixels>> = None;
        let mut add = |b: Bounds<ScaledPixels>, m: &ContentMask<ScaledPixels>| {
            let b = b.intersect(&m.bounds);
            if !b.is_empty() {
                out = Some(out.map_or(b, |o| o.union(&b)));
            }
        };
        for s in &self.shadows {
            let reach = if s.inset == 1 { s.element_bounds } else { s.bounds.dilate(ScaledPixels(3. * s.blur_radius.0)) };
            add(reach, &s.content_mask);
        }
        for q in &self.quads {
            add(q.bounds, &q.content_mask);
        }
        for u in &self.underlines {
            add(u.bounds, &u.content_mask);
        }
        for s in &self.monochrome_sprites {
            // A transformed glyph's bounds are before the transform: its mask holds it.
            let b = if s.transformation == TransformationMatrix::unit() { s.bounds } else { s.content_mask.bounds };
            add(b, &s.content_mask);
        }
        for s in &self.subpixel_sprites {
            let b = if s.transformation == TransformationMatrix::unit() { s.bounds } else { s.content_mask.bounds };
            add(b, &s.content_mask);
        }
        for s in &self.polychrome_sprites {
            add(s.bounds, &s.content_mask);
        }
        out
    }

    /// A copy moved by `d`, masks and all, to draw into a layer placed `-d` from the window's
    /// origin. Paths, surfaces and backdrops stay out: [`Self::needs_window`].
    pub fn translated(&self, d: Point<ScaledPixels>) -> Scene {
        let b = |r: Bounds<ScaledPixels>| Bounds { origin: point(r.origin.x + d.x, r.origin.y + d.y), size: r.size };
        let m = |m: ContentMask<ScaledPixels>| {
            let mut m = m;
            m.bounds = b(m.bounds);
            m.fade.top = m.fade.top + d.y;
            m.fade.bottom = m.fade.bottom + d.y;
            m.fade.left = m.fade.left + d.x;
            m.fade.right = m.fade.right + d.x;
            m
        };
        // p' = R·p + t moved by d as p is: R·(p + d) + t' = p' + d, so t' = t + d - R·d.
        let t = |x: TransformationMatrix| {
            let r = x.rotation_scale;
            let rd = [r[0][0] * d.x.0 + r[0][1] * d.y.0, r[1][0] * d.x.0 + r[1][1] * d.y.0];
            TransformationMatrix { rotation_scale: r, translation: [x.translation[0] + d.x.0 - rd[0], x.translation[1] + d.y.0 - rd[1]] }
        };
        let mut out = Scene::default();
        out.shadows = self.shadows.iter().map(|s| Shadow { bounds: b(s.bounds), element_bounds: b(s.element_bounds), content_mask: m(s.content_mask), ..*s }).collect();
        out.quads = self.quads.iter().map(|q| Quad { bounds: b(q.bounds), content_mask: m(q.content_mask), ..*q }).collect();
        out.underlines = self.underlines.iter().map(|u| Underline { bounds: b(u.bounds), content_mask: m(u.content_mask), ..*u }).collect();
        out.monochrome_sprites = self
            .monochrome_sprites
            .iter()
            .map(|s| MonochromeSprite { bounds: b(s.bounds), content_mask: m(s.content_mask), transformation: t(s.transformation), ..s.clone() })
            .collect();
        out.subpixel_sprites = self
            .subpixel_sprites
            .iter()
            .map(|s| SubpixelSprite { bounds: b(s.bounds), content_mask: m(s.content_mask), transformation: t(s.transformation), ..s.clone() })
            .collect();
        out.polychrome_sprites = self.polychrome_sprites.iter().map(|s| PolychromeSprite { bounds: b(s.bounds), content_mask: m(s.content_mask), ..s.clone() }).collect();
        out
    }

    /// A hash of what it draws, for telling a scene drawn again unchanged from a new one. The
    /// primitives are hashed as the bytes the renderer uploads, as its instance writer reads them.
    pub fn primitives_hash(&self) -> u64 {
        use std::hash::Hasher;
        fn bytes<T>(items: &[T]) -> &[u8] {
            // SAFETY: plain `repr(C)` instance data, read as bytes as the renderer copies it.
            unsafe { std::slice::from_raw_parts(items.as_ptr().cast::<u8>(), std::mem::size_of_val(items)) }
        }
        let mut h = collections::FxHasher::default();
        for b in [
            bytes(&self.shadows),
            bytes(&self.quads),
            bytes(&self.underlines),
            bytes(&self.monochrome_sprites),
            bytes(&self.subpixel_sprites),
            bytes(&self.polychrome_sprites),
        ] {
            h.write_usize(b.len());
            h.write(b);
        }
        h.finish()
    }

    /// Draws nothing, keeping what was painted for a reused draw to replay.
    pub(crate) fn drop_primitives(&mut self) {
        self.base = None;
        self.shadows.clear();
        self.quads.clear();
        self.paths.clear();
        self.underlines.clear();
        self.monochrome_sprites.clear();
        self.subpixel_sprites.clear();
        self.polychrome_sprites.clear();
        self.surfaces.clear();
        self.backdrops.clear();
    }

    /// Adds `other`'s primitives, drawn after all of this scene's: an overlay the window draws
    /// itself after all.
    pub fn append_over(&mut self, other: &Scene) {
        let base = [
            self.shadows.iter().map(|p| p.order).max(),
            self.quads.iter().map(|p| p.order).max(),
            self.paths.iter().map(|p| p.order).max(),
            self.underlines.iter().map(|p| p.order).max(),
            self.monochrome_sprites.iter().map(|p| p.order).max(),
            self.subpixel_sprites.iter().map(|p| p.order).max(),
            self.polychrome_sprites.iter().map(|p| p.order).max(),
            self.surfaces.iter().map(|p| p.order).max(),
            self.backdrops.iter().map(|p| p.order).max(),
        ]
        .into_iter()
        .flatten()
        .max()
        .map_or(0, |o| o + 1);
        self.shadows.extend(other.shadows.iter().map(|p| Shadow { order: p.order + base, ..*p }));
        self.quads.extend(other.quads.iter().map(|p| Quad { order: p.order + base, ..*p }));
        let paths = self.paths.len();
        self.paths.extend(other.paths.iter().enumerate().map(|(i, p)| {
            let mut p = p.clone();
            p.order += base;
            p.id = PathId(paths + i);
            p
        }));
        self.underlines.extend(other.underlines.iter().map(|p| Underline { order: p.order + base, ..*p }));
        self.monochrome_sprites.extend(other.monochrome_sprites.iter().map(|p| MonochromeSprite { order: p.order + base, ..p.clone() }));
        self.subpixel_sprites.extend(other.subpixel_sprites.iter().map(|p| SubpixelSprite { order: p.order + base, ..p.clone() }));
        self.polychrome_sprites.extend(other.polychrome_sprites.iter().map(|p| PolychromeSprite { order: p.order + base, ..p.clone() }));
        self.surfaces.extend(other.surfaces.iter().map(|p| PaintSurface { order: p.order + base, ..p.clone() }));
        self.backdrops.extend(other.backdrops.iter().map(|p| Backdrop { order: p.order + base, ..p.clone() }));
    }
}

#[cfg(test)]
mod inset_shadow_tests {
    use super::*;

    fn rect(x: f32, width: f32) -> Bounds<ScaledPixels> {
        Bounds { origin: point(ScaledPixels(x), ScaledPixels(0.)), size: crate::size(ScaledPixels(width), ScaledPixels(8.)) }
    }

    #[test]
    fn an_inset_shadow_stays_over_its_element_when_its_hole_leaves_it() {
        // The hole beside the element, then outside the clip altogether.
        for (clip, hole) in [(rect(0., 300.), rect(0., 100.)), (rect(100., 100.), rect(0., 100.))] {
            let mask = ContentMask { bounds: clip, ..Default::default() };
            let mut scene = Scene::default();
            scene.insert_primitive(Quad { bounds: rect(100., 100.), content_mask: mask, ..Default::default() });
            scene.insert_primitive(Shadow {
                order: 0,
                blur_radius: ScaledPixels(0.),
                bounds: hole,
                corner_radii: Default::default(),
                content_mask: mask,
                color: Default::default(),
                element_bounds: rect(100., 100.),
                element_corner_radii: Default::default(),
                inset: 1,
                pad: 0,
            });
            assert_eq!(scene.shadows.len(), 1);
            assert!(scene.shadows[0].order > scene.quads[0].order);
        }
    }
}
