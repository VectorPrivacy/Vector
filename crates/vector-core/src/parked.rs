//! Messages waiting on the account's signer. A signer that lives elsewhere (a NIP-46 bunker, an
//! Android signer app, a browser extension) can be offline, closed or told no, and none of those
//! say anything about the message. Its wrap is kept on disk and asked about again once the signer
//! is back, through the path it would have taken; only a wrap the signer keeps failing to open is
//! given up on.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use nostr_sdk::prelude::Event;

use crate::event_handler::{InboundEventHandler, PreparedEvent};
use crate::signer::{SignerError, SignerFault};

/// How long after each answer that couldn't open a wrap before it is asked about again. Past
/// the last, the wrap is taken to be bad.
const RETRY_AFTER_SECS: [u64; 5] = [60, 10 * 60, 60 * 60, 6 * 60 * 60, 24 * 60 * 60];

/// How long a quiet signer is left before the next try, doubling up to the longest.
const FIRST_WAIT: Duration = Duration::from_secs(5);
const LONGEST_WAIT: Duration = Duration::from_secs(10 * 60);

/// Past this many, a wrap is left on the relays for a later sync to bring back.
const MOST_KEPT: usize = 20_000;

/// How long a bulk read parks what it reads without asking a signer that just went quiet or said
/// no, so a sync of thousands doesn't wait out, or prompt for, each batch.
const QUIET: Duration = Duration::from_secs(60);

/// How often a worker waiting to be woken checks its account is still the live one.
const LIVE_CHECK: Duration = Duration::from_secs(60);

/// Wraps asked about per round, so messages land as they open.
const ROUND: usize = 16;

#[derive(Default)]
struct Room {
    /// The kept wraps' ids, read from the database once.
    kept: Mutex<Option<HashSet<[u8; 32]>>>,
    /// The wraps being asked about now, so a copy from another relay doesn't ask twice.
    asking: Mutex<HashSet<[u8; 32]>>,
    working: Mutex<bool>,
    /// Why the last pass ended early.
    stopped: Mutex<Option<SignerFault>>,
    /// Until when a bulk read leaves the signer alone, and what it last said.
    quiet: Mutex<Option<(web_time::Instant, SignerError)>>,
    wake: tokio::sync::Notify,
}

fn room() -> Arc<Room> {
    crate::db::current_session().scoped::<Room, _>()
}

fn locked<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Room {
    fn with_kept<R>(&self, f: impl FnOnce(&mut HashSet<[u8; 32]>) -> R) -> R {
        let mut kept = locked(&self.kept);
        if kept.is_none() {
            // Not remembered while the database is closed: the next caller reads it.
            match crate::db::parked::waiting() {
                Ok(rows) => *kept = Some(rows.into_iter().map(|(id, _)| id).collect()),
                Err(_) => return f(&mut HashSet::new()),
            }
        }
        f(kept.get_or_insert_with(HashSet::new))
    }
}

/// Whether this wrap is kept for the signer.
pub fn is_parked(id: &[u8; 32]) -> bool {
    room().with_kept(|kept| kept.contains(id))
}

/// How many messages wait for the signer.
pub fn count() -> usize {
    room().with_kept(|kept| kept.len())
}

/// The wraps a caller is asking about, released when dropped.
pub(crate) struct Asking {
    room: Arc<Room>,
    ids: Vec<[u8; 32]>,
}

impl Asking {
    pub(crate) fn new() -> Self {
        Self { room: room(), ids: Vec::new() }
    }

    /// Claim `id`; `false` when another caller is already asking about it.
    pub(crate) fn claim(&mut self, id: [u8; 32]) -> bool {
        let mine = locked(&self.room.asking).insert(id);
        if mine {
            self.ids.push(id);
        }
        mine
    }
}

impl Drop for Asking {
    fn drop(&mut self) {
        let mut asking = locked(&self.room.asking);
        for id in &self.ids {
            asking.remove(id);
        }
    }
}

