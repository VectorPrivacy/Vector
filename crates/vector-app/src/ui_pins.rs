//! `pins.js`: a channel's or DM's pins follow the open chat, refresh on `community_pins_updated`, and
//! are made and taken down from the message menu or the drawer's ✕.

use std::rc::Rc;

use gpui::{Context, Window};

use super::VectorApp;
use crate::t;
use crate::backend;
use crate::pins::{Act, Pin, Shot};

impl VectorApp {
    /// `pinsOnChatOpened`: pins exist only on Concord v2 channels (64-hex community id).
    pub(super) fn pins_opened(&mut self, cx: &mut Context<Self>) {
        self.pins.open = false;
        self.pins.expanded.clear();
        let Some(chat) = self.open.clone() else { return };
        let community = self.store.borrow().community_of(&chat).map(|c| c.community_id.clone()).filter(|c| c.len() == 64);
        let dm = chat.starts_with("npub1");
        if community.is_none() && !dm {
            self.pins.channel.clear();
            return;
        }
        if self.pins.channel != chat.as_ref() {
            self.pins.list.clear();
            self.pins.sealed = false;
            self.pins.previews.clear();
            self.pins.local.clear();
            self.pins.clips.borrow_mut().clear();
        }
        self.pins.can_pin = match &community {
            Some(c) => self.community_caps(c).contains("pin_messages"),
            None => self.dm_can_pin(&chat),
        };
        self.pins.community = community.unwrap_or_default();
        self.pins.channel = chat.to_string();
        self.pins_refresh(cx);
    }

    /// A pin is a message to them: none before their request is answered.
    fn dm_can_pin(&self, chat: &str) -> bool {
        let store = self.store.borrow();
        store.chat(chat).is_none_or(|c| !store.is_request(c))
    }

    /// Whether the message menu offers Pin in this chat.
    pub(super) fn can_pin_here(&self, chat: &str) -> bool {
        self.pins.channel == chat && !self.pins.sealed && if self.pins.community.is_empty() { self.dm_can_pin(chat) } else { self.pins.can_pin }
    }

    pub(super) fn pins_on(&self, cx: &mut Context<Self>) -> crate::pins::OnAct {
        let app = cx.entity().downgrade();
        Rc::new(move |act, window, cx| {
            app.update(cx, |app, cx| app.on_pins(act, window, cx)).ok();
        })
    }

