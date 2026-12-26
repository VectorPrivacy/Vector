//! Whisper's and the translation models' languages as `Intl.DisplayNames` names them: in
//! English, and in themselves.

/// (code, English, native); an empty native name means it reads the same or has none.
const NAMES: &[(&str, &str, &str)] = &[
    ("af", "Afrikaans", "Afrikaans"),
    ("am", "Amharic", "አማርኛ"),
    ("ar", "Arabic", "العربية"),
    ("as", "Assamese", "অসমীয়া"),
    ("az", "Azerbaijani", "Azərbaycan"),
    ("ba", "Bashkir", ""),
    ("be", "Belarusian", "Беларуская"),
    ("bg", "Bulgarian", "Български"),
    ("bn", "Bangla", "বাংলা"),
    ("bo", "Tibetan", "བོད་སྐད་"),
    ("br", "Breton", "Brezhoneg"),
    ("bs", "Bosnian", "Bosanski"),
    ("ca", "Catalan", "Català"),
    ("cs", "Czech", "Čeština"),
    ("cy", "Welsh", "Cymraeg"),
    ("da", "Danish", "Dansk"),
    ("de", "German", "Deutsch"),
    ("el", "Greek", "Ελληνικά"),
    ("en", "English", "English"),
    ("es", "Spanish", "Español"),
    ("et", "Estonian", "Eesti"),
    ("eu", "Basque", "Euskara"),
    ("fa", "Persian", "فارسی"),
    ("fi", "Finnish", "Suomi"),
    ("fo", "Faroese", "Føroyskt"),
    ("fr", "French", "Français"),
    ("gl", "Galician", "Galego"),
    ("gu", "Gujarati", "ગુજરાતી"),
    ("ha", "Hausa", "Hausa"),
    ("haw", "Hawaiian", "ʻŌlelo Hawaiʻi"),
    ("he", "Hebrew", "עברית"),
    ("hi", "Hindi", "हिन्दी"),
    ("hr", "Croatian", "Hrvatski"),
    ("ht", "Haitian Creole", ""),
    ("hu", "Hungarian", "Magyar"),
    ("hy", "Armenian", "Հայերեն"),
    ("id", "Indonesian", "Indonesia"),
    ("is", "Icelandic", "Íslenska"),
    ("it", "Italian", "Italiano"),
    ("ja", "Japanese", "日本語"),
    ("jw", "Javanese", "Jawa"),
    ("ka", "Georgian", "ქართული"),
    ("kk", "Kazakh", "Қазақ тілі"),
    ("km", "Khmer", "ខ្មែរ"),
    ("kn", "Kannada", "ಕನ್ನಡ"),
    ("ko", "Korean", "한국어"),
    ("la", "Latin", "Latina"),
    ("lb", "Luxembourgish", "Lëtzebuergesch"),
    ("ln", "Lingala", "Lingála"),
    ("lo", "Lao", "ລາວ"),
    ("lt", "Lithuanian", "Lietuvių"),
    ("lv", "Latvian", "Latviešu"),
    ("mg", "Malagasy", "Malagasy"),
    ("mi", "Māori", "Māori"),
    ("mk", "Macedonian", "Македонски"),
    ("ml", "Malayalam", "മലയാളം"),
    ("mn", "Mongolian", "Монгол"),
    ("mr", "Marathi", "मराठी"),
    ("ms", "Malay", "Melayu"),
    ("mt", "Maltese", "Malti"),
    ("my", "Burmese", "မြန်မာ"),
    ("nb", "Norwegian Bokmål", "Norsk bokmål"),
    ("ne", "Nepali", "नेपाली"),
    ("nl", "Dutch", "Nederlands"),
    ("nn", "Norwegian Nynorsk", "Norsk nynorsk"),
    ("no", "Norwegian", "Norsk"),
    ("oc", "Occitan", "Occitan"),
    ("pa", "Punjabi", "ਪੰਜਾਬੀ"),
    ("pl", "Polish", "Polski"),
    ("ps", "Pashto", "پښتو"),
    ("pt", "Portuguese", "Português"),
    ("ro", "Romanian", "Română"),
    ("ru", "Russian", "Русский"),
    ("sa", "Sanskrit", "संस्कृत भाषा"),
    ("sd", "Sindhi", "سنڌي"),
    ("si", "Sinhala", "සිංහල"),
    ("sk", "Slovak", "Slovenčina"),
    ("sl", "Slovenian", "Slovenščina"),
    ("sn", "Shona", "ChiShona"),
    ("so", "Somali", "Soomaali"),
    ("sq", "Albanian", "Shqip"),
    ("sr", "Serbian", "Српски"),
    ("su", "Sundanese", "Basa Sunda"),
    ("sv", "Swedish", "Svenska"),
    ("sw", "Swahili", "Kiswahili"),
    ("ta", "Tamil", "தமிழ்"),
    ("te", "Telugu", "తెలుగు"),
    ("tg", "Tajik", "Тоҷикӣ"),
    ("th", "Thai", "ไทย"),
    ("tk", "Turkmen", "Türkmen dili"),
    ("tl", "Filipino", "Filipino"),
    ("tr", "Turkish", "Türkçe"),
    ("tt", "Tatar", "Татар"),
    ("ug", "Uyghur", "ئۇيغۇرچە"),
    ("uk", "Ukrainian", "Українська"),
    ("ur", "Urdu", "اردو"),
    ("uz", "Uzbek", "Oʻzbek"),
    ("vi", "Vietnamese", "Tiếng Việt"),
    ("yi", "Yiddish", "ייִדיש"),
    ("yo", "Yoruba", "Èdè Yorùbá"),
    ("yue", "Cantonese", "粵語"),
    ("zh", "Chinese", "中文"),
    ("zh-Hans", "Chinese, Simplified", "简体中文"),
    ("zh-Hant", "Chinese, Traditional", "繁體中文"),
];