/// Keep `wrap`, which the signer didn't open for `why`.
pub(crate) fn park(wrap: &Event, is_new: bool, why: &SignerError) {
    let room = room();
    let id = wrap.id.to_bytes();
    if room.with_kept(|kept| kept.len() >= MOST_KEPT && !kept.contains(&id)) {
        return;
    }
    let (tries, due_at) = match why.fault() {
        SignerFault::Failed => (1, crate::clock::now_secs() + RETRY_AFTER_SECS[0]),
        _ => (0, 0),
    };
    if let Err(e) = crate::db::parked::save(wrap, is_new, tries, due_at) {
        crate::log_warn!("[parked] {e}");
        return;
    }
    room.with_kept(|kept| kept.insert(id));
    start();
}

/// Work through what is kept, if anything, for as long as there is something.
pub fn start() {
    let room = room();
    if room.with_kept(|kept| kept.is_empty()) || std::mem::replace(&mut *locked(&room.working), true) {
        return;
    }
    crate::db::spawn_bound(work(room));
}

/// The signer is back, or was just allowed again: ask it about everything kept.
pub fn wake() {
    let room = room();
    *locked(&room.quiet) = None;
    *locked(&room.stopped) = None;
    start();
    room.wake.notify_one();
}

/// The app came to the front, where a signer app can prompt. Not after a refusal: closing the
/// prompt brings the app to the front, which would open the next.
pub fn on_foreground() {
    let room = room();
    if room.with_kept(|kept| kept.is_empty()) || *locked(&room.stopped) == Some(SignerFault::Refused) {
        return;
    }
    wake();
}

/// What a bulk read asking the signer came to: `None` when it answered.
pub(crate) fn heard(undecided: Option<&SignerError>) {
    let room = room();
    let Some(e) = undecided else {
        let was_quiet = locked(&room.quiet).take().is_some() | locked(&room.stopped).take().is_some();
        if was_quiet {
            wake();
        }
        return;
    };
    *locked(&room.quiet) = Some((web_time::Instant::now() + QUIET, e.clone()));
}

/// Why a bulk read shouldn't ask the signer at the moment.
pub(crate) fn quiet() -> Option<SignerError> {
    let room = room();
    let quiet = locked(&room.quiet);
    quiet.as_ref().filter(|(until, _)| web_time::Instant::now() < *until).map(|(_, e)| e.clone())
}

async fn work(room: Arc<Room>) {
    let session = crate::db::current_session();
    let mut wait = FIRST_WAIT;
    // `None` waits to be woken.
    let mut pause = Some(wait);
    loop {
        let woken = crate::rt::time::timeout(pause.unwrap_or(LIVE_CHECK), room.wake.notified()).await.is_ok();
        if !session.is_live() {
            return;
        }
        if !woken && pause.is_none() {
            continue;
        }
        {
            let mut working = locked(&room.working);
            if room.with_kept(|kept| kept.is_empty()) {
                *working = false;
                return;
            }
        }
        let (Some(handler), true) = (crate::early::handler(), crate::state::is_processing_allowed()) else {
            pause = Some(FIRST_WAIT);
            continue;
        };
        let pass = open_due(&room, &*handler).await;
        crate::traits::emit_event_json("signer_waiting", serde_json::json!({ "count": count() }));
        *locked(&room.stopped) = match &pass {
            Pass::Finished(_) => None,
            Pass::Stopped(fault) => Some(*fault),
        };
        pause = match pass {
            Pass::Finished(next) => {
                wait = FIRST_WAIT;
                Some(next)
            }
            Pass::Stopped(SignerFault::Refused) => None,
            Pass::Stopped(_) => {
                wait = (wait * 2).min(LONGEST_WAIT);
                Some(wait)
            }
        };
    }
}

enum Pass {
    /// Everything due was asked about; the next is due after this long.
    Finished(Duration),
    /// The signer went quiet, or said no.
    Stopped(SignerFault),
}

