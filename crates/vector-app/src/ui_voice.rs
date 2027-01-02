//! Voice Channels: joining and leaving, mute and deafen from anywhere, and a member's menu.

use gpui::{Context, Pixels, Point, Window};
use serde_json::Value;

use super::{MenuAct, PopupAct, VectorApp};
use crate::voice::{Act, Member, Session};
use crate::{backend, kit, t};

fn session(v: Option<Value>) -> Option<Session> {
    v.and_then(|v| serde_json::from_value(v).ok())
}

/// The device key for how folded the voice stage was left.
const STAGE_KEY: &str = "voice_stage";

impl VectorApp {
    /// What a session holds now: ours, live; fixtures under VECTOR_VOICE.
    pub(super) fn load_voice_calls(&mut self, cx: &mut Context<Self>) {
        // Fixtures: VECTOR_VOICE_STAGE=expanded|compact|minimised.
        let mode = if self.live { backend::device::get(STAGE_KEY) } else { std::env::var("VECTOR_VOICE_STAGE").ok() };
        self.voice.mode = crate::voice::StageMode::from_key(mode.as_deref().unwrap_or_default());
        if self.live {
            self.voice.party = session(backend::voice::party());
            self.voice_state(backend::voice::state(), cx);
            return;
        }
        let Some(fix) = self.store.borrow().fixture_voice.clone() else { return };
        if let Some(rooms) = fix.get("present").and_then(Value::as_object) {
            for (ch, list) in rooms {
                let list: Vec<Member> = serde_json::from_value(list.clone()).unwrap_or_default();
                self.voice.present.insert(ch.clone(), list);
            }
        }
        let session = fix.get("session").cloned().and_then(|s| serde_json::from_value::<Session>(s).ok());
        self.voice.set_session(session);
        self.voice_tick(cx);
    }

    fn voice_state(&mut self, s: Option<Value>, cx: &mut Context<Self>) {
        self.voice.channel = session(s);
        self.seat_voice(cx);
    }

    /// Arrange the Channel's call and the game's party on screen: one shows as the call, and
    /// a party beside another takes its strip.
    pub(super) fn seat_voice(&mut self, cx: &mut Context<Self>) {
        let before = self.voice.session.as_ref().map(|s| s.channel_id.clone());
        self.voice.seat(self.call.id.is_some());
        let now = self.voice.session.as_ref().map(|s| s.channel_id.clone());
        self.seat_party();
        if before != now
            && let Some(ch) = before
        {
            self.voice_present(&ch);
        }
        if let Some(ch) = now {
            self.voice_present(&ch);
        }
        self.voice_tick(cx);
    }

    fn seat_party(&mut self) {
        let me = self.store.borrow().my_npub.clone();
        self.voice.seat_party(&me);
    }

    /// Back to the game whose party this is.
    pub(super) fn resume_party(&mut self) {
        if let Some(label) = crate::miniapp::voice::holder() {
            crate::miniapp::resume(&label);
        }
    }

    /// Reads who is in a Channel's call; whether that changed.
    pub(super) fn voice_present(&mut self, channel: &str) -> bool {
        if !self.live || channel.starts_with(crate::voice::PARTY) {
            return false;
        }
        let list: Vec<Member> = serde_json::from_value(backend::voice::present(channel)).unwrap_or_default();
        let empty = list.is_empty();
        self.voice.present.insert(channel.to_string(), list.clone()).map_or(!empty, |was| was != list)
    }

