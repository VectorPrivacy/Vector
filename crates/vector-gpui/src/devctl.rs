//! Dev builds only (`devctl` feature): drive and measure a running window from a shell.
//! A second launch with `dev:<command>` arguments hands them over like any link; each command
//! writes its answer to `$TMPDIR/vector-devctl.json`.
//!
//! - `dev:state`: screen, what's open, the Communities and their channels, and frame stats since
//!   the last read (whole-window draws and their time, presents, `VectorApp::render` calls)
//! - `dev:community:<id>` / `dev:channel:<id>` / `dev:chat:<id>`: open it
//! - `dev:scroll:<px>`: scroll the open timeline by that much (positive is down)
//! - `dev:bottom`: jump the open timeline to its newest message
//! - `dev:pin:<digits>`: type a PIN into the lock screen
//! - `dev:raise`: bring the window to the front
//! - `dev:unread:<chat>:<message>`: Mark as Unread from that message, loaded or not
//! - `dev:idle:<secs>`: how long without input before animations hold their frame (default 300)
//! - `dev:dump:<message id>`: that message as the timeline holds it, keys and nonces left out
//! - `dev:net:<json>`: stand in for the network status the routing views read
//! - `dev:typing:<chat>:<npub>`: show that npub typing in that chat, as if a notice arrived
//! - `dev:move:<x>,<y>` / `dev:click:<x>,<y>` / `dev:rclick:<x>,<y>`: the mouse, in window points;
//!   `dev:click:<x>,<y>,<n>` presses as the nth click of a run (2 = double-click)
//! - `dev:drag:<x1>,<y1>,<x2>,<y2>`: press at the first point, move with the button held, release at the second
//! - `dev:press:<x>,<y>` / `dev:hold:<x>,<y>` / `dev:release:<x>,<y>`: one drag in steps, so a test can
//!   look between them: the left button down, moved with it held, then up
//! - `dev:drop:<channel|category>:<id>:<before|after|into>:<target id>`: a sidebar drop, as a drag lands it
//! - `dev:leave`: the pointer leaves the window, as the platform reports it
//! - `dev:device:<key>=<value>`: set a device preference (`ws_nav=navbar` turns the Main Menu off)
//! - `dev:wheel:<x>,<y>,<dy>[,<n>]`: scroll what is under the point (positive is down), `n` times in one gesture, a final `1` landing a finger first
//! - `dev:chatlist`: the chat list's scroll position and the archive row's state
//! - `dev:type:<text>`: type into whatever has focus
//! - `dev:key:<keystroke>`: press one, as GPUI spells them (`enter`, `escape`, `cmd-k`)
//! - `dev:sel`: the message paragraphs on screen and what is selected
//! - `dev:caches`: each decoded picture cache's entries, MB and frames, and the video clips held
//! - `dev:a11y`: the accessibility tree a screen reader would get, built from the next frames on
//! - `dev:shot`: the window as `$TMPDIR/vector-devctl.png` (macOS and Windows)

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
pub struct Timed(std::time::Instant);

