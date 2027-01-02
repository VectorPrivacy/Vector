//! What keeps a runaway loop from filling a drive: a repeat counts instead of printing, a flood
//! is rationed, and the latest lines it pushed out are kept for the end.

use std::collections::VecDeque;
use std::hash::{Hash, Hasher};
use std::time::Duration;
use web_time::Instant;

/// Identical lines in a row that print before the rest are only counted.
const SHOWN_REPEATS: u32 = 3;
const NOTE_EVERY: Duration = Duration::from_secs(10);
const TAIL_BYTES: usize = 64 * 1024;

#[derive(Clone, Copy)]
pub struct Limits {
    /// Bytes that pass at once.
    pub burst: usize,
    /// Bytes a second once the burst is spent.
    pub rate: usize,
    /// Bytes that pass in the limiter's whole life.
    pub total: u64,
    /// A longer line is cut.
    pub line: usize,
}

pub struct Limiter {
    limits: Limits,
    tokens: f64,
    at: Instant,
    left: u64,
    prev: u64,
    seen: u32,
    repeats: u64,
    noted: Instant,
    dropped: u64,
    tail: VecDeque<Vec<u8>>,
    tail_bytes: usize,
}

/// A line's identity: a leading `[time level]` may differ in its digits alone.
fn key(line: &[u8]) -> u64 {
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    let head = match line.first() {
        Some(b'[') => line.iter().take(96).position(|&b| b == b']').map_or(0, |end| end + 1),
        _ => 0,
    };
    for b in line[..head].iter().filter(|b| !b.is_ascii_digit()) {
        b.hash(&mut hash);
    }
    line[head..].hash(&mut hash);
    hash.finish()
}

fn put(out: &mut Vec<u8>, line: &[u8]) {
    out.extend_from_slice(line);
    out.push(b'\n');
}

impl Limiter {
    pub fn new(limits: Limits, now: Instant) -> Self {
        Self {
            limits,
            tokens: limits.burst as f64,
            at: now,
            left: limits.total,
            prev: 0,
            seen: 0,
            repeats: 0,
            noted: now,
            dropped: 0,
            tail: VecDeque::new(),
            tail_bytes: 0,
        }
    }

    /// Appends to `out` what `line` (no newline) earns.
    pub fn push(&mut self, line: &[u8], now: Instant, out: &mut Vec<u8>) {
        let line = &line[..line.len().min(self.limits.line)];
        if self.repeated(line, now, out) {
            return;
        }
        let earned = now.saturating_duration_since(self.at).as_secs_f64() * self.limits.rate as f64;
        self.tokens = (self.tokens + earned).min(self.limits.burst as f64);
        self.at = now;
        let cost = line.len() + 1;
        if self.tokens < cost as f64 || self.left < cost as u64 {
            self.hold(line);
            return;
        }
        self.tokens -= cost as f64;
        self.left -= cost as u64;
        if self.dropped > 0 {
            put(out, format!("[log] {} lines dropped", self.dropped).as_bytes()); // i18n-exempt: log format
            self.dropped = 0;
        }
        put(out, line);
    }

    /// Appends `line` whatever the ration says, after what was held back: for a crash report.
    pub fn force(&mut self, line: &[u8], now: Instant, out: &mut Vec<u8>) {
        if self.repeated(line, now, out) {
            return;
        }
        self.release(out);
        put(out, &line[..line.len().min(self.limits.line)]);
    }

    /// Appends the repeat count and the lines held back, once the writer is done.
    pub fn finish(&mut self, out: &mut Vec<u8>) {
        self.note(out);
        self.release(out);
    }

    fn repeated(&mut self, line: &[u8], now: Instant, out: &mut Vec<u8>) -> bool {
        let key = key(line);
        if key != self.prev || self.seen == 0 {
            self.note(out);
            self.prev = key;
            self.seen = 1;
            self.noted = now;
            return false;
        }
        if self.seen < SHOWN_REPEATS {
            self.seen += 1;
            return false;
        }
        self.repeats += 1;
        if now.saturating_duration_since(self.noted) >= NOTE_EVERY {
            self.noted = now;
            self.note(out);
        }
        true
    }

    fn note(&mut self, out: &mut Vec<u8>) {
        if self.repeats == 0 {
            return;
        }
        let note = format!("[log] the line above repeated {} more times", self.repeats); // i18n-exempt: log format
        if self.left >= note.len() as u64 + 1 {
            self.left -= note.len() as u64 + 1;
            put(out, note.as_bytes());
            self.repeats = 0;
        }
    }

