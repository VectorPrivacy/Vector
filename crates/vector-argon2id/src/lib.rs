//! Argon2id v1.3 (RFC 9106), one lane, on the widest vectors the processor has: the PIN unlock.
//!
//! One lane because every stored parameter set has one. The output is byte for byte the
//! reference's: an account's key depends on it.
//!
//! The reference block of the next step is fetched while the current one is still mixing: its
//! index is known as soon as the first column is done.

use blake2::digest::{Update, VariableOutput};
use blake2::Blake2bVar;
use zeroize::Zeroize;

const WORDS: usize = 128;
const SLICES: usize = 4;
const VERSION: u32 = 0x13;
const ARGON2ID: u32 = 2;

/// One KiB of the working memory.
#[repr(C, align(64))]
pub struct Block(pub [u64; WORDS]);

impl Block {
    pub const ZERO: Block = Block([0; WORDS]);
}

impl Zeroize for Block {
    fn zeroize(&mut self) {
        self.0.zeroize();
    }
}

/// The code path a derive runs on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Engine {
    #[cfg(target_arch = "x86_64")]
    Avx512,
    #[cfg(target_arch = "x86_64")]
    Avx2,
    /// NEON with the SHA-3 extension, whose XAR is the XOR and rotate in one.
    #[cfg(target_arch = "aarch64")]
    NeonXar,
    #[cfg(target_arch = "aarch64")]
    Neon,
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    Wasm,
    #[cfg(all(target_arch = "arm", any(target_os = "android", all(test, target_os = "linux"))))]
    Neon32,
    Scalar,
}

impl Engine {
    /// Every path this processor can run, fastest first.
    pub fn available() -> Vec<Engine> {
        let mut out = Vec::new();
        #[cfg(target_arch = "x86_64")]
        {
            if std::arch::is_x86_feature_detected!("avx512f") {
                out.push(Engine::Avx512);
            }
            if std::arch::is_x86_feature_detected!("avx2") {
                out.push(Engine::Avx2);
            }
        }
        #[cfg(target_arch = "aarch64")]
        {
            if std::arch::is_aarch64_feature_detected!("sha3") {
                out.push(Engine::NeonXar);
            }
            out.push(Engine::Neon);
        }
        #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
        out.push(Engine::Wasm);
        #[cfg(all(target_arch = "arm", any(target_os = "android", all(test, target_os = "linux"))))]
        out.push(Engine::Neon32);
        out.push(Engine::Scalar);
        out
    }
}

/// Derive `out` from `password` and `salt` over `memory` (one block per KiB of memory cost,
/// rounded down to a multiple of four) in `passes` passes. The caller wipes `memory`.
///
/// False when the inputs are outside RFC 9106's bounds, leaving `out` untouched.
pub fn derive(password: &[u8], salt: &[u8], passes: u32, memory: &mut [Block], out: &mut [u8]) -> bool {
    derive_with(Engine::available()[0], password, salt, passes, memory, out)
}

/// [`derive`] on a chosen engine, which must be one of [`Engine::available`].
pub fn derive_with(engine: Engine, password: &[u8], salt: &[u8], passes: u32, memory: &mut [Block], out: &mut [u8]) -> bool {
    // H0 names the memory asked for; the walk uses what rounds down from it.
    let asked = memory.len();
    let len = asked / SLICES * SLICES;
    let fits = |n: usize| u32::try_from(n).is_ok();
    if len < 8 || !fits(asked) || passes == 0 || salt.len() < 8 || out.len() < 4 || !fits(password.len()) || !fits(salt.len()) || !fits(out.len()) {
        return false;
    }
    assert!(Engine::available().contains(&engine), "an engine this processor lacks");
    let memory = &mut memory[..len];

    let mut h0 = [0u8; 72];
    hash(
        &mut h0[..64],
        &[
            &1u32.to_le_bytes(),
            &(out.len() as u32).to_le_bytes(),
            &(asked as u32).to_le_bytes(),
            &passes.to_le_bytes(),
            &VERSION.to_le_bytes(),
            &ARGON2ID.to_le_bytes(),
            &(password.len() as u32).to_le_bytes(),
            password,
            &(salt.len() as u32).to_le_bytes(),
            salt,
            &0u32.to_le_bytes(),
            &0u32.to_le_bytes(),
        ],
    );
    let mut bytes = [0u8; WORDS * 8];
    for (i, block) in memory.iter_mut().take(2).enumerate() {
        h0[64..68].copy_from_slice(&(i as u32).to_le_bytes());
        long_hash(&mut bytes, &h0);
        for (word, b) in block.0.iter_mut().zip(bytes.chunks_exact(8)) {
            *word = u64::from_le_bytes(b.try_into().expect("8 bytes"));
        }
    }
    h0.zeroize();

    // SAFETY: `engine` is one this processor has, checked above.
    unsafe {
        match engine {
            #[cfg(target_arch = "x86_64")]
            Engine::Avx512 => x86::fill_avx512(memory, passes),
            #[cfg(target_arch = "x86_64")]
            Engine::Avx2 => x86::fill_avx2(memory, passes),
            #[cfg(target_arch = "aarch64")]
            Engine::NeonXar => arm::fill_xar(memory, passes),
            #[cfg(target_arch = "aarch64")]
            Engine::Neon => arm::fill_neon(memory, passes),
            #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
            Engine::Wasm => wasm::fill_wasm(memory, passes),
            #[cfg(all(target_arch = "arm", any(target_os = "android", all(test, target_os = "linux"))))]
            Engine::Neon32 => arm32::fill_neon32(memory, passes),
            Engine::Scalar => scalar::fill_scalar(memory, passes),
        }
    }

    for (b, word) in bytes.chunks_exact_mut(8).zip(&memory[len - 1].0) {
        b.copy_from_slice(&word.to_le_bytes());
    }
    long_hash(out, &bytes);
    bytes.zeroize();
    true
}

/// BLAKE2b of `parts` at the output's length, which is at most 64 bytes.
fn hash(out: &mut [u8], parts: &[&[u8]]) {
    let mut h = Blake2bVar::new(out.len()).expect("1 to 64 bytes");
    for part in parts {
        h.update(part);
    }
    h.finalize_variable(out).expect("the length it was made with");
}

