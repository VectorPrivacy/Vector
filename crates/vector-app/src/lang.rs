//! The app's language. A device setting, not an account one, so the login screen reads in it.

use std::path::{Path, PathBuf};

use crate::backend::device;

const KEY: &str = "ui_language";
const OFFERED_KEY: &str = "language_offered";

/// Icons that point along the reading direction, flipped when it runs right to left. Media
/// controls keep their direction: time runs left to right in every language.
const MIRRORED_ICONS: &[&str] = &[
    "icons/chevron-left.svg",
    "icons/chevron-right.svg",
    "icons/chevron-double-left.svg",
    "icons/reply.svg",
    "icons/send.svg",
    "icons/share.svg",
    "ui/notice-go.svg",
    "ui/details-toggle.svg",
    "ui/details-toggle-open.svg",
];
const PACK_EXT: &str = "vpack";
/// Where translating Vector starts, until the translation project has a home of its own.
pub const TRANSLATE_URL: &str = "https://github.com/VectorPrivacy/Vector/blob/master/crates/vector-i18n/TRANSLATING.md";

/// A count shown on its own (a badge, a tally) in the language's digits.
pub fn num(n: impl std::fmt::Display) -> gpui::SharedString {
    digits(n.to_string()).into()
}

/// Text built in code (a clock, `4:05`) with its digits in the language's own.
pub fn digits(s: String) -> String {
    vector_i18n::locale().native(s)
}

/// Fonts for what the family lacks, in the active language's regional Han forms. The system's
/// own fallback follows the system's language, so a Japanese app on an English desktop would
/// otherwise draw kanji in Chinese forms.
pub fn fallbacks() -> Option<gpui::FontFallbacks> {
    static CHAIN: std::sync::Mutex<(u64, Option<gpui::FontFallbacks>)> = std::sync::Mutex::new((u64::MAX, None));
    let generation = vector_i18n::generation();
    let mut chain = CHAIN.lock().unwrap_or_else(|e| e.into_inner());
    if chain.0 != generation {
        let fonts = han(&vector_i18n::language()).map(|h| gpui::FontFallbacks::from_fonts(han_fonts(h).iter().map(|f| f.to_string()).collect()));
        *chain = (generation, fonts);
    }
    chain.1.clone()
}

/// Han fonts for what one line says, installed as GPUI's text fallbacks: kana is Japanese and
/// Hangul Korean whatever the app's language; bare Han follows the app's, then the system's,
/// CJK language, and where neither has one, the Chinese its characters are written in.
pub fn text_fallbacks(text: &str) -> Option<gpui::FontFallbacks> {
    let han = text_han(text, app_han, system_han)?;
    static CHAINS: [std::sync::OnceLock<gpui::FontFallbacks>; 5] = [const { std::sync::OnceLock::new() }; 5];
    Some(CHAINS[han as usize].get_or_init(|| gpui::FontFallbacks::from_fonts(han_fonts(han).iter().map(|f| f.to_string()).collect())).clone())
}

/// Rubik's Arabic covers Arabic and Persian only, and a joining word can't change fonts between
/// letters: a line with any letter it lacks has all its Arabic script set in Vector Arabic.
pub fn arabic_face(text: &str, forced: bool) -> Option<gpui::FacedRanges> {
    // Arabic script starts at U+0600, whose UTF-8 leads are D8..DB and DD, then E0 A2.
    if !may_be_arabic(text) || !(forced || needs_arabic_face(text)) {
        return None;
    }
    faced(text, "Vector Arabic", arabic_script) // i18n-exempt: font family name
}

