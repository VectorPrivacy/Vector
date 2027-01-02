//! One-line previews of a message (`contentToPreviewText` / `contentToPreviewHtml`, main.js):
//! the chat list's last message and a reply's quote. Block markdown is flattened, headers
//! demote to bold, and only bold, italic, strikes and (unrevealable) spoilers survive.

use gpui::FontWeight;
use unicode_segmentation::UnicodeSegmentation;

use crate::emoji;
use crate::inline::{Atom, Kind, Look};

const KNOWN_TAGS: &[&str] = &[
    "a",
    "abbr",
    "b",
    "blockquote",
    "br",
    "code",
    "del",
    "details",
    "div",
    "em",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "hr",
    "i",
    "li",
    "ol",
    "p",
    "pre",
    "s",
    "span",
    "strong",
    "sub",
    "summary",
    "sup",
    "table",
    "tbody",
    "td",
    "th",
    "thead",
    "tr",
    "u",
    "ul",
];

/// `<br>` to a space, known tags stripped, unknown angle text kept.
fn strip_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut at = 0;
    // The first `>` past the last look, `s.len()` for none: each `<` before it reuses the answer.
    let mut gt = 0;
    while let Some(i) = s[at..].find('<').map(|i| at + i) {
        out.push_str(&s[at..i]);
        let after = &s[i + 1..];
        let name = after.strip_prefix('/').unwrap_or(after);
        let name = &name[..name.bytes().take_while(u8::is_ascii_alphanumeric).count()];
        if KNOWN_TAGS.iter().any(|t| t.eq_ignore_ascii_case(name)) {
            if gt <= i {
                gt = after.find('>').map_or(s.len(), |j| i + 1 + j);
            }
            if gt < s.len() {
                if name.eq_ignore_ascii_case("br") {
                    out.push(' ');
                }
                at = gt + 1;
                continue;
            }
        }
        out.push('<');
        at = i + 1;
    }
    out.push_str(&s[at..]);
    out
}

/// `contentToPreviewText`: one line of prose.
pub fn plain(content: &str) -> String {
    let text = strip_tags(content);
    let mut lines: Vec<String> = Vec::new();
    let mut in_fence = false;
    let mut ruled = false;
    for line in text.split('\n') {
        if let Some(info) = line.strip_prefix("```") {
            if in_fence {
                in_fence = false;
            } else {
                in_fence = true;
                let lang = info.split_whitespace().next().unwrap_or("");
                lines.push(format!(" {} ", codeblock_label(lang)));
            }
            continue;
        }
        if in_fence {
            continue;
        }
        let mut l = line;
        let hashes = l.chars().take_while(|&c| c == '#').count();
        if (1..=6).contains(&hashes) && l[hashes..].starts_with(char::is_whitespace) {
            l = l[hashes..].trim_start();
        }
        if let Some(q) = l.strip_prefix('>') {
            l = q.strip_prefix(' ').unwrap_or(q);
        }
        if l.len() >= 3 && (l.chars().all(|c| c == '-') || l.chars().all(|c| c == '*')) {
            ruled = true;
            continue;
        }
        lines.push(l.to_string());
    }
    let joined = lines.join("\n");
    // Inline code keeps its text.
    let mut out = String::with_capacity(joined.len());
    let mut parts = joined.split('`');
    if let Some(first) = parts.next() {
        out.push_str(first);
    }
    let rest: Vec<&str> = parts.collect();
    let n = rest.len();
    for (i, p) in rest.iter().enumerate() {
        // An odd backtick out keeps its tick.
        if n % 2 == 1 && i == n - 1 {
            out.push('`');
        }
        out.push_str(p);
    }
    let collapsed = out.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.is_empty() && ruled {
        crate::t::preview_divider().into()
    } else {
        collapsed
    }
}

