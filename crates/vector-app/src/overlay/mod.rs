//! The in-game overlay: Vector drawn over a game, never inside it. Summoned with a hotkey the
//! game can't see, it holds your profile and status, your call, your chats, invites and
//! captures; closed, only the widgets you keep over the game remain. The host (a Mini App
//! window today, any game window later) supplies a surface and a [`Game`]; nothing here knows
//! which.

mod ask;
mod voice;
mod compose;
pub mod front;
pub mod host;
mod hub;
mod hud;
mod library;
mod posts;
pub mod keys;
pub mod layout;
pub use ask::ask_voice;

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::Focusable;
use crate::lang::LangFonts;
use gpui::{AnyElement, App, Context, Entity, FocusHandle, Pixels, SharedString, Size, WeakEntity, Window, div, px, size};
use web_time::Instant;

use crate::composer::TextInput;
use layout::{Cfg, Layout, Saved, Widget};

/// What the overlay is open over.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Game {
    /// The host's handle for it (a Mini App window's label).
    pub label: String,
    pub name: String,
    /// Keys the game's own layout: its package hash or App Store id.
    pub app_id: String,
    /// It speaks sendUpdate or realtime: others can be invited in.
    pub multiplayer: bool,
    pub chat_id: String,
    pub message_id: String,
    pub topic: Option<String>,
    pub store: Option<String>,
    /// A Steam game's AppID: its invites send your Steam profile.
    pub steam: Option<u32>,
}

impl Game {
    /// The names the on/off switch knows it by: the lasting one first.
    pub fn switch_keys(&self) -> [&str; 2] {
        [self.store.as_deref().unwrap_or(&self.app_id), &self.app_id]
    }
}

/// Whether this build draws an overlay over desktop games. A phone's opens only from its own
/// button, which also holds the game's Quit, so it has no switch.
pub const SUPPORTED: bool = cfg!(any(target_os = "linux", target_os = "macos", windows));

pub fn enabled() -> bool {
    !saved().borrow().off
}

/// The main switch: off takes every overlay down, with its shortcuts and replay.
pub fn set_enabled(on: bool) {
    let saved = saved();
    saved.borrow_mut().off = !on;
    saved.borrow().save();
    host::changed();
}

/// Turns one game's overlay on or off.
pub fn switch_game(key: &str, hash: Option<&str>, name: &str, on: bool) {
    let saved = saved();
    saved.borrow_mut().switch(key, hash, name, on);
    saved.borrow().save();
    host::changed();
}

pub fn forget_game(key: &str) {
    let saved = saved();
    saved.borrow_mut().forget(key);
    saved.borrow().save();
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Voice,
    Chats,
    Invite,
    Capture,
}

impl Tab {
    fn icon(self) -> &'static str {
        match self {
            Tab::Voice => "icons/headphones.svg",
            Tab::Chats => "icons/chats.svg",
            Tab::Invite => "icons/user-plus.svg",
            Tab::Capture => "icons/overlay-capture.svg",
        }
    }

    fn label(self) -> SharedString {
        match self {
            Tab::Voice => crate::t::overlay_voice(),
            Tab::Chats => crate::t::overlay_chats(),
            Tab::Invite => crate::t::overlay_invite(),
            Tab::Capture => crate::t::overlay_capture(),
        }
    }
}

#[cfg(any(test, feature = "devctl"))]
thread_local!(pub(crate) static FORCE_PHONE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

/// How much room the game leaves: the overlay keeps its parts and shrinks around them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    /// The hub as designed: tiles beside your profile, the panel below.
    Full,
    /// Icon tiles; the chat's rail and channels fold into one picker.
    Compact,
    /// One column: a tab strip under your profile, the panel filling the rest.
    Mini,
    /// A landscape phone: tabs on a side rail, touch-sized.
    Phone,
}

impl Tier {
    pub fn of(size: Size<Pixels>) -> Tier {
        let (w, h) = (f32::from(size.width), f32::from(size.height));
        let phone = cfg!(any(target_os = "android", target_family = "wasm"));
        #[cfg(any(test, feature = "devctl"))]
        let phone = phone || FORCE_PHONE.get();
        if phone && h < 500. && w > h {
            Tier::Phone
        } else if w >= 1000. && h >= 600. {
            Tier::Full
        } else if w >= 600. && h >= 420. && w > h * 0.9 {
            Tier::Compact
        } else {
            Tier::Mini
        }
    }

    pub fn corners_only(self) -> bool {
        matches!(self, Tier::Mini | Tier::Phone)
    }
}

/// What taking a message away does, by the main window's rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Removal {
    /// `limited`: the signing key isn't here, so relays keep it; `failed`: it never went out.
    Delete { limited: bool, attachments: bool, failed: bool },
    /// A moderator hides another's Community message for everyone.
    Hide,
}

/// A note over the game while the overlay is closed.
#[derive(Clone, Debug)]
pub struct Toast {
    pub key: u64,
    /// Who it's from, for their avatar.
    pub npub: Option<String>,
    pub title: SharedString,
    pub body: SharedString,
    /// The chat it opens.
    pub chat: Option<String>,
    /// The message it tells of, whose custom emoji its body draws.
    pub msg: Option<String>,
    /// Shown even under Do Not Disturb: a DM or a mention.
    pub direct: bool,
    pub kind: ToastKind,
    pub at: Instant,
    /// The capture it tells of: a click shows it in its folder.
    pub file: Option<std::path::PathBuf>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Message,
    Invite,
    Clip,
    Shot,
    Info,
    /// A clip being written: replaced by its result.
    Saving,
    /// Someone is talking in the game's party and we're muted.
    Voice,
}

pub const TOAST_FOR: std::time::Duration = std::time::Duration::from_secs(6);

impl ToastKind {
    /// How long a toast of this kind shows: a capture's only confirms what was just pressed.
    pub fn lasts(self) -> std::time::Duration {
        match self {
            Self::Clip | Self::Shot => std::time::Duration::from_secs(3),
            Self::Saving => std::time::Duration::from_secs(600),
            Self::Voice => std::time::Duration::from_secs(10),
            _ => TOAST_FOR,
        }
    }
}
pub const TOASTS_SHOWN: usize = 3;

/// What the overlay's parts ask of it.
#[derive(Clone)]
pub enum Act {
    Toggle,
    Close,
    Quit,
    Tab(Tab),
    StatusMenu,
    Status(vector_core::presence::Manual),
    ShowPlaying(bool),
    /// `""` is your DMs; otherwise a Community.
    Space(String),
    /// Open or close a rail folder, the same one the main window's rail shows.
    Folder(String),
    Chat(String),
    Picker(bool),
    Reply(Option<String>),
    OpenInVector,
    Voice(crate::voice::Act),
    Call(crate::call::Act),
    /// The stream quality sheet in the Voice tab.
    Stream(crate::streamquality::Act),
    Invite(String),
    Public(bool),
    JoinLobby(String),
    /// "Join on Steam on my status".
    SteamJoin(bool),
    /// A friend's Steam profile, where Steam's own Join is.
    OpenLink(String),
    Shot,
    Clip,
    Replay(ReplayAct),
    /// Send a capture: pick the chat for it, or `None` to stop.
    Share(Option<std::path::PathBuf>),
    /// This game's Voice Chat switch.
    VoiceChat(bool),
    /// The answer to the game's permission request.
    Permit(bool),
    /// Opens a clip in the trim editor.
    Trim(std::path::PathBuf),
    Reveal(std::path::PathBuf),
    OpenFile(std::path::PathBuf),
    /// Ask before deleting a capture (`None` stops asking), then delete it.
    Trash(Option<std::path::PathBuf>),
    /// The message delete or hide being asked about: go ahead, or leave it.
    Remove(bool),
    TrashConfirm(std::path::PathBuf),
    /// The Background sliders: blur (`true`) or opacity moved to a value, then let go.
    Backdrop(bool, u8),
    BackdropSave,
    Lock(bool),
    Edit(bool),
    /// On a narrow game, fold Edit layout's sheet down to its header, or open it again.
    EditFold(bool),
    /// Save the layout for this game only, or for every game.
    Scope(bool),
    Show(Widget),
    Set(Widget, Cfg),
    Select(Option<Widget>),
    Pin(Widget),
    Dismiss(u64),
    /// What a Forum's toolbar, cards and panes ask.
    Forum(crate::forum::Act),
    /// The feed's order (true: newest first) and layout (true: gallery).
    ForumSort(bool),
    ForumLayout(bool),
    /// The composer's buttons: pick a file, the quick emoji, send the draft.
    Attach,
    QuickEmoji,
    Send,
}

#[derive(Clone, Debug)]
pub enum ReplayAct {
    On(bool),
    Secs(u32),
    Height(u32),
    Fps(u32),
}

pub type OnAct = Rc<dyn Fn(Act, &mut Window, &mut App)>;

thread_local! {
    /// The main app, which owns everything the overlay shows.
    static APP: RefCell<Option<WeakEntity<crate::ui::VectorApp>>> = const { RefCell::new(None) };
    /// Every live overlay, for toasts.
    static LIVE: RefCell<Vec<WeakEntity<Overlay>>> = const { RefCell::new(Vec::new()) };
    /// The device's choices, shared by every overlay.
    static SAVED: RefCell<Option<Rc<RefCell<Saved>>>> = const { RefCell::new(None) };
}

/// What the overlay may draw in: the window less the bars a phone draws over its edges.
pub(crate) fn area(window: &Window) -> Size<Pixels> {
    let (v, i) = (window.viewport_size(), window.insets().effective());
    size(v.width - i.left - i.right, v.height - i.top - i.bottom)
}

pub fn set_app(app: WeakEntity<crate::ui::VectorApp>) {
    APP.with(|a| *a.borrow_mut() = Some(app));
}

pub fn app() -> Option<WeakEntity<crate::ui::VectorApp>> {
    APP.with(|a| a.borrow().clone())
}

pub fn saved() -> Rc<RefCell<Saved>> {
    SAVED.with(|s| s.borrow_mut().get_or_insert_with(|| Rc::new(RefCell::new(Saved::load()))).clone())
}

/// The summon shortcut, as chosen on this device.
pub fn hotkey() -> layout::Hotkey {
    saved().borrow().hotkey.as_deref().and_then(layout::Hotkey::parse).unwrap_or_default()
}

