//! Four-bit (ggml's Q4_0) matrices times float vectors. The weights are regrouped into tiles of 16
//! rows, so a register holds a row in each lane: a whole tile with AVX-512, half of one with AVX2.
//! Arm without the dot-product instructions has its own order of them, in [`crate::q4_neon`];
//! with them, x86's order serves [`crate::q4_dot`].

/// Columns in a ggml block, which shares one scale.
const BLOCK: usize = 32;
/// Rows in a tile.
pub(crate) const TILE: usize = 16;
/// A tile's block: 16 half-float scales, then 16 rows of 32 nibbles.
pub(crate) const PACKED: usize = TILE * 2 + TILE * BLOCK / 2;
/// ggml's Q4_0 block: a half-float scale and 32 nibbles.
const Q4_BLOCK: usize = 2 + BLOCK / 2;

#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

/// The instructions [`Matrix::mul`] runs on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kernel {
    /// AVX-512 VNNI: server Intel, Ryzen 7000 and newer.
    Avx512,
    /// 256-bit AVX-VNNI: Intel's desktop and laptop chips since the 12th generation.
    AvxVnni,
    /// Everything else since Haswell and Excavator.
    Avx2,
    /// Arm without the dot-product instructions.
    Neon,
    /// Arm with them.
    Dot,
    /// Arm with the 8-bit matrix ones too.
    I8mm,
    /// A browser's 128-bit SIMD, which only [`crate::q8`] has kernels for.
    Wasm,
}

impl Kernel {
    /// Fastest first.
    pub const ALL: [Kernel; 3] = [Kernel::Avx512, Kernel::AvxVnni, Kernel::Avx2];

    pub fn available(self) -> bool {
        #[cfg(target_arch = "x86_64")]
        {
            use std::arch::is_x86_feature_detected as has;
            match self {
                Kernel::Avx512 => has!("avx512f") && has!("avx512bw") && has!("avx512vnni") && has!("f16c"),
                Kernel::AvxVnni => has!("avx2") && has!("avxvnni") && has!("fma") && has!("f16c"),
                Kernel::Avx2 => has!("avx2") && has!("fma") && has!("f16c"),
                Kernel::Neon | Kernel::Dot | Kernel::I8mm | Kernel::Wasm => false,
            }
        }
        #[cfg(target_arch = "aarch64")]
        {
            use std::arch::is_aarch64_feature_detected as has;
            match self {
                Kernel::Neon => true,
                Kernel::Dot => has!("dotprod"),
                Kernel::I8mm => has!("dotprod") && has!("i8mm"),
                _ => false,
            }
        }
        #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
        {
            cfg!(all(target_arch = "wasm32", target_feature = "simd128")) && self == Kernel::Wasm
        }
    }

    pub fn best() -> Option<Kernel> {
        #[cfg(target_arch = "aarch64")]
        return [Kernel::I8mm, Kernel::Dot, Kernel::Neon].into_iter().find(|k| k.available());
        #[cfg(not(target_arch = "aarch64"))]
        Kernel::ALL.into_iter().find(|k| k.available())
    }

    /// How [`Matrix`] orders a block's nibbles for it.
    fn order(self) -> Order {
        if self == Kernel::Neon { Order::Columns } else { Order::Fours }
    }
}

/// Nibbles within a tile's block, two to a byte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    /// Four of a row's columns side by side, as the x86 dot products take them.
    Fours,
    /// Two columns at a time, each byte one row's.
    Columns,
}

/// The order tiles are laid out in here, which a file of them depends on.
pub fn order() -> Order {
    Kernel::best().map_or(Order::Fours, Kernel::order)
}

/// Whether [`Matrix::mul`] can run here.
pub fn supported() -> bool {
    Kernel::best().is_some()
}

