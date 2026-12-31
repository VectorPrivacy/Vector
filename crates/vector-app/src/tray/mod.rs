//! The system tray (the menu bar on macOS): an icon with a short menu, and Minimise to Tray,
//! which closes the window into it. Hidden there the window draws nothing, while the core keeps
//! its relays, notifications and calls; brought back, its first frame is the state as it is then.

#[cfg(any(target_os = "macos", windows, target_os = "linux"))]
mod icon;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

/// Vector's mark in a square of `size` pixels, as RGBA. Not kept, unlike the icons.
#[cfg(any(target_os = "macos", windows, target_os = "linux"))]
pub fn mark(size: u32) -> Vec<u8> {
    icon::rasterise(size).unwrap_or_else(|| vec![0; (size * size * 4) as usize])
}

use std::cell::RefCell;

use futures::StreamExt;
use futures::channel::mpsc::{UnboundedSender, unbounded};
use gpui::{App, Window, WindowHandle};

use crate::backend::device;
use crate::t;
use crate::ui::VectorApp;

pub const ENABLED_KEY: &str = "minimize_to_tray";
pub const STYLE_KEY: &str = "tray_icon";

/// How long a window brought back from the tray waits for what is on disk to land in its first
/// frame, as a page opening does.
const SHOW_HOLD: std::time::Duration = std::time::Duration::from_millis(100);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    Mono,
    Colour,
}

impl Style {
    /// The tray's custom on each system: macOS draws menu bar items as templates in the bar's
    /// own colour; Windows and Linux trays show apps in colour.
    pub fn platform_default() -> Style {
        if cfg!(target_os = "macos") { Style::Mono } else { Style::Colour }
    }

    pub fn value(self) -> &'static str {
        match self {
            Style::Mono => "mono",
            Style::Colour => "colour",
        }
    }
}

/// Whether this build has a tray to offer at all.
pub const SUPPORTED: bool = cfg!(any(target_os = "macos", windows, target_os = "linux"));

pub fn enabled() -> bool {
    SUPPORTED && device::get(ENABLED_KEY).is_none_or(|v| v == "true")
}

pub fn style() -> Style {
    match device::get(STYLE_KEY).as_deref() {
        Some("mono") => Style::Mono,
        Some("colour") => Style::Colour,
        _ => Style::platform_default(),
    }
}

/// What the tray's own thread or the OS reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// The icon itself was clicked.
    Activate,
    /// The window item: opens the window, or hides it while it shows.
    Open,
    Quit,
}

/// Everything the icon and its menu show.
#[derive(Clone, PartialEq)]
pub struct Look {
    pub style: Style,
    pub unread: u32,
    pub title: String,
    /// The window item: Open while hidden, Hide while shown.
    pub open: String,
    pub quit: String,
    /// The disabled line naming the unread count; empty when there is none.
    pub unread_line: String,
}

impl Look {
    fn now(unread: u32, hidden: bool) -> Look {
        Look {
            style: style(),
            unread,
            title: t::tray_title().to_string(),
            open: if hidden { t::tray_open() } else { t::tray_hide() }.to_string(),
            quit: t::tray_quit().to_string(),
            unread_line: if unread > 0 { t::tray_unread(unread).to_string() } else { String::new() },
        }
    }
}

/// One system's tray icon, owned by GPUI's thread.
pub(crate) trait Backend {
    fn update(&mut self, look: &Look);
    /// Whether a tray host shows the icon now: hiding the window is only safe while one does.
    fn shown(&self) -> bool;
    /// Picks the menu item titled `label` as a click would; dev builds drive the menu with it.
    #[cfg(feature = "devctl")]
    fn press(&self, _label: &str) -> bool {
        false
    }
}

struct State {
    window: Option<WindowHandle<VectorApp>>,
    backend: Option<Box<dyn Backend>>,
    look: Option<Look>,
    unread: u32,
    hidden: bool,
    events: Option<UnboundedSender<Event>>,
}

thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State { window: None, backend: None, look: None, unread: 0, hidden: false, events: None }) };
}

fn create(events: UnboundedSender<Event>) -> Option<Box<dyn Backend>> {
    #[cfg(target_os = "macos")]
    return macos::create(events);
    #[cfg(windows)]
    return windows::create(events);
    #[cfg(target_os = "linux")]
    return linux::create(events);
    #[allow(unreachable_code)]
    {
        drop(events);
        None
    }
}

