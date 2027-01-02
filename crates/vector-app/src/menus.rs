//! The macOS menu bar. Items that run a shortcut take their name, chord and effect from the
//! keymap (`keybinds.rs`, `ui_keys.rs`). The window answers a chord before the menu bar is asked,
//! so the bar only shows those chords, and answers them itself when no window is up.

use std::cell::RefCell;
use std::rc::Rc;

use gpui::{App, KeyBinding, Keymap as Chords, Menu, MenuItem, OsAction, SharedString, SystemMenuType, WindowHandle};
use objc2::MainThreadMarker;
#[cfg(feature = "devctl")]
use objc2_app_kit::NSEvent;
use objc2_app_kit::{NSApplication, NSEventModifierFlags, NSEventType, NSMenu};
#[cfg(feature = "devctl")]
use objc2_foundation::{NSPoint, NSString};

use crate::keybinds::{Action, Chord, Keymap, def};
use crate::ui::VectorApp;
use crate::{composer, t};

const DOCS: &str = "https://docs.vectorapp.io";
const WEBSITE: &str = "https://vectorapp.io";

/// A menu item that runs a keyboard shortcut's action.
#[derive(Clone, PartialEq, Debug, gpui::Action)]
#[action(namespace = vector, no_json)]
struct RunKey(Action);

/// What the bar does itself.
#[derive(Clone, Copy, PartialEq, Debug, gpui::Action)]
#[action(namespace = vector, no_json)]
enum Do {
    About,
    Hide,
    HideOthers,
    ShowAll,
    Close,
    FullScreen,
    Minimise,
    Zoom,
    AllToFront,
    Docs,
    Website,
    Licences,
}

#[derive(Clone, Copy, PartialEq)]
enum Run {
    Key(Action),
    Do(Do),
    Edit(OsAction),
    Quit,
    Services,
}

struct Entry {
    label: SharedString,
    run: Run,
    chord: Option<Chord>,
}

/// Each menu's name and items; `None` is a separator.
type Bar = Vec<(SharedString, Vec<Option<Entry>>)>;

const WINDOW_MENU: usize = 6;
const HELP_MENU: usize = 7;