async fn open_due(room: &Room, handler: &dyn InboundEventHandler) -> Pass {
    let Some(me) = crate::state::my_public_key() else { return Pass::Stopped(SignerFault::Unavailable) };
    let Ok(waiting) = crate::db::parked::waiting() else { return Pass::Stopped(SignerFault::Unavailable) };
    let now = crate::clock::now_secs();
    let due: Vec<[u8; 32]> = waiting.iter().filter(|(_, at)| *at <= now).map(|(id, _)| *id).collect();
    for ids in due.chunks(ROUND) {
        let mut asking = Asking::new();
        let mut rows = Vec::with_capacity(ids.len());
        for id in ids {
            match crate::db::parked::load(id) {
                None => forget(room, id),
                Some(_) if crate::db::wrappers::processed_wrapper_exists(id) => forget(room, id),
                Some(row) if asking.claim(*id) => rows.push(row),
                Some(_) => {}
            }
        }
        let wraps: Vec<&Event> = rows.iter().map(|r| &r.wrap).collect();
        let opened = crate::signer::unwrap_gift_wraps(&wraps).await;
        let mut stopped = None;
        for (row, opened) in rows.iter().zip(opened) {
            if !crate::db::current_session().is_live() {
                return Pass::Stopped(SignerFault::Unavailable);
            }
            let id = row.wrap.id.to_bytes();
            let mut prepared = crate::event_handler::finish_prepare(&row.wrap, opened, 0, me);
            if let PreparedEvent::Unopened { why, .. } = &prepared {
                if why.undecided() {
                    stopped.get_or_insert(why.fault());
                    continue;
                }
                if let Some(after) = RETRY_AFTER_SECS.get(row.tries as usize) {
                    let _ = crate::db::parked::save(&row.wrap, row.is_new, row.tries + 1, crate::clock::now_secs() + after);
                    continue;
                }
                crate::log_warn!("[parked] giving up on a wrap the signer can't open: {why}");
                prepared = PreparedEvent::ErrorSkip { wrapper_id_bytes: id, wrapper_created_at: row.wrap.created_at.as_secs() };
            }
            crate::event_handler::commit_prepared_event(prepared, row.is_new, handler).await;
            forget(room, &id);
        }
        if let Some(fault) = stopped {
            return Pass::Stopped(fault);
        }
    }
    let now = crate::clock::now_secs();
    let next = crate::db::parked::waiting().ok().and_then(|w| w.into_iter().map(|(_, at)| at).min());
    Pass::Finished(next.map_or(Duration::ZERO, |at| Duration::from_secs(at.saturating_sub(now).max(1))))
}

