//! What a frame changes against the one before it: each primitive's fingerprint in draw order,
//! compared with the last frame's, so a redraw can be limited to the part that differs.

use std::collections::VecDeque;
use std::hash::{Hash, Hasher};

use gpui::{AtlasTextureId, Bounds, PrimitiveBatch, ScaledPixels, Scene, TileId, TransformationMatrix};

/// Whether to redraw only what changed: by default where a CPU rasterizes, which pays for
/// every pixel drawn, as a GPU mostly doesn't. `GPUI_DAMAGE` (Android: `debug.vector.damage`)
/// 1 or 0 overrides it.
pub fn wanted(adapter: &wgpu::Adapter) -> bool {
    match setting() {
        "1" => true,
        "0" => false,
        _ => adapter.get_info().device_type == wgpu::DeviceType::Cpu,
    }
}

/// Whether the override turns damage off: for a user of it that gains on any device.
pub fn refused() -> bool {
    setting() == "0"
}

fn setting() -> &'static str {
    static SET: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let set = SET.get_or_init(|| {
        #[cfg(target_os = "android")]
        let set = crate::wgpu_context::android_property(c"debug.vector.damage");
        #[cfg(not(target_os = "android"))]
        let set = std::env::var("GPUI_DAMAGE").unwrap_or_default();
        set
    });
    set
}

/// What, besides the scene, decides every pixel of a frame.
pub fn key(format: wgpu::TextureFormat, premultiplied: bool, clear: wgpu::Color) -> u64 {
    let mut h = collections::FxHasher::default();
    format.hash(&mut h);
    premultiplied.hash(&mut h);
    for c in [clear.r, clear.g, clear.b, clear.a] {
        c.to_bits().hash(&mut h);
    }
    h.finish()
}

/// Fills the scissor with the blend constant: a clear that, unlike a pass's, keeps to it.
pub fn clear_pipeline(device: &wgpu::Device, format: wgpu::TextureFormat) -> wgpu::RenderPipeline {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("clear"),
        source: wgpu::ShaderSource::Wgsl(include_str!("clear.wgsl").into()),
    });
    let replace = wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::Constant,
        dst_factor: wgpu::BlendFactor::Zero,
        operation: wgpu::BlendOperation::Add,
    };
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("clear"),
        layout: None,
        vertex: wgpu::VertexState { module: &module, entry_point: Some("vs_clear"), compilation_options: Default::default(), buffers: &[] },
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs_clear"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: Some(wgpu::BlendState { color: replace, alpha: replace }),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    })
}

/// Frames whose damage is remembered: a buffer drawn longer ago than this is drawn whole.
const HISTORY: usize = 6;

/// Device pixels a primitive may reach past its bounds through antialiasing.
const FRINGE: f32 = 2.;

/// A device-pixel rectangle: x, y, width, height.
pub type Rect = [u32; 4];

/// Separate rectangles a frame is redrawn in at most: each costs a pass over the scene's draws.
pub const MAX_RECTS: usize = 4;

/// Past this share of the frame, drawing it whole costs about the same.
const MOSTLY: f64 = 0.6;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Region {
    /// Nothing differs from the frame before.
    Nothing,
    /// One to [`MAX_RECTS`] rectangles, apart.
    Rects(Vec<Rect>),
    All,
}

impl Region {
    fn union(&self, other: &Region) -> Region {
        match (self, other) {
            (Region::All, _) | (_, Region::All) => Region::All,
            (Region::Nothing, r) | (r, Region::Nothing) => r.clone(),
            (Region::Rects(a), Region::Rects(b)) => {
                let mut boxes = Boxes::default();
                for r in a.iter().chain(b) {
                    boxes.add([r[0] as f32, r[1] as f32, (r[0] + r[2]) as f32, (r[1] + r[3]) as f32]);
                }
                boxes.region(None)
            }
        }
    }
}

/// Up to [`MAX_RECTS`] boxes covering whatever is added, as `[x0, y0, x1, y1]`.
#[derive(Default)]
struct Boxes(Vec<[f32; 4]>);

