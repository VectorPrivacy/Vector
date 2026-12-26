//! COLRv1 color glyphs (Android 13+ and some Linux emoji fonts), which swash cannot draw.

use skrifa::{
    FontRef, GlyphId, MetadataProvider,
    color::{Brush, ColorGlyphFormat, ColorPainter, ColorStop, CompositeMode, Extend, Transform as ColrTransform},
    instance::{LocationRef, Size},
    outline::{DrawSettings, OutlinePen},
    raw::{TableProvider, types::BoundingBox},
};
use swash::scale::image::{Content, Image};
use swash::zeno::Placement;
use tiny_skia::{
    BlendMode, Color, FillRule, GradientStop, LinearGradient, Mask, Paint, Path, PathBuilder, Pixmap, PixmapPaint,
    Point, RadialGradient, Rect, Shader, SpreadMode, SweepGradient, Transform,
};

/// The largest side drawn, so a hostile font or size cannot ask for an absurd canvas.
const MAX_SIDE: f32 = 1024.;

/// `glyph` at `ppem` pixels per em as straight-alpha RGBA, or `None` when the font has no
/// COLRv1 paint for it or the font is too broken to draw.
pub(crate) fn render(data: &[u8], index: u32, glyph: u16, ppem: f32, offset: (f32, f32)) -> Option<Image> {
    // The font parser can index past a corrupt glyph; a blank emoji beats a crash.
    std::panic::catch_unwind(|| draw(data, index, glyph, ppem, offset)).ok().flatten()
}

fn draw(data: &[u8], index: u32, glyph: u16, ppem: f32, offset: (f32, f32)) -> Option<Image> {
    let font = FontRef::from_index(data, index).ok()?;
    let color = font.color_glyphs().get_with_format(GlyphId::from(glyph), ColorGlyphFormat::ColrV1)?;
    let upem = f32::from(font.head().ok()?.units_per_em());
    let scale = ppem / upem;
    let bounds = color
        .bounding_box(LocationRef::default(), Size::unscaled())
        .unwrap_or(BoundingBox { x_min: 0., y_min: -upem * 0.25, x_max: upem * 1.25, y_max: upem });

    let left = (bounds.x_min * scale + offset.0).floor();
    let top = (bounds.y_max * scale - offset.1).ceil();
    let width = (bounds.x_max * scale + offset.0).ceil() - left;
    let height = top - (bounds.y_min * scale - offset.1).floor();
    if !(width >= 1. && height >= 1. && width <= MAX_SIDE && height <= MAX_SIDE) {
        return None;
    }

    // Font units point up, pixels down.
    let base = Transform::from_row(scale, 0., 0., -scale, offset.0 - left, top + offset.1);
    let mut painter = Painter {
        font: &font,
        palette: palette(&font),
        width: width as u32,
        height: height as u32,
        transforms: vec![base],
        clips: Vec::new(),
        layers: vec![(Pixmap::new(width as u32, height as u32)?, BlendMode::SourceOver)],
    };
    color.paint(LocationRef::default(), &mut painter).ok()?;

    let (canvas, _) = painter.layers.swap_remove(0);
    let mut image = Image::new();
    image.content = Content::Color;
    image.placement = Placement { left: left as i32, top: top as i32, width: width as u32, height: height as u32 };
    image.data = canvas
        .pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect();
    Some(image)
}

fn palette(font: &FontRef<'_>) -> Vec<[u8; 4]> {
    font.color_palettes()
        .get(0)
        .map(|p| p.colors().iter().map(|c| [c.red, c.green, c.blue, c.alpha]).collect())
        .unwrap_or_default()
}

struct Painter<'a> {
    font: &'a FontRef<'a>,
    palette: Vec<[u8; 4]>,
    width: u32,
    height: u32,
    transforms: Vec<Transform>,
    clips: Vec<Mask>,
    layers: Vec<(Pixmap, BlendMode)>,
}

impl Painter<'_> {
    fn transform(&self) -> Transform {
        *self.transforms.last().expect("base transform")
    }

    fn color(&self, index: u16, alpha: f32) -> Color {
        // 0xFFFF asks for the text's colour, which a cached picture has none of.
        let [r, g, b, a] = self.palette.get(usize::from(index)).copied().unwrap_or([0, 0, 0, 255]);
        let alpha = (f32::from(a) / 255. * alpha).clamp(0., 1.);
        Color::from_rgba8(r, g, b, (alpha * 255.).round() as u8)
    }

    fn clip(&mut self, path: Option<Path>) {
        let mut mask = match self.clips.last() {
            Some(parent) => parent.clone(),
            None => {
                let Some(mut full) = Mask::new(self.width, self.height) else { return };
                full.data_mut().fill(255);
                full
            }
        };
        match path {
            Some(path) => mask.intersect_path(&path, FillRule::Winding, true, self.transform()),
            None => mask.clear(),
        }
        self.clips.push(mask);
    }

    fn shader(&self, brush: &Brush<'_>) -> Option<Shader<'static>> {
        let spread = |extend: &Extend| match extend {
            Extend::Repeat => SpreadMode::Repeat,
            Extend::Reflect => SpreadMode::Reflect,
            _ => SpreadMode::Pad,
        };
        let stops = |stops: &[ColorStop]| -> Vec<GradientStop> {
            stops.iter().map(|s| GradientStop::new(s.offset, self.color(s.palette_index, s.alpha))).collect()
        };
        let transform = self.transform();
        match *brush {
            Brush::Solid { palette_index, alpha } => Some(Shader::SolidColor(self.color(palette_index, alpha))),
            Brush::LinearGradient { p0, p1, color_stops, ref extend } => LinearGradient::new(
                Point::from_xy(p0.x, p0.y),
                Point::from_xy(p1.x, p1.y),
                stops(color_stops),
                spread(extend),
                transform,
            ),
            Brush::RadialGradient { c0, r0, c1, r1, color_stops, ref extend } => RadialGradient::new(
                Point::from_xy(c0.x, c0.y),
                r0.max(0.),
                Point::from_xy(c1.x, c1.y),
                r1.max(0.),
                stops(color_stops),
                spread(extend),
                transform,
            ),
            // The angles arrive clockwise; in the font's y-up space they run the other way.
            Brush::SweepGradient { c0, start_angle, end_angle, color_stops, ref extend } => {
                let mut reversed = stops(color_stops);
                reversed.reverse();
                for (stop, source) in reversed.iter_mut().zip(color_stops.iter().rev()) {
                    *stop = GradientStop::new(1. - source.offset, self.color(source.palette_index, source.alpha));
                }
                SweepGradient::new(
                    Point::from_xy(c0.x, c0.y),
                    360. - end_angle,
                    360. - start_angle,
                    reversed,
                    spread(extend),
                    transform,
                )
            }
        }
    }
}

