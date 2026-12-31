//! The structured command composer (`CommandComposer.svelte`): one pill per argument in
//! place of the draft, so quoting is the code's job and never the user's.

use crate::kit::Tipped as _;
use gpui::{AnyElement, App, Context, Entity, EventEmitter, FocusHandle, Focusable, FontWeight, InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Render, SharedString, StatefulInteractiveElement, Styled, Window, div, prelude::*, px};
use crate::pic::img;

use crate::commands::{Arg, ArgType, Cmd, arg_error};
use crate::composer::{CancelInput, Edge, InputChanged, Look, Nav, SendText, TextInput};
use crate::theme::*;

/// A member a user argument can name.
#[derive(Clone)]
pub struct Member {
    pub npub: String,
    pub name: String,
    pub avatar: Option<std::path::PathBuf>,
}

enum Field {
    Text(Entity<TextInput>),
    /// A choice or bool: a trigger that opens a drop-up.
    Pick { focus: FocusHandle, value: String },
    /// An attachment: a trigger that opens the file picker.
    File { focus: FocusHandle, file: Option<(std::path::PathBuf, String)> },
}

struct Part {
    arg: Arg,
    field: Field,
    /// A user argument's picked member.
    npub: Option<String>,
}

struct Menu {
    part: usize,
    /// (value, label, avatar); an empty value skips an optional argument.
    options: Vec<(String, String, Option<Option<std::path::PathBuf>>)>,
    active: usize,
}

pub enum Event {
    /// The assembled `/name args` text, for the send path.
    Submit(String),
    /// A command with an attachment, which text can't carry: run it with these.
    Run { args: Vec<(String, String)>, files: Vec<(Box<str>, Vec<(std::path::PathBuf, String)>)> },
    /// A picked file the bot doesn't take.
    Refused(SharedString),
    Exit,
}

impl EventEmitter<Event> for CommandForm {}

pub struct CommandForm {
    pub cmd: Cmd,
    pub chat: String,
    parts: Vec<Part>,
    pub invalid: Option<usize>,
    pub focused: Option<usize>,
    menu: Option<Menu>,
    members: Vec<Member>,
    /// Counts edits to arguments the bot suggests for: only the newest one is asked about.
    asked: u64,
    /// A suggestion just put in its field, which needs no suggestions of its own.
    picked: Option<(usize, String)>,
}

/// Typing pauses this long before the bot is asked for suggestions.
const SUGGEST_AFTER: std::time::Duration = std::time::Duration::from_millis(250);

fn input_look(resolved: bool) -> Look {
    Look {
        family: INTER,
        size: px(13.),
        line_height: px(16.9),
        color: if resolved { c(PRIMARY) } else { gpui::white() },
        weight: if resolved { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM },
        placeholder: white_a(0.38),
        ..Look::default()
    }
}

/// `assembleCommandText`: values with spaces or quotes quoted, so they re-parse whole.
pub fn assemble(name: &str, values: &[String]) -> String {
    let mut out = format!("/{name}");
    for v in values {
        out.push(' ');
        if v.is_empty() || v.contains(|c: char| c.is_whitespace() || c == '"') {
            out.push('"');
            out.push_str(&v.replace('\\', "\\\\").replace('"', "\\\""));
            out.push('"');
        } else {
            out.push_str(v);
        }
    }
    out
}

