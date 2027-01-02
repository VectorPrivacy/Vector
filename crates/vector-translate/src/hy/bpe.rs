//! Hunyuan's byte-level BPE: GPT-2's byte alphabet, merges by rank, and a pre-tokenizer
//! written as scanners. The 1.8B's runs in three stages (digits in threes, CJK runs, then words
//! and punctuation); the 7B uses Qwen2's single pattern.

use std::collections::HashMap;

use unicode_general_category::{GeneralCategory as G, get_general_category};

pub struct Bpe {
    tokens: Vec<Box<str>>,
    ids: HashMap<Box<str>, u32>,
    /// (left, right) → (rank, merged id).
    merges: HashMap<(u32, u32), (u32, u32)>,
    byte_char: [char; 256],
    char_byte: HashMap<char, u8>,
    pre: Pre,
}

/// Which pre-tokenizer a model was trained with, as its `tokenizer.ggml.pre` names it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pre {
    HunyuanDense,
    Qwen2,
}

impl Pre {
    pub fn named(name: &str) -> Option<Pre> {
        match name {
            "hunyuan-dense" => Some(Pre::HunyuanDense),
            "hunyuan" | "qwen2" => Some(Pre::Qwen2),
            _ => None,
        }
    }
}

impl Bpe {
    pub fn new(tokens: Vec<Box<str>>, merges: &[&str], pre: Pre) -> Bpe {
        let ids: HashMap<Box<str>, u32> = tokens.iter().enumerate().map(|(i, t)| (t.clone(), i as u32)).collect();
        let mut m = HashMap::with_capacity(merges.len());
        for (rank, line) in merges.iter().enumerate() {
            let Some((a, b)) = line.split_once(' ') else { continue };
            let (Some(&ia), Some(&ib)) = (ids.get(a), ids.get(b)) else { continue };
            let joined: String = [a, b].concat();
            if let Some(&ij) = ids.get(joined.as_str()) {
                m.entry((ia, ib)).or_insert((rank as u32, ij));
            }
        }
        let byte_char = byte_alphabet();
        let char_byte = byte_char.iter().enumerate().map(|(b, &c)| (c, b as u8)).collect();
        Bpe { tokens, ids, merges: m, byte_char, char_byte, pre }
    }

    pub fn vocab_size(&self) -> usize {
        self.tokens.len()
    }

    pub fn encode(&self, text: &str, out: &mut Vec<u32>) {
        for piece in pretokenize(self.pre, text) {
            self.encode_piece(piece, out);
        }
    }

    fn encode_piece(&self, piece: &str, out: &mut Vec<u32>) {
        let mut syms: Vec<u32> = Vec::with_capacity(piece.len());
        let mut buf = [0u8; 4];
        for &b in piece.as_bytes() {
            let c = self.byte_char[b as usize];
            // A byte the vocabulary lacks still separates its neighbours, then drops out.
            syms.push(self.ids.get(c.encode_utf8(&mut buf) as &str).copied().unwrap_or(u32::MAX));
        }
        loop {
            let best = syms
                .windows(2)
                .enumerate()
                .filter_map(|(i, w)| self.merges.get(&(w[0], w[1])).map(|&(rank, id)| (rank, i, id)))
                .min();
            let Some((_, i, id)) = best else { break };
            syms[i] = id;
            syms.remove(i + 1);
        }
        out.extend(syms.into_iter().filter(|&s| s != u32::MAX));
    }

    /// Whether `id` holds a line break.
    pub fn breaks_line(&self, id: u32) -> bool {
        self.tokens.get(id as usize).is_some_and(|t| t.contains(self.byte_char[usize::from(b'\n')]))
    }

    /// Text for generated ids; special tokens contribute nothing.
    pub fn decode(&self, ids: &[u32], special_from: u32) -> String {
        let mut bytes = Vec::with_capacity(ids.len() * 4);
        for &id in ids {
            if id >= special_from {
                continue;
            }
            let Some(t) = self.tokens.get(id as usize) else { continue };
            for c in t.chars() {
                if let Some(&b) = self.char_byte.get(&c) {
                    bytes.push(b);
                }
            }
        }
        String::from_utf8_lossy(&bytes).into_owned()
    }
}

