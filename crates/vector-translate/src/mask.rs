//! A line goes to a model whole, with what must pass through standing as numbered holes, so a
//! sentence keeps its sense around emoji, links and formatting. A line whose holes don't all come
//! back goes prose piece by prose piece instead.

use std::ops::Range;

use crate::text::{self, Piece};

/// `text` translated by `model` into `to`; only its prose, and the holes, reach the model.
pub fn translate(text: &str, to: &str, mut model: impl FnMut(&str) -> Result<String, String>) -> Result<String, String> {
    let spaced = !crate::unspaced(to);
    let mut out = String::with_capacity(text.len() + text.len() / 4);
    for pieces in text::lines(text) {
        line(&pieces, to, spaced, &mut model, &mut out)?;
    }
    Ok(out)
}

fn line(pieces: &[Piece], to: &str, spaced: bool, model: &mut impl FnMut(&str) -> Result<String, String>, out: &mut String) -> Result<(), String> {
    let body = body(pieces);
    pieces[..body.start].iter().for_each(|p| out.push_str(p.text()));
    let inner = &pieces[body.clone()];
    if inner.iter().any(|p| has_words(p)) {
        match masked(inner) {
            Some(m) if !m.holes.is_empty() => {
                let got = model(&m.text)?;
                match m.fill(&got, spaced) {
                    Some(filled) => out.push_str(&filled),
                    None => apart(inner, to, model, out)?,
                }
            }
            Some(m) => out.push_str(&model(&m.text)?),
            None => apart(inner, to, model, out)?,
        }
    } else {
        inner.iter().for_each(|p| out.push_str(p.text()));
    }
    pieces[body.end..].iter().for_each(|p| out.push_str(p.text()));
    Ok(())
}

fn has_words(p: &Piece) -> bool {
    matches!(p, Piece::Prose(s) if s.chars().any(char::is_alphanumeric))
}

/// What of a line the model sees: without the decoration at its ends, and without formatting that
/// wraps all of it.
fn body(pieces: &[Piece]) -> Range<usize> {
    let (mut a, mut b) = (0, pieces.len());
    loop {
        match pieces.get(a..b) {
            Some([Piece::Keep(_), ..]) => a += 1,
            // A sentence's full stop after a mention or a bold word stays with its sentence.
            Some([.., before, Piece::Keep(s)]) if !(s.starts_with(['.', '!', '?', '…', '。', '！', '？']) && matches!(before, Piece::Close(..) | Piece::Atom(_))) => b -= 1,
            Some([Piece::Open(_, x), .., Piece::Close(_, y)]) if x == y => {
                a += 1;
                b -= 1;
            }
            _ => return a..b,
        }
    }
}

struct Masked<'a> {
    text: String,
    holes: Vec<Hole<'a>>,
}

struct Hole<'a> {
    piece: Piece<'a>,
    spaced_before: bool,
    spaced_after: bool,
}

/// What the model may punctuate as it likes; any other mark is a drawing or markup.
fn punctuation(s: &str) -> bool {
    s.chars().all(|c| c.is_whitespace() || ".,;:!?\"'()-…。、！？，：；（）「」".contains(c))
}

/// Past this a line is mostly markup, and goes piece by piece.
const HOLES: usize = 64;

/// `None` when the line already reads like a hole, or has too many.
fn masked<'a>(pieces: &[Piece<'a>]) -> Option<Masked<'a>> {
    let mut text = String::new();
    let mut holes: Vec<Hole> = Vec::new();
    for (i, &p) in pieces.iter().enumerate() {
        let s = p.text();
        if let Piece::Prose(s) = p {
            if next_hole(s).is_some() {
                return None;
            }
            text.push_str(s);
        } else if matches!(p, Piece::Keep(_)) && punctuation(s) {
            text.push_str(s);
        } else {
            // Spacing inside a kept run stays outside its hole.
            let part = s.trim();
            let lead = &s[..s.len() - s.trim_start().len()];
            let trail = &s[s.trim_end().len()..];
            if holes.len() == HOLES {
                return None;
            }
            text.push_str(lead);
            let spaced_before = !lead.is_empty() || pieces[..i].last().is_some_and(|p| p.text().ends_with(char::is_whitespace));
            let spaced_after = !trail.is_empty() || pieces.get(i + 1).is_some_and(|p| p.text().starts_with(char::is_whitespace));
            text.push('<');
            text.push_str(&holes.len().to_string());
            text.push('>');
            let piece = match p {
                Piece::Open(_, n) => Piece::Open(part, n),
                Piece::Close(_, n) => Piece::Close(part, n),
                _ => Piece::Atom(part),
            };
            holes.push(Hole { piece, spaced_before, spaced_after });
            text.push_str(trail);
        }
    }
    Some(Masked { text, holes })
}

