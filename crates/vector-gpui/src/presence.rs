//! Live presence on screen: the coloured dot an avatar wears, the line saying what someone is
//! doing, which people are on screen (the watch set core follows), and when this device is idle.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;

use gpui::prelude::FluentBuilder;
use gpui::{AnyElement, Div, Hsla, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, Window, div, px};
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
    // The cut-out ring grows with the dot: 13% of its width each side, 2 px at the least.
    let inner = (size - 2. * (size * 0.13).max(2.)).max(4.);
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
    let waiting = npub == store.my_npub && store.own_dot == Some(None);
    let view = store.presence.get(npub).filter(|v| v.known);
    if view.is_none() && !waiting {
        return pic;
    }
    let d = (size * 0.34).clamp(9., 18.);
    div()
        .relative()
        .flex_shrink_0()
        .size(px(size))
        .child(pic)
        .child(div().absolute().right(px(-d * 0.12)).bottom(px(-d * 0.12)).child(dot_for(store, npub, view.and_then(|v| v.st), d, ring)))
        .into_any_element()
}

/// How long the boot spinner takes to hand over to our real dot.
const HANDOVER_MS: u64 = 260;

/// A status dot, except our own while it boots: a gray spinner until our status has synced,
/// then a quick handover where the spinner shrinks and fades as the real dot grows in.
pub fn dot_for(store: &Store, npub: &str, st: Option<St>, size: f32, ring: u32) -> AnyElement {
    let own = (npub == store.my_npub).then_some(store.own_dot).flatten();
    match own {
        Some(None) => spinner_dot(size, ring).into_any_element(),
        Some(Some(at)) if at.elapsed() < std::time::Duration::from_millis(HANDOVER_MS + 100) => {
            use gpui::AnimationExt as _;
            let key = at.duration_since(*BOOT).as_micros() as usize;
            let anim = || gpui::Animation::new(std::time::Duration::from_millis(HANDOVER_MS)).with_easing(crate::kit::bezier(0.22, 1., 0.36, 1.));
            div()
                .relative()
                .size(px(size))
                .child(
                    div().absolute().inset_0().child(
                        gpui::zoom(spinner_dot(size, ring))
                            .with_animation(("own-dot-out", key), anim(), |z, t| z.scale(1. - 0.6 * t).opacity(1. - t)),
                    ),
                )
                .child(
                    div().absolute().inset_0().child(
                        gpui::zoom(dot(st, size, ring))
                            // A touch past full size, then settled: snappy, not stiff.
                            .with_animation(("own-dot-in", key), anim(), |z, t| {
                                z.scale(0.35 + 0.65 * t + 0.08 * (t * std::f32::consts::PI).sin()).opacity(t)
                            }),
                    ),
                )
                .into_any_element()
        }
        _ => dot(st, size, ring).into_any_element(),
    }
}

static BOOT: std::sync::LazyLock<web_time::Instant> = std::sync::LazyLock::new(web_time::Instant::now);

/// Our dot while our status syncs: a gray ring turning in the dot's place.
fn spinner_dot(size: f32, ring: u32) -> Div {
    let inner = (size - 2. * (size * 0.13).max(2.)).max(4.);
    div()
        .size(px(size))
        .rounded_full()
        .bg(c(ring))
        .flex()
        .items_center()
        .justify_center()
        .child(div().size(px(inner)).child(crate::attachments::spinner(
            inner,
            (inner * 0.22).max(1.5),
            0.9,
            0.3,
            crate::theme::white_a(0.1),
            c(0x8a8a8a),
        )))
}

/// Run a presence call from a UI handler: a panic in core is logged and becomes None, never an
/// abort (a click handler can't unwind, so an escaped panic takes the whole app down).
pub fn guard<T>(what: &str, f: impl FnOnce() -> T) -> Option<T> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(v) => Some(v),
        Err(_) => {
            log::error!("[Presence] {what} panicked; ignored"); // i18n-exempt: log line
            None
        }
    }
}

/// Hand presence work to the backend: the UI thread never runs it (no crypto, database, sync or
/// publishing there), and a panic in it is logged, not an abort.
pub fn send(what: &'static str, f: impl FnOnce() + Send + 'static) {
    let _ = crate::backend::run(async move {
        guard(what, f);
    });
}

