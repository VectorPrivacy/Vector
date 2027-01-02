//! "Playing <app>" for every open Mini App, and `window.vector.presence` for apps that say more.
//! The most recently opened or focused app is the one shown; closing it falls back to the next.

use std::sync::Mutex;

use vector_core::presence::{Activity, publish::Playing};

/// Vector-only APIs for Mini App developers; undefined in plain WebXDC hosts, so apps
/// feature-detect `window.vector`.
// i18n-exempt: script for the Mini App's page
pub const VECTOR_API: &str = r#"(function () {
    if (window.vector) return;
    var joins = [];
    function call(op, extra) {
        var c = { op: op };
        for (var k in (extra || {})) c[k] = extra[k];
        return window.__TAURI__.core.invoke('miniapp_call', { call: c });
    }
    var presence = Object.freeze({
        set: function (o) {
            o = o || {};
            var party = o.party && typeof o.party === 'object' ? [o.party.size | 0, o.party.max | 0] : null;
            return call('presence_set', {
                details: o.details == null ? null : String(o.details),
                state: o.state == null ? null : String(o.state),
                party: party,
                start: typeof o.start === 'number' ? Math.floor(o.start) : null,
                end: typeof o.end === 'number' ? Math.floor(o.end) : null,
                joinable: o.joinable === 'public' ? 'public' : (o.joinable ? 'members' : null),
            });
        },
        clear: function () { return call('presence_clear'); },
        onJoin: function (cb) { if (typeof cb === 'function') joins.push(cb); },
    });
    var heard = [], last = null;
    function change(c) { return call('voice_change', { change: c }); }
    var party = Object.freeze({
        space: function (s) { return change({ op: 'space', space: s || {} }); },
        listener: function (l) { return change({ op: 'listener', listener: l }); },
        players: function (p) { return change({ op: 'players', players: p || {} }); },
        reach: function (r) { return change({ op: 'reach', reach: +r }); },
        onchange: function (cb) {
            if (typeof cb !== 'function') return;
            heard.push(cb);
            if (last) cb(last);
        },
        leave: function () { return call('voice_leave'); },
    });
    var voice = Object.freeze({
        join: function (o) {
            return call('voice_join', { unplaced: o && o.unplaced === 'nowhere' ? 'nowhere' : null }).then(function () { return party; });
        },
    });
    Object.defineProperty(window, 'vector', { value: Object.freeze({ version: 1, presence: presence, voice: voice }) });
    Object.defineProperty(window, '__vectorVoice', { value: function (s) {
        last = s.joined ? s : null;
        heard.forEach(function (cb) { try { cb(s); } catch (e) {} });
        if (!s.joined) heard = [];
    } });
    Object.defineProperty(window, '__vectorPresenceJoin', { value: function (p) {
        joins.forEach(function (cb) { try { cb(p); } catch (e) {} });
    } });
})();
"#;

/// What an app asked to show beside its name.
#[derive(Clone, Debug, Default, serde::Deserialize)]
pub struct Rich {
    pub details: Option<String>,
    pub state: Option<String>,
    pub party: Option<[u32; 2]>,
    pub start: Option<u64>,
    pub end: Option<u64>,
    pub joinable: Option<String>,
}

struct Entry {
    label: String,
    name: String,
    app_id: String,
    /// Its App Store listing, when it came from there.
    store: Option<String>,
    topic: Option<String>,
    chat_id: String,
    message_id: String,
    /// It speaks sendUpdate or realtime, so another chat can be invited in.
    multiplayer: bool,
    /// The player agreed to make it Public; until then a public ask shows as members only.
    public: bool,
    asked: bool,
    opened_ms: u64,
    rich: Option<Rich>,
}

/// An open game another chat can be invited to.
#[derive(Clone, Debug, PartialEq)]
pub struct Game {
    pub label: String,
    pub name: String,
    pub chat_id: String,
    pub message_id: String,
    /// The instance's `webxdc-topic`: finds its message again after a send swaps the id.
    pub topic: Option<String>,
    pub store: Option<String>,
}

// Process-wide, like the Mini App windows themselves: every one closes before an account swap.
static OPEN: Mutex<Vec<Entry>> = Mutex::new(Vec::new());