fn forget(room: &Room, id: &[u8; 32]) {
    if let Err(e) = crate::db::parked::remove(id) {
        crate::log_warn!("[parked] {e}");
        return;
    }
    room.with_kept(|kept| kept.remove(id));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event_ext::FinalizeUnsignedWithId;
    use crate::nip55::fake::{Fake, Tap};
    use crate::types::Message;
    use nostr_sdk::prelude::*;
    use std::sync::atomic::Ordering;

    #[derive(Default)]
    struct Inbox(Mutex<Vec<String>>);

    impl InboundEventHandler for Inbox {
        fn on_dm_received(&self, _: &str, msg: &Message, _: bool) {
            locked(&self.0).push(msg.content.clone());
        }
    }

    impl Inbox {
        fn sorted(&self) -> Vec<String> {
            let mut got = locked(&self.0).clone();
            got.sort();
            got
        }
    }

    /// An account signed in through a signer app, with a live inbox.
    fn sign_in(taps: &[Tap]) -> (std::sync::MutexGuard<'static, ()>, &'static Fake, Arc<Inbox>) {
        let guard = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        crate::db::close_database();
        crate::db::clear_id_caches();
        let fake = Fake::sign_in(taps);
        let account = fake.keys.public_key().to_bech32().unwrap();
        crate::db::set_app_data_dir(crate::db::shared_test_data_dir().to_path_buf());
        std::fs::create_dir_all(crate::db::shared_test_data_dir().join(&account)).unwrap();
        crate::db::set_current_account(account.clone()).unwrap();
        crate::db::init_database(&account).unwrap();
        crate::state::set_my_public_key(fake.keys.public_key());
        crate::state::open_processing_gate();
        let inbox = Arc::new(Inbox::default());
        crate::early::start(inbox.clone());
        (guard, fake, inbox)
    }

    fn dm(to: &Fake, text: &str) -> Event {
        let from = Keys::generate();
        let me = to.keys.public_key();
        let rumor = EventBuilder::new(Kind::PrivateDirectMessage, text).tag(Tag::public_key(me)).finalize_unsigned_with_id(from.public_key());
        let sealed = nip44::encrypt(from.secret_key(), &me, rumor.as_json(), nip44::Version::V2).unwrap();
        let seal = EventBuilder::new(Kind::Seal, sealed).finalize(&from).unwrap();
        let once = Keys::generate();
        let wrapped = nip44::encrypt(once.secret_key(), &me, seal.as_json(), nip44::Version::V2).unwrap();
        EventBuilder::new(Kind::GiftWrap, wrapped).tag(Tag::public_key(me)).finalize(&once).unwrap()
    }

    async fn receive(wraps: &[Event], inbox: &Inbox) {
        let me = crate::state::my_public_key().unwrap();
        for prepared in crate::event_handler::prepare_events(wraps, me).await {
            crate::event_handler::commit_prepared_event(prepared, true, inbox).await;
        }
    }

    async fn settle(what: &str, f: impl Fn() -> bool) {
        let until = web_time::Instant::now() + Duration::from_secs(20);
        while !f() {
            assert!(web_time::Instant::now() < until, "timed out waiting for {what}");
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    #[allow(clippy::await_holding_lock)]
    async fn messages_a_signer_could_not_open_arrive_once_it_can() {
        let (_guard, fake, inbox) = sign_in(&[Tap::AllowAlways]);
        fake.foreground.store(false, Ordering::SeqCst);
        let wraps: Vec<Event> = (0..100).map(|i| dm(fake, &format!("{i:03}"))).collect();
        receive(&wraps, &inbox).await;
        assert_eq!((count(), inbox.sorted().len()), (100, 0));
        let asked = fake.asked.load(Ordering::SeqCst);
        assert!(asked <= 16, "a signer that can't be asked isn't asked a hundred times: {asked}");

        // Another relay's copy, and the next sync: kept already, and not asked about.
        receive(&wraps, &inbox).await;
        assert_eq!((count(), fake.asked.load(Ordering::SeqCst)), (100, asked));

        fake.foreground.store(true, Ordering::SeqCst);
        on_foreground();
        settle("the messages", || count() == 0).await;
        assert_eq!(inbox.sorted(), (0..100).map(|i| format!("{i:03}")).collect::<Vec<_>>());
        assert_eq!(fake.prompted(), 1);
        receive(&wraps, &inbox).await;
        assert_eq!((inbox.sorted().len(), count()), (100, 0), "each arrives once");
    }

    #[tokio::test(flavor = "multi_thread")]
    #[allow(clippy::await_holding_lock)]
    async fn a_no_keeps_the_message_and_is_not_nagged_about() {
        let (_guard, fake, inbox) = sign_in(&[Tap::Decline]);
        receive(&[dm(fake, "later")], &inbox).await;
        assert_eq!((count(), fake.prompted()), (1, 1));
        tokio::time::sleep(crate::nip55::NO_STANDS_FOR).await;
        wake();
        settle("the second no", || fake.prompted() == 2).await;
        tokio::time::sleep(Duration::from_millis(200)).await;
        on_foreground();
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert_eq!((count(), fake.prompted()), (1, 2), "closing the prompt doesn't open the next");
        fake.allow_all();
        crate::signer::signer_back(false);
        settle("the message", || inbox.sorted() == ["later"]).await;
    }

    #[tokio::test(flavor = "multi_thread")]
    #[allow(clippy::await_holding_lock)]
    async fn our_own_copy_of_a_sent_message_opens_without_the_signer() {
        let (_guard, fake, _inbox) = sign_in(&[]);
        fake.allow_all();
        let me = fake.keys.public_key();
        let client = crate::nostr_client_builder().build();
        let rumor = EventBuilder::new(Kind::PrivateDirectMessage, "sent").tag(Tag::public_key(Keys::generate().public_key())).finalize_unsigned(me);
        let built = crate::inbox_relays::build_gift_wrap_retained(&client, &me, rumor.clone(), []).await.unwrap();
        let asked = fake.asked.load(Ordering::SeqCst);
        let mine = crate::signer::unwrap_gift_wrap(&built.event).await.unwrap();
        assert_eq!((mine.sender, mine.rumor.content.as_str()), (me, "sent"));
        assert!(mine.rumor.id.is_some());
        assert_eq!(fake.asked.load(Ordering::SeqCst), asked);
        crate::signer::unwrap_gift_wrap(&dm(fake, "theirs")).await.unwrap();
        assert_eq!(fake.asked.load(Ordering::SeqCst), asked + 2, "anyone else's is still opened by the signer");
    }

    #[tokio::test(flavor = "multi_thread")]
    #[allow(clippy::await_holding_lock)]
    async fn kept_messages_survive_a_restart() {
        let (_guard, fake, inbox) = sign_in(&[Tap::AllowAlways]);
        fake.foreground.store(false, Ordering::SeqCst);
        receive(&[dm(fake, "kept")], &inbox).await;
        let account = fake.keys.public_key().to_bech32().unwrap();
        crate::db::close_database();
        fake.foreground.store(true, Ordering::SeqCst);
        crate::db::set_current_account(account.clone()).unwrap();
        crate::db::init_database(&account).unwrap();
        crate::state::set_my_public_key(fake.keys.public_key());
        assert_eq!(count(), 1);
        let after = Arc::new(Inbox::default());
        crate::early::start(after.clone());
        settle("the message", || after.sorted() == ["kept"]).await;
    }

    #[tokio::test(flavor = "multi_thread")]
    #[allow(clippy::await_holding_lock)]
    async fn a_message_no_signer_can_open_is_given_up_on() {
        let (_guard, fake, inbox) = sign_in(&[]);
        fake.allow_all();
        let once = Keys::generate();
        // Encrypted to someone else, so well formed and unopenable.
        let sealed = nip44::encrypt(once.secret_key(), &Keys::generate().public_key(), "{}", nip44::Version::V2).unwrap();
        let bad = EventBuilder::new(Kind::GiftWrap, sealed).tag(Tag::public_key(fake.keys.public_key())).finalize(&once).unwrap();
        receive(std::slice::from_ref(&bad), &inbox).await;
        assert_eq!(count(), 1, "one failed answer isn't proof");
        crate::db::parked::save(&bad, true, RETRY_AFTER_SECS.len() as u32, 0).unwrap();
        wake();
        settle("giving up", || count() == 0).await;
        let asked = fake.asked.load(Ordering::SeqCst);
        receive(&[bad], &inbox).await;
        assert_eq!((count(), fake.asked.load(Ordering::SeqCst)), (0, asked), "never asked about again");
    }

    #[tokio::test(flavor = "multi_thread")]
    #[allow(clippy::await_holding_lock)]
    async fn a_pins_copy_the_signer_cannot_open_unpins_nothing() {
        let (_guard, fake, _inbox) = sign_in(&[]);
        let me = fake.keys.public_key();
        let copy = |chats: &[&str], at: u64| {
            let list = serde_json::json!({ "v": 1, "chats": chats }).to_string();
            let sealed = nip44::encrypt(fake.keys.secret_key(), &me, list, nip44::Version::V2).unwrap();
            EventBuilder::new(Kind::Custom(30078), sealed).tag(Tag::identifier("vector-pinned")).custom_created_at(Timestamp::from_secs(at)).finalize(&fake.keys).unwrap()
        };
        fake.allow_all();
        let first = copy(&["a", "b"], 1_800_000_000);
        assert_eq!(crate::pinned_chats::ingest_remote_event(&me, &first).await.unwrap().chats, ["a", "b"]);
        locked(&fake.always).clear();
        fake.foreground.store(false, Ordering::SeqCst);
        let newer = copy(&["c"], 1_800_000_100);
        assert!(crate::pinned_chats::ingest_remote_event(&me, &newer).await.is_err());
        assert_eq!(crate::pinned_chats::ingest_remote_event(&me, &first).await.unwrap().chats, ["a", "b"]);
        fake.allow_all();
        assert_eq!(crate::pinned_chats::ingest_remote_event(&me, &newer).await.unwrap().chats, ["c"]);
    }

    async fn send_one() -> Result<crate::sending::SendResult, String> {
        let to = Keys::generate().public_key().to_bech32().unwrap();
        let config = crate::sending::SendConfig { max_send_attempts: 4, retry_delay: Duration::from_millis(300), ..Default::default() };
        crate::sending::send_dm(&to, "hi", None, &config, Arc::new(crate::sending::NoOpSendCallback)).await
    }

    #[tokio::test(flavor = "multi_thread")]
    #[allow(clippy::await_holding_lock)]
    async fn a_no_ends_the_send_it_was_said_to() {
        for tap in [Tap::Decline, Tap::Dismiss] {
            let (_guard, fake, _inbox) = sign_in(&[tap]);
            crate::state::set_nostr_client(crate::nostr_client_builder().build());
            let why = send_one().await.unwrap_err();
            assert_eq!(fake.prompted(), 1, "{why}");
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    #[allow(clippy::await_holding_lock)]
    async fn a_send_without_a_signer_app_fails_at_once() {
        let (_guard, fake, _inbox) = sign_in(&[]);
        crate::state::set_nostr_client(crate::nostr_client_builder().build());
        fake.uninstalled.store(true, Ordering::SeqCst);
        send_one().await.unwrap_err();
        assert_eq!(fake.asked.load(Ordering::SeqCst), 1);
    }

    #[tokio::test(flavor = "multi_thread")]
    #[allow(clippy::await_holding_lock)]
    async fn one_approval_covers_an_upload_to_every_server() {
        let (_guard, fake, _inbox) = sign_in(&[Tap::Allow]);
        let signer = crate::signer::active_signer().unwrap();
        let hash = |b: &[u8]| bitcoin_hashes::sha256::Hash::hash(b);
        let ttl = Duration::from_secs(300);
        let header = async |verb: &'static str, blob: &'static [u8]| {
            crate::blossom::auth_header(&signer, verb, crate::blossom::AuthScope::Blob(hash(blob)), "", ttl).await.unwrap()
        };
        assert_eq!(header("upload", b"a").await, header("upload", b"a").await);
        assert_eq!(fake.prompted(), 1);
        assert_ne!(header("upload", b"b").await, header("delete", b"b").await);
        assert_eq!(fake.prompted(), 3);
    }

    #[tokio::test(flavor = "multi_thread")]
    #[allow(clippy::await_holding_lock)]
    async fn reading_from_a_server_prompts_nobody_and_signs_once() {
        let (_guard, fake, _inbox) = sign_in(&[Tap::Allow]);
        let header = async |server: &str| crate::blossom_info::get_header(&server.parse().unwrap(), Duration::from_secs(5)).await;
        assert!(header("https://a.example/").await.is_none());
        assert!(header("https://a.example/").await.is_none());
        assert_eq!((fake.prompted(), fake.asked.load(Ordering::SeqCst)), (0, 1), "nor is the signer asked each time");
        fake.allow_all();
        let all = futures_util::future::join_all((0..50).map(|_| header("https://b.example/"))).await;
        assert!(all[0].is_some() && all.iter().all(|h| *h == all[0]));
        assert_ne!(header("https://c.example/").await, all[0], "each server gets its own");
        assert_eq!((fake.prompted(), fake.asked.load(Ordering::SeqCst)), (0, 3));
    }
}
