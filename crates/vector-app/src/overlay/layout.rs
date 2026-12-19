//! Where the overlay's widgets sit over a game: twelve snap spots anyone can use, free placement
//! and the finer settings for Full Premium Access, saved per game or for every game.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// The device setting the overlay's choices live under.
const STORE_KEY: &str = "game_overlay";

/// Space kept between a widget and the game's edge, and between stacked widgets.
pub const MARGIN: f32 = 16.;
pub const GAP: f32 = 10.;

/// A place on the game's edge: the four corners and each edge's thirds, clockwise from the top
/// left. A widget anchors by its own matching corner or edge middle, so it grows away from the
/// edge it sits on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Spot(pub u8);

impl Spot {
    pub const TOP_LEFT: Spot = Spot(0);
    pub const TOP_RIGHT: Spot = Spot(3);
    pub const BOTTOM_RIGHT: Spot = Spot(6);
    pub const BOTTOM_LEFT: Spot = Spot(9);
    pub const COUNT: u8 = 12;

    pub fn all() -> impl Iterator<Item = Spot> {
        (0..Self::COUNT).map(Spot)
    }

    pub fn is_corner(self) -> bool {
        self.0.is_multiple_of(3)
    }

    /// Which edge it is on, for an edge third: 0 top, 1 right, 2 bottom, 3 left.
    fn side(self) -> u8 {
        self.0 / 3
    }

    /// Where on the game it sits, as fractions of its width and height.
    pub fn at(self) -> (f32, f32) {
        let k = self.0 % 3;
        let third = |n: u8| n as f32 / 3.;
        match (self.side(), k) {
            (0, 0) => (0., 0.),
            (0, k) => (third(k), 0.),
            (1, 0) => (1., 0.),
            (1, k) => (1., third(k)),
            (2, 0) => (1., 1.),
            (2, k) => (third(3 - k), 1.),
            (3, 0) => (0., 1.),
            (_, k) => (0., third(3 - k)),
        }
    }

    /// Widgets on the top half grow down, the rest up; side thirds centre on their spot.
    pub fn grows_down(self) -> bool {
        self.at().1 < 0.5
    }

    /// Horizontal on the top and bottom thirds, vertical on the corners and sides.
    pub fn horizontal(self) -> bool {
        !self.is_corner() && matches!(self.side(), 0 | 2)
    }

    /// The nearest corner: big widgets and small games keep to the corners.
    pub fn corner(self) -> Spot {
        let (x, y) = self.at();
        match (x >= 0.5, y >= 0.5) {
            (false, false) => Spot::TOP_LEFT,
            (true, false) => Spot::TOP_RIGHT,
            (true, true) => Spot::BOTTOM_RIGHT,
            (false, true) => Spot::BOTTOM_LEFT,
        }
    }

    /// The spot nearest a widget of `size` whose top left is at `origin`, in an `area`.
    pub fn nearest(origin: (f32, f32), size: (f32, f32), area: (f32, f32), corners_only: bool) -> Spot {
        let centre = (origin.0 + size.0 / 2., origin.1 + size.1 / 2.);
        Spot::all()
            .filter(|s| !corners_only || s.is_corner())
            .min_by(|a, b| {
                let d = |s: &Spot| {
                    let o = place_one(*s, size, area);
                    let c = (o.0 + size.0 / 2., o.1 + size.1 / 2.);
                    (c.0 - centre.0).powi(2) + (c.1 - centre.1).powi(2)
                };
                d(a).total_cmp(&d(b))
            })
            .unwrap_or(Spot::TOP_LEFT)
    }
}

/// The top left of a widget (or a stack of them) of `size` at `spot`, kept inside `area`.
pub fn place_one(spot: Spot, size: (f32, f32), area: (f32, f32)) -> (f32, f32) {
    let (fx, fy) = spot.at();
    let x = match fx {
        f if f <= 0. => MARGIN,
        f if f >= 1. => area.0 - MARGIN - size.0,
        f => area.0 * f - size.0 / 2.,
    };
    let y = match fy {
        f if f <= 0. => MARGIN,
        f if f >= 1. => area.1 - MARGIN - size.1,
        f => area.1 * f - size.1 / 2.,
    };
    clamp((x, y), size, area)
}

