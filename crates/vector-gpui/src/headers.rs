//! Just enough of AV1 and HEVC headers to weigh a picture for the media engine and to read the
//! colour matrix its stream names, which VideoToolbox guesses from the size when it names none.

/// MSB-first bit reader.
struct Bits<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Bits<'a> {
    fn new(data: &'a [u8]) -> Self {
        Bits { data, at: 0 }
    }

    fn f(&mut self, n: u32) -> Option<u32> {
        let mut v = 0u32;
        for _ in 0..n {
            let byte = *self.data.get(self.at / 8)?;
            v = v << 1 | u32::from(byte >> (7 - self.at % 8) & 1);
            self.at += 1;
        }
        Some(v)
    }

    fn flag(&mut self) -> Option<bool> {
        Some(self.f(1)? == 1)
    }

    fn skip(&mut self, n: usize) -> Option<()> {
        self.at += n;
        (self.at <= self.data.len() * 8).then_some(())
    }

    /// Exp-Golomb: AV1's uvlc and HEVC's ue(v).
    fn ue(&mut self) -> Option<u32> {
        let mut zeros = 0;
        while !self.flag()? {
            zeros += 1;
            if zeros >= 32 {
                return None;
            }
        }
        Some(self.f(zeros)? + ((1u32 << zeros) - 1))
    }

    fn ns(&mut self, n: u32) -> Option<u32> {
        let w = 32 - n.leading_zeros();
        let m = (1u32 << w) - n;
        let v = self.f(w - 1)?;
        if v < m { Some(v) } else { Some((v << 1) - m + self.f(1)?) }
    }
}

/// The OBUs of an AV1 stream as (type, payload).
fn obus(mut data: &[u8]) -> impl Iterator<Item = (u8, &[u8])> {
    std::iter::from_fn(move || {
        let (&h, rest) = data.split_first()?;
        let rest = rest.get(usize::from(h >> 2 & 1)..)?;
        let (len, rest) = if h >> 1 & 1 == 1 {
            let mut len = 0u64;
            let mut i = 0;
            loop {
                let b = *rest.get(i)?;
                len |= u64::from(b & 0x7F) << (7 * i);
                i += 1;
                if b & 0x80 == 0 || i == 8 {
                    break;
                }
            }
            (usize::try_from(len).ok()?, &rest[i..])
        } else {
            (rest.len(), rest)
        };
        let payload = rest.get(..len)?;
        data = &rest[len..];
        Some((h >> 3 & 0xF, payload))
    })
}

/// What a still frame's header needs from the AV1 sequence header, and its matrix.
struct Seq {
    reduced: bool,
    w_bits: u32,
    h_bits: u32,
    max_w: u32,
    max_h: u32,
    id_len: Option<u32>,
    sb128: bool,
    screen: u32,
    integer_mv: u32,
    order_bits: u32,
    superres: bool,
    matrix: Option<u16>,
}

fn sequence(b: &mut Bits) -> Option<Seq> {
    let profile = b.f(3)?;
    b.f(1)?;
    let reduced = b.flag()?;
    if reduced {
        b.f(5)?;
    } else {
        if b.flag()? {
            b.f(32)?;
            b.f(32)?;
            if b.flag()? {
                b.ue()?;
            }
            // A decoder model puts per-operating-point fields into frame headers; stills never carry one.
            if b.flag()? {
                return None;
            }
        }
        let delays = b.flag()?;
        for _ in 0..=b.f(5)? {
            b.f(12)?;
            if b.f(5)? > 7 {
                b.f(1)?;
            }
            if delays && b.flag()? {
                b.f(4)?;
            }
        }
    }
    let (w_bits, h_bits) = (b.f(4)? + 1, b.f(4)? + 1);
    let (max_w, max_h) = (b.f(w_bits)? + 1, b.f(h_bits)? + 1);
    let id_len = if !reduced && b.flag()? { Some(b.f(4)? + 2 + b.f(3)? + 1) } else { None };
    let sb128 = b.flag()?;
    b.f(2)?;
    let (mut screen, mut integer_mv, mut order_bits) = (2, 2, 0);
    if !reduced {
        b.f(4)?;
        let order = b.flag()?;
        if order {
            b.f(2)?;
        }
        screen = if b.flag()? { 2 } else { b.f(1)? };
        integer_mv = if screen > 0 { if b.flag()? { 2 } else { b.f(1)? } } else { 2 };
        if order {
            order_bits = b.f(3)? + 1;
        }
    }
    let superres = b.flag()?;
    // enable_cdef, enable_restoration, then the colour config.
    b.f(2)?;
    if b.flag()? && profile == 2 {
        b.f(1)?;
    }
    if profile != 1 {
        b.f(1)?;
    }
    let matrix = if b.flag()? {
        b.f(16)?;
        Some(b.f(8)? as u16).filter(|&m| m != 2)
    } else {
        None
    };
    Some(Seq { reduced, w_bits, h_bits, max_w, max_h, id_len, sb128, screen, integer_mv, order_bits, superres, matrix })
}

