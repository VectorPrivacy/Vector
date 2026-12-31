//! Dev builds only (`devctl` feature): drive and measure a running window from a shell.
//! A second launch with `dev:<command>` arguments hands them over like any link; each command
//! writes its answer to `$TMPDIR/vector-devctl.json`.
//!
//! Launched with `VECTOR_BEHIND=1` the window takes no focus and there is no tray icon: use it for
//! any test on a computer someone is using.
//!
//! - `dev:state`: screen, what's open, the Communities and their channels, and frame stats since
//!   the last read (whole-window draws and their time, presents, `VectorApp::render` calls)
//! - `dev:community:<id>` / `dev:channel:<id>` / `dev:chat:<id>`: open it
//! - `dev:post:<id>` / `dev:post:` / `dev:post:edit:<channel>`: open a post of the open Forum, its
//!   New Post pane, or that channel's settings; `dev:post:layout:<list|gallery>` lays its feed out so
//! - `dev:scroll:<px>`: scroll the open timeline by that much (positive is down)
//! - `dev:bottom`: jump the open timeline to its newest message
//! - `dev:pin:<digits>`: type a PIN into the lock screen
//! - `dev:event:<name>:<json>`: hand the app that core event, as the backend would
//! - `dev:raise`: bring the window to the front
//! - `dev:hide` / `dev:show`: into the system tray and back, as its close and its icon do;
//!   `dev:tray` says whether the tray can take the window and whether it is hidden
//! - `dev:traymenu:<open|quit>`: pick that tray menu item through the OS's menu
//! - `dev:menu`: the macOS menu bar's items, with their chords and whether each is enabled;
//!   `dev:menu:<menu>/<item>` picks one
//! - `dev:nskey:<key code>,<chord>`: a key press through AppKit, which offers it to the menu bar too
//! - `dev:fullscreen`: enter or leave full screen (its own Space on macOS)
//! - `dev:unread:<chat>:<message>`: Mark as Unread from that message, loaded or not
//! - `dev:idle:<secs>`: how long without input before animations hold their frame (default 300)
//! - `dev:dump:<message id>`: that message as the timeline holds it, keys and nonces left out
//! - `dev:translate:<message id>`: the message menu's Translate (or Hide Translation)
//! - `dev:net:<json>`: stand in for the network status the routing views read
//! - `dev:census`: the hitch census and the newest slow frames one by one; `dev:census:restart`
//!   counts from now
//! - `dev:typing:<chat>:<npub>`: show that npub typing in that chat, as if a notice arrived
//! - `dev:move:<x>,<y>` / `dev:click:<x>,<y>` / `dev:sclick:<x>,<y>` (Shift held) / `dev:rclick:<x>,<y>`:
//!   the mouse, in window points;
//!   `dev:click:<x>,<y>,<n>` presses as the nth click of a run (2 = double-click)
//! - `dev:drag:<x1>,<y1>,<x2>,<y2>`: press at the first point, move with the button held, release at the second
//! - `dev:press:<x>,<y>` / `dev:hold:<x>,<y>` / `dev:release:<x>,<y>`: one drag in steps, so a test can
//!   look between them: the left button down, moved with it held, then up
//! - `dev:drop:<channel|category>:<id>:<before|after|into>:<target id>`: a sidebar drop, as a drag lands it
//! - `dev:leave`: the pointer leaves the window, as the platform reports it
//! - `dev:select:<id>=<value>`: a Settings select's pick or switch, as the page makes it (`ui-zoom=150`,
//!   `autoplay_gifs=false`)
//! - `dev:animate:<1|0>`: animate pictures while the window is in the background, for checks
//! - `dev:device:<key>=<value>`: set a device preference (`ws_nav=navbar` turns the Main Menu off)
//! - `dev:wheel:<x>,<y>,<dy>[,<n>]`: scroll what is under the point (positive is down), `n` times in one gesture, a final `1` landing a finger first
//! - `dev:chatlist`: the chat list's scroll position and the archive row's state
//! - `dev:type:<text>`: type into whatever has focus
//! - `dev:ovtoast:<title>|<body>[|<chat>]`: a message notice over every open game
//! - `dev:ovopen:<1|0>`: every game overlay opens or closes
//! - `dev:ovblur:<px>`: every game overlay's background blur
//! - `dev:ovact:<replay|noreplay|clip|shot>`: every game overlay's instant replay, a clip or a screenshot
//! - `dev:ovstage:<chat>|<path>`: every overlay stages the file in that chat and opens its preview
//! - `dev:key:<keystroke>`: press one, as GPUI spells them (`enter`, `escape`, `cmd-k`)
//! - `dev:sel`: the message paragraphs on screen and what is selected
//! - `dev:call:<start:npub|accept|hangup>`: a muted, silent call; `dev:call:<camera|screen>[:off]` sends a
//!   moving test picture as that track; `dev:call` says what each end sends, gets and how well it matches;
//!   `dev:call:fail:<encoder|decoder>` breaks the hardware from here on; `dev:call:drill[:<npub>]` runs a
//!   whole call by itself, ringing that npub or answering whoever rings
//! - `dev:caches`: each decoded picture cache's entries, MB and frames, and the video clips held
//! - `dev:a11y`: the accessibility tree a screen reader would get, built from the next frames on
//! - `dev:logout` / `dev:logout:hold`: the never-backed-up warning, or the press-and-hold card
//! - `dev:oldwallet`: open the retired wallet's key export
//! - `dev:shot` (`dev:shot:tray`: the menu bar item; `dev:shot:<title>`: that window): the window as `$TMPDIR/vector-devctl.png` (macOS and Windows)

use std::sync::atomic::{AtomicU64, Ordering};

use gpui::{
    Context, Keystroke, Modifiers, MouseButton, MouseDownEvent, MouseExitEvent, MouseMoveEvent, MouseUpEvent,
    PlatformInput, ScrollDelta, ScrollEvent, Window, point, px,
};
use serde_json::json;

use crate::ui::VectorApp;

static RENDERS: AtomicU64 = AtomicU64::new(0);
static RENDER_NANOS: AtomicU64 = AtomicU64::new(0);

/// Times one `VectorApp::render`.
pub struct Timed(web_time::Instant);

impl Timed {
    pub fn start() -> Self {
        Self(web_time::Instant::now())
    }
}

