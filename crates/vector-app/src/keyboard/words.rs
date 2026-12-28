//! Suggested words, learnt from this account's own chats: any language, nothing shipped and
//! nothing stored. Gone when the keyboard closes.

use std::collections::HashMap;

/// Messages read, newest first: enough to know how someone writes.
pub const MESSAGES: usize = 6000;
/// A sender's own words count for more than what they were sent.
const MINE: u32 = 4;
const START: u32 = u32::MAX;

#[derive(Default)]
pub struct Words {
    /// Lowercase, as written, uses; sorted by the first.
    all: Vec<(Box<str>, Box<str>, u32)>,
    /// What follows a word most often, best first. [`START`] opens a message.
    after: HashMap<u32, Vec<u32>>,
}

fn word(w: &str) -> Option<&str> {
    let w = w.trim_matches(|c: char| !c.is_alphanumeric());
    let fits = (1..=24).contains(&w.chars().count()) && w.chars().all(|c| c.is_alphabetic() || matches!(c, '\'' | '’' | '-'));
    fits.then_some(w)
}

impl Words {
    pub fn learn<'a>(texts: impl Iterator<Item = (&'a str, bool)>) -> Self {
        let mut ids: HashMap<String, u32> = HashMap::new();
        let mut seen: Vec<(HashMap<&'a str, u32>, u32)> = Vec::new();
        let mut pairs: HashMap<(u32, u32), u32> = HashMap::new();
        for (text, mine) in texts {
            let weight = if mine { MINE } else { 1 };
            let mut last = START;
            for raw in text.split_whitespace().take(200) {
                let Some(w) = word(raw) else {
                    last = START;
                    continue;
                };
                let id = *ids.entry(w.to_lowercase()).or_insert(seen.len() as u32);
                if id as usize == seen.len() {
                    seen.push(Default::default());
                }
                let s = &mut seen[id as usize];
                // How a sentence opens says nothing of how a word is written.
                if last != START || s.0.is_empty() {
                    *s.0.entry(w).or_default() += weight;
                }
                s.1 += weight;
                *pairs.entry((last, id)).or_default() += weight;
                last = if raw.ends_with(['.', '!', '?']) { START } else { id };
            }
        }
        // Once, from someone else, is as likely a typo or a name as a word.
        let mut all: Vec<(Box<str>, Box<str>, u32, u32)> = ids
            .into_iter()
            .filter(|(_, id)| seen[*id as usize].1 >= 2)
            .map(|(low, id)| {
                let (forms, uses) = &seen[id as usize];
                let form = forms.iter().max_by_key(|(w, n)| (**n, **w)).map_or(low.as_str(), |f| f.0);
                (low.as_str().into(), form.into(), *uses, id)
            })
            .collect();
        all.sort_unstable();
        let place: HashMap<u32, u32> = all.iter().enumerate().map(|(i, w)| (w.3, i as u32)).collect();
        let mut after: HashMap<u32, Vec<(u32, u32)>> = HashMap::new();
        for ((a, b), n) in pairs {
            let a = if a == START { Some(START) } else { place.get(&a).copied() };
            if let (Some(a), Some(&b)) = (a, place.get(&b)) {
                after.entry(a).or_default().push((n, b));
            }
        }
        let after = after
            .into_iter()
            .map(|(a, mut next)| {
                next.sort_unstable_by(|x, y| y.cmp(x));
                (a, next.into_iter().take(8).map(|n| n.1).collect())
            })
            .collect();
        Words { all: all.into_iter().map(|w| (w.0, w.1, w.2)).collect(), after }
    }

    /// Up to three words to offer after `before`, best first. The one being typed is finished.
    pub fn suggest(&self, before: &str) -> Vec<String> {
        let typed = partial(before);
        let rest = &before[..before.len() - typed.len()];
        // Inside a number, a link or a name with digits.
        if !rest.is_empty() && !rest.ends_with(|c: char| c.is_whitespace() || matches!(c, '"' | '(' | '“' | '¿' | '¡')) {
            return Vec::new();
        }
        let line = rest.trim_end();
        let last = line.rsplit(char::is_whitespace).next().filter(|w| !w.ends_with(['.', '!', '?'])).and_then(word);
        let last = last.and_then(|w| self.all.binary_search_by(|e| (*e.0).cmp(&w.to_lowercase())).ok());
        let next = self.after.get(&last.map_or(START, |i| i as u32)).map(Vec::as_slice).unwrap_or_default();
        let low = typed.to_lowercase();
        let mut found: Vec<usize> = next.iter().map(|&i| i as usize).filter(|&i| self.all[i].0.starts_with(&*low) && *self.all[i].0 != *low).collect();
        if !typed.is_empty() {
            let from = self.all.partition_point(|e| *e.0 < *low);
            let mut rest: Vec<usize> = (from..self.all.len()).take_while(|&i| self.all[i].0.starts_with(&*low)).filter(|&i| *self.all[i].0 != *low).collect();
            rest.sort_by_key(|&i| std::cmp::Reverse(self.all[i].2));
            found.extend(rest.into_iter().take(6));
        }
        let mut out: Vec<String> = Vec::with_capacity(3);
        for i in found {
            let w = &*self.all[i].1;
            // A capital typed is a capital meant.
            let w = match typed.chars().next().filter(|c| c.is_uppercase()) {
                Some(c) => c.to_string() + &w[w.chars().next().map_or(0, char::len_utf8)..],
                None => w.to_string(),
            };
            if !out.contains(&w) {
                out.push(w);
            }
            if out.len() == 3 {
                break;
            }
        }
        out
    }
}

/// The word being typed at the end of `before`.
pub fn partial(before: &str) -> &str {
    let from = before.char_indices().rev().take_while(|(_, c)| c.is_alphabetic() || matches!(c, '\'' | '’' | '-')).last();
    from.map_or("", |(i, _)| &before[i..])
}

/// Whether what comes next opens a sentence.
pub fn opens_sentence(before: &str) -> bool {
    let line = before.trim_end_matches(' ');
    line.is_empty() || line.ends_with('\n') || (line.len() < before.len() && line.ends_with(['.', '!', '?', '…']))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finishes_words_and_guesses_the_next() {
        let texts = ["see you tomorrow", "See you soon", "see you tomorrow then", "I love London", "love London", "tomato tomato"];
        let w = Words::learn(texts.iter().map(|t| (*t, true)));
        assert_eq!(w.suggest("see you t"), ["tomorrow", "tomato", "then"]);
        assert_eq!(w.suggest("see you "), ["tomorrow", "soon"]);
        assert_eq!(w.suggest("lon"), ["London"]);
        assert_eq!(w.suggest("To")[0], "Tomato");
        assert!(w.suggest("zz").is_empty());
        assert_eq!(w.suggest("")[0], "see", "what messages open with");
    }

    #[test]
    fn a_stranger_s_one_off_is_not_offered() {
        let w = Words::learn([("teh thing", false), ("the thing", false), ("the", false), ("https://x.y/z 12ab", true)].into_iter());
        assert_eq!(w.suggest("t"), ["the", "thing"]);
        assert!(w.suggest("h").is_empty() && w.suggest("1").is_empty());
    }

    #[test]
    fn sentences_open_after_a_stop_and_a_space() {
        for (text, opens) in [("", true), ("Hi. ", true), ("Hi.", false), ("Hi ", false), ("a\n", true), ("v1.2", false)] {
            assert_eq!(opens_sentence(text), opens, "{text:?}");
        }
        assert_eq!([partial("don't"), partial("a b"), partial("a "), partial("naïve")], ["don't", "b", "", "naïve"]);
    }
}
