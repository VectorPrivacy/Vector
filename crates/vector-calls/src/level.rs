//! Automatic gain for a call's microphone, steered by a voice detector: it learns only
//! from the person at the microphone, holds still while they are quiet, and turns
//! everything else down.

/// One step: 10 ms at the engine rate, what the voice detector scores.
pub const STEP: usize = (crate::ENGINE_RATE / 100) as usize;

/// Speech is steered to this level, in dBFS RMS.
const TARGET_DB: f32 = -23.0;
const MAX_GAIN_DB: f32 = 30.0;
const MIN_GAIN_DB: f32 = -12.0;
/// Voice scores: enough to open the way, to hold it open, and to learn a level from.
/// Breaths and key clicks rarely reach the first twice running.
const OPEN_VOICE: f32 = 0.85;
/// Low, so the trailing syllable of a mumbled word stays.
const HOLD_VOICE: f32 = 0.3;
/// A mumble may never score high, but it keeps scoring longer than a breath does.
const SOFT_VOICE: f32 = 0.5;
const SOFT_RUN: u32 = 5;
/// Such a run only counts this close to the learned voice: a breath is further under it.
const SOFT_UNDER_DB: f32 = 13.0;
/// How far the sound runs behind its scores while hushing, so the way is open before
/// a word's first, unsure sounds come out.
pub const LOOKAHEAD: usize = 4;
const LEARN_VOICE: f32 = 0.9;
/// Steps of speech in a row before any is learned from: a syllable lasts, a breath
/// that fools the detector rarely does.
const LEARN_RUN: u32 = 8;
/// Before anyone has been heard, only speech above this counts: a voice through a wall
/// must not set the level of a microphone nobody has spoken into yet.
const FIRST_DB: f32 = -58.0;
/// Speech this far under the learned voice belongs to someone else.
const OTHERS_DB: f32 = 16.0;
/// After this much of only quieter speech, the learned voice eases down (the person
/// may have moved away), by no more than `EASE_MAX_DB`.
const EASE_AFTER: u32 = 1_500;
const EASE_STEP_DB: f32 = 0.003;
const EASE_MAX_DB: f32 = 6.0;
/// How long the way stays open after the voice stops: word endings and short pauses.
const HANG: u32 = 45;
/// Hushing: the turn-down while closed, on top of dropping any lift.
const HUSH_DB: f32 = -30.0;
/// Not hushing: the most lift kept while closed, so a quiet room sounds as it is.
const AMBIENT_DB: f32 = 6.0;
/// Gain change per step: while first learning a voice, then once settled.
const LEARN_UP_DB: f32 = 0.6;
const UP_DB: f32 = 0.12;
const DOWN_DB: f32 = 0.6;
const LEARNING: u32 = 100;
/// The most the way closes per step.
const CLOSE_DB: f32 = 2.0;
const CEILING: f32 = 29_000.0;

struct Ahead([[i16; STEP]; LOOKAHEAD]);

impl Default for Ahead {
    fn default() -> Self {
        Self([[0; STEP]; LOOKAHEAD])
    }
}

#[derive(Default)]
pub struct Leveller {
    voice_db: Option<f32>,
    /// Where the voice stood when last heard at its own level.
    anchor_db: f32,
    gain_db: f32,
    learned: u32,
    others: u32,
    hang: u32,
    last_voice: f32,
    run: u32,
    soft: u32,
    /// The steps still to come out, `oldest` the next.
    ahead: Ahead,
    oldest: usize,
    /// What the last step ended on, so changes ramp instead of stepping.
    applied_db: f32,
}

/// Which of the two jobs are wanted: lifting the voice, and hushing everything else.
#[derive(Clone, Copy)]
pub struct Level {
    pub gain: bool,
    pub hush: bool,
}

/// A step's RMS in dBFS.
pub fn step_db(step: &[i16]) -> f32 {
    let sum: f32 = step.iter().map(|s| (*s as f32).powi(2)).sum();
    10.0 * (sum / step.len().max(1) as f32 / (32768.0 * 32768.0)).max(1e-10).log10()
}

