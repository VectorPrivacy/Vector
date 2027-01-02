//! The Performance section (Settings › Danger Zone): a benchmark that drives the client
//! through its own navigation on the account's own data for about a minute, and the hitch tally
//! kept in memory since launch. Both end in a report of counts and timings only: no names, ids or
//! message content, so it can be shared as it is.
//!
//! The benchmark is read only. It opens chats, flings a timeline, opens and closes the emoji
//! picker, switches the list's tabs, slides the drawers, opens a Community, scrolls Vector Hub
//! and the App Store and then rests; it never sends, reacts or changes a setting. Only chats and Communities with nothing unread are
//! opened, so opening one marks nothing read, and the rail's slide isn't remembered.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;
use web_time::Instant;

use gpui::{
    AsyncWindowContext, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, WeakEntity, Window, div, px,
};

use super::{Screen, VectorApp};
use crate::theme::c;
use crate::t;

#[derive(Default)]
pub(super) struct Perf {
    running: bool,
    /// The report on screen.
    pub(super) report: Option<SharedString>,
    /// Started by the launch (the emulator smoke): the report goes to the log as well.
    logged: bool,
    /// The stage on the progress card: its number, how many there are, and what it does.
    stage: Option<(usize, usize, SharedString)>,
}

/// One stretch of the benchmark: its frames' draw times, presents and the gaps between them.
struct Stretch {
    name: &'static str,
    /// The display's refresh interval, ms.
    budget: f64,
    ran: Duration,
    draws: usize,
    /// p95 and worst draw, ms.
    draw: [f64; 2],
    over: usize,
    /// p95 and worst present, ms.
    present: [f64; 2],
    /// p95 and worst gap between presents in motion (under 100 ms), ms; and the gaps over one
    /// and a half frames, a missed refresh.
    gap: [f64; 2],
    missed: usize,
    /// Texture writes, their megabytes and milliseconds; atlas pages made, and theirs.
    uploads: [f64; 5],
    /// Mean ms of each platform draw waiting for a buffer, recording and submitting, handing off.
    parts: [f64; 3],
    /// Mean per frame, in whole targets: what each kind of primitive covers, and what was redrawn.
    fill: [f64; 7],
    /// How often its moving frames fit a fast display.
    fit: Option<String>,
}

/// Android's tally of moving frames against the display's fastest rate, to measure from.
#[cfg(target_os = "android")]
type FitMark = gpui_platform::RateFit;
#[cfg(not(target_os = "android"))]
type FitMark = ();

fn fit_mark() -> FitMark {
    #[cfg(target_os = "android")]
    return gpui_platform::rate_fit();
}

fn fit_since(_mark: &FitMark) -> Option<String> {
    #[cfg(target_os = "android")]
    return gpui_platform::rate_fit().since(_mark).line();
    #[cfg(not(target_os = "android"))]
    None
}

fn q(v: &[u32], at: f64) -> f64 {
    if v.is_empty() { 0. } else { v[((v.len() - 1) as f64 * at).round() as usize] as f64 / 1000. }
}

/// Starts a stretch: what was drawn before it is dropped.
/// Past this a frame asked for isn't coming: the window is covered, minimised or elsewhere.
const UNSHOWN: Duration = Duration::from_secs(1);
/// How long a stretch waits for a window to be shown again before the run goes on without it.
const SHOWN_WAIT: Duration = Duration::from_secs(60);

/// Whether the window is still given frames. A compositor may stop them without saying so.
#[derive(Default)]
struct Shown {
    asked: Rc<Cell<Option<Instant>>>,
    missed: bool,
    gave_up: bool,
}

impl Shown {
    fn ask(&mut self, window: &mut Window) {
        match self.asked.get() {
            Some(at) => self.missed |= at.elapsed() > UNSHOWN,
            None => {
                self.asked.set(Some(Instant::now()));
                let asked = self.asked.clone();
                window.on_next_frame(move |_, _| asked.set(None));
            }
        }
    }

    fn waiting(&self) -> bool {
        self.asked.get().is_some()
    }
}

fn begin() -> (Instant, FitMark) {
    let _ = gpui::draw_stats::micros_take();
    let _ = gpui::draw_stats::uploads_take();
    let _ = gpui::draw_stats::present_parts_take();
    let _ = gpui::draw_stats::fill_take();
    (Instant::now(), fit_mark())
}

fn measure(name: &'static str, (from, fit): (Instant, FitMark), budget: f64) -> Stretch {
    let (mut draw, mut present, gap) = gpui::draw_stats::micros_take();
    let mut gap: Vec<u32> = gap.into_iter().filter(|us| *us < 100_000).collect();
    draw.sort_unstable();
    present.sort_unstable();
    gap.sort_unstable();
    Stretch {
        name,
        budget,
        ran: from.elapsed(),
        draws: draw.len(),
        draw: [q(&draw, 0.95), q(&draw, 1.)],
        over: draw.iter().filter(|us| **us as f64 / 1000. > budget).count(),
        present: [q(&present, 0.95), q(&present, 1.)],
        gap: [q(&gap, 0.95), q(&gap, 1.)],
        missed: gap.iter().filter(|us| **us as f64 / 1000. > budget * 1.5).count(),
        uploads: {
            let u = gpui::draw_stats::uploads_take().map(|v| v as f64);
            [u[0], u[1] / 1e6, u[2] / 1e6, u[3], u[4] / 1e6]
        },
        parts: {
            let (n, sums) = gpui::draw_stats::present_parts_take();
            sums.map(|d| if n == 0 { 0. } else { d.as_secs_f64() * 1e3 / f64::from(n) })
        },
        fill: gpui::draw_stats::fill_take().1,
        fit: fit_since(&fit),
    }
}