impl Drop for Timed {
    fn drop(&mut self) {
        RENDERS.fetch_add(1, Ordering::Relaxed);
        RENDER_NANOS.fetch_add(self.0.elapsed().as_nanos() as u64, Ordering::Relaxed);
        if gpui::draw_stats::frame_log() {
            eprintln!("[root render] {:.3} ms", self.0.elapsed().as_secs_f64() * 1e3);
        }
    }
}

/// The most-used custom emoji written out at each decode stage: the cached file, then every
/// frame `media::decode` hands the atlas, as PNGs, with their sizes and offsets.
fn emodump(n: usize, cx: &mut Context<VectorApp>) {
    let rx = crate::backend::run(async move {
        let mut out = Vec::new();
        for e in vector_core::emoji_usage::ranked(Some(256)).into_iter().filter(|e| e.kind == "custom").take(n) {
            let Some(url) = e.url else { continue };
            let path = crate::backend::images::emoji(url.clone(), false).await;
            out.push((e.id, url, path));
        }
        out
    });
    cx.background_executor()
        .spawn(async move {
            let Ok(list) = rx.await else { return };
            let dir = std::env::temp_dir().join("emodump");
            let _ = std::fs::remove_dir_all(&dir);
            let _ = std::fs::create_dir_all(&dir);
            let mut report = Vec::new();
            for (i, (code, url, path)) in list.into_iter().enumerate() {
                let Ok(path) = path else {
                    report.push(json!({ "code": code, "url": url, "error": "no path" }));
                    continue;
                };
                let Ok(bytes) = crate::pic::read(&path) else { continue };
                let ext = std::path::Path::new(&path).extension().and_then(|e| e.to_str()).unwrap_or("png").to_ascii_lowercase();
                let _ = std::fs::write(dir.join(format!("{i}-raw.{ext}")), &bytes);
                let mut frames = Vec::new();
                if let Some((img, w, h)) = crate::media::decode(&bytes, &ext, (160, 160)) {
                    for ix in 0..img.frame_count() {
                        let sz = img.size(ix);
                        let (fw, fh) = (sz.width.0 as u32, sz.height.0 as u32);
                        let mut raw = img.as_bytes(ix).unwrap_or_default().to_vec();
                        let len = raw.len();
                        for px in raw.chunks_exact_mut(4) {
                            px.swap(0, 2);
                        }
                        if let Some(buf) = image::RgbaImage::from_raw(fw, fh, raw) {
                            let _ = buf.save(dir.join(format!("{i}-f{ix:03}.png")));
                        }
                        frames.push(json!([fw, fh, len, img.delay(ix).numer_denom_ms().0]));
                    }
                    report.push(json!({ "i": i, "code": code, "url": url, "ext": ext, "natural": [w, h], "frames": frames }));
                } else {
                    report.push(json!({ "i": i, "code": code, "url": url, "ext": ext, "error": "decode" }));
                }
            }
            let _ = std::fs::write(dir.join("report.json"), serde_json::to_vec_pretty(&report).unwrap_or_default());
        })
        .detach();
}

pub(crate) fn answer(v: serde_json::Value) {
    #[cfg(target_os = "android")]
    log::warn!("dev answer {v}"); // i18n-exempt: dev build log
    let path = std::env::temp_dir().join("vector-devctl.json");
    let _ = std::fs::write(path, serde_json::to_vec_pretty(&v).unwrap_or_default());
}

pub fn is_command(arg: &str) -> bool {
    arg.starts_with("dev:")
}

