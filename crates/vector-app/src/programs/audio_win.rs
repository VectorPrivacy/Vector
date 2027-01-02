//! A program's own sound for its replay, heard through the loopback a shared window uses.

use std::sync::Weak;

pub use vector_media::calls::share_native::Loopback;
use vector_media::calls::share_native::{RATE, Tree, listen};

use crate::capture::replay::Replay;

/// Starts feeding process `pid`'s sound, and its children's, into `replay`.
pub fn start(pid: u32, replay: Weak<Replay>) -> Option<Loopback> {
    listen(
        Tree::Only(pid),
        move |pcm| {
            let Some(replay) = replay.upgrade() else { return false };
            replay.push_audio(0, RATE, pcm);
            true
        },
        None,
    )
}