/// GPUI's text face for a line: Arabic as [`arabic_face`] says, and the emoji no system font
/// can be counted on to have from Vector's own.
pub fn text_face(text: &str, forced: bool) -> Option<gpui::FacedRanges> {
    let arabic = arabic_face(text, forced);
    // Every new emoji is past U+1F000, a four-byte sequence led by F0.
    let emoji = text.bytes().any(|b| b == 0xF0).then(|| faced(text, "Vector Emoji", new_emoji)).flatten(); // i18n-exempt: font family name
    match (arabic, emoji) {
        (Some(mut a), Some(e)) => {
            a.extend(e);
            a.sort_by_key(|(_, r)| r.start);
            Some(a)
        }
        (a, e) => a.or(e),
    }
}

fn faced(text: &str, family: &'static str, wants: fn(char) -> bool) -> Option<gpui::FacedRanges> {
    let mut ranges: gpui::FacedRanges = Vec::new();
    for (i, c) in text.char_indices() {
        if wants(c) {
            let end = i + c.len_utf8();
            match ranges.last_mut() {
                Some((_, last)) if last.end == i => last.end = end,
                _ => ranges.push((family, i..end)),
            }
        }
    }
    (!ranges.is_empty()).then_some(ranges)
}

include!("new_emoji.rs");

fn new_emoji(c: char) -> bool {
    NEW_EMOJI.binary_search(&c).is_ok()
}

fn may_be_arabic(text: &str) -> bool {
    text.bytes().any(|b| matches!(b, 0xD8..=0xDD | 0xE0))
}

/// Whether `text` has a letter that moves its whole block to [`arabic_face`].
pub fn needs_arabic_face(text: &str) -> bool {
    may_be_arabic(text) && text.chars().any(beyond_rubik)
}

fn arabic_script(c: char) -> bool {
    // With the joiners, which belong to the letters either side of them.
    matches!(c, '\u{600}'..='\u{6FF}' | '\u{750}'..='\u{77F}' | '\u{8A0}'..='\u{8FF}' | '\u{200C}' | '\u{200D}' | '\u{FB50}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFC}')
}

/// Urdu, Pashto, Sindhi, Sorani, Uyghur and Jawi letters.
fn beyond_rubik(c: char) -> bool {
    match c {
        'پ' | 'چ' | 'ژ' | 'ک' | 'گ' | 'ی' => false,
        '\u{671}'..='\u{6D5}' | '\u{6EE}'..='\u{6EF}' | '\u{6FA}'..='\u{6FF}' | '\u{750}'..='\u{77F}' | '\u{8A0}'..='\u{8FF}' => true,
        _ => false,
    }
}

fn app_han() -> Option<Han> {
    static APP: std::sync::Mutex<(u64, Option<Han>)> = std::sync::Mutex::new((u64::MAX, None));
    let generation = vector_i18n::generation();
    let mut app = APP.lock().unwrap_or_else(|e| e.into_inner());
    if app.0 != generation {
        *app = (generation, han(&vector_i18n::language()));
    }
    app.1
}

/// The first CJK language among the system's preferred ones.
fn system_han() -> Option<Han> {
    static SYSTEM: std::sync::OnceLock<Option<Han>> = std::sync::OnceLock::new();
    *SYSTEM.get_or_init(|| {
        let env = std::env::var("VECTOR_LOCALE").ok();
        match env {
            Some(v) => han(v.split([':', '.', '@']).next().unwrap_or("")),
            None => sys_locale::get_locales().find_map(|t| han(t.split(['.', '@']).next().unwrap_or(""))),
        }
    })
}