fn tile_log2(size: u32, target: u32) -> u32 {
    let mut k = 0;
    while (size << k) < target {
        k += 1;
    }
    k
}

/// Tiles in a still key frame's header.
fn frame_tiles(s: &Seq, b: &mut Bits) -> Option<u32> {
    let mut screen = s.screen;
    if !s.reduced {
        // show_existing_frame, then a shown key frame only.
        if b.flag()? || b.f(2)? != 0 || !b.flag()? {
            return None;
        }
    }
    let no_cdf_update = b.flag()?;
    if screen == 2 {
        screen = b.f(1)?;
    }
    if screen == 1 && s.integer_mv == 2 {
        b.f(1)?;
    }
    if let Some(n) = s.id_len {
        b.f(n)?;
    }
    let size_override = !s.reduced && b.flag()?;
    b.f(s.order_bits)?;
    let (mut w, h) = if size_override { (b.f(s.w_bits)? + 1, b.f(s.h_bits)? + 1) } else { (s.max_w, s.max_h) };
    let upscaled = w;
    if s.superres && b.flag()? {
        let denom = b.f(3)? + 9;
        w = (upscaled * 8 + denom / 2) / denom;
    }
    if b.flag()? {
        b.f(32)?;
    }
    // allow_intrabc then disable_frame_end_update_cdf, where present.
    if screen == 1 && upscaled == w {
        b.f(1)?;
    }
    if !s.reduced && !no_cdf_update {
        b.f(1)?;
    }
    let (mi_cols, mi_rows) = (2 * w.div_ceil(8), 2 * h.div_ceil(8));
    let shift = if s.sb128 { 5 } else { 4 };
    let (sb_cols, sb_rows) = ((mi_cols + (1 << shift) - 1) >> shift, (mi_rows + (1 << shift) - 1) >> shift);
    let sb_size = shift + 2;
    let max_w_sb = 4096 >> sb_size;
    let min_cols_log2 = tile_log2(max_w_sb, sb_cols);
    let max_cols_log2 = tile_log2(1, sb_cols.min(64));
    let max_rows_log2 = tile_log2(1, sb_rows.min(64));
    let min_log2 = min_cols_log2.max(tile_log2((4096 * 2304) >> (2 * sb_size), sb_rows * sb_cols));
    let count = |sb: u32, log2: u32| sb.div_ceil(((sb + (1 << log2) - 1) >> log2).max(1));
    if b.flag()? {
        let mut cols = min_cols_log2;
        while cols < max_cols_log2 && b.flag()? {
            cols += 1;
        }
        let mut rows = min_log2.saturating_sub(cols);
        while rows < max_rows_log2 && b.flag()? {
            rows += 1;
        }
        Some(count(sb_cols, cols) * count(sb_rows, rows))
    } else {
        let (mut start, mut widest, mut cols) = (0, 0, 0);
        while start < sb_cols {
            let size = b.ns((sb_cols - start).min(max_w_sb))? + 1;
            widest = widest.max(size);
            start += size;
            cols += 1;
        }
        let area = if min_log2 > 0 { (sb_rows * sb_cols) >> (min_log2 + 1) } else { sb_rows * sb_cols };
        let max_h_sb = (area / widest.max(1)).max(1);
        let (mut start, mut rows) = (0, 0);
        while start < sb_rows {
            start += b.ns((sb_rows - start).min(max_h_sb))? + 1;
            rows += 1;
        }
        Some(cols * rows)
    }
}

/// A still AV1 picture's tile count and signalled matrix, from its `av1C` payload and data.
pub fn av1(config: &[u8], data: &[u8]) -> Option<(u32, Option<u16>)> {
    let mut seq = None;
    for (kind, payload) in obus(config.get(4..).unwrap_or_default()).chain(obus(data)) {
        match kind {
            1 => seq = sequence(&mut Bits::new(payload)),
            3 | 6 => {
                let seq = seq.as_ref()?;
                return Some((frame_tiles(seq, &mut Bits::new(payload))?, seq.matrix));
            }
            _ => {}
        }
    }
    None
}

