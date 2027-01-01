//! Transcription of a whole recording: 30 s windows, each decoded with fallbacks and cut into
//! segments by the timestamps the model writes.

use std::sync::Arc;

use crate::net::{Net, Token};
use crate::mel::{self, Mel};
use crate::model::Meta;
use crate::sample::{Rng, Rules, Scores, TokenData, log_probabilities};
use crate::timing::{self, Clock};
use crate::vocab::{LANGUAGES, language_id};
use crate::Error;

/// A window's length in frames of 10 ms.
const WINDOW: i64 = 3000;
/// Under this much audio left, in frames, nothing more is decoded.
const LEAST: i64 = 10;
const MAX_DECODERS: usize = 8;

#[derive(Clone, Copy)]
pub enum Strategy {
    /// The likeliest token each step; `best_of` tries once a temperature fallback samples.
    Greedy { best_of: usize },
    Beam { size: usize },
}

#[derive(Clone)]
pub struct Params<'a> {
    pub threads: usize,
    /// A language code, or `None` to detect it.
    pub language: Option<&'a str>,
    /// Into English.
    pub translate: bool,
    pub strategy: Strategy,
    /// Forget what earlier calls on this state heard.
    pub no_context: bool,
    pub single_segment: bool,
    pub no_timestamps: bool,
    /// Estimate each token's start and end.
    pub token_timestamps: bool,
    /// Longest segment in characters, with `token_timestamps`; 0 is unlimited.
    pub max_len: usize,
    pub split_on_word: bool,
    /// Most tokens in a segment; 0 is unlimited.
    pub max_tokens: usize,
    /// Frames of 20 ms to encode, for models tuned to short audio; 0 is all 1500.
    pub audio_ctx: usize,
    pub suppress_blank: bool,
    pub suppress_non_speech: bool,
    pub temperature: f32,
    /// Added after a poor result; 0 never retries.
    pub temperature_inc: f32,
    pub max_initial_ts: f32,
    pub entropy_thold: f32,
    pub logprob_thold: f32,
    pub no_speech_thold: f32,
    /// Time each token by these attention heads ([`crate::heads`]) as well.
    pub align: Option<crate::heads::Heads>,
    /// Asked now and then; `true` abandons the call.
    pub stop: Option<&'a (dyn Fn() -> bool + Sync)>,
}

impl Default for Params<'_> {
    fn default() -> Self {
        Params {
            threads: std::thread::available_parallelism().map_or(1, |n| n.get()).min(4),
            language: None,
            translate: false,
            strategy: Strategy::Greedy { best_of: 1 },
            no_context: true,
            single_segment: false,
            no_timestamps: false,
            token_timestamps: false,
            max_len: 0,
            split_on_word: false,
            max_tokens: 0,
            audio_ctx: 0,
            suppress_blank: true,
            suppress_non_speech: false,
            temperature: 0.0,
            temperature_inc: 0.2,
            max_initial_ts: 1.0,
            entropy_thold: 2.4,
            logprob_thold: -1.0,
            no_speech_thold: 0.6,
            align: None,
            stop: None,
        }
    }
}

/// A stretch of speech. Times are in centiseconds from the start of the recording.
#[derive(Clone)]
pub struct Segment {
    pub start: i64,
    pub end: i64,
    /// UTF-8, except where a cut fell inside a character.
    pub bytes: Vec<u8>,
    pub tokens: Vec<TokenData>,
    pub no_speech: f32,
}

impl Segment {
    pub fn text(&self) -> std::borrow::Cow<'_, str> {
        String::from_utf8_lossy(&self.bytes)
    }
}

#[derive(Default)]
pub struct Transcript {
    pub segments: Vec<Segment>,
    /// The spoken language's code, empty when the audio was too short to tell.
    pub language: &'static str,
    /// Probability that the last window held no speech.
    pub no_speech: f32,
}

