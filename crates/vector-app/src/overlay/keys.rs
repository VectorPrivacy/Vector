//! Physical keys by their W3C `code`, shared with the Linux Mini App helper.

/// The W3C `code` of an evdev key, for the keys a shortcut uses.
pub fn evdev_code(key: u32) -> Option<&'static str> {
    const LETTERS: [(u32, &str); 26] = [
        (30, "KeyA"), (48, "KeyB"), (46, "KeyC"), (32, "KeyD"), (18, "KeyE"), (33, "KeyF"), (34, "KeyG"), (35, "KeyH"), (23, "KeyI"),
        (36, "KeyJ"), (37, "KeyK"), (38, "KeyL"), (50, "KeyM"), (49, "KeyN"), (24, "KeyO"), (25, "KeyP"), (16, "KeyQ"), (19, "KeyR"),
        (31, "KeyS"), (20, "KeyT"), (22, "KeyU"), (47, "KeyV"), (17, "KeyW"), (45, "KeyX"), (21, "KeyY"), (44, "KeyZ"),
    ];
    Some(match key {
        41 => "Backquote",
        2..=10 => ["Digit1", "Digit2", "Digit3", "Digit4", "Digit5", "Digit6", "Digit7", "Digit8", "Digit9"][(key - 2) as usize],
        11 => "Digit0",
        12 => "Minus",
        13 => "Equal",
        15 => "Tab",
        26 => "BracketLeft",
        27 => "BracketRight",
        43 => "Backslash",
        39 => "Semicolon",
        40 => "Quote",
        51 => "Comma",
        52 => "Period",
        53 => "Slash",
        57 => "Space",
        59..=68 => ["F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10"][(key - 59) as usize],
        87 => "F11",
        88 => "F12",
        k => return LETTERS.iter().find(|(n, _)| *n == k).map(|(_, c)| *c),
    })
}