    pub(super) fn voice_event(&mut self, name: &str, payload: &Value, cx: &mut Context<Self>) {
        match name {
            "voice_state" => self.voice_state((!payload.is_null()).then(|| payload.clone()), cx),
            "party_state" => {
                self.voice.party = session((!payload.is_null()).then(|| payload.clone()));
                self.seat_voice(cx);
            }
            "voice_levels" | "party_levels" => {
                if let Ok(s) = serde_json::from_value::<Session>(payload.clone()) {
                    if name == "voice_levels" {
                        self.voice.channel = Some(s);
                    } else {
                        self.voice.party = Some(s);
                    }
                    self.voice.seat(self.call.id.is_some());
                    self.seat_party();
                }
                // Rings show in the channel list, the stage and the root's bar.
                self.notify_side(cx);
                crate::pane::notify(&self.panes.chat, cx);
                self.scoped = true;
                return;
            }
            "voice_presence" => {
                if payload.get("channel_id").and_then(Value::as_str).is_none_or(|ch| !self.voice_present(ch)) {
                    self.scoped = true;
                    return;
                }
                // Who is in a channel shows in the channel list and on its stage; in a call,
                // round everything.
                if self.voice.session.is_none() {
                    self.notify_side(cx);
                    crate::pane::notify(&self.panes.chat, cx);
                    self.scoped = true;
                    return;
                }
            }
            _ => return,
        }
        cx.notify();
    }

