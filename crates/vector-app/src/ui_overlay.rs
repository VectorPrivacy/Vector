//! What the game overlay borrows from the app: the same stores, caches and components the main
//! window draws with (voice stage, timeline rows, channel rows, avatars), sized for a game.

use std::collections::HashMap;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{AnyElement, App, Context, FontWeight, ObjectFit, SharedString, StyledImage, Window, div, px, svg};
use vector_core::chat::SerializableChat;

use super::{Screen, VectorApp, backend};
use crate::data::{Row, Store};
use crate::forum::RowCtx;
use crate::overlay::{Act, OnAct, Overlay, Tier};
use crate::t;
use crate::theme::*;

fn icon(path: &'static str, size: f32, color: gpui::Hsla) -> gpui::Svg {
    svg().path(path).size(px(size)).flex_shrink_0().text_color(color)
}

use crate::overlay::label;

thread_local! {
    static MAIN: std::cell::Cell<Option<gpui::AnyWindowHandle>> = const { std::cell::Cell::new(None) };
}

/// Runs `f` on the app in its own window, or in `fallback` when that is the window in hand.
pub(crate) fn with_main(cx: &mut App, fallback: Option<&mut Window>, f: impl FnOnce(&mut VectorApp, &mut Window, &mut Context<VectorApp>)) {
    let Some(app) = crate::overlay::app().and_then(|a| a.upgrade()) else { return };
    let mut f = Some(f);
    if let Some(h) = MAIN.with(|m| m.get()) {
        let done = cx.update_window(h, |_, window, cx| {
            if let Some(f) = f.take() {
                app.update(cx, |a, cx| f(a, window, cx));
            }
        });
        if done.is_ok() {
            return;
        }
    }
    if let (Some(window), Some(f)) = (fallback, f.take()) {
        app.update(cx, |a, cx| f(a, window, cx));
    }
}

/// One person on the overlay's roster: npub, speaking glow, muted, deafened, and what's wrong
/// with the connection while it's bad.
pub(crate) type RosterFace = (String, Rc<std::cell::Cell<f32>>, bool, bool, Option<SharedString>);

/// The red mark at an avatar's bottom right for a bad connection; hovering says why.
pub(crate) fn weak_dot(id: impl Into<gpui::ElementId>, tip: SharedString, size: f32) -> impl IntoElement {
    div()
        .id(id)
        .absolute()
        .right(px(0.))
        .bottom(px(0.))
        .size(px(size))
        .rounded_full()
        .border_2()
        .border_color(c(0x161616))
        .bg(c(crate::theme::DANGER))
        .tooltip(crate::kit::tooltip(tip))
}

/// A 1:1 call's panel shorter than this keeps its name beside its controls.
const SHORT_CALL: f32 = 300.;

