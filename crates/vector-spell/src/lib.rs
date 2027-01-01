//! Spelling over Hunspell dictionaries, entirely on the device. The caller brings the dictionary
//! files; this finds the misspelled words in prose, guesses replacements and corrects only the
//! slips that can't be anything else. Ranges are byte ranges into the text asked about.

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::{Mutex, MutexGuard};

mod choose;
mod encoding;
mod slips;
mod words;

pub use choose::choose;

/// The built-in dictionaries' files, unpacked.
#[cfg(feature = "english")]
pub fn english(tag: &str) -> Option<(Vec<u8>, Vec<u8>)> {
    let (aff, dic): (&[u8], &[u8]) = match tag {
        "en-US" => (include_bytes!("../dict/en-US.aff.br"), include_bytes!("../dict/en-US.dic.br")),
        "en-GB" => (include_bytes!("../dict/en-GB.aff.br"), include_bytes!("../dict/en-GB.dic.br")),
        _ => return None,
    };
    let open = |packed: &[u8]| {
        let mut out = Vec::new();
        brotli_decompressor::BrotliDecompress(&mut &packed[..], &mut out).ok().map(|_| out)
    };
    Some((open(aff)?, open(dic)?))
}

/// Chat words no dictionary lists.
const CHAT: &[&str] = &[
    "afk", "brb", "btw", "dm", "dms", "gg", "gm", "gn", "idk", "ikr", "imo", "imho", "irl", "lmao", "lmfao", "lol", "ngl",
    "nostr", "npub", "nsec", "nvm", "omg", "omw", "pls", "plz", "rn", "rofl", "smh", "tbh", "thx", "tysm", "wagmi", "wtf",
    "wp", "ya", "yeah", "yep", "zap", "zaps",
];

/// Answers remembered per word; past this many the memory starts over.
const REMEMBERED: usize = 20_000;

/// One language's dictionary.
pub struct Dictionary {
    words: spellbook::Dictionary,
    script: words::Script,
    english: bool,
}

impl Dictionary {
    /// `aff` and `dic` as a Hunspell dictionary ships them, in whatever encoding `SET` names.
    pub fn parse(tag: &str, aff: &[u8], dic: &[u8]) -> Option<Self> {
        let (aff, dic) = encoding::decode(aff, dic);
        let words = read(&aff, &dic)?;
        let english = tag.split(['-', '_']).next().is_some_and(|l| l.eq_ignore_ascii_case("en"));
        Some(Self { words, script: words::Script::of_language(tag)?, english })
    }
}

/// A few shipped dictionaries hold an entry or two with a malformed flag: those are left out
/// rather than the whole language.
fn read(aff: &str, dic: &str) -> Option<spellbook::Dictionary> {
    const BAD_ENTRIES: usize = 16;
    let mut bad = Vec::new();
    let mut text = std::borrow::Cow::Borrowed(dic);
    loop {
        match spellbook::Dictionary::new(aff, &text) {
            Ok(words) => return Some(words),
            Err(e) if e.source == spellbook::ParseDictionaryErrorSource::Dic && bad.len() < BAD_ENTRIES => {
                let mut at = e.line_number?;
                bad.sort_unstable();
                for &b in &bad {
                    at += usize::from(b <= at);
                }
                bad.push(at);
                let kept: Vec<&str> =
                    dic.lines().enumerate().filter(|(i, _)| !bad.contains(&(i + 1))).map(|(_, line)| line).collect();
                text = kept.join("\n").into();
            }
            Err(_) => return None,
        }
    }
}

/// The dictionaries in use: a word any of them knows is spelled right.
pub struct Speller {
    dictionaries: Vec<Dictionary>,
    known: Mutex<HashMap<String, bool>>,
    ignored: Mutex<HashSet<String>>,
}

fn locked<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Speller {
    pub fn new(dictionaries: Vec<Dictionary>) -> Self {
        Self { dictionaries, known: Default::default(), ignored: Default::default() }
    }

    /// The misspelled words, in order. `accepted` are the account's own words.
    pub fn misspelled(&self, text: &str, accepted: &dyn Fn(&str) -> bool) -> Vec<Range<usize>> {
        let mut out = Vec::new();
        words::each(text, |at, word| {
            if self.right(word, accepted) {
                return;
            }
            // Only the wrong halves of a hyphenated word are marked.
            if word.contains('-') {
                let mut from = at;
                for part in word.split('-') {
                    if !part.is_empty() && !self.right(part, accepted) {
                        out.push(from..from + part.len());
                    }
                    from += part.len() + 1;
                }
            } else {
                out.push(at..at + word.len());
            }
        });
        out
    }

    /// Whether `word` should be left unmarked.
    fn right(&self, word: &str, accepted: &dyn Fn(&str) -> bool) -> bool {
        let plain = words::plain(word);
        let word = plain.as_ref();
        let mut letters = word.chars();
        match (letters.next(), letters.next()) {
            (None, _) => return true,
            // A lone letter is a list marker or a variable, save the one English capitalises.
            // English dictionaries list the letter, yet the word is "I". Elsewhere "i" may be one.
            (Some('i'), None) => return accepted(word) || !self.dictionaries.iter().all(|d| d.english),
            (Some(_), None) => return true,
            _ => {}
        }
        if words::shouted(word) || !self.reads(word) {
            return true;
        }
        let lower = word.to_lowercase();
        if CHAT.contains(&lower.as_str()) || accepted(word) || (lower != word && accepted(&lower)) {
            return true;
        }
        if locked(&self.ignored).contains(word) {
            return true;
        }
        self.knows(word)
    }

    /// Whether some dictionary is of `word`'s script: nothing else can judge it.
    fn reads(&self, word: &str) -> bool {
        self.dictionaries.iter().any(|d| d.script.holds(word))
    }

    fn knows(&self, word: &str) -> bool {
        // Never waited on: a browser's main thread may not block.
        if let Some(&known) = self.known.try_lock().ok().as_ref().and_then(|k| k.get(word)) {
            return known;
        }
        let known = self.dictionaries.iter().any(|d| d.script.holds(word) && d.words.check(word));
        if let Ok(mut held) = self.known.try_lock() {
            if held.len() >= REMEMBERED {
                held.clear();
            }
            held.insert(word.to_string(), known);
        }
        known
    }

    /// Replacements for `word`, best first. Slow on a large dictionary: ask off the UI thread.
    pub fn guesses(&self, word: &str) -> Vec<String> {
        let plain = words::plain(word);
        let word = plain.as_ref();
        let mut out = slips::all(word, |w| self.knows(w));
        let mut found = Vec::new();
        for d in self.dictionaries.iter().filter(|d| d.script.holds(word)) {
            d.words.suggest(word, &mut found);
            for guess in found.drain(..) {
                if !out.contains(&guess) {
                    out.push(guess);
                }
            }
        }
        out
    }

    /// What may replace `word` unasked: a slip with one reading. Cheap enough for every keystroke.
    pub fn correction(&self, word: &str, accepted: &dyn Fn(&str) -> bool) -> Option<String> {
        if self.right(word, accepted) {
            return None;
        }
        if word == "i" {
            return Some("I".to_string());
        }
        slips::only(&words::plain(word), |w| self.knows(w))
    }

    /// Stop marking `word` for as long as this speller lives.
    pub fn ignore(&self, word: &str) {
        locked(&self.ignored).insert(words::plain(word).into_owned());
    }
}

#[cfg(test)]
mod tests;
