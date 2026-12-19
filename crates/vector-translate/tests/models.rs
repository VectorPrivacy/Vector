//! Checks against real models, which aren't in the repository. Each test skips unless its
//! environment variable names them:
//!
//! - `VECTOR_LID_MODEL`: fastText's `lid.176.ftz`. Predictions must match the C++ library's,
//!   recorded in `lid_oracle.json` by the Python bindings, and short messages
//!   (`greetings.tsv`) must be told with their writer's usual language (`writers.tsv`).
//!   Lines reported told wrongly (`reported.tsv`) must stay told right, and the chat corpus
//!   (`chat.tsv`) must keep its accuracy.
//! - `VECTOR_TRANSLATE_STORE`: a store root holding `de-en`, `en-ja` and the identifier.

use vector_translate::{Detected, Outcome, Translator, catalog, detect, detect_for, lid::Identifier, prior, readers_own, store::Store, writes_traditional};

#[test]
fn language_id_matches_fasttext() {
    let Some(path) = std::env::var_os("VECTOR_LID_MODEL") else { return };
    let id = Identifier::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!(id.labels().len(), 176);
    // VECTOR_LID_ORACLE: a larger set in the same shape, made the same way.
    let raw = match std::env::var_os("VECTOR_LID_ORACLE") {
        Some(p) => std::fs::read_to_string(p).unwrap(),
        None => include_str!("lid_oracle.json").to_string(),
    };
    let cases: Vec<serde_json::Value> = serde_json::from_str(&raw).unwrap();
    for c in &cases {
        let text = c["text"].as_str().unwrap().replace('\n', " ");
        let got = id.predict(&text, 3);
        let want = c["top"].as_array().unwrap();
        assert_eq!(got.len(), want.len(), "{text}");
        for (g, w) in got.iter().zip(want) {
            assert_eq!(g.lang, w[0].as_str().unwrap(), "{text}");
            let p = w[1].as_f64().unwrap() as f32;
            assert!((g.p - p).abs() < 1e-4, "{text}: {} vs {p}", g.p);
        }
    }
}

fn tsv(text: &str) -> Vec<(&str, &str)> {
    text.lines().filter(|l| !l.starts_with('#')).map(|l| l.split_once('\t').unwrap()).collect()
}

#[test]
fn short_messages_lean_on_their_writer() {
    let Some(path) = std::env::var_os("VECTOR_LID_MODEL") else { return };
    let id = Identifier::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let writers = tsv(include_str!("writers.tsv"));
    let of = |lang: &str| {
        let base = if lang.starts_with("zh") { "zh" } else { lang };
        prior(&id, writers.iter().filter(|(l, _)| *l == base).map(|(_, t)| *t))
    };
    let (mut alone, mut wrong, mut leaned, mut total) = (0, 0, 0, 0);
    for (lang, text) in tsv(include_str!("greetings.tsv")) {
        let got = detect(&id, text, None, None);
        // A weak guess never names a language without models: "Bom dia" isn't Malagasy.
        assert!(!matches!(got, Detected::Unsupported(_)), "{text}: {got:?}");
        alone += matches!(&got, Detected::Lang(l, _) if l == lang) as u32;
        wrong += matches!(&got, Detected::Lang(l, _) if l != lang) as u32;
        total += 1;
        let Some(p) = of(lang) else { continue };
        let got = detect(&id, text, Some(&p), None);
        assert!(matches!(&got, Detected::Lang(l, _) if l == lang), "{text} from a {lang} writer: {got:?}");
        leaned += 1;
    }
    // Alone, a greeting may go untold, but is rarely told wrong.
    assert!(alone * 10 >= total * 6, "{alone} of {total} told alone");
    assert!(wrong * 10 <= total, "{wrong} of {total} told wrong alone");
    assert!(leaned >= 40, "only {leaned} checked against a writer");
    // A clear sentence keeps its language whatever its writer usually writes.
    let pt = of("pt").unwrap();
    for (lang, text) in [("en", "I'm not playing for a while, I need to finish my work first."), ("de", "Ich komme morgen früh vorbei.")] {
        assert!(matches!(detect(&id, text, Some(&pt), Some("en")), Detected::Lang(l, _) if l == lang), "{text}");
    }
    // Someone who mostly writes English to an English reader: what they ask to translate isn't
    // English unless it plainly reads so.
    let mostly_en = prior(&id, writers.iter().filter(|(l, _)| *l == "en").chain(writers.iter().filter(|(l, _)| *l == "pt").take(1)).map(|(_, t)| *t)).unwrap();
    for (lang, text) in [("pt", "Bom dia"), ("pt", "Pesquisa oq significa tocar"), ("pt", "Acordei passando mal dnv"), ("en", "Thanks a lot, see you later")] {
        let got = detect(&id, text, Some(&mostly_en), Some("en"));
        assert!(matches!(&got, Detected::Lang(l, _) if l == lang), "{text} from a mostly English writer: {got:?}");
    }
}

