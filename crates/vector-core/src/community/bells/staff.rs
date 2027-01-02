//! What a moderator's device does for phones that are closed: says who moderates, brings them
//! along when keys or moderators change, and carries bans and kicks. It compares what is with
//! what should be, so a pass cut short, or two at once, finish the same way.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use nostr_sdk::prelude::PublicKey;
use serde::{Deserialize, Serialize};
use vector_push::bell::keys::{h, x_only, K};
use vector_push::bell::member::{self, Member};
use vector_push::bell::wire::{slot, Answer, List, Op, Refusal};
use vector_push::bell::Scope;

use super::authority::{self, Held, Plan, Secret, Staff};
use super::{link, Account, Reading, Which};
use crate::community::roles::RoleIndex;
use crate::community::transport::{LiveTransport, Transport};
use crate::community::v2::community::CommunityV2;
use crate::community::v2::guestbook::GuestbookEntry;
use crate::community::v2::service;
use crate::community::CommunityId;
use crate::simd::hex::{bytes_to_hex_32, hex_to_bytes_32_checked};

/// Bans and departures nobody carried are looked for this often.
const SWEEP_SECS: u64 = 7 * 86_400;
/// How long another moderator has to finish what falls to them, and how much longer each rank
/// down waits, so one steps in.
const ABSENT_SECS: u64 = 120;
const RANK_SECS: u64 = 60;
/// How long until a line this account can't see all of is looked at again.
const UNSURE: Duration = Duration::from_secs(6 * 3600);
/// Entries this device says by itself in that long, and how many of those put another right.
const SAYS: usize = 12;
const MENDS: usize = 3;
/// Slots in one request to put people out.
const OUT_CHUNK: usize = 2_500;

/// What this device has seen through.
#[derive(Serialize, Deserialize, Clone, Default, PartialEq)]
struct Done {
    /// By line, the address every phone was brought to.
    settled: BTreeMap<String, K>,
    /// The ban list last carried, and who moderated then.
    bans: Option<K>,
    mods: Vec<K>,
    swept: u64,
    /// When `settled` began: the pusher may have lost a move since.
    #[serde(default)]
    looked: u64,
}

fn done_key(id: &CommunityId) -> String {
    format!("bells_staff:{}", bytes_to_hex_32(&id.0))
}

fn read_done(id: &CommunityId) -> Done {
    super::kept(done_key(id)).unwrap_or_default()
}

pub(super) fn forget(id: &CommunityId) {
    let _ = crate::db::settings::remove_setting(&done_key(id));
}

// ── Whose turn it is ─────────────────────────────────────────────────────────

struct Turns;
#[derive(Default)]
struct Turn {
    /// When this device first saw each job waiting.
    since: HashMap<([u8; 32], String), web_time::Instant>,
    /// When this device last said who moderates without being asked to, and whether to put right
    /// an entry it refused.
    said: HashMap<[u8; 32], Vec<(web_time::Instant, bool)>>,
    /// When each Community is next looked at.
    waking: HashMap<[u8; 32], web_time::Instant>,
    kicked: HashMap<[u8; 32], HashSet<K>>,
    /// Where this device made a change that isn't carried through yet.
    mine: HashSet<[u8; 32]>,
    /// Tries in a row that something failed in, and when the next is due.
    failed: HashMap<[u8; 32], (u32, web_time::Instant)>,
}

fn turns() -> Arc<std::sync::Mutex<Turn>> {
    crate::db::current_session().scoped::<Turns, _>()
}

/// Whether `job` has waited `secs` for whoever it belongs to. Looks again once it has.
fn waited(id: &CommunityId, job: &str, secs: u64) -> bool {
    let since = *turns().lock().unwrap_or_else(|e| e.into_inner()).since.entry((id.0, job.into())).or_insert_with(web_time::Instant::now);
    let left = Duration::from_secs(secs).saturating_sub(since.elapsed());
    if left.is_zero() {
        return true;
    }
    look_again(id, left);
    false
}

