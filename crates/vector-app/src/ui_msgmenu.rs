//! `_dmsgOpenMessageMenu`: a message's right-click menu. React, Reply, Pin, Edit, its file,
//! Copy, Mark as Unread, Copy Link and ID, then Delete or a moderator's Hide.


use gpui::{Context, Pixels, Point, Window};
use vector_core::Attachment;
use crate::scan::{lead, lit, matches_from, next, replace_from};

use super::{MenuAct, PopupAct, VectorApp};
use crate::{backend, kit, t, timeline};

#[derive(Clone)]
pub(super) enum MsgAct {
    Act(timeline::Act),
    Pin(bool),
    Copy(String),
    Unread,
    Link,
    File(String),
    CopyFile(String),
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    HandOut(String, bool),
    Delete { limited: bool, attachments: bool },
    Hide,
    FavGif(String, (u32, u32)),
}

impl VectorApp {
    /// `att`: an attachment right-clicked, whose own items come first. A message's only file
    /// gets them wherever the message is right-clicked.
    pub(super) fn message_menu(&mut self, id: String, at: Point<Pixels>, att: Option<String>, cx: &mut Context<Self>) {
        self.message_menu_with(id, at, att, None, cx)
    }

    /// `gif`: a GIF in the text right-clicked, whose favourite item comes first.
    pub(super) fn message_menu_with(&mut self, id: String, at: Point<Pixels>, att: Option<String>, gif: Option<(String, (u32, u32))>, cx: &mut Context<Self>) {
        let Some(m) = self.message(&id) else { return };
        let act = |a: MsgAct| MenuAct::Msg(id.clone(), a);
        if m.mine && m.failed {
            return self.show_menu(
                at,
                vec![
                    (kit::MenuItem::new(t::msg_retry(), "refresh"), act(MsgAct::Act(timeline::Act::Retry))),
                    (kit::MenuItem::new(t::msg_delete(), "trash").danger(), act(MsgAct::Act(timeline::Act::Delete))),
                ],
                cx,
            );
        }
        if m.pending {
            if !m.attachments.is_empty() {
                let cancel = MsgAct::Act(timeline::Act::CancelUpload(id.clone()));
                self.show_menu(at, vec![(kit::MenuItem::new(t::msg_cancel_upload(), "x").danger(), act(cancel))], cx);
            }
            return;
        }
        let Some(chat) = self.open.clone() else { return };
        let (community, dissolved) = {
            let store = self.store.borrow();
            store.community_of(&chat).map_or((None, false), |c| (Some(c.community_id.clone()), c.dissolved))
        };
        let mut rows: Vec<(kit::MenuItem, MenuAct)> = Vec::new();
        if let Some((url, size)) = gif {
            let item = if crate::gifstar::is_fav(&url) {
                kit::MenuItem::new(t::gif_unfavourite(), "x")
            } else {
                kit::MenuItem::new(t::gif_favourite(), "star")
            };
            rows.push((item, act(MsgAct::FavGif(url, size))));
            rows.push((kit::MenuItem::divider(), MenuAct::Nothing));
        }
        let sole = match m.attachments.as_slice() {
            [a] if !crate::attachments::spoiler(a) || self.media.borrow().revealed.contains(&a.id) => Some(a.id.clone()),
            _ => None,
        };
        if let Some(a) = att
            .or(sole)
            .and_then(|att| m.attachments.iter().find(|a| a.id == att))
            .filter(|a| crate::attachments::offered(&m, a))
        {
            // Still on its host: Save and Copy fetch it, and there is no file to open yet.
            if !crate::attachments::local(a) {
                rows.push((kit::MenuItem::new(crate::attachments::save_label(a), "download"), act(MsgAct::File(a.id.clone()))));
                if crate::attachments::can_copy(a) {
                    rows.push((kit::MenuItem::new(crate::attachments::copy_label(a), "copy"), act(MsgAct::CopyFile(a.id.clone()))));
                }
            // A phone has no folder to reveal: Open and Share hand the file to another app.
            } else if cfg!(target_os = "android") {
                rows.push((kit::MenuItem::new(t::dialog_open(), "file-search"), act(MsgAct::HandOut(a.id.clone(), false))));
                rows.push((kit::MenuItem::new(t::msg_share(), "share"), act(MsgAct::HandOut(a.id.clone(), true))));
                if a.resident {
                    rows.push((kit::MenuItem::new(crate::attachments::save_label(a), "download"), act(MsgAct::File(a.id.clone()))));
                }
                rows.push((kit::MenuItem::new(crate::attachments::copy_label(a), "copy"), act(MsgAct::CopyFile(a.id.clone()))));
            } else {
                rows.push(if a.resident {
                    (kit::MenuItem::new(crate::attachments::save_label(a), "download"), act(MsgAct::File(a.id.clone())))
                } else {
                    (kit::MenuItem::new(t::msg_reveal(), "file-search"), act(MsgAct::File(a.id.clone())))
                });
                if crate::attachments::can_copy(a) {
                    rows.push((kit::MenuItem::new(crate::attachments::copy_label(a), "copy"), act(MsgAct::CopyFile(a.id.clone()))));
                }
                if !a.resident {
                    rows.push((kit::MenuItem::new(t::dialog_open(), "external"), act(MsgAct::Act(timeline::Act::OpenFile(a.id.clone())))));
                }
            }
            rows.push((kit::MenuItem::divider(), MenuAct::Nothing));
        }
        if !dissolved {
            let unique: std::collections::HashSet<&str> = m.reactions.iter().map(|r| r.emoji.as_str()).collect();
            if unique.len() < 8 && self.store.borrow().can_react(&chat) {
                rows.push((kit::MenuItem::new(t::msg_react(), "smile-face"), act(MsgAct::Act(timeline::Act::React))));
            }
            rows.push((kit::MenuItem::new(t::msg_reply(), "reply"), act(MsgAct::Act(timeline::Act::Reply))));
            if timeline::can_thread(&self.forum.rows_ctx, &self.store.borrow(), &chat, &m) {
                rows.push((kit::MenuItem::thread(t::thread_reply()), act(MsgAct::Act(timeline::Act::Thread))));
            }
            if self.can_pin_here(&chat) {
                rows.push(if self.pins.pinned(&id) {
                    (kit::MenuItem::new(t::msg_unpin(), "x"), act(MsgAct::Pin(false)))
                } else {
                    (kit::MenuItem::new(t::msg_pin(), "pin"), act(MsgAct::Pin(true)))
                });
            }
            let commands = self.command_names();
            if m.mine && crate::data::editable(&m, commands.as_deref()) {
                rows.push((kit::MenuItem::new(t::msg_edit(), "edit"), act(MsgAct::Act(timeline::Act::Edit))));
            }
            rows.extend(self.bot_menu_row(super::BotTarget::Message(id.clone())));
        }
        if !m.content.is_empty() {
            // Beside a file's own copy, a bare "Copy" would not say which it takes.
            let copy_text = if m.attachments.is_empty() { t::msg_copy() } else { t::msg_copy_text() };
            let plain = strip_markdown(&m.content);
            if plain == m.content.trim() {
                rows.push((kit::MenuItem::new(copy_text.clone(), "copy"), act(MsgAct::Copy(m.content.clone()))));
            } else {
                rows.push((kit::MenuItem::new(copy_text.clone(), "copy"), act(MsgAct::Copy(plain))));
                rows.push((
                    kit::MenuItem::new(copy_text, "file-code").hint(Some(t::msg_copy_markdown().to_string())),
                    act(MsgAct::Copy(m.content.clone())),
                ));
            }
        }
        // Only what others wrote: each reader translates the original with their own models.
        // One item covers the text and its web preview.
        if !m.mine && backend::translate::translator().is_some() {
            let tr = self.translations.borrow();
            let text = vector_translate::has_words(&m.content);
            let preview = m.preview_metadata.as_ref().is_some_and(|meta| {
                let (title, desc) = crate::linkcard::texts(meta);
                (vector_translate::has_words(&title) || vector_translate::has_words(&desc))
                    && (tr.preview_shown(&id) || tr.preview_foreign(&id) || !backend::translate::has_lid())
            });
            if text || preview {
                let shown = tr.shown(&id) || tr.preview_shown(&id);
                let item = if shown { kit::MenuItem::new(t::msg_translate_hide(), "x") } else { kit::MenuItem::new(t::msg_translate(), "globe") };
                let act_for = if text { timeline::Act::Translate(crate::translation::Act::Toggle) } else { timeline::Act::PreviewTranslate(crate::translation::Act::Toggle) };
                rows.push((item, act(MsgAct::Act(act_for))));
            }
        }
        // A voice note's transcript translates on its own, apart from any text beside it.
        if !m.mine && backend::translate::translator().is_some() {
            let media = self.media.borrow();
            let voice = m.attachments.iter().find(|a| {
                media.audio.transcripts.get(&a.id).is_some_and(|t| matches!(&t.phase, crate::transcript::Phase::Ready { sections, .. } if !sections.is_empty()))
            });
            if let Some(a) = voice {
                let shown = self.translations.borrow().shown(&crate::translation::voice_key(&a.id));
                let item = if shown { kit::MenuItem::new(t::msg_translate_hide(), "x") } else { kit::MenuItem::new(t::msg_translate(), "globe") };
                rows.push((item, act(MsgAct::Act(timeline::Act::Audio(a.id.clone(), crate::audio::Act::Translate(crate::translation::Act::Toggle))))));
            }
        }
        let later_from_them = {
            let store = self.store.borrow();
            store.chat(&chat).is_some_and(|c| {
                c.messages
                    .iter()
                    .position(|x| x.id == id)
                    .is_some_and(|at| c.messages[at..].iter().any(|x| !x.mine))
            })
        };
        if later_from_them {
            rows.push((kit::MenuItem::new(t::msg_mark_unread(), "eye-off"), act(MsgAct::Unread)));
        }
        rows.push((kit::MenuItem::new(t::msg_copy_link(), "share"), act(MsgAct::Link)));
        if self.advanced() && !self.store.borrow().stream_hidden(&id) {
            rows.push((kit::MenuItem::new(t::copy_id_message(), "channel-hash"), MenuAct::CopyId(id.clone(), t::copy_id_message_done())));
        }
        if !self.live {
            if m.mine || community.is_none() {
                rows.push((kit::MenuItem::divider(), MenuAct::Nothing));
                rows.push((kit::MenuItem::new(t::msg_delete(), "trash").danger(), act(MsgAct::Delete { limited: false, attachments: false })));
            }
            return self.show_menu(at, rows, cx);
        }
        let rx = backend::run(backend::actions::delete_options(id.clone()));
        cx.spawn(async move |this, cx| {
            let opts = rx.await.unwrap_or_default();
            this.update(cx, |this, cx| {
                if this.open.as_ref() != Some(&chat) {
                    return;
                }
                let act = |a: MsgAct| MenuAct::Msg(id.clone(), a);
                let delete = if opts.mine {
                    let label = if opts.limited { t::msg_delete_limited() } else { t::msg_delete() };
                    Some((label, act(MsgAct::Delete { limited: opts.limited, attachments: opts.attachments })))
                } else if community.is_none() {
                    Some((t::msg_delete(), act(MsgAct::Delete { limited: false, attachments: false })))
                } else if opts.hide && !dissolved {
                    Some((t::msg_hide(), act(MsgAct::Hide)))
                } else {
                    None
                };
                if let Some((label, a)) = delete {
                    rows.push((kit::MenuItem::divider(), MenuAct::Nothing));
                    rows.push((kit::MenuItem::new(label, "trash").danger(), a));
                }
                this.show_menu(at, rows, cx);
            })
            .ok();
        })
        .detach();
    }

