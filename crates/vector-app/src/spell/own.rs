//! Linux and Vector Web, where no system checker answers: Hunspell dictionaries read by
//! vector-spell, loaded the first time something is typed. Linux reads the system's (the
//! person's languages, as other apps there do) and carries English for a system with none;
//! Vector Web fetches its own host's. Nothing typed leaves the device.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, OnceLock};

use vector_spell::{Dictionary, Speller};

use super::{Backend, Guesses, Range};

const IDLE: u8 = 0;
const LOADING: u8 = 1;
const DONE: u8 = 2;

static STATE: AtomicU8 = AtomicU8::new(IDLE);
/// Device-wide public data, so one for every account. Empty when no dictionary fits.
static SPELLER: OnceLock<Arc<Speller>> = OnceLock::new();

/// The speller once loaded; the first ask starts loading it.
fn speller() -> Option<&'static Arc<Speller>> {
    if STATE.compare_exchange(IDLE, LOADING, Ordering::AcqRel, Ordering::Acquire).is_ok() {
        load();
    }
    SPELLER.get()
}

fn loaded(dictionaries: Vec<Dictionary>) {
    let _ = SPELLER.set(Arc::new(Speller::new(dictionaries)));
    STATE.store(DONE, Ordering::Release);
}

fn preferred() -> Vec<String> {
    let tags = crate::lang::system_tags();
    // i18n-exempt: locale tag
    if tags.is_empty() { vec!["en-US".to_string()] } else { tags }
}

#[cfg(not(target_family = "wasm"))]
fn load() {
    // spawn-detached: reads public dictionary files; owns no account state.
    let started = std::thread::Builder::new().name("spelling".into()).spawn(|| {
        // A dictionary that upsets the parser must not leave the checker loading for good.
        loaded(std::panic::catch_unwind(|| system::dictionaries(&preferred())).unwrap_or_default())
    });
    if started.is_err() {
        STATE.store(DONE, Ordering::Release);
    }
}

#[cfg(not(target_family = "wasm"))]
mod system {
    use std::collections::HashMap;
    use std::path::PathBuf;

    use vector_spell::Dictionary;

    /// Where distributions, Flatpak and Hunspell itself keep dictionaries, `DICPATH` first.
    fn folders() -> Vec<PathBuf> {
        let mut out: Vec<PathBuf> = std::env::var_os("DICPATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
        out.extend(dirs::data_dir().map(|d| d.join("hunspell")));
        out.extend(["/usr/local/share/hunspell", "/usr/share/hunspell", "/usr/share/myspell", "/usr/share/myspell/dicts"].map(PathBuf::from));
        out
    }

    /// Every dictionary by name, the first folder to have it winning.
    fn installed(folders: &[PathBuf]) -> HashMap<String, PathBuf> {
        let mut out = HashMap::new();
        for folder in folders {
            for e in std::fs::read_dir(folder).into_iter().flatten().flatten() {
                let path = e.path();
                if path.extension().is_some_and(|x| x == "dic")
                    && path.with_extension("aff").is_file()
                    && let Some(name) = path.file_stem().and_then(|s| s.to_str())
                {
                    out.entry(name.to_string()).or_insert(path.with_extension(""));
                }
            }
        }
        out
    }

    pub fn dictionaries(preferred: &[String]) -> Vec<Dictionary> {
        let installed = installed(&folders());
        let mut names: Vec<String> = installed.keys().cloned().collect();
        names.sort();
        // i18n-exempt: locale tags
        for own in ["en-US", "en-GB"] {
            names.push(own.to_string());
        }
        vector_spell::choose(preferred, &names)
            .into_iter()
            .filter_map(|name| {
                let (aff, dic) = match installed.get(&name) {
                    Some(at) => (std::fs::read(at.with_extension("aff")).ok()?, std::fs::read(at.with_extension("dic")).ok()?),
                    None => vector_spell::english(&name)?,
                };
                Dictionary::parse(&name, &aff, &dic)
            })
            .collect()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn only_pairs_are_dictionaries() {
            let dir = tempfile::tempdir().unwrap();
            for f in ["de_DE.dic", "de_DE.aff", "hyph_de_DE.dic", "notes.txt"] {
                std::fs::write(dir.path().join(f), "").unwrap();
            }
            let found = installed(&[dir.path().to_path_buf()]);
            assert_eq!(found.keys().collect::<Vec<_>>(), ["de_DE"]);
        }
    }
}

#[cfg(target_family = "wasm")]
fn load() {
    // spawn-detached: fetches public dictionary files; owns no account state.
    wasm_bindgen_futures::spawn_local(web::load(preferred()));
}

/// From the host's own `dictionaries/` folder, which only learns which languages were asked for.
#[cfg(target_family = "wasm")]
mod web {
    use wasm_bindgen::prelude::*;

