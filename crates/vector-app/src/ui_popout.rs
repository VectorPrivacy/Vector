//! The floating player on the app: what leaves a chat playing, and the box itself.

use crate::kit::Tipped as _;
use std::rc::Rc;

use gpui::{AnyElement, Bounds, Context, CursorStyle, HitboxBehavior, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ObjectFit, Pixels, SharedString, Window, canvas, div, prelude::*, px, svg};
use crate::pic::img;

use crate::popout::{Act, Corner, Item, Kind};
use crate::t;
use crate::theme::*;
use super::VectorApp;

/// The shell's radius inside its border: the content mask is square, so what meets the top corners rounds itself.
const INNER: f32 = 13.;
const TITLE: u32 = 0xebebeb;

type On = Rc<dyn Fn(Act, &mut Window, &mut gpui::App)>;

impl VectorApp {
    fn win(window: &Window) -> (f32, f32) {
        let s = window.viewport_size();
        (f32::from(s.width), f32::from(s.height))
    }

    /// The open chat is now `open`: leaving the last one, for another or for none, floats its media.
    pub(crate) fn follow_open(&mut self, open: Option<&SharedString>, window: &Window) {
        if self.media_chat.as_ref() == open {
            return;
        }
        let prev = std::mem::replace(&mut self.media_chat, open.cloned());
        self.leave_media(prev.as_deref(), open.map_or("", |o| o.as_ref()), window);
    }

    /// Leaving `prev` for `next`: what plays floats (or stops, with the player off), and coming
    /// back to where the floating media came from takes it back into its row.
    fn leave_media(&mut self, prev: Option<&str>, next: &str, window: &Window) {
        // A video taken back into its row plays on there.
        let back = match &self.popout.item {
            Some(i) if i.chat == next => self.popout.close().filter(|i| i.kind == Kind::Video).map(|i| i.att),
            _ => None,
        };
        let Some(prev) = prev.map(String::from) else { return };
        let mut media = self.media.borrow_mut();
        let audio = media.audio.playing().map(String::from);
        // A clip in a window of its own plays on there.
        let video = media.videos.playing().filter(|v| !media.videos.popped(v)).map(String::from);
        let held = self.popout.item.as_ref().map(|i| i.att.clone());
        if self.popout.enabled {
            let in_prev = |att: &str| -> Option<String> {
                let store = self.store.borrow();
                let messages = &store.chat(&prev)?.messages;
                // A link's video is no attachment: the message it was played from holds it.
                if att.starts_with("embed:") {
                    let msg = media.embed_clip_msgs.get(att)?;
                    return messages.iter().any(|m| &m.id == msg).then(|| msg.clone());
                }
                if crate::soundcloud::is_remote(att) {
                    let msg = media.sc_msgs.get(att)?;
                    return messages.iter().any(|m| &m.id == msg).then(|| msg.clone());
                }
                messages.iter().find(|m| m.attachments.iter().any(|a| a.id == att)).map(|m| m.id.clone())
            };
            let music = audio.as_deref().filter(|a| held.as_deref() != Some(*a)).and_then(|a| {
                in_prev(a).map(|msg| Item { kind: Kind::Audio, att: a.to_string(), msg, chat: prev.clone() })
            });
            let floating_music = held.is_some() && audio.is_some() && audio == held;
            let clip = video
                .as_deref()
                .filter(|_| music.is_none() && !floating_music)
                .and_then(|v| in_prev(v).map(|msg| Item { kind: Kind::Video, att: v.to_string(), msg, chat: prev.clone() }));
            let web = media
                .inline
                .as_ref()
                .filter(|i| music.is_none() && !floating_music && i.chat == prev && held.as_deref() != Some(i.att.as_str()))
                .map(|i| Item { kind: Kind::Web, att: i.att.clone(), msg: i.msg.clone(), chat: prev.clone() });
            let web = web.filter(|_| clip.is_none());
            let stops = media.inline.as_ref().is_some_and(|i| i.chat == prev) && web.is_none() && held.as_deref() != media.inline.as_ref().map(|i| i.att.as_str());
            if stops {
                media.inline = None;
                crate::miniapp::inline_close();
            }
            if let Some(item) = music.or(clip).or(web) {
                if let Some(old) = self.popout.item.as_ref()
                    && old.kind == Kind::Audio
                    && old.att != item.att
                {
                    media.audio.pause(&old.att);
                }
                self.popout.open(item, Self::win(window));
            }
        } else {
            if let Some(a) = audio {
                media.audio.pause(&a);
            }
            if media.inline.as_ref().is_some_and(|i| i.chat == prev) {
                media.inline = None;
                crate::miniapp::inline_close();
            }
        }
        let keep = self.popout.item.as_ref().filter(|i| i.kind == Kind::Video).map(|i| i.att.clone()).or(back);
        media.videos.stop_except(keep.as_deref());
    }

    /// A clip into a window of its own, or its window to the front.
    /// `back`: another window the clip was asked for from, as [`crate::mediawin::Back`] says.
    pub(crate) fn pop_clip(&mut self, att: String, input: Option<crate::audio::AudioInputSpec>, back: Option<crate::mediawin::Back>, window: &mut Window, cx: &mut Context<Self>) {
        if crate::mediawin::front_clip(&att, cx) {
            return;
        }
        let Some(natural) = self.media.borrow().videos.clip(&att).and_then(|c| c.info.as_ref().map(|i| (i.w, i.h))) else { return };
        if self.popout.item.as_ref().is_some_and(|i| i.att == att) {
            self.popout.close();
        }
        self.media.borrow_mut().videos.pop(&att);
        let (media, me) = (self.media.clone(), cx.weak_entity());
        if !crate::mediawin::open_clip(att.clone(), input.clone(), natural, media, me, back, window, cx) {
            self.media.borrow_mut().videos.unpop(&att);
        }
        crate::pane::notify(&self.panes.timeline, cx);
        cx.notify();
    }

