//! A game's voice party: those in one realtime session who chose to talk, in a full mesh like a
//! voice Channel's, finding each other through the game's own adverts (`party_ads`). Each join
//! binds a fresh endpoint, and strangers are only ever reached through a relay.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, Once};
use std::time::Duration;

use iroh::endpoint::{Connection, ConnectionError, VarInt};
use iroh::{Endpoint, EndpointAddr, RelayUrl, TransportAddr};
use nostr_sdk::prelude::{FromBech32, PublicKey, ToBech32};

use super::platform::AwakeLevel;
use super::voice::{self, Chime, Link, VoiceMedia, VoicePeer, VoiceState, MAX_PEERS};

mod stage;
pub use stage::Change;
use stage::Stage;

pub const PARTY_ALPN: &[u8] = b"vector/party/1";
/// The close code of someone who left on purpose, so nobody dials them again.
const LEFT: u32 = 1;
const DIAL_EVERY: Duration = Duration::from_secs(3);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
/// How long an incoming connection waits for the advert that names it.
const ADVERT_GRACE: Duration = Duration::from_secs(15);
const GREET_JITTER_MS: u64 = 1500;
/// One answer per newcomer in this long: two who can't reach each other must not trade adverts.
const GREET_AGAIN: Duration = Duration::from_secs(60);
/// Failed dials before an address is dropped.
const GIVE_UP: u32 = 6;

const MUTED: u8 = 1;
const DEAFENED: u8 = 2;

struct Peer {
    author: PublicKey,
    npub: String,
    link: Link,
    /// Their own mute and deafen, as they last told us, and that telling's number.
    flags: u8,
    heard: u32,
}

struct Party {
    session: Arc<crate::db::Session>,
    chat_id: String,
    topic: String,
    title: String,
    /// Anyone may be here: everything goes through a relay, and we arrived muted.
    strangers: bool,
    since_ms: u64,
    endpoint: Endpoint,
    me: PublicKey,
    relays: Vec<RelayUrl>,
    peers: Mutex<HashMap<[u8; 32], Peer>>,
    dialing: Mutex<HashSet<[u8; 32]>>,
    failed: Mutex<HashMap<[u8; 32], (u32, web_time::Instant)>>,
    media: Mutex<Option<Arc<dyn VoiceMedia>>>,
    stage: Mutex<Stage>,
    muted: AtomicBool,
    /// Muted for being among strangers, and the player hasn't said either way yet.
    unchosen: AtomicBool,
    game: Option<String>,
    deafened: AtomicBool,
    away: AtomicBool,
    nudge: tokio::sync::Notify,
    greeted: Mutex<HashMap<String, web_time::Instant>>,
    greeting: AtomicBool,
    told: AtomicU32,
    awake: Mutex<Option<Box<dyn std::any::Any + Send>>>,
    call_audio: Mutex<Option<Box<dyn std::any::Any + Send>>>,
    tasks: Mutex<Vec<crate::rt::JoinHandle<()>>>,
}

/// One at a time, like the app's call.
static PARTY: Mutex<Option<Arc<Party>>> = Mutex::new(None);

impl Party {
    fn engine(&self) -> Option<Arc<dyn VoiceMedia>> {
        self.media.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn peers(&self) -> std::sync::MutexGuard<'_, HashMap<[u8; 32], Peer>> {
        self.peers.lock().unwrap_or_else(|e| e.into_inner())
    }
}

fn live() -> Option<Arc<Party>> {
    let owner = crate::db::current_session().id();
    PARTY.lock().unwrap_or_else(|e| e.into_inner()).clone().filter(|p| p.session.id() == owner)
}

fn is_live(p: &Party) -> bool {
    PARTY.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|now| std::ptr::eq(Arc::as_ptr(now), p))
}

/// The topic of the party we're in.
pub fn topic() -> Option<String> {
    live().map(|p| p.topic.clone())
}

/// What a game asks for in joining.
pub struct Join {
    /// The game's realtime topic, which this account must already have joined.
    pub topic: String,
    /// The game's name, for the call's own surfaces.
    pub title: String,
    /// The app knows anyone may be here, beyond what the game's log says.
    pub strangers: bool,
    /// Whether someone the game hasn't placed is heard.
    pub hear_unplaced: bool,
    /// The game's bundle hash, under which the player's choice to talk to strangers is kept.
    pub game: Option<String>,
}

/// Kept beside the game's permissions, so an App Store update carries it over.
const OPEN_MIC: &str = "voice-chat-open-mic";

fn open_mic(game: Option<&str>) -> Option<bool> {
    crate::db::miniapps::get_miniapp_permission(game?, OPEN_MIC).ok().flatten()
}

