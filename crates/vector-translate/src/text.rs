//! What of a message a model may see: prose, split from the code, links, references and custom
//! emoji around it, which pass through untouched.

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Piece<'a> {
    Keep(&'a str),
    Prose(&'a str),
}

/// `text` cut into pieces that join back to it exactly.
pub fn split(text: &str) -> Vec<Piece<'_>> {
    let mut out = Vec::new();
    let mut fenced = false;
    let mut line_start = 0;
    for line in text.split_inclusive('\n') {
        let body = line.trim_end_matches(['\n', '\r']);
        let fence = body.trim_start().starts_with("```");
        if fenced || fence {
            push(&mut out, Piece::Keep(line));
            if fence {
                fenced = !fenced;
            }
        } else {
            let (prefix, rest) = block_prefix(body);
            push(&mut out, Piece::Keep(prefix));
            inline(rest, &mut out);
            push(&mut out, Piece::Keep(&line[body.len()..]));
        }
        line_start += line.len();
    }
    debug_assert_eq!(line_start, text.len());
    out
}

/// Pushes, merging neighbours of a kind and dropping empties.
fn push<'a>(out: &mut Vec<Piece<'a>>, p: Piece<'a>) {
    let s = match p {
        Piece::Keep(s) | Piece::Prose(s) => s,
    };
    if s.is_empty() {
        return;
    }
    if let Some(last) = out.last_mut() {
        let joined = match (*last, p) {
            (Piece::Keep(a), Piece::Keep(b)) => adjacent(a, b).map(Piece::Keep),
            (Piece::Prose(a), Piece::Prose(b)) => adjacent(a, b).map(Piece::Prose),
            _ => None,
        };
        if let Some(j) = joined {
            *last = j;
            return;
        }
    }
    out.push(p);
}

fn adjacent<'a>(a: &'a str, b: &'a str) -> Option<&'a str> {
    let end = a.as_ptr() as usize + a.len();
    if end != b.as_ptr() as usize {
        return None;
    }
    // SAFETY: `b` starts where `a` ends, inside the one string both were sliced from.
    Some(unsafe { std::str::from_utf8_unchecked(std::slice::from_raw_parts(a.as_ptr(), a.len() + b.len())) })
}

/// A quote, list or heading marker at the start of a line, with its indent.
fn block_prefix(line: &str) -> (&str, &str) {
    let mut at = line.len() - line.trim_start().len();
    loop {
        let rest = &line[at..];
        let marker = if rest.starts_with("> ") || rest.starts_with("- ") || rest.starts_with("* ") || rest.starts_with("+ ") {
            2
        } else if rest.starts_with('#') {
            let hashes = rest.bytes().take_while(|&b| b == b'#').count();
            if hashes <= 6 && rest[hashes..].starts_with(' ') { hashes + 1 } else { 0 }
        } else {
            let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
            if (1..=3).contains(&digits) && (rest[digits..].starts_with(". ") || rest[digits..].starts_with(") ")) { digits + 2 } else { 0 }
        };
        if marker == 0 {
            break;
        }
        at += marker;
        at += line[at..].len() - line[at..].trim_start().len();
    }
    line.split_at(at)
}

fn inline<'a>(s: &'a str, out: &mut Vec<Piece<'a>>) {
    let mut prose = 0;
    let mut i = 0;
    let b = s.as_bytes();
    while i < b.len() {
        if let Some(len) = kept_at(s, i) {
            prose_run(&s[prose..i], out);
            push(out, Piece::Keep(&s[i..i + len]));
            i += len;
            prose = i;
        } else {
            i += 1;
            while i < b.len() && !s.is_char_boundary(i) {
                i += 1;
            }
        }
    }
    prose_run(&s[prose..], out);
}