/// Sets `key`'s shortcut on this device; `None` puts its default back.
pub fn set_key(key: Key, to: Option<layout::Hotkey>) {
    let saved = saved();
    {
        let mut s = saved.borrow_mut();
        let slot = match key {
            Key::Summon => &mut s.hotkey,
            Key::Clip => &mut s.clip_key,
            Key::Shot => &mut s.shot_key,
        };
        *slot = to.map(|h| h.as_str());
    }
    saved.borrow().save();
    host::rebind();
}

/// Whether `key` still has its default shortcut.
pub fn key_is_default(key: Key) -> bool {
    let s = saved();
    let s = s.borrow();
    match key {
        Key::Summon => s.hotkey.is_none(),
        Key::Clip => s.clip_key.is_none(),
        Key::Shot => s.shot_key.is_none(),
    }
}

/// The game shortcuts this build takes, for the Keybinds page, with their labels.
pub fn game_keys() -> Vec<(Key, SharedString)> {
    let mut v = vec![(Key::Summon, crate::t::keys_game_summon())];
    if crate::capture::REPLAY {
        v.push((Key::Clip, crate::t::keys_game_clip()));
    }
    v.push((Key::Shot, crate::t::keys_game_shot()));
    v
}

/// A shortcut from a key press on the Keybinds page: a modifier, or a function key alone, so a
/// game keeps its plain keys.
pub fn hotkey_of(k: &gpui::Keystroke) -> Option<layout::Hotkey> {
    let code = keys::code_of_key(&k.key)?;
    let m = &k.modifiers;
    let f_key = code.len() <= 3 && code.starts_with('F');
    (m.shift || m.control || m.alt || m.platform || f_key).then(|| layout::Hotkey { code: code.to_string(), shift: m.shift, ctrl: m.control, alt: m.alt, cmd: m.platform })
}

/// What a game-side shortcut does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Summon,
    Clip,
    Shot,
}

/// Every shortcut the host takes before the game: summon, clip, screenshot.
pub fn keys() -> Vec<(Key, layout::Hotkey)> {
    let s = saved();
    let s = s.borrow();
    let pick = |v: &Option<String>, d: &str| v.as_deref().and_then(layout::Hotkey::parse).or_else(|| layout::Hotkey::parse(d)).unwrap_or_default();
    let none = || layout::Hotkey { code: String::new(), shift: false, ctrl: false, alt: false, cmd: false };
    // The summon key closes from a focused field too, as the overlay's one way in and out.
    let summon = s.hotkey.as_deref().and_then(layout::Hotkey::parse).unwrap_or_default();
    let (clip_key, shot_key) = capture_defaults(cfg!(any(target_os = "macos", target_os = "linux")));
    // No replay here: the clip shortcut matches no key, so the game keeps it.
    let clip = if crate::capture::REPLAY { pick(&s.clip_key, clip_key) } else { none() };
    let mut v = vec![(Key::Summon, summon), (Key::Clip, clip), (Key::Shot, pick(&s.shot_key, shot_key))];
    // The other of Shift+` and Alt+` keeps working where it isn't the default, unshown: Discord's
    // Shift+` on Windows, and Alt+` on a Linux desktop that lets it through.
    // Not on Wayland, where the one key shown is the one every game answers to.
    if s.hotkey.is_none() && !cfg!(target_os = "macos") && !layout::wayland_session() {
        let other = if cfg!(target_os = "linux") { "alt+Backquote" } else { "shift+Backquote" }; // i18n-exempt: key code
        v.extend(layout::Hotkey::parse(other).map(|h| (Key::Summon, h)));
    }
    v
}

/// The clip and screenshot shortcuts out of the box. A Mac keyboard sends F10 and F12 to
/// volume and media unless Fn is held, and GNOME takes Alt+F10 to maximise the window, so a Mac
/// and a Linux desktop take letters.
fn capture_defaults(letters: bool) -> (&'static str, &'static str) {
    // i18n-exempt: key codes
    if letters { ("alt+KeyC", "alt+KeyS") } else { ("alt+F10", "alt+F12") }
}

/// The keycaps of `key`'s shortcut.
pub(crate) fn key_caps(key: Key) -> Vec<SharedString> {
    keys().into_iter().find(|(k, _)| *k == key).map(|(_, h)| h.caps()).unwrap_or_default()
}

/// The overlay over `label`'s game, and the window it is drawn in.
pub fn over(label: &str, cx: &mut App) -> Option<(gpui::AnyWindowHandle, gpui::Entity<Overlay>)> {
    cx.windows().into_iter().find_map(|window| Some((window, within(window, cx).filter(|o| o.read(cx).game.label == label)?)))
}

/// The overlay drawn in `window`, which must not be updating.
fn within(window: gpui::AnyWindowHandle, cx: &mut App) -> Option<gpui::Entity<Overlay>> {
    let found = window.downcast::<Overlay>().and_then(|h| h.entity(cx).ok());
    #[cfg(target_os = "macos")]
    let found = found.or_else(|| crate::miniapp::overlay_of(window, cx));
    found
}

/// The on-screen keyboard's emoji key: whether `window` holds an overlay to open its panel in.
pub fn emoji(window: gpui::AnyWindowHandle, cx: &mut App) -> bool {
    let Some(o) = within(window, cx) else { return false };
    window.update(cx, |_, window, cx| o.update(cx, |o, cx| o.act(Act::QuickEmoji, window, cx))).is_ok()
}

/// Dev: every overlay sends `text` into `chat` from its composer, as Enter does.
/// Deferred: dev commands run inside the app's own update, which sending reads.
pub fn dev_send(chat: String, text: String, cx: &mut App) {
    let live: Vec<_> = LIVE.with(|l| l.borrow().clone());
    cx.defer(move |cx| {
        for o in live {
            let _ = o.update(cx, |o, cx| {
                if !chat.is_empty() {
                    o.chat = Some(chat.clone());
                }
                o.send(text.clone(), cx);
            });
        }
    });
}

/// Dev: every overlay opens or closes, as its summon key does.
pub fn dev_open(open: bool, cx: &mut App) {
    cx.defer(move |cx| {
        for w in cx.windows() {
            let Some(h) = w.downcast::<Overlay>() else { continue };
            let _ = h.update(cx, |o, window, cx| o.set_open(open, window, cx));
        }
    });
}

/// Dev: every overlay turns instant replay on (`replay`) or off (`noreplay`), saves a `clip` or
/// takes a `shot`.
pub fn dev_act(what: &str, cx: &mut App) {
    let act = match what {
        "replay" | "noreplay" => Act::Replay(ReplayAct::On(what == "replay")),
        "clip" => Act::Clip,
        "shot" => Act::Shot,
        _ => return,
    };
    cx.defer(move |cx| {
        for w in cx.windows() {
            let Some(h) = w.downcast::<Overlay>() else { continue };
            let _ = h.update(cx, |o, window, cx| o.act(act.clone(), window, cx));
        }
    });
}

/// Dev: every overlay's background blur moves to `px`, as its slider does.
pub fn dev_blur(px: u8, cx: &mut App) {
    cx.defer(move |cx| {
        for w in cx.windows() {
            let Some(h) = w.downcast::<Overlay>() else { continue };
            let _ = h.update(cx, |o, _, cx| {
                let mut b = o.backdrop();
                b.blur = px;
                o.bg_live = Some(b);
                cx.notify();
            });
        }
    });
}

/// Dev: every overlay stages `path` in its composer's `chat` and opens its preview.
pub fn dev_stage(chat: String, path: std::path::PathBuf, cx: &mut App) {
    cx.defer(move |cx| {
        for w in cx.windows() {
            let Some(h) = w.downcast::<Overlay>() else { continue };
            let (chat, path) = (chat.clone(), path.clone());
            let _ = h.update(cx, |o, window, cx| {
                if !chat.is_empty() {
                    o.chat = Some(chat);
                }
                o.stage_file(path, window, cx);
                if let Some(id) = o.compose.staged.last().map(|s| s.id) {
                    o.open_staged(id, window, cx);
                }
            });
        }
    });
}

/// Hands `toast` to every overlay that is up; false when none is. Delivered once the caller
/// returns, as the app (which each overlay reads) may be mid-update.
pub fn toast_all(toast: Toast, cx: &mut App) -> bool {
    let live: Vec<_> = LIVE.with(|l| {
        let mut l = l.borrow_mut();
        l.retain(|w| w.upgrade().is_some());
        l.clone()
    });
    if live.is_empty() {
        return false;
    }
    cx.defer(move |cx| {
        for o in live {
            let _ = o.update(cx, |o, cx| o.push_toast(toast.clone(), cx));
        }
    });
    true
}

/// Every overlay that is up draws again: something it reads from the app changed.
pub fn refresh_all(cx: &mut App) {
    // By id: one of them may be what made the change, and is being updated.
    let live: Vec<_> = LIVE.with(|l| l.borrow().iter().map(|o| o.entity_id()).collect());
    for id in live {
        cx.notify(id);
    }
}

/// A voice started on a quiet call: overlays whose glows have stopped stepping draw again.
pub fn wake_glows(cx: &mut App) {
    let live: Vec<_> = LIVE.with(|l| l.borrow().clone());
    for o in live {
        let _ = o.update(cx, |o, cx| {
            if !o.glows_armed.get() {
                cx.notify();
            }
        });
    }
}

static NEXT_TOAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

pub fn toast_key() -> u64 {
    NEXT_TOAST.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

const QUIT_ARMED_FOR: std::time::Duration = std::time::Duration::from_secs(4);
/// How long a program is given to close before it's called still running.
const QUIT_GRACE: std::time::Duration = std::time::Duration::from_secs(8);

/// What the host hears from its overlay.
pub trait Host: 'static {
    /// The overlay opened or closed: input and focus move between it and the game.
    fn opened(&self, open: bool, window: &mut Window, cx: &mut App);
    /// Pixels the game shows now, for a screenshot: `None` where the host can't take one.
    fn screenshot(&self, _game: &str, done: Box<dyn FnOnce(Option<std::path::PathBuf>)>, _cx: &mut App) {
        done(None);
    }
    /// Blurs the game's page by `px` (0 clears it), easing there unless `instant`.
    fn backdrop(&self, _px: u8, _instant: bool) {}
    /// A field in the open overlay has the keyboard: capture shortcuts type there instead.
    fn typing(&self, _on: bool) {}
    /// A button shows at `area` while the overlay is closed: presses there are the overlay's.
    fn press_area(&self, _area: Option<gpui::Bounds<Pixels>>, _window: &mut Window, _cx: &mut App) {}
    /// Whether screenshots and replay frames see the [`Host::backdrop`] blur.
    fn captures_backdrop(&self) -> bool {
        true
    }
    /// Nothing of the game shows behind the overlay: see-through surfaces would cost for nothing.
    fn alone(&self) -> bool {
        false
    }
    /// A phone's host: Quit sits on its rail or footer, with no layout editor or shortcut hint.
    fn quits(&self) -> bool {
        false
    }
    /// Quit was pressed: the game ends.
    fn quit(&self, _cx: &mut App) {}
    /// The overlay is about to close onto Vector: a game that fills the screen is minimised.
    fn step_aside(&self) {}
}

