//! The block shapes this encoder chooses between, and each one's default quantisation weights and
//! coefficient order (annexes I.2.4 and I.3).

/// A transform's size. Wide and tall are twice one way what they are the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shape {
    Square8,
    Square16,
    Square32,
    Tall,
    Wide,
    Two,
    FourByEight,
    EightByFour,
}

pub(crate) const SHAPES: [Shape; 8] = [
    Shape::Square8,
    Shape::Square16,
    Shape::Square32,
    Shape::Tall,
    Shape::Wide,
    Shape::Two,
    Shape::FourByEight,
    Shape::EightByFour,
];

/// The most coefficients a shape has.
pub(crate) const MOST: usize = 32 * 32;

/// The format shares one coefficient order among shapes of a kind: whole 8x8, the shapes inside
/// one block, 16x16, 32x32 and the rectangles. Each entry is a kind's number there, a shape of it,
/// and where its positions start among all of them.
pub(crate) const KINDS: [(u32, Shape, usize); 5] = [
    (0, Shape::Square8, 0),
    (1, Shape::Two, 64),
    (2, Shape::Square16, 128),
    (3, Shape::Square32, 384),
    (4, Shape::Tall, 1408),
];
/// The positions of all the kinds together.
pub(crate) const POSITIONS: usize = 1536;

impl Shape {
    /// Which of [`KINDS`] this is.
    pub fn kind(self) -> usize {
        match self {
            Shape::Square8 => 0,
            Shape::Two | Shape::FourByEight | Shape::EightByFour => 1,
            Shape::Square16 => 2,
            Shape::Square32 => 3,
            Shape::Tall | Shape::Wide => 4,
        }
    }

    /// The number the format knows the transform by.
    pub fn code(self) -> u8 {
        match self {
            Shape::Square8 => 0,
            Shape::Square16 => 4,
            Shape::Square32 => 5,
            Shape::Tall => 6,
            Shape::Wide => 7,
            Shape::Two => 2,
            Shape::FourByEight => 12,
            Shape::EightByFour => 13,
        }
    }

    /// Blocks across and down.
    pub fn blocks(self) -> (usize, usize) {
        match self {
            Shape::Square8 | Shape::Two | Shape::FourByEight | Shape::EightByFour => (1, 1),
            Shape::Square16 => (2, 2),
            Shape::Square32 => (4, 4),
            Shape::Tall => (1, 2),
            Shape::Wide => (2, 1),
        }
    }

    /// Rows and columns of its coefficients: the shorter side by the longer.
    pub fn layout(self) -> (usize, usize) {
        let (cx, cy) = self.blocks();
        (cx.min(cy) * 8, cx.max(cy) * 8)
    }

    /// The distance bands its default weights are made from, for X, Y and B.
    fn bands(self) -> [&'static [f32]; 3] {
        match self {
            Shape::Two => [&[], &[], &[]],
            Shape::FourByEight | Shape::EightByFour => [
                &[2_198.050_5, -0.962_696_2, -0.761_942_5, -0.655_114_05],
                &[764.365_5, -0.926_302, -0.967_523, -0.278_452_9],
                &[527.107_6, -1.459_438_6, -1.450_082_1, -1.584_372_3],
            ],
            Shape::Square8 => [
                &[3150.0, 0.0, -0.4, -0.4, -0.4, -2.0],
                &[560.0, 0.0, -0.3, -0.3, -0.3, -0.3],
                &[512.0, -2.0, -1.0, 0.0, -1.0, -2.0],
            ],
            Shape::Square16 => [
                &[
                    8_996.873,
                    -1.3,
                    -0.494_245_3,
                    -0.439_093_77,
                    -0.635_010_2,
                    -0.901_772_6,
                    -1.616_21,
                ],
                &[
                    3_191.483_7,
                    -0.674_245_8,
                    -0.807_458_1,
                    -0.449_258_4,
                    -0.358_654_4,
                    -0.313_223_9,
                    -0.376_150_25,
                ],
                &[
                    1_157.504_1,
                    -2.053_142_3,
                    -1.4,
                    -0.506_871_3,
                    -0.427_087_3,
                    -1.485_683_4,
                    -4.920_914,
                ],
            ],
            Shape::Square32 => [
                &[
                    15_718.408,
                    -1.025,
                    -0.98,
                    -0.901_2,
                    -0.4,
                    -0.488_193_95,
                    -0.421_064,
                    -0.27,
                ],
                &[
                    7_305.763_7,
                    -0.804_195_8,
                    -0.763_303_6,
                    -0.556_603_8,
                    -0.497_853_05,
                    -0.436_995_92,
                    -0.401_808_66,
                    -0.273_216_83,
                ],
                &[
                    3_803.531_7,
                    -3.060_733_6,
                    -2.041_327,
                    -2.023_565,
                    -0.549_539,
                    -0.4,
                    -0.4,
                    -0.3,
                ],
            ],
            Shape::Tall | Shape::Wide => [
                &[7_240.773_4, -0.7, -0.7, -0.2, -0.2, -0.2, -0.5],
                &[1_448.154_7, -0.5, -0.5, -0.5, -0.2, -0.2, -0.2],
                &[506.854_13, -1.4, -0.2, -0.5, -0.5, -1.5, -3.6],
            ],
        }
    }