/// RFC 9106's H': BLAKE2b at any length.
fn long_hash(out: &mut [u8], input: &[u8]) {
    let length = (out.len() as u32).to_le_bytes();
    if out.len() <= 64 {
        hash(out, &[&length, input]);
        return;
    }
    let mut v = [0u8; 64];
    hash(&mut v, &[&length, input]);
    out[..32].copy_from_slice(&v[..32]);
    let mut at = 32;
    while out.len() - at > 64 {
        let prev = v;
        hash(&mut v, &[&prev]);
        out[at..at + 32].copy_from_slice(&v[..32]);
        at += 32;
    }
    let prev = v;
    hash(&mut out[at..], &[&prev]);
    v.zeroize();
}

/// Fetch a block's lines ahead of the step that reads it.
#[inline(always)]
fn prefetch(block: *const Block) {
    let base = block as *const u8;
    for line in (0..WORDS * 8).step_by(64) {
        // SAFETY: a prefetch reads nothing the program can observe, and the pointer stays
        // inside one block.
        unsafe {
            let at = base.add(line);
            #[cfg(target_arch = "x86_64")]
            std::arch::x86_64::_mm_prefetch(at as *const i8, std::arch::x86_64::_MM_HINT_T0);
            #[cfg(target_arch = "aarch64")]
            std::arch::asm!("prfm pldl1keep, [{0}]", in(reg) at, options(nostack, preserves_flags, readonly));
            #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
            let _ = at;
        }
    }
}

/// Where in the lane the step at `index` of `slice` reads, from its 64 random bits' low half.
#[inline(always)]
fn reference(rand: u64, pass: u32, slice: usize, index: usize, len: usize) -> usize {
    let segment = len / SLICES;
    let (area, start) = if pass == 0 {
        (slice * segment + index - 1, 0)
    } else {
        (len - segment + index - 1, (slice + 1) % SLICES * segment)
    };
    let j = rand & 0xffff_ffff;
    let x = (j * j) >> 32;
    let y = (area as u64 * x) >> 32;
    let at = start + area - 1 - y as usize;
    if at >= len { at - len } else { at }
}

