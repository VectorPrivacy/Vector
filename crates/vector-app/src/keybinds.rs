//! Rebindable keyboard shortcuts: the actions, their default chords per platform, the device's
//! overrides and the lookup the root key handler asks. A chord is looked up in a hash map, so a
//! keystroke that binds nothing costs one hash and an idle window costs nothing.

use std::collections::HashMap;

use gpui::{Keystroke, SharedString};

use crate::t;

/// Whether there are keys to bind: an Android device may only have its touchscreen.
pub fn available() -> bool {
    #[cfg(target_os = "android")]
    return gpui_platform::hardware_keyboard();
    #[cfg(not(target_os = "android"))]
    true
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Action {
    QuickSwitcher,
    SearchChat,
    PrevChannel,
    NextChannel,
    PrevUnread,
    NextUnread,
    PrevMention,
    NextMention,
    PrevCommunity,
    NextCommunity,
    BackChat,
    MarkRead,
    MarkCommunityRead,
    OldestUnread,
    FocusComposer,
    UploadFile,
    EmojiPicker,
    ToggleMembers,
    TogglePins,
    NewChat,
    NewCommunity,
    ToggleMute,
    ToggleDeafen,
    ReturnToVoice,
    StartCall,
    AnswerCall,
    EndCall,
    OpenSettings,
    CheatSheet,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Navigation,
    Messages,
    Voice,
    App,
}

impl Group {
    pub const ALL: [Group; 4] = [Group::Navigation, Group::Messages, Group::Voice, Group::App];

    pub fn label(self) -> SharedString {
        match self {
            Group::Navigation => t::keys_group_navigation(),
            Group::Messages => t::keys_group_messages(),
            Group::Voice => t::keys_group_voice(),
            Group::App => t::keys_group_app(),
        }
    }
}

pub struct Def {
    pub action: Action,
    /// The stored name of the action.
    pub id: &'static str,
    pub group: Group,
    pub label: fn() -> SharedString,
    /// Defaults on Windows and Linux, then on macOS, as chords where `mod` is Ctrl or Cmd. Empty is unbound.
    pub other: &'static str,
    pub mac: &'static str,
}

macro_rules! def {
    ($a:ident, $id:literal, $g:ident, $l:path, $o:literal, $m:literal) => {
        Def { action: Action::$a, id: $id, group: Group::$g, label: $l, other: $o, mac: $m }
    };
}

/// In the order the settings page and the cheat sheet list them.
pub const DEFS: &[Def] = &[
    def!(QuickSwitcher, "quick-switcher", Navigation, t::keys_quick_switcher, "mod-k", "mod-k"),
    def!(SearchChat, "search-chat", Navigation, t::keys_search_chat, "mod-f", "mod-f"),
    def!(PrevChannel, "prev-channel", Navigation, t::keys_prev_channel, "alt-up", "alt-up"),
    def!(NextChannel, "next-channel", Navigation, t::keys_next_channel, "alt-down", "alt-down"),
    def!(PrevUnread, "prev-unread", Navigation, t::keys_prev_unread, "alt-shift-up", "alt-shift-up"),
    def!(NextUnread, "next-unread", Navigation, t::keys_next_unread, "alt-shift-down", "alt-shift-down"),
    def!(PrevMention, "prev-mention", Navigation, t::keys_prev_mention, "ctrl-alt-shift-up", "ctrl-alt-shift-up"),
    def!(NextMention, "next-mention", Navigation, t::keys_next_mention, "ctrl-alt-shift-down", "ctrl-alt-shift-down"),
    def!(PrevCommunity, "prev-community", Navigation, t::keys_prev_community, "ctrl-alt-up", "ctrl-alt-up"),
    def!(NextCommunity, "next-community", Navigation, t::keys_next_community, "ctrl-alt-down", "ctrl-alt-down"),
    def!(BackChat, "back-chat", Navigation, t::keys_back_chat, "alt-left", "ctrl-alt-left"),
    def!(MarkRead, "mark-read", Messages, t::keys_mark_read, "escape", "escape"),
    def!(MarkCommunityRead, "mark-community-read", Messages, t::keys_mark_community_read, "shift-escape", "shift-escape"),
    def!(OldestUnread, "oldest-unread", Messages, t::keys_oldest_unread, "shift-pageup", "shift-pageup"),
    def!(FocusComposer, "focus-composer", Messages, t::keys_focus_composer, "mod-l", "mod-l"),
    def!(UploadFile, "upload-file", Messages, t::keys_upload_file, "mod-shift-u", "mod-shift-u"),
    def!(EmojiPicker, "emoji-picker", Messages, t::keys_emoji_picker, "mod-shift-e", "mod-shift-e"),
    def!(ToggleMembers, "toggle-members", Messages, t::keys_toggle_members, "mod-u", "mod-u"),
    def!(TogglePins, "toggle-pins", Messages, t::keys_toggle_pins, "mod-p", "mod-p"),
    def!(NewChat, "new-chat", Messages, t::keys_new_chat, "mod-n", "mod-n"),
    def!(NewCommunity, "new-community", Messages, t::keys_new_community, "mod-shift-n", "mod-shift-n"),
    def!(ToggleMute, "toggle-mute", Voice, t::keys_toggle_mute, "mod-shift-m", "mod-shift-m"),
    def!(ToggleDeafen, "toggle-deafen", Voice, t::keys_toggle_deafen, "mod-shift-d", "mod-shift-d"),
    def!(ReturnToVoice, "return-to-voice", Voice, t::keys_return_to_voice, "ctrl-alt-a", "ctrl-alt-a"),
    def!(StartCall, "start-call", Voice, t::keys_start_call, "mod-[", "mod-["),
    def!(AnswerCall, "answer-call", Voice, t::keys_answer_call, "mod-shift-a", "mod-shift-a"),
    def!(EndCall, "end-call", Voice, t::keys_end_call, "mod-shift-h", "mod-shift-h"),
    def!(OpenSettings, "open-settings", App, t::keys_open_settings, "mod-,", "mod-,"),
    def!(CheatSheet, "cheat-sheet", App, t::keys_cheat_sheet, "mod-/", "mod-/"),
];

pub fn def(a: Action) -> &'static Def {
    DEFS.iter().find(|d| d.action == a).expect("every action has a definition")
}