    /// The hover toolbar's delete row for `id`, asked of the backend once per message.
    pub(super) fn want_delete_meta(&mut self, id: &str, cx: &mut Context<Self>) {
        if !self.live || self.delete_meta.borrow().contains_key(id) {
            return;
        }
        let Some(m) = self.message(id) else { return };
        let in_community = self.open.as_deref().is_some_and(|c| self.store.borrow().community_of(c).is_some());
        if !(m.mine || in_community) || m.pending || m.failed {
            return;
        }
        let rx = backend::run(backend::actions::delete_options(id.to_string()));
        let (meta, id) = (self.delete_meta.clone(), id.to_string());
        cx.spawn(async move |this, cx| {
            let Ok(opts) = rx.await else { return };
            meta.borrow_mut().insert(id.clone(), opts);
            this.update(cx, |this, cx| {
                this.media.borrow_mut().touch(&id);
                crate::pane::notify_keyed(&this.panes.timeline, cx);
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn message_menu_act(&mut self, id: String, act: MsgAct, window: &mut Window, cx: &mut Context<Self>) {
        match act {
            MsgAct::Act(a) => self.on_act(id, a, window, cx),
            MsgAct::Pin(on) => self.set_pinned(id, on, cx),
            MsgAct::Copy(text) => cx.write_to_clipboard(gpui::ClipboardItem::new_string(text)),
            MsgAct::Unread => self.mark_unread_from(id, cx),
            MsgAct::Link => {
                let Some(chat) = self.open.clone() else { return };
                let community = self.store.borrow().community_of(&chat).map(|c| c.community_id.clone());
                let link = match community {
                    Some(c) => format!("https://vectorapp.io/go#c/{c}/{chat}/{id}"),
                    None => format!("https://vectorapp.io/go#m/{id}"),
                };
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(link));
                self.show_toast(&t::msg_link_copied(), cx);
            }
            MsgAct::File(att) => self.reveal_attachment(id, att, cx),
            MsgAct::CopyFile(att) => self.copy_attachment(id, att, cx),
            MsgAct::HandOut(att, share) => self.hand_out_attachment(id, att, share, cx),
            MsgAct::Delete { limited, attachments } => {
                let mut p = kit::Popup::notice(if limited { t::msg_delete_limited_title() } else { t::msg_delete_title() });
                p.icon = Some("icons/vector_warning.svg");
                p.text = Some(match (limited, attachments) {
                    (false, _) => t::msg_delete_text(),
                    (true, true) => t::msg_delete_limited_file(),
                    (true, false) => t::msg_delete_limited_text(),
                });
                p.confirm = t::dialog_confirm();
                p.cancel = Some(t::dialog_cancel());
                return self.ask(p, PopupAct::Delete { id, failed: false }, window, cx);
            }
            MsgAct::FavGif(url, size) => {
                if let Err(e) = crate::gifstar::toggle(&url, size, None) {
                    vector_core::log_warn!("[GifFavs] {e}");
                    self.show_toast(&t::gif_favourites_full(), cx);
                }
                self.notify_timeline(cx);
            }
            MsgAct::Hide => {
                let mut p = kit::Popup::notice(t::msg_hide_title());
                p.icon = Some("icons/vector_warning.svg");
                p.text = Some(t::msg_hide_text());
                p.confirm = t::dialog_confirm();
                p.cancel = Some(t::dialog_cancel());
                return self.ask(p, PopupAct::Hide(id), window, cx);
            }
        }
        cx.notify();
    }

    pub(super) fn hide_message(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(chat) = self.open.clone().filter(|_| self.live) else { return };
        let rx = backend::run(backend::actions::hide(chat.to_string(), id));
        cx.spawn(async move |this, cx| {
            if let Ok(Err(e)) = rx.await {
                this.update(cx, |this, cx| {
                    let mut p = kit::Popup::notice(t::msg_hide_failed());
                    p.icon = Some("icons/vector_warning.svg");
                    p.text = Some(kit::escape(&e).into());
                    this.popup = Some((p, PopupAct::Notice));
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    /// `markUnreadFrom`: the divider lands above this message and the chat counts it again.
    fn mark_unread_from(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(chat) = self.open.clone() else { return };
        let before = {
            let store = self.store.borrow();
            store.chat(&chat).and_then(|c| {
                let at = c.messages.iter().position(|m| m.id == id)?;
                Some(if at == 0 { String::new() } else { c.messages[at - 1].id.clone() })
            })
        };
        let Some(before) = before else { return };
        self.read_anchor = Some(crate::data::Unread::At(id.clone()));
        if let Some(c) = self.store.borrow_mut().chat_mut(&chat) {
            c.unread_from = id.clone();
            if !self.live {
                c.last_read = before;
            }
        }
        self.refresh_rows(false);
        if !self.live {
            return;
        }
        let rx = backend::run(backend::chatlist::mark_unread_from(chat.to_string(), id));
        cx.spawn(async move |this, cx| {
            let _ = rx.await;
            this.update(cx, |this, cx| this.refresh_unread(cx)).ok();
        })
        .detach();
    }

    /// A downloaded file's place on disk, or a stored one saved where the user picks.
    #[cfg(not(target_family = "wasm"))]
    pub(super) fn copy_attachment(&mut self, msg: String, att: String, cx: &mut Context<Self>) {
        let Some(a) = self.message(&msg).and_then(|m| m.attachments.into_iter().find(|a| a.id == att)) else { return };
        if !crate::attachments::local(&a) {
            return self.fetch_then(msg, a, Self::copy_file, cx);
        }
        self.copy_file(a, cx);
    }

    #[cfg(not(target_family = "wasm"))]
    fn copy_file(&mut self, a: Attachment, cx: &mut Context<Self>) {
        // A held attachment's path names where it would be saved, not a file: its bytes go instead.
        let path = if a.path.is_empty() || a.resident {
            String::new()
        } else {
            let p = std::path::PathBuf::from(&a.path);
            let p = if p.is_absolute() { p } else { self.store.borrow().media_root.join(p) };
            let p = std::path::absolute(&p).unwrap_or(p);
            if p.is_file() { p.to_string_lossy().into_owned() } else { String::new() }
        };
        let hash = vector_core::simd::hex::hex_to_bytes_32_checked(&a.id);
        let ext = a.extension.to_ascii_lowercase();
        if crate::fileclip::is_private() {
            let name = crate::fileclip::named(&a.name, &a.id, &ext);
            let rx = crate::backend::run(crate::fileclip::bytes_of(hash, path));
            cx.spawn(async move |this, cx| {
                let Ok(got) = rx.await else { return };
                this.update(cx, |this, cx| match got {
                    Ok(bytes) => {
                        crate::fileclip::write_private(bytes, name, cx);
                        this.show_toast(&t::msg_file_copied_private(), cx);
                    }
                    Err(e) => this.show_toast(&e, cx),
                })
                .ok();
            })
            .detach();
            return;
        }
        if !path.is_empty() && !vector_core::vcache::is_sealed(std::path::Path::new(&path)) {
            match crate::fileclip::write(vec![path.into()], cx) {
                Ok(()) => self.show_toast(&t::msg_file_copied(), cx),
                Err(e) => self.show_toast(&e, cx),
            }
            return;
        }
        let name = crate::fileclip::named(&a.name, &a.id, &ext);
        let rx = crate::backend::run(crate::fileclip::materialize(hash, path, name));
        cx.spawn(async move |this, cx| {
            let Ok(got) = rx.await else { return };
            this.update(cx, |this, cx| {
                match got.and_then(|p| crate::fileclip::write(vec![p], cx)) {
                    Ok(()) => this.show_toast(&t::msg_file_copied(), cx),
                    Err(e) => this.show_toast(&e, cx),
                }
            })
            .ok();
        })
        .detach();
    }

    /// A custom emoji's cached file, by the same two routes as an attachment: held in memory
    /// under Private Clipboard, else a plain file other apps can paste.
    #[cfg(not(target_family = "wasm"))]
    pub(super) fn copy_emoji(&mut self, path: String, name: String, cx: &mut Context<Self>) {
        let private = crate::fileclip::is_private();
        let held_name = name.clone();
        let rx = crate::backend::run(async move {
            if private {
                let bytes = crate::fileclip::bytes_of(None, path).await?;
                Ok::<_, String>((Some(bytes), None))
            } else {
                Ok((None, Some(crate::fileclip::materialize(None, path, name.clone()).await?)))
            }
        });
        cx.spawn(async move |this, cx| {
            let Ok(got) = rx.await else { return };
            this.update(cx, |this, cx| match got {
                Ok((Some(bytes), _)) => {
                    crate::fileclip::write_private(bytes, held_name, cx);
                    this.show_toast(&t::msg_file_copied_private(), cx);
                }
                Ok((None, Some(file))) => match crate::fileclip::write(vec![file], cx) {
                    Ok(()) => this.show_toast(&t::msg_file_copied(), cx),
                    Err(e) => this.show_toast(&e, cx),
                },
                Ok(_) => {}
                Err(e) => this.show_toast(&e, cx),
            })
            .ok();
        })
        .detach();
    }

    #[cfg(target_family = "wasm")]
    pub(super) fn copy_attachment(&mut self, msg: String, att: String, cx: &mut Context<Self>) {
        let Some(a) = self.message(&msg).and_then(|m| m.attachments.into_iter().find(|a| a.id == att)) else { return };
        self.copy_picture(vector_core::simd::hex::hex_to_bytes_32_checked(&a.id), a.path, cx);
    }

    #[cfg(target_family = "wasm")]
    pub(super) fn copy_emoji(&mut self, path: String, _: String, cx: &mut Context<Self>) {
        self.copy_picture(None, path, cx);
    }

    #[cfg(target_family = "wasm")]
    fn copy_picture(&mut self, hash: Option<[u8; 32]>, path: String, cx: &mut Context<Self>) {
        let pixels = crate::backend::run(async move {
            let bytes = match crate::backend::attachments::bytes(hash, String::new()).await {
                Some(bytes) => bytes,
                None => vector_core::media::read(&path).await?,
            };
            let bytes = vector_core::vcache::unseal(bytes)?;
            let image = crate::media::decode_rgba(&bytes, 8192).ok_or_else(|| t::clip_file_gone().to_string())?;
            let (width, height) = image.dimensions();
            Ok((image.into_raw(), width, height))
        });
        let copied = crate::backend::webpick::copy_image(async move { pixels.await.unwrap_or_else(|_| Err(t::backend_stopped().into())) });
        cx.spawn(async move |this, cx| {
            let copied = copied.await;
            this.update(cx, |this, cx| match copied {
                Ok(()) => this.show_toast(&t::msg_file_copied(), cx),
                Err(e) => this.show_toast(&t::clip_write_failed(e), cx),
            })
            .ok();
        })
        .detach();
    }

    /// Installing needs Vector trusted as a source, which only Settings can grant: say so before the tap lands there.
    #[cfg(target_os = "android")]
    pub(super) fn warn_apk_source(&mut self, extension: &str, cx: &mut Context<Self>) {
        if extension.eq_ignore_ascii_case("apk") && !vector_media::android::storage::can_install_apks() {
            self.show_toast(&t::msg_apk_allow_source(), cx);
        }
    }

    /// A phone's Open or Share: the file as another app can read it, plain for this launch only.
    #[cfg_attr(not(target_os = "android"), allow(unused_variables))]
    pub(super) fn hand_out_attachment(&mut self, msg: String, att: String, share: bool, cx: &mut Context<Self>) {
        #[cfg(target_os = "android")]
        {
            let Some(a) = self.message(&msg).and_then(|m| m.attachments.into_iter().find(|a| a.id == att)) else { return };
            if a.extension.eq_ignore_ascii_case("xdc") && !share {
                return self.open_file(msg, att, cx);
            }
            if !share {
                self.warn_apk_source(&a.extension, cx);
            }
            let path = if a.path.is_empty() || a.resident {
                String::new()
            } else {
                let p = std::path::PathBuf::from(&a.path);
                let p = if p.is_absolute() { p } else { self.store.borrow().media_root.join(p) };
                if p.is_file() { p.to_string_lossy().into_owned() } else { String::new() }
            };
            let plain = !path.is_empty() && !vector_core::vcache::is_sealed(std::path::Path::new(&path));
            let hash = vector_core::simd::hex::hex_to_bytes_32_checked(&a.id);
            let name = crate::fileclip::named(&a.name, &a.id, &a.extension.to_ascii_lowercase());
            let rx = crate::backend::run(async move {
                let file = if plain { std::path::PathBuf::from(path) } else { crate::fileclip::materialize(hash, path, name).await? };
                let file = file.to_string_lossy().into_owned();
                let storage = |f: &str| if share { vector_media::android::storage::share_file(f) } else { vector_media::android::storage::open_file(f) };
                match storage(&file)? {
                    true => Ok(()),
                    false => Err(t::msg_file_gone().to_string()),
                }
            });
            cx.spawn(async move |this, cx| {
                if let Ok(Err(e)) = rx.await {
                    this.update(cx, |this, cx| this.show_toast(&e, cx)).ok();
                }
            })
            .detach();
        }
    }

    pub(super) fn reveal_attachment(&mut self, msg: String, att: String, cx: &mut Context<Self>) {
        let Some(a) = self.message(&msg).and_then(|m| m.attachments.into_iter().find(|a| a.id == att)) else { return };
        if !a.resident && !crate::attachments::local(&a) {
            return self.fetch_then(msg, a, Self::save_file, cx);
        }
        if a.resident {
            return self.save_file(a, cx);
        }
        let path = std::path::PathBuf::from(&a.path);
        let path = if path.is_absolute() { path } else { self.store.borrow().media_root.join(path) };
        cx.reveal_path(&path);
    }

    fn save_file(&mut self, a: Attachment, cx: &mut Context<Self>) {
        let name = if a.name.is_empty() { format!("{}.{}", &a.id[..16.min(a.id.len())], a.extension) } else { a.name };
        self.save_resident(a.id, name, cx);
    }

    /// Fetch an attachment that isn't on this device, then run `then` on it as held.
    fn fetch_then(&mut self, msg: String, mut a: Attachment, then: fn(&mut Self, Attachment, &mut Context<Self>), cx: &mut Context<Self>) {
        let Some(chat) = self.open.clone().filter(|_| self.live) else { return };
        if self.store.borrow().chat(&chat).is_some_and(|c| self.store.borrow().is_request(c)) {
            return self.show_toast(&t::msg_accept_to_download(), cx);
        }
        let id = a.id.clone();
        {
            let mut media = self.media.borrow_mut();
            if !media.started.insert(id.clone()) {
                drop(media);
                return self.show_toast(&t::file_already_downloading(), cx);
            }
            media.failed.remove(&id);
            media.fetching.insert(id.clone(), false);
            media.touch(&id);
        }
        self.notify_timeline(cx);
        let session = vector_core::db::current_session_id();
        let playing = self.media.borrow().clips.get(&id).and_then(|s| s.ready()).cloned();
        let rx = backend::run(backend::attachments::fetch(chat.to_string(), msg, id.clone(), playing));
        cx.spawn(async move |this, cx| {
            let got = rx.await.ok().flatten();
            this.update(cx, |this, cx| {
                let wanted = {
                    let mut media = this.media.borrow_mut();
                    media.started.remove(&id);
                    media.touch(&id);
                    media.fetching.remove(&id).is_some()
                };
                this.notify_timeline(cx);
                // Cancelled from its ring.
                if !wanted {
                    return;
                }
                // Another account's file must not reach this one's clipboard or folders.
                if session != vector_core::db::current_session_id() {
                    return;
                }
                match got {
                    Some(hash) => {
                        a.id = hash;
                        a.resident = true;
                        a.path = String::new();
                        then(this, a, cx);
                    }
                    None => this.show_toast(&t::file_download_failed(), cx),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

type Spot = (usize, usize);

/// `` ```[^\n]*\n([\s\S]*?)\n?``` ``
fn fence_at(t: &str, p: usize) -> Option<(usize, Spot)> {
    let info = lit(t, p, "```")?;
    let s = info + memchr::memchr(b'\n', &t.as_bytes()[info..])? + 1;
    let j = s + memchr::memmem::find(&t.as_bytes()[s..], b"```")?;
    let body_end = if j > s && t.as_bytes()[j - 1] == b'\n' { j - 1 } else { j };
    Some((j + 3, (s, body_end)))
}

/// `` `([^`]+)` ``
fn code_at(t: &str, p: usize) -> Option<(usize, Spot)> {
    let s = lit(t, p, "`")?;
    let e = s + memchr::memchr(b'`', &t.as_bytes()[s..])?;
    (e > s).then_some((e + 1, (s, e)))
}

/// `\[([^\]]{min,})\]\([^)]*\)`
fn link_at(t: &str, p: usize, min: usize) -> Option<(usize, Spot)> {
    let s = lit(t, p, "[")?;
    let e = s + memchr::memchr(b']', &t.as_bytes()[s..])?;
    let open = lit(t, e + 1, "(").filter(|_| e - s >= min)?;
    let shut = open + memchr::memchr(b')', &t.as_bytes()[open..])?;
    Some((shut + 1, (s, e)))
}

/// `{d}(\S(?:[^{x}]*\S)?){d}` where `x` is the delimiter's char.
fn wrapped_at(t: &str, p: usize, d: &str) -> Option<(usize, Spot)> {
    let a = lit(t, p, d)?;
    let first = next(t, a).filter(|c| !c.is_whitespace())?;
    let a1 = a + first.len_utf8();
    let x = d.as_bytes()[0];
    let r = memchr::memchr(x, &t.as_bytes()[a1..]).map_or(t.len(), |i| a1 + i);
    let upto = next(t, r).map_or(r, |c| r + c.len_utf8());
    // The longest inner run that ends on a non-space just before the closing mark.
    let long = t[a1..upto].char_indices().rev().find_map(|(i, c)| {
        let x = a1 + i + c.len_utf8();
        (!c.is_whitespace()).then(|| lit(t, x, d)).flatten().map(|e| (e, (a, x)))
    });
    long.or_else(|| lit(t, a1, d).map(|e| (e, (a, a1))))
}

/// `(^|[^A-Za-z0-9_]){mark}(\S(?:[^_]*\S)?){mark}`: what came before, and the inner text.
fn under_at(t: &str, p: usize, mark: &str) -> Option<(usize, (Spot, Spot))> {
    let start = (p == 0).then(|| wrapped_at(t, p, mark).map(|(e, inner)| (e, ((p, p), inner)))).flatten();
    start.or_else(|| {
        let c = next(t, p).filter(|c| !(c.is_ascii_alphanumeric() || *c == '_'))?;
        let q = p + c.len_utf8();
        wrapped_at(t, q, mark).map(|(e, inner)| (e, ((p, q), inner)))
    })
}

fn line_start(t: &str, p: usize) -> bool {
    p == 0 || t.as_bytes().get(p - 1) == Some(&b'\n')
}

fn blanks(t: &str, p: usize) -> usize {
    p + t.as_bytes()[p..].iter().take_while(|&&b| b == b' ' || b == b'\t').count()
}

/// `(?m)^[ \t]*#{1,6}[ \t]+`
fn heading_at(t: &str, p: usize) -> Option<(usize, ())> {
    if !line_start(t, p) {
        return None;
    }
    let h = blanks(t, p);
    let n = t.as_bytes()[h..].iter().take_while(|&&b| b == b'#').count();
    let e = blanks(t, h + n);
    ((1..=6).contains(&n) && e > h + n).then_some((e, ()))
}

/// `(?m)^[ \t]*>[ \t]?`
fn quote_at(t: &str, p: usize) -> Option<(usize, ())> {
    if !line_start(t, p) {
        return None;
    }
    let q = lit(t, blanks(t, p), ">")?;
    Some((q + matches!(t.as_bytes().get(q), Some(b' ' | b'\t')) as usize, ()))
}

/// `(?m)^[ \t]*(?:-(?:[ \t]*-){2,}|\*(?:[ \t]*\*){2,}|_(?:[ \t]*_){2,})[ \t]*$`
fn rule_at(t: &str, p: usize) -> Option<(usize, ())> {
    if !line_start(t, p) {
        return None;
    }
    let end = memchr::memchr(b'\n', &t.as_bytes()[p..]).map_or(t.len(), |i| p + i);
    let line = &t.as_bytes()[blanks(t, p).min(end)..end];
    let &c = line.first().filter(|c| matches!(c, b'-' | b'*' | b'_'))?;
    let ok = line.iter().all(|&b| b == c || b == b' ' || b == b'\t') && line.iter().filter(|&&b| b == c).count() >= 3;
    ok.then_some((end, ()))
}

/// Where `under_at` can next start: a char just before an underscore, or the very start.
fn under_from(t: &str, p: usize) -> Option<usize> {
    if p == 0 && t.starts_with('_') {
        return Some(0);
    }
    let q = p + 1 + memchr::memchr(b'_', t.as_bytes().get(p + 1..)?)?;
    Some(q - crate::scan::prev(t, q).map_or(0, char::len_utf8))
}

/// The next line start at or after `p`.
fn line_from(t: &str, p: usize) -> Option<usize> {
    if p == 0 {
        return Some(0);
    }
    Some(p + memchr::memchr(b'\n', t.as_bytes().get(p - 1..)?)?)
}

/// `stripMarkdownToPlain`: what the message reads as, its markdown dropped.
pub(super) fn strip_markdown(content: &str) -> String {
    let keep = |out: &mut String, t: &str, (a, b): Spot| *out += &t[a..b];
    let mut t = replace_from(content, lead(b"`"), fence_at, keep);
    t = replace_from(&t, lead(b"`"), code_at, keep);
    t = replace_from(&t, lead(b"!"), |t, p| lit(t, p, "!").and_then(|q| link_at(t, q, 0)), keep);
    t = replace_from(&t, lead(b"["), |t, p| link_at(t, p, 1), keep);
    t = replace_from(&t, lead(b"*"), |t, p| wrapped_at(t, p, "**"), keep);
    t = replace_from(&t, lead(b"*"), |t, p| wrapped_at(t, p, "*"), keep);
    // Underscore emphasis is never intraword, so snake_case survives.
    for mark in ["__", "_"] {
        let mut out = String::with_capacity(t.len());
        let mut last = 0;
        for (s, e, (lead, inner)) in matches_from(&t, under_from, |t, p| under_at(t, p, mark)) {
            if next(&t, e).is_some_and(|ch| ch.is_ascii_alphanumeric() || ch == '_') {
                continue;
            }
            out += &t[last..s];
            out += &t[lead.0..lead.1];
            out += &t[inner.0..inner.1];
            last = e;
        }
        out += &t[last..];
        t = out;
    }
    t = replace_from(&t, lead(b"~"), |t, p| wrapped_at(t, p, "~~"), keep);
    t = replace_from(&t, lead(b"|"), |t, p| wrapped_at(t, p, "||"), keep);
    for at in [heading_at, quote_at, rule_at] {
        t = replace_from(&t, line_from, at, |_, _, ()| {});
    }
    vector_core::notify::strip_ansi(&t).trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::strip_markdown;

    fn regex_strip(content: &str) -> String {
        static RULES: std::sync::LazyLock<Vec<(regex::Regex, &'static str)>> = std::sync::LazyLock::new(|| {
            [
                (r"```[^\n]*\n([\s\S]*?)\n?```", "$1"),
                (r"`([^`]+)`", "$1"),
                (r"!\[([^\]]*)\]\([^)]*\)", "$1"),
                (r"\[([^\]]+)\]\([^)]*\)", "$1"),
                (r"\*\*(\S(?:[^*]*\S)?)\*\*", "$1"),
                (r"\*(\S(?:[^*]*\S)?)\*", "$1"),
            ]
            .into_iter()
            .map(|(r, s)| (regex::Regex::new(r).unwrap(), s))
            .collect()
        });
        static UNDER: std::sync::LazyLock<[regex::Regex; 2]> = std::sync::LazyLock::new(|| {
            [
                regex::Regex::new(r"(^|[^A-Za-z0-9_])__(\S(?:[^_]*\S)?)__").unwrap(),
                regex::Regex::new(r"(^|[^A-Za-z0-9_])_(\S(?:[^_]*\S)?)_").unwrap(),
            ]
        });
        static TAIL: std::sync::LazyLock<Vec<regex::Regex>> = std::sync::LazyLock::new(|| {
            [
                r"~~(\S(?:[^~]*\S)?)~~",
                r"\|\|(\S(?:[^|]*\S)?)\|\|",
                r"(?m)^[ \t]*#{1,6}[ \t]+",
                r"(?m)^[ \t]*>[ \t]?",
                r"(?m)^[ \t]*(?:-(?:[ \t]*-){2,}|\*(?:[ \t]*\*){2,}|_(?:[ \t]*_){2,})[ \t]*$",
            ]
            .into_iter()
            .map(|r| regex::Regex::new(r).unwrap())
            .collect()
        });
        let mut t = content.to_string();
        for (re, with) in RULES.iter() {
            t = re.replace_all(&t, *with).into_owned();
        }
        // Underscore emphasis is never intraword, so snake_case survives.
        for re in UNDER.iter() {
            let mut out = String::with_capacity(t.len());
            let mut last = 0;
            for c in re.captures_iter(&t) {
                let whole = c.get(0).unwrap();
                if t[whole.end()..].chars().next().is_some_and(|ch| ch.is_ascii_alphanumeric() || ch == '_') {
                    continue;
                }
                out.push_str(&t[last..whole.start()]);
                out.push_str(&c[1]);
                out.push_str(&c[2]);
                last = whole.end();
            }
            out.push_str(&t[last..]);
            t = out;
        }
        for (i, re) in TAIL.iter().enumerate() {
            t = re.replace_all(&t, if i < 2 { "$1" } else { "" }).into_owned();
        }
        vector_core::notify::strip_ansi(&t).trim().to_string()
    }


    #[test]
    fn scanners_strip_as_the_regexes_did() {
        const PARTS: &[&str] = &[
            "```", "```rust\n", "\n", "`", "``", "*", "**", "_", "__", "~~", "||", "[", "]", "(", ")", "!", "#", "##", " ", "\t",
            ">", "-", "a", "bc", "x_y", "é", "\u{3000}", "1", ".", "\x1b[31m", "---", "* * *",
        ];
        let mut seed = 0x0dd_ba11u64;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        for _ in 0..40_000 {
            let s: String = (0..1 + next() % 16).map(|_| PARTS[(next() % PARTS.len() as u64) as usize]).collect();
            assert_eq!(strip_markdown(&s), regex_strip(&s), "{s:?}");
        }
    }

    #[test]
    fn strips_like_the_web_client() {
        assert_eq!(strip_markdown("**bold** and _it_ in snake_case_name"), "bold and it in snake_case_name");
        assert_eq!(strip_markdown("# Title\n> quoted\n---\n`code`"), "Title\nquoted\n\ncode");
        assert_eq!(strip_markdown("2 * 3 * 4"), "2 * 3 * 4");
        assert_eq!(strip_markdown("[site](https://x.y) ||secret||"), "site secret");
    }
}
