//! Bells: push for Communities. One thread owns the state and takes requests a batch at a time,
//! so an answer that something is done is only given once it is on disk.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::{mpsc::UnboundedSender, oneshot};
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
/// Whole lists one address is served: a burst, then one per interval.
const LISTS: f64 = 10.0;
const LIST_EVERY: f64 = 20.0;
/// Phones kept at most, so a flood can't fill the disk.
const MAX_PHONES: usize = 1_000_000;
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

pub enum Job {
    Handle(Vec<Op>, oneshot::Sender<Vec<Answers>>),
    /// How a push service took a push.
    Took { url: String, ok: bool },
    /// The push service says this phone is gone.
    Gone(Id),
}

/// `ready` takes pushes to encrypt and send.
pub fn start(dir: PathBuf, rest: K, ready: UnboundedSender<Ready>, stats: Arc<Stats>) -> std::io::Result<Sender<Job>> {
    let (tx, rx) = std::sync::mpsc::channel();
    let bells = Bells::open(&dir, rest, ready, stats)?;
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
}

impl Bells {
    pub fn open(dir: &Path, rest: K, ready: UnboundedSender<Ready>, stats: Arc<Stats>) -> std::io::Result<Self> {
        let (store, state) = Store::open(dir, rest)?;
        let b = Bells { state, courier: Courier::default(), store, ready, stats, lists: HashMap::new() };
        b.count();
        Ok(b)
    }

    fn run(mut self, rx: Receiver<Job>) {
        let mut ticked = Instant::now();
        let mut tidied = Instant::now();
        loop {
            let mut jobs = vec![];
            match rx.recv_timeout(Duration::from_secs(1).saturating_sub(ticked.elapsed())) {
                Ok(j) => {
                    jobs.push(j);
                    jobs.extend(rx.try_iter().take(BATCH - 1));
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
            self.batch(jobs, unix_now());
            if ticked.elapsed() >= Duration::from_secs(1) {
                ticked = Instant::now();
                let due = self.courier.tick(unix_now());
                self.dispatch(due);
                self.count();
            }
            if tidied.elapsed() >= TIDY_EVERY {
                tidied = Instant::now();
                let _ = self.keep(Entry::Tidy(unix_now()));
                self.lists.retain(|_, (_, at)| at.elapsed().as_secs_f64() < LISTS * LIST_EVERY);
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

    /// Handle these, then make them durable, then answer.
    pub fn batch(&mut self, jobs: Vec<Job>, now: u64) {
        let mut replies = vec![];
        for j in jobs {
            match j {
                Job::Handle(ops, reply) => {
                    let done = self.handle(ops, now);
                    replies.push((reply, done));
                }
                Job::Took { url, ok } => self.courier.outcome(&url, ok, now),
                Job::Gone(dev) => {
                    self.courier.forget(&[dev].into());
                    let _ = self.keep(Entry::Forget(dev));
                }
            }
        }
        self.store.sync();
        for (reply, mut answers) in replies {
            // Nothing that isn't on disk is called done: the sender tries again.
            if self.store.broken {
                for (_, a) in answers.iter_mut().flat_map(|a| &mut a.answers) {
                    if matches!(a, Answer::Done | Answer::Board { .. }) {
                        *a = Answer::Refused(Refusal::Later);
                    }
                }
            }
            let _ = reply.send(answers);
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

    fn handle(&mut self, ops: Vec<Op>, now: u64) -> Vec<Answers> {
        let mut small = vec![];
        let mut lists = vec![];
        for (i, op) in ops.into_iter().take(MAX_OPS).enumerate() {
            let i = i as u16;
            let done = match op {
                Op::Ask(a) if !a.brief => {
                    match self.list(&a, now) {
                        Ok(parts) => lists.extend(parts.into_iter().map(|p| Answers { now, answers: vec![(i, p)] })),
                        Err(no) => small.push((i, Answer::Refused(no))),
                    }
                    continue;
                }
                op => self.one(op, now),
            };
            small.push((i, done.unwrap_or_else(|no| {
                self.stats.refused.fetch_add(1, Relaxed);
                Answer::Refused(no)
            })));
        }
        if !small.is_empty() {
            lists.insert(0, Answers { now, answers: small });
        }
        lists
    }

    fn one(&mut self, op: Op, now: u64) -> Result<Answer, Refusal> {
        match op {
            Op::Register(r) => {
                self.stats.registers.fetch_add(1, Relaxed);
                if !r.gone && self.state.counts().1 >= MAX_PHONES && !self.state.knows(&r.dev) {
                    return Err(Refusal::Later);
                }
                let at = r.head.addr();
                self.keep(Entry::Register(r, now))?;
                let (anyone, all) = self.state.board(&[at]);
                Ok(Answer::Board { anyone, all })
            }
            Op::Ring(r) => {
                self.stats.rings.fetch_add(1, Relaxed);
                let hands = self.state.ring(&r, now)?;
                self.store.append(&enc(&Matcher::rang(&r, now)));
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

    /// A list is far bigger than what asks for it, so each address gets few.
    fn list(&mut self, a: &Ask, now: u64) -> Result<Vec<Answer>, Refusal> {
        let whole = self.state.list(a, now)?;
        let (left, at) = self.lists.entry(a.head.addr()).or_insert((LISTS, Instant::now()));
        *left = (*left + at.elapsed().as_secs_f64() / LIST_EVERY).min(LISTS);
        *at = Instant::now();
        if *left < 1.0 {
            return Err(Refusal::Later);
        }
        *left -= 1.0;
        Ok(parts(whole))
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
        (Bells::open(&dir, [7; 32], tx, Arc::default()).unwrap(), rx, dir)
    }

    fn ask(b: &mut Bells, ops: Vec<Op>, now: u64) -> Vec<Answers> {
        let (tx, mut rx) = oneshot::channel();
        b.batch(vec![Job::Handle(ops, tx)], now);
        rx.try_recv().unwrap()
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
        let mut b = Bells::open(&dir, [7; 32], tx, Arc::default()).unwrap();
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
        assert_eq!(Store::open(&dir, [7; 32]).unwrap().1.counts().1, 1);
    }

    #[test]
    fn a_phone_its_push_service_dropped_is_forgotten() {
        let (mut b, _rx, _) = open("gone");
        let line = TestLine::new();
        let r = line.register(1);
        let dev = r.dev;
        ask(&mut b, vec![Op::Register(r)], T);
        b.batch(vec![Job::Gone(dev)], T);
        assert_eq!(b.state.counts().1, 0);
    }
}
