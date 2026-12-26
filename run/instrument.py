# Test-only: lets the launch extra reach every dev command, and their answers reach logcat.
def sub(path, old, new):
    s = open(path).read()
    assert old in s, (path, old)
    open(path, "w").write(s.replace(old, new))

p = "src/crates/vector-app/src/devctl.rs"
sub(p, 'eprintln!("[devctl]', 'log::info!("[devctl]')
sub("src/crates/vector-app/src/ui_perf.rs", '"wait" => return,\n                _ => {}', '"wait" => return,\n                _ => crate::devctl::run(self, &step, window, cx),')

# A desktop-only step, which this feature leaves dangling on Android.
s = open(p).read().splitlines(True)
open(p, "w").write("".join(l for l in s if "app.dev_phone_overlay(" not in l))

# Models for translation and picture text load beside fixtures, and one step runs them all.
lib = "src/crates/vector-app/src/lib.rs"
sub(lib, 'let translation = fixtures.is_none().then(|| data_dir.join("translation"));', 'let translation = Some(data_dir.join("translation"));')
sub(lib, 'std::env::var_os("VECTOR_VISION_BASE").is_some()', 'true')
sub(p, '        "ocr" => {', r'''        "aitest" => {
            let dir = std::path::PathBuf::from(rest);
            // spawn-detached: test only.
            tauri::async_runtime::spawn(async move {
                use crate::backend::{transcribe as ts, translate as tl};
                vector_core::transport::set_preference(Some(vector_core::transport::Kind::Clearnet));
                let ms = |t: web_time::Instant| t.elapsed().as_millis();
                let said = |o: Option<vector_translate::Outcome>| match o {
                    Some(vector_translate::Outcome::Done { text, .. }) => text,
                    o => format!("NOT TRANSLATED {o:?}"),
                };
                const LINES: &[(&str, &str, &str)] = &[
                    ("es", "en", "Hola, ¿vamos a cenar esta noche? Conozco un restaurante nuevo cerca del parque."),
                    ("es", "en", "jajaja no puedo creerlo, eres increíble"),
                    ("es", "en", "Mañana tengo que trabajar temprano, pero nos vemos el sábado."),
                    ("de", "en", "Kannst du mir bitte die Fotos vom Wochenende schicken?"),
                    ("en", "es", "I left my keys at your house, can I come by after work?"),
                ];
                for (from, to, _) in LINES {
                    let Some(need) = tl::need_for(from, to) else { log::info!("[aitest] no route {from}-{to}"); continue };
                    if tl::need_bytes(&need) > 0 {
                        let t = web_time::Instant::now();
                        let r = tl::download(need, Default::default()).await;
                        log::info!("[aitest] download {from}-{to}: {r:?} {} ms", ms(t));
                    }
                }
                for round in 0..2 {
                    for (from, to, text) in LINES {
                        let t = web_time::Instant::now();
                        let r = tl::translate(text.to_string(), Default::default(), true, Some(from.to_string()), to.to_string()).await.ok();
                        log::info!("[aitest] translate {round} {from}-{to} {} ms: {}", ms(t), said(r));
                    }
                }
                let t = web_time::Instant::now();
                let r = tl::translate(LINES[0].2.to_string(), Default::default(), true, None, "en".into()).await.ok();
                log::info!("[aitest] detected {} ms: {}", ms(t), said(r));
                let t = web_time::Instant::now();
                let many: Vec<_> = (0..24)
                    .map(|i| tl::translate(format!("{} ({i})", LINES[i % 3].2), Default::default(), false, Some("es".into()), "en".into()))
                    .collect();
                let mut done = 0;
                for r in many {
                    let s = said(r.await.ok());
                    done += u32::from(!s.starts_with("NOT"));
                    log::info!("[aitest] backlog: {s}");
                }
                log::info!("[aitest] backlog of 24: {done} translated in {} ms", ms(t));

                let t = web_time::Instant::now();
                log::info!("[aitest] whisper download: {:?} {} ms", ts::download("tiny".into()).await, ms(t));
                for file in ["en.wav", "es.wav", "en.wav"] {
                    let t = web_time::Instant::now();
                    let input = vector_media::audio_engine::AudioInput::File(dir.join(file));
                    match ts::transcribe_with(input, "tiny".into()).await {
                        Ok(r) => log::info!("[aitest] transcribe {file} {} ms: {} | {}", ms(t), r.language, r.sections.iter().map(|s| s.text.trim()).collect::<Vec<_>>().join(" ")),
                        Err(e) => log::info!("[aitest] transcribe {file} FAILED {e}"),
                    }
                }

                let t = web_time::Instant::now();
                crate::livetext::setup();
                while !crate::livetext::ready() && !crate::livetext::setup_failed() && ms(t) < 300_000 {
                    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                }
                log::info!("[aitest] vision ready {} {} ms", crate::livetext::ready(), ms(t));
                for file in ["text.png", "wide.png", "text.png"] {
                    let Ok(img) = image::open(dir.join(file)).map(|i| i.to_rgba8()) else { log::info!("[aitest] ocr {file} unreadable"); continue };
                    let (w, h) = img.dimensions();
                    let mut bgra = img.into_raw();
                    bgra.chunks_exact_mut(4).for_each(|p| p.swap(0, 2));
                    let t = web_time::Instant::now();
                    let found = tokio::task::spawn_blocking(move || crate::livetext::read(&bgra, w, h)).await.ok().flatten();
                    let text = found.map_or("NOTHING".into(), |f| f.0.text_of(0, f.0.words.len().saturating_sub(1)));
                    log::info!("[aitest] ocr {file} {} ms: {}", ms(t), text.replace('\n', " / "));
                }
                log::info!("[aitest] FINISHED");
            });
        }
        "ocr" => {''')