/// GPT-2's `bytes_to_unicode`: printable bytes stand for themselves, the rest from U+0100 up.
fn byte_alphabet() -> [char; 256] {
    let mut map = ['\0'; 256];
    let mut next = 256u32;
    for b in 0..256u32 {
        let printable = (b'!' as u32..=b'~' as u32).contains(&b) || (0xA1..=0xAC).contains(&b) || (0xAE..=0xFF).contains(&b);
        map[b as usize] = if printable {
            char::from_u32(b).unwrap()
        } else {
            next += 1;
            char::from_u32(next - 1).unwrap()
        };
    }
    map
}

fn is_n(c: char) -> bool {
    matches!(get_general_category(c), G::DecimalNumber | G::LetterNumber | G::OtherNumber)
}

fn is_l(c: char) -> bool {
    matches!(get_general_category(c), G::UppercaseLetter | G::LowercaseLetter | G::TitlecaseLetter | G::ModifierLetter | G::OtherLetter)
}

fn is_m(c: char) -> bool {
    matches!(get_general_category(c), G::NonspacingMark | G::SpacingMark | G::EnclosingMark)
}

fn is_p(c: char) -> bool {
    matches!(
        get_general_category(c),
        G::ConnectorPunctuation | G::DashPunctuation | G::OpenPunctuation | G::ClosePunctuation | G::InitialPunctuation | G::FinalPunctuation | G::OtherPunctuation
    )
}

fn is_s(c: char) -> bool {
    matches!(get_general_category(c), G::MathSymbol | G::CurrencySymbol | G::ModifierSymbol | G::OtherSymbol)
}

fn is_ps(c: char) -> bool {
    is_p(c) || is_s(c)
}

fn is_cjk(c: char) -> bool {
    matches!(c, '\u{4E00}'..='\u{9FA5}' | '\u{3040}'..='\u{309F}' | '\u{30A0}'..='\u{30FF}')
}

fn is_nl(c: char) -> bool {
    c == '\r' || c == '\n'
}

/// Splits `text` the way `pre`'s patterns do, in turn where there are several; each stage keeps
/// the text between its matches as pieces of their own.
pub fn pretokenize(pre: Pre, text: &str) -> Vec<&str> {
    let mut a = Vec::new();
    if pre == Pre::Qwen2 {
        split(text, qwen2, &mut a);
        return a;
    }
    split(text, digits, &mut a);
    let mut b = Vec::new();
    for p in a {
        split(p, cjk, &mut b);
    }
    let mut c = Vec::new();
    for p in b {
        split(p, words, &mut c);
    }
    c
}

/// Leftmost matches of `at` (the byte length matched at a position, if any), with the gaps
/// between them, in order.
fn split<'a>(s: &'a str, at: fn(&[(usize, char)], usize) -> Option<usize>, out: &mut Vec<&'a str>) {
    let cs: Vec<(usize, char)> = s.char_indices().collect();
    let end_of = |i: usize| cs.get(i).map_or(s.len(), |&(b, _)| b);
    let (mut gap, mut i) = (0usize, 0usize);
    while i < cs.len() {
        match at(&cs, i) {
            Some(n) if n > 0 => {
                if gap < i {
                    out.push(&s[end_of(gap)..end_of(i)]);
                }
                out.push(&s[end_of(i)..end_of(i + n)]);
                i += n;
                gap = i;
            }
            _ => i += 1,
        }
    }
    if gap < cs.len() {
        out.push(&s[end_of(gap)..]);
    }
}

/// `\p{N}{1,3}`, counted in chars.
fn digits(cs: &[(usize, char)], i: usize) -> Option<usize> {
    let n = cs[i..].iter().take(3).take_while(|&&(_, c)| is_n(c)).count();
    (n > 0).then_some(n)
}

/// `[一-龥぀-ゟ゠-ヿ]+`
fn cjk(cs: &[(usize, char)], i: usize) -> Option<usize> {
    let n = cs[i..].iter().take_while(|&&(_, c)| is_cjk(c)).count();
    (n > 0).then_some(n)
}

