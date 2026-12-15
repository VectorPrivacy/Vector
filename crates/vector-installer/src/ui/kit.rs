//! The installer's few building blocks, in the client's palette.

use std::time::{Duration, Instant};

use gpui::{
    BoxShadow, ElementId, FontWeight, Hsla, InteractiveElement, ParentElement, Rgba, SharedString, Styled,
    Window, div, point, prelude::*, px, svg,
};

pub const BG: u32 = 0x090909;
pub const CARD: u32 = 0x0e0e0e;
pub const LINE: u32 = 0x1f1f1f;
pub const LINE_SOFT: u32 = 0x171717;
pub const TEXT: u32 = 0xf6f6f6;
pub const MUTED: u32 = 0xb2b2b2;
pub const DIM: u32 = 0x8c8c8c;
pub const FAINT: u32 = 0x6f6f6f;
pub const ACCENT: u32 = 0x59fcb3;
pub const DANGER: u32 = 0xfc595c;
pub const HOVER: u32 = 0x1c1c1c;
pub const INK: u32 = 0x030303;

pub fn c(hex: u32) -> Hsla {
    gpui::rgb(hex).into()
}

/// `hex` at `alpha`.
pub fn ca(hex: u32, alpha: f32) -> Hsla {
    let mut col: Rgba = gpui::rgb(hex);
    col.a = alpha;
    col.into()
}

pub fn icon(path: &'static str, size: f32, color: Hsla) -> gpui::Svg {
    svg().path(path).size(px(size)).flex_none().text_color(color)
}

/// CSS `radial-gradient(circle, accent, transparent 65%)` at `alpha`: one small picture,
/// stretched, so a light costs a single textured quad. The strength is baked into the pixels
/// rather than left to element opacity, which not every renderer applies to pictures.
fn radial(alpha: f32) -> std::sync::Arc<gpui::RenderImage> {
    static CACHE: std::sync::Mutex<Vec<(u8, std::sync::Arc<gpui::RenderImage>)>> = std::sync::Mutex::new(Vec::new());
    let key = (alpha.clamp(0., 1.) * 255.).round() as u8;
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, image)) = cache.iter().find(|(k, _)| *k == key) {
        return image.clone();
    }
    const N: u32 = 96;
    let (r, g, b) = ((ACCENT >> 16) as u8, (ACCENT >> 8) as u8, ACCENT as u8);
    let mut px_buf = Vec::with_capacity((N * N * 4) as usize);
    for y in 0..N {
        for x in 0..N {
            let dx = (x as f32 + 0.5) / N as f32 * 2. - 1.;
            let dy = (y as f32 + 0.5) / N as f32 * 2. - 1.;
            let a = (1. - (dx * dx + dy * dy).sqrt() / 0.65).clamp(0., 1.) * key as f32;
            px_buf.extend_from_slice(&[b, g, r, a.round() as u8]);
        }
    }
    let buf = image::RgbaImage::from_raw(N, N, px_buf).expect("gradient size");
    let image = std::sync::Arc::new(gpui::RenderImage::new(smallvec::smallvec![image::Frame::new(buf)]));
    cache.push((key, image.clone()));
    image
}

/// Strength of every accent light, tuned on Windows, where they read brighter than on macOS.
pub const GLOW: f32 = 0.375;

/// A soft round light `size` across, centred on where it is placed, at `alpha` of the accent.
pub fn glow(size: f32, alpha: f32) -> gpui::Img {
    gpui::img(gpui::ImageSource::Render(radial(alpha * GLOW))).size(px(size)).ml(px(-size / 2.)).mt(px(-size / 2.))
}

/// The accent call to action.
pub fn primary(id: impl Into<ElementId>, label: impl Into<SharedString>, color: u32, glow: bool) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .px(px(30.))
        .py(px(12.))
        .rounded(px(11.))
        .bg(c(color))
        .text_color(c(INK))
        .text_size(px(14.))
        .font_weight(FontWeight::BOLD)
        .flex_none()
        .whitespace_nowrap()
        .cursor_pointer()
        .when(glow, |d| d.shadow(vec![BoxShadow { color: ca(color, 0.35 * GLOW), offset: point(px(0.), px(6.)), blur_radius: px(24.), spread_radius: px(0.), inset: false }]))
        .hover(move |s| s.bg(c(lighten(color))))
        .child(label.into())
}