    /// A clip in its own window started or stopped: the floating player and rows follow.
    pub(crate) fn clip_window_played(&mut self, prev: Option<String>, att: &str, cx: &mut Context<Self>) {
        self.yield_popout(Kind::Video, att);
        if let Some(prev) = prev.filter(|p| p != att)
            && self.media.borrow().videos.popped(&prev)
        {
            crate::mediawin::refresh_clip(&prev, cx);
        }
        crate::pane::notify(&self.panes.timeline, cx);
        cx.notify();
    }

    /// A clip's window closed: its row draws it again.
    pub(crate) fn clip_window_closed(&mut self, cx: &mut Context<Self>) {
        crate::pane::notify(&self.panes.timeline, cx);
        cx.notify();
    }

    /// Media starting in the open chat takes the floating player's place when it is the same kind.
    pub(crate) fn yield_popout(&mut self, kind: Kind, att: &str) {
        let Some(i) = self.popout.item.as_ref() else { return };
        if i.kind != kind || i.att == att {
            return;
        }
        if let Some(i) = self.popout.close() {
            let mut media = self.media.borrow_mut();
            match i.kind {
                Kind::Audio => media.audio.pause(&i.att),
                Kind::Video => media.videos.stop(&i.att),
                Kind::Web => {
                    media.inline = None;
                    crate::miniapp::inline_close();
                }
            }
        }
    }

    /// The inline video's player is gone: its card shows the link again.
    pub(crate) fn inline_gone(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.inline_fullscreen(false, window, cx);
        self.media.borrow_mut().inline = None;
        if self.popout.item.as_ref().is_some_and(|i| i.kind == Kind::Web) {
            self.popout.close();
        }
        crate::pane::notify(&self.panes.timeline, cx);
        cx.notify();
    }

    /// The inline video's page entered or left fullscreen: it fills the window, which goes fullscreen with it.
    pub(crate) fn inline_fullscreen(&mut self, on: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.inline_full == on {
            return;
        }
        self.inline_full = on;
        if window.is_fullscreen() != on {
            window.toggle_fullscreen();
        }
        cx.notify();
    }

    /// The inline video's card draws it only while the floating player doesn't.
    fn sync_inline_float(&mut self, cx: &mut Context<Self>) {
        let floating = self.popout.item.as_ref().is_some_and(|i| i.kind == Kind::Web);
        let mut media = self.media.borrow_mut();
        let Some(i) = media.inline.as_mut() else { return };
        if i.floating != floating {
            i.floating = floating;
            drop(media);
            crate::pane::notify(&self.panes.timeline, cx);
        }
    }

    pub(crate) fn on_popout(&mut self, act: Act, window: &mut Window, cx: &mut Context<Self>) {
        let Some(item) = self.popout.item.clone() else { return };
        let aspect = self.media.borrow().videos.clip(&item.att).map_or(16. / 9., |c| c.aspect());
        match act {
            Act::Toggle => match item.kind {
                Kind::Audio => self.audio_act(item.msg, item.att, crate::audio::Act::Toggle, cx),
                Kind::Video => self.video_act(item.msg, item.att, crate::video::Act::Toggle, cx),
                Kind::Web => {}
            },
            Act::Seek(f, done) => {
                self.popout.scrub = (!done).then_some(f);
                match item.kind {
                    Kind::Audio => self.audio_act(item.msg, item.att, crate::audio::Act::Seek(f, done), cx),
                    Kind::Video => self.video_act(item.msg, item.att, crate::video::Act::Seek(f, done), cx),
                    Kind::Web => {}
                }
            }
            Act::Songs => self.popout.tracks_open = !self.popout.tracks_open,
            Act::Art => self.view_art(&item.att, window, cx),
            Act::Lyrics => self.audio_act(item.msg, item.att, crate::audio::Act::Lyrics, cx),
            Act::Transcribe => self.audio_act(item.msg, item.att, crate::audio::Act::Transcribe, cx),
            Act::Line(l) => self.audio_act(item.msg, item.att, crate::audio::Act::Line(l), cx),
            Act::SeekTo(ms) => self.audio_act(item.msg, item.att, crate::audio::Act::SeekTo(ms), cx),
            Act::Translate(a) => self.voice_translate_act(&item.att, a, cx),
            Act::Track(i) => {
                self.audio_act(item.msg, item.att, crate::audio::Act::Album(crate::audio::AlbumAct::Track(i)), cx)
            }
            Act::Prev | Act::Next => {
                let step = if matches!(act, Act::Prev) { crate::audio::AlbumAct::Prev } else { crate::audio::AlbumAct::Next };
                self.audio_act(item.msg, item.att, crate::audio::Act::Album(step), cx);
            }
            Act::Video(crate::video::Act::Toggle | crate::video::Act::Tap | crate::video::Act::SideTap(..)) if self.popout.swallow() => {}
            Act::Video(a) => self.video_act(item.msg, item.att, a, cx),
            Act::Close => {
                self.popout.close();
                let mut media = self.media.borrow_mut();
                match item.kind {
                    Kind::Audio => media.audio.pause(&item.att),
                    Kind::Video => media.videos.stop(&item.att),
                    Kind::Web => {
                        media.inline = None;
                        crate::miniapp::inline_close();
                    }
                }
            }
            Act::ShowInChat => {
                // Whatever is drawn in the chat's place gives way to it.
                self.leave_panes(cx);
                self.open_chat(SharedString::from(item.chat.clone()), window, cx);
                self.jump_to_message(item.msg, cx);
            }
            Act::SoundOnly => {
                self.popout.toggle_sound();
                let w = self.popout.width(Self::win(window), aspect);
                let h = self.popout.height(w, aspect);
                self.popout.clamp(Self::win(window), (w, h));
            }
            a => {
                let a = if gpui::layout_rtl() { a.mirrored(Self::win(window).0) } else { a };
                if !self.popout.gesture(&a, Self::win(window), aspect) && !matches!(a, Act::Press(..) | Act::Release) {
                    return;
                }
            }
        }
        cx.notify();
    }

