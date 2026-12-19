//! Hy's own thread, apart from the Firefox worker so an instant translation never waits behind a
//! slow one. Newest first: the message just tapped matters more than one scrolled past.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use super::{Device, Hy};
use crate::text;

/// Jobs past this, oldest first, are turned away rather than left to finish minutes later.
const QUEUE: usize = 24;
/// The model is 1.3 GB in memory: dropped sooner than the Firefox ones.
const IDLE: Duration = Duration::from_secs(90);

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub path: PathBuf,
    pub device: Device,
}

pub type Done = Box<dyn FnOnce(Result<String, String>) + Send>;

struct Job {
    from: String,
    to: String,
    text: String,
    done: Done,
}

#[derive(Default)]
struct State {
    config: Option<Config>,
    jobs: VecDeque<Job>,
    started: bool,
    /// Off for good: the app is quitting.
    closed: bool,
}

#[derive(Clone, Default)]
pub struct Service {
    shared: Arc<(Mutex<State>, Condvar)>,
}

impl Service {
    /// Turns Hy on with a model, or off; queued work is turned away when it goes off.
    pub fn configure(&self, config: Option<Config>) {
        let (m, cv) = &*self.shared;
        let mut s = m.lock().unwrap_or_else(|e| e.into_inner());
        if s.config == config || (s.closed && config.is_some()) {
            return;
        }
        let dropped: Vec<Job> = if config.is_none() { s.jobs.drain(..).collect() } else { Vec::new() };
        s.config = config;
        if s.config.is_some() && !s.started {
            s.started = true;
            let shared = self.shared.clone();
            std::thread::Builder::new().name("translate-hy".into()).spawn(move || run(shared)).expect("the Hy thread starts");
        }
        cv.notify_one();
        drop(s);
        for j in dropped {
            (j.done)(Err("off".into()));
        }
    }

    /// Off for the rest of the process; the thread drops its model once its job stops.
    pub fn close(&self) {
        self.shared.0.lock().unwrap_or_else(|e| e.into_inner()).closed = true;
        self.configure(None);
    }

    pub fn active(&self) -> bool {
        self.shared.0.lock().unwrap_or_else(|e| e.into_inner()).config.is_some()
    }

    pub fn submit(&self, from: String, to: String, text: String, done: Done) {
        let (m, cv) = &*self.shared;
        let mut s = m.lock().unwrap_or_else(|e| e.into_inner());
        if s.config.is_none() {
            drop(s);
            return done(Err("off".into()));
        }
        s.jobs.push_back(Job { from, to, text, done });
        let over = s.jobs.len().saturating_sub(QUEUE);
        let late: Vec<Job> = s.jobs.drain(..over).collect();
        cv.notify_one();
        drop(s);
        for j in late {
            (j.done)(Err("busy".into()));
        }
    }
}

fn run(shared: Arc<(Mutex<State>, Condvar)>) {
    let (m, cv) = &*shared;
    let mut loaded: Option<(Config, Hy)> = None;
    loop {
        let (job, config) = {
            let mut s = m.lock().unwrap_or_else(|e| e.into_inner());
            loop {
                if loaded.as_ref().is_some_and(|(c, _)| s.config.as_ref() != Some(c)) {
                    loaded = None;
                }
                if let Some(j) = s.jobs.pop_back() {
                    break (j, s.config.clone());
                }
                let (g, t) = cv.wait_timeout(s, crate::idle_after(IDLE)).unwrap_or_else(|e| e.into_inner());
                s = g;
                if t.timed_out() && s.jobs.is_empty() {
                    loaded = None;
                }
            }
        };
        let Some(config) = config else {
            (job.done)(Err("off".into()));
            continue;
        };
        if loaded.is_none() {
            match Hy::load(&config.path, config.device) {
                Ok(h) => loaded = Some((config, h)),
                Err(e) => {
                    (job.done)(Err(e));
                    continue;
                }
            }
        }
        let hy = &mut loaded.as_mut().unwrap().1;
        let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| translate(hy, &job.from, &job.to, &job.text)))
            .unwrap_or_else(|_| Err("the translation engine stopped".into()));
        if out.is_err() {
            loaded = None;
        }
        (job.done)(out);
    }
}

