//! The `:shortcode` autocomplete (`emoji-shortcodes.js`, `ShortcodePopup.svelte`).

use std::rc::Rc;

use gpui::{AnyElement, App, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString, Styled, Window, div, prelude::*, px};
use crate::pic::img;

use crate::media::{Custom, Media};
use crate::picker::{Cell, EmojiPicker};
use crate::theme::*;

/// Text emoticons, keyed on what follows the `:`.
const EMOTICONS: &[(&str, &str)] = &[
    (")", "🙂"),
    ("-)", "🙂"),
    ("(", "🙁"),
    ("-(", "🙁"),
    ("'(", "😢"),
    ("D", "😄"),
    ("-D", "😄"),
    ("P", "😛"),
    ("p", "😛"),
    ("-P", "😛"),
    ("-p", "😛"),
    ("3", "😺"),
    ("o", "😮"),
    ("O", "😮"),
    ("-o", "😮"),
    ("-O", "😮"),
    ("|", "😐"),
    ("-|", "😐"),
    ("/", "😕"),
    ("\\", "😕"),
    ("*", "😘"),
    ("-*", "😘"),
];

const SHOWN: usize = 5;

pub struct Popup {
    /// The `:`'s offset in the draft.
    pub start: usize,
    pub header: gpui::SharedString,
    pub items: Vec<Cell>,
    pub active: usize,
}

/// The `:` the caret is typing after: one at the start or after whitespace, with no space since.
/// Its offset, and what follows it less a closing `:`.
pub fn trigger(text: &str, caret: usize) -> Option<(usize, &str)> {
    let before = text.get(..caret)?;
    for (i, ch) in before.char_indices().rev() {
        if ch == ':' {
            let opens = before[..i]
                .chars()
                .next_back()
                .is_none_or(char::is_whitespace);
            if !opens {
                return None;
            }
            let q = &before[i + 1..];
            return Some((i, q.strip_suffix(':').unwrap_or(q)));
        }
        if ch.is_whitespace() {
            return None;
        }
    }
    None
}

/// A completed `:tm:`, `:copyright:` or `:registered:` just before the caret: its range and
/// symbol. It belongs inside a word, so the autocomplete's after-a-space rule does not apply.
pub fn text_symbol(text: &str, caret: usize) -> Option<(std::ops::Range<usize>, &'static str)> {
    let before = text.get(..caret)?.strip_suffix(':')?;
    let open = before.rfind(':')?;
    let name = &before[open + 1..];
    if name.is_empty() || !name.bytes().all(|b| b.is_ascii_lowercase()) || before[..open].ends_with(':') {
        return None;
    }
    Some((open..caret, crate::emoji::text_symbol_code(name)?))
}

/// What the draft's `:` suggests, or None for no panel.
pub fn suggest(text: &str, caret: usize, picker: &EmojiPicker, emoticons: bool) -> Option<Popup> {
    let (start, query) = trigger(text, caret)?;
    let filtered = || {
        let mut v = if query.is_empty() {
            picker.recents()
        } else {
            picker.search(query, false)
        };
        v.truncate(SHOWN);
        v
    };
    let items = match EMOTICONS.iter().find(|(k, _)| *k == query) {
        Some(_) if !emoticons => return None,
        Some((_, ch)) => {
            let first = crate::emoji::by_char(ch)?;
            let mut v = vec![Cell::Stock(first)];
            v.extend(
                filtered()
                    .into_iter()
                    .filter(|c| !matches!(c, Cell::Stock(e) if e.emoji == *ch)),
            );
            v.truncate(SHOWN);
            v
        }
        None => filtered(),
    };
    (!items.is_empty()).then(|| Popup {
        start,
        header: if query.is_empty() {
            crate::t::picker_recently_used()
        } else {
            crate::t::picker_emojis()
        },
        items,
        active: 0,
    })
}

/// What a pick puts in place of `:query`.
pub fn insert(cell: &Cell) -> String {
    match cell {
        Cell::Stock(e) => format!("{} ", crate::emoji::plain_text_symbols(e.emoji)),
        Cell::Custom(e) => format!(":{}: ", e.code),
    }
}

