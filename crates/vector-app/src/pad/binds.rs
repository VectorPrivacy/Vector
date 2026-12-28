//! Which buttons do what. A always clicks and the sticks always move and scroll; the rest are
//! the device's to choose, one button or two held together.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU16, Ordering};

use gpui::SharedString;

use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PadAction {
    Overlay,
    Menu,
    Back,
    Keyboard,
    Previous,
    Next,
    Switcher,
    Enter,
}

impl PadAction {
    pub const ALL: [PadAction; 8] = [
        PadAction::Overlay,
        PadAction::Menu,
        PadAction::Back,
        PadAction::Keyboard,
        PadAction::Previous,
        PadAction::Next,
        PadAction::Switcher,
        PadAction::Enter,
    ];

    fn id(self) -> &'static str {
        // i18n-exempt: stored names
        match self {
            PadAction::Overlay => "overlay",
            PadAction::Menu => "menu",
            PadAction::Back => "back",
            PadAction::Keyboard => "keyboard",
            PadAction::Previous => "previous",
            PadAction::Next => "next",
            PadAction::Switcher => "switcher",
            PadAction::Enter => "enter",
        }
    }

    fn default(self) -> u16 {
        match self {
            PadAction::Overlay => VIEW | START,
            PadAction::Menu => X,
            PadAction::Back => B,
            PadAction::Keyboard => Y,
            PadAction::Previous => LB,
            PadAction::Next => RB,
            PadAction::Switcher => START,
            PadAction::Enter => VIEW,
        }
    }

    pub fn label(self) -> SharedString {
        match self {
            PadAction::Overlay => crate::t::keys_game_summon(),
            PadAction::Menu => crate::t::keys_pad_menu(),
            PadAction::Back => crate::t::keys_pad_back(),
            PadAction::Keyboard => crate::t::keys_pad_keyboard(),
            PadAction::Previous => crate::t::keys_prev_channel(),
            PadAction::Next => crate::t::keys_next_channel(),
            PadAction::Switcher => crate::t::keys_quick_switcher(),
            PadAction::Enter => crate::t::keys_key_enter(),
        }
    }
}

const STORE_KEY: &str = "padbinds";

/// A button mask per action; 0 is unbound.
#[derive(Clone, PartialEq, Debug)]
pub struct Binds([u16; 8]);

impl Default for Binds {
    fn default() -> Self {
        Binds(PadAction::ALL.map(PadAction::default))
    }
}

/// The Overlay's buttons, for pages to be kept from: they open on other threads.
static SUMMON: AtomicU16 = AtomicU16::new(VIEW | START);

/// The Overlay's buttons as the web's standard gamepad numbers them.
pub fn summon_buttons() -> Vec<u8> {
    const WEB: [(u16, u8); 14] =
        [(A, 0), (B, 1), (X, 2), (Y, 3), (LB, 4), (RB, 5), (VIEW, 8), (START, 9), (L3, 10), (R3, 11), (UP, 12), (DOWN, 13), (LEFT, 14), (RIGHT, 15)];
    let mask = SUMMON.load(Ordering::Relaxed);
    WEB.iter().filter(|w| mask & w.0 != 0).map(|w| w.1).collect()
}

/// How many of a controller's actions `query` finds, in lower case. Its own words find them all.
pub fn matching(query: &str) -> usize {
    if !super::SUPPORTED {
        return 0;
    }
    let all = format!("{} {}", crate::t::keys_pad_title(), crate::t::keys_pad_title_keys()).to_lowercase().contains(query);
    PadAction::ALL.iter().filter(|a| all || a.label().to_lowercase().contains(query)).count()
}

impl Binds {
    pub fn load() -> Self {
        let stored: HashMap<String, u16> =
            crate::backend::device::get(STORE_KEY).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        let binds = Binds(PadAction::ALL.map(|a| stored.get(a.id()).copied().filter(|m| Self::allowed(*m) || *m == 0).unwrap_or_else(|| a.default())));
        SUMMON.store(binds.get(PadAction::Overlay), Ordering::Relaxed);
        binds
    }

    pub fn save(&self) {
        let summon = self.get(PadAction::Overlay);
        if SUMMON.swap(summon, Ordering::Relaxed) != summon {
            #[cfg(any(target_os = "linux", windows, target_os = "macos"))]
            crate::miniapp::pads_rebound();
        }
        let changed: HashMap<&str, u16> =
            PadAction::ALL.iter().filter(|a| self.get(**a) != a.default()).map(|a| (a.id(), self.get(*a))).collect();
        match serde_json::to_string(&changed) {
            Ok(json) if !changed.is_empty() => crate::backend::device::set(STORE_KEY, json),
            _ => crate::backend::device::set(STORE_KEY, ""),
        }
    }

    fn allowed(mask: u16) -> bool {
        mask & A == 0 && (1..=2).contains(&mask.count_ones())
    }

    pub fn get(&self, action: PadAction) -> u16 {
        self.0[action as usize]
    }

    /// Binds `mask`, taking it from whoever held it.
    pub fn set(&mut self, action: PadAction, mask: u16) {
        if !Self::allowed(mask) {
            return;
        }
        self.0.iter_mut().filter(|m| **m == mask).for_each(|m| *m = 0);
        self.0[action as usize] = mask;
    }

