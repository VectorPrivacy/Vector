use super::*;

/// Ten seconds or so of everything a microphone throws up: voiced bursts at gliding
/// pitches, hiss, silence, clicks and full-scale noise.
fn signal() -> Vec<f32> {
    let mut seed = 0x2545_f491u32;
    let mut noise = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as f32 / u32::MAX as f32 - 0.5
    };
    let mut phase = 0.0f32;
    let mut out = Vec::new();
    for frame in 0..1_500usize {
        let kind = (frame / 60) % 6;
        let pitch = 60.0 + ((frame * 7) % 700) as f32;
        for _ in 0..FRAME {
            phase = (phase + pitch / 48_000.0).fract();
            let buzz: f32 = (1..=12).map(|h| (phase * h as f32 * std::f32::consts::TAU).sin() / h as f32).sum();
            out.push(match kind {
                0 => buzz * 4_000.0 + noise() * 200.0,
                1 => noise() * 600.0,
                2 => 0.0,
                3 => buzz * 90.0 + noise() * 3_000.0,
                4 => if noise() > 0.499 { 30_000.0 } else { noise() * 20.0 },
                _ => noise() * 65_000.0,
            });
        }
    }
    out
}

#[test]
fn matches_nnnoiseless_bit_for_bit() {
    let mut ours = Denoiser::new();
    let mut theirs = nnnoiseless::DenoiseState::new();
    let (mut a, mut b) = ([0.0; FRAME], [0.0; FRAME]);
    for (n, step) in signal().chunks_exact(FRAME).enumerate() {
        let input: [f32; FRAME] = step.try_into().unwrap();
        let va = ours.process(&input, Some(&mut a));
        let vb = theirs.process_frame(&mut b, &input);
        assert_eq!(va.to_bits(), vb.to_bits(), "score at step {n}: {va} vs {vb}");
        assert!(a.iter().zip(&b).all(|(a, b)| a.to_bits() == b.to_bits()), "sound at step {n}");
    }
}

#[test]
fn scoring_alone_gives_the_same_score() {
    let mut full = Denoiser::new();
    let mut scoring = Denoiser::new();
    let mut out = [0.0; FRAME];
    for step in signal().chunks_exact(FRAME) {
        let input: [f32; FRAME] = step.try_into().unwrap();
        let a = full.process(&input, Some(&mut out));
        let b = scoring.process(&input, None);
        assert_eq!(a.to_bits(), b.to_bits());
    }
}

#[test]
fn every_kernel_agrees_with_its_scalar_form() {
    let x: Vec<f32> = signal()[..3_000].iter().map(|v| v / 100.0).collect();
    let matrix: Vec<i8> = (0..131 * 60).map(|i| (i * 37 % 251) as u8 as i8).collect();
    let mut input = x[..57].to_vec();
    input[3] = 0.0;
    for rows in [1, 7, 8, 9, 24, 33, 96, 131] {
        let mut fast = x[..rows].to_vec();
        simd::mul_add(&mut fast, &matrix, 131, 131 - rows, &input);
        for r in 0..rows {
            let mut sum = x[r];
            for (c, v) in input.iter().enumerate() {
                sum += matrix[c * 131 + 131 - rows + r] as f32 * v;
            }
            assert_eq!(fast[r], sum, "row {r} of {rows}");
        }
    }
    for lags in [1, 5, 8, 16, 147] {
        let mut fast = vec![0.0; lags];
        simd::xcorr(&x[500..740], &x, &mut fast);
        for (i, got) in fast.iter().enumerate() {
            let mut sum = 0.0;
            for j in 0..240 {
                sum += x[500 + j] * x[i + j];
            }
            assert_eq!(*got, sum, "lag {i} of {lags}");
        }
    }
}
