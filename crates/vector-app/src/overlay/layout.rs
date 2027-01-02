//! Where the overlay's widgets sit over a game: twelve snap spots anyone can use, free placement
//! and the finer settings for Full Premium Access, saved per game or for every game.

use std::collections::{BTreeMap, HashMap};

use gpui::SharedString;
use serde::{Deserialize, Serialize};

use super::keys;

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
    #[serde(default)]
    pub background: Backdrop,
}

/// The game behind the open overlay: blurred by `blur` px and shown at `opacity` percent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Backdrop {
    pub blur: u8,
    pub opacity: u8,
}

impl Default for Backdrop {
    fn default() -> Self {
        Backdrop { blur: 0, opacity: 58 }
    }
}

impl Backdrop {
    pub const BLUR: (u8, u8) = (0, 24);
    pub const OPACITY: (u8, u8) = (10, 100);

    /// The veil's darkness over the game.
    pub fn veil(self) -> f32 {
        1. - self.opacity.clamp(Self::OPACITY.0, Self::OPACITY.1) as f32 / 100.
    }
}

impl Layout {
    pub fn get(&self, w: Widget) -> Cfg {
        self.widgets.get(&w).copied().unwrap_or_else(|| Cfg::default_for(w))
    }

    /// Whether `w` stays over the game. A chat counts only when it is `chat`, the one on screen.
    pub fn pinned(&self, w: Widget, chat: Option<&str>, premium: bool) -> bool {
        let cfg = self.get(w);
        let on = if premium { cfg.on } else { cfg.free(w).on };
        on && (w != Widget::Chat || (chat.is_some() && self.chat.as_deref() == chat))
    }

    pub fn set(&mut self, w: Widget, cfg: Cfg) {
        self.widgets.insert(w, cfg);
    }

    /// What shows for an account at `premium`: free accounts keep their spots and toggles, and
    /// the finer choices made while premium wait until it returns.
    pub fn effective(&self, premium: bool, corners_only: bool) -> Layout {
        let mut out = Layout { widgets: HashMap::new(), chat: self.chat.clone(), background: self.background };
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
    let mut taken: Vec<(f32, f32, f32, f32)> = out.iter().map(|&(w, (x, y))| {
        let size = sizes.iter().find(|s| s.0 == w).map_or((0., 0.), |s| s.1);
        (x, y, size.0, size.1)
    }).collect();
    for (spot, group) in by_spot {
        let start = out.len();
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
        // On a narrow game the spots of one edge meet: a stack that would land on another
        // steps past it, away from its own edge, rather than draw over it.
        let rect = |from: usize| {
            let mut r = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
            for &(w, (x, y)) in &out[from..] {
                let size = sizes.iter().find(|s| s.0 == w).map_or((0., 0.), |s| s.1);
                r = (r.0.min(x), r.1.min(y), r.2.max(x + size.0), r.3.max(y + size.1));
            }
            (r.0, r.1, r.2 - r.0, r.3 - r.1)
        };
        let mut mine = rect(start);
        for _ in 0..taken.len() {
            let Some(hit) = taken.iter().find(|o| overlaps(**o, mine)) else { break };
            let dy = if down { hit.1 + hit.3 + GAP - mine.1 } else { hit.1 - GAP - (mine.1 + mine.3) };
            if mine.1 + dy < 0. || mine.1 + mine.3 + dy > area.1 {
                break;
            }
            for (_, (_, y)) in &mut out[start..] {
                *y += dy;
            }
            mine.1 += dy;
        }
        taken.push(mine);
    }
    out
}

fn overlaps(a: (f32, f32, f32, f32), b: (f32, f32, f32, f32)) -> bool {
    a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(from = "StoredReplay")]
pub struct Replay {
    pub on: bool,
    /// Seconds kept.
    pub secs: u32,
    /// The picture's height, one of [`Replay::HEIGHTS`].
    pub height: u32,
    /// One of [`Replay::RATES`].
    pub fps: u32,
}

/// [`Replay`] as saved, which may name one of the old combined `quality` choices instead.
#[derive(Deserialize)]
struct StoredReplay {
    on: bool,
    secs: u32,
    height: Option<u32>,
    fps: Option<u32>,
    quality: Option<u8>,
}

impl From<StoredReplay> for Replay {
    fn from(s: StoredReplay) -> Self {
        let (height, fps) = match s.quality {
            Some(0) => (720, 30),
            Some(2) => (1440, 60),
            _ => (1080, 60),
        };
        Replay { on: s.on, secs: s.secs, height: s.height.unwrap_or(height), fps: s.fps.unwrap_or(fps) }
    }
}

impl Default for Replay {
    fn default() -> Self {
        Replay { on: false, secs: 30, height: 1080, fps: 60 }
    }
}

impl Replay {
    pub const LENGTHS: [u32; 5] = [15, 30, 60, 120, 300];
    pub const HEIGHTS: [u32; 3] = [720, 1080, 1440];
    pub const RATES: [u32; 2] = [30, 60];
    /// The most an account without Full Premium records.
    pub const FREE: (u32, u32) = (720, 30);

