//! What each keyboard shortcut does, and recording a new one (`keybinds.rs` holds the bindings).

use gpui::{Context, Focusable as _, KeyDownEvent, Window};

use super::{CallGo, Screen, VectorApp, backend, messaging};
use crate::keybinds::{Action, Chord};

#[derive(Clone, Copy, PartialEq)]
enum Pick {
    Any,
    Unread,
    Mention,
}

impl VectorApp {
    /// Runs the shortcut the key press makes, if it makes one. Escape chords are asked last, once
    /// every layer that closes on Escape has passed.
    pub(super) fn key_down(&mut self, e: &KeyDownEvent, late: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !matches!(self.screen, Screen::Main) || self.popup.is_some() {
            return false;
        }
        let Some(chord) = Chord::of(&e.keystroke) else { return false };
        if late && self.keys.borrow().sheet && e.keystroke.key == "escape" {
            self.keys.borrow_mut().sheet = false;
            cx.notify();
            return true;
        }
        if (e.keystroke.key == "escape") != late {
            return false;
        }
        let action = self.keys.borrow().lookup(&chord);
        action.is_some_and(|a| self.run_key(a, window, cx))
    }

    /// Typing a printable key where no field has focus lands in the open chat's message box.
    pub(super) fn type_to_focus(&mut self, e: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let m = &e.keystroke.modifiers;
        if m.control || m.alt || m.platform || m.function {
            return false;
        }
        let Some(ch) = e.keystroke.key_char.as_deref().filter(|s| {
            let mut it = s.chars();
            it.next().is_some_and(|c| !c.is_control() && !c.is_whitespace()) && it.next().is_none()
        }) else {
            return false;
        };
        if !matches!(self.screen, Screen::Main)
            || self.open.is_none()
            || self.popup.is_some()
            || self.menu.is_some()
            || self.settings.is_some()
            || self.profile.is_some()
            || self.new_chat.is_some()
            || self.search.is_some()
            || self.nexus.is_some()
            || self.viewer.is_some()
            || self.model_viewer.is_some()
            || self.start.is_some()
        {
            return false;
        }
        // i18n-exempt: key context names
        if window.context_stack().iter().any(|k| k.contains("TextInput") || k.contains("Select") || k.contains("Menu")) {
            return false;
        }
        let input = self.input.clone();
        window.focus(&input.focus_handle(cx), cx);
        input.update(cx, |i, cx| i.type_text(ch, window, cx));
        true
    }

