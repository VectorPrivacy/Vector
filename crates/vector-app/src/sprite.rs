//! Procedural loops as sprite strips: each steps its tile in the presented scene, so a pulse
//! or a beat costs no re-render of the window.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use gpui::RenderImage;

/// One strip per `name` and device scale, drawn once by `paint(t, buf, k)` for each frame
/// time `t` in `times`; a frame lasts until the next one's time, the last until `period`.
pub fn strip(
    name: &'static str,
    scale: f32,
    side: u32,
    times: &[f32],
    period: f32,
    paint: impl Fn(f32, &mut image::RgbaImage, f32),
) -> Arc<RenderImage> {
    // Per theme: a strip may be drawn in a theme colour.
    thread_local!(static STRIPS: RefCell<HashMap<(&'static str, u32, &'static str), Arc<RenderImage>>> = RefCell::default());
    let k = scale.ceil().max(1.) as u32;
    STRIPS.with(|s| {
        s.borrow_mut()
            .entry((name, k, crate::theme::theme()))
            .or_insert_with(|| {
                let frames = times.iter().enumerate().map(|(i, &t)| {
                    let mut buf = image::RgbaImage::new(side * k, side * k);
                    paint(t, &mut buf, k as f32);
                    let end = times.get(i + 1).copied().unwrap_or(period);
                    let ms = ((end - t) * 1000.).round().max(1.) as u32;
                    gpui::ImageFrame::compact(image::Frame::from_parts(crate::media::to_bgra(buf), 0, 0, image::Delay::from_numer_denom_ms(ms, 1)))
                });
                Arc::new(RenderImage::animation(frames.collect()))
            })
            .clone()
    })
}

/// Evenly spaced frame times over `span` seconds at `fps`.
pub fn times(span: f32, fps: f32) -> Vec<f32> {
    let n = (span * fps).round().max(1.) as usize;
    (0..n).map(|i| i as f32 * span / n as f32).collect()
}

/// A filled anti-aliased disc of straight-alpha `rgb` at `alpha`, in device pixels.
pub fn disc(buf: &mut image::RgbaImage, cx: f32, cy: f32, r: f32, rgb: u32, alpha: f32) {
    if alpha <= 0. || r <= 0. {
        return;
    }
    let [_, red, green, blue] = crate::theme::hex(rgb).to_be_bytes();
    let (x0, x1) = ((cx - r - 1.).max(0.) as u32, ((cx + r + 1.) as u32).min(buf.width()));
    let (y0, y1) = ((cy - r - 1.).max(0.) as u32, ((cy + r + 1.) as u32).min(buf.height()));
    for y in y0..y1 {
        for x in x0..x1 {
            let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
            let a = (r + 0.5 - d).clamp(0., 1.) * alpha;
            if a <= 0. {
                continue;
            }
            // Source over, straight alpha.
            let under = buf.get_pixel(x, y).0;
            let ua = under[3] as f32 / 255.;
            let out = a + ua * (1. - a);
            let mix = |s: u8, u: u8| ((s as f32 * a + u as f32 * ua * (1. - a)) / out).round() as u8;
            buf.put_pixel(x, y, image::Rgba([mix(red, under[0]), mix(green, under[1]), mix(blue, under[2]), (out * 255.).round() as u8]));
        }
    }
}

/// A disc of radius `r` blurred by a Gaussian of `sigma`, as a box-shadow paints one.
pub fn glow(buf: &mut image::RgbaImage, cx: f32, cy: f32, r: f32, sigma: f32, rgb: u32, alpha: f32) {
    let [_, red, green, blue] = crate::theme::hex(rgb).to_be_bytes();
    for y in 0..buf.height() {
        for x in 0..buf.width() {
            let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
            let a = alpha * 0.5 * erfc((d - r) / (sigma * std::f32::consts::SQRT_2));
            if a > 0.002 {
                buf.put_pixel(x, y, image::Rgba([red, green, blue, (a * 255.).round() as u8]));
            }
        }
    }
}

/// Scales every pixel's alpha, as `opacity` does to a whole element.
pub fn fade(buf: &mut image::RgbaImage, opacity: f32) {
    for px in buf.pixels_mut() {
        px.0[3] = (px.0[3] as f32 * opacity).round() as u8;
    }
}

fn erfc(x: f32) -> f32 {
    // Abramowitz and Stegun 7.1.26: within 1.5e-7, far below one alpha step.
    let t = 1. / (1. + 0.327_591_1 * x.abs());
    let poly = t * (0.254_829_6 + t * (-0.284_496_7 + t * (1.421_413_7 + t * (-1.453_152 + t * 1.061_405_4))));
    let e = poly * (-x * x).exp();
    if x >= 0. { e } else { 2. - e }
}

