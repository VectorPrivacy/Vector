//! Who is doing what in a chat, as one steady line: typing, recording a voice message, sending a
//! file. One person shows in full; a crowd shares a count, and a recording or an upload keeps its
//! place in it.

use vector_core::activity::{Activity, FileKind, LIVE_SECS, Says};

use crate::t;

/// One person's state in one chat.
#[derive(Clone, Debug, PartialEq)]
pub struct Doing {
    pub activity: Activity,
    /// When it was last said (ms).
    pub at: u64,
    /// When it began (ms), so its place in a crowd holds.
    pub since: u64,
}

impl Doing {
    /// `before`: what they were doing when `activity` arrived at `now`.
    pub fn next(before: Option<&Doing>, activity: Activity, now: u64) -> Doing {
        let same = before.filter(|b| b.live(now) && std::mem::discriminant(&b.activity) == std::mem::discriminant(&activity));
        let since = match &activity {
            Activity::Recording { secs } => {
                let began = now.saturating_sub(u64::from(*secs) * 1000);
                // Relays deliver unevenly: a clock that already runs isn't nudged about by them.
                same.map(|b| b.since).filter(|s| s.abs_diff(began) < 3000).unwrap_or(began)
            }
            _ => same.map_or(now, |b| b.since),
        };
        Doing { activity, at: now, since }
    }

    pub fn special(&self) -> bool {
        matches!(self.activity, Activity::Recording { .. } | Activity::Sending { .. })
    }

    /// It shows a running clock.
    pub fn ticks(&self) -> bool {
        matches!(self.activity, Activity::Recording { .. })
    }

    /// Plain typing has no lapse of its own: the chat's list of typers holds it.
    pub fn live(&self, now: u64) -> bool {
        !self.special() || now.saturating_sub(self.at) <= LIVE_SECS * 1000
    }

    /// What stands right after the words: a dot and the length so far, or a ring and how far.
    fn mark(&self) -> Option<Mark> {
        match self.activity {
            Activity::Recording { .. } => Some(Mark::Dot),
            Activity::Sending { percent, .. } => Some(Mark::Ring(percent.unwrap_or(0))),
            _ => None,
        }
    }

