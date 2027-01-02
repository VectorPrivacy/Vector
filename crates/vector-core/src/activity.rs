//! What someone is doing in a chat right now: typing, recording a voice message, sending a file.
//!
//! Recording and sending ride the typing signal with one extra `activity` tag, so a client that
//! doesn't know the tag shows them as typing. A chat carries one state at a time, and a recording
//! or an upload silences plain typing there.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use nostr_sdk::prelude::Tag;
use web_time::Instant;

use crate::presence::Config;

pub const TAG: &str = "activity";
/// Typing lapses this long after it was last said.
pub const TYPING_SECS: u64 = 30;
/// A recording or upload lapses sooner: it is renewed while it runs.
pub const LIVE_SECS: u64 = 20;
/// Uploads done sooner than this say nothing.
const UPLOAD_GRACE: Duration = Duration::from_secs(5);
/// A slip of the finger says nothing.
const RECORD_GRACE: Duration = Duration::from_secs(1);
const BEAT: Duration = Duration::from_secs(6);
/// Every signal is a round trip or two to a remote signer. Under [`LIVE_SECS`] with room to spare.
const BEAT_REMOTE: Duration = Duration::from_secs(14);
/// An upload that hasn't moved in this long was lost track of.
const UPLOAD_STALE: Duration = Duration::from_secs(180);
const SEND_LIMIT: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    File,
    Image,
    Video,
    Audio,
    Voice,
}

impl FileKind {
    pub fn as_str(self) -> &'static str {
        match self {
            FileKind::File => "file",
            FileKind::Image => "image",
            FileKind::Video => "video",
            FileKind::Audio => "audio",
            FileKind::Voice => "voice",
        }
    }

    /// Anything unknown is a file.
    pub fn parse(s: &str) -> FileKind {
        match s {
            "image" => FileKind::Image,
            "video" => FileKind::Video,
            "audio" => FileKind::Audio,
            "voice" => FileKind::Voice,
            _ => FileKind::File,
        }
    }

    pub fn of(attachments: &[crate::types::Attachment]) -> FileKind {
        let one = |a: &crate::types::Attachment| {
            let ext = a.extension.to_ascii_lowercase();
            if a.name.is_empty() && matches!(ext.as_str(), "ogg" | "opus" | "m4a" | "wav") {
                return FileKind::Voice;
            }
            match crate::crypto::mime_from_extension(&ext).split('/').next() {
                Some("image") => FileKind::Image,
                Some("video") => FileKind::Video,
                Some("audio") => FileKind::Audio,
                _ => FileKind::File,
            }
        };
        let Some(first) = attachments.first().map(one) else { return FileKind::File };
        if attachments.iter().all(|a| one(a) == first) { first } else { FileKind::File }
    }
}

/// Ready-made words for typing. A preset goes out as its place here, counted from 1, so each viewer
/// reads it in their own language: only ever add to the end, and never reuse a place.
pub const PRESETS: [&str; 12] = [
    "yapping",
    "scribing",
    "pondering",
    "waffling",
    "spilling-tea",
    "ranting",
    "cooking",
    "scheming",
    "strongly-debating",
    "daydreaming",
    "overthinking",
    "typing-with-paws",
];
/// The longest own words after "is", in characters.
pub const OWN_MAX: usize = 16;
/// The perk tier that may pick ready-made words, and write own ones. What arrives is shown as it is.
pub const PRESET_TIER: u8 = 1;
pub const OWN_TIER: u8 = 3;

/// What joins a name to words the writer wrote, in the language they write in, so the sentence
/// reads as one whoever sees it. Empty where the language puts nothing there.
const JOINS: [(&str, &str); 26] = [
    ("en", "is"), ("af", "is"), ("ca", "està"), ("da", "er"), ("de", "ist"), ("eo", "estas"), ("es", "está"), ("et", "on"), ("fi", "on"),
    ("fr", "est"), ("gl", "está"), ("id", "sedang"), ("is", "er"), ("it", "sta"), ("jv", "lagi"), ("ms", "sedang"), ("nb", "er"), ("nl", "is"),
    ("nn", "er"), ("pt", "está"), ("ro", "este"), ("sq", "po"), ("sv", "är"), ("th", "กำลัง"), ("vi", "đang"), ("zh", "正在"),
];