fn bar(keys: &Keymap) -> Bar {
    // Esc closes an open menu, so it can't also pick an item.
    let key = |a: Action| {
        let chord = keys.chord(a).filter(|c| c.as_str() != "escape").cloned();
        Some(Entry { label: (def(a).label)(), run: Run::Key(a), chord })
    };
    // A standard chord bound to something else is that shortcut's.
    let item = |label: SharedString, run: Run, chord: &str| {
        let chord = Chord::parse_for(chord, true).filter(|c| keys.lookup(c).is_none());
        Some(Entry { label, run, chord })
    };
    let app = |label, what, chord| item(label, Run::Do(what), chord);
    let edit = |label, what, chord| item(label, Run::Edit(what), chord);
    vec![
        (
            "Vector".into(), // i18n-exempt: the app's name
            vec![
                app(t::menus_about(), Do::About, ""),
                None,
                key(Action::OpenSettings).map(|e| Entry { label: t::menus_settings(), ..e }),
                None,
                item(t::menus_services(), Run::Services, ""),
                None,
                app(t::menus_hide(), Do::Hide, "cmd-h"),
                app(t::menus_hide_others(), Do::HideOthers, "alt-cmd-h"),
                app(t::menus_show_all(), Do::ShowAll, ""),
                None,
                item(t::menus_quit(), Run::Quit, "cmd-q"),
            ],
        ),
        (
            t::menus_file(),
            vec![
                key(Action::NewChat),
                key(Action::NewCommunity),
                None,
                key(Action::UploadFile),
                None,
                key(Action::MarkRead),
                key(Action::MarkCommunityRead),
                None,
                app(t::menus_close(), Do::Close, "cmd-w"),
            ],
        ),
        (
            t::menus_edit(),
            vec![
                edit(t::menus_undo(), OsAction::Undo, "cmd-z"),
                edit(t::menus_redo(), OsAction::Redo, "shift-cmd-z"),
                None,
                edit(t::menus_cut(), OsAction::Cut, "cmd-x"),
                edit(t::menus_copy(), OsAction::Copy, "cmd-c"),
                edit(t::menus_paste(), OsAction::Paste, "cmd-v"),
                edit(t::menus_select_all(), OsAction::SelectAll, "cmd-a"),
                None,
                key(Action::SearchChat),
                key(Action::EmojiPicker),
            ],
        ),
        (
            t::menus_view(),
            vec![
                key(Action::ToggleMembers),
                key(Action::TogglePins),
                None,
                app(t::menus_full_screen(), Do::FullScreen, "ctrl-cmd-f"),
            ],
        ),
        (
            t::menus_go(),
            vec![
                key(Action::QuickSwitcher),
                key(Action::BackChat),
                None,
                key(Action::PrevChannel),
                key(Action::NextChannel),
                key(Action::PrevUnread),
                key(Action::NextUnread),
                key(Action::PrevMention),
                key(Action::NextMention),
                None,
                key(Action::PrevCommunity),
                key(Action::NextCommunity),
                None,
                key(Action::OldestUnread),
                key(Action::FocusComposer),
            ],
        ),
        (
            t::menus_call(),
            vec![
                key(Action::StartCall),
                key(Action::AnswerCall),
                key(Action::EndCall),
                None,
                key(Action::ToggleMute),
                key(Action::ToggleDeafen),
                None,
                key(Action::ReturnToVoice),
            ],
        ),
        (
            t::menus_window(),
            vec![
                app(t::menus_minimise(), Do::Minimise, "cmd-m"),
                app(t::menus_zoom(), Do::Zoom, ""),
                None,
                app(t::menus_all_to_front(), Do::AllToFront, ""),
            ],
        ),
        (
            t::menus_help(),
            vec![
                app(t::menus_docs(), Do::Docs, ""),
                app(t::menus_website(), Do::Website, ""),
                key(Action::CheatSheet),
                None,
                app(t::menus_licences(), Do::Licences, ""),
            ],
        ),
    ]
}

fn bind<A: gpui::Action>(chord: Option<&Chord>, action: A, chords: &mut Vec<KeyBinding>, cx: &App) {
    if let Some(c) = chord
        && let Ok(b) = KeyBinding::load(c.as_str(), Box::new(action), None, false, None, cx)
    {
        chords.push(b);
    }
}

fn native(entry: Option<Entry>, chords: &mut Vec<KeyBinding>, cx: &App) -> MenuItem {
    let Some(Entry { label, run, chord }) = entry else { return MenuItem::separator() };
    let chord = chord.as_ref();
    macro_rules! item {
        ($action:expr) => {{
            bind(chord, $action, chords, cx);
            MenuItem::action(label, $action)
        }};
        ($action:expr, $os:ident) => {{
            bind(chord, $action, chords, cx);
            MenuItem::os_action(label, $action, OsAction::$os)
        }};
    }
    match run {
        Run::Services => MenuItem::os_submenu(label, SystemMenuType::Services),
        Run::Key(a) => item!(RunKey(a)),
        Run::Do(d) => item!(d),
        Run::Quit => item!(crate::QuitApp),
        Run::Edit(OsAction::Undo) => item!(composer::Undo, Undo),
        Run::Edit(OsAction::Redo) => item!(composer::Redo, Redo),
        Run::Edit(OsAction::Cut) => item!(composer::Cut, Cut),
        Run::Edit(OsAction::Copy) => item!(composer::Copy, Copy),
        Run::Edit(OsAction::Paste) => item!(composer::Paste, Paste),
        Run::Edit(OsAction::SelectAll) => item!(composer::SelectAll, SelectAll),
    }
}

struct Installed {
    window: WindowHandle<VectorApp>,
    keys: Rc<RefCell<Keymap>>,
}

impl gpui::Global for Installed {}