static JOINING: AtomicU32 = AtomicU32::new(0);

/// Whether a join is under way, between one party and the next.
pub fn joining() -> bool {
    JOINING.load(Ordering::SeqCst) > 0
}

/// Join the party of the game on `topic`, beside any call, leaving any other party.
pub async fn join(req: Join) -> Result<VoiceState, String> {
    struct Joining;
    impl Drop for Joining {
        fn drop(&mut self) {
            JOINING.fetch_sub(1, Ordering::SeqCst);
        }
    }
    JOINING.fetch_add(1, Ordering::SeqCst);
    let _joining = Joining;
    crate::transport::realtime::check()?;
    let chat_id = crate::xdc::session::chat_of(&req.topic).ok_or("Join the game's realtime channel first")?;
    leave().await;
    let me = crate::state::my_public_key().ok_or("Not signed in")?;
    let strangers = req.strangers || crate::xdc_state::invite::is_public(&req.topic);
    let relays = relays_of(&chat_id);
    let endpoint = voice::bind_on(PARTY_ALPN, relays.clone(), strangers || !crate::transport::realtime::direct()).await?;
    if relay_of(&endpoint).is_none() {
        endpoint.close().await;
        return Err("Voice unavailable: no relay reached".into());
    }
    let call_audio = super::platform::get().ok().and_then(|p| p.hold_call_audio(true));
    let media = match super::platform::get() {
        Ok(p) => match p.start_voice().await {
            Ok(m) => Some(m),
            Err(e) => {
                crate::log_warn!("[party] in the party without audio: {e}");
                None
            }
        },
        Err(_) => None,
    };
    let mic = super::settings::mic_state();
    let chose = open_mic(req.game.as_deref());
    let party = Arc::new(Party {
        session: crate::db::current_session(),
        chat_id,
        topic: req.topic.to_ascii_uppercase(),
        title: req.title.chars().take(64).collect(),
        strangers,
        since_ms: crate::clock::now_ms(),
        endpoint,
        me,
        relays,
        peers: Mutex::new(HashMap::new()),
        dialing: Mutex::new(HashSet::new()),
        failed: Mutex::new(HashMap::new()),
        media: Mutex::new(media.map(Arc::from)),
        stage: Mutex::new(Stage::new(req.hear_unplaced)),
        muted: AtomicBool::new(mic.muted || (strangers && chose != Some(true))),
        unchosen: AtomicBool::new(strangers && chose.is_none()),
        game: req.game,
        deafened: AtomicBool::new(mic.deafened),
        away: AtomicBool::new(false),
        nudge: tokio::sync::Notify::new(),
        greeted: Mutex::new(HashMap::new()),
        greeting: AtomicBool::new(false),
        told: AtomicU32::new(0),
        awake: Mutex::new(super::platform::get().ok().and_then(|p| p.hold_awake(AwakeLevel::System))),
        call_audio: Mutex::new(call_audio),
        tasks: Mutex::new(Vec::new()),
    });
    static HOOK: Once = Once::new();
    HOOK.call_once(|| crate::party_ads::on_heard(heard));
    let raced = PARTY.lock().unwrap_or_else(|e| e.into_inner()).replace(party.clone());
    if let Some(old) = raced {
        shutdown(old).await;
    }
    name_address(&party);
    if let Some(m) = party.engine() {
        apply_to(&party, &*m);
        m.chime(Chime::Joined);
    }
    let tasks = vec![
        crate::db::spawn_bound(dialer(party.clone())),
        crate::db::spawn_bound(acceptor(party.clone())),
        crate::db::spawn_bound(levels(party.clone())),
    ];
    *party.tasks.lock().unwrap_or_else(|e| e.into_inner()) = tasks;
    tell(&party);
    changed(&party);
    Ok(state(&party))
}

#[cfg(not(target_arch = "wasm32"))]
type Rejoin = std::pin::Pin<Box<dyn std::future::Future<Output = Result<VoiceState, String>> + Send>>;
#[cfg(target_arch = "wasm32")]
type Rejoin = std::pin::Pin<Box<dyn std::future::Future<Output = Result<VoiceState, String>>>>;

/// [`join`] from within a party's own task, whose future can't contain itself.
fn rejoin(req: Join) -> Rejoin {
    Box::pin(join(req))
}

/// The relays a party in `chat_id` dials through, beyond iroh's own: its Community's voice relays.
fn relays_of(chat_id: &str) -> Vec<RelayUrl> {
    let Ok(Some(id)) = crate::db::community::community_id_for_channel(chat_id) else { return Vec::new() };
    let Some(id) = crate::simd::hex::hex_to_bytes_32_checked(&id) else { return Vec::new() };
    let Ok(Some(community)) = crate::db::community::load_community_v2(&crate::community::CommunityId(id)) else { return Vec::new() };
    community.voice_relays().iter().filter_map(|u| u.parse().ok()).collect()
}

