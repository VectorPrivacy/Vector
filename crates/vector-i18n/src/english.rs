//! The built-in en-GB catalogue, compiled into the binary: each message a static pattern the
//! build script wrote from the `.ftl` sources, formatted here exactly as Fluent formats it.
//! English is read from read-only data, with no parse and nothing kept on the heap.

use fluent_bundle::{FluentArgs, FluentValue};

/// A piece of a pattern.
pub(crate) enum El {
    Text(&'static str),
    Place(&'static Ex),
}

pub(crate) enum Ex {
    Var(&'static str),
    /// `NUMBER($var, …)` with the options the source sets.
    Number(&'static str, Opts),
    NumLit(&'static str),
    Str(&'static str),
    Select(&'static Ex, &'static [Variant]),
}

pub(crate) struct Variant {
    pub key: Key,
    pub default: bool,
    pub value: &'static [El],
}

pub(crate) enum Key {
    Name(&'static str),
    Num(&'static str),
}

/// What a `NUMBER` call sets; `None` leaves the value's own.
#[derive(Clone, Copy)]
pub(crate) struct Opts {
    pub min_frac: Option<usize>,
    pub max_frac: Option<usize>,
    pub grouping: Option<bool>,
}

/// A number and the options Fluent compares it by.
#[derive(Clone, Copy, PartialEq)]
struct Num {
    value: f64,
    min_frac: Option<usize>,
    max_frac: Option<usize>,
    grouping: bool,
}

impl Num {
    fn plain(value: f64) -> Self {
        Num { value, min_frac: None, max_frac: None, grouping: true }
    }

    /// A number literal: as many fraction digits as it is written with.
    fn literal(s: &str) -> Option<Self> {
        let value = s.parse().ok()?;
        Some(Num { min_frac: s.find('.').map(|p| s.len() - p - 1), ..Num::plain(value) })
    }

    /// en (CLDR cardinal): `one` is an integer 1 written with no fraction digits.
    fn is_one(&self) -> bool {
        self.value.abs() == 1. && self.min_frac.unwrap_or(0) == 0
    }

    fn write(&self, out: &mut String) {
        static DATA: std::sync::LazyLock<crate::LocaleData> = std::sync::LazyLock::new(crate::LocaleData::default);
        let decimals = self.max_frac.unwrap_or(3).max(self.min_frac.unwrap_or(0));
        out.push_str(&DATA.number(self.value, decimals, self.min_frac.is_some(), self.grouping));
    }
}

enum Val<'a> {
    Str(&'a str),
    Num(Num),
    Error,
}

fn arg<'a>(args: Option<&'a FluentArgs>, name: &'static str) -> Val<'a> {
    match args.and_then(|a| a.get(name)) {
        Some(FluentValue::String(s)) => Val::Str(s),
        Some(FluentValue::Number(n)) => Val::Num(Num {
            value: n.value,
            min_frac: n.options.minimum_fraction_digits,
            max_frac: n.options.maximum_fraction_digits,
            grouping: n.options.use_grouping,
        }),
        _ => Val::Error,
    }
}

/// `NUMBER`: a number takes the call's options; text that reads as one is a plain number.
fn number<'a>(args: Option<&'a FluentArgs>, name: &'static str, o: Opts) -> Val<'a> {
    match arg(args, name) {
        Val::Num(mut n) => {
            n.min_frac = o.min_frac.or(n.min_frac);
            n.max_frac = o.max_frac.or(n.max_frac);
            n.grouping = o.grouping.unwrap_or(n.grouping);
            Val::Num(n)
        }
        Val::Str(s) => s.parse().map_or(Val::Error, |v| Val::Num(Num::plain(v))),
        Val::Error => Val::Error,
    }
}

fn resolve<'a>(e: &Ex, args: Option<&'a FluentArgs>) -> Val<'a> {
    match e {
        Ex::Var(name) => arg(args, name),
        Ex::Number(name, o) => number(args, name, *o),
        Ex::NumLit(s) => Num::literal(s).map_or(Val::Str(s), Val::Num),
        Ex::Str(s) => Val::Str(s),
        Ex::Select(..) => Val::Error,
    }
}

fn matches(key: &Key, v: &Val) -> bool {
    match (key, v) {
        (Key::Name(k), Val::Str(s)) => k == s,
        (Key::Name(k), Val::Num(n)) => match *k {
            "one" => n.is_one(),
            "other" => !n.is_one(),
            _ => false,
        },
        (Key::Num(k), Val::Num(n)) => Num::literal(k).is_some_and(|k| k == *n),
        _ => false,
    }
}

fn write_ex(e: &Ex, args: Option<&FluentArgs>, out: &mut String) {
    match e {
        Ex::Select(selector, variants) => {
            let v = resolve(selector, args);
            if !matches!(v, Val::Error)
                && let Some(hit) = variants.iter().find(|var| matches(&var.key, &v))
            {
                return write_pattern(hit.value, args, out);
            }
            if let Some(d) = variants.iter().find(|var| var.default) {
                write_pattern(d.value, args, out);
            }
        }
        Ex::Var(name) => match arg(args, name) {
            Val::Str(s) => out.push_str(s),
            Val::Num(n) => n.write(out),
            Val::Error => {
                out.push_str("{$");
                out.push_str(name);
                out.push('}');
            }
        },
        _ => match resolve(e, args) {
            Val::Str(s) => out.push_str(s),
            Val::Num(n) => n.write(out),
            Val::Error => out.push_str("NUMBER()"),
        },
    }
}

fn write_pattern(p: &[El], args: Option<&FluentArgs>, out: &mut String) {
    for el in p {
        match el {
            El::Text(t) => out.push_str(t),
            El::Place(e) => {
                // Fluent isolates a placeable among other text, except a literal string.
                let isolate = p.len() > 1 && !matches!(e, Ex::Str(_));
                if isolate {
                    out.push('\u{2068}');
                }
                write_ex(e, args, out);
                if isolate {
                    out.push('\u{2069}');
                }
            }
        }
    }
}

/// The message at `index` in en-GB, or `None` when the build left it to Fluent.
pub(crate) fn format(index: usize, args: Option<&FluentArgs>) -> Option<String> {
    let p = crate::EN_PATTERNS[index]?;
    let mut out = String::new();
    write_pattern(p, args, &mut out);
    Some(crate::clean(std::borrow::Cow::Owned(out)))
}