pub fn install(window: WindowHandle<VectorApp>, cx: &mut App) {
    let Ok(keys) = window.read_with(cx, |app, _| app.keys()) else { return };
    cx.set_global(Installed { window, keys });
    cx.on_action(|r: &RunKey, cx| {
        let a = r.0;
        // The active window is mid-update while it dispatches.
        cx.defer(move |cx| {
            let window = cx.global::<Installed>().window;
            window
                .update(cx, |app, window, cx| {
                    if !window.is_window_active() {
                        crate::tray::show(window, cx);
                    }
                    if app.takes_keys() {
                        app.run_key(a, window, cx);
                    }
                })
                .ok();
        });
    });
    cx.on_action(|what: &Do, cx| {
        let what = *what;
        cx.defer(move |cx| act(what, cx));
    });
    cx.on_validate_menu_action(|action, cx| {
        if let Some(r) = action.as_any().downcast_ref::<RunKey>() {
            return Some(can_run(r.0, cx));
        }
        match action.as_any().downcast_ref::<Do>()? {
            Do::Close | Do::Minimise | Do::Zoom | Do::FullScreen => Some(cx.active_window().is_some()),
            _ => Some(true),
        }
    });
    refresh(cx);
}

fn can_run(a: Action, cx: &mut App) -> bool {
    let (window, pressed) = {
        let bar = cx.global::<Installed>();
        (bar.window, bar.keys.borrow().chord(a).is_some_and(pressed))
    };
    // The window has had this chord already, and passed on it or belongs to something else.
    if pressed && cx.active_window().is_some() {
        return false;
    }
    window.read_with(cx, |app, _| app.takes_keys() && app.can_run_key(a)).unwrap_or(false)
}

/// Whether the event being handled is this chord's key press.
fn pressed(chord: &Chord) -> bool {
    let Some(event) = MainThreadMarker::new().and_then(|m| NSApplication::sharedApplication(m).currentEvent()) else { return false };
    if event.r#type() != NSEventType::KeyDown {
        return false;
    }
    let flags = event.modifierFlags();
    let key = event.charactersIgnoringModifiers().map(|s| s.to_string()).unwrap_or_default();
    let spelled = format!(
        "{}{}{}{}{}",
        if flags.contains(NSEventModifierFlags::Control) { "ctrl-" } else { "" },
        if flags.contains(NSEventModifierFlags::Option) { "alt-" } else { "" },
        if flags.contains(NSEventModifierFlags::Shift) { "shift-" } else { "" },
        if flags.contains(NSEventModifierFlags::Command) { "cmd-" } else { "" },
        key_name(&key),
    );
    Chord::parse_for(&spelled, true).as_ref() == Some(chord)
}

/// AppKit's character for a key, as chords name it.
fn key_name(key: &str) -> &str {
    match key {
        "\u{f700}" => "up",
        "\u{f701}" => "down",
        "\u{f702}" => "left",
        "\u{f703}" => "right",
        "\u{f72c}" => "pageup",
        "\u{f72d}" => "pagedown",
        "\u{1b}" => "escape",
        k => k,
    }
}

/// Draws the bar again: its names or chords changed.
pub fn refresh(cx: &mut App) {
    if !cx.has_global::<Installed>() {
        return;
    }
    cx.defer(|cx| {
        let keys = cx.global::<Installed>().keys.clone();
        let mut chords = vec![];
        let menus: Vec<Menu> = bar(&keys.borrow())
            .into_iter()
            .map(|(name, items)| Menu::new(name).items(items.into_iter().map(|e| native(e, &mut chords, cx)).collect::<Vec<_>>()))
            .collect();
        cx.set_menus_with_keymap(menus, &Chords::new(chords));
        roles();
    });
}

/// Tells AppKit which menus it keeps: the window list, the Help search field and Services.
fn roles() {
    let Some(mtm) = MainThreadMarker::new() else { return };
    let app = NSApplication::sharedApplication(mtm);
    let Some(main) = app.mainMenu() else { return };
    let sub = |menu: &NSMenu, i: usize| menu.itemAtIndex(i as isize).and_then(|item| item.submenu());
    app.setWindowsMenu(sub(&main, WINDOW_MENU).as_deref());
    // AppKit lists a window as it opens or is renamed, and these already have.
    for window in app.windows().iter().filter(|w| w.isVisible() && w.canBecomeMainWindow() && !w.isExcludedFromWindowsMenu()) {
        app.addWindowsItem_title_filename(&window, &window.title(), false);
    }
    app.setHelpMenu(sub(&main, HELP_MENU).as_deref());
    let services = sub(&main, 0).and_then(|vector| (0..vector.numberOfItems()).find_map(|i| sub(&vector, i as usize)));
    app.setServicesMenu(services.as_deref());
}

