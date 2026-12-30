//! Asymmetric numeral systems as JPEG XL codes them (annex C): histograms summing to 4096,
//! decoded through alias tables, so the encoder builds the same tables to find each state.

use crate::bits::BitWriter;
use crate::entropy::{CONFIG, write_context_map};
use crate::simd::log2;

const PRECISION: u32 = 12;
const TOTAL: u32 = 1 << PRECISION;
/// The state a stream starts from, which its decoder ends on.
const SIGNATURE: u32 = 0x13 << 16;
const MAX_CLUSTERS: usize = 64;

/// A value and the context it is read in.
#[derive(Clone, Copy)]
pub(crate) struct Token(u32);

const VALUE_BITS: u32 = 18;

impl Token {
    #[inline(always)]
    pub fn new(context: usize, value: u32) -> Self {
        debug_assert!(value < 1 << VALUE_BITS && context < 1 << (32 - VALUE_BITS));
        Self((context as u32) << VALUE_BITS | value)
    }
    #[inline(always)]
    fn context(self) -> usize {
        (self.0 >> VALUE_BITS) as usize
    }
    #[inline(always)]
    fn value(self) -> u32 {
        self.0 & ((1 << VALUE_BITS) - 1)
    }
}

/// A token already cut into its symbol and the bits that follow it.
#[derive(Clone, Copy)]
pub(crate) struct Symbol {
    context: u8,
    symbol: u8,
    n: u8,
    extra: u32,
}

impl Symbol {
    #[inline(always)]
    pub fn new(context: usize, (symbol, n, extra): (u32, u32, u32)) -> Self {
        Self {
            context: context as u8,
            symbol: symbol as u8,
            n: n as u8,
            extra,
        }
    }
}

/// Symbol counts per context. An alphabet of 128 covers every value a token can hold.
pub(crate) const ALPHABET: usize = 128;

pub(crate) struct Histograms(pub Vec<[u32; ALPHABET]>);

impl Histograms {
    pub fn new(contexts: usize) -> Self {
        Self(vec![[0; ALPHABET]; contexts])
    }

    pub fn add(&mut self, other: &Histograms) {
        for (mine, theirs) in self.0.iter_mut().zip(&other.0) {
            for (m, t) in mine.iter_mut().zip(theirs) {
                *m += t;
            }
        }
    }

    pub fn count(&mut self, tokens: &[Token]) {
        for &t in tokens {
            self.0[t.context()][CONFIG.split(t.value()).0 as usize] += 1;
        }
    }
}

/// About how many bits `tokens` would take, without building their codes.
pub(crate) fn estimate<'a>(contexts: usize, tokens: impl Iterator<Item = &'a [Token]>) -> f32 {
    let mut histograms = Histograms::new(contexts);
    let mut extra = 0u64;
    for part in tokens {
        for &t in part {
            let (symbol, n, _) = CONFIG.split(t.value());
            histograms.0[t.context()][symbol as usize] += 1;
            extra += u64::from(n);
        }
    }
    let empty = [[0u32; LANES]; ALPHABET / LANES];
    let coded = histograms.0.iter().map(|h| {
        let (lanes, _) = h.as_chunks::<LANES>();
        entropy_bits(lanes, &empty)
    });
    coded.sum::<f32>() + extra as f32
}

/// The bits an ideal code would spend on two histograms taken as one:
/// `total * log2(total)` less each `count * log2(count)`.
#[inline(always)]
fn entropy_bits(a: &[[u32; LANES]], b: &[[u32; LANES]]) -> f32 {
    let (mut total, mut sum) = ([0u32; LANES], [0f32; LANES]);
    for (a, b) in a.iter().zip(b) {
        for i in 0..LANES {
            let c = a[i] + b[i];
            total[i] += c;
            // Zero comes out as zero, so there is nothing to branch on.
            sum[i] += c as f32 * log2(c as f32);
        }
    }
    let total: u32 = total.iter().sum();
    if total == 0 {
        0.0
    } else {
        total as f32 * log2(total as f32) - sum.iter().sum::<f32>()
    }
}

const LANES: usize = 8;

