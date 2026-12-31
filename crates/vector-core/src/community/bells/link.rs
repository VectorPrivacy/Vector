//! One request to the pusher and what it answers, on a connection that never says whose it is.

use std::sync::Arc;
use std::time::Duration;

use nostr_sdk::prelude::*;
use vector_push::bell::keys::enc;
use vector_push::bell::wire::{self, Answer, List, Op, Refusal, ANSWER_KIND};

use crate::transport::Lane;

/// How long the pusher has to answer before the request counts as lost.
const PATIENCE: Duration = Duration::from_secs(12);
/// A connection nobody used this long closes: an app that isn't sending needs none.
const IDLE: Duration = Duration::from_secs(90);
/// What one request carries at most, so its event stays under what relays take.
const MOST_OPS: usize = 32;
const MOST_BYTES: usize = 26_000;

struct LinkKey;
#[derive(Default)]
struct Link {
    client: Option<Client>,
    used: Option<web_time::Instant>,
    /// Seconds the pusher's clock is ahead of ours.
    ahead: i64,
}

fn link() -> Arc<tokio::sync::Mutex<Link>> {
    crate::db::current_session().scoped::<LinkKey, _>()
}

/// The pusher's clock, as well as this device knows it.
pub async fn now() -> u64 {
    #[cfg(test)]
    if let Some(at) = pusher::clock() {
        return at;
    }
    crate::clock::now_secs().saturating_add_signed(link().lock().await.ahead)
}

async fn client() -> Client {
    let cell = link();
    let mut l = cell.lock().await;
    l.used = Some(web_time::Instant::now());
    if let Some(c) = &l.client {
        return c.clone();
    }
    let c = crate::apply_transport(ClientBuilder::new(), Lane::Shared).build();
    for r in crate::push::pusher().1 {
        let _ = c.add_relay(r.as_str()).reconnect(true).await;
    }
    c.connect().and_wait(crate::relay_connect_timeout(Duration::from_secs(6))).await;
    l.client = Some(c.clone());
    let cell = Arc::clone(&cell);
    crate::db::spawn_bound(async move {
        loop {
            crate::rt::time::sleep(IDLE / 3).await;
            let mut l = cell.lock().await;
            if l.used.is_none_or(|at| at.elapsed() > IDLE) || crate::db::session_stopped() {
                if let Some(c) = l.client.take() {
                    c.shutdown().await;
                }
                return;
            }
        }
    });
    c
}

/// Send `ops` and hear nothing back: for a ring whose answer would change nothing.
pub async fn tell(ops: &[Op]) -> Result<(), String> {
    let pusher = PublicKey::from_hex(crate::push::pusher().0).map_err(|e| e.to_string())?;
    let (event, _) = wire::request(&pusher, ops).map_err(|e| e.to_string())?;
    publish(&client().await, &event).await
}

async fn publish(client: &Client, event: &Event) -> Result<(), String> {
    crate::event_size::check(event)?;
    let sent = crate::transport_aware(client.send_event(event)).await.map_err(|e| e.to_string())?;
    if sent.success.is_empty() {
        return Err(sent.failed.into_values().next().map_or_else(|| "no relay took it".into(), |e| e.to_string()));
    }
    Ok(())
}

/// Send `ops`, in as few requests as they fit, and read what the pusher says to each. An op it
/// never answered is [`Refusal::Later`].
pub async fn ask(ops: Vec<Op>) -> Result<Vec<Answer>, String> {
    #[cfg(test)]
    if let Some(answers) = pusher::answer(&ops) {
        return Ok(answers);
    }
    let mut out = Vec::with_capacity(ops.len());
    let mut batch: Vec<Op> = Vec::new();
    let mut size = 0;
    for op in ops {
        let n = enc(&op).len();
        if !batch.is_empty() && (batch.len() >= MOST_OPS || size + n > MOST_BYTES) {
            out.extend(exchange(&std::mem::take(&mut batch)).await?);
            size = 0;
        }
        size += n;
        batch.push(op);
    }
    if !batch.is_empty() {
        out.extend(exchange(&batch).await?);
    }
    Ok(out)
}

async fn exchange(ops: &[Op]) -> Result<Vec<Answer>, String> {
    let pusher = PublicKey::from_hex(crate::push::pusher().0).map_err(|e| e.to_string())?;
    let (event, keys) = wire::request(&pusher, ops).map_err(|e| e.to_string())?;
    let client = client().await;
    let mut notes = client.notifications();
    let sub = SubscriptionId::generate();
    let filter = Filter::new().kind(Kind::Custom(ANSWER_KIND)).pubkey(keys.public_key());
    client.subscribe(filter).with_id(sub.clone()).await.map_err(|e| e.to_string())?;
    let done = async {
        publish(&client, &event).await?;
        let mut got = Gather::new(ops.len());
        let patience = crate::relay_request_timeout(PATIENCE);
        let mut heard = std::collections::HashSet::new();
        while !got.whole() {
            // Each answer buys more time: a big list comes in many parts.
            let Ok(Some(n)) = crate::rt::time::timeout(patience, futures_util::StreamExt::next(&mut notes)).await else { break };
            let ClientNotification::Event { event, .. } = n else { continue };
            if !heard.insert(event.id) {
                continue;
            }
            if let Some(a) = wire::open_answer(&keys, &pusher, &event) {
                link().lock().await.ahead = a.now as i64 - crate::clock::now_secs() as i64;
                got.take(a.answers);
            }
        }
        Ok(got.finish())
    }
    .await;
    let _ = client.unsubscribe(&sub).await;
    done
}