/// What the benchmark visits, picked before it starts.
struct Plan {
    hub: bool,
    chats: Vec<SharedString>,
    fling: Option<SharedString>,
    community: Option<String>,
    /// Where the window was, to go back to.
    back: Option<SharedString>,
    slim: bool,
    rail: bool,
}

async fn pause(cx: &mut AsyncWindowContext, ms: u64) {
    cx.background_executor().timer(Duration::from_millis(ms)).await;
}

/// What slows a phone down; nothing to say elsewhere.
fn power_line() -> Option<String> {
    #[cfg(target_os = "android")]
    return gpui_platform::power_state();
    #[cfg(not(target_os = "android"))]
    None
}

/// The window's refresh interval in ms (16.7 when the display doesn't say).
fn budget_ms(window: &Window, cx: &gpui::App) -> f64 {
    window.display(cx).and_then(|d| d.refresh_interval()).map_or(1000. / 60., |d| d.as_secs_f64() * 1e3)
}

fn device() -> String {
    #[cfg(target_os = "android")]
    {
        let p = |n: &std::ffi::CStr| crate::android::prop(n);
        format!(
            "{} {} · Android {} (API {})", // i18n-exempt: diagnostic report
            p(c"ro.product.manufacturer"),
            p(c"ro.product.model"),
            p(c"ro.build.version.release"),
            p(c"ro.build.version.sdk")
        ) // i18n-exempt: diagnostic report
    }
    #[cfg(target_family = "wasm")]
    {
        let ua = js_sys::Reflect::get(&js_sys::global(), &"navigator".into()) // i18n-exempt: JS global
            .and_then(|n| js_sys::Reflect::get(&n, &"userAgent".into())) // i18n-exempt: JS property
            .ok()
            .and_then(|v| v.as_string())
            .unwrap_or_default();
        format!("wasm32 · {ua}") // i18n-exempt: diagnostic report
    }
    #[cfg(not(any(target_os = "android", target_family = "wasm")))]
    {
        format!("{} {}", std::env::consts::OS, std::env::consts::ARCH) // i18n-exempt: diagnostic report
    }
}

/// The process's memory, the figures that matter on this platform, in MB.
fn memory(mem: &serde_json::Value) -> String {
    ["footprint", "graphics", "private", "dirty", "rss", "wasm", "js"]
        .iter()
        .filter_map(|k| mem.get(*k).and_then(|v| v.as_f64()).map(|v| format!("{k} {v:.0}"))) // i18n-exempt: diagnostic report
        .collect::<Vec<_>>()
        .join(", ")
}

impl VectorApp {
    /// Test builds: a launch that asked for the benchmark (`share::BENCH_ASKED`) starts it once
    /// the main screen is up.
    pub(super) fn perf_arm(window: &mut Window, cx: &mut Context<Self>) {
        // The web's Session Report is its diagnostics panel: hitches are kept from launch.
        if cfg!(target_family = "wasm") {
            gpui::hitch::keep();
        }
        if !cfg!(feature = "test-build") {
            return;
        }
        gpui::hitch::keep();
        cx.spawn_in(window, async move |this, cx| {
            loop {
                pause(cx, 1000).await;
                #[cfg(feature = "test-build")]
                if this.update_in(cx, |app, window, cx| app.dev_steps(window, cx)).is_err() {
                    return;
                }
                if !crate::share::BENCH_ASKED.load(std::sync::atomic::Ordering::Relaxed) {
                    continue;
                }
                let up = this.update(cx, |app, _| matches!(app.screen, Screen::Main) && !app.store.borrow().chats.is_empty());
                match up {
                    Ok(true) => {
                        crate::share::BENCH_ASKED.store(false, std::sync::atomic::Ordering::Relaxed);
                        // Settled after launch: the first seconds load more than any benchmark would.
                        pause(cx, 5000).await;
                        if this.update_in(cx, |app, window, cx| app.perf_bench(true, window, cx)).is_err() {
                            return;
                        }
                    }
                    Ok(false) => {}
                    Err(_) => return,
                }
            }
        })
        .detach();
    }

    #[cfg(feature = "test-build")]
    /// Runs the launch's test steps ([`crate::share::DEV_ASKED`]) up to the first `wait`.
    fn dev_steps(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let news = std::mem::take(&mut *crate::share::DEV_EVENTS.lock().unwrap_or_else(|e| e.into_inner()));
        for (name, payload) in news {
            self.on_event(crate::backend::UiEvent::Core(name, payload), window, cx);
        }
        if !matches!(self.screen, Screen::Main) || self.store.borrow().chats.is_empty() {
            return;
        }
        loop {
            let step = {
                let mut q = crate::share::DEV_ASKED.lock().unwrap_or_else(|e| e.into_inner());
                if q.is_empty() {
                    return;
                }
                q.remove(0)
            };
            log::warn!("dev step {step}"); // i18n-exempt: test build log
            let (verb, rest) = step.split_once(':').unwrap_or((step.as_str(), ""));
            match verb {
                "chat" => self.open_chat(rest.to_string().into(), window, cx),
                "play" => {
                    let open = self.open.clone();
                    let store = self.store.borrow();
                    let m = open.and_then(|o| store.chat(&o)).and_then(|c| c.messages.iter().find(|m| m.id == rest).cloned());
                    drop(store);
                    if let Some(p) = m.and_then(|m| crate::linkcard::play_of(&m)) {
                        self.play_link(rest.to_string(), p, window, cx);
                    }
                }
                "scroll" => {
                    self.timeline.scroll_by(px(rest.parse::<f32>().unwrap_or(0.)));
                    if let Some(rows) = self.timeline.visible_range() {
                        let win = window.viewport_size();
                        self.follow_rows(rows, (f32::from(win.width), f32::from(win.height)), cx);
                    }
                    crate::pane::notify_keyed(&self.panes.timeline, cx);
                }
                "wait" => return,
                #[cfg(feature = "devctl")]
                _ => crate::devctl::run(self, &step, window, cx),
                #[cfg(not(feature = "devctl"))]
                _ => {}
            }
        }
    }

