//! Hy's own thread, apart from the Firefox worker so an instant translation never waits behind a
//! slow one. Newest first: the message just tapped matters more than one scrolled past.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use super::{Device, Hy, NO_ROOM, TOO_LONG, UNSUPPORTED, memory};
use crate::text;

/// Jobs past this, oldest first, are turned away rather than left to finish minutes later.
// Above what one scan of a chat submits, or its newest lines are the ones turned away.
const QUEUE: usize = 128;
/// The model is 1.3 GB in memory or more: dropped sooner than the Firefox ones.
const IDLE: Duration = Duration::from_secs(90);
/// How often a loaded 7B checks that nothing else now wants its memory.
const WATCH: Duration = Duration::from_secs(3);

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    /// The High Quality model, where it's here to run.
    pub path: Option<PathBuf>,
    pub device: Device,
    /// The Highest Quality model, used on the GPU while it has room.
    pub best: Option<PathBuf>,
}

/// One way of running Hy, best first.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Tier {
    Best,
    Standard,
    /// The processor, after the GPU failed.
    Cpu,
}

struct Loaded {
    config: Config,
    tier: Tier,
    hy: Hy,
}

impl Config {
    fn load(&self, tier: Tier) -> Result<Hy, String> {
        match tier {
            Tier::Best => {
                // A GPU that would not start leaves a model on the processor, far too slow at 7B.
                let hy = Hy::load(self.best.as_deref().ok_or("off")?, Device::Gpu)?;
                if hy.model.device == Device::Gpu { Ok(hy) } else { Err("no GPU".into()) }
            }
            Tier::Standard => Hy::load(self.path.as_deref().ok_or("off")?, self.device),
            Tier::Cpu => Hy::load(self.path.as_deref().ok_or("off")?, Device::Cpu { threads: super::cpu_threads(false) }),
        }
    }

    /// The ways to try for the next message: the 7B only while there is room for it, and the
    /// processor only where the GPU was the choice.
    fn tiers(&self, room: bool) -> impl Iterator<Item = Tier> {
        let best = (self.best.is_some() && room).then_some(Tier::Best);
        let standard = self.path.is_some().then_some(Tier::Standard);
        let cpu = (self.path.is_some() && self.device == Device::Gpu).then_some(Tier::Cpu);
        best.into_iter().chain(standard).chain(cpu)
    }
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
    let mut loaded: Option<Loaded> = None;
    let mut used = Instant::now();
    loop {
        let (job, config) = {
            let mut s = m.lock().unwrap_or_else(|e| e.into_inner());
            loop {
                if loaded.as_ref().is_some_and(|l| s.config.as_ref() != Some(&l.config)) {
                    loaded = None;
                }
                if let Some(j) = s.jobs.pop_back() {
                    break (j, s.config.clone());
                }
                let watched = loaded.as_ref().is_some_and(|l| l.tier == Tier::Best);
                let idle = crate::idle_after(IDLE);
                let wait = if watched { WATCH.min(idle) } else { idle };
                s = cv.wait_timeout(s, wait).unwrap_or_else(|e| e.into_inner()).0;
                if s.jobs.is_empty() && (used.elapsed() >= idle || watched && !memory::room(true)) {
                    loaded = None;
                }
            }
        };
        let Some(config) = config else {
            (job.done)(Err("off".into()));
            continue;
        };
        if loaded.as_ref().is_some_and(|l| l.tier == Tier::Best && !memory::room(true)) {
            loaded = None;
        }
        let out = answer(&mut loaded, &config, &job);
        used = Instant::now();
        (job.done)(out);
    }
}