/// "Rust Codeblock" for a fence's language, else "Codeblock".
fn codeblock_label(lang: &str) -> String {
    // i18n-exempt: language names
    let name = match lang.to_ascii_lowercase().as_str() {
        "rust" | "rs" => "Rust", // i18n-exempt: language names
        "js" | "javascript" => "JavaScript",
        "ts" | "typescript" => "TypeScript",
        "py" | "python" => "Python", // i18n-exempt: language names
        "go" | "golang" => "Go", // i18n-exempt: language names
        "c" => "C",
        "cpp" | "c++" => "C++",
        "java" => "Java", // i18n-exempt: language names
        "json" => "JSON",
        "bash" | "sh" | "shell" => "Bash", // i18n-exempt: language names
        "html" | "xml" => "HTML",
        "css" => "CSS",
        "sql" => "SQL",
        "yaml" | "yml" => "YAML",
        "toml" => "TOML",
        "kotlin" | "kt" => "Kotlin", // i18n-exempt: language names
        "swift" => "Swift", // i18n-exempt: language names
        "ruby" | "rb" => "Ruby", // i18n-exempt: language names
        "php" => "PHP",
        "lua" => "Lua", // i18n-exempt: language names
        "markdown" | "md" => "Markdown", // i18n-exempt: language names
        "diff" => "Diff", // i18n-exempt: language names
        _ => "",
    };
    if name.is_empty() {
        crate::t::preview_codeblock().into()
    } else {
        crate::t::preview_codeblock_named(name).into()
    }
}

/// `truncateEmojiAware`: at most `max` graphemes, a `:shortcode:` priced as two.
fn truncate(text: &str, max: usize) -> String {
    // A cut keeps a `:shortcode:` whole or drops it, never leaves `:ca…` where a custom emoji draws.
    let codes = crate::markdown::shortcodes(text);
    let mut code = codes.iter().peekable();
    let mut used = 0;
    let mut out = String::new();
    let mut skip_to = 0;
    for (at, g) in text.grapheme_indices(true) {
        if at < skip_to {
            continue;
        }
        while code.next_if(|(_, end)| *end <= at).is_some() {}
        let (unit, cost) = match code.peek() {
            Some(&&(start, end)) if start == at => {
                skip_to = end;
                (&text[start..end], 2)
            }
            _ => (g, 1),
        };
        if used + cost > max {
            out.push('…');
            return out;
        }
        out.push_str(unit);
        used += cost;
    }
    out
}

/// `balanceInlineMarkdown`: re-close delimiters the cut left open.
fn balance(mut t: String) -> String {
    if t.matches("**").count() % 2 == 1 {
        t.push_str("**");
    }
    let singles = t.replace("**", "").matches('*').count();
    if singles % 2 == 1 {
        t.push('*');
    }
    if t.matches("~~").count() % 2 == 1 {
        t.push_str("~~");
    }
    if t.matches("||").count() % 2 == 1 {
        t.push_str("||");
    }
    t
}

/// A reply quote's snippet (`buildReplyPreviewHtml`): flattened before it is cut, so headers
/// don't demote to bold.
pub fn reply_atoms(content: &str, look: &Look) -> Vec<Atom> {
    atoms(&balance(truncate(&plain(content), 50)), usize::MAX, look)
}

