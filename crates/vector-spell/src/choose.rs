//! Which of the dictionaries at hand to load for a person's languages.

/// The region a bare language means.
const HOME: &[(&str, &str)] = &[
    ("en", "us"), ("de", "de"), ("fr", "fr"), ("es", "es"), ("it", "it"), ("pt", "br"), ("nl", "nl"), ("ru", "ru"),
    ("sv", "se"), ("nb", "no"), ("da", "dk"), ("pl", "pl"), ("uk", "ua"), ("cs", "cz"), ("el", "gr"),
];

/// How many languages are checked at once: each costs memory.
const AT_ONCE: usize = 2;

fn parts(tag: &str) -> (String, Option<String>) {
    let mut p = tag.split(['-', '_']);
    let language = p.next().unwrap_or("").to_ascii_lowercase();
    // A script subtag ("sr-Latn-RS") is not the region.
    let region = p.find(|s| s.len() == 2 || s.len() == 3).map(str::to_ascii_lowercase);
    (language, region)
}

/// The names in `available` to load, for the languages in `preferred` (most wanted first): the
/// exact region, else the language's own, else any.
pub fn choose(preferred: &[String], available: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut done: Vec<String> = Vec::new();
    for want in preferred {
        let (language, region) = parts(want);
        if done.contains(&language) {
            continue;
        }
        let home = HOME.iter().find(|(l, _)| *l == language).map(|(_, r)| r.to_string());
        let of_language = |name: &&String| parts(name).0 == language;
        let with = |wanted: &Option<String>| {
            wanted.as_ref().and_then(|w| available.iter().filter(of_language).find(|n| parts(n).1.as_ref() == Some(w)))
        };
        let found = with(&region)
            .or_else(|| available.iter().filter(of_language).find(|n| parts(n).1.is_none()))
            .or_else(|| with(&home))
            .or_else(|| available.iter().filter(of_language).min());
        if let Some(name) = found {
            out.push(name.clone());
            done.push(language);
            if out.len() == AT_ONCE {
                break;
            }
        }
    }
    out
}
