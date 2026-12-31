//! This device's registrations: one per line, saying where to push and what for.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use nostr_sdk::prelude::*;
use serde::{Deserialize, Serialize};
use vector_push::bell::keys::{cut, enc, h, Id, Tag as Name, K};
use vector_push::bell::wire::{Answer, Endpoint, Op, Prefs, Refusal, Rule, MAX_PREFS};
use vector_push::bell::{member, Auth, Line};

use super::{authority, link, Reading, Which};
use crate::community::roles::Permissions;
use crate::community::v2::community::{ChannelV2, CommunityV2};
use crate::community::CommunityId;
use crate::db::settings::remove_setting;
use crate::notify::{self, NotifyLevel, MUTE_FOREVER, MUTE_OFF};
use crate::push::Device;
use crate::simd::hex::{bytes_to_hex_32, bytes_to_hex_string};

/// How often registrations are looked over with nothing having changed.
pub const CHECK_EVERY: std::time::Duration = std::time::Duration::from_secs(6 * 3600);
/// The pusher drops what it hasn't heard from in 90 days.
const RENEW_SECS: u64 = 7 * 86_400;
/// A refused one is worth asking about again this often: a ban may have been lifted.
const REFUSED_SECS: u64 = 86_400;

const MAX_BLOCKED: usize = 200;
const MAX_THREADS: usize = 200;

/// One registration as it stands at the pusher.
#[derive(Serialize, Deserialize, Clone)]
pub struct Row {
    pub read: K,
    poster: Option<Vec<u8>>,
    auth: Auth,
    /// Of the settings it carries.
    digest: K,
    seq: u64,
    at: u64,
    /// The pusher took it.
    ok: bool,
    /// The secret before this one: a push sealed under it may still be on its way.
    #[serde(default)]
    was: Option<K>,
}

impl Row {
    fn reading(&self, which: Which) -> Reading {
        let poster = self.poster.as_deref().and_then(|p| secp256k1::PublicKey::from_slice(p).ok());
        Reading { which, read: self.read, poster }
    }
}

type Rows = BTreeMap<String, Row>;

fn which_of(key: &str) -> Option<Which> {
    let id = |s: &str| crate::simd::hex::hex_to_bytes_32_checked(s);
    match key.strip_prefix('p') {
        Some(rest) => id(rest).map(Which::Posts),
        None if key.is_empty() => Some(Which::Community),
        None => id(key).map(Which::Channel),
    }
}

const ROWS: &str = "bells_lines:";

fn rows_key(cid: &str) -> String {
    format!("{ROWS}{cid}")
}

fn read_rows(cid: &str) -> Rows {
    super::kept(rows_key(cid)).unwrap_or_default()
}

fn write_rows(cid: &str, rows: &Rows) -> Result<(), String> {
    crate::db::current_session().scoped::<Writes, std::sync::atomic::AtomicU64>().fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if rows.is_empty() {
        return remove_setting(&rows_key(cid)).map(drop);
    }
    super::keep(rows_key(cid), rows)
}

struct Pass;
fn pass() -> Arc<tokio::sync::Mutex<()>> {
    crate::db::current_session().scoped::<Pass, _>()
}

// ── Names only this phone knows ──────────────────────────────────────────────

/// Its name at the pusher on this line: nothing ties it to another line's.
fn device_id(line: &Line, dev: &Device, bell: &vector_push::bell::Bell) -> Id {
    cut(&h("vector/bell/device", &[&line.0, dev.id.as_bytes(), &bell.secret().secret_bytes()]))
}

/// What a push says to name its line, which only this phone can place.
fn hint(line: &Line, dev: &Device, bell: &vector_push::bell::Bell) -> Name {
    cut(&h("vector/bell/hint", &[&line.0, dev.id.as_bytes(), &bell.secret().secret_bytes()]))
}

fn endpoint(dev: &Device, bell: &vector_push::bell::Bell) -> Result<Endpoint, String> {
    let bytes = |s: &str| vector_push::unb64url(s).map_err(|e| e.to_string());
    Ok(Endpoint {
        url: dev.endpoint.clone(),
        vapid: dev.vapid.clone(),
        p256dh: bytes(&dev.p256dh)?,
        auth: bytes(&dev.auth)?.try_into().map_err(|_| "a push secret of the wrong size")?,
        origin: dev.origin.clone(),
        busy: bell.busy(),
    })
}

// ── What it wants ────────────────────────────────────────────────────────────