/// The first `<n>` in `s`: where it starts, ends, and its number.
fn next_hole(s: &str) -> Option<(usize, usize, usize)> {
    let mut from = 0;
    while let Some(at) = s[from..].find('<').map(|i| from + i) {
        let digits = s[at + 1..].bytes().take_while(u8::is_ascii_digit).count();
        if digits > 0
            && s.as_bytes().get(at + 1 + digits) == Some(&b'>')
            && let Ok(n) = s[at + 1..at + 1 + digits].parse()
        {
            return Some((at, at + digits + 2, n));
        }
        from = at + 1;
    }
    None
}

impl Masked<'_> {
    /// `got` with each hole filled, if every one came back once and no formatting was turned
    /// inside out or emptied.
    fn fill(&self, got: &str, spaced: bool) -> Option<String> {
        let mut found = Vec::with_capacity(self.holes.len());
        let mut from = 0;
        while let Some((a, b, n)) = next_hole(&got[from..]) {
            found.push((from + a, from + b, n));
            from += b;
        }
        let mut at = vec![None; self.holes.len()];
        for (i, &(_, _, n)) in found.iter().enumerate() {
            if at.get_mut(n)?.replace(i).is_some() {
                return None;
            }
        }
        if at.iter().any(Option::is_none) {
            return None;
        }
        for (n, h) in self.holes.iter().enumerate() {
            let Piece::Open(_, pair) = h.piece else { continue };
            let close = self.holes.iter().position(|h| matches!(h.piece, Piece::Close(_, p) if p == pair))?;
            let (open, close) = (found[at[n]?], found[at[close]?]);
            if close.0 < open.1 || got[open.1..close.0].trim().is_empty() {
                return None;
            }
        }
        let mut out = String::with_capacity(got.len() + 32);
        let mut done = 0;
        let mut hug = false;
        for (a, b, n) in found {
            let h = &self.holes[n];
            let text = &got[done..a];
            let text = if hug { text.trim_start() } else { text };
            out.push_str(text);
            let opens = matches!(h.piece, Piece::Open(..));
            let closes = matches!(h.piece, Piece::Close(..));
            // A mark hugs its words unless it was typed apart from them.
            if closes && !h.spaced_before {
                out.truncate(out.trim_end().len());
            } else if spaced && h.spaced_before && out.ends_with(|c: char| !c.is_whitespace() && !"([{\"'¿¡".contains(c)) {
                // Not between a formatting mark and what it opens.
                if !hug {
                    out.push(' ');
                }
            }
            out.push_str(h.piece.text());
            done = b;
            hug = opens && !h.spaced_after;
            let next = got[b..].chars().next();
            if !opens && spaced && h.spaced_after && next.is_some_and(|c| c.is_alphanumeric()) {
                out.push(' ');
            }
        }
        let rest = &got[done..];
        out.push_str(if hug { rest.trim_start() } else { rest });
        Some(out)
    }
}

/// Each prose piece alone; the rest as it was.
fn apart(pieces: &[Piece], to: &str, model: &mut impl FnMut(&str) -> Result<String, String>, out: &mut String) -> Result<(), String> {
    for p in pieces {
        match p {
            Piece::Prose(s) if has_words(p) => {
                let got = model(s)?;
                let got = if continues(out, s, to) { uncapitalise(got) } else { got };
                out.push_str(&got);
            }
            _ => out.push_str(p.text()),
        }
    }
    Ok(())
}

/// Whether `src` carries on a sentence that a kept piece (an emoji, a mention) cut in two. The
/// model sees it alone and capitalises it. German is left be: its nouns keep their capitals.
fn continues(before: &str, src: &str, to: &str) -> bool {
    let line = before.rsplit('\n').next().unwrap_or(before).trim_end();
    !matches!(to, "de" | "lb")
        && src.starts_with(char::is_lowercase)
        && !line.is_empty()
        && !line.ends_with(['.', '!', '?', '…', '。', '！', '？', ':'])
}

