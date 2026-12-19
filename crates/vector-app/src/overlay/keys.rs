//! Physical keys by their W3C `code`, shared with the Linux Mini App helper.

/// The W3C `code` of an evdev key, for the keys a shortcut uses.
#[cfg_attr(not(windows), allow(dead_code))]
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

/// The W3C `code` of a macOS virtual key code, for the keys a shortcut uses.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn mac_code(key: u16) -> Option<&'static str> {
    const KEYS: [(u16, &str); 47] = [
        (50, "Backquote"), (0, "KeyA"), (11, "KeyB"), (8, "KeyC"), (2, "KeyD"), (14, "KeyE"), (3, "KeyF"), (5, "KeyG"), (4, "KeyH"),
        (34, "KeyI"), (38, "KeyJ"), (40, "KeyK"), (37, "KeyL"), (46, "KeyM"), (45, "KeyN"), (31, "KeyO"), (35, "KeyP"), (12, "KeyQ"),
        (15, "KeyR"), (1, "KeyS"), (17, "KeyT"), (32, "KeyU"), (9, "KeyV"), (13, "KeyW"), (7, "KeyX"), (16, "KeyY"), (6, "KeyZ"),
        (18, "Digit1"), (19, "Digit2"), (20, "Digit3"), (21, "Digit4"), (23, "Digit5"), (22, "Digit6"), (26, "Digit7"), (28, "Digit8"),
        (25, "Digit9"), (29, "Digit0"), (27, "Minus"), (24, "Equal"), (33, "BracketLeft"), (30, "BracketRight"), (42, "Backslash"),
        (41, "Semicolon"), (39, "Quote"), (43, "Comma"), (47, "Period"), (44, "Slash"),
    ];
    match key {
        48 => Some("Tab"),
        49 => Some("Space"),
        10 => Some("IntlBackslash"),
        122 => Some("F1"),
        120 => Some("F2"),
        99 => Some("F3"),
        118 => Some("F4"),
        96 => Some("F5"),
        97 => Some("F6"),
        98 => Some("F7"),
        100 => Some("F8"),
        101 => Some("F9"),
        109 => Some("F10"),
        103 => Some("F11"),
        111 => Some("F12"),
        k => KEYS.iter().find(|(n, _)| *n == k).map(|(_, c)| *c),
    }
}

/// The W3C `code` of a Windows keyboard scan code (set 1), for the keys a shortcut uses.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn scan_code(scan: u32) -> Option<&'static str> {
    // Set 1 scan codes match evdev's for the main block.
    evdev_code(scan)
}

pub const BACKQUOTE: &str = "Backquote";
pub const TAB: &str = "Tab";
pub const SPACE: &str = "Space";

/// How a key prints on a US layout, by its W3C `code`: letters and digits bare, marks as marks.
pub fn us_print(code: &str) -> &str {
    match code {
        "Backquote" => "`",
        "Minus" => "-",
        "Equal" => "=",
        "BracketLeft" => "[",
        "BracketRight" => "]",
        "Backslash" => "\\",
        "Semicolon" => ";",
        "Quote" => "'",
        "Comma" => ",",
        "Period" => ".",
        "Slash" => "/",
        c if c.starts_with("Key") && c.len() == 4 => &c[3..],
        c if c.starts_with("Digit") && c.len() == 6 => &c[5..],
        c => c,
    }
}