/// Groups contexts whose statistics are near enough to share one code.
fn cluster(h: &Histograms) -> (Vec<u8>, Vec<[u32; ALPHABET]>) {
    let n = h.0.len();
    let totals: Vec<u64> =
        h.0.iter()
            .map(|x| x.iter().map(|&c| u64::from(c)).sum())
            .collect();
    // No context's symbols reach past this many eights.
    let reach =
        h.0.iter()
            .filter_map(|x| x.iter().rposition(|&c| c != 0))
            .max()
            .map_or(0, |top| top / LANES + 1);
    fn eights(x: &[u32; ALPHABET], reach: usize) -> &[[u32; LANES]] {
        &x.as_chunks::<LANES>().0[..reach]
    }
    let none = [0u32; ALPHABET];
    let bits_of = |x: &[u32; ALPHABET]| entropy_bits(eights(x, reach), eights(&none, reach));
    let own: Vec<f32> = h.0.iter().map(bits_of).collect();
    let used: Vec<usize> = (0..n).filter(|&i| totals[i] > 0).collect();
    let mut map = vec![0u8; n];
    let Some(&first) = used.iter().max_by_key(|&&i| totals[i]) else {
        return (map, vec![[0; ALPHABET]]);
    };
    // What merging two histograms costs over coding them apart.
    let distance = |a: &[u32; ALPHABET], a_bits: f32, b: &[u32; ALPHABET], b_bits: f32| {
        entropy_bits(eights(a, reach), eights(b, reach)) - a_bits - b_bits
    };
    let mut centers = vec![first];
    let mut near: Vec<f32> = vec![f32::MAX; n];
    loop {
        let last = *centers.last().expect("a center");
        let mut far = (0.0f32, usize::MAX);
        for &i in &used {
            let d = distance(&h.0[i], own[i], &h.0[last], own[last]);
            near[i] = near[i].min(d);
            if near[i] > far.0 {
                far = (near[i], i);
            }
        }
        // A code of its own costs a header: worth it only past about that many bits.
        if far.0 < 150.0 || centers.len() == MAX_CLUSTERS {
            break;
        }
        centers.push(far.1);
    }
    let mut sums: Vec<[u32; ALPHABET]> = centers.iter().map(|&c| h.0[c]).collect();
    let mut bits: Vec<f32> = centers.iter().map(|&c| own[c]).collect();
    for (k, &c) in centers.iter().enumerate() {
        map[c] = k as u8;
    }
    for &i in &used {
        if centers.contains(&i) {
            continue;
        }
        let mut best = (f32::MAX, 0);
        for (k, sum) in sums.iter().enumerate() {
            let d = distance(&h.0[i], own[i], sum, bits[k]);
            if d < best.0 {
                best = (d, k);
            }
        }
        for (s, v) in sums[best.1].iter_mut().zip(&h.0[i]) {
            *s += v;
        }
        bits[best.1] = bits_of(&sums[best.1]);
        map[i] = best.1 as u8;
    }
    // Contexts never used cost least in the context map when they repeat their neighbour.
    let mut previous = 0;
    for i in 0..n {
        if totals[i] == 0 {
            map[i] = previous;
        }
        previous = map[i];
    }
    // The decoder wants every cluster number up to the highest to appear, in any order.
    let mut renumber = vec![u8::MAX; sums.len()];
    let mut order = Vec::new();
    for m in &mut map {
        let old = *m as usize;
        if renumber[old] == u8::MAX {
            renumber[old] = order.len() as u8;
            order.push(sums[old]);
        }
        *m = renumber[old];
    }
    (map, order)
}

/// Frequencies summing to 4096, at least one for every symbol that occurs.
fn normalise(counts: &[u32; ALPHABET]) -> [u16; ALPHABET] {
    let total: u64 = counts.iter().map(|&c| u64::from(c)).sum();
    let mut freq = [0u16; ALPHABET];
    if total == 0 {
        freq[0] = TOTAL as u16;
        return freq;
    }
    let mut sum = 0i64;
    for (f, &c) in freq.iter_mut().zip(counts) {
        if c != 0 {
            *f = ((u64::from(c) * u64::from(TOTAL) + total / 2) / total).clamp(1, u64::from(TOTAL))
                as u16;
            sum += i64::from(*f);
        }
    }
    // Rounding leaves the sum a little off; the commonest symbols feel a correction least.
    while sum != i64::from(TOTAL) {
        let i = (0..ALPHABET).max_by_key(|&i| freq[i]).expect("a symbol");
        let step = (i64::from(TOTAL) - sum).max(1 - i64::from(freq[i]));
        freq[i] = (i64::from(freq[i]) + step) as u16;
        sum += step;
    }
    freq
}