impl Leveller {
    /// Levels `step` in place, `LOOKAHEAD` steps late while hushing. `voice` is the
    /// detector's score and `heard_db` the level of the sound it scored, which may run a
    /// step ahead of `step`.
    pub fn process(&mut self, step: &mut [i16; STEP], voice: f32, heard_db: f32, want: Level) {
        let own = match self.voice_db {
            Some(v) => heard_db > v - OTHERS_DB,
            None => heard_db > FIRST_DB,
        };
        self.run = if voice >= LEARN_VOICE { self.run.saturating_add(1) } else { 0 };
        if self.run >= LEARN_RUN {
            self.learn(heard_db, own);
        }
        self.soft = if voice >= SOFT_VOICE { self.soft.saturating_add(1) } else { 0 };
        let near = self.voice_db.is_none_or(|v| heard_db > v - SOFT_UNDER_DB);
        let sure = (voice >= OPEN_VOICE && self.last_voice >= SOFT_VOICE) || (near && self.soft >= SOFT_RUN);
        self.last_voice = voice;
        if own && (sure || (self.hang > 0 && voice >= HOLD_VOICE)) {
            self.hang = HANG;
        } else {
            self.hang = self.hang.saturating_sub(1);
        }

        let lift = if want.gain { self.gain_db } else { 0.0 };
        let target = if self.hang > 0 {
            lift
        } else if want.hush {
            lift.min(0.0) + HUSH_DB
        } else {
            lift.min(AMBIENT_DB)
        };
        if want.hush {
            std::mem::swap(step, &mut self.ahead.0[self.oldest]);
            self.oldest = (self.oldest + 1) % LOOKAHEAD;
        } else {
            self.ahead = Ahead::default();
        }
        // Opens within the step, closes gently.
        let mut to = target.max(self.applied_db - CLOSE_DB);
        let peak = step.iter().map(|s| (*s as i32).unsigned_abs()).max().unwrap_or(0) as f32;
        let room = if peak > 0.0 { 20.0 * (CEILING / peak).log10() } else { f32::MAX };
        to = to.min(room);
        let from = self.applied_db.min(room);
        self.applied_db = to;

        let (mut g, end) = (10f32.powf(from / 20.0), 10f32.powf(to / 20.0));
        let ramp = (end - g) / step.len().max(1) as f32;
        for s in step.iter_mut() {
            g += ramp;
            *s = (*s as f32 * g).clamp(-32768.0, 32767.0) as i16;
        }
    }

    fn learn(&mut self, heard_db: f32, own: bool) {
        let voice = match self.voice_db {
            None if !own => return,
            None => heard_db,
            Some(v) if own => {
                self.others = 0;
                // Rises faster than it falls, so it rests near the loud end of speech.
                let v = v + (heard_db - v) * if heard_db > v { 0.08 } else { 0.008 };
                self.anchor_db = v;
                v
            }
            Some(v) => {
                self.others = self.others.saturating_add(1);
                if self.others <= EASE_AFTER {
                    return;
                }
                (v - EASE_STEP_DB).max(self.anchor_db - EASE_MAX_DB)
            }
        };
        if self.voice_db.is_none() {
            self.anchor_db = voice;
        }
        self.voice_db = Some(voice);
        if !own {
            return;
        }
        self.learned = self.learned.saturating_add(1);
        let want = (TARGET_DB - voice).clamp(MIN_GAIN_DB, MAX_GAIN_DB);
        let up = if self.learned < LEARNING { LEARN_UP_DB } else { UP_DB };
        self.gain_db += (want - self.gain_db).clamp(-DOWN_DB, up);
    }