/// The matrix an `hvcC`'s sequence parameter set names, as FFmpeg reports it; None if unreadable.
pub fn hevc_matrix(hvcc: &[u8]) -> Option<Option<u16>> {
    let mut at = 23;
    for _ in 0..*hvcc.get(22)? {
        let kind = hvcc.get(at)? & 0x3F;
        let n = u16::from_be_bytes([*hvcc.get(at + 1)?, *hvcc.get(at + 2)?]);
        at += 3;
        for _ in 0..n {
            let len = usize::from(u16::from_be_bytes([*hvcc.get(at)?, *hvcc.get(at + 1)?]));
            let nal = hvcc.get(at + 2..at + 2 + len)?;
            at += 2 + len;
            if kind == 33 {
                return sps_matrix(nal);
            }
        }
    }
    None
}

fn sps_matrix(nal: &[u8]) -> Option<Option<u16>> {
    // The RBSP: emulation prevention bytes out, NAL header skipped.
    let mut rbsp = Vec::with_capacity(nal.len());
    let mut zeros = 0;
    for &x in nal.get(2..)? {
        if zeros >= 2 && x == 3 {
            zeros = 0;
            continue;
        }
        zeros = if x == 0 { zeros + 1 } else { 0 };
        rbsp.push(x);
    }
    let b = &mut Bits::new(&rbsp);
    b.f(4)?;
    let sub_layers = b.f(3)? as usize;
    b.f(1)?;
    // profile_tier_level
    b.skip(88 + 8)?;
    let mut present = [(false, false); 8];
    for p in present.iter_mut().take(sub_layers) {
        *p = (b.flag()?, b.flag()?);
    }
    if sub_layers > 0 {
        b.skip(2 * (8 - sub_layers))?;
    }
    for &(profile, level) in present.iter().take(sub_layers) {
        b.skip(if profile { 88 } else { 0 } + if level { 8 } else { 0 })?;
    }
    b.ue()?;
    if b.ue()? == 3 {
        b.f(1)?;
    }
    b.ue()?;
    b.ue()?;
    if b.flag()? {
        for _ in 0..4 {
            b.ue()?;
        }
    }
    b.ue()?;
    b.ue()?;
    let poc_bits = b.ue()? + 4;
    let all = b.flag()?;
    for _ in if all { 0 } else { sub_layers }..=sub_layers {
        for _ in 0..3 {
            b.ue()?;
        }
    }
    for _ in 0..6 {
        b.ue()?;
    }
    if b.flag()? && b.flag()? {
        for size in 0..4 {
            for _ in (0..6).step_by(if size == 3 { 3 } else { 1 }) {
                if !b.flag()? {
                    b.ue()?;
                } else {
                    for _ in 0..64.min(1 << (4 + (size << 1))) + usize::from(size > 1) {
                        b.ue()?;
                    }
                }
            }
        }
    }
    b.f(2)?;
    if b.flag()? {
        b.f(8)?;
        b.ue()?;
        b.ue()?;
        b.f(1)?;
    }
    let sets = b.ue()? as usize;
    if sets > 64 {
        return None;
    }
    let mut deltas = Vec::with_capacity(sets);
    for i in 0..sets {
        let n = if i > 0 && b.flag()? {
            b.f(1)?;
            b.ue()?;
            let mut n = 0;
            for _ in 0..=*deltas.get(i - 1)? {
                if b.flag()? || b.flag()? {
                    n += 1;
                }
            }
            n
        } else {
            let n = b.ue()? + b.ue()?;
            if n > 32 {
                return None;
            }
            for _ in 0..n {
                b.ue()?;
                b.f(1)?;
            }
            n
        };
        deltas.push(n);
    }
    if b.flag()? {
        let n = b.ue()?;
        if n > 32 {
            return None;
        }
        for _ in 0..n {
            b.f(poc_bits)?;
            b.f(1)?;
        }
    }
    b.f(2)?;
    // vui_parameters
    if !b.flag()? {
        return Some(None);
    }
    if b.flag()? && b.f(8)? == 255 {
        b.f(32)?;
    }
    if b.flag()? {
        b.f(1)?;
    }
    if !b.flag()? {
        return Some(None);
    }
    b.f(4)?;
    if !b.flag()? {
        return Some(None);
    }
    b.f(16)?;
    let m = b.f(8)? as u16;
    Some(matches!(m, 0 | 1 | 4..=7 | 9 | 10).then_some(m))
}
