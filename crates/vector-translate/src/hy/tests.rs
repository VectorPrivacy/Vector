use super::*;

#[test]
fn prompts_follow_tencents_templates() {
    assert!(prompt("en", "pt", "hi").unwrap().starts_with("Translate the following English text into Portuguese."));
    assert!(prompt("zh-Hans", "en", "你好").unwrap().starts_with("将以下中文文本翻译为英语"));
    assert!(prompt("en", "zh-Hant", "hi").unwrap().starts_with("将以下英语文本翻译为繁体中文"));
    assert!(prompt("en", "xx", "hi").is_none());
    assert!(super::worded("ja", "en", "hi", true).unwrap().starts_with("将以下日语文本翻译为英语"));
    assert_eq!(LANGUAGES.len(), 102);
}

#[test]
fn kazakh_and_mongolian_are_cyrillic_unless_named_otherwise() {
    assert!(prompt("kk", "en", "сәлем").unwrap().starts_with("Translate the following Cyrillic Kazakh text"));
    assert!(prompt("en", "mn", "hi").unwrap().contains("into Cyrillic Mongolian"));
    assert!(prompt("en", "kk-Arab", "hi").unwrap().contains("into Arabic Kazakh"));
    assert!(prompt("en", "mn-Mong", "hi").unwrap().contains("into Traditional Mongolian"));
    for l in languages() {
        assert!(code(l).is_some(), "{l}");
    }
    assert!(!crate::untranslated("مرحبا بكم", "سالەم", "kk-Arab"));
}

#[test]
fn a_computers_processor_is_held_to_less_than_a_graphics_card() {
    let (gpu, cpu) = (Device::Gpu, Device::Cpu { threads: 4 });
    assert_eq!(Fit::of(30., gpu, false), Fit::Recommended);
    assert_eq!(Fit::of(29.9, gpu, false), Fit::Slower);
    assert_eq!(Fit::of(20., cpu, false), Fit::Recommended);
    assert_eq!(Fit::of(19.9, cpu, false), Fit::Slower);
    assert_eq!(Fit::of(29.9, cpu, true), Fit::Slower);
    assert_eq!(Fit::of(8., cpu, false), Fit::Slower);
    assert_eq!(Fit::of(7.9, cpu, false), Fit::No);
}

#[test]
fn phones_never_fetch_it_unasked() {
    assert!(!worth_fetching(64 * 1024, true));
    assert!(!worth_fetching(4 * 1024, false));
}

#[test]
fn it_runs_exactly_where_a_device_is_offered() {
    for memory in [4, 6, 7, 8, 64] {
        for phone in [false, true] {
            assert_eq!(runs(memory * 1024, phone), !devices(memory * 1024, phone).is_empty());
        }
    }
}

