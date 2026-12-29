//! The 8x8 transform, by Arai, Agui and Nakajima's five-multiply factorisation. Its outputs are
//! each off by a fixed factor, which [`scales`] gives and quantisation folds into its multipliers.

use crate::simd::{F8, transpose};

/// One eight-point pass down the lanes of eight rows.
#[inline(always)]
fn pass(r: &mut [F8; 8]) {
    let (t0, t7) = (r[0] + r[7], r[0] - r[7]);
    let (t1, t6) = (r[1] + r[6], r[1] - r[6]);
    let (t2, t5) = (r[2] + r[5], r[2] - r[5]);
    let (t3, t4) = (r[3] + r[4], r[3] - r[4]);

    let (e0, e3) = (t0 + t3, t0 - t3);
    let (e1, e2) = (t1 + t2, t1 - t2);
    r[0] = e0 + e1;
    r[4] = e0 - e1;
    let z1 = (e2 + e3) * std::f32::consts::FRAC_1_SQRT_2;
    r[2] = e3 + z1;
    r[6] = e3 - z1;

    let (o0, o1, o2) = (t4 + t5, t5 + t6, t6 + t7);
    let z5 = (o0 - o2) * 0.382_683_43;
    let z2 = o0 * 0.541_196_1 + z5;
    let z4 = o2 * 1.306_563 + z5;
    let z3 = o1 * std::f32::consts::FRAC_1_SQRT_2;
    let (z11, z13) = (t7 + z3, t7 - z3);
    r[5] = z13 + z2;
    r[3] = z13 - z2;
    r[1] = z11 + z4;
    r[7] = z11 - z4;
}

/// Transforms eight rows of eight pixels. In the result row `u` is the horizontal frequency and
/// lane `v` the vertical one, the order the format lays coefficients out in.
#[inline(always)]
pub(crate) fn forward(rows: &mut [F8; 8]) {
    pass(rows);
    *rows = transpose(rows);
    pass(rows);
}

/// What turns each output of one [`pass`] into the format's scaling, where the first coefficient
/// is the mean of the samples.
pub(crate) fn scales() -> [f32; 8] {
    let mut impulse = [F8([0.0; 8]); 8];
    impulse[0] = F8([1.0; 8]);
    pass(&mut impulse);
    std::array::from_fn(|k| {
        let weight = if k == 0 {
            1.0
        } else {
            std::f64::consts::SQRT_2
        };
        let cosine = (std::f64::consts::PI * k as f64 / 16.0).cos();
        (weight / 8.0 * cosine) as f32 / impulse[k].0[0]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_the_definition() {
        let pixel = |x: usize, y: usize| ((x * 7 + y * y * 3 + 1) % 17) as f32 - 8.0;
        let mut rows: [F8; 8] = std::array::from_fn(|y| F8(std::array::from_fn(|x| pixel(x, y))));
        forward(&mut rows);
        let scales = scales();
        let basis = |k: usize, n: usize| {
            let weight = if k == 0 {
                1.0
            } else {
                std::f64::consts::SQRT_2
            };
            weight / 8.0 * (std::f64::consts::PI * k as f64 * (2 * n + 1) as f64 / 16.0).cos()
        };
        for u in 0..8 {
            for v in 0..8 {
                let mut want = 0.0;
                for y in 0..8 {
                    for x in 0..8 {
                        want += f64::from(pixel(x, y)) * basis(u, x) * basis(v, y);
                    }
                }
                let got = rows[u].0[v] * scales[u] * scales[v];
                assert!(
                    (f64::from(got) - want).abs() < 1e-4,
                    "{u},{v}: {got} {want}"
                );
            }
        }
    }
}