    /// The lift the voice is being given, in dB.
    pub fn gain_db(&self) -> f32 {
        self.gain_db
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ON: Level = Level { gain: true, hush: true };

    /// A step of square wave at `db` dBFS.
    fn step(db: f32) -> [i16; STEP] {
        let a = (10f32.powf(db / 20.0) * 32768.0) as i16;
        std::array::from_fn(|i| if (i / 24) % 2 == 0 { a } else { -a })
    }

    /// Runs `n` steps and returns the last one's level on the way out.
    fn run(l: &mut Leveller, n: usize, db: f32, voice: f32) -> f32 {
        let mut out = step(db);
        for _ in 0..n {
            out = step(db);
            l.process(&mut out, voice, db, ON);
        }
        step_db(&out)
    }

    #[test]
    fn a_quiet_voice_is_lifted() {
        let mut l = Leveller::default();
        let out = run(&mut l, 300, -46.0, 1.0);
        assert!((out - TARGET_DB).abs() < 1.5, "{out}");
    }

    #[test]
    fn a_long_silence_raises_nothing() {
        let mut l = Leveller::default();
        run(&mut l, 500, -30.0, 1.0);
        let gain = l.gain_db();
        let out = run(&mut l, 6_000, -46.0, 0.05);
        assert!(out < -55.0, "breathing came out at {out}");
        assert_eq!(l.gain_db(), gain);
    }

    #[test]
    fn a_far_off_voice_is_neither_lifted_nor_learned() {
        let mut l = Leveller::default();
        run(&mut l, 500, -28.0, 1.0);
        let gain = l.gain_db();
        let out = run(&mut l, 6_000, -52.0, 1.0);
        assert!(out < -55.0, "neighbour came out at {out}");
        assert_eq!(l.gain_db(), gain);
    }

    #[test]
    fn a_voice_through_the_wall_does_not_set_an_unused_microphone() {
        let mut l = Leveller::default();
        let out = run(&mut l, 3_000, -62.0, 1.0);
        assert!(out < -70.0, "{out}");
        assert_eq!(l.gain_db(), 0.0);
    }

    #[test]
    fn the_first_word_after_a_silence_is_at_full_level_at_once() {
        let mut l = Leveller::default();
        run(&mut l, 500, -40.0, 1.0);
        run(&mut l, 2_000, -60.0, 0.0);
        // Two scores in a row open it, and the first runs ahead of the audio.
        // Heard before it comes out: the first step of the word is already open.
        let out = run(&mut l, LOOKAHEAD + 1, -40.0, 1.0);
        assert!((out - TARGET_DB).abs() < 1.5, "{out}");
    }

    #[test]
    fn a_mumble_the_detector_is_unsure_of_comes_through_from_its_start() {
        let mut l = Leveller::default();
        run(&mut l, 500, -30.0, 1.0);
        run(&mut l, 2_000, -60.0, 0.0);
        let unsure = (SOFT_VOICE + OPEN_VOICE) / 2.0;
        run(&mut l, LOOKAHEAD, -40.0, unsure);
        let out = run(&mut l, 1, -40.0, unsure);
        assert!(out > -40.0, "{out}");
    }

    #[test]
    fn a_moment_of_doubt_opens_nothing() {
        let mut l = Leveller::default();
        run(&mut l, 500, -30.0, 1.0);
        run(&mut l, 2_000, -60.0, 0.0);
        run(&mut l, SOFT_RUN as usize - 1, -40.0, 0.7);
        for _ in 0..LOOKAHEAD + 1 {
            assert!(run(&mut l, 1, -40.0, 0.0) < -55.0);
        }
    }

    #[test]
    fn someone_who_moved_away_is_picked_up_again() {
        let mut l = Leveller::default();
        run(&mut l, 500, -25.0, 1.0);
        let out = run(&mut l, 6_000, -45.0, 1.0);
        assert!(out > -30.0, "{out}");
    }

    #[test]
    fn a_shout_stays_under_the_ceiling() {
        let mut l = Leveller::default();
        run(&mut l, 500, -40.0, 1.0);
        let mut loud = step(-6.0);
        for _ in 0..=LOOKAHEAD {
            loud = step(-6.0);
            l.process(&mut loud, 1.0, -6.0, ON);
        }
        assert!(loud.iter().all(|s| (*s as i32).abs() <= CEILING as i32 + 1));
    }

    #[test]
    fn a_long_quiet_call_without_hushing_keeps_breathing_as_it_is() {
        let quiet = Level { gain: true, hush: false };
        let mut l = Leveller::default();
        run(&mut l, 500, -40.0, 1.0);
        for i in 0..60_000 {
            let mut out = step(-55.0);
            l.process(&mut out, 0.05, -55.0, quiet);
            if i > 100 {
                assert!((step_db(&out) - (-55.0 + AMBIENT_DB)).abs() < 0.5, "at step {i}: {}", step_db(&out));
            }
        }
    }

    #[test]
    fn switched_off_it_only_passes() {
        let mut l = Leveller::default();
        let mut s = step(-46.0);
        l.process(&mut s, 0.0, -46.0, Level { gain: false, hush: false });
        assert_eq!(s, step(-46.0));
    }
}
