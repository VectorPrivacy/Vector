//! Hard-coded English in the UI, caught mechanically: every string literal that reads as prose
//! counts against its file's allowance in `i18n_allowance.txt`, which only goes down as text
//! moves into `crates/vector-i18n/locales/en-GB` behind `t::`. A literal that is not app text
//! (a symbol, `npub`, a protocol word) is exempted per site with `// i18n-exempt: <why>` on its
//! line or the one above.
//!
//! After converting strings, or when a file's count changes for a good reason:
//! `I18N_RATCHET=write cargo test --lib i18n_audit`.

use std::collections::BTreeMap;
use std::path::Path;

/// Where the next top-level module built only for tests starts: `#[cfg(test)]`, or
/// `#[cfg(all(test, …))]`, which narrows it further and still never ships.
fn test_module(src: &str) -> Option<usize> {
    let mut from = 0;
    while let Some(i) = src[from..].find("\n#[cfg(").map(|i| from + i) {
        let mut lines = src[i + 1..].lines();
        let attr = lines.next().unwrap_or("");
        let gated = attr == "#[cfg(test)]" || attr.starts_with("#[cfg(all(test, ");
        if gated && lines.next().is_some_and(|l| l.strip_prefix("pub(crate) ").unwrap_or(l).starts_with("mod ") && l.ends_with('{')) {
            return Some(i);
        }
        from = i + 1;
    }
    None
}

/// `(line, literal)` for each string literal in shipping code, comments and tests left out.
pub fn literals(src: &str) -> Vec<(usize, String)> {
    // A top-level test module ends at the first unindented `}` after it.
    let mut kept = String::with_capacity(src.len());
    let mut rest = src;
    while let Some(i) = test_module(rest) {
        kept.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        let end = after.find("\n}\n").map_or(after.len(), |e| e + 3);
        // Blank lines keep every later literal on its own line number.
        kept.extend(std::iter::repeat_n('\n', after[..end].matches('\n').count() + 1));
        rest = &after[end..];
    }
    kept.push_str(rest);
    let shipping = kept.as_str();
    let b = shipping.as_bytes();
    let (mut i, mut line) = (0, 1);
    let mut out = vec![];
    while i < b.len() {
        match b[i] {
            b'\n' => {
                line += 1;
                i += 1;
            }
            b'/' if b.get(i + 1) == Some(&b'/') => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            }
            b'/' if b.get(i + 1) == Some(&b'*') => {
                i += 2;
                while i + 1 < b.len() && !(b[i] == b'*' && b[i + 1] == b'/') {
                    line += (b[i] == b'\n') as usize;
                    i += 1;
                }
                i += 2;
            }
            b'\'' => {
                // A char literal ('"', '\'') or a lifetime ('a): skip either without misreading a quote.
                if b.get(i + 2) == Some(&b'\'') && b.get(i + 1) != Some(&b'\\') {
                    i += 3;
                } else if b.get(i + 1) == Some(&b'\\') {
                    let mut j = i + 2;
                    while j < b.len() && b[j] != b'\'' && j - i < 12 {
                        j += 1;
                    }
                    i = j + 1;
                } else {
                    i += 1;
                }
            }
            b'r' if (b.get(i + 1) == Some(&b'"') || b.get(i + 1) == Some(&b'#'))
                && (i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_')) =>
            {
                let mut hashes = 0;
                let mut j = i + 1;
                while b.get(j) == Some(&b'#') {
                    hashes += 1;
                    j += 1;
                }
                if b.get(j) != Some(&b'"') {
                    i += 1;
                    continue;
                }
                let start = j + 1;
                let close: Vec<u8> = std::iter::once(b'"').chain(std::iter::repeat_n(b'#', hashes)).collect();
                let mut k = start;
                while k < b.len() && !b[k..].starts_with(&close) {
                    k += 1;
                }
                out.push((line, shipping[start..k.min(b.len())].to_string()));
                line += shipping[start..k.min(b.len())].matches('\n').count();
                i = k + close.len();
            }
            b'"' => {
                let start = i + 1;
                let mut k = start;
                while k < b.len() && b[k] != b'"' {
                    k += if b[k] == b'\\' { 2 } else { 1 };
                }
                let s = &shipping[start..k.min(b.len())];
                out.push((line, s.to_string()));
                line += s.matches('\n').count();
                i = k + 1;
            }
            _ => i += 1,
        }
    }
    out
}