/// Whether a change here is this device's to finish, `mine` or one an earlier pass couldn't.
fn owes(id: &CommunityId, mine: bool) -> bool {
    let t = turns();
    let mut t = t.lock().unwrap_or_else(|e| e.into_inner());
    if mine {
        t.mine.insert(id.0);
    }
    t.mine.contains(&id.0)
}

/// How a pass went. One that failed is tried again, less and less often.
fn passed(id: &CommunityId, whole: bool) {
    let wait = {
        let t = turns();
        let mut t = t.lock().unwrap_or_else(|e| e.into_inner());
        if whole {
            t.mine.remove(&id.0);
            t.failed.remove(&id.0);
            return;
        }
        // A pass for another reason in the meantime says nothing new.
        let now = web_time::Instant::now();
        let (n, due) = t.failed.entry(id.0).or_insert((0, now));
        if *due <= now {
            *due = now + Duration::from_secs(60 << (*n).min(4));
            *n += 1;
        }
        due.saturating_duration_since(now)
    };
    look_again(id, wait);
}

fn settled_turn(id: &CommunityId, job: &str) {
    turns().lock().unwrap_or_else(|e| e.into_inner()).since.remove(&(id.0, job.to_string()));
}

pub(super) fn look_again(id: &CommunityId, after: Duration) {
    let due = web_time::Instant::now() + after;
    {
        let t = turns();
        let mut t = t.lock().unwrap_or_else(|e| e.into_inner());
        if t.waking.get(&id.0).is_some_and(|at| *at <= due) {
            return;
        }
        t.waking.insert(id.0, due);
    }
    let id = *id;
    crate::db::spawn_bound(async move {
        crate::rt::time::sleep(after + Duration::from_secs(1)).await;
        {
            let t = turns();
            let mut t = t.lock().unwrap_or_else(|e| e.into_inner());
            // Something sooner took its place.
            if t.waking.get(&id.0) != Some(&due) {
                return;
            }
            t.waking.remove(&id.0);
        }
        super::changed(&id, false);
    });
}

/// This device kicked `who`: their closed phones stop ringing with the next pass.
pub(crate) fn kicked(id: &CommunityId, who: &[PublicKey]) {
    if super::started() {
        note_kicked(id, who);
        super::changed(id, true);
    }
}

pub(crate) fn note_kicked(id: &CommunityId, who: &[PublicKey]) {
    turns().lock().unwrap_or_else(|e| e.into_inner()).kicked.entry(id.0).or_default().extend(who.iter().map(|p| p.to_bytes()));
}

// ── A pass ───────────────────────────────────────────────────────────────────

struct Pass<'a> {
    c: &'a CommunityV2,
    account: &'a Account,
    me: K,
    now: u64,
}

/// A line whose phones aren't all at its address yet, and where they may still be.
struct Behind {
    which: Which,
    to: Scope,
    from: Vec<Scope>,
}

struct Running;

/// See to `id`'s closed phones, where this account moderates it. `mine` when this device made
/// the change, which makes it the one to carry it through.
pub async fn run(id: &CommunityId, mine: bool) -> Result<(), String> {
    run_over(&LiveTransport::with_timeout(Duration::from_secs(12)), id, mine).await
}

pub(crate) async fn run_over<T: Transport + ?Sized>(transport: &T, id: &CommunityId, mine: bool) -> Result<(), String> {
    let Some(c) = crate::db::community::load_community_v2(id)? else { return Ok(()) };
    let cid = bytes_to_hex_32(&id.0);
    if crate::db::community::get_community_dissolved(&cid).unwrap_or(false) {
        return Ok(());
    }
    let staff = Staff::stored(&c)?;
    let me = crate::state::my_public_key().ok_or("not signed in")?.to_bytes();
    let Some(rank) = staff.rank(&me) else { return Ok(()) };
    let running = crate::db::current_session().scoped::<Running, tokio::sync::Mutex<()>>();
    let _one = running.lock().await;
    let went = pass(transport, &c, &staff, me, rank, owes(id, mine)).await;
    passed(id, matches!(went, Ok(true)));
    went.map(drop)
}