pub fn run(app: &mut VectorApp, cmd: &str, window: &mut Window, cx: &mut Context<VectorApp>) {
    let cmd = cmd.trim_start_matches("dev:");
    let (verb, rest) = cmd.split_once(':').unwrap_or((cmd, ""));
    match verb {
        "state" => {
            let (draws, draw_ns, presents) = gpui::draw_stats::take();
            let (draw_spread, present_spread) = gpui::draw_stats::spread_take();
            let renders = RENDERS.swap(0, Ordering::Relaxed);
            let render_ns = RENDER_NANOS.swap(0, Ordering::Relaxed);
            let mut v = app.dev_state();
            // Frames timed on glass: a gap past one and a half refreshes is a missed vsync.
            #[cfg(target_os = "macos")]
            let glass = {
                let at = gpui_apple::metal_renderer::glass::take();
                let dropped = at.iter().filter(|&&t| t <= 0.).count();
                let shown: Vec<f64> = at.into_iter().filter(|&t| t > 0.).collect();
                let mut gaps: Vec<f64> = shown.windows(2).map(|w| (w[1] - w[0]) * 1000.).filter(|&g| g > 0. && g < 100.).collect();
                gaps.sort_by(f64::total_cmp);
                let q = |p: f64| gaps.get(((gaps.len() as f64 - 1.) * p).round() as usize).copied().unwrap_or(0.);
                let missed = gaps.iter().filter(|&&g| g > 1000. / 120. * 1.5).count();
                json!([[q(0.5), q(0.95), q(0.99), q(1.)], missed, gaps.len(), dropped])
            };
            #[cfg(not(target_os = "macos"))]
            let glass = json!(null);
            let motion = { let (q, missed, of) = gpui::draw_stats::motion_take(1000. / 120.); json!([q, missed, of]) };
            let (parses, reused, took, held, chats) = crate::markdown::cache::take();
            v["markdown"] = json!({ "parses": parses, "reused": reused, "parse_ms": took.as_secs_f64() * 1000., "held_kb": held / 1024, "chats": chats });
            v["frames"] = json!({
                "draws": draws,
                "presents": presents,
                "draw_ms_p50_p95_max": draw_spread,
                "present_ms_p50_p95_max": present_spread,
                "motion_gap_p50_p95_p99_max_missed_of": motion, "glass_gap_p50_p95_p99_max_missed_of_dropped": glass,
                "replay_finish_ms_items": gpui::draw_stats::stages_take(),
                "draw_ms": draw_ns as f64 / 1e6,
                "renders": renders,
                "render_ms": render_ns as f64 / 1e6,
            });
            v["active"] = json!(window.is_window_active());
            let ph = gpui::draw_stats::phases_take();
            v["frames"]["request_layout_prepaint_paint_ms"] = json!(ph.map(|n| n as f64 / 1e6));
            v["frames"]["list_build_layout_prepaint_ms"] = json!(gpui::draw_stats::list_take().map(|n| n as f64 / 1e6));
            let (built, replayed) = gpui::draw_stats::keyed_take();
            v["frames"]["keyed_built_replayed"] = json!([built, replayed]);
            let p = &app.panes;
            let panes = [
                (&p.side, "side"), (&p.rail, "rail"), (&p.chat, "chat"), (&p.members, "members"),
                (&p.timeline, "timeline"), (&p.chrome, "chrome"), (&p.settings, "settings"), (&p.start, "start"),
            ]
            .map(|(e, n)| (e.entity_id().as_u64(), n));
            let views: serde_json::Map<_, _> = gpui::draw_stats::views_take()
                .into_iter()
                .map(|(name, entity, [pre, paint], n)| {
                    let name = match panes.iter().find(|(e, _)| *e == entity) {
                        Some((_, pane)) => format!("pane:{pane}"),
                        None => format!("{}#{entity}", name.rsplit("::").next().unwrap_or(name)),
                    };
                    (name, json!([n, pre as f64 / 1e6, paint as f64 / 1e6]))
                })
                .collect();
            if !views.is_empty() {
                v["frames"]["views_n_prepaint_paint_ms"] = json!(views);
            }
            let (root, model) = gpui::draw_stats::whole_take();
            v["frames"]["whole_root"] = json!(root);
            v["frames"]["whole_model"] = json!(model);
            answer(v);
        }
        "community" => app.dev_open_community(rest.to_string(), window, cx),
        "channel" => app.dev_open_channel(rest.to_string(), window, cx),
        "post" => app.dev_forum(rest, window, cx),
        "chat" => app.dev_open_chat(rest.to_string().into(), window, cx),
        "theme" => {
            if crate::theme::set_theme(rest) {
                window.refresh();
            }
        }
        // variant[,composer]: Vector's ground and composer colour, not stored.
        "look" => {
            let (variant, composer) = rest.split_once(',').unwrap_or((rest, "green"));
            let mut look = crate::appearance::Look::default();
            look.pick_variant(variant);
            look.pick_composer(composer);
            app.dev_wear(look, window);
        }
        "settings" => app.dev_open_settings(rest, window, cx),
        "scroll" => {
            let dy = rest.parse::<f32>().unwrap_or(0.);
            app.dev_timeline().scroll_by(px(dy));
            if let Some(rows) = app.dev_timeline().visible_range() {
                let win = window.viewport_size();
                app.follow_rows(rows, (f32::from(win.width), f32::from(win.height)), cx);
            }
            crate::pane::notify_keyed(&app.panes.timeline, cx);
        }
        // dy,frames: the timeline scrolled by dy on each of the next frames, as a trackpad
        // does, so frame pacing is measured on motion the display drives.
        "fling" => {
            let mut n = rest.split(',').map(|v| v.parse::<f32>().unwrap_or(0.));
            let (dy, frames) = (n.next().unwrap_or(0.), n.next().unwrap_or(0.) as u32);
            // Scrolled twice a frame's time, so every vsync has new content whatever the timer's jitter.
            cx.spawn_in(window, async move |this, cx| {
                for _ in 0..frames * 2 {
                    cx.background_executor().timer(std::time::Duration::from_micros(4166)).await;
                    // As a wheel does: the list's own view moves, nothing else redraws.
                    if this.update(cx, |app, cx| { app.dev_timeline().scroll_by(px(dy / 2.)); crate::pane::notify_keyed(&app.panes.timeline, cx); }).is_err() {
                        return;
                    }
                }
            })
            .detach();
        }
        "bottom" => {
            let t = app.dev_timeline();
            let n = t.item_count();
            if n > 0 {
                t.scroll_to_reveal_item(n - 1);
            }
            cx.notify();
        }
        "pin" => app.dev_pin(rest, window, cx),
        "raise" => window.activate_window(),
        // A change somewhere in the app, as relays and presence make all day.
        "notify" => cx.notify(),
        "minimize" => window.minimize_window(),
        "hide" => crate::tray::hide(window, cx),
        "show" => crate::tray::show(window, cx),
        "tray" => answer(json!({ "ready": crate::tray::ready(), "hidden": window.is_window_hidden(), "style": crate::tray::style().value() })),
        "traymenu" => answer(json!({ "pressed": crate::tray::dev_press(rest) })),
        #[cfg(target_os = "macos")]
        "menu" => crate::menus::dev(rest, cx),
        #[cfg(target_os = "macos")]
        "nskey" => crate::menus::dev_key(rest, cx),
        "fullscreen" => window.toggle_fullscreen(),
        // On screen above other apps' windows without activating, which macOS refuses a background
        // launch; and its frames timed on glass from now.
        #[cfg(target_os = "macos")]
        "float" => {
            gpui_apple::metal_renderer::glass::watch(true);
            if let Some(mtm) = objc2::MainThreadMarker::new() {
                for w in objc2_app_kit::NSApplication::sharedApplication(mtm).windows() {
                    w.setLevel(3);
                    w.orderFrontRegardless();
                }
            }
        }
        "device" => {
            if let Some((key, value)) = rest.split_once('=') {
                crate::backend::device::set(key, value);
                cx.notify();
            }
        }
        "animate" => window.set_animate_unfocused(rest != "0"),
        "select" => {
            if let Some((id, value)) = rest.split_once('=') {
                app.dev_select(id, value, window, cx);
            }
        }
        "unread" => {
            if let Some((chat, msg)) = rest.split_once(':') {
                app.dev_mark_unread(chat.to_string(), msg.to_string(), cx);
            }
        }
        #[cfg(not(any(target_os = "android", target_family = "wasm")))]
        "phoneoverlay" => app.dev_phone_overlay(rest.to_string(), window, cx),
        "event" => {
            if let Some((name, json)) = rest.split_once(':') {
                app.dev_event(name, serde_json::from_str(json).unwrap_or_default(), window, cx);
            }
        }
        "lang" => crate::lang::set(rest, cx),
        "oldwallet" => app.show_old_wallet(cx),
        "logout" => app.dev_logout(rest, window, cx),
        "views" => gpui::draw_stats::views_time(rest != "0"),
        "freeze" => gpui::hold_animations(rest != "0"),
        "probes" => {
            gpui::draw_stats::probes_on(rest != "0");
            let probes: Vec<_> = gpui::draw_stats::probes_take().into_iter().map(|(n, runs, ns)| json!([n, runs, ns as f64 / 1e6])).collect();
            let threads: Vec<_> = crate::memprobe::thread_cpu().into_iter().map(|(n, ms)| json!([n, ms])).collect();
            answer(json!({ "probes_name_runs_ms": probes, "threads_name_cpu_ms": threads }));
        }
        "media" => answer(json!({ "shown": window.set_media_layers_allowed(rest != "0") })),
        // A real transcription of a file, for the quit-after-Whisper check.
        "whisper" => {
            let input = vector_media::audio_engine::AudioInput::File(rest.into());
            tauri::async_runtime::spawn(async move {
                let r = crate::backend::transcribe::transcribe(input).await;
                if let Ok(t) = &r {
                    // The test file's transcript, for loader equivalence checks.
                    let text: Vec<String> = t.sections.iter().map(|s| format!("{}@{}:{:.4}", s.text, s.at, s.confidence)).collect();
                    eprintln!("[devctl] transcript: {} | {} | {:.4}", t.language, text.join(" / "), t.confidence); // i18n-exempt: dev log
                }
                eprintln!("[devctl] whisper: {}", r.as_ref().map_or_else(|e| format!("failed {e}"), |_| "done".into())); // i18n-exempt: dev log
            });
        }
        // Auto-Translate's route for a file: its transcript, then what the reader is shown.
        "wvoice" => {
            let input = vector_media::audio_engine::AudioInput::File(rest.into());
            tauri::async_runtime::spawn(async move {
                let t0 = web_time::Instant::now();
                match crate::backend::transcribe::voice(input, Default::default()).await {
                    Ok(v) => eprintln!(
                        "[devctl] voice: {} | {} | {:?} | {} ms", // i18n-exempt: dev log
                        v.native.language,
                        v.native.sections.iter().map(|s| s.text.trim()).collect::<Vec<_>>().join(" "),
                        v.translated.map(|t| format!("{}: {}", t.to, t.text)),
                        t0.elapsed().as_millis()
                    ),
                    Err(e) => eprintln!("[devctl] voice: failed {e}"), // i18n-exempt: dev log
                }
            });
        }
        // wuse:<model>:<file>: a transcription with that model; wdelete:<model> removes it as
        // settings does; wmodels answers which are downloaded.
        "wuse" => {
            if let Some((model, file)) = rest.split_once(':') {
                let (model, input) = (model.to_string(), vector_media::audio_engine::AudioInput::File(file.into()));
                tauri::async_runtime::spawn(async move {
                    let r = crate::backend::transcribe::transcribe_with(input, model).await;
                    eprintln!("[devctl] whisper: {}", r.as_ref().map_or_else(|e| format!("failed {e}"), |_| "done".into())); // i18n-exempt: dev log
                });
            }
        }
        "wdelete" => {
            let model = rest.to_string();
            tauri::async_runtime::spawn(async move {
                eprintln!("[devctl] wdelete: {}", crate::backend::transcribe::delete(model).await); // i18n-exempt: dev log
            });
        }
        // cc:on|off|translate|asis|size:<s>|bg:<b>|spoken:<code|auto>: this device's caption preferences;
        // ccstate: what each clip's track holds.
        "cc" => {
            use crate::captions::{Background, Size, set};
            match rest {
                "on" => set(|p| p.on = true),
                "off" => set(|p| p.on = false),
                "translate" => set(|p| p.translate = true),
                "asis" => set(|p| p.translate = false),
                "sounds" => set(|p| p.sounds = !p.sounds),
                r => {
                    if let Some(v) = r.strip_prefix("size:") {
                        if let Some(sz) = Size::ALL.into_iter().find(|s| format!("{s:?}").eq_ignore_ascii_case(v)) {
                            set(|p| p.size = sz);
                        }
                    } else if let Some(v) = r.strip_prefix("bg:") {
                        if let Some(b) = Background::ALL.into_iter().find(|b| format!("{b:?}").eq_ignore_ascii_case(v)) {
                            set(|p| p.background = b);
                        }
                    } else if let Some(v) = r.strip_prefix("spoken:") {
                        set(|p| p.spoken = Some(v.to_string()).filter(|v| v != "auto"));
                    } else if let Some(v) = r.strip_prefix("to:") {
                        crate::backend::translate::set_target(v);
                    }
                }
            }
            answer(json!(format!("{:?}", crate::captions::prefs())));
        }
        "ccstate" => answer(crate::captions::dev_state()),
        "wmodels" => answer(json!(crate::backend::transcribe::models().iter().map(|m| json!([m.name, m.downloaded])).collect::<Vec<_>>())),
        // The app's own quit, as the menu's Quit runs it.
        "quit" => cx.quit(),
        "perfbench" => app.dev_perf_bench(window, cx),
        "perfreport" => answer(app.dev_perf_report()),
        "census" if rest == "restart" => {
            gpui::hitch::keep();
            gpui::hitch::restart();
        }
        "census" => {
            let mut lines = gpui::hitch::session().1;
            lines.extend(gpui::hitch::slow_frames());
            // One log line each: Android's log cuts a long one short.
            #[cfg(target_os = "android")]
            for line in &lines {
                log::warn!("dev census {line}"); // i18n-exempt: dev build log
            }
            answer(serde_json::json!(lines));
        }
        // A Mini App package opened solo, as the fixtures' VECTOR_XDC does.
        "xdcwarm" => {
            crate::miniapp::init(|_| {});
            crate::miniapp::warm_soon();
        }
        "xdcopen" => {
            let path = rest.to_string();
            crate::miniapp::init(|_| {});
            tauri::async_runtime::spawn(async move {
                if let Err(e) = crate::miniapp::open(path, "solo".into(), String::new(), None, None).await {
                    eprintln!("xdcopen: {e}");
                }
            });
        }
        // A multiplayer game shown as open, with no window: the composer's controller and prompt.
        "xdcgame" => {
            crate::miniapp::presence::opened("miniapp:solo:devctl", rest, "devctl", None, crate::miniapp::presence::Seat { chat_id: "solo", message_id: "", multiplayer: true });
            cx.notify();
        }
        // ovtoast:<title>|<body>[|<chat>]: a message notice over every open game, as one arriving does.
        "ovtoast" => {
            let mut parts = rest.splitn(3, '|');
            let (title, body, chat) = (parts.next().unwrap_or_default(), parts.next().unwrap_or_default(), parts.next().filter(|c| !c.is_empty()));
            let toast = crate::overlay::Toast {
                key: crate::overlay::toast_key(),
                npub: chat.map(str::to_string),
                title: title.to_string().into(),
                body: body.to_string().into(),
                chat: chat.map(str::to_string),
                msg: None,
                direct: true,
                kind: crate::overlay::ToastKind::Message,
                at: web_time::Instant::now(),
                file: None,
            };
            crate::overlay::toast_all(toast, cx);
        }
        // replay:1|0 holds every open game in instant replay, or stops; clipto:<path> writes each
        // one's clip there.
        "replay" => {
            let mut cfg = crate::overlay::saved().borrow().replay.clone();
            cfg.on = rest != "0";
            cx.spawn(async move |_, cx| {
                let mut labels = crate::miniapp::open_labels().await;
                labels.extend(crate::programs::running());
                cx.update(|_| {
                    for label in labels {
                        crate::capture::configure(&label, &cfg);
                    }
                });
            })
            .detach();
        }
        // xdceval:<js> runs a script in every open game's page.
        "xdceval" => {
            let js = rest.to_string();
            tauri::async_runtime::spawn(async move {
                for label in crate::miniapp::open_labels().await {
                    crate::miniapp::eval_in(&label, js.clone());
                }
            });
        }
        // audiotap:1|0 turns every open game's audio tap on or off, replay left as it is.
        "audiotap" => {
            let on = rest != "0";
            tauri::async_runtime::spawn(async move {
                for label in crate::miniapp::open_labels().await {
                    crate::miniapp::eval_in(&label, crate::capture::tap_js(on));
                }
            });
        }
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        "clipto" => {
            let path = std::path::PathBuf::from(rest);
            cx.spawn(async move |_, cx| {
                let mut labels = crate::miniapp::open_labels().await;
                labels.extend(crate::programs::running());
                for label in labels {
                    let rx = cx.update(|_| crate::capture::host_save_clip(&label, &path));
                    eprintln!("clipto {label}: {:?}", rx.await);
                }
            })
            .detach();
        }
        // ovsend:<chat>|<text> sends from every overlay's composer into that chat, as Enter does.
        "ovsend" => {
            let (chat, text) = rest.split_once('|').unwrap_or_default();
            crate::overlay::dev_send(chat.to_string(), text.to_string(), cx);
        }
        // ovopen:<1|0>: every overlay opens or closes.
        "ovopen" => crate::overlay::dev_open(rest != "0", cx),
        "ovblur" => crate::overlay::dev_blur(rest.parse().unwrap_or(0), cx),
        "ovact" => crate::overlay::dev_act(rest, cx),
        // ovstage:<chat>|<path>: every overlay stages the file in that chat and opens its preview.
        "ovstage" => {
            let (chat, path) = rest.split_once('|').unwrap_or_default();
            crate::overlay::dev_stage(chat.to_string(), path.into(), cx);
        }
        // Every open Mini App leaves, as its window's close button does.
        "xdcclose" => {
            tauri::async_runtime::spawn(async {
                for label in crate::miniapp::open_labels().await {
                    crate::miniapp::close(&label);
                }
            });
        }
        // program:add:<exe> / program:remove:<exe> / program: lists them and those running.
        "program" => {
            match rest.split_once(':') {
                Some(("add", path)) => {
                    let _ = crate::programs::add(std::path::Path::new(path));
                }
                Some(("remove", path)) => crate::programs::remove(path),
                _ => {}
            }
            answer(json!({ "programs": crate::programs::list(), "running": crate::programs::running(), "state": crate::programs::state() }));
        }
        "overlay" => {
            gpui::set_overlay_layer(rest != "0");
            window.refresh();
        }
        // The last draw's animations by outcome: layered, or why each fell back.
        // frametrace:1 starts; frametrace:0 answers the frame changes since, stalls past 1.5x a
        // frame's delay, frames skipped, and the longest any frame was held.
        "frametrace" => match gpui::frame_trace::toggle(rest != "0") {
            Some((changes, stalls, long, skips, worst_ms, worst_ratio)) => answer(
                json!({ "changes": changes, "stalls": stalls, "held_2x": long, "skips": skips, "worst_ms": worst_ms, "worst_ratio": worst_ratio }),
            ),
            None => answer(json!({})),
        },
        "layers" => answer(json!({
            "tally": window.media_tally().into_iter().map(|(why, n)| json!([why, n])).collect::<Vec<_>>(),
            "fallbacks": window.media_fallbacks().into_iter()
                .map(|(why, b)| json!([why, b.origin.x.0, b.origin.y.0, b.size.width.0, b.size.height.0])).collect::<Vec<_>>(),
        })),
        "native" => answer(json!(window.native_views_shown().into_iter()
            .map(|(id, b)| json!([id, b.origin.x.0, b.origin.y.0, b.size.width.0, b.size.height.0])).collect::<Vec<_>>())),
        // msg:videoId: plays a YouTube link card's video as its play button does.
        "ytplay" => {
            if let Some((msg, id)) = rest.split_once(':') {
                app.dev_play_youtube(msg.to_string(), id.to_string(), window, cx);
            }
        }
        // ocr:<png>: what the image viewer's Live Text does for a picture, then its idle unload.
        "ocr" => {
            let path = rest.to_string();
            tauri::async_runtime::spawn(async move {
                let img = image::open(&path).map(|i| i.to_rgba8());
                let Ok(img) = img else { return eprintln!("[devctl] ocr: unreadable") }; // i18n-exempt: dev log
                let (w, h) = img.dimensions();
                let mut bgra = img.into_raw();
                bgra.chunks_exact_mut(4).for_each(|p| p.swap(0, 2));
                let t0 = web_time::Instant::now();
                let found = tokio::task::spawn_blocking(move || crate::livetext::read(&bgra, w, h)).await.ok().flatten();
                eprintln!("[devctl] ocr: {} words {} ms", found.map_or(0, |f| f.0.words.len()), t0.elapsed().as_millis()); // i18n-exempt: dev log
                tokio::time::sleep(std::time::Duration::from_secs(31)).await;
                crate::livetext::unload_if_idle(crate::livetext::IDLE);
                eprintln!("[devctl] ocr: unloaded"); // i18n-exempt: dev log
            });
        }
        // ocrzones:<png>: Live Text's whole-picture pass, then every native zone, with the words each gives.
        "ocrzones" => {
            let path = rest.to_string();
            tauri::async_runtime::spawn(async move {
                let img = image::open(&path).map(|i| i.to_rgba8());
                let Ok(img) = img else { return eprintln!("[devctl] ocrzones: unreadable") }; // i18n-exempt: dev log
                let (w, h) = img.dimensions();
                let mut bgra = img.into_raw();
                bgra.chunks_exact_mut(4).for_each(|p| p.swap(0, 2));
                let _ = tokio::task::spawn_blocking(move || {
                    let t0 = web_time::Instant::now();
                    let Some((lines, src)) = crate::livetext::read_lines(w, h, crate::livetext::rows_of(&bgra, w as usize)) else { return };
                    let mut z = crate::livetext::Zoned::new(w, h, lines, src);
                    eprintln!("[devctl] ocrzones: coarse {} words {} ms", z.page().words.len(), t0.elapsed().as_millis()); // i18n-exempt: dev log
                    let all = ocr::Rect::new(0., 0., w as f32, h as f32);
                    let mut n = 0;
                    while let Some((i, zone)) = z.next(all) {
                        let t = web_time::Instant::now();
                        let lines = crate::livetext::read_zone(zone, crate::livetext::rows_of(&bgra, w as usize)).unwrap_or_default();
                        eprintln!("[devctl] ocrzones: zone {i} {:?} {} lines {} ms", zone.area, lines.len(), t.elapsed().as_millis()); // i18n-exempt: dev log
                        z.land(i, lines);
                        n += 1;
                    }
                    let page = z.page();
                    let text = page.text_of(0, page.words.len().saturating_sub(1));
                    eprintln!("[devctl] ocrzones: {n} zones, {} words, {} ms total\n{text}", page.words.len(), t0.elapsed().as_millis()); // i18n-exempt: dev log
                })
                .await;
            });
        }
        // sendproc:<compress 0|1>:<path>: the send pipeline's image processing, as a send runs it.
        "sendproc" => {
            if let Some((flag, path)) = rest.split_once(':') {
                let (compress, path) = (flag == "1", path.to_string());
                tauri::async_runtime::spawn(async move {
                    let t0 = web_time::Instant::now();
                    let r = tokio::task::spawn_blocking(move || {
                        let bytes = std::sync::Arc::new(std::fs::read(&path).unwrap_or_default());
                        let ext = std::path::Path::new(&path).extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
                        crate::message::process_image_for_send(bytes, &ext, compress, false, None).map(|c| (c.extension, c.compressed_size))
                    })
                    .await;
                    eprintln!("[devctl] sendproc: {r:?} {} ms", t0.elapsed().as_millis()); // i18n-exempt: dev log
                });
            }
        }
        // hy:<from>:<to>:<text>: a Hy-MT3 translation through its service on this device's engine, then the idle unload.
        #[cfg(hy)]
        "hy" => {
            let mut p = rest.splitn(3, ':').map(str::to_string);
            if let (Some(from), Some(to), Some(text), Some(dir)) = (p.next(), p.next(), p.next(), std::env::var_os("VECTOR_TRANSLATION_DIR")) {
                let dir = std::path::PathBuf::from(dir).join("hy");
                // Either model alone or both, as in the app.
                let path = Some(dir.join(vector_translate::hy::FILE.name)).filter(|p| p.exists());
                let best = Some(dir.join(vector_translate::hy::BEST.name)).filter(|p| p.exists());
                let device = crate::backend::translate::hy_candidate().unwrap_or(vector_translate::hy::Device::Gpu);
                let svc = vector_translate::hy::service::Service::default();
                svc.configure(Some(vector_translate::hy::service::Config { path, device, best }));
                let t0 = web_time::Instant::now();
                svc.submit(from, to, text, Box::new(move |r| eprintln!("[devctl] hy: {:?} {} ms", r, t0.elapsed().as_millis()))); // i18n-exempt: dev log
                std::mem::forget(svc);
            }
        }
        "idle" => gpui::set_animation_idle(std::time::Duration::from_secs(rest.parse().unwrap_or(300))),
        "dump" => answer(app.dev_dump(rest)),
        "translate" => app.translate_act(rest, crate::translation::Act::Toggle, cx),
        #[cfg(not(target_family = "wasm"))]
        "call" => app.dev_call(rest, cx),
        "caches" => answer(app.dev_caches()),
        "mem" => answer(crate::memprobe::mem()),
        "pages" => answer(json!(crate::ui::atlas_pages(&window.atlas_pages()))),
        #[cfg(feature = "alloc-owners")]
        "blocks" => answer(json!(crate::bigalloc::report(40))),
        #[cfg(feature = "alloc-owners")]
        "peak" => {
            answer(json!(crate::bigalloc::report_peak(40)));
            crate::bigalloc::reset_peak();
        }
        // What a full pressure relief hands back now, in MB: malloc's free pages it holds.
        #[cfg(target_os = "macos")]
        "relieve" => {
            unsafe extern "C" {
                fn malloc_zone_pressure_relief(zone: *mut std::ffi::c_void, goal: usize) -> usize;
            }
            let freed = unsafe { malloc_zone_pressure_relief(std::ptr::null_mut(), 0) };
            answer(json!({ "relieved_mb": freed as f64 / 1048576. }))
        }
        "regions" => answer(crate::memprobe::regions()),
        "zones" => answer(json!(crate::memprobe::zones())),
        "net" => app.dev_net(serde_json::from_str(rest).ok(), cx),
        "emit" => {
            if let Some((name, payload)) = rest.split_once(':') {
                app.dev_emit(name, serde_json::from_str(payload).unwrap_or_default(), window, cx);
            }
        }
        "typing" => {
            if let Some((chat, who)) = rest.rsplit_once(':') {
                app.dev_typing(chat, who, cx);
            }
        }
        // buttons,lx,ly,rx,ry,lt,rt,kind,share[,focus]: what a controller now holds, until the next
        // one. With `focus` 1 it reaches only a focused window, as a real one does.
        "pad" => {
            let n: Vec<f32> = rest.split(',').filter_map(|v| v.trim().parse().ok()).collect();
            let at = |i: usize| n.get(i).copied().unwrap_or(0.);
            let kind = match at(7) as u8 {
                1 => crate::pad::Kind::PlayStation,
                2 => crate::pad::Kind::Nintendo,
                3 => crate::pad::Kind::Deck,
                _ => crate::pad::Kind::Xbox,
            };
            let pad = crate::pad::Pad { buttons: at(0) as u32, left: [at(1), at(2)], right: [at(3), at(4)], lt: at(5), rt: at(6), kind, share: at(8) != 0. };
            let focus = at(9) != 0.;
            // Outside any window's update, as the reader delivers it.
            cx.spawn(async move |_, cx| cx.update(|cx| crate::pad::inject(pad, focus, cx))).detach();
        }
        "keyboard" => {
            if rest == "close" {
                crate::keyboard::close(cx);
            } else {
                window.defer(cx, |window, cx| crate::keyboard::open(None, window, cx));
            }
        }
        "move" | "click" | "sclick" | "rclick" | "wheel" | "swipe" | "notch" => {
            let n: Vec<f32> = rest.split(',').filter_map(|v| v.trim().parse().ok()).collect();
            let Some((&x, &y)) = n.first().zip(n.get(1)) else {
                return answer(json!({ "error": "expected x,y" }));
            };
            let at = point(px(x), px(y));
            let modifiers = Modifiers { shift: verb == "sclick", ..Default::default() };
            let mut events = vec![PlatformInput::MouseMove(MouseMoveEvent { position: at, pressed_button: None, modifiers })];
            let button = if verb == "rclick" { MouseButton::Right } else { MouseButton::Left };
            match verb {
                "click" | "sclick" | "rclick" => {
                    // An optional third number is the press's click count: 2 a double-click.
                    let click_count = n.get(2).map_or(1, |&c| c.max(1.) as usize);
                    events.push(PlatformInput::MouseDown(MouseDownEvent { button, position: at, click_count, modifiers, ..Default::default() }));
                    events.push(PlatformInput::MouseUp(MouseUpEvent { button, position: at, click_count, modifiers, ..Default::default() }));
                }
                // An optional fourth number repeats it, as one unbroken gesture; a fifth of 1 marks
                // its first event as a finger landing on the trackpad.
                "wheel" => {
                    for k in 0..n.get(3).map_or(1, |&k| k.max(1.) as usize) {
                        let landed = k == 0 && n.get(4).is_some_and(|&f| f == 1.);
                        events.push(PlatformInput::Scroll(ScrollEvent {
                            position: at,
                            delta: ScrollDelta::Pixels(point(px(0.), px(-n.get(2).copied().unwrap_or(0.)))),
                            touch_phase: if landed { gpui::TouchPhase::Started } else { gpui::TouchPhase::Moved },
                            ..Default::default()
                        }));
                    }
                }
                // x,y,dx,dy,count: a trackpad gesture of `count` steps, its first a finger landing.
                "swipe" => {
                    let (dx, dy) = (n.get(2).copied().unwrap_or(0.), n.get(3).copied().unwrap_or(0.));
                    for k in 0..n.get(4).map_or(1, |&k| k.max(1.) as usize) {
                        events.push(PlatformInput::Scroll(ScrollEvent {
                            position: at,
                            delta: ScrollDelta::Pixels(point(px(dx), px(dy))),
                            touch_phase: if k == 0 { gpui::TouchPhase::Started } else { gpui::TouchPhase::Moved },
                            ..Default::default()
                        }));
                    }
                }
                // x,y,dx,dy: one mouse-wheel notch, in lines.
                "notch" => events.push(PlatformInput::Scroll(ScrollEvent {
                    position: at,
                    delta: ScrollDelta::Lines(point(n.get(2).copied().unwrap_or(0.), n.get(3).copied().unwrap_or(0.))),
                    ..Default::default()
                })),
                _ => {}
            }
            later(window, cx, move |window, cx| {
                for e in events {
                    dispatch(window, e, cx);
                }
            });
        }
        "press" | "hold" | "release" => {
            let n: Vec<f32> = rest.split(',').filter_map(|v| v.trim().parse().ok()).collect();
            let Some((&x, &y)) = n.first().zip(n.get(1)) else {
                return answer(json!({ "error": "expected x,y" }));
            };
            let (at, left) = (point(px(x), px(y)), MouseButton::Left);
            let events = match verb {
                "press" => vec![
                    PlatformInput::MouseMove(MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() }),
                    PlatformInput::MouseDown(MouseDownEvent { button: left, position: at, click_count: 1, ..Default::default() }),
                ],
                "hold" => vec![PlatformInput::MouseMove(MouseMoveEvent { position: at, pressed_button: Some(left), modifiers: Modifiers::default() })],
                _ => vec![PlatformInput::MouseUp(MouseUpEvent { button: left, position: at, click_count: 1, ..Default::default() })],
            };
            later(window, cx, move |window, cx| {
                for e in events {
                    dispatch(window, e, cx);
                }
            });
        }
        "drag" => {
            let n: Vec<f32> = rest.split(',').filter_map(|v| v.trim().parse().ok()).collect();
            let [x1, y1, x2, y2] = n[..] else {
                return answer(json!({ "error": "expected x1,y1,x2,y2" }));
            };
            let left = MouseButton::Left;
            let mut events = vec![
                PlatformInput::MouseMove(MouseMoveEvent { position: point(px(x1), px(y1)), pressed_button: None, modifiers: Modifiers::default() }),
                PlatformInput::MouseDown(MouseDownEvent { button: left, position: point(px(x1), px(y1)), click_count: 1, ..Default::default() }),
            ];
            for i in 1..=8 {
                let t = i as f32 / 8.;
                let at = point(px(x1 + (x2 - x1) * t), px(y1 + (y2 - y1) * t));
                events.push(PlatformInput::MouseMove(MouseMoveEvent { position: at, pressed_button: Some(left), modifiers: Modifiers::default() }));
            }
            events.push(PlatformInput::MouseUp(MouseUpEvent { button: left, position: point(px(x2), px(y2)), click_count: 1, ..Default::default() }));
            later(window, cx, move |window, cx| {
                for e in events {
                    dispatch(window, e, cx);
                }
            });
        }
        // `pan:x,y,dy,n`: n pixel scrolls of dy at x,y, one a frame, as a finger pans.
        "pan" => {
            let n: Vec<f32> = rest.split(',').filter_map(|v| v.trim().parse().ok()).collect();
            let [x, y, dy, count] = n[..] else {
                return answer(json!({ "error": "expected x,y,dy,n" }));
            };
            let at = point(px(x), px(y));
            later(window, cx, move |window, cx| {
                dispatch(window, PlatformInput::MouseMove(MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() }), cx);
                pan(window, cx, at, dy, count as u32);
            });
        }
        // `finger:x,y,dy,n[,dx]`: a finger lands at x,y, moves by dx,dy a frame n times and lifts, flinging.
        "finger" => {
            let n: Vec<f32> = rest.split(',').filter_map(|v| v.trim().parse().ok()).collect();
            let (Some(&[x, y, dy, count]), dx) = (n.get(..4), n.get(4).copied().unwrap_or(0.)) else {
                return answer(json!({ "error": "expected x,y,dy,n[,dx]" }));
            };
            later(window, cx, move |window, cx| finger(window, cx, point(px(x), px(y)), point(px(dx), px(dy)), 0, count as u32));
        }
        "file" => app.dev_open_file(rest.into(), window, cx),
        "model" => app.dev_open_model(rest.into(), window, cx),
        "drop" => {
            let p: Vec<&str> = rest.split(':').collect();
            if let [what, moved, how, target] = p[..] {
                app.dev_drop(what, moved, how, target, cx);
            }
        }
        "leave" => later(window, cx, |window, cx| {
            // Just past the right edge, where macOS reports a pointer that has left.
            let position = point(window.viewport_size().width + px(1.), window.mouse_position().y);
            dispatch(window, PlatformInput::MouseExited(MouseExitEvent { position, pressed_button: None, modifiers: Modifiers::default() }), cx);
        }),
        "type" => {
            let text = rest.to_string();
            later(window, cx, move |window, cx| {
                for ch in text.chars() {
                    let key = if ch == ' ' { "space".to_string() } else { ch.to_string() };
                    window.dispatch_keystroke(
                        Keystroke { key, key_char: Some(ch.to_string()), modifiers: Modifiers::default(), ..Default::default() },
                        cx,
                    );
                }
            });
        }
        // parse wants a static source: a dev command is small and rare, so leak it.
        "key" => match Keystroke::parse(Box::leak(rest.to_string().into_boxed_str())).map_err(|e| e.to_string()) {
            Ok(k) => later(window, cx, move |window, cx| {
                window.dispatch_keystroke(k, cx);
            }),
            Err(e) => answer(json!({ "error": e })),
        },
        "shot" => answer(shot(rest)),
        "a11y" => {
            window.force_a11y_active();
            window.on_next_frame(|window, _| {
                window.refresh();
                window.on_next_frame(|window, _| {
                    let tree = window.debug_a11y_tree_json().unwrap_or_default();
                    answer(serde_json::from_str(&tree).unwrap_or(serde_json::Value::String(tree)));
                });
            });
        }
        // Stops the heap profiler: its report lands in dhat-heap.json in the working directory.
        #[cfg(feature = "dhat-heap")]
        "dhat" => drop(crate::DHAT.lock().unwrap_or_else(|e| e.into_inner()).take()),
        "emodump" => emodump(rest.parse().unwrap_or(6), cx),
        "sel" => answer(crate::select::debug()),
        "chatlist" => answer(app.dev_chatlist()),
        _ => answer(json!({ "error": format!("unknown command {verb}") })),
    }
}

