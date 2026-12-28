//! Which buttons do what. A always clicks and the sticks always move and scroll; the rest are
//! the device's to choose, one button or two held together.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};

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
    Shot,
    /// Held, so it can share the screenshot's button.
    Clip,
}

impl PadAction {
    pub const ALL: [PadAction; 10] = [
        PadAction::Overlay,
        PadAction::Menu,
        PadAction::Back,
        PadAction::Keyboard,
        PadAction::Previous,
        PadAction::Next,
        PadAction::Switcher,
        PadAction::Enter,
        PadAction::Shot,
        PadAction::Clip,
    ];

    /// Those this platform has.
    pub fn listed() -> impl Iterator<Item = PadAction> {
        Self::ALL.into_iter().filter(|a| *a != PadAction::Clip || crate::capture::REPLAY)
    }

    /// Done to the game in front, whatever has the pointer.
    pub fn captures(self) -> bool {
        matches!(self, PadAction::Shot | PadAction::Clip)
    }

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
            PadAction::Shot => "shot",
            PadAction::Clip => "clip",
        }
    }

    fn default(self) -> u32 {
        match self {
            PadAction::Overlay => VIEW | START,
            PadAction::Menu => X,
            PadAction::Back => B,
            PadAction::Keyboard => Y,
            PadAction::Previous => LB,
            PadAction::Next => RB,
            PadAction::Switcher => START,
            PadAction::Enter => VIEW,
            PadAction::Shot | PadAction::Clip => SHARE,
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
            PadAction::Shot => crate::t::keys_game_shot(),
            PadAction::Clip => crate::t::keys_game_clip(),
        }
    }
}

/// The two small buttons, which games press least and mind waiting for least.
const SMALL: u32 = VIEW | START;

const STORE_KEY: &str = "padbinds";

/// A button mask per action; 0 is unbound.
#[derive(Clone, Debug)]
pub struct Binds {
    masks: [u32; 10],
    /// What stands in for [`SHARE`] on the controller in hand.
    share: u32,
}

impl Default for Binds {
    fn default() -> Self {
        Binds { masks: PadAction::ALL.map(PadAction::default), share: SHARE }
    }
}

/// The buttons that capture on `pad`: Create is PlayStation's own Share, and a controller without
/// one takes two that no game pairs.
fn share_of(pad: &Pad) -> u32 {
    match pad.kind {
        _ if pad.share => SHARE,
        Kind::PlayStation => VIEW,
        Kind::None if !cfg!(windows) => SHARE,
        _ => VIEW | RB,
    }
}

/// The Overlay's buttons and the captures', for pages to be kept from: they open on other threads.
static KEPT: [AtomicU32; 3] = [AtomicU32::new(VIEW | START), AtomicU32::new(0), AtomicU32::new(0)];

/// The combinations games don't get, as the web's standard gamepad numbers them: every button of
/// each, then those worth holding back until it is known whether the rest follow.
pub fn kept_buttons() -> Vec<(Vec<u8>, Vec<u8>)> {
    const WEB: [(u32, u8); 14] =
        [(A, 0), (B, 1), (X, 2), (Y, 3), (LB, 4), (RB, 5), (VIEW, 8), (START, 9), (L3, 10), (R3, 11), (UP, 12), (DOWN, 13), (LEFT, 14), (RIGHT, 15)];
    let web = |mask: u32| WEB.iter().filter(|w| mask & w.0 != 0).map(|w| w.1).collect::<Vec<_>>();
    let [summon, shot, clip] = [0, 1, 2].map(|i| KEPT[i].load(Ordering::Relaxed));
    let mut kept = vec![(web(summon), web(summon))];
    kept.extend([shot, clip].into_iter().filter(|m| m.count_ones() == 2).map(|m| (web(m), web(m & SMALL))));
    kept.dedup();
    kept
}

/// How many of a controller's actions `query` finds, in lower case. Its own words find them all.
pub fn matching(query: &str) -> usize {
    if !super::SUPPORTED {
        return 0;
    }
    let all = format!("{} {}", crate::t::keys_pad_title(), crate::t::keys_pad_title_keys()).to_lowercase().contains(query);
    PadAction::listed().filter(|a| all || a.label().to_lowercase().contains(query)).count()
}

impl Binds {
    pub fn load() -> Self {
        let stored: HashMap<String, u32> =
            crate::backend::device::get(STORE_KEY).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        let masks = PadAction::ALL.map(|a| stored.get(a.id()).copied().filter(|m| Self::allowed(*m) || *m == 0).unwrap_or_else(|| a.default()));
        let binds = Binds { masks, share: share_of(&Pad::default()) };
        binds.announce();
        binds
    }

    pub fn save(&self) {
        self.announce();
        let changed: HashMap<&str, u32> =
            PadAction::ALL.into_iter().zip(self.masks).filter(|(a, mask)| *mask != a.default()).map(|(a, mask)| (a.id(), mask)).collect();
        match serde_json::to_string(&changed) {
            Ok(json) if !changed.is_empty() => crate::backend::device::set(STORE_KEY, json),
            _ => crate::backend::device::set(STORE_KEY, ""),
        }
    }