    /// `.media-popout`: anchored by its bottom-right corner.
    pub(crate) fn popout_view(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.sync_inline_float(cx);
        let item = self.popout.item.clone()?;
        let win = Self::win(window);
        {
            let mut m = self.media.borrow_mut();
            if let Some(sh) = m.audio.transcripts.get(&item.att).map(|t| t.pop.scroll.clone()) {
                let b = sh.bounds();
                let by = |d: f32| crate::transcript::Follow::scroll_by(&sh, d);
                if m.audio.follow(true, Some(&item.att), f32::from(b.top()), f32::from(b.bottom()), by) {
                    window.request_slide_frame();
                }
            }
        }
        let media = self.media.borrow();
        // A clip that played to its end leaves on its own.
        if item.kind == Kind::Video
            && let Some(c) = media.videos.clip(&item.att)
            && !c.playing
            && !c.loading
            && c.duration() > 0
            && c.position() >= c.duration()
        {
            drop(media);
            self.popout.close();
            return None;
        }
        let clip = media.videos.clip(&item.att);
        let aspect = clip.map_or(16. / 9., |c| c.aspect());
        self.popout.grew(win);
        let width = self.popout.width(win, aspect);
        let height = self.popout.height(width, aspect);
        let (w0, h0) = (width, height);
        self.popout.clamp(win, (w0, h0));
        let sound_only = self.popout.sound_only();
        let picture = item.kind == Kind::Web || (item.kind == Kind::Video && !sound_only);
        let this = cx.entity().downgrade();
        let on: On = Rc::new(move |a, w, cx| {
            this.update(cx, |app, cx| app.on_popout(a, w, cx)).ok();
        });

        let store = self.store.borrow();
        let msg = store.chat(&item.chat).and_then(|c| c.messages.iter().find(|m| m.id == item.msg));
        let att = msg.and_then(|m| m.attachments.iter().find(|a| a.id == item.att));
        let voice = item.kind == Kind::Audio && att.is_some_and(|a| a.name.is_empty());
        let transcribable = crate::backend::transcribe::AVAILABLE && voice && att.is_some_and(|a| crate::transcript::supported(a, true, false));
        let chat_name = match store.community_of(&item.chat) {
            Some(c) => {
                let ch = c.channel(&item.chat).map(|ch| ch.name.clone()).unwrap_or_default();
                t::popout_place(&*ch, &*c.name).to_string()
            }
            None => store.name(&item.chat),
        };
        let tags = media.audio.tags(&item.att).cloned();
        let who = msg.map(|m| {
            if m.mine { store.my_npub.clone() } else { m.npub.clone().unwrap_or_else(|| item.chat.clone()) }
        });
        let player = media.audio.player(&item.att).filter(|_| item.kind == Kind::Audio);
        let album = player.and_then(|p| p.album.as_ref()).filter(|a| a.tracks.len() > 1);
        let (title, sub) = if let Some(a) = album {
            let i = a.track.max(0) as usize;
            let name = crate::audio::split_title(&a.tracks[i].title).0;
            let from = tags
                .as_ref()
                .and_then(|t| t.album.as_deref().map(|al| crate::audio::split_title(al).0).or_else(|| t.artist.clone()));
            let sub = [Some(t::popout_track(i + 1, a.tracks.len()).to_string()), from].into_iter().flatten().collect::<Vec<_>>().join(" \u{b7} ");
            (name, sub)
        } else if voice {
            let name = who.as_deref().map(|w| store.chat_name(w, &item.chat)).unwrap_or_default();
            let sub = if chat_name != name { chat_name.clone() } else { t::popout_voice_message().into() };
            (name, sub)
        } else if item.kind == Kind::Web {
            let name = media.inline.as_ref().map(|i| i.title.clone()).filter(|t| !t.is_empty()).unwrap_or_else(|| t::popout_video().into());
            (name, chat_name.clone())
        } else if let Some(artist) = tags.as_ref().and_then(|t| t.artist.clone()) {
            (tags.as_ref().and_then(|t| t.title.clone()).unwrap_or_else(|| att.map_or(String::new(), |a| a.name.clone())), artist)
        } else {
            let fallback = if item.kind == Kind::Video { t::popout_video() } else { t::popout_audio() };
            let name = tags
                .as_ref()
                .and_then(|t| t.title.clone())
                .or_else(|| att.map(|a| a.name.clone()).filter(|n| !n.is_empty()))
                .unwrap_or_else(|| fallback.into());
            (name, chat_name.clone())
        };
        let accent = tags.as_ref().and_then(|t| t.accent).unwrap_or(c(PRIMARY));
        let glow = if item.kind == Kind::Audio { crate::audio::glows(tags.as_deref(), 0.) } else { Vec::new() };

        let thumb: AnyElement = match item.kind {
            Kind::Web => div().size(px(44.)).into_any_element(),
            Kind::Video => div()
                .size(px(44.))
                .rounded(px(8.))
                .overflow_hidden()
                .bg(c(0x262626))
                .children(clip.and_then(|c| c.picture()).map(|p| img(p).size_full().object_fit(ObjectFit::Cover)))
                .into_any_element(),
            Kind::Audio if voice => match who.as_deref() {
                Some(w) => crate::ui::avatar(&store, w, 44.),
                None => div().size(px(44.)).into_any_element(),
            },
            Kind::Audio => match tags.as_ref().and_then(|t| t.cover.clone()) {
                Some(art) => div()
                    .id("popout-art")
                    .size(px(44.))
                    .rounded(px(8.))
                    .overflow_hidden()
                    .cursor(CursorStyle::PointingHand)
                    .on_click({
                        let on = on.clone();
                        move |_, w, cx| {
                            cx.stop_propagation();
                            on(Act::Art, w, cx)
                        }
                    })
                    .child(img(art).size_full().object_fit(ObjectFit::Cover))
                    .into_any_element(),
                None => div()
                    .size(px(44.))
                    .rounded(px(8.))
                    .bg(c(0x262626))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(svg().path("icons/volume-max.svg").size(px(22.)).text_color(white_a(0.7)))
                    .into_any_element(),
            },
        };
        drop(store);

        let compact = width < 340.;
        let lyrics_open = media.audio.sheets.get(&item.att).is_some_and(|s| s.open);
        let has_lyrics = tags.as_ref().is_some_and(|t| t.lyrics.is_some());
        let transcript = media.audio.transcripts.get(&item.att);
        let face = crate::transcript::face(transcript, 22., 20., accent, "popout-transcribe".into());
        let action = |key: &'static str, icon: &'static str, tip: SharedString, act: Act, lit: bool| {
            let on = on.clone();
            div()
                .id(key)
                .tip(tip)
                .size(px(32.))
                .flex_none()
                .rounded(px(8.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|s| s.bg(white_a(0.07)))
                .on_click(move |_, w, cx| {
                    cx.stop_propagation();
                    on(act.clone(), w, cx)
                })
                .child(svg().path(icon).size(px(20.)).text_color(if lit { accent } else { white_a(0.7) }))
        };
        let transcribe = {
            let on = on.clone();
            div()
                .id("popout-transcribe")
                .group("popout-transcribe")
                .tip(crate::transcript::tip(transcript))
                .size(px(32.))
                .flex_none()
                .rounded(px(8.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|s| s.bg(white_a(0.07)))
                .on_click(move |_, w, cx| {
                    cx.stop_propagation();
                    on(Act::Transcribe, w, cx)
                })
                .child(face)
        };
        let is_album_now = album.is_some();
        let actions = div()
            .flex()
            .gap(px(4.))
            .flex_none()
            .when(is_album_now && !compact, |d| {
                d.child(action("popout-songs", "icons/list-music.svg", if self.popout.tracks_open { t::popout_songs_hide() } else { t::popout_songs() }, Act::Songs, self.popout.tracks_open))
            })
            .when(has_lyrics && !compact, |d| d.child(action("popout-lyrics", "icons/align-left.svg", if lyrics_open { t::audio_lyrics_hide() } else { t::audio_lyrics() }, Act::Lyrics, lyrics_open)))
            .when(transcribable, |d| d.child(transcribe))
            .when(item.kind == Kind::Video, |d| {
                d.child(action(
                    "popout-sound",
                    if sound_only { "icons/video.svg" } else { "icons/volume-max.svg" },
                    if sound_only { t::popout_show_video() } else { t::popout_sound_only() },
                    Act::SoundOnly,
                    false,
                ))
            })
            .child(action("popout-chat", "icons/chat-bubble.svg", t::popout_show_in_chat(), Act::ShowInChat, false))
            .child(action("popout-close", "icons/x.svg", t::popout_close(), Act::Close, false));
        let words = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(
                div()
                    .id("popout-title")
                    .tip(title.clone())
                    .text_size(px(14.72))
                    .line_height(px(18.4))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(white_a(0.92))
                    .truncate()
                    .child(title),
            )
            .child(div().text_size(px(12.48)).line_height(px(15.6)).text_color(white_a(0.55)).truncate().child(sub));

        let (playing, loading, pos, duration, bars) = match item.kind {
            Kind::Audio => {
                let p = media.audio.player(&item.att);
                (
                    p.is_some_and(|p| p.playing),
                    p.is_some_and(|p| p.loading),
                    p.map_or(0, |p| p.position()),
                    p.map_or(0, |p| p.duration).max(media.audio.duration(&item.att)),
                    p.map(|p| p.display().to_vec()).unwrap_or_default(),
                )
            }
            Kind::Web => (true, false, 0, 0, Vec::new()),
            Kind::Video => (
                clip.is_some_and(|c| c.playing),
                clip.is_some_and(|c| c.spinner() > 0.),
                clip.map_or(0, |c| c.position()),
                clip.map_or(0, |c| c.duration()),
                Vec::new(),
            ),
        };
        let (start, end) = album.map_or((0, duration), |a| a.now(duration));
        let span = end.saturating_sub(start);
        let pos = match self.popout.scrub {
            Some(f) if span > 0 => start + (f * span as f32) as u64,
            _ => pos,
        };
        let into = pos.saturating_sub(start).min(span.max(pos.saturating_sub(start)));
        let frac = if span > 0 { (into as f32 / span as f32).clamp(0., 1.) } else { 0. };
        let is_album = album.is_some();
        let scrubbing = self.popout.scrub.is_some();

        let mut panels: Vec<AnyElement> = Vec::new();
        if let Some(a) = album.filter(|_| self.popout.tracks_open && !compact) {
            let rows = a.tracks.iter().enumerate().map(|(i, t)| {
                let on = on.clone();
                let (main, note) = crate::audio::split_title(&t.title);
                let len = t.end.unwrap_or(duration).saturating_sub(t.start);
                let cur = i as isize == a.track;
                div()
                    .id(SharedString::from(format!("popout-track-{i}")))
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .px(px(4.))
                    .py(px(6.))
                    .rounded(px(8.))
                    .text_size(px(13.12))
                    .line_height(px(18.37))
                    .text_color(if cur { accent } else { white_a(0.92) })
                    .when(cur, |d| d.font_weight(gpui::FontWeight::SEMIBOLD))
                    .cursor_pointer()
                    .hover(|s| s.bg(white_a(0.05)))
                    .on_click(move |_, w, cx| {
                        cx.stop_propagation();
                        on(Act::Track(i), w, cx)
                    })
                    .child(
                        div()
                            .w(px(26.))
                            .flex_none()
                            .flex()
                            .justify_center()
                            .font_weight(gpui::FontWeight::NORMAL)
                            .text_color(white_a(0.34))
                            .child((i + 1).to_string()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .child(main)
                            .when(!note.is_empty(), |d| {
                                d.child(div().ml(px(4.)).font_weight(gpui::FontWeight::NORMAL).opacity(0.5).child(note))
                            }),
                    )
                    .child(
                        div()
                            .flex_none()
                            .font_weight(gpui::FontWeight::NORMAL)
                            .text_color(white_a(0.34))
                            .font_features(crate::kit::tabular())
                            .child(crate::audio::format_time(len)),
                    )
            });
            panels.push(
                div()
                    .id("popout-tracks")
                    .mt(px(10.))
                    .max_h(px(200.))
                    .overflow_y_scroll()
                    .children(rows)
                    .into_any_element(),
            );
        }
        if lyrics_open
            && !compact
            && let (Some(l), Some(sheet)) = (tags.as_ref().and_then(|t| t.lyrics.as_ref()), media.audio.sheets.get(&item.att))
        {
            let on = on.clone();
            if let Some(v) = crate::lyrics::view(
                &format!("pop-{}", item.att),
                l,
                sheet,
                pos,
                playing,
                Rc::new(move |line, w, cx| on(Act::Line(line), w, cx)),
            ) {
                panels.push(div().mt(px(10.)).h(px(200.)).overflow_hidden().child(v).into_any_element());
            }
        }
        if let Some(t) = transcript {
            let on = on.clone();
            let translations = self.translations.borrow();
            let (on_tr, on_retry) = (on.clone(), on.clone());
            if let Some(v) = crate::transcript::view(
                &format!("pop-{}", item.att),
                t,
                pos,
                playing,
                duration,
                None,
                translations.get(&crate::translation::voice_key(&item.att)),
                media.audio.transcripts.translated_ats(&item.att),
                &t.pop,
                Rc::new(move |ms, w, cx| on(Act::SeekTo(ms), w, cx)),
                Rc::new(move |a, w, cx| on_tr(Act::Translate(a), w, cx)),
                Rc::new(move |w, cx| on_retry(Act::Transcribe, w, cx)),
            ) {
                let att = item.att.clone();
                panels.push(
                    div()
                        .id("popout-transcript")
                        .mt(px(10.))
                        .max_h(px(180.))
                        .overflow_y_scroll()
                        .track_scroll(&t.pop.scroll)
                        .on_scroll_wheel(move |_, _, _| {
                            if let Ok(mut m) = crate::media::shared().try_borrow_mut()
                                && let Some(t) = m.audio.transcripts.get_mut(&att)
                            {
                                t.pop.hold();
                            }
                        })
                        .text_size(px(14.4))
                        .child(v)
                        .into_any_element(),
                );
            }
        }
        let body: AnyElement = if picture {
            let pic_w = width - 2.;
            let pic_h = pic_w / aspect;
            let video = if item.kind == Kind::Web { Some(crate::miniapp::inline_hole()) } else { clip.map(|c| {
                let on = on.clone();
                crate::video::view(
                    &format!("pop-{}", item.att),
                    c,
                    false,
                    Some((pic_w, pic_h)),
                    (INNER, 0.),
                    Rc::new(move |a, w, cx| on(Act::Video(a), w, cx)),
                )
                .into_any_element()
            }) };
            div()
                .flex()
                .flex_col()
                .pb(px(10.))
                .gap(px(8.))
                .child(div().w(px(pic_w)).h(px(pic_h)).rounded_t(px(INNER)).bg(gpui::black()).children(video))
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(12.))
                        .pl(px(12.))
                        .pr(px(8.))
                        .child(words.mt(px(-2.)))
                        .child(actions),
                )
                .into_any_element()
        } else {
            let on_t = on.clone();
            let icon = if loading {
                "icons/loading.svg"
            } else if playing {
                "icons/pause.svg"
            } else {
                "icons/play.svg"
            };
            let play = div()
                .id("popout-play")
                .size(px(36.))
                .flex_none()
                .rounded_full()
                .bg(accent)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|s| s.opacity(0.93))
                .on_click(move |_, w, cx| {
                    cx.stop_propagation();
                    on_t(Act::Toggle, w, cx)
                })
                .child(
                    svg()
                        .path(icon)
                        .size(px(24.))
                        .when(!playing && !loading, |s| s.ml(px(1.2)))
                        .text_color(c(0x0a0a0a)),
                );
            let (play_single, play_album) = if is_album { (None, Some(play)) } else { (Some(play), None) };
            let track: AnyElement = if item.kind == Kind::Video {
                seek_line(frac, accent, scrubbing, on.clone()).into_any_element()
            } else {
                wave(bars, frac, playing, accent, scrubbing, on.clone()).into_any_element()
            };
            div()
                .p(px(12.))
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .h(px(44.))
                        .child(thumb)
                        .child(words)
                        .child(div().self_start().child(actions)),
                )
                .child(
                    div()
                        .mt(px(10.))
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .keep_ltr()
                        .when_some(play_single, |d, play| d.child(div().w(px(44.)).flex().justify_center().child(play)))
                        .when_some(play_album, |d, play_album| {
                            let skip = |key: &'static str, icon: &'static str, act: Act| {
                                let on = on.clone();
                                div()
                                    .id(key)
                                    .size(px(30.))
                                    .flex_none()
                                    .rounded(px(8.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .hover(|s| s.bg(white_a(0.07)))
                                    .on_click(move |_, w, cx| {
                                        cx.stop_propagation();
                                        on(act.clone(), w, cx)
                                    })
                                    .child(svg().path(icon).size(px(20.)).text_color(white_a(0.92)))
                            };
                            d.child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(2.))
                                    .child(skip("popout-prev", "icons/skip-back.svg", Act::Prev))
                                    .child(play_album)
                                    .child(skip("popout-next", "icons/skip-forward.svg", Act::Next)),
                            )
                        })
                        .child(div().flex_1().min_w_0().child(track))
                        // Narrow, an album's times step aside for the song's controls.
                        .when(!(is_album && width < 340.), |d| {
                            d.child(
                                crate::video::time_readout("popout-time".into(), into, span)
                                    .text_size(px(12.))
                                    .line_height(px(24.))
                                    .text_color(white_a(0.55)),
                            )
                        }),
                )
                .children(panels)
                .into_any_element()
        };
        drop(media);