const IS_MAC: bool = cfg!(target_os = "macos");

/// A modifier set and a key, as `ctrl-alt-shift-cmd-key`: the one spelling of each chord.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Chord(String);

/// Why a chord can't be a shortcut.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refusal {
    /// Nothing held with the key, so it would swallow typing.
    Plain,
    /// The message box's own editing keys.
    Reserved,
}

impl Chord {
    /// `mod` is Cmd on macOS and Ctrl elsewhere.
    pub fn parse_for(s: &str, mac: bool) -> Option<Chord> {
        let (mut ctrl, mut alt, mut shift, mut cmd) = (false, false, false, false);
        let mut rest = s;
        loop {
            if let Some(r) = rest.strip_prefix("mod-") {
                if mac { cmd = true } else { ctrl = true }
                rest = r;
            } else if let Some(r) = rest.strip_prefix("ctrl-") {
                ctrl = true;
                rest = r;
            } else if let Some(r) = rest.strip_prefix("alt-") {
                alt = true;
                rest = r;
            } else if let Some(r) = rest.strip_prefix("shift-") {
                shift = true;
                rest = r;
            } else if let Some(r) = rest.strip_prefix("cmd-") {
                cmd = true;
                rest = r;
            } else {
                break;
            }
        }
        Self::build(ctrl, alt, shift, cmd, rest)
    }

    pub fn parse(s: &str) -> Option<Chord> {
        Self::parse_for(s, IS_MAC)
    }