impl Boxes {
    fn add(&mut self, r: [f32; 4]) {
        if r[2] <= r[0] || r[3] <= r[1] {
            return;
        }
        let grown = |b: &[f32; 4]| {
            let u = join(*b, r);
            area(u) - area(*b)
        };
        if let Some(b) = self.0.iter_mut().find(|b| touches(**b, r)) {
            *b = join(*b, r);
        } else if self.0.len() < MAX_RECTS {
            self.0.push(r);
        } else {
            let at = (0..self.0.len()).min_by(|&i, &j| grown(&self.0[i]).total_cmp(&grown(&self.0[j]))).unwrap_or(0);
            self.0[at] = join(self.0[at], r);
        }
        // A box that grew may now meet another.
        let mut i = 0;
        while i < self.0.len() {
            match (i + 1..self.0.len()).find(|&j| touches(self.0[i], self.0[j])) {
                Some(j) => {
                    let other = self.0.swap_remove(j);
                    self.0[i] = join(self.0[i], other);
                    i = 0;
                }
                None => i += 1,
            }
        }
    }

    fn mostly(&self, (w, h): (u32, u32)) -> bool {
        let (w, h) = (w as f32, h as f32);
        let within = |b: &[f32; 4]| [b[0].clamp(0., w), b[1].clamp(0., h), b[2].clamp(0., w), b[3].clamp(0., h)];
        self.0.iter().map(|b| area(within(b)) as f64).sum::<f64>() >= MOSTLY * w as f64 * h as f64
    }

    /// The boxes in whole device pixels within `size`, grown by `fringe` first when given.
    fn region(self, clip: Option<((u32, u32), f32)>) -> Region {
        let mut rects = Vec::new();
        let mut drawn = 0.;
        for b in self.0 {
            let (x0, y0, x1, y1) = match clip {
                Some(((w, h), fringe)) => (
                    (b[0] - fringe).floor().clamp(0., w as f32),
                    (b[1] - fringe).floor().clamp(0., h as f32),
                    (b[2] + fringe).ceil().clamp(0., w as f32),
                    (b[3] + fringe).ceil().clamp(0., h as f32),
                ),
                None => (b[0], b[1], b[2], b[3]),
            };
            if x1 > x0 && y1 > y0 {
                drawn += ((x1 - x0) * (y1 - y0)) as f64;
                rects.push([x0 as u32, y0 as u32, (x1 - x0) as u32, (y1 - y0) as u32]);
            }
        }
        if let Some(((w, h), _)) = clip
            && drawn >= MOSTLY * w as f64 * h as f64
        {
            return Region::All;
        }
        if rects.is_empty() { Region::Nothing } else { Region::Rects(rects) }
    }
}

fn area(b: [f32; 4]) -> f32 {
    (b[2] - b[0]) * (b[3] - b[1])
}

fn join(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}

fn touches(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] <= b[2] && b[0] <= a[2] && a[1] <= b[3] && b[1] <= a[3]
}

/// Tiles of the atlas written since a frame: a sprite on one shows new pixels under the same
/// fingerprint, as tiles are reused once freed.
pub trait Writes {
    /// The tiles written after `since` (a value this returned before), and the value to pass
    /// next time; `None` when the writes since are no longer known.
    fn writes_since(&self, since: u64) -> (Option<Vec<(AtlasTextureId, TileId)>>, u64);
}

#[derive(Default)]
pub struct Damage {
    last: Vec<(u64, [f32; 4])>,
    next: Vec<(u64, [f32; 4])>,
    /// Each frame's damage against the one before, newest first.
    history: VecDeque<Region>,
    size: (u32, u32),
    key: u64,
    atlas_seen: Option<u64>,
    special: bool,
    tally: Tally,
}

/// Frames drawn whole, in part and not at all, and the share of pixels drawn, logged every
/// few seconds while frames come.
#[derive(Default)]
struct Tally {
    since: Option<web_time::Instant>,
    all: u32,
    part: u32,
    none: u32,
    drawn: f64,
}

