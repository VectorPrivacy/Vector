//! A whole-window shade: every colour painted is remapped onto another ground, so one set of
//! dark colours serves lighter greys and a light theme. Pictures and emoji keep their colours.

use crate::{Background, Hsla, Rgba};
use std::sync::atomic::{AtomicU32, Ordering};

/// The ground the colours are authored against, `#030303`.
const GROUND: f32 = 3. / 255.;
const OFF: u32 = u32::MAX;
static SHADE: AtomicU32 = AtomicU32::new(OFF);

/// Paint over `ground` (`0xrrggbb`) instead of near-black; `None` paints colours as written.
/// Redraw every window after a change.
pub fn set_shade(ground: Option<u32>) {
    SHADE.store(ground.map_or(OFF, |g| g & 0xff_ffff), Ordering::Relaxed);
}

/// The ground set by [`set_shade`].
pub fn shade_ground() -> Option<u32> {
    let g = SHADE.load(Ordering::Relaxed);
    (g != OFF).then_some(g)
}

/// `color` as it paints over the current ground.
#[inline]
pub fn shaded(color: Hsla) -> Hsla {
    match shade_ground() {
        None => color,
        Some(ground) => remap(color, ground),
    }
}

/// A shadow's colour: on a light ground the same black reads far heavier, so it is eased.
pub(crate) fn shaded_shadow(color: Hsla) -> Hsla {
    match shade_ground() {
        Some(ground) if light(ground) && color.l < 0.1 => Hsla { a: color.a * 0.18, ..color },
        _ => shaded(color),
    }
}

fn light(ground: u32) -> bool {
    luma(((ground >> 16) & 0xff) as f32, ((ground >> 8) & 0xff) as f32, (ground & 0xff) as f32) > 127.
}

/// A glyph's or icon's colour. Near-black ink only ever sits on an accent, so it stays as written.
/// Mint is unreadable as ink on paper, so there it is written in black; its fills stay mint.
pub(crate) fn shaded_ink(color: Hsla) -> Hsla {
    if shade_ground().is_none() {
        return color;
    }
    let Rgba { r, g, b, a } = color.into();
    if luma(r, g, b) < 0.14 {
        color
    } else if shade_ground().is_some_and(light) && brand(r, g, b) {
        Rgba { r: PAPER_INK, g: PAPER_INK, b: PAPER_INK, a }.into()
    } else {
        shaded(color)
    }
}

#[inline]
pub(crate) fn shaded_background(mut background: Background) -> Background {
    if let Some(ground) = shade_ground() {
        // Black over paper needs far less of itself: a faint one is a panel's fill, a strong one a scrim.
        let veil = |c: Hsla| {
            if light(ground) && c.l <= 0. && c.a < 1. { Hsla { a: c.a * if c.a < 0.45 { 0.25 } else { 0.55 }, ..c } } else { remap(c, ground) }
        };
        background.solid = veil(background.solid);
        for stop in &mut background.colors {
            stop.color = veil(stop.color);
        }
    }
    background
}

fn luma(r: f32, g: f32, b: f32) -> f32 {
    0.299 * r + 0.587 * g + 0.114 * b
}

/// Body text on paper.
const PAPER_INK: f32 = 0.12;

/// Lightest a coloured ink may be on paper: 4.5:1 against it, and against black ink on it.
const PAPER_ACCENT: f32 = 0.175;