        let near = self.popout.near;
        let dragging = self.popout.dragging();
        let grips = Corner::ALL.map(|corner| {
            let on = on.clone();
            let shown = near == Some(corner);
            let mark = |d: gpui::Div| {
                let d = d.absolute().size(px(7.)).border_color(white_a(0.55));
                let d = if corner.top() { d.top(px(5.)).border_t(px(2.)) } else { d.bottom(px(5.)).border_b(px(2.)) };
                let d = if corner.left() { d.left(px(5.)).border_l(px(2.)) } else { d.right(px(5.)).border_r(px(2.)) };
                match corner {
                    Corner::Tl => d.rounded_tl(px(3.)),
                    Corner::Tr => d.rounded_tr(px(3.)),
                    Corner::Bl => d.rounded_bl(px(3.)),
                    Corner::Br => d.rounded_br(px(3.)),
                }
            };
            let g = div()
                .id(SharedString::from(format!("grip-{corner:?}")))
                .absolute()
                .size(px(if cfg!(target_os = "android") { 28. } else { 18. }))
                .group("popout-grip")
                .on_scroll(finger_pan(on.clone(), Some(corner)))
                .cursor(if corner.top() == (corner.left() != gpui::layout_rtl()) { CursorStyle::ResizeUpLeftDownRight } else { CursorStyle::ResizeUpRightDownLeft })
                .on_mouse_down(MouseButton::Left, move |e: &MouseDownEvent, w, cx| {
                    cx.stop_propagation();
                    on(Act::Press(e.position, Some(corner)), w, cx)
                })
                .child(mark(div()).opacity(if shown { 0.45 } else { 0. }).group_hover("popout-grip", |s| s.opacity(if shown { 1. } else { 0. })));
            let g = if corner.top() { g.top_0() } else { g.bottom_0() };
            if corner.left() { g.left_0() } else { g.right_0() }
        });