impl Tally {
    fn count(&mut self, region: &Region, size: (u32, u32)) {
        let since = *self.since.get_or_insert_with(web_time::Instant::now);
        let whole = (size.0 as f64 * size.1 as f64).max(1.);
        match region {
            Region::All => {
                self.all += 1;
                self.drawn += 1.;
            }
            Region::Rects(rects) => {
                self.part += 1;
                self.drawn += rects.iter().map(|r| r[2] as f64 * r[3] as f64).sum::<f64>() / whole;
            }
            Region::Nothing => self.none += 1,
        }
        if since.elapsed() >= std::time::Duration::from_secs(2) {
            let frames = self.all + self.part + self.none;
            log::info!(
                "damage: {frames} frames, {} whole, {} in part, {} unchanged; {:.1}% of their pixels drawn",
                self.all,
                self.part,
                self.none,
                100. * self.drawn / frames as f64
            );
            *self = Tally::default();
        }
    }
}

impl Damage {
    /// Compares `scene` with the last frame given and remembers its damage. `key` covers what
    /// else changes every pixel (clear color, format, scale): a new one damages all.
    pub fn frame(&mut self, scene: &Scene, size: (u32, u32), key: u64, atlas: &dyn Writes) -> Region {
        // Blurs and surfaces show what lies around or under them: a frame with any, and the
        // one after, is drawn whole.
        let special = !scene.backdrops.is_empty() || !scene.surfaces.is_empty();
        let mut all = size != self.size || key != self.key || special || self.special;
        self.special = special;
        self.size = size;
        self.key = key;
        let written = match self.atlas_seen {
            Some(since) => {
                let (written, now) = atlas.writes_since(since);
                self.atlas_seen = Some(now);
                written
            }
            None => {
                self.atlas_seen = Some(atlas.writes_since(u64::MAX).1);
                None
            }
        };
        let written = written.unwrap_or_else(|| {
            all = true;
            Vec::new()
        });
        self.next.clear();
        fingerprint(scene, &written, &mut self.next);
        let region = if all { Region::All } else { diff(&self.last, &self.next, size) };
        std::mem::swap(&mut self.last, &mut self.next);
        self.history.push_front(region.clone());
        self.history.truncate(HISTORY);
        region
    }

    /// What a buffer last drawn `age` frames ago (1: the frame before) must redraw to show the
    /// latest frame given.
    pub fn since(&mut self, age: Option<usize>) -> Region {
        let region = self.redraw(age);
        self.tally.count(&region, self.size);
        region
    }

    /// What the canvas, drawn every frame, redraws: the latest frame's damage.
    pub fn latest(&mut self) -> Region {
        self.since(Some(1))
    }

    fn redraw(&self, age: Option<usize>) -> Region {
        match age {
            Some(age) if age >= 1 && age <= self.history.len() => {
                self.history.iter().take(age).fold(Region::Nothing, |acc, r| acc.union(r))
            }
            _ => Region::All,
        }
    }

    /// Forgets everything: the next frame damages all.
    pub fn reset(&mut self) {
        self.last.clear();
        self.history.clear();
        self.size = (0, 0);
    }
}

/// How far ahead in the last frame a primitive is looked for before it counts as new.
const LOOKAHEAD: usize = 64;

/// The primitives of either frame outside a common subsequence of the two, in draw order.
/// A pixel none of them covers is covered by the same primitives, in the same order, in
/// both frames, so it is unchanged.
fn diff(old: &[(u64, [f32; 4])], new: &[(u64, [f32; 4])], size: (u32, u32)) -> Region {
    let prefix = old.iter().zip(new).take_while(|(a, b)| a.0 == b.0).count();
    let rest = old.len().min(new.len()) - prefix;
    let suffix = old.iter().rev().zip(new.iter().rev()).take(rest).take_while(|(a, b)| a.0 == b.0).count();
    let (old, new) = (&old[prefix..old.len() - suffix], &new[prefix..new.len() - suffix]);
    let mut boxes = Boxes::default();
    let mut j = 0;
    for (i, n) in new.iter().enumerate() {
        // The boxes only grow: a scroll's first rows already say the frame is drawn whole.
        if i % 64 == 63 && boxes.mostly(size) {
            return Region::All;
        }
        match old[j..].iter().take(LOOKAHEAD).position(|o| o.0 == n.0) {
            Some(skip) => {
                for o in &old[j..j + skip] {
                    boxes.add(o.1);
                }
                j += skip + 1;
            }
            None => boxes.add(n.1),
        }
    }
    for o in &old[j..] {
        boxes.add(o.1);
    }
    boxes.region(Some((size, FRINGE)))
}

