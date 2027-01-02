//! When each token was said: estimated from the timestamps and the loudness, and, given a model's
//! alignment heads, by warping its cross-attention onto the audio.

use crate::full::{Segment, State};
use crate::mel::SAMPLE_RATE;
use crate::sample::TokenData;
use crate::vocab::Vocab;
use crate::Error;

/// Timestamp probabilities below this say nothing.
const THOLD: f32 = 0.01;
/// Samples averaged each side of one for its loudness.
const HALF_WINDOW: usize = 32;

/// How long a piece of text takes to say, relative to one letter.
fn voice_length(text: &[u8]) -> f32 {
    let mut total = 0.0;
    let mut i = 0;
    while i < text.len() {
        let c = text[i];
        let len = match c {
            0xC0..=0xDF => 2,
            0xE0..=0xEF => 3,
            0xF0..=0xF7 => 4,
            _ => 1,
        };
        let whole = text.get(i + 1..i + len).filter(|rest| len > 1 && rest.iter().all(|&b| b & 0xC0 == 0x80));
        let (cp, step) = match whole {
            Some(rest) => (rest.iter().fold(u32::from(c) & (0x7F >> len), |cp, &b| cp << 6 | u32::from(b & 0x3F)), len),
            None => (u32::from(c), 1),
        };
        i += step;
        total += match cp {
            0x20 | 0x3000 => 0.01,
            0x2C | 0xFF0C | 0x3001 | 0xFF1B | 0xFF1A => 2.0,
            0x2E | 0x21 | 0x3F | 0x3002 | 0xFF0E | 0xFF01 | 0xFF1F | 0x2026 => 3.0,
            0x30..=0x39 | 0xFF10..=0xFF19 => 3.0,
            _ => 1.0,
        };
    }
    total
}

/// What estimating times carries from segment to segment of one recording.
pub struct Clock {
    energy: Vec<f32>,
    beg: i64,
    last: i64,
    last_id: u32,
}

impl Clock {
    pub fn new(samples: &[f32]) -> Clock {
        let n = samples.len();
        let energy = (0..n)
            .map(|i| {
                let window = &samples[i.saturating_sub(HALF_WINDOW)..(i + HALF_WINDOW + 1).min(n)];
                window.iter().fold(0f32, |sum, s| sum + s.abs()) / (2 * HALF_WINDOW + 1) as f32
            })
            .collect();
        Clock { energy, beg: 0, last: 0, last_id: 0 }
    }