/// Returns whether everything in it worked.
async fn pass<T: Transport + ?Sized>(transport: &T, c: &CommunityV2, staff: &Staff, me: K, rank: usize, mine: bool) -> Result<bool, String> {
    let id = c.id();
    let cid = bytes_to_hex_32(&id.0);
    let mut whole = true;
    let account = super::account(true).await?;
    let p = Pass { c, account: &account, me, now: link::now().await };

    let mut held = authority::held(id);
    let before = read_done(id);
    let mut done = before.clone();
    if p.now >= done.looked + SWEEP_SECS {
        done.settled.clear();
        done.looked = p.now;
    }
    let mut behind = p.behind(&held, &mut done).await?;
    let mut fill = Vec::new();
    for b in &behind {
        let job = format!("line {}", b.which.key());
        if held.authority.mover(&b.which) != Some(me) && (mine || waited(id, &job, ABSENT_SECS + RANK_SECS * rank as u64)) {
            fill.push(b.which);
            settled_turn(id, &job);
        }
    }
    if let Some(next) = p.should_say(&held, staff, &fill).await? {
        // The highest moderator goes first; the rest find it done.
        let turn = 5 + RANK_SECS * rank as u64 + rand::Rng::gen_range(&mut rand::thread_rng(), 0..20);
        let goes = mine || !fill.is_empty() || waited(id, "authority", turn);
        // Nobody can put off what this device did, or taking off somebody who lost the Role.
        let owed = mine || held.authority.mods().iter().any(|m| staff.rank(m).is_none());
        if goes && (owed || may_say(id, held.refused)) {
            settled_turn(id, "authority");
            service::publish_bells(transport, c, &next.to_content()?).await?;
            held = authority::held(id);
            behind = p.behind(&held, &mut done).await?;
        }
    } else {
        settled_turn(id, "authority");
    }
    for b in behind.iter().filter(|b| held.authority.mover(&b.which) == Some(me)) {
        match p.bring(b).await {
            Ok(()) => {
                done.settled.insert(b.which.key(), b.to.addr);
            }
            Err(e) => {
                crate::log_net_fail!("[Bells {}] bringing phones along: {}", &cid[..8], e);
                whole = false;
            }
        }
    }
    if let Err(e) = p.sweep_if_due(&held, &mut done, mine).await {
        crate::log_net_fail!("[Bells {}] carrying bans: {}", &cid[..8], e);
        whole = false;
    }
    if done != before {
        super::keep(done_key(id), &done)?;
    }
    Ok(whole)
}

/// The lines of private Channels this device has no key for.
fn unreadable(c: &CommunityV2) -> Vec<Which> {
    let closed = c.channels.iter().filter(|ch| ch.private && ch.key.is_none());
    closed.flat_map(|ch| std::iter::once(Which::Channel(ch.id.0)).chain(ch.restricted().then_some(Which::Posts(ch.id.0)))).collect()
}

