//! A QR decoder that takes each square's value with how sure the camera was of it, so what is
//! hidden (glare, a crack) is treated as missing rather than wrong. Missing costs half as much
//! error correction as wrong.

/// Error correction codewords per block, by level (L, M, Q, H) and version (ISO/IEC 18004).
const ECC_PER_BLOCK: [[u8; 40]; 4] = [
    [7, 10, 15, 20, 26, 18, 20, 24, 30, 18, 20, 24, 26, 30, 22, 24, 28, 30, 28, 28, 28, 28, 30, 30, 26, 28, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30],
    [10, 16, 26, 18, 24, 16, 18, 22, 22, 26, 30, 22, 22, 24, 24, 28, 28, 26, 26, 26, 26, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28],
    [13, 22, 18, 26, 18, 24, 18, 22, 20, 24, 28, 26, 24, 20, 30, 24, 28, 28, 26, 30, 28, 30, 30, 30, 30, 28, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30],
    [17, 28, 22, 16, 22, 28, 26, 26, 24, 28, 24, 28, 22, 24, 24, 30, 28, 28, 26, 28, 30, 24, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30],
];

const BLOCKS: [[u8; 40]; 4] = [
    [1, 1, 1, 1, 1, 2, 2, 2, 2, 4, 4, 4, 4, 4, 6, 6, 6, 6, 7, 8, 8, 9, 9, 10, 12, 12, 12, 13, 14, 15, 16, 17, 18, 19, 19, 20, 21, 22, 24, 25],
    [1, 1, 1, 2, 2, 4, 4, 4, 5, 5, 5, 8, 9, 9, 10, 10, 11, 13, 14, 16, 17, 17, 18, 20, 21, 23, 25, 26, 28, 29, 31, 33, 35, 37, 38, 40, 43, 45, 47, 49],
    [1, 1, 2, 2, 4, 4, 6, 6, 8, 8, 8, 10, 12, 16, 12, 17, 16, 18, 21, 20, 23, 23, 25, 27, 29, 34, 34, 35, 38, 40, 43, 45, 48, 51, 53, 56, 59, 62, 65, 68],
    [1, 1, 2, 4, 4, 4, 5, 6, 8, 8, 11, 11, 16, 16, 18, 16, 19, 21, 25, 25, 25, 34, 30, 32, 35, 37, 40, 42, 45, 48, 51, 54, 57, 60, 63, 66, 70, 74, 77, 81],
];

/// What a square of a symbol is for.
#[derive(Clone, Copy, PartialEq)]
pub enum Module {
    Data,
    /// Part of a pattern every symbol of this size carries.
    Dark,
    Light,
    /// Format and version bits.
    Info,
}

pub fn version_of(dim: usize) -> Option<usize> {
    (dim >= 21 && dim <= 177 && dim % 4 == 1).then(|| (dim - 17) / 4)
}

pub fn alignment_centres(ver: usize) -> Vec<usize> {
    if ver == 1 {
        return Vec::new();
    }
    let count = ver / 7 + 2;
    let step = if ver == 32 { 26 } else { (ver * 4 + count * 2 + 1) / (count * 2 - 2) * 2 };
    let mut at: Vec<usize> = (0..count - 1).map(|i| ver * 4 + 10 - i * step).collect();
    at.push(6);
    at.reverse();
    at
}

