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

/// Needs the model, as above: how long a load takes once its file is in the page cache, and
/// the memory the process holds after it.
#[test]
#[ignore]
fn reloads_quickly() {
    let Ok(path) = std::env::var("HY_MODEL") else { return };
    // Linux: resident pages. macOS: the physical footprint Activity Monitor shows.
    let rss = || -> String {
        if let Some(p) = std::fs::read_to_string("/proc/self/statm").ok().and_then(|s| s.split_whitespace().nth(1)?.parse::<u64>().ok()) {
            return format!("{} MB", p * 4096 >> 20);
        }
        let out = std::process::Command::new("vmmap").args(["--summary", &std::process::id().to_string()]).output();
        out.ok()
            .and_then(|o| String::from_utf8_lossy(&o.stdout).lines().find(|l| l.starts_with("Physical footprint:")).map(|l| l.trim_start_matches("Physical footprint:").trim().to_string()))
            .unwrap_or_default()
    };
    let device = if std::env::var_os("HY_GPU").is_some() { Device::Gpu } else { Device::Cpu { threads: 4 } };
    for round in 0..3 {
        let t = std::time::Instant::now();
        let mut hy = Hy::load(Path::new(&path), device).unwrap();
        let load = t.elapsed();
        let (out, took) = hy.translate("en", "de", "Good night!").unwrap();
        eprintln!("round {round}: load {load:?}, first translation {took:?} ({out}), memory {}", rss());
    }
}
