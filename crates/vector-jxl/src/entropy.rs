//! Hybrid integers, length-limited prefix codes and the header that declares them
//! (ISO/IEC 18181-1 annex C).

use crate::bits::BitWriter;

/// Longest prefix code the format allows.
pub(crate) const MAX_CODE_LENGTH: u32 = 15;

/// How an integer splits into a coded token and raw bits.
#[derive(Clone, Copy)]
pub(crate) struct UintConfig {
    pub split_exponent: u32,
    pub msb: u32,
    pub lsb: u32,
}

impl UintConfig {
    #[inline(always)]
    pub fn split(&self, value: u32) -> (u32, u32, u32) {
        if value < 1 << self.split_exponent {
            return (value, 0, 0);
        }
        let n = value.ilog2();
        let m = value - (1 << n);
        let token = (1 << self.split_exponent)
            + ((n - self.split_exponent) << (self.msb + self.lsb))
            + ((m >> (n - self.msb)) << self.lsb)
            + (m & ((1 << self.lsb) - 1));
        let extra = n - self.msb - self.lsb;
        (token, extra, (value >> self.lsb) & ((1 << extra) - 1))
    }

    pub fn write(&self, w: &mut BitWriter, log_alphabet: u32) {
        let width = |max: u32| 32 - max.leading_zeros();
        w.put(width(log_alphabet), self.split_exponent as u64);
        if self.split_exponent != log_alphabet {
            w.put(width(self.split_exponent), self.msb as u64);
            w.put(width(self.split_exponent - self.msb), self.lsb as u64);
        }
    }
}

/// A canonical prefix code, its codewords already reversed for [`BitWriter`].
#[derive(Clone, Default)]
pub(crate) struct PrefixCode {
    pub lengths: Vec<u8>,
    pub codes: Vec<u16>,
}

/// Optimal code lengths no longer than `limit` (package-merge).
fn code_lengths(counts: &[u64], limit: u32) -> Vec<u8> {
    let mut lengths = vec![0u8; counts.len()];
    let mut leaves: Vec<(u64, u16)> = counts
        .iter()
        .enumerate()
        .filter(|&(_, &c)| c > 0)
        .map(|(i, &c)| (c, i as u16))
        .collect();
    if leaves.len() < 2 {
        return lengths;
    }
    debug_assert!(leaves.len() <= 1 << limit);
    leaves.sort_unstable();
    // Each level holds leaves merged with pairs from the level below; `is_leaf` records which.
    let n = leaves.len();
    let mut levels: Vec<Vec<bool>> = Vec::with_capacity(limit as usize);
    let mut below: Vec<u64> = Vec::new();
    for _ in 0..limit {
        let mut row = Vec::with_capacity(2 * n);
        let mut is_leaf = Vec::with_capacity(2 * n);
        let (mut l, mut p) = (0, 0);
        let pairs = below.len() / 2;
        while l < n || p < pairs {
            let package = if p < pairs {
                below[2 * p] + below[2 * p + 1]
            } else {
                u64::MAX
            };
            if l < n && leaves[l].0 <= package {
                row.push(leaves[l].0);
                is_leaf.push(true);
                l += 1;
            } else {
                row.push(package);
                is_leaf.push(false);
                p += 1;
            }
        }
        levels.push(is_leaf);
        below = row;
    }
    let mut take = 2 * n - 2;
    for is_leaf in levels.iter().rev() {
        let used = is_leaf[..take].iter().filter(|&&b| b).count();
        for &(_, symbol) in &leaves[..used] {
            lengths[symbol as usize] += 1;
        }
        take = 2 * (take - used);
    }
    lengths
}

fn canonical_codes(lengths: &[u8]) -> Vec<u16> {
    let mut count = [0u32; MAX_CODE_LENGTH as usize + 1];
    for &l in lengths {
        count[l as usize] += 1;
    }
    count[0] = 0;
    let mut next = [0u32; MAX_CODE_LENGTH as usize + 1];
    let mut code = 0;
    for l in 1..=MAX_CODE_LENGTH as usize {
        code = (code + count[l - 1]) << 1;
        next[l] = code;
    }
    lengths
        .iter()
        .map(|&l| {
            if l == 0 {
                return 0;
            }
            let c = next[l as usize];
            next[l as usize] += 1;
            (c as u16).reverse_bits() >> (16 - l as u32)
        })
        .collect()
}

