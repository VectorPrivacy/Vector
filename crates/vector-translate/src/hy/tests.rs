use super::*;

#[test]
fn prompts_follow_tencents_templates() {
    assert!(prompt("en", "pt", "hi").unwrap().starts_with("Translate the following English text into Portuguese."));
    assert!(prompt("zh-Hans", "en", "你好").unwrap().starts_with("将以下中文文本翻译为英语"));
    assert!(prompt("en", "zh-Hant", "hi").unwrap().starts_with("将以下英语文本翻译为繁体中文"));
    assert!(prompt("en", "xx", "hi").is_none());
    assert_eq!(LANGUAGES.len(), 102);
}

/// Needs the model: `HY_MODEL=/path/Hy-MT3-1.8B-Q4_0.gguf cargo test --release --features hy -- --ignored`.
#[test]
#[ignore]
fn translates_with_the_real_model() {
    let Ok(path) = std::env::var("HY_MODEL") else { return };
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let mut hy = Hy::load(Path::new(&path), Device::Cpu { threads }).unwrap();
    let (out, t) = hy.translate("en", "pt", "Good morning, how are you today?").unwrap();
    eprintln!("{out:?} {t:?}");
    assert!(out.to_lowercase().contains("bom dia"));
    eprintln!("calibrate {:.1} tok/s", hy.calibrate().unwrap());
}

/// Needs the model, as above: newest first, with links passed through untouched.
#[test]
#[ignore]
fn the_service_translates_newest_first() {
    let Ok(path) = std::env::var("HY_MODEL") else { return };
    let svc = service::Service::default();
    svc.configure(Some(service::Config { path: path.into(), device: Device::Cpu { threads: 4 } }));
    let (tx, rx) = std::sync::mpsc::channel();
    for (i, text) in ["Good night!", "See https://vectorapp.io for more, friend."].into_iter().enumerate() {
        let tx = tx.clone();
        svc.submit("en".into(), "de".into(), text.into(), Box::new(move |r| tx.send((i, r)).unwrap()));
    }
    let (a, b) = (rx.recv().unwrap(), rx.recv().unwrap());
    eprintln!("{a:?} {b:?}");
    assert_eq!(a.0, 1, "the newest went first");
    assert!(a.1.unwrap().contains("https://vectorapp.io"));
    svc.configure(None);
    assert!(!svc.active());
}
