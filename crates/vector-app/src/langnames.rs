//! Every language a model can read, write or detect, as `Intl.DisplayNames` names it: in
//! English, and in itself.

/// (code, English, native); an empty native name means it reads the same or has none.
const NAMES: &[(&str, &str, &str)] = &[
    ("af", "Afrikaans", "Afrikaans"),
    ("als", "Alemannic", "Alemannisch"),
    ("am", "Amharic", "አማርኛ"),
    ("an", "Aragonese", "Aragonés"),
    ("ar", "Arabic", "العربية"),
    ("arz", "Egyptian Arabic", "مصرى"),
    ("as", "Assamese", "অসমীয়া"),
    ("ast", "Asturian", "Asturianu"),
    ("av", "Avaric", "Авар"),
    ("az", "Azerbaijani", "Azərbaycan"),
    ("azb", "South Azerbaijani", "تۆرکجه"),
    ("ba", "Bashkir", "Башҡортса"),
    ("bar", "Bavarian", "Boarisch"),
    ("bcl", "Central Bikol", "Bikol Sentral"),
    ("be", "Belarusian", "Беларуская"),
    ("bg", "Bulgarian", "Български"),
    ("bh", "Bihari", ""),
    ("bn", "Bangla", "বাংলা"),
    ("bo", "Tibetan", "བོད་སྐད་"),
    ("bpy", "Bishnupriya", ""),
    ("br", "Breton", "Brezhoneg"),
    ("bs", "Bosnian", "Bosanski"),
    ("bxr", "Russia Buriat", "Буряад"),
    ("ca", "Catalan", "Català"),
    ("cbk", "Chavacano", ""),
    ("ce", "Chechen", "Нохчийн"),
    ("ceb", "Cebuano", ""),
    ("ckb", "Central Kurdish", "کوردیی ناوەندی"),
    ("co", "Corsican", "Corsu"),
    ("cs", "Czech", "Čeština"),
    ("cv", "Chuvash", "Чӑваш"),
    ("cy", "Welsh", "Cymraeg"),
    ("da", "Danish", "Dansk"),
    ("de", "German", "Deutsch"),
    ("diq", "Dimli", "Zazaki"),
    ("dsb", "Lower Sorbian", "Dolnoserbšćina"),
    ("dty", "Dotyali", "डोटेली"),
    ("dv", "Divehi", "ދިވެހި"),
    ("el", "Greek", "Ελληνικά"),
    ("eml", "Emilian-Romagnol", ""),
    ("en", "English", "English"),
    ("eo", "Esperanto", ""),
    ("es", "Spanish", "Español"),
    ("et", "Estonian", "Eesti"),
    ("eu", "Basque", "Euskara"),
    ("fa", "Persian", "فارسی"),
    ("fi", "Finnish", "Suomi"),
    ("fo", "Faroese", "Føroyskt"),
    ("fr", "French", "Français"),
    ("frr", "Northern Frisian", "Nordfriisk"),
    ("fy", "Western Frisian", "Frysk"),
    ("ga", "Irish", "Gaeilge"),
    ("gd", "Scottish Gaelic", "Gàidhlig"),
    ("gl", "Galician", "Galego"),
    ("gn", "Guarani", "Avañeʼẽ"),
    ("gom", "Goan Konkani", "कोंकणी"),
    ("gu", "Gujarati", "ગુજરાતી"),
    ("gv", "Manx", "Gaelg"),
    ("ha", "Hausa", "Hausa"),
    ("haw", "Hawaiian", "ʻŌlelo Hawaiʻi"),
    ("he", "Hebrew", "עברית"),
    ("hi", "Hindi", "हिन्दी"),
    ("hif", "Fiji Hindi", ""),
    ("hr", "Croatian", "Hrvatski"),
    ("hsb", "Upper Sorbian", "Hornjoserbšćina"),
    ("ht", "Haitian Creole", "Kreyòl ayisyen"),
    ("hu", "Hungarian", "Magyar"),
    ("hy", "Armenian", "Հայերեն"),
    ("ia", "Interlingua", ""),
    ("id", "Indonesian", "Indonesia"),
    ("ie", "Interlingue", ""),
    ("ilo", "Iloko", ""),
    ("io", "Ido", ""),
    ("is", "Icelandic", "Íslenska"),
    ("it", "Italian", "Italiano"),
    ("ja", "Japanese", "日本語"),
    ("jbo", "Lojban", ""),
    ("jv", "Javanese", "Jawa"),
    ("jw", "Javanese", "Jawa"),
    ("ka", "Georgian", "ქართული"),
    ("kk", "Kazakh", "Қазақ тілі"),
    ("kk-Arab", "Kazakh, Arabic", "قازاق ٴتىلى"),
    ("kk-Cyrl", "Kazakh", "Қазақ тілі"),
    ("km", "Khmer", "ខ្មែរ"),
    ("kn", "Kannada", "ಕನ್ನಡ"),
    ("ko", "Korean", "한국어"),
    ("krc", "Karachay-Balkar", "Къарачай-малкъар"),
    ("ku", "Kurdish", "Kurdî"),
    ("kv", "Komi", "Коми"),
    ("kw", "Cornish", "Kernewek"),
    ("ky", "Kyrgyz", "Кыргызча"),
    ("la", "Latin", "Latina"),
    ("lb", "Luxembourgish", "Lëtzebuergesch"),
    ("lez", "Lezghian", "Лезги"),
    ("li", "Limburgish", "Limburgs"),
    ("lmo", "Lombard", "Lombard"),
    ("ln", "Lingala", "Lingála"),
    ("lo", "Lao", "ລາວ"),
    ("lrc", "Northern Luri", "لۊری شومالی"),
    ("lt", "Lithuanian", "Lietuvių"),
    ("lv", "Latvian", "Latviešu"),
    ("mai", "Maithili", "मैथिली"),
    ("mg", "Malagasy", "Malagasy"),
    ("mhr", "Eastern Mari", "Олык марий"),
    ("mi", "Māori", "Māori"),
    ("min", "Minangkabau", ""),
    ("mk", "Macedonian", "Македонски"),
    ("ml", "Malayalam", "മലയാളം"),
    ("mn", "Mongolian", "Монгол"),
    ("mn-Mong", "Mongolian, Traditional", "ᠮᠣᠩᠭᠣᠯ"),
    ("mr", "Marathi", "मराठी"),
    ("mrj", "Western Mari", "Кырык мары"),
    ("ms", "Malay", "Melayu"),
    ("mt", "Maltese", "Malti"),
    ("mwl", "Mirandese", "Mirandés"),
    ("my", "Burmese", "မြန်မာ"),
    ("myv", "Erzya", "Эрзянь"),
    ("mzn", "Mazanderani", "مازرونی"),
    ("nah", "Nahuatl", "Nāhuatl"),
    ("nap", "Neapolitan", "Napulitano"),
    ("nb", "Norwegian Bokmål", "Norsk bokmål"),
    ("nds", "Low German", "Plattdüütsch"),
    ("ne", "Nepali", "नेपाली"),
    ("new", "Newari", "नेपाल भाषा"),
    ("nl", "Dutch", "Nederlands"),
    ("nn", "Norwegian Nynorsk", "Norsk nynorsk"),
    ("no", "Norwegian", "Norsk"),
    ("oc", "Occitan", "Occitan"),
    ("or", "Odia", "ଓଡ଼ିଆ"),
    ("os", "Ossetic", "Ирон"),
    ("pa", "Punjabi", "ਪੰਜਾਬੀ"),
    ("pam", "Pampanga", "Kapampangan"),
    ("pfl", "Palatine German", "Pälzisch"),
    ("pl", "Polish", "Polski"),
    ("pms", "Piedmontese", "Piemontèis"),
    ("pnb", "Western Punjabi", "پنجابی"),
    ("ps", "Pashto", "پښتو"),
    ("pt", "Portuguese", "Português"),
    ("qu", "Quechua", "Runasimi"),
    ("rm", "Romansh", "Rumantsch"),
    ("ro", "Romanian", "Română"),
    ("ru", "Russian", "Русский"),
    ("rue", "Rusyn", "Русиньскый"),
    ("sa", "Sanskrit", "संस्कृत भाषा"),
    ("sah", "Yakut", "Саха тыла"),
    ("sc", "Sardinian", "Sardu"),
    ("scn", "Sicilian", "Sicilianu"),
    ("sco", "Scots", ""),
    ("sd", "Sindhi", "سنڌي"),
    ("sh", "Serbo-Croatian", "Srpskohrvatski"),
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
    ("tyv", "Tuvinian", "Тыва дыл"),
    ("ug", "Uyghur", "ئۇيغۇرچە"),
    ("uk", "Ukrainian", "Українська"),
    ("ur", "Urdu", "اردو"),
    ("uz", "Uzbek", "Oʻzbek"),
    ("vec", "Venetian", "Vèneto"),
    ("vep", "Veps", "Vepsän"),
    ("vi", "Vietnamese", "Tiếng Việt"),
    ("vls", "West Flemish", "West-Vlams"),
    ("vo", "Volapük", ""),
    ("wa", "Walloon", "Walon"),
    ("war", "Waray", "Winaray"),
    ("wuu", "Wu Chinese", "吴语"),
    ("xal", "Kalmyk", "Хальмг"),
    ("xmf", "Mingrelian", "მარგალური"),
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

    /// `lid.176`'s labels.
    const DETECTED: &str = "af als am an ar arz as ast av az azb ba bar bcl be bg bh bn bo bpy br bs bxr ca cbk ce ceb ckb co cs cv cy da de diq dsb dty dv el eml en eo es et eu fa fi fr frr fy ga gd gl gn gom gu gv he hi hif hr hsb ht hu hy ia id ie ilo io is it ja jbo jv ka kk km kn ko krc ku kv kw ky la lb lez li lmo lo lrc lt lv mai mg mhr min mk ml mn mr mrj ms mt mwl my myv mzn nah nap nds ne new nl nn no oc or os pa pam pfl pl pms pnb ps pt qu rm ro ru rue sa sah sc scn sco sd sh si sk sl so sq sr su sv sw ta te tg th tk tl tr tt tyv ug uk ur uz vec vep vi vls vo wa war wuu xal xmf yi yo yue zh";

    #[test]
    fn every_language_has_a_name() {
        let detected = DETECTED.split(' ').map(|l| vector_translate::model_lang(l, ""));
        let listed = vector_translate::catalog::languages().iter().chain(&crate::captions::SPOKEN).map(|l| l.to_string());
        #[cfg(not(target_family = "wasm"))]
        let listed = listed.chain(vector_translate::hy::languages().iter().map(|l| l.to_string()));
        let unnamed: Vec<String> = detected.chain(listed).filter(|l| name(l).is_none()).collect();
        assert!(unnamed.is_empty(), "{unnamed:?}");
    }

    #[test]
    fn suggests_from_the_first_letters() {
        assert_eq!(suggest("j", AMONG, 4), vec!["ja"]);
        assert_eq!(suggest("chi", AMONG, 4), vec!["zh-Hans", "zh-Hant"]);
        assert_eq!(suggest("s", AMONG, 4), vec!["es", "sv"]);
        assert!(suggest("", AMONG, 4).is_empty());
    }
}
