//! The presence document every device of the account shares (`vector/presence`, a synced pref):
//! the root, each audience's generation, who sees what, and the manual status.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::keys::{Audience, Root, Seed};
use crate::synced_prefs::{self, Pref};

/// Who sees this account's presence by default.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Accepted contacts and every Community the account is in.
    #[default]
    Public,
    /// Accepted contacts only.
    Private,
}

/// What the user picked in the status menu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Manual {
    /// Online while in use, Away when idle.
    #[default]
    Auto,
    Idle,
    Dnd,
    Invisible,
}

/// How one Community sees this account.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Show {
    #[default]
    Show,
    /// The status dot, no activities.
    Dot,
    Hide,
}

/// One activity's reach.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reach {
    pub contacts: bool,
    pub communities: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Activities {
    pub playing: Reach,
    pub listening: Reach,
    /// Voice Channels.
    pub voice: Reach,
    /// One-to-one calls.
    #[serde(default = "everyone")]
    pub dm_call: Reach,
    /// Typing in a chat with them. `None` until set here: [`Config::typing_reach`] reads the
    /// switch this replaced.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub typing: Option<Reach>,
    /// Recording a voice message for them.
    #[serde(default = "everyone")]
    pub recording: Reach,
    /// Uploading a file to them.
    #[serde(default = "everyone")]
    pub sending: Reach,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

fn everyone() -> Reach {
    Reach { contacts: true, communities: true }
}

impl Default for Activities {
    fn default() -> Self {
        let on = Reach { contacts: true, communities: true };
        Activities { playing: on, listening: Reach { contacts: false, communities: false }, voice: on, dm_call: on, typing: None, recording: on, sending: on }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Config {
    /// Hex of the 32-byte root.
    pub root: String,
    /// Shared audiences only: the restricted ones live in their own fields, so a build that
    /// predates them still reads this document.
    #[serde(default)]
    pub gens: BTreeMap<Audience, u32>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rgen: u32,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rdgen: u32,
    #[serde(default)]
    pub mode: Mode,
    #[serde(default)]
    pub status: Manual,
    /// When a manual status lapses back to Auto (unix secs).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status_until: Option<u64>,
    /// Contacts this account hides from.
    #[serde(default)]
    pub hide: BTreeSet<String>,
    /// Per-Community overrides; absent is [`Show::Show`] in Public mode and hidden in Private.
    #[serde(default)]
    pub communities: BTreeMap<String, Show>,
    #[serde(default)]
    pub act: Activities,
    /// Bots this account lets see its presence by DM.
    #[serde(default)]
    pub bots: BTreeSet<String>,
    /// Mini Apps whose activity stays private, by app id.
    #[serde(default)]
    pub apps_off: BTreeSet<String>,
    /// Music players removed from the built-in list, by app id.
    #[serde(default)]
    pub players_off: BTreeSet<String>,
    /// Also publish music on NIP-38 for other Nostr clients.
    #[serde(default)]
    pub music_public: bool,
    /// Keep which kind of device this is (desktop, phone, web) out of every slot.
    #[serde(default)]
    pub hide_device: bool,
    /// Send this account's SteamID with a Steam game, so friends there can Join through Steam.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub steam_profile: bool,
    /// The custom status line. `None` until written once, so a first device can carry over the
    /// public status it replaces; empty is cleared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// The words shown for typing: empty for the usual, a preset's id, or `own` for
    /// [`Self::typing_own`].
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub typing_says: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub typing_own: String,
    /// `:shortcode:`s in [`Self::text`], as the user's packs resolved them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub text_emoji: Vec<crate::types::EmojiTag>,
}

impl Config {
    pub fn fresh() -> Config {
        Config { root: crate::simd::hex::bytes_to_hex_string(Root::generate().as_bytes()), ..Default::default() }
    }

    pub fn from_json(s: &str) -> Option<Config> {
        let c: Config = serde_json::from_str(s).ok()?;
        c.root_key()?;
        Some(c)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn root_key(&self) -> Option<Root> {
        let b: [u8; 32] = super::keys::unhex(&self.root)?.try_into().ok()?;
        Some(Root::from_bytes(b))
    }

    pub fn gen(&self, a: Audience) -> u32 {
        match a {
            Audience::Restricted => self.rgen,
            Audience::RestrictedDot => self.rdgen,
            _ => self.gens.get(&a).copied().unwrap_or(0),
        }
    }

    pub fn seed(&self, a: Audience) -> Option<Seed> {
        Some(self.root_key()?.seed(a, self.gen(a)))
    }

    pub fn previous_seed(&self, a: Audience) -> Option<Seed> {
        let g = self.gen(a).checked_sub(1)?;
        Some(self.root_key()?.seed(a, g))
    }

    pub fn show_for(&self, community_id: &str) -> Show {
        match (self.mode, self.communities.get(community_id)) {
            (_, Some(s)) => *s,
            (Mode::Public, None) => Show::Show,
            (Mode::Private, None) => Show::Hide,
        }
    }

    /// Who sees this account typing.
    pub fn typing_reach(&self) -> Reach {
        self.act.typing.unwrap_or_else(|| {
            let on = crate::db::settings::get_sql_setting("send_typing_indicators".to_string()).ok().flatten().is_none_or(|v| v == "true" || v == "1");
            Reach { contacts: on, communities: on }
        })
    }

    /// The words chosen in place of "typing", whether or not this account's perks cover them.
    /// `lang`: the language own words are written in.
    pub fn typing_words(&self, lang: &str) -> Option<crate::activity::Says> {
        use crate::activity::Says;
        if self.typing_says == "own" { Says::own(&self.typing_own, lang) } else { Says::preset(&self.typing_says) }
    }

    /// The manual status as it stands at `now_secs`.
    pub fn status_at(&self, now_secs: u64) -> Manual {
        match self.status_until {
            Some(until) if now_secs >= until => Manual::Auto,
            _ => self.status,
        }
    }

    pub fn bump(&mut self, a: Audience) {
        match a {
            Audience::Restricted => self.rgen += 1,
            Audience::RestrictedDot => self.rdgen += 1,
            _ => *self.gens.entry(a).or_insert(0) += 1,
        }
    }
}

/// The cached document, or none before this account's copy is reconciled.
struct Cached;

fn cache() -> std::sync::Arc<std::sync::Mutex<Option<Config>>> {
    crate::db::current_session().scoped::<Cached, _>()
}

/// Drop the cached copy: the mirror changed underneath it.
pub(super) fn invalidate() {
    *cache().lock().unwrap_or_else(|e| e.into_inner()) = None;
}

/// The account's presence document. `None` until the synced copy has been reconciled, so two
/// devices never mint different roots; [`ensure`] mints one once that is known to be safe.
pub fn load() -> Option<Config> {
    let c = cache();
    let mut held = c.lock().unwrap_or_else(|e| e.into_inner());
    if held.is_none() {
        *held = synced_prefs::load_local_raw(Pref::Presence).and_then(|s| Config::from_json(&s));
    }
    held.clone()
}

/// Mint the root if the relays and this device both hold none.
pub fn ensure() -> Option<Config> {
    if let Some(c) = load() {
        return Some(c);
    }
    if !synced_prefs::is_hydrated(Pref::Presence) {
        return None;
    }
    let fresh = Config::fresh();
    save(&fresh).ok()?;
    Some(fresh)
}

/// Edit the document: saved now, synced to the account's other devices shortly after.
pub fn edit(f: impl FnOnce(&mut Config)) -> Result<Config, String> {
    let mut c = ensure().ok_or("presence settings are still syncing")?;
    let before = c.clone();
    f(&mut c);
    if c != before {
        save(&c)?;
    }
    Ok(c)
}

fn save(c: &Config) -> Result<(), String> {
    super::unsettle();
    synced_prefs::save_presence_debounced(&c.to_json())?;
    *cache().lock().unwrap_or_else(|e| e.into_inner()) = Some(c.clone());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The chosen status lives in the synced document, so a restart (and every other device,
    /// newest copy winning) comes back to it.
    #[test]
    fn the_chosen_status_survives_a_restart() {
        for m in [Manual::Idle, Manual::Dnd, Manual::Invisible, Manual::Auto] {
            let c = Config { status: m, ..Config::fresh() };
            let back = Config::from_json(&c.to_json()).expect("parses");
            assert_eq!(back.status_at(0), m);
        }
    }

    #[test]
    fn defaults_match_the_decisions() {
        let c = Config::fresh();
        assert_eq!(c.mode, Mode::Public);
        assert!(c.act.playing.contacts && c.act.playing.communities);
        assert!(c.act.voice.contacts && c.act.voice.communities);
        assert!(!c.act.listening.contacts && !c.act.listening.communities, "listening is opt-in");
        assert_eq!(c.show_for("x"), Show::Show);
        let private = Config { mode: Mode::Private, ..c.clone() };
        assert_eq!(private.show_for("x"), Show::Hide);
        assert_eq!(Config::from_json(&c.to_json()), Some(c));
    }

    #[test]
    fn a_bump_moves_one_audience() {
        let mut c = Config::fresh();
        let before = c.seed(Audience::Contacts).unwrap().view();
        let other = c.seed(Audience::Communities).unwrap().view();
        c.bump(Audience::Contacts);
        assert_ne!(c.seed(Audience::Contacts).unwrap().view(), before);
        assert_eq!(c.previous_seed(Audience::Contacts).unwrap().view(), before);
        assert_eq!(c.seed(Audience::Communities).unwrap().view(), other);
    }

    #[test]
    fn a_timed_status_lapses() {
        let c = Config { status: Manual::Dnd, status_until: Some(100), ..Config::fresh() };
        assert_eq!(c.status_at(99), Manual::Dnd);
        assert_eq!(c.status_at(100), Manual::Auto);
    }

    #[test]
    fn restricted_generations_stay_out_of_the_shared_map() {
        let mut c = Config::fresh();
        let shared = c.seed(Audience::Communities).unwrap().view();
        let before = c.seed(Audience::Restricted).unwrap().view();
        c.bump(Audience::Restricted);
        c.bump(Audience::RestrictedDot);
        assert_ne!(c.seed(Audience::Restricted).unwrap().view(), before);
        assert_eq!(c.seed(Audience::Communities).unwrap().view(), shared);
        assert_ne!(c.seed(Audience::Restricted).unwrap().view(), c.seed(Audience::Communities).unwrap().view());
        let json = c.to_json();
        let doc: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(doc["gens"].as_object().unwrap().keys().all(|k| Audience::parse(k).is_some_and(|a| !a.is_restricted())));
        assert_eq!(Config::from_json(&json), Some(c));
    }

}