/// Japanese mixing kana and kanji, neither a majority alone, is named surely enough to be offered.
#[test]
fn mixed_kana_and_kanji_is_surely_japanese() {
    let Some(path) = std::env::var_os("VECTOR_LID_MODEL") else { return };
    let id = Identifier::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let known = |l: &str| catalog::known(l);
    for text in ["🐈‍⬛身内用コミュニティ制作中", "今日は東京で会議", "新しいゲーム作成中"] {
        let got = detect_for(&id, text, None, false, None, &known);
        assert!(matches!(&got, Detected::Lang(l, p) if l == "ja" && *p >= 0.9), "{text}: {got:?}");
    }
}

/// Every misdetection someone reported, kept so it stays fixed.
#[test]
fn reported_lines_stay_told_right() {
    let Some(path) = std::env::var_os("VECTOR_LID_MODEL") else { return };
    let id = Identifier::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let writers = tsv(include_str!("writers.tsv"));
    let known = |l: &str| catalog::known(l);
    for line in include_str!("reported.tsv").lines().filter(|l| !l.starts_with('#')) {
        let mut f = line.split('\t');
        let (want, writer, how, text) = (f.next().unwrap(), f.next().unwrap(), f.next().unwrap(), f.next().unwrap());
        let theirs: Vec<&str> = writers.iter().filter(|(l, _)| *l == writer).map(|(_, t)| *t).collect();
        let p = prior(&id, theirs.iter().copied());
        if how == "auto" && readers_own(&id, text, "en", p.as_deref()) {
            assert_eq!(want, "en", "{text}: left as the reader's own");
            continue;
        }
        let reader = (how == "asked").then_some("en");
        let got = detect_for(&id, text, p.as_deref(), writes_traditional(theirs.iter().copied()), reader, &known);
        // Auto Translate leaves what it can't tell as written, as it does the reader's own.
        if how == "auto" && want == "en" && got == Detected::Unknown {
            continue;
        }
        assert!(matches!(&got, Detected::Lang(l, _) if l == want), "{text} from a {writer} writer: {got:?}");
    }
}