/// Needs the model: `HY_MODEL=/path/Hy-MT3-1.8B-Q4_0.gguf cargo test --release --features hy -- --ignored`.
#[test]
#[ignore]
fn translates_with_the_real_model() {
    let Ok(path) = std::env::var("HY_MODEL") else { return };
    let threads = super::cpu_threads(false);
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
    svc.configure(Some(service::Config { path: Some(path.into()), device: Device::Cpu { threads: 4 }, best: None }));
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

/// What a GPU backend leaves in memory once freed. Needs a Mac's GPU.
#[cfg(target_os = "macos")]
#[test]
#[ignore]
fn a_freed_gpu_backend_leaves_no_shaders_behind() {
    use whisper_rs_sys as g;
    #[repr(C)]
    #[derive(Default)]
    struct Stats(u32, usize, usize, usize);
    unsafe extern "C" {
        fn malloc_zone_statistics(zone: *mut std::ffi::c_void, stats: *mut Stats);
    }
    let held = || {
        let mut s = Stats::default();
        unsafe { malloc_zone_statistics(std::ptr::null_mut(), &mut s) };
        s.1 as f64 / 1048576.
    };
    let before = held();
    let (dev, _, _) = super::ggml::gpu().expect("a GPU");
    let listed = held();
    let mut last = 0.;
    for round in 0..3 {
        let t = std::time::Instant::now();
        unsafe {
            let b = g::ggml_backend_dev_init(dev, std::ptr::null());
            assert!(!b.is_null());
            let up = held();
            g::ggml_backend_free(b);
            last = held();
            eprintln!("round {round}: before {before:.1} MB, device {listed:.1}, backend up {up:.1}, freed {last:.1}, {:.0} ms", t.elapsed().as_secs_f64() * 1e3);
        }
    }
    // With the model, as after a translation and its idle unload.
    if let Ok(path) = std::env::var("HY_MODEL") {
        let mut hy = Hy::load(Path::new(&path), Device::Gpu).unwrap();
        let (out, _) = hy.translate("en", "de", "Good night!").unwrap();
        assert_eq!(out, "Gute Nacht!");
        let loaded = held();
        drop(hy);
        last = held();
        eprintln!("after a translation: model loaded {loaded:.1} MB, unloaded {last:.1}");
    }
    assert!(last - before < 8., "{:.1} MB stay after the backend went", last - before);
}

/// Needs the model, as above. `HY_LINES` is a TSV of from, to, text; `HY_GPU` picks the GPU.
/// A prompt run over what the last one left must give the logits of a cold run, bit for bit on
/// the CPU. A GPU's differ: run it with `HY_TEXT` and read the lines it prints.
#[test]
#[ignore]
fn reused_prompt_cache_changes_nothing() {
    let Ok(path) = std::env::var("HY_MODEL") else { return };
    let lines = std::env::var("HY_LINES").ok().map(|p| std::fs::read_to_string(p).unwrap());
    let lines = lines.as_deref().unwrap_or("en\tde\tGood night!\nen\tde\tSee you soon.\nen\tja\tSee you soon.\nen\tja\tWhere are you?\n");
    let device = if std::env::var_os("HY_GPU").is_some() { Device::Gpu } else { Device::Cpu { threads: super::cpu_threads(false) } };
    let mut cold = Hy::load(Path::new(&path), device).unwrap();
    let mut warm = Hy::load(Path::new(&path), device).unwrap();
    let (mut n, mut logits_differ, mut text_differs) = (0, 0, 0);
    for line in lines.lines() {
        let mut f = line.splitn(3, '\t');
        let (from, to, text) = (f.next().unwrap(), f.next().unwrap(), f.next().unwrap());
        n += 1;
        if n % 100 == 0 {
            eprintln!("{n} lines: logits differ on {logits_differ}, text on {text_differs}");
        }
        if std::env::var_os("HY_TEXT").is_some() {
            cold.model.reset();
            let a = cold.translate(from, to, text).unwrap().0;
            let b = warm.translate(from, to, text).unwrap().0;
            if a != b {
                text_differs += 1;
                eprintln!("{from}-{to} {text:?}: cold {a:?} warm {b:?}");
            }
            continue;
        }
        let ids = warm.model.prompt_ids(&prompt(from, to, text).unwrap());
        cold.model.reset();
        cold.model.eval(&ids, &mut cold.logits).unwrap();
        let kept = warm.model.reuse(&ids);
        warm.model.eval(&ids[kept..], &mut warm.logits).unwrap();
        logits_differ += cold.logits.iter().zip(&warm.logits).any(|(a, b)| a.to_bits() != b.to_bits()) as usize;
    }
    eprintln!("{n} lines on {device:?}: logits differ on {logits_differ}, text on {text_differs}");
    if matches!(device, Device::Cpu { .. }) {
        assert_eq!((logits_differ, text_differs), (0, 0));
    }
}

/// Needs the model, as above.
#[test]
#[ignore]
fn a_batch_says_what_each_would_alone() {
    let Ok(path) = std::env::var("HY_MODEL") else { return };
    let mut hy = Hy::load(Path::new(&path), Device::Cpu { threads: super::cpu_threads(false) }).unwrap();
    let lines = ["Gute Nacht!", "Bis bald.", "Wo bist du gerade? Ich warte seit einer Stunde vor dem Kino.", "Schick mir mal den Link bitte", "lol das war so knapp", "hast du das neue update schon gesehen?", "nee keine zeit, arbeit ist grad stressig"];
    let ask = |a: &mut dyn super::Ask, line: &str| a.ask(super::worded("de", "en", line, false).unwrap()).unwrap();
    let alone: Vec<String> = lines.iter().map(|l| ask(&mut hy, l)).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let together = std::sync::Mutex::new(vec![String::new(); lines.len()]);
    let take = || Some(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)).filter(|&i| i < lines.len());
    hy.batch(take, |i, asker| {
        let out = ask(asker, lines[i]);
        together.lock().unwrap()[i] = out;
    })
    .unwrap();
    assert_eq!(together.into_inner().unwrap(), alone);
}