/// The job's translation by the loaded model, or by the next way down when that one fails to load
/// or to run: running out of GPU memory costs quality or speed, never the message.
fn answer(loaded: &mut Option<Loaded>, config: &Config, job: &Job) -> Result<String, String> {
    let from_loaded = loaded.as_ref().map(|l| l.tier);
    let room = from_loaded.is_some() || config.best.is_some() && memory::room(false);
    // What is left when there is no way at all to try.
    let mut failed = String::from(NO_ROOM);
    for tier in config.tiers(room).filter(|t| from_loaded.is_none_or(|f| *t as u8 >= f as u8)) {
        super::stopped()?;
        if loaded.as_ref().is_none_or(|l| l.tier != tier) {
            *loaded = None;
            match config.load(tier) {
                Ok(hy) => *loaded = Some(Loaded { config: config.clone(), tier, hy }),
                Err(e) => {
                    eprintln!("[Hy] {tier:?} did not load: {e}");
                    failed = e;
                    continue;
                }
            }
        }
        let hy = &mut loaded.as_mut().expect("just loaded").hy;
        let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| translate(hy, &job.from, &job.to, &job.text)))
            .unwrap_or_else(|_| Err("the translation engine stopped".into()));
        match out {
            Err(e) if e != TOO_LONG && e != UNSUPPORTED => {
                eprintln!("[Hy] {tier:?} failed: {e}");
                *loaded = None;
                failed = e;
            }
            out => return out,
        }
    }
    Err(failed)
}

/// A one-line message in one pass, so a sentence around a link or mention keeps its sense; if the
/// model altered anything that must pass through, each prose piece alone instead. Lines always go
/// one by one: the model joins them, and a transcript's lines are its sentences' timings.
pub fn translate(hy: &mut Hy, from: &str, to: &str, text: &str) -> Result<String, String> {
    let squeezed = crate::squeeze(text);
    let model = |body: &str| {
        let first = hy.translate(from, to, body)?.0;
        second_try(body, to, first, || hy.translate_again(from, to, body).map(|r| r.map(|r| r.0)))
    };
    let out = whole_or_pieces(model, &squeezed)?;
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

/// `first`, unless it is no translation and another wording of the request gives one. Checked line
/// by line: a message mostly translated passes as a whole with a line still in its own language.
fn second_try(src: &str, to: &str, first: String, again: impl FnOnce() -> Option<Result<String, String>>) -> Result<String, String> {
    if !crate::failed_output(src, &first, to) {
        return Ok(first);
    }
    let Some(second) = again().transpose()? else { return Ok(first) };
    Ok(if crate::failed_output(src, &second, to) { first } else { second })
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
    use super::{Config, Device, Tier, second_try, whole_or_pieces};

    #[test]
    fn the_7b_needs_room_and_the_processor_backs_up_the_gpu() {
        let gpu = Config { path: Some("small".into()), device: Device::Gpu, best: Some("big".into()) };
        let tried = |c: &Config, room| c.tiers(room).collect::<Vec<_>>();
        assert_eq!(tried(&gpu, true), [Tier::Best, Tier::Standard, Tier::Cpu]);
        assert_eq!(tried(&gpu, false), [Tier::Standard, Tier::Cpu]);
        let cpu = Config { device: Device::Cpu { threads: 4 }, best: None, ..gpu };
        assert_eq!(tried(&cpu, true), [Tier::Standard]);
        let alone = Config { path: None, device: Device::Gpu, best: Some("big".into()) };
        assert_eq!(tried(&alone, true), [Tier::Best]);
        assert_eq!(tried(&alone, false), [], "nothing runs it on the processor");
    }

    /// Stands in for a model that runs sentences together across line breaks.
    fn joins_lines(body: &str) -> Result<String, String> {
        Ok(format!("[{}]", body.split_whitespace().collect::<Vec<_>>().join(" ")))
    }

    #[test]
    fn a_line_handed_back_is_asked_again() {
        let src = "ただ、コンテンツをブラジルまで取りに行くと重いので";
        let got = second_try(src, "en", src.into(), || Some(Ok("But fetching content from Brazil is slow".into()))).unwrap();
        assert_eq!(got, "But fetching content from Brazil is slow");
        assert_eq!(second_try(src, "en", src.into(), || Some(Ok(src.into()))).unwrap(), src);
        assert_eq!(second_try(src, "en", "Fine".into(), || panic!("asked twice")).unwrap(), "Fine");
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
