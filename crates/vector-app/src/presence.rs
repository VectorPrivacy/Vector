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

/// The cut-out ring grows with the dot: 13% of its width each side, 2 px at the least.
fn inner_size(size: f32) -> f32 {
    (size - 2. * (size * 0.13).max(2.)).max(4.)
}

/// The shape a status wears: where someone is, in their status colour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Badge {
    #[default]
    Dot,
    Phone,
    Web,
    Gamepad,
}

impl Badge {
    /// The shape of the device in use, which is listed first. A desktop keeps the dot.
    pub fn of(view: &View) -> Self {
        match view.devices.first().filter(|_| view.st.is_some()).map(String::as_str) {
            Some("handheld") => Badge::Gamepad,
            Some("web") => Badge::Web,
            Some("phone") => Badge::Phone,
            _ => Badge::Dot,
        }
    }
}

/// The dot itself, ringed in `ring` (what it sits on) so it reads cut out of the avatar.
pub fn dot(st: Option<St>, badge: Badge, size: f32, ring: u32) -> Div {
    let inner = inner_size(size);
    match badge {
        Badge::Phone if st.is_some() => return phone(color(st), size, ring),
        Badge::Web if st.is_some() => return globe(color(st), size, ring),
        Badge::Gamepad if st.is_some() => return pad(color(st), size, ring),
        _ => {}
    }
    div()
        .size(px(size))
        .rounded_full()
        .bg(c(ring))
        .flex()
        .items_center()
        .justify_center()
        .child(div().size(px(inner)).rounded_full().bg(color(st)))
}

/// A phone in the status colour: taller than the dot, so its ring spills past top and bottom.
fn phone(colour: Hsla, size: f32, ring: u32) -> Div {
    let w = (inner_size(size) * 0.9).round();
    let h = (w * 1.5).round();
    let corner = w * 0.22;
    glyph("ui/status-phone.svg", (w, h), corner, colour, size, ring)
}

/// A globe in the status colour, a touch wider than the dot so its lines stay open.
fn globe(colour: Hsla, size: f32, ring: u32) -> Div {
    let d = (inner_size(size) * 1.3).round();
    glyph("ui/status-web.svg", (d, d), d / 2., colour, size, ring)
}

/// The Controller Binds gamepad, filled: wider than the dot so its buttons stay open.
fn pad(colour: Hsla, size: f32, ring: u32) -> Div {
    let w = (inner_size(size) * 1.5).round();
    let h = (w * 16. / 22.).round();
    glyph("ui/status-pad.svg", (w, h), h * 0.4, colour, size, ring)
}

/// A `w` by `h` shape centred on the dot's footprint, inside its own cut-out ring.
fn glyph(path: &'static str, (w, h): (f32, f32), corner: f32, colour: Hsla, size: f32, ring: u32) -> Div {
    let edge = (size * 0.13).max(1.5).round();
    let (outer_w, outer_h) = (w + 2. * edge, h + 2. * edge);
    div().relative().size(px(size)).child(
        div()
            .absolute()
            .left(px((size - outer_w) / 2.))
            .top(px((size - outer_h) / 2.))
            .w(px(outer_w))
            .h(px(outer_h))
            .rounded(px(edge + corner))
            .bg(c(ring))
            .flex()
            .items_center()
            .justify_center()
            // A light theme writes accent icons in black: paint this one as the dot's fill instead.
            .child(crate::kit::lit(gpui::svg().path(path).w(px(w)).h(px(h)).text_color(gpui::shaded(colour)))),
    )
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
    avatar_with(store, npub, size, ring, (size * 0.34).clamp(9., 18.))
}

/// [`avatar`] with a dot `d` wide: a small avatar whose default dot would read as a speck.
pub fn avatar_with(store: &Store, npub: &str, size: f32, ring: u32, d: f32) -> AnyElement {
    seen(npub);
    let pic = crate::ui::avatar(store, npub, size);
    let waiting = npub == store.my_npub && store.own_dot == Some(None);
    let view = store.presence.get(npub).filter(|v| v.known);
    if view.is_none() && !waiting {
        return pic;
    }
        div()
        .relative()
        .flex_shrink_0()
        .size(px(size))
        .child(pic)
        .child(div().absolute().right(px(-d * 0.12)).bottom(px(-d * 0.12)).child(dot_for(store, npub, view.and_then(|v| v.st), view.map(Badge::of).unwrap_or_default(), d, ring)))
        .into_any_element()
}

/// How long the boot spinner takes to hand over to our real dot.
const HANDOVER_MS: u64 = 260;

/// A status dot, except our own while it boots: a gray spinner until our status has synced,
/// then a quick handover where the spinner shrinks and fades as the real dot grows in.
pub fn dot_for(store: &Store, npub: &str, st: Option<St>, badge: Badge, size: f32, ring: u32) -> AnyElement {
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
                        gpui::zoom(dot(st, badge, size, ring))
                            // A touch past full size, then settled: snappy, not stiff.
                            .with_animation(("own-dot-in", key), anim(), |z, t| {
                                z.scale(0.35 + 0.65 * t + 0.08 * (t * std::f32::consts::PI).sin()).opacity(t)
                            }),
                    ),
                )
                .into_any_element()
        }
        _ => dot(st, badge, size, ring).into_any_element(),
    }
}

static BOOT: std::sync::LazyLock<web_time::Instant> = std::sync::LazyLock::new(web_time::Instant::now);