    fn run_key(&mut self, action: Action, window: &mut Window, cx: &mut Context<Self>) -> bool {
        use crate::community::Act;
        match action {
            Action::QuickSwitcher => self.open_search(false, window, cx),
            Action::SearchChat => {
                let here = self.open.is_some();
                self.open_search(here, window, cx);
            }
            Action::PrevChannel => return self.step_chat(false, Pick::Any, window, cx),
            Action::NextChannel => return self.step_chat(true, Pick::Any, window, cx),
            Action::PrevUnread => return self.step_chat(false, Pick::Unread, window, cx),
            Action::NextUnread => return self.step_chat(true, Pick::Unread, window, cx),
            Action::PrevMention => return self.step_chat(false, Pick::Mention, window, cx),
            Action::NextMention => return self.step_chat(true, Pick::Mention, window, cx),
            Action::PrevCommunity => return self.step_community(false, window, cx),
            Action::NextCommunity => return self.step_community(true, window, cx),
            Action::BackChat => {
                let Some(id) = self.prev_open.take().filter(|id| self.store.borrow().chat(id).is_some()) else { return false };
                self.settings = None;
                if self.store.borrow().community_of(&id).is_some() {
                    self.open_channel(id.to_string(), window, cx);
                } else {
                    self.open_chat(id, window, cx);
                }
            }
            Action::MarkRead => {
                let Some(id) = self.open.clone() else { return false };
                let unread = self.store.borrow().chat(&id).is_some_and(|c| self.store.borrow().unread_count(c) > 0);
                if !unread {
                    return false;
                }
                self.chat_mark_read(id.to_string(), cx);
            }
            Action::MarkCommunityRead => match self.community.as_ref().map(|v| v.id.clone()) {
                Some(id) => {
                    if !self.live {
                        return false;
                    }
                    let rx = backend::run(backend::community::mark_read(id));
                    cx.spawn(async move |this, cx| {
                        let _ = rx.await;
                        this.update(cx, |this, cx| this.refresh_unread(cx)).ok();
                    })
                    .detach();
                }
                None => {
                    let unread = self.unread_dms();
                    if unread.is_empty() {
                        return false;
                    }
                    for id in unread {
                        self.chat_mark_read(id, cx);
                    }
                }
            },
            Action::OldestUnread => {
                if self.unread_jump.is_none() {
                    return false;
                }
                self.jump_to_unread(cx);
            }
            Action::FocusComposer => {
                if self.open.is_none() || self.settings.is_some() {
                    return false;
                }
                window.focus(&self.input.focus_handle(cx), cx);
            }
            Action::UploadFile => {
                if self.open.is_none() || self.settings.is_some() {
                    return false;
                }
                self.pick_file(window, cx);
            }
            Action::EmojiPicker => {
                if self.open.is_none() || self.settings.is_some() {
                    return false;
                }
                self.toggle_picker(None, window, cx);
            }
            Action::ToggleMembers => {
                if self.community.is_none() {
                    return false;
                }
                self.on_community(Act::Panel, window, cx);
            }
            Action::TogglePins => {
                let Some(id) = self.open.clone().filter(|id| self.pins.button(id).is_some()) else { return false };
                let _ = id;
                self.on_pins(crate::pins::Act::Toggle, window, cx);
            }
            Action::NewChat => self.open_new_chat(window, cx),
            Action::NewCommunity => self.open_create_community(window, cx),
            Action::ToggleMute => {
                if self.voice.session.is_some() {
                    self.voice_mic(cx);
                } else if self.call.id.is_some() {
                    self.on_call(crate::call::Act::Mic, window, cx);
                } else {
                    return false;
                }
            }
            Action::ToggleDeafen => {
                if self.voice.session.is_none() {
                    return false;
                }
                self.voice_deafen(cx);
            }
            Action::ReturnToVoice => {
                let Some(channel) = self.voice.session.as_ref().map(|s| s.channel_id.clone()) else { return false };
                self.settings = None;
                self.open_channel(channel, window, cx);
            }
            Action::StartCall => {
                let Some(peer) = self.open.clone().filter(|id| {
                    let me = self.store.borrow().my_npub.clone();
                    id.starts_with("npub1") && **id != *me
                }) else {
                    return false;
                };
                if self.call.id.is_some() {
                    return false;
                }
                self.with_realtime_consent(CallGo::Start(peer.to_string()), cx);
            }
            Action::AnswerCall => {
                if !self.call.incoming() {
                    return false;
                }
                self.on_call(crate::call::Act::Accept, window, cx);
            }
            Action::EndCall => {
                if self.call.id.is_none() {
                    return false;
                }
                let act = if self.call.incoming() { crate::call::Act::Reject } else { crate::call::Act::Hangup };
                self.on_call(act, window, cx);
            }
            Action::OpenSettings => self.open_settings("appearance", window, cx),
            Action::CheatSheet => {
                let open = !self.keys.borrow().sheet;
                self.keys.borrow_mut().sheet = open;
                if open {
                    window.focus(&self.root_focus, cx);
                }
            }
        }
        cx.notify();
        true
    }

