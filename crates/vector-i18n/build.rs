//! Reads the en-GB catalogue and writes `catalog.rs`: the built-in sources, every message id
//! by index, and `define_t!`, one typed function per message for each client to instantiate.

#[path = "src/scan.rs"]
#[allow(dead_code)]
mod scan;

use std::fmt::Write as _;
use std::path::Path;

fn main() {
    let root = Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("locales");
    println!("cargo:rerun-if-changed={}", root.display());
    let dir = root.join("en-GB");
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .expect("locales/en-GB")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "ftl"))
        .collect();
    files.sort();

    let mut units = vec![];
    let mut errors = vec![];
    let mut sources = String::new();
    let mut texts = vec![];
    for path in &files {
        println!("cargo:rerun-if-changed={}", path.display());
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        let text = std::fs::read_to_string(path).unwrap();
        texts.push((name.clone(), text.clone()));
        let s = scan::scan(&name, &text);
        errors.extend(s.errors);
        units.extend(s.units);
        writeln!(sources, "    ({name:?}, include_str!({:?})),", path.display().to_string()).unwrap();
    }
    let mut seen = std::collections::HashMap::new();
    for u in &units {
        if u.id.chars().any(|c| c.is_ascii_uppercase()) {
            errors.push(format!("`{}` must be lower case", u.id));
        }
        if let Some(other) = seen.insert(scan::fn_name(&u.id), u.id.clone()) {
            errors.push(format!("`{}` and `{other}` make the same function name", u.id));
        }
    }
    if !errors.is_empty() {
        panic!("en-GB catalogue:\n  {}", errors.join("\n  "));
    }
    scan::resolve(&mut units);

    let mut out = String::new();
    writeln!(out, "/// The built-in en-GB catalogue, file by file.").unwrap();
    writeln!(out, "pub(crate) const EN_GB: &[(&str, &str)] = &[\n{sources}];").unwrap();
    let mut us: Vec<_> = std::fs::read_dir(root.join("en-US"))
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "ftl"))
        .collect();
    us.sort();
    println!("cargo:rerun-if-changed={}", root.join("en-US").display());
    let mut en_us = String::new();
    for p in &us {
        let name = p.file_name().unwrap().to_string_lossy();
        writeln!(en_us, "    ({name:?}, include_str!({:?})),", p.display().to_string()).unwrap();
    }
    writeln!(out, "/// en-US: what American spelling changes, compiled in beside en-GB.\npub(crate) const EN_US: &[(&str, &str)] = &[\n{en_us}];").unwrap();
    writeln!(out, "/// Every message and attribute the code can ask for, by index.").unwrap();
    writeln!(out, "pub(crate) const IDS: &[&str] = &[").unwrap();
    for u in &units {
        writeln!(out, "    {:?},", u.id).unwrap();
    }
    writeln!(out, "];\n/// Which take no values, so each language formats them once.").unwrap();
    writeln!(out, "pub(crate) const FIXED: &[bool] = &[").unwrap();
    for u in &units {
        writeln!(out, "    {},", u.vars.is_empty()).unwrap();
    }
    writeln!(out, "];\n/// Each generated function that takes two or more values, with its parameters in order.").unwrap();
    writeln!(out, "pub const PARAMS: &[(&str, &[&str])] = &[").unwrap();
    for u in units.iter().filter(|u| u.vars.len() >= 2) {
        let names: Vec<String> = u.vars.keys().map(|v| format!("{:?}", scan::fn_name(v))).collect();
        writeln!(out, "    ({:?}, &[{}]),", scan::fn_name(&u.id), names.join(", ")).unwrap();
    }
    writeln!(out, "];\n").unwrap();
    let compiled = compile(&texts);
    plain(&units, &texts, &compiled, &mut out);
    offered(&root, &units, &mut out);

    writeln!(out, "/// One function per en-GB message, returning `$ty` (`From<&'static str> + From<Arc<str>> + From<String>`).").unwrap();
    writeln!(out, "#[macro_export]\nmacro_rules! define_t {{ ($ty:ty) => {{").unwrap();
    for (i, u) in units.iter().enumerate() {
        let doc = u.text.replace('\n', " ");
        writeln!(out, "    #[doc = {:?}]", format!("`{}`: {doc}", u.id)).unwrap();
        if let Some(c) = &u.comment {
            writeln!(out, "    #[doc = \"\"]").unwrap();
            for line in c.lines() {
                writeln!(out, "    #[doc = {:?}]", line).unwrap();
            }
        }
        let name = scan::fn_name(&u.id);
        if u.vars.is_empty() {
            writeln!(out, "    #[inline] pub fn {name}() -> $ty {{ match $crate::fixed({i}) {{ $crate::Fixed::Static(s) => <$ty as ::core::convert::From<&'static str>>::from(s), $crate::Fixed::Shared(s) => <$ty as ::core::convert::From<::std::sync::Arc<str>>>::from(s) }} }}").unwrap();
            continue;
        }
        let params: Vec<String> = u
            .vars
            .iter()
            .map(|(v, k)| {
                let p = scan::fn_name(v);
                match k {
                    scan::Kind::Any => format!("{p}: impl ::core::convert::Into<$crate::Value<'v>>"),
                    scan::Kind::Num => format!("{p}: impl ::core::convert::Into<$crate::Num>"),
                    scan::Kind::List => format!("{p}: &[impl ::core::convert::AsRef<str>]"),
                }
            })
            .collect();
        // Fluent names start with a letter, so `args__` can't be one of them.
        let sets: String = u
            .vars
            .iter()
            .map(|(v, k)| {
                let p = scan::fn_name(v);
                match k {
                    scan::Kind::Any => format!("args__.value({v:?}, {p}); "),
                    scan::Kind::Num => format!("args__.num({v:?}, {p}); "),
                    scan::Kind::List => format!("args__.list({v:?}, {p}); "),
                }
            })
            .collect();
        let life = if u.vars.values().any(|k| *k == scan::Kind::Any) { "<'v>" } else { "" };
        writeln!(
            out,
            "    pub fn {name}{life}({}) -> $ty {{ let mut args__ = $crate::Args::with_capacity({}); {sets}<$ty as ::core::convert::From<::std::string::String>>::from($crate::format({i}, &args__)) }}",
            params.join(", "),
            u.vars.len()
        )
        .unwrap();
    }
    writeln!(out, "}} }}").unwrap();
    std::fs::write(Path::new(&std::env::var("OUT_DIR").unwrap()).join("catalog.rs"), out).unwrap();
}

