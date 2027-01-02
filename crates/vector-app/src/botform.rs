//! A bot's form (Discord's modal): its inputs and choices in one card, sent only to the bot.

use std::rc::Rc;

use gpui::prelude::*;
use gpui::{App, Entity, Focusable as _, FontWeight, SharedString, Window, div, px, svg};
use vector_core::components::interaction::{Field, FieldValue};
use vector_core::components::{Component, EntityKind, Modal, TextInputStyle};

use crate::composer::TextInput;
use crate::t;
use crate::theme::*;

pub enum Kind {
    Text { input: Entity<TextInput>, required: bool, min: u16, max: u16 },
    /// A menu, radio group or checkbox group: options picked from a list.
    Choice { options: Vec<(String, String, Option<String>)>, picked: Vec<usize>, min: u8, max: u8 },
    Check(bool),
    /// A colour, typed as hex or picked from the swatches.
    Colour { input: Entity<TextInput>, required: bool },
    /// Files to upload when the form is sent: (path, shown name).
    Files { picked: Vec<(std::path::PathBuf, String)>, min: u8, max: u8, types: Vec<Box<str>> },
    Note(String),
}

pub struct Item {
    pub custom_id: Box<str>,
    pub label: Option<String>,
    pub description: Option<String>,
    pub kind: Kind,
}

pub struct BotForm {
    pub chat: String,
    /// The message whose component opened it, and the private answer it sits on, if any.
    pub msg: String,
    pub eph: Option<String>,
    pub bot: String,
    pub custom_id: Box<str>,
    pub title: String,
    pub items: Vec<Item>,
    pub busy: bool,
    /// Its files are on their way up.
    pub uploading: bool,
    pub error: Option<SharedString>,
}

pub enum Act {
    Pick(usize, usize),
    Toggle(usize),
    /// A swatch pressed.
    Colour(usize, u32),
    /// Choose files for an upload.
    Choose(usize),
    /// Take one chosen file back out.
    Unpick(usize, usize),
    Close,
    Submit,
}

pub type OnAct = Rc<dyn Fn(Act, &mut Window, &mut App)>;

const SWATCHES: [u32; 16] = [
    0xed4245, 0xe67e22, 0xfee75c, 0x57f287, 0x1abc9c, 0x3498db, 0x5865f2, 0x9b59b6, 0xeb459e, 0xffffff, 0x95a5a6, 0x607d8b, 0x000000, 0x992d22, 0x1f8b4c, 0x206694,
];

/// `#RRGGBB`, `RRGGBB` or the three-digit short form.
/// The picked files a bot takes, and why one was refused. Reads sizes: not for the UI thread.
pub fn check_picked(paths: Vec<std::path::PathBuf>, types: &[Box<str>]) -> (Vec<(std::path::PathBuf, String)>, Option<gpui::SharedString>) {
    let cap = vector_core::components::MAX_FORM_FILE_BYTES;
    let mut ok = Vec::new();
    let mut refused = None;
    for path in crate::picked::adopt(paths) {
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let ext = std::path::Path::new(&name).extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        let mime = vector_core::crypto::mime_from_extension(&ext);
        let size = crate::backend::pasted::len(&path).unwrap_or(u64::MAX);
        if size > cap {
            refused = Some(crate::t::bot_form_file_too_big(vector_core::crypto::format_bytes(cap), name.as_str()).into());
        } else if !vector_core::components::bot::file_type_ok(&name, mime, types) {
            refused = Some(crate::t::bot_form_file_type(name.as_str()).into());
        } else {
            ok.push((path, name));
        }
    }
    (ok, refused)
}

pub fn parse_colour(text: &str) -> Option<u32> {
    let hex = text.trim().trim_start_matches('#');
    if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let v = u32::from_str_radix(hex, 16).ok()?;
    match hex.len() {
        6 => Some(v),
        3 => Some((v >> 8) * 0x110000 + ((v >> 4) & 0xf) * 0x1100 + (v & 0xf) * 0x11),
        _ => None,
    }
}

/// What an entity menu offers: (id, label) for a kind and its Channel types.
pub type Entities<'a> = &'a dyn Fn(EntityKind, &[u8]) -> Vec<(String, String)>;