fn relay_of(endpoint: &Endpoint) -> Option<RelayUrl> {
    endpoint.addr().addrs.iter().find_map(|a| match a {
        TransportAddr::Relay(u) => Some(u.clone()),
        _ => None,
    })
}

/// Put our address, relay only, where the game's adverts pick it up.
fn name_address(party: &Party) {
    let Some(relay) = relay_of(&party.endpoint) else { return };
    let addr = EndpointAddr { id: party.endpoint.id(), addrs: [TransportAddr::Relay(relay)].into_iter().collect() };
    if let Ok(encoded) = crate::xdc::wire::encode_node_addr(&addr) {
        crate::party_ads::set_mine(&party.topic, Some(encoded));
    }
}

/// Advertise again, so newcomers can find us.
fn tell(party: &Arc<Party>) {
    let topic = party.topic.clone();
    crate::db::spawn_bound(crate::db::with_session(party.session.clone(), async move {
        if let Err(e) = crate::xdc::session::advertise_now(&topic).await {
            crate::log_warn!("[party] advert failed: {e}");
        }
    }));
}

/// An advert landed: answer a newcomer, whose lower id can't dial us until they have ours.
fn heard(topic: &str, npub: &str) {
    let Some(party) = live().filter(|p| p.topic == topic) else { return };
    party.nudge.notify_one();
    if !crate::rt::can_spawn() || party.peers().values().any(|p| p.npub == npub) || blocked_now(npub) {
        return;
    }
    {
        let mut greeted = party.greeted.lock().unwrap_or_else(|e| e.into_inner());
        if greeted.len() >= 256 {
            greeted.retain(|_, at| at.elapsed() < GREET_AGAIN);
        }
        if greeted.get(npub).is_some_and(|at| at.elapsed() < GREET_AGAIN) {
            return;
        }
        greeted.insert(npub.to_string(), web_time::Instant::now());
    }
    if party.greeting.swap(true, Ordering::SeqCst) {
        return;
    }
    crate::db::spawn_bound(async move {
        crate::rt::time::sleep(Duration::from_millis(rand::random::<u64>() % GREET_JITTER_MS)).await;
        party.greeting.store(false, Ordering::SeqCst);
        if is_live(&party) {
            tell(&party);
        }
    });
}

/// Whether the user blocked `npub`, when that can be read without waiting.
fn blocked_now(npub: &str) -> bool {
    crate::state::STATE.try_lock().is_ok_and(|s| s.get_profile(npub).is_some_and(|p| p.flags.is_blocked()))
}

async fn blocked(npub: &str) -> bool {
    crate::state::STATE.lock().await.get_profile(npub).is_some_and(|p| p.flags.is_blocked())
}

/// Every address heard in the party's chat that isn't ours, newest first, as (endpoint, npub, address).
fn adverts(party: &Party) -> Vec<([u8; 32], String, EndpointAddr, String)> {
    let me = party.me.to_bech32().unwrap_or_default();
    crate::party_ads::heard(&party.chat_id, &party.topic)
        .into_iter()
        .rev()
        .filter(|a| a.npub != me)
        .filter_map(|a| {
            let addr = crate::xdc::wire::decode_node_addr(&a.addr).ok()?;
            Some((*addr.id.as_bytes(), a.npub, addr, a.addr))
        })
        .collect()
}

fn allowed(relay: &RelayUrl, relays: &[RelayUrl]) -> bool {
    voice::allowed_among(relay, relays.iter().cloned())
}

