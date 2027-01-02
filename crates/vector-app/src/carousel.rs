//! A sideways swipe through a spotlight's slides: the card follows the finger with its
//! neighbour beside it, then turns or springs back. Offsets are logical, so right-to-left
//! mirrors itself.

use crate::pull::{Drag, Eased, Step};
use gpui::prelude::*;
use gpui::{AnyElement, Bounds, Pixels, ScrollEvent, Window, div, px};
use std::cell::Cell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::Duration;
use web_time::Instant;

const GAP: f32 = 12.;
/// A release faster than this (px/ms) turns the way it was thrown.
const FLING: f32 = 0.35;
/// A slower release turns once dragged this share of the card.
const FAR: f32 = 0.3;
const SAMPLED: Duration = Duration::from_millis(100);

pub struct Swipe {
    drag: Drag,
    /// The card's offset as a share of its span, positive toward the slide before.
    off: Eased,
    base: f32,
    samples: VecDeque<(Instant, f32)>,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    seen: Rc<Cell<bool>>,
    /// The slide on screen was swiped in, so it has no entrance to play.
    pub arrived: bool,
}

impl Default for Swipe {
    fn default() -> Self {
        Self { drag: Drag::default(), off: Eased::at(0.), base: 0., samples: VecDeque::new(), bounds: Rc::default(), seen: Rc::new(Cell::new(true)), arrived: false }
    }
}

/// What a scroll event did to the card.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Swiped {
    Held,
    /// Let go: `Some(true)` turns to the next slide, `Some(false)` to the one before.
    Released(Option<bool>),
}

impl Swipe {
    /// None for a gesture that isn't the card's, which is left to scroll.
    pub fn feed(&mut self, e: &ScrollEvent, slides: usize, reduced: bool, window: &Window) -> Option<Swiped> {
        let e = crate::pull::logical(e, window);
        let was = self.drag.dragging();
        let step = self.drag.feed_precise(&e, |_| slides > 1)?;
        let now = Instant::now();
        match step {
            Step::Move(dx) => {
                if !was {
                    self.base = self.off.stop();
                    self.samples.clear();
                    self.samples.push_back((now, 0.));
                }
                self.samples.push_back((now, dx));
                while self.samples.len() > 2 && self.samples.front().is_some_and(|(t, _)| now - *t > SAMPLED) {
                    self.samples.pop_front();
                }
                self.off.set((self.base + dx / self.span()).clamp(-1., 1.));
                Some(Swiped::Held)
            }
            Step::End(let_go) => {
                let speed = match (self.samples.front(), self.samples.back()) {
                    (Some(&(t, from)), Some(&(_, to))) => (to - from) / (now.saturating_duration_since(t).as_secs_f32() * 1000.).max(1.),
                    _ => 0.,
                };
                let at = self.off.stop();
                let turn = if let_go { turn(at, speed) } else { None };
                // The slide turned to is where the neighbour was: the offset moves with it.
                if let Some(next) = turn {
                    self.off.set(if next { at + 1. } else { at - 1. });
                    self.arrived = true;
                }
                if reduced {
                    self.off.set(0.);
                } else {
                    self.off.go(0.);
                }
                Some(Swiped::Released(turn))
            }
        }
    }

    fn span(&self) -> f32 {
        f32::from(self.bounds.get().size.width).max(1.) + GAP
    }

    /// Whether a finger is on the card, or a swipe has hold of it.
    pub fn held(&self, window: &Window) -> bool {
        self.drag.dragging() || window.touch_position().is_some_and(|at| self.bounds.get().contains(&at))
    }

    /// Whether any of the card was in view when last laid out. Turning it unseen would redraw the
    /// page for nobody.
    pub fn seen(&self) -> bool {
        self.seen.get()
    }

    /// Drop any offset, as the slide changes some other way.
    pub fn rest(&mut self) {
        self.off = Eased::at(0.);
        self.arrived = false;
    }

    /// Asks for the next frame while the card settles.
    pub fn animate(&self, window: &mut Window) {
        if self.off.moving() {
            window.request_animation_frame();
        }
    }

    /// `card(Some(next))` draws the neighbour, `card(None)` the slide itself. The result stays
    /// put under the finger, so it is what listens for the swipe.
    pub fn frame(&self, id: &'static str, card: impl Fn(Option<bool>) -> AnyElement) -> gpui::Stateful<gpui::Div> {
        let off = self.off.value();
        let span = self.span();
        let (bounds, seen) = (self.bounds.clone(), self.seen.clone());
        let measure = move |b: Bounds<Pixels>, window: &mut Window, _: &mut gpui::App| {
            bounds.set(b);
            seen.set(b.intersects(&window.content_mask().bounds));
        };
        div()
            .id(id)
            .relative()
            .when(off != 0., |d| d.overflow_hidden())
            .child(gpui::canvas(measure, |_, _, _, _| {}).absolute().top_0().left_0().size_full())
            .child(div().id("card").relative().when(off != 0., |d| d.left(px(off * span))).child(card(None)))
            .when(off != 0., |d| {
                let next = off < 0.;
                let at = if next { off + 1. } else { off - 1. };
                d.child(div().id("beside").absolute().top_0().left(px(at * span)).size_full().flex().flex_col().child(card(Some(next))))
            })
    }
}

/// Which way a release at offset `at`, moving at `speed` px/ms, turns. A throw back toward
/// rest cancels however far it got.
fn turn(at: f32, speed: f32) -> Option<bool> {
    if at < 0. && (speed < -FLING || (at < -FAR && speed <= FLING)) {
        Some(true)
    } else if at > 0. && (speed > FLING || (at > FAR && speed >= -FLING)) {
        Some(false)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_release_turns_by_throw_or_distance() {
        assert_eq!(turn(-0.1, -1.), Some(true));
        assert_eq!(turn(0.1, 1.), Some(false));
        assert_eq!(turn(-0.5, 0.), Some(true));
        assert_eq!(turn(0.5, 0.), Some(false));
        assert_eq!(turn(-0.2, 0.), None);
        assert_eq!(turn(-0.6, 1.), None);
        assert_eq!(turn(0.6, -1.), None);
        assert_eq!(turn(0., 2.), None);
    }
}