fn item<T: 'static>(c: &Component, label: Option<String>, description: Option<String>, entities: Entities, cx: &mut gpui::Context<T>) -> Option<Item> {
    let (custom_id, kind, label): (Box<str>, Kind, Option<String>) = match c {
        Component::ActionRow { components, .. } => return components.first().and_then(|c| item(c, label, description, entities, cx)),
        Component::Label { label, description, component, .. } => {
            return item(component, Some(label.to_string()), description.as_deref().map(str::to_string), entities, cx);
        }
        Component::TextDisplay { content, .. } => ("".into(), Kind::Note(content.to_string()), label),
        Component::TextInput(t) => {
            let placeholder = t.placeholder.as_deref().unwrap_or("").to_string();
            let paragraph = t.style == TextInputStyle::Paragraph;
            let input = cx.new(|cx| {
                let i = TextInput::new(placeholder, cx).assisted();
                if paragraph { i.multiline(px(160.)) } else { i }
            });
            if let Some(v) = &t.value {
                input.update(cx, |i, cx| i.set_text(v, cx));
            }
            let kind = Kind::Text { input, required: t.required, min: t.min_length.unwrap_or(0), max: t.max_length.unwrap_or(4_000) };
            (t.custom_id.clone(), kind, label.or_else(|| t.label.as_deref().map(str::to_string)))
        }
        Component::StringSelect(s) => {
            let options = s.options.iter().map(|o| (o.value.to_string(), o.label.to_string(), o.description.as_deref().map(str::to_string))).collect();
            let picked = s.options.iter().enumerate().filter(|(_, o)| o.default).map(|(i, _)| i).collect();
            let min = if s.required { s.min_values.max(1) } else { 0 };
            (s.custom_id.clone(), Kind::Choice { options, picked, min, max: s.max_values.max(1) }, label)
        }
        Component::RadioGroup { custom_id, options, required, .. } => {
            let picked = options.iter().enumerate().filter(|(_, o)| o.default).map(|(i, _)| i).take(1).collect();
            let options = options.iter().map(|o| (o.value.to_string(), o.label.to_string(), o.description.as_deref().map(str::to_string))).collect();
            (custom_id.clone(), Kind::Choice { options, picked, min: u8::from(*required), max: 1 }, label)
        }
        Component::CheckboxGroup { custom_id, options, min_values, max_values, required, .. } => {
            let picked = options.iter().enumerate().filter(|(_, o)| o.default).map(|(i, _)| i).collect();
            let options = options.iter().map(|o| (o.value.to_string(), o.label.to_string(), o.description.as_deref().map(str::to_string))).collect();
            let min = if *required { (*min_values).max(1) } else { *min_values };
            (custom_id.clone(), Kind::Choice { options, picked, min, max: (*max_values).max(1) }, label)
        }
        Component::Checkbox { custom_id, default, .. } => (custom_id.clone(), Kind::Check(*default), label),
        Component::ColorPicker { custom_id, required, default, .. } => {
            // i18n-exempt: the hex colour format, the same in every language
            let input = cx.new(|cx| TextInput::new("#RRGGBB".to_string(), cx));
            if let Some(v) = default {
                input.update(cx, |i, cx| i.set_text(&format!("#{v:06X}"), cx));
            }
            (custom_id.clone(), Kind::Colour { input, required: *required }, label)
        }
        Component::EntitySelect(s) => {
            let options = entities(s.kind, &s.channel_types).into_iter().map(|(id, name)| (id, name, None)).collect();
            let min = if s.required { s.min_values.max(1) } else { 0 };
            (s.custom_id.clone(), Kind::Choice { options, picked: Vec::new(), min, max: s.max_values.max(1) }, label)
        }
        Component::FileUpload { custom_id, min_values, max_values, required, file_types, .. } => {
            let min = if *required { (*min_values).max(1) } else { *min_values };
            (custom_id.clone(), Kind::Files { picked: Vec::new(), min, max: (*max_values).max(1), types: file_types.clone() }, label)
        }
        _ => return None,
    };
    Some(Item { custom_id, label, description, kind })
}