    /// The open list's chats in the order they are shown: a Community's channels, else the DMs.
    fn nav_ids(&self) -> Vec<String> {
        let store = self.store.borrow();
        if let Some(com) = self.community.as_ref().and_then(|v| store.community(&v.id)) {
            let mut out: Vec<String> = com.channels.iter().filter(|c| c.category_id.is_none() && c.visible()).map(|c| c.channel_id.clone()).collect();
            for cat in &com.categories {
                out.extend(
                    com.channels
                        .iter()
                        .filter(|c| c.category_id.as_deref() == Some(cat.category_id.as_str()) && c.visible())
                        .map(|c| c.channel_id.clone()),
                );
            }
            return out;
        }
        let mut dms: Vec<&str> = store
            .chats
            .iter()
            .filter(|c| c.id != store.my_npub && store.listed(c) && !store.is_request(c) && !store.is_archived(c))
            .map(|c| c.id.as_str())
            .collect();
        dms.sort_by_key(|id| store.pin_rank(id).unwrap_or(usize::MAX));
        dms.into_iter().map(String::from).collect()
    }

    /// The next (or previous) chat in the list that has what `pick` asks, wrapping at the ends.
    fn step_chat(&mut self, down: bool, pick: Pick, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let ids = self.nav_ids();
        let n = ids.len();
        if n == 0 {
            return false;
        }
        let here = self.open.as_ref().and_then(|o| ids.iter().position(|i| i == o.as_ref()));
        let found = {
            let store = self.store.borrow();
            (1..=n)
                .map(|k| match (here, down) {
                    (Some(h), true) => (h + k) % n,
                    (Some(h), false) => (h + n - k % n) % n,
                    (None, true) => k - 1,
                    (None, false) => n - k,
                })
                .map(|i| &ids[i])
                .find(|id| {
                    Some(id.as_str()) != self.open.as_deref()
                        && store.chat(id).is_some_and(|c| match pick {
                            Pick::Any => true,
                            Pick::Unread => store.unread_count(c) > 0,
                            Pick::Mention => store.unread_count(c) > 0 && crate::pings::count(&store, c) > 0,
                        })
                })
                .cloned()
        };
        let Some(id) = found else { return false };
        self.settings = None;
        if self.community.is_some() {
            self.open_channel(id, window, cx);
        } else {
            self.open_chat(id.into(), window, cx);
        }
        true
    }

    /// Home (the DMs), then each Community in the rail's order, wrapping.
    fn step_community(&mut self, down: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let order = {
            let store = self.store.borrow();
            crate::rail::painted(&store, &store.rail)
        };
        let n = order.len() + 1;
        if n < 2 {
            return false;
        }
        let here = self.community.as_ref().and_then(|v| order.iter().position(|c| *c == v.id)).map_or(0, |i| i + 1);
        let next = if down { (here + 1) % n } else { (here + n - 1) % n };
        let act = match next {
            0 => crate::community::Act::Home,
            i => crate::community::Act::Open(order[i - 1].clone()),
        };
        self.on_community(act, window, cx);
        true
    }

    /// A key press while a shortcut is being recorded: Esc cancels, anything else is the chord.
    pub(super) fn record_key(&mut self, k: &gpui::Keystroke, cx: &mut Context<Self>) -> bool {
        let Some(action) = self.keys.borrow().recording else { return false };
        if self.settings.is_none() {
            self.keys.borrow_mut().recording = None;
            return false;
        }
        let Some(chord) = Chord::of(k) else { return false };
        {
            let mut km = self.keys.borrow_mut();
            km.recording = None;
            if chord.as_str() != "escape" {
                km.assign(action, chord);
            }
        }
        crate::pane::notify(&self.panes.settings, cx);
        cx.notify();
        true
    }

    pub(super) fn key_act(&mut self, act: crate::settings::KeyAct, cx: &mut Context<Self>) {
        use crate::settings::KeyAct;
        {
            let mut km = self.keys.borrow_mut();
            match act {
                KeyAct::Record(a) => {
                    km.notice = None;
                    km.recording = if km.recording == Some(a) { None } else { Some(a) };
                }
                KeyAct::Clear(a) => km.clear(a),
                KeyAct::Reset(a) => km.reset(a),
                KeyAct::ResetAll => km.reset_all(),
                KeyAct::Replace => km.replace(),
                KeyAct::Dismiss => km.notice = None,
                KeyAct::Sheet => {
                    km.recording = None;
                    km.sheet = true;
                }
            }
        }
        crate::pane::notify(&self.panes.settings, cx);
        cx.notify();
    }
}