/// The other languages in the repository: names and a rough coverage, never their text.
fn offered(root: &Path, en: &[scan::Unit], out: &mut String) {
    let ids: std::collections::HashSet<&str> = en.iter().map(|u| u.id.as_str()).collect();
    let mut dirs: Vec<_> = std::fs::read_dir(root)
        .expect("locales")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_dir() && p.file_name().is_some_and(|n| n != "en-GB"))
        .collect();
    dirs.sort();
    writeln!(out, "/// The languages the repository translates, as this build saw them.").unwrap();
    writeln!(out, "pub const OFFERED: &[Offered] = &[").unwrap();
    for d in dirs {
        let tag = d.file_name().unwrap().to_string_lossy().to_string();
        let mut units = vec![];
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.extension().is_some_and(|x| x == "ftl") {
                let text = std::fs::read_to_string(&p).unwrap_or_default();
                units.extend(scan::scan(&p.file_name().unwrap().to_string_lossy(), &text).units);
            }
        }
        let text = |id: &str| units.iter().find(|u| u.id == id).map(|u| u.text.trim().to_string()).unwrap_or_default();
        let name = text("language-name");
        if name.is_empty() {
            continue;
        }
        let done = units.iter().filter(|u| ids.contains(u.id.as_str())).count();
        let coverage = if tag.split('-').next() == Some("en") { 100 } else { done * 100 / ids.len().max(1) };
        writeln!(
            out,
            "    Offered {{ tag: {tag:?}, name: {name:?}, english_name: {:?}, coverage: {coverage} }},",
            text("language-name-english")
        )
        .unwrap();
    }
    writeln!(out, "];\n").unwrap();
}

/// en-GB split in two: every message that places nothing, as text in the binary, and the rest
/// as a smaller catalogue to parse, so English costs a parse of only what formats values.
fn plain(units: &[scan::Unit], texts: &[(String, String)], compiled: &std::collections::HashMap<String, String>, out: &mut String) {
    let msg = |id: &str| id.split('.').next().unwrap_or(id).to_string();
    let mut keep: std::collections::HashSet<String> = units.iter().filter(|u| !compiled.contains_key(&u.id)).map(|u| msg(&u.id)).collect();
    let mut stack: Vec<String> = keep.iter().cloned().collect();
    while let Some(m) = stack.pop() {
        for u in units.iter().filter(|u| msg(&u.id) == m) {
            for r in &u.refs {
                if keep.insert(msg(r)) {
                    stack.push(msg(r));
                }
            }
        }
    }
    writeln!(out, "/// Each id's en-GB text when it places nothing.").unwrap();
    writeln!(out, "pub(crate) const PLAIN: &[Option<&str>] = &[").unwrap();
    for u in units {
        match &u.plain {
            Some(p) if !keep.contains(&msg(&u.id)) => writeln!(out, "    Some({p:?}),").unwrap(),
            _ => writeln!(out, "    None,").unwrap(),
        }
    }
    writeln!(out, "];\n/// Each id's en-GB pattern, compiled; `None` where Fluent formats it.").unwrap();
    writeln!(out, "pub(crate) static EN_PATTERNS: &[Option<&[crate::english::El]>] = {{ use crate::english::*; &[").unwrap();
    for u in units {
        match compiled.get(&u.id) {
            Some(code) if !keep.contains(&msg(&u.id)) => writeln!(out, "    Some({code}),").unwrap(),
            _ => writeln!(out, "    None,").unwrap(),
        }
    }
    writeln!(out, "] }};\n/// The en-GB messages the build could not compile, the terms, and what they place.").unwrap();
    writeln!(out, "pub(crate) const EN_GB_PLACING: &[(&str, &str)] = &[").unwrap();
    for (name, text) in texts {
        let mut kept = String::new();
        let mut on = false;
        for line in text.split_inclusive('\n') {
            let first = line.chars().next().unwrap_or(' ');
            if first == '#' {
                on = false;
            } else if first.is_ascii_alphabetic() || first == '-' {
                let id = line.split('=').next().unwrap_or("").trim();
                on = id.starts_with('-') || keep.contains(id);
            }
            if on {
                kept.push_str(line);
            }
        }
        writeln!(out, "    ({name:?}, {kept:?}),").unwrap();
    }
    writeln!(out, "];\n").unwrap();
}

