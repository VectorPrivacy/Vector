//! The overlay's composer works as the window's does: files wait as tiles, `/` opens the chat's
//! commands, and the emoji button lends it the window's own picker.

use std::cell::RefCell;
use std::rc::Rc;
use web_time::Instant;

use gpui::prelude::*;
use gpui::{AnyElement, Context, Entity, Focusable, SharedString, Window, div, px};

use super::{Overlay, Toast, ToastKind, app, toast_key};
use crate::commands::Route;
use crate::composer::Nav;
use crate::filepreview::FilePreview;

#[derive(Default)]
pub(crate) struct Compose {
    pub commands: crate::commands::Picker,
    /// A bot command's arguments, filled in pills where the field was.
    pub form: Option<Entity<crate::cmdform::CommandForm>>,
    /// The list drew while the chat's commands were still loading: it reads them again once in.
    awaiting: bool,
    pub staged: Vec<crate::staged::Staged>,
    /// Drafts of chats since left: their files and words, back in the composer with their chat.
    waiting: std::collections::HashMap<String, (Vec<crate::staged::Staged>, String)>,
    seq: u64,
    pub models: Rc<RefCell<crate::model3d::stage::Models>>,
    /// The staged file open in its editor.
    pub preview: Option<Entity<FilePreview>>,
    /// The emoji picker's last open or close, for its slide.
    pub picker_at: Option<Instant>,
    /// The `:shortcode` list over the field.
    pub shortcode: Option<crate::shortcodes::Popup>,
    pub translating: Vec<crate::ui::translate_ops::Translating>,
}