fn text_han(text: &str, app: impl FnOnce() -> Option<Han>, system: impl FnOnce() -> Option<Han>) -> Option<Han> {
    // Everything CJK is U+2E80 and up: three-byte leads E2 (only U+2E80..U+2FFF), E3..ED, EF, or a
    // supplementary-plane F0. ASCII and the scripts below that are passed over without decoding.
    if !text.bytes().any(|b| matches!(b, 0xE2..=0xED | 0xEF | 0xF0)) {
        return None;
    }
    let (mut cjk, mut hangul, mut trad, mut simp) = (false, false, 0u32, 0u32);
    for c in text.chars() {
        match c as u32 {
            0x3040..=0x30FF | 0x31F0..=0x31FF | 0xFF66..=0xFF9F => return Some(Han::Ja),
            0x1100..=0x11FF | 0x3130..=0x318F | 0xA960..=0xA97F | 0xAC00..=0xD7FF => hangul = true,
            0x2E80..=0x2FFF | 0x3000..=0x303F | 0x3190..=0x31EF | 0x3200..=0x9FFF | 0xF900..=0xFAFF | 0xFE30..=0xFE4F | 0xFF00..=0xFF65 | 0x20000..=0x3FFFF => {
                cjk = true;
                if c as u32 >= 0x4E00 {
                    let (t, s) = variant_sets();
                    trad += t.binary_search(&c).is_ok() as u32;
                    simp += s.binary_search(&c).is_ok() as u32;
                }
            }
            _ => {}
        }
    }
    if hangul {
        return Some(Han::Ko);
    }
    if !cjk {
        return None;
    }
    let written = (trad != simp).then_some(if trad > simp { Han::Tc } else { Han::Sc });
    match app().or_else(system) {
        Some(Han::Hk) if written != Some(Han::Sc) => Some(Han::Hk),
        Some(h @ (Han::Sc | Han::Tc | Han::Hk)) => Some(written.unwrap_or(h)),
        Some(h) => Some(h),
        None => Some(written.unwrap_or(Han::Sc)),
    }
}

fn variant_sets() -> &'static (Vec<char>, Vec<char>) {
    static SETS: std::sync::OnceLock<(Vec<char>, Vec<char>)> = std::sync::OnceLock::new();
    SETS.get_or_init(|| {
        let sorted = |s: &str| {
            let mut v: Vec<char> = s.chars().collect();
            v.sort_unstable();
            v.dedup();
            v
        };
        (sorted(TRAD_ONLY), sorted(SIMP_ONLY))
    })
}

/// The commonest characters each Chinese writes one way and the other another: enough of a
/// line's own to tell which forms its reader expects.
const TRAD_ONLY: &str = "們個這說來時會對為國學東車馬長門開關見聽語話讀書寫電視機場氣條給還過進現點後問題經濟發樣麼歡謝愛無讓認識覺頭買賣錢號網頁區應該從邊裡體實際種論當師幫備專業類義務辦處總統選線雖興變親隻屬廣陽陰顏飯館醫藥鳥魚";
const SIMP_ONLY: &str = "们个这说来时会对为国学东车马长门开关见听语话读书写电视机场气条给还过进现点问题经济发样么欢谢爱无让认识觉头买卖钱号网页区应该从边体实际种论当师帮备专业类义务办处总统选线虽兴变亲属广阳阴颜饭馆医药鸟鱼";

/// [`fallbacks`] on an element whose text doesn't inherit the window's: tooltips, drag ghosts.
pub trait LangFonts: gpui::Styled + Sized {
    fn lang_fonts(mut self) -> Self {
        self.text_style().font_fallbacks = fallbacks();
        self
    }
}

impl<T: gpui::Styled> LangFonts for T {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
enum Han {
    Ja,
    Ko,
    Sc,
    Tc,
    Hk,
}

fn han(tag: &str) -> Option<Han> {
    let mut parts = tag.split(['-', '_']);
    let lang = parts.next()?.to_ascii_lowercase();
    let rest: Vec<&str> = parts.collect();
    let has = |x: &str| rest.iter().any(|p| p.eq_ignore_ascii_case(x));
    Some(match lang.as_str() {
        "ja" => Han::Ja,
        "ko" => Han::Ko,
        "zh" | "yue" if has("Hans") => Han::Sc, // i18n-exempt: script subtag
        "zh" | "yue" if has("HK") || has("MO") => Han::Hk,
        "zh" if has("Hant") || has("TW") => Han::Tc, // i18n-exempt: script subtag
        "yue" => Han::Hk,
        "zh" => Han::Sc,
        _ => return None,
    })
}

#[cfg(target_os = "macos")]
fn han_fonts(h: Han) -> &'static [&'static str] {
    match h {
        Han::Ja => &["Hiragino Sans", "Hiragino Kaku Gothic ProN"], // i18n-exempt: font family names
        Han::Ko => &["Apple SD Gothic Neo"], // i18n-exempt: font family names
        Han::Sc => &["PingFang SC"], // i18n-exempt: font family names
        Han::Tc => &["PingFang TC"], // i18n-exempt: font family names
        Han::Hk => &["PingFang HK", "PingFang TC"], // i18n-exempt: font family names
    }
}

