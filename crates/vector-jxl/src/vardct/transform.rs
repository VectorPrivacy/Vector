//! The DCTs, in the format's scaling: the first output is the mean of the inputs. Every pass runs
//! down eight columns at once.

use crate::simd::{F8, transpose};

// 1 / (2 cos((i + 1/2) pi / n)) for each half-length.
#[allow(clippy::excessive_precision, clippy::approx_constant)]
mod factors {
    pub const HALF_4: [f32; 2] = [0.54119610, 1.30656296];
    pub const HALF_8: [f32; 4] = [0.50979558, 0.60134489, 0.89997622, 2.56291545];
    pub const HALF_16: [f32; 8] = [
        0.50241929, 0.52249861, 0.56694403, 0.64682178, 0.78815462, 1.06067769, 1.72244710,
        5.10114862,
    ];
    pub const HALF_32: [f32; 16] = [
        0.50060300,
        0.50547096,
        0.51544731,
        0.53104259,
        0.55310390,
        0.58293497,
        0.62250412,
        0.67480834,
        0.74453627,
        0.83934965,
        0.97256824,
        1.16943993,
        1.48416462,
        2.05778101,
        3.40760842,
        10.19000812,
    ];
}
use factors::*;

/// Splits into the sums and the differences, transforms each at half the length, and stitches the
/// odd outputs back together (Lee's recursion).
macro_rules! dct {
    ($name:ident, $half:ident, $factors:ident, $n:literal) => {
        // At the shortest length the middle loop has nothing to do.
        #[inline(always)]
        #[allow(clippy::reversed_empty_ranges)]
        fn $name(x: &mut [F8; $n]) {
            const H: usize = $n / 2;
            let mut even = [F8([0.0; 8]); H];
            let mut odd = [F8([0.0; 8]); H];
            for i in 0..H {
                even[i] = x[i] + x[$n - 1 - i];
                odd[i] = (x[i] - x[$n - 1 - i]) * $factors[i];
            }
            $half(&mut even);
            $half(&mut odd);
            odd[0] = odd[0] * std::f32::consts::SQRT_2 + odd[1];
            for i in 1..H - 1 {
                odd[i] = odd[i] + odd[i + 1];
            }
            for i in 0..H {
                x[2 * i] = even[i];
                x[2 * i + 1] = odd[i];
            }
        }
    };
}

#[inline(always)]
fn dct2(x: &mut [F8; 2]) {
    *x = [x[0] + x[1], x[0] - x[1]];
}
dct!(dct4, dct2, HALF_4, 4);
dct!(dct8, dct4, HALF_8, 8);
dct!(dct16, dct8, HALF_16, 16);
dct!(dct32, dct16, HALF_32, 32);

/// Transforms the `W` by `H` pixels at the start of `pixels`, rows `stride` apart. The result has
/// as many rows as the shorter side, each running along the frequencies of the longer: for wide
/// blocks row is vertical frequency, for square and tall ones horizontal.
macro_rules! forward {
    ($name:ident, $w:literal, $h:literal, $across:ident, $down:ident) => {
        #[inline(always)]
        pub(crate) fn $name(pixels: &[f32], stride: usize, out: &mut [f32]) {
            // Down the columns, eight at a time, keeping the result transposed.
            let mut turned = [0.0f32; $w * $h];
            for x in (0..$w).step_by(8) {
                let mut column = [F8::ZERO; $h];
                for y in 0..$h {
                    column[y] = F8::load(&pixels[y * stride + x..]);
                }
                $down(&mut column);
                for (v0, rows) in column.chunks_exact(8).enumerate() {
                    let rows: &[F8; 8] = rows.try_into().expect("eight rows");
                    for (i, lane) in transpose(rows).iter().enumerate() {
                        lane.store(&mut turned[(x + i) * $h + v0 * 8..]);
                    }
                }
            }
            // Then along what were the rows: now down the columns of the turned block.
            let scale = 1.0 / ($w * $h) as f32;
            let mut square = [0.0f32; $w * $h];
            for v in (0..$h).step_by(8) {
                let mut column = [F8::ZERO; $w];
                for x in 0..$w {
                    column[x] = F8::load(&turned[x * $h + v..]);
                }
                $across(&mut column);
                for (u, row) in column.iter().enumerate() {
                    (*row * scale).store(&mut square[u * $h + v..]);
                }
            }
            if $w <= $h {
                out[..$w * $h].copy_from_slice(&square);
            } else {
                for u in 0..$w {
                    for v in 0..$h {
                        out[v * $w + u] = square[u * $h + v];
                    }
                }
            }
        }
    };
}
forward!(forward8, 8, 8, dct8, dct8);
forward!(forward16, 16, 16, dct16, dct16);
forward!(forward32, 32, 32, dct32, dct32);
forward!(forward8x16, 8, 16, dct8, dct16);
forward!(forward16x8, 16, 8, dct16, dct8);