fn lighten(hex: u32) -> u32 {
    let ch = |shift: u32| (((hex >> shift) & 0xff) + 0x18).min(0xff) << shift;
    ch(16) | ch(8) | ch(0)
}

/// A quiet text button.
pub fn ghost(id: impl Into<ElementId>, label: impl Into<SharedString>) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .px(px(12.))
        .py(px(10.))
        .rounded(px(8.))
        .text_size(px(13.))
        .text_color(c(MUTED))
        .flex_none()
        .whitespace_nowrap()
        .cursor_pointer()
        .hover(|s| s.bg(c(HOVER)).text_color(c(TEXT)))
        .child(label.into())
}

/// The on/off switch: `t` runs 0 (off) to 1 (on) so the knob can glide.
pub fn switch(t: f32) -> gpui::Div {
    let track = mix(0x2a2a2a, ACCENT, t);
    div()
        .w(px(34.))
        .h(px(18.))
        .flex_none()
        .rounded(px(9.))
        .bg(track)
        .relative()
        .child(div().absolute().top(px(2.)).left(px(2. + 16. * t)).size(px(14.)).rounded(px(7.)).bg(c(INK)))
}

/// `a` to `b` by `t`.
pub fn mix(a: u32, b: u32, t: f32) -> Hsla {
    let t = t.clamp(0., 1.);
    let ch = |shift: u32| {
        let x = ((a >> shift) & 0xff) as f32;
        let y = ((b >> shift) & 0xff) as f32;
        ((x + (y - x) * t).round() as u32) << shift
    };
    c(ch(16) | ch(8) | ch(0))
}

/// A card's surface.
pub fn card() -> gpui::Div {
    div().border_1().border_color(c(LINE)).rounded(px(14.)).bg(ca(CARD, 0.9))
}

/// A rounded square holding an icon.
pub fn badge(path: &'static str, size: f32, icon_size: f32, bg: Hsla, fg: Hsla) -> gpui::Div {
    div().size(px(size)).flex_none().rounded(px(10.)).bg(bg).flex().items_center().justify_center().child(icon(path, icon_size, fg))
}

pub fn title(text: impl Into<SharedString>, size: f32) -> gpui::Div {
    div().text_size(px(size)).line_height(px(size * 1.15)).font_weight(FontWeight::BOLD).text_color(c(TEXT)).child(text.into())
}

pub fn line(text: impl Into<SharedString>, size: f32, color: u32) -> gpui::Div {
    div().text_size(px(size)).line_height(px(size * 1.5)).text_color(c(color)).child(text.into())
}

/// A value easing from one place to another over `dur`.
#[derive(Clone, Copy)]
pub struct Tween {
    from: f32,
    to: f32,
    start: Instant,
    dur: Duration,
}

impl Tween {
    pub fn at(v: f32) -> Self {
        Self { from: v, to: v, start: Instant::now(), dur: Duration::ZERO }
    }

    /// Heads for `to` from wherever it is now.
    pub fn go(&mut self, to: f32, dur: Duration) {
        if (to - self.to).abs() < f32::EPSILON {
            return;
        }
        *self = Self { from: self.now(), to, start: Instant::now(), dur };
    }

    pub fn target(&self) -> f32 {
        self.to
    }

    pub fn now(&self) -> f32 {
        let t = if self.dur.is_zero() { 1. } else { (self.start.elapsed().as_secs_f32() / self.dur.as_secs_f32()).min(1.) };
        self.from + (self.to - self.from) * ease(t)
    }

    pub fn moving(&self) -> bool {
        self.start.elapsed() < self.dur
    }
}

/// CSS `cubic-bezier(.22,.8,.24,1)`, the mock's glide, closely enough: a quick start that settles.
pub fn ease(t: f32) -> f32 {
    1. - (1. - t).powi(4)
}

/// Draws again next frame while anything moves.
pub fn keep_moving(window: &mut Window, moving: bool) {
    if moving {
        window.request_animation_frame();
    }
}

