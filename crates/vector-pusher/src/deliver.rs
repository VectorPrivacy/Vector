//! Whose push goes next. Pushes queue by [`Ready::beside`] and the queues take turns, so an
//! address that rings thousands, or a push service that never answers, holds up only itself.

use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;

use tokio::sync::Notify;
use vector_push::bell::courier::Ready;
use vector_push::bell::keys::K;

/// Pushes waiting at once, in one queue and in all.
const EACH: usize = 40_000;
const ALL: usize = 400_000;
/// Silences in a row before what waits for the same service is given up.
const SILENT: usize = 5;

/// A push, and how often it was tried.
pub struct Try {
    pub ready: Ready,
    pub tries: usize,
}

#[derive(Default)]
struct Queue {
    waits: HashMap<K, VecDeque<Try>>,
    /// Queues with something waiting and room in flight, in turn.
    order: VecDeque<K>,
    flying: HashMap<K, Flying>,
    len: usize,
}

#[derive(Default)]
struct Flying {
    now: usize,
    silent: usize,
}

pub struct Turns {
    queue: Mutex<Queue>,
    more: Notify,
    /// What one queue may have in flight.
    each: usize,
}

impl Turns {
    pub fn new(each: usize) -> Self {
        Turns { queue: Mutex::default(), more: Notify::new(), each }
    }

    /// `false` when there is no room for it.
    pub fn push(&self, t: Try) -> bool {
        let key = t.ready.beside;
        {
            let mut q = self.queue.lock().unwrap();
            let q = &mut *q;
            let waits = q.waits.entry(key).or_default();
            if waits.len() >= EACH || q.len >= ALL {
                if waits.is_empty() {
                    q.waits.remove(&key);
                }
                return false;
            }
            waits.push_back(t);
            q.len += 1;
            // Already in turn while it has more than this one waiting, unless it is at its limit.
            if waits.len() == 1 && q.flying.get(&key).is_none_or(|f| f.now < self.each) {
                q.order.push_back(key);
            }
        }
        self.more.notify_one();
        true
    }

    fn take(&self) -> Option<Try> {
        let mut q = self.queue.lock().unwrap();
        let q = &mut *q;
        let key = q.order.pop_front()?;
        let waits = q.waits.get_mut(&key)?;
        let t = waits.pop_front()?;
        q.len -= 1;
        let flying = q.flying.entry(key).or_default();
        flying.now += 1;
        if waits.is_empty() {
            q.waits.remove(&key);
        } else if flying.now < self.each {
            q.order.push_back(key);
        }
        Some(t)
    }

    /// The next push, once there is one.
    pub async fn next(&self) -> Try {
        loop {
            let more = self.more.notified();
            if let Some(t) = self.take() {
                // Whoever waits beside us may have missed a notice that found nobody listening.
                self.more.notify_one();
                return t;
            }
            more.await;
        }
    }

    /// One of a queue's pushes is over; `silent` when its service never answered.
    pub fn done(&self, key: &K, silent: bool) {
        let mut q = self.queue.lock().unwrap();
        let q = &mut *q;
        let Some(f) = q.flying.get_mut(key) else { return };
        let full = f.now == self.each;
        f.now -= 1;
        f.silent = if silent { f.silent + 1 } else { 0 };
        if f.silent >= SILENT {
            q.len -= q.waits.remove(key).map_or(0, |w| w.len());
            q.order.retain(|k| k != key);
        }
        if f.now == 0 {
            q.flying.remove(key);
        }
        if full && q.waits.contains_key(key) {
            q.order.push_back(*key);
            self.more.notify_one();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;
    use vector_push::bell::courier::Courier;
    use vector_push::bell::matcher::Matcher;

    fn pushes(n: u32) -> Vec<Try> {
        let (line, mut m) = (TestLine::new(), Matcher::default());
        for i in 1..=n {
            m.register(line.register(i), T).unwrap();
        }
        let hands = m.ring(&line.everyone(0, T), T).unwrap();
        Courier::default().send(hands, T).into_iter().map(|ready| Try { ready, tries: 0 }).collect()
    }

    #[tokio::test]
    async fn everyones_turn_comes_round_and_one_address_flies_only_so_many() {
        let t = Turns::new(3);
        let (big, small) = (pushes(20), pushes(2));
        let (a, b) = (big[0].ready.beside, small[0].ready.beside);
        for x in big.into_iter().chain(small) {
            assert!(t.push(x));
        }
        let mut got = vec![];
        while let Some(x) = t.take() {
            got.push(x.ready.beside);
        }
        assert_eq!(got, [a, b, a, b, a], "the first never answers, and holds up only itself");
        t.done(&a, false);
        assert_eq!(t.next().await.ready.beside, a);
        assert!(t.take().is_none());
        let mut left = 16;
        t.done(&a, false);
        while let Some(x) = t.take() {
            t.done(&x.ready.beside, false);
            left -= 1;
        }
        assert_eq!(left, 0);
        assert_eq!(t.queue.lock().unwrap().len, 0);
    }

    #[test]
    fn a_service_that_never_answers_is_given_up() {
        let t = Turns::new(8);
        let all = pushes(30);
        let key = all[0].ready.beside;
        for x in all {
            t.push(x);
        }
        for _ in 0..8 {
            t.take().unwrap();
        }
        for _ in 0..4 {
            t.done(&key, true);
        }
        assert!(t.take().is_some());
        t.done(&key, true);
        assert!(t.take().is_none());
        assert_eq!(t.queue.lock().unwrap().len, 0);
        t.push(pushes(1).remove(0));
        assert!(t.take().is_some(), "nobody else's are");
    }
}