/// What each lowest frequency (column) adds to the mean of each 8x8 block (row), for sides of one,
/// two and four blocks: the DCT basis at that resolution, resampled from the longer transform.
#[allow(clippy::excessive_precision, clippy::approx_constant)]
const MEANS: [[[f32; 4]; 4]; 3] = [
    [
        [1.00000000, 0.00000000, 0.00000000, 0.00000000],
        [0.0; 4],
        [0.0; 4],
        [0.0; 4],
    ],
    [
        [1.00000000, 0.90176420, 0.00000000, 0.00000000],
        [1.00000000, -0.90176420, 0.00000000, 0.00000000],
        [0.0; 4],
        [0.0; 4],
    ],
    [
        [1.00000000, 1.27375099, 0.90176420, 0.42595104],
        [1.00000000, 0.52760493, -0.90176420, -1.02833678],
        [1.00000000, -0.52760493, -0.90176420, 1.02833678],
        [1.00000000, -1.27375099, 0.90176420, -0.42595104],
    ],
];

/// The means of each 8x8 block under one of `cx` by `cy` blocks (each 1, 2 or 4), as its lowest
/// frequencies say they are: what goes into the DC picture for it.
#[inline(always)]
pub(crate) fn means(coefficients: &[f32], cx: usize, cy: usize, out: &mut [f32; 16]) {
    let stride = cx.max(cy) * 8;
    let across = &MEANS[cx.trailing_zeros() as usize];
    let down = &MEANS[cy.trailing_zeros() as usize];
    // Frequency `u` horizontally and `v` vertically, wherever the layout put it.
    let at = |u: usize, v: usize| {
        if cx > cy {
            coefficients[v * stride + u]
        } else {
            coefficients[u * stride + v]
        }
    };
    for y in 0..cy {
        for x in 0..cx {
            let mut sum = 0.0;
            for v in 0..cy {
                for u in 0..cx {
                    sum += at(u, v) * across[x][u] * down[y][v];
                }
            }
            out[y * cx + x] = sum;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn definition(pixels: &[f32], w: usize, h: usize, u: usize, v: usize) -> f64 {
        let basis = |k: usize, i: usize, n: usize| {
            let weight = if k == 0 {
                1.0
            } else {
                std::f64::consts::SQRT_2
            };
            let angle = std::f64::consts::PI * (k * (2 * i + 1)) as f64 / (2 * n) as f64;
            weight / n as f64 * angle.cos()
        };
        (0..h)
            .flat_map(|y| (0..w).map(move |x| (x, y)))
            .map(|(x, y)| f64::from(pixels[y * w + x]) * basis(u, x, w) * basis(v, y, h))
            .sum()
    }

    #[test]
    fn every_size_matches_the_definition() {
        type Forward = fn(&[f32], usize, &mut [f32]);
        let sizes: [(usize, usize, Forward); 5] = [
            (8, 8, forward8),
            (16, 16, forward16),
            (32, 32, forward32),
            (8, 16, forward8x16),
            (16, 8, forward16x8),
        ];
        for (w, h, forward) in sizes {
            let pixels: Vec<f32> = (0..w * h)
                .map(|i| ((i * 37 + i * i / 7) % 23) as f32 / 23.0 - 0.5)
                .collect();
            let mut out = vec![0.0; w * h];
            forward(&pixels, w, &mut out);
            for u in 0..w {
                for v in 0..h {
                    let got = if w > h {
                        out[v * w + u]
                    } else {
                        out[u * h + v]
                    };
                    let want = definition(&pixels, w, h, u, v);
                    assert!(
                        (f64::from(got) - want).abs() < 1e-5,
                        "{w}x{h} {u},{v}: {got} {want}"
                    );
                }
            }
        }
    }

    #[test]
    fn means_of_a_smooth_block_are_its_8x8_averages() {
        // A picture made only of the lowest frequencies is exactly described by its means.
        for (cx, cy) in [(2usize, 2usize), (1, 2), (2, 1), (4, 4)] {
            let (w, h) = (cx * 8, cy * 8);
            let pixels: Vec<f32> = (0..w * h)
                .map(|i| {
                    let (x, y) = ((i % w) as f32, (i / w) as f32);
                    let wave =
                        |at: f32, n: usize| (std::f32::consts::PI * (at + 0.5) / n as f32).cos();
                    let horizontal = if cx > 1 { wave(x, w) } else { 0.0 };
                    let vertical = if cy > 1 { wave(y, h) } else { 0.0 };
                    0.2 + 0.3 * horizontal - 0.1 * vertical
                })
                .collect();
            let mut out = vec![0.0; w * h];
            match (w, h) {
                (16, 16) => forward16(&pixels, w, &mut out),
                (8, 16) => forward8x16(&pixels, w, &mut out),
                (16, 8) => forward16x8(&pixels, w, &mut out),
                _ => forward32(&pixels, w, &mut out),
            }
            let mut got = [0.0; 16];
            means(&out, cx, cy, &mut got);
            for y in 0..cy {
                for x in 0..cx {
                    let sum: f32 = (0..64)
                        .map(|i| pixels[(y * 8 + i / 8) * w + x * 8 + i % 8])
                        .sum();
                    let want = sum / 64.0;
                    let got = got[y * cx + x];
                    assert!(
                        (got - want).abs() < 3e-3,
                        "{cx}x{cy} at {x},{y}: {got} {want}"
                    );
                }
            }
        }
    }
}