/// The role of every square, row by row.
pub fn layout(ver: usize) -> Vec<Module> {
    let n = ver * 4 + 17;
    let mut map = vec![Module::Data; n * n];
    let set = |map: &mut Vec<Module>, x: usize, y: usize, m: Module| map[y * n + x] = m;
    for i in 0..n {
        let tone = if i % 2 == 0 { Module::Dark } else { Module::Light };
        set(&mut map, i, 6, tone);
        set(&mut map, 6, i, tone);
    }
    // Finders with their light surround.
    for (cx, cy) in [(3i32, 3i32), (n as i32 - 4, 3), (3, n as i32 - 4)] {
        for dy in -4i32..=4 {
            for dx in -4i32..=4 {
                let (x, y) = (cx + dx, cy + dy);
                if x >= 0 && y >= 0 && (x as usize) < n && (y as usize) < n {
                    let ring = dx.abs().max(dy.abs());
                    set(&mut map, x as usize, y as usize, if ring == 2 || ring == 4 { Module::Light } else { Module::Dark });
                }
            }
        }
    }
    let centres = alignment_centres(ver);
    for (i, &cy) in centres.iter().enumerate() {
        for (j, &cx) in centres.iter().enumerate() {
            let last = centres.len() - 1;
            if (i == 0 && j == 0) || (i == 0 && j == last) || (i == last && j == 0) {
                continue;
            }
            for dy in 0..5 {
                for dx in 0..5 {
                    let ring = (dx as i32 - 2).abs().max((dy as i32 - 2).abs());
                    set(&mut map, cx + dx - 2, cy + dy - 2, if ring == 1 { Module::Light } else { Module::Dark });
                }
            }
        }
    }
    for i in 0..9 {
        if i != 6 {
            set(&mut map, 8, i, Module::Info);
            set(&mut map, i, 8, Module::Info);
        }
    }
    for i in 0..8 {
        set(&mut map, n - 1 - i, 8, Module::Info);
        set(&mut map, 8, n - 1 - i, Module::Info);
    }
    set(&mut map, 8, n - 8, Module::Dark);
    if ver >= 7 {
        for i in 0..18 {
            set(&mut map, n - 11 + i % 3, i / 3, Module::Info);
            set(&mut map, i / 3, n - 11 + i % 3, Module::Info);
        }
    }
    map
}

/// Level (as an index into the tables) and mask, from whichever format copy is closest.
fn format(soft: &[f32], n: usize) -> Option<(usize, u8)> {
    let bit = |x: usize, y: usize| (soft[y * n + x] > 0.0) as u32;
    let mut copies = [0u32; 2];
    for i in 0..6 {
        copies[0] |= bit(8, i) << i;
    }
    copies[0] |= bit(8, 7) << 6 | bit(8, 8) << 7 | bit(7, 8) << 8;
    for i in 9..15 {
        copies[0] |= bit(14 - i, 8) << i;
    }
    for i in 0..8 {
        copies[1] |= bit(n - 1 - i, 8) << i;
    }
    for i in 8..15 {
        copies[1] |= bit(8, n - 15 + i) << i;
    }
    let mut best = (u32::MAX, 0u32);
    for data in 0..32u32 {
        let mut rem = data;
        for _ in 0..10 {
            rem = (rem << 1) ^ ((rem >> 9) * 0x537);
        }
        let word = ((data << 10) | rem) ^ 0x5412;
        for c in copies {
            let distance = (c ^ word).count_ones();
            if distance < best.0 {
                best = (distance, data);
            }
        }
    }
    let level = [1, 0, 3, 2][(best.1 >> 3) as usize];
    (best.0 <= 3).then_some((level, (best.1 & 7) as u8))
}

fn masked(mask: u8, x: usize, y: usize) -> bool {
    match mask {
        0 => (x + y) % 2 == 0,
        1 => y % 2 == 0,
        2 => x % 3 == 0,
        3 => (x + y) % 3 == 0,
        4 => (x / 3 + y / 2) % 2 == 0,
        5 => x * y % 2 + x * y % 3 == 0,
        6 => (x * y % 2 + x * y % 3) % 2 == 0,
        _ => ((x + y) % 2 + x * y % 3) % 2 == 0,
    }
}

/// The codewords as laid out, each with how sure the least sure of its eight squares is.
fn codewords(soft: &[f32], map: &[Module], n: usize, mask: u8) -> Vec<(u8, f32)> {
    let mut out = Vec::new();
    let (mut byte, mut sure, mut bits) = (0u8, f32::MAX, 0);
    let mut right = n - 1;
    let mut upward = true;
    loop {
        for step in 0..n {
            let y = if upward { n - 1 - step } else { step };
            for x in [right, right - 1] {
                if map[y * n + x] != Module::Data {
                    continue;
                }
                let v = soft[y * n + x];
                byte = byte << 1 | ((v > 0.0) != masked(mask, x, y)) as u8;
                sure = sure.min(v.abs());
                bits += 1;
                if bits == 8 {
                    out.push((byte, sure));
                    (byte, sure, bits) = (0, f32::MAX, 0);
                }
            }
        }
        upward = !upward;
        if right < 2 {
            break;
        }
        right -= 2;
        // The vertical timing column is no part of a pair.
        if right == 6 {
            right = 5;
        }
    }
    out
}

mod gf {
    pub struct Field {
        pub exp: [u8; 512],
        pub log: [u8; 256],
    }

