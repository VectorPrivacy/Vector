//! New Message (`community/CreateCommunity.svelte` in chat mode, with `people/ContactPicker`):
//! pick one person you have written to, or paste an npub, and start the chat.

use std::cmp::Reverse;
use std::collections::HashSet;
use std::rc::Rc;

use crate::kit::Tipped as _;
use gpui::prelude::*;
use gpui::{AnyElement, App, Entity, FontWeight, ScrollHandle, SharedString, Window, div, px, svg};
use vector_core::community::v2::invite::invite_at;

use crate::composer::TextInput;
use crate::data::Store;
use crate::t;
use crate::theme::*;

pub struct NewChat {
    pub filter: Entity<TextInput>,
    pub picked: Option<String>,
    /// Pasted npubs of people with no profile here yet, listed while picked.
    pub strangers: Vec<String>,
    /// Who is listable: the people this account has written with.
    pub contacts: Option<HashSet<String>>,
    pub joining: bool,
    pub scroll: ScrollHandle,
}

/// A pasted invite as it resolves.
#[derive(Clone)]
pub enum Preview {
    Loading,
    Ready(crate::backend::community::InvitePreview),
    Failed,
    Go(vector_core::golink::GoLink),
}

/// A Vector link anywhere in `text`, as `parseContactInput` finds one.
pub fn go_link(text: &str) -> Option<vector_core::golink::GoLink> {
    text.split_whitespace()
        .find_map(vector_core::golink::GoLink::parse_url)
}

/// The invite key (`naddr1…#fragment`) inside any wrapper, as `inviteKey` reads it.
pub fn invite_key(text: &str) -> Option<String> {
    let lower = text.to_ascii_lowercase();
    lower.match_indices("naddr1").find_map(|(at, _)| {
        let found = invite_at(&text[at..])?;
        found
            .naddr
            .bytes()
            .skip(6)
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
            .then(|| format!("naddr1{}#{}", &found.naddr[6..], found.fragment))
    })
}

/// Each shareable invite link in `text` (any host's `/invite/<naddr>#<key>`, or `vector://invite/`):
/// its byte span and invite key, as `COMMUNITY_INVITE_URL_REGEX` finds them.
pub fn invite_links(text: &str) -> Vec<(std::ops::Range<usize>, String)> {
    let mut out = Vec::new();
    let lower = text.to_ascii_lowercase();
    let mut from = 0;
    while let Some(at) = lower[from..].find("naddr1").map(|i| i + from) {
        from = at + 6;
        let Some(found) = invite_at(&text[at..]) else {
            continue;
        };
        let token_start = lower[..at]
            .rfind(|ch: char| ch.is_whitespace())
            .map_or(0, |i| i + 1);
        let token = &lower[token_start..at];
        let start = if token.ends_with("vector://invite/") {
            Some(at - "vector://invite/".len())
        } else if token.ends_with("/invite/") {
            ["https://", "http://"]
                .iter()
                .filter_map(|scheme| token.find(scheme))
                .min()
                .filter(|&i| {
                    !token[i..].contains('#')
                        && token[i..]
                            .find("://")
                            .is_some_and(|s| token.len() - i > s + 3 + "/invite/".len())
                })
                .map(|i| token_start + i)
        } else {
            None
        };
        if let Some(start) = start {
            let end = at + found.len;
            out.push((
                start..end,
                format!("{}#{}", &lower[at..at + found.naddr.len()], found.fragment),
            ));
            from = end;
        }
    }
    out
}

/// `text` with what was added to its invite links taken out, for sending.
pub fn clean_invite_links(text: &str) -> std::borrow::Cow<'_, str> {
    let mut out = String::new();
    let mut last = 0;
    for (span, key) in invite_links(text) {
        let link = &text[span.clone()];
        let Some(at) = link.to_ascii_lowercase().find("/invite/naddr1").map(|i| i + "/invite/".len()) else {
            continue;
        };
        if link[at..].eq_ignore_ascii_case(&key) {
            continue;
        }
        out.push_str(&text[last..span.start + at]);
        out.push_str(&key);
        last = span.end;
    }
    if last == 0 {
        return text.into();
    }
    out.push_str(&text[last..]);
    out.into()
}

/// The distinct invite keys a message shows as cards: the first three.
pub fn invite_card_keys(text: &str) -> Vec<String> {
    let mut keys: Vec<String> = Vec::new();
    for (_, k) in invite_links(text) {
        if !keys.contains(&k) {
            keys.push(k);
        }
        if keys.len() == 3 {
            break;
        }
    }
    keys
}

