//! `window.vector.voice`: a game's voice party. The game describes where players are; Vector
//! owns the microphone and the sound, and the game never hears any of it.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::time::Duration;

use serde_json::{json, Value};
use tokio::sync::oneshot;
use vector_core::calls::party::{self, Change};

/// The Mini Apps this account has let start a party.
const ALLOWED_KEY: &str = "voice_party_apps";
const ASK_FOR: Duration = Duration::from_secs(120);
const FEED_EVERY: Duration = Duration::from_millis(100);
/// Above this a player is talking.
const TALKING: f32 = 0.02;

#[derive(Default)]
struct Windows {
    /// The window whose game holds the party.
    holder: Option<String>,
    asking: HashMap<String, oneshot::Sender<bool>>,
    /// Said no: not asked again until the window is reopened.
    refused: HashSet<String>,
}

// Process-wide, like the Mini App windows themselves: every one closes before an account swap.
static WINDOWS: std::sync::LazyLock<Mutex<Windows>> = std::sync::LazyLock::new(Default::default);

fn windows() -> std::sync::MutexGuard<'static, Windows> {
    WINDOWS.lock().unwrap_or_else(|e| e.into_inner())
}

/// The window whose game holds the party.
pub fn holder() -> Option<String> {
    windows().holder.clone()
}

/// `voice.join()` from window `label`.
pub async fn join(label: &str, unplaced: Option<&str>) -> Result<Value, String> {
    let topic = super::voice_topic(label).await?;
    let (name, app) = super::presence::app_of(label).ok_or("this window is closing")?; // i18n-exempt: reply to the Mini App's script
    if !allowed(&app) {
        ask(label, &name).await?;
        allow(&app)?;
    }
    let audio = super::prepare_voice().await;
    let joined = party::join(party::Join {
        topic: topic.clone(),
        title: name,
        strangers: super::presence::is_public(label),
        hear_unplaced: unplaced != Some("nowhere"),
    })
    .await;
    if joined.is_err() {
        audio.failed();
    }
    joined?;
    windows().holder = Some(label.to_string());
    let label = label.to_string();
    vector_core::db::spawn_bound(feed(label, topic));
    Ok(Value::Null)
}

/// `space`, `listener`, `players` and `reach`.
pub fn change(label: &str, change: Change) -> Result<Value, String> {
    if windows().holder.as_deref() != Some(label) {
        return Err("Not in a voice party".into()); // i18n-exempt: reply to the Mini App's script
    }
    party::change(change).map(|_| Value::Null)
}

pub async fn leave(label: &str) -> Result<Value, String> {
    let held = {
        let mut w = windows();
        let held = w.holder.as_deref() == Some(label);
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
    }
    let _ = leave(label).await;
}

fn allowed_apps() -> Vec<String> {
    vector_core::db::get_sql_setting(ALLOWED_KEY.to_string()).ok().flatten().and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default()
}

fn allowed(app: &str) -> bool {
    allowed_apps().iter().any(|a| a == app)
}

fn allow(app: &str) -> Result<(), String> {
    let mut apps = allowed_apps();
    if !apps.iter().any(|a| a == app) {
        apps.push(app.to_string());
        vector_core::db::set_sql_setting(ALLOWED_KEY.to_string(), serde_json::to_string(&apps).map_err(|e| e.to_string())?)?;
    }
    Ok(())
}

/// Ask the player, in the host's own dialog, whether this game may use the microphone.
async fn ask(label: &str, name: &str) -> Result<(), String> {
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
        rx
    };
    super::ask_voice(label, name);
    let yes = matches!(vector_core::rt::time::timeout(ASK_FOR, answered).await, Ok(Ok(true)));
    let mut w = windows();
    w.asking.remove(label);
    if !yes {
        w.refused.insert(label.to_string());
        return Err(NO.into());
    }
    Ok(())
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
        if windows().holder.as_deref() != Some(label.as_str()) {
            return;
        }
        let Some(state) = party::snapshot().filter(|s| s.channel_id == channel) else {
            if party::joining() {
                continue;
            }
            // Left from Vector's own controls, or taken down by another call.
            windows().holder = None;
            ended(&label);
            return;
        };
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