    fn build(ctrl: bool, alt: bool, shift: bool, cmd: bool, key: &str) -> Option<Chord> {
        if key.is_empty() || matches!(key, "shift" | "control" | "ctrl" | "alt" | "platform" | "cmd" | "function" | "fn") {
            return None;
        }
        let mut out = String::new();
        for (on, name) in [(ctrl, "ctrl-"), (alt, "alt-"), (shift, "shift-"), (cmd, "cmd-")] {
            if on {
                out.push_str(name);
            }
        }
        out.push_str(&key.to_lowercase());
        Some(Chord(out))
    }

    /// The chord a key press makes; None for a bare modifier.
    pub fn of(k: &Keystroke) -> Option<Chord> {
        let m = &k.modifiers;
        Self::build(m.control, m.alt, m.shift, m.platform, &k.key)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The press that makes this chord.
    pub fn keystroke(&self) -> Keystroke {
        let (control, alt, shift, platform, key) = self.parts();
        let modifiers = gpui::Modifiers { control, alt, shift, platform, function: false };
        Keystroke { modifiers, key: key.to_string(), key_char: None }
    }

    fn parts(&self) -> (bool, bool, bool, bool, &str) {
        let mut rest = self.0.as_str();
        let (mut ctrl, mut alt, mut shift, mut cmd) = (false, false, false, false);
        loop {
            if let Some(r) = rest.strip_prefix("ctrl-") {
                ctrl = true;
                rest = r;
            } else if let Some(r) = rest.strip_prefix("alt-") {
                alt = true;
                rest = r;
            } else if let Some(r) = rest.strip_prefix("shift-") {
                shift = true;
                rest = r;
            } else if let Some(r) = rest.strip_prefix("cmd-") {
                cmd = true;
                rest = r;
            } else {
                return (ctrl, alt, shift, cmd, rest);
            }
        }
    }

    /// Whether this can be a shortcut here: held with a modifier (or Esc or a function key, which
    /// type nothing), and not one of the message box's own editing keys.
    pub fn check(&self) -> Result<(), Refusal> {
        self.check_for(IS_MAC)
    }

    pub fn check_for(&self, mac: bool) -> Result<(), Refusal> {
        let (ctrl, alt, _, cmd, key) = self.parts();
        let silent = matches!(key, "escape" | "pageup" | "pagedown") || (key.len() >= 2 && key.starts_with('f') && key[1..].bytes().all(|b| b.is_ascii_digit()));
        if !(ctrl || alt || cmd || silent) {
            return Err(Refusal::Plain);
        }
        let reserved: &[&str] = if mac {
            &[
                "cmd-z", "cmd-shift-z", "cmd-a", "cmd-c", "cmd-v", "cmd-x", "cmd-b", "cmd-i", "cmd-e", "cmd-shift-x", "cmd-enter",
                "cmd-left", "cmd-right", "cmd-shift-left", "cmd-shift-right", "alt-left", "alt-right", "alt-shift-left",
                "alt-shift-right", "alt-backspace", "alt-delete", "ctrl-cmd-space", "cmd-q",
            ]
        } else {
            &[
                "ctrl-z", "ctrl-shift-z", "ctrl-y", "ctrl-a", "ctrl-c", "ctrl-v", "ctrl-x", "ctrl-b", "ctrl-i", "ctrl-e",
                "ctrl-shift-x", "ctrl-enter", "ctrl-left", "ctrl-right", "ctrl-shift-left", "ctrl-shift-right",
                "ctrl-backspace", "ctrl-delete",
            ]
        };
        if reserved.contains(&self.0.as_str()) {
            return Err(Refusal::Reserved);
        }
        Ok(())
    }

    /// The caps to draw, modifiers first: glyphs on macOS, names elsewhere.
    pub fn caps(&self) -> Vec<SharedString> {
        self.caps_for(IS_MAC)
    }

    pub fn caps_for(&self, mac: bool) -> Vec<SharedString> {
        let (ctrl, alt, shift, cmd, key) = self.parts();
        let mut out: Vec<SharedString> = Vec::new();
        let names: [(bool, SharedString); 4] = if mac {
            [(ctrl, "⌃".into()), (alt, "⌥".into()), (shift, "⇧".into()), (cmd, "⌘".into())]
        } else {
            [(ctrl, t::keys_key_ctrl()), (alt, t::keys_key_alt()), (shift, t::keys_key_shift()), (cmd, t::keys_key_win())]
        };
        for (on, name) in names {
            if on {
                out.push(name);
            }
        }
        out.push(key_cap(key, mac));
        out
    }

    /// `Ctrl + Shift + K`, or `⌃⇧K` where the glyphs run together.
    pub fn text(&self) -> SharedString {
        self.text_for(IS_MAC)
    }

    pub fn text_for(&self, mac: bool) -> SharedString {
        let caps = self.caps_for(mac);
        if mac { caps.concat().into() } else { caps.join(" + ").into() }
    }
}

fn key_cap(key: &str, mac: bool) -> SharedString {
    match key {
        "up" => "↑".into(),
        "down" => "↓".into(),
        "left" => "←".into(),
        "right" => "→".into(),
        "escape" => t::keys_key_esc(),
        "pageup" => t::keys_key_page_up(),
        "pagedown" => t::keys_key_page_down(),
        "enter" if mac => "↩".into(),
        "enter" => t::keys_key_enter(),
        "backspace" if mac => "⌫".into(),
        "backspace" => t::keys_key_backspace(),
        "delete" if mac => "⌦".into(),
        "delete" => t::keys_key_delete(),
        "tab" => t::keys_key_tab(),
        "space" => t::keys_key_space(),
        "home" => t::keys_key_home(),
        "end" => t::keys_key_end(),
        k => k.to_uppercase().into(),
    }
}

/// What a recorded chord ran into.
#[derive(Clone, PartialEq, Debug)]
pub enum Notice {
    /// `chord` for `action` is already `other`'s: replace it or leave it.
    Conflict { action: Action, chord: Chord, other: Action },
    Refused(Chord, Refusal),
}

pub struct Keymap {
    chords: HashMap<Action, Option<Chord>>,
    by_chord: HashMap<Chord, Action>,
    /// The action whose shortcut the next key press sets.
    pub recording: Option<Action>,
    /// The game overlay shortcut the next key press sets.
    pub recording_game: Option<crate::overlay::Key>,
    pub notice: Option<Notice>,
    /// The cheat sheet is open.
    pub sheet: bool,
    /// What the settings page's field has typed.
    pub filter: String,
}

const STORE_KEY: &str = "keybinds";

fn default_chord(d: &Def, mac: bool) -> Option<Chord> {
    Chord::parse_for(if mac { d.mac } else { d.other }, mac)
}

impl Keymap {
    pub fn load() -> Self {
        let stored: HashMap<String, String> =
            crate::backend::device::get(STORE_KEY).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        Self::from_overrides(&stored, IS_MAC)
    }