/// `which` as it was read under the keys before these, newest first.
fn earlier(c: &CommunityV2, which: &Which) -> Vec<Reading> {
    let (id, cid) = (c.id(), bytes_to_hex_32(&c.id().0));
    let ch = which.channel().and_then(|w| c.channels.iter().find(|ch| ch.id.0 == *w));
    let (secret, epoch) = ch.map_or((c.community_root, c.root_epoch), |ch| c.channel_secret(ch));
    let scope = ch.filter(|ch| ch.private).map_or(crate::community::SERVER_ROOT_SCOPE_HEX.to_string(), |ch| bytes_to_hex_32(&ch.id.0));
    let mut keys = crate::db::community::held_epoch_keys(&cid, &scope).unwrap_or_default();
    keys.retain(|(e, _)| e.0 < epoch.0);
    keys.reverse();
    keys.truncate(2);
    let Which::Posts(_) = which else {
        return keys.into_iter().map(|(e, k)| Reading::at(*which, id, &k, e, None)).collect();
    };
    let mut posters: Vec<[u8; 32]> = ch.and_then(|ch| ch.writers.as_ref()).map(|w| w.writers().map(|(_, pk, _)| pk).collect()).unwrap_or_default();
    posters.reverse();
    posters.dedup();
    posters.truncate(3);
    let live = ch.and_then(super::poster_of);
    let mut out = Vec::new();
    for (e, k) in std::iter::once((epoch, secret)).chain(keys) {
        for p in posters.iter().filter_map(super::even) {
            if e != epoch || Some(p) != live {
                out.push(Reading::at(*which, id, &k, e, Some(p)));
            }
        }
    }
    out
}

/// Whether this device may say who moderates again, unasked. Only so often: two whose Rosters
/// differ would answer each other for ever.
pub(crate) fn may_say(id: &CommunityId, mends: bool) -> bool {
    let t = turns();
    let mut t = t.lock().unwrap_or_else(|e| e.into_inner());
    let past = t.said.entry(id.0).or_default();
    past.retain(|(at, _)| at.elapsed() < UNSURE);
    let ok = past.len() < SAYS && (!mends || past.iter().filter(|p| p.1).count() < MENDS);
    let left = past.first().map_or(UNSURE, |(at, _)| UNSURE.saturating_sub(at.elapsed()));
    if ok {
        past.push((web_time::Instant::now(), mends));
    }
    drop(t);
    if !ok {
        look_again(id, left);
    }
    ok
}

fn banned(c: &CommunityV2) -> Result<Vec<K>, String> {
    let mut out: Vec<K> = crate::db::community::get_community_banlist(&bytes_to_hex_32(&c.id().0))?.iter().filter_map(|b| hex_to_bytes_32_checked(b)).collect();
    out.sort_unstable();
    out.dedup();
    Ok(out)
}