impl BotForm {
    pub fn new<T: 'static>(modal: &Modal, chat: String, msg: String, eph: Option<String>, bot: String, entities: Entities, cx: &mut gpui::Context<T>) -> Self {
        let items = modal.components.iter().filter_map(|c| item(c, None, None, entities, cx)).collect();
        BotForm { chat, msg, eph, bot, custom_id: modal.custom_id.clone(), title: modal.title.to_string(), items, busy: false, uploading: false, error: None }
    }

    /// The answers, or `None` while one breaks its field's rules.
    pub fn fields(&self, cx: &App) -> Option<Vec<Field>> {
        let mut out = Vec::new();
        for it in &self.items {
            let value = match &it.kind {
                Kind::Text { input, required, min, max } => {
                    let text = input.read(cx).text().trim().to_string();
                    let n = text.chars().count();
                    if (*required && n == 0) || (n > 0 && n < *min as usize) || n > *max as usize {
                        return None;
                    }
                    FieldValue::Text(text.into())
                }
                Kind::Choice { options, picked, min, max } => {
                    if picked.len() < *min as usize || picked.len() > *max as usize {
                        return None;
                    }
                    FieldValue::Values(picked.iter().map(|&i| options[i].0.as_str().into()).collect())
                }
                Kind::Check(on) => FieldValue::Checked(*on),
                Kind::Colour { input, required } => {
                    let text = input.read(cx).text().trim().to_string();
                    match parse_colour(&text) {
                        Some(v) => FieldValue::Color(v),
                        None if text.is_empty() && !*required => continue,
                        None => return None,
                    }
                }
                // Uploaded on send: see `uploads`.
                Kind::Files { picked, min, max, .. } => {
                    if picked.len() < *min as usize || picked.len() > *max as usize {
                        return None;
                    }
                    continue;
                }
                Kind::Note(_) => continue,
            };
            out.push(Field { custom_id: it.custom_id.clone(), value });
        }
        Some(out)
    }

    pub fn pick(&mut self, item: usize, option: usize) {
        if let Some(Item { kind: Kind::Choice { picked, max, .. }, .. }) = self.items.get_mut(item) {
            if let Some(at) = picked.iter().position(|&p| p == option) {
                picked.remove(at);
            } else if *max == 1 {
                *picked = vec![option];
            } else if picked.len() < *max as usize {
                picked.push(option);
            }
        }
    }

    /// The files each upload sends, by its custom_id.
    pub fn uploads(&self) -> Vec<(Box<str>, Vec<(std::path::PathBuf, String)>)> {
        self.items
            .iter()
            .filter_map(|it| match &it.kind {
                Kind::Files { picked, .. } if !picked.is_empty() => Some((it.custom_id.clone(), picked.clone())),
                _ => None,
            })
            .collect()
    }

    /// Room left in upload `item`, and the types it takes.
    pub fn room(&self, item: usize) -> Option<(usize, Vec<Box<str>>)> {
        match &self.items.get(item)?.kind {
            Kind::Files { picked, max, types, .. } => Some(((*max as usize).saturating_sub(picked.len()), types.clone())),
            _ => None,
        }
    }

    pub fn add_files(&mut self, item: usize, files: Vec<(std::path::PathBuf, String)>) {
        if let Some(Item { kind: Kind::Files { picked, max, .. }, .. }) = self.items.get_mut(item) {
            for f in files {
                if picked.len() < *max as usize && !picked.iter().any(|p| p.0 == f.0) {
                    picked.push(f);
                }
            }
        }
    }

    pub fn unpick(&mut self, item: usize, file: usize) {
        if let Some(Item { kind: Kind::Files { picked, .. }, .. }) = self.items.get_mut(item)
            && file < picked.len()
        {
            picked.remove(file);
        }
    }

    pub fn colour(&mut self, item: usize, rgb: u32, cx: &mut App) {
        if let Some(Item { kind: Kind::Colour { input, .. }, .. }) = self.items.get(item) {
            input.update(cx, |i, cx| i.set_text(&format!("#{rgb:06X}"), cx));
        }
    }

    pub fn toggle(&mut self, item: usize) {
        if let Some(Item { kind: Kind::Check(on), .. }) = self.items.get_mut(item) {
            *on = !*on;
        }
    }
}

fn mark(on: bool, round: bool) -> impl IntoElement {
    div()
        .size(px(16.))
        .flex_shrink_0()
        .border_2()
        .flex()
        .items_center()
        .justify_center()
        .map(|d| if round { d.rounded_full() } else { d.rounded(px(4.)) })
        .when(on, |d| d.border_color(c(ACCENT)).bg(c(ACCENT)).child(svg().path("icons/check.svg").size(px(11.)).text_color(c(0x000000))))
        .when(!on, |d| d.border_color(white_a(0.35)))
}

