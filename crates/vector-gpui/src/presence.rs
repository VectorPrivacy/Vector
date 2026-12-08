//! Live presence on screen: the coloured dot an avatar wears, the line saying what someone is
//! doing, which people are on screen (the watch set core follows), and when this device is idle.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;

use gpui::{AnyElement, Div, Hsla, IntoElement, ParentElement, Styled, Window, div, px};
use vector_core::presence::{Activity, St, View};

use crate::data::Store;
use crate::t;
use crate::theme::c;

pub const ONLINE: u32 = 0x23a55a;
pub const IDLE: u32 = 0xf0b232;
pub const DND: u32 = 0xf23f43;
pub const OFFLINE: u32 = 0x80848e;
/// No input for this long reads as Away.
pub const IDLE_AFTER_SECS: f64 = 600.;

thread_local! {
    /// Everyone an avatar dot was drawn for since the last flush.
    static SEEN: RefCell<HashSet<String>> = RefCell::default();
    /// What core was last told: on screen, then pinned.
    static SENT: RefCell<(HashSet<String>, Vec<String>)> = RefCell::default();
    static PENDING: Cell<bool> = const { Cell::new(false) };
    static FULL: Cell<bool> = const { Cell::new(false) };
    static PINNED: RefCell<Vec<String>> = RefCell::default();
    static LIVE: Cell<bool> = const { Cell::new(false) };
}

/// Presence runs for a live account only; fixtures draw what their store holds.
pub fn set_live(live: bool) {
    LIVE.with(|l| l.set(live));
}

pub fn color(st: Option<St>) -> Hsla {
    c(match st {
        Some(St::Online) => ONLINE,
        Some(St::Idle) => IDLE,
        Some(St::Dnd) => DND,
        None => OFFLINE,
    })
}

pub fn label(view: &View) -> gpui::SharedString {
    match view.st {
        Some(St::Online) => t::presence_online(),
        Some(St::Idle) => t::presence_idle(),
        Some(St::Dnd) => t::presence_dnd(),
        None => t::presence_offline(),
    }
}

/// The dot itself, ringed in `ring` (what it sits on) so it reads cut out of the avatar.
pub fn dot(st: Option<St>, size: f32, ring: u32) -> Div {
    let inner = (size - 4.).max(4.);
    div()
        .size(px(size))
        .rounded_full()
        .bg(c(ring))
        .flex()
        .items_center()
        .justify_center()
        .child(div().size(px(inner)).rounded_full().bg(color(st)))
}

/// Mark `npub` as drawn this frame.
pub fn seen(npub: &str) {
    if npub.starts_with("npub1") {
        SEEN.with(|s| {
            let mut s = s.borrow_mut();
            if !s.contains(npub) {
                s.insert(npub.to_string());
            }
        });
    }
}

/// `avatar` with its presence dot in the corner when this device can see their presence.
pub fn avatar(store: &Store, npub: &str, size: f32, ring: u32) -> AnyElement {
    seen(npub);
    let pic = crate::ui::avatar(store, npub, size);
    let Some(view) = store.presence.get(npub).filter(|v| v.known) else { return pic };
    let d = (size * 0.34).clamp(9., 18.);
    div()
        .relative()
        .flex_shrink_0()
        .size(px(size))
        .child(pic)
        .child(dot(view.st, d, ring).absolute().right(px(-d * 0.12)).bottom(px(-d * 0.12)))
        .into_any_element()
}

/// The people watched wherever they are: the open DM partner, everyone in the call.
pub fn set_pinned(pinned: Vec<String>) {
    PINNED.with(|p| *p.borrow_mut() = pinned);
}

/// After this frame is drawn, tell core who is on screen. A `full` frame drew every pane, so what
/// it drew replaces the set; a pane drawn alone only adds to it.
pub fn after_frame(window: &Window, full: bool) {
    if !LIVE.with(Cell::get) {
        return;
    }
    FULL.with(|f| f.set(f.get() || full));
    if PENDING.with(|p| p.replace(true)) {
        return;
    }
    window.on_next_frame(move |_, _| {
        PENDING.with(|p| p.set(false));
        let full = FULL.with(|f| f.replace(false));
        let drawn: HashSet<String> = SEEN.with(|s| std::mem::take(&mut *s.borrow_mut()));
        let pinned = PINNED.with(|p| p.borrow().clone());
        let on = if full {
            drawn
        } else {
            let mut on = SENT.with(|s| s.borrow().0.clone());
            on.extend(drawn);
            on
        };
        send(on, pinned);
    });
}

fn send(on: HashSet<String>, pinned: Vec<String>) {
    let changed = SENT.with(|s| {
        let s = s.borrow();
        s.0 != on || s.1 != pinned
    });
    if !changed {
        return;
    }
    SENT.with(|s| *s.borrow_mut() = (on.clone(), pinned.clone()));
    vector_core::presence::watch(on.into_iter().collect(), pinned);
}

/// The devices someone is live on, as a reader says them: "Desktop, Mobile".
pub fn devices_line(view: &View) -> Option<String> {
    let names: Vec<String> = view
        .devices
        .iter()
        .filter_map(|d| match d.as_str() {
            "desktop" => Some(t::presence_device_desktop().to_string()),
            "phone" => Some(t::presence_device_mobile().to_string()),
            "web" => Some(t::presence_device_web().to_string()),
            _ => None,
        })
        .collect();
    (!names.is_empty()).then(|| names.join(", "))
}