impl PrefixCode {
    pub fn from_counts(counts: &[u64]) -> Self {
        let used = counts.iter().rposition(|&c| c > 0).map_or(1, |i| i + 1);
        let lengths = code_lengths(&counts[..used], MAX_CODE_LENGTH);
        let codes = canonical_codes(&lengths);
        Self { lengths, codes }
    }

    /// Keeps the codewords of the first `head` symbols within `limit` bits. The rest, at least two
    /// in use, share one branch, so that their rarity costs the head almost nothing.
    pub fn branched(counts: &[u64], head: usize, limit: u32) -> Self {
        let mut first = counts[..head].to_vec();
        first.push(counts[head..].iter().sum());
        let mut lengths = code_lengths(&first, limit);
        let branch = lengths.pop().expect("the branch");
        let used = counts.iter().rposition(|&c| c > 0).map_or(head, |i| i + 1);
        let rest = code_lengths(&counts[head..used], MAX_CODE_LENGTH - u32::from(branch));
        lengths.extend(rest.iter().map(|&l| if l == 0 { 0 } else { branch + l }));
        let codes = canonical_codes(&lengths);
        Self { lengths, codes }
    }

    #[inline(always)]
    pub fn put(&self, w: &mut BitWriter, symbol: u32) {
        w.put(
            self.lengths[symbol as usize] as u32,
            self.codes[symbol as usize] as u64,
        );
    }

    /// Writes the code itself, in Brotli's form (RFC 7932 §3.4 and §3.5).
    fn write(&self, w: &mut BitWriter) {
        let used: Vec<u32> = (0..self.lengths.len() as u32)
            .filter(|&s| self.lengths[s as usize] > 0)
            .collect();
        // A lone symbol has no length: it is the alphabet's last, by how the alphabet is cut.
        if used.is_empty() {
            let symbol_bits = u32::BITS - (self.lengths.len() as u32 - 1).leading_zeros();
            w.put(2, 1);
            w.put(2, 0);
            w.put(symbol_bits, self.lengths.len() as u64 - 1);
            return;
        }
        // Code lengths as (symbol of the length alphabet, extra bits).
        let mut ops: Vec<(u8, u8)> = Vec::new();
        let mut zeros = 0usize;
        for &l in &self.lengths {
            if l == 0 {
                zeros += 1;
                continue;
            }
            push_zeros(&mut ops, zeros);
            zeros = 0;
            ops.push((l, 0));
        }
        let mut counts = [0u64; 18];
        for &(symbol, _) in &ops {
            counts[symbol as usize] += 1;
        }
        let lengths = code_lengths(&counts, 5);
        let codes = canonical_codes(&lengths);
        let lone = counts.iter().filter(|&&c| c > 0).count() == 1;

        const ORDER: [usize; 18] = [1, 2, 3, 4, 0, 5, 17, 6, 16, 7, 8, 9, 10, 11, 12, 13, 14, 15];
        // The fixed code for the length code's own lengths, 0 to 5.
        const BITS: [(u32, u64); 6] = [(2, 0), (4, 7), (3, 3), (2, 2), (2, 1), (4, 15)];
        w.put(2, 0);
        let mut space = 32i32;
        for &symbol in &ORDER {
            // A code of one symbol is declared with any length and then takes no bits.
            let l = if lone {
                u8::from(counts[symbol] > 0) * 3
            } else {
                lengths[symbol]
            };
            w.put(BITS[l as usize].0, BITS[l as usize].1);
            if l != 0 {
                space -= 32 >> l;
                if space <= 0 {
                    break;
                }
            }
        }
        for &(symbol, extra) in &ops {
            if !lone {
                w.put(
                    lengths[symbol as usize] as u32,
                    codes[symbol as usize] as u64,
                );
            }
            if symbol == 17 {
                w.put(3, extra as u64);
            }
        }
    }
}

/// A run of unused symbols, as the repeat codes (17) that multiply each other.
fn push_zeros(ops: &mut Vec<(u8, u8)>, run: usize) {
    if run < 3 {
        ops.extend(std::iter::repeat_n((0, 0), run));
        return;
    }
    let start = ops.len();
    let mut rest = run - 3;
    loop {
        ops.push((17, (rest & 7) as u8));
        if rest < 8 {
            break;
        }
        rest = (rest >> 3) - 1;
    }
    ops[start..].reverse();
}