/// The main pattern's alternatives, first match wins:
/// `[ascii punct][A-Za-z]+ | [^\r\n\p{L}\p{P}\p{S}]?[\p{L}\p{M}]+ | ' ?[\p{P}\p{S}]+[\r\n]*'
///  | \s*[\r\n]+ | \s+(?!\S) | \s+`
fn words(cs: &[(usize, char)], i: usize) -> Option<usize> {
    let c = |k: usize| cs.get(k).map(|&(_, c)| c);
    let run = |from: usize, f: &dyn Fn(char) -> bool| cs[from.min(cs.len())..].iter().take_while(|&&(_, c)| f(c)).count();

    if c(i).is_some_and(|x| x.is_ascii_punctuation()) {
        let n = run(i + 1, &|x| x.is_ascii_alphabetic());
        if n > 0 {
            return Some(1 + n);
        }
    }
    let lm = |x: char| is_l(x) || is_m(x);
    if let Some(x) = c(i) {
        if !is_nl(x) && !is_l(x) && !is_ps(x) {
            let n = run(i + 1, &lm);
            if n > 0 {
                return Some(1 + n);
            }
        }
    }
    let n = run(i, &lm);
    if n > 0 {
        return Some(n);
    }
    let sp = usize::from(c(i) == Some(' '));
    let n = run(i + sp, &is_ps);
    if n > 0 {
        let nl = run(i + sp + n, &is_nl);
        return Some(sp + n + nl);
    }
    spaces(cs, i)
}

/// `(?i:'s|'t|'re|'ve|'m|'ll|'d) | [^\r\n\p{L}\p{N}]?\p{L}+ | \p{N} | ' ?[^\s\p{L}\p{N}]+[\r\n]*'
///  | \s*[\r\n]+ | \s+(?!\S) | \s+`, first match wins.
fn qwen2(cs: &[(usize, char)], i: usize) -> Option<usize> {
    let c = |k: usize| cs.get(k).map(|&(_, c)| c);
    let run = |from: usize, f: &dyn Fn(char) -> bool| cs[from.min(cs.len())..].iter().take_while(|&&(_, c)| f(c)).count();
    let x = c(i)?;

    if x == '\'' {
        let lower = |k: usize| c(k).map(|c| c.to_ascii_lowercase());
        match (lower(i + 1), lower(i + 2)) {
            (Some('s' | 't' | 'm' | 'd'), _) => return Some(2),
            (Some('r' | 'v'), Some('e')) | (Some('l'), Some('l')) => return Some(3),
            _ => {}
        }
    }
    if !is_nl(x) && !is_l(x) && !is_n(x) {
        let n = run(i + 1, &is_l);
        if n > 0 {
            return Some(1 + n);
        }
    }
    let n = run(i, &is_l);
    if n > 0 {
        return Some(n);
    }
    if is_n(x) {
        return Some(1);
    }
    let sp = usize::from(x == ' ');
    let n = run(i + sp, &|x| !x.is_whitespace() && !is_l(x) && !is_n(x));
    if n > 0 {
        return Some(sp + n + run(i + sp + n, &is_nl));
    }
    spaces(cs, i)
}

/// `\s*[\r\n]+ | \s+(?!\S) | \s+`
fn spaces(cs: &[(usize, char)], i: usize) -> Option<usize> {
    let ws = cs[i..].iter().take_while(|&&(_, c)| c.is_whitespace()).count();
    if ws == 0 {
        return None;
    }
    if let Some(last_nl) = (0..ws).rev().find(|&k| is_nl(cs[i + k].1)) {
        return Some(last_nl + 1);
    }
    Some(if i + ws < cs.len() && ws > 1 { ws - 1 } else { ws })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pretokenizer_pieces() {
        assert_eq!(pretokenize(Pre::HunyuanDense, "Hello world"), ["Hello", " world"]);
        assert_eq!(pretokenize(Pre::HunyuanDense, "12345 apples"), ["123", "45", " apples"]);
        assert_eq!(pretokenize(Pre::HunyuanDense, "今日はいい天気"), ["今日はいい天気"]);
        assert_eq!(pretokenize(Pre::HunyuanDense, "wait...  ok\n\nyes"), ["wait", "...", " ", " ok", "\n\n", "yes"]);
        assert_eq!(pretokenize(Pre::HunyuanDense, "it's"), ["it", "'s"]);
        assert_eq!(pretokenize(Pre::HunyuanDense, "^_^"), ["^_^"]);
    }

    #[test]
    fn qwen2_pieces() {
        let p = |t| pretokenize(Pre::Qwen2, t);
        assert_eq!(p("Hello world"), ["Hello", " world"]);
        assert_eq!(p("12 apples"), ["1", "2", " apples"]);
        assert_eq!(p("It'S fine, we'll see"), ["It", "'S", " fine", ",", " we", "'ll", " see"]);
        assert_eq!(p("wait...  ok\n\nyes"), ["wait", "...", " ", " ok", "\n\n", "yes"]);
        assert_eq!(p("今日は3時"), ["今日は", "3", "時"]);
    }
}
