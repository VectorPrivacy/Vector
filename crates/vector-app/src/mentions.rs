//! The `@mention` and `#channel` autocompletes (`mentions.js`, `MentionPopup.svelte`), and the
//! send-time swap of each picked `@Name` for what it names.

use std::collections::HashMap;
use std::rc::Rc;

use gpui::{AnyElement, App, IntoElement, ParentElement, SharedString, Styled, StyledImage, Window, div, px, svg};
use crate::pic::img;
use serde::Deserialize;
use vector_core::SerializableChat;

use crate::data::Store;
use crate::shortcodes::{Row, panel};
use crate::theme::*;

/// A Community's taggable Roles and who may ping everyone (`get_community_mentions`).
#[derive(Clone, Default, Deserialize)]
#[serde(default)]
pub struct Rules {
    pub anyone: bool,
    pub pingers: Vec<String>,
    pub roles: Vec<Role>,
}

#[derive(Clone, Default, Deserialize)]
#[serde(default)]
pub struct Role {
    pub id: String,
    #[serde(deserialize_with = "crate::kit::one_line_de")]
    pub name: String,
    pub color: Option<u32>,
    pub mentionable: bool,
    /// This account holds it, so naming it pings us.
    pub held: bool,
}

#[derive(Clone)]
pub enum Kind {
    Member { avatar: Option<std::path::PathBuf> },
    Role(Option<u32>),
    Everyone,
    /// Everyone online as it arrives.
    Here,
    Channel { voice: bool, url: String },
    /// Hands over to the `@time` picker.
    Time,
}

#[derive(Clone)]
pub struct Item {
    /// What the draft's `@name` becomes on send: an npub, `role:<id>`, `everyone` or `here`.
    pub npub: String,
    pub name: String,
    /// The real name behind a nickname, for matching.
    pub search: String,
    pub kind: Kind,
}

pub struct Popup {
    /// The `@` or `#`'s offset in the draft.
    pub start: usize,
    pub items: Vec<Item>,
    pub active: usize,
}

/// A letter or digit that a tag can't touch. CJK puts no space between words, so it isn't one.
fn glues(c: char) -> bool {
    c.is_alphanumeric() && !is_cjk(c)
}

/// Whether a tag may start right after `before`: not inside a word, an address or a path.
/// Underscores are looked past, as they also mark italics.
pub fn opens(before: &str) -> bool {
    !before.ends_with(['@', '/']) && !before.trim_end_matches('_').chars().next_back().is_some_and(glues)
}

/// Whether a tag may end right before `after`: punctuation such as `'s` or `)` closes it.
pub fn closes(after: &str) -> bool {
    !after.starts_with('@') && !after.trim_start_matches('_').chars().next().is_some_and(glues)
}

/// The `sigil` the caret is typing after, where a tag may open, no space since.
pub fn trigger(text: &str, caret: usize, sigil: char) -> Option<(usize, &str)> {
    let before = text.get(..caret)?;
    // CJK keyboards type the full-width sigil, and CJK text puts no space before it.
    let wide = char::from_u32(sigil as u32 + 0xFEE0).filter(|_| sigil.is_ascii_graphic());
    for (i, ch) in before.char_indices().rev() {
        if ch == sigil || Some(ch) == wide {
            return opens(&before[..i])
                .then(|| (i, &before[i + ch.len_utf8()..]));
        }
        if ch.is_whitespace() {
            return None;
        }
    }
    None
}

/// Ideographs, kana, Hangul and CJK punctuation: scripts written without spaces between words.
fn is_cjk(c: char) -> bool {
    matches!(c as u32, 0x1100..=0x11FF | 0x2E80..=0x9FFF | 0xA960..=0xA97F | 0xAC00..=0xD7FF | 0xF900..=0xFAFF | 0xFE30..=0xFE4F | 0xFF00..=0xFFEF | 0x20000..=0x3FFFF)
}

