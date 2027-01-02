//! Bells: push for Communities. One thread owns the state and takes requests a batch at a time,
//! so an answer that something is done is only given once it is on disk.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Weak};
use std::time::{Duration, Instant};

use tokio::sync::{mpsc::UnboundedSender, oneshot, OwnedSemaphorePermit, Semaphore};
use vector_push::bell::courier::{Courier, Ready};
use vector_push::bell::keys::{enc, Id, K};
use vector_push::bell::matcher::{Entry, Matcher};
use vector_push::bell::wire::*;

use crate::store::Store;
use crate::unix_now;

/// Operations one request may carry.
const MAX_OPS: usize = 32;
/// Requests answered after one write to disk.
const BATCH: usize = 256;
/// Bytes of a [`List`] per answer, so its event stays under the 64 KB relays take.
const LIST_PART: usize = 29_000;
/// Whole lists served from where the most phones are: a burst, then one per interval.
const LISTS: f64 = 6.0;
const LIST_EVERY: f64 = 30.0;
/// Bytes of lists on their way out at once: of long ones, and of the rest.
const LONG_OUT: usize = 256 << 20;
const LISTS_OUT: usize = 64 << 20;
/// Parts past which a list is long: of the same phones, one of those goes at a time.
pub const LONG: usize = 8;
/// Rings and whole lists in one request. An app sends one.
const MAX_HEAVY: usize = 4;
/// Requests waiting for the thread; past it, those of whoever used it most are dropped.
const BACKLOG: usize = 4_096;
/// How long the thread works before it looks at what else came in.
const SLICE: Duration = Duration::from_millis(50);
/// Time spent on an address counts half as much after this many seconds.
const HALF_LIFE: f64 = 10.0;
const TIDY_EVERY: Duration = Duration::from_secs(3600);

#[derive(Default)]
pub struct Stats {
    pub rings: AtomicU64,
    pub registers: AtomicU64,
    pub moves: AtomicU64,
    pub refused: AtomicU64,
    pub pushed: AtomicU64,
    pub failed: AtomicU64,
    pub gone: AtomicU64,
    pub phones: AtomicU64,
    pub waiting: AtomicU64,
}

/// What a request is answered, and the room its lists take until they are sent.
#[derive(Default)]
pub struct Reply {
    pub answers: Vec<Answers>,
    #[allow(dead_code)] // Held, not read.
    pub room: Vec<Room>,
}

/// Held while a list is on its way out.
pub struct Room {
    _bytes: OwnedSemaphorePermit,
    _long: Option<Arc<()>>,
}

pub enum Job {
    Handle(Vec<Op>, oneshot::Sender<Reply>),
    /// How a push service took a push.
    Took { url: String, ok: bool },
    /// The push service says this phone is gone.
    Gone(Id),
}

/// `ready` takes pushes to encrypt and send.
pub fn start(dir: PathBuf, rest: K, budget: Option<usize>, ready: UnboundedSender<Ready>, stats: Arc<Stats>) -> std::io::Result<Sender<Job>> {
    let (tx, rx) = std::sync::mpsc::channel();
    let bells = Bells::open(&dir, rest, budget, ready, stats)?;
    std::thread::Builder::new().name("bells".into()).spawn(move || bells.run(rx))?;
    Ok(tx)
}

pub struct Bells {
    state: Matcher,
    courier: Courier,
    store: Store,
    ready: UnboundedSender<Ready>,
    stats: Arc<Stats>,
    lists: HashMap<K, (f64, Instant)>,
    lists_out: Arc<Semaphore>,
    long_out: Arc<Semaphore>,
    /// Long lists on their way, by whose phones they are.
    long: HashMap<K, Weak<()>>,
    /// Seconds of the thread each address used lately: whoever used least goes first.
    spent: HashMap<K, (f64, Instant)>,
}

/// A request waiting its turn, and the addresses it would look at.
struct Waiting {
    ops: Vec<Op>,
    reply: oneshot::Sender<Reply>,
    at: Vec<K>,
}