    /// `pinsRefresh`: the locally folded head, each pin's jumpability resolved before it shows.
    pub(super) fn pins_refresh(&mut self, cx: &mut Context<Self>) {
        let (community, channel) = (self.pins.community.clone(), self.pins.channel.clone());
        if channel.is_empty() {
            return;
        }
        if community.is_empty() && self.live {
            self.dm_pins_refresh(channel, cx);
            return;
        }
        let fetched = if self.live {
            backend::community::channel_pins(&community, &channel).unwrap_or_default()
        } else {
            self.store.borrow().fixture_pins.get(&channel).cloned().map(|p| serde_json::json!({ "pins": p })).unwrap_or_default()
        };
        let mut list: Vec<Pin> = fetched["pins"].as_array().into_iter().flatten().filter_map(Pin::from_json).collect();
        {
            let store = self.store.borrow();
            let held = store.chat(&channel).map(|c| &c.messages);
            for p in &mut list {
                // Found once, a pinned message stays found.
                p.jumpable = held.is_some_and(|m| m.iter().any(|m| m.id == p.id)) || self.pins.list.iter().any(|q| q.id == p.id && q.jumpable);
            }
        }
        let probe: Vec<String> = list.iter().filter(|p| !p.jumpable).map(|p| p.id.clone()).collect();
        let sealed = fetched["sealed"].as_bool().unwrap_or(false);
        let show = !list.is_empty() || sealed;
        if self.pins.shown.insert(channel.clone(), show) != Some(show) || self.pins.sealed != sealed || self.pins.list != list {
            self.pins.sealed = sealed;
            self.pins.list = list;
            cx.notify();
        }
        if !self.live || probe.is_empty() {
            return;
        }
        let chat = channel.clone();
        let rx = backend::run(async move {
            let mut found = Vec::new();
            for id in probe {
                // A zero-width window returns nothing, anchor included.
                let slice = backend::messaging::messages_around(chat.clone(), id.clone(), 1, 1).await.unwrap_or_default();
                if slice.iter().any(|m| m.id == id) {
                    found.push(id);
                }
            }
            found
        });
        cx.spawn(async move |this, cx| {
            let Ok(found) = rx.await else { return };
            this.update(cx, |this, cx| {
                if this.pins.channel != channel {
                    return;
                }
                if found.is_empty() {
                    return;
                }
                for p in this.pins.list.iter_mut().filter(|p| found.contains(&p.id)) {
                    p.jumpable = true;
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn dm_pins_refresh(&mut self, chat: String, cx: &mut Context<Self>) {
        let rx = backend::run(backend::messaging::dm_pins(chat.clone()));
        cx.spawn(async move |this, cx| {
            let Ok(found) = rx.await else { return };
            this.update(cx, |this, cx| {
                if this.pins.channel != chat {
                    return;
                }
                let had = !this.pins.list.is_empty() || this.pins.shown.get(&chat) == Some(&true);
                this.pins.local.clear();
                this.pins.list = found
                    .into_iter()
                    .map(|(pin, message)| {
                        let Some(m) = message else { return Pin::absent(pin.id, pin.at_ms) };
                        let row = Pin::from_message(&m);
                        if let Some(a) = m.attachments.into_iter().next().filter(|a| a.downloaded && (a.resident || !a.path.is_empty())) {
                            this.pins.local.insert(m.id, a);
                        }
                        row
                    })
                    .collect();
                let has = !this.pins.list.is_empty();
                this.pins.shown.insert(chat.clone(), has);
                if had || has {
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Whether a change to this message would change what an open DM's drawer shows.
    pub(super) fn dm_pin_shown(&self, chat: &str, id: &str) -> bool {
        self.pins.community.is_empty() && self.pins.channel == chat && self.pins.pinned(id)
    }

    pub(super) fn on_pins(&mut self, act: Act, window: &mut Window, cx: &mut Context<Self>) {
        match act {
            Act::Toggle => {
                self.pins.open = !self.pins.open;
                // A DM's rows are read from its messages, which change without a pin event.
                if self.pins.open && self.pins.community.is_empty() {
                    self.pins.can_pin = self.dm_can_pin(&self.pins.channel);
                    self.pins_refresh(cx);
                }
            }
            Act::Close => self.pins.open = false,
            Act::Row(id) => {
                let Some(pin) = self.pins.list.iter().find(|p| p.id == id) else { return };
                if pin.jumpable {
                    self.pins.open = false;
                    self.jump_or_say(id, crate::t::msg_jump_not_local(), cx);
                } else if self.pins.clips.borrow().get(&id).is_some_and(|c| c.get()) || pin.media.is_some() || pin.content.lines().filter(|l| !l.trim().is_empty()).count() > 1 {
                    self.pins_expand(id, cx);
                }
            }
            Act::Expand(id) => self.pins_expand(id, cx),
            Act::View(open) => self.open_viewer(open, window, cx),
            Act::Open(id) => self.pins_open_file(id, cx),
            Act::Unpin(id) => self.set_pinned(id, false, cx),
            Act::Text(id, t) => self.on_text(id, t, window, cx),
        }
        cx.notify();
    }

    fn pins_expand(&mut self, id: String, cx: &mut Context<Self>) {
        if self.pins.expanded.remove(&id) {
            return;
        }
        self.pins.expanded.insert(id.clone());
        if self.pins.list.iter().any(|p| p.id == id && p.media.is_some()) {
            self.pins_show(id, cx);
        }
    }

    /// The picture of an expanded media pin, fetched first when it isn't here.
    fn pins_show(&mut self, id: String, cx: &mut Context<Self>) {
        self.media.borrow_mut().refetched(&Shot::key(&id));
        let image = self.pins.list.iter().any(|p| p.id == id && p.media == Some("image"));
        let here = {
            let store = self.store.borrow();
            let held = store.chat(&self.pins.channel).and_then(|c| c.messages.iter().find(|m| m.id == id)).and_then(|m| m.attachments.first());
            held.or_else(|| self.pins.local.get(&id)).and_then(|a| Shot::of(a, &store.media_root))
        };
        if let Some(shot) = here {
            self.pins.previews.insert(id, shot);
            return;
        }
        // A whole video is never fetched just for its first frame, but one that streams shows it.
        if !image {
            let att = self.message_in(&self.pins.channel, &id).and_then(|m| m.attachments.into_iter().next()).filter(crate::attachments::streamable);
            if let Some(att) = att {
                let media = self.media.borrow();
                let open = media.auto_download.on && !media.clips.contains_key(&att.id);
                drop(media);
                if open && self.live {
                    self.open_stream(self.pins.channel.clone().into(), id.clone(), att.id.clone(), false, cx);
                }
                self.pins.previews.insert(id, Shot::Streamed(att.id));
            }
            return;
        }
        if !self.live || matches!(self.pins.previews.get(&id), Some(Shot::Loading)) {
            return;
        }
        let (community, channel) = (self.pins.community.clone(), self.pins.channel.clone());
        if community.is_empty() && !self.dm_can_pin(&channel) {
            return;
        }
        self.pins.previews.insert(id.clone(), Shot::Loading);
        let root = self.store.borrow().media_root.clone();
        let pin = id.clone();
        let rx = backend::run(async move {
            if community.is_empty() {
                backend::messaging::pin_picture(channel, pin).await.and_then(|a| Shot::of(&a, &root))
            } else {
                let att = backend::community::pinned_attachment(community, channel, pin.clone()).await.ok()?;
                let path = att["path"].as_str()?;
                let hash = path.strip_prefix("vmedia:").and_then(vector_core::simd::hex::hex_to_bytes_32_checked);
                Some(Shot::Here {
                    att: pin,
                    hash,
                    path: (!path.starts_with("vmedia:")).then(|| path.into()),
                    ext: att["extension"].as_str().unwrap_or_default().to_ascii_lowercase(),
                })
            }
        });
        cx.spawn(async move |this, cx| {
            let shot = rx.await.ok().flatten().unwrap_or(Shot::Failed);
            this.update(cx, |this, cx| {
                this.pins.previews.insert(id, shot);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The pin's file, fetched from the proof alone, then revealed or saved like the chat's own.
    fn pins_open_file(&mut self, id: String, cx: &mut Context<Self>) {
        if !self.live {
            return;
        }
        let (community, channel) = (self.pins.community.clone(), self.pins.channel.clone());
        if community.is_empty() {
            if let Some(a) = self.pins.local.get(&id).cloned() {
                if a.resident {
                    self.save_resident(a.id, a.name, cx);
                } else {
                    cx.reveal_path(std::path::Path::new(&a.path));
                }
            }
            return;
        }
        let rx = backend::run(backend::community::pinned_attachment(community, channel, id));
        cx.spawn(async move |this, cx| {
            let res = rx.await;
            this.update(cx, |this, cx| match res {
                Ok(Ok(att)) => {
                    let Some(path) = att["path"].as_str() else { return };
                    let name = att["name"].as_str().unwrap_or_default().to_string();
                    match path.strip_prefix("vmedia:") {
                        Some(hash) => this.save_resident(hash.to_string(), name, cx),
                        None => cx.reveal_path(std::path::Path::new(path)),
                    }
                }
                Ok(Err(e)) => this.show_toast(&e, cx),
                Err(_) => {}
            })
            .ok();
        })
        .detach();
    }

    /// `pinsPin` / `pinsUnpin`.
    pub(super) fn set_pinned(&mut self, id: String, on: bool, cx: &mut Context<Self>) {
        if !self.live {
            return;
        }
        let (community, channel) = (self.pins.community.clone(), self.pins.channel.clone());
        let rx = backend::run(async move {
            if community.is_empty() {
                backend::messaging::set_dm_pinned(channel, id, on).await
            } else {
                backend::community::set_pinned(community, channel, id, on).await
            }
        });
        cx.spawn(async move |this, cx| {
            let res = rx.await;
            this.update(cx, |this, cx| {
                match res {
                    Ok(Ok(())) if on => this.show_toast(&t::pins_pinned_toast(), cx),
                    Ok(Err(e)) => this.show_toast(&e, cx),
                    _ => {}
                }
                this.pins_refresh(cx);
            })
            .ok();
        })
        .detach();
    }
}
