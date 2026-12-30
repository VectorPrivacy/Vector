//! What a call does to the microphone after echo cancellation: a neural denoiser
//! (RNNoise), whose voice score then steers the automatic gain.

use super::level::{step_db, Level, Leveller, STEP};
use super::settings::AudioSettings;
use super::FRAME;
use nnnoiseless::DenoiseState;

pub struct VoiceCleanup {
    net: Box<DenoiseState<'static>>,
    level: Leveller,
    /// The untouched step before this one: the denoiser answers a step late, so the
    /// switch being off must not move the sound in time.
    held: [i16; STEP],
}

impl VoiceCleanup {
    pub fn new() -> Self {
        Self { net: DenoiseState::new(), level: Leveller::default(), held: [0; STEP] }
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
            let voice = self.net.process_frame(&mut output, &input);
            let heard = step_db(step);
            if s.noise_suppress {
                self.held.copy_from_slice(step);
                for (o, f) in step.iter_mut().zip(output.iter()) {
                    *o = f.clamp(-32768.0, 32767.0) as i16;
                }
            } else {
                step.swap_with_slice(&mut self.held);
            }
            self.level.process(step, voice, heard, Level { gain: s.auto_gain, hush: s.noise_suppress });
        }
    }
}

impl Default for VoiceCleanup {
    fn default() -> Self {
        Self::new()
    }
}