/// "Russian (Русский)", or just the English name where the native one reads the same.
pub fn name(code: &str) -> Option<String> {
    let (_, english, native) = NAMES.iter().find(|(c, _, _)| *c == code)?;
    Some(if native.is_empty() || native == english {
        english.to_string()
    } else {
        format!("{english} ({native})")
    })
}

/// The English name alone: "Russian".
pub fn english(code: &str) -> Option<&'static str> {
    NAMES.iter().find(|(c, _, _)| *c == code).map(|(_, e, _)| *e)
}

/// A country code as its flag: two regional indicator letters.
pub fn flag(country: &str) -> Option<String> {
    let cc = country.trim();
    (cc.len() == 2 && cc.chars().all(|c| c.is_ascii_alphabetic())).then(|| {
        cc.to_ascii_uppercase()
            .chars()
            .map(|c| char::from_u32(0x1F1E6 + (c as u32 - 'A' as u32)).unwrap())
            .collect()
    })
}

/// What people type for a language besides its code: country codes, ISO 639-2, old codes.
const ALIASES: &[(&str, &str)] = &[
    ("jp", "ja"), ("jpn", "ja"), ("cn", "zh-Hans"), ("zh", "zh-Hans"), ("zh-cn", "zh-Hans"), ("zh-sg", "zh-Hans"),
    ("zho", "zh-Hans"), ("chi", "zh-Hans"), ("mandarin", "zh-Hans"), ("tw", "zh-Hant"), ("hk", "zh-Hant"),
    ("zh-tw", "zh-Hant"), ("zh-hk", "zh-Hant"), ("kr", "ko"), ("kor", "ko"), ("gr", "el"), ("ua", "uk"), ("ukr", "uk"),
    ("cz", "cs"), ("dk", "da"), ("se", "sv"), ("swe", "sv"), ("no", "nb"), ("nn", "nb"), ("nor", "nb"), ("ee", "et"),
    ("il", "he"), ("iw", "he"), ("vn", "vi"), ("ir", "fa"), ("farsi", "fa"), ("br", "pt"), ("pt-br", "pt"), ("pt-pt", "pt"),
    ("ph", "tl"), ("fil", "tl"), ("tagalog", "tl"), ("rs", "sr"), ("al", "sq"), ("sp", "es"), ("spa", "es"),
    ("eng", "en"), ("deu", "de"), ("ger", "de"), ("fra", "fr"), ("fre", "fr"), ("ita", "it"), ("por", "pt"),
    ("rus", "ru"), ("ara", "ar"), ("hin", "hi"), ("tur", "tr"), ("pol", "pl"), ("nld", "nl"), ("dut", "nl"),
    ("in", "id"), ("my", "ms"),
];