/// `.emoji-shortcode-selector`, above the composer box.
pub fn view(
    p: &Popup,
    media: &mut Media,
    pick: Rc<dyn Fn(usize, &mut Window, &mut App)>,
) -> AnyElement {
    let rows = p
        .items
        .iter()
        .map(|cell| {
            let (art, label): (AnyElement, String) = match cell {
                Cell::Stock(e) => (
                    match crate::emoji::twemoji(e.emoji) {
                        Some(path) => img(path).size(px(28.)).flex_shrink_0().into_any_element(),
                        None => div()
                            .size(px(28.))
                            .flex_shrink_0()
                            .text_size(px(22.))
                            .line_height(px(28.))
                            .text_center()
                            .child(crate::emoji::plain_text_symbols(e.emoji).into_owned())
                            .into_any_element(),
                    },
                    format!(":{}:", e.shortcode),
                ),
                Cell::Custom(e) => (
                    match media.custom_text(&e.src, 28.) {
                        Custom::Ready(i) => img(gpui::ImageSource::Render(i))
                            .size(px(28.))
                            .flex_shrink_0()
                            .object_fit(gpui::ObjectFit::Contain)
                            .into_any_element(),
                        _ => div().size(px(28.)).flex_shrink_0().into_any_element(),
                    },
                    format!(":{}:", e.code),
                ),
            };
            Row {
                art: Some(art),
                label: label.into(),
                hint: None,
            }
        })
        .collect();
    panel(
        "emoji-shortcode-selector",
        title(&p.header, None),
        None,
        rows,
        p.active,
        342.,
        pick,
    )
}

/// One row of an autocomplete: its picture, its name, and a hint at the right.
pub struct Row {
    pub art: Option<AnyElement>,
    pub label: SharedString,
    pub hint: Option<SharedString>,
}

/// The shell every composer autocomplete shares (`AnchoredPanel` with `.mention-selector`'s look).
/// `.mention-selector-header`, with `extra` left as typed.
pub fn title(text: &str, extra: Option<String>) -> AnyElement {
    div()
        .pt(px(6.))
        .px(px(12.))
        .pb(px(4.))
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(c(PRIMARY))
        .opacity(0.7)
        .child(text.to_uppercase())
        .children(extra.map(|e| div().opacity(0.8).child(e)))
        .flex()
        .into_any_element()
}

pub fn panel(
    id: &'static str,
    header: AnyElement,
    lead: Option<AnyElement>,
    rows: Vec<Row>,
    active: usize,
    max_w: f32,
    pick: Rc<dyn Fn(usize, &mut Window, &mut App)>,
) -> AnyElement {
    let rows = rows.into_iter().enumerate().map(|(i, r)| {
        let pick = pick.clone();
        div()
            .id(SharedString::from(format!("{id}-{i}")))
            .relative()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(12.))
            .py(px(8.))
            .cursor_pointer()
            .text_size(px(14.))
            .text_color(white_a(0.9))
            .hover(|s| s.bg(white_a(0.08)))
            .when(i == active, |d| {
                d.bg(white_a(0.08)).child(
                    div()
                        .absolute()
                        .left_0()
                        .top(px(4.))
                        .bottom(px(4.))
                        .w(px(3.))
                        .rounded_r(px(3.))
                        .bg(c(ACCENT)),
                )
            })
            .on_mouse_down(gpui::MouseButton::Left, move |_, w, cx| {
                cx.stop_propagation();
                pick(i, w, cx)
            })
            .children(r.art)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .child(r.label),
            )
            .children(r.hint.map(|h| {
                div()
                    .ml_auto()
                    .flex_shrink_0()
                    .text_size(px(12.))
                    .text_color(white_a(0.45))
                    .whitespace_nowrap()
                    .child(h)
            }))
    });
    div()
        .id(id)
        .occlude()
        .w_full()
        .max_w(px(max_w))
        .py(px(6.))
        .bg(c(0x0a0a0a))
        .border_1()
        .border_color(crate::theme::ta(crate::theme::ACCENT, 0.36))
        .rounded(px(12.))
        .overflow_hidden()
        .font_family(INTER)
        .line_height(px(24.))
        .shadow(vec![gpui::BoxShadow {
            color: ca(0, 0, 0, 0.5),
            offset: gpui::point(px(0.), px(-8.)),
            blur_radius: px(32.),
            spread_radius: px(0.),
            inset: false,
        }])
        .child(header)
        .children(lead)
        .children(rows)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{text_symbol, trigger};

    #[test]
    fn a_colon_opens_only_after_space_or_at_the_start() {
        assert_eq!(trigger(":sm", 3), Some((0, "sm")));
        assert_eq!(trigger("hi :sm", 6), Some((3, "sm")));
        assert_eq!(trigger("hi:sm", 5), None);
        assert_eq!(trigger("hi :sm x", 8), None);
        assert_eq!(trigger("a :)", 4), Some((2, ")")));
        assert_eq!(trigger("a :cat:", 7), None);
    }

    #[test]
    fn a_completed_symbol_code_turns_into_its_symbol_mid_word() {
        assert_eq!(text_symbol("Vector:tm:", 10), Some((6..10, "\u{2122}")));
        assert_eq!(text_symbol(":copyright:", 11), Some((0..11, "\u{a9}")));
        assert_eq!(text_symbol("x :registered: y", 14), Some((2..14, "\u{ae}")));
        assert_eq!(text_symbol("Vector:tm", 9), None);
        assert_eq!(text_symbol("a::tm:", 6), None);
        assert_eq!(text_symbol("a:TM:", 5), None);
        assert_eq!(text_symbol("a:smile:", 8), None);
    }
}
