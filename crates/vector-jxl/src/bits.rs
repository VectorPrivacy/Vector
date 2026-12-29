//! JPEG XL's bit order: least significant bit of each byte first.

#[derive(Default)]
pub(crate) struct BitWriter {
    out: Vec<u8>,
    held: u64,
    bits: u32,
}

impl BitWriter {
    pub fn with_capacity(bytes: usize) -> Self {
        Self {
            out: Vec::with_capacity(bytes),
            held: 0,
            bits: 0,
        }
    }

    /// Appends the low `n` bits of `value`; `n` is at most 56 and no higher bit is set.
    #[inline(always)]
    pub fn put(&mut self, n: u32, value: u64) {
        debug_assert!(n <= 56 && value >> n == 0);
        self.held |= value << self.bits;
        self.bits += n;
        if self.bits >= 64 {
            self.out.extend_from_slice(&self.held.to_le_bytes());
            self.bits -= 64;
            // `bits` is now how much of `value` did not fit.
            self.held = if self.bits == 0 {
                0
            } else {
                value >> (n - self.bits)
            };
        }
    }

    /// How many bits have been written.
    pub fn len(&self) -> usize {
        self.out.len() * 8 + self.bits as usize
    }

    /// Writes another writer's bits after these.
    pub fn append(&mut self, other: BitWriter) {
        let mut chunks = other.out.chunks_exact(8);
        for chunk in &mut chunks {
            let word = u64::from_le_bytes(chunk.try_into().expect("eight"));
            self.put(32, word & 0xFFFF_FFFF);
            self.put(32, word >> 32);
        }
        for &byte in chunks.remainder() {
            self.put(8, u64::from(byte));
        }
        let mut left = other.bits;
        let mut held = other.held;
        while left > 0 {
            let n = left.min(32);
            self.put(n, held & ((1u64 << n) - 1));
            held >>= n;
            left -= n;
        }
    }

    pub fn align(&mut self) {
        let n = self.bits.next_multiple_of(8) - self.bits;
        self.put(n, 0);
    }

    /// The whole words written, and the bits still held.
    pub fn into_parts(self) -> (Vec<u8>, u64, u32) {
        (self.out, self.held, self.bits)
    }

    /// The bytes written, zero padded to a whole one.
    pub fn finish(mut self) -> Vec<u8> {
        self.align();
        let tail = self.held.to_le_bytes();
        self.out.extend_from_slice(&tail[..self.bits as usize / 8]);
        self.out
    }
}

#[cfg(test)]
mod tests {
    use super::BitWriter;

    #[test]
    fn bits_land_low_first_across_word_boundaries() {
        let mut want = Vec::new();
        let mut w = BitWriter::default();
        let mut seed = 1u64;
        for _ in 0..5000 {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            let n = (seed >> 58) as u32 % 57;
            let value = if n == 0 {
                0
            } else {
                (seed >> 3) & (u64::MAX >> (64 - n))
            };
            w.put(n, value);
            want.extend((0..n).map(|i| (value >> i) as u8 & 1));
        }
        let got = w.finish();
        assert_eq!(got.len(), want.len().div_ceil(8));
        for (i, bit) in want.iter().enumerate() {
            assert_eq!(got[i / 8] >> (i % 8) & 1, *bit, "bit {i}");
        }
    }
}