/// `text` with its invite links swapped for `with` (empty strips them, tidying the gaps).
pub fn replace_invite_links<'a>(text: &'a str, with: &str) -> std::borrow::Cow<'a, str> {
    let links = invite_links(text);
    if links.is_empty() {
        return text.into();
    }
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for (span, _) in links {
        out.push_str(&text[last..span.start]);
        out.push_str(with);
        last = span.end;
    }
    out.push_str(&text[last..]);
    if !with.is_empty() {
        return out.into();
    }
    let mut tidy = String::with_capacity(out.len());
    let (mut blanks, mut newlines) = (0, 0);
    for ch in out.chars() {
        match ch {
            ' ' | '\t' => {
                blanks += 1;
                newlines = 0;
                if blanks == 1 {
                    tidy.push(ch);
                }
            }
            '\n' => {
                blanks = 0;
                newlines += 1;
                if newlines <= 2 {
                    tidy.push(ch);
                }
            }
            _ => {
                blanks = 0;
                newlines = 0;
                tidy.push(ch);
            }
        }
    }
    tidy.trim().to_string().into()
}

pub fn invite_url(key: &str) -> String {
    format!("https://vectorapp.io/invite/{key}")
}

pub enum Act {
    Toggle(String),
    Start,
    /// Join the pasted invite's Community, or open it when we're already in.
    Join,
    Cancel,
    Hub,
}

pub type OnAct = Rc<dyn Fn(Act, &mut Window, &mut App)>;

/// `extractNpub`: a bare npub, or a vectorapp.io profile link to one.
pub fn extract_npub(input: &str) -> Option<String> {
    let t = input.trim();
    let valid = |s: &str| {
        s.len() == 63
            && s.get(..5).is_some_and(|h| h.eq_ignore_ascii_case("npub1"))
            && s[5..].bytes().all(|b| b.is_ascii_alphanumeric())
    };
    if valid(t) {
        return Some(t.to_ascii_lowercase());
    }
    let lower = t.to_ascii_lowercase();
    for scheme in [
        "https://vectorapp.io/profile/",
        "http://vectorapp.io/profile/",
    ] {
        if let Some(rest) = lower.strip_prefix(scheme) {
            let id = rest.get(..63).unwrap_or(rest);
            if valid(id) {
                return Some(id.to_string());
            }
        }
    }
    None
}

fn name_of(store: &Store, npub: &str) -> Option<String> {
    let p = store.profiles.get(npub)?;
    [&p.nickname, &p.name, &p.display_name]
        .into_iter()
        .find(|n| !n.is_empty())
        .map(|n| n.to_string())
}

fn display(store: &Store, npub: &str) -> String {
    name_of(store, npub).unwrap_or_else(|| {
        format!(
            "{}...{}",
            &npub[..10.min(npub.len())],
            &npub[npub.len().saturating_sub(6)..]
        )
    })
}

/// Strangers first, then contacts: the picked one, the most recent conversation, then by name.
fn rows(n: &NewChat, store: &Store, filter: &str) -> Vec<String> {
    let f = filter.trim().to_lowercase();
    let mut out: Vec<String> = n
        .strangers
        .iter()
        .filter(|s| n.picked.as_ref() == Some(*s))
        .cloned()
        .collect();
    let activity = |id: &str| store.chat(id).map(crate::data::last_activity).unwrap_or(0);
    let mut contacts: Vec<&str> = store
        .profiles
        .iter()
        .filter(|(id, p)| **id != store.my_npub && !p.is_blocked)
        .filter(|(id, _)| {
            n.contacts
                .as_ref()
                .is_none_or(|c| c.contains(id.as_str()))
        })
        .filter(|(id, _)| {
            f.is_empty()
                || format!("{} {}", name_of(store, id).unwrap_or_default(), id)
                    .to_lowercase()
                    .contains(&f)
        })
        .map(|(id, _)| id.as_str())
        .filter(|id| !out.iter().any(|o| o == id))
        .collect();
    contacts.sort_by_cached_key(|id| (n.picked.as_deref() != Some(*id), Reverse(activity(id)), display(store, id)));
    out.extend(contacts.into_iter().map(String::from));
    out
}

/// The listed people, in order, for a filter as typed.
pub fn rows_for(n: &NewChat, store: &Store) -> Vec<String> {
    rows(n, store, "")
}