impl CommandForm {
    pub fn new(cmd: Cmd, chat: String, members: Vec<Member>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let n = cmd.args.len();
        let parts = cmd
            .args
            .iter()
            .enumerate()
            .map(|(i, a)| {
                let field = match a.kind {
                    ArgType::Choice | ArgType::Bool => Field::Pick { focus: cx.focus_handle(), value: String::new() },
                    ArgType::File => Field::File { focus: cx.focus_handle(), file: None },
                    _ => {
                        let placeholder = if a.kind == ArgType::User { "npub1…" } else { "" };
                        let max = if a.kind == ArgType::User { 70 } else { 1024 };
                        let words = a.kind == ArgType::String;
                        let grow = words && i + 1 == n;
                        let input = cx.new(|cx| {
                            let t = TextInput::new(placeholder, cx).edges().submit_empty().max_chars(max).with_look(input_look(false));
                            let t = if words { t.assisted() } else { t };
                            if grow { t.multiline(px(160.)).enter_submits() } else { t }
                        });
                        cx.subscribe_in(&input, window, move |f, _, _: &SendText, w, cx| f.on_enter(i, w, cx)).detach();
                        cx.subscribe_in(&input, window, |_, _, _: &CancelInput, _, cx| cx.emit(Event::Exit)).detach();
                        cx.subscribe_in(&input, window, move |f, _, e: &Edge, w, cx| f.on_edge(i, *e, w, cx)).detach();
                        cx.subscribe_in(&input, window, move |f, _, nav: &Nav, w, cx| f.on_nav(i, *nav, w, cx)).detach();
                        cx.subscribe_in(&input, window, move |f, _, _: &InputChanged, w, cx| f.on_changed(i, w, cx)).detach();
                        Field::Text(input)
                    }
                };
                Part { arg: a.clone(), field, npub: None }
            })
            .collect();
        Self { cmd, chat, parts, invalid: None, focused: None, menu: None, members, asked: 0, picked: None }
    }

    pub fn current_hint(&self) -> String {
        self.focused.and_then(|i| self.parts.get(i)).map(|p| p.arg.description.clone()).unwrap_or_default()
    }

    fn value(&self, i: usize, cx: &App) -> String {
        let p = &self.parts[i];
        match &p.field {
            Field::Pick { value, .. } => value.clone(),
            Field::File { file, .. } => file.as_ref().map(|f| f.1.clone()).unwrap_or_default(),
            Field::Text(t) => match &p.npub {
                Some(n) => n.clone(),
                None => t.read(cx).text().trim().to_string(),
            },
        }
    }

    pub fn focus(&mut self, i: usize, at_end: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(p) = self.parts.get(i) else { return };
        self.focused = Some(i);
        match &p.field {
            Field::Text(t) => {
                window.focus(&t.focus_handle(cx), cx);
                t.update(cx, |t, cx| {
                    let pos = if at_end { t.text().len() } else { 0 };
                    t.set_caret(pos, cx);
                });
                if p.arg.autocomplete {
                    self.ask_suggestions(i, cx);
                }
            }
            Field::Pick { focus, .. } => {
                window.focus(focus, cx);
                self.open_choices(i);
            }
            Field::File { focus, .. } => {
                window.focus(focus, cx);
                self.close_menu(cx);
            }
        }
        cx.notify();
    }