/// Whether a literal reads as text a person sees, rather than a key, path or format.
pub fn is_prose(s: &str) -> bool {
    let unescaped = unescape(s);
    let s = unescaped.as_str();
    let words = s.split(|c: char| !c.is_ascii_alphabetic()).filter(|w| w.len() >= 2).count();
    if words == 0 {
        return false;
    }
    if s.starts_with("http") || s.starts_with("icons/") || s.starts_with("ui/") || s.contains("::") || jni_signature(s) {
        return false;
    }
    if !s.contains(' ') && (s.contains('/') || s.contains('\\') || s.contains('.') && !s.ends_with('.')) {
        return false;
    }
    // Keys, ids, field names and kebab-case: no capital, no space.
    if !s.contains(' ') && !s.chars().any(|c| c.is_ascii_uppercase()) {
        return false;
    }
    // camelCase identifiers (and brands written like them).
    if !s.contains(' ') && s.as_bytes().windows(2).any(|w| w[0].is_ascii_lowercase() && w[1].is_ascii_uppercase()) {
        return false;
    }
    // SCREAMING_CASE constants and env vars.
    if !s.contains(' ') && s.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_') {
        return false;
    }
    true
}

/// A JNI method signature, such as `(ZI[Ljava/lang/String;)V`.
fn jni_signature(s: &str) -> bool {
    fn ty(b: &[u8], mut i: usize, ret: bool) -> Option<usize> {
        while b.get(i) == Some(&b'[') {
            i += 1;
        }
        match *b.get(i)? {
            b'Z' | b'B' | b'C' | b'S' | b'I' | b'J' | b'F' | b'D' => Some(i + 1),
            b'V' if ret => Some(i + 1),
            b'L' => b[i..].iter().position(|&c| c == b';').map(|n| i + n + 1),
            _ => None,
        }
    }
    let b = s.as_bytes();
    if b.first() != Some(&b'(') || s.contains(' ') {
        return false;
    }
    let mut i = 1;
    while b.get(i) != Some(&b')') {
        match ty(b, i, false) {
            Some(n) => i = n,
            None => return false,
        }
    }
    ty(b, i + 1, true) == Some(b.len())
}

/// The literal as a reader meets it: space escapes as spaces, format placeholders and other
/// escapes as a mark that is not a word, so `"\u{a0}Emoji"` is prose and `"{url}\n{}"` is not.
fn unescape(s: &str) -> String {
    const SPACES: [&str; 6] = ["a0", "2007", "2009", "200a", "202f", "3000"];
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find(['\\', '{']) {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        if let Some((hex, r)) = rest.strip_prefix("\\u{").and_then(|r| r.split_once('}')) {
            out.push(if SPACES.contains(&hex) { ' ' } else { '_' });
            rest = r;
        } else if let Some((_, r)) = rest.strip_prefix('{').and_then(|r| r.split_once('}')).filter(|(p, _)| !p.contains([' ', '{'])) {
            out.push('_');
            rest = r;
        } else if rest.starts_with('\\') && rest.len() > 1 {
            out.push('_');
            rest = &rest[2..];
        } else {
            out.push_str(&rest[..1]);
            rest = &rest[1..];
        }
    }
    out.push_str(rest);
    out
}

/// Lines where a literal is for developers, not people: logs, panics and attributes.
fn developer_line(line: &str) -> bool {
    const DEV: &[&str] = &[
        "log_info!", "log_warn!", "log_net_fail!", "log_debug!", "log_trace!", "log_error!", "log::", "eprintln!", "println!", "panic!", "unreachable!",
        "todo!", "assert", ".expect(", "#[", "debug!", "warn!(", "info!(", "trace!(", "error!(", "env::var", "dev_",
    ];
    DEV.iter().any(|d| line.contains(d))
}