/// Input dispatched once the app's own update has ended, as the platform's would be.
fn pan(window: &mut Window, cx: &mut gpui::App, at: gpui::Point<gpui::Pixels>, dy: f32, left: u32) {
    let step = ScrollEvent { position: at, delta: ScrollDelta::Pixels(point(px(0.), px(dy))), ..Default::default() };
    dispatch(window, PlatformInput::Scroll(step), cx);
    if left > 1 {
        window.on_next_frame(move |window, cx| pan(window, cx, at, dy, left - 1));
    }
}

fn finger(window: &mut Window, cx: &mut gpui::App, at: gpui::Point<gpui::Pixels>, by: gpui::Point<gpui::Pixels>, step: u32, steps: u32) {
    let phase = match step {
        0 => gpui::TouchPhase::Started,
        s if s > steps => gpui::TouchPhase::Ended,
        _ => gpui::TouchPhase::Moved,
    };
    let k = step.min(steps) as f32;
    let position = at + point(by.x * k, by.y * k);
    let touch = gpui::TouchEvent {
        id: gpui::TouchId(1),
        phase,
        position,
        predicted_position: None,
        force: None,
        time: Some(std::time::Instant::now()),
    };
    dispatch(window, PlatformInput::Touch(touch), cx);
    if step <= steps {
        window.on_next_frame(move |window, cx| finger(window, cx, at, by, step + 1, steps));
    }
}

