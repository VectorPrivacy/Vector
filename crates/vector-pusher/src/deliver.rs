//! Whose push goes next. Each address's pushes queue apart and take turns, so one that rings
//! thousands, or rings a push service that never answers, holds up only itself.

use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;

use tokio::sync::Notify;
use vector_push::bell::courier::Ready;
use vector_push::bell::keys::K;

/// Pushes waiting at once, for one address and for all.
const EACH: usize = 40_000;
const ALL: usize = 400_000;

/// A push, and how often it was tried.
pub struct Try {
    pub ready: Ready,
    pub tries: usize,
}

#[derive(Default)]
struct Queue {
    waits: HashMap<K, VecDeque<Try>>,
    /// Addresses with something waiting and room in flight, in turn.
    order: VecDeque<K>,
    flying: HashMap<K, usize>,
    len: usize,
}

pub struct Turns {
    queue: Mutex<Queue>,
    more: Notify,
    /// What one address may have in flight.
    each: usize,
}

impl Turns {
    pub fn new(each: usize) -> Self {
        Turns { queue: Mutex::default(), more: Notify::new(), each }
    }

    /// `false` when there is no room for it.
    pub fn push(&self, t: Try) -> bool {
        let home = t.ready.hand.home;
        {
            let mut q = self.queue.lock().unwrap();
            let q = &mut *q;
            let waits = q.waits.entry(home).or_default();
            if waits.len() >= EACH || q.len >= ALL {
                if waits.is_empty() {
                    q.waits.remove(&home);
                }
                return false;
            }
            waits.push_back(t);
            q.len += 1;
            // Already in turn while it has more than this one waiting, unless it is at its limit.
            if waits.len() == 1 && q.flying.get(&home).is_none_or(|n| *n < self.each) {
                q.order.push_back(home);
            }
        }
        self.more.notify_one();
        true
    }

    fn take(&self) -> Option<Try> {
        let mut q = self.queue.lock().unwrap();
        let q = &mut *q;
        let home = q.order.pop_front()?;
        let waits = q.waits.get_mut(&home)?;
        let t = waits.pop_front()?;
        q.len -= 1;
        let flying = q.flying.entry(home).or_default();
        *flying += 1;
        if waits.is_empty() {
            q.waits.remove(&home);
        } else if *flying < self.each {
            q.order.push_back(home);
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

    /// One of `home`'s pushes landed, or didn't.
    pub fn done(&self, home: &K) {
        let mut q = self.queue.lock().unwrap();
        let q = &mut *q;
        let Some(n) = q.flying.get_mut(home) else { return };
        let was = *n;
        *n -= 1;
        if *n == 0 {
            q.flying.remove(home);
        }
        if was == self.each && q.waits.contains_key(home) {
            q.order.push_back(*home);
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
        let (a, b) = (big[0].ready.hand.home, small[0].ready.hand.home);
        for x in big.into_iter().chain(small) {
            assert!(t.push(x));
        }
        let mut got = vec![];
        while let Some(x) = t.take() {
            got.push(x.ready.hand.home);
        }
        assert_eq!(got, [a, b, a, b, a], "the first never answers, and holds up only itself");
        t.done(&a);
        assert_eq!(t.next().await.ready.hand.home, a);
        assert!(t.take().is_none());
        let mut left = 16;
        t.done(&a);
        while let Some(x) = t.take() {
            t.done(&x.ready.hand.home);
            left -= 1;
        }
        assert_eq!(left, 0);
        assert_eq!(t.queue.lock().unwrap().len, 0);
    }
}
