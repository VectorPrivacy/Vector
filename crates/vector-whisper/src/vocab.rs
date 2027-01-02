//! Token ids and text. Multilingual files place the special tokens after their language tokens.

/// Whisper's languages in token order.
pub const LANGUAGES: [&str; 100] = [
    "en", "zh", "de", "es", "ru", "ko", "fr", "ja", "pt", "tr", "pl", "ca", "nl", "ar", "sv", "it", "id", "hi", "fi", "vi", "he",
    "uk", "el", "ms", "cs", "ro", "da", "hu", "ta", "no", "th", "ur", "hr", "bg", "lt", "la", "mi", "ml", "cy", "sk", "te", "fa",
    "lv", "bn", "sr", "az", "sl", "kn", "et", "mk", "br", "eu", "is", "hy", "ne", "mn", "bs", "kk", "sq", "sw", "gl", "mr", "pa",
    "si", "km", "sn", "yo", "so", "af", "oc", "ka", "be", "tg", "sd", "gu", "am", "yi", "lo", "uz", "fo", "ht", "ps", "tk", "nn",
    "mt", "sa", "lb", "my", "bo", "tl", "mg", "as", "tt", "haw", "ln", "ha", "ba", "jw", "su", "yue",
];

/// Punctuation and music marks that `suppress_non_speech` keeps out of transcripts.
const NON_SPEECH: &[&str] = &[
    "\"", "#", "(", ")", "*", "+", "/", ":", ";", "<", "=", ">", "@", "[", "\\", "]", "^", "_", "`", "{", "|", "}", "~", "「", "」",
    "『", "』", "<<", ">>", "<<<", ">>>", "--", "---", "-(", "-[", "('", "(\"", "((", "))", "(((", ")))", "[[", "]]", "{{", "}}",
    "♪♪", "♪♪♪", "♩", "♪", "♫", "♬", "♭", "♮", "♯",
];

pub struct Vocab {
    /// Text by id, empty for special tokens the file doesn't spell.
    text: Vec<Box<[u8]>>,
    pub n: usize,
    pub multilingual: bool,
    pub languages: usize,
    pub eot: u32,
    pub sot: u32,
    pub translate: u32,
    pub transcribe: u32,
    pub solm: u32,
    pub prev: u32,
    pub nosp: u32,
    pub no_timestamps: u32,
    /// The first timestamp token, 0.00 s.
    pub beg: u32,
    /// `" "`, which a transcript never starts with.
    pub space: Option<u32>,
    pub non_speech: Vec<u32>,
}

impl Vocab {
    pub fn new(words: &[&[u8]], n_vocab: usize) -> Vocab {
        let multilingual = n_vocab >= 51865;
        let languages = n_vocab - 51765 - usize::from(multilingual);
        let mut v = Vocab {
            text: Vec::with_capacity(n_vocab),
            n: n_vocab,
            multilingual,
            languages: if multilingual { languages.min(LANGUAGES.len()) } else { 0 },
            eot: 50256,
            sot: 50257,
            translate: 50357,
            transcribe: 50358,
            solm: 50359,
            prev: 50360,
            nosp: 50361,
            no_timestamps: 50362,
            beg: 50363,
            space: None,
            non_speech: Vec::new(),
        };
        if multilingual {
            let extra = (languages - 98) as u32;
            v.eot += 1;
            v.sot += 1;
            for id in [&mut v.translate, &mut v.transcribe, &mut v.solm, &mut v.prev, &mut v.nosp, &mut v.no_timestamps, &mut v.beg] {
                *id += extra;
            }
        }
        let mut ids = std::collections::HashMap::with_capacity(words.len());
        for (i, word) in words.iter().enumerate().take(n_vocab) {
            ids.insert(*word, i as u32);
            v.text.push((*word).into());
        }
        for id in v.text.len()..n_vocab {
            let name = v.name(id as u32);
            v.text.push(name.into_bytes().into());
        }
        v.space = ids.get(b" ".as_slice()).copied();
        // Hyphens and apostrophes stay allowed inside words, not at the start of one.
        for token in NON_SPEECH {
            let spaced = format!(" {token}");
            for t in [token.as_bytes(), spaced.as_bytes()] {
                v.non_speech.extend(ids.get(t).copied());
            }
        }
        for t in [b" -".as_slice(), b" '"] {
            v.non_speech.extend(ids.get(t).copied());
        }
        v
    }

    /// How a special token the file doesn't spell is written; word timing weighs these too.
    fn name(&self, id: u32) -> String {
        if id > self.beg {
            return format!("[_TT_{}]", id - self.beg);
        }
        for (special, name) in [
            (self.eot, "[_EOT_]"),
            (self.sot, "[_SOT_]"),
            (self.translate, "[_TRANSLATE_]"),
            (self.transcribe, "[_TRANSCRIBE_]"),
            (self.solm, "[_SOLM_]"),
            (self.prev, "[_PREV_]"),
            (self.nosp, "[_NOSP_]"),
            (self.no_timestamps, "[_NOT_]"),
            (self.beg, "[_BEG_]"),
        ] {
            if id == special {
                return name.into();
            }
        }
        match (id.checked_sub(self.sot + 1)).and_then(|i| LANGUAGES.get(..self.languages)?.get(i as usize)) {
            Some(code) => format!("[_LANG_{code}]"),
            None => format!("[_extra_token_{id}]"),
        }
    }

    /// The token's bytes; part of a character for some.
    pub fn bytes(&self, id: u32) -> &[u8] {
        self.text.get(id as usize).map_or(&[], |t| t)
    }

    pub fn language_token(&self, language: usize) -> u32 {
        self.sot + 1 + language as u32
    }
}

pub fn language_id(code: &str) -> Option<usize> {
    LANGUAGES.iter().position(|&l| l == code)
}
