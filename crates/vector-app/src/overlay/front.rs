//! Whether a game with an overlay is what's in front, as each host reports it: only there is the
//! overlay seen, so only then does a notice go to it.

use std::collections::BTreeSet;
use std::sync::Mutex;

static FRONT: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

/// The program overlays report as one; a Mini App reports by its label.
pub const PROGRAMS: &str = "programs";

pub fn set(key: &str, on: bool) {
    let mut front = FRONT.lock().unwrap_or_else(|e| e.into_inner());
    if on {
        if !front.contains(key) {
            front.insert(key.to_string());
        }
    } else {
        front.remove(key);
    }
}

pub fn any() -> bool {
    !FRONT.lock().unwrap_or_else(|e| e.into_inner()).is_empty()
}