    /// The bar's clock ticks while we are in a call.
    fn voice_tick(&mut self, cx: &mut Context<Self>) {
        if self.voice_ticking || (self.voice.session.is_none() && self.voice.beside.is_none()) {
            return;
        }
        self.voice_ticking = true;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(std::time::Duration::from_secs(1)).await;
                let going = this
                    .update(cx, |this, cx| {
                        if this.voice.session.is_none() && this.voice.beside.is_none() {
                            this.voice_ticking = false;
                        } else {
                            crate::pane::notify(&this.panes.chrome, cx);
                        }
                        this.voice_ticking
                    })
                    .unwrap_or(false);
                if !going {
                    break;
                }
            }
        })
        .detach();
    }

    /// The full view's controls show, and hide again once the pointer rests off them.
    fn voice_wake_controls(&mut self, cx: &mut Context<Self>) {
        self.voice.controls_until = Some(web_time::Instant::now() + crate::voice::CONTROLS_FOR);
        if self.voice.controls_timer {
            return;
        }
        self.voice.controls_timer = true;
        cx.spawn(async move |this, cx| {
            let mut wait = crate::voice::CONTROLS_FOR;
            loop {
                cx.background_executor().timer(wait).await;
                let next = this
                    .update(cx, |this, cx| {
                        let v = &mut this.voice;
                        let left = v.controls_until.map(|t| t.saturating_duration_since(web_time::Instant::now())).unwrap_or_default();
                        if v.full && (v.controls_hover.get() || !left.is_zero()) {
                            return Some(if left.is_zero() { crate::voice::CONTROLS_FOR } else { left });
                        }
                        v.controls_timer = false;
                        cx.notify();
                        None
                    })
                    .ok()
                    .flatten();
                match next {
                    Some(w) => wait = w,
                    None => break,
                }
            }
        })
        .detach();
    }

    pub(super) fn on_voice(&mut self, act: Act, window: &mut Window, cx: &mut Context<Self>) {
        match act {
            Act::Join(community, channel) => self.voice_join(community, channel, cx),
            Act::Leave => {
                if self.live {
                    // Only the call this bar shows; anything beside it carries on.
                    if self.voice.session.as_ref().is_some_and(|s| s.title.is_some()) {
                        let _ = backend::run(backend::voice::leave_party());
                    } else {
                        let _ = backend::run(backend::voice::leave_channels());
                    }
                } else {
                    self.voice.set_session(None);
                }
            }
            Act::Mic => self.voice_mic(cx),
            Act::Talk => {
                // Only ever unmutes a party that muted us on arrival.
                if self.voice.beside.iter().chain(self.voice.session.iter()).any(|s| s.title.is_some() && s.invite_to_talk) {
                    self.party_set(Some(false), Some(false), cx);
                }
            }
            Act::Route(r) => self.call_cmd(async move { crate::route::set(&r) }, cx),
            Act::Deafen => {
                let Some(s) = self.voice.session.as_ref() else { return };
                let on = !s.deafened;
                self.voice_set(None, Some(on), cx);
            }
            Act::Menu(community, channel, npub, at) => self.voice_menu(community, channel, npub, at, cx),
            Act::Profile(npub, community, key) => {
                let at = self.anchors.borrow().get(&key).copied();
                self.show_mini(npub, Some(community), at, cx);
            }
            Act::Open(_, channel) if channel.starts_with(crate::voice::PARTY) => self.resume_party(),
            Act::Open(community, channel) => {
                if self.community.as_ref().map(|c| c.id.as_str()) != Some(community.as_str()) {
                    self.open_community(community, window, cx);
                }
                self.open_channel(channel, window, cx);
            }
            Act::Move(p) => self.call.pos = Some(p),
            Act::Moved => self.save_pill_pos(),
            Act::Camera(on) => self.set_video(0, on, cx),
            Act::Share(on) => self.set_video(1, on, cx),
            Act::Quality => self.open_stream_sheet(self.stream_tab(), false),
            Act::Pick(npub) => {
                let me = self.store.borrow().my_npub.clone();
                let ch = self
                    .voice
                    .session
                    .as_ref()
                    .map(|s| s.channel_id.clone())
                    .unwrap_or_default();
                let viewing = self.voice.viewing(&ch, &me);
                self.voice.focus = Some(if viewing.as_deref() == Some(npub.as_str()) {
                    String::new()
                } else {
                    npub
                });
            }
            Act::Watch(npub) => {
                self.voice.focus = Some(npub);
                self.voice.mode = crate::voice::StageMode::Expanded;
            }
            Act::HideScreen => self.voice.focus = Some(String::new()),
            Act::Expand => self.voice.expanded = !self.voice.expanded,
            Act::Full(on) => {
                if on {
                    let me = self.store.borrow().my_npub.clone();
                    let ch = self.voice.session.as_ref().map(|s| s.channel_id.clone()).unwrap_or_default();
                    // Held on whoever fills the window, should another start sharing.
                    self.voice.focus = self.voice.viewing(&ch, &me);
                }
                self.voice.full = on && self.voice.focus.as_deref().is_some_and(|f| !f.is_empty());
                self.voice.zoom = Default::default();
                self.voice.controls_hover.set(false);
                if self.voice.full {
                    self.voice_wake_controls(cx);
                }
            }
            Act::WakeControls => {
                let shown = self.voice.controls_shown();
                self.voice_wake_controls(cx);
                if shown {
                    return;
                }
            }
            Act::View(a) => {
                let g = self.voice.zoom_geom.get();
                if !self.voice.zoom.act(g, a) {
                    return;
                }
            }
            Act::Fold => {
                self.voice.mode = self.voice.mode.next(self.voice.compact_fits.get());
                if self.live {
                    backend::device::set(STAGE_KEY, self.voice.mode.key());
                }
            }
            Act::MicAccess => self.mic_access(cx),
            Act::Beside(a) => self.on_party_strip(*a, cx),
        }
        cx.notify();
    }

    /// Someone started talking in game `label`'s party while we're muted: say so over it.
    pub(super) fn voice_nudge(&mut self, label: String, npub: String, cx: &mut Context<Self>) {
        let name = {
            let store = self.store.borrow();
            if store.profiles.get(&npub).is_some_and(|p| p.is_blocked) {
                return;
            }
            store.chat_name(&npub, "")
        };
        #[cfg(any(target_os = "android", target_family = "wasm"))]
        {
            let _ = cx;
            crate::miniapp::voice_card(&label, &t::voice_someone_talking(&name), &t::voice_unmute_question(), &t::start_unmute());
        }
        #[cfg(not(any(target_os = "android", target_family = "wasm")))]
        cx.defer(move |cx| {
            if let Some((_, overlay)) = crate::overlay::over(&label, cx) {
                overlay.update(cx, |o, cx| o.voice_talking(name.into(), cx));
            }
        });
    }

    /// The strip's own mute, deafen and leave: the call beside it is left as it is.
    fn on_party_strip(&mut self, act: Act, cx: &mut Context<Self>) {
        let Some(s) = self.voice.beside.as_ref() else { return };
        match act {
            Act::Mic => {
                let on = !(s.muted || s.deafened);
                let deafened = s.deafened.then_some(false);
                self.party_set(Some(on), deafened, cx);
            }
            Act::Deafen => {
                let on = !s.deafened;
                self.party_set(None, Some(on), cx);
            }
            Act::Leave if self.live => {
                let _ = backend::run(backend::voice::leave_party());
            }
            Act::Open(..) => self.resume_party(),
            Act::Move(p) => self.voice.beside_pos = Some(p),
            _ => {}
        }
    }

    fn party_set(&mut self, muted: Option<bool>, deafened: Option<bool>, cx: &mut Context<Self>) {
        if !self.live {
            return;
        }
        let rx = backend::run(async move {
            if let Some(d) = deafened {
                backend::voice::set_party_deafened(d)?;
            }
            if let Some(m) = muted {
                backend::voice::set_party_muted(m)?;
            }
            Ok(())
        });
        self.toast_err(rx, cx);
    }

    /// Deafened, the mic undeafens and unmutes; under a moderator, it asks and is told why not.
    pub(super) fn voice_mic(&mut self, cx: &mut Context<Self>) {
        let Some(s) = self.voice.session.as_ref() else { return };
        if s.deafened {
            let unmute = s.muted.then_some(false);
            self.voice_set(unmute, Some(false), cx);
        } else if s.server_muted || s.server_deafened {
            self.voice_set(Some(false), None, cx);
        } else {
            let on = !s.muted;
            self.voice_set(Some(on), None, cx);
        }
    }

    fn voice_set(&mut self, muted: Option<bool>, deafened: Option<bool>, cx: &mut Context<Self>) {
        if !self.live {
            if let Some(s) = self.voice.session.as_mut() {
                if let Some(m) = muted {
                    s.muted = m;
                }
                if let Some(d) = deafened {
                    s.deafened = d;
                }
            }
            cx.notify();
            return;
        }
        let rx = backend::run(async move {
            if let Some(d) = deafened {
                backend::voice::set_deafened(d)?;
            }
            if let Some(m) = muted {
                backend::voice::set_muted(m)?;
            }
            Ok(())
        });
        self.toast_err(rx, cx);
    }

    pub(super) fn voice_join(&mut self, community: String, channel: String, cx: &mut Context<Self>) {
        if !self.live || self.voice.joining.is_some() {
            return;
        }
        if vector_core::transport::realtime::check()
            .is_err_and(|e| e == vector_core::transport::realtime::CONSENT_REQUIRED)
        {
            self.popup = Some((
                super::realtime_popup(),
                PopupAct::RealtimeThen(Box::new(move |app, cx| app.voice_join(community, channel, cx))),
            ));
            cx.notify();
            return;
        }
        self.voice.joining = Some(channel.clone());
        let rx = backend::run(backend::voice::join(community, channel));
        cx.spawn(async move |this, cx| {
            let out = rx.await;
            this.update(cx, |this, cx| {
                this.voice.joining = None;
                match out {
                    Ok(Ok(state)) => this.voice_state(Some(state), cx),
                    Ok(Err(e)) => this.show_toast(&e, cx),
                    Err(_) => {}
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn voice_menu(&mut self, community: String, channel: String, npub: String, at: Point<Pixels>, cx: &mut Context<Self>) {
        let me = self.store.borrow().my_npub.clone();
        if npub == me {
            return;
        }
        let volume = self
            .voice
            .session
            .as_ref()
            .filter(|s| s.channel_id == channel)
            .and_then(|s| s.peers.iter().find(|p| p.npub == npub))
            .map_or(1., |p| p.volume);
        self.voice_present(&channel);
        let them = self.voice.present(&channel).iter().find(|p| p.npub == npub).cloned();
        let (mute, deafen, move_) = if self.live { backend::voice::powers(&community, &npub) } else { (true, true, true) };
        let mut rows: Vec<(kit::MenuItem, MenuAct)> = vec![
            if volume == 0. {
                (kit::MenuItem::new(t::voice_unmute_for_me(), "volume-max"), MenuAct::VoiceVolume(npub.clone(), 1.))
            } else {
                (kit::MenuItem::new(t::voice_mute_for_me(), "volume-mute"), MenuAct::VoiceVolume(npub.clone(), 0.))
            },
            (
                kit::MenuItem::slider(t::voice_volume(), volume / 2., t::percent((volume * 100.).round()).to_string()),
                MenuAct::VoiceSlide(npub.clone()),
            ),
        ];
        let mut mods: Vec<(kit::MenuItem, MenuAct)> = Vec::new();
        let act = |action: &'static str, to: Option<String>| MenuAct::VoiceModerate {
            community: community.clone(),
            channel: channel.clone(),
            npub: npub.clone(),
            action,
            to,
        };
        if let Some(them) = &them {
            if mute {
                mods.push(if them.server_muted {
                    (kit::MenuItem::new(t::voice_server_unmute(), "mic-on"), act("unmute", None))
                } else {
                    (kit::MenuItem::new(t::voice_server_mute(), "mic-off"), act("mute", None))
                });
            }
            if deafen {
                mods.push(if them.server_deafened {
                    (kit::MenuItem::new(t::voice_server_undeafen(), "volume-max"), act("undeafen", None))
                } else {
                    (kit::MenuItem::new(t::voice_server_deafen(), "volume-mute"), act("deafen", None))
                });
            }
            if move_ {
                let others: Vec<(String, String)> = self
                    .store
                    .borrow()
                    .community(&community)
                    .map(|c| {
                        c.channels
                            .iter()
                            .filter(|ch| ch.is_voice() && ch.channel_id != channel)
                            .map(|ch| (ch.channel_id.clone(), ch.name.clone()))
                            .collect()
                    })
                    .unwrap_or_default();
                for (id, name) in others {
                    mods.push((kit::MenuItem::new(t::voice_move_to(&name), "volume-max"), act("move", Some(id))));
                }
                mods.push((kit::MenuItem::new(t::voice_disconnect(), "x").danger(), act("disconnect", None)));
            }
        }
        if !mods.is_empty() {
            rows.push((kit::MenuItem::divider(), MenuAct::Nothing));
            rows.extend(mods);
        }
        rows.push((kit::MenuItem::divider(), MenuAct::Nothing));
        rows.push((kit::MenuItem::new(t::member_view_profile(), "user-circle"), MenuAct::ViewProfile(npub)));
        self.show_menu(at, rows, cx);
    }

    pub(super) fn voice_menu_act(&mut self, act: MenuAct, cx: &mut Context<Self>) {
        match act {
            MenuAct::VoiceVolume(npub, v) => self.voice_volume(&npub, v, cx),
            MenuAct::VoiceModerate { community, channel, npub, action, to } => {
                if self.live {
                    let rx = backend::run(backend::voice::moderate(community, channel, npub, action, to));
                    self.toast_err(rx, cx);
                }
            }
            MenuAct::ViewProfile(npub) => self.open_profile(npub, cx),
            _ => {}
        }
    }

    fn voice_volume(&mut self, npub: &str, v: f32, cx: &mut Context<Self>) {
        if let Some(p) = self.voice.session.as_mut().and_then(|s| s.peers.iter_mut().find(|p| p.npub == npub)) {
            p.volume = v;
        }
        if self.live
            && let Err(e) = backend::voice::set_volume(npub, v)
        {
            self.show_toast(&e, cx);
        }
    }

    /// A menu slider moved: the row's value follows, and what it drives applies at once.
    pub(super) fn on_menu_slide(&mut self, ix: usize, frac: f32, cx: &mut Context<Self>) {
        let Some((_, items, acts)) = self.menu.as_mut() else { return };
        let Some(MenuAct::VoiceSlide(npub)) = acts.get(ix) else { return };
        let npub = npub.clone();
        let pct = (frac * 200. / 5.).round() * 5.;
        if let Some(item) = items.get_mut(ix) {
            item.slider = Some((pct / 200., format!("{pct}%").into()));
        }
        self.voice_volume(&npub, pct / 100., cx);
        self.notify_menu(cx);
    }

    pub(super) fn voice_deafen(&mut self, cx: &mut Context<Self>) {
        let on = !self.voice.session.as_ref().is_some_and(|s| s.deafened);
        self.voice_set(None, Some(on), cx);
    }
}
