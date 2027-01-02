//! Vector links in messages as pills naming the place (`golinks.js`): a community, a channel,
//! a message, or a place in the app. What a pill says comes from this device, never the link.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::SharedString;
use vector_core::golink::GoLink;

use crate::composer::LinkLabel;
use crate::data::Store;
use crate::t;
use crate::inline::{Look, Part, Pill, Target};

/// The pill for `url`, when it is a Vector link; `here` is the community the message is in.
pub fn pill(store: &Store, url: &str, here: Option<&str>, look: &Look) -> Option<Rc<Pill>> {
    let (parts, tip, dim) = if let Some(link) = GoLink::parse_url(url) {
        go(store, &link, here)
    } else if let Some(path) = place_path(url) {
        let (icon, names) = place_names(store, &path);
        let mut parts = vec![Part::Icon(icon)];
        for (i, n) in names.iter().enumerate() {
            if i > 0 {
                parts.push(sep());
            }
            parts.push(text(n.clone()));
        }
        (parts, Some(names.join(" › ")), false)
    } else if vector_core::golink::is_go_url(url) || url.starts_with("vector://go") {
        (
            vec![Part::Icon("icons/vector_warning.svg"), text(t::golink_broken().into())],
            Some(t::golink_broken_tip().into()),
            true,
        )
    } else {
        return None;
    };
    let mut look = look.clone();
    look.color = if dim {
        crate::theme::white_a(0.55)
    } else {
        crate::theme::c(crate::theme::PRIMARY)
    };
    look.weight = if dim { gpui::FontWeight::NORMAL } else { gpui::FontWeight::MEDIUM };
    Some(Rc::new(Pill {
        parts,
        look,
        tip: tip.filter(|t| !t.is_empty()).map(SharedString::from),
        target: Target::Link(url.to_string().into()),
    }))
}

/// A place or channel link as the message box draws it. Only a channel this account can open is
/// named; anything else stays the link it is.
pub fn composer_label(store: &Store, url: &str, here: Option<&str>) -> Option<LinkLabel> {
    if let Some(path) = place_path(url) {
        let (icon, names) = place_names(store, &path);
        // Unbroken, so a short place wraps whole as its pill does.
        let text = names.join(" › ").replace(' ', "\u{a0}");
        return Some(LinkLabel { text, icon: Some(icon) });
    }
    let GoLink::Channel { community, channel } = GoLink::parse_url(url)? else { return None };
    let com = store.community(&community)?;
    let ch = com.channel(&channel).filter(|ch| ch.visible())?;
    let room = if ch.name.is_empty() { t::golink_channel().to_string() } else { ch.name.clone() };
    let icon = ch.is_voice().then_some("icons/volume-max.svg");
    let mut text = if ch.is_voice() { room } else { format!("#{room}") };
    if here != Some(community.as_str()) {
        let name = if com.name.is_empty() { t::community_unnamed().to_string() } else { com.name.clone() };
        text = format!("{name} › {text}");
    }
    Some(LinkLabel { text, icon })
}

/// Where a linked message is on this device, once the database has said.
#[derive(Clone)]
pub struct Located {
    pub chat: Option<String>,
    pub deleted: bool,
}

#[derive(Clone)]
enum Asked {
    Wanted,
    Asking,
    Known(Located),
}

thread_local! {
    static LOCATED: RefCell<HashMap<String, Asked>> = RefCell::new(HashMap::new());
}

/// What the database said of `message`; asked for on first sight.
fn located(message: &str) -> Option<Located> {
    LOCATED.with(|l| {
        let mut l = l.borrow_mut();
        match l.get(message) {
            Some(Asked::Known(at)) => Some(at.clone()),
            Some(_) => None,
            None => {
                l.insert(message.to_string(), Asked::Wanted);
                None
            }
        }
    })
}

/// The linked messages a pill has asked about, now being asked of the database.
pub fn take_wanted() -> Vec<String> {
    LOCATED.with(|l| {
        let mut l = l.borrow_mut();
        let wanted: Vec<String> = l.iter().filter(|(_, a)| matches!(a, Asked::Wanted)).map(|(m, _)| m.clone()).collect();
        for m in &wanted {
            l.insert(m.clone(), Asked::Asking);
        }
        wanted
    })
}

/// Forget every answer: whether a message is on this device is the account's to say.
pub fn forget_all() {
    LOCATED.with(|l| l.borrow_mut().clear());
}

/// The database's answer for a linked message.
pub fn settle(message: String, at: Located) {
    LOCATED.with(|l| l.borrow_mut().insert(message, Asked::Known(at)));
}

fn text(t: String) -> Part {
    Part::Text { text: t.into(), alpha: 1., strike: false }
}

