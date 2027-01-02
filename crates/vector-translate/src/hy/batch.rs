//! Several messages decoded side by side. The weights are read once a step however many there
//! are, so a backlog of four costs little more than a single message. Each job runs on its own
//! thread and asks for one answer at a time; the model's thread feeds every open ask together.

use std::collections::VecDeque;
use std::sync::mpsc::{Receiver, Sender, channel};

use super::{Hy, Sampler, TOO_LONG, stopped};

/// Sequences decoded together.
pub const BATCH: usize = 4;

type Answer = Result<String, String>;

enum Msg {
    Ask(String, Sender<Answer>),
    Left,
}

/// One job's line to the model.
pub(super) struct Asker(Sender<Msg>);

impl super::Ask for Asker {
    fn seven_b(&self) -> bool {
        false
    }

    fn ask(&mut self, prompt: String) -> Answer {
        let gone = || "the translation engine stopped".to_string();
        let (tx, rx) = channel();
        self.0.send(Msg::Ask(prompt, tx)).map_err(|_| gone())?;
        rx.recv().map_err(|_| gone())?
    }
}

impl Drop for Asker {
    fn drop(&mut self) {
        let _ = self.0.send(Msg::Left);
    }
}

struct Open {
    slot: usize,
    sampler: Sampler,
    /// What to feed next: the prompt's uncached end, then one token a step.
    feed: Vec<u32>,
    reply: Sender<Answer>,
}

impl Hy {
    /// Runs `work` on [`BATCH`] jobs at a time, their asks answered in shared steps, each place
    /// taken by the next job as soon as `next` has one. The 1.8B only.
    pub(super) fn batch<J>(&mut self, next: impl Fn() -> Option<J> + Sync, work: impl Fn(J, &mut Asker) + Sync) -> Result<(), String> {
        self.model.widen(BATCH)?;
        let (tx, rx) = channel();
        std::thread::scope(|s| {
            for _ in 0..BATCH {
                let (mut asker, next, work) = (Asker(tx.clone()), &next, &work);
                s.spawn(move || {
                    while let Some(job) = next() {
                        work(job, &mut asker);
                    }
                });
            }
            drop(tx);
            self.serve(rx, BATCH);
        });
        Ok(())
    }

    fn serve(&mut self, rx: Receiver<Msg>, mut present: usize) {
        let mut waiting: VecDeque<(String, Sender<Answer>)> = VecDeque::new();
        let mut open: Vec<Open> = Vec::new();
        let mut logits = Vec::new();
        // Once a step fails, every ask after it gets the same answer.
        let mut broken: Option<String> = None;
        loop {
            // Every job is asking or gone before a step, so the steps are as full as they can be.
            while waiting.len() + open.len() < present {
                match rx.recv() {
                    Ok(Msg::Ask(p, reply)) => waiting.push_back((p, reply)),
                    Ok(Msg::Left) => present -= 1,
                    Err(_) => return,
                }
            }
            if present == 0 {
                return;
            }
            if let Err(e) = stopped() {
                broken.get_or_insert(e);
            }
            if let Some(e) = &broken {
                open.drain(..).for_each(|o| drop(o.reply.send(Err(e.clone()))));
                waiting.drain(..).for_each(|w| drop(w.1.send(Err(e.clone()))));
                continue;
            }
            let mut k = 0;
            while k < waiting.len() {
                let ids = self.model.prompt_ids(&waiting[k].0);
                let Some(sampler) = Sampler::new(ids, self.model.special_from, self.model.eos) else {
                    let (_, reply) = waiting.remove(k).expect("in range");
                    let _ = reply.send(Err(TOO_LONG.into()));
                    continue;
                };
                let free = |slot: &usize| open.iter().all(|o| o.slot != *slot) && self.model.capacity(*slot) >= sampler.room();
                // The shorter caches first, leaving the long one for a long prompt.
                let Some(slot) = (0..self.model.slots()).rev().find(free) else {
                    k += 1;
                    continue;
                };
                let kept = self.model.reuse_in(slot, &sampler.prompt);
                let (_, reply) = waiting.remove(k).expect("in range");
                open.push(Open { slot, feed: sampler.prompt[kept..].to_vec(), sampler, reply });
            }
            if open.is_empty() {
                continue;
            }
            let step: Vec<(usize, &[u32])> = open.iter().map(|o| (o.slot, &o.feed[..])).collect();
            if let Err(e) = self.model.eval_batch(&step, &mut logits) {
                broken = Some(e);
                continue;
            }
            let vocab = logits.len() / open.len();
            let mut at = 0;
            open.retain_mut(|o| {
                let own = &mut logits[at..at + vocab];
                at += vocab;
                match o.sampler.next(own) {
                    Some(next) => {
                        o.feed.clear();
                        o.feed.push(next);
                        true
                    }
                    None => {
                        let _ = o.reply.send(Ok(o.sampler.text(&self.model)));
                        false
                    }
                }
            });
        }
    }
}