/// A grey's lightness over `ground`. Surfaces step off the ground as they step off black; text
/// is pushed further from it than it was, so faint greys stay readable.
fn grey_on(y: f32, ground: f32) -> f32 {
    // Pitch black keeps its large surfaces unlit, for screens that save power on them.
    let (unlit, first) = if ground <= 0. { (0.055, 0.04) } else { (GROUND, ground + 0.055) };
    let curve = if ground < 0.5 {
        [
            (0., 0.),
            (unlit, ground),
            (0.09, first),
            (0.17, ground + 0.1),
            (0.3, (ground + 0.3).max(0.3)),
            (0.5, (ground + 0.47).clamp(0.5, 0.8)),
            (0.7, (ground + 0.6).clamp(0.7, 0.87)),
            (0.85, (ground + 0.75).clamp(0.85, 0.93)),
            (1., 1.),
        ]
    } else {
        // Ink and paper trade places.
        [
            (0., 1.),
            (GROUND, ground),
            (0.09, ground - 0.07),
            (0.17, ground - 0.13),
            (0.3, 0.52),
            (0.5, 0.36),
            (0.7, 0.27),
            (0.85, 0.2),
            (1., 0.12),
        ]
    };
    let at = curve.iter().position(|&(x, _)| x >= y).unwrap_or(curve.len() - 1).max(1);
    let ((x0, y0), (x1, y1)) = (curve[at - 1], curve[at]);
    y0 + (y1 - y0) * ((y - x0) / (x1 - x0))
}

fn linear(v: f32) -> f32 {
    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}

fn encoded(v: f32) -> f32 {
    if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1. / 2.4) - 0.055 }
}

/// A bright mint-to-green, Vector's own.
fn brand(r: f32, g: f32, b: f32) -> bool {
    let (high, low) = (r.max(g).max(b), r.min(g).min(b));
    if high != g || high < 0.55 || high - low < 0.3 {
        return false;
    }
    let turn = 120. + 60. * (b - r) / (high - low);
    (135. ..=170.).contains(&turn)
}

fn mixed(v: f32, y: f32, target: f32) -> f32 {
    if target >= y { v + (1. - v) * ((target - y) / (1. - y).max(1e-4)) } else { v * (target / y.max(1e-4)) }
}

