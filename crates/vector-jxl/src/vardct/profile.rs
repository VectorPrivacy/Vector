//! The choices that differ between camera photos and drawn pictures (screens, art, lettering).

use super::quantise::Thresholds;

pub(crate) struct Profile {
    /// Below these a coefficient rounds to zero, by quadrant.
    pub luma: Thresholds,
    pub chroma: Thresholds,
    /// How much a shape's coefficient magnitudes count against its error.
    pub magnitude: f32,
    /// Whether to see if the self-correcting predictor codes the DC smaller.
    pub try_weighted_dc: bool,
    /// How much a shape's rounding error counts against its bits.
    pub error: f32,
    /// Caution against the 16x16 transform.
    pub square16: f32,
    /// How much fine detail tightens a block's scale.
    pub detail: f32,
    /// How much a block's brightness moves its scale.
    pub brightness: f32,
    /// How much finer the DC is than the distance alone asks.
    pub dc: f32,
    /// How much finer B is quantised than its weights say.
    pub blue: f32,
    /// The transforms inside one block, tried only where they earn their time.
    pub small: Option<Small>,
    /// For the fast mode: every block an 8x8 at this fineness, with no search of any kind.
    pub flat: Option<f32>,
    /// What the asked distance is multiplied by, so each mode lands at about the same quality.
    pub reach: f32,
}

pub(crate) struct Small {
    /// How much each one's bits count, in [`super::small::SMALL_SHAPES`] order.
    pub bits: [f32; 4],
    /// What a unit of worst pixel error costs in bits.
    pub loss: f32,
    /// Blocks that cost less than this keep the whole-block DCT.
    pub least: f32,
}

pub(crate) const CAMERA: Profile = Profile {
    luma: [0.5, 0.74, 0.74, 0.74],
    chroma: [0.68, 0.7, 0.7, 0.7],
    magnitude: 14.08,
    try_weighted_dc: true,
    error: 4.0,
    square16: 0.98,
    detail: 0.6,
    brightness: 1.0,
    dc: 1.5,
    blue: 1.15,
    small: None,
    flat: None,
    reach: 1.0,
};

pub(crate) const DRAWN: Profile = Profile {
    luma: [0.5, 0.74, 0.74, 0.74],
    chroma: [0.58, 0.61, 0.61, 0.61],
    magnitude: 10.833,
    try_weighted_dc: true,
    error: 7.0,
    square16: 1.13,
    detail: 0.42,
    brightness: 0.6,
    dc: 1.98,
    blue: 1.078,
    small: Some(Small {
        bits: [1.0, 0.96, 0.87, 0.87],
        loss: 1000.0,
        least: 100.0,
    }),
    flat: None,
    reach: 1.0,
};

pub(crate) const FAST: Profile = Profile {
    small: None,
    flat: Some(0.7),
    dc: 1.2,
    reach: 0.55,
    try_weighted_dc: false,
    ..CAMERA
};
