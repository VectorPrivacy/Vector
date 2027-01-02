//! `window.vector.voice`: a game's voice party. The game describes where players are; Vector
//! owns the microphone and the sound, and the game never hears any of it.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::time::Duration;

use serde_json::{json, Value};
use tokio::sync::oneshot;
use vector_core::calls::party::{self, Change};

const PERMISSION: &str = "voice-chat";
const ASK_FOR: Duration = Duration::from_secs(120);
const FEED_EVERY: Duration = Duration::from_millis(100);
/// Above this a player is talking.
const TALKING: f32 = 0.02;

#[derive(Default)]
struct Windows {
    /// The window whose game holds the party, and its bundle hash.
    holder: Option<(String, String)>,
    asking: HashMap<String, oneshot::Sender<bool>>,
    /// Said no: not asked again until the window is reopened.
    refused: HashSet<String>,
    /// The player left from Vector's own controls: no rejoining until the window is reopened.
    left: HashSet<String>,
    /// Being asked about a game anyone may be in.
    among_strangers: HashSet<String>,
    /// Already told once that someone is talking to a muted player.
    nudged: HashSet<String>,
}

impl Windows {
    fn holds(&self, label: &str) -> bool {
        self.holder.as_ref().is_some_and(|h| h.0 == label)
    }
}

// Process-wide, like the Mini App windows themselves: every one closes before an account swap.
static WINDOWS: std::sync::LazyLock<Mutex<Windows>> = std::sync::LazyLock::new(Default::default);

fn windows() -> std::sync::MutexGuard<'static, Windows> {
    WINDOWS.lock().unwrap_or_else(|e| e.into_inner())
}

/// The window whose game holds the party.
pub fn holder() -> Option<String> {
    windows().holder.as_ref().map(|h| h.0.clone())
}

/// `voice.join()` from window `label`.
pub async fn join(label: &str, unplaced: Option<&str>) -> Result<Value, String> {
    let topic = super::voice_topic(label).await?;
    let gone = "this window is closing"; // i18n-exempt: reply to the Mini App's script
    let (name, _) = super::presence::app_of(label).ok_or(gone)?;
    let hash = super::presence::hash_of(label).ok_or(gone)?;
    let strangers = super::presence::is_public(label) || vector_core::xdc_state::invite::is_public(&topic);
    let first = permit(label, &name, &hash, strangers).await?;
    let audio = super::prepare_voice().await;
    let joined = party::join(party::Join {
        topic: topic.clone(),
        title: name,
        strangers,
        hear_unplaced: unplaced != Some("nowhere"),
        game: Some(hash.clone()),
    })
    .await;
    if joined.is_err() {
        audio.failed();
    }
    if joined?.invite_to_talk && first {
        super::voice_arrived_muted(label);
    }
    windows().holder = Some((label.to_string(), hash));
    let label = label.to_string();
    vector_core::db::spawn_bound(feed(label, topic));
    Ok(Value::Null)
}

/// `space`, `listener`, `players` and `reach`.
pub fn change(label: &str, change: Change) -> Result<Value, String> {
    if !windows().holds(label) {
        return Err("Not in a voice party".into()); // i18n-exempt: reply to the Mini App's script
    }
    party::change(change).map(|_| Value::Null)
}

pub async fn leave(label: &str) -> Result<Value, String> {
    let held = {
        let mut w = windows();
        let held = w.holds(label);
        if held {
            w.holder = None;
        }
        held
    };
    if held {
        party::leave().await;
        ended(label);
    }
    Ok(Value::Null)
}

/// Window `label` is gone: so is its party, and anything it was asking.
pub async fn closed(label: &str) {
    {
        let mut w = windows();
        w.asking.remove(label);
        w.refused.remove(label);
        w.left.remove(label);
        w.nudged.remove(label);
    }
    let _ = leave(label).await;
}

/// The player switched Voice Chat back on: window `label` may join again.
pub fn welcome(label: &str) {
    windows().left.remove(label);
}

/// Voice Chat may have been switched off for the game that holds the party.
pub async fn recheck() {
    let Some((label, hash)) = windows().holder.clone() else { return };
    if answered(&hash) != Ok(Some(true)) {
        let _ = leave(&label).await;
    }
}

fn answered(hash: &str) -> Result<Option<bool>, String> {
    vector_core::db::miniapps::get_miniapp_permission(hash, PERMISSION)
}