fn sep() -> Part {
    Part::Text { text: "›".into(), alpha: 0.5, strike: false }
}

fn community_icon(store: &Store, community: &str) -> Part {
    Part::Avatar(match store.icon(community) {
        Some(p) => p.into(),
        None => crate::theme::group_face().into(),
    })
}

fn go(store: &Store, link: &GoLink, here: Option<&str>) -> (Vec<Part>, Option<String>, bool) {
    let (community, channel, message) = match link {
        GoLink::Community { community } => (Some(community), None, None),
        GoLink::Channel { community, channel } => (Some(community), Some(channel), None),
        GoLink::ChannelMessage { community, channel, message } => (Some(community), Some(channel), Some(message)),
        GoLink::Message { message } => (None, None, Some(message)),
    };
    let Some(cid) = community else {
        return dm_message(store, message.map(String::as_str).unwrap_or(""));
    };
    let Some(com) = store.community(cid) else {
        return (
            vec![Part::Icon("icons/users-multi.svg"), text(t::golink_unknown_community().into())],
            Some(t::golink_unknown_community_tip().into()),
            true,
        );
    };
    let name = if com.name.is_empty() { t::community_unnamed().to_string() } else { com.name.clone() };
    let Some(chid) = channel else {
        return (vec![community_icon(store, cid), text(name.clone())], Some(name), false);
    };
    let mut parts = Vec::new();
    if here != Some(cid.as_str()) {
        parts.push(community_icon(store, cid));
        parts.push(Part::Text { text: name.clone().into(), alpha: 0.8, strike: false });
        parts.push(sep());
    }
    let Some(ch) = com.channel(chid) else {
        parts.push(Part::Icon("icons/channel-hash.svg"));
        parts.push(text(t::golink_unknown_channel().into()));
        return (parts, Some(t::golink_unknown_channel_tip().into()), true);
    };
    let room = if ch.name.is_empty() { t::golink_channel().to_string() } else { ch.name.clone() };
    let voice = ch.is_voice();
    let room_icon = if voice { "icons/volume-max.svg" } else { "icons/channel-hash.svg" };
    let room_ref = if voice { room.clone() } else { format!("#{room}") };
    if !ch.visible() {
        parts.push(Part::Icon("icons/locked.svg"));
        parts.push(text(room));
        return (parts, Some(t::golink_private_channel_tip(&*name).into()), true);
    }
    parts.push(Part::Icon(room_icon));
    parts.push(text(room));
    if let Some(message) = message {
        parts.push(sep());
        parts.push(Part::Icon("icons/chat-bubble.svg"));
        return match located(message) {
            Some(at) if at.chat.as_deref() != Some(chid.as_str()) && at.deleted => {
                parts.push(text(t::golink_deleted().into()));
                (parts, Some(t::golink_deleted_message().into()), true)
            }
            Some(at) if at.chat.as_deref() != Some(chid.as_str()) => (parts, Some(t::golink_not_here_yet().into()), true),
            _ => (parts, Some(t::golink_message_in_tip(&*name, &*room_ref).into()), false),
        };
    }
    (parts, Some(t::golink_room_in_tip(&*name, &*room_ref).into()), false)
}

fn dm_message(store: &Store, message: &str) -> (Vec<Part>, Option<String>, bool) {
    match located(message) {
        Some(Located { chat: None, deleted: true }) => {
            return (vec![Part::Icon("icons/chat-bubble.svg"), text(t::golink_deleted_message().into())], Some(t::golink_deleted_message().into()), true);
        }
        Some(Located { chat: None, deleted: false }) => {
            return (vec![Part::Icon("icons/chat-bubble.svg"), text(t::golink_message().into())], Some(t::golink_not_here_yet().into()), true);
        }
        _ => {}
    }
    let chat = store
        .chats
        .iter()
        .find(|c| c.messages.iter().any(|m| m.id == message));
    match chat {
        Some(c) if store.community_of(&c.id).is_none() => {
            let name = store.name(&c.id);
            (
                vec![text(format!("@{name}")), sep(), Part::Icon("icons/chat-bubble.svg")],
                Some(t::golink_message_with_tip(&*name).into()),
                false,
            )
        }
        _ => (
            vec![Part::Icon("icons/chat-bubble.svg"), text(t::golink_message().into())],
            None,
            false,
        ),
    }
}

/// A whole URL naming a place in the app, as its path (`settings/privacy`).
fn place_path(url: &str) -> Option<String> {
    let a = vector_core::deep_link::parse_deep_link(url)?;
    match a.action_type.as_str() {
        "settings" if a.target.is_empty() => Some("settings".into()),
        "settings" => Some(format!("settings/{}", a.target)),
        "nexus" if a.target.is_empty() => Some("nexus".into()),
        "nexus" => Some(format!("nexus/{}", a.target)),
        "requests" => Some("requests".into()),
        _ => None,
    }
}

