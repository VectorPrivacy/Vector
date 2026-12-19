//! Chat shorthand written out before translating ("vc" → "você", "tkt" → "t'inquiète"): the
//! models learned from edited text and copy shorthand through or guess at it. One list per
//! language in `data/abbrev/`, applied only to a message whose language is known for sure, whole
//! words only, outside links, mentions and code.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::OnceLock;

use crate::text;

struct Lexicon {
    words: HashMap<Box<str>, Box<str>>,
    /// A word made only of `unit` said again, with what it stands for.
    repeats: Vec<(Box<str>, Box<str>)>,
}

const LISTS: &[(&str, &str)] = &[
    ("de", include_str!("data/abbrev/de.tsv")),
    ("en", include_str!("data/abbrev/en.tsv")),
    ("es", include_str!("data/abbrev/es.tsv")),
    ("fr", include_str!("data/abbrev/fr.tsv")),
    ("id", include_str!("data/abbrev/id.tsv")),
    ("it", include_str!("data/abbrev/it.tsv")),
    ("ko", include_str!("data/abbrev/ko.tsv")),
    ("nl", include_str!("data/abbrev/nl.tsv")),
    ("pl", include_str!("data/abbrev/pl.tsv")),
    ("pt", include_str!("data/abbrev/pt.tsv")),
    ("ru", include_str!("data/abbrev/ru.tsv")),
    ("sv", include_str!("data/abbrev/sv.tsv")),
    ("tr", include_str!("data/abbrev/tr.tsv")),
    ("vi", include_str!("data/abbrev/vi.tsv")),
];

fn lexicon(lang: &str) -> Option<&'static Lexicon> {
    static PARSED: [OnceLock<Lexicon>; LISTS.len()] = [const { OnceLock::new() }; LISTS.len()];
    let base = lang.split('-').next().unwrap_or(lang);
    let i = LISTS.iter().position(|(l, _)| *l == base)?;
    Some(PARSED[i].get_or_init(|| parse(LISTS[i].1)))
}

fn parse(list: &str) -> Lexicon {
    let mut lex = Lexicon { words: HashMap::new(), repeats: Vec::new() };
    for line in list.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
        let Some((short, long)) = line.split_once('\t') else { continue };
        match short.strip_prefix('+') {
            Some(unit) => lex.repeats.push((unit.to_lowercase().into(), long.into())),
            None => {
                lex.words.insert(short.to_lowercase().into(), long.into());
            }
        }
    }
    lex
}

impl Lexicon {
    fn get(&self, word: &str) -> Option<&str> {
        let lower = word.to_lowercase();
        if let Some(long) = self.words.get(lower.as_str()) {
            return Some(long);
        }
        self.repeats.iter().find(|(unit, _)| said_again(&lower, unit)).map(|(_, long)| &**long)
    }
}

/// `word` is `unit` twice or more, perhaps cut off mid-unit ("kkkk", "jajaj", "ㅋㅋㅋ").
fn said_again(word: &str, unit: &str) -> bool {
    let unit: Vec<char> = unit.chars().collect();
    let n = word.chars().count();
    !unit.is_empty() && n >= 2 * unit.len() && word.chars().enumerate().all(|(i, c)| c == unit[i % unit.len()])
}

/// `text` with `lang`'s shorthand written out; as it was when there's none.
pub fn expand<'a>(lang: &str, text: &'a str) -> Cow<'a, str> {
    let Some(lex) = lexicon(lang) else { return text.into() };
    let mut out: Option<String> = None;
    let mut done = 0;
    let mut at = 0;
    for piece in text::split(text) {
        let s = match piece {
            text::Piece::Keep(s) => s,
            text::Piece::Prose(s) => {
                for (start, word) in words(s) {
                    if let Some(long) = lex.get(word) {
                        let o = out.get_or_insert_with(|| String::with_capacity(text.len() + 16));
                        o.push_str(&text[done..at + start]);
                        push_cased(o, word, long);
                        done = at + start + word.len();
                    }
                }
                s
            }
        };
        at += s.len();
    }
    match out {
        // Laughter alone has nothing to translate around it, and the models know it as it is.
        Some(_) if laughter_only(lex, text) => text.into(),
        Some(mut o) => {
            o.push_str(&text[done..]);
            o.into()
        }
        None => text.into(),
    }
}

