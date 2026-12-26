//! Stress run over a corpus of short chat lines: detection in every mode the app uses, then each
//! engine, with each line's outcome written as JSON for scoring.
//!
//! `stress detect <corpus> <lid.176.ftz> <out.jsonl>`
//! `stress translate <corpus> <store> <firefox|hy|app> <out.jsonl> [limit]`
//!
//! Corpus lines are `lang|class|text`, `\n` for a newline; `#` starts a comment. A writer's
//! history for the prior is that language's `sent` and `tatoeba` lines, up to eight.

use std::collections::HashMap;
use std::io::Write as _;
use std::time::Instant;

use serde_json::json;
use vector_translate::{Detected, Outcome, Translator, catalog, detect_for, lid::Identifier, prior, readers_own, store::Store, writes_traditional};

struct Line {
    lang: String,
    class: String,
    text: String,
}

fn corpus(path: &str) -> Vec<Line> {
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| {
            let mut f = l.splitn(3, '|');
            let (lang, class, text) = (f.next().unwrap(), f.next().unwrap(), f.next().unwrap());
            Line { lang: lang.into(), class: class.into(), text: text.replace("\\n", "\n") }
        })
        .collect()
}

fn histories(lines: &[Line]) -> HashMap<String, Vec<String>> {
    let mut h: HashMap<String, Vec<String>> = HashMap::new();
    for l in lines.iter().filter(|l| l.class == "sent") {
        h.entry(l.lang.clone()).or_default().push(l.text.clone());
    }
    for l in lines.iter().filter(|l| l.class == "hist") {
        h.entry(l.lang.clone()).or_default().push(l.text.clone());
    }
    h
}

fn show(d: &Detected) -> String {
    match d {
        Detected::Lang(l, p) => format!("{l}:{p:.2}"),
        Detected::Unknown => "?".into(),
        Detected::Unsupported(l) => format!("!{l}"),
    }
}

fn detect(args: &[String]) {
    let lines = corpus(&args[0]);
    let id = Identifier::from_bytes(&std::fs::read(&args[1]).unwrap()).unwrap();
    let mut out = std::io::BufWriter::new(std::fs::File::create(&args[2]).unwrap());
    let hist = histories(&lines);
    let known = |l: &str| catalog::known(l);
    let t0 = Instant::now();
    for l in lines.iter().filter(|l| l.class != "hist") {
        // `en@pt`: an English line from someone who writes Portuguese.
        let (gold, who) = l.lang.split_once('@').unwrap_or((&l.lang, &l.lang));
        let base = if who.starts_with("zh") { "zh" } else { who };
        let own: Vec<&str> = hist
            .iter()
            .filter(|(k, _)| k.as_str() == who || (base == "zh" && k.starts_with("zh") && (who == "zh" || k.as_str() == who)))
            .flat_map(|(_, v)| v.iter().map(String::as_str))
            .filter(|t| *t != l.text)
            .collect();
        let p = prior(&id, own.iter().copied());
        let hant = writes_traditional(own.iter().copied());
        let alone = detect_for(&id, &l.text, None, false, Some("en"), &known);
        let leaned = detect_for(&id, &l.text, p.as_deref(), hant, Some("en"), &known);
        let auto = if readers_own(&id, &l.text, "en", p.as_deref()) { "=en".to_string() } else { show(&detect_for(&id, &l.text, p.as_deref(), hant, None, &known)) };
        // A Portuguese reader: whatever isn't Portuguese must not be read as it.
        let pt_reader = detect_for(&id, &l.text, None, false, Some("pt"), &known);
        let top = id.predict(&l.text.replace('\n', " "), 1).first().map(|p| format!("{}:{:.2}", p.lang, p.p)).unwrap_or_default();
        writeln!(
            out,
            "{}",
            json!({"lang": gold, "class": l.class, "text": l.text, "alone": show(&alone), "prior": show(&leaned), "auto": auto, "pt_reader": show(&pt_reader), "raw": top})
        )
        .unwrap();
    }
    eprintln!("{} lines in {:.1}s", lines.len(), t0.elapsed().as_secs_f64());
}

fn translate(args: &[String]) {
    let lines = corpus(&args[0]);
    let store = Store::new(&args[1]);
    let mode = args[2].as_str();
    let mut out = std::io::BufWriter::new(std::fs::File::create(&args[3]).unwrap());
    let limit: usize = args.get(4).map_or(usize::MAX, |s| s.parse().unwrap());
    let to = std::env::var("STRESS_TO").unwrap_or_else(|_| "en".into());
    let t = Translator::spawn(store.clone(), false);
    #[cfg(feature = "hy")]
    if mode != "firefox" {
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
        t.set_hy(Some(vector_translate::hy::service::Config { path: Some(store.hy_path()), device: vector_translate::hy::Device::Cpu { threads }, best: None }));
        t.set_prefer_hy(true);
    }
    let hist = histories(&lines);
    let mut n = 0;
    for l in lines.iter().filter(|l| l.lang != "-" && l.lang != to && l.class != "tatoeba" && l.class != "hist") {
        if n >= limit {
            break;
        }
        n += 1;
        let from = (mode != "app").then(|| l.lang.clone());
        let writer: vector_translate::Writer = std::sync::Arc::new(if mode == "app" { hist.get(&l.lang).cloned().unwrap_or_default() } else { vec![] });
        let (tx, rx) = std::sync::mpsc::channel();
        let start = Instant::now();
        t.translate(l.text.clone(), writer, true, from, to.clone(), Box::new(move |o| tx.send(o).unwrap()));
        let o = rx.recv_timeout(std::time::Duration::from_secs(120));
        let ms = start.elapsed().as_secs_f64() * 1e3;
        let (kind, text, from, engine) = match o {
            Ok(Outcome::Done { text, from, engine }) => ("done", text, from, format!("{engine:?}")),
            Ok(Outcome::Same(l)) => ("same", String::new(), l, String::new()),
            Ok(Outcome::Unknown) => ("unknown", String::new(), String::new(), String::new()),
            Ok(Outcome::Unsupported(l)) => ("unsupported", String::new(), l, String::new()),
            Ok(Outcome::Missing { from, .. }) => ("missing", String::new(), from.unwrap_or_default(), String::new()),
            Ok(Outcome::NoRoom) => ("no-room", String::new(), String::new(), String::new()),
            Ok(Outcome::Failed(e)) => ("failed", e, String::new(), String::new()),
            Ok(Outcome::NoTranslation(l)) => ("none", String::new(), l, String::new()),
            Err(_) => ("timeout", String::new(), String::new(), String::new()),
        };
        writeln!(out, "{}", json!({"lang": l.lang, "class": l.class, "text": l.text, "kind": kind, "out": text, "from": from, "engine": engine, "ms": ms})).unwrap();
        out.flush().unwrap();
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("detect") => detect(&args[1..]),
        Some("translate") => translate(&args[1..]),
        _ => eprintln!("stress detect <corpus> <lid> <out> | stress translate <corpus> <store> <firefox|hy|app> <out> [limit]"),
    }
}