    pub const FIELD: Field = {
        let mut f = Field { exp: [0; 512], log: [0; 256] };
        let mut x = 1u16;
        let mut i = 0;
        while i < 255 {
            f.exp[i] = x as u8;
            f.exp[i + 255] = x as u8;
            f.log[x as usize] = i as u8;
            x <<= 1;
            if x & 0x100 != 0 {
                x ^= 0x11d;
            }
            i += 1;
        }
        f
    };

    pub fn mul(a: u8, b: u8) -> u8 {
        if a == 0 || b == 0 { 0 } else { FIELD.exp[FIELD.log[a as usize] as usize + FIELD.log[b as usize] as usize] }
    }

    pub fn inv(a: u8) -> u8 {
        FIELD.exp[255 - FIELD.log[a as usize] as usize]
    }

    /// `p`, lowest power first, at `x`.
    pub fn eval(p: &[u8], x: u8) -> u8 {
        p.iter().rev().fold(0, |acc, &c| mul(acc, x) ^ c)
    }
}

/// Corrects `block` (data then `nsym` check codewords) given the positions known to be missing.
/// Returns what it cost, twice the wrong ones plus the missing ones, or None if beyond repair.
pub fn correct(block: &mut [u8], nsym: usize, missing: &[usize]) -> Option<usize> {
    let len = block.len();
    let syndromes = |b: &[u8]| -> Vec<u8> {
        (0..nsym).map(|i| b.iter().fold(0, |acc, &c| gf::mul(acc, gf::FIELD.exp[i]) ^ c)).collect()
    };
    let s = syndromes(block);
    if s.iter().all(|&v| v == 0) {
        return Some(0);
    }
    let f = missing.len();
    if f > nsym {
        return None;
    }
    // Berlekamp-Massey, started from the locator of the missing positions.
    let mut lambda = vec![0u8; nsym + 1];
    lambda[0] = 1;
    for &pos in missing {
        let x = gf::FIELD.exp[len - 1 - pos];
        for i in (1..=nsym).rev() {
            lambda[i] ^= gf::mul(lambda[i - 1], x);
        }
    }
    let mut b = lambda.clone();
    let mut l = f;
    for r in f..nsym {
        let delta = (0..=r).fold(0, |acc, i| acc ^ gf::mul(lambda[i], s[r - i]));
        b.rotate_right(1);
        b[0] = 0;
        if delta == 0 {
            continue;
        }
        let next: Vec<u8> = lambda.iter().zip(&b).map(|(&a, &c)| a ^ gf::mul(delta, c)).collect();
        if 2 * l <= r + f {
            let scale = gf::inv(delta);
            b = lambda.iter().map(|&c| gf::mul(c, scale)).collect();
            l = r + 1 + f - l;
        }
        lambda = next;
    }
    let degree = lambda.iter().rposition(|&c| c != 0)?;
    if degree != l || 2 * l > nsym + f {
        return None;
    }
    let roots: Vec<usize> = (0..len).filter(|&pos| gf::eval(&lambda, gf::inv(gf::FIELD.exp[len - 1 - pos])) == 0).collect();
    if roots.len() != degree {
        return None;
    }
    let omega: Vec<u8> = (0..nsym).map(|k| (0..=k).fold(0, |acc, i| acc ^ gf::mul(lambda[i], s[k - i]))).collect();
    let derivative: Vec<u8> = (1..=degree).map(|i| if i % 2 == 1 { lambda[i] } else { 0 }).collect();
    for &pos in &roots {
        let x = gf::FIELD.exp[len - 1 - pos];
        let at = gf::inv(x);
        let below = gf::eval(&derivative, at);
        if below == 0 {
            return None;
        }
        block[pos] ^= gf::mul(x, gf::mul(gf::eval(&omega, at), gf::inv(below)));
    }
    syndromes(block).iter().all(|&v| v == 0).then(|| 2 * (l - f) + f)
}

/// One block, trying it whole and then with more and more of its least sure codewords set aside.
/// Some check codewords are always left unspent: with none to spare anything "corrects".
fn repair(block: &[(u8, f32)], nsym: usize) -> Option<Vec<u8>> {
    let spare = (nsym / 6).max(4);
    let budget = nsym.saturating_sub(spare);
    let mut order: Vec<usize> = (0..block.len()).collect();
    order.sort_by(|&a, &b| block[a].1.total_cmp(&block[b].1));
    for share in [0, 2, 4, 6, 8] {
        let missing = budget * share / 8;
        let mut out: Vec<u8> = block.iter().map(|c| c.0).collect();
        if correct(&mut out, nsym, &order[..missing]).is_some_and(|cost| cost <= budget) {
            out.truncate(block.len() - nsym);
            return Some(out);
        }
    }
    None
}