#[cfg(target_os = "windows")]
fn han_fonts(h: Han) -> &'static [&'static str] {
    match h {
        Han::Ja => &["Yu Gothic UI", "Meiryo UI", "Meiryo", "MS UI Gothic"], // i18n-exempt: font family names
        Han::Ko => &["Malgun Gothic"], // i18n-exempt: font family names
        Han::Sc => &["Microsoft YaHei UI", "Microsoft YaHei"], // i18n-exempt: font family names
        Han::Tc | Han::Hk => &["Microsoft JhengHei UI", "Microsoft JhengHei"], // i18n-exempt: font family names
    }
}

/// The browser draws Han with whichever of these the machine has, whatever its system.
#[cfg(target_family = "wasm")]
fn han_fonts(h: Han) -> &'static [&'static str] {
    match h {
        Han::Ja => &["Hiragino Sans", "Yu Gothic UI", "Meiryo", "Noto Sans CJK JP", "Noto Sans JP"], // i18n-exempt: font family names
        Han::Ko => &["Apple SD Gothic Neo", "Malgun Gothic", "Noto Sans CJK KR", "Noto Sans KR"], // i18n-exempt: font family names
        Han::Sc => &["PingFang SC", "Microsoft YaHei UI", "Noto Sans CJK SC", "Noto Sans SC"], // i18n-exempt: font family names
        Han::Tc => &["PingFang TC", "Microsoft JhengHei UI", "Noto Sans CJK TC", "Noto Sans TC"], // i18n-exempt: font family names
        Han::Hk => &["PingFang HK", "Microsoft JhengHei UI", "Noto Sans CJK HK", "Noto Sans HK"], // i18n-exempt: font family names
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_family = "wasm")))]
fn han_fonts(h: Han) -> &'static [&'static str] {
    match h {
        Han::Ja => &["Noto Sans CJK JP", "Noto Sans JP", "Source Han Sans JP", "IPAGothic", "IPAexGothic", "VL Gothic", "TakaoGothic"], // i18n-exempt: font family names
        Han::Ko => &["Noto Sans CJK KR", "Noto Sans KR", "Source Han Sans KR", "NanumGothic", "UnDotum"], // i18n-exempt: font family names
        Han::Sc => &["Noto Sans CJK SC", "Noto Sans SC", "Source Han Sans SC", "WenQuanYi Micro Hei", "WenQuanYi Zen Hei"], // i18n-exempt: font family names
        Han::Tc => &["Noto Sans CJK TC", "Noto Sans TC", "Source Han Sans TC", "AR PL UMing TW"], // i18n-exempt: font family names
        Han::Hk => &["Noto Sans CJK HK", "Noto Sans HK", "Source Han Sans HC", "Noto Sans CJK TC", "AR PL UMing HK"], // i18n-exempt: font family names
    }
}

/// Where downloaded packs live, beside the device settings.
pub fn packs_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("languages")
}

pub fn pack_path(packs: &Path, tag: &str) -> PathBuf {
    packs.join(format!("{tag}.{PACK_EXT}"))
}