/// AppKit calls that can call back into the app, which must not be mid-update then.
fn appkit(cx: &mut App, f: impl FnOnce(&NSApplication) + 'static) {
    cx.spawn(async move |_| {
        if let Some(mtm) = MainThreadMarker::new() {
            f(&NSApplication::sharedApplication(mtm));
        }
    })
    .detach();
}

fn act(what: Do, cx: &mut App) {
    let main = cx.global::<Installed>().window;
    let active = cx.active_window();
    let is_main = active.is_some_and(|w| w.window_id() == main.window_id());
    match what {
        Do::About => appkit(cx, |app| app.orderFrontStandardAboutPanel(None)),
        Do::Hide => cx.hide(),
        Do::HideOthers => cx.hide_other_apps(),
        Do::ShowAll => cx.unhide_other_apps(),
        Do::AllToFront => appkit(cx, |app| app.arrangeInFront(None)),
        Do::Docs => cx.open_url(DOCS),
        Do::Website => cx.open_url(WEBSITE),
        Do::Licences => crate::licences::open(cx),
        // The main window's own buttons answer to the tray, as its title strip's do.
        Do::Close if is_main => {
            main.update(cx, |_, window, cx| crate::tray::close(window, cx)).ok();
        }
        Do::Minimise if is_main => {
            main.update(cx, |_, window, cx| crate::tray::minimize(window, cx)).ok();
        }
        Do::Close => appkit(cx, |app| {
            if let Some(w) = app.keyWindow() {
                w.performClose(None);
            }
        }),
        Do::Minimise | Do::Zoom | Do::FullScreen => {
            let Some(active) = active else { return };
            active
                .update(cx, |_, window, _| match what {
                    Do::Minimise => window.minimize_window(),
                    Do::Zoom => window.zoom_window(),
                    _ => window.toggle_fullscreen(),
                })
                .ok();
        }
    }
}

/// `dev:menu`: the bar as AppKit holds it, items checked as opening a menu does.
/// `dev:menu:<menu>/<item>`: picks that item.
#[cfg(feature = "devctl")]
pub fn dev(path: &str, cx: &mut App) {
    let path = path.to_owned();
    appkit(cx, move |app| {
        let Some(main) = app.mainMenu() else { return };
        let mut out = serde_json::Map::new();
        for i in 0..main.numberOfItems() {
            let Some(menu) = main.itemAtIndex(i).and_then(|item| item.submenu()) else { continue };
            menu.update();
            let mut items = vec![];
            for j in 0..menu.numberOfItems() {
                let Some(item) = menu.itemAtIndex(j) else { continue };
                if path == format!("{}/{}", menu.title(), item.title()) {
                    menu.performActionForItemAtIndex(j);
                    return;
                }
                let mask = item.keyEquivalentModifierMask();
                let held = [
                    (NSEventModifierFlags::Control, "ctrl-"),
                    (NSEventModifierFlags::Option, "alt-"),
                    (NSEventModifierFlags::Shift, "shift-"),
                    (NSEventModifierFlags::Command, "cmd-"),
                ];
                let key = item.keyEquivalent().to_string();
                let chord = if key.is_empty() { key } else { held.iter().filter(|(f, _)| mask.contains(*f)).map(|(_, n)| *n).chain([key_name(&key)]).collect() };
                items.push(serde_json::json!([item.title().to_string(), chord, item.isEnabled()]));
            }
            out.insert(menu.title().to_string(), items.into());
        }
        crate::devctl::answer(out.into());
    });
}