#[derive(Default)]
struct Decoder {
    scores: Scores,
    sequence: Sequence,
    seek_delta: i64,
    has_ts: bool,
    failed: bool,
    completed: bool,
}

#[derive(Clone)]
struct Sequence {
    tokens: Vec<TokenData>,
    result_len: usize,
    sum_logprobs_all: f64,
    avg_logprobs: f32,
    entropy: f32,
    score: f32,
}

impl Default for Sequence {
    fn default() -> Sequence {
        Sequence {
            tokens: Vec::new(),
            result_len: 0,
            sum_logprobs_all: 0.0,
            avg_logprobs: f32::NEG_INFINITY,
            entropy: 0.0,
            score: f32::NEG_INFINITY,
        }
    }
}

impl Sequence {
    /// Mean log probability as its score, and the spread of its last 32 tokens.
    fn rank(&mut self) {
        if self.result_len == 0 {
            return;
        }
        let tokens = &self.tokens[..self.result_len];
        let sum: f64 = tokens.iter().map(|t| f64::from(t.plog)).sum();
        self.avg_logprobs = (sum / self.result_len as f64) as f32;
        self.score = self.avg_logprobs;
        let mut last: Vec<u32> = tokens[tokens.len().saturating_sub(32)..].iter().map(|t| t.id).collect();
        last.sort_unstable();
        let mut entropy = 0f64;
        for run in last.chunk_by(|a, b| a == b) {
            let p = run.len() as f64 / last.len() as f64;
            entropy -= p * p.ln();
        }
        self.entropy = entropy as f32;
    }

    fn same_tokens(&self, other: &Sequence) -> bool {
        self.tokens.len() == other.tokens.len() && self.tokens.iter().zip(&other.tokens).all(|(a, b)| a.id == b.id)
    }
}

struct Candidate {
    from: usize,
    seek_delta: i64,
    has_ts: bool,
    sequence: Sequence,
}

/// A model with the buffers of one transcription at a time. Reusing it on the same samples skips
/// the spectrogram and the encoder, so a retry mostly decodes again.
pub struct State {
    meta: Arc<Meta>,
    net: Net,
    samples: Vec<f32>,
    mel: Option<Mel>,
    /// The window and width the network holds encoded.
    encoded: Option<(i64, usize)>,
    /// Tokens of earlier windows, given to the next as context.
    past: Vec<u32>,
    logits: Vec<f32>,
}

impl State {
    pub(crate) fn new(meta: Arc<Meta>, net: Net) -> State {
        State { net, meta, samples: Vec::new(), mel: None, encoded: None, past: Vec::new(), logits: Vec::new() }
    }

    async fn encode(&mut self, seek: i64, n_ctx: usize, stop: &dyn Fn() -> bool) -> Result<(), Error> {
        if self.encoded == Some((seek, n_ctx)) {
            return if stop() { Err(Error::Aborted) } else { Ok(()) };
        }
        self.encoded = None;
        let mel = self.mel.as_ref().expect("made before encoding");
        let mut input = vec![0.0; mel.n_mel * 2 * n_ctx];
        let from = (seek as usize).min(mel.frames);
        let to = (seek as usize + 2 * n_ctx).min(mel.frames);
        for (band, row) in input.chunks_exact_mut(2 * n_ctx).enumerate() {
            row[..to - from].copy_from_slice(&mel.data[band * mel.frames..][from..to]);
        }
        self.net.encode(&input, n_ctx, stop).await?;
        self.encoded = Some((seek, n_ctx));
        Ok(())
    }

    /// Runs `ids` as one sequence from the start, keeping the scores after `also` and the last.
    pub(crate) async fn prompt(
        &mut self,
        ids: &[u32],
        also: Option<usize>,
        align: Option<&[(usize, usize)]>,
        stop: &dyn Fn() -> bool,
    ) -> Result<(), Error> {
        let batch: Vec<Token> = (ids.iter().enumerate())
            .map(|(i, &id)| Token { id, pos: i as u32, seq: 0, output: i + 1 == ids.len() || also == Some(i) })
            .collect();
        self.net.decode(&batch, &mut self.logits, align, stop).await
    }