struct Outline(PathBuilder);

impl OutlinePen for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to(x, y);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to(x, y);
    }
    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        self.0.quad_to(cx, cy, x, y);
    }
    fn curve_to(&mut self, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) {
        self.0.cubic_to(ax, ay, bx, by, x, y);
    }
    fn close(&mut self) {
        self.0.close();
    }
}

impl ColorPainter for Painter<'_> {
    fn push_transform(&mut self, t: ColrTransform) {
        let next = self.transform().pre_concat(Transform::from_row(t.xx, t.yx, t.xy, t.yy, t.dx, t.dy));
        self.transforms.push(next);
    }

    fn pop_transform(&mut self) {
        if self.transforms.len() > 1 {
            self.transforms.pop();
        }
    }

    fn push_clip_glyph(&mut self, glyph: GlyphId) {
        let mut pen = Outline(PathBuilder::new());
        let drawn = self.font.outline_glyphs().get(glyph).is_some_and(|outline| {
            outline.draw(DrawSettings::unhinted(Size::unscaled(), LocationRef::default()), &mut pen).is_ok()
        });
        self.clip(drawn.then(|| pen.0.finish()).flatten());
    }

    fn push_clip_box(&mut self, b: BoundingBox<f32>) {
        self.clip(Rect::from_ltrb(b.x_min, b.y_min, b.x_max, b.y_max).map(PathBuilder::from_rect));
    }

    fn pop_clip(&mut self) {
        self.clips.pop();
    }

    fn fill(&mut self, brush: Brush<'_>) {
        let Some(shader) = self.shader(&brush) else { return };
        let Some(all) = Rect::from_xywh(0., 0., self.width as f32, self.height as f32) else { return };
        let paint = Paint { shader, anti_alias: false, ..Paint::default() };
        if let Some((canvas, _)) = self.layers.last_mut() {
            canvas.fill_rect(all, &paint, Transform::identity(), self.clips.last());
        }
    }

    fn push_layer(&mut self, mode: CompositeMode) {
        if let Some(layer) = Pixmap::new(self.width, self.height) {
            self.layers.push((layer, blend(mode)));
        }
    }

    fn pop_layer(&mut self) {
        if self.layers.len() < 2 {
            return;
        }
        let Some((layer, blend_mode)) = self.layers.pop() else { return };
        if let Some((below, _)) = self.layers.last_mut() {
            let paint = PixmapPaint { blend_mode, ..PixmapPaint::default() };
            below.draw_pixmap(0, 0, layer.as_ref(), &paint, Transform::identity(), None);
        }
    }
}

fn blend(mode: CompositeMode) -> BlendMode {
    match mode {
        CompositeMode::Clear => BlendMode::Clear,
        CompositeMode::Src => BlendMode::Source,
        CompositeMode::Dest => BlendMode::Destination,
        CompositeMode::DestOver => BlendMode::DestinationOver,
        CompositeMode::SrcIn => BlendMode::SourceIn,
        CompositeMode::DestIn => BlendMode::DestinationIn,
        CompositeMode::SrcOut => BlendMode::SourceOut,
        CompositeMode::DestOut => BlendMode::DestinationOut,
        CompositeMode::SrcAtop => BlendMode::SourceAtop,
        CompositeMode::DestAtop => BlendMode::DestinationAtop,
        CompositeMode::Xor => BlendMode::Xor,
        CompositeMode::Plus => BlendMode::Plus,
        CompositeMode::Screen => BlendMode::Screen,
        CompositeMode::Overlay => BlendMode::Overlay,
        CompositeMode::Darken => BlendMode::Darken,
        CompositeMode::Lighten => BlendMode::Lighten,
        CompositeMode::ColorDodge => BlendMode::ColorDodge,
        CompositeMode::ColorBurn => BlendMode::ColorBurn,
        CompositeMode::HardLight => BlendMode::HardLight,
        CompositeMode::SoftLight => BlendMode::SoftLight,
        CompositeMode::Difference => BlendMode::Difference,
        CompositeMode::Exclusion => BlendMode::Exclusion,
        CompositeMode::Multiply => BlendMode::Multiply,
        CompositeMode::HslHue => BlendMode::Hue,
        CompositeMode::HslSaturation => BlendMode::Saturation,
        CompositeMode::HslColor => BlendMode::Color,
        CompositeMode::HslLuminosity => BlendMode::Luminosity,
        _ => BlendMode::SourceOver,
    }
}