    /// The default weights: what each coefficient is multiplied by before rounding, at unit scale.
    pub fn weights(self, channel: usize) -> Vec<f32> {
        match self {
            Shape::Two => {
                let level = [
                    [3840.0, 2560.0, 1280.0, 640.0, 480.0, 300.0],
                    [960.0, 640.0, 320.0, 180.0, 140.0, 120.0],
                    [640.0, 320.0, 128.0, 64.0, 32.0, 16.0],
                ][channel];
                (0..64)
                    .map(|i: usize| {
                        let (x, y) = (i % 8, i / 8);
                        // Which of the three nested 2x2 splits, and whether on its diagonal.
                        let ring = x.max(y).max(1).ilog2() as usize;
                        let diagonal = x.min(y) >= 1 << ring;
                        level[2 * ring + usize::from(diagonal)]
                    })
                    .collect()
            }
            // Made at the size of the pieces, each weight serving two rows.
            Shape::FourByEight | Shape::EightByFour => {
                let small = self.banded(channel, 4, 8);
                (0..64).map(|i| small[i / 16 * 8 + i % 8]).collect()
            }
            _ => {
                let (rows, columns) = self.layout();
                self.banded(channel, rows, columns)
            }
        }
    }

    fn banded(self, channel: usize, rows: usize, columns: usize) -> Vec<f32> {
        let given = self.bands()[channel];
        let mut bands = given.to_vec();
        for i in 1..bands.len() {
            let v = bands[i];
            bands[i] = bands[i - 1] * if v > 0.0 { 1.0 + v } else { 1.0 / (1.0 - v) };
        }
        let scale = (bands.len() - 1) as f32 / (std::f32::consts::SQRT_2 + 1e-6);
        (0..rows * columns)
            .map(|i| {
                let dx = (i % columns) as f32 * scale / (columns - 1) as f32;
                let dy = (i / columns) as f32 * scale / (rows - 1) as f32;
                let at = (dx * dx + dy * dy).sqrt();
                let k = (at as usize).min(bands.len() - 2);
                bands[k] * (bands[k + 1] / bands[k]).powf(at - k as f32)
            })
            .collect()
    }

    /// The order AC coefficients are sent in unless the picture says otherwise: a zigzag over the
    /// square of the longer side, keeping the rows the shorter side has, lowest frequencies first.
    pub fn natural_order(self) -> Vec<u16> {
        let (rows, columns) = self.layout();
        let (low_rows, low_columns) = (rows / 8, columns / 8);
        let ratio = columns / rows;
        let mut order = vec![0u16; rows * columns];
        let mut next = low_rows * low_columns;
        let diagonals = 2 * columns - 1;
        for d in 0..diagonals {
            let from = d.saturating_sub(columns - 1);
            for step in from..=d - from {
                // Odd diagonals run one way, even ones the other.
                let (x, y) = if d % 2 == 0 {
                    (step, d - step)
                } else {
                    (d - step, step)
                };
                if y % ratio != 0 {
                    continue;
                }
                let y = y / ratio;
                let k = if x < low_columns && y < low_rows {
                    y * low_columns + x
                } else {
                    next += 1;
                    next - 1
                };
                order[k] = (y * columns + x) as u16;
            }
        }
        order
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn natural_orders_visit_everything_once() {
        for shape in SHAPES {
            let (rows, columns) = shape.layout();
            let order = shape.natural_order();
            let mut seen = vec![false; rows * columns];
            for &p in &order {
                assert!(
                    !std::mem::replace(&mut seen[usize::from(p)], true),
                    "{shape:?}"
                );
            }
        }
        // The 8x8 one is JPEG's zigzag.
        assert_eq!(
            &Shape::Square8.natural_order()[..10],
            &[0, 1, 8, 16, 9, 2, 3, 10, 17, 24]
        );
    }
}