fn place_names(store: &Store, path: &str) -> (&'static str, Vec<String>) {
    let mut it = path.split('/');
    let kind = it.next().unwrap_or("");
    let (first, second) = (it.next(), it.next());
    match kind {
        "nexus" => {
            let names = match first {
                Some(id) => {
                    let name = crate::backend::market::find(id)
                        .or_else(|| store.fixture_market.iter().find(|a| a.id == id).cloned())
                        .map(|a| a.name)
                        .unwrap_or_else(|| id.to_string());
                    vec![t::store_title().into(), name]
                }
                None => vec![t::store_title().into()],
            };
            ("icons/nexus.svg", names)
        }
        "requests" => ("icons/mail.svg", vec![t::chats_tab_requests().into()]),
        _ => {
            let cats = crate::settings::categories(&crate::settings::Offers {
                voice: crate::backend::transcribe::AVAILABLE,
                routing: true,
                updates: true,
            });
            let icon = "icons/settings.svg";
            let first = first.unwrap_or("");
            let direct = cats.iter().find(|c| c.id == first);
            let cat = direct.or_else(|| {
                second
                    .is_none()
                    .then(|| cats.iter().find(|c| c.anchors.iter().any(|a| a.id == first)))
                    .flatten()
            });
            let Some(cat) = cat else {
                return (icon, vec![t::settings_title().into()]);
            };
            let want = second.unwrap_or(if direct.is_some() { "" } else { first });
            match cat.anchors.iter().find(|a| a.id == want) {
                Some(a) => (icon, vec![(cat.label)().to_string(), (a.label)().to_string()]),
                None => (icon, vec![(cat.label)().to_string()]),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::composer_label;
    use crate::data::Store;
    use vector_core::golink::GoLink;

    #[test]
    fn the_message_box_names_places_in_the_app() {
        let store = Store::from_fixtures(std::path::Path::new(crate::FIXTURES)).unwrap();
        let label = |url: &str| composer_label(&store, url, None).map(|l| (l.text, l.icon));
        let settings = crate::t::settings_title().replace(' ', "\u{a0}");
        assert_eq!(label("https://vectorapp.io/go#settings"), Some((settings, Some("icons/settings.svg"))));
        let (text, icon) = label("https://vectorapp.io/go#settings/updates/updates").unwrap();
        assert!(text.contains("\u{a0}›\u{a0}") && !text.contains(' '), "{text}");
        assert_eq!(icon, Some("icons/settings.svg"));
        assert_eq!(label("https://vectorapp.io/go#requests").unwrap().1, Some("icons/mail.svg"));
        assert_eq!(label("https://vectorapp.io/settings/privacy"), None);
    }

    #[test]
    fn the_message_box_names_only_channels_this_account_can_open() {
        let mut store = Store::from_fixtures(std::path::Path::new(crate::FIXTURES)).unwrap();
        let (community, other) = ("a".repeat(64), "b".repeat(64));
        let (text, voice, hidden) = ("c".repeat(64), "d".repeat(64), "e".repeat(64));
        let mut coms = store.communities.edit();
        let com = &mut coms[0];
        let name = com.name.clone();
        com.community_id = community.clone();
        com.channels.truncate(3);
        for (ch, (id, view)) in com.channels.iter_mut().zip([(&text, "chat"), (&voice, "voice"), (&hidden, "chat")]) {
            ch.channel_id = id.clone();
            ch.name = "room".into();
            ch.view = view.into();
            ch.private = *id == hidden;
            ch.readable = *id != hidden;
            ch.my_permissions = None;
        }
        drop(coms);
        let url = |community: &str, channel: &str| GoLink::Channel { community: community.into(), channel: channel.into() }.url();
        let label = |url: &str, here: Option<&str>| composer_label(&store, url, here).map(|l| (l.text, l.icon.is_some()));

        assert_eq!(label(&url(&community, &text), Some(&community)), Some(("#room".into(), false)));
        assert_eq!(label(&url(&community, &voice), Some(&community)), Some(("room".into(), true)));
        assert_eq!(label(&url(&community, &text), None), Some((format!("{name} › #room"), false)));
        for unnamed in [url(&community, &hidden), url(&community, &other), url(&other, &text), "https://vectorapp.io/go#c/x".into()] {
            assert_eq!(label(&unnamed, Some(&community)), None, "{unnamed}");
        }
        let message = GoLink::ChannelMessage { community: community.clone(), channel: text.clone(), message: other.clone() }.url();
        assert_eq!(label(&message, Some(&community)), None);
    }
}