/// Our dot while our status syncs: a gray ring turning in the dot's place.
fn spinner_dot(size: f32, ring: u32) -> Div {
    let inner = inner_size(size);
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

fn device_name(kind: &str) -> Option<gpui::SharedString> {
    match kind {
        "desktop" => Some(t::presence_device_desktop()),
        "phone" => Some(t::presence_device_mobile()),
        "web" => Some(t::presence_device_web()),
        "handheld" => Some(t::presence_device_handheld()),
        _ => None,
    }
}

/// What a badge says in words, for hover and screen readers: the status and each kind of device.
/// `invisible` is our own Invisible, which reads as such rather than Offline.
pub fn badge_words(view: &View, invisible: bool) -> gpui::SharedString {
    let status = if invisible { t::presence_invisible() } else { label(view) };
    let mut names: Vec<gpui::SharedString> = Vec::new();
    for name in view.devices.iter().filter(|_| view.st.is_some()).filter_map(|d| device_name(d)) {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    if names.is_empty() {
        return status;
    }
    let names: Vec<&str> = names.iter().map(|n| n.as_ref()).collect();
    format!("{status} · {}", names.join(", ")).into() // i18n-exempt: phrases joined
}

/// Whether their card is a call's: it carries its own heading, so no line goes above it.
pub fn calling(view: &View) -> bool {
    view.st.is_some() && !playing(view) && (view.voice.is_some() || view.call)
}

/// The activity line with its icon; an App Store game's opens its page through `open`.
pub fn activity_row(store: &Store, view: &View, id: &'static str, size: f32, open: Option<OpenStore>) -> Option<gpui::Stateful<Div>> {
    if calling(view) {
        return None;
    }
    let (icon, mut line) = activity(store, view)?;
    // The card below names the track; this line names where it plays.
    if !playing(view) {
        if let Some((_, service)) = play_link(view) {
            line = t::presence_listening_on(service).to_string();
        }
    }
    let game = store_game(store, view);
    let row = div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(6.))
        .min_w_0()
        .text_size(px(size))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .when(playing(view), |d| d.text_color(c(crate::theme::ACCENT)))
        .child(icon.el(size + 2., if playing(view) { c(crate::theme::ACCENT) } else { crate::theme::white_a(0.6) }))
        .child(div().truncate().child(line));
    Some(match (game, open) {
        (Some(game), Some(open)) => row.cursor_pointer().hover(|d| d.opacity(0.8)).on_click(move |_, w, cx| {
            cx.stop_propagation();
            open(game.id.clone(), w, cx)
        }),
        _ => row,
    })
}

/// Whether their line is a game: drawn in the theme's accent, as something to tap.
pub fn playing(view: &View) -> bool {
    view.st.is_some() && view.act.iter().any(|a| matches!(a, Activity::Playing { .. }))
}

/// Their track, when it is what they're shown doing: a game, a voice channel or a call
/// outranks music, and activities replace each other rather than share a card.
pub fn track(view: &View) -> Option<&Activity> {
    if view.st.is_none() || view.voice.is_some() || view.call || view.act.iter().any(|a| matches!(a, Activity::Playing { .. })) {
        return None;
    }
    view.act.iter().find(|a| matches!(a, Activity::Listening { .. }))
}

/// A quiet button beside Join: the game's App Store page.
pub fn view_game_button(id: &'static str) -> gpui::Stateful<Div> {
    quiet_button(id, t::presence_view_game())
}

fn quiet_button(id: &'static str, label: gpui::SharedString) -> gpui::Stateful<Div> {
    let (line, cut) = crate::kit::fit_line(label.clone());
    let cut_tip = crate::kit::cut_tip(cut, label);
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
        .bg(crate::theme::white_a(0.08))
        .text_color(c(0xffffff))
        .cursor_pointer()
        .hover(|d| d.bg(crate::theme::white_a(0.12)))
        .min_w_0()
        .overflow_hidden()
        .tooltip(cut_tip)
        .child(line)
}

/// Opens an App Store listing by id.
pub type OpenStore = std::rc::Rc<dyn Fn(String, &mut Window, &mut gpui::App)>;

pub fn profile_lines(store: &Store, view: &View, invisible: bool, open: Option<OpenStore>) -> Option<Div> {
    let row = activity_row(store, view, "profile-activity", 14., open);
    if row.is_none() && !invisible {
        return None;
    }
    // Tucked under the status text, with the room below it, before the badges.
    let mut col = div().mt(px(2.)).mb(px(8.)).flex().flex_col().items_center().gap(px(2.));
    // The badge says the rest; Invisible looks like Offline there, so it keeps its word.
    if invisible {
        col = col.child(div().text_size(px(13.)).text_color(crate::theme::white_a(0.65)).child(t::presence_invisible()));
    }
    Some(col.children(row.map(|r| r.max_w(px(320.)))))
}

/// The Rich Presence card: a dense rectangle holding a square icon, a title (scrolling when
/// too long), the lines that wrap, a track's progress and the Join button. A call's card has
/// its own heading; a game's or track's sits under the activity line. None when idle.
pub fn rich_card(store: &Store, view: &View, width: f32, bg: u32, join: Option<AnyElement>, view_game: Option<AnyElement>) -> Option<Div> {
    view.st?;
    const ICON: f32 = 52.;
    const PAD: f32 = 10.;
    const GAP: f32 = 10.;
    let text_w = width - 2. * PAD - ICON - GAP;
    let soft = crate::theme::white_a(0.62);
    // Each line a step dimmer than the one above, so stacked gray lines read apart.
    let dim = crate::theme::white_a(0.44);
    let faint = crate::theme::white_a(0.36);
    let tile = |face: AnyElement| {
        let radius = ICON * 0.225;
        div()
            .relative()
            .size(px(ICON))
            .flex_shrink_0()
            .rounded(px(radius))
            .overflow_hidden()
            .bg(c(0x161616))
            .flex()
            .items_center()
            .justify_center()
            .child(face)
            .child(div().absolute().inset_0().rounded(px(radius)).border_1().border_color(crate::theme::white_a(0.07)))
    };
    let glyph = |path: &'static str| gpui::svg().path(path).size(px(ICON * 0.5)).text_color(crate::theme::white_a(0.55)).into_any_element();
    let mut lines = div().flex_1().min_w_0().flex().flex_col().gap(px(1.));
    let mut icon;
    let mut heading = None;
    if let Some(Activity::Playing { name, details, state, party, .. }) = view.act.iter().find(|a| matches!(a, Activity::Playing { .. })) {
        let game = store_game(store, view);
        let steam = steam_game(view);
        let held = view.act.iter().find_map(|a| match a {
            Activity::Playing { app: Some(app), .. } => local_icon(app),
            _ => None,
        });
        let pic = game.as_ref().and_then(|g| g.icon.clone()).or(held).or_else(|| steam.as_ref().and_then(|s| s.tile.clone().or_else(|| s.icon.clone())));
        icon = match pic {
            Some(p) => tile(gpui::StyledImage::object_fit(crate::pic::img(p).size_full(), gpui::ObjectFit::Cover).into_any_element()),
            None => tile(glyph("icons/gamepad.svg")),
        };
        // A Steam game wears Steam's mark on the tile's corner.
        if steam.is_some() {
            let badge = ICON * 0.36;
            icon = div().relative().flex_shrink_0().child(icon).child(
                div()
                    .absolute()
                    .right(px(-badge * 0.22))
                    .bottom(px(-badge * 0.22))
                    .size(px(badge))
                    .rounded_full()
                    .bg(c(bg))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(gpui::svg().path("ui/steam.svg").size(px(badge * 0.78)).text_color(c(0xffffff))),
            );
        }
        let title = game.map(|g| g.name).or_else(|| steam.map(|s| s.name)).unwrap_or_else(|| name.clone());
        lines = lines.child(marquee("rp-title", title, 13.5, gpui::FontWeight::SEMIBOLD, c(0xffffff), text_w, bg));
        lines = lines.children(details.clone().map(|d| div().text_size(px(12.5)).line_height(px(16.)).text_color(soft).child(d)));
        lines = lines.children(state.clone().map(|s| div().text_size(px(12.)).line_height(px(16.)).text_color(dim).child(s)));
        if let Some([n, max]) = party {
            lines = lines.child(div().mt(px(1.)).text_size(px(11.5)).line_height(px(15.)).text_color(faint).child(t::presence_party(*n as i64, *max as i64)));
        }
    } else if calling(view) {
        heading = Some(div().text_size(px(12.)).line_height(px(15.)).font_weight(gpui::FontWeight::SEMIBOLD).text_color(soft).child(t::presence_in_a_call()));
        // A name only where this viewer holds the channel.
        let name = view.voice.as_ref().and_then(|v| voice_channel(store, v)).map(|(_, name)| name);
        let (path, title, kind) = match (name, view.voice.is_some()) {
            (Some(name), _) => ("icons/volume-max.svg", name, Some(t::presence_voice_channel())),
            (None, true) => ("icons/volume-max.svg", t::presence_voice_channel().to_string(), None),
            (None, false) => ("ui/call.svg", t::presence_private_call().to_string(), None),
        };
        icon = tile(glyph(path));
        lines = lines.child(marquee("rp-title", title, 13.5, gpui::FontWeight::SEMIBOLD, c(0xffffff), text_w, bg));
        lines = lines.children(kind.map(|k| div().w_full().truncate().text_size(px(12.5)).line_height(px(16.)).text_color(soft).child(k)));
    } else if let Some(Activity::Listening { title, artist, album, art, .. }) = track(view) {
        let remote = || art.as_ref().and_then(|a| a.url.as_deref()).and_then(remote_cover);
        icon = match art.as_ref().and_then(|a| a.file.as_deref()).and_then(held_cover) {
            Some(img) => tile(crate::pic::img(img).size_full().into_any_element()),
            None => match remote() {
                // Services' covers are shown as given: rounded 8 px, nothing drawn over them.
                Some(path) => div()
                    .size(px(ICON))
                    .flex_shrink_0()
                    .rounded(px(8.))
                    .overflow_hidden()
                    .child(gpui::StyledImage::object_fit(crate::pic::img(path).size_full(), gpui::ObjectFit::Contain)),
                None => tile(glyph("ui/call-headset.svg")),
            },
        };
        lines = lines.child(marquee("rp-title", title.clone(), 13.5, gpui::FontWeight::SEMIBOLD, c(0xffffff), text_w, bg));
        // Only the title scrolls; the gray lines truncate.
        let gray = |text: String, size: f32, colour: Hsla| div().w_full().truncate().text_size(px(size)).line_height(px((size * 1.3).round())).text_color(colour).child(text);
        lines = lines.children(artist.clone().map(|a| gray(a, 12.5, soft)));
        lines = lines.children(album.clone().map(|a| gray(a, 12., dim)));
    } else {
        return None;
    }
    let mut card = div()
        .w(px(width))
        .p(px(PAD))
        .flex()
        .flex_col()
        .gap(px(8.))
        .rounded(px(12.))
        .bg(c(bg))
        .border_1()
        .border_color(crate::theme::white_a(0.06))
        .children(heading)
        .child(div().flex().items_center().gap(px(GAP)).child(icon).child(lines));
    if let Some((frac, at, len)) = track_progress(view, store.now_ms()) {
        card = card.child(
            div()
                .flex()
                .flex_col()
                .gap(px(3.))
                .child(
                    div()
                        .h(px(3.))
                        .w_full()
                        .rounded(px(2.))
                        .bg(crate::theme::white_a(0.1))
                        .child(div().h_full().rounded(px(2.)).bg(c(ONLINE)).w(gpui::relative(frac.clamp(0., 1.)))),
                )
                .child(div().flex().justify_between().text_size(px(10.5)).line_height(px(12.)).text_color(dim).child(at).child(len)),
        );
    }
    let buttons = join.is_some() || view_game.is_some();
    Some(card.when(buttons, |d| {
        let cell = |b: AnyElement| div().flex().flex_grow(1.).min_w_0().child(b);
        let join = join.map(|b| div().flex().flex_grow(1.).flex_shrink_0().child(b));
        d.child(div().flex().flex_wrap().gap(px(8.)).children(join).children(view_game.map(cell)))
    }))
}

/// The file a track from someone's Vector player names, by hash.
pub fn track_file(view: &View) -> Option<String> {
    match track(view)? {
        Activity::Listening { art: Some(art), .. } => art.file.clone(),
        _ => None,
    }
}

thread_local! {
    static COVERS_ASKED: RefCell<HashSet<String>> = RefCell::default();
    /// Where each resolved track was shared with us: (message, chat), a DM's first.
    static TRACKS_AT: RefCell<std::collections::HashMap<String, (String, String)>> = RefCell::default();
}

/// Where we hold a track someone is playing, once looked up: its message and chat.
pub fn track_at(file: &str) -> Option<(String, String)> {
    TRACKS_AT.with(|t| t.borrow().get(file).cloned())
}

pub fn set_track_at(file: String, at: (String, String)) {
    TRACKS_AT.with(|t| t.borrow_mut().insert(file, at));
}

/// "Show Track": a quiet button under a track's progress, to the message we hold it in.
pub fn show_track_button(id: &'static str) -> gpui::Stateful<Div> {
    quiet_button(id, t::presence_show_track())
}

/// True the first time `file`'s cover is asked for this session: each is looked up once.
pub fn cover_asked(file: &str) -> bool {
    COVERS_ASKED.with(|a| {
        let mut a = a.borrow_mut();
        if a.len() > 256 {
            a.clear();
        }
        a.insert(file.to_string())
    })
}

/// The cover of a file this device holds, by its hash (a chat attachment's id): read from its
/// own tags, so nothing about the image ever travels in a status.
fn held_cover(file: &str) -> Option<std::sync::Arc<gpui::RenderImage>> {
    let media = crate::media::shared();
    let media = media.try_borrow().ok()?;
    media.audio.tags(file).and_then(|t| t.cover.clone())
}

thread_local! {
    /// Listening covers by URL: a path once on disk, `None` while fetching or after a failure.
    static REMOTE_COVERS: std::cell::RefCell<std::collections::HashMap<String, Option<std::path::PathBuf>>> = Default::default();
}

/// A streaming service's cover named by someone's Listening slot. The first sight asks the
/// backend to fetch it (through the media proxy when that's on); `presence_cover` brings it in.
fn remote_cover(url: &str) -> Option<std::path::PathBuf> {
    REMOTE_COVERS.with(|m| {
        let mut m = m.borrow_mut();
        if let Some(hit) = m.get(url) {
            return hit.clone();
        }
        if m.len() >= 256 {
            m.clear();
        }
        m.insert(url.to_string(), None);
        let url = url.to_string();
        let _ = crate::backend::run(async move {
            let fetched = if vector_core::presence::steam::art_ok(&url) {
                crate::backend::images::steam_art(&url).await
            } else {
                crate::backend::images::music_cover(&url).await
            };
            if let Ok(path) = fetched {
                vector_core::emit_event("presence_cover", &serde_json::json!({ "url": url, "path": path }));
            }
        });
        None
    })
}

/// A fetched cover arrived: true when it's new, so the cards showing it redraw.
pub fn cover_ready(url: &str, path: &str) -> bool {
    REMOTE_COVERS.with(|m| {
        let mut m = m.borrow_mut();
        let path = Some(std::path::PathBuf::from(path));
        if m.get(url) == Some(&path) {
            return false;
        }
        m.insert(url.to_string(), path);
        true
    })
}

/// The status line a presence view carries, as a profile holds it.
pub fn status_of_view(text: Option<&str>, emoji: &[[String; 2]]) -> Option<Box<vector_core::profile::Status>> {
    let title = text.filter(|t| !t.trim().is_empty())?;
    Some(Box::new(vector_core::profile::Status {
        title: title.to_string(),
        purpose: "general".into(),
        url: String::new(),
        emoji_tags: emoji.iter().map(|[shortcode, url]| vector_core::types::EmojiTag { shortcode: shortcode.clone(), url: url.clone() }).collect(),
    }))
}

/// Where their track plays on its streaming service, and the service's name.
pub fn play_link(view: &View) -> Option<(String, &'static str)> {
    match track(view)? {
        Activity::Listening { link: Some(link), .. } => {
            let link = vector_core::presence::music::canonical_link(link)?;
            let service = vector_core::presence::music::service_of_link(&link)?;
            Some((link, service.name()))
        }
        _ => None,
    }
}

/// A quiet button on a song's card: the track on its streaming service.
/// Spotify's brand rules ask for its icon beside its metadata: their white mark, unaltered, at
/// least 21 px, with half its height clear around it.
pub fn play_on_button(id: &'static str, service: &'static str) -> gpui::Stateful<Div> {
    let label = t::presence_play_on(service);
    if service != vector_core::presence::music::Service::Spotify.name() {
        return quiet_button(id, label);
    }
    const MARK: f32 = 21.;
    let (line, cut) = crate::kit::fit_line(label.clone());
    let cut_tip = crate::kit::cut_tip(cut, label);
    div()
        .id(id)
        .mt(px(6.))
        .h(px(MARK * 2.))
        .px(px(MARK / 2.))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(MARK / 2.))
        .rounded(px(6.))
        .text_size(px(12.5))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .bg(crate::theme::white_a(0.08))
        .text_color(c(0xffffff))
        .cursor_pointer()
        .hover(|d| d.bg(crate::theme::white_a(0.12)))
        .min_w_0()
        .overflow_hidden()
        .tooltip(cut_tip)
        .child(gpui::svg().path("ui/spotify.svg").size(px(MARK)).flex_shrink_0().text_color(c(0xffffff)))
        .child(line)
}

