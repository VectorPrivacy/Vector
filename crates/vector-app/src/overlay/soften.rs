//! The backdrop blur over an outside game, which no compositor offers at a chosen strength: a
//! picture of the game shrunk and box-blurred here, drawn stretched beneath the overlay. The
//! shrink does most of the blur and the GPU's stretch smooths the rest, so any strength costs
//! one pass over the picture.

use std::sync::Arc;

use gpui::RenderImage;

/// The widest a softened picture is kept: the blur and the GPU's stretch hide the rest.
pub const WIDEST: usize = 320;

/// `bgra` (tight rows of `w` by `h`) blurred by `sigma` device pixels, or `None` for an empty picture.
pub fn soften(bgra: &[u8], w: usize, h: usize, sigma: f32) -> Option<Arc<RenderImage>> {
    if w == 0 || h == 0 || bgra.len() < w * h * 4 {
        return None;
    }
    // Shrunk so the blur left to do is about two pixels wide, and to WIDEST across at most.
    let f = ((sigma / 2.).round() as usize).max(w.div_ceil(WIDEST)).clamp(1, 64).min(w).min(h);
    let (sw, sh) = (w / f, h / f);
    let mut small = vec![0u8; sw * sh * 4];
    let area = (f * f) as u32;
    for sy in 0..sh {
        for sx in 0..sw {
            let mut acc = [0u32; 3];
            for y in sy * f..sy * f + f {
                let row = &bgra[(y * w + sx * f) * 4..(y * w + sx * f + f) * 4];
                for p in row.chunks_exact(4) {
                    acc[0] += u32::from(p[0]);
                    acc[1] += u32::from(p[1]);
                    acc[2] += u32::from(p[2]);
                }
            }
            let o = (sy * sw + sx) * 4;
            small[o..o + 4].copy_from_slice(&[(acc[0] / area) as u8, (acc[1] / area) as u8, (acc[2] / area) as u8, 255]);
        }
    }
    let radius = (sigma / f as f32).round().clamp(1., 3.) as usize;
    for _ in 0..3 {
        box_pass(&mut small, sw, sh, radius, true);
        box_pass(&mut small, sw, sh, radius, false);
    }
    let img = image::RgbaImage::from_raw(sw as u32, sh as u32, small)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(img)])))
}

/// Whether two pictures of the same size differ by less than the blur would show.
pub fn alike(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() || a.is_empty() {
        return false;
    }
    let diff: u64 = a.iter().zip(b).map(|(x, y)| u64::from(x.abs_diff(*y))).sum();
    diff < a.len() as u64
}

/// One edge-clamped box blur of radius `r` along rows (`across`) or columns, with running sums.
fn box_pass(px: &mut [u8], w: usize, h: usize, r: usize, across: bool) {
    let (len, lines, step, stride) = if across { (w, h, 4, w * 4) } else { (h, w, w * 4, 4) };
    let n = (2 * r + 1) as u32;
    let mut line = vec![[0u8; 3]; len];
    for l in 0..lines {
        let at = |i: usize| l * stride + i.min(len - 1) * step;
        let mut acc = [0u32; 3];
        for k in 0..=2 * r {
            let o = at(k.saturating_sub(r));
            for c in 0..3 {
                acc[c] += u32::from(px[o + c]);
            }
        }
        for (i, out) in line.iter_mut().enumerate() {
            *out = [(acc[0] / n) as u8, (acc[1] / n) as u8, (acc[2] / n) as u8];
            let (add, sub) = (at(i + r + 1), at(i.saturating_sub(r)));
            for c in 0..3 {
                acc[c] = acc[c] + u32::from(px[add + c]) - u32::from(px[sub + c]);
            }
        }
        for (i, p) in line.iter().enumerate() {
            let o = at(i);
            px[o..o + 3].copy_from_slice(p);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stronger_blur_shrinks_the_picture_further() {
        let pic = vec![128u8; 400 * 200 * 4];
        let size = |sigma| soften(&pic, 400, 200, sigma).map(|i| i.size(0));
        let (light, heavy) = (size(2.).unwrap(), size(40.).unwrap());
        assert!(heavy.width.0 < light.width.0);
        assert_eq!(heavy.width.0, 20);
    }

    #[test]
    fn a_box_pass_keeps_flat_colour_and_softens_an_edge() {
        let mut px: Vec<u8> = (0..8).flat_map(|i| if i < 4 { [0, 0, 0, 255] } else { [240, 240, 240, 255] }).collect();
        box_pass(&mut px, 8, 1, 1, true);
        let reds: Vec<u8> = px.chunks(4).map(|p| p[0]).collect();
        assert_eq!(reds, [0, 0, 0, 80, 160, 240, 240, 240]);
    }

    #[test]
    fn an_empty_or_short_picture_gives_nothing() {
        assert!(soften(&[], 0, 0, 8.).is_none());
        assert!(soften(&[0; 16], 4, 4, 8.).is_none());
    }
}