/// [`send`] for work whose answer the UI waits on.
pub fn ask<T: Send + 'static>(
    what: &'static str,
    f: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> futures::channel::oneshot::Receiver<Result<T, String>> {
    crate::backend::run(async move { guard_res(what, f) })
}

/// This account's chosen status, from the UI's mirror.
pub fn my_manual(store: &Store) -> vector_core::presence::Manual {
    store.my_presence.as_ref().map(|c| c.status_at(vector_core::clock::now_ms() / 1000)).unwrap_or_default()
}

/// [`guard`] for calls that report errors: a panic becomes one too.
pub fn guard_res<T>(what: &str, f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    guard(what, f).unwrap_or_else(|| Err(t::presence_failed().to_string()))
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
        send_watch(on, pinned);
    });
}

fn send_watch(on: HashSet<String>, pinned: Vec<String>) {
    let changed = SENT.with(|s| {
        let s = s.borrow();
        s.0 != on || s.1 != pinned
    });
    if !changed {
        return;
    }
    SENT.with(|s| *s.borrow_mut() = (on.clone(), pinned.clone()));
    let on: Vec<String> = on.into_iter().collect();
    send("watch", move || vector_core::presence::watch(on, pinned));
}

/// A device kind's icon and its name.
fn device(kind: &str) -> Option<(&'static str, gpui::SharedString)> {
    match kind {
        "desktop" => Some(("ui/device-desktop.svg", t::presence_device_desktop())),
        "phone" => Some(("ui/device-phone.svg", t::presence_device_mobile())),
        "web" => Some(("icons/globe.svg", t::presence_device_web())),
        _ => None,
    }
}

/// Their device's icon in their status colour, naming status and device on hover: None while
/// offline or when the device kind isn't shared.
pub fn device_mark(view: &View, size: f32) -> Option<AnyElement> {
    use crate::kit::Tipped as _;
    let st = view.st?;
    let (path, name) = view.devices.iter().find_map(|d| device(d))?;
    Some(
        div()
            .id("device-mark")
            .flex()
            .flex_shrink_0()
            .tip(gpui::SharedString::from(format!("{} · {name}", label(view)))) // i18n-exempt: two phrases joined
            .child(gpui::svg().path(path).size(px(size)).text_color(color(Some(st))))
            .into_any_element(),
    )
}

/// One small icon per kind of device they're online on, each naming it on hover.
pub fn device_icons(view: &View, size: f32, colour: Hsla) -> Option<Div> {
    use crate::kit::Tipped as _;
    view.st?;
    let mut seen = Vec::new();
    let icons: Vec<AnyElement> = view
        .devices
        .iter()
        .filter(|d| {
            let fresh = !seen.contains(d);
            seen.push(*d);
            fresh
        })
        .filter_map(|d| device(d))
        .map(|(path, name)| {
            div()
                .id(gpui::SharedString::from(format!("device-{path}")))
                .flex()
                .tip(name)
                .child(gpui::svg().path(path).size(px(size)).text_color(colour))
                .into_any_element()
        })
        .collect();
    (!icons.is_empty()).then(|| div().flex().items_center().gap(px(4.)).children(icons))
}

/// A profile's live status, centred under its name: the dot and its word (and devices), then
/// what they're doing. `invisible` is our own Invisible, which reads as such rather than Offline.
/// The activity line with its icon; an App Store game's opens its page through `open`.
pub fn activity_row(store: &Store, view: &View, id: &'static str, size: f32, open: Option<OpenStore>) -> Option<gpui::Stateful<Div>> {
    let (icon, line) = activity(store, view)?;
    let game = store_game(store, view);
    let row = div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(6.))
        .min_w_0()
        .text_size(px(size))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .child(icon.el(size + 2., crate::theme::white_a(0.6)))
        .child(div().truncate().child(line));
    Some(match (game, open) {
        (Some(game), Some(open)) => row.cursor_pointer().hover(|d| d.opacity(0.8)).on_click(move |_, w, cx| {
            cx.stop_propagation();
            open(game.id.clone(), w, cx)
        }),
        _ => row,
    })
}

/// Opens an App Store listing by id.
pub type OpenStore = std::rc::Rc<dyn Fn(String, &mut Window, &mut gpui::App)>;