/// What someone is doing, in a line: their game, their track, or the voice channel they're in.
pub fn activity_line(store: &Store, view: &View) -> Option<String> {
    if view.st.is_none() {
        return None;
    }
    for a in &view.act {
        if let Activity::Playing { name, .. } = a {
            return Some(t::presence_playing(name).to_string());
        }
    }
    for a in &view.act {
        if let Activity::Listening { title, artist, .. } = a {
            return Some(match artist {
                Some(artist) => t::presence_listening_by(artist, title).to_string(),
                None => t::presence_listening(title).to_string(),
            });
        }
    }
    let voice = view.voice.as_ref()?;
    let name = voice
        .channel_id
        .as_deref()
        .and_then(|ch| store.communities.iter().find_map(|c| c.channel(ch).map(|c| c.name.clone())));
    Some(match name {
        Some(name) => t::presence_in_voice(&name).to_string(),
        None => t::presence_in_a_voice().to_string(),
    })
}

/// Whether their game takes joiners (and if it is full): only where this device holds the
/// instance, so a private game never offers a Join to someone outside it.
pub fn joinable(view: &View) -> Option<bool> {
    let full = view.act.iter().find_map(|a| match a {
        Activity::Playing { join: Some(_), loc: Some(_), party, .. } => Some(party.is_some_and(|[n, max]| n >= max)),
        _ => None,
    })?;
    Some(full)
}

/// A track's progress, 0 to 1, and its position and length as m:ss.
pub fn track_progress(view: &View, now_ms: u64) -> Option<(f32, String, String)> {
    view.act.iter().find_map(|a| {
        let Activity::Listening { dur, .. } = a else { return None };
        if *dur == 0 {
            return None;
        }
        let pos = a.position_ms(now_ms)?;
        let mmss = |ms: u64| format!("{}:{:02}", ms / 60_000, ms / 1000 % 60);
        Some((pos as f32 / *dur as f32, mmss(pos), mmss(*dur)))
    })
}

/// The in-game lines under a game's name: details, state, then the party's size.
pub fn game_lines(view: &View) -> Vec<String> {
    let mut out = Vec::new();
    for a in &view.act {
        if let Activity::Playing { details, state, party, .. } = a {
            out.extend(details.clone());
            out.extend(state.clone());
            if let Some([n, max]) = party {
                out.push(t::presence_party(*n as i64, *max as i64).to_string());
            }
        }
    }
    out
}

// ============================================================================
// Idle
// ============================================================================

/// Seconds since the last keyboard or pointer input anywhere on the system, where the OS says.
#[cfg(target_os = "macos")]
pub fn system_idle_secs() -> Option<f64> {
    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGEventSourceSecondsSinceLastEventType(state: i32, event_type: u32) -> f64;
    }
    // kCGEventSourceStateCombinedSessionState, kCGAnyInputEventType.
    let secs = unsafe { CGEventSourceSecondsSinceLastEventType(0, u32::MAX) };
    secs.is_finite().then_some(secs)
}

#[cfg(windows)]
pub fn system_idle_secs() -> Option<f64> {
    use windows::Win32::System::SystemInformation::GetTickCount;
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
    let mut info = LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    let ok = unsafe { GetLastInputInfo(&mut info) }.as_bool();
    ok.then(|| f64::from(unsafe { GetTickCount() }.wrapping_sub(info.dwTime)) / 1000.)
}

#[cfg(not(any(target_os = "macos", windows)))]
pub fn system_idle_secs() -> Option<f64> {
    None
}

/// Whether this device reads as idle: no system input for 10 minutes, or, where the OS won't
/// say, no input to Vector for that long while its window is in the background.
pub fn idle(last_input: web_time::Instant, window_active: bool) -> bool {
    match system_idle_secs() {
        Some(secs) => secs >= IDLE_AFTER_SECS,
        None => !window_active && last_input.elapsed().as_secs_f64() >= IDLE_AFTER_SECS,
    }
}

// ============================================================================
// Fixtures
// ============================================================================

/// `VECTOR_PRESENCE`: give the fixtures' people a spread of statuses and activities to look at.
pub fn demo(store: &mut Store) {
    if std::env::var_os("VECTOR_PRESENCE").is_none() {
        return;
    }
    let now = store.now_ms();
    let npubs: Vec<String> = store.profiles.keys().cloned().collect();
    for (i, npub) in npubs.into_iter().enumerate() {
        let st = match i % 5 {
            0 | 3 => Some(St::Online),
            1 => Some(St::Idle),
            2 => Some(St::Dnd),
            _ => None,
        };
        let act = match i % 7 {
            0 => vec![Activity::Playing {
                name: "Chess".into(), // i18n-exempt: fixture data
                app: None,
                details: Some("Ranked match".into()), // i18n-exempt: fixture data
                state: Some("Round 3 of 5".into()), // i18n-exempt: fixture data
                start: Some(now - 754_000),
                end: None,
                party: Some([2, 4]),
                loc: None,
                join: None,
            }],
            3 => vec![Activity::Listening {
                title: "Midnight City".into(), // i18n-exempt: fixture data
                artist: Some("M83".into()), // i18n-exempt: fixture data
                album: Some("Hurry Up, We're Dreaming".into()), // i18n-exempt: fixture data
                dur: 243_000,
                anchor: now,
                pos: 31_000,
                paused: false,
                art: None,
                src: Some("system".into()),
                player: None,
            }],
            _ => Vec::new(),
        };
        let devices = vec![if i % 4 == 1 { "phone" } else { "desktop" }.to_string()];
        store.presence.insert(npub, View { known: true, st, mobile: i % 4 == 1, devices, act, voice: None, since: Some(now) });
    }
}