/// The language of `tag` as [`JOINS`] lists it, or none that joins with nothing.
fn join_lang(tag: &str) -> &'static str {
    let base = tag.split(['-', '_']).next().unwrap_or_default().to_ascii_lowercase();
    JOINS.iter().find(|(l, _)| *l == base).map_or("und", |(l, _)| l)
}

/// The most hearts own words may hold.
const HEARTS_MAX: usize = 2;

fn heart(c: char) -> bool {
    matches!(c, '\u{2661}' | '\u{2665}' | '\u{2763}' | '\u{2764}' | '\u{1f499}'..='\u{1f49c}' | '\u{1f5a4}' | '\u{1f90d}'..='\u{1f90e}' | '\u{1f9e1}' | '\u{1fa75}'..='\u{1fa77}')
}

/// Drawn as a picture without being asked to. Symbols that are text by default (★ ♪ ☺ ✈) are not here.
fn emoji(c: char) -> bool {
    matches!(c,
        '\u{1f000}'..='\u{1faff}' | '\u{1fc00}'..='\u{1fffd}'
        | '\u{231a}'..='\u{231b}' | '\u{23e9}'..='\u{23ec}' | '\u{23f0}' | '\u{23f3}' | '\u{25fd}'..='\u{25fe}'
        | '\u{2614}'..='\u{2615}' | '\u{261d}' | '\u{2648}'..='\u{2653}' | '\u{267f}' | '\u{2693}' | '\u{26a1}'
        | '\u{26aa}'..='\u{26ab}' | '\u{26bd}'..='\u{26be}' | '\u{26c4}'..='\u{26c5}' | '\u{26ce}' | '\u{26d4}' | '\u{26ea}'
        | '\u{26f2}'..='\u{26f3}' | '\u{26f5}' | '\u{26f9}'..='\u{26fa}' | '\u{26fd}' | '\u{2705}' | '\u{270a}'..='\u{270d}'
        | '\u{2728}' | '\u{274c}' | '\u{274e}' | '\u{2753}'..='\u{2755}' | '\u{2757}' | '\u{2795}'..='\u{2797}'
        | '\u{27b0}' | '\u{27bf}' | '\u{2b1b}'..='\u{2b1c}' | '\u{2b50}' | '\u{2b55}')
}

/// Own words with nothing that hides, reorders or stacks, and no emoji beyond [`HEARTS_MAX`] hearts.
/// Spacing is left as typed, so a field can apply this while it is being written in.
pub fn plain(text: &str) -> String {
    // The zero-width joiners are not here: several scripts are spelt with them.
    let hidden = |c: char| {
        matches!(c, '\u{ad}' | '\u{61c}' | '\u{180e}' | '\u{200b}' | '\u{200e}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{20dd}'..='\u{20e4}' | '\u{feff}' | '\u{fff9}'..='\u{fffb}' | '\u{e0000}'..='\u{e007f}')
    };
    let joiner = |c: char| matches!(c, '\u{200c}' | '\u{200d}');
    let mut out = String::with_capacity(text.len());
    let mut hearts = 0;
    let mut chars = text.chars().map(|c| if c.is_control() { ' ' } else { c }).peekable();
    while let Some(c) = chars.next() {
        if heart(c) {
            if hearts < HEARTS_MAX {
                hearts += 1;
                out.push(c);
                // The red heart is black text without this.
                if c == '\u{2764}' && chars.next_if_eq(&'\u{fe0f}').is_some() {
                    out.push('\u{fe0f}');
                }
            }
        } else if hidden(c) || emoji(c) || matches!(c, '\u{fe0e}' | '\u{fe0f}') {
        } else if joiner(c) {
            // Only inside a word of a script that uses them, never left over from an emoji.
            let after_letter = out.chars().next_back().is_some_and(|p| p >= '\u{300}' && !joiner(p) && !p.is_whitespace() && !('\u{2000}'..='\u{2bff}').contains(&p) && !heart(p));
            if after_letter && !chars.peek().is_some_and(|n| heart(*n) || emoji(*n)) {
                out.push(c);
            }
        } else {
            // A keycap goes with the digit under it.
            let mut ahead = chars.clone();
            ahead.next_if_eq(&'\u{fe0f}');
            if ahead.next() != Some('\u{20e3}') {
                out.push(c);
            }
        }
    }
    out
}