async fn dialer(party: Arc<Party>) {
    let my_id = *party.endpoint.id().as_bytes();
    loop {
        // Gone Public under us: rejoin as strangers must, relayed and muted.
        if !party.strangers && crate::xdc_state::invite::is_public(&party.topic) {
            let req = Join { topic: party.topic.clone(), title: party.title.clone(), strangers: true, hear_unplaced: party.stage.lock().unwrap_or_else(|e| e.into_inner()).hear_unplaced(), game: party.game.clone() };
            crate::db::spawn_bound(async move {
                if let Err(e) = rejoin(req).await {
                    crate::log_warn!("[party] couldn't rejoin a game made public: {e}");
                    leave().await;
                }
            });
            return;
        }
        if crate::party_ads::mine(&party.topic).is_none() {
            name_address(&party);
        }
        for (id, npub, addr, encoded) in adverts(&party) {
            let linked = party.peers().contains_key(&id);
            let full = party.peers().len() >= MAX_PEERS;
            if linked || full || !voice::dials(&my_id, &id) || party.dialing.lock().unwrap_or_else(|e| e.into_inner()).contains(&id) {
                continue;
            }
            let waiting = party.failed.lock().unwrap_or_else(|e| e.into_inner()).get(&id).is_some_and(|(n, at)| at.elapsed() < DIAL_EVERY * (1 << (*n).min(5)));
            let Some(relay) = addr.relay_urls().next().cloned().filter(|r| allowed(r, &party.relays)) else { continue };
            let Ok(author) = PublicKey::from_bech32(&npub) else { continue };
            if waiting || blocked(&npub).await {
                continue;
            }
            party.dialing.lock().unwrap_or_else(|e| e.into_inner()).insert(id);
            let party = party.clone();
            #[cfg(target_arch = "wasm32")]
            let relay = voice::browser_relay(&relay);
            crate::db::spawn_bound(async move {
                let addr = EndpointAddr { id: addr.id, addrs: [TransportAddr::Relay(relay)].into_iter().collect() };
                match crate::rt::time::timeout(CONNECT_TIMEOUT, party.endpoint.connect(addr, PARTY_ALPN)).await {
                    Ok(Ok(conn)) => {
                        party.failed.lock().unwrap_or_else(|e| e.into_inner()).remove(&id);
                        link(&party, id, author, npub, conn);
                    }
                    _ => {
                        let mut failed = party.failed.lock().unwrap_or_else(|e| e.into_inner());
                        let (n, at) = failed.entry(id).or_insert((0, web_time::Instant::now()));
                        (*n, *at) = (*n + 1, web_time::Instant::now());
                        if *n >= GIVE_UP {
                            crate::party_ads::forget(&party.topic, &encoded);
                        }
                    }
                }
                party.dialing.lock().unwrap_or_else(|e| e.into_inner()).remove(&id);
            });
        }
        tokio::select! {
            _ = crate::rt::time::sleep(DIAL_EVERY) => {}
            _ = party.nudge.notified() => {}
        }
    }
}

async fn acceptor(party: Arc<Party>) {
    let my_id = *party.endpoint.id().as_bytes();
    while let Some(incoming) = party.endpoint.accept().await {
        let party = party.clone();
        crate::db::spawn_bound(async move {
            let Ok(conn) = incoming.await else { return };
            let id = *conn.remote_id().as_bytes();
            if !voice::dials(&id, &my_id) {
                conn.close(0u32.into(), b"not in this party");
                return;
            }
            let waited = crate::rt::time::timeout(ADVERT_GRACE, async {
                loop {
                    if let Some((_, npub, ..)) = adverts(&party).into_iter().find(|a| a.0 == id) {
                        return npub;
                    }
                    crate::rt::time::sleep(Duration::from_millis(250)).await;
                }
            });
            let npub = tokio::select! {
                n = waited => n.ok(),
                _ = conn.closed() => return,
            };
            let author = npub.as_deref().and_then(|n| PublicKey::from_bech32(n).ok());
            match (npub, author) {
                (Some(npub), Some(author)) if !blocked(&npub).await => link(&party, id, author, npub, conn),
                _ => conn.close(0u32.into(), b"not in this party"),
            }
        });
    }
}

fn link(party: &Arc<Party>, id: [u8; 32], author: PublicKey, npub: String, conn: Connection) {
    if !is_live(party) {
        conn.close(LEFT.into(), b"left");
        return;
    }
    {
        let mut peers = party.peers();
        if peers.contains_key(&id) || peers.len() >= MAX_PEERS {
            conn.close(0u32.into(), b"already connected");
            return;
        }
        peers.insert(id, Peer { author, npub, link: Link::new(author, conn.clone()), flags: 0, heard: 0 });
    }
    if let Some(m) = party.engine() {
        // Placed before they're added, so nothing of ours goes to them unplaced.
        restage(party, &*m);
        m.add_peer(id, conn.clone());
        m.set_volume(&id, voice::peer_volume(&author));
        m.chime(Chime::PeerJoined);
    }
    send_flags(party, conn.clone());
    let watch = party.clone();
    crate::db::spawn_bound(async move {
        // Their mute and deafen, newest telling wins.
        while let Ok(mut stream) = conn.accept_uni().await {
            let Ok(said) = stream.read_to_end(5).await else { continue };
            let Ok([flags, a, b, c, d]) = <[u8; 5]>::try_from(said.as_slice()) else { continue };
            let number = u32::from_le_bytes([a, b, c, d]);
            let news = watch.peers().get_mut(&id).filter(|p| number >= p.heard).map(|p| (p.flags, p.heard) = (flags, number));
            if news.is_some() {
                changed(&watch);
            }
        }
        let left = matches!(conn.close_reason(), Some(ConnectionError::ApplicationClosed(c)) if c.error_code == VarInt::from_u32(LEFT));
        if left {
            for (ep, _, _, encoded) in adverts(&watch) {
                if ep == id {
                    crate::party_ads::forget(&watch.topic, &encoded);
                }
            }
        }
        let same = watch.peers().get(&id).is_some_and(|p| p.link.conn().stable_id() == conn.stable_id());
        if same {
            unlink(&watch, &id);
        }
    });
    changed(party);
}

