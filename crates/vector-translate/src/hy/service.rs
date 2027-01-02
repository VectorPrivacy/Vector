//! Hy's own thread, apart from the Firefox worker so an instant translation never waits behind a
//! slow one. Newest first: the message just tapped matters more than one scrolled past.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use super::{Ask, Device, Hy, NO_ROOM, TOO_LONG, UNSUPPORTED, memory, reworded, worded};

/// Jobs past this, oldest first, are turned away rather than left to finish minutes later.
// Above what one scan of a chat submits, or its newest lines are the ones turned away.
const QUEUE: usize = 128;
/// The model is 1.3 GB in memory or more: dropped sooner than the Firefox ones.
const IDLE: Duration = Duration::from_secs(90);
/// Text longer than this is decoded alone: reading it in would hold up every line beside it.
const SHORT: usize = 400;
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
            Tier::Cpu => Hy::load_aside(self.path.as_deref().ok_or("off")?, Device::Cpu { threads: super::cpu_threads(false) }),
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
        let mut woke = false;
        let (job, config, more) = {
            let mut s = m.lock().unwrap_or_else(|e| e.into_inner());
            loop {
                if loaded.as_ref().is_some_and(|l| s.config.as_ref() != Some(&l.config)) {
                    loaded = None;
                }
                if let Some(j) = s.jobs.pop_back() {
                    break (j, s.config.clone(), !s.jobs.is_empty());
                }
                woke = true;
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
        // A backlog on the processor decodes together. The first message after a quiet spell
        // goes alone, so it is on screen soonest.
        let alone = woke || !more || job.text.len() > SHORT || loaded.as_ref().is_none_or(|l| l.tier == Tier::Best || !l.hy.batches());
        let jobs = if alone { vec![job] } else { together(&mut loaded, &shared, job) };
        for job in jobs {
            let out = answer(&mut loaded, &config, &job);
            (job.done)(out);
        }
        used = Instant::now();
    }
}

/// `first` and the jobs queued behind it translated side by side, newest first, each answered as
/// it finishes; those the batch could not do are handed back to be tried alone.
fn together(loaded: &mut Option<Loaded>, shared: &(Mutex<State>, Condvar), first: Job) -> Vec<Job> {
    let Some(l) = loaded.as_mut() else { return vec![first] };
    let config = l.config.clone();
    let left = Mutex::new(Vec::new());
    let first = Mutex::new(Some(first));
    let next = || {
        first.lock().unwrap_or_else(|e| e.into_inner()).take().or_else(|| {
            let mut s = shared.0.lock().unwrap_or_else(|e| e.into_inner());
            // A changed model or a turned-off one waits for the loop to see it.
            let fits = s.config.as_ref() == Some(&config) && s.jobs.back().is_some_and(|j| j.text.len() <= SHORT);
            if fits { s.jobs.pop_back() } else { None }
        })
    };
    let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        l.hy.batch(next, |job: Job, asker| match translate_with(asker, &job.from, &job.to, &job.text) {
            Err(e) if e != TOO_LONG && e != UNSUPPORTED => {
                eprintln!("[Hy] a batch failed: {e}");
                left.lock().unwrap_or_else(|e| e.into_inner()).push(job);
            }
            out => (job.done)(out),
        })
    }));
    if !matches!(ran, Ok(Ok(()))) {
        *loaded = None;
    }
    let mut left = left.into_inner().unwrap_or_else(|e| e.into_inner());
    left.extend(first.into_inner().unwrap_or_else(|e| e.into_inner()));
    left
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

/// Line by line, since the model joins lines and a transcript's lines are its sentences' timings;
/// see [`crate::mask`] for what stays out of its way.
pub fn translate(hy: &mut Hy, from: &str, to: &str, text: &str) -> Result<String, String> {
    translate_with(hy, from, to, text)
}

fn translate_with(hy: &mut impl Ask, from: &str, to: &str, text: &str) -> Result<String, String> {
    let model = |body: &str| {
        let body = crate::squeeze(body);
        let chinese = hy.seven_b();
        let first = hy.ask(worded(from, to, &body, chinese).ok_or(UNSUPPORTED)?)?;
        // Asked in other words, for a line the 7B handed back; the 1.8B has no second wording.
        let again = || chinese.then(|| reworded(from, to, &body)).flatten().map(|p| hy.ask(p));
        let out = second_try(&body, to, first, again)?;
        Ok(crate::drop_new_emoji(&body, &out))
    };
    by_line(to, model, text)
}

fn by_line(to: &str, mut model: impl FnMut(&str) -> Result<String, String>, text: &str) -> Result<String, String> {
    crate::mask::translate(text, to, |s| around(s, &mut model))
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
    use super::{Config, Device, Tier, by_line, second_try};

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
        let out = by_line("en", joins_lines, src).unwrap();
        assert_eq!(out.lines().count(), 3, "{out}");
        assert_eq!(out.lines().next(), Some("[Então, vou falar aqui.]"));
    }

    #[test]
    fn a_line_split_by_the_model_stays_one() {
        let out = by_line("en", |b| Ok(b.replace(". ", ".\n")), "Primeiro. Depois.\nE então.").unwrap();
        assert_eq!(out, "Primeiro. Depois.\nE então.");
    }

    #[test]
    fn a_link_keeps_its_sentence_whole() {
        let mut calls = 0;
        let out = by_line("en", |b| { calls += 1; joins_lines(b) }, "olha isso https://example.com agora").unwrap();
        assert_eq!(calls, 1);
        assert_eq!(out, "[olha isso https://example.com agora]");
    }
}
