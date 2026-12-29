//! Where maths starts and ends in a message: `$…$`, `$$…$$`, `\(…\)` and `\[…\]`, strict enough
//! that prices and shell variables stay text.

/// A formula at the start of a string.
#[derive(Debug, PartialEq)]
pub struct Found<'a> {
    /// Bytes of the whole thing, delimiters included.
    pub len: usize,
    /// What is between the delimiters.
    pub body: &'a str,
    /// On its own line, set in display style.
    pub display: bool,
}

/// The byte offset of `close` in `s`, outside braces and not escaped.
fn find(s: &str, close: &str) -> Option<usize> {
    let b = s.as_bytes();
    let mut depth = 0u32;
    let mut i = 0;
    // A formula longer than the typesetter takes is not one, which also bounds this scan.
    while i < b.len() && i <= crate::MAX_SOURCE {
        if depth == 0 && b[i..].starts_with(close.as_bytes()) {
            return Some(i);
        }
        match b[i] {
            b'\\' => i += 1,
            b'{' => depth += 1,
            b'}' => depth = depth.saturating_sub(1),
            _ => {}
        }
        i += 1;
    }
    None
}

/// Whether text reads as LaTeX rather than prose that happens to sit between delimiters.
pub fn looks_like_maths(body: &str) -> bool {
    body.contains(['\\', '^', '_', '{', '='])
}

/// A formula opening at `s`, given the character before it. The caller still has to check
/// that it typesets.
pub fn formula(s: &str, before: Option<char>) -> Option<Found<'_>> {
    let found = |open: usize, end: usize, close: usize, display: bool| {
        let body = &s[open..open + end];
        (!body.trim().is_empty()).then_some(Found { len: open + end + close, body, display })
    };
    if let Some(rest) = s.strip_prefix("$$") {
        if before == Some('$') || rest.starts_with('$') {
            return None;
        }
        let end = find(rest, "$$")?;
        return found(2, end, 2, true);
    }
    if let Some(rest) = s.strip_prefix('$') {
        // `US$5` and `5$` are money.
        if before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '$') || rest.starts_with(char::is_whitespace) {
            return None;
        }
        // Only the next dollar may close it: in "$5 and $10" that one can't.
        let end = find(rest, "$")?;
        let after = rest[end + 1..].chars().next();
        if rest[..end].ends_with(char::is_whitespace) || rest[..end].contains('\n') || after.is_some_and(|c| c.is_ascii_alphanumeric() || c == '$') {
            return None;
        }
        return found(1, end, 1, false);
    }
    // `\(` and `\[` also escape brackets in markdown, so these need to read as maths.
    for (open, close, display) in [("\\(", "\\)", false), ("\\[", "\\]", true)] {
        if let Some(rest) = s.strip_prefix(open) {
            let end = find(rest, close)?;
            return found(2, end, 2, display).filter(|f| looks_like_maths(f.body));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(s: &str) -> Option<(&str, bool)> {
        formula(s, None).map(|f| (f.body, f.display))
    }

    #[test]
    fn delimiters() {
        assert_eq!(body("$x+y$"), Some(("x+y", false)));
        assert_eq!(body("$$\\sum_{i=0}^{n}$$ after"), Some(("\\sum_{i=0}^{n}", true)));
        assert_eq!(body("$\\text{for $x$}$."), Some(("\\text{for $x$}", false)));
        assert_eq!(body("\\(a_1\\)"), Some(("a_1", false)));
        assert_eq!(body("\\[x = 1\\]"), Some(("x = 1", true)));
        assert_eq!(body("$x$的值"), Some(("x", false)));
        assert_eq!(body("$a \\$ b$"), Some(("a \\$ b", false)));
    }

    #[test]
    fn money_and_shell_stay_text() {
        for s in ["$5, not $10", "$5-$10", "$HOME and $PATH", "$ x $", "$x $", "$", "$$", "$$$", "$$ $$", "$BTC/$ETH", "\\(see above\\)", "\\[1\\]", "$a\nb$"] {
            assert_eq!(body(s), None, "{s}");
        }
        assert_eq!(formula("$, 10$", Some('5')), None);
    }
}
