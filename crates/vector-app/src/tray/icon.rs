//! The tray's pictures: the Vector mark rasterised once per look and size, with an unread dot.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use super::Style;

const MARK: &[u8] = include_bytes!("../../assets/icons/logo-mark.svg");

/// What the mark is painted in.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Ink {
    /// The green logo.
    Colour,
    /// One flat colour, for a panel of the other tone.
    White,
    Black,
    /// macOS template: alpha is all that counts, the system tints it.
    Template,
}

impl Ink {
    pub fn of(style: Style, light_panel: bool) -> Ink {
        match style {
            Style::Colour => Ink::Colour,
            Style::Mono if cfg!(target_os = "macos") => Ink::Template,
            Style::Mono if light_panel => Ink::Black,
            Style::Mono => Ink::White,
        }
    }
}

/// Straight (not premultiplied) RGBA rows.
pub struct Picture {
    pub size: u32,
    pub rgba: Vec<u8>,
}

impl Picture {
    /// ARGB32 in network byte order, as StatusNotifierItem's IconPixmap carries it.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub fn argb_be(&self) -> Vec<u8> {
        self.rgba.chunks_exact(4).flat_map(|p| [p[3], p[0], p[1], p[2]]).collect()
    }

    #[cfg_attr(target_os = "linux", allow(dead_code))]
    pub fn png(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.rgba.len() / 4);
        let mut enc = png::Encoder::new(&mut out, self.size, self.size);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        if let Ok(mut w) = enc.write_header() {
            let _ = w.write_image_data(&self.rgba);
        }
        out
    }
}

type Key = (Ink, bool, u32);

thread_local! {
    static CACHE: RefCell<HashMap<Key, Rc<Picture>>> = RefCell::new(HashMap::new());
}

/// The mark centred in a `size`-pixel square, with the unread dot when `unread`.
pub fn picture(ink: Ink, unread: bool, size: u32) -> Rc<Picture> {
    let key = (ink, unread, size);
    if let Some(p) = CACHE.with(|c| c.borrow().get(&key).cloned()) {
        return p;
    }
    let p = Rc::new(render(ink, unread, size));
    CACHE.with(|c| c.borrow_mut().insert(key, p.clone()));
    p
}

fn render(ink: Ink, unread: bool, size: u32) -> Picture {
    let size = size.max(8);
    let mut rgba = rasterise(size).unwrap_or_else(|| vec![0; (size * size * 4) as usize]);
    if ink != Ink::Colour {
        let (r, g, b) = if ink == Ink::White { (255, 255, 255) } else { (0, 0, 0) };
        for p in rgba.chunks_exact_mut(4) {
            p[0] = r;
            p[1] = g;
            p[2] = b;
        }
    }
    if unread {
        dot(&mut rgba, size, ink);
    }
    Picture { size, rgba }
}

/// The mark at 92% of the square's height, centred, unpremultiplied.
pub(super) fn rasterise(size: u32) -> Option<Vec<u8>> {
    use resvg::{tiny_skia, usvg};
    let tree = usvg::Tree::from_data(MARK, &usvg::Options::default()).ok()?;
    let view = tree.size();
    let scale = size as f32 * 0.92 / view.height();
    let (w, h) = (view.width() * scale, view.height() * scale);
    let mut pixmap = tiny_skia::Pixmap::new(size, size)?;
    let at = tiny_skia::Transform::from_row(scale, 0., 0., scale, (size as f32 - w) / 2., (size as f32 - h) / 2.);
    resvg::render(&tree, at, &mut pixmap.as_mut());
    let mut rgba = pixmap.take();
    for p in rgba.chunks_exact_mut(4) {
        let a = p[3] as u32;
        if a != 0 && a != 255 {
            for c in &mut p[..3] {
                *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    Some(rgba)
}

/// A dot over the bottom-right corner, the mark cleared in a ring around it so it reads at 16px.
fn dot(rgba: &mut [u8], size: u32, ink: Ink) {
    let s = size as f32;
    let r = s * 0.22;
    let ring = (s * 0.07).max(1.);
    let (cx, cy) = (s - r - s * 0.02, s - r - s * 0.02);
    let fill: [u8; 3] = match ink {
        Ink::Template | Ink::Black => [0, 0, 0],
        Ink::Colour | Ink::White => [0xef, 0x44, 0x44],
    };
    for y in 0..size {
        for x in 0..size {
            let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
            let i = ((y * size + x) * 4) as usize;
            let p = &mut rgba[i..i + 4];
            // Coverage of the ring's outer edge clears the mark beneath, antialiased.
            let clear = (r + ring + 0.5 - d).clamp(0., 1.);
            p[3] = (p[3] as f32 * (1. - clear)) as u8;
            let cover = (r + 0.5 - d).clamp(0., 1.);
            if cover > 0. {
                let a = p[3] as f32 / 255.;
                let out = cover + a * (1. - cover);
                for c in 0..3 {
                    p[c] = ((fill[c] as f32 * cover + p[c] as f32 * a * (1. - cover)) / out) as u8;
                }
                p[3] = (out * 255.) as u8;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mark_fills_its_square_and_the_dot_lands_bottom_right() {
        let p = picture(Ink::Colour, false, 32);
        assert_eq!(p.rgba.len(), 32 * 32 * 4);
        let opaque = p.rgba.chunks_exact(4).filter(|px| px[3] > 200).count();
        assert!(opaque > 80, "the mark rendered: {opaque} opaque pixels");
        let d = picture(Ink::Colour, true, 32);
        let at = |x: usize, y: usize| &d.rgba[(y * 32 + x) * 4..(y * 32 + x) * 4 + 4];
        assert_eq!(&at(25, 25)[..], &[0xef, 0x44, 0x44, 255]);
    }

    #[test]
    fn mono_keeps_the_marks_shape_in_one_colour() {
        let w = picture(Ink::White, false, 22);
        assert!(w.rgba.chunks_exact(4).all(|p| p[3] == 0 || (p[0], p[1], p[2]) == (255, 255, 255)));
        assert_eq!(w.argb_be().len(), w.rgba.len());
    }
}