/// `getMentionCandidates`: who in this chat can be tagged, most recently active (spoken or
/// joined) first, then
/// the Roles and @everyone a Community lets me use.
pub fn candidates(
    store: &Store,
    chat: &SerializableChat,
    roster: &[String],
    rules: Option<&Rules>,
) -> Vec<Item> {
    let me = store.my_npub.as_str();
    let community = store.community_of(&chat.id);
    let mut last: HashMap<&str, u64> = HashMap::new();
    for m in chat.messages.iter().rev() {
        let sender = match (&m.npub, m.mine) {
            (_, true) => me,
            (Some(n), _) => n.as_str(),
            _ => chat.id.as_str(),
        };
        last.entry(sender).or_insert(m.at);
    }
    // A joiner is taggable, and recent, from their join line, before they've said anything.
    for l in store.system.get(&chat.id).into_iter().flatten() {
        if l.kind == 1 && l.npub.starts_with("npub1") {
            let at = last.entry(l.npub.as_str()).or_insert(l.at);
            *at = (*at).max(l.at);
        }
    }
    let mut npubs: Vec<&str> = chat.participants.iter().map(String::as_str).collect();
    if community.is_some() {
        npubs.extend(last.keys().copied());
        npubs.extend(roster.iter().map(String::as_str));
        npubs.extend(
            community
                .map(|c| c.members.iter().map(String::as_str))
                .into_iter()
                .flatten(),
        );
    }
    // A private channel's ping reaches only who reads it: its readers, and anyone seen posting there.
    let readers = community.and_then(|c| {
        let ch = c.channel(&chat.id).filter(|ch| ch.private)?;
        let owner = c.owner_npub.as_deref();
        Some(store.role_graphs.get(&c.community_id).map_or_else(
            || owner.map(str::to_string).into_iter().collect(),
            |g| g.readers(&ch.channel_id.to_ascii_lowercase(), owner),
        ))
    });
    let mut seen = std::collections::HashSet::new();
    npubs.retain(|n| {
        n.starts_with("npub1")
            && *n != me
            && readers.as_ref().is_none_or(|r| r.contains(*n) || last.contains_key(n))
            && seen.insert(*n)
    });
    let mut out: Vec<(u64, Item)> = npubs
        .into_iter()
        .map(|npub| {
            let shown = store.chat_name(npub, &chat.id);
            let real = store.name(npub);
            (
                last.get(npub).copied().unwrap_or(0),
                Item {
                    npub: npub.to_string(),
                    search: if real != shown { real } else { String::new() },
                    name: shown,
                    kind: Kind::Member {
                        avatar: store.avatar_path(npub),
                    },
                },
            )
        })
        .collect();
    out.sort_by(|a, b| b.0.cmp(&a.0));
    let mut out: Vec<Item> = out.into_iter().map(|(_, i)| i).collect();
    let mut count: HashMap<String, usize> = HashMap::new();
    for i in &out {
        *count.entry(i.name.clone()).or_default() += 1;
    }
    for i in &mut out {
        if count[&i.name] > 1 {
            i.name = format!("{} (~{})", i.name, &i.npub[5..9]);
        }
    }
    if let Some(c) = community {
        let none = Rules::default();
        let rules = rules.unwrap_or(&none);
        let all = c.is_owner
            || c.owner_npub.as_deref() == Some(me)
            || rules.anyone
            || rules.pingers.iter().any(|p| p == me);
        for r in rules.roles.iter().filter(|r| all || r.mentionable) {
            out.push(Item {
                npub: format!("role:{}", r.id),
                name: r.name.clone(),
                search: String::new(),
                kind: Kind::Role(r.color),
            });
        }
        if all {
            out.push(Item {
                npub: "everyone".into(),
                name: "everyone".into(),
                search: String::new(),
                kind: Kind::Everyone,
            });
            out.push(Item {
                npub: "here".into(),
                name: "here".into(),
                search: String::new(),
                kind: Kind::Here,
            });
        }
    }
    out
}

/// The open Community's channels a `#` can name, as links.
pub fn channels(store: &Store, chat: &str) -> Vec<Item> {
    let Some(c) = store.community_of(chat) else {
        return Vec::new();
    };
    c.channels
        .iter()
        .filter(|ch| ch.visible())
        .map(|ch| Item {
            npub: ch.channel_id.clone(),
            name: if ch.name.is_empty() {
                "channel".into()
            } else {
                ch.name.clone()
            },
            search: String::new(),
            kind: Kind::Channel {
                voice: ch.view == "voice",
                url: vector_core::golink::GoLink::Channel {
                    community: c.community_id.clone(),
                    channel: ch.channel_id.clone(),
                }
                .url(),
            },
        })
        .collect()
}