fn remap(color: Hsla, ground: u32) -> Hsla {
    let Rgba { r, g, b, a } = color.into();
    let high = r.max(g).max(b);
    // Pure black is scrims, shadows and ink on an accent: all stay black. A clear colour is still
    // remapped: a gradient blends through its hue.
    if high < 0.5 / 255. {
        return color;
    }
    let y = luma(r, g, b);
    let channel = |shift: u32| ((ground >> shift) & 0xff) as f32 / 255.;
    let ground_y = luma(channel(16), channel(8), channel(0));
    // How much of a colour this is: greys and faint tints follow the ground, accents stand.
    let hue = ((high - r.min(g).min(b) - 0.08) / 0.25).clamp(0., 1.);
    let target = grey_on(y, ground_y);
    let grey = Rgba { r: mixed(r, y, target), g: mixed(g, y, target), b: mixed(b, y, target), a };
    if hue <= 0. {
        return grey.into();
    }
    // Vector's mint is the brand: it stays itself on every ground.
    let coloured = if brand(r, g, b) {
        Rgba { r, g, b, a }
    } else if ground_y < 0.5 {
        // A dim accent is lifted clear of a lighter ground.
        let floor = if ground_y > 0.15 && y > 0.3 { (ground_y + 0.39).min(0.72) } else { 0. };
        let lifted = y.max(floor);
        Rgba { r: mixed(r, y, lifted), g: mixed(g, y, lifted), b: mixed(b, y, lifted), a }
    } else {
        // Other bright colours deepen to stay legible on paper.
        let (lr, lg, lb) = (linear(r), linear(g), linear(b));
        let k = (PAPER_ACCENT / (0.2126 * lr + 0.7152 * lg + 0.0722 * lb)).min(1.);
        Rgba { r: encoded(lr * k), g: encoded(lg * k), b: encoded(lb * k), a }
    };
    let blend = |g: f32, c: f32| g + (c - g) * hue;
    Rgba { r: blend(grey.r, coloured.r), g: blend(grey.g, coloured.g), b: blend(grey.b, coloured.b), a }.into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{rgb, rgba};

    fn over(ground: u32, c: u32) -> u32 {
        let Rgba { r, g, b, .. } = remap(rgb(c).into(), ground).into();
        let byte = |v: f32| (v * 255.).round() as u32;
        byte(r) << 16 | byte(g) << 8 | byte(b)
    }

    #[test]
    fn pitch_black_leaves_surfaces_unlit_and_text_lit() {
        for surface in [0x030303, 0x080808, 0x0c0c0c] {
            assert_eq!(over(0x000000, surface), 0x000000);
        }
        assert!(over(0x000000, 0x171717) > 0);
        assert_eq!(over(0x000000, 0xffffff), 0xffffff);
    }

    #[test]
    fn a_fade_into_the_ground_stays_one_colour() {
        let clear = Rgba { a: 0., ..rgb(0x030303) };
        let out = Rgba::from(remap(clear.into(), 0xfbfbfb));
        assert!(out.r > 0.97 && out.a == 0., "{out:?}");
    }

    #[test]
    fn the_authored_ground_lands_on_the_chosen_one() {
        for ground in [0x464646, 0x333333, 0x171717, 0xfbfbfb] {
            assert_eq!(over(ground, 0x030303), ground);
        }
    }

    #[test]
    fn black_and_accents_stand_on_dark_grounds() {
        assert_eq!(over(0x333333, 0x000000), 0x000000);
        assert_eq!(over(0x171717, 0x59fcb3), 0x59fcb3);
        assert_eq!(over(0x333333, 0x59fcb3), 0x59fcb3);
        assert_eq!(over(0x333333, 0xffffff), 0xffffff);
    }

    #[test]
    fn a_light_ground_turns_ink_dark_and_keeps_order() {
        let ys: Vec<u32> = [0x030303u32, 0x171717, 0x2c2c2c, 0x6f6f6f, 0xb2b2b2, 0xf6f6f6]
            .iter()
            .map(|&c| over(0xfbfbfb, c) & 0xff)
            .collect();
        assert!(ys.windows(2).all(|w| w[0] > w[1]), "{ys:?}");
        assert!(ys[5] < 0x30);
    }

    /// WCAG 2 contrast between two opaque colours.
    fn contrast(a: u32, b: u32) -> f32 {
        let lum = |c: u32| {
            let v = |s: u32| linear(((c >> s) & 0xff) as f32 / 255.);
            0.2126 * v(16) + 0.7152 * v(8) + 0.0722 * v(0)
        };
        let (a, b) = (lum(a) + 0.05, lum(b) + 0.05);
        a.max(b) / a.min(b)
    }

    #[test]
    fn text_and_icons_stay_readable_on_every_ground() {
        // Surfaces the app lays text on: app, rail, chrome, tile, card and field fills.
        const SURFACES: [u32; 7] = [0x030303, 0x080808, 0x090909, 0x121212, 0x141414, 0x171717, 0x111111];
        // (ink, the contrast it must hold): body and muted text 4.5, icons and accents 3.
        const INKS: [(u32, f32); 7] = [
            (0xffffff, 4.5),
            (0xf6f6f6, 4.5),
            (0xb2b2b2, 4.5),
            (0xa0a0a0, 4.5),
            (0x8a8a8a, 3.),
            (0x808080, 3.),
            (0xff2ea9, 3.),
        ];
        for ground in [0x030303u32, 0x171717, 0x333333, 0x464646, 0xfbfbfb] {
            let paint = |c: u32| if ground == 0x030303 { c } else { over(ground, c) };
            for surface in SURFACES {
                for (ink, want) in INKS {
                    let got = contrast(paint(ink), paint(surface));
                    assert!(got >= want, "{ink:06x} on {surface:06x} over {ground:06x}: {got:.2} < {want}");
                }
            }
        }
    }

    #[test]
    fn vector_mint_stays_itself_on_every_ground() {
        for ground in [0x171717u32, 0x333333, 0x464646, 0xfbfbfb] {
            for green in [0x59fcb3u32, 0x33db98, 0x00ff9d, 0x6dd89d] {
                assert_eq!(over(ground, green), green, "{green:06x} over {ground:06x}");
            }
        }
    }

    #[test]
    fn alpha_is_kept() {
        let c = remap(rgba(0xffffff40).into(), 0xfbfbfb);
        assert!((c.a - 0x40 as f32 / 255.).abs() < 1e-3);
    }
}