/// Everything about this account a Community's registrations draw on, read once for all of them.
struct Wants {
    me: K,
    everyone: bool,
    role_pings: bool,
    parent: notify::ScopePrefs,
    fallback: NotifyLevel,
    channels: HashMap<[u8; 32], notify::ScopePrefs>,
    hidden: HashSet<[u8; 32]>,
    roles: Vec<(String, bool)>,
    /// Newest first: channel, root, followed.
    threads: Vec<(Option<[u8; 32]>, String, bool)>,
    blocked: Vec<K>,
}

fn running(mute: i64, now_ms: i64) -> i64 {
    if notify::is_muted_at(mute, now_ms) { mute } else { MUTE_OFF }
}

async fn wants(c: &CommunityV2) -> Result<Wants, String> {
    let cid = bytes_to_hex_32(&c.id().0);
    let me = crate::state::my_public_key().ok_or("not signed in")?;
    let me_hex = me.to_hex();
    let owner = c.owner().ok().map(|o| o.to_hex());
    let roster = crate::db::community::get_community_roles(&cid)?;
    let now_ms = notify::now_ms();
    notify::warm();

    let mut channels = HashMap::new();
    let mut hidden = HashSet::new();
    for ch in &c.channels {
        let hex = bytes_to_hex_32(&ch.id.0);
        channels.insert(ch.id.0, notify::prefs(&hex));
        if !roster.channel_permissions(owner.as_deref(), &me_hex, &hex, ch.private).contains(Permissions::VIEW_CHANNEL) && roster.everyone.is_some() {
            hidden.insert(ch.id.0);
        }
    }
    let members: HashSet<PublicKey> = crate::community::v2::service::stored_memberlist(c)?.into_iter().collect();
    let mut blocked: Vec<K> = Vec::new();
    {
        let state = crate::state::STATE.lock().await;
        for (id, p) in channels.iter_mut() {
            // A mute that came over the older list lives on the chat alone.
            if state.get_chat(&bytes_to_hex_32(id)).is_some_and(|c| c.muted) && !p.muted_at(now_ms) {
                p.mute_until = MUTE_FOREVER;
            }
        }
        for m in &members {
            let Ok(npub) = m.to_bech32();
            let quiet = state.get_profile(&npub).is_some_and(|p| p.flags.is_blocked()) || state.get_chat(&npub).is_some_and(notify::muted_for_chat);
            if quiet {
                blocked.push(m.to_bytes());
            }
        }
    }
    blocked.sort_unstable();
    blocked.truncate(MAX_BLOCKED - 1);
    blocked.push(me.to_bytes());

    let mut threads: Vec<(Option<[u8; 32]>, String, bool)> = Vec::new();
    let said = crate::community::forum::post_follows();
    let muted: HashSet<&str> = said.iter().filter(|(_, on)| !on).map(|(p, _)| p.as_str()).collect();
    for (post, follow) in &said {
        let Ok(Some((channel, ..))) = crate::db::events::event_delete_context(post) else { continue };
        threads.push((crate::community::id32_from_hex(&channel), post.clone(), *follow));
    }
    for (channel, root) in crate::db::threads::joined_threads(MAX_THREADS)? {
        if !muted.contains(root.as_str()) && !threads.iter().any(|t| t.1 == root) {
            threads.push((crate::community::id32_from_hex(&channel), root, true));
        }
    }

    Ok(Wants {
        me: me.to_bytes(),
        everyone: notify::everyone_allowed(Some(&cid)),
        role_pings: notify::roles_allowed(&cid),
        parent: notify::prefs(&cid),
        fallback: notify::default_level(Some(&cid)),
        channels,
        hidden,
        roles: roster.roles_of(&me_hex).map(|r| (r.role_id.clone(), r.mentionable)).collect(),
        threads,
        blocked,
    })
}