fn later(window: &mut Window, cx: &mut Context<VectorApp>, f: impl FnOnce(&mut Window, &mut gpui::App) + 'static) {
    cx.spawn_in(window, async move |_, cx| {
        cx.update(|window, cx| f(window, cx)).ok();
    })
    .detach();
}

#[cfg(not(any(target_os = "linux", target_os = "android")))]
fn shot(which: &str) -> serde_json::Value {
    let tray = which == "tray";
    let me = std::process::id();
    let area = |w: &xcap::Window| w.width().unwrap_or(0) * w.height().unwrap_or(0);
    let path = std::env::temp_dir().join("vector-devctl.png");
    let found = xcap::Window::all()
        .map_err(|e| e.to_string())
        .and_then(|ws| {
            ws.into_iter()
                .filter(|w| w.pid().ok() == Some(me) && !w.is_minimized().unwrap_or(false))
                // The menu bar item is the process's own small window at the top of the screen.
                .filter(|w| !tray || w.height().unwrap_or(0) <= 40)
                .filter(|w| tray || which.is_empty() || w.title().is_ok_and(|t| t.contains(which)))
                .max_by_key(|w| if tray { u32::MAX - area(w) } else { area(w) })
                .ok_or_else(|| "no window of this process".to_string())
        })
        .and_then(|w| w.capture_image().map_err(|e| e.to_string()))
        .and_then(|img| img.save(&path).map(|_| (img.width(), img.height())).map_err(|e| e.to_string()));
    match found {
        Ok((w, h)) => json!({ "shot": path, "width": w, "height": h }),
        Err(e) => json!({ "error": e }),
    }
}

#[cfg(target_os = "linux")]
fn shot(_: &str) -> serde_json::Value {
    json!({ "error": "on Linux, capture with the X server (import -window)" })
}

#[cfg(target_os = "android")]
fn shot(_: &str) -> serde_json::Value {
    json!({ "error": "on Android, capture with adb exec-out screencap" })
}

/// Feeds synthetic input written in window points, as the platform would deliver it.
fn dispatch(window: &mut Window, e: PlatformInput, cx: &mut gpui::App) -> gpui::DispatchEventResult {
    window.dispatch_event(e.as_platform(gpui::ui_zoom()), cx)
}