pub fn profile_lines(store: &Store, view: &View, invisible: bool, open: Option<OpenStore>) -> Div {
    let head = if invisible { t::presence_invisible().to_string() } else { label(view).to_string() };
    // Tucked under the status text, with the room below it, before the badges.
    let mut col = div()
        .mt(px(2.))
        .mb(px(8.))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(2.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(px(13.))
                .text_color(crate::theme::white_a(0.65))
                .child(head)
                .children(device_icons(view, 13., crate::theme::white_a(0.55))),
        );
    if let Some(row) = activity_row(store, view, "profile-activity", 14., open) {
        col = col.child(row);
    }
    for l in game_lines(view) {
        col = col.child(div().text_size(px(12.5)).text_color(crate::theme::white_a(0.6)).child(l));
    }
    if let Some((frac, at, len)) = track_progress(view, store.now_ms()) {
        col = col.child(
            div()
                .mt(px(4.))
                .w(px(220.))
                .flex()
                .items_center()
                .gap(px(8.))
                .text_size(px(11.))
                .text_color(crate::theme::white_a(0.45))
                .child(at)
                .child(
                    div()
                        .flex_1()
                        .h(px(3.))
                        .rounded(px(2.))
                        .bg(crate::theme::white_a(0.1))
                        .child(div().h_full().rounded(px(2.)).bg(c(ONLINE)).w(gpui::relative(frac.clamp(0., 1.)))),
                )
                .child(len),
        );
    }
    col
}

/// What someone is doing, in a line: their game, their track, or the call they're in.
pub fn activity_line(store: &Store, view: &View) -> Option<String> {
    activity(store, view).map(|(_, line)| line)
}