impl Wants {
    /// What the line of `r` is told. A restricted Channel's own line carries what its writers
    /// post; the line it is read on carries only comments, which anyone may write, so those ring
    /// only whom they name.
    fn prefs(&self, c: &CommunityV2, r: &Reading, line: &Line, end: Endpoint, hint: Name) -> Prefs {
        let now_ms = notify::now_ms();
        let on_line = |ch: &&ChannelV2| match r.which {
            Which::Community => !ch.private,
            Which::Channel(id) | Which::Posts(id) => ch.id.0 == id,
        };
        let level = self.parent.level.unwrap_or(self.fallback);
        let mut channels = Vec::new();
        let mut hidden = Vec::new();
        let mut here = HashSet::new();
        for ch in c.channels.iter().filter(on_line) {
            here.insert(ch.id.0);
            let tag = line.channel(&bytes_to_hex_32(&ch.id.0));
            if self.hidden.contains(&ch.id.0) {
                hidden.push(tag);
                continue;
            }
            let own = self.channels.get(&ch.id.0).copied().unwrap_or_default();
            let mut own_level = own.level;
            if ch.restricted() && !matches!(r.which, Which::Posts(_)) {
                own_level = Some(own.level.unwrap_or(level).quieter_of(NotifyLevel::Mentions));
            }
            let mute = running(own.mute_until, now_ms);
            if own_level.is_some_and(|l| l != level) || mute != MUTE_OFF {
                channels.push(Rule { tag, level: own_level.map(NotifyLevel::as_u8), mute });
            }
        }
        channels.sort_by_key(|r| r.tag);
        hidden.sort_unstable();
        // What it muted first: one of those left out would ring.
        let mut threads: Vec<(Name, bool)> = Vec::new();
        for wanted in [false, true] {
            let these = self.threads.iter().filter(|(ch, _, on)| *on == wanted && ch.is_some_and(|c| here.contains(&c)));
            threads.extend(these.map(|(_, root, on)| (line.thread(root), *on)));
        }
        threads.truncate(MAX_THREADS);
        let mut roles: Vec<(Name, bool)> = self.roles.iter().map(|(id, open)| (line.role(id), *open)).collect();
        roles.sort_unstable();
        let mut p = Prefs {
            me: line.person(&self.me),
            level: level.as_u8(),
            mute: running(self.parent.mute_until, now_ms),
            everyone: self.everyone,
            role_pings: self.role_pings,
            channels,
            hidden,
            roles,
            threads,
            blocked: self.blocked.iter().map(|b| line.person(b)).collect(),
            hint,
            end,
        };
        while p.size() > MAX_PREFS && p.threads.pop().is_some() {}
        p
    }
}

/// Settings that ring for nothing, and nowhere to push: where a banned account's registration
/// goes, so a moderator who lifts the ban still finds whose it was.
fn silent(me: &K, line: &Line) -> Prefs {
    Prefs {
        me: line.person(me),
        level: NotifyLevel::Nothing.as_u8(),
        mute: MUTE_FOREVER,
        everyone: false,
        role_pings: false,
        channels: vec![],
        hidden: vec![],
        roles: vec![],
        threads: vec![],
        blocked: vec![],
        hint: Default::default(),
        end: Endpoint::default(),
    }
}

// ── Keeping them current ─────────────────────────────────────────────────────

struct Going {
    key: String,
    row: Row,
    op: Op,
}

/// Bring this phone's registrations in one Community in line with its settings, keys and
/// moderators. Asks the pusher for nothing when they already are.
pub async fn refresh(id: &CommunityId) -> Result<(), String> {
    let pass = pass();
    let _one = pass.lock().await;
    let cid = bytes_to_hex_32(&id.0);
    let mut rows = read_rows(&cid);
    let Some(dev) = crate::push::device() else {
        return leave_rows(id, rows, false).await;
    };
    let community = crate::db::community::load_community_v2(id)?;
    let gone = crate::db::community::get_community_dissolved(&cid).unwrap_or(false);
    let Some(c) = community.filter(|_| !gone) else {
        return leave_rows(id, rows, false).await;
    };
    let account = super::account(true).await?;
    let wants = wants(&c).await?;
    let auth = authority::held(id).authority;
    let end = endpoint(&dev, &account.bell)?;
    let now = link::now().await;

    let mut going = Vec::new();
    let mut live = HashSet::new();
    for r in super::readings(&c) {
        let key = r.which.key();
        live.insert(key.clone());
        let line = r.which.line(id);
        let prefs = wants.prefs(&c, &r, &line, end.clone(), hint(&line, &dev, &account.bell));
        let digest = h("vector/bell/prefs", &[&enc(&prefs)]);
        let at = auth.auth(&r.which, id);
        let old = rows.get(&key);
        let same = old.is_some_and(|o| o.read == r.read && o.auth == at && o.reading(r.which).poster == r.poster && o.digest == digest);
        let age = old.map_or(u64::MAX, |o| now.saturating_sub(o.at));
        if same && age < if old.is_some_and(|o| o.ok) { RENEW_SECS } else { REFUSED_SECS } {
            continue;
        }
        let seq = (now * 1000 + crate::clock::now_ms() % 1000).max(old.map_or(0, |o| o.seq + 1));
        let scope = r.scope(id, &at);
        let op = member::register(&account.bell, &account.card, &scope, &prefs, device_id(&line, &dev, &account.bell), seq, false);
        let was = old.and_then(|o| if o.read == r.read { o.was } else { Some(o.read) });
        let poster = r.poster.map(|p| p.serialize().to_vec());
        going.push(Going { key, op: Op::Register(op), row: Row { read: r.read, poster, auth: at, digest, seq, at: now, ok: false, was } });
    }
    let lost: Rows = {
        let lost: Vec<String> = rows.keys().filter(|k| !live.contains(*k)).cloned().collect();
        lost.into_iter().filter_map(|k| rows.remove(&k).map(|r| (k, r))).collect()
    };
    if !lost.is_empty() {
        for op in departures(id, &lost, &account, &dev, now, false) {
            let _ = link::ask(vec![op]).await;
        }
        write_rows(&cid, &rows)?;
    }
    if going.is_empty() {
        return Ok(());
    }
    let answers = link::ask(going.iter().map(|g| g.op.clone()).collect()).await?;
    let mut trouble = None;
    let n = going.len();
    for (g, a) in going.into_iter().zip(answers) {
        let addr = g.row.reading(which_of(&g.key).unwrap_or(Which::Community)).scope(id, &g.row.auth).addr;
        match a {
            Answer::Board { all, .. } => {
                super::ring::note_board(addr, all);
                rows.insert(g.key, Row { ok: true, ..g.row });
            }
            // A newer one from this phone stands, or the pusher's clock is not ours: go again,
            // now that the clock is known.
            Answer::Refused(r @ (Refusal::Stale | Refusal::Old)) => {
                let kept = rows.entry(g.key).or_insert(Row { at: 0, ..g.row });
                kept.at = 0;
                kept.ok = false;
                trouble = Some(r);
            }
            Answer::Refused(r @ (Refusal::Later | Refusal::TooManyDevices | Refusal::Full)) => trouble = Some(r),
            // Barred, or an address this Community has left behind: tomorrow may say otherwise.
            _ => {
                rows.insert(g.key, g.row);
            }
        }
    }
    write_rows(&cid, &rows)?;
    drop(dev);
    crate::log_net_info!("[Bells {}] {} line(s) registered", &cid[..8], n);
    match trouble {
        Some(r) => {
            super::staff::look_again(id, std::time::Duration::from_secs(60));
            Err(format!("{r:?}"))
        }
        None => Ok(()),
    }
}