    fn perf_plan(&self) -> Plan {
        let store = self.store.borrow();
        // Fixtures are never marked read, so any of them will do.
        let live = self.live;
        let quiet = |c: &vector_core::chat::SerializableChat| !live || (crate::data::unread_count(c) == 0 && c.unread_from.is_empty());
        let mut chats: Vec<_> = store
            .chats
            .iter()
            .filter(|c| store.community_of(&c.id).is_none() && store.listed(c) && !store.is_request(c) && quiet(c))
            .filter_map(|c| c.messages.last().map(|m| (c, m.at)))
            .collect();
        chats.sort_unstable_by(|a, b| b.1.cmp(&a.1));
        chats.truncate(6);
        let fling = chats.iter().max_by_key(|(c, _)| c.messages.len()).map(|(c, _)| SharedString::from(c.id.clone()));
        let community = store
            .communities
            .iter()
            .filter(|com| com.channels.iter().all(|ch| store.chat(&ch.channel_id).is_none_or(quiet)))
            .max_by_key(|com| com.members.len())
            .map(|com| com.community_id.clone());
        Plan {
            chats: chats.into_iter().map(|(c, _)| SharedString::from(c.id.clone())).collect(),
            fling,
            community,
            back: self.open.clone(),
            slim: self.is_slim,
            rail: self.slim.rail,
            // Showing an unwelcomed Hub saves a setting.
            hub: !self.hub_dot(),
        }
    }