/// The game's Voice Chat permission, asked for the first time it's needed. Only a yes is kept:
/// a game with no App Store page would have nowhere to undo a no. `Ok(true)` if just asked.
async fn permit(label: &str, name: &str, hash: &str, strangers: bool) -> Result<bool, String> {
    if windows().left.contains(label) {
        return Err("The player left the voice party".into()); // i18n-exempt: reply to the Mini App's script
    }
    match answered(hash)? {
        Some(true) => Ok(false),
        Some(false) => Err("Voice Chat is turned off for this game".into()), // i18n-exempt: reply to the Mini App's script
        None => {
            ask(label, name, strangers).await?;
            vector_core::db::miniapps::set_miniapp_permission(hash, PERMISSION, true)?;
            Ok(true)
        }
    }
}

/// Ask the player, in the host's own dialog, whether this game may use Voice Chat.
async fn ask(label: &str, name: &str, strangers: bool) -> Result<(), String> {
    const NO: &str = "The player declined the voice party"; // i18n-exempt: reply to the Mini App's script
    let answered = {
        let mut w = windows();
        if w.refused.contains(label) {
            return Err(NO.into());
        }
        if w.asking.contains_key(label) {
            return Err("Already asking the player".into()); // i18n-exempt: reply to the Mini App's script
        }
        let (tx, rx) = oneshot::channel();
        w.asking.insert(label.to_string(), tx);
        if strangers {
            w.among_strangers.insert(label.to_string());
        }
        rx
    };
    super::ask_voice(label, name);
    let yes = matches!(vector_core::rt::time::timeout(ASK_FOR, answered).await, Ok(Ok(true)));
    let mut w = windows();
    w.asking.remove(label);
    w.among_strangers.remove(label);
    if !yes {
        w.refused.insert(label.to_string());
        return Err(NO.into());
    }
    Ok(())
}

/// What the question about window `label` says under its title.
pub fn ask_text(label: &str) -> gpui::SharedString {
    if windows().among_strangers.contains(label) { crate::t::miniapp_voice_text_public() } else { crate::t::miniapp_voice_text() }
}

/// The Unmute on a card over the game.
#[cfg(any(target_os = "android", target_family = "wasm"))]
pub fn unmute(label: &str) {
    if windows().holds(label) {
        let _ = party::set_deafened(false);
        let _ = party::set_muted(false);
    }
}

/// The player's answer to window `label`'s question.
pub fn answer(label: &str, yes: bool) {
    if let Some(asked) = windows().asking.remove(label) {
        let _ = asked.send(yes);
    }
}

/// The player's question on screen: a yes answers it, and putting it away any other way is a no.
pub struct Asked(pub Option<String>);

impl Asked {
    pub fn yes(mut self) {
        if let Some(label) = self.0.take() {
            answer(&label, true);
        }
    }
}

impl Drop for Asked {
    fn drop(&mut self) {
        if let Some(label) = self.0.take() {
            answer(&label, false);
        }
    }
}

/// What the game's window shows of the microphone.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mic {
    Off,
    Live,
    Muted,
}

fn ended(label: &str) {
    super::voice_mic(label, Mic::Off);
    super::voice_push(label, json!({ "joined": false }));
}

/// Tell the game who is in its party and who is talking, as it changes.
async fn feed(label: String, topic: String) {
    let channel = format!("party:{}", topic.to_ascii_uppercase());
    let mut told = Value::Null;
    loop {
        vector_core::rt::time::sleep(FEED_EVERY).await;
        if !windows().holds(&label) {
            return;
        }
        let Some(state) = party::snapshot().filter(|s| s.channel_id == channel) else {
            if party::joining() {
                continue;
            }
            {
                let mut w = windows();
                w.holder = None;
                // With no party anywhere, the player left it; otherwise another game took it.
                if party::snapshot().is_none() {
                    w.left.insert(label.clone());
                }
            }
            ended(&label);
            return;
        };
        if state.invite_to_talk
            && !state.deafened
            && let Some(p) = state.peers.iter().find(|p| p.level > TALKING && party::hears(&p.npub))
            && windows().nudged.insert(label.clone())
        {
            super::voice_nudge(&label, &p.npub);
        }
        let players: Vec<Value> = state
            .peers
            .iter()
            .map(|p| json!({ "addr": p.npub, "muted": p.muted, "deafened": p.deafened, "talking": p.level > TALKING, "level": (p.level * 50.0).round() / 50.0 }))
            .collect();
        let now = json!({ "joined": true, "muted": state.muted, "deafened": state.deafened, "talking": !state.muted && state.mic_level > TALKING, "players": players });
        if now != told {
            super::voice_mic(&label, if state.muted || state.deafened || !state.mic { Mic::Muted } else { Mic::Live });
            super::voice_push(&label, now.clone());
            told = now;
        }
    }
}