/// One distribution ready to encode with: where each symbol's states sit among the 4096.
struct Code {
    freq: [u16; ALPHABET],
    /// `ceil(2^44 / freq)` for each symbol.
    reciprocal: [u64; ALPHABET],
    start: [u16; ALPHABET],
    /// Indexed by `start[symbol] + offset`: the state residue the decoder maps back to them.
    residue: Vec<u16>,
}

impl Code {
    /// Builds the decoder's alias table (annex C.2.6) and inverts it.
    fn new(freq: [u16; ALPHABET], log_alphabet: u32) -> Self {
        let size = 1usize << log_alphabet;
        let entry = TOTAL >> log_alphabet;
        let mut start = [0u16; ALPHABET];
        let mut at = 0;
        for (s, &f) in start.iter_mut().zip(&freq) {
            *s = at;
            at += f;
        }
        let used = freq.iter().rposition(|&f| f != 0).map_or(0, |i| i + 1);
        let mut residue = vec![0u16; TOTAL as usize];
        if let Some(only) = freq.iter().position(|&f| u32::from(f) == TOTAL) {
            // A lone symbol never changes the state.
            for (r, slot) in residue.iter_mut().enumerate() {
                *slot = r as u16;
            }
            debug_assert_eq!(start[only], 0);
            return Self {
                reciprocal: reciprocals(&freq),
                freq,
                start,
                residue,
            };
        }
        let mut cutoff = vec![0u32; size];
        let mut right = vec![0usize; size];
        let mut offset = vec![0u32; size];
        let (mut over, mut under) = (Vec::new(), Vec::new());
        for i in 0..size {
            cutoff[i] = if i < used { u32::from(freq[i]) } else { 0 };
            if cutoff[i] > entry {
                over.push(i);
            } else if cutoff[i] < entry {
                under.push(i);
            }
        }
        while let Some(o) = over.pop() {
            let u = under.pop().expect("overfull implies underfull");
            cutoff[o] -= entry - cutoff[u];
            right[u] = o;
            offset[u] = cutoff[o];
            match cutoff[o].cmp(&entry) {
                std::cmp::Ordering::Less => under.push(o),
                std::cmp::Ordering::Greater => over.push(o),
                std::cmp::Ordering::Equal => {}
            }
        }
        for i in 0..size {
            if cutoff[i] == entry {
                right[i] = i;
                offset[i] = 0;
                cutoff[i] = 0;
            } else {
                offset[i] -= cutoff[i];
            }
            for pos in 0..entry {
                let (symbol, within) = if pos >= cutoff[i] {
                    (right[i], offset[i] + pos)
                } else {
                    (i, pos)
                };
                residue[start[symbol] as usize + within as usize] = (i as u32 * entry + pos) as u16;
            }
        }
        Self {
            reciprocal: reciprocals(&freq),
            freq,
            start,
            residue,
        }
    }