/// The saved language, after the packs downloaded to `packs` and any a translator points the
/// app at with `VECTOR_LANG_DIR` (a folder of language folders, as in
/// `crates/vector-i18n/locales`). `VECTOR_LANG` overrides. The system's locale and clock come
/// first: English's date order and the clock follow them.
pub fn init(packs: Option<PathBuf>) {
    // VECTOR_LOCALE stands in for the system's, as `en-US` or `en-GB:24`.
    let (locale, hour12) = match std::env::var("VECTOR_LOCALE") {
        Ok(v) => match v.split_once(':') {
            Some((tag, clock)) => (tag.to_string(), Some(clock == "12")),
            None => (v, None),
        },
        Err(_) => (sys_locale::get_locale().unwrap_or_default(), crate::clock::hour12()),
    };
    vector_i18n::set_system_locale(&locale, hour12);
    gpui::set_mirrored_icons(MIRRORED_ICONS);
    gpui::set_text_fallbacks(text_fallbacks);
    gpui::set_text_face(text_face);
    for e in packs.as_ref().and_then(|d| std::fs::read_dir(d).ok()).into_iter().flatten().flatten() {
        if e.path().extension().is_some_and(|x| x == PACK_EXT)
            && let Ok(bytes) = std::fs::read(e.path())
            && let Ok(p) = vector_i18n::Pack::from_bytes(&bytes)
            && p.tag != vector_i18n::BUILT_IN_US
        {
            crate::backend::langpacks::note_installed(&p.tag, &bytes);
            vector_i18n::install(p);
        }
    }
    let live = packs.is_some();
    crate::backend::langpacks::init(packs);
    if let Some(root) = std::env::var_os("VECTOR_LANG_DIR") {
        for e in std::fs::read_dir(&root).into_iter().flatten().flatten() {
            let tag = e.file_name().to_string_lossy().into_owned();
            if e.path().is_dir() && tag != vector_i18n::BUILT_IN && let Ok(p) = vector_i18n::Pack::from_dir(&tag, &e.path()) {
                vector_i18n::install(p);
            }
        }
    }
    if let Some(tag) = std::env::var("VECTOR_LANG").ok().or_else(|| device::get(KEY)) {
        vector_i18n::set_language(&tag);
    }
    // Fixture runs keep British English, whatever the machine's own.
    if live {
        adopt_english();
    }
    gpui::set_layout_rtl(vector_i18n::is_rtl());
    #[cfg(target_os = "android")]
    crate::android::send_strings();
}

/// Takes up a clock switched in the system's settings while Vector was away.
pub fn follow_clock(cx: &mut gpui::App) {
    if std::env::var_os("VECTOR_LOCALE").is_some() {
        return;
    }
    let read = cx.background_executor().spawn(async { crate::clock::hour12() });
    cx.spawn(async move |cx| {
        let hour12 = read.await;
        cx.update(|cx| {
            if vector_i18n::set_system_hour12(hour12) {
                cx.refresh_windows();
            }
        })
    })
    .detach();
}

/// English is never offered: a built-in variant the system reads is simply taken.
fn adopt_english() {
    if let Some(o) = first_launch().filter(|o| is_built_in(o.tag)) {
        offered(o.tag);
        device::set(KEY, o.tag);
        vector_i18n::set_language(o.tag);
    }
}

/// The browser's store answers only asynchronously, and the device settings open with it: the
/// downloaded packs and the saved language load once both are ready.
#[cfg(target_family = "wasm")]
pub async fn init_web(data_dir: &Path) {
    let packs = packs_dir(data_dir);
    for (name, _) in vector_core::webfiles::tree(&packs, false).await {
        if name.ends_with(PACK_EXT)
            && let Ok(bytes) = vector_core::webfiles::read(&packs.join(&name)).await
            && let Ok(p) = vector_i18n::Pack::from_bytes(&bytes)
            && p.tag != vector_i18n::BUILT_IN_US
        {
            crate::backend::langpacks::note_installed(&p.tag, &bytes);
            vector_i18n::install(p);
        }
    }
    crate::backend::langpacks::init_web(packs).await;
    let (locale, hour12) = crate::clock::browser();
    vector_i18n::set_system_locale(&locale, hour12);
    if let Some(tag) = device::get(KEY) {
        vector_i18n::set_language(&tag);
    }
    adopt_english();
    gpui::set_layout_rtl(vector_i18n::is_rtl());
}