fn among_code(code: &str, among: &[&'static str]) -> Option<&'static str> {
    among.iter().copied().find(|c| c.eq_ignore_ascii_case(code))
}

fn names_of(code: &str) -> (String, String) {
    NAMES.iter().find(|(c, _, _)| *c == code).map_or_else(Default::default, |(_, e, n)| (e.to_lowercase(), n.to_lowercase()))
}

/// The language in `among` that `typed` names: a code, a country's code, or its name in
/// English or in itself, whole or its first three letters on.
pub fn lookup(typed: &str, among: &[&'static str]) -> Option<&'static str> {
    let q = typed.trim().to_lowercase().replace('_', "-");
    if q.is_empty() {
        return None;
    }
    let by_code = |q: &str| among_code(q, among).or_else(|| ALIASES.iter().find(|(a, _)| *a == q).and_then(|(_, c)| among_code(c, among)));
    if let Some(c) = by_code(&q).or_else(|| q.split_once('-').and_then(|(base, _)| by_code(base))) {
        return Some(c);
    }
    let named: Vec<(&'static str, String, String)> = among.iter().map(|c| (*c, names_of(c))).map(|(c, (e, n))| (c, e, n)).collect();
    if let Some((c, ..)) = named.iter().find(|(_, e, n)| *e == q || *n == q) {
        return Some(c);
    }
    if q.chars().count() < 3 {
        return None;
    }
    named.iter().find(|(_, e, n)| e.starts_with(&q) || (!n.is_empty() && n.starts_with(&q))).map(|(c, ..)| *c)
}

/// Up to `n` languages in `among` that `typed` may be the start of, the likeliest first.
pub fn suggest(typed: &str, among: &[&'static str], n: usize) -> Vec<&'static str> {
    let q = typed.trim().to_lowercase().replace('_', "-");
    if q.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<&'static str> = lookup(&q, among).into_iter().collect();
    let mut push = |c: &'static str| {
        if !out.contains(&c) {
            out.push(c);
        }
    };
    let named: Vec<(&'static str, String, String)> = among.iter().map(|c| (*c, names_of(c))).map(|(c, (e, n))| (c, e, n)).collect();
    for (c, e, nat) in &named {
        if e.starts_with(&q) || (!nat.is_empty() && nat.starts_with(&q)) {
            push(c);
        }
    }
    for (c, e, _) in &named {
        if q.chars().count() >= 3 && e.contains(&q) {
            push(c);
        }
    }
    out.truncate(n);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const AMONG: &[&str] = &["de", "en", "es", "fr", "ja", "ko", "nb", "pt", "sv", "uk", "zh-Hans", "zh-Hant"];

    #[test]
    fn looks_languages_up_as_people_type_them() {
        for (typed, want) in [
            ("ja", "ja"), ("JP", "ja"), ("japanese", "ja"), ("Jap", "ja"), ("日本語", "ja"), ("es", "es"),
            ("Español", "es"), ("spanish", "es"), ("de-AT", "de"), ("ger", "de"), ("cn", "zh-Hans"), ("zh-TW", "zh-Hant"),
            ("chinese", "zh-Hans"), ("kr", "ko"), ("ua", "uk"), ("se", "sv"), ("norwegian", "nb"), ("pt_BR", "pt"),
            ("en-us", "en"), ("zh-hant", "zh-Hant"),
        ] {
            assert_eq!(lookup(typed, AMONG), Some(want), "{typed}");
        }
        for typed in ["", "xx", "ru", "klingon", "j"] {
            assert_eq!(lookup(typed, AMONG), None, "{typed}");
        }
    }

    #[test]
    fn suggests_from_the_first_letters() {
        assert_eq!(suggest("j", AMONG, 4), vec!["ja"]);
        assert_eq!(suggest("chi", AMONG, 4), vec!["zh-Hans", "zh-Hant"]);
        assert_eq!(suggest("s", AMONG, 4), vec!["es", "sv"]);
        assert!(suggest("", AMONG, 4).is_empty());
    }
}