/// Every en-GB pattern the static formatter covers, as Rust, by id.
fn compile(texts: &[(String, String)]) -> std::collections::HashMap<String, String> {
    use fluent_syntax::{ast, parser};
    fn pattern(p: &ast::Pattern<&str>) -> Option<String> {
        let els: Option<Vec<String>> = p
            .elements
            .iter()
            .map(|el| match el {
                ast::PatternElement::TextElement { value } => Some(format!("El::Text({value:?})")),
                ast::PatternElement::Placeable { expression } => Some(format!("El::Place(&{})", expr(expression)?)),
            })
            .collect();
        Some(format!("&[{}]", els?.join(", ")))
    }
    fn expr(e: &ast::Expression<&str>) -> Option<String> {
        match e {
            ast::Expression::Inline(i) => inline(i),
            ast::Expression::Select { selector, variants } => {
                let vs: Option<Vec<String>> = variants
                    .iter()
                    .map(|v| {
                        let key = match v.key {
                            ast::VariantKey::Identifier { name } => format!("Key::Name({name:?})"),
                            ast::VariantKey::NumberLiteral { value } => format!("Key::Num({value:?})"),
                        };
                        Some(format!("Variant {{ key: {key}, default: {}, value: {} }}", v.default, pattern(&v.value)?))
                    })
                    .collect();
                Some(format!("Ex::Select(&{}, &[{}])", inline(selector)?, vs?.join(", ")))
            }
        }
    }
    fn inline(i: &ast::InlineExpression<&str>) -> Option<String> {
        match i {
            ast::InlineExpression::VariableReference { id } => Some(format!("Ex::Var({:?})", id.name)),
            ast::InlineExpression::NumberLiteral { value } => Some(format!("Ex::NumLit({value:?})")),
            ast::InlineExpression::StringLiteral { value } if !value.contains('\\') => Some(format!("Ex::Str({value:?})")),
            ast::InlineExpression::FunctionReference { id, arguments } if id.name == "NUMBER" => {
                let [ast::InlineExpression::VariableReference { id: var }] = arguments.positional.as_slice() else { return None };
                let (mut min, mut max, mut grouping) = ("None".to_string(), "None".to_string(), "None".to_string());
                for a in &arguments.named {
                    match (a.name.name, &a.value) {
                        ("minimumFractionDigits", ast::InlineExpression::NumberLiteral { value }) => min = format!("Some({})", value.parse::<f64>().ok()? as usize),
                        ("maximumFractionDigits", ast::InlineExpression::NumberLiteral { value }) => max = format!("Some({})", value.parse::<f64>().ok()? as usize),
                        ("useGrouping", ast::InlineExpression::StringLiteral { value }) => grouping = format!("Some({})", *value != "false"),
                        _ => return None,
                    }
                }
                Some(format!("Ex::Number({:?}, Opts {{ min_frac: {min}, max_frac: {max}, grouping: {grouping} }})", var.name))
            }
            _ => None,
        }
    }
    let mut out = std::collections::HashMap::new();
    for (_, text) in texts {
        let res = parser::parse(text.as_str()).unwrap_or_else(|(r, _)| r);
        for entry in &res.body {
            let ast::Entry::Message(m) = entry else { continue };
            if let Some(code) = m.value.as_ref().and_then(pattern) {
                out.insert(m.id.name.to_string(), code);
            }
            for a in &m.attributes {
                if let Some(code) = pattern(&a.value) {
                    out.insert(format!("{}.{}", m.id.name, a.id.name), code);
                }
            }
        }
    }
    out
}
