//! SoundCloud tracks in the audio player: the widget's news, the track's card, and media that
//! floats when its row scrolls out of the timeline.

use gpui::Context;
use serde_json::Value;

use super::VectorApp;
use crate::popout::{Item, Kind};

impl VectorApp {
    pub(crate) fn on_sc_widget(&mut self, payload: Value, cx: &mut Context<Self>) {
        let ev = payload.get("ev").and_then(Value::as_str).unwrap_or_default().to_string();
        let v = payload.get("v").cloned().unwrap_or_default();
        let att = payload.get("att").and_then(Value::as_str).map(str::to_string).or_else(crate::soundcloud::current);
        if ev == "gone" {
            crate::soundcloud::gone();
        }
        if ev == "error"
            && let Some(why) = v.as_str()
        {
            self.show_toast(why, cx);
        }
        let Some(att) = att else { return };
        match ev.as_str() {
            // Autoplay can be held back in a hidden view: the press that opened it asks again.
            "ready" if self.media.borrow().audio.player(&att).is_some_and(|p| p.loading) => {
                crate::miniapp::sc_send("play", Value::Null);
            }
            "play" => {
                if let Some(ms) = crate::soundcloud::started() {
                    crate::soundcloud::seek(ms);
                }
            }
            "getCurrentSound" => self.sc_info(&att, v.clone(), cx),
            "pause" => self.sc_release_later(att.clone(), cx),
            _ => {}
        }
        let ended = self.media.borrow_mut().audio.remote_event(&att, &ev, &v);
        if ended.is_some() && self.popout.item.as_ref().is_some_and(|i| i.att == att) {
            self.popout.close();
        }
        crate::pane::notify(&self.panes.timeline, cx);
        cx.notify();
    }

    /// A widget left paused gives its webview back; playing again opens one where it stopped.
    fn sc_release_later(&mut self, att: String, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(std::time::Duration::from_secs(60)).await;
            this.update(cx, |app, _| {
                let mut media = app.media.borrow_mut();
                if media.audio.playing() == Some(att.as_str()) || crate::soundcloud::current().as_deref() != Some(att.as_str()) {
                    return;
                }
                crate::soundcloud::close();
                media.audio.remote_event(&att, "gone", &Value::Null);
            })
            .ok();
        })
        .detach();
    }

    /// The track's name and maker at once; its art and waveform once fetched, held for the session.
    fn sc_info(&mut self, att: &str, v: Value, cx: &mut Context<Self>) {
        let Ok(info) = serde_json::from_value::<crate::soundcloud::Info>(v) else { return };
        let mut media = self.media.borrow_mut();
        if media.sc_info.contains_key(att) {
            return;
        }
        media.sc_info.insert(att.to_string(), Some(info.clone()));
        let msg = media.sc_msgs.get(att).cloned().unwrap_or_default();
        let title = if info.preview { crate::t::embed_soundcloud_preview(&*info.title).to_string() } else { info.title.clone() };
        media.audio.read_tags(att.to_string(), Some(crate::audio::remote_tags(title.clone(), info.artist.clone(), None)));
        media.audio.remote_shape(&msg, att, info.duration, &[]);
        drop(media);
        let (tx, rx) = futures::channel::oneshot::channel();
        let artist = info.artist.clone();
        // spawn-detached: fetches public art and a waveform; owns no account state.
        tauri::async_runtime::spawn(async move {
            let (art, wave) = crate::soundcloud::fetch(info).await;
            let tags = art.map(|a| crate::audio::remote_tags(title, artist, Some(a)));
            let _ = tx.send((tags, wave));
        });
        let att = att.to_string();
        cx.spawn(async move |this, cx| {
            let Ok((tags, wave)) = rx.await else { return };
            this.update(cx, |app, cx| {
                let mut media = app.media.borrow_mut();
                if let Some(tags) = tags {
                    media.audio.read_tags(att.clone(), Some(tags));
                }
                let duration = media.audio.duration(&att);
                media.audio.remote_shape(&msg, &att, duration, &wave);
                drop(media);
                crate::pane::notify(&app.panes.timeline, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The timeline scrolled to `rows`: what plays from a row now out of sight floats, and
    /// floating media whose row came back returns to it.
    pub(crate) fn follow_rows(&mut self, rows: std::ops::Range<usize>, win: (f32, f32), cx: &mut Context<Self>) {
        let Some(chat) = self.open.as_ref().map(|c| c.to_string()) else { return };
        if let Some(item) = self.popout.item.as_ref()
            && item.chat == chat
            && self.row_of(&item.msg).is_some_and(|r| rows.contains(&r))
        {
            self.popout.close();
            cx.notify();
            return;
        }
        self.hide_inline(&chat, &rows);
        if !self.popout.enabled || self.popout.item.is_some() {
            return;
        }
        let media = self.media.borrow();
        let audio = media.audio.playing().map(|a| (Kind::Audio, a.to_string()));
        let video = media.videos.playing().map(|v| (Kind::Video, v.to_string()));
        let web = media.inline.as_ref().filter(|i| i.chat == chat && !i.hidden).map(|i| (Kind::Web, i.att.clone()));
        let Some((kind, att)) = audio.or(video).or(web) else { return };
        let msg = if kind == Kind::Web {
            media.inline.as_ref().map(|i| i.msg.clone())
        } else if crate::soundcloud::is_remote(&att) {
            media.sc_msgs.get(&att).cloned()
        } else if att.starts_with("embed:") {
            media.embed_clip_msgs.get(&att).cloned()
        } else {
            let store = self.store.borrow();
            store
                .chat(&chat)
                .and_then(|c| c.messages.iter().find(|m| m.attachments.iter().any(|a| a.id == att)).map(|m| m.id.clone()))
        };
        drop(media);
        let Some(msg) = msg else { return };
        if self.row_of(&msg).is_none_or(|r| rows.contains(&r)) {
            return;
        }
        self.popout.open(Item { kind, att, msg, chat }, win);
        cx.notify();
    }

    /// The inline video may not play out of sight: with no floating player to take it, its
    /// row leaving the view pauses it.
    fn hide_inline(&mut self, chat: &str, rows: &std::ops::Range<usize>) {
        let (msg, hidden) = match self.media.borrow().inline.as_ref() {
            Some(i) if i.chat == chat && !i.floating => (i.msg.clone(), i.hidden),
            _ => return,
        };
        let seen = self.row_of(&msg).is_none_or(|r| rows.contains(&r));
        if seen || hidden {
            if seen && hidden && let Some(i) = self.media.borrow_mut().inline.as_mut() {
                i.hidden = false;
            }
            return;
        }
        if self.popout.enabled && self.popout.item.is_none() {
            return;
        }
        if let Some(i) = self.media.borrow_mut().inline.as_mut() {
            i.hidden = true;
        }
        crate::miniapp::inline_pause();
    }
}