/// Starts listening for the tray's events on behalf of `window`, and shows the icon if enabled.
pub fn start(window: WindowHandle<VectorApp>, cx: &mut App) {
    if !SUPPORTED {
        return;
    }
    let (tx, mut rx) = unbounded::<Event>();
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.events = Some(tx);
        s.window = Some(window);
    });
    sync();
    cx.spawn(async move |cx| {
        while let Some(event) = rx.next().await {
            // Refused while the app is mid-update; the window lasts as long as the app.
            let mut refused = 0;
            while window.update(cx, |_, window, cx| on_event(event, window, cx)).is_err() {
                refused += 1;
                cx.background_executor().timer(crate::kit::retry_after(refused)).await;
            }
        }
    })
    .detach();
}

/// Brings the icon in line with the settings: made, restyled or removed.
pub fn sync() {
    if !SUPPORTED {
        return;
    }
    let wanted = enabled();
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        if !wanted {
            s.backend = None;
            s.look = None;
            return;
        }
        if s.backend.is_none() {
            let Some(events) = s.events.clone() else { return };
            s.backend = create(events);
            s.look = None;
        }
        let look = Look::now(s.unread, s.hidden);
        if s.look.as_ref() != Some(&look) {
            if let Some(b) = s.backend.as_mut() {
                b.update(&look);
            }
            s.look = Some(look);
        }
    });
}

pub fn set_unread(count: u32) {
    let changed = STATE.with(|s| std::mem::replace(&mut s.borrow_mut().unread, count) != count);
    if changed {
        sync();
    }
}

/// `dev:traymenu:<open|quit>`: that menu item, picked through the OS's own menu.
#[cfg(feature = "devctl")]
pub fn dev_press(which: &str) -> bool {
    STATE.with(|s| {
        let s = s.borrow();
        let (Some(b), Some(look)) = (s.backend.as_ref(), s.look.as_ref()) else { return false };
        let label = match which {
            "open" => &look.open,
            "quit" => &look.quit,
            _ => return false,
        };
        b.press(label)
    })
}

/// Whether the tray can take the window now: on, and a host showing the icon.
pub fn ready() -> bool {
    !crate::steam::game_mode() && enabled() && STATE.with(|s| s.borrow().backend.as_ref().is_some_and(|b| b.shown()))
}

/// The window's close: into the tray when it can take it, else the window really closes.
/// Returns whether to go ahead with closing.
pub fn should_close(window: &mut Window, cx: &mut App) -> bool {
    if !ready() {
        if crate::quitguard::holds() {
            return false;
        }
        crate::winstate::save(window, cx);
        return true;
    }
    hide(window, cx);
    false
}

/// The strip's close button: the same choice as the system's close.
pub fn close(window: &mut Window, cx: &mut App) {
    if should_close(window, cx) {
        window.remove_window();
    }
}

/// The strip's minimise: into the tray when it can take the window.
pub fn minimize(window: &mut Window, cx: &mut App) {
    if ready() {
        hide(window, cx);
    } else {
        window.minimize_window();
    }
}

fn set_hidden(hidden: bool) {
    let changed = STATE.with(|s| std::mem::replace(&mut s.borrow_mut().hidden, hidden) != hidden);
    if changed {
        sync();
    }
}

pub fn hide(window: &mut Window, cx: &mut App) {
    if window.is_window_hidden() {
        return;
    }
    crate::winstate::save(window, cx);
    log::info!("tray: window hidden");
    window.hide_window();
    set_hidden(true);
    // No Dock icon or app switcher entry while only the menu bar item stands for the app.
    #[cfg(target_os = "macos")]
    cx.set_activation_policy(gpui::ActivationPolicy::Accessory);
}

pub fn show(window: &mut Window, cx: &mut App) {
    #[cfg(target_os = "macos")]
    cx.set_activation_policy(gpui::ActivationPolicy::Regular);
    if window.is_window_hidden() {
        log::info!("tray: window shown");
        cx.hold_next_frame(SHOW_HOLD);
        window.show_window();
        set_hidden(false);
    } else {
        crate::steam::raise(window);
    }
}

fn on_event(event: Event, window: &mut Window, cx: &mut App) {
    match event {
        Event::Open if !window.is_window_hidden() && ready() => hide(window, cx),
        Event::Activate | Event::Open => show(window, cx),
        Event::Quit if crate::quitguard::holds() => {}
        Event::Quit => {
            crate::winstate::save(window, cx);
            cx.quit();
        }
    }
}

/// The OS asked to reopen the app (its Dock icon, or launching it again).
pub fn reopen(cx: &mut App) {
    if let Some(window) = STATE.with(|s| s.borrow().window) {
        let _ = window.update(cx, |_, window, cx| show(window, cx));
    }
}
