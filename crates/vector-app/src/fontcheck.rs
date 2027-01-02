//! Whether this desktop has a font for a language's script. Linux ships no guaranteed
//! fallback, so a script with no font draws as boxes; fontconfig knows what is installed.
//! Other platforms bring their own fonts, so nothing is asked of them.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Missing {
    /// What to install, named for this distribution's package manager.
    pub package: String,
}

/// `Some(None)`: covered (or not Linux); `Some(Some(_))`: nothing covers it; `None`: not asked yet.
pub fn cached(sample: &str) -> Option<Option<Missing>> {
    #[cfg(target_os = "linux")]
    {
        let key = probe(sample)?;
        CACHE.lock().unwrap_or_else(|e| e.into_inner()).get(&key).cloned()
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = sample;
        Some(None)
    }
}

/// Asks fontconfig about each sample not asked yet, on a thread of its own, then `done` runs.
pub fn prefetch(samples: Vec<String>, done: impl FnOnce() + Send + 'static) {
    #[cfg(target_os = "linux")]
    {
        let todo: Vec<String> = samples.into_iter().filter(|s| cached(s).is_none()).collect();
        if todo.is_empty() {
            return;
        }
        // spawn-detached: blocks on fc-list; owns no account state.
        std::thread::spawn(move || {
            for s in &todo {
                if let Some(key) = probe(s) {
                    let found = lacking(&key);
                    CACHE.lock().unwrap_or_else(|e| e.into_inner()).insert(key, found);
                }
            }
            done();
        });
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (samples, done);
    }
}

/// The script a name is written in and the characters to ask about; `None` for scripts every
/// desktop covers (Latin, Greek, Cyrillic) and for a name with nothing beyond them.
#[cfg(any(target_os = "linux", test))]
fn probe(sample: &str) -> Option<String> {
    let first = sample.chars().find(|c| (*c as u32) >= 0x530)?;
    let script = script_of(first);
    let mut chars: Vec<char> = Vec::new();
    for c in sample.chars().filter(|c| c.is_alphabetic() && script_of(*c) == script) {
        if !chars.contains(&c) {
            chars.push(c);
        }
        if chars.len() == 4 {
            break;
        }
    }
    if chars.is_empty() {
        return None;
    }
    chars.sort();
    Some(format!("{}|{}", script, chars.iter().map(|c| format!("{:04x}", *c as u32)).collect::<Vec<_>>().join(" ")))
}

/// The script a character is in, as Fedora and SUSE name their per-script Noto packages.
#[cfg(any(target_os = "linux", test))]
fn script_of(c: char) -> &'static str {
    const TABLE: &[(u32, u32, &str)] = &[
        (0x0530, 0x058F, "armenian"),
        (0x0590, 0x05FF, "hebrew"),
        (0x0600, 0x06FF, "arabic"),
        (0x0750, 0x077F, "arabic"),
        (0x0900, 0x097F, "devanagari"),
        (0x0980, 0x09FF, "bengali"),
        (0x0A00, 0x0A7F, "gurmukhi"),
        (0x0A80, 0x0AFF, "gujarati"),
        (0x0B00, 0x0B7F, "oriya"),
        (0x0B80, 0x0BFF, "tamil"),
        (0x0C00, 0x0C7F, "telugu"),
        (0x0C80, 0x0CFF, "kannada"),
        (0x0D00, 0x0D7F, "malayalam"),
        (0x0D80, 0x0DFF, "sinhala"),
        (0x0E00, 0x0E7F, "thai"),
        (0x0E80, 0x0EFF, "lao"),
        (0x0F00, 0x0FFF, "tibetan"),
        (0x1000, 0x109F, "myanmar"),
        (0x10A0, 0x10FF, "georgian"),
        (0x1200, 0x137F, "ethiopic"),
        (0x1780, 0x17FF, "khmer"),
        (0x2E80, 0x9FFF, "cjk"),
        (0xAC00, 0xD7AF, "cjk"),
        (0xF900, 0xFAFF, "cjk"),
        (0xFB50, 0xFDFF, "arabic"),
        (0xFE70, 0xFEFF, "arabic"),
    ];
    let n = c as u32;
    TABLE.iter().find(|(lo, hi, _)| (*lo..=*hi).contains(&n)).map_or("", |(_, _, k)| k)
}

#[cfg(target_os = "linux")]
static CACHE: std::sync::LazyLock<std::sync::Mutex<std::collections::HashMap<String, Option<Missing>>>> =
    std::sync::LazyLock::new(Default::default);

#[cfg(target_os = "linux")]
fn lacking(key: &str) -> Option<Missing> {
    let (script, chars) = key.split_once('|')?;
    let out = std::process::Command::new("fc-list")
        .args(["--format", "%{family}\n", &format!(":charset={chars}")])
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    if out.stdout.iter().any(|b| !b.is_ascii_whitespace()) {
        return None;
    }
    let family = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
    Some(Missing { package: package(&family, script) })
}

#[cfg(any(target_os = "linux", test))]
fn package(os_release: &str, script: &str) -> String {
    let ids = os_release
        .lines()
        // i18n-exempt: os-release keys
        .filter_map(|l| l.strip_prefix("ID=").or_else(|| l.strip_prefix("ID_LIKE=")))
        .flat_map(|v| v.trim_matches('"').split_whitespace().map(str::to_owned).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let is = |names: &[&str]| ids.iter().any(|i| names.contains(&i.as_str()));
    let cjk = script == "cjk";
    if is(&["debian", "ubuntu"]) {
        if cjk { "fonts-noto-cjk" } else { "fonts-noto-core" }.into()
    } else if is(&["arch"]) {
        if cjk { "noto-fonts-cjk" } else { "noto-fonts" }.into()
    } else if is(&["fedora", "rhel", "suse", "opensuse"]) {
        if script.is_empty() { "google-noto-sans-fonts".into() } else { format!("google-noto-sans-{script}-fonts") }
    } else if cjk {
        // i18n-exempt: font family name
        "Noto Sans CJK".into()
    } else {
        // i18n-exempt: font family name
        "Noto Sans".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latin_names_are_never_asked_about() {
        assert_eq!(probe("Français"), None);
        assert_eq!(probe("Русский"), None);
    }

    #[test]
    fn a_name_is_asked_about_by_its_script() {
        assert_eq!(probe("ગુજરાતી").unwrap().split('|').next(), Some("gujarati"));
        assert_eq!(probe("日本語").unwrap().split('|').next(), Some("cjk"));
    }

    #[test]
    fn packages_follow_the_distribution() {
        assert_eq!(package("ID=ubuntu\nID_LIKE=debian", "gujarati"), "fonts-noto-core");
        assert_eq!(package("ID=\"fedora\"", "gujarati"), "google-noto-sans-gujarati-fonts");
        assert_eq!(package("ID=manjaro\nID_LIKE=arch", "cjk"), "noto-fonts-cjk");
        assert_eq!(package("ID=void", "thai"), "Noto Sans");
    }
}