fn rect(bounds: Bounds<ScaledPixels>, mask: Bounds<ScaledPixels>, grow: f32) -> [f32; 4] {
    let (bx0, by0) = (bounds.origin.x.0 - grow, bounds.origin.y.0 - grow);
    let (bx1, by1) = (bx0 + bounds.size.width.0 + 2. * grow, by0 + bounds.size.height.0 + 2. * grow);
    let (mx0, my0) = (mask.origin.x.0, mask.origin.y.0);
    let (mx1, my1) = (mx0 + mask.size.width.0, my0 + mask.size.height.0);
    [bx0.max(mx0), by0.max(my0), bx1.min(mx1).max(bx0.max(mx0)), by1.min(my1).max(by0.max(my0))]
}

/// The bytes of a primitive past its draw order, which is its first field.
fn body<T: Copy>(p: &T) -> &[u8] {
    // SAFETY: the primitives are `repr(C)` with a 4-byte draw order first, read as bytes the
    // way their instance data is uploaded.
    unsafe { &std::slice::from_raw_parts((p as *const T).cast::<u8>(), size_of::<T>())[4..] }
}

fn hash(kind: u8, bytes: &[u8], variant: u64) -> u64 {
    let mut h = collections::FxHasher::default();
    kind.hash(&mut h);
    bytes.hash(&mut h);
    variant.hash(&mut h);
    h.finish()
}

/// A primitive drawn through projection `slot`: where it lands on screen, and its fingerprint
/// changed by the projection, so a moved plane damages where it was and where it is.
fn projected(scene: &Scene, slot: u32, (h, r): (u64, [f32; 4])) -> (u64, [f32; 4]) {
    let Some(p) = (slot as usize).checked_sub(1).and_then(|i| scene.projections.get(i)) else { return (h, r) };
    let mut hasher = collections::FxHasher::default();
    for v in p.rows.as_flattened() {
        v.to_bits().hash(&mut hasher);
    }
    let flat = Bounds {
        origin: gpui::point(ScaledPixels(r[0]), ScaledPixels(r[1])),
        size: gpui::size(ScaledPixels(r[2] - r[0]), ScaledPixels(r[3] - r[1])),
    };
    let b = p.bounds(flat);
    let (x0, y0) = (b.origin.x.0 - 1., b.origin.y.0 - 1.);
    (h ^ hasher.finish().rotate_left(7), [x0, y0, x0 + b.size.width.0 + 2., y0 + b.size.height.0 + 2.])
}