/// Splits the interleaved codewords back into blocks and corrects each.
fn data_of(words: &[(u8, f32)], ver: usize, level: usize) -> Option<Vec<u8>> {
    let blocks = BLOCKS[level][ver - 1] as usize;
    let nsym = ECC_PER_BLOCK[level][ver - 1] as usize;
    let total = words.len();
    let short = total / blocks - nsym;
    let long = total % blocks;
    let mut split: Vec<Vec<(u8, f32)>> = vec![Vec::new(); blocks];
    let mut at = words.iter();
    for i in 0..short + 1 {
        for (b, block) in split.iter_mut().enumerate() {
            if i < short || b >= blocks - long {
                block.push(*at.next()?);
            }
        }
    }
    for _ in 0..nsym {
        for block in &mut split {
            block.push(*at.next()?);
        }
    }
    let mut data = Vec::new();
    for block in &split {
        data.extend(repair(block, nsym)?);
    }
    Some(data)
}

/// The text in the data codewords: numeric, alphanumeric and byte segments.
fn text_of(data: &[u8], ver: usize) -> Option<String> {
    let mut at = 0;
    let mut take = |count: usize| -> Option<u32> {
        if at + count > data.len() * 8 {
            return None;
        }
        let v = (at..at + count).fold(0, |v, i| v << 1 | (data[i / 8] >> (7 - i % 8) & 1) as u32);
        at += count;
        Some(v)
    };
    const ALNUM: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:"; // i18n-exempt: the QR alphanumeric alphabet
    let width = |small: usize, mid: usize, big: usize| if ver < 10 { small } else if ver < 27 { mid } else { big };
    let mut out = Vec::new();
    while let Some(mode) = take(4) {
        match mode {
            0 => break,
            1 => {
                let mut left = take(width(10, 12, 14))?;
                while left > 0 {
                    let digits = left.min(3);
                    let v = take([4, 7, 10][digits as usize - 1])?;
                    out.extend(format!("{v:0w$}", w = digits as usize).into_bytes());
                    left -= digits;
                }
            }
            2 => {
                let mut left = take(width(9, 11, 13))?;
                while left > 1 {
                    let v = take(11)? as usize;
                    out.push(*ALNUM.get(v / 45)?);
                    out.push(ALNUM[v % 45]);
                    left -= 2;
                }
                if left == 1 {
                    out.push(*ALNUM.get(take(6)? as usize)?);
                }
            }
            4 => {
                for _ in 0..take(width(8, 16, 16))? {
                    out.push(take(8)? as u8);
                }
            }
            // A character set is named; the bytes that follow are read as UTF-8 either way.
            7 => {
                take(8)?;
            }
            _ => return None,
        }
    }
    String::from_utf8(out).ok().filter(|t| !t.is_empty())
}

/// Reads a symbol from its squares' values: above zero is dark, and the size is how sure.
pub fn decode(soft: &[f32], dim: usize) -> Option<String> {
    decode_seen(soft, dim).or_else(|| {
        // A picture in the middle reads as confidently wrong squares. Called missing instead,
        // they cost the error correction half as much.
        let blanked: Vec<f32> = soft.iter().enumerate().map(|(i, &v)| if under_logo(i % dim, i / dim, dim) { 0.0 } else { v }).collect();
        decode_seen(&blanked, dim)
    })
}

/// Whether a square sits under the shield Vector draws over its codes: 0.28 of the side tall,
/// centred, with a margin of white around it.
pub fn under_logo(x: usize, y: usize, dim: usize) -> bool {
    let off = |v: usize| (v as f32 + 0.5 - dim as f32 / 2.0).abs();
    off(x) <= 0.09 * dim as f32 + 0.75 && off(y) <= 0.14 * dim as f32 + 0.75
}

fn decode_seen(soft: &[f32], dim: usize) -> Option<String> {
    let ver = version_of(dim)?;
    if soft.len() != dim * dim {
        return None;
    }
    let (level, mask) = format(soft, dim)?;
    let words = codewords(soft, &layout(ver), dim, mask);
    text_of(&data_of(&words, ver, level)?, ver)
}

#[cfg(test)]
mod tests {
    use super::*;
    use qrcodegen::{Mask, QrCode, QrCodeEcc, QrSegment, Version};