/// `.member-pick-indicator.is-single`: a radio, filled when picked.
fn radio(on: bool) -> gpui::Div {
    let ring = div()
        .size(px(22.))
        .flex_shrink_0()
        .rounded_full()
        .border_2();
    if !on {
        return ring.border_color(white_a(0.28));
    }
    ring.border_color(c(PRIMARY))
        .bg(c(0x000000))
        .p(px(3.))
        .child(div().size_full().rounded_full().bg(c(PRIMARY)))
}

pub fn view(
    n: &NewChat,
    store: &Store,
    width: f32,
    invite: Option<&Preview>,
    on: &OnAct,
    cx: &App,
) -> AnyElement {
    let gutter = crate::kit::page_gutter(width);
    let filter_text = n.filter.read(cx).text().to_string();
    let member = |id: &str| store.community(id).is_some();
    let list = rows(n, store, &filter_text);
    let click = |a: fn() -> Act| {
        let on = on.clone();
        move |_: &gpui::ClickEvent, w: &mut Window, cx: &mut App| on(a(), w, cx)
    };
    let body: AnyElement = if list.is_empty() {
        let mut empty = div()
            .pt(px(6.))
            .pb(px(40.))
            .flex()
            .flex_col()
            .items_center()
            .text_size(px(14.))
            .text_color(white_a(0.5))
            .child(if filter_text.trim().is_empty() { t::newchat_empty() } else { t::newchat_no_matches() });
        if filter_text.trim().is_empty() {
            let (before, hub, after) = crate::kit::around(&t::newchat_hub(), "hub");
            let pieces = crate::kit::visual(vec![(before, false), (hub, true), (after, false)]);
            empty = empty.child(div().flex().keep_ltr().children(pieces.into_iter().filter(|p| !p.0.is_empty()).enumerate().map(|(i, (text, link))| {
                let text = text.replace(' ', "\u{a0}");
                if link {
                    div().id(("cp-hub", i)).cursor_pointer().text_color(c(ACCENT)).on_click(click(|| Act::Hub)).child(text).into_any_element()
                } else {
                    div().child(text).into_any_element()
                }
            })));
        }
        empty.into_any_element()
    } else {
        crate::nearview::rows("new-chat", &n.scroll, list.len(), 35., |i| {
            let npub = list[i].clone();
            let picked = n.picked.as_ref() == Some(&npub);
            let on = on.clone();
            let id = npub.clone();
            div()
                .id(SharedString::from(format!("pick-{npub}")))
                .h(px(35.))
                .px(px(10.))
                .flex()
                .items_center()
                .rounded(px(6.))
                .cursor_pointer()
                .hover(|s| s.bg(ca(255, 255, 255, 0.085)))
                .on_click(move |_, w, cx| on(Act::Toggle(id.clone()), w, cx))
                .child(
                    div()
                        .mr(px(10.))
                        .child(crate::ui::avatar(store, &npub, 25.)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_size(px(14.))
                        .line_height(px(24.))
                        .text_color(c(0xf7f4f4))
                        .child(display(store, &npub)),
                )
                .child(radio(picked))
                .into_any_element()
        })
        .into_any_element()
    };
    let ready = n.picked.is_some();
    let button = |id: &'static str, label: SharedString| {
        div()
            .id(id)
            .flex_1()
            .max_w(px(220.))
            .h(px(41.2))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(8.))
            .border_1()
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(16.))
            .child(label)
    };
    div()
        .size_full()
        .flex()
        .flex_col()
        .bg(c(APP_BG))
        .child(
            // .create-group-content
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .pt(px(18.))
                .px(px(gutter))
                .child(
                    div()
                        .mt(px(10.))
                        .h(px(30.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .font_weight(FontWeight::MEDIUM)
                        .text_size(px(24.))
                        .line_height(px(30.))
                        .child(
                            div()
                                .w(px(50.))
                                .h(px(30.))
                                .flex()
                                .justify_center()
                                .opacity(0.7)
                                .child(
                                    svg()
                                        .path("icons/chats.svg")
                                        .size(px(30.))
                                        .text_color(c(0xffffff)),
                                ),
                        )
                        .child(crate::kit::spaced(t::newchat_title(), 1.)),
                )
                .child(
                    div()
                        .mt(px(8.))
                        .mx(px(40.))
                        .h(px(1.))
                        .flex_shrink_0()
                        .bg(c(ACCENT)),
                )
                .child(
                    div()
                        .mt(px(28.))
                        .h(px(42.))
                        .flex_shrink_0()
                        .relative()
                        .flex()
                        .items_center()
                        .pl(px(44.))
                        .pr(px(12.))
                        .rounded(px(8.))
                        .border_1()
                        .border_color(ca(57, 57, 57, 0.5))
                        .child(
                            svg()
                                .path("icons/search.svg")
                                .absolute()
                                .left(px(12.))
                                .top(px(9.))
                                .size(px(24.))
                                .text_color(white_a(0.4)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .overflow_hidden()
                                .child(n.filter.clone()),
                        ),
                )
                .map(|d| match invite {
                    Some(p) => d.child(crate::kit::rise("cg-link-in", link_card(p, member), 320, (0., 10., 0.98), crate::kit::bezier(0.22, 1., 0.36, 1.))).child(
                        div()
                            .mt(px(14.))
                            .flex()
                            .justify_center()
                            .gap(px(10.))
                            .child({
                                let ready = matches!(p, Preview::Ready(_) | Preview::Go(_)) && !n.joining;
                                let label = match p {
                                    Preview::Go(_) => t::newchat_open_link(),
                                    _ if n.joining => t::newchat_joining(),
                                    Preview::Ready(i) if member(&i.community_id) => t::newchat_open_community(),
                                    _ => t::newchat_join_community(),
                                };
                                button("create-group-create-btn", label)
                                    .bg(c(0x58fcb3))
                                    .border_color(crate::theme::ta(crate::theme::ACCENT, 0.65))
                                    .text_color(c(0x000000))
                                    .when(!ready, |d| d.opacity(0.45))
                                    .when(ready, |d| {
                                        d.cursor_pointer()
                                            .hover(|s| s.opacity(0.75))
                                            .on_click(click(|| Act::Join))
                                    })
                            })
                            .child(
                                button("create-group-cancel", t::dialog_cancel())
                                    .border_color(white_a(0.2))
                                    .text_color(c(0xffffff))
                                    .cursor_pointer()
                                    .hover(|s| s.opacity(0.75))
                                    .on_click(click(|| Act::Cancel)),
                            ),
                    ),
                    None => d.child(
                        div()
                            .id("create-group-list")
                            .mt(px(10.))
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .track_scroll(&n.scroll)
                            .p(px(6.))
                            .child(body),
                    ),
                }),
        )
        .when(invite.is_none(), |d| {
            d.child(
                // .create-group-footer
                div()
                    .flex_shrink_0()
                    .px(px(gutter))
                    .p(px(15.))
                    .pt(px(25.))
                    .flex()
                    .justify_center()
                    .gap(px(10.))
                    .child(
                        button("create-group-create-btn", t::newchat_start())
                            .bg(c(0x58fcb3))
                            .border_color(crate::theme::ta(crate::theme::ACCENT, 0.65))
                            .text_color(c(0x000000))
                            .when(!ready, |d| d.opacity(0.45))
                            .when(ready, |d| {
                                d.cursor_pointer()
                                    .hover(|s| s.opacity(0.75))
                                    .on_click(click(|| Act::Start))
                            }),
                    )
                    .child(
                        button("create-group-cancel", t::dialog_cancel())
                            .border_color(white_a(0.2))
                            .text_color(c(0xffffff))
                            .cursor_pointer()
                            .hover(|s| s.opacity(0.75))
                            .on_click(click(|| Act::Cancel)),
                    ),
            )
        })
        .into_any_element()
}

/// `.cg-link`: the pasted invite's Community, or why it can't be shown.
fn link_card(p: &Preview, member: impl Fn(&str) -> bool) -> impl IntoElement {
    // A picture from disk, or a bundled mark, which keeps its tile.
    let icon = |art: Result<std::path::PathBuf, &'static str>, pad: f32| {
        let cast = |color, y: f32, blur: f32, spread: f32| gpui::BoxShadow {
            color,
            offset: gpui::point(px(0.), px(y)),
            blur_radius: px(blur),
            spread_radius: px(spread),
            inset: false,
        };
        let shadows = vec![cast(white_a(0.06), 0., 0., 1.), cast(ca(0, 0, 0, 0.5), 10., 28., 0.)];
        let tile = div().size(px(88.)).flex_shrink_0().flex().items_center().justify_center();
        let fit = if pad > 0. { gpui::ObjectFit::Contain } else { gpui::ObjectFit::Cover };
        let face = |source: gpui::ImageSource| crate::pic::img(source).size(px(88. - 2. * pad)).rounded(px(22.)).object_fit(fit);
        match art {
            Ok(path) => tile.child(face(path.into()).plate(gpui::Plate { fill: c(0x0a0a0a), spread: px(pad), shadows, ..Default::default() })),
            Err(mark) => tile.rounded(px(22.)).bg(c(0x0a0a0a)).shadow(shadows).child(face(mark.into())),
        }
    };
    let eyebrow = |s: SharedString| {
        crate::kit::spaced(s.to_uppercase(), 1.1)
            .mb(px(18.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(11.))
            .line_height(px(24.))
            .text_color(c(PRIMARY))
    };
    let name = |t: String| {
        div()
            .mt(px(16.))
            .max_w_full()
            .truncate()
            .font_weight(FontWeight::BOLD)
            .text_size(px(22.))
            .line_height(px(24.))
            .text_color(c(0xffffff))
            .child(t)
    };
    let desc = |t: String| {
        div()
            .mt(px(8.))
            .text_center()
            .text_size(px(14.))
            .line_height(px(21.))
            .text_color(c(0xa8a8a8))
            .line_clamp(4)
            .text_ellipsis()
            .child(t)
    };
    let card = div()
        .w_full()
        .max_w(px(450.))
        .mx_auto()
        .mt(px(28.))
        .pt(px(36.))
        .pb(px(34.))
        .px(px(24.))
        .flex()
        .flex_col()
        .items_center()
        .rounded(px(16.))
        .border_1()
        .border_color(c(0x262626))
        .bg(gpui::linear_gradient(
            180.,
            gpui::linear_color_stop(c(0x161616), 0.),
            gpui::linear_color_stop(c(0x0d0d0d), 1.),
        ))
        .shadow(vec![gpui::BoxShadow {
            color: ca(0, 0, 0, 0.45),
            offset: gpui::point(px(0.), px(18.)),
            blur_radius: px(50.),
            spread_radius: px(0.),
            inset: false,
        }]);
    match p {
        Preview::Loading => card
            .child(eyebrow(t::newchat_invite()))
            .child(div().size(px(88.)).rounded(px(22.)).bg(white_a(0.06)))
            .child(div().mt(px(18.)).w(gpui::relative(0.58)).h(px(20.)).rounded(px(6.)).bg(white_a(0.06)))
            .child(div().mt(px(12.)).w(gpui::relative(0.82)).h(px(12.)).rounded(px(6.)).bg(white_a(0.06)))
            .child(div().mt(px(8.)).w(gpui::relative(0.5)).h(px(12.)).rounded(px(6.)).bg(white_a(0.06)))
            .child(div().id("cg-link-wait").status().mt(px(18.)).text_size(px(13.)).text_color(white_a(0.55)).child(t::newchat_invite_loading())),
        Preview::Go(_) => card
            .child(eyebrow(t::newchat_link()))
            .child(icon(Err("icons/vector-mark.svg"), 18.))
            .child(name(t::newchat_link_open().into()))
            .child(desc(t::newchat_link_open_desc().into())),
        Preview::Failed => card
            .child(eyebrow(t::newchat_invite()))
            .child(icon(Err("icons/vector_warning.svg"), 18.))
            .child(name(t::newchat_invite_failed().into()))
            .child(desc(t::newchat_invite_failed_desc().into())),
        Preview::Ready(info) => {
            let joined = member(&info.community_id);
            card.child(eyebrow(if joined { t::newchat_your_community() } else { t::newchat_invited() }))
                .child(icon(info.icon.clone().map(std::path::PathBuf::from).ok_or_else(crate::theme::group_face), 0.))
                .child(name(info.name.clone()))
                .when(!info.description.is_empty(), |d| d.child(desc(info.description.clone())))
                .when(joined, |d| {
                    d.child(
                        div()
                            .mt(px(16.))
                            .py(px(5.))
                            .pl(px(8.))
                            .pr(px(12.))
                            .rounded_full()
                            .bg(crate::theme::ta(crate::theme::ACCENT, 0.12))
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(12.))
                            .text_color(c(ACCENT))
                            .child(svg().path("icons/check.svg").size(px(14.)).text_color(c(ACCENT)))
                            .child(t::newchat_member()),
                    )
                })
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn invite_keys_from_any_wrapper() {
        let key = "naddr1qvzqqqr4gupzqmjxss3dld622uu8q#Zk3pQ9vT2xLm8RbN4cWd7YhJ";
        assert_eq!(
            super::invite_key(&format!("https://vectorapp.io/invite/{key}")).as_deref(),
            Some(key)
        );
        assert_eq!(
            super::invite_key(&format!("look: vector://invite/{key} !")).as_deref(),
            Some(key)
        );
        assert_eq!(
            super::invite_key("naddr1short#Zk3pQ9vT2xLm8RbN4cWd7YhJ"),
            None
        );
        assert_eq!(super::invite_key("npub1abc"), None);
    }

    #[test]
    fn invite_links_strip_and_tag() {
        let key = "naddr1qvzqqqr4gupzqmjxss3dld622uu8q#Zk3pQ9vT2xLm8RbN4cWd7YhJ";
        let text = format!("Come  hang https://armada.buzz/invite/{key} out");
        assert_eq!(super::invite_card_keys(&text), vec![key.to_string()]);
        assert_eq!(super::replace_invite_links(&text, ""), "Come hang out");
        assert_eq!(
            super::replace_invite_links(&format!("hi vector://invite/{key}"), "Community Invite"),
            "hi Community Invite"
        );
        assert!(super::invite_links(&format!("bare {key}")).is_empty());
        assert!(super::invite_links(&format!("https://x.io/other/{key}")).is_empty());
    }

    #[test]
    fn tracked_invite_links_card_once_and_leave_nothing() {
        let naddr = "naddr1qvzqqqr4gupzqmjxss3dld622uu8q";
        let frag = "Zk3pQ9vT2xLm8RbN4cWd7YhJ";
        let key = format!("{naddr}#{frag}");
        let clean = super::invite_url(&key);
        for link in [
            format!("https://vectorapp.io/invite/{naddr}?fbclid=IwAR0a-b_c#{frag}"),
            format!("https://vectorapp.io/invite/{naddr}/?utm_source=x&utm_medium=y#{frag}"),
            format!("https://vectorapp.io/invite/{naddr}#{frag}?fbclid=IwAR0a-b_c"),
            format!("https://vectorapp.io/invite/{naddr}#{frag}&fbclid=IwAR0a-b_c"),
            format!("vector://invite/{naddr}?fbclid=IwAR0a-b_c#{frag}"),
        ] {
            let text = format!("join {link}. ok?");
            assert_eq!(super::invite_card_keys(&text), vec![key.clone()], "{link}");
            assert_eq!(super::replace_invite_links(&text, ""), "join . ok?", "{link}");
            assert_eq!(super::invite_key(&link), Some(key.clone()), "{link}");
            let sent = if link.starts_with("vector:") { format!("vector://invite/{key}") } else { clean.clone() };
            assert_eq!(super::clean_invite_links(&text), format!("join {sent}. ok?"), "{link}");
        }
        assert_eq!(
            super::invite_key(&format!("{naddr}?fbclid=IwAR0a-b_c#{frag}")),
            Some(key.clone())
        );
        let text = format!("is it {clean}? yes");
        assert_eq!(super::clean_invite_links(&text), text);
        assert_eq!(super::replace_invite_links(&text, ""), "is it ? yes");
        for bad in [
            format!("https://vectorapp.io/invite/?fbclid=x#{frag}"),
            format!("https://vectorapp.io/invite/{naddr}?fbclid=x"),
            format!("https://vectorapp.io/invite/{naddr}#?fbclid=x"),
            format!("https://vectorapp.io/invite/npub1qvzqqqr4gupzqmjxss3dld622uu8q?x=1#{frag}"),
        ] {
            assert!(super::invite_links(&bad).is_empty(), "{bad}");
            assert_eq!(super::invite_key(&bad), None, "{bad}");
        }
    }

    #[test]
    fn profile_links_with_text_beyond_ascii() {
        let npub = "npub1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq"[..63].to_string();
        let link = format!("https://vectorapp.io/profile/{npub}");
        assert_eq!(super::extract_npub(&link), Some(npub.clone()));
        assert_eq!(super::extract_npub(&format!("{link}é")), Some(npub.clone()));
        assert_eq!(super::extract_npub(&format!("https://vectorapp.io/profile/{}é", &npub[..62])), None);
        assert_eq!(super::extract_npub("https://vectorapp.io/profile/東京"), None);
    }
}