    use super::{DONE, Dictionary, Ordering, STATE};

    #[wasm_bindgen(inline_js = r#"
export async function dictionary_file(name) {
    try {
        const r = await fetch(`/dictionaries/${name}`);
        return r.ok ? new Uint8Array(await r.arrayBuffer()) : null;
    } catch { return null; }
}
"#)]
    extern "C" {
        async fn dictionary_file(name: &str) -> JsValue;
    }

    async fn file(name: &str) -> Option<Vec<u8>> {
        use wasm_bindgen::JsCast;
        dictionary_file(name).await.dyn_into::<js_sys::Uint8Array>().ok().map(|a| a.to_vec())
    }

    pub async fn load(preferred: Vec<String>) {
        // The list of what this host carries, one name a line.
        let names: Vec<String> = match file("index.txt").await {
            Some(list) => String::from_utf8_lossy(&list).lines().map(str::to_string).collect(),
            None => Vec::new(),
        };
        let mut files = Vec::new();
        for name in vector_spell::choose(&preferred, &names) {
            if let (Some(aff), Some(dic)) = (file(&format!("{name}.aff")).await, file(&format!("{name}.dic")).await) {
                files.push((name, aff, dic));
            }
        }
        // Parsing takes long enough to be felt: off the page's thread.
        let parsed = wasm_thread::Builder::new().name("spelling".into()).spawn(move || {
            super::loaded(files.into_iter().filter_map(|(name, aff, dic)| Dictionary::parse(&name, &aff, &dic)).collect());
        });
        if parsed.is_err() {
            STATE.store(DONE, Ordering::Release);
        }
    }
}

pub struct Own;

impl Backend for Own {
    fn misspelled(&self, text: &str) -> Vec<Range<usize>> {
        let Some(speller) = speller() else { return Vec::new() };
        let learned = vector_core::spelling::learned();
        speller.misspelled(text, &|w| learned.contains(w))
    }

    fn guesses(&self, text: &str, range: Range<usize>) -> Vec<String> {
        match (speller(), text.get(range)) {
            (Some(s), Some(word)) => s.guesses(word),
            _ => Vec::new(),
        }
    }

    fn guess_later(&self, word: &str) -> Option<Guesses> {
        let speller = speller()?.clone();
        let word = word.to_string();
        Some(Box::new(move || speller.guesses(&word)))
    }

    fn correction(&self, text: &str, range: Range<usize>) -> Option<String> {
        let learned = vector_core::spelling::learned();
        speller()?.correction(text.get(range)?, &|w| learned.contains(w))
    }

    fn learn(&self, word: &str) {
        if let Err(e) = vector_core::spelling::learn(&word.replace('\u{2019}', "'")) {
            log::warn!("couldn't keep a learned word: {e}");
        }
    }

    fn ignore(&self, word: &str) {
        if let Some(s) = speller() {
            s.ignore(word);
        }
    }

    fn pending(&self) -> bool {
        speller().is_none() && STATE.load(Ordering::Acquire) == LOADING
    }
}