/// A one-line message in one pass, so a sentence around a link or mention keeps its sense; if the
/// model altered anything that must pass through, each prose piece alone instead. Lines always go
/// one by one: the model joins them, and a transcript's lines are its sentences' timings.
pub fn translate(hy: &mut Hy, from: &str, to: &str, text: &str) -> Result<String, String> {
    let squeezed = crate::squeeze(text);
    let out = whole_or_pieces(|body| Ok(hy.translate(from, to, body)?.0), &squeezed)?;
    Ok(crate::drop_new_emoji(text, &out))
}

fn whole_or_pieces(mut model: impl FnMut(&str) -> Result<String, String>, text: &str) -> Result<String, String> {
    let pieces = text::split(text);
    if !pieces.iter().any(|p| matches!(p, text::Piece::Prose(s) if s.chars().any(char::is_alphanumeric))) {
        return Ok(text.to_string());
    }
    if !text.trim().contains('\n') {
        let keeps: Vec<&str> = pieces.iter().filter_map(|p| match p {
            text::Piece::Keep(s) if !s.trim().is_empty() => Some(s.trim()),
            _ => None,
        }).collect();
        let whole = around(text, &mut model)?;
        if keeps.iter().all(|k| whole.contains(k)) {
            return Ok(whole);
        }
    }
    let mut out = String::with_capacity(text.len() + text.len() / 4);
    for p in pieces {
        match p {
            text::Piece::Keep(s) => out.push_str(s),
            text::Piece::Prose(s) if !s.chars().any(char::is_alphanumeric) => out.push_str(s),
            text::Piece::Prose(s) => out.push_str(&around(s, &mut model)?),
        }
    }
    Ok(out)
}

/// `f` of `s` trimmed, with its leading and trailing space put back: the model trims its answer.
/// A line comes back one line.
fn around(s: &str, f: impl FnOnce(&str) -> Result<String, String>) -> Result<String, String> {
    let lead = &s[..s.len() - s.trim_start().len()];
    let trail = &s[s.trim_end().len()..];
    let out = f(s.trim())?;
    let out = if out.contains(['\n', '\r']) { out.split_whitespace().collect::<Vec<_>>().join(" ") } else { out };
    Ok(format!("{lead}{out}{trail}"))
}

#[cfg(test)]
mod tests {
    use super::whole_or_pieces;

    /// Stands in for a model that runs sentences together across line breaks.
    fn joins_lines(body: &str) -> Result<String, String> {
        Ok(format!("[{}]", body.split_whitespace().collect::<Vec<_>>().join(" ")))
    }

    #[test]
    fn a_line_per_line_comes_back() {
        let src = "Então, vou falar aqui.\nDeixa eu só ler o que você mandou.\nSeu sonho foi muito fofo.";
        let out = whole_or_pieces(joins_lines, src).unwrap();
        assert_eq!(out.lines().count(), 3, "{out}");
        assert_eq!(out.lines().next(), Some("[Então, vou falar aqui.]"));
    }

    #[test]
    fn a_line_split_by_the_model_stays_one() {
        let out = whole_or_pieces(|b| Ok(b.replace(". ", ".\n")), "Primeiro. Depois.\nE então.").unwrap();
        assert_eq!(out, "Primeiro. Depois.\nE então.");
    }

    #[test]
    fn one_line_goes_whole() {
        let mut calls = 0;
        let out = whole_or_pieces(|b| { calls += 1; joins_lines(b) }, "olha isso https://example.com agora").unwrap();
        assert_eq!(calls, 1);
        assert!(out.contains("https://example.com"), "{out}");
    }
}
