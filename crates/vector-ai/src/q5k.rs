//! Rows of ggml's five-bit `Q5_K` matrices, for looking tokens up in one. Blocks of 256 values:
//! a scale and a minimum, six-bit scales and minima for each eighth, high bits, then low nibbles.

use crate::q4::half;

const BLOCK: usize = 176;

/// Bytes of a matrix `cols` wide and `rows` long.
pub fn len_for(cols: usize, rows: usize) -> Option<usize> {
    (cols > 0 && cols % 256 == 0).then(|| (cols / 256).checked_mul(BLOCK)?.checked_mul(rows)).flatten()
}

/// The values of one row's blocks into `out`, 256 to each.
pub fn row(data: &[u8], out: &mut [f32]) {
    for (block, out) in data.chunks_exact(BLOCK).zip(out.chunks_exact_mut(256)) {
        let (d, min) = (half(u16::from_le_bytes([block[0], block[1]])), half(u16::from_le_bytes([block[2], block[3]])));
        let scales = &block[4..16];
        let (high, low) = block[16..].split_at(32);
        for (eighth, out) in out.chunks_exact_mut(32).enumerate() {
            let (six, min_six) = if eighth < 4 {
                (scales[eighth] & 63, scales[eighth + 4] & 63)
            } else {
                (
                    (scales[eighth + 4] & 15) | ((scales[eighth - 4] >> 6) << 4),
                    (scales[eighth + 4] >> 4) | ((scales[eighth] >> 6) << 4),
                )
            };
            let (scale, shift) = (d * f32::from(six), min * f32::from(min_six));
            let values = &low[eighth / 2 * 32..][..32];
            for ((v, &byte), &bits) in out.iter_mut().zip(values).zip(high) {
                let q = (byte >> (4 * (eighth % 2)) & 15) | (bits >> eighth & 1) << 4;
                *v = scale * f32::from(q) - shift;
            }
        }
    }
}