/// Prose with its edge whitespace kept aside; a run with no letters is kept whole.
fn prose_run<'a>(s: &'a str, out: &mut Vec<Piece<'a>>) {
    if !s.chars().any(char::is_alphabetic) {
        push(out, Piece::Keep(s));
        return;
    }
    let body = s.trim_start_matches(|c: char| c.is_whitespace() || ".,;:!?".contains(c)).trim_end();
    let lead = s.len() - s.trim_start_matches(|c: char| c.is_whitespace() || ".,;:!?".contains(c)).len();
    push(out, Piece::Keep(&s[..lead]));
    push(out, Piece::Prose(body));
    push(out, Piece::Keep(&s[lead + body.len()..]));
}

fn word_start(s: &str, i: usize) -> bool {
    i == 0 || s[..i].chars().next_back().is_some_and(|c| c.is_whitespace() || "([{<\"'".contains(c))
}

/// Emoji and their joiners, which the models have no words for.
fn emoji(c: char) -> bool {
    matches!(c as u32, 0x1F000..=0x1FAFF | 0x2600..=0x27BF | 0x2B00..=0x2BFF | 0x2300..=0x23FF | 0xFE0E | 0xFE0F | 0x200D | 0x20E3 | 0xE0020..=0xE007F)
}

/// Characters emoticons and kaomoji are drawn with, beyond sentence punctuation.
fn face(c: char) -> bool {
    matches!(c, '^' | '_' | '<' | '>' | '=' | '*' | '\\' | '/' | '|' | '＼' | '／' | '＾' | '＿' | '¯' | '°' | '´' | '･' | '・' | '∀' | '◕' | '‿')
        || matches!(c as u32, 0x2190..=0x2BFF)
}

fn markless(c: char) -> bool {
    !c.is_alphanumeric() && !c.is_whitespace() && !emoji(c)
}

/// An emoticon or kaomoji starting at `rest`: a run of marks with at least one drawing character,
/// two or more long, across single letters inside it once drawn ("(^o^)"), which a model would
/// only garble.
fn emoticon(rest: &str) -> Option<usize> {
    let chars: Vec<(usize, char)> = rest.char_indices().collect();
    let mut end = 0;
    let (mut n, mut drawn, mut j) = (0, false, 0);
    while j < chars.len() {
        let c = chars[j].1;
        if markless(c) {
            n += 1;
            drawn |= face(c);
            end = chars.get(j + 1).map_or(rest.len(), |x| x.0);
            j += 1;
        } else if c.is_alphabetic() && drawn && markless(chars[j - 1].1) && chars.get(j + 1).is_some_and(|x| markless(x.1)) {
            j += 1;
        } else {
            break;
        }
    }
    (n >= 2 && drawn && markless(chars[0].1)).then_some(end)
}

/// The length of a `<t:unix>` or `<t:unix:style>` time at the start of `s`.
fn timestamp(s: &str) -> Option<usize> {
    let body = s.strip_prefix("<t:")?;
    let digits = body.bytes().take_while(|b| b.is_ascii_digit() || *b == b'-').count();
    let tail = &body.as_bytes()[digits..];
    let end = match tail {
        [b'>', ..] => 1,
        [b':', style, b'>', ..] if style.is_ascii_alphabetic() => 3,
        _ => return None,
    };
    (digits > 0).then_some(3 + digits + end)
}