fn send_flags(party: &Arc<Party>, conn: Connection) {
    let flags = if party.muted.load(Ordering::SeqCst) || party.away.load(Ordering::SeqCst) || party.engine().is_none_or(|m| !m.has_mic()) { MUTED } else { 0 }
        | if party.deafened.load(Ordering::SeqCst) { DEAFENED } else { 0 };
    let number = party.told.fetch_add(1, Ordering::SeqCst).to_le_bytes();
    crate::db::spawn_bound(async move {
        let Ok(mut stream) = conn.open_uni().await else { return };
        if stream.write_all(&[flags, number[0], number[1], number[2], number[3]]).await.is_ok() {
            let _ = stream.finish();
        }
    });
}

fn unlink(party: &Arc<Party>, id: &[u8; 32]) {
    let removed = party.peers().remove(id);
    if let Some(p) = removed {
        p.link.conn().close(0u32.into(), b"closed");
        if let Some(m) = party.engine() {
            m.remove_peer(id);
            m.chime(Chime::PeerLeft);
        }
        changed(party);
    }
}

/// Leave the party, if in one.
pub async fn leave() {
    let gone = PARTY.lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some(party) = gone {
        shutdown(party).await;
    }
}

/// Leave the party of the game on `topic`, when that is the one we're in: its window closed.
pub async fn leave_topic(topic: &str) {
    if live().is_some_and(|p| p.topic.eq_ignore_ascii_case(topic)) {
        leave().await;
    }
}

async fn shutdown(party: Arc<Party>) {
    for t in party.tasks.lock().unwrap_or_else(|e| e.into_inner()).drain(..) {
        t.abort();
    }
    // A later party on the same topic has named its own address by now.
    let replaced = live().is_some_and(|p| p.topic == party.topic);
    if !replaced {
        crate::db::with_session(party.session.clone(), async { crate::party_ads::set_mine(&party.topic, None) }).await;
        if live().is_none() {
            crate::emit_event("party_state", &serde_json::Value::Null);
            if voice::channel_snapshot().is_none() {
                voice::notify_left();
            }
        }
    }
    let engine = party.media.lock().unwrap_or_else(|e| e.into_inner()).take();
    let peers: Vec<([u8; 32], Peer)> = party.peers().drain().collect();
    for (id, p) in peers {
        p.link.conn().close(LEFT.into(), b"left");
        if let Some(m) = &engine {
            m.remove_peer(&id);
        }
    }
    if let Some(engine) = engine {
        engine.chime(Chime::Left);
        engine.stop();
    }
    party.call_audio.lock().unwrap_or_else(|e| e.into_inner()).take();
    party.endpoint.close().await;
    party.awake.lock().unwrap_or_else(|e| e.into_inner()).take();
}

/// Change how the party sounds here: the space, where we are, where the others are.
pub fn change(change: Change) -> Result<(), String> {
    let party = live().ok_or("Not in a voice party")?;
    party.stage.lock().unwrap_or_else(|e| e.into_inner()).apply(change)?;
    if let Some(m) = party.engine() {
        restage(&party, &*m);
    }
    Ok(())
}

fn restage(party: &Party, m: &dyn VoiceMedia) {
    let scene = party.stage.lock().unwrap_or_else(|e| e.into_inner()).scene().map(|s| {
        let peers = party.peers();
        Arc::new(voice::by_endpoint(s, peers.iter().map(|(id, p)| (*id, p.author.to_bytes()))))
    });
    m.set_scene(scene);
}

fn apply_to(party: &Party, m: &dyn VoiceMedia) {
    let deafened = party.deafened.load(Ordering::SeqCst);
    m.set_muted(deafened || party.muted.load(Ordering::SeqCst));
    m.set_deafened(deafened);
    restage(party, m);
}

pub fn set_muted(on: bool) -> Result<(), String> {
    let party = live().ok_or("Not in a voice party")?;
    party.muted.store(on, Ordering::SeqCst);
    if let (true, Some(game)) = (party.strangers, &party.game) {
        if let Err(e) = crate::db::miniapps::set_miniapp_permission(game, OPEN_MIC, !on) {
            crate::log_warn!("[party] couldn't keep the choice to talk: {e}");
        }
        party.unchosen.store(false, Ordering::SeqCst);
    }
    switched(&party, on);
    Ok(())
}

