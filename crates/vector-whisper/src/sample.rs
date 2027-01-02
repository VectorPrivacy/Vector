//! What each step's scores allow and which token is taken from them.

use crate::vocab::Vocab;

#[derive(Clone, Copy, Debug, Default)]
pub struct TokenData {
    pub id: u32,
    /// The timestamp token judged most likely here.
    pub tid: u32,
    pub p: f32,
    pub plog: f32,
    /// `tid`'s share of the timestamps' probability, and that probability.
    pub pt: f32,
    pub ptsum: f32,
    /// Estimated times, in centiseconds; -1 unknown.
    pub t0: i64,
    pub t1: i64,
    pub t_dtw: i64,
    pub vlen: f32,
}

impl TokenData {
    fn new(id: u32) -> TokenData {
        TokenData { id, t0: -1, t1: -1, t_dtw: -1, ..TokenData::default() }
    }
}

/// mt19937, for sampling that repeats run to run.
pub struct Rng {
    state: Box<[u32; 624]>,
    at: usize,
}

impl Rng {
    pub fn new(seed: u32) -> Rng {
        let mut state = Box::new([0u32; 624]);
        state[0] = seed;
        for i in 1..624 {
            state[i] = 1_812_433_253u32.wrapping_mul(state[i - 1] ^ (state[i - 1] >> 30)).wrapping_add(i as u32);
        }
        Rng { state, at: 624 }
    }

    fn next(&mut self) -> u32 {
        if self.at >= 624 {
            for i in 0..624 {
                let y = (self.state[i] & 0x8000_0000) | (self.state[(i + 1) % 624] & 0x7FFF_FFFF);
                let mut x = self.state[(i + 397) % 624] ^ (y >> 1);
                if y & 1 != 0 {
                    x ^= 0x9908_B0DF;
                }
                self.state[i] = x;
            }
            self.at = 0;
        }
        let mut y = self.state[self.at];
        self.at += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9D2C_5680;
        y ^= (y << 15) & 0xEFC6_0000;
        y ^ (y >> 18)
    }

    /// In `[0, 1)`.
    fn unit(&mut self) -> f64 {
        let low = f64::from(self.next());
        let high = f64::from(self.next());
        let v = (low + high * 4_294_967_296.0) / 18_446_744_073_709_551_616.0;
        v.min(1.0 - f64::EPSILON / 2.0)
    }

    /// An index drawn in proportion to `weights`.
    fn pick(&mut self, weights: &[f32]) -> usize {
        let total: f64 = weights.iter().map(|&w| f64::from(w)).sum();
        let at = self.unit() * total;
        let mut sum = 0.0;
        for (i, &w) in weights.iter().enumerate() {
            sum += f64::from(w);
            if sum >= at && w > 0.0 {
                return i;
            }
        }
        weights.iter().rposition(|&w| w > 0.0).unwrap_or(0)
    }
}

/// The rules for one step, from the transcription's options.
pub struct Rules {
    pub suppress_blank: bool,
    pub suppress_non_speech: bool,
    pub single_segment: bool,
    pub max_tokens: usize,
    pub max_initial_ts: f32,
    pub audio_ctx: usize,
    pub temperature: f32,
}

/// One step's scores for one decoder.
#[derive(Default)]
pub struct Scores {
    pub logits: Vec<f32>,
    pub logprobs: Vec<f32>,
    pub probs: Vec<f32>,
}

/// `log_softmax` of `logits`; masked entries stay `-inf`.
pub fn log_probabilities(logits: &[f32], out: &mut [f32]) {
    let max = vector_ai::math::max(logits);
    let total = if max > f32::NEG_INFINITY { vector_ai::math::exp_sum(logits, max).ln() + max } else { f32::NEG_INFINITY };
    for (o, &l) in out.iter_mut().zip(logits) {
        *o = if total > f32::NEG_INFINITY && l > f32::NEG_INFINITY { l - total } else { f32::NEG_INFINITY };
    }
}

pub fn probabilities(logprobs: &[f32], out: &mut [f32]) {
    for (o, &l) in out.iter_mut().zip(logprobs) {
        *o = l;
    }
    vector_ai::math::exp_all(out);
}