pub fn clamp(o: (f32, f32), size: (f32, f32), area: (f32, f32)) -> (f32, f32) {
    let hi = |a: f32, s: f32| (a - MARGIN - s).max(MARGIN);
    (o.0.clamp(MARGIN.min(hi(area.0, size.0)), hi(area.0, size.0)), o.1.clamp(MARGIN.min(hi(area.1, size.1)), hi(area.1, size.1)))
}

/// Where a widget goes: a snap spot, or (Full Premium) anywhere, as fractions of the game.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Place {
    Spot(Spot),
    Free(f32, f32),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Orient {
    #[default]
    Auto,
    Vertical,
    Horizontal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Widget {
    /// Who is in your call, while you are in one.
    Roster,
    /// Messages and invites while the overlay is closed.
    Toasts,
    /// A chat pinned over the game (Full Premium).
    Chat,
}

impl Widget {
    pub const ALL: [Widget; 3] = [Widget::Roster, Widget::Toasts, Widget::Chat];

    fn default_spot(self) -> Spot {
        match self {
            Widget::Roster => Spot::TOP_LEFT,
            Widget::Toasts => Spot::TOP_RIGHT,
            Widget::Chat => Spot::BOTTOM_LEFT,
        }
    }

    /// Too big for an edge third: it would cover the middle of the game.
    pub fn big(self) -> bool {
        matches!(self, Widget::Chat)
    }

    /// Shown only once pinned, which is a Full Premium choice.
    pub fn pinned_only(self) -> bool {
        matches!(self, Widget::Chat)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cfg {
    pub on: bool,
    pub place: Place,
    pub orient: Orient,
    /// 0 small, 1 medium, 2 large.
    pub size: u8,
    /// Percent.
    pub opacity: u8,
    pub names: bool,
}

impl Cfg {
    fn default_for(w: Widget) -> Self {
        Cfg { on: !w.pinned_only(), place: Place::Spot(w.default_spot()), orient: Orient::Auto, size: 1, opacity: 100, names: true }
    }

    /// What a free account gets of this: spots only, the default look.
    fn free(mut self, w: Widget) -> Self {
        if let Place::Free(x, y) = self.place {
            // A spot near where it was, for a layout made while premium.
            self.place = Place::Spot(Spot::nearest((x * 1000., y * 1000.), (200., 120.), (1000., 1000.), w.big()));
        }
        if w.pinned_only() {
            self.on = false;
        }
        Cfg { orient: Orient::Auto, size: 1, opacity: 100, names: true, ..self }
    }

    /// Laid out vertically, at `spot` when it has one.
    pub fn vertical(&self) -> bool {
        match (self.orient, self.place) {
            (Orient::Vertical, _) => true,
            (Orient::Horizontal, _) => false,
            (Orient::Auto, Place::Spot(s)) => !s.horizontal(),
            (Orient::Auto, Place::Free(..)) => true,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Layout {
    #[serde(default)]
    widgets: HashMap<Widget, Cfg>,
    /// The chat a pinned Chat widget shows.
    #[serde(default)]
    pub chat: Option<String>,
}

impl Layout {
    pub fn get(&self, w: Widget) -> Cfg {
        self.widgets.get(&w).copied().unwrap_or_else(|| Cfg::default_for(w))
    }

    pub fn set(&mut self, w: Widget, cfg: Cfg) {
        self.widgets.insert(w, cfg);
    }

    /// What shows for an account at `premium`: free accounts keep their spots and toggles, and
    /// the finer choices made while premium wait until it returns.
    pub fn effective(&self, premium: bool, corners_only: bool) -> Layout {
        let mut out = Layout { widgets: HashMap::new(), chat: self.chat.clone() };
        for w in Widget::ALL {
            let mut cfg = self.get(w);
            if !premium {
                cfg = cfg.free(w);
            }
            if let Place::Spot(s) = cfg.place
                && (corners_only || w.big())
            {
                cfg.place = Place::Spot(s.corner());
            }
            out.widgets.insert(w, cfg);
        }
        out
    }
}

/// Where each shown widget of `sizes` goes in an `area`: those sharing a spot stack, the
/// first nearest the edge.
pub fn arrange(layout: &Layout, sizes: &[(Widget, (f32, f32))], area: (f32, f32)) -> Vec<(Widget, (f32, f32))> {
    let mut out = Vec::new();
    let mut by_spot: Vec<(Spot, Vec<(Widget, (f32, f32))>)> = Vec::new();
    for &(w, size) in sizes {
        let cfg = layout.get(w);
        match cfg.place {
            Place::Free(fx, fy) => out.push((w, clamp((fx * area.0, fy * area.1), size, area))),
            Place::Spot(s) => match by_spot.iter_mut().find(|(spot, _)| *spot == s) {
                Some((_, v)) => v.push((w, size)),
                None => by_spot.push((s, vec![(w, size)])),
            },
        }
    }
    for (spot, group) in by_spot {
        let total = (
            group.iter().map(|(_, s)| s.0).fold(0f32, f32::max),
            group.iter().map(|(_, s)| s.1).sum::<f32>() + GAP * (group.len() - 1) as f32,
        );
        let block = place_one(spot, total, area);
        let right = spot.at().0 >= 1.;
        let centre = spot.at().0 > 0. && spot.at().0 < 1.;
        let mut y = if spot.grows_down() || !spot.is_corner() && spot.at().1 > 0. && spot.at().1 < 1. { block.1 } else { block.1 + total.1 };
        let down = spot.grows_down() || spot.at().1 > 0. && spot.at().1 < 1.;
        for (w, size) in group {
            let x = if right {
                block.0 + total.0 - size.0
            } else if centre {
                block.0 + (total.0 - size.0) / 2.
            } else {
                block.0
            };
            if down {
                out.push((w, (x, y)));
                y += size.1 + GAP;
            } else {
                y -= size.1;
                out.push((w, (x, y)));
                y -= GAP;
            }
        }
    }
    out
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Replay {
    pub on: bool,
    /// Seconds kept.
    pub secs: u32,
    /// 0 720p30, 1 1080p60, 2 1440p60.
    pub quality: u8,
    pub game_audio: bool,
    pub mic: bool,
}

impl Default for Replay {
    fn default() -> Self {
        Replay { on: false, secs: 30, quality: 1, game_audio: true, mic: false }
    }
}

impl Replay {
    pub const LENGTHS: [u32; 5] = [15, 30, 60, 120, 300];
    pub const QUALITIES: [&'static str; 3] = ["720p30", "1080p60", "1440p60"]; // i18n-exempt: video modes

    /// [`Replay::bytes`] in whole megabytes, as the memory line reads.
    pub fn megabytes(&self) -> u32 {
        (self.bytes() as f64 / 1_000_000.).round() as u32
    }

    /// Encoded bitrate in bits per second.
    pub fn bitrate(&self) -> u64 {
        match self.quality {
            0 => 5_000_000,
            2 => 20_000_000,
            _ => 12_000_000,
        }
    }

    /// What the buffer holds at its fullest, in bytes, audio included.
    pub fn bytes(&self) -> u64 {
        let audio = if self.game_audio || self.mic { 160_000 } else { 0 };
        (self.bitrate() + audio) / 8 * u64::from(self.secs)
    }

    pub fn size(&self) -> (u32, u32, u32) {
        match self.quality {
            0 => (1280, 720, 30),
            2 => (2560, 1440, 60),
            _ => (1920, 1080, 60),
        }
    }
}

/// Everything the overlay keeps on this device.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Saved {
    #[serde(default)]
    pub default: Layout,
    /// Layouts made for one game, by its app id.
    #[serde(default)]
    pub games: HashMap<String, Layout>,
    /// The first-game hint has been used, or seen enough.
    #[serde(default)]
    pub hinted: bool,
    #[serde(default)]
    pub replay: Replay,
    /// The summon shortcut as a physical key: `shift+Backquote` (W3C `code` names).
    #[serde(default)]
    pub hotkey: Option<String>,
    /// Saving a clip and a screenshot, the same way.
    #[serde(default)]
    pub clip_key: Option<String>,
    #[serde(default)]
    pub shot_key: Option<String>,
    #[serde(default)]
    pub show_playing: Option<bool>,
}

impl Saved {
    pub fn load() -> Self {
        crate::backend::device::get(STORE_KEY).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
    }

    pub fn save(&self) {
        if let Ok(s) = serde_json::to_string(self) {
            crate::backend::device::set(STORE_KEY, s);
        }
    }

    pub fn layout_for(&self, game: &str) -> &Layout {
        self.games.get(game).unwrap_or(&self.default)
    }

    pub fn has_own(&self, game: &str) -> bool {
        self.games.contains_key(game)
    }
}

/// The summon shortcut: a physical key and its modifiers, so it stays the key under Esc on
/// every keyboard layout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hotkey {
    pub code: String,
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub cmd: bool,
}

impl Default for Hotkey {
    fn default() -> Self {
        Hotkey { code: "Backquote".into(), shift: true, ctrl: false, alt: false, cmd: false }
    }
}

impl Hotkey {
    pub fn parse(s: &str) -> Option<Hotkey> {
        let mut k = Hotkey { code: String::new(), shift: false, ctrl: false, alt: false, cmd: false };
        for part in s.split('+') {
            match part {
                "shift" => k.shift = true,
                "ctrl" => k.ctrl = true,
                "alt" => k.alt = true,
                "cmd" => k.cmd = true,
                code if !code.is_empty() && k.code.is_empty() => k.code = code.to_string(),
                _ => return None,
            }
        }
        (!k.code.is_empty()).then_some(k)
    }

    pub fn as_str(&self) -> String {
        let mut s = String::new();
        for (on, name) in [(self.ctrl, "ctrl"), (self.alt, "alt"), (self.shift, "shift"), (self.cmd, "cmd")] {
            if on {
                s.push_str(name);
                s.push('+');
            }
        }
        s.push_str(&self.code);
        s
    }

    pub fn matches(&self, code: &str, shift: bool, ctrl: bool, alt: bool, cmd: bool) -> bool {
        self.code == code && self.shift == shift && self.ctrl == ctrl && self.alt == alt && self.cmd == cmd
    }

    /// The keycaps to draw: modifiers by name, the key as a US keyboard prints it.
    pub fn caps(&self) -> Vec<String> {
        let mut v = Vec::new();
        for (on, name) in [(self.ctrl, "Ctrl"), (self.alt, if cfg!(target_os = "macos") { "⌥" } else { "Alt" }), (self.shift, "Shift"), (self.cmd, "⌘")] {
            if on {
                v.push(name.to_string());
            }
        }
        v.push(code_label(&self.code).to_string());
        v
    }
}

/// How a key prints on a US layout, by its W3C `code`.
pub fn code_label(code: &str) -> &str {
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
        "Tab" => "Tab",
        "Space" => "Space",
        c if c.starts_with("Key") && c.len() == 4 => &c[3..],
        c if c.starts_with("Digit") && c.len() == 6 => &c[5..],
        c => c,
    }
}

pub use super::keys::evdev_code;

/// The W3C `code` of a macOS virtual key code, for the keys a shortcut uses.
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
pub fn scan_code(scan: u32) -> Option<&'static str> {
    // Set 1 scan codes match evdev's for the main block.
    evdev_code(scan)
}

pub fn premium() -> bool {
    vector_core::badges::effective_tier() >= 3
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: (f32, f32) = (1280., 720.);

    #[test]
    fn spots_go_clockwise_round_the_edge() {
        let at: Vec<(f32, f32)> = Spot::all().map(Spot::at).collect();
        assert_eq!(at[0], (0., 0.));
        assert_eq!(at[3], (1., 0.));
        assert_eq!(at[6], (1., 1.));
        assert_eq!(at[9], (0., 1.));
        assert!((at[1].0 - 1. / 3.).abs() < 1e-6 && at[1].1 == 0.);
        assert!((at[4].1 - 1. / 3.).abs() < 1e-6 && at[4].0 == 1.);
        assert!((at[7].0 - 2. / 3.).abs() < 1e-6 && at[7].1 == 1.);
        assert!((at[10].1 - 2. / 3.).abs() < 1e-6 && at[10].0 == 0.);
        assert_eq!(Spot::all().filter(|s| s.is_corner()).count(), 4);
    }

    #[test]
    fn a_widget_anchors_by_its_own_corner() {
        let size = (200., 100.);
        assert_eq!(place_one(Spot::TOP_LEFT, size, AREA), (MARGIN, MARGIN));
        assert_eq!(place_one(Spot::TOP_RIGHT, size, AREA), (AREA.0 - MARGIN - 200., MARGIN));
        assert_eq!(place_one(Spot::BOTTOM_RIGHT, size, AREA), (AREA.0 - MARGIN - 200., AREA.1 - MARGIN - 100.));
        let top_third = place_one(Spot(1), size, AREA);
        assert!((top_third.0 + 100. - AREA.0 / 3.).abs() < 1e-3, "edge thirds centre on the spot");
    }

    #[test]
    fn nothing_leaves_the_game() {
        for s in Spot::all() {
            let (x, y) = place_one(s, (500., 300.), (600., 400.));
            assert!(x >= MARGIN - 1e-3 && x + 500. <= 600. - MARGIN + 1e-3 || 500. > 600. - 2. * MARGIN, "{s:?} x {x}");
            assert!(y >= MARGIN - 1e-3 && y + 300. <= 400. - MARGIN + 1e-3 || 300. > 400. - 2. * MARGIN, "{s:?} y {y}");
        }
    }

    #[test]
    fn widgets_sharing_a_spot_stack_away_from_the_edge() {
        let mut l = Layout::default();
        let mut toasts = l.get(Widget::Toasts);
        toasts.place = Place::Spot(Spot::TOP_LEFT);
        l.set(Widget::Toasts, toasts);
        let placed = arrange(&l, &[(Widget::Roster, (180., 120.)), (Widget::Toasts, (300., 80.))], AREA);
        let roster = placed.iter().find(|(w, _)| *w == Widget::Roster).unwrap().1;
        let toast = placed.iter().find(|(w, _)| *w == Widget::Toasts).unwrap().1;
        assert_eq!(roster, (MARGIN, MARGIN));
        assert_eq!(toast, (MARGIN, MARGIN + 120. + GAP));

        let mut bottom = Layout::default();
        for w in [Widget::Roster, Widget::Toasts] {
            let mut c = bottom.get(w);
            c.place = Place::Spot(Spot::BOTTOM_RIGHT);
            bottom.set(w, c);
        }
        let placed = arrange(&bottom, &[(Widget::Roster, (180., 120.)), (Widget::Toasts, (300., 80.))], AREA);
        let roster = placed.iter().find(|(w, _)| *w == Widget::Roster).unwrap().1;
        let toast = placed.iter().find(|(w, _)| *w == Widget::Toasts).unwrap().1;
        assert_eq!(roster.1 + 120., AREA.1 - MARGIN, "the first sits on the edge");
        assert_eq!(toast.1 + 80. + GAP, roster.1, "the next stacks above it");
        assert_eq!(roster.0 + 180., AREA.0 - MARGIN, "right-aligned on a right corner");
    }

    #[test]
    fn free_accounts_keep_spots_and_lose_the_finer_choices() {
        let mut l = Layout::default();
        l.set(Widget::Roster, Cfg { on: true, place: Place::Free(0.9, 0.5), orient: Orient::Horizontal, size: 2, opacity: 40, names: false });
        l.set(Widget::Chat, Cfg { on: true, ..l.get(Widget::Chat) });
        let free = l.effective(false, false);
        let r = free.get(Widget::Roster);
        assert!(matches!(r.place, Place::Spot(_)));
        assert_eq!((r.orient, r.size, r.opacity, r.names), (Orient::Auto, 1, 100, true));
        assert!(!free.get(Widget::Chat).on, "pinning is premium");
        let paid = l.effective(true, false);
        assert_eq!(paid.get(Widget::Roster).place, Place::Free(0.9, 0.5));
        assert!(paid.get(Widget::Chat).on);
    }

    #[test]
    fn big_widgets_and_small_games_keep_to_corners() {
        let mut l = Layout::default();
        l.set(Widget::Chat, Cfg { on: true, place: Place::Spot(Spot(4)), ..l.get(Widget::Chat) });
        l.set(Widget::Roster, Cfg { place: Place::Spot(Spot(1)), ..l.get(Widget::Roster) });
        let e = l.effective(true, false);
        assert_eq!(e.get(Widget::Chat).place, Place::Spot(Spot::TOP_RIGHT));
        assert_eq!(e.get(Widget::Roster).place, Place::Spot(Spot(1)));
        assert_eq!(l.effective(true, true).get(Widget::Roster).place, Place::Spot(Spot::TOP_LEFT));
    }

    #[test]
    fn orientation_follows_the_spot() {
        assert!(!Cfg { place: Place::Spot(Spot(1)), ..Cfg::default_for(Widget::Roster) }.vertical());
        assert!(Cfg { place: Place::Spot(Spot(4)), ..Cfg::default_for(Widget::Roster) }.vertical());
        assert!(Cfg::default_for(Widget::Roster).vertical());
    }

    #[test]
    fn the_nearest_spot_wins_a_drop() {
        assert_eq!(Spot::nearest((1100., 20.), (150., 80.), AREA, false), Spot::TOP_RIGHT);
        assert_eq!(Spot::nearest((400., 600.), (150., 80.), AREA, false), Spot(8));
        assert_eq!(Spot::nearest((400., 600.), (150., 80.), AREA, true), Spot::BOTTOM_LEFT);
    }

    #[test]
    fn hotkeys_round_trip_and_default_to_the_key_under_escape() {
        let k = Hotkey::default();
        assert_eq!(k.as_str(), "shift+Backquote");
        assert_eq!(Hotkey::parse("shift+Backquote"), Some(k.clone()));
        assert_eq!(k.caps(), vec!["Shift".to_string(), "`".to_string()]);
        assert!(k.matches("Backquote", true, false, false, false));
        assert!(!k.matches("Backquote", false, false, false, false));
        assert_eq!(evdev_code(41), Some("Backquote"));
        assert_eq!(mac_code(50), Some("Backquote"));
        assert_eq!(evdev_code(30), Some("KeyA"));
        assert_eq!(Hotkey::parse("ctrl+alt+KeyO").map(|k| k.as_str()), Some("ctrl+alt+KeyO".into()));
    }

    #[test]
    fn replay_memory_follows_length_and_quality() {
        let r = Replay::default();
        assert_eq!(r.secs, 30);
        // 12 Mbps video plus audio for 30 s: about 45 MB.
        let mb = r.bytes() as f64 / 1e6;
        assert!((44.0..47.0).contains(&mb), "{mb}");
        let long = Replay { secs: 300, quality: 2, ..r };
        assert!(long.bytes() > 700_000_000);
    }
}
