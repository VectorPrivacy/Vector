//! Hostile and absurd input: nothing may panic, hang or answer past the limits.

use std::time::{Duration, Instant};
use vector_maths::{delimit, typeset};

const SHORT: Duration = Duration::from_millis(if cfg!(debug_assertions) { 400 } else { 60 });

fn bounded(src: &str) {
    for display in [false, true] {
        let began = Instant::now();
        if let Some(f) = typeset(src, display) {
            let ops: usize = f.pieces.iter().map(|p| p.ops.len()).sum();
            assert!(ops <= 6500, "{ops} ops from {:.80}", src);
            for p in &f.pieces {
                assert!(p.width.is_finite() && p.ascent.is_finite() && p.descent.is_finite() && p.space.is_finite(), "{:.80}", src);
                assert!(p.ascent.abs() <= 161. && p.descent.abs() <= 161., "{:.80}", src);
            }
        }
        assert!(began.elapsed() < SHORT, "{:?} for {:.80}", began.elapsed(), src);
    }
}

#[test]
fn nesting_and_repetition() {
    for unit in [
        "{", "\\frac{", "\\sqrt{", "\\left(", "x^{", "_", "^", "'", "\\begin{matrix}", "\\begin{cases}", "\\text{", "\\sqrt[", "\\hat{", "\\overbrace{",
        "\\big(", "\\sum", "a&", "a\\\\", "\\over ", "\\color{red}", "\\textbf{", "$", "\\not", "\\xrightarrow[", "\\cancel{", "\\boxed{", "\\hline ",
        "\\quad", "\\hspace{50em}", "\\kern9999999em", "\\begin{array}{c|c}", "\\substack{", "\\middle|", "\\limits", "=", "+-", "𝕏", "\u{0}", "\\",
    ] {
        for n in [1, 2, 23, 24, 25, 100, 1000, 5000] {
            let s = unit.repeat(n);
            bounded(&s);
            let _ = delimit::formula(&format!("${s}$"), None);
            let _ = delimit::formula(&format!("$${s}$$"), None);
            bounded(&format!("{s}x{}", "}".repeat(n)));
        }
    }
    bounded(&format!("{}x{}", "\\left(".repeat(22), "\\right)".repeat(22)));
    bounded(&format!("{}x{}", "\\frac{1}{".repeat(20), "}".repeat(20)));
    bounded(&format!("\\begin{{array}}{{{}}}x\\end{{array}}", "|".repeat(3000)));
    bounded(&format!("\\begin{{matrix}}{}\\end{{matrix}}", "1&2&3&4&5&6&7&8\\\\[4em]".repeat(150)));
    bounded(&format!("\\left(\\begin{{matrix}}{}\\end{{matrix}}\\right)", "1\\\\[50em]".repeat(100)));
    bounded(&format!("\\overrightarrow{{{}}}", "W".repeat(2000)));
    bounded(&format!("\\sqrt{{{}}}", "x".repeat(3000)));
}

#[test]
fn every_command_alone_and_misused() {
    let names = [
        "frac", "sqrt", "left", "right", "middle", "begin", "end", "text", "color", "textcolor", "operatorname", "hspace", "kern", "tag", "not", "big",
        "over", "choose", "limits", "hat", "widehat", "overrightarrow", "xrightarrow", "overset", "underset", "mathbb", "mathrm", "substack", "pmod",
        "displaystyle", "\\", "hline", "boxed", "cancel", "phantom", "label", "sum", "int", "lim", "alpha", "colorbox", "verb", "def", "newcommand",
    ];
    let args = ["", "{", "}", "{}", "[", "]", "{x}", "{x}{y}", "[x]{y}", "(", ".", "|", "^2", "_", "&", "\\\\", "{matrix}", "{array}{}", "{#fff}{x}", "1em", "{-9e99em}", "{infem}", "{NaNpt}"];
    for n in names {
        for a in args {
            for b in ["", "}", "\\right)", "\\end{matrix}"] {
                bounded(&format!("\\{n}{a}{b}"));
                bounded(&format!("x\\{n}{a}{b}x"));
            }
        }
    }
}

#[test]
fn token_soup() {
    let tokens = [
        "{", "}", "^", "_", "&", "\\\\", " ", "x", "1", "+", "-", "=", "(", ")", "[", "]", "|", ".", "$", "'", "\\", "é", "汉", "\u{202e}", "\u{301}", "%", "#", "~",
        "\\frac", "\\sqrt", "\\left", "\\right", "\\begin{pmatrix}", "\\end{pmatrix}", "\\begin{aligned}", "\\end{aligned}", "\\sum", "\\int",
        "\\text", "\\color{blue}", "\\hat", "\\widetilde", "\\overline", "\\overbrace", "\\xrightarrow", "\\over", "\\big", "\\middle", "\\not",
        "\\substack", "\\quad", "\\!", "\\displaystyle", "\\mathbb", "\\limits", "\\boxed", "\\hline", "\\operatorname", "\\kern", "-3em", "{9em}",
    ];
    let mut seed = 0x2545f4914f6cdd1du64;
    let mut next = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % n as u64) as usize
    };
    let rounds = if cfg!(debug_assertions) { 30_000 } else { 400_000 };
    for _ in 0..rounds {
        let len = 1 + next(30);
        let s: String = (0..len).map(|_| tokens[next(tokens.len())]).collect();
        bounded(&s);
        let wrapped = format!("${s}$ and $${s}$$ \\({s}\\)");
        for (at, _) in wrapped.char_indices() {
            if let Some(f) = delimit::formula(&wrapped[at..], wrapped[..at].chars().next_back()) {
                assert!(f.len <= wrapped.len() - at);
            }
        }
    }
}