    fn measure(&self, now: u64) -> Option<String> {
        match self.activity {
            Activity::Recording { .. } => {
                let s = now.saturating_sub(self.since) / 1000;
                Some(crate::lang::digits(format!("{}:{:02}", s / 60, s % 60)))
            }
            Activity::Sending { percent: Some(p), .. } => Some(crate::lang::digits(format!("{p}%"))),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mark {
    Dot,
    Ring(u8),
}

/// A typer and what is known of them; `None` is plain typing.
pub type Typer = (String, Option<Doing>);

pub fn words(says: &Says) -> String {
    match says {
        Says::Own { text, .. } => text.clone(),
        Says::Preset(id) => preset(id).to_string(),
    }
}

/// A preset as a whole sentence, which not every language can make of "is" and a word. `name` is
/// markup already escaped.
fn preset_line(name: &str, id: &str) -> gpui::SharedString {
    match id {
        "yapping" => t::doing_as_yapping(name),
        "scribing" => t::doing_as_scribing(name),
        "pondering" => t::doing_as_pondering(name),
        "waffling" => t::doing_as_waffling(name),
        "spilling-tea" => t::doing_as_spilling_tea(name),
        "ranting" => t::doing_as_ranting(name),
        "cooking" => t::doing_as_cooking(name),
        "scheming" => t::doing_as_scheming(name),
        "strongly-debating" => t::doing_as_strongly_debating(name),
        "daydreaming" => t::doing_as_daydreaming(name),
        "overthinking" => t::doing_as_overthinking(name),
        "typing-with-paws" => t::doing_as_typing_with_paws(name),
        _ => t::typing_strip(1, name, "", ""),
    }
}

/// Own words after `name`, in one language whoever reads them.
pub fn own_line(name: &str, says: &Says) -> String {
    let words = crate::kit::escape(&words(says));
    match says.join() {
        "" => format!("<b>{name}</b> {words}"),
        join => format!("<b>{name}</b> {join} {words}"),
    }
}

/// On its own: in a list, or where the name is already beside it.
pub fn preset(id: &str) -> gpui::SharedString {
    match id {
        "yapping" => t::doing_words_yapping(),
        "scribing" => t::doing_words_scribing(),
        "pondering" => t::doing_words_pondering(),
        "waffling" => t::doing_words_waffling(),
        "spilling-tea" => t::doing_words_spilling_tea(),
        "ranting" => t::doing_words_ranting(),
        "cooking" => t::doing_words_cooking(),
        "scheming" => t::doing_words_scheming(),
        "strongly-debating" => t::doing_words_strongly_debating(),
        "daydreaming" => t::doing_words_daydreaming(),
        "overthinking" => t::doing_words_overthinking(),
        "typing-with-paws" => t::doing_words_typing_with_paws(),
        _ => t::doing_words_typing(),
    }
}

/// `name` is markup already escaped.
fn says_line(name: &str, d: Option<&Doing>) -> gpui::SharedString {
    match d.map(|d| &d.activity) {
        Some(Activity::Recording { .. }) => t::doing_recording(name),
        Some(Activity::Sending { kind, .. }) => match kind {
            FileKind::File => t::doing_sending_file(name),
            FileKind::Image => t::doing_sending_image(name),
            FileKind::Video => t::doing_sending_video(name),
            FileKind::Audio => t::doing_sending_audio(name),
            FileKind::Voice => t::doing_sending_voice(name),
        },
        Some(Activity::Typing(Some(Says::Preset(id)))) => preset_line(name, id),
        Some(Activity::Typing(Some(says))) => own_line(name, says).into(),
        _ => t::typing_strip(1, name, "", ""),
    }
}

/// One person's own line, their name in full.
pub fn line_of(name: &str, d: Option<&Doing>, now: u64) -> Line {
    Line {
        html: says_line(&crate::kit::escape(name), d).to_string(),
        faces: Vec::new(),
        mark: d.and_then(Doing::mark),
        measure: d.and_then(|d| d.measure(now)),
    }
}

/// The one a crowd's line names: whoever began recording or sending first.
fn lead(typers: &[Typer]) -> Option<usize> {
    typers.iter().enumerate().filter_map(|(i, (_, d))| d.as_ref().filter(|d| d.special()).map(|d| (d.since, i))).min().map(|(_, i)| i)
}

pub struct Line {
    pub html: String,
    /// Whose faces lead it.
    pub faces: Vec<String>,
    pub mark: Option<Mark>,
    pub measure: Option<String>,
}

impl Line {
    /// It changes by the second.
    pub fn ticks(&self) -> bool {
        self.mark == Some(Mark::Dot)
    }

    /// All of it as text.
    pub fn said(&self) -> String {
        let words = crate::kit::untag(&self.html).0;
        self.measure.iter().fold(words, |words, m| format!("{words} {m}"))
    }
}

/// The most and fewest characters of a name the strip shows.
const NAME_MAX: usize = 32;
const NAME_MIN: usize = 5;

/// The strip's line for `typers`. Where it doesn't fit, a recording drops to its short wording, and
/// only then are names cut. `fits` takes the markup and the widest number that may follow the mark,
/// so the wording holds still while the number grows.
pub fn line(typers: &[Typer], now: u64, fits: impl Fn(&str, Option<&str>) -> bool, name: impl Fn(&str) -> String) -> Option<Line> {
    let build = |cap: usize, brief: bool| {
        let short = |n: &str| crate::kit::escape(&clip(&name(n), cap));
        if let Some(i) = lead(typers) {
            let (who, d) = &typers[i];
            let said = match d.as_ref().map(|d| &d.activity) {
                Some(Activity::Recording { .. }) if brief => t::doing_recording_short(short(who)).to_string(),
                _ => says_line(&short(who), d.as_ref()).to_string(),
            };
            return if typers.len() > 1 { t::doing_and_others(typers.len() - 1, said).to_string() } else { said };
        }
        match typers {
            [(who, d)] => says_line(&short(who), d.as_ref()).to_string(),
            [a, b] => t::typing_strip(2, short(&a.0), short(&b.0), "").to_string(),
            [a, b, c] => t::typing_strip(3, short(&a.0), short(&b.0), short(&c.0)).to_string(),
            _ => t::typing_strip(typers.len(), "", "", "").to_string(),
        }
    };
    if typers.is_empty() {
        return None;
    }
    let lead = lead(typers);
    let doing = lead.and_then(|i| typers[i].1.as_ref());
    let measure = doing.and_then(|d| d.measure(now));
    let widest = match doing.and_then(Doing::mark) {
        Some(Mark::Dot) => Some(crate::lang::digits("00:00".into())),
        Some(Mark::Ring(_)) => Some(crate::lang::digits("100%".into())),
        None => None,
    };
    let fits = |html: &str| fits(html, widest.as_deref());
    let mut html = build(NAME_MAX, false);
    if !fits(&html) {
        html = build(NAME_MAX, true);
    }
    if !fits(&html) {
        let (mut cut, mut over) = (NAME_MIN, NAME_MAX);
        while over - cut > 1 {
            let mid = (cut + over) / 2;
            if fits(&build(mid, true)) { cut = mid } else { over = mid }
        }
        html = build(cut, true);
    }
    Some(Line {
        html,
        faces: match lead {
            Some(i) => vec![typers[i].0.clone()],
            None => typers.iter().take(3).map(|(n, _)| n.clone()).collect(),
        },
        mark: doing.and_then(Doing::mark),
        measure,
    })
}

/// `name` in at most `cap` characters, the last an ellipsis when it was longer; 0 is nothing.
fn clip(name: &str, cap: usize) -> String {
    if cap == 0 {
        return String::new();
    }
    if name.chars().count() <= cap {
        return name.to_string();
    }
    let cut: String = name.chars().take(cap - 1).collect();
    format!("{}…", cut.trim_end())
}

/// The chat list's preview, without the moving numbers. `None`: the usual typing text.
pub fn preview(typers: &[Typer], group: bool, name: impl Fn(&str) -> String) -> Option<String> {
    let doing = |i: usize| typers.get(i).and_then(|(_, d)| d.as_ref());
    let at = match lead(typers) {
        Some(i) => i,
        None if typers.len() == 1 && matches!(doing(0)?.activity, Activity::Typing(Some(_))) => 0,
        None => return None,
    };
    let (who, d) = (&typers[at].0, doing(at)?);
    if group {
        let said = crate::kit::untag(&says_line(&crate::kit::escape(&name(who)), Some(d))).0;
        return Some(format!("{said}..."));
    }
    Some(match &d.activity {
        Activity::Recording { .. } => t::doing_preview_recording().to_string(),
        Activity::Sending { kind, .. } => match kind {
            FileKind::File => t::doing_preview_file(),
            FileKind::Image => t::doing_preview_image(),
            FileKind::Video => t::doing_preview_video(),
            FileKind::Audio => t::doing_preview_audio(),
            FileKind::Voice => t::doing_preview_voice(),
        }
        .to_string(),
        Activity::Typing(Some(says)) => {
            let words = words(says);
            let mut rest = words.chars();
            let first: String = rest.next().map(|c| c.to_uppercase().collect()).unwrap_or_default();
            format!("{first}{}...", rest.as_str())
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn who(name: &str, activity: Activity, since: u64) -> Typer {
        (name.to_string(), Some(Doing { activity, at: since, since }))
    }

    fn said(typers: &[Typer], now: u64) -> String {
        line(typers, now, |_, _| true, |n| n.to_string()).unwrap().said()
    }

    #[test]
    fn the_line_stays_one_line_as_a_crowd_grows() {
        let fun = |n: &str| who(n, Activity::Typing(Says::own("plotting revenge", "en")), 0);
        assert_eq!(said(&[fun("JSKitty")], 0), "JSKitty is plotting revenge");
        assert_eq!(said(&[fun("JSKitty"), fun("Bee")], 0), "JSKitty and Bee are typing");
        let seven: Vec<Typer> = "abcdefg".chars().map(|c| fun(&c.to_string())).collect();
        assert_eq!(said(&seven, 0), "7 people are typing");
        let mut busy = seven.clone();
        busy[4] = who("Bee", Activity::Recording { secs: 0 }, 1_000);
        assert_eq!(said(&busy, 43_000), "Bee is recording a voice message, 6 others typing 0:42");
        // One already sending keeps the line when another starts recording.
        busy[1] = who("Ann", Activity::Sending { kind: FileKind::Video, percent: Some(45) }, 500);
        assert_eq!(said(&busy, 43_000), "Ann is sending a video, 6 others typing 45%");
    }

    #[test]
    fn a_long_name_gives_way_to_what_they_are_doing() {
        let long = "Maximilian Featherstonehaugh the Third";
        for a in [Activity::Typing(Says::own("plotting revenge", "en")), Activity::Sending { kind: FileKind::Image, percent: Some(100) }, Activity::Recording { secs: 0 }] {
            let fits = |html: &str, m: Option<&str>| crate::kit::untag(html).0.chars().count() + m.map_or(0, |m| m.len() + 1) <= 48;
            let text = line(&[who(long, a.clone(), 0)], 0, fits, |n| n.to_string()).unwrap().said();
            assert!(text.chars().count() >= 46, "cut no further than it must be: {text}");
            let whole = line(&[who("JSKitty", a, 0)], 0, fits, |n| n.to_string()).unwrap().said();
            assert!(whole.starts_with("JSKitty "), "{whole}");
            assert!(text.chars().count() <= 48, "{text}");
            assert!(text.starts_with("Maxim") && text.contains('…'), "{text}");
        }
    }

    #[test]
    fn a_recording_shortens_its_words_before_the_name_and_never_flips_as_it_runs() {
        let at = |now: u64, name: &str, room: usize| {
            let fits = |html: &str, m: Option<&str>| crate::kit::untag(html).0.chars().count() + m.map_or(0, |m| m.chars().count() + 1) <= room;
            line(&[who(name, Activity::Recording { secs: 0 }, 0)], now, fits, |n| n.to_string()).unwrap().said()
        };
        assert_eq!(at(16_000, "JSKitty", 60), "JSKitty is recording a voice message 0:16");
        assert_eq!(at(16_000, "JSKitty", 30), "JSKitty is recording 0:16");
        assert_eq!(at(16_000, "JSKitty", 24), "JSKi… is recording 0:16");
        for room in 20..60 {
            let words = |now: u64| at(now, "JSKitty", room).rsplit_once(' ').unwrap().0.to_string();
            assert!([59_000, 60_000, 599_000, 600_000, 5_999_000].iter().all(|&t| words(t) == words(0)), "room {room}");
        }
    }

    #[test]
    fn a_name_or_words_cannot_carry_markup() {
        let l = line(&[who("<b>x", Activity::Typing(Says::own("<b>loud</b>", "en")), 0)], 0, |_, _| true, |n| n.to_string()).unwrap();
        assert_eq!(crate::kit::untag(&l.html).0, "<b>x is <b>loud</b>");
    }

    #[test]
    fn a_recording_clock_runs_through_late_and_early_renewals() {
        let a = |secs| Activity::Recording { secs };
        let first = Doing::next(None, a(1), 10_000);
        assert_eq!(first.since, 9_000);
        assert_eq!(Doing::next(Some(&first), a(7), 17_500).since, 9_000);
        assert_eq!(Doing::next(Some(&first), a(1), 25_000).since, 24_000, "a new recording");
        assert!(first.live(30_000) && !first.live(30_001));
    }

    #[test]
    fn the_chat_list_says_what_without_moving_numbers() {
        let name = |n: &str| n.to_string();
        let send = who("Bee", Activity::Sending { kind: FileKind::File, percent: Some(3) }, 0);
        assert_eq!(preview(&[send.clone()], false, name).unwrap(), "Sending a file...");
        assert_eq!(preview(&[send], true, name).unwrap(), "Bee is sending a file...");
        assert_eq!(preview(&[who("Bee", Activity::Typing(Says::preset("yapping")), 0)], false, name).unwrap(), "Yapping...");
        let spanish = who("Bee", Activity::Typing(Says::own("tramando algo", "es-419")), 0);
        assert_eq!(said(&[spanish], 0), "Bee está tramando algo");
        assert!(preview(&[("Bee".into(), None)], false, name).is_none());
    }
}