/// The page while its overlay is up: the pointer lock released (and kept to restore), and the
/// pointer's events held back, as the page's view still hears its moves under the overlay.
// i18n-exempt: script
pub const PAGE_PAUSE_JS: &str = "(function(){if(window.__vectorHold)return;var h=function(e){e.stopImmediatePropagation()};window.__vectorHold=h;window.__vectorLock=document.pointerLockElement;['mousemove','mousedown','mouseup','click','dblclick','contextmenu','wheel','pointermove','pointerdown','pointerup','pointerrawupdate'].forEach(function(t){window.addEventListener(t,h,true)});if(document.pointerLockElement)document.exitPointerLock()})()";

/// The page once its overlay closes: its pointer events back, and the lock it held taken again.
// i18n-exempt: script
pub const PAGE_RESUME_JS: &str = "(function(){var h=window.__vectorHold;if(!h)return;window.__vectorHold=null;['mousemove','mousedown','mouseup','click','dblclick','contextmenu','wheel','pointermove','pointerdown','pointerup','pointerrawupdate'].forEach(function(t){window.removeEventListener(t,h,true)});var l=window.__vectorLock;window.__vectorLock=null;if(l&&l.isConnected&&!document.pointerLockElement){try{var p=l.requestPointerLock();if(p&&p.catch)p.catch(function(){})}catch(e){}}})()";

/// Keeps controllers at rest for the page while its overlay has them, and gives them back.
// i18n-exempt: script
pub const PADS_HOLD_JS: &str = "window.__vectorPads&&__vectorPads.hold(true)";
// i18n-exempt: script
pub const PADS_FREE_JS: &str = "window.__vectorPads&&__vectorPads.hold(false)";

/// What a game's page starts with, so it never sees the controller buttons that open its overlay.
pub fn pads_js() -> String {
    format!("{};{}", include_str!("pads.js"), pads_combo_js())
}

/// Tells a game's page which buttons those are now.
pub fn pads_combo_js() -> String {
    format!("window.__vectorPads&&(__vectorPads.kept={})", serde_json::json!(crate::pad::kept_buttons())) // i18n-exempt: script
}

/// The page script behind [`Host::backdrop`]: a filter on the page's body, eased, and removed
/// once cleared so an unblurred game pays nothing for it.
pub fn backdrop_js(px: u8, instant: bool) -> String {
    // i18n-exempt: CSS
    let ease = if instant { "none" } else if px > 0 { "filter .24s ease-out" } else { "filter .14s ease-in" };
    format!(
        // i18n-exempt: page script
        "(()=>{{let s=document.getElementById('__vector_bg');clearTimeout(window.__vector_bg_t);\
if(!s){{if({px}===0)return;s=document.createElement('style');s.id='__vector_bg';(document.head||document.documentElement).appendChild(s)}}\
s.textContent='body{{filter:blur({px}px)!important;transition:{ease}!important}}';\
if({px}===0)window.__vector_bg_t=setTimeout(()=>s.remove(),{wait})}})()",
        wait = if instant { 0 } else { 180 },
    )
}

/// Lets the program about to be asked for a window bring it to the front, which shuts the overlay.
fn hand_over() {
    #[cfg(windows)]
    // SAFETY: a permission about the foreground, given by the process holding it.
    let _ = unsafe { windows::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(windows::Win32::UI::WindowsAndMessaging::ASFW_ANY) };
}

pub struct Overlay {
    pub game: Game,
    host: Option<Rc<dyn Host>>,
    pub(crate) open: bool,
    /// When the last open or close began.
    moved_at: Option<Instant>,
    /// How far the opening had run when the overlay last closed: the close fades it as it stood.
    entrance_at_close: f32,
    pub(crate) tab: Tab,
    /// The tab just left, and when: its line shrinks as the new one's grows.
    pub(crate) tab_from: Option<(Tab, Instant)>,
    pub(crate) status_open: bool,
    /// The status editor's and the Premium card's last flip, for their pop in and out.
    pub(crate) status_seen: Option<(bool, Instant)>,
    pub(crate) lock_seen: Option<(bool, Instant)>,
    pub(crate) lock_open: bool,
    pub(crate) editing: bool,
    asking: Option<ask::Ask>,
    voice_pick: voice::Pick,
    quit_armed: Option<Instant>,
    /// How far Edit layout has eased in: its parts fade out after `editing` ends.
    pub(crate) edit_k: f32,
    pub(crate) edit_folded: bool,
    pub(crate) selected: Option<Widget>,
    /// The Chats tab: the space on its rail and the chat open in it.
    pub(crate) space: String,
    pub(crate) chat: Option<String>,
    pub(crate) picker: bool,
    pub(crate) replying: Option<String>,
    /// The reply the composer's bar shows while it folds away.
    pub(crate) reply_last: Option<String>,
    /// The message whose video this overlay started over the game.
    pub(crate) inline_here: Option<String>,
    /// A reply's original to scroll to once its row is loaded, and when it was asked for.
    pub(crate) jump: Option<(String, Instant)>,
    /// The row a jump landed on, flashed for a moment.
    pub(crate) jumped: Option<(String, Instant)>,
    /// The row under the pointer, for its toolbar; the one whose quick reactions are up.
    pub(crate) hovered: Option<String>,
    /// The hover bar was put up by a hold.
    held: bool,
    /// The open quick reactions came from a held bar.
    react_touch: bool,
    pub(crate) react_for: Option<String>,
    /// When the reaction bar began opening out of its toolbar.
    pub(crate) react_at: Option<Instant>,
    /// A screenshot's shutter flash, from when it was taken.
    pub(crate) flash_at: Option<Instant>,
    /// The message ids the conversation's rows stand for, oldest first: a change splices only
    /// the rows that moved, so the reader stays where they are.
    pub(crate) chat_ids: Vec<String>,
    /// The rows themselves, what a Forum or thread adds to them, and what they were built from.
    pub(crate) chat_rows: Rc<Vec<crate::data::Row>>,
    pub(crate) rows_ctx: Rc<crate::forum::RowCtx>,
    pub(crate) chat_sig: u64,
    pub(crate) posts: posts::State,
    pub(crate) composer: Entity<TextInput>,
    pub(crate) status_input: Entity<TextInput>,
    pub(crate) friend_query: Entity<TextInput>,
    /// Whether this game shows in your status, once read.
    pub(crate) playing_shown: Option<bool>,
    /// This game's Voice Chat permission as the status menu opened, if it ever asked.
    voice_chat: Option<bool>,
    pub(crate) emoji_open: bool,
    pub(crate) compose: compose::Compose,
    pub(crate) toasts: Vec<Toast>,
    /// A clip is being written: its button waits, and more presses do nothing.
    pub(crate) saving_clip: bool,
    pub(crate) hint: Option<Instant>,
    pub(crate) invited: HashSet<String>,
    pub(crate) public: bool,
    pub(crate) focus: FocusHandle,
    /// Just opened: the composer, if this frame draws one, takes the keyboard.
    pub(crate) take_composer: bool,
    pub(crate) stage: crate::voice::StageView,
    /// The Voice tab has a picture to show, as of the last render.
    watching: bool,
    pub(crate) chat_list: gpui::ListState,
    /// False: the rows are rebuilt for the open chat on the next frame.
    pub(crate) chat_built: bool,
    /// The newest message the overlay last marked read up to.
    pub(crate) read_sent: Option<String>,
    /// A dragged widget in Edit layout: which, where the pointer took it, and its offset.
    pub(crate) drag: Option<(Widget, gpui::Point<Pixels>, gpui::Point<Pixels>)>,
    /// Where the dragged widget will land if let go now.
    pub(crate) snap: Option<hud::Snap>,
    /// The game's area as last laid out.
    pub(crate) area: Size<Pixels>,
    /// A timed repaint is due by then.
    pub(crate) wake: Option<Instant>,
    pub(crate) glows_armed: std::cell::Cell<bool>,
    /// The Capture tab's clips and screenshots, and whether they were read since it last opened.
    pub(crate) library: Option<Vec<library::Capture>>,
    pub(crate) library_fresh: bool,
    /// A capture on its way to a chat, waiting for one to be picked.
    pub(crate) sharing: Option<std::path::PathBuf>,
    /// The clip being trimmed.
    /// A picture opened over a phone's overlay, which has no other window to open it in.
    pub(crate) viewing: Option<(gpui::Entity<crate::viewer::Viewer>, gpui::Subscription)>,
    pub(crate) trimming: Option<(gpui::Entity<crate::clipedit::ClipEditor>, gpui::Subscription)>,
    /// The capture whose delete is being asked about, and deleted ones folding away, from when.
    pub(crate) cap_confirm: Option<(std::path::PathBuf, Instant)>,
    /// A message delete or hide waiting on its confirm: chat, message, what it does, asked when.
    pub(crate) removing: Option<(String, String, Removal, Instant)>,
    pub(crate) cap_leaving: Vec<(std::path::PathBuf, Instant)>,
    /// The background while a slider moves it, saved when it's let go.
    pub(crate) bg_live: Option<layout::Backdrop>,
    pub(crate) bg_drag: Rc<std::cell::Cell<Option<bool>>>,
    /// The blur the game's page has now, `None` when unknown.
    bg_sent: std::cell::Cell<Option<u8>>,
    /// What [`Host::typing`] last heard.
    typing_sent: std::cell::Cell<bool>,
    /// The game's icon, looked up once.
    pub(crate) game_icon: std::cell::OnceCell<Option<std::path::PathBuf>>,
    _subs: Vec<gpui::Subscription>,
    /// Focus watches on the text fields, made on the first open (they need its window).
    fields: Vec<gpui::Subscription>,
}