fn laughter_only(lex: &Lexicon, text: &str) -> bool {
    let laugh = |w: &str| {
        let w = w.to_lowercase();
        lex.repeats.iter().any(|(u, _)| said_again(&w, u))
    };
    text::split(text).iter().all(|p| match p {
        text::Piece::Keep(_) => true,
        text::Piece::Prose(s) => words(s).all(|(_, w)| laugh(w)),
    })
}

/// Each run of letters and digits in `s`, with where it starts.
fn words(s: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut start = None;
    let mut it = s.char_indices().chain(std::iter::once((s.len(), ' ')));
    std::iter::from_fn(move || {
        for (i, c) in it.by_ref() {
            let word = c.is_alphanumeric() || matches!(c, '\u{3131}'..='\u{318e}');
            match (start, word) {
                (None, true) => start = Some(i),
                (Some(b), false) => {
                    start = None;
                    return Some((b, &s[b..i]));
                }
                _ => {}
            }
        }
        None
    })
}

/// `long` in place of `short`, with a capital where `short` began with one.
fn push_cased(out: &mut String, short: &str, long: &str) {
    let mut c = long.chars();
    match (short.chars().next(), c.next()) {
        (Some(s), Some(f)) if s.is_uppercase() => {
            out.extend(f.to_uppercase());
            out.push_str(c.as_str());
        }
        _ => out.push_str(long),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shorthand_is_written_out() {
        assert_eq!(expand("pt", "vlw mano tmj"), "valeu mano estamos juntos");
        assert_eq!(expand("pt-BR", "Vc vem hj?"), "Você vem hoje?");
        assert_eq!(expand("fr", "slt cv?"), "salut ça va?");
        assert_eq!(expand("de", "hdl"), "hab dich lieb");
        assert_eq!(expand("pt", "vdd kkkk"), "verdade haha");
        assert_eq!(expand("es", "jajaja q onda"), "jaja que onda");
        assert_eq!(expand("ko", "ㅋㅋㅋ ㄱㅅ"), "하하 감사합니다");
    }

    #[test]
    fn only_whole_words_outside_links_and_code() {
        assert_eq!(expand("pt", "vcs"), "vocês");
        assert_eq!(expand("pt", "voce"), "voce");
        assert_eq!(expand("pt", "olha https://x.com/vc/td `td` vc"), "olha https://x.com/vc/td `td` você");
        assert!(matches!(expand("pt", "Tudo bem"), Cow::Borrowed(_)));
        assert!(matches!(expand("xx", "vc"), Cow::Borrowed(_)), "a language without a list");
        assert_eq!(expand("en", "vc"), "vc", "another language's shorthand");
    }

    #[test]
    fn laughter_is_a_unit_said_again() {
        for w in ["kk", "kkkk", "rsrs"] {
            assert!(lexicon("pt").unwrap().get(w).is_some(), "{w}");
        }
        assert_eq!(lexicon("es").unwrap().get("jajaj"), Some("jaja"));
        assert_eq!(expand("pt", "kkkkkk"), "kkkkkk", "laughter alone");
        assert_eq!(expand("pt", "kkkk rsrs!"), "kkkk rsrs!");
        for w in ["ja", "jamas", "k"] {
            assert_eq!(lexicon("es").unwrap().get(w).filter(|l| *l == "jaja"), None, "{w}");
        }
    }

    #[test]
    fn every_list_parses() {
        for (lang, list) in LISTS {
            let lex = lexicon(lang).unwrap();
            let n = list.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).count();
            assert_eq!(lex.words.len() + lex.repeats.len(), n, "{lang}: a word listed twice");
            let again: Vec<&str> = lex.words.values().map(|l| &**l).filter(|l| expand(lang, l) != *l).collect();
            assert!(again.is_empty(), "{lang}: {again:?} would be written out again");
        }
    }
}