impl Bells {
    pub fn open(dir: &Path, rest: K, budget: Option<usize>, ready: UnboundedSender<Ready>, stats: Arc<Stats>) -> std::io::Result<Self> {
        let (store, state) = Store::open(dir, rest, budget)?;
        let b = Bells { state, courier: Courier::default(), store, ready, stats, lists: HashMap::new(), lists_out: Arc::new(Semaphore::new(LISTS_OUT)), long_out: Arc::new(Semaphore::new(LONG_OUT)), long: HashMap::new(), spent: HashMap::new() };
        b.count();
        Ok(b)
    }

    fn run(mut self, rx: Receiver<Job>) {
        let mut ticked = Instant::now();
        let mut tidied = Instant::now();
        let mut waiting = vec![];
        loop {
            let patience = if waiting.is_empty() { Duration::from_secs(1).saturating_sub(ticked.elapsed()) } else { Duration::ZERO };
            let mut jobs = vec![];
            match rx.recv_timeout(patience) {
                Ok(j) => {
                    jobs.push(j);
                    jobs.extend(rx.try_iter().take(BACKLOG));
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
            self.batch(jobs, &mut waiting, unix_now());
            if ticked.elapsed() >= Duration::from_secs(1) {
                ticked = Instant::now();
                let due = self.courier.tick(unix_now());
                self.dispatch(due);
                self.count();
                self.store.settle();
            }
            if tidied.elapsed() >= TIDY_EVERY {
                tidied = Instant::now();
                let _ = self.keep(Entry::Tidy(unix_now()));
                self.lists.retain(|_, (_, at)| at.elapsed().as_secs_f64() < LISTS * LIST_EVERY);
                self.spent.retain(|_, (_, at)| at.elapsed().as_secs_f64() < 10.0 * HALF_LIFE);
            }
            if self.store.wants_snapshot() {
                if let Err(e) = self.store.snapshot(&self.state) {
                    eprintln!("bells: snapshot failed: {e}");
                    std::thread::sleep(Duration::from_secs(1));
                }
            }
        }
        self.store.sync();
    }

    fn count(&self) {
        self.stats.phones.store(self.state.counts().1 as u64, Relaxed);
        self.stats.waiting.store(self.courier.waiting() as u64, Relaxed);
    }

    fn dispatch(&self, ready: Vec<Ready>) {
        for r in ready {
            let _ = self.ready.send(r);
        }
    }

    fn spent(&self, at: &K) -> f64 {
        self.spent.get(at).map_or(0.0, |(s, t)| s * 0.5f64.powf(t.elapsed().as_secs_f64() / HALF_LIFE))
    }

    /// Every address these would look at.
    fn looks_at(&self, ops: &[Op]) -> Vec<K> {
        let mut at: Vec<K> = vec![];
        for op in ops.iter().take(MAX_OPS) {
            at.extend(names(op));
        }
        self.state.behind(&at)
    }

    /// Take these in, handle as many as fit a slice of time, make that durable, then answer.
    /// The rest stay in `waiting`.
    fn batch(&mut self, jobs: Vec<Job>, waiting: &mut Vec<Waiting>, now: u64) {
        let mut replies = vec![];
        for j in jobs {
            match j {
                Job::Handle(ops, reply) => {
                    let at = self.looks_at(&ops);
                    waiting.push(Waiting { ops, reply, at });
                }
                Job::Took { url, ok } => self.courier.outcome(&url, ok, now),
                Job::Gone(dev) => {
                    self.courier.forget(&[dev].into());
                    let _ = self.keep(Entry::Forget(dev));
                }
            }
        }
        if waiting.len() > 1 {
            let most = |w: &Waiting| w.at.iter().map(|a| self.spent(a)).fold(0.0, f64::max);
            let mut order: Vec<(f64, Waiting)> = waiting.drain(..).map(|w| (most(&w), w)).collect();
            order.sort_by(|a, b| a.0.total_cmp(&b.0));
            order.truncate(BACKLOG);
            waiting.extend(order.into_iter().map(|(_, w)| w));
        }
        let started = Instant::now();
        let mut left = std::mem::take(waiting).into_iter();
        for w in left.by_ref().take(BATCH) {
            let t = Instant::now();
            let (done, used) = self.handle(w.ops, now);
            replies.push((w.reply, done));
            let took = t.elapsed().as_secs_f64();
            // Only addresses it proved to be at: anyone can name another's.
            for a in self.state.behind(&used) {
                let before = self.spent(&a);
                self.spent.insert(a, (before + took, Instant::now()));
            }
            if started.elapsed() >= SLICE {
                break;
            }
        }
        waiting.extend(left);
        for dev in self.courier.dead() {
            let _ = self.keep(Entry::Forget(dev));
        }
        self.store.sync();
        for (reply, mut done) in replies {
            // Nothing that isn't on disk is called done: the sender tries again.
            if self.store.broken {
                for (_, a) in done.answers.iter_mut().flat_map(|a| &mut a.answers) {
                    if matches!(a, Answer::Done | Answer::Board { .. }) {
                        *a = Answer::Refused(Refusal::Later);
                    }
                }
            }
            let _ = reply.send(done);
        }
    }

    /// Apply a change and write it down.
    fn keep(&mut self, e: Entry) -> Result<(), Refusal> {
        let bytes = enc(&e);
        let (done, kept) = self.state.apply(e);
        if kept {
            self.store.append(&bytes);
        }
        done
    }

    /// The answers, and the addresses of what was granted.
    fn handle(&mut self, ops: Vec<Op>, now: u64) -> (Reply, Vec<K>) {
        let mut small = vec![];
        let mut lists = vec![];
        let mut used = vec![];
        let mut room = vec![];
        let mut heavy = 0;
        for (i, op) in ops.into_iter().take(MAX_OPS).enumerate() {
            let i = i as u16;
            heavy += usize::from(matches!(&op, Op::Ring(_)) || matches!(&op, Op::Ask(a) if !a.brief));
            if heavy > MAX_HEAVY && matches!(op, Op::Ring(_) | Op::Ask(_)) {
                small.push((i, Answer::Refused(Refusal::Later)));
                continue;
            }
            let named = names(&op);
            let done = match op {
                Op::Ask(a) if !a.brief => {
                    match self.list(&a, now) {
                        Ok((parts, held)) => {
                            used.extend(named);
                            lists.extend(parts.into_iter().map(|p| Answers { now, answers: vec![(i, p)] }));
                            room.push(held);
                        }
                        Err(no) => small.push((i, Answer::Refused(no))),
                    }
                    continue;
                }
                op => self.one(op, now),
            };
            // A ring that found nobody there to ring was still signed for, and still walked.
            let walked = matches!(done, Err(Refusal::Nobody)) && named.iter().any(|a| self.state.has(a));
            if done.is_ok() || walked {
                used.extend(named);
            }
            small.push((i, done.unwrap_or_else(|no| {
                self.stats.refused.fetch_add(1, Relaxed);
                Answer::Refused(no)
            })));
        }
        if !small.is_empty() {
            lists.insert(0, Answers { now, answers: small });
        }
        (Reply { answers: lists, room }, used)
    }

    fn one(&mut self, op: Op, now: u64) -> Result<Answer, Refusal> {
        match op {
            Op::Register(r) => {
                self.stats.registers.fetch_add(1, Relaxed);
                let at = r.head.addr();
                self.keep(Entry::Register(r, now))?;
                let (anyone, all) = self.state.board(&[at]);
                Ok(Answer::Board { anyone, all })
            }
            Op::Ring(r) => {
                self.stats.rings.fetch_add(1, Relaxed);
                let hands = self.state.ring(&r, now)?;
                self.store.note(&enc(&Matcher::rang(&r, now)));
                let ready = self.courier.send(hands, now);
                self.dispatch(ready);
                let (anyone, all) = self.state.board(&Matcher::addresses(&r));
                Ok(Answer::Board { anyone, all })
            }
            Op::Move(m) => {
                self.stats.moves.fetch_add(1, Relaxed);
                self.keep(Entry::Move(m, now)).map(|_| Answer::Done)
            }
            Op::Out(o) => {
                self.stats.moves.fetch_add(1, Relaxed);
                self.keep(Entry::Out(o, now)).map(|_| Answer::Done)
            }
            Op::Ask(a) => self.state.reach(&a, now).map(|(phones, addrs)| Answer::Reach { phones, addrs: addrs.into_iter().take(256).collect() }),
            Op::Busy(b) => {
                self.courier.hold(b.id, b.until, now);
                Ok(Answer::Done)
            }
        }
    }

    /// A list is far bigger than what asks for it, so there are few of the same phones, by
    /// whichever address they are asked for.
    fn list(&mut self, a: &Ask, now: u64) -> Result<(Vec<Answer>, Room), Refusal> {
        let asked = self.state.may_ask(a, now)?;
        if self.lists_out.available_permits() < LIST_PART && self.long_out.available_permits() < LIST_PART {
            return Err(Refusal::Later);
        }
        let most = self.state.behind(&[asked]).into_iter().max_by_key(|a| self.state.phones(a)).unwrap_or(asked);
        let (left, at) = self.lists.entry(most).or_insert((LISTS, Instant::now()));
        *left = (*left + at.elapsed().as_secs_f64() / LIST_EVERY).min(LISTS);
        *at = Instant::now();
        if *left < 1.0 {
            return Err(Refusal::Later);
        }
        let parts = parts(self.state.list(a, now)?);
        let is_long = parts.len() > LONG;
        let (out, all) = if is_long { (&self.long_out, LONG_OUT) } else { (&self.lists_out, LISTS_OUT) };
        if is_long {
            self.long.retain(|_, l| l.strong_count() > 0);
            if self.long.contains_key(&most) {
                return Err(Refusal::Later);
            }
        }
        let bytes = out.clone().try_acquire_many_owned((parts.len() * LIST_PART).min(all) as u32).map_err(|_| Refusal::Later)?;
        *left -= 1.0;
        let long = is_long.then(|| Arc::new(()));
        if let Some(l) = &long {
            self.long.insert(most, Arc::downgrade(l));
        }
        Ok((parts, Room { _bytes: bytes, _long: long }))
    }
}

/// The addresses an operation is about.
fn names(op: &Op) -> Vec<K> {
    match op {
        Op::Register(r) => vec![r.head.addr()],
        Op::Ring(r) => Matcher::addresses(r),
        Op::Move(m) => vec![m.head.addr(), m.to.addr()],
        Op::Out(o) => vec![o.head.addr()],
        Op::Ask(a) => vec![a.head.addr()],
        Op::Busy(_) => vec![],
    }
}

fn parts(whole: List) -> Vec<Answer> {
    let mut out = vec![List::default()];
    let mut size = 0;
    let mut room = |n: usize, out: &mut Vec<List>| {
        if size + n > LIST_PART && size > 0 {
            out.push(List::default());
            size = 0;
        }
        size += n;
    };
    for l in whole.links {
        room(68 + l.2.len(), &mut out);
        out.last_mut().expect("never empty").links.push(l);
    }
    for s in whole.slots {
        room(43 + s.2.len(), &mut out);
        out.last_mut().expect("never empty").slots.push(s);
    }
    for s in whole.outs {
        room(43 + s.2.len(), &mut out);
        out.last_mut().expect("never empty").outs.push(s);
    }
    let parts = out.len() as u32;
    out.into_iter().enumerate().map(|(i, list)| Answer::List { part: i as u32, parts, list }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;
    use nostr_sdk::prelude::Keys;
    use vector_push::bell::member;

    fn open(name: &str) -> (Bells, tokio::sync::mpsc::UnboundedReceiver<Ready>, PathBuf) {
        let dir = tempdir(name);
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        (Bells::open(&dir, [7; 32], None, tx, Arc::default()).unwrap(), rx, dir)
    }

    fn ask(b: &mut Bells, ops: Vec<Op>, now: u64) -> Vec<Answers> {
        let (tx, mut rx) = oneshot::channel();
        b.batch(vec![Job::Handle(ops, tx)], &mut vec![], now);
        rx.try_recv().unwrap().answers
    }

    #[test]
    fn a_ring_reaches_its_phones_and_a_restart_changes_nothing() {
        let (mut b, mut rx, dir) = open("ring");
        let line = TestLine::new();
        let on = Answer::Board { anyone: true, all: false };
        for i in 0..3 {
            assert_eq!(ask(&mut b, vec![Op::Register(line.register(i))], T)[0].answers, [(0, on.clone())]);
        }
        let r = line.everyone(0, T);
        assert_eq!(ask(&mut b, vec![Op::Ring(r.clone())], T)[0].answers, [(0, on.clone())]);
        assert_eq!(std::iter::from_fn(|| rx.try_recv().ok()).count(), 2);
        drop(b);

        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let mut b = Bells::open(&dir, [7; 32], None, tx, Arc::default()).unwrap();
        assert_eq!(ask(&mut b, vec![Op::Ring(r)], T)[0].answers, [(0, Answer::Refused(Refusal::Repeat))]);
        assert_eq!(ask(&mut b, vec![Op::Ring(line.everyone(0, T))], T)[0].answers, [(0, on)]);
        assert_eq!(std::iter::from_fn(|| rx.try_recv().ok()).count(), 2);
        assert_eq!(ask(&mut b, vec![Op::Ring(TestLine::new().everyone(0, T))], T)[0].answers, [(0, Answer::Refused(Refusal::Nobody))]);
    }

    #[test]
    fn a_long_list_comes_in_parts_a_relay_takes_and_only_so_often() {
        let (mut b, _rx, _) = open("list");
        let line = TestLine::new();
        for i in 0..400 {
            ask(&mut b, vec![Op::Register(line.register(i))], T);
        }
        let pusher = Keys::generate();
        let a = member::ask(&line.scope, &line.moderator, false, T);
        let got = ask(&mut b, vec![Op::Ask(a.clone())], T);
        let mut whole = List::default();
        for (n, part) in got.iter().enumerate() {
            let event = answer(&pusher, &Keys::generate().public_key(), part).unwrap();
            assert!(event.as_json().len() < 64_000);
            let [(0, Answer::List { part, parts, list })] = &part.answers[..] else { panic!() };
            assert_eq!((*part as usize, *parts as usize), (n, got.len()));
            whole.slots.extend(list.slots.clone());
            whole.links.extend(list.links.clone());
        }
        assert!(got.len() > 1);
        assert_eq!(member::members(&whole, &line.scope).len(), 400);
        let refused = (0..20).filter(|_| ask(&mut b, vec![Op::Ask(a.clone())], T)[0].answers == [(0, Answer::Refused(Refusal::Later))]).count();
        assert!(refused >= 10);
    }

    #[test]
    fn nothing_is_called_done_while_the_disk_refuses_it() {
        let (mut b, _rx, dir) = open("full");
        let line = TestLine::new();
        b.store.broken = true;
        let r = Op::Register(line.register(0));
        assert_eq!(ask(&mut b, vec![r.clone()], T)[0].answers, [(0, Answer::Refused(Refusal::Later))]);
        b.store.snapshot(&b.state).unwrap();
        assert!(matches!(ask(&mut b, vec![r], T)[0].answers[0].1, Answer::Board { .. }));
        drop(b);
        assert_eq!(Store::open(&dir, [7; 32], None).unwrap().1.counts().1, 1);
    }

    #[test]
    fn a_phone_its_push_service_dropped_is_forgotten() {
        let (mut b, _rx, _) = open("gone");
        let line = TestLine::new();
        let r = line.register(1);
        let dev = r.dev;
        ask(&mut b, vec![Op::Register(r)], T);
        b.batch(vec![Job::Gone(dev)], &mut vec![], T);
        assert_eq!(b.state.counts().1, 0);
    }

    #[test]
    fn whoever_used_the_thread_most_waits_longest() {
        let (mut b, _rx, _) = open("turns");
        let (big, small) = (TestLine::new(), TestLine::new());
        for i in 0..200 {
            ask(&mut b, vec![Op::Register(big.register(i))], T);
        }
        ask(&mut b, vec![Op::Register(small.register(1))], T);
        ask(&mut b, vec![Op::Ring(big.everyone(0, T))], T);
        // A link of its own to the same phones is no fresh start.
        assert!(b.looks_at(&[Op::Ring(big.everyone(0, T))]).iter().any(|a| b.spent(a) > 0.0));

        let mut jobs = vec![];
        let mut hear = vec![];
        for line in std::iter::repeat_n(&big, BATCH + 44).chain([&small]) {
            let (tx, rx) = oneshot::channel();
            jobs.push(Job::Handle(vec![Op::Ring(line.everyone(0, T))], tx));
            hear.push(rx);
        }
        let mut waiting = vec![];
        b.batch(jobs, &mut waiting, T);
        assert!(hear.pop().unwrap().try_recv().is_ok(), "the small one went first");
        assert!(!waiting.is_empty(), "one batch doesn't fit them all");
        while !waiting.is_empty() {
            b.batch(vec![], &mut waiting, T);
        }
        assert!(hear.iter_mut().all(|h| h.try_recv().is_ok()));
    }

    #[test]
    fn nobody_is_charged_for_a_request_that_only_names_them() {
        let (mut b, _rx, _) = open("named");
        let (mine, theirs) = (TestLine::new(), TestLine::new());
        for i in 0..50 {
            ask(&mut b, vec![Op::Register(mine.register(i))], T);
        }
        ask(&mut b, vec![Op::Register(theirs.register(1))], T);
        b.spent.clear();
        let mut forged = member::ask(&theirs.scope, &theirs.moderator, true, T);
        forged.sig = vec![0; 64];
        let got = ask(&mut b, vec![Op::Ring(mine.everyone(0, T)), Op::Ask(forged)], T);
        assert_eq!(got[0].answers[1].1, Answer::Refused(Refusal::NotMod));
        assert!(b.spent(&mine.scope.addr) > 0.0);
        assert_eq!(b.spent(&theirs.scope.addr), 0.0);
    }

    #[test]
    fn one_request_rings_only_so_often() {
        let (mut b, _rx, _) = open("heavy");
        let line = TestLine::new();
        ask(&mut b, vec![Op::Register(line.register(1))], T);
        let got = ask(&mut b, (0..MAX_OPS).map(|_| Op::Ring(line.everyone(0, T))).collect(), T);
        let later = got[0].answers.iter().filter(|(_, a)| *a == Answer::Refused(Refusal::Later)).count();
        assert_eq!(later, MAX_OPS - MAX_HEAVY);
    }
    #[test]
    fn a_few_long_lists_leave_room_for_everyone_elses() {
        use vector_push::bell::keys::{cut, h, public, sign, x_only};
        let (mut b, _rx, _) = open("long");
        let (big, small) = (TestLine::new(), TestLine::new());
        ask(&mut b, vec![Op::Register(small.register(1))], T);
        for i in 0..1_000u32 {
            let mut r = big.register(i % 50);
            let own = vector_push::bell::keys::random_secret();
            (r.owner, r.dev) = (x_only(&public(&own)), cut(&h("d", &[&i.to_be_bytes()])));
            (r.prefs, r.card) = (vec![], vec![0; 512]);
            let m = r.digest();
            (r.reg_sig, r.own_sig) = (sign(&big.scope.reg, &m), sign(&own, &m));
            b.state.apply(Entry::Register(r, T)).0.unwrap();
        }
        let mut list = |line: &TestLine, at: u64| {
            let (tx, mut rx) = oneshot::channel();
            let a = member::ask(&line.scope, &line.moderator, false, at);
            b.batch(vec![Job::Handle(vec![Op::Ask(a)], tx)], &mut vec![], T);
            rx.try_recv().unwrap()
        };
        let held = list(&big, T);
        assert!(held.answers.len() > LONG);
        assert_eq!(list(&big, T + 5).answers[0].answers[0].1, Answer::Refused(Refusal::Later));
        assert!(!list(&small, T).room.is_empty());
        drop(held);
        assert!(list(&big, T + 6).answers.len() > LONG, "room again once one is out");
    }
}