// Only the desktop Mini App hosts open overlays.
#[cfg_attr(not(any(target_os = "linux", target_os = "macos", windows)), allow(dead_code))]
impl Overlay {
    pub fn new(game: Game, cx: &mut Context<Self>) -> Self {
        let public = crate::miniapp::presence::is_public(&game.label);
        let composer = cx.new(|cx| TextInput::localised(crate::t::composer_placeholder, cx).with_look(crate::scale::composer_look()).multiline(px(96.)).twemoji().decorated().clear_on_submit());
        let status_input = cx.new(|cx| TextInput::localised(crate::t::overlay_custom_status, cx).assisted().max_chars(120).twemoji());
        let friend_query = cx.new(|cx| TextInput::localised(crate::t::overlay_search_friends, cx));
        let mut subs = vec![
            cx.subscribe(&composer, |this: &mut Self, _, e: &crate::composer::SendText, cx| this.send(e.0.clone(), cx)),
            cx.subscribe(&status_input, |this: &mut Self, _, e: &crate::composer::SendText, cx| this.set_status_text(e.0.clone(), cx)),
            cx.observe(&friend_query, |_, _, cx| cx.notify()),
        ];
        if let Some(app) = app().and_then(|a| a.upgrade()) {
            subs.push(cx.observe(&app, |_, _, cx| cx.notify()));
            let panes = {
                let a = app.read(cx);
                [a.panes.timeline.clone(), a.panes.side.clone(), a.panes.chrome.clone(), a.panes.forum.clone()]
            };
            for p in panes {
                subs.push(cx.observe(&p, |_, _, cx| cx.notify()));
            }
            // A game closed with the picker lent out: the window gets it back.
            let lent = app.downgrade();
            subs.push(cx.on_release(move |o: &mut Self, cx| {
                if o.emoji_open {
                    lent.update(cx, |a, cx| a.overlay_close_picker(cx)).ok();
                }
                o.stop_inline(cx);
                o.discard_files(cx);
            }));
        }
        let me = cx.entity().downgrade();
        LIVE.with(|l| l.borrow_mut().push(me));
        Overlay {
            chat: crate::miniapp::presence::chat_of(&game.chat_id).map(str::to_string),
            space: String::new(),
            game,
            host: None,
            open: false,
            moved_at: None,
            entrance_at_close: 10.,
            tab: Tab::Chats,
            status_open: false,
            status_seen: None,
            lock_seen: None,
            lock_open: false,
            editing: false,
            asking: None,
            voice_pick: Default::default(),
            quit_armed: None,
            edit_k: 0.,
            edit_folded: false,
            selected: None,
            picker: false,
            replying: None,
            reply_last: None,
            inline_here: None,
            jump: None,
            jumped: None,
            hovered: None,
            held: false,
            react_touch: false,
            react_for: None,
            react_at: None,
            tab_from: None,
            flash_at: None,
            chat_ids: Vec::new(),
            chat_rows: Rc::default(),
            rows_ctx: Rc::default(),
            chat_sig: 0,
            posts: posts::State::default(),
            composer,
            status_input,
            friend_query,
            playing_shown: None,
            voice_chat: None,
            emoji_open: false,
            compose: compose::Compose::default(),
            toasts: Vec::new(),
            saving_clip: false,
            hint: Some(Instant::now()),
            invited: HashSet::new(),
            public,
            focus: cx.focus_handle(),
            take_composer: false,
            stage: crate::voice::StageView::boxed(),
            watching: false,
            chat_list: gpui::ListState::new(0, gpui::ListAlignment::Bottom, px(400.)),
            chat_built: false,
            read_sent: None,
            drag: None,
            snap: None,
            area: Size::default(),
            wake: None,
            glows_armed: std::cell::Cell::new(false),
            library: None,
            library_fresh: false,
            sharing: None,
            viewing: None,
            trimming: None,
            cap_confirm: None,
            removing: None,
            cap_leaving: Vec::new(),
            bg_live: None,
            bg_drag: Rc::default(),
            bg_sent: std::cell::Cell::new(None),
            typing_sent: std::cell::Cell::new(false),
            game_icon: std::cell::OnceCell::new(),
            _subs: subs,
            fields: Vec::new(),
        }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn set_host(&mut self, host: Rc<dyn Host>) {
        self.host = Some(host);
    }

    pub fn toggle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.set_open(!self.open, window, cx);
    }

    /// A shortcut the host caught before the game.
    pub fn key(&mut self, key: Key, window: &mut Window, cx: &mut Context<Self>) {
        match key {
            Key::Summon => self.toggle(window, cx),
            Key::Clip => self.act(Act::Clip, window, cx),
            Key::Shot => self.act(Act::Shot, window, cx),
        }
    }

