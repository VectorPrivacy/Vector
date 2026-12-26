//! The int8 kernel this CPU runs against the plain formula. `FXT_GEMM_KERNEL=neon` picks the
//! lesser one on an Arm CPU with i8mm.

use fxtranslate::gemm::PreparedB;

#[test]
fn matches_the_plain_product() {
    let mut seed = 0x2545_f491_u32;
    let mut noise = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    // Odd and even counts of 16-wide blocks, columns that don't fill a group of eight, one row
    // and several, and a width AVX-512 can't block.
    for (m, k, n) in [(1, 32, 8), (1, 48, 24), (3, 64, 8), (3, 96, 8), (5, 256, 40), (1, 512, 1003), (7, 384, 13)] {
        // gemmology's AVX2 loop adds pairs of products in 16 bits, which full-range weights
        // overflow; the VNNI ones and Arm's don't.
        let vnni = fxtranslate::gemm::backend().contains("vnni") && k % 64 == 0;
        let exact = cfg!(target_arch = "aarch64") || vnni;
        let most = if exact { 127 } else { 63 };
        let b: Vec<i8> = (0..n * k).map(|_| ((noise() % (2 * most + 1)) as i32 - most as i32) as i8).collect();
        let Some(prepared) = PreparedB::new(&b, n, k) else { continue };
        let a: Vec<u8> = (0..m * k).map(|_| (noise() % 255) as u8).collect();
        let bias: Vec<f32> = (0..n).map(|_| (noise() % 1000) as f32 / 7.0).collect();
        let unquant = 0.000_123;
        let out = prepared.matmul(&a, m, unquant, &bias);
        for r in 0..m {
            for j in 0..n {
                let sum: i32 = (0..k).map(|i| i32::from(a[r * k + i]) * i32::from(b[j * k + i])).sum();
                let want = sum as f32 * unquant + bias[j];
                // AVX2 rounds its own way inside gemmology; the others round as written.
                let slack = if exact { 0.0 } else { want.abs() * 1e-6 };
                assert!((out[r * n + j] - want).abs() <= slack, "m {m} k {k} n {n} at {r},{j}: {} vs {want}", out[r * n + j]);
            }
        }
    }
}