/// Switches every window to `tag` at once and keeps it for next launch.
pub fn set(tag: &str, cx: &mut gpui::App) {
    vector_i18n::set_language(tag);
    gpui::set_layout_rtl(vector_i18n::is_rtl());
    device::set(KEY, vector_i18n::language());
    #[cfg(target_os = "android")]
    crate::android::send_strings();
    crate::tray::sync();
    #[cfg(target_os = "macos")]
    crate::menus::refresh(cx);
    cx.refresh_windows();
}

/// A pack just downloaded: listed at once, and in use at once when it is the language on screen
/// or `switch` asks for it.
pub fn install(pack: vector_i18n::Pack, switch: bool, cx: &mut gpui::App) {
    let tag = pack.tag.clone();
    vector_i18n::install(pack);
    if switch || vector_i18n::language() == tag {
        set(&tag, cx);
    } else {
        cx.refresh_windows();
    }
}

/// The system's languages in its order of preference, as tags (`de-DE` from `de_DE.UTF-8`).
pub(crate) fn system_tags() -> Vec<String> {
    let clean = |raw: &str| raw.split(['.', '@', ':']).next().unwrap_or("").replace('_', "-");
    match std::env::var("VECTOR_LOCALE") {
        Ok(v) => vec![clean(&v)],
        Err(_) => sys_locale::get_locales().map(|t| clean(&t)).filter(|t| !t.is_empty() && t != "C" && t != "POSIX").collect(),
    }
}

/// The repository's languages a first launch may switch to: most of it translated.
fn offerable() -> impl Iterator<Item = &'static vector_i18n::Offered> {
    const MIN_OFFERED: u32 = 60;
    vector_i18n::OFFERED.iter().filter(|o| o.coverage >= MIN_OFFERED)
}

/// The language a first launch sets itself up in: the first of the system's languages that
/// Vector reads in, built in or downloadable. None once anything was chosen or offered, or when
/// the system reads British English.
pub fn first_launch() -> Option<&'static vector_i18n::Offered> {
    if device::get(KEY).is_some() || device::get(OFFERED_KEY).is_some() || std::env::var_os("VECTOR_LANG").is_some() {
        return None;
    }
    let have: Vec<&'static vector_i18n::Offered> = offerable().collect();
    let tags: Vec<&str> = have.iter().map(|o| o.tag).chain([vector_i18n::BUILT_IN]).collect();
    for want in system_tags() {
        if let Some(i) = nearest(&want, &tags) {
            return have.get(i).copied();
        }
    }
    None
}

/// What the welcome screen still offers when the first launch's setup couldn't finish.
pub fn offer() -> Option<&'static vector_i18n::Offered> {
    first_launch().filter(|o| !is_english(o.tag))
}

/// Whether `tag` ships inside the binary, so switching to it downloads nothing.
pub fn is_built_in(tag: &str) -> bool {
    tag == vector_i18n::BUILT_IN_US
}

/// Whether `tag` is English, which reads well enough before its pack arrives to skip the setup
/// page.
pub fn is_english(tag: &str) -> bool {
    subtags(tag).0 == "en"
}

