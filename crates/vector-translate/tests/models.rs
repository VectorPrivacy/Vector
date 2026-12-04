//! Checks against real models, which aren't in the repository. Each test skips unless its
//! environment variable names them:
//!
//! - `VECTOR_LID_MODEL`: fastText's `lid.176.ftz`. Predictions must match the C++ library's,
//!   recorded in `lid_oracle.json` by the Python bindings, and short messages
//!   (`greetings.tsv`) must be told with their writer's usual language (`writers.tsv`).
//!   Lines reported told wrongly (`reported.tsv`) must stay told right.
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
    let (mut alone, mut leaned, mut total) = (0, 0, 0);
    for (lang, text) in tsv(include_str!("greetings.tsv")) {
        let got = detect(&id, text, None, None);
        // A weak guess never names a language without models: "Bom dia" isn't Malagasy.
        assert!(!matches!(got, Detected::Unsupported(_)), "{text}: {got:?}");
        alone += matches!(&got, Detected::Lang(l, _) if l == lang) as u32;
        total += 1;
        let Some(p) = of(lang) else { continue };
        let got = detect(&id, text, Some(&p), None);
        assert!(matches!(&got, Detected::Lang(l, _) if l == lang), "{text} from a {lang} writer: {got:?}");
        leaned += 1;
    }
    assert!(alone * 10 >= total * 7, "{alone} of {total} told alone");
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
        if how == "auto" && readers_own(&id, text, "en") {
            assert_eq!(want, "en", "{text}: left as the reader's own");
            continue;
        }
        let theirs: Vec<&str> = writers.iter().filter(|(l, _)| *l == writer).map(|(_, t)| *t).collect();
        let p = prior(&id, theirs.iter().copied());
        let reader = (how == "asked").then_some("en");
        let got = detect_for(&id, text, p.as_deref(), writes_traditional(theirs.iter().copied()), reader, &known);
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
    assert!(matches!(ask("Hello there, how are you doing today?", "en"), Outcome::Same(l) if l == "en"));
    assert!(matches!(ask("Bonjour, comment ça va aujourd'hui ?", "en"), Outcome::Missing { from: Some(f), .. } if f == "fr"));
}