/// [`Matrix::tile`] eight lanes at a time. `$dot` adds a register of products to a running sum and
/// `$finish` turns that sum into one integer a lane.
#[cfg(target_arch = "x86_64")]
macro_rules! tile_256 {
    ($name:ident, $features:literal, $dot:ident, $finish:ident) => {
        #[target_feature(enable = $features)]
        // Parallel arrays indexed by vector.
        #[allow(clippy::needless_range_loop)]
        unsafe fn $name<const N: usize>(&self, x: &Vectors, first: usize, tile: usize, out: *mut f32) {
            use std::arch::x86_64::*;
            unsafe {
                let nibble = _mm256_set1_epi8(0x0F);
                let mut total = [[_mm256_setzero_ps(); N]; 2];
                let mut block = self.data.as_ptr().add(tile * self.blocks * PACKED);
                for b in 0..self.blocks {
                    let mut sum = [[_mm256_setzero_si256(); N]; 2];
                    for j in 0..4 {
                        for (half, sum) in sum.iter_mut().enumerate() {
                            let packed = _mm256_loadu_si256(block.add(TILE * 2 + j * 64 + half * 32).cast());
                            let lo = _mm256_and_si256(packed, nibble);
                            let hi = _mm256_and_si256(_mm256_srli_epi16(packed, 4), nibble);
                            for (k, sum) in sum.iter_mut().enumerate() {
                                let at = x.values.as_ptr().add(((first + k) * self.blocks + b) * BLOCK + 8 * j).cast::<i32>();
                                *sum = $dot(*sum, lo, _mm256_set1_epi32(at.read_unaligned()));
                                *sum = $dot(*sum, hi, _mm256_set1_epi32(at.add(1).read_unaligned()));
                            }
                        }
                    }
                    for (half, (total, sum)) in total.iter_mut().zip(&sum).enumerate() {
                        let scale = _mm256_cvtph_ps(_mm_loadu_si128(block.add(half * 16).cast()));
                        for (k, (total, sum)) in total.iter_mut().zip(sum).enumerate() {
                            let i = (first + k) * self.blocks + b;
                            let value = _mm256_sub_epi32($finish(*sum), _mm256_set1_epi32(x.bias[i]));
                            let s = _mm256_mul_ps(scale, _mm256_set1_ps(x.scale[i]));
                            *total = _mm256_fmadd_ps(_mm256_cvtepi32_ps(value), s, *total);
                        }
                    }
                    block = block.add(PACKED);
                }
                let row = tile * TILE;
                let left = (self.rows - row).min(TILE);
                for k in 0..N {
                    let mut lanes = [0f32; TILE];
                    _mm256_storeu_ps(lanes.as_mut_ptr(), total[0][k]);
                    _mm256_storeu_ps(lanes.as_mut_ptr().add(TILE / 2), total[1][k]);
                    std::ptr::copy_nonoverlapping(lanes.as_ptr(), out.add((first + k) * self.rows + row), left);
                }
            }
        }
    };
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,avxvnni")]
#[inline]
fn dot_vnni(sum: __m256i, u: __m256i, s: __m256i) -> __m256i {
    _mm256_dpbusd_avx_epi32(sum, u, s)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
fn keep(sum: __m256i) -> __m256i {
    sum
}

/// Sums stay in 16 bits for a whole block: eight products of nibbles and bytes reach 30480.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
fn dot_avx2(sum: __m256i, u: __m256i, s: __m256i) -> __m256i {
    _mm256_add_epi16(sum, _mm256_maddubs_epi16(u, s))
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
fn pairs(sum: __m256i) -> __m256i {
    _mm256_madd_epi16(sum, _mm256_set1_epi16(1))
}

/// Lays out whole tiles of rows (the last may be short) from `q4` into `data`.
fn pack_rows(q4: &[u8], blocks: usize, order: Order, data: &mut [u8]) {
    for (row, src) in q4.chunks_exact(blocks * Q4_BLOCK).enumerate() {
        let (tile, lane) = (row / TILE, row % TILE);
        for (b, block) in src.chunks_exact(Q4_BLOCK).enumerate() {
            let dst = &mut data[(tile * blocks + b) * PACKED..][..PACKED];
            dst[lane * 2..lane * 2 + 2].copy_from_slice(&block[..2]);
            if order == Order::Columns {
                let nibble = |i: usize| block[2 + i % 16] >> (4 * (i / 16)) & 15;
                for pair in 0..BLOCK / 2 {
                    dst[TILE * 2 + pair * TILE + lane] = nibble(2 * pair) | nibble(2 * pair + 1) << 4;
                }
                continue;
            }
            // Element `i` is the low nibble of byte `i`, or the high nibble of byte `i - 16`,
            // so four bytes at a time pair up as `vpdpbusd` wants them.
            let w = |i: usize| u32::from_le_bytes(block[2 + 4 * i..6 + 4 * i].try_into().unwrap());
            let (low, high) = (0x0F0F_0F0F, 0xF0F0_F0F0);
            let regrouped = [
                (w(0) & low) | (w(1) & low) << 4,
                (w(2) & low) | (w(3) & low) << 4,
                ((w(0) & high) >> 4) | (w(1) & high),
                ((w(2) & high) >> 4) | (w(3) & high),
            ];
            for (j, four) in regrouped.iter().enumerate() {
                dst[TILE * 2 + j * 64 + lane * 4..][..4].copy_from_slice(&four.to_le_bytes());
            }
        }
    }
}

/// Undoes [`pack_rows`].
fn unpack_rows(data: &[u8], blocks: usize, order: Order, q4: &mut [u8]) {
    for (row, dst) in q4.chunks_exact_mut(blocks * Q4_BLOCK).enumerate() {
        let (tile, lane) = (row / TILE, row % TILE);
        for (b, block) in dst.chunks_exact_mut(Q4_BLOCK).enumerate() {
            let src = &data[(tile * blocks + b) * PACKED..][..PACKED];
            block[..2].copy_from_slice(&src[lane * 2..lane * 2 + 2]);
            if order == Order::Columns {
                let nibble = |i: usize| src[TILE * 2 + i / 2 * TILE + lane] >> (4 * (i % 2)) & 15;
                for (i, byte) in block[2..].iter_mut().enumerate() {
                    *byte = nibble(i) | nibble(i + 16) << 4;
                }
                continue;
            }
            let t = |j: usize| u32::from_le_bytes(src[TILE * 2 + j * 64 + lane * 4..][..4].try_into().unwrap());
            let (low, high) = (0x0F0F_0F0F, 0xF0F0_F0F0);
            let words = [
                (t(0) & low) | (t(2) & low) << 4,
                ((t(0) & high) >> 4) | (t(2) & high),
                (t(1) & low) | (t(3) & low) << 4,
                ((t(1) & high) >> 4) | (t(3) & high),
            ];
            for (four, word) in block[2..].chunks_exact_mut(4).zip(words) {
                four.copy_from_slice(&word.to_le_bytes());
            }
        }
    }
}

/// Runs `band` on matching runs of `tiles` whole tiles, `each` bytes long in the source and in
/// what it becomes. A large matrix is shared out, which halves a model's load.
fn in_bands(tiles: usize, each: [usize; 2], from: &[u8], to: &mut [u8], band: impl Fn(&[u8], &mut [u8]) + Sync) {
    let cores = if to.len() < 1 << 20 { 1 } else { crate::cpu::cores() };
    let per = tiles.div_ceil(cores).max(1);
    let bands = from.chunks(per * each[0]).zip(to.chunks_mut(per * each[1]));
    if cores == 1 {
        bands.for_each(|(from, to)| band(from, to));
    } else {
        let bands: Vec<_> = bands.map(std::sync::Mutex::new).collect();
        crate::pool::shared().run(bands.len(), |i| {
            let (from, to) = &mut *bands[i].lock().unwrap_or_else(|e| e.into_inner());
            band(from, to);
        });
    }
}

/// Tiles held elsewhere, such as in a mapped file the system can page out.
pub type Store = std::sync::Arc<dyn AsRef<[u8]> + Send + Sync>;

pub(crate) enum Tiles {
    Own(Vec<u8>),
    Held(Store, std::ops::Range<usize>),
}

impl std::ops::Deref for Tiles {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        match self {
            Tiles::Own(v) => v,
            Tiles::Held(store, at) => &(**store).as_ref()[at.clone()],
        }
    }
}

pub struct Matrix {
    #[cfg_attr(target_family = "wasm", allow(dead_code))]
    kernel: Option<Kernel>,
    order: Order,
    rows: usize,
    blocks: usize,
    data: Tiles,
}

impl Matrix {
    /// The bytes a `cols` by `rows` matrix takes once tiled. `None` for shapes Q4_0 has no
    /// layout for.
    pub fn packed_len(cols: usize, rows: usize) -> Option<usize> {
        let blocks = cols / BLOCK;
        (blocks != 0 && cols.is_multiple_of(BLOCK) && rows != 0).then(|| rows.div_ceil(TILE).checked_mul(blocks)?.checked_mul(PACKED))?
    }

    /// Tiles `q4`, `rows` rows of `cols` values as ggml lays out Q4_0, into `out`, which holds
    /// [`Matrix::packed_len`] bytes, zeroed where the last tile is short. `None` where the sizes
    /// don't agree.
    pub fn pack_into(order: Order, q4: &[u8], cols: usize, rows: usize, out: &mut [u8]) -> Option<()> {
        let (blocks, each) = Matrix::sizes(cols, rows, out.len(), q4.len())?;
        in_bands(rows.div_ceil(TILE), [each[1], each[0]], q4, out, |q4, out| pack_rows(q4, blocks, order, out));
        Some(())
    }

    /// Undoes [`Matrix::pack_into`]: writes `tiled` as ggml lays out Q4_0, byte for byte what it
    /// was made from.
    pub fn unpack_into(order: Order, tiled: &[u8], cols: usize, rows: usize, q4: &mut [u8]) -> Option<()> {
        let (blocks, each) = Matrix::sizes(cols, rows, tiled.len(), q4.len())?;
        in_bands(rows.div_ceil(TILE), each, tiled, q4, |tiled, q4| unpack_rows(tiled, blocks, order, q4));
        Some(())
    }

    /// Blocks in a row, and a tile's bytes in our order and in ggml's.
    fn sizes(cols: usize, rows: usize, tiled: usize, q4: usize) -> Option<(usize, [usize; 2])> {
        let blocks = cols / BLOCK;
        let fits = Matrix::packed_len(cols, rows) == Some(tiled) && q4 == rows.checked_mul(blocks)?.checked_mul(Q4_BLOCK)?;
        fits.then_some((blocks, [blocks * PACKED, TILE * blocks * Q4_BLOCK]))
    }

    /// [`Matrix::pack_into`] memory of the matrix's own.
    pub fn pack(q4: &[u8], cols: usize, rows: usize) -> Option<Matrix> {
        let mut data = vec![0u8; Matrix::packed_len(cols, rows)?];
        Matrix::pack_into(order(), q4, cols, rows, &mut data)?;
        Some(Matrix { kernel: Kernel::best(), order: order(), rows, blocks: cols / BLOCK, data: Tiles::Own(data) })
    }

    /// A matrix already tiled, at `at` in `store`. `None` where the range is not its size.
    pub fn held(store: Store, at: std::ops::Range<usize>, cols: usize, rows: usize) -> Option<Matrix> {
        let fits = at.end <= (*store).as_ref().len() && at.end.checked_sub(at.start) == Matrix::packed_len(cols, rows);
        fits.then(|| Matrix { kernel: Kernel::best(), order: order(), rows, blocks: cols / BLOCK, data: Tiles::Held(store, at) })
    }

    /// [`Matrix::pack`] for `kernel` rather than the best one here, for tests and benches. `None`
    /// where this CPU lacks it.
    pub fn pack_for(kernel: Kernel, q4: &[u8], cols: usize, rows: usize) -> Option<Matrix> {
        let mut data = vec![0u8; Matrix::packed_len(cols, rows)?];
        Matrix::pack_into(kernel.order(), q4, cols, rows, &mut data)?;
        kernel.available().then(|| Matrix { kernel: Some(kernel), order: kernel.order(), rows, blocks: cols / BLOCK, data: Tiles::Own(data) })
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn cols(&self) -> usize {
        self.blocks * BLOCK
    }

    /// Writes row `r` as floats into `out`.
    pub fn row(&self, r: usize, out: &mut [f32]) {
        assert!(r < self.rows && out.len() == self.cols());
        let (tile, lane) = (r / TILE, r % TILE);
        for (b, out) in out.chunks_exact_mut(BLOCK).enumerate() {
            let block = &self.data[(tile * self.blocks + b) * PACKED..][..PACKED];
            let scale = half(u16::from_le_bytes([block[lane * 2], block[lane * 2 + 1]]));
            if self.order == Order::Columns {
                for (pair, out) in out.chunks_exact_mut(2).enumerate() {
                    let byte = block[TILE * 2 + pair * TILE + lane];
                    out[0] = (i32::from(byte & 15) - 8) as f32 * scale;
                    out[1] = (i32::from(byte >> 4) - 8) as f32 * scale;
                }
                continue;
            }
            for j in 0..4 {
                for c in 0..4 {
                    let byte = block[TILE * 2 + j * 64 + lane * 4 + c];
                    out[8 * j + c] = (i32::from(byte & 15) - 8) as f32 * scale;
                    out[8 * j + 4 + c] = (i32::from(byte >> 4) - 8) as f32 * scale;
                }
            }
        }
    }

    /// Row tiles, the unit [`Matrix::mul`] is split by.
    pub fn tiles(&self) -> usize {
        self.rows.div_ceil(TILE)
    }

    /// Writes rows `tiles` of the product with each of `x`'s vectors: row `r` of vector `v` goes
    /// to `out[v * rows + r]`.
    ///
    /// # Safety
    /// `out` must hold `rows * x.len()` floats, and no one else may touch the rows of `tiles`
    /// while this runs. [`supported`] must be true.
    pub unsafe fn mul(&self, x: &Vectors, tiles: std::ops::Range<usize>, out: *mut f32) {
        assert_eq!(x.blocks, self.blocks, "vector length");
        assert!(tiles.end <= self.tiles());
        #[cfg(target_arch = "x86_64")]
        unsafe {
            let n = x.len();
            let kernel = self.kernel.expect("unsupported processor");
            for tile in tiles {
                let mut v = 0;
                match kernel {
                    Kernel::Neon | Kernel::Dot | Kernel::I8mm | Kernel::Wasm => unreachable!("not an x86 kernel"),
                    Kernel::Avx512 => {
                        while v + 4 <= n {
                            self.tile::<4>(x, v, tile, out);
                            v += 4;
                        }
                        match n - v {
                            3 => self.tile::<3>(x, v, tile, out),
                            2 => self.tile::<2>(x, v, tile, out),
                            1 => self.tile::<1>(x, v, tile, out),
                            _ => {}
                        }
                    }
                    // Two vectors are all that sixteen registers hold at once.
                    Kernel::AvxVnni => {
                        while v + 2 <= n {
                            self.tile_vnni::<2>(x, v, tile, out);
                            v += 2;
                        }
                        if v < n {
                            self.tile_vnni::<1>(x, v, tile, out);
                        }
                    }
                    Kernel::Avx2 => {
                        while v + 2 <= n {
                            self.tile_avx2::<2>(x, v, tile, out);
                            v += 2;
                        }
                        if v < n {
                            self.tile_avx2::<1>(x, v, tile, out);
                        }
                    }
                }
            }
        }
        #[cfg(target_arch = "aarch64")]
        unsafe {
            match self.kernel.expect("unsupported processor") {
                Kernel::Neon => tiles.for_each(|tile| self.tile_neon(x, tile, out)),
                kernel @ (Kernel::Dot | Kernel::I8mm) => tiles.for_each(|tile| self.tile_dot(x, tile, out, kernel == Kernel::I8mm)),
                Kernel::Wasm => unreachable!("a browser's kernel"),
                _ => unreachable!("an x86 kernel"),
            }
        }
        #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
        {
            let _ = out;
            unreachable!("unsupported processor");
        }
    }

    /// One tile against every vector, four at a time.
    #[cfg(target_arch = "aarch64")]
    unsafe fn tile_neon(&self, x: &Vectors, tile: usize, out: *mut f32) {
        use crate::q4_neon::{Input, Lanes, four, one};
        let row = tile * TILE;
        let left = (self.rows - row).min(TILE);
        let n = x.len();
        // SAFETY: the tile and every vector hold `self.blocks` blocks.
        unsafe {
            let weights = self.data.as_ptr().add(tile * self.blocks * PACKED);
            let input = |v: usize| {
                let at = v * self.blocks;
                Input { values: x.values.as_ptr().add(at * BLOCK), scale: x.scale.as_ptr().add(at), bias: x.bias.as_ptr().add(at) }
            };
            let put = |v: usize, lanes: &Lanes| std::ptr::copy_nonoverlapping(lanes.as_ptr(), out.add(v * self.rows + row), left);
            let mut lanes = [[0f32; TILE]; 4];
            let mut v = 0;
            // Three cost as much one by one as four together.
            while v + 3 <= n {
                four(weights, self.blocks, std::array::from_fn(|k| input((v + k).min(n - 1))), &mut lanes);
                for (k, lanes) in lanes.iter().enumerate().take(n - v) {
                    put(v + k, lanes);
                }
                v += 4;
            }
            while v < n {
                one(weights, self.blocks, input(v), &mut lanes[0]);
                put(v, &lanes[0]);
                v += 1;
            }
        }
    }

    /// One tile against every vector: four, then two, then one at a time.
    #[cfg(target_arch = "aarch64")]
    unsafe fn tile_dot(&self, x: &Vectors, tile: usize, out: *mut f32, matrix: bool) {
        use crate::q4_dot::{Input, Lanes, dot, pairs};
        let row = tile * TILE;
        let left = (self.rows - row).min(TILE);
        let n = x.len();
        // SAFETY: the tile and every vector hold `self.blocks` blocks, and the kernel was
        // chosen by what the processor has.
        unsafe {
            let weights = self.data.as_ptr().add(tile * self.blocks * PACKED);
            let input = |v: usize| {
                let at = v * self.blocks;
                Input { values: x.values.as_ptr().add(at * BLOCK), scale: x.scale.as_ptr().add(at), bias: x.bias.as_ptr().add(at) }
            };
            let put = |v: usize, lanes: &Lanes| std::ptr::copy_nonoverlapping(lanes.as_ptr(), out.add(v * self.rows + row), left);
            let mut v = 0;
            if matrix {
                let mut lanes = [[[0f32; TILE]; 2]; 2];
                while v + 4 <= n {
                    pairs::<2>(weights, self.blocks, [[input(v), input(v + 1)], [input(v + 2), input(v + 3)]], &mut lanes);
                    for (k, lanes) in lanes.as_flattened().iter().enumerate() {
                        put(v + k, lanes);
                    }
                    v += 4;
                }
                if v + 2 <= n {
                    let mut lanes = [[[0f32; TILE]; 2]];
                    pairs::<1>(weights, self.blocks, [[input(v), input(v + 1)]], &mut lanes);
                    put(v, &lanes[0][0]);
                    put(v + 1, &lanes[0][1]);
                    v += 2;
                }
            }
            let mut lanes = [[0f32; TILE]; 4];
            while v + 4 <= n {
                dot::<4>(weights, self.blocks, std::array::from_fn(|k| input(v + k)), &mut lanes);
                for (k, lanes) in lanes.iter().enumerate() {
                    put(v + k, lanes);
                }
                v += 4;
            }
            while v < n {
                let mut lanes = [[0f32; TILE]];
                dot::<1>(weights, self.blocks, [input(v)], &mut lanes);
                put(v, &lanes[0]);
                v += 1;
            }
        }
    }

    /// One tile against `N` vectors, which share the unpacking of the weights.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx512f,avx512bw,avx512vnni,f16c")]
    // Parallel arrays indexed by vector.
    #[allow(clippy::needless_range_loop)]
    unsafe fn tile<const N: usize>(&self, x: &Vectors, first: usize, tile: usize, out: *mut f32) {
        use std::arch::x86_64::*;
        unsafe {
            let nibble = _mm512_set1_epi8(0x0F);
            let mut total = [_mm512_setzero_ps(); N];
            let mut block = self.data.as_ptr().add(tile * self.blocks * PACKED);
            for b in 0..self.blocks {
                let scale = _mm512_cvtph_ps(_mm256_loadu_si256(block.cast()));
                let mut sum = [_mm512_setzero_si512(); N];
                for j in 0..4 {
                    let packed = _mm512_loadu_si512(block.add(TILE * 2 + j * 64).cast());
                    let lo = _mm512_and_si512(packed, nibble);
                    let hi = _mm512_and_si512(_mm512_srli_epi16(packed, 4), nibble);
                    for k in 0..N {
                        let v = first + k;
                        let at = x.values.as_ptr().add((v * self.blocks + b) * BLOCK + 8 * j).cast::<i32>();
                        sum[k] = _mm512_dpbusd_epi32(sum[k], lo, _mm512_set1_epi32(at.read_unaligned()));
                        sum[k] = _mm512_dpbusd_epi32(sum[k], hi, _mm512_set1_epi32(at.add(1).read_unaligned()));
                    }
                }
                for k in 0..N {
                    let i = (first + k) * self.blocks + b;
                    // The nibbles are unsigned, eight above the weights they stand for.
                    let value = _mm512_sub_epi32(sum[k], _mm512_set1_epi32(x.bias[i]));
                    let s = _mm512_mul_ps(scale, _mm512_set1_ps(x.scale[i]));
                    total[k] = _mm512_fmadd_ps(_mm512_cvtepi32_ps(value), s, total[k]);
                }
                block = block.add(PACKED);
            }
            let row = tile * TILE;
            let mask = (u32::MAX >> (32 - (self.rows - row).min(TILE))) as __mmask16;
            for k in 0..N {
                _mm512_mask_storeu_ps(out.add((first + k) * self.rows + row), mask, total[k]);
            }
        }
    }

    #[cfg(target_arch = "x86_64")]
    tile_256!(tile_vnni, "avx2,avxvnni,fma,f16c", dot_vnni, keep);
    #[cfg(target_arch = "x86_64")]
    tile_256!(tile_avx2, "avx2,fma,f16c", dot_avx2, pairs);
}

/// A half-precision float.
pub fn half(v: u16) -> f32 {
    let sign = u32::from(v & 0x8000) << 16;
    let (exp, frac) = (u32::from(v >> 10) & 31, u32::from(v & 0x3FF));
    match exp {
        0 => f32::from_bits(sign | (frac as f32 / (1 << 24) as f32).to_bits()),
        31 => f32::from_bits(sign | 0x7F80_0000 | frac << 13),
        _ => f32::from_bits(sign | (exp + 112) << 23 | frac << 13),
    }
}

/// The nearest half float, ties to even.
pub fn to_half(v: f32) -> u16 {
    let bits = v.to_bits();
    let sign = (bits >> 16) as u16 & 0x8000;
    let abs = bits & 0x7FFF_FFFF;
    if abs >= 0x7F80_0000 {
        return sign | if abs > 0x7F80_0000 { 0x7E00 } else { 0x7C00 };
    }
    if abs >= 0x4780_0000 {
        return sign | 0x7C00;
    }
    if abs < 0x3880_0000 {
        // Subnormal halves: the float's own rounding does the work.
        let shifted = f32::from_bits(abs) + 0.5;
        return sign | (shifted.to_bits() - 0.5f32.to_bits()) as u16;
    }
    let rounded = abs - 0x3800_0000 + 0x0FFF + ((abs >> 13) & 1);
    sign | (rounded >> 13) as u16
}

/// Float vectors quantised to ggml's Q8_0, as its own products take them.
#[derive(Default)]
pub struct Vectors {
    blocks: usize,
    values: Vec<i8>,
    scale: Vec<f32>,
    /// Eight times each block's sum.
    bias: Vec<i32>,
}

impl Vectors {
    pub fn len(&self) -> usize {
        self.scale.len().checked_div(self.blocks).unwrap_or(0)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Takes `x` as vectors of `cols` values each, reusing what this already holds.
    pub fn set(&mut self, x: &[f32], cols: usize) {
        assert!(cols > 0 && cols.is_multiple_of(BLOCK) && x.len().is_multiple_of(cols));
        self.blocks = cols / BLOCK;
        self.values.clear();
        self.scale.clear();
        self.bias.clear();
        for block in x.chunks_exact(BLOCK) {
            let mut q = [0i8; BLOCK];
            let (scale, sum) = quantise(block, &mut q);
            self.values.extend_from_slice(&q);
            self.scale.push(scale);
            self.bias.push(8 * sum);
        }
    }
}

/// A block of floats as ggml's Q8_0 has them: the scale that brings `out` back, and `out`'s sum.
pub(crate) fn quantise(block: &[f32], out: &mut [i8; BLOCK]) -> (f32, i32) {
    #[cfg(target_arch = "x86_64")]
    if std::arch::is_x86_feature_detected!("avx2")
        && let Ok(block) = <&[f32; BLOCK]>::try_from(block)
    {
        // SAFETY: the processor has AVX2.
        return unsafe { quantise_avx2(block, out) };
    }
    #[cfg(target_arch = "aarch64")]
    if let Ok(block) = <&[f32; BLOCK]>::try_from(block) {
        // SAFETY: NEON is part of every aarch64.
        return unsafe { quantise_neon(block, out) };
    }
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    if let Ok(block) = <&[f32; BLOCK]>::try_from(block) {
        return crate::wasm::quantise(block, out);
    }
    quantise_plain(block, out)
}

/// [`quantise_plain`] four at a time: the same bytes, the same scale.
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
unsafe fn quantise_neon(block: &[f32; BLOCK], out: &mut [i8; BLOCK]) -> (f32, i32) {
    use std::arch::aarch64::*;
    unsafe {
        let x: [float32x4_t; 8] = std::array::from_fn(|i| vld1q_f32(block.as_ptr().add(i * 4)));
        // `vmaxnm` passes over a NaN, as `f32::max` does.
        let max = vmaxvq_f32(x.iter().fold(vdupq_n_f32(0.0), |m, &v| vmaxnmq_f32(m, vabsq_f32(v))));
        let to = if max != 0.0 { 127.0 / max } else { 0.0 };
        // Rounds ties to even, a NaN becoming 0.
        let q: [int32x4_t; 8] = std::array::from_fn(|i| vcvtnq_s32_f32(vmulq_n_f32(x[i], to)));
        let half = |a: usize| {
            let low = vcombine_s16(vqmovn_s32(q[a]), vqmovn_s32(q[a + 1]));
            let high = vcombine_s16(vqmovn_s32(q[a + 2]), vqmovn_s32(q[a + 3]));
            vcombine_s8(vqmovn_s16(low), vqmovn_s16(high))
        };
        let (low, high) = (half(0), half(4));
        vst1q_s8(out.as_mut_ptr(), low);
        vst1q_s8(out.as_mut_ptr().add(16), high);
        let sum = vaddlvq_s8(low) as i32 + vaddlvq_s8(high) as i32;
        (if to != 0.0 { 1.0 / to } else { 0.0 }, sum)
    }
}

/// [`quantise_plain`] a register of eight at a time: the same bytes, the same scale.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn quantise_avx2(block: &[f32; BLOCK], out: &mut [i8; BLOCK]) -> (f32, i32) {
    use std::arch::x86_64::*;
    unsafe {
        let x: [__m256; 4] = std::array::from_fn(|i| _mm256_loadu_ps(block.as_ptr().add(i * 8)));
        let magnitude = _mm256_castsi256_ps(_mm256_set1_epi32(0x7fff_ffff));
        // `max_ps` keeps its second operand over a NaN, as `f32::max` does.
        let max = x.iter().fold(_mm256_setzero_ps(), |m, &v| _mm256_max_ps(_mm256_and_ps(v, magnitude), m));
        let max = _mm_max_ps(_mm256_castps256_ps128(max), _mm256_extractf128_ps::<1>(max));
        let max = _mm_max_ps(max, _mm_movehl_ps(max, max));
        let max = _mm_cvtss_f32(_mm_max_ss(max, _mm_shuffle_ps::<1>(max, max)));
        let to = if max != 0.0 { 127.0 / max } else { 0.0 };
        let scale = _mm256_set1_ps(to);
        let q: [__m256i; 4] = std::array::from_fn(|i| {
            let v = _mm256_mul_ps(x[i], scale);
            _mm256_cvtps_epi32(_mm256_and_ps(v, _mm256_cmp_ps::<_CMP_ORD_Q>(v, v)))
        });
        let packed = _mm256_packs_epi16(_mm256_packs_epi32(q[0], q[1]), _mm256_packs_epi32(q[2], q[3]));
        // The packs work within 128-bit halves; this puts the bytes back in order.
        let bytes = _mm256_permutevar8x32_epi32(packed, _mm256_setr_epi32(0, 4, 1, 5, 2, 6, 3, 7));
        _mm256_storeu_si256(out.as_mut_ptr().cast(), bytes);
        let pairs = _mm256_maddubs_epi16(_mm256_set1_epi8(1), bytes);
        let fours = _mm256_madd_epi16(pairs, _mm256_set1_epi16(1));
        let half = _mm_add_epi32(_mm256_castsi256_si128(fours), _mm256_extracti128_si256::<1>(fours));
        let half = _mm_add_epi32(half, _mm_unpackhi_epi64(half, half));
        let sum = _mm_cvtsi128_si32(_mm_add_epi32(half, _mm_shuffle_epi32::<1>(half)));
        (if to != 0.0 { 1.0 / to } else { 0.0 }, sum)
    }
}

fn quantise_plain(block: &[f32], out: &mut [i8; BLOCK]) -> (f32, i32) {
    let max = block.iter().fold(0f32, |m, &v| m.max(v.abs()));
    let to = if max != 0.0 { 127.0 / max } else { 0.0 };
    let mut sum = 0i32;
    for (out, &v) in out.iter_mut().zip(block) {
        *out = (v * to).round_ties_even() as i8;
        sum += i32::from(*out);
    }
    (if to != 0.0 { 1.0 / to } else { 0.0 }, sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn noise(seed: &mut u64) -> u64 {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        *seed >> 33
    }

    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    #[test]
    fn a_shared_out_pack_is_the_serial_one() {
        let (cols, rows) = (2048usize, 1001usize);
        let q4: Vec<u8> = (0..rows * cols / BLOCK * Q4_BLOCK).map(|i| (i * 31 + i / 7) as u8).collect();
        let m = Matrix::pack(&q4, cols, rows).unwrap();
        let mut one = vec![0u8; m.data.len()];
        pack_rows(&q4, cols / BLOCK, order(), &mut one);
        assert!(m.data[..] == one[..]);
    }

    #[test]
    fn either_order_turns_back_into_the_same_bytes() {
        let mut seed = 5;
        // Small, shared out, and with a short last tile.
        for (cols, rows) in [(64, 16), (2048, 1024), (2048, 1030), (32, 1)] {
            let q4: Vec<u8> = (0..rows * cols / BLOCK * Q4_BLOCK).map(|_| (noise(&mut seed) >> 7) as u8).collect();
            for order in [Order::Fours, Order::Columns] {
                let mut tiled = vec![0; Matrix::packed_len(cols, rows).unwrap()];
                Matrix::pack_into(order, &q4, cols, rows, &mut tiled).unwrap();
                let mut back = vec![0xAA; q4.len()];
                Matrix::unpack_into(order, &tiled, cols, rows, &mut back).unwrap();
                assert!(back == q4, "{order:?} {cols}x{rows}");
            }
        }
    }

    #[test]
    fn quantises_as_one_at_a_time() {
        let mut seed = 3;
        let odd = [0.0, -0.0, 0.5, -0.5, 1.5, 2.5, f32::NAN, -f32::NAN, f32::INFINITY, f32::NEG_INFINITY, f32::MAX, f32::MIN_POSITIVE, 1e-40];
        for round in 0..20_000 {
            let mut x = [0f32; BLOCK];
            for v in &mut x {
                *v = match noise(&mut seed) % 40 {
                    n if round % 3 == 0 && (n as usize) < odd.len() => odd[n as usize],
                    // Halves of the scale, where ties round.
                    _ if round % 3 == 1 => (noise(&mut seed) % 509) as f32 * 0.5 - 127.0,
                    _ => (noise(&mut seed) % 20_000) as f32 / 1000.0 - 10.0,
                };
            }
            if round % 997 == 0 {
                x = [0.0; BLOCK];
            }
            let (mut a, mut b) = ([0i8; BLOCK], [0i8; BLOCK]);
            let want = quantise_plain(&x, &mut a);
            let got = quantise(&x, &mut b);
            assert_eq!((a, want.0.to_bits(), want.1), (b, got.0.to_bits(), got.1), "{x:?}");
        }
    }

    #[test]
    fn matches_the_plain_product() {
        for kernel in Kernel::ALL.into_iter().chain([Kernel::Neon, Kernel::Dot, Kernel::I8mm]).filter(|k| k.available()) {
            against_plain(kernel);
        }
    }

    fn against_plain(kernel: Kernel) {
        let mut seed = 7;
        for (cols, rows, vectors) in [(32, 1, 1), (64, 16, 2), (96, 17, 3), (128, 33, 4), (256, 50, 9), (160, 20, 7)] {
            let q4: Vec<u8> = (0..rows * cols / BLOCK)
                .flat_map(|_| {
                    let scale = 0x3000u16 + (noise(&mut seed) % 0x0800) as u16;
                    let mut block = scale.to_le_bytes().to_vec();
                    block.extend((0..16).map(|_| noise(&mut seed) as u8));
                    block
                })
                .collect();
            let x: Vec<f32> = (0..cols * vectors).map(|_| (noise(&mut seed) % 2000) as f32 / 500.0 - 2.0).collect();
            let m = Matrix::pack_for(kernel, &q4, cols, rows).unwrap();
            let mut q = Vectors::default();
            q.set(&x, cols);
            let mut out = vec![f32::NAN; rows * vectors];
            // SAFETY: `out` holds rows × vectors, and nothing else touches it.
            unsafe { m.mul(&q, 0..m.tiles(), out.as_mut_ptr()) };
            let mut row = vec![0f32; cols];
            for r in 0..rows {
                m.row(r, &mut row);
                for (e, &got) in row.iter().enumerate() {
                    let block = &q4[(r * (cols / BLOCK) + e / BLOCK) * Q4_BLOCK..][..Q4_BLOCK];
                    let i = e % BLOCK;
                    let value = i32::from((block[2 + i % 16] >> (4 * (i / 16))) & 15) - 8;
                    assert_eq!(got, value as f32 * half(u16::from_le_bytes([block[0], block[1]])));
                }
            }
            for v in 0..vectors {
                for r in 0..rows {
                    let mut want = 0f32;
                    for b in 0..cols / BLOCK {
                        let block = &q4[(r * (cols / BLOCK) + b) * Q4_BLOCK..][..Q4_BLOCK];
                        let i = v * (cols / BLOCK) + b;
                        let dot: i32 = (0..BLOCK).map(|e| (i32::from((block[2 + e % 16] >> (4 * (e / 16))) & 15) - 8) * i32::from(q.values[i * BLOCK + e])).sum();
                        want += dot as f32 * (half(u16::from_le_bytes([block[0], block[1]])) * q.scale[i]);
                    }
                    let got = out[v * rows + r];
                    assert!((got - want).abs() <= want.abs() * 1e-5 + 1e-4, "{kernel:?} {cols}x{rows} v{v} r{r}: {got} vs {want}");
                }
            }
        }
    }

    #[test]
    fn the_largest_products_do_not_saturate() {
        for kernel in Kernel::ALL.into_iter().chain([Kernel::Neon, Kernel::Dot, Kernel::I8mm]).filter(|k| k.available()) {
            // Every nibble at an end of its range against every input at the edge of its own.
            for (nibbles, weight, edge) in [(0xFF, 7.0, 1.0f32), (0xFF, 7.0, -1.0), (0, -8.0, 1.0), (0, -8.0, -1.0)] {
                let q4: Vec<u8> = [&0x3C00u16.to_le_bytes()[..], &[nibbles; 16]].concat();
                let mut q = Vectors::default();
                q.set(&[edge; 32], 32);
                let mut out = [0f32];
                // SAFETY: one row, one vector.
                unsafe { Matrix::pack_for(kernel, &q4, 32, 1).unwrap().mul(&q, 0..1, out.as_mut_ptr()) };
                assert!((out[0] - weight * 32.0 * edge).abs() < 1e-3, "{kernel:?}: {}", out[0]);
            }
        }
    }

    #[test]
    fn refuses_sizes_that_disagree() {
        assert!(Matrix::pack(&[0; 18], 32, 2).is_none());
        assert!(Matrix::pack(&[0; 18], 31, 1).is_none());
        assert!(Matrix::pack(&[], 32, 0).is_none());
    }
}