    fn choose_file(&mut self, i: usize, cx: &mut Context<Self>) {
        let Some(p) = self.parts.get(i) else { return };
        let types: Vec<Box<str>> = p.arg.file_types.iter().map(|t| t.as_str().into()).collect();
        let rx = crate::pick::paths(cx, gpui::PathPromptOptions { files: true, directories: false, multiple: false, prompt: None, filters: None });
        cx.spawn(async move |this, cx| {
            let Some(paths) = rx.await.ok().and_then(Result::ok).flatten() else { return };
            let (ok, refused) = cx.background_executor().spawn(async move { crate::botform::check_picked(paths, &types) }).await;
            this.update(cx, |f, cx| {
                if let Some(why) = refused {
                    cx.emit(Event::Refused(why));
                }
                if let Some(Part { field: Field::File { file, .. }, .. }) = f.parts.get_mut(i)
                    && let Some(picked) = ok.into_iter().next()
                {
                    *file = Some(picked);
                    f.invalid = None;
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn on_file_key(&mut self, i: usize, e: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        cx.stop_propagation();
        match e.keystroke.key.as_str() {
            "space" => self.choose_file(i, cx),
            "enter" if e.keystroke.modifiers.control || e.keystroke.modifiers.platform => return self.submit(window, cx),
            "enter" if matches!(&self.parts[i].field, Field::File { file: None, .. }) => self.choose_file(i, cx),
            "enter" if i + 1 == self.parts.len() => return self.submit(window, cx),
            "enter" | "right" if i + 1 < self.parts.len() => return self.focus(i + 1, false, window, cx),
            "left" if i > 0 => return self.focus(i - 1, true, window, cx),
            "backspace" | "delete" => match &mut self.parts[i].field {
                Field::File { file, .. } if file.is_some() => *file = None,
                _ if i == 0 => return cx.emit(Event::Exit),
                _ => return self.focus(i - 1, true, window, cx),
            },
            "escape" => return cx.emit(Event::Exit),
            _ => return cx.propagate(),
        }
        cx.notify();
    }

    fn close_menu(&mut self, cx: &mut Context<Self>) {
        if let Some(m) = self.menu.take()
            && let Some(Part { field: Field::Text(t), .. }) = self.parts.get(m.part)
        {
            t.update(cx, |t, _| t.set_nav(false));
        }
    }

    fn open_choices(&mut self, i: usize) {
        let p = &self.parts[i];
        let Field::Pick { value, .. } = &p.field else { return };
        let mut options = Vec::new();
        if !p.arg.required {
            options.push((String::new(), "(skip)".to_string(), None));
        }
        let values: Vec<String> = if p.arg.kind == ArgType::Bool { vec!["true".into(), "false".into()] } else { p.arg.choices.clone() };
        options.extend(values.into_iter().map(|v| (v.clone(), v, None)));
        if options.is_empty() {
            return;
        }
        let active = options.iter().position(|o| o.0 == *value).unwrap_or(0);
        self.menu = Some(Menu { part: i, options, active });
    }

    fn open_members(&mut self, i: usize, cx: &mut Context<Self>) {
        let Some(Part { field: Field::Text(t), .. }) = self.parts.get(i) else { return };
        let q = t.read(cx).text().to_lowercase();
        let options: Vec<_> = self
            .members
            .iter()
            .filter(|m| m.name.to_lowercase().contains(&q) || m.npub.to_lowercase().contains(&q))
            .take(6)
            .map(|m| (m.npub.clone(), m.name.clone(), Some(m.avatar.clone())))
            .collect();
        let open = !options.is_empty();
        self.menu = open.then_some(Menu { part: i, options, active: 0 });
        t.update(cx, |t, _| t.set_nav(open));
    }

    /// Asks the bot what to suggest for argument `i`, once typing pauses.
    fn ask_suggestions(&mut self, i: usize, cx: &mut Context<Self>) {
        self.asked += 1;
        let ask = self.asked;
        let args: Vec<(String, String)> = (0..self.parts.len())
            .map(|k| (k, self.parts[k].arg.name.clone(), self.value(k, cx)))
            .filter(|(k, _, v)| *k == i || !v.is_empty())
            .map(|(_, n, v)| (n, v))
            .collect();
        let (chat, bot, name) = (self.chat.clone(), self.cmd.bot.clone(), self.cmd.name.clone());
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SUGGEST_AFTER).await;
            if this.read_with(cx, |f, _| f.asked != ask).unwrap_or(true) {
                return;
            }
            let Ok(choices) = crate::backend::run(crate::backend::botui::suggest(chat, bot, name, args, i as u8)).await else { return };
            this.update(cx, |f, cx| {
                if f.asked != ask || f.focused != Some(i) {
                    return;
                }
                let open = !choices.is_empty();
                f.menu = open.then(|| Menu { part: i, options: choices.into_iter().map(|(label, value)| (value, label, None)).collect(), active: 0 });
                if let Some(Part { field: Field::Text(t), .. }) = f.parts.get(i) {
                    t.update(cx, |t, _| t.set_nav(open));
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn pick(&mut self, k: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(menu) = self.menu.take() else { return };
        let Some((v, label, _)) = menu.options.get(k).cloned() else { return };
        let i = menu.part;
        let user = self.parts[i].arg.kind == ArgType::User;
        match &mut self.parts[i].field {
            Field::Pick { value, .. } => *value = v,
            Field::File { .. } => {}
            Field::Text(t) if !user => {
                let t = t.clone();
                self.asked += 1;
                self.picked = Some((i, v.clone()));
                t.update(cx, |t, cx| {
                    t.set_nav(false);
                    t.set_text(&v, cx);
                });
            }
            Field::Text(t) => {
                let t = t.clone();
                t.update(cx, |t, cx| {
                    t.set_nav(false);
                    t.set_text(&label, cx);
                    t.set_look(input_look(true), cx);
                });
                self.parts[i].npub = Some(v);
            }
        }
        self.invalid = None;
        if i + 1 < self.parts.len() {
            self.focus(i + 1, false, window, cx);
        }
        cx.notify();
    }

    fn on_enter(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        let m = window.modifiers();
        if i + 1 == self.parts.len() || m.control || m.platform {
            self.submit(window, cx);
        } else {
            self.focus(i + 1, false, window, cx);
        }
    }

    fn on_edge(&mut self, i: usize, e: Edge, window: &mut Window, cx: &mut Context<Self>) {
        match e {
            Edge::Empty if i == 0 => cx.emit(Event::Exit),
            Edge::Empty | Edge::Start if i > 0 => self.focus(i - 1, true, window, cx),
            Edge::End if i + 1 < self.parts.len() => self.focus(i + 1, false, window, cx),
            _ => {}
        }
    }

    fn on_nav(&mut self, i: usize, nav: Nav, window: &mut Window, cx: &mut Context<Self>) {
        let Some(menu) = self.menu.as_mut().filter(|m| m.part == i) else { return };
        let n = menu.options.len();
        match nav {
            Nav::Up => menu.active = (menu.active + n - 1) % n,
            Nav::Down => menu.active = (menu.active + 1) % n,
            Nav::Pick => {
                let k = menu.active;
                return self.pick(k, window, cx);
            }
            Nav::Close => self.close_menu(cx),
        }
        cx.notify();
    }

    fn on_changed(&mut self, i: usize, _: &mut Window, cx: &mut Context<Self>) {
        self.invalid = None;
        self.focused = Some(i);
        let p = &mut self.parts[i];
        if p.arg.kind == ArgType::User {
            if p.npub.take().is_some()
                && let Field::Text(t) = &p.field
            {
                t.update(cx, |t, cx| t.set_look(input_look(false), cx));
            }
            self.open_members(i, cx);
            return cx.notify();
        }
        if matches!(p.arg.kind, ArgType::Int | ArgType::Number)
            && let Field::Text(t) = &p.field
        {
            let int = p.arg.kind == ArgType::Int;
            t.update(cx, |t, cx| {
                let raw = t.text().to_string();
                let mut out = String::new();
                let mut dot = false;
                for ch in raw.chars() {
                    let keep = ch.is_ascii_digit() || (ch == '-' && out.is_empty()) || (ch == '.' && !int && !std::mem::replace(&mut dot, true));
                    if keep {
                        out.push(ch);
                    }
                }
                if out != raw {
                    t.set_text(&out, cx);
                }
            });
        }
        if self.parts[i].arg.autocomplete {
            let typed = self.value(i, cx);
            if self.picked.take().is_none_or(|(k, v)| k != i || v != typed) {
                self.ask_suggestions(i, cx);
            }
        }
        cx.notify();
    }

    fn on_pick_key(&mut self, i: usize, e: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = e.keystroke.key.as_str();
        let open = self.menu.as_ref().is_some_and(|m| m.part == i);
        cx.stop_propagation();
        match key {
            "up" | "down" if open => {
                let m = self.menu.as_mut().expect("menu");
                let n = m.options.len();
                m.active = (m.active + if key == "down" { 1 } else { n - 1 }) % n;
            }
            "enter" | "space" if open => {
                let k = self.menu.as_ref().map_or(0, |m| m.active);
                return self.pick(k, window, cx);
            }
            "escape" if open => self.menu = None,
            "up" | "down" | "space" => self.open_choices(i),
            "backspace" | "delete" => {
                let Field::Pick { value, .. } = &mut self.parts[i].field else { return };
                if !value.is_empty() {
                    value.clear();
                } else {
                    self.menu = None;
                    if i == 0 {
                        return cx.emit(Event::Exit);
                    }
                    return self.focus(i - 1, true, window, cx);
                }
            }
            "enter" if i + 1 == self.parts.len() || e.keystroke.modifiers.control || e.keystroke.modifiers.platform => {
                return self.submit(window, cx);
            }
            "enter" | "right" if i + 1 < self.parts.len() => return self.focus(i + 1, false, window, cx),
            "left" if i > 0 => return self.focus(i - 1, true, window, cx),
            "escape" => return cx.emit(Event::Exit),
            "tab" => {
                self.menu = None;
                return cx.propagate();
            }
            _ => return cx.propagate(),
        }
        cx.notify();
    }

    /// Validates every part and sends, or marks the first bad one.
    pub fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let values: Vec<String> = (0..self.parts.len()).map(|i| self.value(i, cx)).collect();
        for (i, v) in values.iter().enumerate() {
            let a = &self.parts[i].arg;
            if (v.is_empty() && a.required) || (!v.is_empty() && arg_error(a, v).is_some()) {
                self.invalid = Some(i);
                self.focus(i, true, window, cx);
                return;
            }
        }
        if self.parts.iter().any(|p| p.arg.kind == ArgType::File) {
            let args = self.parts.iter().zip(&values).filter(|(p, v)| p.arg.kind != ArgType::File && !v.is_empty()).map(|(p, v)| (p.arg.name.clone(), v.clone())).collect();
            let files = self
                .parts
                .iter()
                .filter_map(|p| match &p.field {
                    Field::File { file: Some(f), .. } => Some((p.arg.name.as_str().into(), vec![f.clone()])),
                    _ => None,
                })
                .collect();
            return cx.emit(Event::Run { args, files });
        }
        let last = values.iter().rposition(|v| !v.is_empty()).map_or(0, |i| i + 1);
        cx.emit(Event::Submit(assemble(&self.cmd.name, &values[..last])));
    }
}

impl Render for CommandForm {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let n = self.parts.len();
        let focused = self
            .parts
            .iter()
            .position(|p| match &p.field {
                Field::Text(t) => t.focus_handle(cx).contains_focused(window, cx),
                Field::Pick { focus, .. } | Field::File { focus, .. } => focus.contains_focused(window, cx),
            });
        if focused.is_some() && focused != self.focused {
            self.focused = focused;
        }
        let pills = self.parts.iter().enumerate().map(|(i, p)| {
            let grow = p.arg.kind == ArgType::String && i + 1 == n;
            let on = focused == Some(i);
            let name = div()
                .flex_shrink_0()
                .text_size(px(11.))
                .line_height(px(24.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(if on { gpui::white() } else { white_a(0.55) })
                .child(p.arg.name.to_lowercase())
                .when(p.arg.required, |d| d.child(div().text_color(c(0xff5d5d)).child("*")))
                .flex();
            let field: AnyElement = match &p.field {
                Field::Text(t) => {
                    let chars = t.read(cx).text().chars().count().max(if p.arg.kind == ArgType::User { 6 } else { 0 });
                    let w = (chars as f32 * 7.4 + 26.).clamp(72., 34. * 7.4);
                    let tip = p.arg.description.clone();
                    div()
                        .id(SharedString::from(format!("cmd-field-{i}")))
                        .when(!tip.is_empty(), |d| d.tip(tip))
                        .bg(ca(0, 0, 0, 0.35))
                        .rounded(px(7.))
                        .px(px(8.))
                        .py(px(2.))
                        .min_w(px(60.))
                        .when(on, |d| d.border_1().border_color(c(PRIMARY)).px(px(7.)).py(px(1.)))
                        .when(grow, |d| d.flex_1().min_w_0())
                        .when(!grow, |d| d.w(px(w)))
                        .child(t.clone())
                        .into_any_element()
                }
                Field::Pick { focus, value } => {
                    let focus = focus.clone();
                    let tip = if value.is_empty() { p.arg.description.clone() } else { value.clone() };
                    div()
                        .id(SharedString::from(format!("cmd-pick-{i}")))
                        .when(!tip.is_empty(), |d| d.tip(tip))
                        .track_focus(&focus)
                        .relative()
                        .flex()
                        .items_center()
                        .h(px(21.))
                        .min_w(px(72.))
                        .max_w(px(22. * 7.4))
                        .pl(px(8.))
                        .pr(px(20.))
                        .rounded(px(7.))
                        .bg(ca(0, 0, 0, 0.35))
                        .when(on, |d| d.border_1().border_color(c(PRIMARY)).pl(px(7.)).pr(px(19.)))
                        .cursor_pointer()
                        .text_size(px(13.))
                        .text_color(if value.is_empty() { white_a(0.4) } else { gpui::white() })
                        .child(div().truncate().child(if value.is_empty() { "…".to_string() } else { value.clone() }))
                        .child(
                            gpui::svg()
                                .path("icons/chevron-down.svg")
                                .absolute()
                                .right(px(6.))
                                .size(px(9.))
                                .text_color(white_a(0.55)),
                        )
                        .on_key_down(cx.listener(move |f, e: &KeyDownEvent, w, cx| f.on_pick_key(i, e, w, cx)))
                        .on_mouse_down(
                            gpui::MouseButton::Left,
                            cx.listener(move |f, _, w, cx| {
                                cx.stop_propagation();
                                if f.menu.as_ref().is_some_and(|m| m.part == i) {
                                    f.menu = None;
                                    f.focused = Some(i);
                                    if let Some(Part { field: Field::Pick { focus, .. }, .. }) = f.parts.get(i) {
                                        w.focus(focus, cx);
                                    }
                                    cx.notify();
                                } else {
                                    f.focus(i, false, w, cx);
                                }
                            }),
                        )
                        .into_any_element()
                }
                Field::File { focus, file } => {
                    let name = file.as_ref().map(|f| f.1.clone());
                    let tip = name.clone().unwrap_or_else(|| p.arg.description.clone());
                    div()
                        .id(SharedString::from(format!("cmd-file-{i}")))
                        .when(!tip.is_empty(), |d| d.tip(tip))
                        .track_focus(focus)
                        .flex()
                        .items_center()
                        .h(px(21.))
                        .min_w(px(72.))
                        .max_w(px(22. * 7.4))
                        .px(px(8.))
                        .rounded(px(7.))
                        .bg(ca(0, 0, 0, 0.35))
                        .when(on, |d| d.border_1().border_color(c(PRIMARY)).px(px(7.)))
                        .cursor_pointer()
                        .text_size(px(13.))
                        .text_color(if name.is_none() { white_a(0.4) } else { gpui::white() })
                        .child(div().truncate().child(name.unwrap_or_else(|| "…".to_string())))
                        .on_key_down(cx.listener(move |f, e: &KeyDownEvent, w, cx| f.on_file_key(i, e, w, cx)))
                        .on_mouse_down(
                            gpui::MouseButton::Left,
                            cx.listener(move |f, _, w, cx| {
                                cx.stop_propagation();
                                f.focus(i, false, w, cx);
                                f.choose_file(i, cx);
                            }),
                        )
                        .into_any_element()
                }
            };
            let menu = self.menu.as_ref().filter(|m| m.part == i).map(|m| {
                let rows = m.options.iter().enumerate().map(|(k, (v, label, face))| {
                    div()
                        .id(SharedString::from(format!("cmd-opt-{k}")))
                        .tip(label.clone())
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .px(px(14.))
                        .py(px(6.))
                        .text_size(px(13.))
                        .text_color(if v.is_empty() { white_a(0.4) } else { white_a(0.9) })
                        .cursor_pointer()
                        .when(k == m.active, |d| d.bg(white_a(0.08)))
                        .hover(|d| d.bg(white_a(0.08)))
                        .on_mouse_down(
                            gpui::MouseButton::Left,
                            cx.listener(move |f, _, w, cx| {
                                cx.stop_propagation();
                                f.pick(k, w, cx)
                            }),
                        )
                        .children(face.as_ref().map(|a| match a {
                            Some(p) => crate::pic::img_face(p.clone(), 18.).object_fit(gpui::ObjectFit::Cover).size(px(18.)).rounded_full().flex_shrink_0().into_any_element(),
                            None => img(crate::theme::user_face()).size(px(18.)).rounded_full().flex_shrink_0().into_any_element(),
                        }))
                        .child(div().truncate().max_w(px(40. * 7.)).child(label.clone()))
                });
                gpui::deferred(
                    div()
                        .absolute()
                        .bottom_full()
                        .left_0()
                        .mb(px(6.))
                        .min_w(px(112.))
                        .bg(c(0x0a0a0a))
                        .border_1()
                        .border_color(c(0x2c2e2f))
                        .rounded(px(10.))
                        .overflow_hidden()
                        .children(rows),
                )
                .with_priority(4)
            });
            div()
                .relative()
                .flex()
                .items_center()
                .gap(px(6.))
                .pl(px(8.))
                .pr(px(3.))
                .py(px(2.))
                .rounded(px(10.))
                .bg(white_a(0.07))
                .border_1()
                .border_color(if self.invalid == Some(i) { c(0xff5d5d) } else { white_a(0.1) })
                .max_w_full()
                .when(grow, |d| d.flex_1().min_w(px(150.)))
                .when(!grow, |d| d.flex_shrink_0())
                .child(name)
                .child(div().relative().when(grow, |d| d.flex_1().min_w_0()).child(field).children(menu))
        });
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .content_center()
            .gap(px(5.))
            .min_h(px(45.))
            .w_full()
            .min_w_0()
            .pl(px(12.))
            .pr(px(10.))
            .py(px(6.))
            .children(pills)
    }
}

/// `#chat-command-bar`: "Using /cmd with Bot", the focused argument's description, Cancel.
pub fn strip(form: &CommandForm, bot: (SharedString, Option<std::path::PathBuf>), on_cancel: impl Fn(&mut Window, &mut App) + 'static) -> AnyElement {
    let html = crate::t::command_using(crate::kit::escape(&bot.0), crate::kit::escape(&format!("/{}", form.cmd.name)));
    let (before, name, after) = crate::kit::around(&html, "bot");
    let accent = gpui::HighlightStyle { color: Some(c(PRIMARY)), font_weight: Some(FontWeight::SEMIBOLD), ..Default::default() };
    let words = |text: &str| {
        let text = text.trim_matches(['\u{a0}', ' ']);
        (!text.is_empty()).then(|| {
            div()
                .flex_shrink_0()
                .whitespace_nowrap()
                .text_size(px(13.5))
                .text_color(white_a(0.85))
                .child(crate::kit::run_text(text, accent))
        })
    };
    let sentence = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .min_w_0()
        .when(crate::kit::reads_ltr(&html), |d| d.keep_ltr())
        .children(words(&before))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(5.))
                .min_w_0()
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(c(PRIMARY))
                .child(match bot.1 {
                    Some(p) => crate::pic::img_face(p, 16.).object_fit(gpui::ObjectFit::Cover).size(px(16.)).rounded_full().flex_shrink_0().into_any_element(),
                    None => img(crate::theme::user_face()).size(px(16.)).rounded_full().flex_shrink_0().into_any_element(),
                })
                .child(div().min_w_0().truncate().child(crate::kit::untag(&name).0)),
        )
        .children(words(&after));
    div()
        .size_full()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(sentence)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_right()
                .text_size(px(12.))
                .text_color(white_a(0.45))
                .child(form.current_hint()),
        )
        .child(
            div()
                .id("command-cancel")
                .absolute()
                .right(px(10.5 - 44.))
                .size(px(24.))
                .p(px(3.))
                .cursor_pointer()
                .on_click(move |_, w, cx| on_cancel(w, cx))
                .child(gpui::svg().path("icons/cancel.svg").size(px(18.)).text_color(c(crate::timeline::DANGER))),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    #[test]
    fn assembles_quoted() {
        let v = |s: &[&str]| s.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(super::assemble("say", &v(&["hi there", "a\"b", "x"])), r#"/say "hi there" "a\"b" x"#);
        assert_eq!(super::assemble("roll", &v(&["", "6"])), r#"/roll "" 6"#);
    }
}