/// `dev:nskey:<key code>,<chord>`: a key press from AppKit's own event queue, so the window and
/// the menu bar each get their turn at it.
#[cfg(feature = "devctl")]
pub fn dev_key(spec: &str, cx: &mut App) {
    let Some((code, chord)) = spec.split_once(',').and_then(|(c, k)| Some((c.parse().ok()?, gpui::Keystroke::parse(Box::leak(k.to_owned().into_boxed_str())).ok()?))) else { return };
    appkit(cx, move |app| {
        let m = chord.modifiers;
        let mut flags = NSEventModifierFlags::empty();
        for (on, flag) in [
            (m.control, NSEventModifierFlags::Control),
            (m.alt, NSEventModifierFlags::Option),
            (m.shift, NSEventModifierFlags::Shift),
            (m.platform, NSEventModifierFlags::Command),
        ] {
            if on {
                flags |= flag;
            }
        }
        let key = NSString::from_str(&chord.key);
        let window = app.keyWindow().map_or(0, |w| w.windowNumber());
        for kind in [NSEventType::KeyDown, NSEventType::KeyUp] {
            let event = NSEvent::keyEventWithType_location_modifierFlags_timestamp_windowNumber_context_characters_charactersIgnoringModifiers_isARepeat_keyCode(
                kind, NSPoint::ZERO, flags, 0., window, None, &key, &key, false, code,
            );
            if let Some(event) = event {
                app.postEvent_atStart(&event, false);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::keybinds::DEFS;

    fn entries(keys: &Keymap) -> Vec<Entry> {
        bar(keys).into_iter().flat_map(|(_, items)| items.into_iter().flatten()).collect()
    }

    fn keys(stored: &[(&str, &str)]) -> Keymap {
        let stored: HashMap<String, String> = stored.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
        Keymap::from_overrides(&stored, true)
    }

    fn chord_of(keys: &Keymap, run: Run) -> Option<String> {
        entries(keys).into_iter().find(|e| e.run == run).expect("in the bar").chord.map(|c| c.as_str().to_owned())
    }

    #[test]
    fn every_shortcut_is_in_the_bar_once_with_its_chord() {
        let keys = keys(&[]);
        let all = entries(&keys);
        for d in DEFS {
            let mine: Vec<_> = all.iter().filter(|e| e.run == Run::Key(d.action)).collect();
            assert_eq!(mine.len(), 1, "{}", d.id);
            if d.mac != "escape" {
                assert_eq!(mine[0].chord.as_ref(), keys.chord(d.action), "{}", d.id);
            }
        }
    }

    #[test]
    fn a_rebound_or_removed_shortcut_shows_so() {
        let keys = keys(&[("quick-switcher", "ctrl-alt-j"), ("new-chat", "")]);
        assert_eq!(chord_of(&keys, Run::Key(Action::QuickSwitcher)).as_deref(), Some("ctrl-alt-j"));
        assert_eq!(chord_of(&keys, Run::Key(Action::NewChat)), None);
    }

    #[test]
    fn no_chord_is_shown_twice() {
        for keys in [keys(&[]), keys(&[("new-chat", "cmd-w"), ("search-chat", "cmd-m")])] {
            let mut seen = std::collections::HashSet::new();
            for e in entries(&keys) {
                if let Some(c) = e.chord {
                    assert!(seen.insert(c.clone()), "{} twice", c.as_str());
                }
            }
        }
    }

    #[test]
    fn the_menus_appkit_keeps_are_where_they_are_looked_for() {
        let bar = bar(&keys(&[]));
        assert_eq!(bar[WINDOW_MENU].0, t::menus_window());
        assert_eq!(bar[HELP_MENU].0, t::menus_help());
        assert!(bar[0].1.iter().flatten().any(|e| e.run == Run::Services));
    }

    #[test]
    fn no_menu_opens_ends_or_doubles_on_a_separator() {
        for (name, items) in bar(&keys(&[])) {
            assert!(items.first().unwrap().is_some() && items.last().unwrap().is_some(), "{name}");
            assert!(items.windows(2).all(|w| w[0].is_some() || w[1].is_some()), "{name}");
        }
    }
}