impl Timed {
    pub fn start() -> Self {
        Self(std::time::Instant::now())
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

/// The process's footprint split as the kernel ledgers it, in MB: the same buckets `footprint`
/// prints, without its developer-tools prompt.
#[cfg(target_os = "macos")]
fn mem() -> serde_json::Value {
    // osfmk/mach/task_info.h, task_vm_info rev 7.
    #[repr(C)]
    #[derive(Default)]
    struct TaskVmInfo {
        virtual_size: u64,
        region_count: i32,
        page_size: i32,
        resident_size: u64,
        resident_size_peak: u64,
        device: u64,
        device_peak: u64,
        internal: u64,
        internal_peak: u64,
        external: u64,
        external_peak: u64,
        reusable: u64,
        reusable_peak: u64,
        purgeable_volatile_pmap: u64,
        purgeable_volatile_resident: u64,
        purgeable_volatile_virtual: u64,
        compressed: u64,
        compressed_peak: u64,
        compressed_lifetime: u64,
        phys_footprint: u64,
        min_address: u64,
        max_address: u64,
        ledger_phys_footprint_peak: i64,
        ledger_purgeable_nonvolatile: i64,
        ledger_purgeable_novolatile_compressed: i64,
        ledger_purgeable_volatile: i64,
        ledger_purgeable_volatile_compressed: i64,
        ledger_tag_network_nonvolatile: i64,
        ledger_tag_network_nonvolatile_compressed: i64,
        ledger_tag_network_volatile: i64,
        ledger_tag_network_volatile_compressed: i64,
        ledger_tag_media_footprint: i64,
        ledger_tag_media_footprint_compressed: i64,
        ledger_tag_media_nofootprint: i64,
        ledger_tag_media_nofootprint_compressed: i64,
        ledger_tag_graphics_footprint: i64,
        ledger_tag_graphics_footprint_compressed: i64,
        ledger_tag_graphics_nofootprint: i64,
        ledger_tag_graphics_nofootprint_compressed: i64,
        ledger_tag_neural_footprint: i64,
        ledger_tag_neural_footprint_compressed: i64,
        ledger_tag_neural_nofootprint: i64,
        ledger_tag_neural_nofootprint_compressed: i64,
        limit_bytes_remaining: u64,
        decompressions: i32,
        ledger_swapins: i64,
        ledger_tag_neural_nofootprint_total: i64,
        ledger_tag_neural_nofootprint_peak: i64,
    }
    const TASK_VM_INFO: u32 = 22;
    let mut info = TaskVmInfo::default();
    let mut count = (std::mem::size_of::<TaskVmInfo>() / std::mem::size_of::<libc::natural_t>()) as libc::mach_msg_type_number_t;
    // SAFETY: `info` is task_vm_info's layout and `count` its size in natural_t.
    let kr = unsafe { libc::task_info(libc::mach_task_self(), TASK_VM_INFO, &mut info as *mut _ as libc::task_info_t, &mut count) };
    let mb = |b: i128| (b as f64 / 1048576. * 10.).round() / 10.;
    let metal = {
        use objc2_metal::MTLDevice as _;
        objc2_metal::MTLCreateSystemDefaultDevice().map(|d| mb(d.currentAllocatedSize() as i128))
    };
    serde_json::json!({
        "ok": kr == 0,
        "footprint": mb(info.phys_footprint as i128),
        "footprint_peak": mb(info.ledger_phys_footprint_peak as i128),
        "internal": mb(info.internal as i128),
        "compressed": mb(info.compressed as i128),
        "graphics": mb(info.ledger_tag_graphics_footprint as i128),
        "graphics_compressed": mb(info.ledger_tag_graphics_footprint_compressed as i128),
        "graphics_nofootprint": mb(info.ledger_tag_graphics_nofootprint as i128),
        "media": mb(info.ledger_tag_media_footprint as i128),
        "neural": mb(info.ledger_tag_neural_footprint as i128),
        "purgeable_nonvolatile": mb(info.ledger_purgeable_nonvolatile as i128),
        "metal_allocated": metal,
        "malloc_in_use": malloc_in_use().map(|b| mb(b as i128)),
        "gpu_atlas": mb(gpui_apple::metal_renderer::gpu_bytes::now().0 as i128),
        "gpu_instances": mb(gpui_apple::metal_renderer::gpu_bytes::now().1 as i128),
        "gpu_paths": mb(gpui_apple::metal_renderer::gpu_bytes::now().2 as i128),
        // SAFETY: a counter read, thread-safe in SQLite's default serialized mode.
        "sqlite_used": mb(unsafe { rusqlite::ffi::sqlite3_memory_used() } as i128),
        "sqlite_peak": mb(unsafe { rusqlite::ffi::sqlite3_memory_highwater(0) } as i128),
    })
}

#[cfg(not(target_os = "macos"))]
fn mem() -> serde_json::Value {
    let rollup = std::fs::read_to_string("/proc/self/smaps_rollup").unwrap_or_default();
    let kb = |key: &str| rollup.lines().filter(|l| l.starts_with(key)).filter_map(|l| l.split_whitespace().nth(1)?.parse::<f64>().ok()).sum::<f64>();
    serde_json::json!({
        "private": ((kb("Private_Clean:") + kb("Private_Dirty:")) / 1024. * 10.).round() / 10.,
        // Clean pages are mostly the binary's code, which a debug build pages in as paths run.
        "dirty": (kb("Private_Dirty:") / 1024. * 10.).round() / 10.,
        "rss": (kb("Rss:") / 1024. * 10.).round() / 10.,
    })
}

#[cfg(target_os = "macos")]
/// Bytes every malloc zone holds in use: Rust, SQLite, the system frameworks and the GPU driver.
fn malloc_in_use() -> Option<usize> {
    #[repr(C)]
    #[derive(Default)]
    struct MallocStatistics {
        blocks_in_use: libc::c_uint,
        size_in_use: libc::size_t,
        max_size_in_use: libc::size_t,
        size_allocated: libc::size_t,
    }
    unsafe extern "C" {
        fn malloc_zone_statistics(zone: *mut libc::c_void, stats: *mut MallocStatistics);
    }
    let mut s = MallocStatistics::default();
    // SAFETY: a null zone asks for the sum over all zones, written into `s`.
    unsafe { malloc_zone_statistics(std::ptr::null_mut(), &mut s) };
    Some(s.size_in_use)
}

#[cfg(not(target_os = "macos"))]
fn malloc_in_use() -> Option<usize> {
    None
}

fn answer(v: serde_json::Value) {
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
            v["frames"] = json!({
                "draws": draws,
                "presents": presents,
                "draw_ms_p50_p95_max": draw_spread,
                "present_ms_p50_p95_max": present_spread,
                "present_gap_ms_p50_p95_max": gpui::draw_stats::gap_take(),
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
        "chat" => app.dev_open_chat(rest.to_string().into(), window, cx),
        "theme" => {
            if crate::theme::set_theme(rest) {
                window.refresh();
            }
        }
        "scroll" => {
            let dy = rest.parse::<f32>().unwrap_or(0.);
            app.dev_timeline().scroll_by(px(dy));
            cx.notify();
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
        "device" => {
            if let Some((key, value)) = rest.split_once('=') {
                crate::backend::device::set(key, value);
                cx.notify();
            }
        }
        "unread" => {
            if let Some((chat, msg)) = rest.split_once(':') {
                app.dev_mark_unread(chat.to_string(), msg.to_string(), cx);
            }
        }
        "lang" => crate::lang::set(rest, cx),
        "pivx" => app.dev_pivx(rest, cx),
        "views" => gpui::draw_stats::views_time(rest != "0"),
        "idle" => gpui::set_animation_idle(std::time::Duration::from_secs(rest.parse().unwrap_or(300))),
        "dump" => answer(app.dev_dump(rest)),
        "caches" => answer(app.dev_caches()),
        "mem" => answer(mem()),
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
        "move" | "click" | "rclick" | "wheel" | "swipe" | "notch" => {
            let n: Vec<f32> = rest.split(',').filter_map(|v| v.trim().parse().ok()).collect();
            let Some((&x, &y)) = n.first().zip(n.get(1)) else {
                return answer(json!({ "error": "expected x,y" }));
            };
            let at = point(px(x), px(y));
            let mut events = vec![PlatformInput::MouseMove(MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() })];
            let button = if verb == "rclick" { MouseButton::Right } else { MouseButton::Left };
            match verb {
                "click" | "rclick" => {
                    // An optional third number is the press's click count: 2 a double-click.
                    let click_count = n.get(2).map_or(1, |&c| c.max(1.) as usize);
                    events.push(PlatformInput::MouseDown(MouseDownEvent { button, position: at, click_count, ..Default::default() }));
                    events.push(PlatformInput::MouseUp(MouseUpEvent { button, position: at, click_count, ..Default::default() }));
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
                    window.dispatch_event(e, cx);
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
                    window.dispatch_event(e, cx);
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
                    window.dispatch_event(e, cx);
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
                window.dispatch_event(PlatformInput::MouseMove(MouseMoveEvent { position: at, pressed_button: None, modifiers: Modifiers::default() }), cx);
                pan(window, cx, at, dy, count as u32);
            });
        }
        "file" => app.dev_open_file(rest.into(), window, cx),
        "drop" => {
            let p: Vec<&str> = rest.split(':').collect();
            if let [what, moved, how, target] = p[..] {
                app.dev_drop(what, moved, how, target, cx);
            }
        }
        "leave" => later(window, cx, |window, cx| {
            // Just past the right edge, where macOS reports a pointer that has left.
            let position = point(window.viewport_size().width + px(1.), window.mouse_position().y);
            window.dispatch_event(PlatformInput::MouseExited(MouseExitEvent { position, pressed_button: None, modifiers: Modifiers::default() }), cx);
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
        "shot" => answer(shot()),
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
    window.dispatch_event(PlatformInput::Scroll(step), cx);
    if left > 1 {
        window.on_next_frame(move |window, cx| pan(window, cx, at, dy, left - 1));
    }
}

fn later(window: &mut Window, cx: &mut Context<VectorApp>, f: impl FnOnce(&mut Window, &mut gpui::App) + 'static) {
    cx.spawn_in(window, async move |_, cx| {
        cx.update(|window, cx| f(window, cx)).ok();
    })
    .detach();
}

#[cfg(not(any(target_os = "linux", target_os = "android")))]
fn shot() -> serde_json::Value {
    let me = std::process::id();
    let path = std::env::temp_dir().join("vector-devctl.png");
    let found = xcap::Window::all()
        .map_err(|e| e.to_string())
        .and_then(|ws| {
            ws.into_iter()
                .filter(|w| w.pid().ok() == Some(me) && !w.is_minimized().unwrap_or(false))
                .max_by_key(|w| w.width().unwrap_or(0) * w.height().unwrap_or(0))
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
fn shot() -> serde_json::Value {
    json!({ "error": "on Linux, capture with the X server (import -window)" })
}