/// Name prefix, then substring, then (for people only) the npub; at most `max`.
pub fn filter(pool: &[Item], query: &str, max: usize) -> Vec<Item> {
    let q = query.to_lowercase();
    if q == "time" {
        return Vec::new();
    }
    let tier = |c: &Item| {
        let n = c.name.to_lowercase();
        let s = c.search.to_lowercase();
        if q.is_empty() || n.starts_with(&q) || (!s.is_empty() && s.starts_with(&q)) {
            0
        } else if n.contains(&q) || (!s.is_empty() && s.contains(&q)) {
            1
        } else if matches!(c.kind, Kind::Member { .. }) && c.npub.to_lowercase().contains(&q) {
            2
        } else {
            3
        }
    };
    let mut v: Vec<(u8, &Item)> = pool
        .iter()
        .map(|c| (tier(c), c))
        .filter(|(t, _)| *t < 3)
        .collect();
    v.sort_by_key(|(t, _)| *t);
    let mut out: Vec<Item> = v.into_iter().take(max).map(|(_, c)| c.clone()).collect();
    // After the people, so "@tim" + Enter still mentions Tim.
    let people = pool.first().is_none_or(|c| !matches!(c.kind, Kind::Channel { .. }));
    if people && !q.is_empty() && "time".starts_with(&q) {
        out.push(Item {
            npub: "@time".into(),
            name: "time".into(),
            search: String::new(),
            kind: Kind::Time,
        });
    }
    out
}

/// What a pick puts in place of `@query` or `#query`.
pub fn insert(item: &Item) -> String {
    match &item.kind {
        Kind::Channel { url, .. } => format!("{url} "), // i18n-exempt: inserted syntax
        Kind::Time => "@time ".into(), // i18n-exempt: inserted syntax
        _ => format!("@{} ", item.name),
    }
}

/// [`resolve`] undone: each tracked `@<npub>` reads as its name again.
pub fn restore(text: &str, tracked: &[(String, String)]) -> String {
    tracked.iter().fold(text.to_string(), |out, (name, npub)| out.replace(&format!("@{npub}"), &format!("@{name}"))) // i18n-exempt: mention syntax
}

/// Every tracked `@Name` standing alone becomes `@<npub>`, longest name first.
pub fn resolve(text: &str, tracked: &[(String, String)]) -> String {
    let mut sorted: Vec<&(String, String)> = tracked.iter().collect();
    sorted.sort_by_key(|(name, _)| std::cmp::Reverse(name.len()));
    let mut out = text.to_string();
    for (name, npub) in sorted {
        let code = vector_core::types::code_spans(&out);
        let needle = format!("@{name}");
        let mut res = String::with_capacity(out.len());
        let mut rest = out.as_str();
        while let Some(at) = rest.find(&needle) {
            let from = out.len() - rest.len() + at;
            let tag = !code.iter().any(|r| r.contains(&from))
                && opens(&out[..from])
                && closes(&out[from + needle.len()..]);
            res.push_str(&rest[..at]);
            if tag {
                res.push('@');
                res.push_str(npub);
            } else {
                res.push_str(&needle);
            }
            rest = &rest[at + needle.len()..];
        }
        res.push_str(rest);
        out = res;
    }
    out
}