/// What someone would rather be shown doing than "typing".
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Says {
    /// One of [`PRESETS`].
    Preset(&'static str),
    /// Their own, and the language they were written in, as [`JOINS`] lists it.
    Own { text: String, lang: &'static str },
}

impl Says {
    pub fn preset(id: &str) -> Option<Says> {
        PRESETS.iter().find(|p| **p == id).map(|p| Says::Preset(p))
    }

    /// `text` as every client shows it: one line of at most [`OWN_MAX`] characters, [`plain`].
    pub fn own(text: &str, lang: &str) -> Option<Says> {
        let clean = plain(&text.chars().take(256).collect::<String>());
        let line = clean.split_whitespace().collect::<Vec<_>>().join(" ");
        let cut: String = line.chars().take(OWN_MAX).collect();
        let cut = cut.trim_end();
        (!cut.is_empty()).then(|| Says::Own { text: cut.to_string(), lang: join_lang(lang) })
    }

    /// The word between a name and these, for own words.
    pub fn join(&self) -> &'static str {
        match self {
            Says::Own { lang, .. } => JOINS.iter().find(|(l, _)| l == lang).map_or("", |(_, w)| w),
            Says::Preset(_) => "",
        }
    }

    pub fn tier(&self) -> u8 {
        match self {
            Says::Preset(_) => PRESET_TIER,
            Says::Own { .. } => OWN_TIER,
        }
    }

    fn to_json(&self) -> serde_json::Value {
        match self {
            Says::Preset(id) => serde_json::json!({ "preset": id }),
            Says::Own { text, lang } => serde_json::json!({ "own": text, "lang": lang }),
        }
    }

    pub fn from_json(v: &serde_json::Value) -> Option<Says> {
        let s = |key: &str| v.get(key).and_then(serde_json::Value::as_str);
        s("preset").and_then(Says::preset).or_else(|| Says::own(s("own")?, s("lang").unwrap_or("en")))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Activity {
    Typing(Option<Says>),
    Recording { secs: u32 },
    Sending { kind: FileKind, percent: Option<u8> },
    /// Whatever they were doing ended with nothing sent.
    Stopped,
}

impl Activity {
    pub const TYPING: Activity = Activity::Typing(None);

    /// None for plain typing, whose event is unchanged.
    pub fn to_tag(&self) -> Option<Tag> {
        let values = match self {
            Activity::Typing(None) => return None,
            Activity::Typing(Some(Says::Preset(id))) => vec!["type".to_string(), PRESETS.iter().position(|p| p == id).map_or(0, |i| i + 1).to_string()],
            Activity::Typing(Some(Says::Own { text, lang })) => vec!["type".to_string(), String::new(), text.clone(), lang.to_string()],
            Activity::Recording { secs } => vec!["record".to_string(), secs.to_string()],
            Activity::Sending { kind, percent } => {
                let mut v = vec!["send".to_string(), kind.as_str().to_string()];
                v.extend(percent.map(|p| p.to_string()));
                v
            }
            Activity::Stopped => vec!["stop".to_string()],
        };
        Some(Tag::custom(TAG, values))
    }

    /// An activity this build doesn't know reads as typing.
    pub fn from_tags<'a>(tags: impl IntoIterator<Item = &'a Tag>) -> Activity {
        let Some(tag) = tags.into_iter().map(|t| t.as_slice()).find(|s| s.first().is_some_and(|n| n == TAG)) else {
            return Activity::TYPING;
        };
        let at = |i: usize| tag.get(i).map(String::as_str);
        match at(1) {
            Some("record") => Activity::Recording { secs: at(2).and_then(|s| s.parse().ok()).unwrap_or(0).min(24 * 3600) },
            Some("send") => Activity::Sending {
                kind: FileKind::parse(at(2).unwrap_or_default()),
                percent: at(3).and_then(|s| s.parse::<u8>().ok()).map(|p| p.min(100)),
            },
            Some("stop") => Activity::Stopped,
            Some("type") => Activity::Typing(match at(2) {
                Some("") => at(3).and_then(|text| Says::own(text, at(4).unwrap_or("en"))),
                n => n.and_then(|n| n.parse::<usize>().ok()?.checked_sub(1)).and_then(|i| PRESETS.get(i)).map(|p| Says::Preset(p)),
            }),
            _ => Activity::TYPING,
        }
    }

    /// How long this stands unless renewed.
    pub fn lasts_secs(&self) -> u64 {
        match self {
            Activity::Typing(_) => TYPING_SECS,
            Activity::Recording { .. } | Activity::Sending { .. } => LIVE_SECS,
            Activity::Stopped => 0,
        }
    }

    /// The `activity` field of a `typing-update` event.
    pub fn to_json(&self) -> serde_json::Value {
        match self {
            Activity::Typing(says) => serde_json::json!({ "kind": "typing", "says": says.as_ref().map(Says::to_json) }),
            Activity::Recording { secs } => serde_json::json!({ "kind": "record", "secs": secs }),
            Activity::Sending { kind, percent } => serde_json::json!({ "kind": "send", "file": kind.as_str(), "percent": percent }),
            Activity::Stopped => serde_json::json!({ "kind": "stop" }),
        }
    }

    pub fn from_json(v: &serde_json::Value) -> Activity {
        let n = |key: &str| v.get(key).and_then(serde_json::Value::as_u64);
        match v.get("kind").and_then(serde_json::Value::as_str) {
            Some("record") => Activity::Recording { secs: n("secs").unwrap_or(0) as u32 },
            Some("send") => Activity::Sending {
                kind: FileKind::parse(v.get("file").and_then(serde_json::Value::as_str).unwrap_or_default()),
                percent: n("percent").map(|p| p.min(100) as u8),
            },
            Some("stop") => Activity::Stopped,
            _ => Activity::Typing(v.get("says").and_then(Says::from_json)),
        }
    }
}

// ── Who may see it ───────────────────────────────────────────────────────────

/// Whether the account's Status and Activity settings let `chat` see `activity`.
pub fn allowed(chat: &str, activity: &Activity) -> bool {
    // Notes: nobody to tell.
    if crate::state::my_public_key().is_some_and(|me| nostr_sdk::prelude::ToBech32::to_bech32(&me).is_ok_and(|me| me == chat)) {
        return false;
    }
    let config = crate::presence::config::load().unwrap_or_default();
    let community = if chat.starts_with("npub1") {
        None
    } else {
        match crate::db::community::community_id_for_channel(chat) {
            Ok(Some(id)) => Some(id),
            _ => return false,
        }
    };
    allows(&config, chat, community.as_deref(), activity)
}

fn allows(config: &Config, chat: &str, community: Option<&str>, activity: &Activity) -> bool {
    let reach = match activity {
        Activity::Typing(_) => config.typing_reach(),
        Activity::Recording { .. } => config.act.recording,
        Activity::Sending { .. } => config.act.sending,
        // Only follows something that was shown.
        Activity::Stopped => return true,
    };
    match community {
        None => reach.contacts && !config.hide.contains(chat),
        Some(id) => reach.communities && config.show_for(id) == crate::presence::Show::Show,
    }
}

// ── What this client is doing ────────────────────────────────────────────────

struct Upload {
    id: String,
    kind: FileKind,
    percent: Option<u8>,
    began: Instant,
    /// When it last showed life.
    moved: Instant,
}

#[derive(Default)]
struct Doing {
    recording: Option<Instant>,
    uploads: Vec<Upload>,
    /// When we last said we were typing.
    typed: Option<Instant>,
    /// The others hold a recording or an upload from us.
    shown: bool,
    /// The loop telling this chat is running, and what wakes it early.
    beat: Option<Arc<tokio::sync::Notify>>,
}

enum Next {
    Say(Activity),
    Wait(Duration),
    End,
}

impl Doing {
    /// The one thing to say now. Recording outranks sending; the newest upload can't hide an older.
    fn next(&self, now: Instant, may: impl Fn(&Activity) -> bool) -> Next {
        let mut wait: Option<Duration> = None;
        let mut due = |began: Instant, grace: Duration| {
            let left = grace.saturating_sub(now.saturating_duration_since(began));
            if !left.is_zero() {
                wait = Some(wait.map_or(left, |w| w.min(left)));
            }
            left.is_zero()
        };
        if let Some(began) = self.recording {
            let a = Activity::Recording { secs: now.saturating_duration_since(began).as_secs() as u32 };
            if may(&a) && due(began, RECORD_GRACE) {
                return Next::Say(a);
            }
        }
        for u in &self.uploads {
            // Rough on purpose: nobody needs more, and a stranger learns less.
            let a = Activity::Sending { kind: u.kind, percent: u.percent.map(|p| p - p % 5) };
            // All bytes are up: the message itself is next.
            if u.percent != Some(100) && may(&a) && due(u.began, UPLOAD_GRACE) {
                return Next::Say(a);
            }
        }
        if self.shown && self.uploads.iter().all(|u| u.percent != Some(100)) {
            return Next::Say(Activity::Stopped);
        }
        match wait {
            Some(w) => Next::Wait(w),
            None if self.recording.is_none() && self.uploads.is_empty() => Next::End,
            // Switched off in settings, or publishing: look again in case that changes.
            None => Next::Wait(BEAT),
        }
    }

    fn typing_due(&self, now: Instant) -> bool {
        !self.shown && self.typed.is_none_or(|at| now.saturating_duration_since(at).as_secs() >= TYPING_SECS)
    }
}

struct Ours;
type Chats = Mutex<HashMap<String, Doing>>;

fn ours() -> Arc<Chats> {
    crate::db::current_session().scoped::<Ours, _>()
}

fn lock(chats: &Chats) -> MutexGuard<'_, HashMap<String, Doing>> {
    chats.lock().unwrap_or_else(|e| e.into_inner())
}

/// Whether [`typing`] would say anything now: cheap enough for every key press.
pub fn typing_due(chat: &str) -> bool {
    lock(&ours()).get(chat).is_none_or(|d| d.typing_due(Instant::now()))
}

/// The draft grew: tell `chat`, once per lapse, unless it already sees a recording or an upload.
/// `lang`: the language the app is in, which own words are written in.
pub async fn typing(chat: &str, lang: &str) {
    if !allowed(chat, &Activity::TYPING) {
        return;
    }
    {
        let ours = ours();
        let mut chats = lock(&ours);
        let d = chats.entry(chat.to_string()).or_default();
        if !d.typing_due(Instant::now()) {
            return;
        }
        d.typed = Some(Instant::now());
    }
    say(chat, Activity::Typing(my_words(lang))).await;
}

/// A message went to `chat`, which clears our typing there: the next draft tells them again.
pub fn message_sent(chat: &str) {
    if let Some(d) = lock(&ours()).get_mut(chat) {
        d.typed = None;
    }
}

/// The words this account chose for typing, while its perks still cover them.
fn my_words(lang: &str) -> Option<Says> {
    let says = crate::presence::config::load()?.typing_words(lang)?;
    (crate::badges::effective_tier() >= says.tier()).then_some(says)
}

/// Our voice recording for `chat` began.
pub fn recording_began(chat: &str) {
    change(chat, |d| d.recording = Some(Instant::now()));
}

/// The recording stopped, was sent or was thrown away. Harmless when there is none.
pub fn recording_ended() {
    let chats: Vec<String> = lock(&ours()).iter().filter(|(_, d)| d.recording.is_some()).map(|(c, _)| c.clone()).collect();
    for chat in chats {
        change(&chat, |d| d.recording = None);
    }
}

/// An upload for `chat` began, under its pending message's id.
pub fn upload_began(chat: &str, id: &str, kind: FileKind) {
    let now = Instant::now();
    let upload = Upload { id: id.to_string(), kind, percent: None, began: now, moved: now };
    change(chat, |d| {
        d.uploads.retain(|u| u.id != upload.id);
        d.uploads.push(upload);
    });
}

/// Said with the next beat, never as an event of its own. No `percent` while it is still being
/// prepared.
pub fn upload_progress(id: &str, percent: Option<u8>) {
    if let Some(u) = lock(&ours()).values_mut().flat_map(|d| d.uploads.iter_mut()).find(|u| u.id == id) {
        u.percent = percent.map(|p| p.min(100));
        u.moved = Instant::now();
    }
}

/// The upload is over. `sent`: its message is out, and clears the signal where it arrives.
pub fn upload_ended(id: &str, sent: bool) {
    let chat = lock(&ours()).iter().find(|(_, d)| d.uploads.iter().any(|u| u.id == id)).map(|(c, _)| c.clone());
    let Some(chat) = chat else { return };
    change(&chat, |d| {
        d.uploads.retain(|u| u.id != id);
        if sent {
            d.shown = false;
        }
    });
}

fn change(chat: &str, f: impl FnOnce(&mut Doing)) {
    let ours = ours();
    let mut chats = lock(&ours);
    let d = chats.entry(chat.to_string()).or_default();
    f(d);
    if let Some(beat) = &d.beat {
        beat.notify_one();
        return;
    }
    if d.recording.is_none() && d.uploads.is_empty() {
        return;
    }
    // Called from UI threads too, where a bare spawn panics.
    let _rt = crate::presence::enter();
    if !crate::rt::can_spawn() {
        return;
    }
    let wake = Arc::new(tokio::sync::Notify::new());
    d.beat = Some(wake.clone());
    drop(chats);
    let chat = chat.to_string();
    crate::db::spawn_bound(async move { beat(chat, wake).await });
}

/// Tells `chat` what we are doing until we aren't.
async fn beat(chat: String, wake: Arc<tokio::sync::Notify>) {
    let ours = ours();
    let gap = if crate::signer::is_bunker() { BEAT_REMOTE } else { BEAT };
    loop {
        // Settings are read each time, so switching one off ends it at the next beat.
        let may = [Activity::Recording { secs: 0 }, Activity::Sending { kind: FileKind::File, percent: None }].map(|a| allowed(&chat, &a));
        let next = {
            let mut chats = lock(&ours);
            let Some(d) = chats.get_mut(&chat) else { return };
            d.uploads.retain(|u| u.moved.elapsed() < UPLOAD_STALE);
            let next = d.next(Instant::now(), |a| if matches!(a, Activity::Recording { .. }) { may[0] } else { may[1] });
            match &next {
                Next::Say(a) => {
                    d.shown = *a != Activity::Stopped;
                    // Typing starts afresh once this is over.
                    d.typed = None;
                }
                Next::End => {
                    d.beat = None;
                    return;
                }
                Next::Wait(_) => {}
            }
            next
        };
        let wait = match next {
            Next::Say(a) => {
                let over = a == Activity::Stopped;
                say(&chat, a).await;
                if over {
                    continue;
                }
                gap
            }
            Next::Wait(w) => w,
            Next::End => return,
        };
        let _ = crate::rt::time::timeout(wait, wake.notified()).await;
    }
}

/// Best effort: a signal that can't go out in time isn't worth sending late.
async fn say(chat: &str, activity: Activity) {
    let sent = crate::rt::time::timeout(SEND_LIMIT, crate::signer::unprompted(async {
        if chat.starts_with("npub1") {
            crate::VectorCore.send_activity(chat, activity).await
        } else {
            crate::VectorCore.send_community_activity(chat, activity).await
        }
    }))
    .await;
    if let Ok(Err(e)) = sent {
        crate::log_debug!("[activity] not told: {e}");
    }
}

// ── What others are doing ────────────────────────────────────────────────────

/// Record that `npub` is doing `activity` in `chat` and tell the UI.
pub async fn show(chat: &str, npub: &str, until: u64, activity: Activity) {
    let typers = crate::state::STATE.lock().await.update_typing_and_get_active(chat, npub, until);
    crate::traits::emit_event(
        "typing-update",
        &serde_json::json!({ "conversation_id": chat, "typers": typers, "npub": npub, "activity": activity.to_json() }),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presence::Mode;

    const CHAT: &str = "npub1friend";

    fn upload(percent: Option<u8>, began: Instant) -> Upload {
        Upload { id: "pending-1".into(), kind: FileKind::Video, percent, began, moved: began }
    }

    fn said(n: Next) -> Option<Activity> {
        match n {
            Next::Say(a) => Some(a),
            _ => None,
        }
    }

    #[test]
    fn every_activity_survives_its_tag_and_its_json() {
        for a in [
            Activity::Recording { secs: 0 },
            Activity::Recording { secs: 754 },
            Activity::Sending { kind: FileKind::Voice, percent: None },
            Activity::Sending { kind: FileKind::Image, percent: Some(45) },
            Activity::Stopped,
            Activity::Typing(Says::preset("pondering")),
            Activity::Typing(Says::own("plotting revenge", "pt-BR")),
        ] {
            assert_eq!(Activity::from_tags(&[a.to_tag().unwrap()]), a);
            assert_eq!(Activity::from_json(&a.to_json()), a);
        }
        assert!(Activity::TYPING.to_tag().is_none());
        assert_eq!(Activity::from_json(&Activity::TYPING.to_json()), Activity::TYPING);
    }

    #[test]
    fn an_unknown_or_malformed_activity_is_still_something_sensible() {
        let read = |v: &[&str]| Activity::from_tags(&[Tag::custom(TAG, v.iter().map(|s| s.to_string()).collect::<Vec<_>>())]);
        assert_eq!(read(&["juggling", "3"]), Activity::TYPING);
        assert_eq!(read(&[]), Activity::TYPING);
        assert_eq!(read(&["type", "0"]), Activity::TYPING);
        assert_eq!(read(&["type", "999"]), Activity::TYPING);
        assert_eq!(read(&["type", "yapping"]), Activity::TYPING);
        assert_eq!(read(&["type", "9"]), Activity::Typing(Says::preset("strongly-debating")));
        assert_eq!(read(&["type", "", "\u{200b} "]), Activity::TYPING);
        assert_eq!(read(&["send", "hologram", "250"]), Activity::Sending { kind: FileKind::File, percent: Some(100) });
        assert_eq!(read(&["send"]), Activity::Sending { kind: FileKind::File, percent: None });
        assert_eq!(read(&["record", "-4"]), Activity::Recording { secs: 0 });
    }

    #[test]
    fn own_words_are_cut_and_cleaned_wherever_they_come_from() {
        let own = |s: &str| match Says::own(s, "en-GB") {
            Some(Says::Own { text, .. }) => text,
            _ => String::new(),
        };
        assert_eq!(own("plotting revenge"), "plotting revenge");
        assert_eq!(own("writing an entire essay about it"), "writing an entir");
        assert_eq!(own("  two\nlines\t"), "two lines");
        assert_eq!(own("\u{202e}desrever"), "desrever");
        assert_eq!(own("\n \u{200b}"), "");
        let join = |lang| Says::own("x", lang).unwrap().join();
        assert_eq!((join("en-GB"), join("es-419"), join("ja"), join("<b>evil</b>")), ("is", "está", "", ""));
        let essay = Activity::from_tags(&[Tag::custom(TAG, ["type".to_string(), String::new(), "x".repeat(4000)])]);
        assert_eq!(essay, Activity::Typing(Some(Says::Own { text: "x".repeat(OWN_MAX), lang: "en" })));
    }

    #[test]
    fn own_words_hold_no_emoji_but_a_heart_or_two() {
        for (typed, kept) in [
            ("vibing 😂🔥✨", "vibing "),
            ("in ❤️ with rust", "in ❤️ with rust"),
            ("♡ plotting ♡", "♡ plotting ♡"),
            ("💜💙💚🖤", "💜💙"),
            ("★ ♪ ☺ ✿ ~", "★ ♪ ☺ ✿ ~"),
            ("☀️✈️", "☀✈"),
            // Sequences leave nothing behind: a family, a skin tone, flags, keycaps, a burning heart.
            ("a👨\u{200d}👩\u{200d}👧b", "ab"),
            ("👍🏽🇬🇧🏴\u{e0067}\u{e007f}1️⃣#️⃣", ""),
            ("❤️\u{200d}🔥", "❤️"),
            ("🏳️\u{200d}🌈 ⚡⌚", " "),
        ] {
            assert_eq!(plain(typed), kept, "{typed:?}");
        }
        // Letters and the joiners their spelling needs, mid-word and while still being typed.
        for word in ["می\u{200c}روم", "می\u{200c}", "क्\u{200d}ष", "ශ්\u{200d}රී", "tiếng Việt", "正在想〰", "123 #1 © ™"] {
            assert_eq!(plain(word), word);
        }
        assert_eq!(Says::own("🎉🎉", "en"), None);
        assert_eq!(Activity::from_tags(&[Tag::custom(TAG, ["type", "", "gaming 🎮", "en"].map(String::from))]), Activity::Typing(Says::own("gaming", "en")));
    }

    #[test]
    fn a_quick_upload_says_nothing_and_a_long_one_reports_progress() {
        let t0 = Instant::now();
        let mut d = Doing { uploads: vec![upload(Some(33), t0)], ..Default::default() };
        assert!(matches!(d.next(t0 + Duration::from_secs(2), |_| true), Next::Wait(w) if w == Duration::from_secs(3)));
        let at = t0 + Duration::from_secs(5);
        assert_eq!(said(d.next(at, |_| true)), Some(Activity::Sending { kind: FileKind::Video, percent: Some(30) }));
        // Uploaded, being published: no beat that could land after the message.
        d.shown = true;
        d.uploads[0].percent = Some(100);
        assert!(matches!(d.next(at, |_| true), Next::Wait(_)));
    }

    #[test]
    fn recording_outranks_sending_and_a_cancel_is_told_once() {
        let t0 = Instant::now();
        let at = t0 + Duration::from_secs(12);
        let mut d = Doing { recording: Some(t0), uploads: vec![upload(None, t0)], ..Default::default() };
        assert_eq!(said(d.next(at, |_| true)), Some(Activity::Recording { secs: 12 }));
        d.shown = true;
        d.recording = None;
        d.uploads.clear();
        assert_eq!(said(d.next(at, |_| true)), Some(Activity::Stopped));
        d.shown = false;
        assert!(matches!(d.next(at, |_| true), Next::End));
    }

    #[test]
    fn a_shown_activity_silences_typing_and_a_switched_off_one_does_not() {
        let t0 = Instant::now();
        let at = t0 + Duration::from_secs(9);
        let mut d = Doing { recording: Some(t0), ..Default::default() };
        assert_eq!(said(d.next(at, |_| false)), None);
        assert!(d.typing_due(at), "recording is switched off, so typing goes out");
        d.shown = true;
        assert!(!d.typing_due(at));
        assert_eq!(said(d.next(at, |_| false)), Some(Activity::Stopped), "switched off midway");
        d.shown = false;
        d.typed = Some(at);
        assert!(!d.typing_due(at + Duration::from_secs(29)));
        assert!(d.typing_due(at + Duration::from_secs(30)));
    }

    #[tokio::test]
    async fn a_recording_holds_the_chat_until_it_ends() {
        let _guard = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        let wait = |ms| tokio::time::sleep(Duration::from_millis(ms));
        recording_began(CHAT);
        wait(100).await;
        assert!(typing_due(CHAT), "too short to say yet");
        wait(1300).await;
        assert!(!typing_due(CHAT), "typing keeps quiet while they see a recording");
        recording_ended();
        wait(300).await;
        assert!(typing_due(CHAT), "and picks up again after");
        lock(&ours()).get_mut(CHAT).unwrap().typed = Some(Instant::now());
        assert!(!typing_due(CHAT));
        message_sent(CHAT);
        assert!(typing_due(CHAT), "a sent message cleared it there, so the next draft says it again");
        assert!(lock(&ours()).get(CHAT).is_some_and(|d| d.beat.is_none()), "nothing left running");
    }

    #[test]
    fn each_indicator_has_its_own_switch_per_audience() {
        let rec = Activity::Recording { secs: 1 };
        let send = Activity::Sending { kind: FileKind::File, percent: None };
        let mut c = Config::fresh();
        c.act.typing = Some(crate::presence::config::Reach { contacts: true, communities: true });
        for a in [&Activity::TYPING, &rec, &send] {
            assert!(allows(&c, CHAT, None, a) && allows(&c, "chan", Some("com"), a), "on by default");
        }
        c.act.recording.contacts = false;
        c.act.sending.communities = false;
        assert!(!allows(&c, CHAT, None, &rec) && allows(&c, "chan", Some("com"), &rec));
        assert!(allows(&c, CHAT, None, &send) && !allows(&c, "chan", Some("com"), &send));
        assert!(allows(&c, CHAT, None, &Activity::TYPING));

        c.mode = Mode::Private;
        assert!(!allows(&c, "chan", Some("com"), &Activity::TYPING), "Contacts only");
        c.hide.insert(CHAT.to_string());
        assert!(!allows(&c, CHAT, None, &Activity::TYPING), "hidden from this contact");
    }
}