fn fingerprint(scene: &Scene, written: &[(AtlasTextureId, TileId)], out: &mut Vec<(u64, [f32; 4])>) {
    // A rewritten tile shows new pixels: its sprites never match the last frame's.
    let variant = |texture: AtlasTextureId, tile: TileId| -> u64 {
        if written.iter().any(|w| *w == (texture, tile)) { fresh_variant() } else { 0 }
    };
    for batch in scene.batches() {
        match batch {
            PrimitiveBatch::Quads(range) => {
                for q in &scene.quads[range] {
                    out.push(projected(scene, q.background.projection(), (hash(0, body(q), 0), rect(q.bounds, q.content_mask.bounds, 0.))));
                }
            }
            PrimitiveBatch::Shadows(range) => {
                for s in &scene.shadows[range] {
                    out.push((hash(1, body(s), 0), rect(s.bounds, s.content_mask.bounds, 3. * s.blur_radius.0)));
                }
            }
            PrimitiveBatch::Underlines(range) => {
                for u in &scene.underlines[range] {
                    // Wavy lines reach past their bounds by their thickness.
                    out.push((hash(2, body(u), 0), rect(u.bounds, u.content_mask.bounds, u.thickness.0 * 2.)));
                }
            }
            PrimitiveBatch::MonochromeSprites { range, .. } => {
                for s in &scene.monochrome_sprites[range] {
                    let at = if s.transformation == TransformationMatrix::unit() { s.bounds } else { s.content_mask.bounds };
                    out.push(projected(scene, s.pad, (hash(3, body(s), variant(s.tile.texture_id, s.tile.tile_id)), rect(at, s.content_mask.bounds, 0.))));
                }
            }
            PrimitiveBatch::SubpixelSprites { range, .. } => {
                for s in &scene.subpixel_sprites[range] {
                    let at = if s.transformation == TransformationMatrix::unit() { s.bounds } else { s.content_mask.bounds };
                    out.push(projected(scene, s.pad, (hash(4, body(s), variant(s.tile.texture_id, s.tile.tile_id)), rect(at, s.content_mask.bounds, 0.))));
                }
            }
            PrimitiveBatch::PolychromeSprites { range, .. } => {
                for s in &scene.polychrome_sprites[range] {
                    let at = rect(s.bounds, s.content_mask.bounds, 0.);
                    if s.hole != 0 {
                        // A hole shows its shape alone, whatever the tile holds.
                        let b = body(s);
                        let tile = std::mem::offset_of!(gpui::PolychromeSprite, tile) - 4;
                        let (head, rest) = b.split_at(tile);
                        let tail = &rest[size_of::<gpui::AtlasTile>()..];
                        out.push((hash(7, head, 0) ^ hash(8, tail, 0).rotate_left(1), at));
                        continue;
                    }
                    out.push(projected(scene, s.grayscale.projection(), (hash(5, body(s), variant(s.tile.texture_id, s.tile.tile_id)), at)));
                }
            }
            PrimitiveBatch::Paths(range) => {
                for p in &scene.paths[range] {
                    let mut h = collections::FxHasher::default();
                    6u8.hash(&mut h);
                    for v in p.vertices.iter() {
                        for f in [v.xy_position.x.0, v.xy_position.y.0, v.st_position.x, v.st_position.y] {
                            f.to_bits().hash(&mut h);
                        }
                    }
                    format!("{:?}{:?}{:?}", p.color, p.bounds, p.content_mask).hash(&mut h);
                    out.push((h.finish(), rect(p.bounds, p.content_mask.bounds, 0.)));
                }
            }
            PrimitiveBatch::Surfaces(_) | PrimitiveBatch::Backdrops(_) => {}
        }
    }
}

