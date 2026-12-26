//! A first launch's language: before the welcome screen, the system's language downloads on a
//! page of its own over the login backdrop, the app switches to it, says so, then moves on.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use gpui::prelude::*;
use gpui::{AnyElement, FontWeight, SharedString, Window, div, px, svg};
use web_time::Instant;

use crate::kit;
use crate::t;
use crate::theme::*;

/// The page waits this long before coming in, so a download that fails at once (no network)
/// goes straight to the welcome screen instead of flashing the page.
pub const DELAY: Duration = Duration::from_millis(150);
/// The page's entrance over the booting dots.
pub const ENTER: f32 = 0.4;
/// How long the page reads "setting up" at the least, so a fast download doesn't flash past.
pub const MIN_FETCH: Duration = Duration::from_millis(900);
/// How long "ready" stays up before the welcome screen.
pub const HOLD: Duration = Duration::from_millis(1400);
/// The page's exit, before the welcome screen fades in.
pub const LEAVE: f32 = 0.3;
/// The swap from "setting up" to "ready": the old line out, then the new one in.
const SWAP_OUT: f32 = 0.18;
const SWAP_IN: f32 = 0.26;
/// A download that takes longer gives up for English: the welcome screen never waits on a
/// network that isn't there. Slower networks (Tor, I2P) get their own floor.
pub fn budget() -> Duration {
    vector_core::transport::budget(vector_core::transport::Op::HttpTotal, Duration::from_secs(8))
}

pub struct LangSetup {
    pub name: &'static str,
    pub progress: Arc<AtomicU32>,
    pub shown: Instant,
    /// The switch landed: when, and the line it replaced (the language it was in is gone).
    pub ready: Option<(Instant, SharedString)>,
    pub leaving: Option<Instant>,
}

impl LangSetup {
    pub fn new(o: &'static vector_i18n::Offered) -> Self {
        Self { name: o.name, progress: Arc::new(AtomicU32::new(0)), shown: Instant::now(), ready: None, leaving: None }
    }

    /// How far the page has come in over the booting dots, 0 to 1.
    pub fn entered(&self) -> f32 {
        let t = self.shown.elapsed().saturating_sub(DELAY).as_secs_f32();
        kit::bezier(0.25, 0.1, 0.25, 1.)((t / ENTER).min(1.))
    }

    fn fetching_line(&self) -> SharedString {
        t::language_setup(kit::escape(self.name)).into()
    }

    /// The pack is in and on screen: the next frames swap the line over.
    pub fn mark_ready(&mut self) {
        self.ready = Some((Instant::now(), self.fetching_line()));
    }
}

fn line(text: &str, icon: AnyElement) -> gpui::Div {
    let strong = gpui::HighlightStyle { color: Some(c(0xffffff)), font_weight: Some(FontWeight::SEMIBOLD), ..Default::default() };
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .text_size(px(15.))
        .line_height(px(20.))
        .text_color(c(0xc8c8c8))
        .child(div().min_w_0().child(kit::run_text(text, strong)))
        .child(div().size(px(16.)).flex_shrink_0().child(icon))
}

/// The link preview's loading ring, filled as the pack arrives.
fn ring(progress: &AtomicU32) -> AnyElement {
    let fill = (progress.load(Ordering::Relaxed).min(1000) as f32 / 1000.).max(0.05);
    crate::attachments::spinner(16., 2., 2., fill, white_a(0.25), white_a(0.85))
}

/// The page's centre, drawn where the booting dots were.
pub fn center(s: &LangSetup, window: &mut Window) -> AnyElement {
    window.request_animation_frame();
    let ease = kit::bezier(0.25, 0.1, 0.25, 1.);
    let entered = s.entered();
    let mut shown = entered;
    let mut rise = 6. * (1. - entered);
    if let Some(at) = s.leaving {
        let k = ease((at.elapsed().as_secs_f32() / LEAVE).min(1.));
        shown *= 1. - k;
        rise = -4. * k;
    }
    let body = match &s.ready {
        None => line(&s.fetching_line(), ring(&s.progress)),
        Some((at, was)) => {
            let t = at.elapsed().as_secs_f32();
            if t < SWAP_OUT {
                shown *= 1. - ease(t / SWAP_OUT);
                line(was, ring(&s.progress))
            } else {
                shown *= ease(((t - SWAP_OUT) / SWAP_IN).min(1.));
                let check = svg().path("icons/check.svg").size(px(16.)).text_color(c(PRIMARY)).into_any_element();
                line(&t::language_setup_done(kit::escape(s.name)), check)
            }
        }
    };
    gpui::zoom(body.px(px(24.))).shift(0., rise).opacity(shown).into_any_element()
}