impl Overlay {
    /// Hooks the composer, and the picker it borrows, to this overlay: once, with its window.
    pub(super) fn wire_composer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let input = self.composer.clone();
        self.fields.push(cx.subscribe_in(&input, window, |o, _, _: &crate::composer::InputChanged, _, cx| {
            let text = o.composer.read(cx).text().to_string();
            o.update_commands(&text, cx);
            o.update_shortcode(&text, cx);
        }));
        self.fields.push(cx.subscribe_in(&input, window, |o, _, nav: &Nav, window, cx| o.composer_nav(*nav, window, cx)));
        self.fields.push(cx.subscribe_in(&input, window, |o, _, p: &crate::composer::Pasted, window, cx| o.pasted(p, window, cx)));
        if let Some(mut rx) = self.compose.models.borrow_mut().take_wake() {
            cx.spawn(async move |this, cx| {
                use futures::StreamExt;
                while rx.next().await.is_some() {
                    let woke = this.update(cx, |o, cx| {
                        if let Some(fp) = &o.compose.preview {
                            fp.update(cx, |_, cx| cx.notify());
                        }
                        cx.notify();
                    });
                    if crate::kit::update_ended(&woke, &this) {
                        break;
                    }
                }
            })
            .detach();
        }
        let Some(a) = app().and_then(|a| a.upgrade()) else { return };
        let picker = a.read(cx).overlay_picker();
        self.fields.push(cx.subscribe_in(&picker, window, |o, p, crate::picker::Picked(emoji, shift), window, cx| {
            if !p.read(cx).for_overlay {
                return;
            }
            if let Some(a) = app().and_then(|a| a.upgrade()) {
                a.update(cx, |a, cx| a.overlay_bump_emoji(emoji, None, cx));
            }
            let plain = crate::emoji::plain_text_symbols(emoji).into_owned();
            o.composer.update(cx, |i, cx| i.insert_spaced(&plain, window, cx));
            if !*shift {
                o.close_picker(window, cx);
            }
        }));
        self.fields.push(cx.subscribe_in(&picker, window, |o, p, crate::picker::PickedCustom(code, url, shift), window, cx| {
            if !p.read(cx).for_overlay {
                return;
            }
            let literal = format!(":{code}:");
            if let Some(a) = app().and_then(|a| a.upgrade()) {
                a.update(cx, |a, cx| a.overlay_bump_emoji(&literal, Some((code, url)), cx));
            }
            o.composer.update(cx, |i, cx| i.insert_spaced(&literal, window, cx));
            if !*shift {
                o.close_picker(window, cx);
            }
        }));
        self.fields.push(cx.subscribe_in(&picker, window, |o, p, crate::picker::PickedText(face, shift, recents), window, cx| {
            if !p.read(cx).for_overlay {
                return;
            }
            if let Some(a) = app().and_then(|a| a.upgrade()) {
                a.read(cx).overlay_kaomoji_recents(recents.clone());
            }
            o.composer.update(cx, |i, cx| i.insert_spaced(face, window, cx));
            if !*shift {
                o.close_picker(window, cx);
            }
        }));
        // A GIF alone in the draft sends at once; beside words it waits for Enter.
        self.fields.push(cx.subscribe_in(&picker, window, |o, p, crate::picker::PickedGif(url), window, cx| {
            if !p.read(cx).for_overlay {
                return;
            }
            let was_empty = o.composer.read(cx).text().trim().is_empty();
            o.composer.update(cx, |i, cx| i.insert_spaced(url, window, cx));
            o.close_picker(window, cx);
            if was_empty {
                o.composer.update(cx, |i, cx| i.submit(window, cx));
            }
        }));
        self.fields.push(cx.subscribe_in(&picker, window, |o, p, _: &crate::picker::Dismissed, window, cx| {
            if p.read(cx).for_overlay {
                o.close_picker(window, cx);
            }
        }));
    }

    pub(super) fn toggle_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.emoji_open {
            return self.close_picker(window, cx);
        }
        // The press that dismissed it by landing outside is the same one that would reopen it.
        if self.compose.picker_at.is_some_and(|at| at.elapsed() < std::time::Duration::from_millis(200)) {
            return;
        }
        let Some(a) = app().and_then(|a| a.upgrade()) else { return };
        self.emoji_open = true;
        self.compose.picker_at = Some(Instant::now());
        a.update(cx, |a, cx| a.overlay_open_picker(window, cx));
        cx.notify();
    }

    pub(super) fn close_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.emoji_open {
            return;
        }
        self.emoji_open = false;
        self.compose.picker_at = Some(Instant::now());
        if let Some(a) = app().and_then(|a| a.upgrade()) {
            a.update(cx, |a, cx| a.overlay_close_picker(cx));
        }
        window.focus(&self.composer.focus_handle(cx), cx);
        cx.notify();
    }

    /// The picker over the composer, sliding up as it fades in and back down as it goes.
    pub(super) fn picker_view(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let k = self.compose.picker_at.map_or(1., |at| (at.elapsed().as_secs_f32() / 0.3).min(1.));
        if !self.emoji_open && k >= 1. {
            return None;
        }
        if k < 1. {
            window.request_animation_frame();
        }
        let (slide, fade) = (crate::kit::bezier(0.4, 0., 0.2, 1.)(k), crate::kit::bezier(0.25, 0.1, 0.25, 1.)(k));
        let (slide, fade) = if self.emoji_open { (slide, fade) } else { (1. - slide, 1. - fade) };
        let picker = app().and_then(|a| a.upgrade())?.read(cx).overlay_picker();
        let el = crate::picker::sliding(&picker, slide, fade, window);
        Some(gpui::pass_through(el, !self.emoji_open).into_any_element())
    }

    /// The draft's `/` state, read on every edit: the list, or the next argument's hint.
    fn update_commands(&mut self, text: &str, cx: &mut Context<Self>) {
        let (Some(chat), Some(a)) = (self.chat.clone(), app().and_then(|a| a.upgrade())) else { return };
        let was_open = self.compose.commands.view.is_some();
        if text.starts_with('/') {
            a.update(cx, |a, cx| a.load_commands_for(chat.clone().into(), !was_open, cx));
        }
        let (colors, loading) = {
            let a = a.read(cx);
            let name = text.strip_prefix('/').map(|t| t.split(char::is_whitespace).next().unwrap_or(""));
            let colors = a.text_effects().then(|| name.is_some_and(|n| a.with_chat_commands(&chat, &mut self.compose.commands, |p, ctx| p.system_owns(ctx, n))));
            a.with_chat_commands(&chat, &mut self.compose.commands, |p, ctx| p.on_input(ctx, text));
            (colors, a.commands_loading(&chat))
        };
        self.compose.awaiting = loading && text.starts_with('/');
        let (list, hint) = (self.compose.commands.is_list(), self.compose.commands.is_hint());
        self.composer.update(cx, |i, cx| {
            if i.set_colors(colors) {
                cx.notify();
            }
            i.set_nav(list);
            i.set_chip(hint);
        });
        cx.notify();
    }

    /// Commands that were loading when the list drew have landed: the list reads them.
    pub(super) fn commands_landed(&mut self, cx: &mut Context<Self>) {
        if !self.compose.awaiting {
            return;
        }
        let (Some(chat), Some(a)) = (self.chat.clone(), app().and_then(|a| a.upgrade())) else { return };
        if a.read(cx).commands_loading(&chat) {
            return self.wake_in(std::time::Duration::from_millis(200), cx);
        }
        let text = self.composer.read(cx).text().to_string();
        self.update_commands(&text, cx);
    }

    /// The draft's `:` state, read on every edit, as the window's composer reads it.
    fn update_shortcode(&mut self, text: &str, cx: &mut Context<Self>) {
        let Some(a) = app().and_then(|a| a.upgrade()) else { return };
        let busy = self.compose.commands.is_list() || self.compose.commands.is_hint();
        let caret = self.composer.read(cx).caret();
        let popup = if busy {
            None
        } else {
            let a = a.read(cx);
            crate::shortcodes::suggest(text, caret, a.overlay_picker().read(cx), a.emoticons)
        };
        let (was, open) = (self.compose.shortcode.is_some(), popup.is_some());
        self.compose.shortcode = popup;
        if was || open {
            self.composer.update(cx, |i, _| i.set_nav(open || self.compose.commands.is_list()));
            cx.notify();
        }
    }

    fn pick_shortcode(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(p) = self.compose.shortcode.take() else { return };
        let Some(cell) = p.items.get(i).cloned() else { return };
        self.composer.update(cx, |input, cx| {
            input.set_nav(false);
            let caret = input.caret();
            input.replace(p.start..caret, &crate::shortcodes::insert(&cell), window, cx);
        });
        if let Some(a) = app().and_then(|a| a.upgrade()) {
            a.update(cx, |a, cx| match &cell {
                crate::picker::Cell::Stock(e) => a.overlay_bump_emoji(e.emoji, None, cx),
                crate::picker::Cell::Custom(e) => a.overlay_bump_emoji(&format!(":{}:", e.code), Some((&e.code, &e.url)), cx),
            });
        }
        window.focus(&self.composer.focus_handle(cx), cx);
        cx.notify();
    }

    /// The `:shortcode` list over the composer.
    pub(super) fn shortcode_popup(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let p = self.compose.shortcode.as_ref()?;
        let (media, _) = app().and_then(|a| a.upgrade())?.read(cx).overlay_media();
        let me = cx.entity().downgrade();
        Some(crate::shortcodes::view(
            p,
            &mut media.borrow_mut(),
            Rc::new(move |i, w, cx| {
                me.update(cx, |o, cx| o.pick_shortcode(i, w, cx)).ok();
            }),
        ))
    }

    /// Back's steps inside the composer: its form, its lists, then a selection.
    /// Files wait in the composer, or words do: closing a phone's overlay keeps them.
    pub(crate) fn has_draft(&self, cx: &gpui::App) -> bool {
        self.has_files() || !self.compose.waiting.is_empty() || !self.composer.read(cx).text().trim().is_empty()
    }

    fn has_files(&self) -> bool {
        self.compose.staged.iter().any(|s| s.live())
    }

    /// Every file no longer waits, in this chat or another: what was held of them goes.
    pub(super) fn discard_files(&mut self, cx: &mut gpui::App) {
        self.compose.preview = None;
        let waiting = std::mem::take(&mut self.compose.waiting).into_values().flat_map(|(files, _)| files);
        // One on its way out may be sending still.
        for s in std::mem::take(&mut self.compose.staged).into_iter().chain(waiting).filter(|s| s.live()) {
            let path = s.preview.update(cx, |p, _| {
                p.discard();
                p.path().to_path_buf()
            });
            crate::backend::archive::forget(&path);
        }
    }

    /// The game ends, and the draft made over it with it.
    pub(super) fn discard_draft(&mut self, cx: &mut Context<Self>) {
        self.discard_files(cx);
        self.compose.form = None;
        self.composer.update(cx, |i, cx| i.set_text("", cx));
        self.staged_changed(cx);
    }

    /// The open chat's draft is in the composer again.
    pub(super) fn restage(&mut self, cx: &mut Context<Self>) {
        let (files, words) = self.draft_key().and_then(|c| self.compose.waiting.remove(&c)).unwrap_or_default();
        self.compose.staged = files;
        self.composer.update(cx, |i, cx| i.set_text(&words, cx));
        self.staged_changed(cx);
    }

    pub(super) fn back_composer(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.compose.form.is_some() {
            self.exit_command_form(false, window, cx);
        } else if self.compose.shortcode.is_some() || self.compose.commands.is_list() || self.compose.commands.is_hint() {
            self.composer_nav(Nav::Close, window, cx);
        } else {
            return self.composer.focus_handle(cx).is_focused(window) && self.composer.update(cx, |i, cx| i.drop_selection(cx));
        }
        true
    }

    fn composer_nav(&mut self, nav: Nav, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(p) = self.compose.shortcode.as_mut() {
            let n = p.items.len().max(1);
            match nav {
                Nav::Up => p.active = (p.active + n - 1) % n,
                Nav::Down => p.active = (p.active + 1) % n,
                Nav::Pick => {
                    let i = p.active;
                    return self.pick_shortcode(i, window, cx);
                }
                Nav::Close => {
                    self.compose.shortcode = None;
                    self.composer.update(cx, |i, _| i.set_nav(false));
                }
            }
            return cx.notify();
        }
        let (Some(chat), Some(a)) = (self.chat.clone(), app().and_then(|a| a.upgrade())) else { return };
        let text = self.composer.read(cx).text().to_string();
        let commands = &mut self.compose.commands;
        if commands.is_hint() {
            match nav {
                Nav::Pick => {
                    if let Some(v) = commands.first_choice() {
                        self.choose_command(v, window, cx);
                    }
                }
                Nav::Close => {
                    commands.suppress(&text);
                    self.composer.update(cx, |i, _| i.set_chip(false));
                    cx.notify();
                }
                _ => {}
            }
            return;
        }
        if !commands.is_list() {
            return;
        }
        match nav {
            Nav::Up => a.read(cx).with_chat_commands(&chat, commands, |p, ctx| p.move_active(ctx, &text, -1)),
            Nav::Down => a.read(cx).with_chat_commands(&chat, commands, |p, ctx| p.move_active(ctx, &text, 1)),
            Nav::Pick => {
                let i = commands.active;
                self.pick_command(i, window, cx);
            }
            Nav::Close => {
                commands.close();
                self.composer.update(cx, |i, _| i.set_nav(false));
            }
        }
        cx.notify();
    }

    fn pick_command(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(cmd), Some(chat)) = (self.compose.commands.row(i), self.chat.clone()) else { return };
        let (text, send) = self.compose.commands.select(&chat, &cmd);
        if !cmd.is_system() && !send {
            self.composer.update(cx, |input, cx| {
                input.set_nav(false);
                input.clear(window, cx);
            });
            return self.open_command_form(cmd, chat, window, cx);
        }
        self.composer.update(cx, |input, cx| {
            input.set_nav(false);
            let len = input.text().len();
            input.replace(0..len, if send { "" } else { &text }, window, cx);
        });
        window.focus(&self.composer.focus_handle(cx), cx);
        if send {
            self.send(text, cx);
        } else {
            let draft = self.composer.read(cx).text().to_string();
            self.update_commands(&draft, cx);
        }
        cx.notify();
    }

    fn choose_command(&mut self, value: String, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.composer.read(cx).text().to_string();
        let next = crate::commands::Picker::insert_choice(&text, &value);
        self.composer.update(cx, |input, cx| {
            let len = input.text().len();
            input.replace(0..len, &next, window, cx);
        });
        window.focus(&self.composer.focus_handle(cx), cx);
        let draft = self.composer.read(cx).text().to_string();
        self.update_commands(&draft, cx);
    }

    fn open_command_form(&mut self, cmd: crate::commands::Cmd, chat: String, window: &mut Window, cx: &mut Context<Self>) {
        let members = app().and_then(|a| a.upgrade()).map(|a| a.read(cx).command_members_of(&chat)).unwrap_or_default();
        let form = cx.new(|cx| crate::cmdform::CommandForm::new(cmd, chat, members, window, cx));
        cx.subscribe_in(&form, window, |o, _, e: &crate::cmdform::Event, window, cx| match e {
            crate::cmdform::Event::Exit => o.exit_command_form(false, window, cx),
            crate::cmdform::Event::Submit(text) => {
                let text = text.clone();
                o.exit_command_form(true, window, cx);
                o.send(text, cx);
            }
            crate::cmdform::Event::Refused(why) => {
                let why = why.clone();
                if let Some(a) = app().and_then(|a| a.upgrade()) {
                    a.update(cx, |a, cx| a.show_toast(&why, cx));
                }
            }
            crate::cmdform::Event::Run { args, files } => {
                let (args, files) = (args.clone(), files.clone());
                let Some((chat, cmd)) = o.compose.form.as_ref().map(|f| (f.read(cx).chat.clone(), f.read(cx).cmd.clone())) else { return };
                o.exit_command_form(false, window, cx);
                if let Some(a) = app().and_then(|a| a.upgrade()) {
                    a.update(cx, |a, cx| a.run_private_command_in(chat, cmd.bot, cmd.name, args, files, cx));
                }
            }
        })
        .detach();
        self.close_picker(window, cx);
        self.compose.form = Some(form.clone());
        form.update(cx, |f, cx| f.focus(0, false, window, cx));
        cx.notify();
    }

    fn exit_command_form(&mut self, keep_pick: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.compose.form.take().is_none() {
            return;
        }
        if !keep_pick {
            self.compose.commands.armed = None;
        }
        window.focus(&self.composer.focus_handle(cx), cx);
        cx.notify();
    }

    /// The command list or argument hint, over the composer.
    pub(super) fn command_popup(&self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let store = app().and_then(|a| a.upgrade())?.read(cx).store_rc();
        let face = move |npub: &str| {
            let s = store.borrow();
            (SharedString::from(s.name(npub)), s.avatar_path(npub))
        };
        let (me, me2) = (cx.entity().downgrade(), cx.entity().downgrade());
        crate::commands::view(
            &self.compose.commands,
            &face,
            Rc::new(move |i, w, cx| {
                me.update(cx, |o, cx| o.pick_command(i, w, cx)).ok();
            }),
            Rc::new(move |v, w, cx| {
                me2.update(cx, |o, cx| o.choose_command(v, w, cx)).ok();
            }),
            f32::from(super::area(window).width),
        )
    }

    /// A command's argument pills in place of the field: (strip over it, the form).
    pub(super) fn command_form(&self, cx: &mut Context<Self>) -> Option<(AnyElement, AnyElement)> {
        let form = self.compose.form.clone()?;
        let bot = form.read(cx).cmd.bot.clone();
        let face = {
            let store = app().and_then(|a| a.upgrade())?.read(cx).store_rc();
            let s = store.borrow();
            (SharedString::from(s.name(&bot)), s.avatar_path(&bot))
        };
        let me = cx.entity().downgrade();
        let strip = crate::cmdform::strip(form.read(cx), face, move |w, cx| {
            me.update(cx, |o, cx| o.exit_command_form(false, w, cx)).ok();
        });
        Some((strip, form.into_any_element()))
    }

    /// The draft goes where its command says: words to the chat, to a bot, or a private run.
    pub(super) fn send(&mut self, text: String, cx: &mut Context<Self>) {
        let (Some(chat), Some(a)) = (self.chat.clone(), app().and_then(|a| a.upgrade())) else { return };
        let Ok(thread) = self.thread_for_send(cx) else {
            // Enter has emptied the field by now.
            return self.refuse(text, None, cx);
        };
        let route = a.read(cx).with_chat_commands(&chat, &mut self.compose.commands, |p, ctx| p.route(ctx, &text));
        self.composer.update(cx, |i, _| {
            i.set_nav(false);
            i.set_chip(false);
        });
        self.compose.shortcode = None;
        let (words, bot) = match route {
            Route::Plain => (text, None),
            Route::Text(t) => (t, None),
            Route::Bot(bot) => (text, Some(bot)),
            Route::Private { bot, name, args } => {
                a.update(cx, |a, cx| a.run_private_command_in(chat, bot, name, args, Vec::new(), cx));
                self.composer.update(cx, |c, cx| c.set_text("", cx));
                return cx.notify();
            }
            Route::Unsettled => return self.refuse(text, Some(crate::t::command_finding_bots().into()), cx),
            Route::Error(e) => return self.refuse(text, Some(e.into()), cx),
            Route::Translate { to, text: words } => return self.translate(chat, text, to, words, cx),
        };
        let now = Instant::now();
        let mut files = Vec::new();
        for s in self.compose.staged.iter_mut().filter(|s| s.live()) {
            s.leaving = Some(now);
            let p = s.preview.read(cx);
            files.push((p.outgoing(), p.compressed_for_send()));
        }
        if words.trim().is_empty() && files.is_empty() && !(matches!(thread, Some(crate::backend::community::Thread::Post { .. })) && self.post_has_poll()) {
            return;
        }
        let reply = self.replying.take().unwrap_or_default();
        let title = match &thread {
            Some(crate::backend::community::Thread::Post { title, .. }) => Some(title.clone()),
            _ => None,
        };
        if let Some(crate::backend::community::Thread::Comment { post }) = &thread {
            self.comment_sent(post.clone(), cx);
        }
        let sent = a.update(cx, |a, cx| a.overlay_send(chat, words.clone(), reply, bot, files, thread, cx));
        self.composer.update(cx, |c, cx| {
            c.set_text("", cx);
            c.set_submit_empty(false);
        });
        self.staged_changed(cx);
        if let Some(title) = title {
            self.post_sent(title, cx);
        }
        if let Some(rx) = sent {
            cx.spawn(async move |this, cx| {
                if let Ok(Err(e)) = rx.await {
                    log::warn!("overlay send failed: {e}");
                    this.update(cx, |o, cx| o.refuse(String::new(), Some(crate::t::msg_not_sent(e).into()), cx)).ok();
                }
            })
            .detach();
        }
        cx.notify();
    }

    /// A send that didn't go: why, said over the game, and the words back in the field.
    /// `/translate`: the translation takes the draft's place, to edit before sending.
    fn translate(&mut self, chat: String, draft: String, to: &'static str, words: String, cx: &mut Context<Self>) {
        let Some(a) = app().and_then(|a| a.upgrade()) else { return };
        if self.composer.read(cx).text().is_empty() {
            self.composer.update(cx, |c, cx| c.set_text(&draft, cx));
        }
        if crate::ui::translate_ops::Translating::find(&self.compose.translating, &chat, &draft).is_some() {
            return;
        }
        let writer = a.read(cx).own_writing(&chat);
        let fill = crate::ui::translate_ops::Translating::begin(&mut self.compose.translating, &chat, &draft);
        cx.notify();
        let me = cx.entity().downgrade();
        let out: crate::ui::translate_ops::DraftOut = Rc::new(move |_, text, note, cx| {
            me.update(cx, |o, cx| {
                if o.chat.as_deref() != Some(&*chat) || o.composer.read(cx).text() != draft.as_str() {
                    return false;
                }
                if let Some(text) = text {
                    o.composer.update(cx, |c, cx| c.set_translation(text, cx));
                }
                if let Some(note) = note {
                    o.push_toast(Toast { key: toast_key(), npub: None, title: note.to_string().into(), body: SharedString::default(), chat: None, msg: None, direct: true, kind: ToastKind::Info, at: Instant::now(), file: None }, cx);
                }
                cx.notify();
                true
            })
            .unwrap_or(false)
        });
        // Deferred: the app answers some drafts at once, through `out`, into this overlay.
        let job = crate::ui::translate_ops::DraftJob { to, words, writer, from: None, fill };
        cx.defer(move |cx| a.update(cx, |a, cx| a.translate_draft(job, out, cx)));
    }

    fn refuse(&mut self, text: String, why: Option<SharedString>, cx: &mut Context<Self>) {
        if !text.is_empty() && self.composer.read(cx).text().is_empty() {
            self.composer.update(cx, |c, cx| c.set_text(&text, cx));
        }
        if let Some(why) = why {
            self.say(why, cx);
        }
    }

    /// The paperclip: any number of files, each a tile waiting for the next send.
    pub(super) fn attach(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.chat.is_none() {
            return;
        }
        let paths = crate::pick::paths(cx, gpui::PathPromptOptions { files: true, directories: false, multiple: true, prompt: None, filters: None });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = paths.await else { return };
            let paths = cx.background_executor().spawn(async move { crate::picked::adopt(paths) }).await;
            this.update_in(cx, |o, window, cx| {
                for path in paths {
                    o.stage_file(path, window, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn pasted(&mut self, pasted: &crate::composer::Pasted, window: &mut Window, cx: &mut Context<Self>) {
        use crate::composer::Pasted;
        let path = match pasted {
            Pasted::Paths(paths) => {
                for p in paths.clone() {
                    self.stage_file(p, window, cx);
                }
                return;
            }
            Pasted::Clipboard => return,
            Pasted::Image { bytes, ext } | Pasted::Picked { bytes, ext } => crate::backend::pasted::hold(bytes.clone(), ext),
            Pasted::Held { bytes, name } => crate::backend::pasted::hold_private(bytes.clone(), name),
            Pasted::LongText(text) => crate::backend::pasted::hold_named(text.clone().into_bytes(), crate::ui::PASTED_TEXT),
        };
        self.stage_file(path, window, cx);
    }

    pub(crate) fn stage_file(&mut self, path: std::path::PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(chat), Some(a)) = (self.chat.clone(), app().and_then(|a| a.upgrade())) else { return };
        let (media, live) = a.read(cx).overlay_media();
        let preview = cx.new(|cx| {
            let mut p = FilePreview::staged(path.clone(), chat, cx).with_media(media);
            p.check_servers = live;
            p
        });
        self.compose.seq += 1;
        let id = self.compose.seq;
        cx.subscribe_in(&preview, window, move |o, preview, e: &crate::filepreview::Event, window, cx| {
            if let crate::filepreview::Event::Cropped = e {
                let p = preview.read(cx);
                let (path, ext) = (p.path().to_path_buf(), p.ext().to_string());
                return o.load_staged_thumb(id, path, ext, cx);
            }
            o.compose.preview = None;
            window.focus(&o.composer.focus_handle(cx), cx);
            match e {
                crate::filepreview::Event::Remove | crate::filepreview::Event::Publish(_) => o.unstage(id, cx),
                _ => cx.notify(),
            }
        })
        .detach();
        let ext = preview.read(cx).ext().to_string();
        self.load_staged_thumb(id, path.clone(), ext, cx);
        self.compose.staged.push(crate::staged::Staged {
            id,
            preview,
            thumb: None,
            blur: None,
            video: false,
            icon: None,
            snippet: None,
            added: Instant::now(),
            leaving: None,
        });
        if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("xdc")) && live {
            let file = path.to_string_lossy().into_owned();
            let rx = crate::backend::run(async move { crate::miniapp::info(file).await });
            cx.spawn(async move |this, cx| {
                let Ok(Ok(info)) = rx.await else { return };
                this.update(cx, |o, cx| {
                    if let Some(s) = o.compose.staged.iter_mut().find(|s| s.id == id) {
                        s.icon = info.icon;
                    }
                    o.sync_staged_face(id, cx);
                })
                .ok();
            })
            .detach();
        }
        window.focus(&self.composer.focus_handle(cx), cx);
        self.staged_changed(cx);
    }

    fn load_staged_thumb(&mut self, id: u64, file: std::path::PathBuf, ext: String, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let (thumb, blur, video, snippet) = cx
                .background_executor()
                .spawn(async move {
                    let (thumb, blur, video) = crate::staged::thumb(&file, &ext);
                    (thumb, blur, video, crate::staged::snippet(&file, &ext))
                })
                .await;
            this.update(cx, |o, cx| {
                let compose = &mut o.compose;
                if let Some(s) = compose.staged.iter_mut().chain(compose.waiting.values_mut().flat_map(|(files, _)| files)).find(|s| s.id == id) {
                    s.thumb = thumb.map(std::sync::Arc::new);
                    s.blur = blur.map(std::sync::Arc::new);
                    s.video = video;
                    s.snippet = snippet;
                    cx.notify();
                }
                o.sync_staged_face(id, cx);
            })
            .ok();
        })
        .detach();
    }

    fn sync_staged_face(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(s) = self.compose.staged.iter().find(|s| s.id == id) else { return };
        let face = s.face(&self.compose.models);
        s.preview.update(cx, |p, cx| {
            p.face = Some(face);
            cx.notify();
        });
    }

    pub(crate) fn open_staged(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        self.sync_staged_face(id, cx);
        let Some(s) = self.compose.staged.iter().find(|s| s.id == id && s.live()) else { return };
        let preview = s.preview.clone();
        preview.update(cx, |p, cx| p.open(window, cx));
        self.compose.preview = Some(preview);
        cx.notify();
    }

    fn unstage(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(s) = self.compose.staged.iter_mut().find(|s| s.id == id && s.live()) else { return };
        s.leaving = Some(Instant::now());
        let path = s.preview.update(cx, |p, _| {
            p.discard();
            p.path().to_path_buf()
        });
        crate::backend::archive::forget(&path);
        self.staged_changed(cx);
    }

    /// Enter sends with files waiting, words or not.
    fn staged_changed(&mut self, cx: &mut Context<Self>) {
        self.sync_submit_empty(cx);
    }

    /// Files or a post's poll can be sent with no words.
    pub(super) fn sync_submit_empty(&mut self, cx: &mut Context<Self>) {
        let any = self.compose.staged.iter().any(|s| s.live()) || self.post_has_poll();
        self.composer.update(cx, |i, _| i.set_submit_empty(any));
        cx.notify();
    }

    /// The waiting files' tiles, while any are there or folding away.
    pub(super) fn staged_tray(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let now = Instant::now();
        self.compose.staged.retain(|s| !s.spent(now));
        let models = self.compose.models.clone();
        let mut models = models.borrow_mut();
        let live: Vec<String> = self.compose.staged.iter().map(|s| crate::staged::model_key(s.id)).collect();
        models.keep_only(|att| live.iter().any(|l| l == att));
        for old in models.retired.drain(..) {
            let _ = window.drop_image(old);
        }
        if self.compose.staged.is_empty() {
            return None;
        }
        let me = cx.entity().downgrade();
        let on: crate::staged::On = Rc::new(move |act, window, cx| {
            me.update(cx, |o, cx| match act {
                crate::staged::Act::Open(id) => o.open_staged(id, window, cx),
                crate::staged::Act::Remove(id) => o.unstage(id, cx),
            })
            .ok();
        });
        models.scale = window.scale_factor();
        models.active = window.is_window_active() && !gpui::animations_asleep();
        let editing = self.compose.preview.as_ref().and_then(|fp| self.compose.staged.iter().find(|s| s.preview.entity_id() == fp.entity_id()).map(|s| s.id));
        let tray = crate::staged::tray(&self.compose.staged, &mut models, editing, on, cx);
        if let Some(due) = models.tick() {
            crate::model3d::stage::ask(window, cx, due);
        }
        Some(div().h(px(crate::staged::TRAY)).child(tray).into_any_element())
    }

    /// How far open the tray stands: it eases open and shut as the main composer's does, so the
    /// conversation above gives up its room a little each frame.
    pub(super) fn tray_open(&self, window: &mut Window) -> f32 {
        let live = self.compose.staged.iter().any(|s| s.live());
        let (k, moving) = crate::kit::scoped_easing(|| crate::kit::ease(format!("ov-staged-tray:{}", self.game.label).into(), if live { 1. } else { 0. }, 0.22, crate::kit::bezier(0.33, 1., 0.68, 1.)));
        if moving {
            window.request_animation_frame();
        }
        k
    }

    /// The open staged file's editor, over everything.
    pub(super) fn staged_editor(&self) -> Option<AnyElement> {
        let fp = self.compose.preview.clone()?;
        Some(gpui::deferred(div().absolute().inset_0().child(fp)).with_priority(9).into_any_element())
    }

    /// Leaving the chat: its draft waits for it, and its picks don't follow to the next.
    pub(super) fn clear_compose(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let files: Vec<_> = std::mem::take(&mut self.compose.staged).into_iter().filter(|s| s.live()).collect();
        let words = self.composer.read(cx).text().to_string();
        if let Some(chat) = self.draft_key().filter(|_| !files.is_empty() || !words.trim().is_empty()) {
            self.compose.waiting.insert(chat, (files, words));
        }
        self.compose.preview = None;
        self.compose.shortcode = None;
        self.compose.commands.close();
        self.exit_command_form(false, window, cx);
        self.composer.update(cx, |i, _| {
            i.set_nav(false);
            i.set_chip(false);
        });
    }
}
