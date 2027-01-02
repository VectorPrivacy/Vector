//! The two scales chosen per picture, and each shape's multipliers at unit block scale.

use super::profile::Profile;
use super::shape::{SHAPES, Shape};

/// Channels in the order the format numbers them.
pub(crate) const X: usize = 0;
pub(crate) const Y: usize = 1;
pub(crate) const B: usize = 2;

/// How much finer X is quantised than its weights say (`x_qm_scale` of 3).
const X_SCALE: f32 = 1.25;
/// The DC step of each channel is one over these.
const INVERSE_DC: [f32; 3] = [4096.0, 512.0, 256.0];

/// What one shape's coefficients are multiplied by before rounding, and divided by after.
pub(crate) struct Table {
    pub multiply: [Vec<f32>; 3],
    /// For Y alone, which chroma is predicted from as the decoder will rebuild it.
    pub luma_step: Vec<f32>,
}

pub(crate) struct Quant {
    pub profile: &'static Profile,
    pub global_scale: u32,
    pub quant_dc: u32,
    pub distance: f32,
    /// What a block's relative fineness is multiplied by to give its scale.
    pub per_block: f32,
    tables: [Table; SHAPES.len()],
    /// What a block's mean is multiplied by to give its DC.
    pub dc: [f32; 3],
}

impl Quant {
    pub fn table(&self, shape: Shape) -> &Table {
        &self.tables[shape as usize]
    }

    /// The scales libjxl would choose for a butteraugli distance.
    pub fn new(distance: f32, profile: &'static Profile) -> Self {
        // `max` and `min` rather than `clamp`, which would let NaN through.
        #[allow(clippy::manual_clamp)]
        let d = (distance * profile.reach).max(0.05).min(25.0);
        let dc_target = (0.5 * d).max(d.min(0.3 * (d / 0.3).powf(0.83)));
        let dc = (1.095_924 * profile.dc / dc_target).min(50.0);
        let ac = 0.65 / d;
        // Scales are whole numbers around five, fine enough steps for blocks to differ.
        let global_scale = ((65536.0 * ac / 5.0) as u32)
            .min((dc * 4096.0 * 1.6) as u32)
            .clamp(1, 32768);
        let scale = global_scale as f32 / 65536.0;
        let quant_dc = ((dc / scale + 0.5) as u32).clamp(1, 65536);
        let tables = SHAPES.map(|shape| {
            let multiply: [Vec<f32>; 3] = std::array::from_fn(|c| {
                let finer = [X_SCALE, 1.0, profile.blue][c];
                let weights = shape.weights(c).into_iter();
                weights.map(|w| w * finer * scale).collect()
            });
            Table {
                luma_step: multiply[Y].iter().map(|m| 1.0 / m).collect(),
                multiply,
            }
        });
        Self {
            profile,
            global_scale,
            quant_dc,
            distance: d,
            per_block: ac / scale,
            tables,
            dc: std::array::from_fn(|c| INVERSE_DC[c] * scale * quant_dc as f32),
        }
    }
}