        let on_down = on.clone();
        let on_near = on.clone();
        let on_leave = on.clone();
        let (left, top) = (win.0 - self.popout.right - w0, win.1 - self.popout.bottom - h0);
        let tracker = {
            let on = on.clone();
            canvas(
                |_, _, _| {},
                move |_: Bounds<Pixels>, _, window, _| {
                    follow_pan(on.clone(), window);
                    if !dragging {
                        return;
                    }
                    let on_move = on.clone();
                    window.on_mouse_event(move |e: &MouseMoveEvent, phase, window, cx| {
                        if phase.bubble() {
                            if e.pressed_button.is_none() {
                                on_move(Act::Release, window, cx);
                            } else {
                                on_move(Act::Drag(e.position), window, cx);
                            }
                        }
                    });
                    let on_up = on.clone();
                    window.on_mouse_event(move |_: &MouseUpEvent, phase, window, cx| {
                        if phase.bubble() {
                            on_up(Act::Release, window, cx);
                        }
                    });
                },
            )
            .absolute()
            .size_full()
        };
        let (bw, bh) = (w0, h0);
        let measured = self.popout.measured.clone();
        let measure = canvas(
            move |b: Bounds<Pixels>, window, _| {
                let h = f32::from(b.size.height);
                if measured.replace(h) != h {
                    window.request_slide_frame();
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full();
        Some(
            gpui::deferred(
                div()
                    .id("media-popout")
                    .absolute()
                    .right(px(self.popout.right))
                    .bottom(px(self.popout.bottom))
                    .w(px(bw))
                    .when(picture, |d| d.h(px(bh)))
                    .bg(c(0x161616))
                    .border_1()
                    .border_color(c(0x363636))
                    .rounded(px(INNER + 1.))
                    .shadow(vec![
                        gpui::BoxShadow {
                            color: gpui::black().opacity(0.85),
                            offset: gpui::point(px(0.), px(18.)),
                            blur_radius: px(50.),
                            spread_radius: px(0.),
                            inset: false,
                        },
                        gpui::BoxShadow {
                            color: gpui::black().opacity(0.7),
                            offset: gpui::point(px(0.), px(4.)),
                            blur_radius: px(14.),
                            spread_radius: px(0.),
                            inset: false,
                        },
                        gpui::BoxShadow {
                            color: gpui::black().opacity(0.6),
                            offset: gpui::point(px(0.), px(0.)),
                            blur_radius: px(0.),
                            spread_radius: px(1.),
                            inset: false,
                        },
                    ])
                    .overflow_hidden()
                    .cursor(if dragging { CursorStyle::ClosedHand } else { CursorStyle::OpenHand })
                    .occlude()
                    .on_mouse_down(MouseButton::Left, move |e: &MouseDownEvent, w, cx| {
                        on_down(Act::Press(e.position, None), w, cx)
                    })
                    .on_scroll(finger_pan(on.clone(), None))
                    .on_mouse_move(move |e: &MouseMoveEvent, w, cx| {
                        if e.pressed_button.is_none() {
                            let x = f32::from(e.position.x);
                            let x = if gpui::layout_rtl() { win.0 - x } else { x };
                            let (x, y) = (x - left, f32::from(e.position.y) - top);
                            let corner = match (y < bh - y, x < bw - x) {
                                (true, true) => Corner::Tl,
                                (true, false) => Corner::Tr,
                                (false, true) => Corner::Bl,
                                (false, false) => Corner::Br,
                            };
                            on_near(Act::Near(Some(corner)), w, cx);
                        }
                    })
                    .on_hover(move |on, w, cx| {
                        if !on {
                            on_leave(Act::Near(None), w, cx);
                        }
                    })
                    .children(glow)
                    .child(body)
                    .children(grips)
                    .child(tracker)
                    .child(measure)
                    .text_color(c(TITLE)),
            )
            .with_priority(8)
            .into_any_element(),
        )
    }
}

/// `.popout-wave`: the bars at the clock, the played part bright.
fn wave(bins: Vec<f32>, frac: f32, playing: bool, accent: gpui::Hsla, scrubbing: bool, on: On) -> impl IntoElement {
    div().h(px(26.)).w_full().child(
        canvas(
            move |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |bounds: Bounds<Pixels>, hitbox, window, _| {
                let w = f32::from(bounds.size.width);
                let h = f32::from(bounds.size.height);
                let n = ((w / 5.).floor() as usize).max(12);
                let gap = 2.;
                let bw = (w - gap * (n - 1) as f32) / n as f32;
                for i in 0..n {
                    let v = if playing && !bins.is_empty() { bins[i * bins.len() / n] } else { 0. };
                    let val = v.max(0.15);
                    let bh = (val * h).max(3.);
                    let played = (i as f32 + 0.5) / n as f32 <= frac;
                    let alpha = (0.45 + val * 0.55) * if played { 1. } else { 0.35 };
                    let rect = Bounds::new(
                        gpui::point(bounds.origin.x + px(i as f32 * (bw + gap)), bounds.origin.y + px((h - bh) / 2.)),
                        gpui::size(px(bw), px(bh)),
                    );
                    window.paint_quad(gpui::fill(rect, accent.opacity(alpha)).corner_radii(px(1.5_f32.min(bw / 2.))));
                }
                scrub_events(bounds, &hitbox, scrubbing, on.clone(), window);
            },
        )
        .size_full(),
    )
}

/// `.popout-track`: a sound-only video's place in it.
fn seek_line(frac: f32, accent: gpui::Hsla, scrubbing: bool, on: On) -> impl IntoElement {
    div().h(px(18.)).w_full().child(
        canvas(
            move |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |bounds: Bounds<Pixels>, hitbox, window, _| {
                let mid = bounds.center().y;
                let line = Bounds::new(gpui::point(bounds.origin.x, mid - px(2.)), gpui::size(bounds.size.width, px(4.)));
                window.paint_quad(gpui::fill(line, c(0x363636)));
                let fill = Bounds::new(line.origin, gpui::size(bounds.size.width * frac, px(4.)));
                window.paint_quad(gpui::fill(fill, accent).corner_radii(px(2.)));
                scrub_events(bounds, &hitbox, scrubbing, on.clone(), window);
            },
        )
        .size_full(),
    )
}

const SCRUB: SharedString = SharedString::new_static("popout-scrub");

/// A finger's pan on the box, from its first step through the fling after it lifts.
#[derive(Clone, Copy, PartialEq)]
enum Pan {
    Idle,
    Held,
    Flung,
}

thread_local! {
    static PAN: std::cell::Cell<Pan> = const { std::cell::Cell::new(Pan::Idle) };
}

/// A finger pan that starts on the box moves it (or, from a grip, resizes it) on both axes, while
/// a tap still reaches the controls it lands on. [`follow_pan`] hears the rest of it.
fn finger_pan(on: On, corner: Option<Corner>) -> impl Fn(&gpui::ScrollEvent, &mut Window, &mut gpui::App) + 'static {
    move |e, w, cx| {
        if e.source != gpui::ScrollSource::Touch || e.touch_phase != gpui::TouchPhase::Started {
            return;
        }
        PAN.set(Pan::Held);
        on(Act::Press(e.position, corner), w, cx);
        if let Some(at) = w.touch_position() {
            on(Act::Drag(at), w, cx);
        }
        cx.stop_propagation();
    }
}

/// A pan's steps all report where the finger landed, which the box soon leaves: they are taken
/// ahead of whatever lies there, and so is the fling.
fn follow_pan(on: On, window: &mut Window) {
    window.on_mouse_event(move |e: &gpui::ScrollEvent, phase, w, cx| {
        if phase != gpui::DispatchPhase::Capture || e.source != gpui::ScrollSource::Touch {
            return;
        }
        match (PAN.get(), e.touch_phase) {
            (_, gpui::TouchPhase::Started) => return PAN.set(Pan::Idle),
            (Pan::Idle, _) => return,
            (Pan::Held, gpui::TouchPhase::Moved) => {
                if let Some(at) = w.touch_position() {
                    on(Act::Drag(at), w, cx);
                }
            }
            (Pan::Held, _) => {
                PAN.set(Pan::Flung);
                on(Act::Release, w, cx);
            }
            (Pan::Flung, _) => {}
        }
        cx.stop_propagation();
    });
}

fn scrub_events(bounds: Bounds<Pixels>, hitbox: &gpui::Hitbox, scrubbing: bool, on: On, window: &mut Window) {
    window.set_cursor_style(CursorStyle::PointingHand, hitbox);
    let at = move |x: Pixels| (f32::from(x - bounds.origin.x) / f32::from(bounds.size.width).max(1.)).clamp(0., 1.);
    {
        let (on, hitbox) = (on.clone(), hitbox.clone());
        window.on_mouse_event(move |e: &MouseDownEvent, phase, window, cx| {
            if phase.bubble() && e.button == MouseButton::Left && hitbox.is_hovered(window) {
                cx.stop_propagation();
                crate::video::press(&SCRUB);
                on(Act::Seek(at(e.position.x), false), window, cx);
            }
        });
    }
    {
        let (on, hitbox) = (on.clone(), hitbox.clone());
        window.on_mouse_event(move |e: &gpui::TouchDragEvent, phase, window, cx| {
            if !phase.bubble() {
                return;
            }
            match e.phase {
                gpui::TouchPhase::Started if !window.default_prevented() && hitbox.is_hovered(window) => {
                    window.prevent_default();
                    crate::video::press(&SCRUB);
                }
                gpui::TouchPhase::Moved if crate::video::is_pressed(&SCRUB) => {}
                gpui::TouchPhase::Ended | gpui::TouchPhase::Cancelled if crate::video::release(&SCRUB) => {}
                _ => return,
            }
            let done = matches!(e.phase, gpui::TouchPhase::Ended | gpui::TouchPhase::Cancelled);
            on(Act::Seek(at(e.position.x), done), window, cx);
        });
    }
    if scrubbing {
        let on = on.clone();
        window.on_mouse_event(move |e: &MouseMoveEvent, phase, window, cx| {
            if phase.bubble() && e.dragging() {
                on(Act::Seek(at(e.position.x), false), window, cx);
            }
        });
    }
    window.on_mouse_event(move |e: &MouseUpEvent, phase, window, cx| {
        if phase.bubble() && crate::video::release(&SCRUB) {
            on(Act::Seek(at(e.position.x), true), window, cx);
        }
    });
}


#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, InputEvent as _, Render, TestAppContext, TouchEvent, TouchId, TouchPhase, point};
    use std::cell::{Cell, RefCell};