    pub fn from_overrides(stored: &HashMap<String, String>, mac: bool) -> Self {
        let mut chords = HashMap::new();
        for d in DEFS {
            let chord = match stored.get(d.id) {
                Some(s) => Chord::parse_for(s, mac).filter(|c| c.check_for(mac).is_ok()),
                None => default_chord(d, mac),
            };
            chords.insert(d.action, chord);
        }
        let mut km = Keymap { chords, by_chord: HashMap::new(), recording: None, recording_game: None, notice: None, sheet: false, filter: String::new() };
        km.index();
        km
    }

    /// First action wins a chord two stored overrides share.
    fn index(&mut self) {
        self.by_chord.clear();
        for d in DEFS {
            if let Some(Some(c)) = self.chords.get(&d.action) {
                self.by_chord.entry(c.clone()).or_insert(d.action);
            }
        }
    }

    pub fn chord(&self, a: Action) -> Option<&Chord> {
        self.chords.get(&a).and_then(|c| c.as_ref())
    }

    pub fn lookup(&self, c: &Chord) -> Option<Action> {
        self.by_chord.get(c).copied()
    }

    pub fn is_default(&self, a: Action) -> bool {
        self.chord(a) == default_chord(def(a), IS_MAC).as_ref()
    }

    pub fn all_default(&self) -> bool {
        DEFS.iter().all(|d| self.is_default(d.action))
    }