fn publish(open: &[Entry]) {
    let playing = open.last().map(|e| {
        let r = e.rich.clone().unwrap_or_default();
        Playing {
            activity: Activity::Playing {
                name: e.name.clone(),
                // A program's id is its path, which names folders and often the person: kept here.
                app: (!crate::programs::is_program(&e.app_id)).then(|| e.app_id.clone()),
                store: e.store.clone(),
                details: r.details,
                state: r.state,
                start: Some(r.start.unwrap_or(e.opened_ms)),
                end: r.end,
                party: r.party.filter(|[n, max]| *max > 0 && n <= max),
                loc: None,
                join: join_of(e.public, r.joinable.is_some(), e.multiplayer),
                steam: None,
                sid: None,
            },
            topic: e.topic.clone(),
            app_id: e.app_id.clone(),
        }
    });
    crate::presence::send("set_playing", move || vector_core::presence::set_playing(playing));
}

/// Who may join: Public is the player's choice, whatever the app declares; an app alone
/// reaches members only, and any other multiplayer game whoever already holds its instance.
fn join_of(public: bool, app_joinable: bool, multiplayer: bool) -> Option<String> {
    if public {
        Some("public".to_string())
    } else if app_joinable {
        Some("members".to_string())
    } else {
        multiplayer.then(|| "shared".to_string())
    }
}

/// Where a window plays: its chat and app message, and whether it is multiplayer.
pub struct Seat<'a> {
    pub chat_id: &'a str,
    pub message_id: &'a str,
    pub multiplayer: bool,
}

/// A Mini App window opened (or came to the front again).
pub fn opened(label: &str, name: &str, app_id: &str, topic: Option<String>, seat: Seat) {
    let mut open = OPEN.lock().unwrap_or_else(|e| e.into_inner());
    let entry = match open.iter().position(|e| e.label == label) {
        Some(i) => open.remove(i),
        None => Entry {
            label: label.to_string(),
            name: vector_core::presence::wire::clean(name, 64),
            app_id: app_id.to_string(),
            store: crate::backend::market::id_of_hash(app_id),
            topic,
            chat_id: seat.chat_id.to_string(),
            message_id: seat.message_id.to_string(),
            multiplayer: seat.multiplayer,
            public: false,
            asked: false,
            opened_ms: vector_core::clock::now_ms(),
            rich: None,
        },
    };
    open.push(entry);
    publish(&open);
    crate::overlay::host::changed();
}

pub fn closed(label: &str) {
    let mut open = OPEN.lock().unwrap_or_else(|e| e.into_inner());
    let before = open.len();
    open.retain(|e| e.label != label);
    if open.len() != before {
        publish(&open);
        crate::overlay::host::changed();
    }
}

/// Window `label`'s game goes by `name` from now on.
pub fn renamed(label: &str, name: &str) {
    let mut open = OPEN.lock().unwrap_or_else(|e| e.into_inner());
    let Some(e) = open.iter_mut().find(|e| e.label == label) else { return };
    e.name = name.to_string();
    publish(&open);
    crate::overlay::host::changed();
}

/// Window `label` now plays the instance `topic` as `chat_id`'s `message_id`.
pub fn reseated(label: &str, chat_id: &str, message_id: &str, topic: &str) {
    let mut open = OPEN.lock().unwrap_or_else(|e| e.into_inner());
    let Some(e) = open.iter_mut().find(|e| e.label == label) else { return };
    e.chat_id = chat_id.to_string();
    e.message_id = message_id.to_string();
    e.topic = Some(topic.to_string());
    publish(&open);
    crate::overlay::host::changed();
}

/// `window.vector.presence.set` / `.clear` from window `label`.
pub fn set(label: &str, rich: Option<Rich>) {
    let mut open = OPEN.lock().unwrap_or_else(|e| e.into_inner());
    let Some(e) = open.iter_mut().find(|e| e.label == label) else { return };
    let wants_public = rich.as_ref().is_some_and(|r| r.joinable.as_deref() == Some("public"));
    e.rich = rich;
    let ask = wants_public
        && !e.public
        && !e.asked
        && e.multiplayer
        && (vector_core::xdc_state::invite::guest_topic(&e.chat_id).is_none() || e.message_id.starts_with(vector_core::xdc_state::host::HOSTED))
        && (cfg!(not(target_family = "wasm")) || !is_solo(&e.chat_id));
    if ask {
        e.asked = true;
        super::notify(super::Notice::AskPublic(Game {
            label: e.label.clone(),
            name: e.name.clone(),
            chat_id: e.chat_id.clone(),
            message_id: e.message_id.clone(),
            topic: e.topic.clone(),
            store: e.store.clone(),
        }));
    }
    publish(&open);
}

/// A window playing alone, with no chat behind it.
pub fn is_solo(chat_id: &str) -> bool {
    chat_id.is_empty() || chat_id == "solo"
}