    /// A box over a chat that scrolls, moved by what its pan reports.
    struct Scene {
        top: Rc<Cell<f32>>,
        heard: Rc<RefCell<Vec<&'static str>>>,
        chat: Rc<Cell<usize>>,
    }

    impl Render for Scene {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let (top, heard, chat) = (self.top.clone(), self.heard.clone(), self.chat.clone());
            let scene = cx.entity().downgrade();
            let on: On = Rc::new(move |act, _, cx| {
                heard.borrow_mut().push(match act {
                    Act::Press(..) => "press",
                    Act::Drag(at) => {
                        top.set(f32::from(at.y));
                        "drag"
                    }
                    Act::Release => "release",
                    _ => "other",
                });
                scene.update(cx, |_, cx| cx.notify()).ok();
            });
            let follow = on.clone();
            div()
                .size_full()
                .child(div().id("chat").size_full().on_scroll(move |_, _, _| chat.set(chat.get() + 1)))
                .child(
                    div()
                        .id("box")
                        .absolute()
                        .left_0()
                        .top(px(self.top.get()))
                        .size(px(100.))
                        .occlude()
                        .on_scroll(finger_pan(on, None))
                        .child(canvas(|_, _, _| {}, move |_, _, window, _| follow_pan(follow.clone(), window)).size_full()),
                )
        }
    }

    #[gpui::test]
    fn a_pan_moving_the_box_never_scrolls_what_is_behind_it(cx: &mut TestAppContext) {
        let (heard, chat) = (Rc::new(RefCell::new(Vec::new())), Rc::new(Cell::new(0)));
        let (h, c) = (heard.clone(), chat.clone());
        let (_, cx) = cx.add_window_view(move |_, _| Scene { top: Rc::default(), heard: h, chat: c });
        let mut finger = |id: u64, phase: TouchPhase, y: f32| {
            cx.update(|window, cx| {
                let at = point(px(50.), px(y));
                let event = TouchEvent { id: TouchId(id), phase, position: at, predicted_position: None, force: None, time: None };
                window.dispatch_event(event.to_platform_input(), cx);
            });
            cx.run_until_parked();
        };
        finger(1, TouchPhase::Started, 50.);
        for y in [120., 240., 360.] {
            finger(1, TouchPhase::Moved, y);
        }
        finger(1, TouchPhase::Ended, 360.);
        assert_eq!(chat.get(), 0);
        assert_eq!(heard.borrow().first(), Some(&"press"));
        assert_eq!(heard.borrow().last(), Some(&"release"));
        assert!(heard.borrow().iter().filter(|a| **a == "drag").count() >= 3);
        // The next finger, off the box, scrolls the chat as ever.
        let held = heard.borrow().len();
        finger(2, TouchPhase::Started, 50.);
        finger(2, TouchPhase::Moved, 150.);
        finger(2, TouchPhase::Ended, 150.);
        assert!(chat.get() > 0);
        assert_eq!(heard.borrow().len(), held);
    }
}