/// The first letter in lower case, unless its word is "I" or has capitals of its own.
fn uncapitalise(s: String) -> String {
    let word = s.split(|c: char| !c.is_alphabetic()).next().unwrap_or("");
    let mut letters = word.chars();
    let Some(first) = letters.next() else { return s };
    if !first.is_uppercase() || word == "I" || letters.any(char::is_uppercase) {
        return s;
    }
    let rest = &s[first.len_utf8()..];
    first.to_lowercase().chain(rest.chars()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Marks each call, so what reached the model shows.
    fn echo(seen: &mut Vec<String>) -> impl FnMut(&str) -> Result<String, String> {
        move |s| {
            seen.push(s.to_string());
            Ok(s.to_uppercase())
        }
    }

    #[test]
    fn a_sentence_goes_whole_with_holes() {
        let mut seen = Vec::new();
        let src = "# 💚 <gradient #7cff86 #c2ff00>Merry Christmas!</gradient>\nTo you, fellow :v: **Vectorians**.";
        let out = translate(src, "fr", echo(&mut seen)).unwrap();
        assert_eq!(seen, ["Merry Christmas!", "To you, fellow <0> <1>Vectorians<2>."]);
        assert_eq!(out, "# 💚 <gradient #7cff86 #c2ff00>MERRY CHRISTMAS!</gradient>\nTO YOU, FELLOW :v: **VECTORIANS**.");
    }

    #[test]
    fn holes_may_move_but_formatting_hugs_its_words() {
        let out = translate("ask @bob about **the game** today", "fr", |_| Ok("About < 1 > no".into())).unwrap();
        assert!(out.contains("@bob") && out.contains("**"), "{out}");
        let out = translate("ask @bob about **the game** today", "fr", |_| Ok("Sur <1> le jeu <2>, demande à <0>".into())).unwrap();
        assert_eq!(out, "Sur **le jeu**, demande à @bob");
    }

    #[test]
    fn lost_or_turned_holes_fall_back_to_pieces() {
        for reply in ["no holes", "<0> twice <0> <1>", "<1>turned<0>", "<0><1>"] {
            let mut calls = 0;
            let out = translate("say **hi** now", "fr", |s| {
                calls += 1;
                Ok(if calls == 1 { reply.to_string() } else { format!("[{s}]") })
            })
            .unwrap();
            assert_eq!(out, "[say] **[hi]** [now]", "{reply}");
        }
    }

    #[test]
    fn a_greeting_full_of_decoration_reaches_the_model_as_two_sentences() {
        let mut seen = Vec::new();
        let src = "# :spinning_heart: :love~1: 🎄 <gradient #7cff86 #c2ff00>Merry Christmas, everyone!</gradient>\n\
                   Have a wonderful day with friends and fellow :vector: **Vectorians**.";
        translate(src, "ja", echo(&mut seen)).unwrap();
        assert_eq!(seen, ["Merry Christmas, everyone!", "Have a wonderful day with friends and fellow <0> <1>Vectorians<2>."]);
    }

    /// Random lines of everything that isn't words, through a model that changes nothing and
    /// one that reorders its holes: all of it comes back.
    #[test]
    fn whatever_is_typed_comes_back() {
        const BITS: &[&str] = &[
            "word", "two words", " ", "  ", "\n", ". ", "! ", "**", "*", "_", "__", "~~", "||", "`", "```", ":love:", ":love~2:", ":",
            "🎄", "^_^", ">", "<", "<3", "<0>", "<color red>", "</color>", "<rainbow>", "</rainbow>", "[", "](https://a.example)", "@npub1abc",
            "#general", "https://example.com/aaaa_b", "<t:1766500000:R>", "- ", "> ", "# ", "-# ", "ffffff", "皆さん", "。",
        ];
        let mut state = 0x2545_f491_4f6c_dd1du64;
        let mut roll = |n: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state % n as u64) as usize
        };
        for _ in 0..20_000 {
            let src: String = (0..1 + roll(14)).map(|_| BITS[roll(BITS.len())]).collect();
            for to in ["fr", "ja"] {
                assert_eq!(translate(&src, to, |s| Ok(s.to_string())).unwrap(), src, "{to}: {src:?}");
            }
            let reversed = translate(&src, "fr", |s| Ok(s.split(' ').rev().collect::<Vec<_>>().join(" "))).unwrap();
            for p in text::split(&src) {
                if !matches!(p, Piece::Prose(_)) && !punctuation(p.text()) {
                    assert!(reversed.contains(p.text().trim()), "{p:?} of {src:?} in {reversed:?}");
                }
            }
        }
    }

    #[test]
    fn nothing_to_say_is_not_asked() {
        let src = ":love: <gradient red blue>🎄</gradient> https://example.com\n```\ncode\n```";
        assert_eq!(translate(src, "fr", |_| panic!("asked")).unwrap(), src);
    }

    #[test]
    fn a_sentence_cut_apart_is_not_capitalised_again() {
        assert!(continues("Joyeux Noël 🎄 ", "and welcome", "fr"));
        assert!(!continues("Fini. ", "and welcome", "fr"));
        assert!(!continues("Hallo ", "and", "de"));
        assert_eq!(uncapitalise("Et bienvenue".into()), "et bienvenue");
        assert_eq!(uncapitalise("Être là".into()), "être là");
        for kept in ["I think", "OK then", "iPhone"] {
            assert_eq!(uncapitalise(kept.into()), kept);
        }
    }
}