/// A value no fingerprint of the last frame holds.
fn fresh_variant() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: (u32, u32) = (1000, 800);

    fn r(x0: f32, y0: f32, x1: f32, y1: f32) -> [f32; 4] {
        [x0, y0, x1, y1]
    }

    #[test]
    fn identical_frames_damage_nothing() {
        let a = vec![(1, r(0., 0., 1000., 800.)), (2, r(10., 10., 20., 20.))];
        assert_eq!(diff(&a, &a, SIZE), Region::Nothing);
    }

    #[test]
    fn a_changed_primitive_damages_its_old_and_new_bounds() {
        let a = vec![(1, r(0., 0., 1000., 800.)), (2, r(100., 100., 120., 120.)), (3, r(500., 500., 600., 600.))];
        let b = vec![(1, r(0., 0., 1000., 800.)), (4, r(110., 100., 130., 120.)), (3, r(500., 500., 600., 600.))];
        assert_eq!(diff(&a, &b, SIZE), Region::Rects(vec![[98, 98, 34, 24]]));
    }

    #[test]
    fn an_insertion_damages_only_what_it_shifts() {
        let a = vec![(1, r(0., 0., 1000., 800.)), (3, r(500., 500., 600., 600.))];
        let b = vec![(1, r(0., 0., 1000., 800.)), (2, r(10., 10., 20., 20.)), (3, r(500., 500., 600., 600.))];
        assert_eq!(diff(&a, &b, SIZE), Region::Rects(vec![[8, 8, 14, 14]]));
    }

    #[test]
    fn a_swap_in_draw_order_damages_both() {
        let a = vec![(1, r(0., 0., 1000., 800.)), (2, r(10., 10., 20., 20.)), (3, r(15., 15., 30., 30.))];
        let b = vec![(1, r(0., 0., 1000., 800.)), (3, r(15., 15., 30., 30.)), (2, r(10., 10., 20., 20.))];
        // The one that moved up in draw order is redrawn with everything under it.
        assert_eq!(diff(&a, &b, SIZE), Region::Rects(vec![[8, 8, 14, 14]]));
    }

    #[test]
    fn damage_reaching_every_edge_is_all() {
        let a = vec![(1, r(0., 0., 1000., 800.))];
        let b = vec![(2, r(0., 0., 1000., 800.))];
        assert_eq!(diff(&a, &b, SIZE), Region::All);
    }

    #[test]
    fn a_buffer_redraws_the_damage_of_every_frame_since_it_was_drawn() {
        let mut d = Damage::default();
        for region in [Region::All, Region::Rects(vec![[0, 0, 10, 10]]), Region::Nothing, Region::Rects(vec![[5, 5, 10, 10]])] {
            d.history.push_front(region);
        }
        assert_eq!(d.since(Some(1)), Region::Rects(vec![[5, 5, 10, 10]]));
        assert_eq!(d.since(Some(2)), Region::Rects(vec![[5, 5, 10, 10]]));
        assert_eq!(d.since(Some(3)), Region::Rects(vec![[0, 0, 15, 15]]));
        assert_eq!(d.since(Some(4)), Region::All);
        assert_eq!(d.since(Some(9)), Region::All);
        assert_eq!(d.since(None), Region::All);
        assert_eq!(d.since(Some(0)), Region::All);
    }

    #[test]
    fn changes_apart_are_redrawn_apart_and_what_lies_between_is_not() {
        let between = (9, r(0., 200., 1000., 600.));
        let a = vec![(1, r(0., 0., 1000., 800.)), (2, r(10., 10., 20., 20.)), between, (3, r(900., 700., 950., 750.))];
        let b = vec![(1, r(0., 0., 1000., 800.)), (4, r(10., 10., 20., 20.)), between, (5, r(900., 700., 950., 750.))];
        assert_eq!(diff(&a, &b, SIZE), Region::Rects(vec![[8, 8, 14, 14], [898, 698, 54, 54]]));
    }

    #[test]
    fn more_changes_than_rects_merge_where_it_costs_least() {
        let a: Vec<_> = (0..6).map(|i| (i, r(i as f32 * 100., 0., i as f32 * 100. + 10., 10.))).collect();
        let b: Vec<_> = (0..6).map(|i| (i + 10, r(i as f32 * 100., 0., i as f32 * 100. + 10., 10.))).collect();
        let Region::Rects(rects) = diff(&a, &b, SIZE) else { panic!() };
        assert!(rects.len() <= MAX_RECTS);
        for i in 0..6 {
            let x = i * 100 + 5;
            assert!(rects.iter().any(|q| q[0] <= x && x < q[0] + q[2] && q[1] <= 5 && 5 < q[1] + q[3]), "{x} uncovered");
        }
    }

    #[test]
    fn mostly_changed_is_all() {
        let a = vec![(1, r(0., 0., 1000., 700.))];
        let b = vec![(2, r(0., 0., 1000., 700.))];
        assert_eq!(diff(&a, &b, SIZE), Region::All);
    }

    struct Log(Option<Vec<(AtlasTextureId, TileId)>>, u64);

    impl Writes for Log {
        fn writes_since(&self, since: u64) -> (Option<Vec<(AtlasTextureId, TileId)>>, u64) {
            (if since == u64::MAX { None } else { self.0.clone() }, self.1)
        }
    }

    #[test]
    fn a_first_frame_and_lost_atlas_writes_damage_all() {
        let mut d = Damage::default();
        let scene = Scene::default();
        let none = Log(Some(Vec::new()), 0);
        assert_eq!(d.frame(&scene, SIZE, 1, &none), Region::All);
        assert_eq!(d.frame(&scene, SIZE, 1, &none), Region::Nothing);
        assert_eq!(d.frame(&scene, SIZE, 1, &Log(None, 5)), Region::All);
        assert_eq!(d.frame(&scene, SIZE, 1, &none), Region::Nothing);
        assert_eq!(d.frame(&scene, SIZE, 2, &none), Region::All);
        assert_eq!(d.frame(&scene, (10, 10), 2, &none), Region::All);
    }
}
