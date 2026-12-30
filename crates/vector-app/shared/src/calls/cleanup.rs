//! What a call does to the microphone after echo cancellation: a neural denoiser
//! (RNNoise), whose voice score then steers the automatic gain.

use super::denoise::Denoiser;
use super::level::{step_db, Level, Leveller, STEP};
use super::settings::AudioSettings;
use super::FRAME;

pub struct VoiceCleanup {
    net: Box<Denoiser>,
    level: Leveller,
    /// The untouched step before this one: the denoiser answers a step late, so the
    /// switch being off must not move the sound in time.
    held: [i16; STEP],
}

impl VoiceCleanup {
    pub fn new() -> Self {
        Self { net: Denoiser::new(), level: Leveller::default(), held: [0; STEP] }
    }

    /// Cleans one engine frame in place, 10 ms behind its input. The score of each step
    /// runs 10 ms ahead of what comes out, so the gain is already up as a word starts.
    pub fn process(&mut self, frame: &mut [i16; FRAME], s: AudioSettings) {
        let mut input = [0f32; STEP];
        let mut output = [0f32; STEP];
        for step in frame.chunks_exact_mut(STEP) {
            for (f, i) in input.iter_mut().zip(step.iter()) {
                *f = *i as f32;
            }
            let heard = step_db(step);
            let voice = if s.noise_suppress {
                let voice = self.net.process(&input, Some(&mut output));
                self.held.copy_from_slice(step);
                for (o, f) in step.iter_mut().zip(output.iter()) {
                    *o = f.clamp(-32768.0, 32767.0) as i16;
                }
                voice
            } else {
                // Only the gain wants the score, if anything does.
                let voice = if s.auto_gain { self.net.process(&input, None) } else { 0.0 };
                step.swap_with_slice(&mut self.held);
                voice
            };
            self.level.process(step, voice, heard, Level { gain: s.auto_gain, hush: s.noise_suppress });
        }
    }
}

impl Default for VoiceCleanup {
    fn default() -> Self {
        Self::new()
    }
}