fn field(i: usize, it: &Item, on: &OnAct, window: &Window, cx: &App) -> gpui::AnyElement {
    let body: gpui::AnyElement = match &it.kind {
        Kind::Text { input, .. } => div()
            .px(px(12.))
            .py(px(8.))
            .rounded(px(8.))
            .bg(c(0x1a1a1a))
            .border_1()
            .border_color(if input.focus_handle(cx).is_focused(window) { c(crate::theme::FOCUS) } else { c(0x2c2e2f) })
            .child(input.clone())
            .into_any_element(),
        Kind::Choice { options, picked, max, .. } => div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .children(options.iter().enumerate().map(|(j, (_, label, desc))| {
                let on_pick = on.clone();
                let chosen = picked.contains(&j);
                div()
                    .id(SharedString::from(format!("bf-{i}-{j}")))
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .px(px(10.))
                    .py(px(7.))
                    .rounded(px(8.))
                    .cursor_pointer()
                    .bg(if chosen { crate::theme::ta(ACCENT, 0.08) } else { white_a(0.05) })
                    .hover(|d| d.bg(white_a(0.09)))
                    .on_click(move |_, w, cx| on_pick(Act::Pick(i, j), w, cx))
                    .child(mark(chosen, *max == 1))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .min_w_0()
                            .child(div().text_size(px(14.)).text_color(c(TEXT)).child(label.clone()))
                            .children(desc.as_ref().map(|d| div().text_size(px(12.)).text_color(white_a(0.5)).child(d.clone()))),
                    )
            }))
            .into_any_element(),
        Kind::Check(checked) => {
            let on = on.clone();
            div()
                .id(SharedString::from(format!("bf-{i}")))
                .flex()
                .items_center()
                .gap(px(10.))
                .cursor_pointer()
                .on_click(move |_, w, cx| on(Act::Toggle(i), w, cx))
                .child(mark(*checked, false))
                .into_any_element()
        }
        Kind::Colour { input, .. } => {
            let chosen = parse_colour(input.read(cx).text());
            let swatch = |rgb: u32| gpui::rgb(rgb);
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(div().flex().flex_wrap().gap(px(8.)).children(SWATCHES.iter().enumerate().map(|(j, &rgb)| {
                    let pick = on.clone();
                    div()
                        .id(SharedString::from(format!("bf-{i}-c{j}")))
                        .size(px(26.))
                        .rounded_full()
                        .bg(swatch(rgb))
                        .border_2()
                        .border_color(if chosen == Some(rgb) { c(ACCENT) } else { white_a(0.15) })
                        .cursor_pointer()
                        .on_click(move |_, w, cx| pick(Act::Colour(i, rgb), w, cx))
                })))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(div().size(px(34.)).flex_shrink_0().rounded(px(8.)).border_1().border_color(white_a(0.15)).when_some(chosen, |d, v| d.bg(swatch(v))))
                        .child(
                            div()
                                .flex_1()
                                .px(px(12.))
                                .py(px(8.))
                                .rounded(px(8.))
                                .bg(c(0x1a1a1a))
                                .border_1()
                                .border_color(if input.focus_handle(cx).is_focused(window) { c(crate::theme::FOCUS) } else { c(0x2c2e2f) })
                                .child(input.clone()),
                        ),
                )
                .into_any_element()
        }
        Kind::Files { picked, max, .. } => {
            let choose = on.clone();
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .children(picked.iter().enumerate().map(|(j, (_, name))| {
                    let unpick = on.clone();
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .px(px(10.))
                        .py(px(6.))
                        .rounded(px(8.))
                        .bg(white_a(0.05))
                        .child(svg().path("icons/file.svg").size(px(14.)).flex_shrink_0().text_color(white_a(0.6)))
                        .child(div().flex_1().min_w_0().truncate().text_size(px(13.5)).text_color(c(TEXT)).child(name.clone()))
                        .child(
                            div()
                                .id(SharedString::from(format!("bf-{i}-x{j}")))
                                .px(px(4.))
                                .cursor_pointer()
                                .text_size(px(12.))
                                .text_color(white_a(0.45))
                                .hover(|d| d.text_color(c(0xffffff)))
                                .on_click(move |_, w, cx| unpick(Act::Unpick(i, j), w, cx))
                                .child("✕"),
                        )
                }))
                .when(picked.len() < *max as usize, |d| {
                    d.child(
                        div()
                            .id(SharedString::from(format!("bf-{i}-add")))
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap(px(8.))
                            .py(px(9.))
                            .rounded(px(8.))
                            .border_1()
                            .border_dashed()
                            .border_color(white_a(0.18))
                            .cursor_pointer()
                            .hover(|d| d.bg(white_a(0.05)))
                            .on_click(move |_, w, cx| choose(Act::Choose(i), w, cx))
                            .child(svg().path("icons/attachment.svg").size(px(14.)).text_color(white_a(0.7)))
                            .child(div().text_size(px(13.5)).text_color(white_a(0.8)).child(if *max > 1 { t::bot_form_choose_files() } else { t::bot_form_choose_file() })),
                    )
                })
                .into_any_element()
        }
        Kind::Note(text) => div().text_size(px(14.)).text_color(white_a(0.8)).child(text.clone()).into_any_element(),
    };
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .children(it.label.as_ref().map(|l| {
            let required = matches!(&it.kind, Kind::Text { required: true, .. } | Kind::Colour { required: true, .. } | Kind::Choice { min: 1.., .. } | Kind::Files { min: 1.., .. });
            div()
                .flex()
                .gap(px(4.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(13.))
                .text_color(c(TEXT))
                .child(l.clone())
                .when(required, |d| d.child(div().text_color(c(DANGER)).child("*")))
        }))
        .children(it.description.as_ref().map(|d| div().text_size(px(12.)).text_color(white_a(0.5)).child(d.clone())))
        .child(body)
        .into_any_element()
}

