//! The backdrop blur over an outside game, which no compositor offers at a chosen strength: a
//! picture of the game shrunk and box-blurred here, drawn stretched beneath the overlay. The
//! shrink does most of the blur and the GPU's stretch smooths the rest, so any strength costs
//! one pass over the picture.

use std::sync::Arc;

use gpui::RenderImage;

/// `bgra` (tight rows of `w` by `h`) blurred by `sigma` device pixels, or `None` for an empty picture.
pub fn soften(bgra: &[u8], w: usize, h: usize, sigma: f32) -> Option<Arc<RenderImage>> {
    if w == 0 || h == 0 || bgra.len() < w * h * 4 {
        return None;
    }
    // Shrunk so the blur left to do is about two pixels wide, whatever the strength.
    let f = ((sigma / 2.).round() as usize).clamp(1, 32).min(w).min(h);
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
    let img = image::RgbaImage::from_raw(sw as u32, sh as u32, small)?;
    let radius = (sigma / f as f32).round().clamp(1., 3.) as u32;
    let img = crate::media::box_blur(img, radius, 3);
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(img)])))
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
    fn an_empty_or_short_picture_gives_nothing() {
        assert!(soften(&[], 0, 0, 8.).is_none());
        assert!(soften(&[0; 16], 4, 4, 8.).is_none());
    }
}