fn put_varlen16(w: &mut BitWriter, value: u32) {
    if value == 0 {
        w.put(1, 0);
    } else {
        let n = value.ilog2();
        w.put(1, 1);
        w.put(4, n as u64);
        w.put(n, (value - (1 << n)) as u64);
    }
}

/// Declares `codes`, and which of them each context uses (annex C.2), without run lengths.
pub(crate) fn write_codes(
    w: &mut BitWriter,
    context_map: &[u8],
    config: UintConfig,
    codes: &[PrefixCode],
) {
    w.put(1, 0); // no LZ77
    if context_map.len() > 1 {
        write_context_map(w, context_map);
    }
    write_prefix_codes(w, config, codes);
}

pub(crate) fn write_prefix_codes(w: &mut BitWriter, config: UintConfig, codes: &[PrefixCode]) {
    w.put(1, 1); // prefix codes
    for _ in codes {
        config.write(w, MAX_CODE_LENGTH);
    }
    for code in codes {
        put_varlen16(w, code.lengths.len() as u32 - 1);
    }
    for code in codes {
        if code.lengths.len() > 1 {
            code.write(w);
        }
    }
}

pub(crate) const CONFIG: UintConfig = UintConfig {
    split_exponent: 4,
    msb: 2,
    lsb: 0,
};

pub(crate) fn write_context_map(w: &mut BitWriter, map: &[u8]) {
    let clusters = *map.iter().max().unwrap_or(&0) as u32 + 1;
    let width = u32::BITS - (clusters - 1).leading_zeros();
    if width <= 3 && map.len() <= 64 {
        w.put(1, 1);
        w.put(2, width as u64);
        for &c in map {
            w.put(width, c as u64);
        }
        return;
    }
    // Move-to-front turns runs and alternations into small numbers; keep it if it is shorter.
    let mut recent: Vec<u8> = (0..=255).collect();
    let moved: Vec<u8> = map
        .iter()
        .map(|&c| {
            let at = recent.iter().position(|&r| r == c).unwrap_or(0);
            recent[..=at].rotate_right(1);
            at as u8
        })
        .collect();
    let trial = |symbols: &[u8], mtf: bool| {
        let mut counts = [0u64; 64];
        for &c in symbols {
            counts[CONFIG.split(c as u32).0 as usize] += 1;
        }
        let code = PrefixCode::from_counts(&counts);
        let mut w = BitWriter::default();
        w.put(1, 0); // not the simple form
        w.put(1, mtf as u64);
        w.put(1, 0); // no LZ77
        write_prefix_codes(&mut w, CONFIG, std::slice::from_ref(&code));
        for &c in symbols {
            let (token, n, bits) = CONFIG.split(c as u32);
            code.put(&mut w, token);
            w.put(n, bits as u64);
        }
        w
    };
    let (plain, fronted) = (trial(map, false), trial(&moved, true));
    w.append(if fronted.len() < plain.len() {
        fronted
    } else {
        plain
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths_are_complete_and_limited() {
        let mut fib = [0u64; 40];
        let (mut a, mut b) = (1u64, 1u64);
        for f in fib.iter_mut() {
            *f = a;
            (a, b) = (b, a + b);
        }
        for limit in [6, 7, 15] {
            let lengths = code_lengths(&fib, limit);
            assert!(lengths.iter().all(|&l| l >= 1 && u32::from(l) <= limit));
            let kraft: u64 = lengths
                .iter()
                .map(|&l| 1u64 << (limit - u32::from(l)))
                .sum();
            assert_eq!(kraft, 1 << limit);
        }
    }

    #[test]
    fn a_hybrid_integer_comes_back_from_its_parts() {
        for config in [
            CONFIG,
            UintConfig {
                split_exponent: 4,
                msb: 0,
                lsb: 0,
            },
            UintConfig {
                split_exponent: 4,
                msb: 1,
                lsb: 1,
            },
        ] {
            for value in 0..70_000u32 {
                let (token, n, bits) = config.split(value);
                let split = 1 << config.split_exponent;
                let back = if token < split {
                    token
                } else {
                    let inner = config.msb + config.lsb;
                    let exp = config.split_exponent - inner + ((token - split) >> inner);
                    let low = token & ((1 << config.lsb) - 1);
                    let high =
                        ((token >> config.lsb) & ((1 << config.msb) - 1)) | (1 << config.msb);
                    (((high << exp) | bits) << config.lsb) | low
                };
                assert_eq!((back, if token < split { 0 } else { n }), (value, n));
            }
        }
    }
}