/// The preview as inline atoms, in `look` (`contentToPreviewHtml`).
pub fn atoms(content: &str, max: usize, look: &Look) -> Vec<Atom> {
    // Headers demote to bold.
    let demoted: String = content
        .split('\n')
        .map(|l| {
            let h = l.chars().take_while(|&c| c == '#').count();
            if (1..=6).contains(&h)
                && l[h..].starts_with(char::is_whitespace)
                && !l[h..].trim().is_empty()
            {
                format!("**{}**", l[h..].trim())
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    let flat = plain(&demoted);
    let text = if max == usize::MAX {
        flat
    } else {
        balance(truncate(&flat, max))
    };
    let mut out = Vec::new();
    let (mut bold, mut italic, mut strike, mut spoiler) = (false, false, false, false);
    let mut buf = String::new();
    let flush = |buf: &mut String,
                 out: &mut Vec<Atom>,
                 bold: bool,
                 italic: bool,
                 strike: bool,
                 spoiler: bool| {
        if buf.is_empty() {
            return;
        }
        let mut l = look.clone();
        if bold {
            l.weight = FontWeight::BOLD;
        }
        l.italic = italic;
        l.strike = strike;
        let kind = if spoiler {
            Kind::Spoiler {
                id: u32::MAX,
                revealed: false,
                under: None,
            }
        } else {
            Kind::Plain
        };
        let shown = emoji::plain_text_symbols(buf);
        let shown = &*shown;
        let mut start = 0;
        for (i, g) in shown.grapheme_indices(true) {
            if let Some(src) = emoji::twemoji(g) {
                if i > start {
                    out.push(Atom::Text {
                        text: shown[start..i].to_string().into(),
                        look: l.clone(),
                        kind: kind.clone(),
                    });
                }
                out.push(Atom::Image {
                    src: src.into(),
                    size: l.size * 1.15,
                    drop: l.size * 0.2, tip: None,
                    alt: g.to_string().into(),
                    emoji: false, veil: None,
                });
                start = i + g.len();
            }
        }
        if start < shown.len() {
            out.push(Atom::Text {
                text: shown[start..].to_string().into(),
                look: l,
                kind,
            });
        }
        buf.clear();
    };
    let mut rest = text.as_str();
    while !rest.is_empty() {
        let toggle = if rest.starts_with("**") {
            Some((2, 0))
        } else if rest.starts_with("~~") {
            Some((2, 2))
        } else if rest.starts_with("||") {
            Some((2, 3))
        } else if rest.starts_with('*') {
            Some((1, 1))
        } else {
            None
        };
        if let Some((len, which)) = toggle {
            // Only a delimiter with a partner later toggles (`.+?` in the JS).
            let delim = &rest[..len];
            if rest[len..].contains(delim) || [bold, italic, strike, spoiler][which] {
                flush(&mut buf, &mut out, bold, italic, strike, spoiler);
                match which {
                    0 => bold = !bold,
                    1 => italic = !italic,
                    2 => strike = !strike,
                    _ => spoiler = !spoiler,
                }
                rest = &rest[len..];
                continue;
            }
        }
        let ch = rest.chars().next().unwrap();
        buf.push(ch);
        rest = &rest[ch.len_utf8()..];
    }
    flush(&mut buf, &mut out, bold, italic, strike, spoiler);
    out
}

/// `:shortcode:`s the message tagged, drawn as their pictures; the rest left as written.
pub fn with_customs(atoms: Vec<Atom>, custom: &dyn Fn(&str, f32) -> Option<crate::media::Custom>) -> Vec<Atom> {
    let mut out = Vec::with_capacity(atoms.len());
    for atom in atoms {
        let Atom::Text { text, look, kind } = &atom else {
            out.push(atom);
            continue;
        };
        let spans = crate::markdown::shortcodes(text);
        if spans.is_empty() {
            out.push(atom);
            continue;
        }
        let size = crate::media::text_box(look.size * 1.15);
        let drop = look.size * 0.2 + (size - look.size * 1.15) / 2.;
        let mut last = 0;
        for (a, b) in spans {
            let image = match custom(&text[a + 1..b - 1], size) {
                Some(crate::media::Custom::Ready(image)) => Atom::Image { src: image.into(), size, drop, tip: None, alt: text[a..b].to_string().into(), emoji: false, veil: None },
                _ => continue,
            };
            if a > last {
                out.push(Atom::Text { text: text[last..a].to_string().into(), look: look.clone(), kind: kind.clone() });
            }
            out.push(image);
            last = b;
        }
        if last < text.len() {
            out.push(Atom::Text { text: text[last..].to_string().into(), look: look.clone(), kind: kind.clone() });
        }
    }
    out
}

#[cfg(test)]
mod truncate_tests {
    use super::truncate;

    #[test]
    fn a_shortcode_is_kept_whole_or_dropped() {
        let line = "You are the only one I haven't unfriended yet. :cat_sleep:";
        assert_eq!(truncate(line, 50), line);
        assert_eq!(truncate(line, 48), "You are the only one I haven't unfriended yet. …");
        assert_eq!(truncate(line, 49), line);
        assert_eq!(truncate("ab :x: cd", 4), "ab …");
        assert_eq!(truncate("ab :x: cd", 5), "ab :x:…");
        assert_eq!(truncate("10:30:00 ok", 4), "10:3…");
    }
}

#[cfg(test)]
mod strip_tags_tests {
    use super::strip_tags;

    #[test]
    fn unclosed_brackets_stay_and_closed_tags_go() {
        assert_eq!(strip_tags("a<b>b</B>c<br/>d"), "abc d");
        assert_eq!(strip_tags("<<b<b>x"), "<x");
        assert_eq!(strip_tags("1 < 2 <b and <x>y"), "1 < 2 y");
        assert_eq!(strip_tags("<b<i<p"), "<b<i<p");
        assert_eq!(strip_tags("<é>東<span>"), "<é>東");
        assert_eq!(strip_tags(&"<".repeat(5)), "<<<<<");
    }
}