/// The icon before an activity: one of ours, or an App Store game's own.
#[derive(Clone)]
pub enum Icon {
    Svg(&'static str),
    Pic(std::path::PathBuf),
}

impl Icon {
    pub fn el(&self, size: f32, colour: Hsla) -> AnyElement {
        match self {
            Icon::Svg(path) => gpui::svg().path(*path).size(px(size)).flex_shrink_0().text_color(colour).into_any_element(),
            Icon::Pic(path) => crate::pic::img(path.clone()).size(px(size)).flex_shrink_0().rounded(px(size * 0.22)).into_any_element(),
        }
    }
}

/// An App Store game someone is playing, as this viewer's own catalogue lists it.
pub struct StoreGame {
    pub id: String,
    pub name: String,
    pub icon: Option<std::path::PathBuf>,
}

/// The listing behind their game, when it came from the App Store and this device knows it:
/// its name and icon come from here, never from what they sent.
pub fn store_game(store: &Store, view: &View) -> Option<StoreGame> {
    let id = view.act.iter().find_map(|a| match a {
        Activity::Playing { store: Some(id), .. } => Some(id.clone()),
        _ => None,
    })?;
    let app = crate::backend::market::find(&id).or_else(|| store.fixture_market.iter().find(|a| a.id == id).cloned())?;
    let icon = app.icon_cached.as_deref().map(std::path::PathBuf::from).map(|p| if p.is_relative() { store.media_root.join(p) } else { p });
    Some(StoreGame { id, name: app.name, icon })
}

/// [`activity_line`] with the icon that goes before it.
pub fn activity(store: &Store, view: &View) -> Option<(Icon, String)> {
    if view.st.is_none() {
        return None;
    }
    for a in &view.act {
        if let Activity::Playing { name, .. } = a {
            if let Some(game) = store_game(store, view) {
                let icon = game.icon.map(Icon::Pic).unwrap_or(Icon::Svg("icons/gamepad.svg"));
                return Some((icon, t::presence_playing(&game.name).to_string()));
            }
            return Some((Icon::Svg("icons/gamepad.svg"), t::presence_playing(name).to_string()));
        }
    }
    for a in &view.act {
        if let Activity::Listening { title, artist, .. } = a {
            return Some((
                Icon::Svg("ui/call-headset.svg"),
                match artist {
                    Some(artist) => t::presence_listening_by(artist, title).to_string(),
                    None => t::presence_listening(title).to_string(),
                },
            ));
        }
    }
    if let Some(voice) = view.voice.as_ref() {
        // A name only where this viewer holds the channel: everyone else learns no more than
        // "a voice channel".
        let name = voice_channel(store, voice).map(|(_, name)| name);
        return Some((
            Icon::Svg("ui/call.svg"),
            match name {
                Some(name) => t::presence_in_voice(&name).to_string(),
                None => t::presence_in_a_voice().to_string(),
            },
        ));
    }
    view.call.then(|| (Icon::Svg("ui/call.svg"), t::presence_in_a_call().to_string()))
}

/// The voice channel someone is in, when this viewer can open it: (community, name).
pub fn voice_channel(store: &Store, voice: &vector_core::presence::VoiceAt) -> Option<(String, String)> {
    let ch = voice.channel_id.as_deref()?;
    store.communities.iter().find_map(|c| c.channel(ch).filter(|chan| chan.readable).map(|chan| (c.community_id.clone(), chan.name.clone())))
}

/// Where a Join button takes this viewer into someone's voice channel: (community, channel).
pub fn voice_join(store: &Store, view: &View) -> Option<(String, String)> {
    view.st?;
    let voice = view.voice.as_ref()?;
    let (community, _) = voice_channel(store, voice)?;
    Some((community, voice.channel_id.clone()?))
}

/// A Join button: a full game greys it out, and its caller adds the click only when not full.
pub fn join_button(id: &'static str, full: bool) -> gpui::Stateful<Div> {
    let label = if full { t::presence_join_full() } else { t::presence_join() };
    div()
        .id(id)
        .mt(px(6.))
        .h(px(26.))
        .px(px(14.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(6.))
        .text_size(px(12.5))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .when(full, |d| d.bg(crate::theme::white_a(0.05)).text_color(crate::theme::white_a(0.35)))
        .when(!full, |d| d.bg(c(ONLINE)).text_color(c(0x000000)).cursor_pointer().hover(|d| d.opacity(0.9)))
        .child(label)
}

/// What a chosen status shows as: Online follows this device's idle.
pub fn st_of(m: vector_core::presence::Manual, idle: bool) -> Option<St> {
    use vector_core::presence::Manual;
    match m {
        Manual::Invisible => None,
        Manual::Dnd => Some(St::Dnd),
        Manual::Idle => Some(St::Idle),
        Manual::Auto if idle => Some(St::Idle),
        Manual::Auto => Some(St::Online),
    }
}

/// An avatar with a given dot, whatever they publish: a status previewed before it's saved.
pub fn avatar_as(store: &Store, npub: &str, size: f32, ring: u32, st: Option<St>) -> AnyElement {
    let pic = crate::ui::avatar(store, npub, size);
    let d = (size * 0.34).clamp(9., 18.);
    div()
        .relative()
        .flex_shrink_0()
        .size(px(size))
        .child(pic)
        .child(dot(st, d, ring).absolute().right(px(-d * 0.12)).bottom(px(-d * 0.12)))
        .into_any_element()
}

/// An avatar with a dot only while they're on: rosters, where a gray dot on every offline
/// member would be noise.
pub fn avatar_on(store: &Store, npub: &str, size: f32, ring: u32) -> AnyElement {
    seen(npub);
    let pic = crate::ui::avatar(store, npub, size);
    let waiting = npub == store.my_npub && store.own_dot == Some(None);
    let st = store.presence.get(npub).filter(|v| v.known).and_then(|v| v.st);
    if st.is_none() && !waiting {
        return pic;
    }
    let d = (size * 0.34).clamp(9., 18.);
    div()
        .relative()
        .flex_shrink_0()
        .size(px(size))
        .child(pic)
        .child(div().absolute().right(px(-d * 0.12)).bottom(px(-d * 0.12)).child(dot_for(store, npub, st, d, ring)))
        .into_any_element()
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
                store: None,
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
        store.presence.insert(npub, View { known: true, st, mobile: i % 4 == 1, devices, act, voice: None, call: i % 9 == 4, since: Some(now) });
    }
}

#[cfg(test)]
mod tests {
    use gpui::AssetSource as _;

    /// Every icon status draws is one the app ships: "icons/" is the shared Tauri folder and
    /// "ui/" this client's own, and a path in the wrong one draws nothing at all.
    #[test]
    fn status_icons_resolve() {
        let src = include_str!("presence.rs");
        let mut paths: Vec<&str> = src
            .split('"')
            .filter(|s| (s.starts_with("icons/") || s.starts_with("ui/")) && s.ends_with(".svg"))
            .collect();
        paths.dedup();
        assert!(!paths.is_empty());
        for p in paths {
            assert!(crate::assets::Assets.load(p).ok().flatten().is_some(), "{p} isn't in the app's assets");
        }
    }
}