    /// What records for an account at `premium`; the saved choice waits until it returns.
    pub fn effective(&self, premium: bool) -> Replay {
        let mut out = self.clone();
        if !premium {
            out.height = out.height.min(Self::FREE.0);
            out.fps = out.fps.min(Self::FREE.1);
        }
        out
    }

    /// "1080p60".
    pub fn label(&self) -> String {
        format!("{}p{}", self.height, self.fps) // i18n-exempt: video modes
    }

    /// [`Replay::bytes`] in whole megabytes, as the memory line reads.
    pub fn megabytes(&self) -> u32 {
        (self.bytes() as f64 / 1_000_000.).round() as u32
    }

    /// Encoded bitrate in bits per second.
    pub fn bitrate(&self) -> u64 {
        match (self.height, self.fps > 30) {
            (..=720, false) => 5_000_000,
            (..=720, true) => 7_500_000,
            (..=1080, false) => 8_000_000,
            (..=1080, true) => 12_000_000,
            (_, false) => 13_000_000,
            (_, true) => 20_000_000,
        }
    }

    /// What the buffer holds at its fullest, in bytes.
    pub fn bytes(&self) -> u64 {
        self.bitrate() / 8 * u64::from(self.secs)
    }

    #[cfg_attr(not(any(target_os = "linux", target_os = "macos", windows)), allow(dead_code))]
    pub fn size(&self) -> (u32, u32, u32) {
        (self.height * 16 / 9, self.height, self.fps)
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
    /// Each Wayland game's window as the desktop remembers it for capture, by label.
    #[serde(default)]
    pub casts: BTreeMap<String, String>,
    /// No overlay over any game on this computer.
    #[serde(default)]
    pub off: bool,
    /// Games without one, by key, each with the package hash it also went by.
    #[serde(default)]
    pub off_games: BTreeMap<String, Option<String>>,
    /// Games that have had one, by key, with their names: what Settings can list.
    #[serde(default)]
    pub seen: BTreeMap<String, String>,
}

impl Saved {
    pub fn load() -> Self {
        let mut saved: Self = crate::backend::device::get(STORE_KEY).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        saved.drop_chatless_pins();
        saved
    }