/// The Main Menu's switches moved. Only what moved is applied: deafening and back mustn't
/// unmute a player who arrived muted among strangers.
pub(super) fn follow(was: super::settings::MicState, now: super::settings::MicState) {
    let Some(party) = live() else { return };
    let mut off = None;
    if was.muted != now.muted {
        party.muted.store(now.muted, Ordering::SeqCst);
        off = Some(now.muted);
    }
    if was.deafened != now.deafened {
        party.deafened.store(now.deafened, Ordering::SeqCst);
        off = Some(now.deafened);
    }
    let Some(off) = off else { return };
    if let Some(m) = party.engine() {
        apply_to(&party, &*m);
        // A call beside the game chimes for both.
        if voice::channel_snapshot().is_none() && super::session::snapshot().is_none() {
            m.chime(if off { Chime::Muted } else { Chime::Unmuted });
        }
    }
    announce_flags(&party);
}

/// Whether the space lets us hear `npub`: they're placed within reach, or not placed away.
pub fn hears(npub: &str) -> bool {
    let (Some(party), Ok(member)) = (live(), PublicKey::from_bech32(npub)) else { return false };
    let stage = party.stage.lock().unwrap_or_else(|e| e.into_inner());
    stage.scene().is_none_or(|s| {
        let cue = s.cue(&member.to_bytes());
        cue.left > 0.0 || cue.right > 0.0
    })
}

pub fn set_deafened(on: bool) -> Result<(), String> {
    let party = live().ok_or("Not in a voice party")?;
    party.deafened.store(on, Ordering::SeqCst);
    switched(&party, on);
    Ok(())
}

fn switched(party: &Arc<Party>, off: bool) {
    if let Some(m) = party.engine() {
        apply_to(party, &*m);
        m.chime(if off { Chime::Muted } else { Chime::Unmuted });
    }
    // Among strangers we arrive muted whatever the account's switch says, and beside a call the
    // game's mute is the game's own: either way the account's switch stays as it was.
    if !party.strangers && voice::channel_snapshot().is_none() && super::session::snapshot().is_none() {
        super::settings::remember_mic(super::settings::MicState { muted: party.muted.load(Ordering::SeqCst), deafened: party.deafened.load(Ordering::SeqCst) });
    }
    announce_flags(party);
}

fn announce_flags(party: &Arc<Party>) {
    let conns: Vec<Connection> = party.peers().values().map(|p| p.link.conn().clone()).collect();
    for conn in conns {
        send_flags(party, conn);
    }
    changed(party);
}

pub(super) fn set_away(on: bool) {
    let Some(party) = live() else { return };
    if party.away.swap(on, Ordering::SeqCst) != on {
        announce_flags(&party);
    }
}

pub(super) fn set_volume(member: &PublicKey, gain: f32) {
    let Some(party) = live() else { return };
    if let Some(m) = party.engine() {
        let ids: Vec<[u8; 32]> = party.peers().iter().filter(|(_, p)| p.author == *member).map(|(id, _)| *id).collect();
        for id in ids {
            m.set_volume(&id, gain);
        }
    }
    changed(&party);
}

pub(super) async fn restart_audio() {
    let Some(party) = live() else { return };
    let Ok(platform) = super::platform::get() else { return };
    let old = party.media.lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some(old) = old {
        old.stop();
    }
    let fresh: Arc<dyn VoiceMedia> = match platform.start_voice().await {
        Ok(m) => Arc::from(m),
        Err(e) => {
            crate::log_warn!("[party] audio didn't restart: {e}");
            changed(&party);
            return;
        }
    };
    apply_to(&party, &*fresh);
    *party.media.lock().unwrap_or_else(|e| e.into_inner()) = Some(Arc::clone(&fresh));
    let links: Vec<([u8; 32], PublicKey, Connection)> = party.peers().iter().map(|(id, p)| (*id, p.author, p.link.conn().clone())).collect();
    for (id, author, conn) in links {
        fresh.add_peer(id, conn);
        fresh.set_volume(&id, voice::peer_volume(&author));
    }
    changed(&party);
}

pub(super) fn levels_now() -> Vec<(String, f32)> {
    let Some(party) = live() else { return Vec::new() };
    let Some(engine) = party.engine() else { return Vec::new() };
    let peers = party.peers();
    engine
        .levels()
        .into_iter()
        .filter_map(|(ep, l)| match ep {
            None => Some((String::new(), l)),
            Some(ep) => peers.get(&ep).map(|p| (p.author.to_hex(), l)),
        })
        .collect()
}