/// Answers as they come in, in any order: a list arrives in parts.
struct Gather {
    done: Vec<Option<Answer>>,
    parts: std::collections::HashMap<usize, (u32, std::collections::BTreeMap<u32, List>)>,
}

impl Gather {
    fn new(n: usize) -> Self {
        Gather { done: (0..n).map(|_| None).collect(), parts: Default::default() }
    }

    fn whole(&self) -> bool {
        self.done.iter().all(Option::is_some)
    }

    fn take(&mut self, answers: Vec<(u16, Answer)>) {
        for (i, a) in answers {
            let i = i as usize;
            let Some(slot) = self.done.get_mut(i) else { continue };
            match a {
                Answer::List { part, parts, list } => {
                    let (all, held) = self.parts.entry(i).or_insert((parts, Default::default()));
                    held.insert(part, list);
                    if held.len() as u32 >= *all {
                        let list = std::mem::take(held).into_values().fold(List::default(), |mut whole, l| {
                            whole.slots.extend(l.slots);
                            whole.links.extend(l.links);
                            whole.outs.extend(l.outs);
                            whole
                        });
                        *slot = Some(Answer::List { part: 0, parts: 1, list });
                    }
                }
                a => *slot = Some(a),
            }
        }
    }

    fn finish(self) -> Vec<Answer> {
        self.done.into_iter().map(|a| a.unwrap_or(Answer::Refused(Refusal::Later))).collect()
    }
}

/// The real matcher, in the relays' place.
#[cfg(test)]
pub(crate) mod pusher {
    use super::*;
    use vector_push::bell::keys::dec;
    use vector_push::bell::matcher::{Hand, Matcher};

    #[derive(Default)]
    pub struct Pusher {
        pub state: Matcher,
        pub now: u64,
        /// Every phone rung since it was last looked at.
        pub rung: Vec<Hand>,
        /// Requests, and the bytes in them.
        pub asked: (usize, usize),
        /// Too busy to answer anything.
        pub away: bool,
    }

    static PUSHER: std::sync::Mutex<Option<Pusher>> = std::sync::Mutex::new(None);

    pub fn with<R>(f: impl FnOnce(&mut Pusher) -> R) -> R {
        let mut p = PUSHER.lock().unwrap_or_else(|e| e.into_inner());
        f(p.as_mut().expect("this test set a pusher up"))
    }

    /// `None` takes it away.
    pub fn set(p: Option<Pusher>) {
        *PUSHER.lock().unwrap_or_else(|e| e.into_inner()) = p;
    }

    pub fn clock() -> Option<u64> {
        PUSHER.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|p| p.now)
    }

    pub fn answer(ops: &[Op]) -> Option<Vec<Answer>> {
        let mut p = PUSHER.lock().unwrap_or_else(|e| e.into_inner());
        let p = p.as_mut()?;
        let sent = enc(ops);
        p.asked.0 += 1;
        p.asked.1 += sent.len();
        if p.away {
            return Some(ops.iter().map(|_| Answer::Refused(Refusal::Later)).collect());
        }
        let ops: Vec<Op> = dec(&sent).expect("ops survive the wire");
        Some(ops.into_iter().map(|op| p.one(op).unwrap_or_else(Answer::Refused)).collect())
    }

    impl Pusher {
        fn one(&mut self, op: Op) -> Result<Answer, Refusal> {
            let now = self.now;
            let board = |(anyone, all)| Answer::Board { anyone, all };
            Ok(match op {
                Op::Register(r) => {
                    let at = r.head.addr();
                    self.state.register(r, now)?;
                    board(self.state.board(&[at]))
                }
                Op::Ring(r) => {
                    let hands = self.state.ring(&r, now)?;
                    self.rung.extend(hands);
                    board(self.state.board(&Matcher::addresses(&r)))
                }
                Op::Move(m) => self.state.move_to(m, now).map(|_| Answer::Done)?,
                Op::Out(o) => self.state.out(o, now).map(|_| Answer::Done)?,
                Op::Ask(a) if a.brief => self.state.reach(&a, now).map(|(phones, addrs)| Answer::Reach { phones, addrs })?,
                Op::Ask(a) => Answer::List { part: 0, parts: 1, list: self.state.list(&a, now)? },
                Op::Busy(_) => Answer::Done,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_in_parts_is_whole_only_once_every_part_is_in() {
        let part = |i: u32| Answer::List { part: i, parts: 3, list: List { slots: vec![([i as u8; 8], [0; 32], vec![])], ..Default::default() } };
        let mut g = Gather::new(2);
        g.take(vec![(0, part(2)), (0, part(0)), (0, part(0))]);
        g.take(vec![(1, Answer::Done), (9, Answer::Done)]);
        assert!(!g.whole());
        g.take(vec![(0, part(1))]);
        assert!(g.whole());
        let Answer::List { list, .. } = &g.finish()[0] else { panic!() };
        assert_eq!(list.slots.iter().map(|s| s.0[0]).collect::<Vec<_>>(), [0, 1, 2]);
    }
}