    /// The overrides this device keeps: what differs from the defaults, `""` for unbound.
    fn overrides(&self) -> HashMap<&'static str, String> {
        DEFS.iter()
            .filter(|d| !self.is_default(d.action))
            .map(|d| (d.id, self.chord(d.action).map(|c| c.as_str().to_owned()).unwrap_or_default()))
            .collect()
    }

    fn save(&mut self) {
        self.index();
        let over = self.overrides();
        if over.is_empty() {
            crate::backend::device::set(STORE_KEY, "");
        } else if let Ok(json) = serde_json::to_string(&over) {
            crate::backend::device::set(STORE_KEY, json);
        }
    }

    /// Binds `chord` to `action`, or says why not.
    pub fn assign(&mut self, action: Action, chord: Chord) {
        self.notice = None;
        if let Err(why) = chord.check() {
            self.notice = Some(Notice::Refused(chord, why));
            return;
        }
        if let Some(other) = self.lookup(&chord).filter(|o| *o != action) {
            self.notice = Some(Notice::Conflict { action, chord, other });
            return;
        }
        self.chords.insert(action, Some(chord));
        self.save();
    }

    /// Takes the chord from whoever held it.
    pub fn replace(&mut self) {
        if let Some(Notice::Conflict { action, chord, other }) = self.notice.take() {
            self.chords.insert(other, None);
            self.chords.insert(action, Some(chord));
            self.save();
        }
    }

    pub fn clear(&mut self, a: Action) {
        self.notice = None;
        self.chords.insert(a, None);
        self.save();
    }

    /// Back to the default, which frees it from whoever took it meanwhile.
    pub fn reset(&mut self, a: Action) {
        self.notice = None;
        let default = default_chord(def(a), IS_MAC);
        if let Some(c) = &default
            && let Some(holder) = self.lookup(c).filter(|h| *h != a)
        {
            self.chords.insert(holder, None);
        }
        self.chords.insert(a, default);
        self.save();
    }