    fn symbol(text: &str, level: QrCodeEcc, ver: u8, mask: u8) -> (Vec<f32>, usize) {
        let segs = [QrSegment::make_bytes(text.as_bytes())];
        let v = Version::new(ver);
        let qr = QrCode::encode_segments_advanced(&segs, level, v, v, Some(Mask::new(mask)), false).unwrap();
        let n = qr.size() as usize;
        let soft = (0..n * n).map(|i| if qr.get_module((i % n) as i32, (i / n) as i32) { 1.0 } else { -1.0 }).collect();
        (soft, n)
    }

    #[test]
    fn reads_every_version_level_and_mask() {
        let levels = [QrCodeEcc::Low, QrCodeEcc::Medium, QrCodeEcc::Quartile, QrCodeEcc::High];
        for ver in 1..=40u8 {
            for (i, level) in levels.into_iter().enumerate() {
                let (soft, n) = symbol("vector", level, ver, (ver + i as u8) % 8);
                assert_eq!(decode(&soft, n).as_deref(), Some("vector"), "version {ver} level {i}");
                let map = layout(ver as usize);
                for (j, m) in map.iter().enumerate() {
                    if matches!(m, Module::Dark | Module::Light) {
                        assert_eq!(soft[j] > 0.0, *m == Module::Dark, "version {ver} square {j}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_hidden_patch_is_read_when_known_to_be_hidden() {
        let text = "Vector transfer code: 7-orbit-lemon-stage";
        let (mut soft, n) = symbol(text, QrCodeEcc::Quartile, 5, 2);
        // A third of the symbol washed out to "light".
        for y in n / 3..n * 2 / 3 {
            for x in 9..n {
                soft[y * n + x] = -1.0;
            }
        }
        assert_eq!(decode(&soft, n), None, "as wrong squares it is beyond repair");
        for y in n / 3..n * 2 / 3 {
            for x in 9..n {
                soft[y * n + x] = -0.01;
            }
        }
        assert_eq!(decode(&soft, n).as_deref(), Some(text));
    }

    #[test]
    fn corrects_errors_and_erasures_up_to_the_limit_and_no_further() {
        // A real block: version 5 at H carries two data blocks and 22 check codewords each.
        let (soft, n) = symbol("vector", QrCodeEcc::High, 1, 0);
        let (_, mask) = format(&soft, n).unwrap();
        let block: Vec<u8> = codewords(&soft, &layout(1), n, mask).iter().map(|c| c.0).collect();
        let nsym = 17;
        let mut seed = 1u32;
        let mut next = move |m: usize| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (seed >> 16) as usize % m
        };
        for _ in 0..400 {
            let missing = next(nsym + 1);
            let wrong = next((nsym - missing) / 2 + 1);
            let mut spots: Vec<usize> = (0..block.len()).collect();
            for i in 0..missing + wrong {
                let j = i + next(spots.len() - i);
                spots.swap(i, j);
            }
            let mut damaged = block.clone();
            for &p in &spots[..missing + wrong] {
                damaged[p] ^= 1 + next(255) as u8;
            }
            assert_eq!(correct(&mut damaged, nsym, &spots[..missing]), Some(missing + 2 * wrong));
            assert_eq!(damaged, block);
        }
        let mut ruined = block.clone();
        ruined.iter_mut().take(14).for_each(|c| *c ^= 0x5a);
        assert!(correct(&mut ruined, nsym, &[]).is_none_or(|_| ruined != block));
    }

    /// A picture over the middle reads as sure and wrong, more of it than errors alone allow.
    #[test]
    fn a_covered_middle_is_read_past() {
        let code = QrCode::encode_text("transfer 7-orbit-lemon-stage, and a little longer than that", QrCodeEcc::Quartile).unwrap();
        let dim = code.size() as usize;
        let soft: Vec<f32> = (0..dim * dim)
            .map(|i| if under_logo(i % dim, i / dim, dim) || code.get_module((i % dim) as i32, (i / dim) as i32) { 1.0 } else { -1.0 })
            .collect();
        assert_eq!(decode(&soft, dim).as_deref(), Some("transfer 7-orbit-lemon-stage, and a little longer than that"));
    }

    #[test]
    fn noise_reads_nothing() {
        let mut seed = 9u32;
        for dim in [21, 41, 117] {
            for _ in 0..50 {
                let soft: Vec<f32> = (0..dim * dim)
                    .map(|_| {
                        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                        ((seed >> 16) % 200) as f32 / 100.0 - 1.0
                    })
                    .collect();
                assert_eq!(decode(&soft, dim), None);
            }
        }
    }
}