    /// Tells the readers and the open games which buttons are taken.
    pub fn announce(&self) {
        source::share(self.masks.iter().any(|m| m & SHARE != 0));
        let kept = [PadAction::Overlay, PadAction::Shot, PadAction::Clip].map(|a| self.get(a));
        if (0..3).fold(false, |new, i| KEPT[i].swap(kept[i], Ordering::Relaxed) != kept[i] || new) {
            #[cfg(any(target_os = "linux", windows, target_os = "macos"))]
            crate::miniapp::pads_rebound();
        }
    }

    /// Puts the captures where `pad` has a button for them. True if that moved them.
    pub fn fit(&mut self, pad: &Pad) -> bool {
        pad.kind != Kind::None && std::mem::replace(&mut self.share, share_of(pad)) != self.share
    }

    /// Whether the controller in hand has a Share button.
    pub fn shares(&self) -> bool {
        self.share == SHARE
    }

    pub fn is_default(&self) -> bool {
        self.masks == Binds::default().masks
    }

    fn allowed(mask: u32) -> bool {
        mask & A == 0 && (1..=2).contains(&mask.count_ones())
    }

    pub fn get(&self, action: PadAction) -> u32 {
        match self.masks[action as usize] {
            _ if action == PadAction::Clip && !crate::capture::REPLAY => 0,
            SHARE => self.share,
            mask => mask,
        }
    }

    /// Binds `mask`, taking it from whoever held it. A tap and a hold can share theirs.
    pub fn set(&mut self, action: PadAction, mask: u32) {
        if !Self::allowed(mask) {
            return;
        }
        for other in PadAction::ALL {
            // One button may capture in a game and do something else in Vector, as Create does.
            let apart = mask.count_ones() == 1 && action.captures() != other.captures() && ![action, other].contains(&PadAction::Overlay);
            if self.get(other) == mask && !apart && !(action.captures() && other.captures()) {
                self.masks[other as usize] = 0;
            }
        }
        self.masks[action as usize] = if action.captures() && mask == self.share { SHARE } else { mask };
    }

    pub fn clear(&mut self, action: PadAction) {
        self.masks[action as usize] = 0;
    }

    /// The action on `bit` alone, Vector's own before a capture.
    pub fn single(&self, bit: u32) -> Option<PadAction> {
        PadAction::ALL.into_iter().find(|a| self.get(*a) == bit)
    }

    pub fn pairs(&self) -> impl Iterator<Item = (PadAction, u32)> + '_ {
        PadAction::ALL.into_iter().map(|a| (a, self.get(a))).filter(|(_, m)| m.count_ones() == 2)
    }

    /// Buttons that are half of a pair, so alone they wait for their release. A capture's bumper
    /// doesn't, or changing channel would lag.
    pub fn chorded(&self) -> u32 {
        self.pairs().fold(0, |all, (a, m)| all | if a.captures() { m & SMALL } else { m })
    }
}

/// What a button is called on this kind of controller.
pub fn button_name(bit: u32, kind: Kind) -> &'static str {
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
        (SHARE, Nintendo) => "Capture", // i18n-exempt: as printed
        (SHARE, _) => "Share", // i18n-exempt: as printed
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
pub fn button_ink(bit: u32, kind: Kind) -> Option<[u8; 3]> {
    match (kind, bit) {
        (Kind::Xbox, A) => Some([122, 196, 62]),
        (Kind::Xbox, B) => Some([226, 74, 58]),
        (Kind::Xbox, X) => Some([52, 168, 226]),
        (Kind::Xbox, Y) => Some([240, 206, 52]),
        _ => None,
    }
}

/// The buttons in `mask`, in the order they are named.
pub fn bits(mask: u32) -> impl Iterator<Item = u32> {
    (0..17).map(|i| 1u32 << i).filter(move |b| mask & b != 0)
}

pub fn mask_name(mask: u32, kind: Kind) -> String {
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

    #[test]
    fn captures_follow_the_controller_and_share_one_button() {
        let on = |kind, share| {
            let mut b = Binds::default();
            b.fit(&Pad { kind, share, ..Pad::default() });
            b
        };
        let captures = |b: &Binds| (b.get(PadAction::Shot), b.get(PadAction::Clip));
        assert_eq!(captures(&on(Kind::Xbox, true)), (SHARE, SHARE));
        assert_eq!(captures(&on(Kind::Xbox, false)), (VIEW | RB, VIEW | RB));
        assert_eq!(on(Kind::Xbox, false).chorded(), VIEW | START);
        let ps = on(Kind::PlayStation, false);
        assert_eq!((captures(&ps), ps.single(VIEW)), ((VIEW, VIEW), Some(PadAction::Enter)));

        let mut b = on(Kind::Xbox, false);
        b.set(PadAction::Clip, L3);
        assert_eq!(captures(&b), (VIEW | RB, L3));
        b.set(PadAction::Clip, VIEW | RB);
        assert_eq!(b.masks, Binds::default().masks);
        b.set(PadAction::Overlay, VIEW | RB);
        assert_eq!((captures(&b), b.get(PadAction::Overlay)), ((0, 0), VIEW | RB));
    }
}