fn departures(id: &CommunityId, rows: &Rows, account: &super::Account, dev: &Device, now: u64, banned: bool) -> Vec<Op> {
    rows.iter()
        .filter_map(|(key, row)| {
            let which = which_of(key)?;
            let (r, line) = (row.reading(which), which.line(id));
            let scope = r.scope(id, &row.auth);
            let seq = (now * 1000).max(row.seq + 1);
            let prefs = silent(&account.card.npub, &line);
            Some(Op::Register(member::register(&account.bell, &account.card, &scope, &prefs, device_id(&line, dev, &account.bell), seq, !banned)))
        })
        .collect()
}

async fn leave_rows(id: &CommunityId, rows: Rows, banned: bool) -> Result<(), String> {
    if rows.is_empty() {
        return Ok(());
    }
    write_rows(&bytes_to_hex_32(&id.0), &Rows::new())?;
    let Some(dev) = crate::push::device().or_else(last_device) else { return Ok(()) };
    let account = super::account(true).await?;
    link::ask(departures(id, &rows, &account, &dev, link::now().await, banned)).await.map(drop)
}

/// This account left `community`, or was put out of it: its phones stop ringing for it.
pub(crate) fn left(community: &str) {
    let Some(id) = crate::community::id32_from_hex(community).map(CommunityId) else { return };
    let rows = read_rows(community);
    authority::forget(&id);
    super::staff::forget(&id);
    if rows.is_empty() {
        return;
    }
    let banned = crate::state::my_public_key()
        .is_some_and(|me| crate::db::community::get_community_banlist(community).unwrap_or_default().contains(&me.to_hex()));
    crate::db::spawn_bound(async move {
        let pass = pass();
        let _one = pass.lock().await;
        if let Err(e) = leave_rows(&id, rows, banned).await {
            crate::log_net_fail!("[Bells {}] leaving: {}", &bytes_to_hex_32(&id.0)[..8], e);
        }
    });
}