    pub fn reset_all(&mut self) {
        self.notice = None;
        for d in DEFS {
            self.chords.insert(d.action, default_chord(d, IS_MAC));
        }
        self.save();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique() {
        let mut ids: Vec<_> = DEFS.iter().map(|d| d.id).collect();
        ids.sort_unstable();
        let n = ids.len();
        ids.dedup();
        assert_eq!(n, ids.len());
    }

    #[test]
    fn every_action_is_defined_once() {
        let mut seen = std::collections::HashSet::new();
        for d in DEFS {
            assert!(seen.insert(d.action));
        }
    }

    #[test]
    fn defaults_parse_check_and_never_collide() {
        for mac in [false, true] {
            let mut used: HashMap<Chord, &str> = HashMap::new();
            for d in DEFS {
                let s = if mac { d.mac } else { d.other };
                let c = Chord::parse_for(s, mac).unwrap_or_else(|| panic!("{} has no default", d.id));
                assert_eq!(c.check_for(mac), Ok(()), "{} default {s}", d.id);
                if let Some(prev) = used.insert(c, d.id) {
                    panic!("{} and {prev} share a default (mac: {mac})", d.id);
                }
            }
        }
    }

    #[test]
    fn mod_is_cmd_on_a_mac_and_ctrl_elsewhere() {
        assert_eq!(Chord::parse_for("mod-shift-k", true).unwrap().as_str(), "shift-cmd-k");
        assert_eq!(Chord::parse_for("mod-shift-k", false).unwrap().as_str(), "ctrl-shift-k");
    }

    #[test]
    fn spelling_is_canonical_whatever_the_order() {
        assert_eq!(Chord::parse_for("shift-alt-ctrl-Up", false), Chord::parse_for("ctrl-alt-shift-up", false));
    }

    #[test]
    fn punctuation_keys_survive_parsing() {
        assert_eq!(Chord::parse_for("mod--", false).unwrap().as_str(), "ctrl--");
        assert_eq!(Chord::parse_for("mod-[", false).unwrap().as_str(), "ctrl-[");
    }

    #[test]
    fn a_bare_letter_or_a_text_editing_key_is_refused() {
        assert_eq!(Chord::parse("k").unwrap().check(), Err(Refusal::Plain));
        assert_eq!(Chord::parse("shift-k").unwrap().check(), Err(Refusal::Plain));
        assert_eq!(Chord::parse_for("mod-z", false).unwrap().check_for(false), Err(Refusal::Reserved));
        assert_eq!(Chord::parse_for("mod-a", true).unwrap().check_for(true), Err(Refusal::Reserved));
        assert_eq!(Chord::parse("f5").unwrap().check(), Ok(()));
        assert_eq!(Chord::parse("escape").unwrap().check(), Ok(()));
    }

    #[test]
    fn captions_follow_the_platform() {
        let c = Chord::parse_for("mod-shift-up", true).unwrap();
        assert_eq!(c.text_for(true).as_ref(), "⇧⌘↑");
        let c = Chord::parse_for("mod-shift-up", false).unwrap();
        assert_eq!(c.text_for(false).as_ref(), "Ctrl + Shift + ↑");
    }

    #[test]
    fn an_override_replaces_a_default_and_an_empty_one_unbinds() {
        let mut stored = HashMap::new();
        stored.insert("quick-switcher".to_owned(), "ctrl-alt-j".to_owned());
        stored.insert("search-chat".to_owned(), String::new());
        let km = Keymap::from_overrides(&stored, false);
        assert_eq!(km.chord(Action::QuickSwitcher).unwrap().as_str(), "ctrl-alt-j");
        assert_eq!(km.chord(Action::SearchChat), None);
        assert_eq!(km.lookup(&Chord::parse_for("mod-k", false).unwrap()), None);
        assert_eq!(km.lookup(&Chord::parse_for("ctrl-alt-j", false).unwrap()), Some(Action::QuickSwitcher));
    }

    #[test]
    fn a_stored_chord_the_box_keeps_is_dropped() {
        let mut stored = HashMap::new();
        stored.insert("mark-read".to_owned(), "ctrl-z".to_owned());
        let km = Keymap::from_overrides(&stored, false);
        assert_eq!(km.chord(Action::MarkRead), None);
    }

    #[test]
    fn a_taken_chord_asks_before_it_moves() {
        let mut km = Keymap::from_overrides(&HashMap::new(), IS_MAC);
        let theirs = km.chord(Action::QuickSwitcher).unwrap().clone();
        km.assign(Action::SearchChat, theirs.clone());
        assert_eq!(km.notice, Some(Notice::Conflict { action: Action::SearchChat, chord: theirs.clone(), other: Action::QuickSwitcher }));
        assert_ne!(km.chord(Action::SearchChat), Some(&theirs));
        km.replace();
        assert_eq!(km.chord(Action::SearchChat), Some(&theirs));
        assert_eq!(km.chord(Action::QuickSwitcher), None);
        km.reset(Action::QuickSwitcher);
        assert_eq!(km.chord(Action::QuickSwitcher), Some(&theirs));
        assert_eq!(km.chord(Action::SearchChat), None);
    }
}