    /// Declares a distribution. `shift` says how many of each frequency's low bits are sent; the
    /// frequencies are already rounded to it.
    fn write(freq: &[u16; ALPHABET], shift: u32, w: &mut BitWriter) {
        let used = freq.iter().rposition(|&f| f != 0).map_or(0, |i| i + 1);
        let mut present = freq.iter().enumerate().filter(|&(_, &f)| f != 0);
        if let (Some((first, &f)), second, None) = (present.next(), present.next(), present.next())
        {
            w.put(1, 1); // simple
            w.put(1, u64::from(second.is_some()));
            put_varlen8(w, first as u32);
            if let Some((second, _)) = second {
                put_varlen8(w, second as u32);
                w.put(PRECISION, u64::from(f));
            }
            return;
        }
        w.put(1, 0);
        w.put(1, 0); // not flat
        // The shift plus one, as its bit length in ones and then what is below the top bit.
        let length = (shift + 1).ilog2();
        w.put(length, (1 << length) - 1);
        if length < 3 {
            w.put(1, 0);
        }
        w.put(length, u64::from(shift + 1 - (1 << length)));
        let length = used.max(3);
        put_varlen8(w, length as u32 - 3);
        // The fixed code for each `log2(count) + 1`, zero for an absent symbol.
        const LOGCOUNT: [(u32, u64); 13] = [
            (5, 17),
            (4, 11),
            (4, 15),
            (4, 3),
            (4, 9),
            (4, 7),
            (3, 4),
            (3, 2),
            (3, 5),
            (3, 6),
            (3, 0),
            (6, 33),
            (7, 1),
        ];
        let log = |f: u16| if f == 0 { 0 } else { f.ilog2() + 1 };
        let largest = freq[..length]
            .iter()
            .map(|&f| log(f))
            .max()
            .expect("symbols");
        // The first of the largest is not sent: the decoder takes it as what is left.
        let omitted = freq
            .iter()
            .position(|&f| log(f) == largest)
            .expect("one of them");
        for &f in &freq[..length] {
            let (n, bits) = LOGCOUNT[log(f) as usize];
            w.put(n, bits);
        }
        for (i, &f) in freq[..length].iter().enumerate() {
            if i != omitted && f > 1 {
                let code = f.ilog2();
                let count = sent_bits(code, shift);
                w.put(count, u64::from(f - (1 << code)) >> (code - count));
            }
        }
    }
}

fn reciprocals(freq: &[u16; ALPHABET]) -> [u64; ALPHABET] {
    freq.map(|f| (1u64 << 44).div_ceil(u64::from(f.max(1))))
}

/// How many of the bits below its top one a frequency of `1 << code` or more sends.
fn sent_bits(code: u32, shift: u32) -> u32 {
    (shift as i32 - ((PRECISION - code) >> 1) as i32).clamp(0, code as i32) as u32
}

/// The frequencies to declare for `counts` and the precision to declare them at: whichever
/// makes the declaration and what it codes smallest together.
fn fit(counts: &[u32; ALPHABET]) -> ([u16; ALPHABET], u32) {
    let exact = normalise(counts);
    if exact.iter().filter(|&&f| f != 0).count() <= 2 {
        return (exact, 13);
    }
    let largest = exact
        .iter()
        .map(|&f| f.checked_ilog2())
        .max()
        .expect("symbols");
    // The one the decoder is left to work out, which soaks up what the rounding sheds.
    let omitted = exact
        .iter()
        .position(|&f| f.checked_ilog2() == largest)
        .expect("one of them");
    let mut best = (f32::MAX, exact, 13);
    for shift in [13, 9, 7, 5, 3, 1] {
        let mut freq = exact;
        let mut others = 0;
        for (i, f) in freq.iter_mut().enumerate() {
            if i != omitted && *f > 1 {
                let code = f.ilog2();
                *f &= !((1u16 << (code - sent_bits(code, shift))) - 1);
            }
            if i != omitted {
                others += *f;
            }
        }
        freq[omitted] = TOTAL as u16 - others;
        let mut header = BitWriter::default();
        Code::write(&freq, shift, &mut header);
        let mut bits = header.len() as f32;
        for (&count, &f) in counts.iter().zip(&freq) {
            if count != 0 {
                bits += count as f32 * (PRECISION as f32 - log2(f32::from(f)));
            }
        }
        if bits < best.0 {
            best = (bits, freq, shift);
        }
    }
    (best.1, best.2)
}

fn put_varlen8(w: &mut BitWriter, value: u32) {
    if value == 0 {
        w.put(1, 0);
    } else {
        let n = value.ilog2();
        w.put(1, 1);
        w.put(3, u64::from(n));
        w.put(n, u64::from(value - (1 << n)));
    }
}

/// The codes of one set of contexts, shared by any number of streams.
pub(crate) struct Ans {
    map: Vec<u8>,
    log_alphabet: u32,
    freqs: Vec<[u16; ALPHABET]>,
    shifts: Vec<u32>,
    codes: Vec<Code>,
}

