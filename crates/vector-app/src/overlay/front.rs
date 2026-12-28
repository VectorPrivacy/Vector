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

static PROGRAM: Mutex<Option<String>> = Mutex::new(None);

/// The program in front with an overlay over it, if any.
pub fn program(label: Option<String>) {
    set(PROGRAMS, label.is_some());
    *PROGRAM.lock().unwrap_or_else(|e| e.into_inner()) = label;
}

/// The label of a game in front.
pub fn game() -> Option<String> {
    let program = PROGRAM.lock().unwrap_or_else(|e| e.into_inner()).clone();
    program.or_else(|| FRONT.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|k| *k != PROGRAMS).cloned())
}

pub fn any() -> bool {
    !FRONT.lock().unwrap_or_else(|e| e.into_inner()).is_empty()
}