/// A Mini App's icon this device already holds, by the package hash its slot names: a game
/// opened here (from a chat, say) draws its own icon even off the App Store.
fn local_icon(app: &str) -> Option<std::path::PathBuf> {
    if app.len() != 64 || !app.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let dir = vector_core::get_app_data_dir().ok()?.join("cache").join("miniapp_icons");
    let app = app.to_ascii_lowercase();
    // Vector Web keeps a package's icon in its own format.
    let exts: &[&str] = if cfg!(target_family = "wasm") { &["png", "jpg", "webp", "gif"] } else { &["png"] };
    exts.iter().map(|ext| dir.join(format!("xdc-{app}.{ext}"))).find(|p| held(p))
}

/// A cached picture is on this device: Vector Web's cache is an index, not a filesystem.
fn held(p: &std::path::Path) -> bool {
    #[cfg(target_family = "wasm")]
    return crate::backend::images::store::has(p);
    #[cfg(not(target_family = "wasm"))]
    p.is_file()
}

/// One line of text that never wraps: as is when it fits, otherwise scrolling left on a loop,
/// with a pause at its start and both edges faded into the card.
fn marquee(id: &'static str, text: String, size: f32, weight: gpui::FontWeight, colour: Hsla, avail: f32, bg: u32) -> AnyElement {
    use gpui::AnimationExt as _;
    let line_h = (size * 1.3).round();
    // A generous width estimate: a copy's box is this wide, so the loop's seam never overlaps.
    let est = text.chars().count() as f32 * size * 0.58;
    if est <= avail {
        return div().w_full().truncate().text_size(px(size)).line_height(px(line_h)).font_weight(weight).text_color(colour).child(text).into_any_element();
    }
    const GAP: f32 = 32.;
    const SPEED: f32 = 30.;
    const EDGE: f32 = 14.;
    let span = est + GAP;
    let secs = span / SPEED;
    let hold = 1.6 / (secs + 1.6);
    let copy = |t: String| div().w(px(span)).flex_shrink_0().whitespace_nowrap().child(t);
    let fade = |left: bool| {
        let (a, b) = if left { (c(bg), c(bg).opacity(0.)) } else { (c(bg).opacity(0.), c(bg)) };
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .w(px(EDGE))
            .when(left, |d| d.left_0())
            .when(!left, |d| d.right_0())
            .bg(gpui::linear_gradient(90., gpui::linear_color_stop(a, 0.), gpui::linear_color_stop(b, 1.)))
    };
    div()
        .relative()
        .w_full()
        .h(px(line_h))
        .overflow_hidden()
        .text_size(px(size))
        .line_height(px(line_h))
        .font_weight(weight)
        .text_color(colour)
        .child(
            div().absolute().top_0().left_0().flex().child(copy(text.clone())).child(copy(text)).with_animation(
                id,
                gpui::Animation::new(std::time::Duration::from_secs_f32(secs + 1.6)).repeat(),
                move |d, t| {
                    let run = ((t - hold) / (1. - hold)).max(0.);
                    d.left(px(-span * run))
                },
            ),
        )
        // The left edge fades in once the title moves off, and out before the next copy's
        // first letter reaches it, so the title starts and lands clear.
        .child(fade(true).with_animation(
            (id, 1usize),
            gpui::Animation::new(std::time::Duration::from_secs_f32(secs + 1.6)).repeat(),
            move |d, t| {
                let run = (t - hold) / (1. - hold);
                let gone = ((span * (1. - run) - EDGE) / (2. * EDGE)).clamp(0., 1.);
                d.opacity((run * 12.).clamp(0., 1.).min(gone))
            },
        ))
        .child(fade(false))
        .into_any_element()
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

/// A Steam game someone is playing, named and drawn from its AppID by this viewer alone: the
/// store's name, and pictures from this computer's Steam when it has the game, else Steam's CDN.
pub struct SteamGame {
    pub app: u32,
    pub name: String,
    /// The 32 px icon, for lines and lists.
    pub icon: Option<std::path::PathBuf>,
    /// Larger art for the Rich Presence tile.
    pub tile: Option<std::path::PathBuf>,
    /// Their SteamID, when they let friends join through Steam.
    pub sid: Option<String>,
}

thread_local! {
    /// Steam's own pictures on this computer, by AppID: looked up once.
    static LOCAL_ART: RefCell<std::collections::HashMap<u32, (Option<std::path::PathBuf>, Option<std::path::PathBuf>)>> = RefCell::default();
}

fn local_steam_art(app: u32) -> (Option<std::path::PathBuf>, Option<std::path::PathBuf>) {
    use vector_core::presence::steam::Art;
    LOCAL_ART.with(|m| {
        m.borrow_mut()
            .entry(app)
            .or_insert_with(|| {
                let get = |k| crate::steam::local_art(app, k);
                (get(Art::Icon), get(Art::Portrait).or_else(|| get(Art::Header)))
            })
            .clone()
    })
}

pub fn steam_game(view: &View) -> Option<SteamGame> {
    let (app, sent, sid, join) = view.act.iter().find_map(|a| match a {
        Activity::Playing { steam: Some(app), name, sid, join, .. } => Some((*app, name, sid, join)),
        _ => None,
    })?;
    let info = crate::backend::steamapps::info(app);
    let (local_icon, local_tile) = local_steam_art(app);
    let remote = |url: Option<&String>| url.and_then(|u| remote_cover(u));
    let icon = local_icon.or_else(|| remote(info.as_ref().and_then(|i| i.icon.as_ref())));
    let tile = local_tile.or_else(|| remote(info.as_ref().and_then(|i| i.portrait.as_ref().or(i.header.as_ref()))));
    Some(SteamGame {
        app,
        name: info.map(|i| i.name).unwrap_or_else(|| sent.clone()),
        icon,
        tile,
        sid: sid.clone().filter(|_| join.as_deref() == Some("steam")),
    })
}

/// A Steam game's 32 px icon: this computer's Steam's, else the CDN's once fetched.
pub fn steam_icon(app: u32) -> Option<std::path::PathBuf> {
    local_steam_art(app).0.or_else(|| crate::backend::steamapps::info(app).and_then(|i| i.icon).and_then(|u| remote_cover(&u)))
}

/// "View on Steam": in the Steam client when it's installed here, else the store's web page.
pub fn steam_store_link(app: u32) -> String {
    use vector_core::presence::steam;
    if crate::steam::root().is_some() { steam::store_uri(app) } else { steam::store_url(app) }
}

/// "Join on Steam": their profile in this computer's Steam client, where Steam's own Join is.
pub fn steam_join_link(game: &SteamGame) -> Option<String> {
    crate::steam::root()?;
    vector_core::presence::steam::profile_uri(game.sid.as_deref()?)
}

pub fn view_on_steam_button(id: &'static str) -> gpui::Stateful<Div> {
    quiet_button(id, t::presence_view_on_steam())
}

pub fn join_on_steam_button(id: &'static str) -> gpui::Stateful<Div> {
    div()
        .id(id)
        .mt(px(6.))
        .h(px(26.))
        .px(px(14.))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .rounded(px(6.))
        .text_size(px(12.5))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .bg(c(ONLINE))
        .text_color(c(0xffffff))
        .cursor_pointer()
        .hover(|d| d.opacity(0.85))
        .flex_shrink_0()
        .child(gpui::svg().path("ui/steam.svg").size(px(13.)).flex_shrink_0().text_color(c(0xffffff)))
        .child(t::presence_join_on_steam())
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
    // Only a file that's there: a missing one would draw an empty tile, not the controller.
    let icon = app
        .icon_cached
        .as_deref()
        .map(std::path::PathBuf::from)
        .map(|p| if p.is_relative() { store.media_root.join(p) } else { p })
        .filter(|p| held(p));
    Some(StoreGame { id, name: app.name, icon })
}

/// The line under someone's name: what they're doing outranks their status line, which shows
/// only when they do nothing. `Err` is the status line; empty for neither.
pub fn headline(store: &Store, npub: &str) -> Result<(Icon, String), String> {
    if store.stream_hidden(npub) {
        return Err(String::new());
    }
    if let Some(doing) = store.presence.get(npub).and_then(|v| activity(store, v)) {
        return Ok(doing);
    }
    Err(store.profiles.get(npub).map(|p| crate::profile::status_title(p)).unwrap_or_default())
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
            if let Some(game) = steam_game(view) {
                let icon = game.icon.map(Icon::Pic).unwrap_or(Icon::Svg("icons/gamepad.svg"));
                return Some((icon, t::presence_playing(&game.name).to_string()));
            }
            return Some((Icon::Svg("icons/gamepad.svg"), t::presence_playing(name).to_string()));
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
    if view.call {
        return Some((Icon::Svg("ui/call.svg"), t::presence_in_a_call().to_string()));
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
    None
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
    let (line, cut) = crate::kit::fit_line(label.clone());
    let cut_tip = crate::kit::cut_tip(cut, label);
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
        .min_w_0()
        .overflow_hidden()
        .tooltip(cut_tip)
        .child(line)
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
    let badge = store.presence.get(npub).map(Badge::of).unwrap_or_default();
    div()
        .relative()
        .flex_shrink_0()
        .size(px(size))
        .child(pic)
        .child(div().absolute().right(px(-d * 0.12)).bottom(px(-d * 0.12)).child(dot(st, badge, d, ring)))
        .into_any_element()
}

/// An avatar with a dot only while they're on: rosters, where a gray dot on every offline
/// member would be noise.
pub fn avatar_on(store: &Store, npub: &str, size: f32, ring: u32) -> AnyElement {
    seen(npub);
    let pic = crate::ui::avatar(store, npub, size);
    let waiting = npub == store.my_npub && store.own_dot == Some(None);
    let view = store.presence.get(npub).filter(|v| v.known);
    let st = view.and_then(|v| v.st);
    if st.is_none() && !waiting {
        return pic;
    }
    // Rosters sit dense: the dot is a little larger there to read at a glance.
    let d = (size * 0.4).clamp(10., 18.);
    div()
        .relative()
        .flex_shrink_0()
        .size(px(size))
        .child(pic)
        .child(div().absolute().right(px(-d * 0.12)).bottom(px(-d * 0.12)).child(dot_for(store, npub, st, view.map(Badge::of).unwrap_or_default(), d, ring)))
        .into_any_element()
}

/// Whether their game takes joiners (and if it is full). A `shared` game offers Join only
/// where this device holds its instance; `members` lets anyone else ask to join.
pub fn joinable(npub: &str, view: &View) -> Option<bool> {
    let (join, full) = view.act.iter().find_map(|a| match a {
        Activity::Playing { join: Some(j), loc: Some(_), party, .. } => Some((j.as_str(), party.is_some_and(|[n, max]| n >= max))),
        _ => None,
    })?;
    (join != "shared" || held_game(npub, view).is_some()).then_some(full)
}

/// Someone's game, in an instance this device holds: its app message, and the chat it is shown
/// in (none for a guest seat whose invite is gone).
#[derive(Clone, Debug, PartialEq)]
pub struct HeldGame {
    pub msg: String,
    pub chat: Option<String>,
}

/// A miss is asked again after this long: the game's message may land after their status.
const HELD_RETRY_MS: u64 = 60_000;

thread_local! {
    /// Per player: the `loc` last looked up, what it matched, and when it was asked.
    static HELD_GAMES: RefCell<std::collections::HashMap<String, (String, Option<HeldGame>, u64)>> = RefCell::default();
}

fn game_loc(view: &View) -> Option<&str> {
    view.act.iter().find_map(|a| match a {
        Activity::Playing { join: Some(_), loc: Some(l), .. } => Some(l.as_str()),
        _ => None,
    })
}

/// Where we hold the instance `npub` is playing, once looked up.
pub fn held_game(npub: &str, view: &View) -> Option<HeldGame> {
    let loc = game_loc(view)?;
    HELD_GAMES.with(|m| m.borrow().get(npub).filter(|(l, ..)| l == loc).and_then(|(_, g, _)| g.clone()))
}

/// The `loc` to look up for `npub` now, if any: a new one, or a miss old enough to retry.
pub fn held_lookup_due(npub: &str, view: &View) -> Option<String> {
    let loc = game_loc(view)?;
    let now = vector_core::clock::now_ms();
    HELD_GAMES.with(|m| {
        let mut m = m.borrow_mut();
        let due = match m.get(npub) {
            Some((l, hit, at)) => l != loc || (hit.is_none() && now.saturating_sub(*at) >= HELD_RETRY_MS),
            None => true,
        };
        if !due {
            return None;
        }
        if m.len() > 512 {
            m.clear();
        }
        let hit = m.get(npub).filter(|(l, ..)| l == loc).and_then(|(_, g, _)| g.clone());
        m.insert(npub.to_string(), (loc.to_string(), hit, now));
        Some(loc.to_string())
    })
}

/// Another account's lookups match nothing of this one's.
pub fn forget_held_games() {
    HELD_GAMES.with(|m| m.borrow_mut().clear());
}

pub fn set_held_game(npub: &str, loc: &str, game: Option<HeldGame>) {
    HELD_GAMES.with(|m| {
        if let Some(e) = m.borrow_mut().get_mut(npub).filter(|(l, ..)| l == loc) {
            e.1 = game;
        }
    });
}

/// The Rich Presence card's View Game for a game we hold that isn't on the App Store: its
/// message, where it was shared.
pub fn held_game_at(npub: &str, view: &View) -> Option<(String, String)> {
    let g = held_game(npub, view)?;
    Some((g.msg, g.chat?))
}

/// A track's progress, 0 to 1, and its position and length as m:ss.
pub fn track_progress(view: &View, now_ms: u64) -> Option<(f32, String, String)> {
    let a = track(view)?;
    let Activity::Listening { dur, .. } = a else { return None };
    if *dur == 0 {
        return None;
    }
    let pos = a.position_ms(now_ms)?;
    let mmss = |ms: u64| format!("{}:{:02}", ms / 60_000, ms / 1000 % 60);
    Some((pos as f32 / *dur as f32, mmss(pos), mmss(*dur)))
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

#[cfg(target_os = "linux")]
#[path = "idle_linux.rs"]
mod idle_linux;

#[cfg(target_os = "linux")]
pub fn system_idle_secs() -> Option<f64> {
    idle_linux::idle_secs(std::time::Duration::from_secs_f64(IDLE_AFTER_SECS))
}

#[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
pub fn system_idle_secs() -> Option<f64> {
    None
}

/// No system reports controllers as input, so whoever reads them says when one was used.
static PAD_INPUT: std::sync::Mutex<Option<web_time::Instant>> = std::sync::Mutex::new(None);

pub fn pad_input() {
    *PAD_INPUT.lock().unwrap_or_else(|e| e.into_inner()) = Some(web_time::Instant::now());
}

pub fn pad_idle_secs() -> Option<f64> {
    PAD_INPUT.lock().unwrap_or_else(|e| e.into_inner()).map(|at| at.elapsed().as_secs_f64())
}

/// Seconds since a person last touched this device, for what must not mistake an open window for
/// somebody reading it. `None` where nothing can tell.
pub fn input_idle_secs() -> Option<f64> {
    #[cfg(target_os = "linux")]
    let system = idle_linux::idle_secs(std::time::Duration::from_secs(5));
    #[cfg(not(target_os = "linux"))]
    let system = system_idle_secs();
    let own = gpui::last_input().map(|at| at.elapsed().as_secs_f64());
    [system, pad_idle_secs(), own].into_iter().flatten().reduce(f64::min)
}

/// A gap this long without input, then some, means somebody moved to this device.
const PAUSE_SECS: f64 = 120.;

/// Notices this device being picked up again, well before a pause counts as Away.
#[derive(Default)]
pub struct Pickup {
    paused: bool,
    looked: Option<web_time::SystemTime>,
}

impl Pickup {
    /// `input` is the seconds since the last input, where anything tells. The clock is the wall's,
    /// so time asleep counts as a pause.
    pub fn look(&mut self, input: Option<f64>, now: web_time::SystemTime) -> bool {
        let slept = self.looked.replace(now).and_then(|at| now.duration_since(at).ok()).is_some_and(|gap| gap.as_secs_f64() >= PAUSE_SECS);
        let was = std::mem::take(&mut self.paused) || slept;
        self.paused = input.map_or(was, |secs| secs >= PAUSE_SECS);
        was && !self.paused
    }
}

/// Whether this device reads as idle: no keyboard, pointer or controller input for 10 minutes.
/// Where the OS won't say (`system`), Vector's own input stands in while it is in the background.
pub fn idle(system: Option<f64>, pad: Option<f64>, own: f64, window_active: bool) -> bool {
    let quiet = |secs: f64| secs >= IDLE_AFTER_SECS;
    match system {
        Some(secs) => quiet(pad.map_or(secs, |p| p.min(secs))),
        None => !window_active && quiet(own) && pad.is_none_or(quiet),
    }
}

#[cfg(test)]
mod idle_tests {
    use super::{IDLE_AFTER_SECS as T, PAUSE_SECS, Pickup, idle};

    #[test]
    fn input_after_a_pause_picks_the_device_up() {
        let start = web_time::SystemTime::now();
        let at = |secs| start + std::time::Duration::from_secs(secs);
        let mut p = Pickup::default();
        assert!(!p.look(Some(1.), at(0)), "steady use is nothing new");
        assert!(!p.look(Some(PAUSE_SECS), at(30)));
        assert!(p.look(Some(2.), at(60)));
        assert!(!p.look(Some(2.), at(90)), "once per pause");
        // Asleep between two looks, then used: or only later.
        assert!(p.look(Some(1.), at(4000)));
        assert!(!p.look(Some(3000.), at(9000)));
        assert!(p.look(Some(1.), at(9030)));
        assert!(!p.look(None, at(9060)), "nothing tells");
    }

    #[test]
    fn a_controller_in_use_is_not_away() {
        assert!(!idle(Some(T + 1.), Some(1.), T + 1., false));
        assert!(!idle(None, Some(1.), T + 1., false));
    }

    #[test]
    fn input_anywhere_is_not_away() {
        assert!(!idle(Some(1.), None, T + 1., false));
        assert!(!idle(Some(1.), Some(T + 1.), T + 1., false));
    }

    #[test]
    fn a_game_left_alone_is_away() {
        assert!(idle(Some(T), None, 0., true));
        assert!(idle(Some(T + 1.), Some(T), 0., false));
        assert!(idle(None, Some(T), T, false));
    }

    #[test]
    fn without_the_system_vector_in_front_is_never_away() {
        assert!(!idle(None, None, T + 1., true));
        assert!(idle(None, None, T + 1., false));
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
    // `VECTOR_PRESENCE=game` / `music`: everyone shows that card, to look at it anywhere;
    // `away-game`: that game while Away; `voice` / `call`: in a voice channel or a private call.
    let only = std::env::var("VECTOR_PRESENCE").unwrap_or_default();
    let game_id = store.fixture_market.first().map(|a| a.id.clone());
    // `VECTOR_PRESENCE_GAME=name|details|state` and `VECTOR_PRESENCE_TRACK=title|artist|album|ms`:
    // real metadata for review shots.
    let parts = |var: &str| std::env::var(var).ok().map(|v| v.split('|').map(str::to_string).collect::<Vec<_>>());
    let game = parts("VECTOR_PRESENCE_GAME");
    let track = parts("VECTOR_PRESENCE_TRACK");
    // `VECTOR_PRESENCE_FILE=<audio file>`: the track names that file by hash, read here as if
    // held, so its cover resolves as a viewer's would; `VECTOR_PRESENCE_FILE_AT=<message>|<chat>`
    // adds Show Track to it.
    let file = std::env::var_os("VECTOR_PRESENCE_FILE").and_then(|p| {
        let bytes = std::fs::read(&p).ok()?;
        let hash = vector_core::crypto::sha256_hex(&bytes);
        crate::media::shared().borrow_mut().audio.want_tags(&hash, &crate::audio::AudioInputSpec::File(p.into()));
        if let Some([msg, chat]) = parts("VECTOR_PRESENCE_FILE_AT").and_then(|v| <[String; 2]>::try_from(v).ok()) {
            set_track_at(hash.clone(), (msg, chat));
        }
        Some(hash)
    });
    let field = |p: &Option<Vec<String>>, i: usize, or: &str| p.as_ref().and_then(|p| p.get(i).cloned()).unwrap_or_else(|| or.to_string());
    let voice_at = store.communities.iter().flat_map(|c| c.channels.iter()).find(|ch| ch.view == "voice" && ch.readable).map(|ch| ch.channel_id.clone());
    let npubs: Vec<String> = store.profiles.keys().cloned().collect();
    for (i, npub) in npubs.into_iter().enumerate() {
        let i = match only.as_str() {
            "game" | "away-game" => 0,
            "music" => 3,
            "steam" => 6,
            "voice" | "call" => 5,
            _ => i,
        };
        let st = match i % 5 {
            0 | 3 => Some(St::Online),
            1 => Some(St::Idle),
            2 => Some(St::Dnd),
            _ => None,
        };
        let st = if only == "away-game" { Some(St::Idle) } else { st };
        let act = match i % 7 {
            0 => vec![Activity::Playing {
                name: field(&game, 0, "Chess"), // i18n-exempt: fixture data
                app: None,
                store: game_id.clone(),
                details: Some(field(&game, 1, "Ranked match against the club champion, best of five")), // i18n-exempt: fixture data
                state: Some(field(&game, 2, "Round 3 of 5")), // i18n-exempt: fixture data
                start: Some(now - 754_000),
                end: None,
                party: Some([2, 4]),
                loc: Some("demo".into()), // i18n-exempt: fixture data
                join: Some("members".into()), // i18n-exempt: fixture data
                steam: None,
                sid: None,
            }],
            // `VECTOR_PRESENCE=steam`: a Steam game; `VECTOR_PRESENCE_STEAM=<appid>` picks it.
            6 => vec![Activity::Playing {
                name: field(&game, 0, "Barony"), // i18n-exempt: fixture data
                app: None,
                store: None,
                details: None,
                state: None,
                start: Some(now - 1_254_000),
                end: None,
                party: None,
                loc: None,
                join: Some("steam".into()), // i18n-exempt: fixture data
                steam: Some(std::env::var("VECTOR_PRESENCE_STEAM").ok().and_then(|v| v.parse().ok()).unwrap_or(371_970)),
                sid: vector_core::presence::steam::sid_of_account(1),
            }],
            3 => vec![Activity::Listening {
                title: field(&track, 0, "Midnight City (Extended Version, Remastered for the Anniversary Edition)"), // i18n-exempt: fixture data
                artist: Some(field(&track, 1, "M83")), // i18n-exempt: fixture data
                album: Some(field(&track, 2, "Hurry Up, We're Dreaming")), // i18n-exempt: fixture data
                dur: field(&track, 3, "243000").parse().unwrap_or(243_000),
                anchor: now,
                pos: 74_000,
                paused: false,
                art: file.clone().map(|f| vector_core::presence::wire::Art { th: None, url: None, file: Some(f) }),
                src: Some("system".into()),
                player: None,
                link: None,
            }],
            _ => Vec::new(),
        };
        let devices = vec![match i % 4 {
            1 => "phone",
            2 => "web",
            3 => "handheld",
            _ => "desktop",
        }
        .to_string()];
        store.presence.insert(npub, View { known: true, st, mobile: i % 4 == 1, devices, act, voice: (only == "voice").then(|| vector_core::presence::VoiceAt { channel_id: voice_at.clone(), ..Default::default() }), call: only == "call" || i % 9 == 4, since: Some(now), text: None, emoji: Vec::new() });
    }
}

#[cfg(test)]
mod tests {
    use gpui::AssetSource as _;

    #[test]
    fn badge_follows_the_devices() {
        use super::{Badge, St, View};
        let of = |devices: &[&str], st| Badge::of(&View { st, devices: devices.iter().map(|d| d.to_string()).collect(), ..Default::default() });
        let on = Some(St::Online);
        assert_eq!(of(&["phone"], on), Badge::Phone);
        assert_eq!(of(&["web"], on), Badge::Web);
        assert_eq!(of(&["web", "phone"], on), Badge::Web);
        assert_eq!(of(&["handheld", "desktop"], on), Badge::Gamepad);
        assert_eq!(of(&["phone", "desktop"], on), Badge::Phone);
        assert_eq!(of(&["desktop", "handheld", "phone"], on), Badge::Dot);
        assert_eq!(of(&[], on), Badge::Dot);
        assert_eq!(of(&["web"], None), Badge::Dot);
    }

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

    /// Under a name, an activity always beats the status line; the line shows only when idle.
    #[test]
    fn an_activity_outranks_the_status_line() {
        use vector_core::presence::{Activity, St, View};
        let mut store = crate::data::Store::from_fixtures(std::path::Path::new(crate::FIXTURES)).unwrap();
        let npub = store.profiles.keys().find(|n| **n != store.my_npub).cloned().unwrap();
        store.profiles.edit().get_mut(&npub).unwrap().status = super::status_of_view(Some("Testing Stuff"), &[]);
        store.presence.insert(npub.clone(), View { known: true, st: Some(St::Idle), ..Default::default() });
        assert_eq!(super::headline(&store, &npub).err().as_deref(), Some("Testing Stuff"));
        let game = Activity::Playing {
            name: "Vexel".into(),
            app: None,
            store: None,
            details: None,
            state: None,
            start: None,
            end: None,
            party: None,
            loc: None,
            join: None,
            steam: None,
            sid: None,
        };
        store.presence.insert(npub.clone(), View { known: true, st: Some(St::Idle), act: vec![game], ..Default::default() });
        let (_, line) = super::headline(&store, &npub).ok().expect("the game shows");
        assert!(line.contains("Vexel"), "{line}");
    }

    #[test]
    fn music_gives_way_to_every_other_activity() {
        use vector_core::presence::{Activity, St, View};
        let song = Activity::Listening {
            title: "Song".into(),
            artist: None,
            album: None,
            dur: 200_000,
            anchor: 0,
            pos: 0,
            paused: false,
            art: None,
            src: None,
            player: None,
            link: Some("https://open.spotify.com/track/4uLU6hMCjMI75M1A2tKUQC".into()),
        };
        let game = Activity::Playing {
            name: "Game".into(),
            app: None,
            store: None,
            details: None,
            state: None,
            start: None,
            end: None,
            party: None,
            loc: None,
            join: None,
            steam: None,
            sid: None,
        };
        let view = |act: Vec<Activity>, call: bool| View { known: true, st: Some(St::Online), act, call, ..Default::default() };
        assert!(super::track(&view(vec![song.clone()], false)).is_some());
        assert!(super::play_link(&view(vec![song.clone()], false)).is_some());
        for busy in [view(vec![song.clone(), game.clone()], false), view(vec![game, song.clone()], false), view(vec![song], true)] {
            assert!(super::track(&busy).is_none());
            assert!(super::play_link(&busy).is_none());
            assert!(super::track_progress(&busy, 1_000).is_none());
        }
    }
}