    /// Settings' Run Benchmark, or a launch that asked for it (`logged`).
    pub(super) fn perf_bench(&mut self, logged: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.perf.running {
            self.show_toast(&t::settings_perf_busy(), cx);
            return;
        }
        self.perf.running = true;
        self.perf.logged = logged;
        self.perf.report = None;
        let plan = self.perf_plan();
        let header = self.perf_header(window, cx);
        // Counted from here in builds that don't keep the census from launch.
        gpui::hitch::keep();
        window.blur(cx);
        window.lock_input(true, cx);
        let stages: Vec<fn() -> SharedString> = {
            let mut v: Vec<fn() -> SharedString> = vec![t::settings_perf_stage_chats];
            if plan.fling.is_some() {
                v.extend([t::settings_perf_stage_fling as fn() -> SharedString, t::settings_perf_stage_emoji]);
            }
            if plan.slim {
                v.push(t::settings_perf_stage_tabs);
            }
            if plan.community.is_some() {
                v.push(t::settings_perf_stage_community);
                if plan.slim {
                    v.push(t::settings_perf_stage_drawer);
                }
            }
            if plan.slim {
                v.push(t::settings_perf_stage_rail);
            }
            if plan.hub {
                v.push(t::hub_title);
            }
            v.push(t::store_title);
            v.extend([t::settings_perf_stage_rest as fn() -> SharedString, t::settings_perf_stage_report]);
            v
        };
        let total = stages.len();
        self.perf.stage = Some((1, total, stages[0]()));
        if self.is_slim {
            self.slim_home(cx);
        } else {
            self.settings = None;
        }
        cx.notify();
        cx.spawn_in(window, async move |this, cx| {
            let mem_before = cx.background_executor().spawn(async { crate::memprobe::mem() }).await;
            let mut out: Vec<Stretch> = Vec::new();
            let mut skipped: Vec<&'static str> = Vec::new();
            let mut self_test: Vec<String> = Vec::new();
            let mut unfocused = false;
            // A service can connect at any time, not only before the header is written.
            let mut read_aloud = false;
            let power_before = power_line();
            let mut shown = Shown::default();
            let mut unshown: Vec<&'static str> = Vec::new();
            macro_rules! step {
                (|$app:ident, $window:ident, $cx:ident| $body:expr) => {
                    let (unfocused, shown, read_aloud) = (&mut unfocused, &mut shown, &mut read_aloud);
                    let done = this.update_in(cx, |$app, $window, $cx| {
                        *unfocused |= !$window.is_window_active();
                        *read_aloud |= $window.a11y_connected();
                        shown.ask($window);
                        $body
                    });
                    if done.is_err() {
                        return;
                    }
                };
            }
            macro_rules! frame {
                ($within:expr) => {{
                    let until = Instant::now() + $within;
                    loop {
                        if this.update_in(cx, |_, window, _| shown.ask(window)).is_err() {
                            return;
                        }
                        pause(cx, 50).await;
                        if !shown.waiting() || Instant::now() >= until {
                            break !shown.waiting();
                        }
                    }
                }};
            }
            // By the display's rate now: a phone's rises while things move.
            macro_rules! measured {
                ($name:expr, $at:expr) => {
                    let Ok(budget) = this.update_in(cx, |_, window, cx| budget_ms(window, cx)) else { return };
                    let stretch = measure($name, $at, budget);
                    if !frame!(UNSHOWN) || shown.missed {
                        unshown.push($name);
                    } else {
                        out.push(stretch);
                    }
                };
            }
            // The card's redraw lands before the stretch's clock starts.
            let mut at_stage = 0;
            macro_rules! stage {
                () => {
                    at_stage += 1;
                    if at_stage > 1 {
                        let n = at_stage;
                        let label = stages[(n - 1).min(total - 1)]();
                        step!(|app, _w, cx| {
                            app.perf.stage = Some((n, total, label));
                            cx.notify();
                        });
                        pause(cx, 120).await;
                    }
                    if !shown.gave_up {
                        shown.gave_up = !frame!(SHOWN_WAIT);
                    }
                    shown.missed = false;
                };
            }
            pause(cx, 1500).await;

            // Chats, one after another, back to the list between them on a phone.
            stage!();
            if plan.chats.is_empty() {
                skipped.push("chats");
            } else {
                let at = begin();
                for id in &plan.chats {
                    let id = id.clone();
                    step!(|app, window, cx| app.open_chat(id, window, cx));
                    pause(cx, 1100).await;
                    if plan.slim {
                        step!(|app, _w, cx| {
                            app.slim_leave_chat();
                            cx.notify();
                        });
                        pause(cx, 400).await;
                    }
                }
                measured!("chats", at);
            }

            // A timeline flung up through its history and back, a step every frame.
            if let Some(id) = plan.fling.clone() {
                stage!();
                step!(|app, window, cx| app.open_chat(id, window, cx));
                pause(cx, 1500).await;
                let at = begin();
                // One step a drawn frame: a timer's own tick (15.6 ms on Windows) would set the gaps.
                for dy in [-72f32, 72.] {
                    let until = Instant::now() + Duration::from_secs(3);
                    while Instant::now() < until {
                        let (tx, rx) = futures::channel::oneshot::channel();
                        step!(|app, window, cx| {
                            app.timeline.scroll_by(px(dy));
                            // As a finger's scroll: the timeline moves, nothing else changes.
                            crate::pane::notify_keyed(&app.panes.timeline, cx);
                            window.on_next_frame(move |_, _| {
                                let _ = tx.send(());
                            });
                        });
                        // A window that isn't drawing must not hold the benchmark.
                        let stall = cx.background_executor().timer(Duration::from_millis(250));
                        futures::pin_mut!(stall);
                        futures::future::select(rx, stall).await;
                    }
                }
                measured!("fling", at);

                // The GPU timed on this chat's own frame, then on canned scenes, one kind each.
                if cfg!(target_os = "android") {
                    gpui::draw_stats::ask_self_test();
                    step!(|_app, window, _cx| window.refresh());
                    for _ in 0..150 {
                        pause(cx, 200).await;
                        if let Some(lines) = gpui::draw_stats::self_test_take() {
                            self_test = lines;
                            break;
                        }
                    }
                }

                // The emoji picker over that chat's composer, opened and closed.
                stage!();
                let at = begin();
                for _ in 0..3 {
                    step!(|app, window, cx| app.toggle_picker(None, window, cx));
                    pause(cx, 900).await;
                    step!(|app, window, cx| app.close_picker(window, cx));
                    pause(cx, 700).await;
                }
                measured!("emoji picker", at); // i18n-exempt: diagnostic report
            } else {
                skipped.extend(["fling", "emoji picker"]); // i18n-exempt: diagnostic report
            }

            // The list's tabs, on a phone.
            if plan.slim {
                stage!();
                step!(|app, _w, cx| {
                    app.slim_leave_chat();
                    cx.notify();
                });
                pause(cx, 600).await;
                let at = begin();
                let mut first = None;
                for i in 0..8 {
                    step!(|app, _w, cx| {
                        let tabs = app.slim.filters();
                        first.get_or_insert(app.slim.filter);
                        app.slim.filter = tabs[(i + 1) % tabs.len()];
                        cx.notify();
                    });
                    pause(cx, 600).await;
                }
                if let Some(first) = first {
                    step!(|app, _w, cx| {
                        app.slim.filter = first;
                        cx.notify();
                    });
                }
                measured!("tabs", at);
            } else {
                skipped.push("tabs");
            }

            // A Community, its channel drawer slid out and back on a phone, then left.
            if let Some(id) = plan.community.clone() {
                stage!();
                let at = begin();
                step!(|app, window, cx| app.open_community(id, window, cx));
                pause(cx, 3000).await;
                measured!("community", at);
                if plan.slim {
                    stage!();
                    let at = begin();
                    for _ in 0..3 {
                        step!(|app, _w, cx| app.slim_bench_drawer(true, cx));
                        pause(cx, 700).await;
                        step!(|app, _w, cx| app.slim_bench_drawer(false, cx));
                        pause(cx, 700).await;
                    }
                    measured!("drawer", at);
                }
                step!(|app, _w, cx| {
                    if app.is_slim {
                        app.slim_leave_chat();
                    } else {
                        app.leave_community();
                        app.open = None;
                    }
                    cx.notify();
                });
                pause(cx, 600).await;
            } else {
                skipped.push("community");
            }

            // The community rail, folded and out again, on a phone.
            if plan.slim {
                stage!();
                let at = begin();
                for _ in 0..3 {
                    step!(|app, _w, cx| app.slim_bench_rail(!plan.rail, cx));
                    pause(cx, 700).await;
                    step!(|app, _w, cx| app.slim_bench_rail(plan.rail, cx));
                    pause(cx, 700).await;
                }
                measured!("rail", at);
            }

            // Vector Hub and the App Store, scrolled down and back a step a frame.
            // i18n-exempt: diagnostic report
            for (name, store, run) in [("hub", false, plan.hub), ("app store", true, true)] {
                if !run {
                    skipped.push(name);
                    continue;
                }
                stage!();
                step!(|app, window, cx| {
                    if store {
                        // All Apps: the Library it may open on is often too short to scroll.
                        app.show_nexus(Some(crate::nexus::View::All), window, cx);
                    } else {
                        app.show_hub(None, window, cx);
                    }
                });
                pause(cx, 3000).await;
                let at = begin();
                for dy in [-24f32, 24., -24., 24.] {
                    let until = Instant::now() + Duration::from_secs(3);
                    let mut moved = true;
                    while moved && Instant::now() < until {
                        let (tx, rx) = futures::channel::oneshot::channel();
                        step!(|app, window, cx| {
                            let scroll = if store {
                                app.nexus.as_ref().map(|n| n.scroll.clone())
                            } else {
                                app.hub.as_ref().map(|h| h.scroll.clone())
                            };
                            moved = scroll.is_some_and(|scroll| {
                                let from = scroll.offset();
                                let to = (from.y + px(dy)).clamp(-scroll.max_offset().y, px(0.));
                                scroll.set_offset(gpui::point(from.x, to));
                                to != from.y
                            });
                            crate::pane::notify_keyed(&app.panes.page, cx);
                            window.on_next_frame(move |_, _| {
                                let _ = tx.send(());
                            });
                        });
                        let stall = cx.background_executor().timer(Duration::from_millis(250));
                        futures::pin_mut!(stall);
                        futures::future::select(rx, stall).await;
                    }
                }
                measured!(name, at);
                step!(|app, _w, cx| {
                    if store {
                        app.close_nexus(cx);
                    } else {
                        app.close_hub(cx);
                    }
                });
                pause(cx, 600).await;
            }

            // Back where it started, then at rest: a still window should draw nothing.
            stage!();
            let back = plan.back.clone();
            step!(|app, window, cx| {
                match back {
                    Some(id) => app.open_chat(id, window, cx),
                    None if app.is_slim => app.slim_leave_chat(),
                    None => {
                        app.leave_community();
                        app.open = None;
                    }
                }
                cx.notify();
            });
            pause(cx, 1500).await;
            let at = begin();
            pause(cx, 10_000).await;
            measured!("rest", at);

            // Sampled before the card's redraw wakes the renderer's per-frame memory.
            let mem_after = cx.background_executor().spawn(async { crate::memprobe::mem() }).await;
            stage!();
            let mut lines = header;
            lines.push(format!("memory MB: before {}; after {}", memory(&mem_before), memory(&mem_after))); // i18n-exempt: diagnostic report
            lines.push(String::new());
            lines.push("benchmark, ms: draws are CPU, present is the GPU hand-off, gaps are from a frame to the next one it asked for".into()); // i18n-exempt: diagnostic report
            if let (Some(before), Some(after)) = (&power_before, power_line()) {
                lines.push(format!("power at start: {before}")); // i18n-exempt: diagnostic report
                lines.push(format!("power at end: {after}")); // i18n-exempt: diagnostic report
            }
            if read_aloud {
                lines.push("an accessibility service read the screen during the run: every row it reads is built again".into()); // i18n-exempt: diagnostic report
            }
            if unfocused {
                lines.push("the window lost focus during the run: frames are held to 30 a second then, so gaps measured meanwhile say nothing".into()); // i18n-exempt: diagnostic report
            }
            for s in &out {
                // Two short lines a stretch, so a phone shows each whole.
                lines.push(format!(
                    "{:<12}{:>4.1}s at {:.0} Hz: {} draws, p95 {:.1} worst {:.1}, over {}", // i18n-exempt: diagnostic report
                    s.name,
                    s.ran.as_secs_f64(),
                    1000. / s.budget,
                    s.draws,
                    s.draw[0],
                    s.draw[1],
                    s.over
                ));
                lines.push(format!(
                    "  present p95 {:.1} worst {:.1}, gap p95 {:.1} worst {:.1}, missed {}", // i18n-exempt: diagnostic report
                    s.present[0], s.present[1], s.gap[0], s.gap[1], s.missed
                ));
                lines.push(format!(
                    "  uploads {} ({:.1} MB, {:.1} ms), atlas pages {} ({:.1} ms); present mean: buffer wait {:.1}, GPU submit {:.1}, hand-off {:.1}", // i18n-exempt: diagnostic report
                    s.uploads[0], s.uploads[1], s.uploads[2], s.uploads[3], s.uploads[4], s.parts[0], s.parts[1], s.parts[2]
                ));
                let f = s.fill;
                lines.push(format!(
                    "  fill/frame in screens: quads {:.2}, shadows {:.2}, glyphs {:.2}, pictures {:.2}, paths {:.2}, blurs {:.2}; redrawn {:.0}%", // i18n-exempt: diagnostic report
                    f[0], f[1], f[2], f[3], f[4], f[5], f[6] * 100.
                ));
                if let Some(fit) = &s.fit {
                    lines.push(format!("  {fit}")); // i18n-exempt: diagnostic report
                }
            }
            if !skipped.is_empty() {
                lines.push(format!("skipped (nothing quiet to open, or a wide window): {}", skipped.join(", "))); // i18n-exempt: diagnostic report
            }
            if !unshown.is_empty() {
                lines.push(format!("not measured, the window wasn't shown (covered, minimised or on another workspace): {}", unshown.join(", "))); // i18n-exempt: diagnostic report
            }
            if !self_test.is_empty() {
                lines.push(String::new());
                lines.push("GPU self-test on the fling chat's frame, ms on the GPU:".into()); // i18n-exempt: diagnostic report
                lines.extend(self_test.into_iter().map(|l| format!("  {l}"))); // i18n-exempt: diagnostic report
            }
            lines.push(String::new());
            lines.extend(session_lines());
            let text = lines.join("\n");
            this.update_in(cx, |app, window, cx| {
                window.lock_input(false, cx);
                app.perf.stage = None;
                app.perf.running = false;
                if app.perf.logged {
                    for line in text.lines() {
                        log::info!("perf report: {line}"); // i18n-exempt: diagnostic log
                    }
                }
                app.perf.report = Some(text.into());
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// devctl: the benchmark, its report logged and kept for `dev_perf_report`.
    #[cfg(feature = "devctl")]
    pub(crate) fn dev_perf_bench(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.perf_bench(true, window, cx);
    }

    #[cfg(feature = "devctl")]
    pub(crate) fn dev_perf_report(&self) -> serde_json::Value {
        serde_json::json!({ "running": self.perf.running, "report": self.perf.report.as_ref().map(|r| r.to_string()) })
    }

    /// Settings' Session Report: the hitch tally since launch.
    pub(super) fn perf_session(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut lines = self.perf_header(window, cx);
        let mem = crate::memprobe::mem();
        lines.push(format!("memory MB: {}", memory(&mem))); // i18n-exempt: diagnostic report
        #[cfg(target_os = "android")]
        lines.extend(gpui_platform::rate_fit().line());
        lines.extend(power_line().map(|p| format!("power: {p}"))); // i18n-exempt: diagnostic report
        lines.push(String::new());
        lines.extend(session_lines());
        self.perf.report = Some(lines.join("\n").into());
        cx.notify();
    }

    /// Version, device, GPU and display: what the numbers were measured on.
    fn perf_header(&self, window: &Window, cx: &gpui::App) -> Vec<String> {
        let budget = budget_ms(window, cx);
        let gpu = window.gpu_specs().map_or_else(
            || "unknown".to_string(), // i18n-exempt: diagnostic report
            |g| format!("{} · {} {}{}", g.device_name, g.driver_name, g.driver_info, if g.is_software_emulated { " (software)" } else { "" }), // i18n-exempt: diagnostic report
        );
        let size = window.viewport_size();
        vec![
            format!("Vector perf report · {} {}", env!("CARGO_PKG_VERSION"), env!("VECTOR_COMMIT")), // i18n-exempt: diagnostic report
            format!("device: {}", device()),  // i18n-exempt: diagnostic report
            format!("gpu: {gpu}"),             // i18n-exempt: diagnostic report
            format!(
                "display: {:.0} Hz (up to {:.0}), window {:.0}x{:.0} pt at {}x, {}", // i18n-exempt: diagnostic report
                1000. / budget,
                window.display(cx).and_then(|d| d.fastest_interval()).map_or(1000. / budget, |d| 1. / d.as_secs_f64()),
                f32::from(size.width),
                f32::from(size.height),
                window.scale_factor(),
                if self.is_slim { "phone layout" } else { "wide layout" } // i18n-exempt: diagnostic report
            ),
            format!("frames reach the screen by: {}", crate::handoff::describe()), // i18n-exempt: diagnostic report
            format!(
                "frame rate: {}{}", // i18n-exempt: diagnostic report
                crate::tradeoffs::get(crate::tradeoffs::FRAMES),
                if cx.power_mode() == gpui::PowerMode::LowPower { ", saving power" } else { "" } // i18n-exempt: diagnostic report
            ),
            format!(
                "accessibility tree: {}, instances: {}", // i18n-exempt: diagnostic report
                if window.a11y_connected() { "on (no replay while it is read)" } else { "off" }, // i18n-exempt: diagnostic report
                match gpui::draw_stats::instance_transport() {
                    Some(true) => "texture",   // i18n-exempt: diagnostic report
                    Some(false) => "storage",  // i18n-exempt: diagnostic report
                    None => "unknown",         // i18n-exempt: diagnostic report
                }
            ),
        ]
    }

    pub(super) fn perf_close(&mut self, cx: &mut Context<Self>) {
        self.perf.report = None;
        cx.notify();
    }

    /// While the benchmark runs: a small card of its stage and progress. Drawn only when the
    /// stage changes, so it adds nothing to a stretch's frames but its own few quads.
    pub(super) fn perf_progress(&self) -> Option<gpui::AnyElement> {
        let (step, total, label) = self.perf.stage.clone()?;
        let done = (step - 1) as f32 / (total - 1).max(1) as f32;
        Some(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom(px(80.))
                .px(px(16.))
                .flex()
                .justify_center()
                .child(
                    div()
                        .w_full()
                        .max_w(px(360.))
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .px(px(16.))
                        .py(px(12.))
                        .rounded(px(12.))
                        .bg(c(0x161616))
                        .border_1()
                        .border_color(c(0x333333))
                        .child(
                            div()
                                .text_size(px(14.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(c(0xffffff))
                                .child(t::settings_perf_running()),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(c(0xcccccc))
                                .child(t::settings_perf_stage(label.to_string(), step.to_string(), total.to_string())),
                        )
                        .child(
                            div()
                                .h(px(4.))
                                .w_full()
                                .rounded(px(2.))
                                .bg(c(0x333333))
                                .child(div().h_full().w(gpui::relative(done)).rounded(px(2.)).bg(c(0xdddddd))),
                        )
                        .child(div().text_size(px(11.)).text_color(c(0x999999)).child(t::settings_perf_keep_open())),
                )
                .into_any_element(),
        )
    }

    /// The report over everything, scrolling, with Share (Android), Copy and Close.
    pub(super) fn perf_view(&self, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        let text = self.perf.report.clone()?;
        let app = cx.entity().downgrade();
        let button = |id: &'static str, label: SharedString, app: WeakEntity<Self>, act: fn(&mut VectorApp, &mut Context<VectorApp>)| {
            div()
                .id(id)
                .h(px(34.))
                .px(px(16.))
                .flex()
                .items_center()
                .rounded(px(6.))
                .bg(c(0x262626))
                .border_1()
                .border_color(c(0x333333))
                .text_size(px(13.))
                .text_color(c(0xffffff))
                .cursor_pointer()
                .child(label)
                .on_click(move |_, _, cx| {
                    app.update(cx, |app, cx| act(app, cx)).ok();
                })
        };
        let lines = text.lines().map(|l| div().min_h(px(14.)).child(SharedString::from(l.to_string()))).collect::<Vec<_>>();
        let mut buttons = div().flex().justify_end().gap(px(8.)).pt(px(12.));
        if cfg!(target_os = "android") {
            buttons = buttons.child(button("perf-share", t::settings_perf_share(), app.clone(), |app, _| {
                #[cfg(target_os = "android")]
                if let Some(text) = &app.perf.report {
                    crate::android::share_text(text);
                }
                #[cfg(not(target_os = "android"))]
                let _ = app;
            }));
        }
        buttons = buttons
            .child(button("perf-copy", t::settings_perf_copy(), app.clone(), |app, cx| {
                if let Some(text) = app.perf.report.clone() {
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(text.to_string()));
                    app.show_toast(&t::settings_perf_copied(), cx);
                }
            }))
            .child(button("perf-close", t::dialog_close(), app, |app, cx| app.perf_close(cx)));
        Some(
            div()
                .id("perf-backdrop")
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .bg(gpui::black().opacity(0.6))
                .occlude()
                .child(
                    div()
                        .w(gpui::relative(0.94))
                        .max_w(px(640.))
                        .max_h(gpui::relative(0.86))
                        .flex()
                        .flex_col()
                        .p(px(14.))
                        .rounded(px(10.))
                        .bg(c(0x161616))
                        .border_1()
                        .border_color(c(0x333333))
                        .child(
                            div()
                                .pb(px(8.))
                                .text_size(px(16.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(c(0xffffff))
                                .child(t::settings_perf_title()),
                        )
                        .child(
                            div()
                                .id("perf-lines")
                                .flex_1()
                                .min_h_0()
                                .overflow_y_scroll()
                                .font_family(crate::theme::MONO)
                                .text_size(px(11.))
                                .line_height(px(14.))
                                .text_color(c(0xdddddd))
                                .children(lines),
                        )
                        .child(buttons),
                )
                .into_any_element(),
        )
    }
}

/// The hitch census since launch (test builds keep it from the first frame).
fn session_lines() -> Vec<String> {
    if !gpui::hitch::counting() {
        return vec!["hitch census: off until a benchmark runs".into()]; // i18n-exempt: diagnostic report
    }
    let (ran, lines) = gpui::hitch::session();
    let mut out = vec![format!("since launch ({:.0} min), frames over {:.2} ms:", ran.as_secs_f64() / 60., gpui::hitch::budget_ms())]; // i18n-exempt: diagnostic report
    out.extend(lines);
    let keyboards = gpui::draw_stats::keyboards();
    if !keyboards.is_empty() {
        let ms = |d: std::time::Duration| d.as_secs_f64() * 1e3;
        let each: Vec<String> = keyboards.iter().map(|(tap, shown)| format!("{:.0}+{:.0}", ms(*tap), ms(*shown))).collect();
        out.push(format!("keyboard opens, ms from lift to ask + ask to shown: {}", each.join(", "))); // i18n-exempt: diagnostic report
    }
    out
}

#[cfg(test)]
mod replay_tests {
    use gpui::{div, prelude::*, px, Animation, AnimationExt as _, Context, Window};
    use std::{cell::Cell, rc::Rc, time::Duration};

    #[gpui::test]
    fn an_endless_spinner_replays_the_cards_beside_it(cx: &mut gpui::TestAppContext) {
        // Counted here, not by `draw_stats`: its totals take in every test running beside this one.
        #[derive(Clone, Default)]
        struct Counts {
            frames: Rc<Cell<u32>>,
            built: Rc<Cell<u32>>,
        }
        struct Page(Counts);
        impl Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let Counts { frames, built } = self.0.clone();
                let card = gpui::keyed("card", 1, gpui::StyleRefinement::default().w(px(100.)).h(px(100.)), move |_, _| {
                    built.set(built.get() + 1);
                    div().size_full().into_any_element()
                });
                let spin = div().size(px(10.)).with_animation("spin", Animation::new(Duration::from_millis(900)).repeat(), move |d, t| {
                    frames.set(frames.get() + 1);
                    d.opacity(t)
                });
                // Clear of the pointer, which rests at the origin.
                div().size_full().pt(px(200.)).pl(px(200.)).child(card).child(spin)
            }
        }
        // As the store's page is held: a view inside the window's root.
        struct Root(gpui::Entity<Page>);
        impl Render for Root {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().size_full().child(self.0.clone())
            }
        }
        let counts = Counts::default();
        let page = counts.clone();
        cx.add_window_view(|_, cx| Root(cx.new(|_| Page(page))));
        cx.run_until_parked();
        assert!(counts.built.get() > 0, "the card was drawn");
        counts.built.set(0);
        counts.frames.set(0);
        for _ in 0..5 {
            cx.executor().advance_clock(Duration::from_millis(100));
            cx.run_until_parked();
        }
        let (frames, built) = (counts.frames.get(), counts.built.get());
        assert!(frames > 0 && built == 0, "frames {frames}, card built {built}");
    }
}

#[cfg(test)]
mod shown_tests {
    use gpui::{div, Context, IntoElement, Render, Window};

    #[gpui::test]
    fn a_window_given_no_frames_is_told_apart(cx: &mut gpui::TestAppContext) {
        struct Page;
        impl Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
            }
        }
        let (_, cx) = cx.add_window_view(|_, _| Page);
        let mut shown = super::Shown::default();
        cx.update(|window, _| shown.ask(window));
        // The test platform runs no frame by itself, as a covered window runs none.
        std::thread::sleep(super::UNSHOWN + std::time::Duration::from_millis(50));
        cx.update(|window, _| shown.ask(window));
        assert!(shown.waiting() && shown.missed);
    }
}

#[cfg(test)]
mod read_aloud_tests {
    use gpui::{div, prelude::*, px, Context, Window};
    use std::{cell::Cell, rc::Rc, time::Duration};

    #[gpui::test]
    fn frames_between_accessibility_trees_replay_their_cards(cx: &mut gpui::TestAppContext) {
        // Counted here, not by `draw_stats`: its totals take in every test running beside this one.
        #[derive(Clone, Default)]
        struct Counts {
            frames: Rc<Cell<u32>>,
            built: Rc<Cell<u32>>,
        }
        struct Page(Counts);
        impl Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let Counts { frames, built } = self.0.clone();
                frames.set(frames.get() + 1);
                let card = gpui::keyed("card", 1, gpui::StyleRefinement::default().w(px(100.)).h(px(100.)), move |_, _| {
                    built.set(built.get() + 1);
                    div().size_full().into_any_element()
                });
                div().size_full().pt(px(200.)).pl(px(200.)).child(card)
            }
        }
        struct Root(gpui::Entity<Page>);
        impl Render for Root {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().size_full().child(self.0.clone())
            }
        }
        let counts = Counts::default();
        let held = counts.clone();
        let (root, cx) = cx.add_window_view(|_, cx| Root(cx.new(|_| Page(held))));
        let page = root.update(cx, |root, _| root.0.clone());
        let scroll = |cx: &mut gpui::VisualTestContext| {
            page.update(cx, |_, cx| {
                let id = cx.entity_id();
                gpui::App::notify_motion(cx, id);
            });
            cx.run_until_parked();
        };
        cx.update(|window, _| window.force_a11y_active());
        cx.run_until_parked();
        scroll(cx);
        counts.frames.set(0);
        counts.built.set(0);
        // Half a second of frames a refresh apart.
        for _ in 0..30 {
            cx.executor().advance_clock(Duration::from_millis(16));
            scroll(cx);
        }
        let (frames, built) = (counts.frames.get(), counts.built.get());
        assert!(frames >= 30 && built <= 1, "frames {frames}, card built {built}");
        // Once the wait is over a tree is built again, which builds the card.
        counts.built.set(0);
        cx.executor().advance_clock(Duration::from_millis(150));
        cx.run_until_parked();
        assert!(counts.built.get() >= 1, "no tree was built after the frames that went without one");
    }

    #[gpui::test]
    fn only_tree_frames_build_far_slots(cx: &mut gpui::TestAppContext) {
        struct Page(Vec<bool>);
        impl Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                // Never drawn and far down the page: near only to a screen reader.
                self.0.push(crate::lazy::Place::default().near(&gpui::ScrollHandle::new(), 5000.));
                div().size_full()
            }
        }
        let (page, cx) = cx.add_window_view(|_, _| Page(Vec::new()));
        cx.update(|window, _| window.force_a11y_active());
        cx.run_until_parked();
        let frame = |cx: &mut gpui::VisualTestContext| {
            cx.executor().advance_clock(Duration::from_millis(16));
            page.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
            page.update(cx, |page, _| page.0.last().copied())
        };
        frame(cx);
        assert_eq!(frame(cx), Some(false), "a frame between trees built a far slot");
        cx.executor().advance_clock(Duration::from_millis(150));
        cx.run_until_parked();
        assert_eq!(page.update(cx, |page, _| page.0.last().copied()), Some(true), "the tree went without it");
    }
}