/// `content` in all the height left to it, which the stage reads back: a panel's fixed height
/// is its own, so nothing here may size from the game window.
fn measured(stage: &crate::voice::StageView, content: AnyElement) -> gpui::Div {
    let height = stage.height.clone();
    div()
        .relative()
        .flex_1()
        .min_h_0()
        .children(height.map(|record| {
            gpui::canvas(
                move |b, window, _| {
                    let h = f32::from(b.size.height);
                    if (record.replace(h) - h).abs() > 0.5 {
                        window.refresh();
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .size_full()
        }))
        .child(div().absolute().inset_0().flex().flex_col().justify_center().overflow_hidden().child(content))
}

impl VectorApp {
    /// Links the overlay to this app and its window.
    pub(super) fn overlay_link(window: &Window, cx: &mut Context<Self>) {
        crate::overlay::set_app(cx.entity().downgrade());
        MAIN.with(|m| m.set(Some(window.window_handle())));
        crate::overlay::host::start(cx);
        crate::programs::start(cx);
    }

    pub(crate) fn store_ref(&self) -> std::cell::Ref<'_, Store> {
        self.store.borrow()
    }

    pub(crate) fn store_rc(&self) -> Rc<std::cell::RefCell<Store>> {
        self.store.clone()
    }

    pub(crate) fn commands_loading(&self, chat: &str) -> bool {
        self.cmd_loading.contains(chat)
    }

    /// Your packs' emoji by shortcode, for the overlay's fields to draw as art.
    pub(crate) fn overlay_customs(&self, cx: &App) -> Rc<HashMap<String, String>> {
        self.emoji_picker.read(cx).custom_map(&self.store.borrow())
    }

    /// The window's emoji picker, lent to the overlay's composer.
    pub(crate) fn overlay_picker(&self) -> gpui::Entity<crate::picker::EmojiPicker> {
        self.emoji_picker.clone()
    }

    /// The picker opened for the overlay: afresh, with the account's packs and usage.
    pub(crate) fn overlay_open_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let picker = self.emoji_picker.clone();
        picker.update(cx, |p, cx| {
            p.reset(false, window, cx);
            p.show(window, cx);
            p.for_overlay = true;
            p.prefetch_gifs(cx);
        });
        if !self.live {
            return;
        }
        self.load_equipped(true, cx);
        let rx = backend::run(async { (backend::actions::emoji_usage(), backend::actions::kaomoji_recents()) });
        cx.spawn(async move |_, cx| {
            let Ok((used, kaomoji)) = rx.await else { return };
            picker.update(cx, |p, cx| {
                p.set_usage(used, cx);
                p.set_kaomoji_recents(kaomoji, cx);
            });
        })
        .detach();
    }

    pub(crate) fn overlay_close_picker(&mut self, cx: &mut Context<Self>) {
        self.emoji_picker.update(cx, |p, cx| {
            p.for_overlay = false;
            p.leave_creator(cx);
        });
    }

    /// An emoji picked into the overlay's draft, counted as the window counts its own.
    pub(crate) fn overlay_bump_emoji(&mut self, literal: &str, custom: Option<(&String, &String)>, cx: &mut Context<Self>) {
        self.emoji_picker.update(cx, |p, _| p.bump(literal));
        if !self.live {
            return;
        }
        match custom {
            Some((code, url)) => {
                let (c, u) = (code.clone(), url.clone());
                let _ = backend::run(async move { backend::actions::bump_custom_emoji(&c, &u) });
            }
            None => {
                let e = literal.to_string();
                let _ = backend::run(async move { backend::actions::bump_emoji(&e) });
            }
        }
    }

    pub(crate) fn overlay_kaomoji_recents(&self, recents: Vec<String>) {
        if self.live {
            let _ = backend::run(async move { backend::actions::set_kaomoji_recents(recents) });
        }
    }

    /// The overlay composer's words and files for `chat`, sent as the window sends its own.
    /// Words alone hand back their send, for the overlay to say if it failed.
    #[allow(clippy::type_complexity)]
    pub(crate) fn overlay_send(
        &mut self,
        chat: String,
        text: String,
        reply: String,
        bot: Option<String>,
        files: Vec<(backend::outbox::Outgoing, Option<crate::filepreview::Compressed>)>,
        thread: Option<backend::community::Thread>,
        cx: &mut Context<Self>,
    ) -> Option<futures::channel::oneshot::Receiver<Result<(), String>>> {
        if !self.live {
            for (o, _) in &files {
                backend::archive::forget(&o.path);
            }
            return None;
        }
        let used = crate::emoji::in_text(&text);
        let custom = self.emoji_picker.read(cx).customs_in(&text);
        if !used.is_empty() || !custom.is_empty() {
            let _ = backend::run(async move { backend::actions::bump_emoji_batch(used, custom) });
        }
        let mut files = files;
        let mut text = text;
        // Words too long for one message ride first, as a file.
        if bot.is_none() && !vector_core::event_size::text_fits(&text) {
            let path = backend::pasted::hold_named(std::mem::take(&mut text).into_bytes(), super::TYPED_TEXT);
            files.insert(0, (backend::outbox::Outgoing { path, name: String::new(), compress: false, keep_metadata: false, precompressed: None }, None));
        }
        if files.is_empty() || bot.is_some() {
            return Some(backend::run(backend::messaging::send(chat, text, reply, bot, thread)));
        }
        cx.spawn(async move |this, cx| {
            let mut out = Vec::with_capacity(files.len());
            for (mut o, wait) in files {
                if let Some(w) = wait {
                    o.precompressed = w.await;
                }
                out.push(o);
            }
            let paths: Vec<_> = out.iter().map(|o| o.path.clone()).collect();
            let done = backend::run(backend::outbox::send(chat, text, reply, out, thread)).await;
            for p in &paths {
                backend::archive::forget(p);
            }
            let err = match done {
                Ok(Ok(())) => return,
                Ok(Err(e)) => e,
                Err(e) => e.to_string(),
            };
            // i18n-exempt: core's English
            if err.contains("Upload cancelled") {
                return;
            }
            this.update(cx, |this, cx| this.upload_failed(&err, cx)).ok();
        })
        .detach();
        None
    }

    pub(crate) fn is_live(&self) -> bool {
        self.live
    }

    pub(crate) fn overlay_set_status(&mut self, m: vector_core::presence::Manual, cx: &mut Context<Self>) {
        if self.live {
            self.set_my_presence(m, cx);
        } else if let Some(c) = self.store.borrow_mut().my_presence.as_mut() {
            c.status = m;
            c.status_until = None;
        }
        cx.notify();
    }

    /// The chat on screen in the main window, brought to the front.
    pub(crate) fn overlay_open_in_vector(&mut self, chat: Option<String>, cx: &mut Context<Self>) {
        let Some(chat) = chat else { return };
        let app = cx.entity().downgrade();
        cx.defer(move |cx| {
            with_main(cx, None, |a, window, cx| {
                let community = a.store.borrow().community_of(&chat).map(|c| c.community_id.clone());
                match community {
                    Some(cid) => a.open_community_to(cid, Some(chat.clone()), window, cx),
                    None => a.open_chat(chat.clone().into(), window, cx),
                }
                crate::steam::raise(window);
            });
            let _ = app;
        });
    }

    pub(crate) fn overlay_voice_act(&mut self, act: crate::voice::Act, _: &mut Window, cx: &mut Context<Self>) {
        use crate::voice::Act as V;
        if matches!(act, V::Quality) {
            self.open_stream_sheet(self.stream_tab(), true);
            cx.notify();
            return;
        }
        // Only what a call needs from over a game: the rest moves things in the main window.
        let beside = matches!(&act, V::Beside(a) if matches!(**a, V::Mic | V::Deafen | V::Leave));
        if !beside && !matches!(act, V::Join(..) | V::Leave | V::Mic | V::Deafen | V::Talk | V::Camera(_) | V::Share(_) | V::Pick(_) | V::HideScreen | V::MicAccess) {
            return;
        }
        cx.defer(move |cx| with_main(cx, None, move |a, window, cx| a.on_voice(act, window, cx)));
    }

    pub(crate) fn overlay_join_lobby(&mut self, npub: String, cx: &mut Context<Self>) {
        self.join_lobby(npub, cx);
    }

    pub(crate) fn overlay_steam_invite(&mut self, name: String, to: String, cx: &mut Context<Self>) {
        self.send_steam_invite(name, to, cx);
    }

    pub(crate) fn overlay_steam_join(&self) -> bool {
        self.store.borrow().my_presence.as_ref().is_some_and(|c| c.steam_profile)
    }

    pub(crate) fn overlay_set_steam_join(&mut self, on: bool, cx: &mut Context<Self>) {
        self.set_steam_join(on, cx);
    }

    /// Friends in this Steam game who let friends join through Steam: (npub, name, profile link).
    pub(crate) fn overlay_steam_lobbies(&self, app: u32) -> Vec<(String, SharedString, String)> {
        let store = self.store.borrow();
        let mut out = Vec::new();
        for (npub, view) in store.presence.iter() {
            if npub == &store.my_npub || store.stream_hidden(npub) {
                continue;
            }
            let Some(game) = crate::presence::steam_game(view).filter(|g| g.app == app) else { continue };
            if let Some(link) = crate::presence::steam_join_link(&game) {
                out.push((npub.clone(), SharedString::from(store.chat_name(npub, npub)), link));
            }
        }
        out.truncate(6);
        out
    }

    /// A timeline act from an overlay row: the toolbar's own acts stay there, the rest reach
    /// the main window when the row is its open chat's.
    pub(crate) fn overlay_row_act(&mut self, chat: &str, msg: String, act: crate::timeline::Act, window: &mut Window, cx: &mut Context<Self>) {
        use crate::timeline::Act as T;
        match act {
            T::Play(p) => self.play_link_in(msg, p, chat.to_string(), window.window_handle(), window.supports_native_views(), cx),
            T::PollPick(option, multi) => self.pick_poll_answer(&msg, option, multi, cx),
            T::PollVote => self.cast_poll_vote(chat, &msg, cx),
            T::ReactWith(emoji) => {
                let url = self.store.borrow().chat(chat).and_then(|c| c.messages.iter().find(|m| m.id == msg)).and_then(|m| m.reactions.iter().find(|r| r.emoji == emoji).and_then(|r| r.emoji_url.clone()));
                self.react_in(chat.to_string().into(), msg, emoji, url, cx);
            }
            T::Unreact(emoji) => self.unreact_in(chat.to_string().into(), msg, emoji, cx),
            T::Download(att) => self.start_download_in(chat.to_string().into(), msg, att, false, cx),
            // Full screen and pop-outs open their own window and hand the keyboard back to the game.
            T::Video(att, a @ (crate::video::Act::Fullscreen | crate::video::Act::PopOut)) => {
                let input = self.embed_input(&att).unwrap_or_else(|| self.audio_input_in(chat, &msg, &att));
                let back = crate::mediawin::Back { window: window.window_handle(), full: matches!(a, crate::video::Act::Fullscreen) };
                self.pop_clip(att, input, Some(back), window, cx);
            }
            T::Video(att, a) => {
                if matches!(a, crate::video::Act::Toggle) {
                    self.yield_popout(crate::popout::Kind::Video, &att);
                }
                let input = self.embed_input(&att).unwrap_or_else(|| self.audio_input_in(chat, &msg, &att));
                self.video_act_with(att, input, a, cx);
            }
            T::Audio(att, a) if self.open.as_deref() != Some(chat) && !matches!(a, crate::audio::Act::Translate(_)) => {
                if matches!(a, crate::audio::Act::Toggle) {
                    self.yield_popout(crate::popout::Kind::Audio, &att);
                }
                if let Some(input) = self.audio_input_in(chat, &msg, &att) {
                    self.audio_act_with(msg, att, input, a, cx);
                }
            }
            // Menus and pickers open where the main window draws them, over its own open chat.
            T::MessageMenu(_) | T::AttachmentMenu(..) | T::GifMenu(..) | T::AuthorMenu(..) | T::SystemMenu(..) | T::Mini(..) | T::Edit | T::Delete | T::View(_) | T::PressAway => {}
            T::Hover(true) => self.overlay_want_delete_meta(chat, &msg, cx),
            T::Text(crate::inline::Target::Mention(_) | crate::inline::Target::Emoji(_)) => {}
            // In the main window, so whatever the act leaves running outlives the game's.
            other @ T::CancelDownload(_) => cx.defer(move |cx| with_main(cx, None, move |a, window, cx| a.on_act(msg, other, window, cx))),
            other if self.open.as_deref() == Some(chat) => cx.defer(move |cx| with_main(cx, None, move |a, window, cx| a.on_act(msg, other, window, cx))),
            _ => {}
        }
    }

    /// The hover bar's delete or hide for a message of `chat`, asked of the backend once.
    pub(crate) fn overlay_want_delete_meta(&mut self, chat: &str, id: &str, cx: &mut Context<Self>) {
        if !self.live || self.delete_meta.borrow().contains_key(id) {
            return;
        }
        let store = self.store.borrow();
        let Some(m) = store.chat(chat).and_then(|c| c.messages.iter().find(|m| m.id == id)) else { return };
        if !(m.mine || store.community_of(chat).is_some()) || m.pending || m.failed {
            return;
        }
        drop(store);
        let rx = backend::run(backend::actions::delete_options(id.to_string()));
        let (meta, id) = (self.delete_meta.clone(), id.to_string());
        cx.spawn(async move |_, cx| {
            let Ok(opts) = rx.await else { return };
            meta.borrow_mut().insert(id, opts);
            cx.update(|cx| crate::overlay::refresh_all(cx));
        })
        .detach();
    }

    /// What the overlay's delete does to a message of `chat`, as the window's own would; None
    /// when it may do nothing.
    pub(crate) fn overlay_removal(&self, chat: &str, id: &str) -> Option<crate::overlay::Removal> {
        use crate::overlay::Removal;
        let store = self.store.borrow();
        let m = store.chat(chat)?.messages.iter().find(|m| m.id == id)?;
        let failed = m.mine && m.failed;
        let community = store.community_of(chat).is_some();
        match self.delete_meta.borrow().get(id).copied().filter(|_| !failed) {
            Some(o) if o.mine => Some(Removal::Delete { limited: o.limited, attachments: o.attachments, failed: false }),
            Some(o) if o.hide && !m.mine && community => Some(Removal::Hide),
            _ if failed => Some(Removal::Delete { limited: false, attachments: false, failed: true }),
            _ if m.mine || !community => Some(Removal::Delete { limited: false, attachments: false, failed: false }),
            _ => None,
        }
    }

    /// Deletes or hides a message of `chat` through the window's own calls.
    pub(crate) fn overlay_remove(&mut self, chat: &str, id: String, how: crate::overlay::Removal, cx: &mut Context<Self>) -> Option<futures::channel::oneshot::Receiver<Result<(), String>>> {
        use crate::overlay::Removal;
        if !self.live {
            if let Some(c) = self.store.borrow_mut().chat_mut(chat) {
                c.messages.retain(|m| m.id != id);
            }
            self.refresh_rows(false);
            cx.notify();
            return None;
        }
        Some(match how {
            Removal::Hide => backend::run(backend::actions::hide(chat.to_string(), id)),
            Removal::Delete { failed: true, .. } => backend::run(backend::actions::delete_failed(id)),
            Removal::Delete { .. } => backend::run(backend::actions::delete(id)),
        })
    }

    /// Loads `chat`'s recent history into the store when the overlay opens it and the main
    /// window hasn't.
    pub(crate) fn overlay_load(&mut self, chat: String, cx: &mut Context<Self>) {
        if !self.live || self.open.as_deref() == Some(chat.as_str()) || self.overlay_loaded.contains(&chat) {
            return;
        }
        self.overlay_loaded.insert(chat.clone());
        let id = chat.clone();
        let rx = backend::run(async move { backend::messaging::message_views(id, 60, 0).await });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(mut views)) = rx.await else { return };
            this.update(cx, |this, cx| {
                views.reverse();
                views.sort_by_key(|m| m.at);
                if let Some(c) = this.store.borrow_mut().chat_mut(&chat) {
                    let newest = views.last().map(|m| m.at).unwrap_or(0);
                    let later: Vec<_> = c.messages.drain(..).filter(|m| m.at > newest && !views.iter().any(|v| v.id == m.id)).collect();
                    c.messages = views;
                    c.messages.extend(later);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Your avatar, ringed in your status colour.
    pub(crate) fn overlay_me(&self, size: f32) -> (AnyElement, gpui::Hsla, vector_core::presence::Manual, SharedString) {
        let store = self.store.borrow();
        let me = store.my_npub.clone();
        let manual = crate::presence::my_manual(&store);
        let st = store.presence.get(&me).and_then(|v| v.st).or(Some(vector_core::presence::St::Online));
        let st = match manual {
            vector_core::presence::Manual::Idle => Some(vector_core::presence::St::Idle),
            vector_core::presence::Manual::Dnd => Some(vector_core::presence::St::Dnd),
            vector_core::presence::Manual::Invisible => None,
            _ => st,
        };
        let name = SharedString::from(store.chat_name(&me, ""));
        (crate::ui::avatar(&store, &me, size), crate::presence::color(st), manual, name)
    }

    /// Whether the Voice tab has someone's picture to show, which it takes more room for.
    pub(crate) fn overlay_watching(&self) -> bool {
        if self.call.id.is_some() {
            return self.call.live() && self.call.video_peer.iter().any(|v| *v);
        }
        let Some(s) = &self.voice.session else { return false };
        self.voice.viewing(&s.channel_id, &self.store.borrow().my_npub).is_some()
    }

    /// The Voice tab: the call's own stage once in one, else who is talking where.
    pub(crate) fn overlay_voice(&self, o: &Overlay, tier: Tier, on: &OnAct, win_h: f32) -> AnyElement {
        if let Some(sheet) = self.stream_sheet.as_ref().filter(|s| s.over_game && (self.call.live() || self.voice.session.is_some())) {
            return self.overlay_stream(sheet, on);
        }
        let von: crate::voice::OnAct = {
            let on = on.clone();
            Rc::new(move |a, w, cx| on(Act::Voice(a), w, cx))
        };
        // A game's party beside a call has its own controls, and the way to start talking.
        let beside = self.voice.beside.as_ref();
        let party = beside.or_else(|| self.voice.session.as_ref().filter(|s| s.title.is_some()));
        let invite = party.filter(|s| s.invite_to_talk).map(|_| o.voice_invite(on));
        let under = |body: AnyElement| {
            if beside.is_none() && invite.is_none() {
                return body;
            }
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .gap(px(10.))
                .children(beside.map(|s| crate::voice::party_row(s, &von)))
                .children(invite)
                .child(body)
                .into_any_element()
        };
        if self.call.id.is_some() {
            let height = o.stage.height.as_ref().map_or(0., |h| h.get());
            return under(measured(&o.stage, self.overlay_call(tier, on, height > 0. && height < SHORT_CALL)).into_any_element());
        }
        let store = self.store.borrow();
        if let Some(s) = &self.voice.session {
            let channel_name = s.title.clone().or_else(|| store.community(&s.community_id).and_then(|c| c.channel(&s.channel_id)).map(|ch| ch.name.clone())).unwrap_or_default();
            let community = store.community(&s.community_id).map(|c| c.name.clone()).unwrap_or_default();
            let head = div()
                .flex()
                .items_center()
                .gap(px(8.))
                .h(px(28.))
                .text_size(px(12.))
                .text_color(white_a(0.55))
                .child(icon("icons/volume-max.svg", 16., c(ACCENT)))
                .child(div().text_color(c(TEXT)).font_weight(FontWeight::SEMIBOLD).child(channel_name))
                .when(!community.is_empty(), |d| d.child("·").child(div().truncate().child(community)));
            let stage = crate::voice::stage_in(
                &self.voice,
                &o.stage,
                &store,
                &self.voice_seen,
                win_h,
                &s.community_id,
                &s.channel_id,
                &store.my_npub,
                tier != Tier::Full,
                &von,
                &self.anchors,
            );
            return under(div().flex_1().min_h_0().flex().flex_col().child(head.flex_shrink_0()).child(measured(&o.stage, stage)).into_any_element());
        }
        if o.party_joining() {
            return div().flex_1().flex().items_center().justify_center().text_size(px(14.)).text_color(white_a(0.5)).child(t::overlay_joining()).into_any_element();
        }
        // Not in a call: the voice channels with people in them, one tap to join.
        let mut spots: Vec<(String, String, String, Vec<String>)> = Vec::new();
        for com in store.communities.iter() {
            for ch in com.channels.iter().filter(|ch| ch.is_voice() && ch.visible()) {
                let people = self.voice.present(&ch.channel_id);
                if !people.is_empty() {
                    spots.push((com.community_id.clone(), ch.channel_id.clone(), ch.name.clone(), people.iter().map(|p| p.npub.clone()).collect()));
                }
            }
        }
        let mut list = div().flex_1().min_h_0().flex().flex_col().gap(px(12.)).child(label(t::overlay_friends_in_voice()));
        if spots.is_empty() {
            list = list.child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(10.))
                    .text_color(white_a(0.5))
                    .text_size(px(14.))
                    .child(icon("icons/headphones.svg", 34., white_a(0.3)))
                    .child(t::overlay_nobody_in_voice()),
            );
        }
        for (cid, chid, name, people) in spots.into_iter().take(5) {
            let com_name = store.community(&cid).map(|c| c.name.clone()).unwrap_or_default();
            let join = {
                let on = on.clone();
                let (cid, chid) = (cid.clone(), chid.clone());
                move |_: &gpui::ClickEvent, w: &mut Window, cx: &mut App| on(Act::Voice(crate::voice::Act::Join(cid.clone(), chid.clone())), w, cx)
            };
            let joining = self.voice.joining.as_deref() == Some(chid.as_str());
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(14.))
                    .px(px(14.))
                    .py(px(12.))
                    .rounded(px(14.))
                    .bg(white_a(0.04))
                    .border_1()
                    .border_color(white_a(0.06))
                    .child(crate::community::logo(&store, &cid, 44., 14.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.))
                                    .text_size(px(15.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(c(TEXT))
                                    .child(icon("icons/volume-max.svg", 15., c(0x8a8a8a)))
                                    .child(div().truncate().child(name)),
                            )
                            .child(div().text_size(px(13.)).text_color(c(0x808080)).truncate().child(com_name)),
                    )
                    .child(div().flex().children(people.iter().take(5).enumerate().map(|(i, n)| {
                        div().when(i > 0, |d| d.ml(px(-6.))).rounded_full().border_2().border_color(c(0x121212)).child(crate::ui::avatar(&store, n, 28.)).into_any_element()
                    })))
                    .child(
                        div()
                            .id(SharedString::from(format!("ov-join-{chid}")))
                            .h(px(34.))
                            .px(px(14.))
                            .rounded(px(10.))
                            .flex()
                            .items_center()
                            .bg(c(ACCENT))
                            .text_color(c(0x000000))
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .cursor_pointer()
                            .hover(|d| d.opacity(0.9))
                            .when(joining, |d| d.opacity(0.6))
                            .on_click(join)
                            .child(if joining { t::overlay_joining() } else { t::overlay_join_voice() }),
                    ),
            );
        }
        list.into_any_element()
    }

    /// The Chats tab's dot.
    pub(crate) fn overlay_unread(&self) -> bool {
        any_unread(&self.store.borrow())
    }

    /// What a rail space opens on, as in the main window: a Community's last channel, else its
    /// landing; Messages, the last DM, else the newest.
    pub(crate) fn overlay_landing(&self, space: &str) -> Option<String> {
        let store = self.store.borrow();
        if space.is_empty() {
            let home = |c: &&SerializableChat| {
                c.chat_type == vector_core::ChatType::DirectMessage && !store.profiles.get(&c.id).is_some_and(|p| p.is_blocked) && !store.is_request(c)
            };
            let last = self.last_dm.as_deref().and_then(|id| store.chat(id)).filter(home);
            return last.or_else(|| store.chats.iter().filter(|c| c.id != store.my_npub && store.listed(c) && !store.is_archived(c)).find(home)).map(|c| c.id.clone());
        }
        let com = store.community(space)?;
        // The overlay has no voice stage: a voice channel opens nothing here.
        let text = |id: &String| com.channel(id).is_some_and(|c| c.visible() && !c.is_voice());
        super::last_channels(&store.my_npub)
            .remove(space)
            .filter(text)
            .or_else(|| com.landing().map(|c| c.channel_id.clone()).filter(text))
            .or_else(|| com.channels.iter().find(|c| c.visible() && !c.is_voice()).map(|c| c.channel_id.clone()))
    }

    /// A chat opened in the overlay is what its space reopens to, here and in the main window.
    pub(crate) fn overlay_visited(&mut self, chat: &str) {
        let dm = {
            let store = self.store.borrow();
            if let Some(com) = store.community_of(chat) {
                super::remember_channel(&store.my_npub, &com.community_id, chat, &store.communities);
            }
            store.chat(chat).is_some_and(|c| c.chat_type == vector_core::ChatType::DirectMessage)
        };
        if dm {
            self.last_dm = Some(chat.to_string());
        }
    }

    /// The Chats tab's spaces: your DMs, then the Communities as the rail orders and folds them.
    /// `width` is the rail's whole column, `lead` its left padding: the marker reaches the
    /// column's left edge, as the main rail's does the window's.
    pub(crate) fn overlay_spaces(&self, selected: &str, width: f32, lead: f32, on: &OnAct) -> AnyElement {
        use crate::rail::Row;
        let store = self.store.borrow();
        let dm_unread = dms_unread(&store);
        let edge = lead + (width - lead - 40.) / 2.;
        let pinged = |com: &crate::data::Community| crate::pings::community(&store, &com.community_id) > 0;
        // The main rail's hover ring: 3 px round the tile, its marker on the column's edge.
        let ring = |id: SharedString, sel: bool, unread: bool, ping: bool| {
            let d = div().id(id).relative().m(px(-3.)).p(px(3.)).rounded(px(17.)).flex_shrink_0().cursor_pointer().hover(|d| d.bg(white_a(0.045)));
            crate::rail::bars(d, edge - 3., 6., sel, unread, ping)
        };
        let tile = |id: String, sel: bool, unread: bool, ping: bool, inner: AnyElement, tip: SharedString| {
            let on = on.clone();
            let key = id.clone();
            ring(SharedString::from(format!("ov-space-{id}")), sel, unread, ping)
                .on_click(move |_, w, cx| on(Act::Space(key.clone()), w, cx))
                .child(div().size(px(40.)).rounded(px(14.)).overflow_hidden().child(inner))
                .tooltip(crate::kit::tooltip(tip))
                .into_any_element()
        };
        let community = |com: &crate::data::Community| {
            let sel = selected == com.community_id;
            let unread = !sel && store.community_unread(com) && !crate::rail::community_muted(&store, com);
            tile(com.community_id.clone(), sel, unread, !sel && pinged(com), crate::community::logo(&store, &com.community_id, 40., 0.).into_any_element(), com.name.clone().into())
        };
        let dms = div().size_full().bg(c(RAIL_TILE)).flex().items_center().justify_center().child(icon("icons/chats.svg", 20., c(TEXT))).into_any_element();
        let mut col = div()
            .id("ov-spaces")
            .w(px(width))
            .pl(px(lead))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(10.))
            .pt(px(4.))
            .overflow_y_scroll()
            .child(tile(String::new(), selected.is_empty(), dm_unread && !selected.is_empty(), dm_unread && !selected.is_empty(), dms, t::overlay_messages()));
        for row in crate::rail::rows(&store, &store.rail) {
            match row {
                Row::Item(com) => col = col.child(community(com)),
                Row::Folder { id, name, hue, members } => {
                    let open = self.rail_open.contains(&id);
                    let tint = crate::rail::tint(hue);
                    let f = crate::rail::fold(&id, open);
                    let holds = members.iter().any(|c| c.community_id == selected);
                    let unread = members.iter().any(|c| c.community_id != selected && store.community_unread(c) && !crate::rail::community_muted(&store, c));
                    let ping = members.iter().any(|c| c.community_id != selected && pinged(c));
                    let label = if name.is_empty() { members.iter().map(|c| c.name.as_str()).collect::<Vec<_>>().join(", ") } else { name };
                    let minis = members.iter().take(4).map(|c| crate::community::logo(&store, &c.community_id, 13.3, 4.));
                    let head = ring(SharedString::from(format!("ov-folder-{id}")), !open && holds, !open && unread, !open && ping)
                        .on_click({
                            let (on, id) = (on.clone(), id.clone());
                            move |_, w, cx| on(Act::Folder(id.clone()), w, cx)
                        })
                        .child(crate::rail::lid(&f, tint, 40., 14., 5.3, 2.7, 24., -1.4, minis))
                        .tooltip(crate::kit::tooltip(SharedString::from(label)));
                    let mut band = div()
                        .w(px(46.))
                        .flex_shrink_0()
                        .rounded(px(16.))
                        .flex()
                        .flex_col()
                        .items_center()
                        .when(f.tint > 0., |d| d.bg(tint.opacity(0.09 * f.tint)))
                        .mt(px(-3. * f.size))
                        .pt(px(3. * f.size))
                        .child(head);
                    if f.size > 0. {
                        let inner = div()
                            .w_full()
                            .pt(px(10.))
                            .pb(px(3.))
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(10.))
                            .children(members.iter().map(|com| div().opacity(f.fade).child(community(com))));
                        band = band.child(crate::rail::fold_body(&format!("ov-{id}"), f.size, inner));
                    }
                    col = col.child(band);
                }
            }
        }
        col.into_any_element()
    }

    pub(crate) fn overlay_toggle_folder(&mut self, id: String, cx: &mut Context<Self>) {
        self.rail_toggle(id, cx);
    }

    /// Where the overlay first opens: the main window's chat, else the latest DM. (space, chat)
    pub(crate) fn overlay_default_chat(&self) -> Option<(String, String)> {
        let store = self.store.borrow();
        let chat = self.open.as_ref().map(|c| c.to_string()).or_else(|| {
            store
                .chats
                .iter()
                .filter(|c| c.chat_type == vector_core::ChatType::DirectMessage)
                .max_by_key(|c| c.messages.last().map_or(c.created_at, |m| m.at))
                .map(|c| c.id.clone())
        })?;
        drop(store);
        Some((self.overlay_space_of(&chat), chat))
    }

    /// The rail space holding `chat`: its Community, else "" for Direct Messages.
    pub(crate) fn overlay_space_of(&self, chat: &str) -> String {
        self.store.borrow().community_of(chat).map(|c| c.community_id.clone()).unwrap_or_default()
    }

    /// The chats in a space: DMs newest first, or a Community's channels under their Categories.
    pub(crate) fn overlay_chat_list(&self, space: &str, open: Option<&str>, on: &OnAct) -> AnyElement {
        let store = self.store.borrow();
        let mut list = div().id("ov-chat-list").flex().flex_col().gap(px(2.)).overflow_y_scroll().min_h_0().flex_1();
        if space.is_empty() {
            // Main's Messages tab: requests, blocked people and notes to self stay out; archived last.
            let mut dms: Vec<&SerializableChat> = store.chats.iter().filter(|c| in_messages(&store, c)).collect();
            dms.sort_by_key(|c| (store.is_archived(c), std::cmp::Reverse(c.messages.last().map_or(c.created_at, |m| m.at))));
            list = list.child(div().px(px(8.)).child(label(t::overlay_direct_messages())));
            for chat in dms.into_iter().take(40) {
                let sel = open == Some(chat.id.as_str());
                let unread = !sel && !chat.muted && store.unread_count(chat) > 0;
                let on = on.clone();
                let id = chat.id.clone();
                let preview = super::preview_line_at(&store, chat, white_a(0.45), 12., 16.);
                list = list.child(
                    div()
                        .id(SharedString::from(format!("ov-dm-{}", chat.id)))
                        .mx(px(4.))
                        .my(px(3.))
                        .h(px(46.))
                        .flex_shrink_0()
                        .px(px(8.))
                        .rounded(px(6.))
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .cursor_pointer()
                        .when(sel, |d| d.bg(white_a(0.09)))
                        .when(!sel, |d| d.hover(|d| d.bg(white_a(0.045))))
                        .on_click(move |_, w, cx| on(Act::Chat(id.clone()), w, cx))
                        .child(crate::presence::avatar(&store, &chat.id, 32., 0x121212))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .truncate()
                                        .text_size(px(14.))
                                        .text_color(if sel || unread { c(0xffffff) } else { white_a(0.75) })
                                        .when(unread, |d| d.font_weight(FontWeight::SEMIBOLD))
                                        .child(store.chat_name(&chat.id, &chat.id)),
                                )
                                .child(div().h(px(16.)).overflow_hidden().child(preview)),
                        ),
                );
            }
            return list.into_any_element();
        }
        let Some(com) = store.community(space) else { return list.into_any_element() };
        let pick: crate::community::OnAct = {
            let on = on.clone();
            Rc::new(move |a, w, cx| match a {
                crate::community::Act::Channel(id) | crate::community::Act::ChannelChat(id) => on(Act::Chat(id), w, cx),
                _ => {}
            })
        };
        let loose: Vec<_> = com.channels.iter().filter(|ch| ch.category_id.is_none() && ch.visible()).collect();
        // Each row held at its height: the scrolled column would shrink them to fit.
        let row = |ch| div().flex_shrink_0().child(crate::community::channel_row(&store, ch, open == Some(ch.channel_id.as_str()), false, &pick));
        for ch in loose {
            list = list.child(row(ch));
        }
        for cat in &com.categories {
            let inside: Vec<_> = com.channels.iter().filter(|ch| ch.category_id.as_deref() == Some(cat.category_id.as_str()) && ch.visible()).collect();
            if inside.is_empty() {
                continue;
            }
            list = list.child(div().flex_shrink_0().pt(px(10.)).px(px(16.)).child(label(&cat.name)));
            for ch in inside {
                list = list.child(row(ch));
            }
        }
        list.into_any_element()
    }

    /// The open chat's header: its name and topic, as the channel header reads.
    pub(crate) fn overlay_chat_head(&self, chat: &str) -> (Option<&'static str>, SharedString, SharedString, Option<String>) {
        let store = self.store.borrow();
        match store.community_of(chat) {
            Some(com) => {
                let ch = com.channel(chat);
                let glyph = ch.map(crate::community::channel_glyph);
                (glyph, ch.map(|ch| ch.name.clone()).unwrap_or_default().into(), com.name.clone().into(), Some(com.community_id.clone()))
            }
            None => (None, store.chat_name(chat, chat).into(), SharedString::default(), None),
        }
    }

    /// Whether the overlay's rows, built from `ids`, still stand for `chat`'s loaded messages:
    /// the count and both ends, checked each frame without copying anything.
    pub(crate) fn overlay_chat_sig(&self, chat: &str, post: Option<&str>, rev: u64, slim: bool) -> u64 {
        use std::hash::{Hash, Hasher};
        let store = self.store.borrow();
        let msgs = store.chat(chat).map_or(&[][..], |c| &c.messages[..]);
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (msgs.len(), msgs.first().map(|m| &m.id), msgs.last().map(|m| &m.id)).hash(&mut h);
        (chat, post, rev, slim, self.forum.feeds.get(chat).map(|f| f.seq)).hash(&mut h);
        h.finish()
    }

    /// The overlay shows `chat` at its newest: what others sent is read, as in the main window.
    /// A Forum is read post by post, never by opening it.
    pub(crate) fn overlay_read(&mut self, chat: &str, cx: &mut Context<Self>) {
        if !self.live {
            return;
        }
        let theirs = {
            let store = self.store.borrow();
            let forum = store.community_of(chat).and_then(|c| c.channel(chat)).is_some_and(|ch| ch.is_forum());
            let Some(c) = store.chat(chat).filter(|c| !forum && crate::data::unread_count(c) > 0) else { return };
            crate::data::newest_theirs(&c.messages)
        };
        let rx = backend::run(backend::messaging::mark_as_read(chat.to_string(), theirs));
        cx.spawn(async move |this, cx| {
            let _ = rx.await;
            this.update(cx, |this, cx| this.refresh_unread(cx)).ok();
        })
        .detach();
    }

    /// The overlay's rows for `chat`, or for the post or thread `post` in it, each with the key a
    /// change is spliced by.
    pub(crate) fn overlay_rows(&self, chat: &str, post: Option<&str>, folding: &mut crate::forum::Folding, slim: bool) -> (Vec<Row>, Vec<String>, RowCtx) {
        let store = self.store.borrow();
        let Some(c) = store.chat(chat) else { return Default::default() };
        let channel = store.community_of(chat).and_then(|com| com.channel(chat));
        let apart = channel.is_some_and(|ch| ch.threads_apart());
        let mut ctx = RowCtx::default();
        let rows = if let Some(post) = post {
            let (rows, tree) = crate::forum::post_rows(&c.messages, post, apart, folding, slim);
            ctx.tree = tree;
            ctx.root = apart.then(|| post.to_string());
            rows
        } else {
            if let Some(feed) = self.forum.feeds.get(chat) {
                ctx.counts = feed.posts.iter().map(|p| (p.id.clone(), p.comments)).collect();
                if apart {
                    ctx.threads = feed.posts.iter().map(|p| (p.id.clone(), p.clone())).collect();
                }
            }
            let mut rows = Vec::with_capacity(c.messages.len());
            let mut prev: Option<&vector_core::Message> = None;
            for (index, m) in c.messages.iter().enumerate().filter(|(_, m)| !apart || m.thread.is_none()) {
                // A streak: the same author within seven minutes draws without its avatar and name.
                let first = prev.is_none_or(|p| p.npub != m.npub || p.mine != m.mine || m.at.saturating_sub(p.at) > 7 * 60 * 1000 || !m.replied_to.is_empty());
                rows.push(Row::Message { index, first, run: 1, shown: 0 });
                prev = Some(m);
            }
            rows
        };
        let ids = rows
            .iter()
            .map(|r| match r {
                Row::Message { index, .. } => c.messages[*index].id.clone(),
                Row::More { parent } => crate::forum::more_key(parent),
                _ => String::from("notice"), // i18n-exempt: row key
            })
            .collect();
        (rows, ids, ctx)
    }

    /// A Forum this device shows as a plain timeline.
    pub(crate) fn forum_as_chat(&self, chat: &str) -> bool {
        self.forum.chat_view.contains(chat)
    }

    pub(crate) fn forum_filter(&mut self, chat: &str, tag: Option<String>) {
        let Some(tag) = tag else {
            self.forum.filter.remove(chat);
            return;
        };
        let f = self.forum.filter.entry(chat.to_string()).or_default();
        match f.iter().position(|t| *t == tag) {
            Some(i) => {
                f.remove(i);
            }
            None => f.push(tag),
        }
    }

    pub(crate) fn forum_toggle_tag(&self, tags: &mut Vec<String>, tag: String) {
        super::forum_ops::toggle_tag(tags, tag);
    }

    /// The feed's order and layout as this device keeps them: (newest first, gallery).
    pub(crate) fn overlay_feed_look(&self, ch: &crate::data::Channel) -> (bool, bool) {
        (self.forum.sorted_newest(ch), self.forum.in_gallery(ch))
    }

    pub(crate) fn overlay_set_feed_look(&mut self, chat: &str, newest: Option<bool>, gallery: Option<bool>, cx: &mut Context<Self>) {
        if let Some(newest) = newest {
            self.forum.newest.insert(chat.to_string(), newest);
        }
        if let Some(gallery) = gallery {
            self.forum.gallery.insert(chat.to_string(), gallery);
        }
        self.forum.save_prefs();
        self.notify_forum(cx);
    }

    /// What orders the overlay's feed: (newest first, tags filtered to, gallery columns, the feed's version).
    pub(crate) fn overlay_feed_order(&self, ch: &crate::data::Channel, width: f32) -> (bool, Vec<String>, usize, u64) {
        let (newest, gallery) = self.overlay_feed_look(ch);
        let filter = self.forum.filter.get(&ch.channel_id).cloned().unwrap_or_default();
        let cols = if gallery { crate::forum::gallery_columns(width) } else { 0 };
        (newest, filter, cols, self.forum.feeds.get(&ch.channel_id).map_or(0, |f| f.seq))
    }

    pub(crate) fn overlay_feed_rows(&self, chat: &str, newest: bool, filter: &[String], cols: usize) -> Vec<crate::forum::FeedRow> {
        let Some(feed) = self.forum.feeds.get(chat) else { return Vec::new() };
        let pinned: Vec<String> = if self.pins.channel == chat { self.pins.list.iter().map(|p| p.id.clone()).collect() } else { Vec::new() };
        let rows = crate::forum::feed_rows(feed, newest, filter, &pinned);
        if cols > 0 { crate::forum::into_cards(rows, cols) } else { rows }
    }

    /// The overlay's feed: its toolbar, its list, and whether you may post.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn overlay_feed<V: 'static>(
        &self,
        ch: &crate::data::Channel,
        list: gpui::ListState,
        rows: Rc<Vec<crate::forum::FeedRow>>,
        width: Rc<std::cell::Cell<f32>>,
        slim: bool,
        on: crate::forum::OnAct,
        on_poll: crate::timeline::OnAct,
        app: gpui::WeakEntity<VectorApp>,
        weak: gpui::WeakEntity<V>,
        window: &Window,
    ) -> (AnyElement, gpui::List, bool) {
        let can_post = ch.can_post && self.store.borrow().send_lock(&ch.channel_id).is_none();
        let bar = crate::forum::toolbar(&self.forum, ch, can_post, slim, &on);
        let cols = if self.forum.in_gallery(ch) { crate::forum::gallery_columns(width.get()) } else { 0 };
        let view = super::forum_ops::FeedView { list, rows, width, cols, open: None, slim };
        (bar, self.forum_list(ch, view, on, on_poll, app, weak, window), can_post)
    }

    /// Whether `post` is still on its way to the relays, so it has no page yet.
    pub(crate) fn overlay_unsent(&self, chat: &str, post: &str) -> bool {
        self.store.borrow().chat(chat).and_then(|c| c.messages.iter().find(|m| m.id == post)).is_some_and(|m| m.mine && (m.pending || m.failed))
    }

    /// Your newest post titled `title` that reached the relays.
    pub(crate) fn overlay_my_post(&self, chat: &str, title: &str) -> Option<String> {
        let store = self.store.borrow();
        let feed = self.forum.feeds.get(chat)?;
        let p = feed.posts.iter().filter(|p| p.mine && p.title == title).max_by_key(|p| p.at)?;
        crate::forum::unsent(&store, chat, p).is_none().then(|| p.id.clone())
    }

    /// The overlay shows `chat`: a Forum's posts or a channel's threads are read, and kept read
    /// while it does.
    pub(crate) fn overlay_forum_show(&mut self, chat: &str, cx: &mut Context<Self>) {
        let channel = self.store.borrow().community_of(chat).and_then(|c| c.channel(chat)).map(|ch| ch.is_forum());
        self.overlay_forum = channel.map(|_| chat.to_string());
        let Some(forum) = channel else { return };
        if !self.forum.feeds.get(chat).is_some_and(|f| f.loaded) {
            self.forum.feeds.entry(chat.to_string()).or_default();
            self.load_feed(chat.to_string(), cx);
        }
        if forum {
            self.walk_forum(chat.to_string(), cx);
        }
    }

    /// The channel as the overlay draws posts for it.
    pub(crate) fn overlay_channel(&self, chat: &str) -> Option<crate::data::Channel> {
        self.store.borrow().community_of(chat).and_then(|c| c.channel(chat)).cloned()
    }

    /// Reads a post and its comments in, then `done` runs.
    pub(crate) fn overlay_load_thread(&mut self, chat: String, post: String, done: impl FnOnce(&mut App) + 'static, cx: &mut Context<Self>) {
        if !self.live {
            return;
        }
        let held = post.clone();
        let rx = backend::run(backend::forum::thread(chat.clone(), post));
        cx.spawn(async move |this, cx| {
            let Ok(Ok(views)) = rx.await else { return };
            this.update(cx, |this, cx| {
                this.merge_thread(&chat, views);
                this.forum.held.insert(held);
                done(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Messages of `post` that have been on the overlay's screen.
    pub(crate) fn overlay_saw(&mut self, post: &str, ids: &[String]) {
        let seen = self.forum.seen.entry(post.to_string()).or_default();
        for id in ids {
            if !seen.contains(id) {
                seen.insert(id.clone());
            }
        }
    }

    /// The page's new and resume marks, read before it marks itself read.
    pub(crate) fn overlay_page_reads(&self, chat: &str, post: &str) -> (u64, u64) {
        self.page_reads(chat, post)
    }

    pub(crate) fn overlay_live(&self) -> bool {
        self.live
    }

    /// Where the overlay's page of `post` resumes, unfolding what would hide it.
    pub(crate) fn overlay_resume(&self, chat: &str, post: &str, read: u64, folding: &mut crate::forum::Folding) -> Option<crate::forum::Resume> {
        let apart = self.threads_apart(chat);
        let store = self.store.borrow();
        let messages = &store.chat(chat)?.messages;
        let resume = crate::forum::resume_at(messages, post, read, apart, self.forum.seen.get(post))?;
        let (crate::forum::Resume::New(id) | crate::forum::Resume::Read(id)) = &resume;
        if !apart {
            folding.reveal(messages, post, id);
        }
        Some(resume)
    }

    /// My comments held under `post`.
    pub(crate) fn overlay_my_comments(&self, chat: &str, post: &str) -> Vec<String> {
        let store = self.store.borrow();
        let messages = store.chat(chat).map_or(&[][..], |c| &c.messages[..]);
        messages.iter().filter(|m| m.mine && m.thread.as_deref() == Some(post)).map(|m| m.id.clone()).collect()
    }

    /// Opens the folds over `id`; false in a text channel, which has none.
    pub(crate) fn overlay_unfold(&self, chat: &str, post: &str, id: &str, folding: &mut crate::forum::Folding) -> bool {
        if self.threads_apart(chat) {
            return false;
        }
        let store = self.store.borrow();
        let Some(c) = store.chat(chat) else { return false };
        folding.reveal(&c.messages, post, id);
        true
    }

    /// Why a comment on `post` can't be sent from here.
    pub(crate) fn overlay_comment_lock(&self, chat: &str, post: &str) -> Option<SharedString> {
        let store = self.store.borrow();
        let com = store.community_of(chat)?;
        let ch = com.channel(chat)?;
        if !ch.is_forum() {
            return store.send_lock(chat);
        }
        let entry = self.forum.feeds.get(chat).and_then(|f| f.posts.iter().find(|p| p.id == post));
        com.dissolved.then(t::compose_lock_dissolved).or_else(|| crate::forum::comment_lock(&store, ch, entry)).or_else(|| store.send_lock(chat))
    }

    /// Under the header on a post's or thread's page: the way back and what this is.
    pub(crate) fn overlay_post_bar(&self, chat: &str, post: &str, slim: bool, on: &crate::forum::OnAct) -> Option<AnyElement> {
        let store = self.store.borrow();
        let ch = store.community_of(chat)?.channel(chat)?;
        if ch.threads_apart() {
            return Some(crate::forum::thread_bar(t::thread_title(), &ch.name, slim, on));
        }
        let entry = self.forum.feeds.get(chat).and_then(|f| f.posts.iter().find(|p| p.id == post));
        let held = store.chat(chat).and_then(|c| c.messages.iter().find(|m| m.id == post));
        let title = entry.map(|p| p.title.clone()).or_else(|| held.and_then(|m| m.title.clone())).unwrap_or_default();
        let tags = entry.map(|p| p.tags.clone()).or_else(|| held.map(|m| m.forum_tags.clone())).unwrap_or_default();
        Some(crate::forum::post_bar(&store, ch, entry, &title, &tags, slim, on))
    }

    /// Whether `post` is gone: deleted, or never of this channel.
    pub(crate) fn overlay_post_gone(&self, chat: &str, post: &str) -> bool {
        self.forum.feeds.get(chat).is_some_and(|f| f.loaded && !f.posts.iter().any(|p| p.id == post))
            && !self.store.borrow().chat(chat).is_some_and(|c| c.messages.iter().any(|m| m.id == post))
    }

    /// The post a message belongs to, where its channel shows posts or threads apart.
    pub(crate) fn overlay_post_of(&self, chat: &str, id: &str) -> Option<String> {
        let store = self.store.borrow();
        let ch = store.community_of(chat)?.channel(chat)?;
        let m = store.chat(chat)?.messages.iter().find(|m| m.id == id)?;
        match &m.thread {
            Some(root) => Some(root.clone()),
            None => (ch.is_forum() && !self.forum.chat_view.contains(chat)).then(|| m.id.clone()),
        }
    }

    /// The page of `chat`'s history before the oldest message the overlay holds.
    /// The messages of `chat` whose media plays inline now: the video link and the clip.
    pub(crate) fn overlay_playing(&self, chat: &str) -> Vec<String> {
        let media = self.media.borrow();
        let mut out = Vec::new();
        if let Some(i) = media.inline.as_ref().filter(|i| i.chat == chat && !i.floating) {
            out.push(i.msg.clone());
        }
        if let Some(att) = media.videos.playing() {
            let store = self.store.borrow();
            let msgs = store.chat(chat).map(|c| c.messages.as_slice()).unwrap_or_default();
            let msg = match media.embed_clip_msgs.get(att) {
                Some(m) => msgs.iter().find(|x| x.id == *m),
                None => msgs.iter().find(|m| m.attachments.iter().any(|a| a.id == att)),
            };
            out.extend(msg.map(|m| m.id.clone()));
        }
        out
    }

    /// `msg`'s media in or out of the overlay's view: out of it, it pauses.
    pub(crate) fn overlay_follow(&mut self, chat: &str, msg: &str, seen: bool, cx: &mut Context<Self>) {
        let mut media = self.media.borrow_mut();
        let mut changed = false;
        if let Some(i) = media.inline.as_mut().filter(|i| i.chat == chat && i.msg == msg && i.hidden == seen) {
            i.hidden = !seen;
            if !seen {
                crate::miniapp::inline_pause();
            }
            changed = true;
        }
        if !seen && let Some(att) = media.videos.playing().map(str::to_string) {
            let store = self.store.borrow();
            let ours = match media.embed_clip_msgs.get(&att) {
                Some(m) => m == msg,
                None => store.chat(chat).and_then(|c| c.messages.iter().find(|m| m.id == msg)).is_some_and(|m| m.attachments.iter().any(|a| a.id == att)),
            };
            if ours {
                media.videos.pause(&att);
                changed = true;
            }
        }
        drop(media);
        if changed {
            crate::pane::notify(&self.panes.timeline, cx);
            cx.notify();
        }
    }

    /// Loads the history around `id` in `chat`, for a jump to it from the overlay.
    pub(crate) fn overlay_load_around(&mut self, chat: String, id: String, cx: &mut Context<Self>) {
        if self.open.as_deref() == Some(chat.as_str()) {
            return self.jump_to_message(id, cx);
        }
        if !self.live {
            return;
        }
        let rx = backend::run(backend::messaging::messages_around(chat.clone(), id, 51, 5000));
        cx.spawn(async move |this, cx| {
            let Ok(Ok(views)) = rx.await else { return };
            this.update(cx, |this, cx| {
                if this.merge_messages(&chat, views) > 0 {
                    this.overlay_history_done.remove(&chat);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(crate) fn overlay_load_older(&mut self, chat: String, cx: &mut Context<Self>) {
        if self.open.as_deref() == Some(chat.as_str()) {
            return self.load_older(cx);
        }
        if !self.live || self.overlay_paging || self.overlay_history_done.contains(&chat) {
            return;
        }
        let (top, community) = {
            let store = self.store.borrow();
            (store.chat(&chat).and_then(|c| c.messages.first()).map(|m| (m.id.clone(), m.at)), store.community_of(&chat).is_some())
        };
        let Some((anchor, top_at)) = top else { return };
        self.overlay_paging = true;
        let id = chat.clone();
        let rx = backend::run(async move {
            if community {
                backend::community::fill_gap(id.clone(), top_at).await;
            }
            backend::messaging::messages_around(id, anchor, 101, 0).await
        });
        cx.spawn(async move |this, cx| {
            let res = rx.await;
            this.update(cx, |this, cx| {
                this.overlay_paging = false;
                let Ok(Ok(views)) = res else { return };
                if this.merge_messages(&chat, views) == 0 {
                    this.overlay_history_done.insert(chat);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// A row of `chat`, drawn by the timeline exactly as the main window draws it.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn overlay_row(
        &self,
        chat_id: &str,
        row: &Row,
        after_message: bool,
        forum: &RowCtx,
        on_row: crate::timeline::OnAct,
        hovered: Option<&str>,
        held: bool,
        replying: Option<&str>,
        quick: Option<(&str, f32, &[&'static str])>,
        jumped: Option<(&str, f32)>,
        scale: f32,
        width: f32,
    ) -> Option<AnyElement> {
        let store = self.store.borrow();
        let chat = store.chat(chat_id)?;
        if matches!(row, Row::Message { index, .. } if *index >= chat.messages.len()) {
            return None;
        }
        let empty_s = HashMap::new();
        let empty_f = HashMap::new();
        let delete_meta = self.delete_meta.borrow();
        let empty_i = HashMap::new();
        let empty_g = std::collections::HashSet::new();
        let by_id = HashMap::new();
        let translations = self.translations.borrow();
        let ctx = crate::timeline::Ctx {
            store: &store,
            chat,
            revealed: &empty_s,
            on_act: on_row,
            hovered,
            hover_head: None,
            touch: held,
            replying,
            picker: None,
            menu: None,
            fail_reasons: &empty_f,
            delete_meta: &delete_meta,
            media: &self.media,
            scale,
            held: store.is_request(chat),
            invites: &empty_i,
            jumped,
            rules: None,
            commands: None,
            anchors: &self.anchors,
            content_w: (width - 95.).max(0.),
            by_id: &by_id,
            vw: width,
            swiped: None,
            cursor: None,
            poll_picks: &self.poll_picks,
            poll_voting: &self.poll_voting,
            bot: &self.bot,
            game_joining: &empty_g,
            translations: &translations,
            forum,
            overlay: true,
            quick,
        };
        Some(super::timeline_row(&ctx, row, after_message))
    }

    /// What drawing a row may replay by, beyond its own id: its media, poll picks and thread lines.
    pub(crate) fn overlay_row_state(&self, chat_id: &str, row: &Row, forum: &RowCtx) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        let node = |key: &str| forum.tree.as_ref().and_then(|t| t.nodes.get(key));
        let mut media = 0;
        match row {
            Row::Message { index, .. } => {
                let store = self.store.borrow();
                let Some(m) = store.chat(chat_id).and_then(|c| c.messages.get(*index)) else { return 0 };
                media = self.media.borrow().touches(m);
                (self.poll_picks.get(&m.id), self.poll_voting.contains(&m.id)).hash(&mut h);
                (forum.counts.get(&m.id), forum.threads.get(&m.id).map(|p| (p.comments, p.last_at, p.unread))).hash(&mut h);
                let n = node(&m.id);
                n.hash(&mut h);
                forum.lit.as_deref().filter(|l| n.is_some_and(|n| (n.stem && *l == m.id) || n.rails.iter().any(|(id, _)| id == l))).hash(&mut h);
            }
            Row::More { parent } => {
                let n = node(&crate::forum::more_key(parent));
                n.hash(&mut h);
                forum.lit.as_deref().filter(|l| n.is_some_and(|n| n.rails.iter().any(|(id, _)| id == l))).hash(&mut h);
            }
            _ => {}
        }
        media ^ h.finish()
    }

    /// Starts the decodes and fetches the overlay's rows asked for, repainting `overlay` as they land.
    pub(crate) fn overlay_media(&self) -> (Rc<std::cell::RefCell<crate::media::Media>>, bool) {
        (self.media.clone(), self.live)
    }

    /// The people an invite can go to: DM contacts, most recent first, online ones on top.
    pub(crate) fn overlay_friends(&self, query: &str) -> Vec<(String, SharedString, Option<vector_core::presence::St>, crate::presence::Badge, SharedString)> {
        let store = self.store.borrow();
        let q = query.to_lowercase();
        let mut dms: Vec<&SerializableChat> = store.chats.iter().filter(|c| c.chat_type == vector_core::ChatType::DirectMessage && c.id != store.my_npub).collect();
        dms.sort_by_key(|c| std::cmp::Reverse(c.messages.last().map_or(c.created_at, |m| m.at)));
        let mut out: Vec<_> = dms
            .into_iter()
            .filter(|c| !store.profiles.get(&c.id).is_some_and(|p| p.is_blocked))
            .map(|c| {
                let view = store.presence.get(&c.id).filter(|v| v.known);
                let st = view.and_then(|v| v.st);
                // Streamer Mode: someone hidden shows no activity, as in the main window.
                let doing = view.filter(|_| !store.stream_hidden(&c.id)).and_then(|v| crate::presence::activity_line(&store, v));
                let line = doing.map(SharedString::from).unwrap_or_else(|| if st.is_some() { crate::presence::label(view.expect("st implies a view")) } else { t::presence_offline() });
                (c.id.clone(), SharedString::from(store.chat_name(&c.id, &c.id)), st, view.map(crate::presence::Badge::of).unwrap_or_default(), line)
            })
            .filter(|(_, name, ..)| q.is_empty() || name.to_lowercase().contains(&q))
            .collect();
        out.sort_by_key(|(_, _, st, ..)| st.is_none());
        out.truncate(30);
        out
    }

    /// Friends whose game is open to anyone: (npub, name, game, players).
    pub(crate) fn overlay_lobbies(&self) -> Vec<(String, SharedString, SharedString, Option<[u32; 2]>)> {
        let store = self.store.borrow();
        let mut out = Vec::new();
        for (npub, view) in store.presence.iter() {
            // A hidden person's game is their activity, which Streamer Mode keeps off screen.
            if npub == &store.my_npub || store.stream_hidden(npub) || crate::presence::joinable(npub, view) != Some(false) {
                continue;
            }
            if let Some(vector_core::presence::Activity::Playing { name, party, .. }) = view.act.iter().find(|a| matches!(a, vector_core::presence::Activity::Playing { join: Some(j), .. } if j == "public")) {
                out.push((npub.clone(), SharedString::from(store.chat_name(npub, npub)), SharedString::from(name.clone()), *party));
            }
        }
        out.truncate(6);
        out
    }

    /// Who is in your call now, with their speaking glows: (npub, glow, muted, deafened).
    pub(crate) fn overlay_roster(&self) -> Option<(SharedString, Vec<RosterFace>)> {
        if self.call.id.is_some() {
            return self.overlay_call_roster();
        }
        let s = self.voice.session.as_ref()?;
        let store = self.store.borrow();
        let name = s.title.clone().or_else(|| store.community(&s.community_id).and_then(|c| c.channel(&s.channel_id)).map(|ch| ch.name.clone())).unwrap_or_default();
        let people = self.voice.present(&s.channel_id);
        let mut glow = self.voice.glow.borrow_mut();
        let me = &store.my_npub;
        Some((name.into(), people.iter().map(|p| (p.npub.clone(), glow.cell(&p.npub), p.muted || p.server_muted, p.deafened || p.server_deafened, self.voice.weak_link(&p.npub, me))).collect()))
    }

    /// Whether the overlay's call is one between two people rather than a voice Channel.
    pub(crate) fn overlay_direct_call(&self) -> bool {
        self.call.id.is_some()
    }

    /// The two ends of a direct call, headed by where it stands. Ringing for us, only the caller.
    fn overlay_call_roster(&self) -> Option<(SharedString, Vec<RosterFace>)> {
        let call = &self.call;
        if call.phase.is_none_or(|p| p == crate::call::Phase::Ended) {
            return None;
        }
        let mut people = vec![(call.peer.clone(), call.glow.borrow_mut().cell("peer"), call.peer_muted, false, call.trouble())];
        if !call.incoming() {
            let me = self.store.borrow().my_npub.clone();
            people.insert(0, (me, call.own_glow.borrow_mut().cell("me"), call.muted || call.mic_off, false, None));
        }
        Some((call.status().into(), people))
    }

    /// The stream quality sheet, in the Voice tab's place until done with.
    fn overlay_stream(&self, sheet: &crate::streamquality::Sheet, on: &OnAct) -> AnyElement {
        let pick: crate::streamquality::OnAct = {
            let on = on.clone();
            Rc::new(move |a, w, cx| on(Act::Stream(a), w, cx))
        };
        let done = on.clone();
        div()
            .id("overlay-stream")
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(px(10.))
            .overflow_y_scroll()
            .text_color(c(TEXT))
            .child(div().flex_shrink_0().text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).child(t::call_stream_quality()))
            .child(crate::streamquality::body(sheet, &self.stream_view(), &pick).flex_shrink_0())
            .child(div().flex().flex_shrink_0().justify_end().child(
                crate::kit::dialog_button("overlay-stream-done", t::preview_done(), true)
                    .on_click(move |_, w, cx| done(Act::Stream(crate::streamquality::Act::Close), w, cx)),
            ))
            .into_any_element()
    }

    /// The Voice tab during a direct call: their picture or the two of you, and the call's controls.
    fn overlay_call(&self, tier: Tier, on: &OnAct, short: bool) -> AnyElement {
        use crate::call::{Act as C, Phase};
        let store = self.store.borrow();
        let call = &self.call;
        let act: crate::call::OnAct = {
            let on = on.clone();
            Rc::new(move |a, w, cx| on(Act::Call(a), w, cx))
        };
        let full = tier == Tier::Full;
        let face = if full { 96. } else { 56. };
        let person = |npub: &str, glow: Rc<std::cell::Cell<f32>>, muted: bool, weak: Option<SharedString>| {
            div()
                .relative()
                .size(px(face))
                .flex_shrink_0()
                .rounded_full()
                .child(crate::voice::glow_layer(glow, 3., None, npub))
                .child(crate::ui::avatar(&store, npub, face))
                .when(muted, |d| {
                    d.child(
                        div()
                            .absolute()
                            .right(px(-2.))
                            // The connection dot takes the bottom corner.
                            .map(|d| if weak.is_some() { d.top(px(-2.)) } else { d.bottom(px(-2.)) })
                            .size(px(24.))
                            .rounded_full()
                            .bg(c(0x262626))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(icon("icons/mic-off.svg", 14., c(crate::theme::DANGER))),
                    )
                })
                .children(weak.map(|tip| weak_dot("overlay-weak-face", tip, face * 0.18)))
        };
        let screen = self.call_seen.peer[1].as_ref().filter(|_| call.live() && call.video_peer[1]);
        let camera = self.call_seen.peer[0].as_ref().filter(|_| call.live() && call.video_peer[0]);
        let stage = match screen.or(camera) {
            Some((image, _, _)) => div()
                .relative()
                .flex_1()
                .min_h_0()
                .w_full()
                .rounded(px(14.))
                .overflow_hidden()
                .bg(c(0x000000))
                .child(crate::pic::img(image.clone()).absolute().inset_0().size_full().object_fit(ObjectFit::Contain))
                .when_some(screen.and(camera), |d, (image, _, _)| {
                    d.child(
                        div()
                            .absolute()
                            .left(px(8.))
                            .bottom(px(8.))
                            .w(px(if full { 140. } else { 80. }))
                            .h(px(if full { 105. } else { 60. }))
                            .rounded(px(8.))
                            .overflow_hidden()
                            .child(crate::pic::img(image.clone()).size_full().object_fit(ObjectFit::Cover)),
                    )
                })
                .children(call.trouble().map(|tip| weak_dot("overlay-weak-picture", tip, 14.))),
            None => div()
                .flex_1()
                .min_h_0()
                .flex()
                .items_center()
                .justify_center()
                .gap(px(if full { 32. } else { 18. }))
                .when(!call.incoming(), |d| d.child(person(&store.my_npub, call.own_glow.borrow_mut().cell("me"), call.muted || call.mic_off, None)))
                .child(person(&call.peer, call.glow.borrow_mut().cell("peer"), call.peer_muted, call.trouble())),
        };
        let controls = div().flex().items_center().justify_center().gap(px(10.)).flex_shrink_0();
        let controls = if call.incoming() {
            let (decline, accept) = (act.clone(), act.clone());
            controls
                .gap(px(32.))
                .child(
                    crate::call::round_btn("call-decline", 48.)
                        .tooltip(crate::kit::tooltip(t::call_decline()))
                        .bg(c(crate::theme::DANGER))
                        .on_click(move |_, w, cx| decline(C::Reject, w, cx))
                        .child(crate::call::phone(24., c(0xffffff), true)),
                )
                .child(
                    crate::call::round_btn("call-accept", 48.)
                        .tooltip(crate::kit::tooltip(t::call_accept()))
                        .bg(c(ACCENT))
                        .on_click(move |_, w, cx| accept(C::Accept, w, cx))
                        .child(crate::call::phone(24., c(0x111111), false)),
                )
        } else if call.phase == Some(Phase::Ended) {
            controls
        } else {
            controls
                .child(crate::call::mic_btn(call, &act))
                .children(crate::callpics::buttons(call, &self.call_seen, &act))
                .when(call.video_mine.iter().any(|&v| v), |d| {
                    let act = act.clone();
                    let k = usize::from(call.video_mine[1]);
                    let label = call.video_target(k).map_or_else(t::call_stream_quality, |v| crate::streamquality::chip_label(v.height, v.fps));
                    d.child(
                        div()
                            .id("overlay-call-quality")
                            .px(px(9.))
                            .py(px(4.))
                            .rounded_full()
                            .bg(white_a(0.07))
                            .hover(|d| d.bg(white_a(0.14)))
                            .cursor_pointer()
                            .text_size(px(12.))
                            .text_color(white_a(0.8))
                            .on_click(move |_, w, cx| act(C::Quality(k), w, cx))
                            .child(label),
                    )
                })
                .child(crate::call::hangup_btn(&act))
        };
        let who = div()
            .flex()
            .flex_col()
            .min_w_0()
            .max_w_full()
            .map(|d| if short { d.flex_1() } else { d.items_center().flex_shrink_0() })
            .child(div().max_w_full().truncate().text_size(px(if full && !short { 17. } else { 14. })).font_weight(FontWeight::SEMIBOLD).text_color(c(TEXT)).child(store.name(&call.peer)))
            .child(div().max_w_full().truncate().text_size(px(13.)).text_color(white_a(0.55)).child(SharedString::from(call.status())));
        let column = div().size_full().flex().flex_col().items_center().gap(px(if full && !short { 12. } else { 8. })).child(stage);
        // A short panel puts the name beside the controls, leaving the height to the picture.
        if short {
            column.child(div().w_full().flex().flex_shrink_0().items_center().gap(px(10.)).child(who).child(controls))
        } else {
            column.child(who).child(controls)
        }
        .into_any_element()
    }

    /// The call's controls pressed over a game; what needs the window to answer brings it up.
    pub(crate) fn overlay_call_act(&mut self, act: crate::call::Act, cx: &mut Context<Self>) {
        use crate::call::Act as C;
        if let C::Quality(k) = act {
            self.open_stream_sheet(k, true);
            cx.notify();
            return;
        }
        if !matches!(act, C::Accept | C::Reject | C::Hangup | C::Mic | C::Video(..)) {
            return;
        }
        cx.defer(move |cx| {
            with_main(cx, None, move |a, window, cx| {
                a.on_call(act, window, cx);
                if a.popup.is_some() || a.screen_pick.is_some() {
                    crate::steam::raise(window);
                }
            })
        });
    }

    /// Steps the call's speaking glows; whether any is lit.
    pub(crate) fn overlay_tick_glow(&self) -> bool {
        if self.call.id.is_some() {
            return self.call.tick_overlay_glows(self.live);
        }
        let Some(s) = &self.voice.session else { return false };
        let me = self.store.borrow().my_npub.clone();
        self.voice.tick_glow(&s.channel_id, &me, self.live)
    }

    /// What a reply bar shows of a message: its author's name, a one-line snippet and the
    /// custom emoji that snippet draws.
    pub(crate) fn overlay_reply_of(&self, chat: &str, id: &str) -> Option<(String, String, Vec<(String, String)>)> {
        let store = self.store.borrow();
        let m = store.chat(chat)?.messages.iter().find(|m| m.id == id)?;
        let author = if m.mine { store.my_npub.clone() } else { m.npub.clone().unwrap_or_else(|| chat.to_string()) };
        let tags = m.emoji_tags.iter().map(|t| (t.shortcode.clone(), crate::timeline::emoji_source(&store, &t.url))).collect();
        let snippet = if !m.content.is_empty() {
            store.resolve_mentions(&m.content, None)
        } else if let Some(a) = m.attachments.first() {
            crate::data::attachment_type(a).1.to_string()
        } else {
            String::new()
        };
        Some((store.name(&author), snippet, tags))
    }

    /// A game's overlay closed or went: the video it started over the game goes with it.
    pub(crate) fn overlay_stop_inline(&mut self, msg: &str, cx: &mut Context<Self>) {
        let mut media = self.media.borrow_mut();
        if media.inline.as_ref().is_none_or(|i| i.msg != msg) {
            return;
        }
        media.inline = None;
        drop(media);
        crate::miniapp::inline_close();
        crate::pane::notify(&self.panes.timeline, cx);
        cx.notify();
    }

    pub(crate) fn overlay_name(&self, npub: &str) -> String {
        self.store.borrow().chat_name(npub, "")
    }

    pub(crate) fn overlay_avatar(&self, npub: &str, size: f32) -> AnyElement {
        crate::ui::avatar(&self.store.borrow(), npub, size)
    }

    /// The last few messages of `chat`, for the pinned chat widget: (author, text, mine).
    pub(crate) fn overlay_tail(&self, chat: &str, n: usize, look: &crate::inline::Look) -> Vec<(String, Vec<crate::inline::Atom>)> {
        let store = self.store.borrow();
        let Some(c) = store.chat(chat) else { return Vec::new() };
        let me = store.my_npub.clone();
        let mut out: Vec<_> = c
            .messages
            .iter()
            .rev()
            .filter(|m| !m.content.trim().is_empty() || !m.attachments.is_empty())
            .take(n)
            .map(|m| {
                let who = if m.mine { me.clone() } else { m.npub.clone().unwrap_or_else(|| chat.to_string()) };
                let atoms = if m.content.trim().is_empty() {
                    vec![crate::inline::Atom::Text { text: t::overlay_attachment(), look: look.clone(), kind: crate::inline::Kind::Plain }]
                } else {
                    let text = store.resolve_mentions(&m.content, store.community_of(chat).map(|c| c.community_id.as_str()));
                    let text = store.stream_mask(&text).unwrap_or(text);
                    self.emoji_atoms(&store, &crate::kit::one_line(&text), &m.emoji_tags, look)
                };
                (who, atoms)
            })
            .collect();
        out.reverse();
        out
    }

    /// A toast's `text`, told of message `msg`, as inline atoms drawing the custom emoji it
    /// tagged; None when it tagged none.
    pub(crate) fn overlay_rich(&self, chat: &str, msg: &str, text: &str, look: &crate::inline::Look) -> Option<Vec<crate::inline::Atom>> {
        let store = self.store.borrow();
        let m = store.chat(chat)?.messages.iter().rev().find(|m| m.id == msg)?;
        (!m.emoji_tags.is_empty()).then(|| self.emoji_atoms(&store, text, &m.emoji_tags, look))
    }

    /// `text` as inline atoms, the `:shortcode:`s in `tags` drawn as their pictures.
    fn emoji_atoms(&self, store: &Store, text: &str, tags: &[vector_core::types::EmojiTag], look: &crate::inline::Look) -> Vec<crate::inline::Atom> {
        let atoms = crate::preview::atoms(text, usize::MAX, look);
        if tags.is_empty() {
            return atoms;
        }
        let custom = |code: &str, pt: f32| {
            let tag = tags.iter().find(|t| t.shortcode == code)?;
            Some(self.media.borrow_mut().custom_text(&crate::timeline::emoji_source(store, &tag.url), pt))
        };
        crate::preview::with_customs(atoms, &custom)
    }
}

/// The chats main Vector's Messages tab lists.
fn in_messages(store: &Store, chat: &SerializableChat) -> bool {
    store.listed(chat) && !store.is_request(chat)
}

fn dms_unread(store: &Store) -> bool {
    store.chats.iter().any(|ch| !ch.muted && in_messages(store, ch) && store.unread_count(ch) > 0)
}

/// Unread in a space the overlay's rail draws: a dissolved Community has no tile to clear it from.
fn any_unread(store: &Store) -> bool {
    dms_unread(store) || store.communities.iter().any(|c| !c.dissolved && store.community_unread(c) && !crate::rail::community_muted(store, c))
}

thread_local! {
    /// The notice a phone's game last showed: opening the overlay from it lands on its chat.
    static NOTICE: std::cell::RefCell<Option<(String, crate::overlay::Toast)>> = const { std::cell::RefCell::new(None) };
}

/// The overlay over a Mini App on a phone: the app's page sleeps behind it, and the overlay is
/// drawn in the main window, so nothing here needs a second surface.
#[cfg(any(target_os = "android", target_family = "wasm"))]
struct PhoneHost {
    label: String,
    /// Closing onto Vector, not back onto the game.
    aside: std::cell::Cell<bool>,
}

#[cfg(any(target_os = "android", target_family = "wasm"))]
impl crate::overlay::Host for PhoneHost {
    fn opened(&self, open: bool, _: &mut Window, cx: &mut App) {
        if open {
            return;
        }
        let label = self.label.clone();
        let shut = move |cx: &mut App| {
            if let Some(app) = crate::overlay::app().and_then(|a| a.upgrade()) {
                app.update(cx, |a, cx| a.mobile_overlay_shut(&label, cx));
            }
        };
        if self.aside.take() {
            crate::miniapp::overlay_parked(&self.label);
            return cx.defer(shut);
        }
        crate::miniapp::overlay_closed(&self.label);
        // A browser shows the game's window at once. A phone's page takes a moment to draw
        // again and says when it has: the overlay stays under it until then.
        #[cfg(target_family = "wasm")]
        cx.defer(shut);
        #[cfg(target_os = "android")]
        cx.spawn(async move |cx| {
            // For a page that never says: well past its own fade on a slow phone.
            cx.background_executor().timer(std::time::Duration::from_secs(3)).await;
            cx.update(shut);
        })
        .detach();
    }

    fn quits(&self) -> bool {
        true
    }

    fn alone(&self) -> bool {
        true
    }

    /// The page as it showed when the overlay opened: the page itself sleeps under it.
    #[cfg(target_os = "android")]
    fn screenshot(&self, game: &str, done: Box<dyn FnOnce(Option<std::path::PathBuf>)>, cx: &mut App) {
        let (label, path) = (self.label.clone(), crate::capture::shot_path(game));
        let saving = cx.background_executor().spawn(async move {
            let saved = crate::miniapp::save_shot(&label, &path);
            if saved {
                crate::android::storage::scan_file(&path.to_string_lossy());
            }
            saved.then_some(path)
        });
        cx.spawn(async move |_| done(saving.await)).detach();
    }

    fn quit(&self, _: &mut App) {
        crate::miniapp::close(&self.label);
    }

    fn step_aside(&self) {
        self.aside.set(true);
    }
}

#[cfg(any(target_os = "android", target_family = "wasm"))]
impl VectorApp {
    /// A message notice over the game on a phone's screen, on the desktop's terms.
    pub(super) fn phone_toast(&self, toast: &crate::overlay::Toast, avatar: &str, cx: &App) {
        use crate::overlay::ToastKind;
        if self.mobile_overlay.is_some() || !crate::miniapp::phone_up() {
            return;
        }
        let dnd = crate::presence::my_manual(&self.store_ref()) == vector_core::presence::Manual::Dnd;
        if dnd && !toast.direct && toast.kind == ToastKind::Message {
            return;
        }
        let Some(game) = crate::miniapp::presence::overlays().into_iter().next() else { return };
        NOTICE.with(|n| *n.borrow_mut() = Some((game.label.clone(), toast.clone())));
        crate::miniapp::phone_toast(&game.label, &toast.title, &toast.body, avatar, cx);
    }

    /// The floating button was pressed over game `label` (open), or its overlay closed.
    pub(super) fn mobile_overlay_set(&mut self, label: &str, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        let label = label.to_string();
        let me = cx.entity();
        // The overlay reads this app as it builds: not while the app is being updated.
        window.defer(cx, move |window, cx| {
            if !open {
                let shown = me.read(cx).mobile_overlay.as_ref().filter(|(l, _)| *l == label).map(|(_, o)| o.clone());
                if let Some(o) = shown {
                    o.update(cx, |o, cx| o.set_open(false, window, cx));
                }
                me.update(cx, |a, cx| a.mobile_overlay_shut(&label, cx));
                window.refresh();
                return;
            }
            let Some(game) = crate::miniapp::presence::overlays().into_iter().find(|g| g.label == label) else {
                crate::miniapp::overlay_closed(&label);
                return;
            };
            // One just closed may still be under the page: rest it, so a draft in it comes back.
            me.update(cx, |a, cx| a.mobile_overlay_shut(&label, cx));
            let overlay = me.update(cx, |a, _| a.woken_overlay(&label)).unwrap_or_else(|| cx.new(|cx| Overlay::new(game.clone(), cx)));
            overlay.update(cx, |o, _| {
                o.game = game;
                o.set_host(Rc::new(PhoneHost { label: label.clone(), aside: Default::default() }));
            });
            me.update(cx, |a, cx| {
                a.mobile_overlay = Some((label.clone(), overlay.clone()));
                cx.notify();
            });
            let notice = NOTICE.with(|n| n.borrow_mut().take()).filter(|(l, t)| *l == label && t.at.elapsed() < crate::overlay::TOAST_FOR * 2);
            if let Some((_, toast)) = notice {
                overlay.update(cx, |o, cx| {
                    // An overlay kept with its draft heard the notice itself.
                    if !o.toasts.iter().any(|t| t.key == toast.key) {
                        o.push_toast(toast, cx);
                    }
                });
            }
            overlay.update(cx, |o, cx| o.set_open(true, window, cx));
            crate::overlay::host::changed();
            // The window was idle behind the page: nothing else asks for the frame.
            window.refresh();
            // The page stays up until the overlay has been drawn: a next-frame callback runs
            // before that frame draws, so the one after it is the first that can say so.
            window.on_next_frame(move |window, _| {
                window.on_next_frame(move |_, _| crate::miniapp::overlay_shown(&label));
            });
        });
    }

    /// The overlay finished closing: its view goes.
    fn mobile_overlay_shut(&mut self, label: &str, cx: &mut Context<Self>) {
        if self.mobile_overlay.as_ref().is_some_and(|(l, o)| l == label && !o.read(cx).is_open()) {
            self.rest_overlay(cx);
            self.resting_overlay.take_if(|r| !r.game_runs());
            cx.notify();
            crate::overlay::host::changed();
        }
    }

    pub(super) fn mobile_overlay_view(&self, _window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (label, o) = self.mobile_overlay.as_ref()?;
        let label = label.clone();
        let overlay = o.clone();
        Some(
            gpui::deferred(crate::kit::lit(
                div()
                    .absolute()
                    .inset_0()
                    .bg(c(crate::overlay::PHONE_GROUND))
                    .occlude()
                    .on_mouse_down(gpui::MouseButton::Navigate(gpui::NavigationDirection::Back), cx.listener(move |_, _, window, cx| {
                        cx.stop_propagation();
                        if let Some(o) = overlay_of(&label, cx) {
                            o.update(cx, |o, cx| o.set_open(false, window, cx));
                        }
                    }))
                    .child(o.clone()),
            ))
            .with_priority(13)
            .into_any_element(),
        )
    }
}

/// A closed overlay and the account it drew: only that one gets its draft back.
pub(super) struct Resting {
    label: String,
    overlay: gpui::Entity<Overlay>,
    session: u64,
}

impl Resting {
    #[cfg(any(target_os = "android", target_family = "wasm"))]
    pub fn game_runs(&self) -> bool {
        crate::miniapp::presence::overlays().iter().any(|g| g.label == self.label)
    }
}

#[cfg_attr(not(any(target_os = "android", target_family = "wasm")), allow(dead_code))]
impl VectorApp {
    /// The closed overlay goes, unless a draft waits in it.
    fn rest_overlay(&mut self, cx: &App) {
        let session = vector_core::db::current_session_id();
        self.resting_overlay = self.mobile_overlay.take().filter(|(_, o)| o.read(cx).has_draft(cx)).map(|(label, overlay)| Resting { label, overlay, session });
    }

    /// The overlay last closed over game `label` with a draft in it.
    fn woken_overlay(&mut self, label: &str) -> Option<gpui::Entity<Overlay>> {
        let r = self.resting_overlay.take()?;
        (r.label == label && r.session == vector_core::db::current_session_id()).then_some(r.overlay)
    }
}

/// A Mini App stepped out of with Back, asleep until the Now Playing Bar brings it back.
pub(super) struct Parked {
    label: String,
    name: SharedString,
    icon: Option<std::path::PathBuf>,
    line: SharedString,
}

/// Under this height (a phone on its side) the bar is one short line.
const TALL_MIN: f32 = 500.;

impl VectorApp {
    /// Vector is what shows, not the game: its overlay is open, or the game is parked.
    #[cfg_attr(not(any(target_os = "android", target_family = "wasm")), allow(dead_code))]
    pub(crate) fn covers_game(&self) -> bool {
        self.mobile_overlay.is_some() || self.parked.is_some()
    }

    pub(super) fn set_parked(&mut self, label: &str, played: Option<u64>, cx: &mut Context<Self>) {
        match played {
            Some(ms) => {
                let Some(game) = crate::miniapp::presence::overlays().into_iter().find(|g| g.label == label) else { return };
                self.park(game, ms / 60_000);
            }
            None if self.parked.as_ref().is_some_and(|p| p.label == label) => self.parked = None,
            None => return,
        }
        // Messages go to the page's own notices only while it shows.
        #[cfg(any(target_os = "android", target_family = "wasm"))]
        crate::overlay::host::changed();
        cx.notify();
    }

    /// `played` in minutes.
    fn park(&mut self, game: crate::overlay::Game, played: u64) {
        self.parked = Some(Parked {
            icon: crate::miniapp::cached_icon(&game.app_id),
            label: game.label,
            name: game.name.into(),
            line: match (played / 60, played % 60) {
                (0, 0) => t::game_bar_paused().into(),
                (0, m) => t::game_bar_played(m).into(),
                (h, m) => t::game_bar_played_hours(h, m).into(),
            },
        });
    }

    /// The Now Playing Bar: the parked Mini App docked under the header, a tap from its game.
    pub(super) fn now_playing(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let p = self.parked.as_ref()?;
        let tall = self.vh >= TALL_MIN;
        let (h, art) = if tall { (52., 36.) } else { (38., 26.) };
        let picture = match &p.icon {
            Some(path) => crate::pic::img_fit(path.clone(), art).size(px(art)).flex_shrink_0().rounded(px(art * 0.25)).object_fit(ObjectFit::Cover).into_any_element(),
            None => div()
                .size(px(art))
                .flex_shrink_0()
                .rounded(px(art * 0.25))
                .bg(white_a(0.07))
                .flex()
                .items_center()
                .justify_center()
                .child(icon("icons/gamepad.svg", art * 0.55, white_a(0.7)))
                .into_any_element(),
        };
        let name = div().truncate().text_size(px(14.)).line_height(px(18.)).font_weight(FontWeight::SEMIBOLD).text_color(c(TEXT)).child(p.name.clone());
        let line = div().truncate().text_size(px(12.)).line_height(px(16.)).text_color(c(0x8a8a90)).child(p.line.clone());
        let words = div().flex_1().min_w_0().flex();
        let words = if tall { words.flex_col().child(name).child(line) } else { words.items_center().gap(px(8.)).child(name).child(line.flex_shrink_0()) };
        let (resume, close) = (p.label.clone(), p.label.clone());
        Some(
            div()
                .w_full()
                .flex_shrink_0()
                .px(px(8.))
                .py(px(if tall { 6. } else { 4. }))
                .bg(c(0x050505))
                .child(
                    div()
                        .id("now-playing")
                        .debug_selector(|| "now-playing".into())
                        .aria_label(t::android_miniapp_resume())
                        .h(px(h))
                        .pl(px(if tall { 8. } else { 6. }))
                        .pr(px(4.))
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .rounded(px(if tall { 14. } else { 11. }))
                        .bg(c(0x141416))
                        .border_1()
                        .border_color(c(0x2a2a2e))
                        .cursor_pointer()
                        .active(|s| s.bg(c(0x1c1c1f)))
                        .on_click(move |_, _, _| crate::miniapp::resume(&resume))
                        .child(picture)
                        .child(words)
                        .child(
                            div()
                                .flex_shrink_0()
                                .h(px(if tall { 32. } else { 26. }))
                                .px(px(12.))
                                .flex()
                                .items_center()
                                .rounded(px(9.))
                                .bg(c(0x26262a))
                                .text_size(px(12.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(c(TEXT))
                                .child(t::game_bar_resume()),
                        )
                        .child(
                            div()
                                .id("now-playing-close")
                                .debug_selector(|| "now-playing-close".into())
                                .aria_label(t::android_miniapp_exit())
                                .w(px(40.))
                                .h_full()
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .on_click(cx.listener(move |app, _, _, cx| {
                                    cx.stop_propagation();
                                    crate::miniapp::close(&close);
                                    app.set_parked(&close, None, cx);
                                }))
                                .child(icon("icons/x.svg", 16., c(0x9a9aa0))),
                        ),
                )
                .into_any_element(),
        )
    }

    /// Back belongs to a phone's overlay while it covers the game: true if it took the press.
    #[cfg_attr(not(any(target_os = "android", target_family = "wasm")), allow(dead_code))]
    pub(super) fn overlay_back(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !matches!(self.screen, Screen::Main) {
            return false;
        }
        let Some(overlay) = self.mobile_overlay.as_ref().map(|(_, o)| o.clone()) else { return false };
        // The overlay reads this app as it works: not while the app is being updated.
        window.defer(cx, move |window, cx| overlay.update(cx, |o, cx| o.back(window, cx)));
        true
    }
}

#[cfg(any(target_os = "android", target_family = "wasm"))]
fn overlay_of(label: &str, cx: &App) -> Option<gpui::Entity<Overlay>> {
    let app = crate::overlay::app()?.upgrade()?;
    app.read(cx).mobile_overlay.as_ref().filter(|(l, _)| l == label).map(|(_, o)| o.clone())
}

#[cfg(not(any(target_os = "android", target_family = "wasm")))]
impl VectorApp {
    pub(super) fn mobile_overlay_view(&self, _window: &mut Window, _cx: &mut Context<Self>) -> Option<AnyElement> {
        let (_, o) = self.mobile_overlay.as_ref()?;
        Some(gpui::deferred(crate::kit::lit(div().absolute().inset_0().bg(c(crate::overlay::PHONE_GROUND)).occlude().child(o.clone()))).with_priority(13).into_any_element())
    }

    /// A phone's overlay over no game, for measuring it: `chat` shows in it.
    #[cfg(feature = "devctl")]
    pub(crate) fn dev_phone_overlay(&mut self, chat: String, window: &mut Window, cx: &mut Context<Self>) {
        struct Bench;
        impl crate::overlay::Host for Bench {
            fn opened(&self, _: bool, _: &mut Window, _: &mut App) {}
            fn quits(&self) -> bool {
                true
            }
            fn alone(&self) -> bool {
                true
            }
        }
        crate::overlay::FORCE_PHONE.set(true);
        crate::overlay::set_app(cx.entity().downgrade());
        let me = cx.entity();
        window.defer(cx, move |window, cx| {
            let overlay = cx.new(|cx| Overlay::new(crate::overlay::Game { label: "game".into(), multiplayer: true, ..Default::default() }, cx));
            me.update(cx, |a, cx| {
                a.mobile_overlay = Some(("game".into(), overlay.clone()));
                cx.notify();
            });
            overlay.update(cx, |o, cx| {
                o.set_host(Rc::new(Bench));
                o.chat = Some(chat);
                o.set_open(true, window, cx);
            });
            window.refresh();
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The app's overlay hooks are the process's: one test holds them at a time.
    static APP: std::sync::Mutex<()> = std::sync::Mutex::new(());

    struct Hooked(#[allow(dead_code)] std::sync::MutexGuard<'static, ()>);

    impl Drop for Hooked {
        fn drop(&mut self) {
            crate::overlay::host::stop();
        }
    }

    /// Rows read their media on real threads, which only a parking executor allows.
    fn hooks(cx: &gpui::TestAppContext) -> Hooked {
        cx.executor().allow_parking();
        Hooked(APP.lock().unwrap_or_else(|e| e.into_inner()))
    }

    struct Quits;

    impl crate::overlay::Host for Quits {
        fn opened(&self, _: bool, _: &mut Window, _: &mut App) {}
        fn quits(&self) -> bool {
            true
        }
    }

    #[gpui::test]
    fn a_programs_quit_takes_two_presses_and_a_mini_apps_one(cx: &mut gpui::TestAppContext) {
        struct Counts(Rc<std::cell::Cell<usize>>);
        impl crate::overlay::Host for Counts {
            fn opened(&self, _: bool, _: &mut Window, _: &mut App) {}
            fn quit(&self, _: &mut App) {
                self.0.set(self.0.get() + 1);
            }
        }
        let _app = hooks(cx);
        cx.update(crate::composer::bind_keys);
        let store = Store::from_fixtures(std::path::Path::new(crate::FIXTURES)).unwrap();
        let main = cx.add_window(|window, cx| VectorApp::fixtures(store, None, window, cx));
        let app = main.update(cx, |_, _, cx| cx.entity().downgrade()).unwrap();
        crate::overlay::set_app(app);
        for (label, presses) in [("program:/games/dig", 2), ("game", 1)] {
            let game = crate::overlay::Game { label: label.into(), ..Default::default() };
            let over = cx.add_window(|_, cx| Overlay::new(game, cx));
            let overlay = over.update(cx, |_, _, cx| cx.entity()).unwrap();
            let mut cx = gpui::VisualTestContext::from_window(over.into(), cx);
            let asked = Rc::new(std::cell::Cell::new(0));
            for size in [(1600., 1000.), (900., 600.), (520., 700.)] {
                cx.simulate_resize(gpui::size(px(size.0), px(size.1)));
                overlay.update_in(&mut cx, |o, window, cx| {
                    o.set_host(Rc::new(Counts(asked.clone())));
                    o.set_open(true, window, cx);
                });
                cx.run_until_parked();
                let quit = cx.debug_bounds("overlay-quit").unwrap();
                assert!(quit.left() >= px(0.) && quit.right() <= px(size.0) && quit.bottom() <= px(size.1), "{size:?} {quit:?}");
            }
            for press in 1..=presses {
                assert_eq!(asked.get(), 0);
                let at = cx.debug_bounds("overlay-quit").unwrap();
                overlay.update_in(&mut cx, |o, window, cx| o.act(Act::Quit, window, cx));
                cx.run_until_parked();
                if press < presses {
                    assert!(overlay.read_with(&cx, |o, _| o.is_open() && o.quit_armed()));
                    assert_eq!(cx.debug_bounds("overlay-quit").unwrap(), at, "the second press lands where the first did");
                }
            }
            assert_eq!(asked.get(), 1);
            assert!(!overlay.read_with(&cx, |o, _| o.is_open()));
        }
    }

    #[gpui::test]
    fn an_opened_overlay_types_into_its_composer_with_no_click(cx: &mut gpui::TestAppContext) {
        struct Desk;
        impl crate::overlay::Host for Desk {
            fn opened(&self, _: bool, _: &mut Window, _: &mut App) {}
        }
        let _app = hooks(cx);
        cx.update(crate::composer::bind_keys);
        let store = Store::from_fixtures(std::path::Path::new(crate::FIXTURES)).unwrap();
        let chat = store.chats.iter().find(|c| !c.messages.is_empty()).unwrap().id.clone();
        let main = cx.add_window(|window, cx| VectorApp::fixtures(store, None, window, cx));
        let app = main.update(cx, |_, _, cx| cx.entity().downgrade()).unwrap();
        crate::overlay::set_app(app);
        let over = cx.add_window(|_, cx| Overlay::new(crate::overlay::Game { label: "game".into(), ..Default::default() }, cx));
        let overlay = over.update(cx, |_, _, cx| cx.entity()).unwrap();
        let mut cx = gpui::VisualTestContext::from_window(over.into(), cx);
        cx.simulate_resize(gpui::size(px(1600.), px(1000.)));
        overlay.update_in(&mut cx, |o, window, cx| {
            o.set_host(Rc::new(Desk));
            o.set_open(true, window, cx);
            o.act(Act::Chat(chat.clone()), window, cx);
            o.set_open(false, window, cx);
        });
        cx.run_until_parked();
        for typed in ["hi", "hi there"] {
            overlay.update_in(&mut cx, |o, window, cx| o.set_open(true, window, cx));
            cx.run_until_parked();
            cx.simulate_input(if typed == "hi" { "hi" } else { " there" });
            assert_eq!(overlay.read_with(&cx, |o, cx| o.composer.read(cx).text().to_string()), typed);
            // Escape still shuts it from the field.
            cx.simulate_keystrokes("escape");
            assert!(!overlay.read_with(&cx, |o, _| o.is_open()));
        }
    }

    #[gpui::test]
    fn a_landscape_phone_keeps_its_ring_round_and_takes_back_a_layer_at_a_time(cx: &mut gpui::TestAppContext) {
        let _app = hooks(cx);
        crate::overlay::FORCE_PHONE.set(true);
        cx.update(crate::composer::bind_keys);
        let store = Store::from_fixtures(std::path::Path::new(crate::FIXTURES)).unwrap();
        let main = cx.add_window(|window, cx| VectorApp::fixtures(store, None, window, cx));
        let app = main.update(cx, |_, _, cx| cx.entity().downgrade()).unwrap();
        crate::overlay::set_app(app);
        let game = crate::overlay::Game { label: "game".into(), multiplayer: true, ..Default::default() };
        let over = cx.add_window(|_, cx| Overlay::new(game, cx));
        let overlay = over.update(cx, |_, _, cx| cx.entity()).unwrap();
        let mut cx = gpui::VisualTestContext::from_window(over.into(), cx);
        cx.simulate_resize(gpui::size(px(750.), px(334.)));
        overlay.update_in(&mut cx, |o, window, cx| {
            o.set_host(Rc::new(Quits));
            o.set_open(true, window, cx);
        });
        cx.run_until_parked();

        let ring = cx.debug_bounds("overlay-me").unwrap();
        assert_eq!(ring.size.width, ring.size.height);
        assert!(cx.debug_bounds("overlay-quit").unwrap().bottom() <= px(324.));

        overlay.update_in(&mut cx, |o, window, cx| {
            o.act(Act::StatusMenu, window, cx);
            o.back(window, cx);
        });
        assert!(overlay.read_with(&cx, |o, _| o.is_open()));
        overlay.update_in(&mut cx, |o, window, cx| o.back(window, cx));
        assert!(!overlay.read_with(&cx, |o, _| o.is_open()));
        crate::overlay::FORCE_PHONE.set(false);
    }

    #[gpui::test]
    fn a_phones_capture_opens_over_the_overlay_and_back_closes_it_first(cx: &mut gpui::TestAppContext) {
        let _app = hooks(cx);
        cx.update(crate::composer::bind_keys);
        let store = Store::from_fixtures(std::path::Path::new(crate::FIXTURES)).unwrap();
        let main = cx.add_window(|window, cx| VectorApp::fixtures(store, None, window, cx));
        let app = main.update(cx, |_, _, cx| cx.entity().downgrade()).unwrap();
        crate::overlay::set_app(app);
        let over = cx.add_window(|_, cx| Overlay::new(crate::overlay::Game { label: "game".into(), ..Default::default() }, cx));
        let overlay = over.update(cx, |_, _, cx| cx.entity()).unwrap();
        let mut cx = gpui::VisualTestContext::from_window(over.into(), cx);
        cx.simulate_resize(gpui::size(px(360.), px(752.)));
        let shot = std::env::temp_dir().join(format!("vector-shot-{}.png", std::process::id()));
        image::RgbaImage::from_pixel(72, 160, image::Rgba([200, 40, 40, 255])).save(&shot).unwrap();
        overlay.update_in(&mut cx, |o, window, cx| {
            o.set_host(Rc::new(Quits));
            o.set_open(true, window, cx);
            o.act(Act::OpenFile(shot.clone()), window, cx);
        });
        cx.run_until_parked();
        assert!(overlay.read_with(&cx, |o, _| o.viewing.is_some()));
        overlay.update_in(&mut cx, |o, window, cx| o.back(window, cx));
        assert!(overlay.read_with(&cx, |o, _| o.viewing.is_none() && o.is_open()));
        let _ = std::fs::remove_file(shot);
    }

    #[gpui::test]
    fn the_rail_follows_a_chat_opened_from_a_notice(cx: &mut gpui::TestAppContext) {
        let _app = hooks(cx);
        cx.update(crate::composer::bind_keys);
        let store = Store::from_fixtures(std::path::Path::new(crate::FIXTURES)).unwrap();
        let (space, channel) = store.communities.iter().find_map(|c| c.landing().map(|ch| (c.community_id.clone(), ch.channel_id.clone()))).unwrap();
        let dm = store.chats.iter().find(|c| c.chat_type == vector_core::ChatType::DirectMessage).unwrap().id.clone();
        let main = cx.add_window(|window, cx| VectorApp::fixtures(store, None, window, cx));
        let app = main.update(cx, |_, _, cx| cx.entity()).unwrap();
        crate::overlay::set_app(app.downgrade());
        let over = cx.add_window(|_, cx| Overlay::new(crate::overlay::Game { label: "game".into(), ..Default::default() }, cx));
        let overlay = over.update(cx, |_, _, cx| cx.entity()).unwrap();
        let mut cx = gpui::VisualTestContext::from_window(over.into(), cx);
        overlay.update_in(&mut cx, |o, window, cx| {
            o.set_host(Rc::new(Quits));
            o.set_open(true, window, cx);
            o.act(Act::Chat(dm.clone()), window, cx);
            assert_eq!(o.space, "");
            o.act(Act::Chat(channel.clone()), window, cx);
            assert_eq!(o.space, space);
            o.act(Act::Chat(dm), window, cx);
            assert_eq!(o.space, "");
            o.set_open(false, window, cx);
            o.push_toast(
                crate::overlay::Toast {
                    key: 1,
                    npub: None,
                    title: "".into(),
                    body: "".into(),
                    chat: Some(channel.clone()),
                    msg: None,
                    direct: false,
                    kind: crate::overlay::ToastKind::Message,
                    at: web_time::Instant::now(),
                    file: None,
                },
                cx,
            );
            o.set_open(true, window, cx);
            assert_eq!(o.chat.as_deref(), Some(channel.as_str()));
            assert_eq!(o.space, space);
        });
    }

    #[gpui::test]
    fn a_video_in_a_chat_the_main_window_never_opened_is_read(cx: &mut gpui::TestAppContext) {
        let _app = hooks(cx);
        cx.update(crate::composer::bind_keys);
        let mut store = Store::from_fixtures(std::path::Path::new(crate::FIXTURES)).unwrap();
        let chat = store.chats.iter().find(|c| !c.messages.is_empty()).unwrap().id.clone();
        let att = "ab".repeat(32);
        store.chat_mut(&chat).unwrap().messages.last_mut().unwrap().attachments =
            vec![vector_core::Attachment { id: att.clone(), extension: "mp4".into(), path: "/nonexistent.mp4".into(), downloaded: true, ..Default::default() }];
        let main = cx.add_window(|window, cx| VectorApp::fixtures(store, None, window, cx));
        let app = main.update(cx, |_, _, cx| cx.entity()).unwrap();
        crate::overlay::set_app(app.downgrade());
        let over = cx.add_window(|_, cx| Overlay::new(crate::overlay::Game { label: "game".into(), ..Default::default() }, cx));
        let overlay = over.update(cx, |_, _, cx| cx.entity()).unwrap();
        let mut cx = gpui::VisualTestContext::from_window(over.into(), cx);
        cx.simulate_resize(gpui::size(px(360.), px(752.)));
        overlay.update_in(&mut cx, |o, window, cx| {
            o.set_host(Rc::new(Quits));
            o.set_open(true, window, cx);
            o.act(Act::Chat(chat.clone()), window, cx);
        });
        cx.run_until_parked();
        app.read_with(&cx, |a, _| {
            let media = a.media.borrow();
            assert!(a.open.as_deref() != Some(chat.as_str()));
            assert!(media.videos.drawn(&att), "its row was drawn");
            assert!(media.videos.queue.is_empty(), "and its probe started");
        });
    }

    #[gpui::test]
    fn a_player_in_the_overlay_moves_until_it_rests_then_asks_for_no_frames(cx: &mut gpui::TestAppContext) {
        let _app = hooks(cx);
        cx.update(crate::composer::bind_keys);
        let store = Store::from_fixtures(std::path::Path::new(crate::FIXTURES)).unwrap();
        let chat = store.chats.iter().find(|c| !c.messages.is_empty()).unwrap().id.clone();
        let main = cx.add_window(|window, cx| VectorApp::fixtures(store, None, window, cx));
        let app = main.update(cx, |_, _, cx| cx.entity()).unwrap();
        crate::overlay::set_app(app.downgrade());
        let over = cx.add_window(|_, cx| Overlay::new(crate::overlay::Game { label: "game".into(), ..Default::default() }, cx));
        let overlay = over.update(cx, |_, _, cx| cx.entity()).unwrap();
        let mut cx = gpui::VisualTestContext::from_window(over.into(), cx);
        cx.simulate_resize(gpui::size(px(360.), px(752.)));
        overlay.update_in(&mut cx, |o, window, cx| {
            o.set_host(Rc::new(Quits));
            o.set_open(true, window, cx);
            o.act(Act::Chat(chat), window, cx);
        });
        cx.run_until_parked();
        let mut idle = false;
        for _ in 0..200 {
            std::thread::sleep(std::time::Duration::from_millis(10));
            idle = cx.update(|window, cx| window.simulate_next_frame(cx)) == 0;
            cx.run_until_parked();
            if idle {
                break;
            }
        }
        assert!(idle, "the overlay came to rest");
        let media = app.read_with(&cx, |a, _| a.media.clone());
        media.borrow_mut().audio.settle("m", "a");
        overlay.update(&mut cx, |_, cx| cx.notify());
        cx.run_until_parked();
        for _ in 0..200 {
            cx.update(|window, cx| window.simulate_next_frame(cx));
            cx.run_until_parked();
        }
        assert!(media.borrow().audio.settled("a"));
        assert!(!media.borrow_mut().audio.tick_over());
    }

    #[gpui::test]
    fn opening_a_chat_in_vector_steps_the_game_aside_before_the_overlay_closes(cx: &mut gpui::TestAppContext) {
        #[derive(Default)]
        struct Heard(std::cell::RefCell<Vec<&'static str>>);
        struct Tells(Rc<Heard>);
        impl crate::overlay::Host for Tells {
            fn opened(&self, open: bool, _: &mut Window, _: &mut App) {
                self.0.0.borrow_mut().push(if open { "opened" } else { "closed" });
            }
            fn step_aside(&self) {
                self.0.0.borrow_mut().push("aside");
            }
        }
        let _app = hooks(cx);
        cx.update(crate::composer::bind_keys);
        let store = Store::from_fixtures(std::path::Path::new(crate::FIXTURES)).unwrap();
        let chat = store.chats[0].id.clone();
        let main = cx.add_window(|window, cx| VectorApp::fixtures(store, None, window, cx));
        let app = main.update(cx, |_, _, cx| cx.entity().downgrade()).unwrap();
        crate::overlay::set_app(app);
        let over = cx.add_window(|_, cx| Overlay::new(crate::overlay::Game { label: "game".into(), ..Default::default() }, cx));
        let overlay = over.update(cx, |_, _, cx| cx.entity()).unwrap();
        let mut cx = gpui::VisualTestContext::from_window(over.into(), cx);
        let heard = Rc::new(Heard::default());
        overlay.update_in(&mut cx, |o, window, cx| {
            o.set_host(Rc::new(Tells(heard.clone())));
            o.set_open(true, window, cx);
            o.act(Act::Close, window, cx);
            o.set_open(true, window, cx);
            o.act(Act::Chat(chat), window, cx);
            o.act(Act::OpenInVector, window, cx);
        });
        assert_eq!(*heard.0.borrow(), ["opened", "closed", "opened", "aside", "closed"]);
    }

    #[gpui::test]
    fn a_watched_screen_and_the_calls_controls_stay_inside_the_voice_panel(cx: &mut gpui::TestAppContext) {
        use crate::overlay::{Act, Overlay, Tab};
        let _app = hooks(cx);
        cx.update(crate::composer::bind_keys);
        let mut store = Store::from_fixtures(std::path::Path::new(crate::FIXTURES)).unwrap();
        let fixtures: serde_json::Value = serde_json::from_slice(&std::fs::read(crate::FIXTURES).unwrap()).unwrap();
        let demo = &fixtures["voice_demo"];
        store.fixture_voice = Some(serde_json::json!({ "present": demo["video"], "session": demo["session_video"] }));
        let main = cx.add_window(|window, cx| VectorApp::fixtures(store, None, window, cx));
        let app = main.update(cx, |_, _, cx| cx.entity().downgrade()).unwrap();
        crate::overlay::set_app(app);
        let over = cx.add_window(|_, cx| Overlay::new(crate::overlay::Game { label: "game".into(), ..Default::default() }, cx));
        let overlay = over.update(cx, |_, _, cx| cx.entity()).unwrap();
        let mut cx = gpui::VisualTestContext::from_window(over.into(), cx);
        overlay.update_in(&mut cx, |o, window, cx| {
            o.set_host(Rc::new(Quits));
            o.set_open(true, window, cx);
            o.act(Act::Tab(Tab::Voice), window, cx);
        });
        for (w, h) in [(2560., 1440.), (1920., 1080.), (1280., 720.), (800., 600.), (640., 430.), (560., 480.)] {
            cx.simulate_resize(gpui::size(px(w), px(h)));
            // The stage lays out to the height it measured on the frame before.
            for _ in 0..3 {
                overlay.update_in(&mut cx, |_, window, _| window.refresh());
                cx.run_until_parked();
            }
            let panel = cx.debug_bounds("overlay-panel").unwrap();
            let screen = cx.debug_bounds("voice-screen").expect("the share is shown");
            let controls = cx.debug_bounds("voice-controls").expect("the controls are shown");
            let quality = cx.debug_bounds("voice-quality").expect("stream quality is offered");
            for part in [screen, controls, quality] {
                assert!(part.top() >= panel.top() + px(40.) && part.bottom() <= panel.bottom(), "{w}x{h}: {part:?} leaves {panel:?}");
            }
            assert!(screen.size.height >= px(60.), "{w}x{h}: {screen:?} is too small to watch");
            assert!(screen.bottom() <= controls.top(), "{w}x{h}: the screen covers the controls");
        }
    }

    #[gpui::test]
    fn a_phones_attachment_takes_back_first_and_outlives_the_overlay_closing(cx: &mut gpui::TestAppContext) {
        let _app = hooks(cx);
        cx.update(crate::composer::bind_keys);
        let store = Store::from_fixtures(std::path::Path::new(crate::FIXTURES)).unwrap();
        let [chat, other] = [0, 1].map(|i| store.chats[i].id.clone());
        let main = cx.add_window(|window, cx| VectorApp::fixtures(store, None, window, cx));
        let app = main.update(cx, |_, _, cx| cx.entity()).unwrap();
        crate::overlay::set_app(app.downgrade());
        let over = cx.add_window(|_, cx| Overlay::new(crate::overlay::Game { label: "game".into(), ..Default::default() }, cx));
        let overlay = over.update(cx, |_, _, cx| cx.entity()).unwrap();
        let mut cx = gpui::VisualTestContext::from_window(over.into(), cx);
        let file = std::env::temp_dir().join(format!("vector-attach-{}.png", std::process::id()));
        image::RgbaImage::from_pixel(40, 40, image::Rgba([1, 2, 3, 255])).save(&file).unwrap();
        overlay.update_in(&mut cx, |o, window, cx| {
            o.set_host(Rc::new(Quits));
            o.chat = Some(chat.clone());
            o.set_open(true, window, cx);
            assert!(!o.has_draft(cx));
            o.stage_file(file.clone(), window, cx);
            let id = o.compose.staged[0].id;
            o.open_staged(id, window, cx);
        });
        cx.run_until_parked();
        overlay.update_in(&mut cx, |o, window, cx| o.back(window, cx));
        cx.run_until_parked();
        assert!(overlay.read_with(&cx, |o, _| o.is_open() && o.compose.preview.is_none() && o.compose.staged.len() == 1));
        overlay.update_in(&mut cx, |o, window, cx| o.back(window, cx));
        cx.run_until_parked();
        assert!(!overlay.read_with(&cx, |o, _| o.is_open()));

        app.update(&mut cx, |a, cx| {
            a.mobile_overlay = Some(("game".into(), overlay.clone()));
            a.rest_overlay(cx);
            assert!(a.mobile_overlay.is_none());
            assert_eq!(a.woken_overlay("game"), Some(overlay.clone()));
            a.mobile_overlay = Some(("game".into(), overlay.clone()));
            a.rest_overlay(cx);
            assert!(a.woken_overlay("another").is_none());
        });

        // Opened from another chat's notice: the draft stays with its own chat.
        let notice = crate::overlay::Toast {
            key: crate::overlay::toast_key(),
            npub: None,
            title: "B".into(),
            body: "hi".into(),
            chat: Some(other.clone()),
            msg: None,
            direct: true,
            kind: crate::overlay::ToastKind::Message,
            at: web_time::Instant::now(),
            file: None,
        };
        overlay.update_in(&mut cx, |o, window, cx| {
            o.composer.update(cx, |i, cx| i.set_text("for A", cx));
            o.push_toast(notice, cx);
            o.set_open(true, window, cx);
        });
        cx.run_until_parked();
        overlay.update_in(&mut cx, |o, window, cx| {
            assert_eq!(o.chat.as_ref(), Some(&other));
            assert!(o.compose.staged.is_empty() && o.composer.read(cx).text().is_empty() && o.has_draft(cx));
            o.act(Act::Chat(chat.clone()), window, cx);
            assert_eq!((o.compose.staged.len(), o.composer.read(cx).text().as_ref()), (1, "for A"));
            o.act(Act::Quit, window, cx);
            assert!(!o.has_draft(cx) && !o.is_open());
        });
        let _ = std::fs::remove_file(file);
    }

    #[gpui::test]
    fn an_overlay_hears_of_other_chats_while_a_phones_chat_covers_the_list(cx: &mut gpui::TestAppContext) {
        let _app = hooks(cx);
        cx.update(crate::composer::bind_keys);
        let store = Store::from_fixtures(std::path::Path::new(crate::FIXTURES)).unwrap();
        let quiet = |ch: &&vector_core::chat::SerializableChat| ch.messages.iter().all(|m| m.attachments.is_empty() && m.preview_metadata.is_none());
        let open = store.chats.iter().find(quiet).unwrap().id.clone();
        let other = store.chats.iter().find(|ch| ch.id != open).unwrap().id.clone();
        let main = cx.add_window(|window, cx| VectorApp::fixtures(store, Some(open), window, cx));
        let app = main.update(cx, |_, _, cx| cx.entity()).unwrap();
        crate::overlay::set_app(app.downgrade());
        let mut cx = gpui::VisualTestContext::from_window(main.into(), cx);
        cx.simulate_resize(gpui::size(px(360.), px(752.)));
        cx.run_until_parked();
        assert!(app.read_with(&cx, |a, _| a.list_covered()));

        let overlay = cx.new(|cx| Overlay::new(crate::overlay::Game { label: "game".into(), ..Default::default() }, cx));
        let heard = Rc::new(std::cell::Cell::new(0));
        let count = heard.clone();
        let _watch = cx.update(|_, cx| cx.observe(&overlay, move |_, _| count.set(count.get() + 1)));
        app.update(&mut cx, |a, cx| a.notify_list_rows([other.as_str()], cx));
        cx.run_until_parked();
        assert_eq!(heard.get(), 1);
        // One made by the overlay itself, while it is being updated.
        overlay.update(&mut cx, |_, cx| app.update(cx, |a, cx| a.notify_side(cx)));
        cx.run_until_parked();
        assert_eq!(heard.get(), 2);
    }

    #[test]
    fn a_senders_picture_reaches_the_edge_tab_in_any_format() {
        crate::jxldec::register();
        let mut png = std::io::Cursor::new(Vec::new());
        image::RgbaImage::from_pixel(400, 400, image::Rgba([255, 128, 0, 255])).write_to(&mut png, image::ImageFormat::Png).unwrap();
        let face = crate::miniapp::Face::of(png.get_ref()).unwrap();
        assert_eq!((face.width, face.argb.len()), (160, 160 * 160));
        assert_eq!(face.argb[0] as u32, 0xffff8000);
        let jxl = crate::miniapp::Face::of(include_bytes!("testdata/stripe.jxl")).unwrap();
        assert_eq!(jxl.argb.len() as i32 % jxl.width, 0);
    }

    /// A phone's overlay: a scroll moves its rows' last drawing, and nothing wide and soft is shaded.
    #[gpui::test]
    fn a_phones_overlay_scrolls_by_replaying_rows_and_casts_no_wide_shadows(cx: &mut gpui::TestAppContext) {
        struct Alone;
        impl crate::overlay::Host for Alone {
            fn opened(&self, _: bool, _: &mut Window, _: &mut App) {}
            fn quits(&self) -> bool {
                true
            }
            fn alone(&self) -> bool {
                true
            }
        }
        // Held as the phone holds it: a child of the window's root, so its scrolls are its own.
        struct Held(gpui::Entity<Overlay>);
        impl Render for Held {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().size_full().child(self.0.clone())
            }
        }
        let _app = hooks(cx);
        crate::overlay::FORCE_PHONE.set(true);
        cx.update(crate::composer::bind_keys);
        let store = Store::from_fixtures(std::path::Path::new(crate::FIXTURES)).unwrap();
        let chat = store.chats.iter().max_by_key(|c| c.messages.len()).unwrap().id.clone();
        let main = cx.add_window(|window, cx| VectorApp::fixtures(store, None, window, cx));
        let app = main.update(cx, |_, _, cx| cx.entity().downgrade()).unwrap();
        crate::overlay::set_app(app);
        let over = cx.add_window(|_, cx| Held(cx.new(|cx| Overlay::new(crate::overlay::Game { label: "game".into(), ..Default::default() }, cx))));
        let overlay = over.update(cx, |h, _, _| h.0.clone()).unwrap();
        let mut cx = gpui::VisualTestContext::from_window(over.into(), cx);
        cx.simulate_resize(gpui::size(px(360.), px(752.)));
        overlay.update_in(&mut cx, |o, window, cx| {
            o.set_host(Rc::new(Alone));
            o.tab = crate::overlay::Tab::Chats;
            o.chat = Some(chat);
            o.set_open(true, window, cx);
        });
        // The entrance runs on the wall clock.
        std::thread::sleep(std::time::Duration::from_millis(800));
        for _ in 0..3 {
            overlay.update(&mut cx, |_, cx| cx.notify());
            cx.run_until_parked();
        }
        gpui::draw_stats::keyed_take();
        for _ in 0..10 {
            cx.simulate_event(gpui::ScrollEvent {
                position: gpui::point(px(180.), px(400.)),
                delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(17.))),
                ..Default::default()
            });
            cx.run_until_parked();
        }
        let (built, replayed) = gpui::draw_stats::keyed_take();
        // Not all: media and avatars with no files in the fixtures keep their rows drawing afresh.
        assert!(replayed >= 10, "rows built {built}, replayed {replayed}");
        let shaded = cx.update(|window, _| {
            let size = window.viewport_size().map(|p| p.scale(window.scale_factor()));
            window.rendered_scene().fill(size)[1]
        });
        assert!(shaded < 0.2, "shadows cover {shaded} windows");
        crate::overlay::FORCE_PHONE.set(false);
    }

    #[gpui::test]
    fn a_parked_game_takes_its_own_row_and_a_shorter_one_on_a_phones_side(cx: &mut gpui::TestAppContext) {
        let _app = hooks(cx);
        cx.update(crate::composer::bind_keys);
        let store = Store::from_fixtures(std::path::Path::new(crate::FIXTURES)).unwrap();
        let window = cx.add_window(|window, cx| VectorApp::fixtures(store, None, window, cx));
        let app = window.update(cx, |_, _, cx| cx.entity()).unwrap();
        let mut cx = gpui::VisualTestContext::from_window(window.into(), cx);
        cx.simulate_resize(gpui::size(px(360.), px(752.)));
        cx.run_until_parked();
        assert!(cx.debug_bounds("now-playing").is_none());

        let game = crate::overlay::Game { label: "game".into(), name: "Cold War".into(), ..Default::default() };
        app.update(&mut cx, |a, cx| {
            a.park(game, 72);
            cx.notify();
        });
        cx.run_until_parked();
        let tall = cx.debug_bounds("now-playing").unwrap();
        assert_eq!(tall.size, gpui::size(px(344.), px(52.)));
        assert!(app.read_with(&cx, |a, _| a.covers_game()));

        cx.simulate_resize(gpui::size(px(752.), px(336.)));
        cx.run_until_parked();
        let short = cx.debug_bounds("now-playing").unwrap();
        assert_eq!(short.size, gpui::size(px(736.), px(38.)));

        let close = cx.debug_bounds("now-playing-close").unwrap();
        cx.simulate_click(close.center(), gpui::Modifiers::default());
        cx.run_until_parked();
        assert!(cx.debug_bounds("now-playing").is_none());
        assert!(!app.read_with(&cx, |a, _| a.covers_game()));
    }

    #[test]
    fn a_dissolved_community_never_lights_the_chats_tab() {
        let mut store = Store::from_fixtures(std::path::Path::new(crate::FIXTURES)).unwrap();
        let (ci, ch) = store
            .communities
            .iter()
            .enumerate()
            .find_map(|(i, c)| c.listed_channels().find(|ch| store.chat(&ch.channel_id).is_some()).map(|ch| (i, ch.channel_id.clone())))
            .unwrap();
        store.unread = Some(std::collections::HashMap::from([(ch, 1)]));
        assert!(any_unread(&store));
        store.communities.edit()[ci].dissolved = true;
        assert!(!any_unread(&store));
    }

    fn with_forum() -> (Store, String) {
        let mut json: serde_json::Value = serde_json::from_slice(&std::fs::read(crate::FIXTURES).unwrap()).unwrap();
        let demo = json["forum_demo"].take();
        let chat = demo["chat"]["id"].as_str().unwrap().to_string();
        json["chats"].as_array_mut().unwrap().push(demo["chat"].clone());
        let community = json["communities"].as_array_mut().unwrap().iter_mut().find(|c| c["community_id"] == demo["community"]).unwrap();
        community["channels"].as_array_mut().unwrap().push(demo["channel"].clone());
        let root = std::path::Path::new(crate::FIXTURES).parent().unwrap();
        (Store::from_fixture_json(&serde_json::to_vec(&json).unwrap(), root).unwrap(), chat)
    }

    #[gpui::test]
    fn a_forum_over_a_game_is_read_post_by_post_and_takes_no_loose_words(cx: &mut gpui::TestAppContext) {
        use crate::backend::community::Thread;
        let _app = hooks(cx);
        cx.update(crate::composer::bind_keys);
        let (store, chat) = with_forum();
        let main = cx.add_window(|window, cx| VectorApp::fixtures(store, None, window, cx));
        let app = main.update(cx, |_, _, cx| cx.entity().downgrade()).unwrap();
        crate::overlay::set_app(app);
        let over = cx.add_window(|_, cx| Overlay::new(crate::overlay::Game { label: "game".into(), ..Default::default() }, cx));
        let overlay = over.update(cx, |_, _, cx| cx.entity()).unwrap();
        let mut cx = gpui::VisualTestContext::from_window(over.into(), cx);
        cx.simulate_resize(gpui::size(px(1280.), px(800.)));
        overlay.update_in(&mut cx, |o, window, cx| {
            o.set_open(true, window, cx);
            o.act(Act::Chat(chat.clone()), window, cx);
        });
        cx.run_until_parked();

        // The feed: words typed at it go nowhere.
        assert!(overlay.update_in(&mut cx, |o, _, cx| o.thread_for_send(cx)).is_err());
        let post = cx.read(|cx| {
            let a = crate::overlay::app().and_then(|a| a.upgrade()).unwrap();
            a.read(cx).forum.feeds[&chat].posts.iter().max_by_key(|p| p.comments).unwrap().id.clone()
        });

        overlay.update_in(&mut cx, |o, window, cx| o.act(Act::Forum(crate::forum::Act::Open(post.clone())), window, cx));
        cx.run_until_parked();
        let (first, rows, send) = overlay.update_in(&mut cx, |o, _, cx| (o.chat_ids.first().cloned(), o.chat_ids.len(), o.thread_for_send(cx)));
        assert_eq!(first.as_deref(), Some(post.as_str()), "a post's page leads with the post");
        assert!(rows > 2, "and its comments follow");
        assert_eq!(send, Ok(Some(Thread::Comment { post: post.clone() })));

        // Esc steps back to the feed before it closes the overlay.
        overlay.update_in(&mut cx, |o, window, cx| o.act(Act::Close, window, cx));
        cx.run_until_parked();
        assert!(overlay.read_with(&cx, |o, _| o.is_open() && o.posts.post.is_none()));

        overlay.update_in(&mut cx, |o, window, cx| o.act(Act::Forum(crate::forum::Act::NewPost), window, cx));
        cx.run_until_parked();
        assert!(overlay.update_in(&mut cx, |o, _, cx| o.thread_for_send(cx)).is_err(), "a post needs a title");
        overlay.update_in(&mut cx, |o, _, cx| {
            let title = o.posts.compose.as_ref().unwrap().title.clone();
            title.update(cx, |t, cx| t.set_text("Best map?", cx));
            o.posts.compose.as_mut().unwrap().tags.clear();
        });
        let send = overlay.update_in(&mut cx, |o, _, cx| {
            let tag = o.chat.as_ref().and_then(|c| crate::overlay::app().and_then(|a| a.upgrade())?.read(cx).overlay_channel(c)).and_then(|c| c.forum.tags.iter().find(|t| !t.moderated).map(|t| t.id.clone()));
            o.posts.compose.as_mut().unwrap().tags.extend(tag);
            o.thread_for_send(cx)
        });
        assert!(matches!(send, Ok(Some(Thread::Post { ref title, .. })) if title == "Best map?"), "{send:?}");
    }
}