/// Needs the model, as above, and a graphics card.
#[test]
#[ignore]
fn a_card_says_what_the_processor_does() {
    let Ok(path) = std::env::var("HY_MODEL") else { return };
    let path = Path::new(&path);
    let mut cpu = Model::load_keeping(path, Device::Cpu { threads: super::cpu_threads(false) }, false).unwrap();
    let map = std::sync::Arc::new(super::tiles::open(path, None, false).unwrap());
    let (gg, _) = super::tiles::read(&map).unwrap();
    let t = std::time::Instant::now();
    let mut hp = cpu.hp;
    if let Ok(n) = std::env::var("HY_LAYERS") {
        hp.n_layer = n.parse().unwrap();
    }
    let ordered = std::sync::Arc::new(super::tiles::open(path, super::tiles::own(), false).unwrap());
    let (arranged, _) = super::tiles::read(&ordered).unwrap();
    // The 7B's formats only ggml reads on the processor, and it runs every layer.
    let mut plain = super::network::Network::reads(&arranged).then(|| super::network::Network::load(&arranged, &ordered, hp, super::cpu_threads(false)).unwrap());
    let mut card = super::card::Network::load(&gg, &map, hp).unwrap();
    eprintln!("card loaded in {:?}, {} MB", t.elapsed(), card.weight_bytes >> 20);
    let text = "Translate the following text into German:\n\nI will be there in ten minutes, save me a seat near the window if you can.";
    let mut tokens = cpu.prompt_ids(text);
    // Longer than one submission, so the pieces are joined.
    if std::env::var_os("HY_LONG").is_some() {
        tokens = tokens.iter().copied().cycle().take(600).collect();
    }
    let (mut ours, mut theirs) = (Vec::new(), Vec::new());
    let mut past = 0;
    for step in 0..12 {
        let t = std::time::Instant::now();
        match &mut plain {
            Some(plain) => plain.eval(&[(0, past, &tokens)], &mut theirs).unwrap(),
            None => cpu.eval(&tokens, &mut theirs).unwrap(),
        }
        let cpu_took = t.elapsed();
        let t = std::time::Instant::now();
        card.eval(&[(0, past, &tokens)], &mut ours).unwrap();
        let card_took = t.elapsed();
        past += tokens.len();
        let far = ours.iter().zip(&theirs).map(|(a, b)| (a - b).abs()).fold(0.0f32, f32::max);
        let top = |v: &[f32]| (0..v.len()).max_by(|&a, &b| v[a].total_cmp(&v[b])).unwrap() as u32;
        let (a, b) = (top(&ours), top(&theirs));
        eprintln!("step {step}: {} tokens, furthest {far:.3}, best {a} ({:.2}) and {b} ({:.2}), card {card_took:?}, processor {cpu_took:?}", tokens.len(), ours[a as usize], theirs[b as usize]);
        assert!(far < 1.5, "the logits differ by {far}");
        tokens = vec![b.min(cpu.special_from - 1)];
    }

    // Two sequences at once say what each does alone.
    card.add_slot(512).unwrap();
    let (a, b) = (cpu.prompt_ids("Translate the following text into French:\n\nGood night!"), cpu.prompt_ids("Translate the following text into Spanish:\n\nWhere are you now?"));
    let (mut first, mut second) = (Vec::new(), Vec::new());
    card.eval(&[(0, 0, &a)], &mut first).unwrap();
    card.eval(&[(1, 0, &b)], &mut second).unwrap();
    first.append(&mut second);
    let mut together = Vec::new();
    card.eval(&[(0, 0, &a), (1, 0, &b)], &mut together).unwrap();
    let far = first.iter().zip(&together).map(|(a, b)| (a - b).abs()).fold(0.0f32, f32::max);
    eprintln!("batch: furthest {far:.3}");
    assert!(first.len() == together.len() && far < 0.5, "a batch differs by {far}");
}
