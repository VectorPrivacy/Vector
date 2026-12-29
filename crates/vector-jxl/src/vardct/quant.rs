//! Quantisation: the format's default 8x8 weights (annex I) and the two scales chosen per picture.

use super::dct;

fn env(n: &str, o: f32) -> f32 {
    std::env::var(n)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(o)
}

/// Channels in the order the format numbers them.
pub(crate) const X: usize = 0;
pub(crate) const Y: usize = 1;
pub(crate) const B: usize = 2;

/// The order AC coefficients are sent in, as positions in the block.
pub(crate) const ORDER: [u8; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20,
    13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59,
    52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];

/// The default weights: what a coefficient is multiplied by before rounding, at unit scale.
fn weights(channel: usize) -> [f32; 64] {
    const BANDS: [[f32; 6]; 3] = [
        [3150.0, 0.0, -0.4, -0.4, -0.4, -2.0],
        [560.0, 0.0, -0.3, -0.3, -0.3, -0.3],
        [512.0, -2.0, -1.0, 0.0, -1.0, -2.0],
    ];
    let mut bands = BANDS[channel];
    for i in 1..6 {
        let v = bands[i];
        bands[i] = bands[i - 1] * if v > 0.0 { 1.0 + v } else { 1.0 / (1.0 - v) };
    }
    let scale = 5.0 / (std::f32::consts::SQRT_2 + 1e-6) / 7.0;
    std::array::from_fn(|i| {
        let (dx, dy) = ((i % 8) as f32 * scale, (i / 8) as f32 * scale);
        let at = (dx * dx + dy * dy).sqrt();
        let k = (at as usize).min(4);
        bands[k] * (bands[k + 1] / bands[k]).powf(at - k as f32)
    })
}

/// How much finer X is quantised than its weights say (`x_qm_scale` of 3).
const X_SCALE: f32 = 1.25;

pub(crate) struct Quant {
    pub global_scale: u32,
    pub quant_dc: u32,
    pub distance: f32,
    /// What a block's relative fineness is multiplied by to give its scale.
    pub per_block: f32,
    /// Per channel, what each transform output is multiplied by before rounding, at a `qf` of one.
    pub ac: [[f32; 64]; 3],
    /// The same for DC, from a block's mean.
    pub dc: [f32; 3],
}

impl Quant {
    /// The scales libjxl would choose for a butteraugli distance.
    pub fn new(distance: f32) -> Self {
        let d = distance.clamp(0.05, 25.0);
        let dc_target = (0.5 * d).max(d.min(0.3 * (d / 0.3).powf(0.83)));
        let dc = (1.095_924 / dc_target).min(50.0);
        let ac = 0.765 / d;
        // Scales are whole numbers around five, fine enough steps for blocks to differ.
        let global_scale = ((65536.0 * ac * env("K", 1.0) / 5.0) as u32)
            .min((dc * 4096.0 * 1.6) as u32)
            .clamp(1, 32768);
        let scale = global_scale as f32 / 65536.0;
        let quant_dc = ((dc / scale + 0.5) as u32).clamp(1, 65536);
        let f = dct::scales();
        let tables = std::array::from_fn(|c| {
            let w = weights(c);
            let finer = if c == X { X_SCALE } else { 1.0 };
            std::array::from_fn(|i| w[i] * finer * scale * f[i / 8] * f[i % 8])
        });
        let inverse_dc = [4096.0, 512.0, 256.0];
        Self {
            global_scale,
            quant_dc,
            distance: d,
            per_block: ac * env("AQ", 1.0) / scale,
            ac: tables,
            dc: std::array::from_fn(|c| inverse_dc[c] * scale * quant_dc as f32 * f[0] * f[0]),
        }
    }
}
