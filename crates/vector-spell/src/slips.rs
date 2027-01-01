//! The typing slips with only one sensible reading: a dropped apostrophe, two letters the wrong way round.

/// Endings an apostrophe is dropped from without leaving a possessive to guess at.
const ENDINGS: &[&str] = &["n't", "'re", "'ve", "'ll", "'m", "'d"];
const CONTRACTED_IS: &[&str] = &["it's", "that's", "what's", "there's", "here's", "he's", "she's", "let's", "who's", "how's"];
/// Short words swapped letters are put back to; other short strings are as likely slang.
const SHORT: &[&str] = &["the", "and", "you", "for", "was", "are", "not", "but", "can", "has", "had", "how", "who", "why"];

/// The word with its apostrophe.
fn apostrophes(word: &str, known: &impl Fn(&str) -> bool) -> Vec<String> {
    let mut out = Vec::new();
    if word.contains('\'') {
        return out;
    }
    for (i, _) in word.char_indices().skip(1) {
        let mut with = String::with_capacity(word.len() + 1);
        with.push_str(&word[..i]);
        with.push('\'');
        with.push_str(&word[i..]);
        // "im" is only a word as "I'm".
        let with = match with.strip_prefix("i'") {
            Some(rest) => format!("I'{rest}"),
            None => with,
        };
        let lower = with.to_lowercase();
        let fits = ENDINGS.iter().any(|e| lower.ends_with(e)) || CONTRACTED_IS.contains(&lower.as_str());
        if fits && known(&with) {
            out.push(with);
        }
    }
    out
}

/// The word with one pair of neighbouring letters swapped.
fn swaps(word: &str, known: &impl Fn(&str) -> bool) -> Vec<String> {
    let letters: Vec<char> = word.chars().collect();
    let mut out: Vec<String> = Vec::new();
    for i in 1..letters.len() {
        if letters[i - 1] == letters[i] {
            continue;
        }
        let mut swapped = letters.clone();
        swapped.swap(i - 1, i);
        // "Teh" becomes "The", not "hTe".
        if i == 1 && letters[0].is_uppercase() && letters[1].is_lowercase() {
            swapped[0] = swapped[0].to_uppercase().next().unwrap_or(swapped[0]);
            swapped[1] = swapped[1].to_lowercase().next().unwrap_or(swapped[1]);
        }
        let swapped: String = swapped.into_iter().collect();
        if !out.contains(&swapped) && known(&swapped) {
            out.push(swapped);
        }
    }
    out
}

/// Every slip reading of `word`, the likeliest first: they head the guesses.
pub(crate) fn all(word: &str, known: impl Fn(&str) -> bool) -> Vec<String> {
    let mut out = apostrophes(word, &known);
    if word == "i" {
        out.insert(0, "I".to_string());
    }
    out.extend(swaps(word, &known));
    out
}

/// The reading, when there is exactly one.
pub(crate) fn only(word: &str, known: impl Fn(&str) -> bool) -> Option<String> {
    let one = |mut v: Vec<String>| (v.len() == 1).then(|| v.remove(0));
    let marked = apostrophes(word, &known);
    if !marked.is_empty() {
        return one(marked);
    }
    let mut swapped = swaps(word, &known);
    match word.chars().count() {
        0..=2 => return None,
        3 => swapped.retain(|s| SHORT.contains(&s.to_lowercase().as_str())),
        _ => {}
    }
    one(swapped)
}