#[test]
fn translates_directly_and_through_english() {
    let Some(root) = std::env::var_os("VECTOR_TRANSLATE_STORE") else { return };
    let store = Store::new(root);
    for d in ["de-en", "en-ja"] {
        let d = catalog::DIRECTIONS.iter().find(|x| x.id() == d).unwrap();
        assert!(store.installed(d), "{} not installed", d.id());
    }
    eprintln!("kernel: {}", vector_translate::kernel());
    let t = Translator::spawn(store, false);
    let ask = |text: &str, to: &str| {
        let (tx, rx) = std::sync::mpsc::channel();
        t.translate(text.into(), Default::default(), true, None, to.into(), Box::new(move |o| tx.send(o).unwrap()));
        rx.recv().unwrap()
    };
    match ask("Ich habe heute keine Zeit, aber morgen gerne. Schau mal: https://example.com/a", "en") {
        Outcome::Done { text, from, .. } => {
            assert_eq!(from, "de");
            assert!(text.contains("tomorrow") && text.ends_with("https://example.com/a"), "{text}");
        }
        o => panic!("{o:?}"),
    }
    match ask("Ich komme morgen.", "ja") {
        Outcome::Done { text, .. } => assert!(text.contains('明'), "{text}"),
        o => panic!("{o:?}"),
    }
    let from_de = |text: &str| {
        let (tx, rx) = std::sync::mpsc::channel();
        t.translate(text.into(), Default::default(), true, Some("de".into()), "en".into(), Box::new(move |o| tx.send(o).unwrap()));
        rx.recv().unwrap()
    };
    // An abbreviation the model doesn't know comes back as it was: that's no translation.
    assert!(matches!(from_de("hdf"), Outcome::NoTranslation(l) if l == "de"), "{:?}", from_de("hdf"));
    match from_de("hdl") {
        Outcome::Done { text, .. } => assert!(text.to_lowercase().contains("love"), "{text}"),
        o => panic!("{o:?}"),
    }
    match from_de("gute nacht") {
        Outcome::Done { text, .. } => assert!(text.to_lowercase().contains("good night"), "{text}"),
        o => panic!("{o:?}"),
    }
    match from_de("Das ist toll ^_^") {
        Outcome::Done { text, .. } => assert!(text.ends_with(" ^_^"), "{text}"),
        o => panic!("{o:?}"),
    }
    assert!(matches!(ask("Hello there, how are you doing today?", "en"), Outcome::Same(l) if l == "en"));
    assert!(matches!(ask("Bonjour, comment ça va aujourd'hui ?", "en"), Outcome::Missing { from: Some(f), .. } if f == "fr"));
}

/// The chat corpus: told with each writer's other messages, as asked and as Auto Translate reads
/// them, nearly all lines are right and almost none wrong.
#[test]
fn chat_lines_hold_their_marks() {
    let Some(path) = std::env::var_os("VECTOR_LID_MODEL") else { return };
    let id = Identifier::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let lines: Vec<(&str, &str, String)> = include_str!("chat.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| {
            let mut f = l.splitn(3, '\t');
            (f.next().unwrap(), f.next().unwrap(), f.next().unwrap().replace("\\n", "\n"))
        })
        .collect();
    let known = |l: &str| catalog::known(l);
    let (mut asked, mut auto, mut wrong, mut total) = (0, 0, 0, 0);
    for (lang, class, text) in lines.iter().filter(|(l, c, _)| *l != "-" && *c != "sent") {
        let theirs: Vec<&str> = lines.iter().filter(|(l, c, t)| l == lang && *c == "sent" && t != text).map(|(_, _, t)| t.as_str()).collect();
        let p = prior(&id, theirs.iter().copied());
        let hant = writes_traditional(theirs.iter().copied());
        let got = detect_for(&id, text, p.as_deref(), hant, Some("en"), &known);
        let right = |d: &Detected| matches!(d, Detected::Lang(l, _) if l == lang);
        asked += (right(&got) || (*lang == "en" && got == Detected::Unknown)) as u32;
        wrong += matches!(&got, Detected::Lang(l, _) if l != lang && *lang != "en") as u32;
        let left = readers_own(&id, text, "en", p.as_deref());
        let got = if left { Detected::Lang("en".into(), 1.) } else { detect_for(&id, text, p.as_deref(), hant, None, &known) };
        auto += (right(&got) || (*lang == "en" && got == Detected::Unknown) || (*class == "lookW" && left)) as u32;
        total += 1;
    }
    assert!(asked * 100 >= total * 93, "asked: {asked} of {total}");
    assert!(auto * 100 >= total * 92, "auto: {auto} of {total}");
    assert!(wrong * 1000 <= total * 25, "told wrong: {wrong} of {total}");
}