struct LastDevice;
fn last_device() -> Option<Device> {
    crate::db::current_session().scoped::<LastDevice, std::sync::Mutex<Option<Device>>>().lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Push is off on this device: withdraw every registration of `dev`.
pub async fn withdraw(dev: Device) {
    *crate::db::current_session().scoped::<LastDevice, std::sync::Mutex<Option<Device>>>().lock().unwrap_or_else(|e| e.into_inner()) = Some(dev);
    for (id, _) in every_row() {
        if let Err(e) = refresh(&id).await {
            crate::log_net_fail!("[Bells {}] withdrawing: {}", &bytes_to_hex_32(&id.0)[..8], e);
        }
    }
}

/// Every Community this phone is registered in, with its lines.
pub(super) fn every_row() -> Vec<(CommunityId, Vec<(Which, Row)>)> {
    crate::db::settings::settings_under(ROWS)
        .into_iter()
        .filter_map(|(cid, _)| {
            let id = crate::community::id32_from_hex(&cid).map(CommunityId)?;
            Some((id, read_rows(&cid).into_iter().filter_map(|(k, r)| Some((which_of(&k)?, r))).collect()))
        })
        .collect()
}

/// Every Community's registrations, one after another: this device's push address moved.
pub async fn refresh_all() {
    for id in crate::db::community::list_community_ids().unwrap_or_default() {
        if let Err(e) = refresh(&id).await {
            crate::log_net_fail!("[Bells {}] registering: {}", &bytes_to_hex_32(&id.0)[..8], e);
        }
    }
}

/// The line a push's hint names on this phone, and the secrets it may be sealed under.
pub(super) struct Placed {
    pub community: CommunityId,
    pub which: Which,
    pub reads: Vec<K>,
}

pub(super) fn place(name: &Name, account: &super::Account) -> Option<Placed> {
    let dev = crate::push::device()?;
    every_row().into_iter().find_map(|(community, lines)| {
        let (which, row) = lines.into_iter().find(|(w, _)| hint(&w.line(&community), &dev, &account.bell) == *name)?;
        Some(Placed { community, which, reads: std::iter::once(row.read).chain(row.was).collect() })
    })
}

/// Names one Community's members go by, kept for the browser's worker.
const MAX_NAMES: usize = 5_000;

/// What a browser's worker needs to read pushes with no app open: this account's bell secret,
/// each line's keys and the Channels it carries, and what everyone goes by here. `Null` where
/// nothing is registered.
pub async fn worker_state() -> serde_json::Value {
    use serde_json::json;
    let (Some(dev), Ok(account)) = (crate::push::device(), super::account(true).await) else { return serde_json::Value::Null };
    let gate = notify::StreamGate::load();
    let (mut lines, mut communities) = (Vec::new(), serde_json::Map::new());
    for (id, rows) in every_row() {
        let Ok(Some(c)) = crate::db::community::load_community_v2(&id) else { continue };
        let cid = bytes_to_hex_32(&id.0);
        for (which, row) in rows {
            let line = which.line(&id);
            let on_line = |ch: &&ChannelV2| which.channel().map_or(!ch.private, |w| ch.id.0 == *w);
            let channels: serde_json::Map<String, serde_json::Value> = c
                .channels
                .iter()
                .filter(on_line)
                .map(|ch| {
                    let hex = bytes_to_hex_32(&ch.id.0);
                    (bytes_to_hex_string(&line.channel(&hex)), json!({ "id": hex, "name": ch.name }))
                })
                .collect();
            let bodies: Vec<String> = std::iter::once(row.read).chain(row.was).map(|r| bytes_to_hex_32(&h("body", &[&r]))).collect();
            lines.push(json!({
                "hint": bytes_to_hex_string(&hint(&line, &dev, &account.bell)),
                "line": bytes_to_hex_32(&line.0),
                "bodies": bodies,
                "community": cid,
                "channels": channels,
            }));
        }
        let mut nicks = crate::community::v2::service::community_nicknames(&c).unwrap_or_default();
        let members = crate::community::v2::service::stored_memberlist(&c).unwrap_or_default();
        let mut names = serde_json::Map::new();
        let state = crate::state::STATE.lock().await;
        for m in members {
            let Ok(npub) = m.to_bech32();
            let name = notify::sender_in(&state, &gate, &npub, "", nicks.remove(&m)).name;
            if !name.is_empty() {
                names.insert(m.to_hex(), name.into());
            }
            if names.len() >= MAX_NAMES {
                break;
            }
        }
        drop(state);
        communities.insert(cid, json!({ "name": c.name, "names": names }));
    }
    if lines.is_empty() {
        return serde_json::Value::Null;
    }
    json!({ "secret": bytes_to_hex_32(&account.bell.secret().secret_bytes()), "lines": lines, "communities": communities })
}

struct Writes;

/// Moves each time a registration does, so whoever keeps [`worker_state`] knows to ask again.
pub fn writes() -> u64 {
    crate::db::current_session().scoped::<Writes, std::sync::atomic::AtomicU64>().load(std::sync::atomic::Ordering::Relaxed)
}