    pub(crate) fn clear_cache(&mut self) {
        self.net.reset_cache(1);
    }

    pub(crate) fn alignment(&mut self) -> Vec<Vec<f32>> {
        self.net.take_alignment()
    }

    pub(crate) fn frames(&self) -> usize {
        self.net.frames()
    }

    async fn detect(&mut self, n_ctx: usize, stop: &dyn Fn() -> bool) -> Result<usize, Error> {
        self.encode(0, n_ctx, stop).await?;
        self.net.reset_cache(1);
        let sot = self.meta.vocab.sot;
        self.prompt(&[sot], None, None, stop).await?;
        let vocab = &self.meta.vocab;
        let mut best = 0;
        for lang in 1..vocab.languages {
            if self.logits[vocab.language_token(lang) as usize] > self.logits[vocab.language_token(best) as usize] {
                best = lang;
            }
        }
        Ok(best)
    }

    /// Transcribes 16 kHz mono `samples`, blocking until done.
    #[cfg(not(target_family = "wasm"))]
    pub fn transcribe(&mut self, params: &Params, samples: &[f32]) -> Result<Transcript, Error> {
        crate::block_on(self.transcribe_async(params, samples))
    }

    /// Transcribes 16 kHz mono `samples`, yielding while a graphics card works.
    pub async fn transcribe_async(&mut self, params: &Params<'_>, samples: &[f32]) -> Result<Transcript, Error> {
        let meta = self.meta.clone();
        let (vocab, hp) = (&meta.vocab, meta.hparams);
        let stop = || params.stop.is_some_and(|f| f());
        if params.audio_ctx > hp.n_audio_ctx {
            return Err(Error::Input("audio_ctx is wider than the model hears"));
        }
        let n_ctx = if params.audio_ctx > 0 { params.audio_ctx } else { hp.n_audio_ctx };
        let mut out = Transcript::default();
        if samples.is_empty() {
            return Ok(out);
        }
        let threads = params.threads.max(1);
        self.net.set_threads(threads);
        if self.mel.is_none() || self.samples != samples {
            self.encoded = None;
            self.mel = Some(mel::spectrogram(samples, &meta.filters, threads));
            self.samples.clear();
            self.samples.extend_from_slice(samples);
        }
        let seek_end = self.mel.as_ref().map_or(0, |m| m.audio_frames) as i64;
        if seek_end == 0 {
            return Ok(out);
        }

        let language = if !vocab.multilingual {
            0
        } else {
            match params.language.filter(|&l| !l.is_empty() && l != "auto") {
                Some(code) => language_id(code).filter(|&l| l < vocab.languages).ok_or(Error::Input("unknown language"))?,
                None => self.detect(n_ctx, &stop).await?,
            }
        };
        out.language = LANGUAGES[language];
        let mut clock = params.token_timestamps.then(|| Clock::new(samples));
        if seek_end < LEAST {
            return Ok(out);
        }

        let mut temperatures = vec![params.temperature];
        if params.temperature_inc > 0.0 {
            let mut t = params.temperature + params.temperature_inc;
            while t < 1.0 + 1e-6 {
                temperatures.push(t);
                t += params.temperature_inc;
            }
        }
        let (best_of, beam) = match params.strategy {
            Strategy::Greedy { best_of } => (best_of.clamp(1, MAX_DECODERS), None),
            Strategy::Beam { size } => (1, Some(size.clamp(1, MAX_DECODERS))),
        };
        let mut decoders: Vec<Decoder> = Vec::new();
        decoders.resize_with(beam.unwrap_or(best_of).max(best_of), Decoder::default);
        let mut rngs: Vec<Rng> = (0..decoders.len() as u32).map(Rng::new).collect();

        if params.no_context {
            self.past.clear();
        }
        let max_past = hp.n_text_ctx / 2;
        let mut start = vec![vocab.sot];
        if vocab.multilingual {
            start.push(vocab.language_token(language));
            start.push(if params.translate { vocab.translate } else { vocab.transcribe });
        }
        if params.no_timestamps {
            start.push(vocab.no_timestamps);
        }

        let mut seek = 0i64;
        while seek + LEAST < seek_end {
            self.encode(seek, n_ctx, &stop).await?;
            // Context confuses the decoder on a short tail, which then repeats or invents.
            if seek > 0 && seek + 500 >= seek_end {
                self.past.clear();
            }

            let mut best = 0;
            let mut prompt = Vec::new();
            let mut no_speech = 0.0;
            let mut logprobs = vec![0.0; vocab.n];
            for (it, &temperature) in temperatures.iter().enumerate() {
                // A beam at zero temperature, independent tries above it.
                let n = match beam {
                    Some(size) if temperature <= 0.0 => size,
                    Some(_) => best_of,
                    None if temperature > 0.0 => best_of,
                    None => 1,
                };
                for d in &mut decoders[..n] {
                    d.sequence = Sequence::default();
                    d.seek_delta = WINDOW;
                    (d.failed, d.completed, d.has_ts) = (false, false, false);
                }

                prompt.clear();
                if temperature < 0.5 && !self.past.is_empty() {
                    prompt.push(vocab.prev);
                    let take = (max_past - 1).min(self.past.len());
                    prompt.extend_from_slice(&self.past[self.past.len() - take..]);
                }
                prompt.extend_from_slice(&start);

                self.net.reset_cache(n);
                let sot = prompt.len() - start.len();
                self.prompt(&prompt, Some(sot), None, &stop).await?;
                // Silence is judged where OpenAI judges it, at the start of the transcript.
                if sot + 1 < prompt.len() {
                    log_probabilities(&self.logits[..vocab.n], &mut logprobs);
                    self.logits.drain(..vocab.n);
                } else {
                    log_probabilities(&self.logits, &mut logprobs);
                }
                no_speech = logprobs[vocab.nosp as usize].exp();

                let rules = Rules {
                    suppress_blank: params.suppress_blank,
                    suppress_non_speech: params.suppress_non_speech,
                    single_segment: params.single_segment,
                    max_tokens: params.max_tokens,
                    max_initial_ts: params.max_initial_ts,
                    audio_ctx: n_ctx,
                    temperature,
                };
                for (j, d) in decoders[..n].iter_mut().enumerate() {
                    d.scores.process(vocab, &rules, &self.logits, &[], false, 0);
                    if j > 0 {
                        self.net.cells().copy(0, j as u32);
                    }
                }

                let n_max = hp.n_text_ctx / 2 - 4;
                for i in 0..n_max {
                    let seek_left = seek_end - seek;
                    match beam {
                        None => {
                            for (d, rng) in decoders[..n].iter_mut().zip(&mut rngs) {
                                if d.completed || d.failed {
                                    continue;
                                }
                                let token = d.scores.pick(vocab, (temperature >= 1e-6).then_some(rng));
                                d.sequence.sum_logprobs_all += f64::from(token.plog);
                                d.sequence.tokens.push(token);
                            }
                        }
                        Some(size) => {
                            let mut candidates = Vec::with_capacity(n * size);
                            for (j, (d, rng)) in decoders[..n].iter().zip(&mut rngs).enumerate() {
                                if d.completed || d.failed {
                                    continue;
                                }
                                for token in d.scores.draw(vocab, size, rng) {
                                    let mut sequence = d.sequence.clone();
                                    sequence.sum_logprobs_all += f64::from(token.plog);
                                    sequence.tokens.push(token);
                                    candidates.push(Candidate { from: j, seek_delta: d.seek_delta, has_ts: d.has_ts, sequence });
                                }
                            }
                            candidates.sort_by(|a, b| {
                                b.sequence.sum_logprobs_all.total_cmp(&a.sequence.sum_logprobs_all).then(a.from.cmp(&b.from))
                            });
                            let mut next = 0;
                            let mut moved = Vec::with_capacity(n);
                            for (j, d) in decoders[..n].iter_mut().enumerate() {
                                if d.completed || d.failed || candidates.is_empty() {
                                    continue;
                                }
                                if next >= candidates.len() {
                                    next = 0;
                                }
                                let c = &candidates[next];
                                next += 1;
                                while i > 0 && next < candidates.len() && candidates[next].sequence.same_tokens(&c.sequence) {
                                    next += 1;
                                }
                                d.seek_delta = c.seek_delta;
                                d.has_ts = c.has_ts;
                                d.sequence = c.sequence.clone();
                                // Copies land on spare sequences first: a source may be overwritten.
                                self.net.cells().copy(c.from as u32, (MAX_DECODERS + j) as u32);
                                moved.push(j as u32);
                            }
                            for j in moved {
                                let spare = MAX_DECODERS as u32 + j;
                                self.net.cells().drop_sequence(j);
                                self.net.cells().copy(spare, j);
                                self.net.cells().drop_sequence(spare);
                            }
                        }
                    }

                    for d in decoders[..n].iter_mut() {
                        if d.completed || d.failed {
                            continue;
                        }
                        let Some(&token) = d.sequence.tokens.last() else {
                            d.failed = true;
                            continue;
                        };
                        if token.id > vocab.beg {
                            let delta = 2 * i64::from(token.id - vocab.beg);
                            if d.has_ts && d.seek_delta > delta && d.sequence.result_len < i {
                                d.failed = true;
                                continue;
                            }
                            d.seek_delta = delta;
                            d.sequence.result_len = i + 1;
                            d.has_ts = true;
                        }
                        let out_of_audio = seek + d.seek_delta + LEAST >= seek_end;
                        if token.id == vocab.eot || (params.max_tokens > 0 && i >= params.max_tokens) || (d.has_ts && out_of_audio) {
                            if d.sequence.result_len == 0 && !params.no_timestamps {
                                if d.seek_delta >= seek_left - LEAST {
                                    d.sequence.result_len = i + 1;
                                } else {
                                    d.failed = true;
                                    continue;
                                }
                            }
                            if params.single_segment || params.no_timestamps {
                                d.sequence.result_len = i + 1;
                                d.seek_delta = WINDOW;
                            }
                            d.completed = true;
                            continue;
                        }
                        // Out of room: most likely stuck repeating.
                        if i == n_max - 1 && (d.sequence.result_len == 0 || d.seek_delta < WINDOW / 2) {
                            d.failed = true;
                        }
                    }
                    if decoders[..n].iter().all(|d| d.completed || d.failed) {
                        break;
                    }

                    let pos = (prompt.len() + i) as u32;
                    let batch: Vec<Token> = decoders[..n]
                        .iter()
                        .enumerate()
                        .filter(|(_, d)| !d.completed && !d.failed)
                        .map(|(j, d)| Token { id: d.sequence.tokens.last().map_or(vocab.eot, |t| t.id), pos, seq: j as u32, output: true })
                        .collect();
                    self.net.decode(&batch, &mut self.logits, None, &stop).await?;
                    let live = decoders[..n].iter_mut().filter(|d| !d.completed && !d.failed);
                    for (d, logits) in live.zip(self.logits.chunks_exact(vocab.n)) {
                        d.scores.process(vocab, &rules, logits, &d.sequence.tokens, d.has_ts, d.seek_delta as usize);
                    }
                }

                let mut top = f32::NEG_INFINITY;
                for (j, d) in decoders[..n].iter_mut().enumerate() {
                    if d.failed {
                        continue;
                    }
                    d.sequence.tokens.truncate(d.sequence.result_len);
                    d.sequence.rank();
                    if d.sequence.result_len > 32 && d.sequence.entropy < params.entropy_thold {
                        d.failed = true;
                        continue;
                    }
                    if top < d.sequence.score {
                        top = d.sequence.score;
                        best = j;
                    }
                }

                let d = &decoders[best];
                let poor = d.failed || (d.sequence.avg_logprobs < params.logprob_thold && no_speech < params.no_speech_thold);
                if it + 1 == temperatures.len() || !poor {
                    break;
                }
            }

            let d = &decoders[best];
            let tokens = &d.sequence.tokens;
            let mut seek_delta = d.seek_delta;
            let result_len = d.sequence.result_len.min(tokens.len());
            let silent = no_speech > params.no_speech_thold && d.sequence.avg_logprobs < params.logprob_thold;
            out.no_speech = no_speech;

            self.past.clear();
            if prompt.first() == Some(&vocab.prev) {
                self.past.extend_from_slice(&prompt[1..prompt.len() - start.len()]);
            }
            if !silent {
                self.past.extend(tokens[..result_len].iter().map(|t| t.id));
            }

            let before = out.segments.len();
            if !tokens.is_empty() && !silent {
                let at = |tid: u32| seek + 2 * (i64::from(tid) - i64::from(vocab.beg));
                let mut emit = |segments: &mut Vec<Segment>, segment: Segment| {
                    segments.push(segment);
                    if let Some(clock) = &mut clock {
                        clock.time(segments.last_mut().expect("just pushed"), vocab);
                        if params.max_len > 0 {
                            timing::wrap(segments, vocab, params.max_len, params.split_on_word);
                        }
                    }
                };
                let (mut i, mut first) = (0, 0);
                let mut t0 = at(tokens[0].tid);
                let mut bytes = Vec::new();
                while i < tokens.len() {
                    if tokens[i].id < vocab.eot {
                        bytes.extend_from_slice(vocab.bytes(tokens[i].id));
                    }
                    if tokens[i].id > vocab.beg && !params.single_segment {
                        let t1 = at(tokens[i].tid);
                        if !bytes.is_empty() {
                            let text = std::mem::take(&mut bytes);
                            let segment = Segment { start: t0, end: t1, bytes: text, tokens: tokens[first..=i].to_vec(), no_speech };
                            emit(&mut out.segments, segment);
                        }
                        t0 = t1;
                        while i + 1 < tokens.len() && tokens[i + 1].id > vocab.beg {
                            i += 1;
                            t0 = at(tokens[i].tid);
                        }
                        first = i + 1;
                    }
                    i += 1;
                }
                if !bytes.is_empty() {
                    let segment = Segment { start: t0, end: seek + seek_delta, bytes, tokens: tokens[first..].to_vec(), no_speech };
                    emit(&mut out.segments, segment);
                }
            }

            // A lone closing timestamp means the rest of the window is silent.
            let capped = params.max_tokens > 0 && !params.single_segment && tokens.len() > params.max_tokens;
            let lone = matches!(tokens[..], [.., a, b] if a.id < vocab.beg && b.id > vocab.beg) && !capped;

            if let Some(heads) = params.align {
                let frames = WINDOW.min(seek_delta).min(seek_end - seek);
                if out.segments.len() > before {
                    let language = vocab.multilingual.then(|| vocab.language_token(language));
                    timing::align(self, vocab, heads, language, &mut out.segments[before..], seek, frames as usize, &stop).await?;
                }
            }

            if lone {
                seek_delta = (seek_end - seek).min(WINDOW);
            }
            // A window that moved nothing would be decoded for ever.
            if seek_delta <= 0 {
                seek_delta = WINDOW;
            }
            seek += seek_delta;
        }
        Ok(out)
    }
}