/// `(language, script, region)`, lowercased, with a Chinese script read from its region.
fn subtags(tag: &str) -> (String, String, String) {
    let mut parts = tag.split(['-', '_']);
    let mut lang = parts.next().unwrap_or("").to_ascii_lowercase();
    // Retired and macro codes that systems still report.
    lang = match lang.as_str() {
        "no" => "nb",
        "iw" => "he",
        "in" => "id",
        "ji" => "yi",
        "tl" => "fil",
        l => l,
    }
    .to_string();
    let (mut script, mut region) = (String::new(), String::new());
    for p in parts {
        let alpha = p.bytes().all(|b| b.is_ascii_alphabetic());
        if p.len() == 4 && alpha && script.is_empty() && region.is_empty() {
            script = p.to_ascii_lowercase();
        } else if region.is_empty() && ((p.len() == 2 && alpha) || (p.len() == 3 && p.bytes().all(|b| b.is_ascii_digit()))) {
            region = p.to_ascii_lowercase();
        }
    }
    if script.is_empty() && (lang == "zh" || lang == "yue") {
        script = match han(tag) {
            Some(Han::Tc | Han::Hk) => "hant",
            _ => "hans",
        }
        .into();
    }
    (lang, script, region)
}

/// The region whose usage a tag's region follows when there's no pack for its own: the one a
/// bare language means, or for a region that writes like another, that one (Angola's Portuguese
/// is Portugal's, Australia's English Britain's, Mexico's Spanish Latin America's).
fn kin_region(lang: &str, region: &str) -> &'static str {
    match (lang, region) {
        ("pt", "" | "br") => "br",
        ("pt", _) => "pt",
        ("en", "" | "us" | "pr" | "um" | "as" | "gu" | "vi" | "mp") => "us",
        ("en", _) => "gb",
        ("es", "" | "es" | "gq") => "es",
        ("es", _) => "419",
        ("zh", "") => "cn",
        ("fr", "") => "fr",
        ("de", "") => "de",
        ("ar", "") => "eg",
        _ => "",
    }
}

/// The index in `have` of the tag nearest `want`: the same language and never another script
/// (a reader of one Chinese script isn't handed the other), then the same region, then its kin
/// region, then the plain language, then any region.
fn nearest(want: &str, have: &[&str]) -> Option<usize> {
    if let Some(i) = have.iter().position(|h| h.eq_ignore_ascii_case(want)) {
        return Some(i);
    }
    let (lang, script, region) = subtags(want);
    if lang.is_empty() {
        return None;
    }
    let kin = kin_region(&lang, &region);
    have.iter()
        .enumerate()
        .filter_map(|(i, h)| {
            let (l, s, r) = subtags(h);
            if l != lang || (!script.is_empty() && !s.is_empty() && s != script) {
                return None;
            }
            let score = if !region.is_empty() && r == region {
                4
            } else if !r.is_empty() && r == kin {
                3
            } else if r.is_empty() {
                2
            } else {
                1
            };
            // Serbian has a pack in each script, and only the Latin one names its own.
            Some((score, s == script, std::cmp::Reverse(i), i))
        })
        .max()
        .map(|(.., i)| i)
}