pub fn view(p: &Popup, pick: Rc<dyn Fn(usize, &mut Window, &mut App)>) -> AnyElement {
    let header = match p.items.first().map(|i| &i.kind) {
        Some(Kind::Channel { .. }) => crate::t::mention_channels(),
        _ if p.items.iter().any(|i| !matches!(i.kind, Kind::Time)) => crate::t::mention_members(),
        _ => crate::t::mention_time(),
    };
    let rows = p
        .items
        .iter()
        .map(|item| {
            let (art, hint): (AnyElement, Option<SharedString>) = match &item.kind {
                Kind::Member { avatar } => (
                    img(avatar.clone().map_or_else(
                        || gpui::ImageSource::from(crate::theme::user_face()),
                        gpui::ImageSource::from,
                    ))
                    .object_fit(gpui::ObjectFit::Cover)
                    .size(px(30.))
                    .flex_shrink_0()
                    .rounded_full()
                    .border(px(1.5))
                    .border_color(white_a(0.1))
                    .object_fit(gpui::ObjectFit::Cover)
                    .into_any_element(),
                    None,
                ),
                Kind::Everyone | Kind::Here => (
                    img(crate::theme::user_face())
                        .size(px(30.))
                        .flex_shrink_0()
                        .rounded_full()
                        .border(px(1.5))
                        .border_color(white_a(0.1))
                        .into_any_element(),
                    matches!(item.kind, Kind::Here).then(crate::t::mention_here_hint),
                ),
                Kind::Role(color) => {
                    let tint = color.map_or(c(PRIMARY), |c| gpui::rgb(c & 0xffffff).into());
                    (
                        div()
                            .size(px(28.))
                            .flex_shrink_0()
                            .rounded_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(tint.opacity(0.16))
                            .child(svg().path("icons/at.svg").size(px(16.)).text_color(tint))
                            .into_any_element(),
                        Some(crate::t::mention_role()),
                    )
                }
                Kind::Time => (
                    div()
                        .size(px(28.))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(svg().path("icons/clock.svg").size(px(18.)).text_color(c(PRIMARY)))
                        .into_any_element(),
                    Some(crate::t::mention_time_hint()),
                ),
                Kind::Channel { voice, .. } => (
                    div()
                        .size(px(28.))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            svg()
                                .path(if *voice {
                                    "icons/volume-max.svg"
                                } else {
                                    "icons/channel-hash.svg"
                                })
                                .size(px(18.))
                                .text_color(c(0xb2b2b2)),
                        )
                        .into_any_element(),
                    Some(if *voice { crate::t::mention_voice() } else { crate::t::mention_text() }),
                ),
            };
            Row {
                art: Some(art),
                label: SharedString::from(item.name.clone()),
                hint,
            }
        })
        .collect();
    panel(
        "mention-selector",
        crate::shortcodes::title(&header, None),
        None,
        rows,
        p.active,
        342.,
        pick,
    )
}

#[cfg(test)]
mod tests {
    use super::{resolve, trigger};

    #[test]
    fn an_at_opens_after_a_space_cjk_or_at_the_start() {
        assert_eq!(trigger("@al", 3, '@'), Some((0, "al")));
        assert_eq!(trigger("hi @al", 6, '@'), Some((3, "al")));
        assert_eq!(trigger("me@al", 5, '@'), None);
        assert_eq!(trigger("(@al", 4, '@'), Some((1, "al")));
        assert_eq!(trigger("\"#gen", 5, '#'), Some((1, "gen")));
        assert_eq!(trigger("x.com/#top", 10, '#'), None);
        assert_eq!(trigger("hi @al x", 8, '@'), None);
        assert_eq!(trigger("こんにちは@太郎", 22, '@'), Some((15, "太郎")));
        assert_eq!(trigger("你好＠小明", 15, '@'), Some((6, "小明")));
        assert_eq!(trigger("＃雑談", 9, '#'), Some((0, "雑談")));
        assert_eq!(trigger("mail＠al", 9, '@'), None);
    }

    #[test]
    fn a_picked_name_sends_as_its_npub_longest_first() {
        let t = vec![
            ("Al".to_string(), "npub1al".to_string()),
            ("Alice".to_string(), "npub1alice".to_string()),
        ];
        assert_eq!(
            resolve("hey @Alice and @Al, @Alfred", &t),
            "hey @npub1alice and @npub1al, @Alfred"
        );
        assert_eq!(resolve("x@Al", &t), "x@Al");
    }

    #[test]
    fn punctuation_around_a_name_keeps_the_mention() {
        let t = vec![("Al".to_string(), "npub1al".to_string())];
        for (sent, wire) in [
            ("@Al's", "@npub1al's"),
            ("@Al\u{2019}s", "@npub1al\u{2019}s"),
            ("(@Al) \"@Al\" [@Al]", "(@npub1al) \"@npub1al\" [@npub1al]"),
            ("@Al-made, @Al/@Al…", "@npub1al-made, @npub1al/@Al…"),
            ("**@Al** _@Al_ ~~@Al~~ ||@Al||", "**@npub1al** _@npub1al_ ~~@npub1al~~ ||@npub1al||"),
            ("@Alさん", "@npub1alさん"),
        ] {
            assert_eq!(resolve(sent, &t), wire);
        }
        for kept in ["@Alf", "@Al2", "@Al_x", "x_@Al", "@@Al", "x.com/@Al", "@Al@host", "`@Al`", "```\n@Al\n```"] {
            assert_eq!(resolve(kept, &t), kept);
        }
    }
}