    fn hold(&mut self, line: &[u8]) {
        self.dropped += 1;
        // A full tail hands its oldest buffer to the newest line.
        let mut held = Vec::new();
        while self.tail_bytes + line.len() > TAIL_BYTES {
            let Some(old) = self.tail.pop_front() else { break };
            self.tail_bytes -= old.len();
            held = old;
        }
        held.clear();
        held.extend_from_slice(line);
        self.tail_bytes += held.len();
        self.tail.push_back(held);
    }

    fn release(&mut self, out: &mut Vec<u8>) {
        if self.tail.is_empty() {
            return;
        }
        if self.dropped > 0 {
            put(out, format!("[log] {} lines dropped", self.dropped).as_bytes()); // i18n-exempt: log format
        }
        put(out, b"[log] the last lines dropped:"); // i18n-exempt: log format
        for line in self.tail.drain(..) {
            put(out, &line);
        }
        self.dropped = 0;
        self.tail_bytes = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIMITS: Limits = Limits { burst: 4096, rate: 100, total: 16 * 1024, line: 200 };

    fn lines(out: &[u8]) -> Vec<&str> {
        std::str::from_utf8(out).unwrap().lines().collect()
    }

    #[test]
    fn a_line_in_a_loop_prints_thrice_then_counts() {
        let (start, mut out) = (Instant::now(), Vec::new());
        let mut limiter = Limiter::new(LIMITS, start);
        for i in 0..1_000_000u32 {
            // A new stamp each time, as a logger writes it.
            limiter.push(format!("[00:00:{:02} ERROR x] broken pipe", i % 60).as_bytes(), start, &mut out);
        }
        limiter.push(b"something else", start, &mut out);
        let got = lines(&out);
        assert_eq!(got.len(), 5);
        assert_eq!(got[3], "[log] the line above repeated 999997 more times");
        assert_eq!(got[4], "something else");
    }

    #[test]
    fn a_count_in_the_message_is_not_a_repeat() {
        let (start, mut out) = (Instant::now(), Vec::new());
        let mut limiter = Limiter::new(LIMITS, start);
        for i in 0..10 {
            limiter.push(format!("[mem] {i} MB held").as_bytes(), start, &mut out);
            limiter.push(format!("loaded {i} chats").as_bytes(), start, &mut out);
        }
        assert_eq!(lines(&out).len(), 20);
    }

    #[test]
    fn a_flood_stops_at_the_total_and_keeps_its_last_lines() {
        let start = Instant::now();
        let mut out = Vec::new();
        let mut limiter = Limiter::new(LIMITS, start);
        // A day of 1000 varying lines a second.
        for i in 0..86_400_000u64 / 100 {
            let now = start + Duration::from_millis(i * 100);
            limiter.push(format!("spin {i}").as_bytes(), now, &mut out);
        }
        assert!((out.len() as u64) <= LIMITS.total + 64);
        limiter.finish(&mut out);
        assert!(out.len() <= LIMITS.total as usize + TAIL_BYTES + TAIL_BYTES);
        assert_eq!(lines(&out).last(), Some(&"spin 863999"));
    }

    #[test]
    fn a_crash_report_passes_a_spent_ration() {
        let (start, mut out) = (Instant::now(), Vec::new());
        let mut limiter = Limiter::new(Limits { burst: 10, rate: 0, total: 10, line: 200 }, start);
        limiter.push(b"first long line", start, &mut out);
        assert!(out.is_empty());
        limiter.force(b"PANIC here", start, &mut out);
        assert_eq!(lines(&out), ["[log] 1 lines dropped", "[log] the last lines dropped:", "first long line", "PANIC here"]);
    }

    #[test]
    fn a_line_held_back_survives_a_shorter_one_getting_through() {
        let (start, mut out) = (Instant::now(), Vec::new());
        let mut limiter = Limiter::new(Limits { burst: 8, rate: 0, total: 8, line: 200 }, start);
        limiter.push(b"why it crashed", start, &mut out);
        limiter.push(b"bye", start, &mut out);
        limiter.finish(&mut out);
        assert_eq!(lines(&out), ["[log] 1 lines dropped", "bye", "[log] the last lines dropped:", "why it crashed"]);
    }

    #[test]
    fn a_long_line_is_cut() {
        let (start, mut out) = (Instant::now(), Vec::new());
        Limiter::new(LIMITS, start).push(&[b'a'; 5000], start, &mut out);
        assert_eq!(out.len(), LIMITS.line + 1);
    }
}