/// The chat a window's seat names; none for a solo or guest game, which has no chat behind it.
pub fn chat_of(chat_id: &str) -> Option<&str> {
    Some(chat_id).filter(|c| !is_solo(c) && vector_core::xdc_state::invite::guest_topic(c).is_none())
}

/// The player agreed: window `label`'s game is Public from now on.
pub fn made_public(label: &str) {
    let mut open = OPEN.lock().unwrap_or_else(|e| e.into_inner());
    let Some(e) = open.iter_mut().find(|e| e.label == label) else { return };
    e.public = true;
    publish(&open);
}

/// Switched back: window `label`'s lobby comes down. Anyone already holding its keys can still join.
pub fn made_private(label: &str) {
    let mut open = OPEN.lock().unwrap_or_else(|e| e.into_inner());
    let Some(e) = open.iter_mut().find(|e| e.label == label) else { return };
    e.public = false;
    publish(&open);
}

/// The name window `label`'s game goes by, and what it is: its App Store listing, or its
/// package's hash.
pub fn app_of(label: &str) -> Option<(String, String)> {
    OPEN.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|e| e.label == label).map(|e| (e.name.clone(), e.store.clone().unwrap_or_else(|| e.app_id.clone())))
}

/// The hash of the bundle window `label` runs.
pub fn hash_of(label: &str) -> Option<String> {
    OPEN.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|e| e.label == label).map(|e| e.app_id.clone())
}

/// Where window `label` plays now: (chat, message, topic). A solo game hosted since its
/// window opened plays somewhere else than the opener remembers.
pub fn seat_of(label: &str) -> Option<(String, String, Option<String>)> {
    OPEN.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|e| e.label == label).map(|e| (e.chat_id.clone(), e.message_id.clone(), e.topic.clone()))
}

/// Whether window `label` is still open as a Public game.
pub fn is_public(label: &str) -> bool {
    OPEN.lock().unwrap_or_else(|e| e.into_inner()).iter().any(|e| e.label == label && e.public)
}

/// The `webxdc-topic` window `label` plays.
pub fn topic_of(label: &str) -> Option<String> {
    OPEN.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|e| e.label == label).and_then(|e| e.topic.clone())
}

/// The windows playing instance `topic`: someone joined it.
pub fn labels_for(topic: &str) -> Vec<String> {
    OPEN.lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .filter(|e| e.topic.as_deref() == Some(topic))
        .map(|e| e.label.clone())
        .collect()
}

/// Open multiplayer games, most recent first. One played alone is hosted on its first invite,
/// where the host can do that.
pub fn games() -> Vec<Game> {
    let hosts = cfg!(not(target_family = "wasm"));
    OPEN.lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .rev()
        .filter(|e| e.multiplayer && (hosts || !is_solo(&e.chat_id)))
        .map(|e| Game { label: e.label.clone(), name: e.name.clone(), chat_id: e.chat_id.clone(), message_id: e.message_id.clone(), topic: e.topic.clone(), store: e.store.clone() })
        .collect()
}

/// Every open game, solo ones too, as the overlay sees it.
pub fn overlays() -> Vec<crate::overlay::Game> {
    OPEN.lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .map(|e| crate::overlay::Game {
            label: e.label.clone(),
            name: e.name.clone(),
            app_id: e.app_id.clone(),
            multiplayer: e.multiplayer,
            chat_id: e.chat_id.clone(),
            message_id: e.message_id.clone(),
            topic: e.topic.clone(),
            store: e.store.clone(),
            steam: None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{chat_of, join_of};

    #[test]
    fn solo_and_guest_games_have_no_chat() {
        assert_eq!(chat_of("npub1abc"), Some("npub1abc"));
        assert_eq!(chat_of(""), None);
        assert_eq!(chat_of("solo"), None);
        assert_eq!(chat_of(&vector_core::xdc_state::invite::guest_chat("TOPIC")), None);
    }

    #[test]
    fn a_public_game_offers_join_to_anyone_even_when_the_app_declares_nothing() {
        assert_eq!(join_of(true, false, false).as_deref(), Some("public"));
        assert_eq!(join_of(true, true, true).as_deref(), Some("public"));
        assert_eq!(join_of(false, true, false).as_deref(), Some("members"));
        assert_eq!(join_of(false, false, false), None);
    }

    #[test]
    fn a_multiplayer_game_is_joinable_by_whoever_shares_it_without_the_app_asking() {
        assert_eq!(join_of(false, false, true).as_deref(), Some("shared"));
        assert_eq!(join_of(false, true, true).as_deref(), Some("members"));
    }
}