/// The length of a piece to keep that starts at byte `i`.
fn kept_at(s: &str, i: usize) -> Option<usize> {
    let rest = &s[i..];
    let b = rest.as_bytes()[0];
    if rest.chars().next().is_some_and(emoji) {
        return Some(rest.find(|c: char| !emoji(c)).unwrap_or(rest.len()));
    }
    if b == b'`' {
        let ticks = rest.bytes().take_while(|&c| c == b'`').count();
        let close = &rest[..ticks];
        return rest[ticks..].find(close).map(|at| at + 2 * ticks);
    }
    if b == b'<'
        && let Some(len) = timestamp(rest)
    {
        return Some(len);
    }
    if (i == 0 || !s[..i].chars().next_back().is_some_and(markless))
        && let Some(len) = emoticon(rest)
    {
        return Some(len);
    }
    if b == b':' {
        let name = rest[1..].bytes().take_while(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-' | b'+')).count();
        if name > 0 && rest.as_bytes().get(name + 1) == Some(&b':') {
            return Some(name + 2);
        }
        return None;
    }
    if !word_start(s, i) {
        return None;
    }
    let lower = |p: &str| rest.as_bytes().get(..p.len()).is_some_and(|h| h.eq_ignore_ascii_case(p.as_bytes()));
    let token = ["https://", "http://", "www.", "nostr:", "npub1", "nprofile1", "note1", "nevent1", "naddr1", "lnbc", "bitcoin:"]
        .iter()
        .any(|p| lower(p))
        || (b == b'@' && rest.len() > 1);
    if !token {
        return None;
    }
    let mut end = rest.find(char::is_whitespace).unwrap_or(rest.len());
    // Trailing punctuation belongs to the sentence, not the link.
    while end > 0 && rest[..end].ends_with(['.', ',', '!', '?', ':', ';', ')', ']', '"', '\'']) {
        end -= 1;
    }
    (end > 0).then_some(end)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Piece::*;

    fn joined(p: &[Piece]) -> String {
        p.iter().map(|p| match p {
            Keep(s) | Prose(s) => *s,
        }).collect()
    }

    #[test]
    fn pieces_join_back_exactly() {
        for t in [
            "",
            "Hallo Welt",
            "Schau mal https://example.com/a?b=c. Cool!",
            "> zitat\n- eins\n- zwei\n\n```rust\nlet x = 1;\n```\nfertig :wave: ok",
            "Héllo  `code` wörld 🎉\r\n1. erstens",
            "nostr:npub1abc hat geschrieben",
        ] {
            assert_eq!(joined(&split(t)), t);
        }
    }

    #[test]
    fn only_prose_reaches_the_model() {
        let p = split("Schau mal https://example.com/x. Und `ls -la` hier :party_parrot:!");
        let prose: Vec<_> = p.iter().filter_map(|p| if let Prose(s) = p { Some(*s) } else { None }).collect();
        assert_eq!(prose, ["Schau mal", "Und", "hier"]);
        let p = split("Bis <t:1766500000:R> oder <t:1766500000> dann");
        let prose: Vec<_> = p.iter().filter_map(|p| if let Prose(s) = p { Some(*s) } else { None }).collect();
        assert_eq!(prose, ["Bis", "oder", "dann"]);
        let p = split("```\nWie geht's\n```\n# Titel hier\n> Zitat");
        let prose: Vec<_> = p.iter().filter_map(|p| if let Prose(s) = p { Some(*s) } else { None }).collect();
        assert_eq!(prose, ["Titel hier", "Zitat"]);
        assert!(split("🎉🎉 !!").iter().all(|p| matches!(p, Keep(_))));
        let prose = |t: &str| split(t).iter().filter_map(|p| if let Prose(s) = p { Some(s.to_string()) } else { None }).collect::<Vec<_>>();
        assert_eq!(prose("Das ist toll ^_^"), ["Das ist toll"]);
        assert_eq!(prose("ありがとう(^^)"), ["ありがとう"]);
        assert_eq!(prose("了解です＼(^o^)／"), ["了解です"]);
        assert_eq!(prose("jajaja ¯\\_(ツ)_/¯ qué se le va a hacer"), ["jajaja", "qué se le va a hacer"]);
        assert_eq!(prose("Wirklich?! Nein... (ja)"), ["Wirklich?! Nein... (ja)"]);
        assert_eq!(prose("12,50 € (inkl. MwSt.)"), ["12,50 € (inkl. MwSt.)"]);
        assert_eq!(prose("snake_case und `x`"), ["snake_case und"]);
        let p = split("Wir gehen 🎄 auf den Markt 👍🏽!");
        let prose: Vec<_> = p.iter().filter_map(|p| if let Prose(s) = p { Some(*s) } else { None }).collect();
        assert_eq!(prose, ["Wir gehen", "auf den Markt"]);
    }
}