pub fn snapshot() -> Option<VoiceState> {
    live().map(|p| state(&p))
}

/// The party as a call's surfaces show one: a channel id of `party:<topic>` and no Community.
fn state(party: &Party) -> VoiceState {
    let engine = party.engine();
    let levels = engine.as_ref().map(|m| m.levels()).unwrap_or_default();
    let level_of = |ep: Option<[u8; 32]>| levels.iter().find(|(e, _)| *e == ep).map_or(0.0, |(_, l)| *l);
    let now = crate::clock::now_ms();
    let mut peers: Vec<VoicePeer> = party
        .peers()
        .iter_mut()
        .map(|(id, p)| {
            let path = p.link.path();
            let (loss_pct, rtt_floor_ms) = p.link.sample(now, path);
            VoicePeer {
                volume: voice::peer_volume(&p.author),
                npub: p.npub.clone(),
                pubkey: p.author.to_hex(),
                connected: true,
                direct: path.is_some_and(|(ip, _)| ip),
                rtt_ms: path.map_or(0, |(_, rtt)| rtt),
                loss_pct,
                rtt_floor_ms,
                level: level_of(Some(*id)),
                muted: p.flags & MUTED != 0,
                deafened: p.flags & DEAFENED != 0,
                server_muted: false,
                server_deafened: false,
                screen: false,
                camera: false,
            }
        })
        .collect();
    peers.sort_by(|a, b| a.npub.cmp(&b.npub));
    let muted = party.muted.load(Ordering::SeqCst);
    let account = super::settings::mic_state();
    VoiceState {
        invite_to_talk: muted && party.unchosen.load(Ordering::SeqCst) && !account.muted && !account.deafened,
        community_id: String::new(),
        channel_id: format!("party:{}", party.topic),
        title: Some(party.title.clone()),
        peers,
        muted,
        deafened: party.deafened.load(Ordering::SeqCst),
        audio: engine.is_some(),
        mic_level: level_of(None),
        mic: engine.is_some_and(|m| m.has_mic()),
        server_muted: false,
        server_deafened: false,
        sharing: false,
        viewers: 0,
        camera: false,
        can_video: false,
        video_targets: [None, None],
    }
}

fn changed(party: &Party) {
    let state = state(party);
    if !is_live(party) {
        return;
    }
    crate::emit_event("party_state", &state);
    if voice::channel_snapshot().is_none() {
        show(party, &state.channel_id);
    }
}

fn show(party: &Party, channel_id: &str) {
    if let Some(ringer) = super::session::ringer() {
        let muted = party.muted.load(Ordering::SeqCst) || party.deafened.load(Ordering::SeqCst);
        ringer.voice(Some(&super::session::VoiceShown { channel_id, channel: &party.title, community: "", muted, since_ms: party.since_ms }));
    }
}

/// Give the party the voice notification back; false when there is no party.
pub(super) fn notify() -> bool {
    let Some(party) = live() else { return false };
    show(&party, &format!("party:{}", party.topic));
    true
}

