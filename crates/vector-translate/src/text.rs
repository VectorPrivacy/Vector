//! What of a message a model may see: prose, split from the code, links, references and custom
//! emoji around it, which pass through untouched.

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Piece<'a> {
    /// Spacing, punctuation and decoration: emoji, emoticons, custom emoji, block markers.
    Keep(&'a str),
    Prose(&'a str),
    /// Passes through untouched but stands for a word: a link, mention, code or time.
    Atom(&'a str),
    /// The two ends of a span of formatting, paired by number within their line.
    Open(&'a str, u16),
    Close(&'a str, u16),
}

impl<'a> Piece<'a> {
    pub fn text(self) -> &'a str {
        match self {
            Piece::Keep(s) | Piece::Prose(s) | Piece::Atom(s) | Piece::Open(s, _) | Piece::Close(s, _) => s,
        }
    }
}

/// `text` cut into pieces that join back to it exactly.
pub fn split(text: &str) -> Vec<Piece<'_>> {
    lines(text).into_iter().flatten().collect()
}

/// [`split`], line by line; each line keeps its own break.
pub fn lines(text: &str) -> Vec<Vec<Piece<'_>>> {
    let mut fenced = false;
    let mut blocks = vector_maths::delimit::spans(text);
    blocks.retain(|r| text[r.clone()].contains('\n'));
    let mut end = 0;
    text.split_inclusive('\n')
        .map(|line| {
            let start = end;
            end += line.len();
            let mut out = Vec::new();
            let body = line.trim_end_matches(['\n', '\r']);
            let fence = body.trim_start().starts_with("```");
            // A formula over several lines passes through whole, with whatever shares its lines.
            let maths = blocks.iter().any(|r| r.start < end && start < r.end);
            if maths && !fenced && !fence {
                push(&mut out, Piece::Keep(line));
            } else if fenced || fence {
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
            out
        })
        .collect()
}

/// Pushes, merging neighbours of a kind and dropping empties.
fn push<'a>(out: &mut Vec<Piece<'a>>, p: Piece<'a>) {
    if p.text().is_empty() {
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
        let marker = if rest.starts_with("-# ") {
            3
        } else if rest.starts_with("> ") || rest.starts_with("- ") || rest.starts_with("* ") || rest.starts_with("+ ") {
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

#[derive(Clone, Copy)]
enum Mark {
    Decoration,
    Atom,
    Open(u16),
    Close(u16),
}

/// Formatting left open at once, past which the oldest is let go.
const DEPTH: usize = 32;

/// Markup and references first, so that an emoticon can't eat into one (`>:wave:`).
fn inline<'a>(s: &'a str, out: &mut Vec<Piece<'a>>) {
    let mut spans = Vec::new();
    let mut pairs = 0;
    references(s, &mut spans, &mut pairs);
    emphasis(s, &mut spans, &mut pairs);
    spans.sort_unstable_by_key(|x| x.0);
    let mut at = 0;
    for (start, end, mark) in spans {
        gap(&s[at..start], out);
        let part = &s[start..end];
        push(out, match mark {
            Mark::Decoration => Piece::Keep(part),
            Mark::Atom => Piece::Atom(part),
            Mark::Open(n) => Piece::Open(part, n),
            Mark::Close(n) => Piece::Close(part, n),
        });
        at = end;
    }
    gap(&s[at..], out);
}

/// Code, times, tags, links, custom emoji and addresses.
fn references(s: &str, spans: &mut Vec<(usize, usize, Mark)>, pairs: &mut u16) {
    // Opening tags still waiting for their close: name and place in `spans`.
    let mut tags: Vec<(&str, usize)> = Vec::new();
    // A link whose `](url)` is still ahead: where that starts, where it ends, its number.
    let mut link: Option<(usize, usize, u16)> = None;
    let mut i = 0;
    while i < s.len() {
        let rest = &s[i..];
        if let Some((at, end, n)) = link
            && i == at
        {
            spans.push((at, end, Mark::Close(n)));
            link = None;
            i = end;
            continue;
        }
        let b = rest.as_bytes()[0];
        let found = if b == b'`' {
            let ticks = rest.bytes().take_while(|&c| c == b'`').count();
            match rest[ticks..].find(&rest[..ticks]) {
                Some(at) => Some((at + 2 * ticks, Mark::Atom)),
                None => {
                    i += ticks;
                    continue;
                }
            }
        } else if b == b'<' {
            if let Some(len) = timestamp(rest).or_else(|| autolink(rest)) {
                Some((len, Mark::Atom))
            } else if let Some((len, name, closing)) = tag(rest) {
                let mut mark = Mark::Decoration;
                if !closing {
                    if tags.len() == DEPTH {
                        tags.remove(0);
                    }
                    tags.push((name, spans.len()));
                } else if let Some(at) = tags.iter().rposition(|t| t.0.eq_ignore_ascii_case(name)) {
                    spans[tags[at].1].2 = Mark::Open(*pairs);
                    mark = Mark::Close(*pairs);
                    *pairs += 1;
                    tags.truncate(at);
                }
                Some((len, mark))
            } else {
                None
            }
        } else if link.is_none()
            && let Some((open, at, end)) = masked_link(rest)
        {
            spans.push((i, i + open, Mark::Open(*pairs)));
            link = Some((i + at, i + end, *pairs));
            *pairs += 1;
            i += open;
            continue;
        } else if (b == b'$' || b == b'\\')
            && let Some(f) = vector_maths::delimit::formula(rest, s[..i].chars().next_back())
        {
            Some((f.len, Mark::Atom))
        } else if b == b'\\' && matches!(rest.as_bytes().get(1), Some(b'$' | b'\\')) {
            i += 2;
            continue;
        } else if b == b':' {
            shortcode(s, i).map(|len| (len, Mark::Decoration))
        } else {
            address(s, i).map(|len| (len, Mark::Atom))
        };
        match found {
            Some((len, mark)) => {
                spans.push((i, i + len, mark));
                i += len;
            }
            None => i += rest.chars().next().map_or(1, char::len_utf8),
        }
    }
}

/// `**bold**`, `*italic*`, `__underline__`, `_italic_`, `~~struck~~` and `||spoiler||`.
fn emphasis(s: &str, spans: &mut Vec<(usize, usize, Mark)>, pairs: &mut u16) {
    let b = s.as_bytes();
    let mut claimed: Vec<(usize, usize)> = spans.iter().map(|x| (x.0, x.1)).collect();
    claimed.sort_unstable();
    let inside = |i: usize| {
        let at = claimed.partition_point(|x| x.0 <= i);
        at > 0 && i < claimed[at - 1].1
    };
    let mut open: Vec<(&str, usize)> = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let d = b[i];
        if !matches!(d, b'*' | b'_' | b'~' | b'|') || inside(i) {
            i += 1;
            continue;
        }
        let n = b[i..].iter().take_while(|&&c| c == d).count();
        let (run, end) = (&s[i..i + n], i + n);
        let single = n == 1;
        i = end;
        if n > 3 || (single && matches!(d, b'~' | b'|')) {
            continue;
        }
        let start = end - n;
        let before = s[..start].chars().next_back();
        let after = s[end..].chars().next();
        // What touches the run on its inner side: words and other markup, not a face's strokes.
        let content = |c: Option<char>, at: usize| {
            c.is_some_and(|c| c.is_alphanumeric() || emoji(c) || matches!(c, '*' | '_' | '~' | '|' | '"' | '\'') || (!single && !c.is_whitespace()) || inside(at))
        };
        let word = |c: Option<char>| d == b'_' && c.is_some_and(char::is_alphanumeric);
        if content(before, start.wrapping_sub(1))
            && !word(after)
            && let Some(at) = open.iter().rposition(|o| o.0 == run)
        {
            let from = open[at].1;
            spans.push((from, from + n, Mark::Open(*pairs)));
            spans.push((start, end, Mark::Close(*pairs)));
            *pairs += 1;
            open.truncate(at);
        } else if content(after, end) && !word(before) {
            if open.len() == DEPTH {
                open.remove(0);
            }
            open.push((run, start));
        }
    }
}

/// Text between markup: prose, with emoji and emoticons kept aside.
fn gap<'a>(s: &'a str, out: &mut Vec<Piece<'a>>) {
    let mut prose = 0;
    let mut i = 0;
    while i < s.len() {
        let rest = &s[i..];
        let first = rest.chars().next().unwrap_or(' ');
        let kept = if emoji(first) {
            Some(rest.find(|c: char| !emoji(c)).unwrap_or(rest.len()))
        } else if i == 0 || !s[..i].chars().next_back().is_some_and(markless) {
            emoticon(rest)
        } else {
            None
        };
        match kept {
            Some(len) => {
                prose_run(&s[prose..i], out);
                push(out, Piece::Keep(&s[i..i + len]));
                i += len;
                prose = i;
            }
            None => i += first.len_utf8(),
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
    let mut chars = rest.char_indices().peekable();
    chars.peek().filter(|x| markless(x.1))?;
    let (mut end, mut n, mut drawn, mut after_mark) = (0, 0, false, false);
    while let Some((i, c)) = chars.next() {
        if markless(c) {
            n += 1;
            drawn |= face(c);
            end = i + c.len_utf8();
            after_mark = true;
        } else if c.is_alphabetic() && drawn && after_mark && chars.peek().is_some_and(|x| markless(x.1)) {
            after_mark = false;
        } else {
            break;
        }
    }
    (n >= 2 && drawn).then_some(end)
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

/// A `<https://…>` or `<mailto:…>` link.
fn autolink(s: &str) -> Option<usize> {
    let body = s.strip_prefix('<')?;
    let end = body.find(['>', '<', ' '])?;
    let inner = &body[..end];
    (body.as_bytes()[end] == b'>' && (inner.contains("://") || inner.starts_with("mailto:"))).then_some(end + 2)
}

/// An HTML or formatting tag (`<gradient #f00 #00f>`, `</details>`): its length, name and
/// whether it closes.
fn tag(s: &str) -> Option<(usize, &str, bool)> {
    let body = s.strip_prefix('<')?;
    let closing = body.starts_with('/');
    let body = &body[closing as usize..];
    if !body.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return None;
    }
    let name = body.find(|c: char| !c.is_ascii_alphanumeric() && c != '-').unwrap_or(body.len());
    if !body[name..].starts_with([' ', '/', '>']) {
        return None;
    }
    let end = name + body[name..].find(['>', '<'])?;
    (body.as_bytes()[end] == b'>').then(|| (end + 2 + closing as usize, &body[..name], closing))
}

/// `[text](url)`: the length of its opening, where `](` starts, and where it ends.
fn masked_link(s: &str) -> Option<(usize, usize, usize)> {
    let open = if s.starts_with("![") { 2 } else if s.starts_with('[') { 1 } else { return None };
    let at = open + s[open..].find(['[', ']'])?;
    if at == open || !s[at..].starts_with("](") {
        return None;
    }
    let target = &s.as_bytes()[at + 2..];
    let end = at + 2 + target.iter().take(2048).position(|&c| c == b')')?;
    (!s[at + 2..end].contains(char::is_whitespace)).then_some((open, at, end + 1))
}

/// `:name:` or a pack's `:name~2:`. Not the middle of a clock time.
fn shortcode(s: &str, i: usize) -> Option<usize> {
    let rest = &s.as_bytes()[i + 1..];
    let name = rest.iter().take_while(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-' | b'+' | b'~')).count();
    if name == 0 || rest.get(name) != Some(&b':') {
        return None;
    }
    let clock = rest[..name].iter().all(u8::is_ascii_digit) && s[..i].ends_with(|c: char| c.is_ascii_digit());
    (!clock).then_some(name + 2)
}

/// A link, mention, hashtag or Nostr reference starting at byte `i`.
fn address(s: &str, i: usize) -> Option<usize> {
    if !word_start(s, i) {
        return None;
    }
    let rest = &s[i..];
    let lower = |p: &str| rest.as_bytes().get(..p.len()).is_some_and(|h| h.eq_ignore_ascii_case(p.as_bytes()));
    let named = |sigil: char| rest.strip_prefix(sigil).is_some_and(|r| r.starts_with(char::is_alphanumeric));
    let token = ["https://", "http://", "www.", "nostr:", "npub1", "nprofile1", "note1", "nevent1", "naddr1", "lnbc", "bitcoin:"]
        .iter()
        .any(|p| lower(p))
        || named('@')
        || named('#');
    if !token {
        return None;
    }
    let mut end = rest.find(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | '*' | '|')).unwrap_or(rest.len());
    // Trailing punctuation belongs to the sentence, not the link.
    while end > 0 && rest[..end].ends_with(['.', ',', '!', '?', ':', ';', ')', ']', '"', '\'', '_', '~']) {
        end -= 1;
    }
    (end > 0).then_some(end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emoticons_end_where_their_marks_do() {
        for (text, len) in [
            ("(^o^) hi", Some(5)),
            ("^_^", Some(3)),
            ("^_^a", Some(3)),
            ("(^ab^)", Some(2)),
            ("... so", None),
            ("^", None),
            ("hi ^_^", None),
            ("¯\\_(ツ)_/¯!", Some("¯\\_(ツ)_/¯!".len())),
            ("", None),
        ] {
            assert_eq!(emoticon(text), len, "{text}");
        }
    }

    #[test]
    fn formulas_pass_through_whole() {
        let src = "Take $a_1 + *b*$ for \\(x_2\\), then\n$$\n\\text{total} = 2\n$$\nfor $5 or $10.";
        let pieces = split(src);
        assert_eq!(pieces.iter().map(|p| p.text()).collect::<String>(), src);
        let prose: String = pieces.iter().filter_map(|p| match p { Piece::Prose(s) => Some(*s), _ => None }).collect();
        assert!(prose.contains("Take") && prose.contains("then") && prose.contains("$5"), "{prose}");
        assert!(!prose.contains("a_1") && !prose.contains("x_2") && !prose.contains("total"), "{prose}");
    }
    use Piece::*;

    fn joined(p: &[Piece]) -> String {
        p.iter().map(|p| p.text()).collect()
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

    #[test]
    fn markup_and_custom_emoji_are_never_prose() {
        fn prose(t: &str) -> Vec<&str> {
            split(t).iter().filter_map(|p| if let Prose(s) = p { Some(*s) } else { None }).collect()
        }
        for (t, want) in [
            ("<gradient #7cff86 #c2ff00>Merry Christmas!</gradient>", vec!["Merry Christmas!"]),
            ("<color red>a <rainbow>b</rainbow></color>", vec!["a", "b"]),
            ("<gradient #fff #000>:love:</gradient>", vec![]),
            ("**:love:** and :love~2: ||:love:||", vec!["and"]),
            ("=:love: *:wave:* ^:a:", vec![]),
            ("**bold** and *it* _so_ __u__ ~~no~~ ||hidden||", vec!["bold", "and", "it", "so", "u", "no", "hidden"]),
            ("see [the docs](https://example.com/aaaa) now", vec!["see", "the docs", "now"]),
            ("<details><summary>More</summary>Text</details>", vec!["More", "Text"]),
            ("-# small print", vec!["small print"]),
            ("hi @everyone in #general <https://a.example>", vec!["hi", "in"]),
        ] {
            assert_eq!(joined(&split(t)), t);
            assert_eq!(prose(t), want, "{t}");
        }
        assert_eq!(prose("2 * 3 * 4 snake_case_name"), ["2 * 3 * 4 snake_case_name"]);
        assert_eq!(prose("jajaja ¯\\_(ツ)_/¯ ¯\\_(ツ)_/¯"), ["jajaja"]);
    }

    #[test]
    fn formatting_is_paired() {
        let p = split("**a <color red>b</color>** </i> <br>");
        let ends: Vec<_> = p.iter().filter_map(|p| match p {
            Open(s, _) => Some(("open", *s)),
            Close(s, _) => Some(("close", *s)),
            _ => None,
        }).collect();
        assert_eq!(ends, [("open", "**"), ("open", "<color red>"), ("close", "</color>"), ("close", "**")]);
    }
}