    pub fn clear(&mut self, action: PadAction) {
        self.0[action as usize] = 0;
    }

    /// The action on `bit` alone.
    pub fn single(&self, bit: u16) -> Option<PadAction> {
        PadAction::ALL.into_iter().find(|a| self.get(*a) == bit)
    }

    pub fn pairs(&self) -> impl Iterator<Item = (PadAction, u16)> + '_ {
        PadAction::ALL.into_iter().map(|a| (a, self.get(a))).filter(|(_, m)| m.count_ones() == 2)
    }

    /// Buttons that are half of a pair, so alone they wait for their release.
    pub fn chorded(&self) -> u16 {
        self.pairs().fold(0, |all, (_, m)| all | m)
    }
}

/// What a button is called on this kind of controller.
pub fn button_name(bit: u16, kind: Kind) -> &'static str {
    use Kind::{Deck, Nintendo, PlayStation};
    match (bit, kind) {
        (A, PlayStation) => "✕", // i18n-exempt: as printed
        (B, PlayStation) => "○", // i18n-exempt: as printed
        (X, PlayStation) => "□", // i18n-exempt: as printed
        (Y, PlayStation) => "△", // i18n-exempt: as printed
        (A, Nintendo) => "B", // i18n-exempt: as printed
        (B, Nintendo) => "A", // i18n-exempt: as printed
        (X, Nintendo) => "Y", // i18n-exempt: as printed
        (Y, Nintendo) => "X", // i18n-exempt: as printed
        (A, _) => "A", // i18n-exempt: as printed
        (B, _) => "B", // i18n-exempt: as printed
        (X, _) => "X", // i18n-exempt: as printed
        (Y, _) => "Y", // i18n-exempt: as printed
        (LB, PlayStation | Deck) => "L1", // i18n-exempt: as printed
        (RB, PlayStation | Deck) => "R1", // i18n-exempt: as printed
        (LB, Nintendo) => "L", // i18n-exempt: as printed
        (RB, Nintendo) => "R", // i18n-exempt: as printed
        (LB, _) => "LB", // i18n-exempt: as printed
        (RB, _) => "RB", // i18n-exempt: as printed
        (VIEW, PlayStation) => "Create", // i18n-exempt: as printed
        (VIEW, Nintendo) => "−", // i18n-exempt: as printed
        (VIEW, _) => "View", // i18n-exempt: as printed
        (START, PlayStation) => "Options", // i18n-exempt: as printed
        (START, Nintendo) => "+", // i18n-exempt: as printed
        (START, _) => "Menu", // i18n-exempt: as printed
        (L3, _) => "L3", // i18n-exempt: as printed
        (R3, _) => "R3", // i18n-exempt: as printed
        (UP, _) => "D-pad ↑", // i18n-exempt: as printed
        (DOWN, _) => "D-pad ↓", // i18n-exempt: as printed
        (LEFT, _) => "D-pad ←", // i18n-exempt: as printed
        (RIGHT, _) => "D-pad →", // i18n-exempt: as printed
        _ => "?",
    }
}

/// What the left or right trigger is called on this kind of controller.
pub fn trigger_name(right: bool, kind: Kind) -> &'static str {
    match (kind, right) {
        (Kind::PlayStation | Kind::Deck, false) => "L2", // i18n-exempt: as printed
        (Kind::PlayStation | Kind::Deck, true) => "R2", // i18n-exempt: as printed
        (Kind::Nintendo, false) => "ZL", // i18n-exempt: as printed
        (Kind::Nintendo, true) => "ZR", // i18n-exempt: as printed
        (_, false) => "LT", // i18n-exempt: as printed
        (_, true) => "RT", // i18n-exempt: as printed
    }
}

/// The colour a button's letter is printed in, on controllers that colour theirs.
pub fn button_ink(bit: u16, kind: Kind) -> Option<[u8; 3]> {
    match (kind, bit) {
        (Kind::Xbox, A) => Some([122, 196, 62]),
        (Kind::Xbox, B) => Some([226, 74, 58]),
        (Kind::Xbox, X) => Some([52, 168, 226]),
        (Kind::Xbox, Y) => Some([240, 206, 52]),
        _ => None,
    }
}

/// The buttons in `mask`, in the order they are named.
pub fn bits(mask: u16) -> impl Iterator<Item = u16> {
    (0..16).map(|i| 1u16 << i).filter(move |b| mask & b != 0)
}

pub fn mask_name(mask: u16, kind: Kind) -> String {
    bits(mask).map(|b| button_name(b, kind)).collect::<Vec<_>>().join(" + ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_taken_button_leaves_its_old_action_and_a_is_never_given_away() {
        let mut b = Binds::default();
        b.set(PadAction::Back, X);
        assert_eq!((b.get(PadAction::Back), b.get(PadAction::Menu)), (X, 0));
        b.set(PadAction::Back, A);
        b.set(PadAction::Back, LB | RB | Y);
        assert_eq!(b.get(PadAction::Back), X);
        b.set(PadAction::Overlay, L3 | R3);
        assert_eq!(b.chorded(), L3 | R3);
    }
}
