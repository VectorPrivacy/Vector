//! A voice Channel's member sends audio only while speaking (CORD-07 §8). A pause, or a
//! mute, goes as frames with no audio: every one for a moment, then a few a second.

use crate::FRAME_MS;

/// The level counted as speech, on the meters' -60 dBFS to 0 scale: the stage's
/// speaking ring lights at the same.
pub const SPEECH_LEVEL: f32 = 0.15;
/// How long sending goes on after speech stops, so word endings and short pauses stay whole.
pub const SPEECH_HANGOVER_MS: u32 = 400;

#[derive(Default)]
pub struct SpeechGate {
    hang: u32,
}

impl SpeechGate {
    /// Once per frame, with its level: whether it goes out as audio. The first frame at
    /// speech level opens the gate.
    pub fn open(&mut self, level: f32) -> bool {
        if level > SPEECH_LEVEL {
            self.hang = SPEECH_HANGOVER_MS / FRAME_MS;
        } else {
            self.hang = self.hang.saturating_sub(1);
        }
        self.hang > 0
    }
}

/// Frames with no audio that still go to everyone after the last one with, so a pause lands
/// whole: two seconds, the silence a bot's program is handed.
pub const PAUSE_TAIL_FRAMES: u32 = 2_000 / FRAME_MS;
/// After those, one in this many goes to a peer that takes a sparse stream: well inside the
/// time a 1:1 call waits before it shows as reconnecting.
pub const PAUSE_BEAT_FRAMES: u32 = 500 / FRAME_MS;

#[derive(Default)]
pub struct Pause {
    frames: u32,
}

impl Pause {
    /// Once per frame, `quiet` when it carries no audio: whether it goes to a peer that takes
    /// a sparse stream. Every other peer is sent every frame.
    pub fn due(&mut self, quiet: bool) -> bool {
        if !quiet {
            self.frames = 0;
            return true;
        }
        self.frames = self.frames.saturating_add(1);
        self.frames <= PAUSE_TAIL_FRAMES || (self.frames - PAUSE_TAIL_FRAMES).is_multiple_of(PAUSE_BEAT_FRAMES)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speech_opens_the_gate_at_once_and_a_hangover_closes_it() {
        let mut gate = SpeechGate::default();
        assert!(!gate.open(0.0), "silence sends nothing");
        assert!(!gate.open(SPEECH_LEVEL), "the threshold itself is not speech");
        assert!(gate.open(0.4), "the first loud frame goes out");
        for _ in 1..SPEECH_HANGOVER_MS / FRAME_MS {
            assert!(gate.open(0.0), "a pause shorter than the hangover keeps sending");
        }
        assert!(!gate.open(0.0), "the hangover ends");
        assert!(gate.open(0.3), "speech again reopens it");
    }

    #[test]
    fn a_pause_is_sent_whole_at_first_and_then_twice_a_second() {
        let mut pause = Pause::default();
        assert!(pause.due(false));
        assert!((0..PAUSE_TAIL_FRAMES).all(|_| pause.due(true)), "the tail");
        let beats: Vec<bool> = (0..PAUSE_BEAT_FRAMES * 4).map(|_| pause.due(true)).collect();
        assert_eq!(beats.iter().filter(|b| **b).count(), 4);
        assert!(beats[PAUSE_BEAT_FRAMES as usize - 1], "the first beat comes a beat after the tail");
        assert!(pause.due(false), "speech goes at once");
        assert!(pause.due(true), "and the next pause starts whole again");
    }
}