    /// Sets each token's `t0` and `t1`.
    pub fn time(&mut self, segment: &mut Segment, vocab: &Vocab) {
        let (start, end) = (segment.start, segment.end);
        let tokens = &mut segment.tokens;
        let n = tokens.len();
        let samples = self.energy.len();
        if samples == 0 || n == 0 {
            return;
        }
        if n == 1 {
            (tokens[0].t0, tokens[0].t1) = (start, end);
            return;
        }

        // The timestamps the model was fairly sure of.
        for j in 0..n {
            if j == 0 {
                if tokens[0].id == vocab.beg {
                    (tokens[0].t0, tokens[0].t1, tokens[1].t0) = (start, start, start);
                    (self.beg, self.last, self.last_id) = (start, start, vocab.beg);
                } else {
                    tokens[0].t0 = self.last;
                }
            }
            let token = &mut tokens[j];
            let tt = self.beg + 2 * (i64::from(token.tid) - i64::from(vocab.beg));
            token.vlen = voice_length(vocab.bytes(token.id));
            if token.pt > THOLD && token.ptsum > THOLD && token.tid > self.last_id && tt <= end {
                self.last_id = token.tid;
                token.t0 = tt;
                if j > 0 {
                    tokens[j - 1].t1 = tt;
                }
            }
        }
        tokens[n - 2].t1 = end;
        (tokens[n - 1].t0, tokens[n - 1].t1) = (end, end);
        self.last = end;

        // Runs without a time share theirs out by how long each takes to say.
        let (mut p0, mut p1) = (0, 0);
        loop {
            while p1 < n && tokens[p1].t1 < 0 {
                p1 += 1;
            }
            p1 = p1.min(n - 1);
            if p1 > p0 {
                let total: f64 = tokens[p0..=p1].iter().map(|t| f64::from(t.vlen)).sum();
                let span = (tokens[p1].t1 - tokens[p0].t0) as f64;
                for j in p0 + 1..=p1 {
                    let ct = (tokens[j - 1].t0 as f64 + span * f64::from(tokens[j - 1].vlen) / total) as i64;
                    (tokens[j - 1].t1, tokens[j].t0) = (ct, ct);
                }
            }
            p1 += 1;
            p0 = p1;
            if p1 >= n {
                break;
            }
        }

        for j in 0..n - 1 {
            if tokens[j].t1 < 0 {
                tokens[j + 1].t0 = tokens[j].t1;
            }
            if j > 0 && tokens[j - 1].t1 > tokens[j].t0 {
                tokens[j].t0 = tokens[j - 1].t1;
                tokens[j].t1 = tokens[j].t0.max(tokens[j].t1);
            }
        }

        // Stretch or shrink each word to where the sound is.
        let hw = SAMPLE_RATE as i64 / 8;
        let last = samples as i64 - 1;
        let sample = |t: i64| ((t - start) * SAMPLE_RATE as i64 / 100).min(last).max(0);
        let time = |k: i64| 100 * k / SAMPLE_RATE as i64 + start;
        for j in 0..n {
            if tokens[j].id >= vocab.eot {
                continue;
            }
            let (mut s0, s1) = (sample(tokens[j].t0), sample(tokens[j].t1));
            let from = (s0 - hw).max(0);
            let to = (s1 + hw).min(samples as i64);
            let sum = (from..to).fold(0f32, |sum, k| sum + self.energy[k as usize]);
            let thold = (0.5 * f64::from(sum) / (to - from) as f64) as f32;
            let loud = |k: i64| self.energy[k as usize] > thold;
            let quiet = |k: i64| self.energy[k as usize] < thold;

            let mut k = s0;
            if loud(k) && j > 0 {
                while k > 0 && loud(k) {
                    k -= 1;
                }
                tokens[j].t0 = time(k);
                if tokens[j].t0 < tokens[j - 1].t1 {
                    tokens[j].t0 = tokens[j - 1].t1;
                } else {
                    s0 = k;
                }
            } else {
                while quiet(k) && k < s1 {
                    k += 1;
                }
                s0 = k;
                tokens[j].t0 = time(k);
            }

            let mut k = s1;
            if loud(k) {
                while k < last && loud(k) {
                    k += 1;
                }
                tokens[j].t1 = time(k);
                if j < n - 1 && tokens[j].t1 > tokens[j + 1].t0 {
                    tokens[j].t1 = tokens[j + 1].t0;
                }
            } else {
                while quiet(k) && k > s0 {
                    k -= 1;
                }
                tokens[j].t1 = time(k);
            }
        }
    }
}

/// Cuts the last segment wherever it passes `max_len` characters.
pub fn wrap(segments: &mut Vec<Segment>, vocab: &Vocab, max_len: usize, on_word: bool) {
    loop {
        let segment = segments.last_mut().expect("something to wrap");
        let mut length = 0;
        let mut bytes = Vec::new();
        let mut cut = None;
        for (i, token) in segment.tokens.iter().enumerate() {
            if token.id >= vocab.eot {
                continue;
            }
            let text = vocab.bytes(token.id);
            let chars = text.iter().filter(|&&b| b & 0xC0 != 0x80).count();
            if length + chars > max_len && i > 0 && (!on_word || text.first() == Some(&b' ')) {
                cut = Some(i);
                break;
            }
            length += chars;
            bytes.extend_from_slice(text);
        }
        segment.bytes = bytes;
        let Some(i) = cut else { return };
        let tokens = segment.tokens.split_off(i);
        let at = tokens[0].t0;
        let rest = Segment { start: at, end: segment.end, bytes: Vec::new(), tokens, no_speech: segment.no_speech };
        segment.end = at;
        segments.push(rest);
    }
}

/// Frames each side of the median filter.
const MEDIAN: usize = 3;