/// The offer was taken or turned down: it isn't made again.
pub fn offered(tag: &str) {
    device::set(OFFERED_KEY, tag);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_picks_its_own_han_forms() {
        let none = || None;
        let ja = || Some(Han::Ja);
        let sc = || Some(Han::Sc);
        let hk = || Some(Han::Hk);
        assert_eq!(text_han("hello", none, none), None);
        assert_eq!(text_han("Привет, café", none, none), None);
        assert_eq!(text_han("→ ✓ “quoted” €5", none, none), None);
        assert_eq!(text_han("東京でカフェに行きました", none, none), Some(Han::Ja));
        assert_eq!(text_han("東京でカフェ", sc, sc), Some(Han::Ja));
        assert_eq!(text_han("ｶﾌｪ", none, none), Some(Han::Ja));
        assert_eq!(text_han("안녕하세요 大韓民國", none, none), Some(Han::Ko));
        assert_eq!(text_han("我们今天去学校", none, none), Some(Han::Sc));
        assert_eq!(text_han("我們今天去學校", none, none), Some(Han::Tc));
        assert_eq!(text_han("今天天气很好", ja, none), Some(Han::Ja));
        assert_eq!(text_han("了解", none, ja), Some(Han::Ja));
        assert_eq!(text_han("了解", none, none), Some(Han::Sc));
        assert_eq!(text_han("我們今天去學校", sc, none), Some(Han::Tc));
        assert_eq!(text_han("我們今天去學校", hk, none), Some(Han::Hk));
        assert_eq!(text_han("我们今天去学校", hk, none), Some(Han::Sc));
        assert_eq!(text_han("今天", hk, none), Some(Han::Hk));
        assert_eq!(text_han("OK。", none, none), Some(Han::Sc));
        assert_eq!(text_han("𠮷野家", ja, none), Some(Han::Ja));
    }

    #[test]
    fn a_system_language_finds_its_nearest_pack() {
        let have = ["de", "es", "es-419", "pt-BR", "pt-PT", "zh-Hans", "zh-Hant", "en-US", "en-GB", "nb"];
        let pick = |want: &str| nearest(want, &have).map(|i| have[i]);
        assert_eq!(pick("de-AT"), Some("de"));
        assert_eq!(pick("de_DE"), Some("de"));
        assert_eq!(pick("pt-BR"), Some("pt-BR"));
        assert_eq!(pick("pt-PT"), Some("pt-PT"));
        assert_eq!(pick("pt"), Some("pt-BR"));
        assert_eq!(pick("pt-AO"), Some("pt-PT"));
        assert_eq!(pick("es-MX"), Some("es-419"));
        assert_eq!(pick("es-ES"), Some("es"));
        assert_eq!(pick("zh-CN"), Some("zh-Hans"));
        assert_eq!(pick("zh-Hans-CN"), Some("zh-Hans"));
        assert_eq!(pick("zh-TW"), Some("zh-Hant"));
        assert_eq!(pick("zh-HK"), Some("zh-Hant"));
        assert_eq!(pick("zh"), Some("zh-Hans"));
        assert_eq!(pick("en-AU"), Some("en-GB"));
        assert_eq!(pick("en-CA"), Some("en-GB"));
        assert_eq!(pick("en"), Some("en-US"));
        assert_eq!(pick("en-US"), Some("en-US"));
        assert_eq!(pick("no-NO"), Some("nb"));
        assert_eq!(pick("sv-SE"), None);
        assert_eq!(pick(""), None);
        assert_eq!(nearest("zh-TW", &["zh-Hans", "en-GB"]), None, "never the other Chinese script");
        assert_eq!(nearest("es-AR", &["es-ES"]), Some(0), "any region over none");
        let sr = ["sr", "sr-Latn"];
        assert_eq!(nearest("sr-Latn-RS", &sr), Some(1));
        assert_eq!(nearest("sr-Cyrl-RS", &sr), Some(0));
        assert_eq!(nearest("sr-RS", &sr), Some(0));
        assert_eq!(nearest("sr-RS", &["sr-Latn", "sr"]), Some(1));
    }

    #[test]
    fn han_forms_follow_the_tag() {
        assert_eq!(han("ja"), Some(Han::Ja));
        assert_eq!(han("ja-JP"), Some(Han::Ja));
        assert_eq!(han("ko_KR"), Some(Han::Ko));
        assert_eq!(han("zh"), Some(Han::Sc));
        assert_eq!(han("zh-Hans"), Some(Han::Sc));
        assert_eq!(han("zh-CN"), Some(Han::Sc));
        assert_eq!(han("zh-Hant"), Some(Han::Tc));
        assert_eq!(han("zh-TW"), Some(Han::Tc));
        assert_eq!(han("zh-Hant-HK"), Some(Han::Hk));
        assert_eq!(han("zh-HK"), Some(Han::Hk));
        assert_eq!(han("zh-Hans-HK"), Some(Han::Sc));
        assert_eq!(han("yue"), Some(Han::Hk));
        assert_eq!(han("en-GB"), None);
        assert_eq!(han("pt-BR"), None);
        assert_eq!(han(""), None);
    }
}