pub fn view(f: &BotForm, on: &OnAct, window: &Window, cx: &App) -> impl IntoElement + use<> {
    let valid = !f.busy && f.fields(cx).is_some();
    let (close, submit, cancel) = (on.clone(), on.clone(), on.clone());
    let card = div()
        .id("bf-card")
        .w_full()
        .max_w(px(480.))
        .max_h(gpui::relative(0.9))
        .flex()
        .flex_col()
        .pt(px(18.))
        .pb(px(16.))
        .px(px(20.))
        .rounded(px(18.))
        .border_1()
        .border_color(c(0x2c2e2f))
        .bg(c(0x101010))
        .occlude()
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(
            div()
                .flex()
                .items_start()
                .justify_between()
                .gap(px(12.))
                .mb(px(16.))
                .child(div().font_weight(FontWeight::BOLD).text_size(px(19.)).line_height(px(24.)).text_color(c(0xffffff)).child(f.title.clone()))
                .child(
                    div()
                        .id("bf-close")
                        .px(px(6.))
                        .py(px(4.))
                        .cursor_pointer()
                        .text_size(px(14.))
                        .text_color(white_a(0.4))
                        .hover(|d| d.text_color(c(0xffffff)))
                        .on_click(move |_, w, cx| close(Act::Close, w, cx))
                        .child("✕"),
                ),
        )
        .child(
            div()
                .id("bf-fields")
                .flex()
                .flex_col()
                .gap(px(16.))
                .overflow_y_scroll()
                .children(f.items.iter().enumerate().map(|(i, it)| field(i, it, on, window, cx))),
        )
        .children(f.error.clone().map(|e| div().mt(px(10.)).text_size(px(12.5)).text_color(c(DANGER)).child(e)))
        .child(
            div()
                .mt(px(18.))
                .flex()
                .justify_end()
                .gap(px(8.))
                .child(
                    div()
                        .id("bf-cancel")
                        .h(px(34.))
                        .px(px(14.))
                        .flex()
                        .items_center()
                        .cursor_pointer()
                        .text_size(px(14.))
                        .text_color(c(0xcfcfcf))
                        .hover(|d| d.text_color(c(0xffffff)).underline())
                        .on_click(move |_, w, cx| cancel(Act::Close, w, cx))
                        .child(t::dialog_cancel()),
                )
                .child(
                    div()
                        .id("bf-submit")
                        .h(px(34.))
                        .px(px(14.))
                        .rounded(px(8.))
                        .flex()
                        .items_center()
                        .bg(c(PRIMARY))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(14.))
                        .text_color(c(0x000000))
                        .when(!valid, |d| d.opacity(0.45))
                        .when(valid, |d| d.cursor_pointer().on_click(move |_, w, cx| submit(Act::Submit, w, cx)))
                        .child(if f.uploading { t::bot_form_uploading() } else if f.busy { t::bot_form_sending() } else { t::bot_form_submit() }),
                ),
        );
    let close = on.clone();
    gpui::deferred(
        div()
            .id("bf-overlay")
            .absolute()
            .inset_0()
            .bg(ca(0, 0, 0, 0.72))
            .flex()
            .items_center()
            .justify_center()
            .p(px(16.))
            .occlude()
            .on_click(move |_, w, cx| close(Act::Close, w, cx))
            .child(crate::kit::pop("bf-pop", card, 160)),
    )
    .with_priority(13)
}