/// The passes over the lane, for one engine's compression. `compress(prev, rf, out, xor, early)`
/// writes G(prev, rf) to `out`, XORed onto it when `xor`, and calls `early` with the result's
/// first word as soon as it has it.
macro_rules! fill {
    ($(#[$attr:meta])* $name:ident, $compress:path) => {
        $(#[$attr])*
        pub(super) unsafe fn $name(memory: &mut [Block], passes: u32) {
            let len = memory.len();
            let segment = len / SLICES;
            let base = memory.as_mut_ptr();
            let zero = Block::ZERO;
            let mut input = Block::ZERO;
            let mut addresses = Block::ZERO;
            for pass in 0..passes {
                for slice in 0..SLICES {
                    // The first half of the first pass reads in an order the password can't
                    // change; the rest reads by the block before.
                    let independent = pass == 0 && slice < SLICES / 2;
                    let first = if pass == 0 && slice == 0 { 2 } else { 0 };
                    if independent {
                        input = Block::ZERO;
                        input.0[..6].copy_from_slice(&[
                            u64::from(pass),
                            0,
                            slice as u64,
                            len as u64,
                            u64::from(passes),
                            u64::from(ARGON2ID),
                        ]);
                    }
                    let next_addresses = |addresses: &mut Block, input: &mut Block| {
                        input.0[6] += 1;
                        let mut mid = Block::ZERO;
                        // SAFETY: two distinct local blocks in, a third out.
                        unsafe {
                            $compress(&zero, input, &mut mid, false, |_| {});
                            $compress(&zero, &mid, addresses, false, |_| {});
                        }
                    };
                    if independent && first % WORDS != 0 {
                        next_addresses(&mut addresses, &mut input);
                    }
                    let start = slice * segment;
                    // SAFETY: every index below `len`; `out` is never `prev` or `rf`, as the
                    // reference area excludes the block being written and the one before it.
                    let mut rf = {
                        let at = start + first;
                        let prev = if at == 0 { len - 1 } else { at - 1 };
                        if independent {
                            0
                        } else {
                            reference(unsafe { (*base.add(prev)).0[0] }, pass, slice, first, len)
                        }
                    };
                    for index in first..segment {
                        let at = start + index;
                        let prev = if at == 0 { len - 1 } else { at - 1 };
                        if independent {
                            if index % WORDS == 0 {
                                next_addresses(&mut addresses, &mut input);
                            }
                            rf = reference(addresses.0[index % WORDS], pass, slice, index, len);
                            // Known well ahead here, so fetched well ahead.
                            let ahead = index + 2;
                            if ahead < segment && ahead % WORDS != 0 && ahead / WORDS == index / WORDS {
                                prefetch(unsafe { base.add(reference(addresses.0[ahead % WORDS], pass, slice, ahead, len)) });
                            }
                        }
                        let mut upcoming = 0;
                        unsafe {
                            $compress(&*base.add(prev), &*base.add(rf), base.add(at), pass > 0, |word| {
                                if !independent && index + 1 < segment {
                                    upcoming = reference(word, pass, slice, index + 1, len);
                                    prefetch(base.add(upcoming));
                                }
                            });
                        }
                        if !independent {
                            rf = upcoming;
                        }
                    }
                }
            }
        }
    };
}

/// A vector of 64-bit words, each mixed apart from the others.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64", all(target_arch = "wasm32", target_feature = "simd128")))]
trait Lane: Copy {
    /// `x + y + 2 * lo32(x) * lo32(y)`.
    unsafe fn blamka(x: Self, y: Self) -> Self;
    unsafe fn xor_ror32(x: Self, y: Self) -> Self;
    unsafe fn xor_ror24(x: Self, y: Self) -> Self;
    unsafe fn xor_ror16(x: Self, y: Self) -> Self;
    unsafe fn xor_ror63(x: Self, y: Self) -> Self;
}

/// BLAKE2b's G with BlaMka's addition, over `K` independent sets at once so the processor has
/// more than one chain to run.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64", all(target_arch = "wasm32", target_feature = "simd128")))]
#[inline(always)]
unsafe fn g<L: Lane, const K: usize>(a: &mut [L; K], b: &mut [L; K], c: &mut [L; K], d: &mut [L; K]) {
    // SAFETY: the caller's target features cover `L`.
    unsafe {
        for k in 0..K {
            a[k] = L::blamka(a[k], b[k]);
        }
        for k in 0..K {
            d[k] = L::xor_ror32(d[k], a[k]);
        }
        for k in 0..K {
            c[k] = L::blamka(c[k], d[k]);
        }
        for k in 0..K {
            b[k] = L::xor_ror24(b[k], c[k]);
        }
        for k in 0..K {
            a[k] = L::blamka(a[k], b[k]);
        }
        for k in 0..K {
            d[k] = L::xor_ror16(d[k], a[k]);
        }
        for k in 0..K {
            c[k] = L::blamka(c[k], d[k]);
        }
        for k in 0..K {
            b[k] = L::xor_ror63(b[k], c[k]);
        }
    }
}

mod scalar {
    use super::*;

    #[inline(always)]
    fn gb(v: &mut [u64; 16], a: usize, b: usize, c: usize, d: usize) {
        let mix = |x: u64, y: u64| x.wrapping_add(y).wrapping_add(2u64.wrapping_mul((x & 0xffff_ffff) * (y & 0xffff_ffff)));
        v[a] = mix(v[a], v[b]);
        v[d] = (v[d] ^ v[a]).rotate_right(32);
        v[c] = mix(v[c], v[d]);
        v[b] = (v[b] ^ v[c]).rotate_right(24);
        v[a] = mix(v[a], v[b]);
        v[d] = (v[d] ^ v[a]).rotate_right(16);
        v[c] = mix(v[c], v[d]);
        v[b] = (v[b] ^ v[c]).rotate_right(63);
    }

    #[inline(always)]
    fn round(z: &mut [u64; WORDS], at: impl Fn(usize) -> usize) {
        let mut v: [u64; 16] = std::array::from_fn(|i| z[at(i)]);
        gb(&mut v, 0, 4, 8, 12);
        gb(&mut v, 1, 5, 9, 13);
        gb(&mut v, 2, 6, 10, 14);
        gb(&mut v, 3, 7, 11, 15);
        gb(&mut v, 0, 5, 10, 15);
        gb(&mut v, 1, 6, 11, 12);
        gb(&mut v, 2, 7, 8, 13);
        gb(&mut v, 3, 4, 9, 14);
        for (i, v) in v.into_iter().enumerate() {
            z[at(i)] = v;
        }
    }

    #[inline(always)]
    pub(super) unsafe fn compress(prev: &Block, rf: &Block, out: *mut Block, xor: bool, early: impl FnOnce(u64)) {
        let mut r = [0u64; WORDS];
        for i in 0..WORDS {
            r[i] = prev.0[i] ^ rf.0[i];
        }
        let mut z = r;
        for row in 0..8 {
            round(&mut z, |i| 16 * row + i);
        }
        // SAFETY: the caller's `out` is a block of its own.
        let out = unsafe { &mut (*out).0 };
        round(&mut z, |i| 16 * (i / 2) + (i % 2));
        early(z[0] ^ r[0] ^ if xor { out[0] } else { 0 });
        for column in 1..8 {
            round(&mut z, |i| 2 * column + (i % 2) + 16 * (i / 2));
        }
        for i in 0..WORDS {
            out[i] = z[i] ^ r[i] ^ if xor { out[i] } else { 0 };
        }
    }

    fill!(fill_scalar, compress);
}

#[cfg(target_arch = "aarch64")]
mod arm {
    use super::*;
    use std::arch::aarch64::*;

    /// How a NEON lane rotates: shifts alone, or the SHA-3 extension's XAR.
    macro_rules! neon {
        ($lane:ident, $compress:ident, $features:literal, $x32:expr, $x24:expr, $x16:expr, $x63:expr) => {
            #[derive(Clone, Copy)]
            struct $lane(uint64x2_t);

            impl Lane for $lane {
                #[inline(always)]
                unsafe fn blamka(x: Self, y: Self) -> Self {
                    unsafe {
                        let product = vmull_u32(vmovn_u64(x.0), vmovn_u64(y.0));
                        Self(vaddq_u64(vaddq_u64(x.0, y.0), vaddq_u64(product, product)))
                    }
                }
                #[inline(always)]
                unsafe fn xor_ror32(x: Self, y: Self) -> Self {
                    unsafe { Self($x32(x.0, y.0)) }
                }
                #[inline(always)]
                unsafe fn xor_ror24(x: Self, y: Self) -> Self {
                    unsafe { Self($x24(x.0, y.0)) }
                }
                #[inline(always)]
                unsafe fn xor_ror16(x: Self, y: Self) -> Self {
                    unsafe { Self($x16(x.0, y.0)) }
                }
                #[inline(always)]
                unsafe fn xor_ror63(x: Self, y: Self) -> Self {
                    unsafe { Self($x63(x.0, y.0)) }
                }
            }

            #[inline]
            #[target_feature(enable = $features)]
            pub(super) unsafe fn $compress(prev: &Block, rf: &Block, out: *mut Block, xor: bool, early: impl FnOnce(u64)) {
                // SAFETY: loads and stores stay within three whole blocks.
                unsafe {
                    let (p, f) = (prev.0.as_ptr(), rf.0.as_ptr());
                    let out = out as *mut u64;
                    let mut r = [vdupq_n_u64(0); 64];
                    for i in 0..64 {
                        r[i] = veorq_u64(vld1q_u64(p.add(2 * i)), vld1q_u64(f.add(2 * i)));
                    }
                    let mut z = r;
                    // Rows: register j of row i holds words 16i + 2j and the next.
                    for row in z.chunks_exact_mut(8) {
                        let mut a = [$lane(row[0]), $lane(row[1])];
                        let mut b = [$lane(row[2]), $lane(row[3])];
                        let mut c = [$lane(row[4]), $lane(row[5])];
                        let mut d = [$lane(row[6]), $lane(row[7])];
                        permute!($lane, a, b, c, d);
                        for k in 0..2 {
                            (row[k], row[2 + k], row[4 + k], row[6 + k]) = (a[k].0, b[k].0, c[k].0, d[k].0);
                        }
                    }
                    // Columns: column i is register i of every row.
                    let mut early = Some(early);
                    for i in 0..8 {
                        let mut a = [$lane(z[i]), $lane(z[8 + i])];
                        let mut b = [$lane(z[16 + i]), $lane(z[24 + i])];
                        let mut c = [$lane(z[32 + i]), $lane(z[40 + i])];
                        let mut d = [$lane(z[48 + i]), $lane(z[56 + i])];
                        permute!($lane, a, b, c, d);
                        let done = [a[0].0, a[1].0, b[0].0, b[1].0, c[0].0, c[1].0, d[0].0, d[1].0];
                        for (row, v) in done.into_iter().enumerate() {
                            let at = 2 * (8 * row + i);
                            let mut v = veorq_u64(v, r[8 * row + i]);
                            if xor {
                                v = veorq_u64(v, vld1q_u64(out.add(at)));
                            }
                            vst1q_u64(out.add(at), v);
                        }
                        if let Some(early) = early.take() {
                            early(*out);
                        }
                    }
                }
            }
        };
    }

    /// One Argon2 round over two sets of four registers: columns, then diagonals.
    macro_rules! permute {
        ($lane:ident, $a:ident, $b:ident, $c:ident, $d:ident) => {{
            g(&mut $a, &mut $b, &mut $c, &mut $d);
            let mut b = [$lane(vextq_u64(($b)[0].0, ($b)[1].0, 1)), $lane(vextq_u64(($b)[1].0, ($b)[0].0, 1))];
            let mut c = [($c)[1], ($c)[0]];
            let mut d = [$lane(vextq_u64(($d)[1].0, ($d)[0].0, 1)), $lane(vextq_u64(($d)[0].0, ($d)[1].0, 1))];
            g(&mut $a, &mut b, &mut c, &mut d);
            $b = [$lane(vextq_u64(b[1].0, b[0].0, 1)), $lane(vextq_u64(b[0].0, b[1].0, 1))];
            $c = [c[1], c[0]];
            $d = [$lane(vextq_u64(d[0].0, d[1].0, 1)), $lane(vextq_u64(d[1].0, d[0].0, 1))];
        }};
    }

    #[inline(always)]
    unsafe fn ror32(x: uint64x2_t, y: uint64x2_t) -> uint64x2_t {
        unsafe { vreinterpretq_u64_u32(vrev64q_u32(vreinterpretq_u32_u64(veorq_u64(x, y)))) }
    }

    /// Shift right and insert: a rotate in two instructions.
    macro_rules! sri {
        ($name:ident, $n:literal, $left:literal) => {
            #[inline(always)]
            unsafe fn $name(x: uint64x2_t, y: uint64x2_t) -> uint64x2_t {
                unsafe {
                    let v = veorq_u64(x, y);
                    vsriq_n_u64(vshlq_n_u64(v, $left), v, $n)
                }
            }
        };
    }
    sri!(ror24, 24, 40);
    sri!(ror16, 16, 48);

    #[inline(always)]
    unsafe fn ror63(x: uint64x2_t, y: uint64x2_t) -> uint64x2_t {
        unsafe {
            let v = veorq_u64(x, y);
            veorq_u64(vshrq_n_u64(v, 63), vaddq_u64(v, v))
        }
    }

    neon!(Neon, compress_neon, "neon", ror32, ror24, ror16, ror63);
    neon!(Xar, compress_xar, "neon,sha3", |x, y| vxarq_u64::<32>(x, y), |x, y| vxarq_u64::<24>(x, y), |x, y| vxarq_u64::<16>(x, y), |x, y| vxarq_u64::<63>(x, y));

    fill!(#[target_feature(enable = "neon")] fill_neon, compress_neon);
    fill!(#[target_feature(enable = "neon,sha3")] fill_xar, compress_xar);
}

/// 32-bit Android, where every 64-bit operation is a pair of instructions without NEON. Arm32
/// NEON intrinsics are unstable, hence `asm!`.
#[cfg(all(target_arch = "arm", any(target_os = "android", all(test, target_os = "linux"))))]
mod arm32 {
    use super::*;

    /// `a = a + b + 2 * lo32(a) * lo32(b)` on two register pairs at once.
    macro_rules! blamka {
        ($a0:literal, $b0:literal, $a1:literal, $b1:literal) => {
            concat!(
                "vmovn.i64 d16, ", $a0, "\n",
                "vmovn.i64 d17, ", $b0, "\n",
                "vmovn.i64 d18, ", $a1, "\n",
                "vmovn.i64 d19, ", $b1, "\n",
                "vmull.u32 q10, d16, d17\n",
                "vmull.u32 q11, d18, d19\n",
                "vadd.i64 ", $a0, ", ", $a0, ", ", $b0, "\n",
                "vadd.i64 ", $a1, ", ", $a1, ", ", $b1, "\n",
                "vadd.i64 q10, q10, q10\n",
                "vadd.i64 q11, q11, q11\n",
                "vadd.i64 ", $a0, ", ", $a0, ", q10\n",
                "vadd.i64 ", $a1, ", ", $a1, ", q11\n",
            )
        };
    }

    macro_rules! ror32 {
        ($d0:literal, $a0:literal, $d1:literal, $a1:literal) => {
            concat!(
                "veor ", $d0, ", ", $d0, ", ", $a0, "\n",
                "veor ", $d1, ", ", $d1, ", ", $a1, "\n",
                "vrev64.32 ", $d0, ", ", $d0, "\n",
                "vrev64.32 ", $d1, ", ", $d1, "\n",
            )
        };
    }

    /// XOR, then a rotate as a shift and an insert.
    macro_rules! ror {
        ($n:literal, $left:literal, $d0:literal, $a0:literal, $d1:literal, $a1:literal) => {
            concat!(
                "veor q12, ", $d0, ", ", $a0, "\n",
                "veor q13, ", $d1, ", ", $a1, "\n",
                "vshr.u64 ", $d0, ", q12, #", $n, "\n",
                "vshr.u64 ", $d1, ", q13, #", $n, "\n",
                "vsli.64 ", $d0, ", q12, #", $left, "\n",
                "vsli.64 ", $d1, ", q13, #", $left, "\n",
            )
        };
    }

    /// G over (q0,q2,q4,q6) and (q1,q3,q5,q7).
    macro_rules! g {
        () => {
            concat!(
                blamka!("q0", "q2", "q1", "q3"),
                ror32!("q6", "q0", "q7", "q1"),
                blamka!("q4", "q6", "q5", "q7"),
                ror!("24", "40", "q2", "q4", "q3", "q5"),
                blamka!("q0", "q2", "q1", "q3"),
                ror!("16", "48", "q6", "q0", "q7", "q1"),
                blamka!("q4", "q6", "q5", "q7"),
                ror!("63", "1", "q2", "q4", "q3", "q5"),
            )
        };
    }

    /// One Argon2 round over the eight 16-byte pieces `stride` bytes apart from `at`, in place.
    #[inline(always)]
    unsafe fn permute(at: *mut u64, stride: usize) {
        // SAFETY: the caller's pieces lie within one block; every Android ARMv7 device has NEON.
        unsafe {
            core::arch::asm!(
                ".fpu neon",
                "mov {p}, {at}",
                "vld1.64 {{d0, d1}}, [{p}], {stride}",
                "vld1.64 {{d2, d3}}, [{p}], {stride}",
                "vld1.64 {{d4, d5}}, [{p}], {stride}",
                "vld1.64 {{d6, d7}}, [{p}], {stride}",
                "vld1.64 {{d8, d9}}, [{p}], {stride}",
                "vld1.64 {{d10, d11}}, [{p}], {stride}",
                "vld1.64 {{d12, d13}}, [{p}], {stride}",
                "vld1.64 {{d14, d15}}, [{p}]",
                g!(),
                // Turn b, c and d so the columns become the diagonals.
                "vext.8 q12, q2, q3, #8",
                "vext.8 q13, q3, q2, #8",
                "vext.8 q14, q7, q6, #8",
                "vext.8 q15, q6, q7, #8",
                "vswp q4, q5",
                "vmov q2, q12",
                "vmov q3, q13",
                "vmov q6, q14",
                "vmov q7, q15",
                g!(),
                "vext.8 q12, q3, q2, #8",
                "vext.8 q13, q2, q3, #8",
                "vext.8 q14, q6, q7, #8",
                "vext.8 q15, q7, q6, #8",
                "vswp q4, q5",
                "vmov q2, q12",
                "vmov q3, q13",
                "vmov q6, q14",
                "vmov q7, q15",
                "mov {p}, {at}",
                "vst1.64 {{d0, d1}}, [{p}], {stride}",
                "vst1.64 {{d2, d3}}, [{p}], {stride}",
                "vst1.64 {{d4, d5}}, [{p}], {stride}",
                "vst1.64 {{d6, d7}}, [{p}], {stride}",
                "vst1.64 {{d8, d9}}, [{p}], {stride}",
                "vst1.64 {{d10, d11}}, [{p}], {stride}",
                "vst1.64 {{d12, d13}}, [{p}], {stride}",
                "vst1.64 {{d14, d15}}, [{p}]",
                at = in(reg) at,
                stride = in(reg) stride,
                p = out(reg) _,
                // d, not q: q clobbers are ignored when the build leaves NEON off.
                out("d0") _, out("d1") _, out("d2") _, out("d3") _, out("d4") _, out("d5") _, out("d6") _, out("d7") _,
                out("d8") _, out("d9") _, out("d10") _, out("d11") _, out("d12") _, out("d13") _, out("d14") _, out("d15") _,
                out("d16") _, out("d17") _, out("d18") _, out("d19") _, out("d20") _, out("d21") _, out("d22") _, out("d23") _,
                out("d24") _, out("d25") _, out("d26") _, out("d27") _, out("d28") _, out("d29") _, out("d30") _, out("d31") _,
                options(nostack),
            );
        }
    }

    /// `dst = a ^ b` over one block.
    #[inline(always)]
    unsafe fn xor(dst: *mut u64, a: *const u64, b: *const u64) {
        // SAFETY: three whole blocks; `dst` may be `a` or `b`, as each piece is read first.
        unsafe {
            core::arch::asm!(
                ".fpu neon",
                "2:",
                "vld1.64 {{q0, q1}}, [{a}]!",
                "vld1.64 {{q2, q3}}, [{b}]!",
                "veor q0, q0, q2",
                "veor q1, q1, q3",
                "vst1.64 {{q0, q1}}, [{dst}]!",
                "subs {n}, {n}, #1",
                "bne 2b",
                dst = inout(reg) dst => _,
                a = inout(reg) a => _,
                b = inout(reg) b => _,
                n = inout(reg) WORDS / 4 => _,
                out("d0") _, out("d1") _, out("d2") _, out("d3") _, out("d4") _, out("d5") _, out("d6") _, out("d7") _,
                options(nostack),
            );
        }
    }

    #[inline]
    pub(super) unsafe fn compress(prev: &Block, rf: &Block, out: *mut Block, xor_out: bool, early: impl FnOnce(u64)) {
        let mut r = Block::ZERO;
        let mut z = Block::ZERO;
        let out = out as *mut u64;
        // SAFETY: whole blocks throughout, and pieces within them.
        unsafe {
            let (r, z) = (r.0.as_mut_ptr(), z.0.as_mut_ptr());
            xor(r, prev.0.as_ptr(), rf.0.as_ptr());
            std::ptr::copy_nonoverlapping(r, z, WORDS);
            for row in 0..8 {
                permute(z.add(16 * row), 16);
            }
            permute(z, 128);
            early(*z ^ *r ^ if xor_out { *out } else { 0 });
            for column in 1..8 {
                permute(z.add(2 * column), 128);
            }
            if xor_out {
                xor(r, r, out);
            }
            xor(out, z, r);
        }
    }

    fill!(fill_neon32, compress);
}

#[cfg(target_arch = "x86_64")]
mod x86 {
    use super::*;
    use std::arch::x86_64::*;

    #[derive(Clone, Copy)]
    struct Ymm(__m256i);

    impl Lane for Ymm {
        #[inline(always)]
        unsafe fn blamka(x: Self, y: Self) -> Self {
            unsafe {
                let product = _mm256_mul_epu32(x.0, y.0);
                Self(_mm256_add_epi64(_mm256_add_epi64(x.0, y.0), _mm256_add_epi64(product, product)))
            }
        }
        #[inline(always)]
        unsafe fn xor_ror32(x: Self, y: Self) -> Self {
            unsafe { Self(_mm256_shuffle_epi32(_mm256_xor_si256(x.0, y.0), 0b10_11_00_01)) }
        }
        #[inline(always)]
        unsafe fn xor_ror24(x: Self, y: Self) -> Self {
            unsafe {
                let by = _mm256_setr_epi8(3, 4, 5, 6, 7, 0, 1, 2, 11, 12, 13, 14, 15, 8, 9, 10, 3, 4, 5, 6, 7, 0, 1, 2, 11, 12, 13, 14, 15, 8, 9, 10);
                Self(_mm256_shuffle_epi8(_mm256_xor_si256(x.0, y.0), by))
            }
        }
        #[inline(always)]
        unsafe fn xor_ror16(x: Self, y: Self) -> Self {
            unsafe {
                let by = _mm256_setr_epi8(2, 3, 4, 5, 6, 7, 0, 1, 10, 11, 12, 13, 14, 15, 8, 9, 2, 3, 4, 5, 6, 7, 0, 1, 10, 11, 12, 13, 14, 15, 8, 9);
                Self(_mm256_shuffle_epi8(_mm256_xor_si256(x.0, y.0), by))
            }
        }
        #[inline(always)]
        unsafe fn xor_ror63(x: Self, y: Self) -> Self {
            unsafe {
                let v = _mm256_xor_si256(x.0, y.0);
                Self(_mm256_xor_si256(_mm256_srli_epi64(v, 63), _mm256_add_epi64(v, v)))
            }
        }
    }

    /// One round over two sets of four registers, each a quarter of a set of sixteen words.
    #[inline(always)]
    unsafe fn permute_avx2(a: &mut [Ymm; 2], b: &mut [Ymm; 2], c: &mut [Ymm; 2], d: &mut [Ymm; 2]) {
        unsafe {
            g(a, b, c, d);
            for k in 0..2 {
                b[k].0 = _mm256_permute4x64_epi64(b[k].0, 0b00_11_10_01);
                c[k].0 = _mm256_permute4x64_epi64(c[k].0, 0b01_00_11_10);
                d[k].0 = _mm256_permute4x64_epi64(d[k].0, 0b10_01_00_11);
            }
            g(a, b, c, d);
            for k in 0..2 {
                b[k].0 = _mm256_permute4x64_epi64(b[k].0, 0b10_01_00_11);
                c[k].0 = _mm256_permute4x64_epi64(c[k].0, 0b01_00_11_10);
                d[k].0 = _mm256_permute4x64_epi64(d[k].0, 0b00_11_10_01);
            }
        }
    }

    #[inline]
    #[target_feature(enable = "avx2")]
    pub(super) unsafe fn compress_avx2(prev: &Block, rf: &Block, out: *mut Block, xor: bool, early: impl FnOnce(u64)) {
        // SAFETY: blocks are 64-byte aligned, and every offset is below their 32 registers.
        unsafe {
            let (p, f) = (prev.0.as_ptr() as *const __m256i, rf.0.as_ptr() as *const __m256i);
            let out = out as *mut __m256i;
            let mut r = [_mm256_setzero_si256(); 32];
            for i in 0..32 {
                r[i] = _mm256_xor_si256(_mm256_load_si256(p.add(i)), _mm256_load_si256(f.add(i)));
            }
            let mut z = r;
            // Two rows at a time.
            for rows in z.chunks_exact_mut(8) {
                let mut a = [Ymm(rows[0]), Ymm(rows[4])];
                let mut b = [Ymm(rows[1]), Ymm(rows[5])];
                let mut c = [Ymm(rows[2]), Ymm(rows[6])];
                let mut d = [Ymm(rows[3]), Ymm(rows[7])];
                permute_avx2(&mut a, &mut b, &mut c, &mut d);
                for k in 0..2 {
                    (rows[4 * k], rows[4 * k + 1], rows[4 * k + 2], rows[4 * k + 3]) = (a[k].0, b[k].0, c[k].0, d[k].0);
                }
            }
            // Two columns at a time: each register of a row holds a pair of words of both.
            let mut early = Some(early);
            for j in 0..4 {
                let mut v = [[Ymm(_mm256_setzero_si256()); 2]; 4];
                for (q, set) in v.iter_mut().enumerate() {
                    let (upper, lower) = (z[8 * q + j], z[8 * q + 4 + j]);
                    set[0] = Ymm(_mm256_permute2x128_si256(upper, lower, 0x20));
                    set[1] = Ymm(_mm256_permute2x128_si256(upper, lower, 0x31));
                }
                let [mut a, mut b, mut c, mut d] = v;
                permute_avx2(&mut a, &mut b, &mut c, &mut d);
                for (q, set) in [a, b, c, d].into_iter().enumerate() {
                    for (half, at) in [(0x20, 8 * q + j), (0x31, 8 * q + 4 + j)] {
                        let mut v = if half == 0x20 {
                            _mm256_permute2x128_si256(set[0].0, set[1].0, 0x20)
                        } else {
                            _mm256_permute2x128_si256(set[0].0, set[1].0, 0x31)
                        };
                        v = _mm256_xor_si256(v, r[at]);
                        if xor {
                            v = _mm256_xor_si256(v, _mm256_load_si256(out.add(at)));
                        }
                        _mm256_store_si256(out.add(at), v);
                    }
                }
                if let Some(early) = early.take() {
                    early(*(out as *const u64));
                }
            }
        }
    }

    #[derive(Clone, Copy)]
    struct Zmm(__m512i);

    impl Lane for Zmm {
        #[inline(always)]
        unsafe fn blamka(x: Self, y: Self) -> Self {
            unsafe {
                let product = _mm512_mul_epu32(x.0, y.0);
                Self(_mm512_add_epi64(_mm512_add_epi64(x.0, y.0), _mm512_add_epi64(product, product)))
            }
        }
        #[inline(always)]
        unsafe fn xor_ror32(x: Self, y: Self) -> Self {
            unsafe { Self(_mm512_ror_epi64(_mm512_xor_si512(x.0, y.0), 32)) }
        }
        #[inline(always)]
        unsafe fn xor_ror24(x: Self, y: Self) -> Self {
            unsafe { Self(_mm512_ror_epi64(_mm512_xor_si512(x.0, y.0), 24)) }
        }
        #[inline(always)]
        unsafe fn xor_ror16(x: Self, y: Self) -> Self {
            unsafe { Self(_mm512_ror_epi64(_mm512_xor_si512(x.0, y.0), 16)) }
        }
        #[inline(always)]
        unsafe fn xor_ror63(x: Self, y: Self) -> Self {
            unsafe { Self(_mm512_ror_epi64(_mm512_xor_si512(x.0, y.0), 63)) }
        }
    }

    /// One round over `K` sets at once. Each register holds four words of two sets of sixteen,
    /// so the diagonals turn within each 256-bit half.
    #[inline(always)]
    unsafe fn permute_avx512<const K: usize>(a: &mut [Zmm; K], b: &mut [Zmm; K], c: &mut [Zmm; K], d: &mut [Zmm; K]) {
        unsafe {
            g(a, b, c, d);
            for k in 0..K {
                b[k].0 = _mm512_permutex_epi64(b[k].0, 0b00_11_10_01);
                c[k].0 = _mm512_permutex_epi64(c[k].0, 0b01_00_11_10);
                d[k].0 = _mm512_permutex_epi64(d[k].0, 0b10_01_00_11);
            }
            g(a, b, c, d);
            for k in 0..K {
                b[k].0 = _mm512_permutex_epi64(b[k].0, 0b10_01_00_11);
                c[k].0 = _mm512_permutex_epi64(c[k].0, 0b01_00_11_10);
                d[k].0 = _mm512_permutex_epi64(d[k].0, 0b00_11_10_01);
            }
        }
    }

    #[inline]
    #[target_feature(enable = "avx512f")]
    pub(super) unsafe fn compress_avx512(prev: &Block, rf: &Block, out: *mut Block, xor: bool, early: impl FnOnce(u64)) {
        // SAFETY: blocks are 64-byte aligned, and every offset is below their 16 registers.
        unsafe {
            let (p, f) = (prev.0.as_ptr() as *const __m512i, rf.0.as_ptr() as *const __m512i);
            let out = out as *mut __m512i;
            let mut r = [_mm512_setzero_si512(); 16];
            for i in 0..16 {
                r[i] = _mm512_xor_si512(_mm512_load_si512(p.add(i)), _mm512_load_si512(f.add(i)));
            }
            let mut z = r;
            // All eight rows at once, two to a set of registers.
            let zero = Zmm(_mm512_setzero_si512());
            let (mut a, mut b, mut c, mut d) = ([zero; 4], [zero; 4], [zero; 4], [zero; 4]);
            for k in 0..4 {
                let (lo0, hi0, lo1, hi1) = (z[4 * k], z[4 * k + 1], z[4 * k + 2], z[4 * k + 3]);
                a[k] = Zmm(_mm512_shuffle_i64x2(lo0, lo1, 0x44));
                b[k] = Zmm(_mm512_shuffle_i64x2(lo0, lo1, 0xee));
                c[k] = Zmm(_mm512_shuffle_i64x2(hi0, hi1, 0x44));
                d[k] = Zmm(_mm512_shuffle_i64x2(hi0, hi1, 0xee));
            }
            permute_avx512(&mut a, &mut b, &mut c, &mut d);
            for k in 0..4 {
                z[4 * k] = _mm512_shuffle_i64x2(a[k].0, b[k].0, 0x44);
                z[4 * k + 1] = _mm512_shuffle_i64x2(c[k].0, d[k].0, 0x44);
                z[4 * k + 2] = _mm512_shuffle_i64x2(a[k].0, b[k].0, 0xee);
                z[4 * k + 3] = _mm512_shuffle_i64x2(c[k].0, d[k].0, 0xee);
            }
            // Columns, four at a time: column i is 128-bit part i % 4 of each row's half i / 4.
            let near = _mm512_setr_epi64(0, 1, 8, 9, 2, 3, 10, 11);
            let far = _mm512_setr_epi64(4, 5, 12, 13, 6, 7, 14, 15);
            let upper = _mm512_setr_epi64(0, 1, 4, 5, 8, 9, 12, 13);
            let lower = _mm512_setr_epi64(2, 3, 6, 7, 10, 11, 14, 15);
            let mut early = Some(early);
            for half in 0..2 {
                let mut v = [[zero; 2]; 4];
                for (q, set) in v.iter_mut().enumerate() {
                    let (x, y) = (z[4 * q + half], z[4 * q + 2 + half]);
                    set[0] = Zmm(_mm512_permutex2var_epi64(x, near, y));
                    set[1] = Zmm(_mm512_permutex2var_epi64(x, far, y));
                }
                let [mut a, mut b, mut c, mut d] = v;
                permute_avx512(&mut a, &mut b, &mut c, &mut d);
                for (q, set) in [a, b, c, d].into_iter().enumerate() {
                    for (at, pick) in [(4 * q + half, upper), (4 * q + 2 + half, lower)] {
                        let mut v = _mm512_xor_si512(_mm512_permutex2var_epi64(set[0].0, pick, set[1].0), r[at]);
                        if xor {
                            v = _mm512_xor_si512(v, _mm512_load_si512(out.add(at)));
                        }
                        _mm512_store_si512(out.add(at), v);
                    }
                }
                if let Some(early) = early.take() {
                    early(*(out as *const u64));
                }
            }
        }
    }

    fill!(#[target_feature(enable = "avx2")] fill_avx2, compress_avx2);
    fill!(#[target_feature(enable = "avx512f")] fill_avx512, compress_avx512);
}

#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
mod wasm {
    use super::*;
    use std::arch::wasm32::*;

    #[derive(Clone, Copy)]
    struct Pair(v128);

    impl Lane for Pair {
        #[inline(always)]
        unsafe fn blamka(x: Self, y: Self) -> Self {
            let low = |v| i32x4_shuffle::<0, 2, 0, 2>(v, v);
            let product = u64x2_extmul_low_u32x4(low(x.0), low(y.0));
            Self(u64x2_add(u64x2_add(x.0, y.0), u64x2_add(product, product)))
        }
        #[inline(always)]
        unsafe fn xor_ror32(x: Self, y: Self) -> Self {
            let v = v128_xor(x.0, y.0);
            Self(i32x4_shuffle::<1, 0, 3, 2>(v, v))
        }
        #[inline(always)]
        unsafe fn xor_ror24(x: Self, y: Self) -> Self {
            let v = v128_xor(x.0, y.0);
            Self(i8x16_shuffle::<3, 4, 5, 6, 7, 0, 1, 2, 11, 12, 13, 14, 15, 8, 9, 10>(v, v))
        }
        #[inline(always)]
        unsafe fn xor_ror16(x: Self, y: Self) -> Self {
            let v = v128_xor(x.0, y.0);
            Self(i8x16_shuffle::<2, 3, 4, 5, 6, 7, 0, 1, 10, 11, 12, 13, 14, 15, 8, 9>(v, v))
        }
        #[inline(always)]
        unsafe fn xor_ror63(x: Self, y: Self) -> Self {
            let v = v128_xor(x.0, y.0);
            Self(v128_xor(u64x2_shr(v, 63), u64x2_add(v, v)))
        }
    }

    /// The two words straddling a pair of registers: the high of `x`, the low of `y`.
    #[inline(always)]
    fn straddle(x: Pair, y: Pair) -> Pair {
        Pair(i64x2_shuffle::<1, 2>(x.0, y.0))
    }

    #[inline(always)]
    unsafe fn permute(a: &mut [Pair; 2], b: &mut [Pair; 2], c: &mut [Pair; 2], d: &mut [Pair; 2]) {
        unsafe {
            g(a, b, c, d);
            let mut bd = [straddle(b[0], b[1]), straddle(b[1], b[0])];
            let mut cd = [c[1], c[0]];
            let mut dd = [straddle(d[1], d[0]), straddle(d[0], d[1])];
            g(a, &mut bd, &mut cd, &mut dd);
            *b = [straddle(bd[1], bd[0]), straddle(bd[0], bd[1])];
            *c = [cd[1], cd[0]];
            *d = [straddle(dd[0], dd[1]), straddle(dd[1], dd[0])];
        }
    }

    #[inline]
    pub(super) unsafe fn compress(prev: &Block, rf: &Block, out: *mut Block, xor: bool, early: impl FnOnce(u64)) {
        // SAFETY: loads and stores stay within three whole blocks.
        unsafe {
            let (p, f) = (prev.0.as_ptr() as *const v128, rf.0.as_ptr() as *const v128);
            let out = out as *mut v128;
            let mut r = [i64x2_splat(0); 64];
            for i in 0..64 {
                r[i] = v128_xor(v128_load(p.add(i)), v128_load(f.add(i)));
            }
            let mut z = r;
            for row in z.chunks_exact_mut(8) {
                let mut a = [Pair(row[0]), Pair(row[1])];
                let mut b = [Pair(row[2]), Pair(row[3])];
                let mut c = [Pair(row[4]), Pair(row[5])];
                let mut d = [Pair(row[6]), Pair(row[7])];
                permute(&mut a, &mut b, &mut c, &mut d);
                for k in 0..2 {
                    (row[k], row[2 + k], row[4 + k], row[6 + k]) = (a[k].0, b[k].0, c[k].0, d[k].0);
                }
            }
            let mut early = Some(early);
            for i in 0..8 {
                let mut a = [Pair(z[i]), Pair(z[8 + i])];
                let mut b = [Pair(z[16 + i]), Pair(z[24 + i])];
                let mut c = [Pair(z[32 + i]), Pair(z[40 + i])];
                let mut d = [Pair(z[48 + i]), Pair(z[56 + i])];
                permute(&mut a, &mut b, &mut c, &mut d);
                let done = [a[0].0, a[1].0, b[0].0, b[1].0, c[0].0, c[1].0, d[0].0, d[1].0];
                for (row, v) in done.into_iter().enumerate() {
                    let at = 8 * row + i;
                    let mut v = v128_xor(v, r[at]);
                    if xor {
                        v = v128_xor(v, v128_load(out.add(at)));
                    }
                    v128_store(out.add(at), v);
                }
                if let Some(early) = early.take() {
                    early(*(out as *const u64));
                }
            }
        }
    }

    fill!(fill_wasm, compress);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reference_crate(password: &[u8], salt: &[u8], passes: u32, blocks: usize, len: usize) -> Vec<u8> {
        let params = argon2::Params::new(blocks as u32, passes, 1, Some(len)).unwrap();
        let mut out = vec![0u8; len];
        argon2::Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, params)
            .hash_password_into(password, salt, &mut out)
            .unwrap();
        out
    }

    fn ours(engine: Engine, password: &[u8], salt: &[u8], passes: u32, blocks: usize, len: usize) -> Vec<u8> {
        let mut memory: Vec<Block> = (0..blocks).map(|_| Block::ZERO).collect();
        let mut out = vec![0u8; len];
        assert!(derive_with(engine, password, salt, passes, &mut memory, &mut out));
        out
    }

    /// Every path against the argon2 crate, across the shapes that change the walk: segments
    /// shorter and longer than one block of addresses, sizes that round down, several passes.
    #[test]
    fn every_engine_matches_the_reference() {
        let password = b"1234";
        let salt = b"sixteen byte slt";
        for blocks in [8, 9, 11, 12, 64, 511, 512, 513, 516, 1024, 2051, 4096] {
            for passes in [1, 2, 3, 5] {
                let expected = reference_crate(password, salt, passes, blocks, 32);
                for engine in Engine::available() {
                    assert_eq!(ours(engine, password, salt, passes, blocks, 32), expected, "{engine:?} m={blocks} t={passes}");
                }
            }
        }
    }

    #[test]
    fn every_length_matches_the_reference() {
        for (password, salt) in [(&b""[..], &b"8 bytes!"[..]), (&[0xff; 200], &[7; 64])] {
            for len in [4, 31, 32, 33, 63, 64, 65, 96, 128, 1024] {
                assert_eq!(ours(Engine::available()[0], password, salt, 2, 64, len), reference_crate(password, salt, 2, 64, len), "len {len}");
            }
        }
    }

    #[test]
    fn out_of_bounds_inputs_write_nothing() {
        let mut memory: Vec<Block> = (0..16).map(|_| Block::ZERO).collect();
        let mut out = [9u8; 32];
        assert!(!derive(b"p", b"short", 1, &mut memory, &mut out));
        assert!(!derive(b"p", b"long enough", 0, &mut memory, &mut out));
        assert!(!derive(b"p", b"long enough", 1, &mut memory[..7], &mut out));
        assert_eq!(out, [9; 32]);
    }

    /// The parameters accounts are stored under, at full size.
    #[test]
    #[ignore = "150 MB and ten passes per engine; run optimised when the kernel changes"]
    fn the_stored_parameters_match_the_reference() {
        let expected = reference_crate(b"123456", b"sixteen byte slt", 10, 150_000, 32);
        for engine in Engine::available() {
            assert_eq!(ours(engine, b"123456", b"sixteen byte slt", 10, 150_000, 32), expected, "{engine:?}");
        }
    }
}
