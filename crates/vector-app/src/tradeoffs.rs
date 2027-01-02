//! Settings › Performance: the places where memory buys speed, each this device's own choice.
//! The defaults are what Vector holds with no choice made; every other value trades one way.

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::time::Duration;

use crate::backend::device;

pub const PICTURES: &str = "perf_pictures";
pub const ANIMATIONS: &str = "perf_animations";
pub const REST: &str = "perf_animation_rest";
pub const MODELS: &str = "perf_models";
pub const FRAMES: &str = "perf_frame_rate";

/// The rates that can be picked by hand.
pub const RATES: [u32; 7] = [30, 60, 90, 120, 144, 165, 240];

/// The picks a display whose fastest rate is `top` can show, after Auto.
pub fn rates(top: u32) -> impl Iterator<Item = u32> {
    RATES.into_iter().filter(move |r| *r <= top.max(60))
}

/// Decoded pictures held before the costliest off screen go, and how long one off screen stays.
static DECODED: AtomicUsize = AtomicUsize::new(64 << 20);
static PICTURE_IDLE: AtomicU64 = AtomicU64::new(60);
/// Decoded bytes one animation may hold before it plays from its file instead.
static ANIMATION: AtomicUsize = AtomicUsize::new(24 << 20);
/// Seconds animations run without input in a focused window.
static REST_SECS: AtomicU64 = AtomicU64::new(300);
/// Seconds a speech or translation model stays loaded after its last use, as a share of its own
/// default in percent.
static MODEL_SHARE: AtomicU64 = AtomicU64::new(100);

/// `(key, values, default)`: what each choice may hold.
pub const CHOICES: [(&str, &[&str], &str); 5] = [
    (PICTURES, &["lean", "balanced", "generous"], "balanced"),
    (ANIMATIONS, &["hold", "stream"], "hold"),
    (REST, &["60", "300", "900"], "300"),
    (MODELS, &["soon", "default", "later"], "default"),
    (FRAMES, &["auto", "30", "60", "90", "120", "144", "165", "240"], "auto"),
];

/// The value chosen for `key`, or its default.
pub fn get(key: &str) -> &'static str {
    let Some((_, values, default)) = CHOICES.iter().find(|c| c.0 == key) else { return "" };
    device::get(key).and_then(|v| values.iter().find(|x| **x == v).copied()).unwrap_or(default)
}

pub fn set(key: &str, value: &str) {
    device::set(key, value);
    apply();
}

/// Puts every choice into effect; at launch and after any change.
pub fn apply() {
    let (decoded, idle) = match get(PICTURES) {
        "lean" => (24 << 20, 20),
        "generous" => (160 << 20, 180),
        _ => (64 << 20, 60),
    };
    DECODED.store(decoded, Relaxed);
    PICTURE_IDLE.store(idle, Relaxed);
    ANIMATION.store(if get(ANIMATIONS) == "stream" { 4 << 20 } else { 24 << 20 }, Relaxed);
    REST_SECS.store(get(REST).parse().unwrap_or(300), Relaxed);
    let share = match get(MODELS) {
        "soon" => 25,
        "later" => 1000,
        _ => 100,
    };
    MODEL_SHARE.store(share, Relaxed);
    gpui::frame_target::set(get(FRAMES).parse().unwrap_or(0));
    #[cfg(not(target_family = "wasm"))]
    vector_translate::set_idle_share(share as u32);
}

/// `default` scaled by the model-memory choice.
pub fn model_idle(default: Duration) -> Duration {
    default * MODEL_SHARE.load(Relaxed) as u32 / 100
}

pub fn decoded_budget() -> usize {
    DECODED.load(Relaxed)
}

pub fn picture_idle() -> Duration {
    Duration::from_secs(PICTURE_IDLE.load(Relaxed))
}

pub fn animation_budget() -> usize {
    ANIMATION.load(Relaxed)
}

pub fn animation_rest() -> Duration {
    Duration::from_secs(REST_SECS.load(Relaxed))
}

/// `default` scaled by the model choice.
pub fn model_linger(default: Duration) -> Duration {
    default * MODEL_SHARE.load(Relaxed) as u32 / 100
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::frame_target::{ceiling, interval};

    #[test]
    fn auto_follows_the_display_and_halves_it_to_save_power() {
        for (top, saving) in [(120., 60.), (90., 45.), (60., 30.), (48., 30.)] {
            assert_eq!(ceiling(0, false, top), top);
            assert_eq!(ceiling(0, true, top), saving);
        }
    }

    #[test]
    fn a_pick_wins_over_saving_power() {
        assert_eq!(ceiling(120, true, 120.), 120.);
        assert_eq!(ceiling(60, false, 120.), 60.);
        assert_eq!(ceiling(120, false, 60.), 60.);
    }

    #[test]
    fn frames_are_limited_only_under_the_display() {
        assert_eq!(interval(0, false, 120.), None);
        assert_eq!(interval(60, false, 59.94), None);
        assert_eq!(interval(30, false, 60.).map(|d| d.as_millis()), Some(33));
    }

    #[test]
    fn every_pick_is_a_stored_value() {
        let values = CHOICES.iter().find(|c| c.0 == FRAMES).unwrap().1;
        assert!(rates(240).all(|r| values.contains(&r.to_string().as_str())));
        assert_eq!(rates(90).collect::<Vec<_>>(), [30, 60, 90]);
    }
}