    pub fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.open == open {
            return;
        }
        if !open {
            self.entrance_at_close = self.since_open();
            if crate::keyboard::is_open(window) {
                crate::keyboard::close(cx);
            }
        }
        self.open = open;
        crate::pad::overlays_changed(cx);
        self.moved_at = Some(Instant::now());
        self.status_open = false;
        self.lock_open = false;
        self.picker = false;
        self.react_for = None;
        self.quit_armed = None;
        self.library_fresh = false;
        if !open {
            self.drop_ask();
            self.hovered = None;
            self.held = false;
            self.editing = false;
            self.selected = None;
            self.drag = None;
            self.sharing = None;
            if let Some((editor, _)) = &self.trimming {
                editor.update(cx, |e, _| e.hush());
            }
            self.viewing = None;
            self.cap_confirm = None;
            self.removing = None;
            self.hide_media(cx);
            self.stop_inline(cx);
            self.close_picker(window, cx);
        } else if self.fields.is_empty() {
            self.wire_composer(window, cx);
            for field in [self.composer.clone(), self.status_input.clone(), self.friend_query.clone()] {
                // A field takes Esc for itself: here it closes what the field sits in.
                let status = field == self.status_input;
                self.fields.push(cx.subscribe_in(&field, window, move |o, _, _: &crate::composer::CancelInput, window, cx| {
                    if status {
                        o.status_open = false;
                        window.focus(&o.focus, cx);
                        cx.notify();
                    } else {
                        o.act(Act::Close, window, cx);
                    }
                }));
            }
        }
        if open && self.hint.is_some() {
            self.hint = None;
        }
        if !open {
            self.unpick_voice();
        }
        if open {
            // The shortcut a voice note offers opens onto its Unmute.
            let talked_to = self.toasts.iter().any(|t| t.kind == ToastKind::Voice && t.at.elapsed() < t.kind.lasts());
            if talked_to {
                self.pick_voice(cx);
            }
            // The shortcut a message notice offers opens straight onto its chat.
            let fresh = self.toasts.iter().find(|t| matches!(t.kind, ToastKind::Message | ToastKind::Invite) && t.at.elapsed() < TOAST_FOR).and_then(|t| Some((t.chat.clone()?, t.msg.clone())));
            if let Some((chat, msg)) = fresh.filter(|_| !talked_to) {
                self.tab = Tab::Chats;
                self.show_chat(Some(chat.clone()), window, cx);
                self.replying = None;
                self.chat_built = false;
                let post = msg.as_ref().and_then(|m| app().and_then(|a| a.upgrade())?.read(cx).overlay_post_of(&chat, m));
                if let Some(post) = post {
                    self.open_post(post, window, cx);
                    self.jump_to(chat, msg.unwrap_or_default(), cx);
                }
            }
            if self.chat.is_none()
                && let Some((space, chat)) = app().and_then(|a| a.upgrade()).and_then(|a| a.read(cx).overlay_default_chat())
            {
                self.space = space;
                self.chat = Some(chat);
            }
            self.toasts.clear();
            window.focus(&self.focus, cx);
        }
        // A phone's would raise its keyboard over the chat.
        self.take_composer = open && !self.phone() && !self.voice_pick.selected;
        // A host may hide the window as it shuts, and a hidden window renders nothing.
        self.sync_backdrop();
        if let Some(h) = self.host.clone() {
            h.opened(open, window, cx);
        }
        window.refresh();
        cx.notify();
    }

    pub fn push_toast(&mut self, toast: Toast, cx: &mut Context<Self>) {
        let dnd = app().and_then(|a| a.upgrade()).is_some_and(|a| {
            let a = a.read(cx);
            crate::presence::my_manual(&a.store_ref()) == vector_core::presence::Manual::Dnd
        });
        if dnd && !toast.direct && toast.kind == ToastKind::Message {
            return;
        }
        let lasts = toast.kind.lasts();
        self.toasts.insert(0, toast);
        self.toasts.truncate(12);
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(lasts + std::time::Duration::from_millis(300)).await;
            this.update(cx, |this, cx| {
                this.toasts.retain(|t| t.at.elapsed() < t.kind.lasts());
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn on_act(&self, cx: &mut Context<Self>) -> OnAct {
        let me = cx.entity().downgrade();
        Rc::new(move |act, window, cx| {
            me.update(cx, |o, cx| o.act(act, window, cx)).ok();
        })
    }

    /// A phone's Back: the innermost thing open goes first, then the overlay.
    pub(crate) fn back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Still closing: nothing left to do, and the press must not reach what's behind.
        if !self.open {
            return;
        }
        if let Some(card) = self.compose.preview.clone() {
            return card.update(cx, |p, cx| p.back(window, cx));
        }
        let topmost = self.asking.is_some()
            || self.trimming.is_some()
            || self.viewing.is_some()
            || self.removing.is_some()
            || self.status_open
            || self.lock_open
            || self.picker
            || self.emoji_open
            || self.react_for.is_some()
            || self.editing
            || self.tab == Tab::Chats && self.posts_layered();
        if !topmost
            && (self.tab == Tab::Chats && self.back_composer(window, cx) || self.cap_confirm.take().is_some() || self.sharing.take().is_some())
        {
            cx.notify();
            return;
        }
        self.act(Act::Close, window, cx);
        cx.notify();
    }

    pub(crate) fn act(&mut self, act: Act, window: &mut Window, cx: &mut Context<Self>) {
        let saved = saved();
        match act {
            Act::Toggle => self.toggle(window, cx),
            Act::Permit(yes) => self.permit(yes, window, cx),
            // Escape or Back over a request is a no to it, not to what lies under.
            Act::Close if self.asking.is_some() => self.permit(false, window, cx),
            Act::Close if self.trimming.is_some() => {
                if let Some((editor, _)) = &self.trimming {
                    editor.update(cx, |e, cx| e.close(cx));
                }
                window.focus(&self.focus, cx);
            }
            Act::Close if self.viewing.is_some() => {
                self.viewing = None;
                window.focus(&self.focus, cx);
            }
            Act::Close if self.removing.is_some() => self.removing = None,
            Act::Close if self.status_open || self.lock_open || self.picker || self.emoji_open || self.react_for.is_some() => {
                self.status_open = false;
                self.lock_open = false;
                self.picker = false;
                self.close_picker(window, cx);
                self.react_for = None;
            }
            Act::Close if self.editing => {
                self.editing = false;
                self.selected = None;
                self.drag = None;
            }
            Act::Close if self.tab == Tab::Chats && self.posts_layered() => {
                self.posts_back(window, cx);
            }
            Act::Close => self.set_open(false, window, cx),
            // A program may hold unsaved progress, so one stray press mustn't end it.
            Act::Quit if !self.phone() && crate::programs::is_program(&self.game.label) && !self.quit_armed() => {
                self.quit_armed = Some(Instant::now());
                cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(QUIT_ARMED_FOR).await;
                    this.update(cx, |_, cx| cx.notify()).ok();
                })
                .detach();
            }
            Act::Quit => {
                if self.phone() {
                    self.discard_draft(cx);
                }
                if let Some(h) = self.host.clone() {
                    h.quit(cx);
                }
                if crate::programs::is_program(&self.game.label) {
                    self.watch_quit(cx);
                }
                self.set_open(false, window, cx);
            }
            Act::Tab(t) => {
                if t != self.tab {
                    self.tab_from = Some((self.tab, Instant::now()));
                }
                if t != Tab::Chats {
                    self.hide_media(cx);
                }
                if t != Tab::Voice {
                    self.unpick_voice();
                }
                self.tab = t;
                self.status_open = false;
                self.lock_open = false;
                if t == Tab::Chats {
                    window.focus(&self.composer.focus_handle(cx), cx);
                }
            }
            Act::StatusMenu => {
                self.status_open = !self.status_open;
                if self.status_open {
                    self.open_status(window, cx);
                }
            }
            Act::Status(m) => {
                self.status_open = false;
                if let Some(app) = app().and_then(|a| a.upgrade()) {
                    app.update(cx, |a, cx| a.overlay_set_status(m, cx));
                }
            }
            Act::VoiceChat(on) => {
                if crate::backend::market::set_permission(&self.game.app_id, "voice-chat", on).is_ok() {
                    self.voice_chat = Some(on);
                    if on {
                        crate::miniapp::voice::welcome(&self.game.label);
                    } else {
                        let _ = crate::backend::run(vector_core::db::scoped(crate::miniapp::voice::recheck()));
                    }
                }
            }
            Act::ShowPlaying(on) => {
                self.playing_shown = Some(on);
                let id = self.game.app_id.clone();
                if app().and_then(|a| a.upgrade()).is_some_and(|a| a.read(cx).is_live()) {
                    drop(crate::presence::ask("overlay_playing", move || {
                        vector_core::presence::edit(|c| {
                            if on {
                                c.apps_off.remove(&id);
                            } else {
                                c.apps_off.insert(id);
                            }
                        })
                        .map(|_| ())
                    }));
                }
            }
            // The switcher stays up over the space's last chat: another may be picked next.
            Act::Space(s) => {
                if self.sharing.is_none() {
                    let landing = app().and_then(|a| a.upgrade()).and_then(|a| a.read(cx).overlay_landing(&s));
                    self.show_chat(landing, window, cx);
                }
                self.space = s;
            }
            Act::Folder(id) => {
                if let Some(app) = app().and_then(|a| a.upgrade()) {
                    app.update(cx, |a, cx| a.overlay_toggle_folder(id, cx));
                }
            }
            Act::Chat(c) => {
                if let Some(app) = app().and_then(|a| a.upgrade()) {
                    app.update(cx, |a, _| a.overlay_visited(&c));
                }
                self.show_chat(Some(c), window, cx);
                self.picker = false;
                window.focus(&self.composer.focus_handle(cx), cx);
                if let Some(file) = self.sharing.take() {
                    // A Forum takes a file as a post.
                    if let Some(chat) = self.chat.clone()
                        && self.view_of(&chat, cx) == posts::View::Feed
                    {
                        self.new_post(window, cx);
                    }
                    self.stage_file(file, window, cx);
                }
            }
            Act::Picker(on) => self.picker = on,
            Act::Reply(id) => {
                self.replying = id;
                window.focus(&self.composer.focus_handle(cx), cx);
            }
            Act::OpenInVector => {
                let chat = self.chat.clone();
                if let Some(app) = app().and_then(|a| a.upgrade()) {
                    app.update(cx, |a, cx| a.overlay_open_in_vector(chat, cx));
                }
                if let Some(host) = &self.host {
                    host.step_aside();
                }
                self.set_open(false, window, cx);
            }
            Act::Voice(v) => {
                if let Some(app) = app().and_then(|a| a.upgrade()) {
                    app.update(cx, |a, cx| a.overlay_voice_act(v, window, cx));
                }
            }
            Act::Stream(a) => {
                if let Some(app) = app().and_then(|a| a.upgrade()) {
                    app.update(cx, |app, cx| app.on_stream(a, cx));
                }
            }
            Act::Call(v) => {
                if let Some(app) = app().and_then(|a| a.upgrade()) {
                    app.update(cx, |a, cx| a.overlay_call_act(v, cx));
                }
            }
            Act::Invite(to) => {
                if self.invited.insert(to.clone()) {
                    let g = self.game.clone();
                    if g.steam.is_some() {
                        if let Some(app) = app().and_then(|a| a.upgrade()) {
                            app.update(cx, |a, cx| a.overlay_steam_invite(g.name, to, cx));
                        }
                    } else if app().and_then(|a| a.upgrade()).is_some_and(|a| a.read(cx).is_live()) {
                        let rx = crate::backend::run(crate::backend::gameinvite::send(g.label, g.chat_id, g.message_id, g.topic, g.name, g.store, to));
                        cx.spawn(async move |_, _| {
                            if let Ok(Err(e)) = rx.await {
                                log::warn!("overlay invite failed: {e}");
                            }
                        })
                        .detach();
                    }
                }
            }
            Act::Public(on) => {
                self.public = on;
                if !on {
                    crate::miniapp::presence::made_private(&self.game.label);
                }
                #[cfg(not(target_family = "wasm"))]
                let g = self.game.clone();
                #[cfg(not(target_family = "wasm"))]
                if on && app().and_then(|a| a.upgrade()).is_some_and(|a| a.read(cx).is_live()) {
                    let rx = crate::backend::run(crate::backend::gameinvite::go_public(g.label, g.chat_id, g.message_id, g.topic, g.name, g.store));
                    cx.spawn(async move |this, cx| {
                        if let Ok(Err(e)) = rx.await {
                            log::warn!("overlay go public failed: {e}");
                            this.update(cx, |o, cx| {
                                o.public = false;
                                cx.notify();
                            })
                            .ok();
                        }
                    })
                    .detach();
                }
            }
            Act::JoinLobby(npub) => {
                if let Some(app) = app().and_then(|a| a.upgrade()) {
                    app.update(cx, |a, cx| a.overlay_join_lobby(npub, cx));
                }
            }
            Act::SteamJoin(on) => {
                if let Some(app) = app().and_then(|a| a.upgrade()) {
                    app.update(cx, |a, cx| a.overlay_set_steam_join(on, cx));
                }
            }
            Act::OpenLink(url) => {
                hand_over();
                cx.open_url(&url)
            }
            Act::Shot => self.shot(cx),
            Act::Clip => self.clip(cx),
            Act::Replay(r) => {
                {
                    let mut s = saved.borrow_mut();
                    match r {
                        ReplayAct::On(on) => s.replay.on = on,
                        ReplayAct::Secs(n) => s.replay.secs = n,
                        ReplayAct::Height(h) => s.replay.height = h,
                        ReplayAct::Fps(f) => s.replay.fps = f,
                    }
                }
                saved.borrow().save();
                let cfg = saved.borrow().replay.clone();
                crate::capture::configure(&self.game.label, &cfg);
            }
            Act::Lock(on) => self.lock_open = on,
            Act::Edit(on) => {
                self.lock_open = false;
                self.editing = on;
                self.edit_folded = false;
                self.selected = None;
            }
            Act::EditFold(folded) => self.edit_folded = folded,
            Act::Scope(own) => {
                let mut s = saved.borrow_mut();
                let current = s.layout_for(&self.game.app_id).clone();
                if own {
                    s.games.insert(self.game.app_id.clone(), current);
                } else {
                    s.games.remove(&self.game.app_id);
                    s.default = current;
                }
                drop(s);
                saved.borrow().save();
            }
            Act::Show(w) => {
                let mut cfg = self.layout().get(w);
                cfg.on = !cfg.on;
                self.set_cfg(w, cfg);
            }
            Act::Set(w, cfg) => self.set_cfg(w, cfg),
            Act::Select(w) => self.selected = w,
            Act::Pin(w) => {
                if layout::premium() {
                    let layout = self.layout();
                    let mut cfg = layout.get(w);
                    // With another chat pinned, this moves the pin here.
                    cfg.on = !layout.pinned(w, self.chat.as_deref(), true);
                    self.set_cfg(w, cfg);
                    if w == Widget::Chat {
                        self.update_layout(|l| l.chat = self.chat.clone());
                    }
                } else {
                    self.lock_open = true;
                }
            }
            Act::Dismiss(key) => self.toasts.retain(|t| t.key != key),
            Act::Share(file) => {
                self.sharing = file;
                if self.sharing.is_some() {
                    self.act(Act::Tab(Tab::Chats), window, cx);
                }
            }
            Act::Trim(file) => self.trim(file, window, cx),
            Act::Reveal(file) | Act::OpenFile(file) if self.phone() && crate::formats::drawn(&library::ext_of(&file)) => self.view(file, window, cx),
            Act::Reveal(file) => {
                hand_over();
                cx.reveal_path(&file)
            }
            Act::Trash(file) => self.cap_confirm = file.map(|f| (f, Instant::now())),
            Act::TrashConfirm(file) => self.trash(file, cx),
            Act::Remove(go) => {
                if let Some((chat, id, how, _)) = self.removing.take().filter(|_| go) {
                    self.remove(chat, id, how, cx);
                }
            }
            Act::Backdrop(blur, v) => {
                let mut b = self.backdrop();
                if blur {
                    b.blur = v.clamp(layout::Backdrop::BLUR.0, layout::Backdrop::BLUR.1);
                } else {
                    b.opacity = v.clamp(layout::Backdrop::OPACITY.0, layout::Backdrop::OPACITY.1);
                }
                self.bg_live = Some(b);
            }
            Act::BackdropSave => {
                if let Some(b) = self.bg_live.take() {
                    self.update_layout(|l| l.background = b);
                }
            }
            Act::OpenFile(file) => {
                hand_over();
                cx.open_with_system(&file)
            }
            Act::Forum(a) => self.on_forum(a, window, cx),
            Act::ForumSort(newest) => {
                self.posts.sort_open = false;
                if let (Some(chat), Some(app)) = (self.chat.clone(), app().and_then(|a| a.upgrade())) {
                    app.update(cx, |a, cx| a.overlay_set_feed_look(&chat, Some(newest), None, cx));
                }
            }
            Act::ForumLayout(gallery) => {
                self.posts.sort_open = false;
                if let (Some(chat), Some(app)) = (self.chat.clone(), app().and_then(|a| a.upgrade())) {
                    app.update(cx, |a, cx| a.overlay_set_feed_look(&chat, None, Some(gallery), cx));
                }
            }
            Act::Attach => self.attach(window, cx),
            Act::QuickEmoji => self.toggle_picker(window, cx),
            Act::Send => self.composer.update(cx, |c, cx| c.submit(window, cx)),
        }
        window.refresh();
        cx.notify();
    }

    fn open_status(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let current = app().and_then(|a| a.upgrade()).and_then(|a| a.read(cx).store_ref().me().map(|p| p.status().title.clone())).unwrap_or_default();
        self.status_input.update(cx, |i, cx| i.set_text(&current, cx));
        window.focus(&self.status_input.focus_handle(cx), cx);
        let live = app().and_then(|a| a.upgrade()).is_some_and(|a| a.read(cx).is_live());
        if live {
            self.voice_chat = vector_core::db::miniapps::get_miniapp_permission(&self.game.app_id, "voice-chat").ok().flatten();
        }
        if !live || self.playing_shown.is_some() {
            return;
        }
        let id = self.game.app_id.clone();
        let rx = crate::presence::ask("overlay_playing_read", move || Ok(vector_core::presence::config::load().is_none_or(|c| !c.apps_off.contains(&id))));
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(shown)) = rx.await {
                this.update(cx, |o, cx| {
                    o.playing_shown = Some(shown);
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    fn set_status_text(&mut self, text: String, cx: &mut Context<Self>) {
        let text: String = text.replace('\n', " ").trim().chars().take(120).collect();
        if let Some(app) = app().and_then(|a| a.upgrade()) {
            app.update(cx, |a, cx| a.publish_status_text(text, cx));
        }
        self.status_open = false;
        cx.notify();
    }

    /// A file from the system picker, sent to the open chat as the main composer sends one.
    /// The layout this game uses: its own, or every game's.
    pub(crate) fn layout(&self) -> Layout {
        saved().borrow().layout_for(&self.game.app_id).clone()
    }

    /// The game's background as the open overlay shows it: a slider's value while it moves.
    pub(crate) fn backdrop(&self) -> layout::Backdrop {
        self.bg_live.unwrap_or_else(|| saved().borrow().layout_for(&self.game.app_id).background)
    }

    /// Brings the page's blur to what the overlay wants now: the chosen blur while open, none
    /// once it closes.
    fn sync_backdrop(&self) {
        let Some(host) = &self.host else { return };
        let want = if self.open { self.backdrop().blur } else { 0 };
        if self.bg_sent.get() != Some(want) && !(self.bg_sent.get().is_none() && want == 0) {
            host.backdrop(want, false);
        }
        self.bg_sent.set(Some(want));
    }

    pub(crate) fn own_layout(&self) -> bool {
        saved().borrow().has_own(&self.game.app_id)
    }

    fn update_layout(&self, f: impl FnOnce(&mut Layout)) {
        let saved = saved();
        {
            let mut s = saved.borrow_mut();
            let id = self.game.app_id.clone();
            if s.has_own(&id) {
                f(s.games.get_mut(&id).expect("checked above"));
            } else {
                f(&mut s.default);
            }
        }
        saved.borrow().save();
    }

    pub(crate) fn set_cfg(&self, w: Widget, cfg: Cfg) {
        self.update_layout(|l| l.set(w, cfg));
    }

    /// A video started over the game stops when the overlay shuts: nothing would show it.
    fn stop_inline(&mut self, cx: &mut App) {
        let Some(msg) = self.inline_here.take() else { return };
        if let Some(app) = app().and_then(|a| a.upgrade()) {
            app.update(cx, |a, cx| a.overlay_stop_inline(&msg, cx));
        }
    }

    fn show_chat(&mut self, chat: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        // The rail and its list follow the chat, however it was reached.
        if let (Some(chat), Some(app)) = (chat.as_deref(), app().and_then(|a| a.upgrade())) {
            self.space = app.read(cx).overlay_space_of(chat);
        }
        if self.chat == chat {
            return;
        }
        self.hide_media(cx);
        self.clear_compose(window, cx);
        self.leave_posts();
        self.chat = chat;
        self.restage(cx);
        self.replying = None;
        self.chat_built = false;
        self.jump = None;
        self.jumped = None;
    }

    /// Pauses what plays from the open chat: the overlay has no floating player to take it.
    fn hide_media(&self, cx: &mut App) {
        let (Some(chat), Some(app)) = (self.chat.as_deref(), app().and_then(|a| a.upgrade())) else { return };
        let playing = app.read(cx).overlay_playing(chat);
        if !playing.is_empty() {
            app.update(cx, |a, cx| playing.iter().for_each(|m| a.overlay_follow(chat, m, false, cx)));
        }
    }

    /// Scrolls to `target` in `chat`, loading the history around it first if it isn't here.
    pub(crate) fn jump_to(&mut self, chat: String, target: String, cx: &mut Context<Self>) {
        self.jump = Some((target.clone(), Instant::now()));
        if !self.chat_ids.contains(&target)
            && let Some(app) = app().and_then(|a| a.upgrade())
        {
            app.update(cx, |a, cx| a.overlay_load_around(chat, target, cx));
        }
        cx.notify();
    }

    /// Centres row `ix` unless it is already in full view, and flashes it.
    pub(crate) fn land(&mut self, ix: usize, id: String, cx: &mut Context<Self>) {
        let list = self.chat_list.clone();
        let view = list.viewport_bounds();
        let top = gpui::ListOffset { item_ix: ix, offset_in_item: px(0.) };
        match list.bounds_for_item(ix) {
            Some(b) if b.top() >= view.top() && b.bottom() <= view.bottom() => {}
            Some(b) => {
                list.scroll_to(top);
                list.scroll_by(-((view.size.height - b.size.height) / 2.).max(px(0.)));
            }
            None => {
                list.scroll_to(top);
                // Centred once a layout has measured it.
                cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(std::time::Duration::from_millis(32)).await;
                    let h = list.viewport_bounds().size.height;
                    let row = list.bounds_for_item(ix).map_or(px(0.), |b| b.size.height);
                    if list.logical_scroll_top().item_ix == ix {
                        list.scroll_by(-((h - row) / 2.).max(px(0.)));
                    }
                    this.update(cx, |_, cx| cx.notify()).ok();
                })
                .detach();
            }
        }
        self.jumped = Some((id, Instant::now()));
        cx.notify();
    }

    /// Deletes or hides a message the window's way; a failure says so in a toast.
    pub(crate) fn remove(&mut self, chat: String, id: String, how: Removal, cx: &mut Context<Self>) {
        let Some(app) = app().and_then(|a| a.upgrade()) else { return };
        let Some(rx) = app.update(cx, |a, cx| a.overlay_remove(&chat, id, how, cx)) else { return };
        cx.spawn(async move |this, cx| {
            if let Ok(Err(e)) = rx.await {
                log::warn!("[overlay] remove: {e}");
                this.update(cx, |o, cx| {
                    let title = if how == Removal::Hide { crate::t::msg_hide_failed() } else { crate::t::msg_delete_failed() };
                    o.push_toast(Toast { key: toast_key(), npub: None, title, body: SharedString::default(), chat: None, msg: None, direct: true, kind: ToastKind::Info, at: Instant::now(), file: None }, cx);
                })
                .ok();
            }
        })
        .detach();
    }

    /// The host is a phone's: the overlay fills the screen, in the main window.
    pub(crate) fn phone(&self) -> bool {
        self.host.as_ref().is_some_and(|h| h.quits())
    }

    /// Quit was pressed once and waits for the second press.
    pub(crate) fn quit_armed(&self) -> bool {
        self.quit_armed.is_some_and(|t| t.elapsed() < QUIT_ARMED_FOR)
    }

    /// A program is only asked to close: says so if it's still running a while later.
    fn watch_quit(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(QUIT_GRACE).await;
            this.update(cx, |o, cx| {
                if crate::programs::running().contains(&o.game.label) {
                    let title = crate::t::overlay_quit_stuck(o.game.name.clone());
                    o.push_toast(Toast { key: toast_key(), npub: None, title, body: SharedString::default(), chat: None, msg: None, direct: true, kind: ToastKind::Info, at: Instant::now(), file: None }, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// Opens a capture over the overlay.
    fn view(&mut self, file: std::path::PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        let picture = cx.background_executor().spawn(async move {
            let bytes = std::fs::read(&file).ok()?;
            crate::media::decode(&bytes, &library::ext_of(&file), (4096, 4096))
        });
        cx.spawn_in(window, async move |o, cx| {
            let Some((image, w, h)) = picture.await else { return };
            o.update_in(cx, |o, window, cx| {
                if !o.open {
                    return;
                }
                let open = crate::viewer::Open { image: std::sync::Arc::new(image), w, h, full: None };
                let viewer = cx.new(|cx| crate::viewer::Viewer::new(open, false, window, cx));
                let sub = cx.subscribe_in(&viewer, window, |o, _, _: &crate::viewer::Closed, window, cx| {
                    o.viewing = None;
                    window.focus(&o.focus, cx);
                    cx.notify();
                });
                o.viewing = Some((viewer, sub));
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn trim(&mut self, file: std::path::PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        let editor = cx.new(|cx| crate::clipedit::ClipEditor::new(file.clone(), None, cx));
        let sub = cx.subscribe_in(&editor, window, move |o, _, e: &crate::clipedit::Event, window, cx| {
            o.trimming = None;
            window.focus(&o.focus, cx);
            if let crate::clipedit::Event::Saved(out) = e {
                o.library_fresh = false;
                // The same name now holds other pictures.
                if let Some(c) = o.library.iter_mut().flatten().find(|c| c.path == *out) {
                    c.thumb = None;
                }
                // Another kind of video is written beside and removed: nothing may point at it.
                for t in o.toasts.iter_mut().filter(|t| t.file.as_ref() == Some(&file) && !file.exists()) {
                    t.file = None;
                }
                let body = SharedString::from(out.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
                o.push_toast(Toast { key: toast_key(), npub: None, title: crate::t::trim_saved(), body, chat: None, msg: None, direct: true, kind: ToastKind::Clip, at: Instant::now(), file: Some(out.clone()) }, cx);
            }
            cx.notify();
        });
        self.trimming = Some((editor, sub));
    }

    /// Deletes a capture: its tile folds away, and nothing goes on pointing at the file.
    fn trash(&mut self, file: std::path::PathBuf, cx: &mut Context<Self>) {
        self.cap_confirm = None;
        self.cap_leaving.push((file.clone(), Instant::now()));
        if self.sharing.as_ref() == Some(&file) {
            self.sharing = None;
        }
        for t in self.toasts.iter_mut().filter(|t| t.file.as_ref() == Some(&file)) {
            t.file = None;
        }
        cx.spawn(async move |this, cx| {
            let removed = cx.background_executor().spawn({
                let file = file.clone();
                async move { std::fs::remove_file(&file) }
            });
            let (removed, _) = futures::join!(removed, cx.background_executor().timer(std::time::Duration::from_millis(240)));
            this.update(cx, |o, cx| {
                o.cap_leaving.retain(|l| l.0 != file);
                match removed {
                    Ok(()) => {
                        if let Some(l) = o.library.as_mut() {
                            l.retain(|c| c.path != file);
                        }
                    }
                    Err(e) => {
                        log::warn!("[overlay] delete {}: {e}", file.display());
                        let title = crate::t::overlay_delete_failed();
                        o.push_toast(Toast { key: toast_key(), npub: None, title, body: SharedString::default(), chat: None, msg: None, direct: true, kind: ToastKind::Info, at: Instant::now(), file: None }, cx);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn shot(&mut self, cx: &mut Context<Self>) {
        let Some(host) = self.host.clone() else { return };
        self.flash_at = Some(Instant::now());
        cx.notify();
        let me = cx.entity().downgrade();
        // The blur is the overlay's, not the game's: the shot is taken without it.
        let unblur = host.captures_backdrop() && self.bg_sent.get().is_some_and(|b| b > 0);
        if unblur {
            host.backdrop(0, true);
            self.bg_sent.set(Some(0));
        }
        let name = self.game.name.clone();
        cx.spawn(async move |_, cx| {
            if unblur {
                cx.background_executor().timer(std::time::Duration::from_millis(80)).await;
            }
            let (tx, rx) = futures::channel::oneshot::channel();
            cx.update(|cx| {
                host.screenshot(
                    &name,
                    Box::new(move |path| {
                        let _ = tx.send(path);
                    }),
                    cx,
                )
            });
            let path = rx.await.ok().flatten();
            me.update(cx, |o, cx| {
                if unblur {
                    o.bg_sent.set(None);
                }
                let (title, body) = match &path {
                    Some(p) => (crate::t::overlay_shot_saved(), SharedString::from(p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())),
                    None => (crate::t::overlay_shot_failed(), SharedString::default()),
                };
                o.library_fresh &= path.is_none();
                o.push_toast(Toast { key: toast_key(), npub: None, title, body, chat: None, msg: None, direct: true, kind: ToastKind::Shot, at: Instant::now(), file: path }, cx);
            })
            .ok();
        })
        .detach();
    }

    fn clip(&mut self, cx: &mut Context<Self>) {
        if self.saving_clip {
            return;
        }
        let me = cx.entity().downgrade();
        let wait = crate::capture::recording(&self.game.label).then(toast_key);
        let saving = crate::capture::save_clip(&self.game.label, &self.game.name);
        if let Some(key) = wait {
            self.saving_clip = true;
            self.push_toast(Toast { key, npub: None, title: crate::t::overlay_clip_saving(), body: SharedString::default(), chat: None, msg: None, direct: true, kind: ToastKind::Saving, at: Instant::now(), file: None }, cx);
        }
        cx.spawn(async move |_, cx| {
            let saved = saving.await;
            me.update(cx, |o, cx| {
                let (title, body, kind, file) = match saved {
                    Some((path, secs)) => (SharedString::from(format!("{} · {}", crate::t::overlay_clip_saved(), crate::t::overlay_secs(secs))), SharedString::from(path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()), ToastKind::Clip, Some(path)),
                    None => (crate::t::overlay_clip_none(), crate::t::overlay_clip_none_hint(), ToastKind::Info, None),
                };
                if let Some(key) = wait {
                    o.saving_clip = false;
                    o.toasts.retain(|t| t.key != key);
                }
                o.library_fresh &= file.is_none();
                o.push_toast(Toast { key: toast_key(), npub: None, title, body, chat: None, msg: None, direct: true, kind, at: Instant::now(), file }, cx);
            })
            .ok();
        })
        .detach();
    }

    /// How far the open or close has run (0..1), and whether it is the open.
    pub(crate) fn motion(&self) -> (f32, bool) {
        let dur = if self.open { 620. } else { 140. };
        let t = match self.moved_at {
            Some(at) if !crate::motion::reduced() => (at.elapsed().as_secs_f32() * 1000. / dur).min(1.),
            _ => 1.,
        };
        (t, self.open)
    }

    /// Edit layout shows, coming or going.
    pub(crate) fn staging(&self) -> bool {
        self.editing || self.edit_k > 0.
    }

    /// Mid-close: the hub still draws, fading.
    pub(crate) fn closing(&self) -> Option<f32> {
        let (t, open) = self.motion();
        (!open && t < 1.).then_some(t)
    }

    /// Seconds since the open began: what each part's entrance is timed from. Closing, the
    /// entrance holds where it stood.
    pub(crate) fn since_open(&self) -> f32 {
        if crate::motion::reduced() {
            return 10.;
        }
        if !self.open {
            return self.entrance_at_close;
        }
        self.moved_at.map_or(10., |a| a.elapsed().as_secs_f32())
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        crate::capture::stop(&self.game.label);
    }
}

impl gpui::Focusable for Overlay {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

/// A cubic-bezier easing at `t` (CSS's `cubic-bezier(x1, y1, x2, y2)`).
pub(crate) fn ease(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    crate::kit::bezier(x1, y1, x2, y2)(t.clamp(0., 1.))
}

/// An entrance's progress `elapsed` seconds in, after `delay`, over `dur`.
pub(crate) fn phase(elapsed: f32, delay: f32, dur: f32) -> f32 {
    ((elapsed - delay) / dur).clamp(0., 1.)
}

impl Render for Overlay {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // It lies over a game, so it keeps its own dark colours whatever ground the app wears.
        crate::kit::true_colors(self.draw(window, cx))
    }
}

impl Overlay {
    fn draw(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        self.area = area(window);
        self.sync_backdrop();
        // An empty composer holds no one's typing: the capture shortcuts still capture.
        let idle = self.composer.focus_handle(cx).is_focused(window) && self.composer.read(cx).text().is_empty();
        let typing = self.open && !idle && !self.focus.is_focused(window) && window.focused(cx).is_some();
        if typing != self.typing_sent.replace(typing)
            && let Some(host) = &self.host
        {
            host.typing(typing);
        }
        let tier = Tier::of(self.area);
        ALONE.set(self.host.as_ref().is_some_and(|h| h.alone()));
        let on = self.on_act(cx);
        let (t, open) = self.motion();
        if t < 1. {
            window.request_slide_frame();
        }
        self.edit_k = crate::kit::ease(
            format!("ov-edit:{}", self.game.label).into(),
            if self.editing { 1. } else { 0. },
            if self.editing { 0.26 } else { 0.18 },
            crate::kit::css_ease(),
        );
        let k = self.edit_k;
        let hub = (k < 1. && (open || t < 1.)).then(|| self.hub(tier, &on, window, cx));
        let hub = hub.map(|h| if k > 0. { gpui::zoom(h).scale(1. - 0.03 * k).opacity(1. - k).into_any_element() } else { h });
        let hud = self.hud(tier, &on, window, cx);
        self.take_composer = false;
        self.release_presses(window, cx);
        // Editing, the hub fades out beneath the editor; leaving, it returns over it.
        let (under, over) = if self.editing { (hub, Some(hud)) } else { (Some(hud), hub) };
        // The app's shared parts (tiles, rows, chips) ask for frames through the easing flag.
        if crate::kit::easing() {
            window.request_animation_frame();
        }
        let toggle = on.clone();
        let picked = cx.entity().downgrade();
        let card = self.ask_card(&on, window);
        // Switched off for this game, the request is all that's drawn.
        let alone = self.asking.as_ref().is_some_and(|a| a.alone);
        div()
            .id("game-overlay-root")
            .font_family(crate::theme::INTER)
            .lang_fonts()
            .text_color(crate::theme::c(crate::theme::TEXT))
            .text_size(px(16.))
            // Relative, so smaller subtext under a name sits tight rather than at 16 px's spacing.
            .line_height(gpui::relative(1.35))
            .track_focus(&self.focus)
            .key_context("GameOverlay")
            .on_key_down(move |e, w, cx| {
                if e.keystroke.key == "escape" {
                    toggle(Act::Close, w, cx);
                    cx.stop_propagation();
                } else if e.keystroke.key == "enter" && picked.upgrade().is_some_and(|o| o.read(cx).enter_picks(w, cx)) {
                    // Pressed from outside the overlay's own update, which the action takes again.
                    toggle(Act::Voice(crate::voice::Act::Talk), w, cx);
                    cx.stop_propagation();
                }
            })
            .absolute()
            .inset_0()
            .size_full()
            .children(self.open.then(|| crate::keyboard::catch(true, window, cx)))
            .children(self.open.then(|| crate::pad::cursor(cx)))
            .children(self.open.then(|| crate::keyboard::keyboard(cx)))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    // A phone's whole window clears its keyboard instead.
                    .bottom(if crate::keyboard::HERE { window.insets().ime.bottom } else { px(0.) })
                    .children(under.filter(|_| !alone))
                    .children(over.filter(|_| !alone)),
            )
            .children(self.viewing.as_ref().filter(|_| open).map(|(v, _)| v.clone()))
            .children(self.trimming.as_ref().filter(|_| open).map(|(e, _)| e.clone()))
            .children(card.filter(|_| open))
            .child(crate::kit::pump_all())
            .into_any_element()
    }
}

/// What a phone's overlay is drawn over.
pub(crate) const PHONE_GROUND: u32 = 0x070a0d;

thread_local!(static ALONE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

/// The overlay being drawn has the screen to itself.
pub(crate) fn alone() -> bool {
    ALONE.get()
}

/// A top-to-bottom shade as flat bands under `d`'s content: a phone's GPU works a gradient out
/// pixel by pixel, at several times a frame's budget for a panel. `lip` lights its top edge.
fn bands(d: gpui::Div, radius: f32, top: u32, bottom: u32, lip: gpui::Hsla) -> gpui::Div {
    const STEPS: u32 = 16;
    let at = |i: u32| {
        let mix = |shift: u32| {
            let (a, b) = ((top >> shift) & 0xff, (bottom >> shift) & 0xff);
            ((a * (STEPS - i) + b * i + STEPS / 2) / STEPS) << shift
        };
        crate::theme::c(mix(16) | mix(8) | mix(0))
    };
    let r = px(radius.max(0.));
    // A box rounds by at most half its height, so each end shows half of one two radii tall.
    let end = || div().absolute().left_0().right_0().h(r * 2.);
    let half = |end: gpui::Div| div().relative().h(r).flex_shrink_0().overflow_hidden().child(end);
    d.child(
        div()
            .absolute()
            .inset_0()
            .flex()
            .flex_col()
            .child(half(end().top_0().rounded_t(r).bg(at(0)).border_t_1().border_color(lip)))
            .children((0..=STEPS).map(|i| div().flex_1().bg(at(i))))
            .child(half(end().bottom_0().rounded_b(r).bg(at(STEPS)))),
    )
}

/// Glass: the overlay's panels. Matte smoke with a thin light edge; it reads over any game.
pub(crate) fn glass(d: gpui::Div, radius: f32) -> gpui::Div {
    use crate::theme::{c, ca, white_a};
    let d = d.rounded(px(radius)).border_1().border_color(white_a(0.085));
    let lip = gpui::BoxShadow { color: white_a(0.09), offset: gpui::point(px(0.), px(1.)), blur_radius: px(0.), spread_radius: px(0.), inset: true };
    // Over black the glass looks the same solid, and a wide blurred shadow can't be seen.
    if alone() {
        // The rim is solid: seen through, it would show the ground, as the bands end inside it.
        return bands(d.border_color(c(0x262629)), radius - 1., 0x1a1a1e, 0x09090b, lip.color);
    }
    d.bg(gpui::linear_gradient(180., gpui::linear_color_stop(ca(30, 30, 34, 0.86), 0.), gpui::linear_color_stop(ca(10, 10, 12, 0.92), 1.)))
        .shadow(vec![
            lip,
            gpui::BoxShadow { color: ca(0, 0, 0, 0.5), offset: gpui::point(px(0.), px(28.)), blur_radius: px(70.), spread_radius: px(0.), inset: false },
        ])
}

/// A section label, as the Community sidebar draws its Categories.
pub(crate) fn label(text: impl AsRef<str>) -> gpui::Div {
    crate::kit::spaced_cut(text.as_ref().to_uppercase(), 0.99)
        .font_weight(gpui::FontWeight::BOLD)
        .text_size(px(11.))
        .line_height(px(24.))
        .text_color(crate::theme::c(0x8a8a8a))
}

/// A keycap, as the hints draw them.
pub(crate) fn keycap(label: impl Into<SharedString>) -> gpui::Div {
    use crate::theme::{c, white_a};
    let label = label.into();
    // A lone mark (` ' ,) is a speck at caption size.
    let mark = label.chars().count() == 1 && label.chars().all(|ch| ch.is_ascii_punctuation());
    div()
        .flex()
        .items_center()
        .justify_center()
        .min_w(px(26.))
        .h(px(24.))
        .px(px(7.))
        .rounded(px(7.))
        .bg(white_a(0.1))
        .text_size(px(if mark { 17. } else { 12. }))
        .font_weight(if mark { gpui::FontWeight::BOLD } else { gpui::FontWeight::SEMIBOLD })
        .text_color(c(crate::theme::TEXT))
        .child(label)
}

/// Whether what [`hotkey_caps`] names reaches the overlay: keys that don't are never offered.
pub(crate) fn summon_works() -> bool {
    !crate::pad::summon_hint().is_empty() || crate::programs::key_trouble(&hotkey()).is_none()
}

/// The hotkey as keycaps.
pub(crate) fn hotkey_caps() -> Vec<AnyElement> {
    let pad = crate::pad::summon_hint();
    if pad.is_empty() { hotkey().caps() } else { pad }.into_iter().map(|c| keycap(c).into_any_element()).collect()
}

#[cfg(test)]
mod tests {
    use super::{capture_defaults, hotkey_of, layout};

    #[test]
    fn a_mac_takes_capture_shortcuts_off_the_media_keys() {
        for letters in [true, false] {
            let (clip, shot) = capture_defaults(letters);
            for key in [clip, shot] {
                let h = layout::Hotkey::parse(key).expect(key);
                assert!(h.alt, "{key}");
                assert_eq!(h.code.starts_with('F'), !letters, "{key}");
            }
            assert_ne!(clip, shot);
        }
    }

    #[test]
    fn a_game_shortcut_needs_a_modifier_unless_it_is_a_function_key() {
        fn of(s: &'static str) -> Option<String> {
            hotkey_of(&gpui::Keystroke::parse(s).unwrap()).map(|h| h.as_str())
        }
        assert_eq!(of("shift-`").as_deref(), Some("shift+Backquote"));
        assert_eq!(of("ctrl-alt-o").as_deref(), Some("ctrl+alt+KeyO"));
        assert_eq!(of("f9").as_deref(), Some("F9"));
        assert_eq!(of("a"), None);
        assert_eq!(of("escape"), None);
    }

    use gpui::{AppContext as _, Context, IntoElement, Render, Window, div};

    struct Main;

    impl Render for Main {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
        }
    }

    /// A game window: draws by reading the app, as the overlay does every frame.
    struct Game(gpui::Entity<Main>);

    impl Render for Game {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let _ = self.0.read(cx);
            div()
        }
    }

    fn draw(handle: gpui::AnyWindowHandle, cx: &mut gpui::TestAppContext) {
        cx.update_window(handle, |_, window, cx| window.draw(cx).clear(cx)).unwrap();
    }

    #[gpui::test]
    fn the_app_keeps_its_window_when_a_game_that_read_it_closes(cx: &mut gpui::TestAppContext) {
        let main = cx.add_window(|_, _| Main);
        let app = main.update(cx, |_, _, cx| cx.entity()).unwrap();
        draw(main.into(), cx);
        let game = cx.add_window({
            let app = app.clone();
            move |_, _| Game(app)
        });
        draw(game.into(), cx);
        let mut async_cx = cx.to_async();
        let weak = app.downgrade();
        let during = weak.update_in(&mut async_cx, |_, window, _| window.window_handle().window_id());
        assert_eq!(during.ok(), Some(main.window_id()));

        cx.update_window(game.into(), |_, window, _| window.remove_window()).unwrap();
        cx.update(|_| {});
        let after = weak.update_in(&mut async_cx, |_, window, _| window.window_handle().window_id());
        assert_eq!(after.ok(), Some(main.window_id()));
    }

    /// The conversation as the hub lays it out: a list between a header and the composer, in a
    /// zoomed, occluding panel over the veil.
    struct Conversation(gpui::ListState, u8);

    impl Render for Conversation {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            use gpui::{InteractiveElement as _, ParentElement as _, Styled as _, px};
            let rows = gpui::list(self.0.clone(), |_, _, _| div().h(px(2000.)).into_any_element()).flex_1().min_h_0();
            if self.1 == 0 {
                return div().size_full().flex().flex_col().child(rows).into_any_element();
            }
            div()
                .relative()
                .size_full()
                .child(div().id("veil").absolute().inset_0().bg(gpui::black().opacity(0.4)).on_mouse_down(gpui::MouseButton::Left, |_, _, _| {}))
                .child(
                    div().absolute().top(px(52.)).left(px(8.)).w(px(380.)).h(px(500.)).child(
                        gpui::zoom(
                            div()
                                .id("panel")
                                .occlude()
                                .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                .size_full()
                                .flex()
                                .flex_col()
                                .overflow_hidden()
                                .bg(gpui::black())
                                .child(
                                    div().relative().size_full().flex().flex_col().child(
                                        div().flex_1().min_h_0().flex().child(
                                            div()
                                                .relative()
                                                .flex_1()
                                                .min_w_0()
                                                .flex()
                                                .flex_col()
                                                .child(div().h(px(50.)).flex_shrink_0())
                                                .child(rows)
                                                .child(div().h(px(60.)).flex_shrink_0()),
                                        ),
                                    ),
                                ),
                        )
                        .shift(0., 0.)
                        .scale(1.),
                    ),
                )
                .into_any_element()
        }
    }

    #[gpui::test]
    fn the_wheel_scrolls_a_chat_up_from_its_newest_message(cx: &mut gpui::TestAppContext) {
        wheel(cx, 0);
    }

    #[gpui::test]
    fn the_wheel_scrolls_a_chat_up_in_the_hub(cx: &mut gpui::TestAppContext) {
        wheel(cx, 1);
    }

    fn wheel(cx: &mut gpui::TestAppContext, kind: u8) {
        use gpui::{AppContext as _, IntoElement as _, ListAlignment, ListState, point, px, size};
        let list = ListState::new(1, ListAlignment::Bottom, px(400.));
        let cx = cx.add_empty_window();
        let view = {
            let list = list.clone();
            move |_: &mut Window, cx: &mut gpui::App| cx.new(|_| Conversation(list.clone(), kind)).into_any_element()
        };
        cx.draw(point(px(0.), px(0.)), size(px(800.), px(600.)), view.clone());
        let before = list.scroll_px_offset_for_scrollbar().y;
        cx.simulate_event(gpui::ScrollEvent {
            position: point(px(200.), px(300.)),
            delta: gpui::ScrollDelta::Pixels(point(px(0.), px(120.))),
            ..Default::default()
        });
        assert_eq!(list.scroll_px_offset_for_scrollbar().y - before, px(120.));
    }

    #[gpui::test]
    fn something_lent_to_a_game_comes_home_when_it_closes(cx: &mut gpui::TestAppContext) {
        let main = cx.add_window(|_, _| Main);
        let lent = main.update(cx, |_, _, cx| cx.new(|_| Main)).unwrap();
        draw(main.into(), cx);
        let game = cx.add_window({
            let lent = lent.clone();
            move |_, _| Game(lent)
        });
        draw(game.into(), cx);
        cx.update_window(game.into(), |_, window, _| window.remove_window()).unwrap();
        cx.update(|_| {});
        let mut async_cx = cx.to_async();
        let after = lent.downgrade().update_in(&mut async_cx, |_, window, _| window.window_handle().window_id());
        assert_eq!(after.ok(), Some(main.window_id()));
    }
}