    /// Forgets a pinned id that names a game seat rather than a chat.
    fn drop_chatless_pins(&mut self) {
        for l in self.games.values_mut().chain([&mut self.default]) {
            l.chat = l.chat.take().filter(|c| crate::miniapp::presence::chat_of(c).is_some());
        }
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

    /// Whether the overlay was turned off for the game going by any of `keys`.
    pub fn is_off(&self, keys: &[&str]) -> bool {
        self.off_games.iter().any(|(k, hash)| keys.iter().any(|x| x == k || hash.as_deref() == Some(*x)))
    }

    /// Whether the game going by any of `keys` gets an overlay.
    pub fn covers(&self, keys: &[&str]) -> bool {
        !self.off && !self.is_off(keys)
    }

    /// Turns game `key`'s overlay on or off; `hash` is its package, where it has one.
    pub fn switch(&mut self, key: &str, hash: Option<&str>, name: &str, on: bool) {
        self.note(key, name);
        let hash = hash.filter(|h| !h.is_empty() && *h != key);
        if on {
            self.off_games.retain(|k, h| {
                ![Some(key), hash].into_iter().flatten().any(|x| x == k || h.as_deref() == Some(x))
            });
        } else {
            self.off_games.insert(key.to_string(), hash.map(str::to_string));
        }
    }

    /// Remembers a game by name: whether that changed anything.
    pub fn note(&mut self, key: &str, name: &str) -> bool {
        if self.seen.get(key).is_some_and(|n| n == name) {
            return false;
        }
        self.seen.insert(key.to_string(), name.to_string());
        true
    }

    pub fn forget(&mut self, key: &str) {
        self.seen.remove(key);
        self.off_games.remove(key);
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

/// A Linux session drawn by a Wayland compositor.
pub fn wayland_session() -> bool {
    cfg!(target_os = "linux") && std::env::var_os("WAYLAND_DISPLAY").is_some()
}

impl Default for Hotkey {
    fn default() -> Self {
        // The key under Escape: with Shift beside it on a Mac and on Linux (GNOME and KDE both
        // take Alt+` to cycle an app's windows, before any game sees it), with Alt under the
        // thumb elsewhere.
        let shifted = cfg!(any(target_os = "macos", target_os = "linux"));
        // A Wayland desktop takes its shortcut from every window: with Ctrl, the key still types.
        Hotkey { code: keys::BACKQUOTE.into(), shift: shifted, ctrl: wayland_session(), alt: !shifted, cmd: false }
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

    /// The keycaps to draw, as the Keybinds page draws them: the key as a US keyboard prints it.
    pub fn caps(&self) -> Vec<SharedString> {
        let names: [(bool, SharedString); 4] = if cfg!(target_os = "macos") {
            [(self.ctrl, "⌃".into()), (self.alt, "⌥".into()), (self.shift, "⇧".into()), (self.cmd, "⌘".into())]
        } else {
            [(self.ctrl, crate::t::keys_key_ctrl()), (self.alt, crate::t::keys_key_alt()), (self.shift, crate::t::keys_key_shift()), (self.cmd, crate::t::keys_key_win())]
        };
        let mut v: Vec<SharedString> = names.into_iter().filter(|(on, _)| *on).map(|(_, n)| n).collect();
        v.push(code_label(&self.code));
        v
    }
}

/// How a key prints on a US layout, by its W3C `code`.
pub fn code_label(code: &str) -> SharedString {
    match code {
        keys::TAB => crate::t::keys_key_tab(),
        keys::SPACE => crate::t::keys_key_space(),
        c => SharedString::from(keys::us_print(c).to_string()),
    }
}



pub fn premium() -> bool {
    vector_core::badges::effective_tier() >= 3
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: (f32, f32) = (1280., 720.);

    #[test]
    fn a_pin_button_reads_what_stays_over_the_game() {
        let mut l = Layout::default();
        assert!(l.pinned(Widget::Roster, None, true), "the call roster stays unless unpinned");
        l.set(Widget::Roster, Cfg { on: false, ..l.get(Widget::Roster) });
        assert!(!l.pinned(Widget::Roster, None, true));
        l.set(Widget::Chat, Cfg { on: true, ..l.get(Widget::Chat) });
        l.chat = Some("a".into());
        assert!(l.pinned(Widget::Chat, Some("a"), true));
        assert!(!l.pinned(Widget::Chat, Some("b"), true), "another chat is not the pinned one");
        assert!(!l.pinned(Widget::Chat, Some("a"), false), "a pinned chat needs Premium");
    }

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
    fn on_a_narrow_game_one_edges_stacks_step_past_each_other() {
        let mut l = Layout::default();
        for (w, spot) in [(Widget::Roster, Spot::TOP_LEFT), (Widget::Toasts, Spot::TOP_RIGHT)] {
            let mut c = l.get(w);
            c.place = Place::Spot(spot);
            l.set(w, c);
        }
        let sizes = [(Widget::Roster, (200., 120.)), (Widget::Toasts, (300., 70.))];
        let at = |placed: &[(Widget, (f32, f32))], w: Widget| placed.iter().find(|p| p.0 == w).unwrap().1;
        let wide = arrange(&l, &sizes, AREA);
        assert_eq!(at(&wide, Widget::Toasts).1, MARGIN, "room enough: both keep the top");
        let phone = arrange(&l, &sizes, (420., 860.));
        let (roster, toast) = (at(&phone, Widget::Roster), at(&phone, Widget::Toasts));
        assert_eq!(roster, (MARGIN, MARGIN));
        assert_eq!(toast.1, MARGIN + 120. + GAP, "the second stack steps below the first");
        assert_eq!(toast.0 + 300., 420. - MARGIN, "and keeps its own side");

        for w in [Widget::Roster, Widget::Toasts] {
            let mut c = l.get(w);
            c.place = Place::Spot(if w == Widget::Roster { Spot::BOTTOM_LEFT } else { Spot::BOTTOM_RIGHT });
            l.set(w, c);
        }
        let phone = arrange(&l, &sizes, (420., 860.));
        let (roster, toast) = (at(&phone, Widget::Roster), at(&phone, Widget::Toasts));
        assert_eq!(roster.1 + 120., 860. - MARGIN);
        assert_eq!(toast.1 + 70. + GAP, roster.1, "on the bottom edge it steps up");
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
        let want = if cfg!(any(target_os = "macos", target_os = "linux")) { "shift+Backquote" } else { "alt+Backquote" };
        assert_eq!(k.as_str(), want);
        assert_eq!(Hotkey::parse(want), Some(k.clone()));
        assert_eq!(k.caps().len(), 2);
        assert_eq!(k.caps()[1].as_ref(), "`");
        assert!(k.shift != k.alt && !k.ctrl && !k.cmd);
        assert_eq!(keys::evdev_code(41), Some("Backquote"));
        assert_eq!(keys::mac_code(50), Some("Backquote"));
        assert_eq!(keys::evdev_code(30), Some("KeyA"));
        assert_eq!(Hotkey::parse("ctrl+alt+KeyO").map(|k| k.as_str()), Some("ctrl+alt+KeyO".into()));
    }

    #[test]
    fn replay_memory_follows_length_and_quality() {
        let r = Replay::default();
        assert_eq!(r.secs, 30);
        // 12 Mbps for 30 s: 45 MB.
        let mb = r.bytes() as f64 / 1e6;
        assert!((44.0..47.0).contains(&mb), "{mb}");
        let long = Replay { secs: 300, height: 1440, ..r };
        assert!(long.bytes() > 700_000_000);
    }

    #[test]
    fn old_quality_choices_carry_over() {
        for (quality, size) in [(0, (1280, 720, 30)), (1, (1920, 1080, 60)), (2, (2560, 1440, 60))] {
            let r: Replay = serde_json::from_str(&format!(r#"{{"on":true,"secs":60,"quality":{quality}}}"#)).unwrap();
            assert_eq!(r.size(), size);
        }
        let mixed = Replay { height: 720, fps: 60, ..Replay::default() };
        assert_eq!(serde_json::from_str::<Replay>(&serde_json::to_string(&mixed).unwrap()).unwrap(), mixed);
    }

    #[test]
    fn without_premium_a_clip_records_at_720p30_and_keeps_the_choice() {
        let saved = Replay { height: 1440, fps: 60, ..Replay::default() };
        assert_eq!(saved.effective(false).size(), (1280, 720, 30));
        assert_eq!(saved.effective(true), saved);
        assert_eq!(saved.height, 1440);
    }
}

#[cfg(test)]
mod switch_tests {
    use super::Saved;

    #[test]
    fn a_game_turned_off_stays_off_under_either_of_its_names_until_turned_on() {
        let mut s = Saved::default();
        s.switch("snake", Some("abc"), "Snake", false);
        assert!(!s.covers(&["snake", "snake"]));
        assert!(!s.covers(&["abc", "abc"]), "opened before the store knew it");
        assert!(!s.covers(&["def", "snake"]), "updated since");
        assert!(s.covers(&["steam:1", "steam:1"]));
        s.switch("abc", None, "Snake", true);
        assert!(s.covers(&["snake", "abc"]));
    }

    #[test]
    fn the_main_switch_covers_nothing_and_keeps_each_games_choice() {
        let mut s = Saved::default();
        s.switch("steam:1", None, "A", false);
        s.off = true;
        assert!(!s.covers(&["steam:2"]));
        s.off = false;
        assert!(s.covers(&["steam:2"]));
        assert!(!s.covers(&["steam:1"]));
    }

    #[test]
    fn a_pinned_guest_seat_is_forgotten() {
        let mut s = Saved::default();
        s.default.chat = Some(vector_core::xdc_state::invite::guest_chat("TOPIC"));
        s.games.insert("game".into(), super::Layout { chat: Some("npub1abc".into()), ..Default::default() });
        s.drop_chatless_pins();
        assert_eq!(s.default.chat, None);
        assert_eq!(s.games["game"].chat.as_deref(), Some("npub1abc"));
    }

    #[test]
    fn settings_saved_before_the_switch_keep_the_overlay_on() {
        let s: Saved = serde_json::from_str("{}").unwrap();
        assert!(s.covers(&["anything"]));
    }
}