/// Sets `t_dtw` on the text tokens of `segments`, the window at `seek` of `frames` 10 ms frames.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn align(
    state: &mut State,
    vocab: &Vocab,
    heads: crate::heads::Heads,
    language: Option<u32>,
    segments: &mut [Segment],
    seek: i64,
    frames: usize,
    stop: &dyn Fn() -> bool,
) -> Result<(), Error> {
    let m = (frames / 2).min(state.frames());
    // Too short to filter; these tokens keep the decoder's own times.
    if m <= 2 * MEDIAN + 1 {
        return Ok(());
    }
    let mut ids = vec![vocab.sot];
    ids.extend(language);
    let lead = ids.len();
    ids.push(vocab.no_timestamps);
    ids.extend(segments.iter().flat_map(|s| &s.tokens).filter(|t| t.id < vocab.eot).map(|t| t.id));
    ids.push(vocab.eot);

    state.clear_cache();
    state.prompt(&ids, None, Some(heads), stop).await?;
    let recorded = state.alignment();
    let width = state.frames();
    let n = ids.len();
    if recorded.is_empty() {
        return Err(Error::Input("the model lacks these alignment heads"));
    }

    // Each frame standardised over the tokens, smoothed over frames, averaged over heads.
    let rows = n - lead - 1;
    let mut cost = vec![0f32; rows * m];
    let mut normed = vec![0f32; n * m];
    for head in &recorded {
        for f in 0..m {
            let mean = (0..n).map(|t| f64::from(head[t * width + f])).sum::<f64>() as f32 / n as f32;
            let variance = (0..n).map(|t| (head[t * width + f] - mean).powi(2)).map(f64::from).sum::<f64>() as f32 / n as f32;
            let scale = 1.0 / (variance + 1e-9).sqrt();
            for t in 0..n {
                normed[t * m + f] = (head[t * width + f] - mean) * scale;
            }
        }
        for (r, row) in cost.chunks_exact_mut(m).enumerate() {
            let source = &normed[(lead + r) * m..][..m];
            for (f, slot) in row.iter_mut().enumerate() {
                let mut window: [f32; 2 * MEDIAN + 1] = std::array::from_fn(|k| {
                    let at = (f + k).abs_diff(MEDIAN);
                    source[if at >= m { 2 * (m - 1) - at } else { at }]
                });
                window.sort_unstable_by(f32::total_cmp);
                *slot += window[MEDIAN];
            }
        }
    }
    let count = recorded.len() as f32;
    cost.iter_mut().for_each(|c| *c = -(*c / count));

    let path = warp(&cost, rows, m);
    place(segments, vocab, &path, rows - 1, seek);
    Ok(())
}

/// The cheapest monotonic path through `cost[rows][frames]`, as `(row, frame)` from the start.
fn warp(cost: &[f32], rows: usize, frames: usize) -> Vec<(usize, usize)> {
    let width = frames + 1;
    let mut total = vec![f32::INFINITY; (rows + 1) * width];
    let mut step = vec![2u8; (rows + 1) * width];
    total[0] = 0.0;
    for j in 1..=frames {
        for i in 1..=rows {
            let diagonal = total[(i - 1) * width + j - 1];
            let up = total[(i - 1) * width + j];
            let left = total[i * width + j - 1];
            let (best, how) = if diagonal < up && diagonal < left {
                (diagonal, 0)
            } else if up < diagonal && up < left {
                (up, 1)
            } else {
                (left, 2)
            };
            total[i * width + j] = cost[(i - 1) * frames + j - 1] + best;
            step[i * width + j] = how;
        }
    }
    let (mut i, mut j) = (rows, frames);
    let mut path = Vec::with_capacity(rows + frames);
    while i > 0 && j > 0 {
        path.push((i - 1, j - 1));
        match step[i * width + j] {
            0 => (i, j) = (i - 1, j - 1),
            1 => i -= 1,
            _ => j -= 1,
        }
    }
    path.reverse();
    path
}

/// Gives each text token the frame where the path reaches its row.
fn place(segments: &mut [Segment], vocab: &Vocab, path: &[(usize, usize)], texts: usize, seek: i64) {
    /// The path starts at the first frame whatever silence comes before the first word.
    const FIRST_TOKEN_MAX: i64 = 16;
    let mut tokens = segments.iter_mut().flat_map(|s| &mut s.tokens).filter(|t| t.id < vocab.eot);
    let mut first: Option<&mut TokenData> = None;
    let mut last = None;
    for &(row, frame) in path {
        if last == Some(row) || row >= texts {
            continue;
        }
        last = Some(row);
        let at = 2 * frame as i64 + seek;
        let Some(token) = tokens.next() else { break };
        token.t_dtw = at;
        if row == 0 {
            first = Some(token);
        } else if row == 1 {
            if let Some(first) = &mut first {
                first.t_dtw = first.t_dtw.max(at - FIRST_TOKEN_MAX);
            }
        }
    }
}