impl Ans {
    pub fn new(histograms: &Histograms) -> Self {
        let (map, sums) = cluster(histograms);
        let (freqs, shifts): (Vec<[u16; ALPHABET]>, Vec<u32>) = sums.iter().map(fit).unzip();
        let used = freqs
            .iter()
            .filter_map(|f| f.iter().rposition(|&f| f != 0))
            .max()
            .unwrap_or(0)
            + 1;
        let log_alphabet = used.next_power_of_two().trailing_zeros().clamp(5, 7);
        let codes = freqs.iter().map(|&f| Code::new(f, log_alphabet)).collect();
        Self {
            map,
            log_alphabet,
            freqs,
            shifts,
            codes,
        }
    }

    /// The declaration of the codes, without run lengths.
    pub fn write_header(&self, w: &mut BitWriter) {
        w.put(1, 0); // no LZ77
        self.write_codes(&self.map, w);
    }

    /// As [`Ans::write_header`], for streams with copies: symbols from `lengths` up are a copy's
    /// length less `shortest`, followed by its distance. The last context is the distances';
    /// `order` names the context the decoder numbers each of the others by.
    pub fn write_header_copying(
        &self,
        w: &mut BitWriter,
        order: &[usize],
        lengths: u32,
        shortest: u32,
    ) {
        w.put(1, 1); // LZ77
        w.put(2, 3); // lengths begin at
        w.put(15, u64::from(lengths - 8));
        debug_assert_eq!(shortest, 3);
        w.put(2, 0);
        CONFIG.write(w, 8);
        let map: Vec<u8> = order
            .iter()
            .chain(std::iter::once(&order.len()))
            .map(|&c| self.map[c])
            .collect();
        self.write_codes(&map, w);
    }

    fn write_codes(&self, map: &[u8], w: &mut BitWriter) {
        if map.len() > 1 {
            write_context_map(w, map);
        }
        w.put(1, 0); // not prefix codes
        w.put(2, u64::from(self.log_alphabet - 5));
        for _ in &self.freqs {
            CONFIG.write(w, self.log_alphabet);
        }
        for (f, &shift) in self.freqs.iter().zip(&self.shifts) {
            Code::write(f, shift, w);
        }
    }

    /// Writes one stream. ANS runs backwards, so the bits are gathered first.
    pub fn write_stream(&self, tokens: &[Token], w: &mut BitWriter) {
        let split = |t: &Token| {
            let (symbol, n, extra) = CONFIG.split(t.value());
            (t.context(), symbol, n, extra)
        };
        self.write_reversed(tokens.iter().rev().map(split), tokens.len(), w);
    }

    pub fn write_symbols(&self, symbols: &[Symbol], w: &mut BitWriter) {
        let parts = |s: &Symbol| {
            (
                usize::from(s.context),
                u32::from(s.symbol),
                u32::from(s.n),
                s.extra,
            )
        };
        self.write_reversed(symbols.iter().rev().map(parts), symbols.len(), w);
    }

    #[inline(always)]
    fn write_reversed(
        &self,
        backwards: impl Iterator<Item = (usize, u32, u32, u32)>,
        count: usize,
        w: &mut BitWriter,
    ) {
        let mut state = SIGNATURE;
        let mut chunks: Vec<(u64, u32)> = Vec::with_capacity(count);
        for (context, symbol, n, extra) in backwards {
            let code = &self.codes[self.map[context] as usize];
            let freq = u32::from(code.freq[symbol as usize]);
            debug_assert!(freq > 0);
            let (mut bits, mut len) = (u64::from(extra), n);
            if state >> (32 - PRECISION) >= freq {
                // The decoder takes these sixteen before the value's own bits.
                bits = bits << 16 | u64::from(state & 0xFFFF);
                len += 16;
                state >>= 16;
            }
            // `state / freq` as a multiplication: exact, since the state is now under
            // `freq << 20` and so the product fits.
            let quotient =
                (u64::from(state).wrapping_mul(code.reciprocal[symbol as usize]) >> 44) as u32;
            let offset = state - quotient * freq;
            let residue = code.residue[usize::from(code.start[symbol as usize]) + offset as usize];
            state = quotient << PRECISION | u32::from(residue);
            chunks.push((bits, len));
        }
        w.put(32, u64::from(state));
        for &(bits, len) in chunks.iter().rev() {
            w.put(len, bits);
        }
    }
}