impl Scores {
    /// Masks what can't come next after `tokens`, then turns the scores into probabilities.
    pub fn process(&mut self, vocab: &Vocab, rules: &Rules, next: &[f32], tokens: &[TokenData], has_ts: bool, seek_delta: usize) {
        let n = vocab.n;
        self.logits.clear();
        self.logits.extend_from_slice(next);
        if rules.temperature > 0.0 {
            self.logits.iter_mut().for_each(|l| *l /= rules.temperature);
        }
        self.logprobs.resize(n, 0.0);
        self.probs.resize(n, 0.0);
        let logits = &mut self.logits;
        let beg = vocab.beg as usize;
        let eot = vocab.eot as usize;
        let none = f32::NEG_INFINITY;
        let initial = tokens.is_empty();

        if rules.suppress_blank && initial {
            logits[eot] = none;
            if let Some(space) = vocab.space {
                logits[space as usize] = none;
            }
        }
        logits[vocab.no_timestamps as usize] = none;
        if !rules.single_segment && rules.max_tokens > 0 && tokens.len() >= rules.max_tokens {
            logits[..eot].fill(none);
        }
        for id in [vocab.sot, vocab.nosp, vocab.solm, vocab.translate, vocab.transcribe, vocab.prev] {
            logits[id as usize] = none;
        }
        for lang in 0..vocab.languages {
            logits[vocab.language_token(lang) as usize] = none;
        }
        if rules.suppress_non_speech {
            for &id in &vocab.non_speech {
                logits[id as usize] = none;
            }
        }

        // Timestamps come in pairs, except right before the end of text.
        let last_ts = tokens.last().is_some_and(|t| t.id >= vocab.beg);
        let before_ts = tokens.len() < 2 || tokens[tokens.len() - 2].id >= vocab.beg;
        if last_ts {
            if before_ts {
                logits[beg..].fill(none);
            } else {
                logits[..eot].fill(none);
            }
        }
        if initial && rules.max_initial_ts > 0.0 {
            let precision = 30.0 / rules.audio_ctx as f32;
            let tid0 = (rules.max_initial_ts / precision).round() as usize;
            if beg + tid0 + 1 < n {
                logits[beg + tid0 + 1..].fill(none);
            }
        }
        // Timestamps never go back.
        if has_ts {
            let end = (beg + seek_delta / 2).min(n);
            logits[beg..end].fill(none);
        }

        log_probabilities(logits, &mut self.logprobs);

        // All the timestamps together outweighing every word means a timestamp is due.
        let times = &self.logprobs[beg..];
        let max = vector_ai::math::max(times);
        let sum = if max > none { vector_ai::math::exp_sum(times, max) } else { 0.0 };
        let timestamp = if sum > 0.0 { sum.ln() + max } else { none };
        if timestamp > vector_ai::math::max(&self.logprobs[..beg]) {
            self.logits[..beg].fill(none);
            self.logprobs[..beg].fill(none);
        }
        probabilities(&self.logprobs, &mut self.probs);
    }

    /// The most likely timestamp, its share of the timestamps and their total.
    fn timestamps(&self, vocab: &Vocab) -> (u32, f32, f32) {
        let beg = vocab.beg as usize;
        let (mut sum, mut best, mut id) = (0f64, 0f64, 0);
        for (i, &p) in self.probs.iter().enumerate().skip(beg) {
            sum += f64::from(p);
            if best < f64::from(p) {
                best = f64::from(p);
                id = i as u32;
            }
        }
        (id, (best / (sum + 1e-10)) as f32, sum as f32)
    }

    fn token(&self, vocab: &Vocab, id: usize, ts: (u32, f32, f32)) -> TokenData {
        let mut t = TokenData::new(id as u32);
        (t.tid, t.pt, t.ptsum) = ts;
        t.p = self.probs[id];
        t.plog = self.logprobs[id];
        if t.id >= vocab.beg {
            t.tid = t.id;
            t.pt = t.p;
        }
        t
    }

    /// The likeliest token, or one drawn by probability when `rng` is given.
    pub fn pick(&self, vocab: &Vocab, rng: Option<&mut Rng>) -> TokenData {
        let ts = self.timestamps(vocab);
        let id = match rng {
            Some(rng) => rng.pick(&self.probs),
            None => {
                let mut best = 0;
                for (i, &p) in self.probs.iter().enumerate() {
                    if p > self.probs[best] {
                        best = i;
                    }
                }
                best
            }
        };
        self.token(vocab, id, ts)
    }

    /// `k` tokens drawn by probability, repeats and all: how whisper.cpp widens a beam.
    pub fn draw(&self, vocab: &Vocab, k: usize, rng: &mut Rng) -> impl Iterator<Item = TokenData> {
        let ts = self.timestamps(vocab);
        (0..k).map(move |_| self.token(vocab, rng.pick(&self.probs), ts))
    }
}