/// Every prose literal under `src`, by file relative to it.
pub fn offenders(src: &Path) -> BTreeMap<String, Vec<(usize, String)>> {
    let mut out = BTreeMap::new();
    let mut stack = vec![src.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
                continue;
            }
            if p.extension().is_none_or(|x| x != "rs") {
                continue;
            }
            let rel = p.strip_prefix(src).unwrap().to_string_lossy().replace('\\', "/");
            // Not app text: the developer bridge, code keywords to colour, file-format parsers,
            // test data, the language-name table that packs will replace with CLDR names, and the
            // English that vector-core writes, which `coretext` matches lines against; the 3D model
            // parsers and GPU labels (their errors reach the user only through `model3d::friendly`);
            // the replay's MP4 writer and the W3C key code tables.
            if matches!(
                rel.as_str(),
                "devctl.rs" | "i18n_audit.rs" | "textfuzz.rs" | "t.rs" | "highlight.rs" | "langnames.rs" | "coretext_table.rs"
                    | "model3d/fbx.rs"
                    | "model3d/fbx_binary.rs"
                    | "model3d/gltf.rs"
                    | "model3d/mesh_formats.rs"
                    | "model3d/gpu.rs"
                    | "capture/replay.rs"
                    | "overlay/keys.rs"
            ) || ["bin/", "testdata/"].iter().any(|d| rel.starts_with(d))
            {
                continue;
            }
            // A Windows checkout has CRLF endings, which would hide where the test module starts.
            let text = std::fs::read_to_string(&p).unwrap_or_default().replace("\r\n", "\n");
            let lines: Vec<&str> = text.lines().collect();
            let hits: Vec<(usize, String)> = literals(&text)
                .into_iter()
                .filter(|(n, s)| {
                    let here = lines.get(n - 1).copied().unwrap_or("");
                    let above = if *n >= 2 { lines.get(n - 2).copied().unwrap_or("") } else { "" };
                    is_prose(s) && !developer_line(here) && !here.contains("i18n-exempt") && !above.contains("i18n-exempt")
                })
                .collect();
            if !hits.is_empty() {
                out.insert(rel, hits);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALLOWANCE: &str = "i18n_allowance.txt";

    #[test]
    fn i18n_audit_no_file_gains_hard_coded_english() {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let found = offenders(&src);
        let counts: BTreeMap<&str, usize> = found.iter().map(|(f, v)| (f.as_str(), v.len())).collect();
        let path = src.join(ALLOWANCE);
        if let Ok(out) = std::env::var("I18N_DUMP") {
            let mut text = String::new();
            for (f, hits) in &found {
                for (n, s) in hits {
                    text.push_str(&format!("{f}:{n} {s:?}\n"));
                }
            }
            std::fs::write(out, text).unwrap();
        }
        if std::env::var("I18N_RATCHET").as_deref() == Ok("write") {
            let total: usize = counts.values().sum();
            let mut text = format!("# Hard-coded English left per file ({total} in all). Only ever lowered; see i18n_audit.rs.\n");
            for (f, n) in &counts {
                text.push_str(&format!("{f} {n}\n"));
            }
            std::fs::write(&path, text).unwrap();
            return;
        }
        let allowed: BTreeMap<String, usize> = std::fs::read_to_string(&path)
            .unwrap_or_default()
            .lines()
            .filter(|l| !l.starts_with('#'))
            .filter_map(|l| l.rsplit_once(' ').and_then(|(f, n)| Some((f.to_string(), n.parse().ok()?))))
            .collect();
        let mut problems = vec![];
        for (f, hits) in &found {
            let allow = allowed.get(f).copied().unwrap_or(0);
            if hits.len() > allow {
                let mut p = format!("{f}: {} hard-coded strings, allowance {allow}. Use t:: for new text:", hits.len());
                for (n, s) in hits.iter().rev().take(hits.len() - allow) {
                    p.push_str(&format!("\n    {f}:{n} {s:?}"));
                }
                problems.push(p);
            }
        }
        for (f, allow) in &allowed {
            let now = counts.get(f.as_str()).copied().unwrap_or(0);
            if now < *allow {
                problems.push(format!("{f}: down to {now} from {allow}; lower the allowance (I18N_RATCHET=write)"));
            }
        }
        assert!(problems.is_empty(), "\n{}", problems.join("\n"));
    }

    #[test]
    fn i18n_every_english_message_is_used() {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut all = String::new();
        let mut stack = vec![src];
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    all.push_str(&std::fs::read_to_string(&p).unwrap_or_default());
                }
            }
        }
        // Called, or passed as a function: `t::name(` or `t::name,`, never `t::name_more`.
        let used = |f: &str| {
            let needle = format!("t::{f}");
            all.match_indices(&needle).any(|(i, _)| !all[i + needle.len()..].starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_'))
        };
        let unused: Vec<&str> = vector_i18n::ids()
            .iter()
            .copied()
            .filter(|id| *id != vector_i18n::NAME_ID && *id != vector_i18n::ENGLISH_NAME_ID && !used(&vector_i18n::function_name(id)))
            .collect();
        assert!(unused.is_empty(), "en-GB messages nothing calls: {unused:?}");
    }

    #[test]
    fn i18n_audit_skips_test_modules_in_crlf_files() {
        let dir = std::env::temp_dir().join(format!("i18n-audit-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.rs"), "fn f() { x(\"Save\"); }\r\n\r\n#[cfg(test)]\r\nmod tests {\r\n    const A: &str = \"Hello there\";\r\n}\r\n").unwrap();
        let found = offenders(&dir);
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(found.get("a.rs").map(|v| v.iter().map(|(_, s)| s.as_str()).collect::<Vec<_>>()), Some(vec!["Save"]));
    }

    #[test]
    fn i18n_audit_reads_literals_like_the_compiler() {
        let src = "let a = \"Hello there\"; // \"not this\"\nlet c = '\"'; let d = r#\"Raw \"text\"\"#;\n/* \"nor this\" */ x(\"Save\");\n";
        let lits: Vec<String> = literals(src).into_iter().map(|(_, s)| s).collect();
        assert_eq!(lits, vec!["Hello there", "Raw \"text\"", "Save"]);
        assert!(is_prose("Save") && is_prose("Hello there") && is_prose("{} is typing..."));
        assert!(!is_prose("typing-strip") && !is_prose("icons/x.svg") && !is_prose("ws_list_width") && !is_prose("VECTOR_LANG") && !is_prose("{}"));
        assert!(!is_prose("ranSiteID") && is_prose("Save Changes"));
        assert!(!is_prose("(ZIIIIIIII)V") && !is_prose("(I[Ljava/lang/String;)Z") && is_prose("(Beta)") && is_prose("(BETA)"));
        assert!(is_prose(r"\u{a0}Emoji{}") && is_prose(r"Using\u{a0}") && is_prose(r"\u{a0}with"));
        assert!(!is_prose(r"{url}\n{}") && !is_prose(r"\u{0}small") && !is_prose(r"vector-app\n"));
    }

    #[test]
    fn i18n_audit_skips_modules_built_only_for_tests() {
        let src = "x(\"Save\");\n#[cfg(all(test, target_os = \"linux\"))]\nmod t {\n    x(\"Test label\");\n}\n#[cfg(any(test, feature = \"bench\"))]\nmod b {\n    x(\"Ships here\");\n}\n#[cfg(not(test))]\nmod n {\n    x(\"And here\");\n}\n";
        let lits: Vec<(usize, String)> = literals(src);
        assert_eq!(lits, vec![(1, "Save".into()), (6, "bench".into()), (8, "Ships here".into()), (12, "And here".into())]);
    }
}