async fn levels(party: Arc<Party>) {
    loop {
        crate::rt::time::sleep(Duration::from_millis(200)).await;
        if party.engine().is_some() {
            let state = state(&party);
            if is_live(&party) {
                crate::emit_event("party_levels", &state);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iroh::RelayMode;
    use nostr_sdk::prelude::Keys;

    struct Offline;
    impl iroh::endpoint::presets::Preset for Offline {
        fn apply(self, b: iroh::endpoint::Builder) -> iroh::endpoint::Builder {
            b.relay_mode(RelayMode::Disabled).crypto_provider(Arc::new(rustls::crypto::ring::default_provider()))
        }
    }

    async fn bind() -> Endpoint {
        Endpoint::builder(Offline).alpns(vec![PARTY_ALPN.to_vec()]).bind().await.unwrap()
    }

    fn party(endpoint: Endpoint, topic: &str) -> Arc<Party> {
        Arc::new(Party {
            session: crate::db::current_session(),
            chat_id: "chat".into(),
            topic: topic.into(),
            title: "Mutiny".into(),
            strangers: false,
            since_ms: 0,
            endpoint,
            me: Keys::generate().public_key(),
            relays: Vec::new(),
            peers: Mutex::new(HashMap::new()),
            dialing: Mutex::new(HashSet::new()),
            failed: Mutex::new(HashMap::new()),
            media: Mutex::new(None),
            stage: Mutex::new(Stage::new(true)),
            muted: AtomicBool::new(true),
            unchosen: AtomicBool::new(false),
            game: None,
            deafened: AtomicBool::new(false),
            away: AtomicBool::new(false),
            nudge: tokio::sync::Notify::new(),
            greeted: Mutex::new(HashMap::new()),
            greeting: AtomicBool::new(false),
            told: AtomicU32::new(0),
            awake: Mutex::new(None),
            call_audio: Mutex::new(None),
            tasks: Mutex::new(Vec::new()),
        })
    }

    async fn until(what: &str, mut is: impl FnMut() -> bool) {
        for _ in 0..200 {
            if is() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        panic!("never: {what}");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_peer_is_listed_with_what_they_say_of_themselves_and_forgotten_when_they_leave() {
        let _db = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        let topic = "PARTYLINKTEST";
        let (a, b) = (bind().await, bind().await);
        let server = b.clone();
        let accepted = tokio::spawn(async move { server.accept().await.unwrap().await.unwrap() });
        let conn = a.connect(b.addr(), PARTY_ALPN).await.unwrap();
        let theirs = accepted.await.unwrap();

        let mine = party(a.clone(), topic);
        *PARTY.lock().unwrap() = Some(mine.clone());
        let them = Keys::generate().public_key();
        let npub = them.to_bech32().unwrap();
        let id = *b.id().as_bytes();
        let address = crate::xdc::wire::encode_node_addr(&EndpointAddr::new(b.id())).unwrap();
        crate::party_ads::note("chat", &npub, topic, &address, crate::clock::now_secs());
        link(&mine, id, them, npub.clone(), conn);

        // We say we are muted as soon as we're linked.
        let mut told = theirs.accept_uni().await.unwrap();
        assert_eq!(told.read_to_end(5).await.unwrap()[0], MUTED);

        for (flags, number) in [(MUTED | DEAFENED, 7u32), (0, 3)] {
            let mut s = theirs.open_uni().await.unwrap();
            let n = number.to_le_bytes();
            s.write_all(&[flags, n[0], n[1], n[2], n[3]]).await.unwrap();
            s.finish().unwrap();
        }
        until("their flags", || state(&mine).peers.first().is_some_and(|p| p.muted && p.deafened)).await;
        tokio::time::sleep(Duration::from_millis(100)).await;
        let shown = state(&mine);
        assert!(shown.peers[0].muted, "an older telling arriving late changes nothing");
        assert_eq!((shown.channel_id.as_str(), shown.title.as_deref(), shown.community_id.as_str()), ("party:PARTYLINKTEST", Some("Mutiny"), ""));
        assert_eq!(shown.peers[0].npub, npub);

        theirs.close(LEFT.into(), b"left");
        until("gone", || state(&mine).peers.is_empty()).await;
        assert!(crate::party_ads::heard("chat", topic).is_empty(), "someone who left isn't dialled again");
        leave().await;
        assert!(snapshot().is_none());
    }

    fn init_test_db() -> (tempfile::TempDir, std::sync::MutexGuard<'static, ()>) {
        let guard = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        crate::db::close_database();
        let tmp = tempfile::tempdir().unwrap();
        let npub = Keys::generate().public_key().to_bech32().unwrap();
        std::fs::create_dir_all(tmp.path().join(&npub)).unwrap();
        crate::db::set_app_data_dir(crate::db::shared_test_data_dir().to_path_buf());
        crate::db::set_current_account(npub.clone()).unwrap();
        crate::db::init_database(&npub).unwrap();
        (tmp, guard)
    }

    #[tokio::test]
    async fn only_the_players_own_unmute_is_kept_for_a_game_among_strangers() {
        use super::super::settings::MicState;
        let _db = init_test_db();
        let mut mine = party(bind().await, "PARTYCHOICETEST");
        {
            let p = Arc::get_mut(&mut mine).unwrap();
            p.strangers = true;
            p.game = Some("gamehash".into());
            p.unchosen = AtomicBool::new(true);
        }
        *PARTY.lock().unwrap() = Some(mine.clone());
        assert!(state(&mine).invite_to_talk);

        // Deafening and back leaves the arrival mute, and keeps nothing.
        let (open, deaf) = (MicState::default(), MicState { muted: false, deafened: true });
        follow(open, deaf);
        follow(deaf, open);
        assert!(state(&mine).muted && !state(&mine).deafened);
        assert_eq!(open_mic(Some("gamehash")), None);

        set_muted(false).unwrap();
        assert_eq!(open_mic(Some("gamehash")), Some(true));
        assert!(!state(&mine).invite_to_talk);

        // The Main Menu's Mute reaches the game without rewriting its choice.
        follow(open, MicState { muted: true, deafened: false });
        assert!(state(&mine).muted);
        assert_eq!(open_mic(Some("gamehash")), Some(true));

        set_muted(true).unwrap();
        assert_eq!(open_mic(Some("gamehash")), Some(false));
        *PARTY.lock().unwrap() = None;
    }
}