impl Pass<'_> {
    fn hand(&self, which: &Which) -> secp256k1::SecretKey {
        self.account.bell.moderator(&which.line(self.c.id()))
    }

    fn names_me(&self, which: &Which, auth: &super::Auth) -> bool {
        auth.mods.contains(&which.line(self.c.id()).moderator(&self.account.bell.public()))
    }

    /// The authority the Control Plane should hold, when it doesn't.
    async fn should_say(&self, held: &Held, staff: &Staff, fill: &[Which]) -> Result<Option<authority::Authority>, String> {
        let readable: Vec<Which> = super::readings(self.c).into_iter().map(|r| r.which).collect();
        let cid = bytes_to_hex_32(&self.c.id().0);
        let roster = crate::db::community::get_community_roles(&cid)?;
        let owner = self.c.owner().ok().map(|o| o.to_hex());
        let reader_of = |w: &Which| {
            let hex = w.channel().map(bytes_to_hex_32)?;
            staff.ranked().iter().find(|m| held.authority.has_card(m) && roster.is_entitled(owner.as_deref(), &bytes_to_hex_32(m), &hex, &[], &[])).copied()
        };
        let unreadable = unreadable(self.c);
        let plan = |secret, fill| Plan {
            id: self.c.id(),
            me: &self.account.card,
            bell: &self.account.bell,
            staff,
            fill,
            readable: &readable,
            unreadable: &unreadable,
            reader_of: &reader_of,
            secret,
            floor: held.floor,
            now: self.now,
        };
        if let Some(other) = held.other.as_ref().filter(|_| held.refused) {
            let both = authority::merged(&held.authority, other, &plan(Secret::Away, fill));
            if let Some(both) = both {
                let secret = both.everyone_secret(&self.me).await;
                return Ok(Some(authority::next(&both, &plan(secret, &readable))?.unwrap_or(both)));
            }
            // One of those either names will.
            if held.authority.mods().iter().chain(other.mods()).any(|m| staff.rank(m).is_some()) {
                return Ok(None);
            }
        }
        let secret = held.authority.everyone_secret(&self.me).await;
        let next = authority::next(&held.authority, &plan(secret, fill))?;
        if next.is_some() || held.authority.is_unset() {
            return Ok(next);
        }
        // One that stands, said again by somebody readers take it from.
        let said = held.author.is_some_and(|a| staff.rank(&a).is_some()) && authority::on_plane(self.c)?;
        Ok((!said || held.refused).then(|| (*held.authority).clone()))
    }

    /// Every line whose phones may not all be where they should, with where else they are. One
    /// found whole is written down in `done`, and never asked about again at that address.
    async fn behind(&self, held: &Held, done: &mut Done) -> Result<Vec<Behind>, String> {
        let id = self.c.id();
        let mut open: Vec<Behind> = Vec::new();
        for r in super::readings(self.c) {
            let auth = held.authority.auth(&r.which, id);
            let to = r.scope(id, &auth);
            if !self.names_me(&r.which, &auth) || done.settled.get(&r.which.key()) == Some(&to.addr) {
                continue;
            }
            let past: Vec<super::Auth> = held.authority.past(&r.which, id, self.now).into_iter().filter(|a| self.names_me(&r.which, a)).collect();
            let mut from: Vec<Scope> = past.iter().map(|a| r.scope(id, a)).collect();
            for old in earlier(self.c, &r.which) {
                from.extend(std::iter::once(&auth).chain(&past).map(|a| old.scope(id, a)));
            }
            let mut had = HashSet::from([to.addr]);
            from.retain(|s| had.insert(s.addr));
            open.push(Behind { which: r.which, to, from });
        }
        let mut unsure = HashSet::new();
        let reach = self.reach(open.iter().map(|b| self.brief(&b.which, &b.to)).collect()).await?;
        for (b, r) in open.iter_mut().zip(reach) {
            match r {
                Some((_, there)) => b.from.retain(|s| !there.contains(&s.addr)),
                None => drop(unsure.insert(b.which)),
            }
        }
        let phones = self.reach(open.iter().flat_map(|b| b.from.iter().map(|s| self.brief(&b.which, s))).collect()).await?;
        let mut phones = phones.into_iter();
        for b in &mut open {
            let mut behind = HashSet::new();
            let mut kept = Vec::new();
            let from = std::mem::take(&mut b.from);
            // Taking a moderator off undoes the links they made.
            let undone: Vec<K> = from.iter().filter(|s| !b.to.auth.mods.contains(&s.auth.mover)).map(|s| s.addr).collect();
            for s in from {
                let Some(r) = phones.next() else { break };
                let Some((n, all)) = r else {
                    unsure.insert(b.which);
                    continue;
                };
                // One that already leads here through another needs no link of its own.
                if n > 0 && !behind.contains(&s.addr) {
                    if undone.iter().any(|u| all.contains(u)) {
                        behind.insert(s.addr);
                    } else {
                        behind.extend(all);
                    }
                    kept.push(s);
                }
            }
            b.from = kept;
        }
        for b in open.iter().filter(|b| b.from.is_empty() && !unsure.contains(&b.which)) {
            done.settled.insert(b.which.key(), b.to.addr);
            settled_turn(id, &format!("line {}", b.which.key()));
        }
        open.retain(|b| !b.from.is_empty());
        if !unsure.is_empty() {
            look_again(id, UNSURE);
        }
        Ok(open)
    }

    fn brief(&self, which: &Which, at: &Scope) -> Op {
        Op::Ask(member::ask(at, &self.hand(which), true, self.now))
    }

    /// Phones at each address, and every address they come through. Nothing there is none;
    /// `None` is an address whose word for this account is that somebody took it off.
    async fn reach(&self, asks: Vec<Op>) -> Result<Vec<Option<(u32, HashSet<K>)>>, String> {
        if asks.is_empty() {
            return Ok(vec![]);
        }
        let answers = link::ask(asks).await?;
        answers
            .into_iter()
            .map(|a| match a {
                Answer::Reach { phones, addrs } => Ok(Some((phones, addrs.into_iter().collect()))),
                Answer::Refused(Refusal::Nowhere) => Ok(Some((0, HashSet::new()))),
                Answer::Refused(Refusal::NotMod) => Ok(None),
                a => Err(format!("the pusher said {a:?}")),
            })
            .collect()
    }

    async fn list(&self, which: &Which, at: &Scope) -> Result<List, String> {
        match link::ask(vec![Op::Ask(member::ask(at, &self.hand(which), false, self.now))]).await?.pop() {
            Some(Answer::List { list, .. }) => Ok(list),
            Some(Answer::Refused(Refusal::Nowhere)) => Ok(List::default()),
            a => Err(format!("the pusher said {a:?}")),
        }
    }

    /// Who may read `which` now, so whose phones come along to its new key.
    fn stays(&self, which: &Which) -> Result<HashSet<K>, String> {
        let cid = bytes_to_hex_32(&self.c.id().0);
        let banned: HashSet<K> = banned(self.c)?.into_iter().collect();
        let mut members: HashSet<K> = service::stored_memberlist(self.c)?.iter().map(|p| p.to_bytes()).collect();
        if let Some(ch) = which.channel().and_then(|w| self.c.channels.iter().find(|ch| ch.id.0 == *w)).filter(|ch| ch.private) {
            let roster = crate::db::community::get_community_roles(&cid)?;
            let index = RoleIndex::of(&roster);
            let owner = self.c.owner().ok().map(|o| o.to_hex());
            let hex = bytes_to_hex_32(&ch.id.0);
            members.retain(|m| index.is_entitled(owner.as_deref(), &bytes_to_hex_32(m), &hex, &[], &[]));
        }
        members.retain(|m| !banned.contains(m));
        members.insert(self.me);
        Ok(members)
    }

    /// Bring `b`'s phones to its address.
    async fn bring(&self, b: &Behind) -> Result<(), String> {
        let hand = self.hand(&b.which);
        let mut ops = Vec::new();
        for from in &b.from {
            if from.lock == b.to.lock {
                ops.push(Op::Move(member::relist(from, &b.to, &hand, from.ring != b.to.ring, vec![], self.now)));
                continue;
            }
            let stays = self.stays(&b.which)?;
            let list = self.list(&b.which, from).await?;
            let mut stay = member::members(&list, from);
            stay.retain(|m| stays.contains(&m.npub));
            ops.extend(member::moves(&stay, from, &b.to, &hand, true, self.now).into_iter().map(Op::Move));
        }
        took(link::ask(ops).await?)
    }

    // ── Bans, kicks and departures ──

    async fn sweep_if_due(&self, held: &Held, done: &mut Done, mine: bool) -> Result<(), String> {
        let id = self.c.id();
        let auth = held.authority.auth(&Which::Community, id);
        if !self.names_me(&Which::Community, &auth) {
            return Ok(());
        }
        let banned = banned(self.c)?;
        let digest = h("bans", &banned.iter().map(|b| &b[..]).collect::<Vec<_>>());
        let kicked = turns().lock().unwrap_or_else(|e| e.into_inner()).kicked.get(&id.0).cloned().unwrap_or_default();
        let mover = held.authority.mover(&Which::Community) == Some(self.me);
        let moved = done.bans != Some(digest);
        let due = (mine && (moved || !kicked.is_empty())) || (mover && {
            // A moderator's bans count only while they are listed.
            let lost = !banned.is_empty() && done.mods.iter().any(|m| !held.authority.lists(m));
            let unlisted = || authority::banlist_author(self.c).ok().flatten().is_none_or(|a| !held.authority.lists(&a));
            lost || self.now >= done.swept + SWEEP_SECS || (moved && unlisted())
        });
        if due {
            self.sweep(held, &banned, &kicked).await?;
            done.swept = self.now;
            let t = turns();
            let mut t = t.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(k) = t.kicked.get_mut(&id.0) {
                k.retain(|x| !kicked.contains(x));
            }
        }
        // Somebody listed carries what they banned.
        done.bans = Some(digest);
        done.mods = held.authority.mods().to_vec();
        Ok(())
    }

    async fn sweep(&self, held: &Held, banned: &[K], kicked: &HashSet<K>) -> Result<(), String> {
        let id = self.c.id();
        let lines: Vec<(Reading, Scope)> = super::readings(self.c)
            .into_iter()
            .map(|r| {
                let scope = r.scope(id, &held.authority.auth(&r.which, id));
                (r, scope)
            })
            .filter(|(r, s)| self.names_me(&r.which, &s.auth))
            .collect();
        let Some((r, scope)) = lines.first() else { return Ok(()) };
        let list = self.list(&r.which, scope).await?;
        let (people, outs) = (member::members(&list, scope), member::outs(&list, scope));
        let banned: HashSet<K> = banned.iter().copied().collect();
        let gone = self.departed()?;
        let pick = |from: &[Member], f: &dyn Fn(&K) -> bool| -> Vec<Member> { from.iter().filter(|m| f(&m.npub)).cloned().collect() };
        let words = [
            (Some(true), pick(&people, &|n| banned.contains(n))),
            (None, pick(&people, &|n| !banned.contains(n) && (kicked.contains(n) || gone.contains(n)))),
            (Some(false), pick(&outs, &|n| !banned.contains(n) && !kicked.contains(n) && !gone.contains(n))),
        ];
        let mut ops = Vec::new();
        for (r, scope) in &lines {
            for (bar, who) in words.iter().filter(|(_, w)| !w.is_empty()) {
                // A person's slot on any line follows from their one bell key.
                let slots: Vec<_> = who.iter().map(|m| slot(&x_only(&scope.line.owner(&m.bell)))).collect();
                ops.extend(slots.chunks(OUT_CHUNK).map(|s| Op::Out(member::out(scope, &self.hand(&r.which), s.to_vec(), *bar, self.now))));
            }
        }
        if ops.is_empty() {
            return Ok(());
        }
        took(link::ask(ops).await?)
    }

    /// Everyone the Guestbook says left or was kicked and hasn't come back. Somebody it never
    /// mentions stays: this device may not have read it all.
    fn departed(&self) -> Result<HashSet<K>, String> {
        let cid = bytes_to_hex_32(&self.c.id().0);
        let (events, _) = crate::db::community::get_guestbook_shared(&cid)?;
        let mut named: HashSet<K> = events
            .iter()
            .filter_map(|e| match &e.entry {
                GuestbookEntry::Leave { member, .. } => Some(member.to_bytes()),
                GuestbookEntry::Kick { target, .. } => Some(target.to_bytes()),
                _ => None,
            })
            .collect();
        if !named.is_empty() {
            for m in service::stored_memberlist_from(self.c, &events)? {
                named.remove(&m.to_bytes());
            }
        }
        Ok(named)
    }
}

/// Whether the pusher took every one. An address with nobody left has nothing to do.
fn took(answers: Vec<Answer>) -> Result<(), String> {
    match answers.into_iter().find(|a| !matches!(a, Answer::Done | Answer::Refused(Refusal::Nowhere))) {
        Some(a) => Err(format!("the pusher said {a:?}")),
        None => Ok(()),
    }
}
