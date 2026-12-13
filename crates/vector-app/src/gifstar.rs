//! Favourite GIFs on screen: the synced set held for painting, and the star that toggles it.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{AnyElement, App, IntoElement, ParentElement, SharedString, Styled, Window, div, prelude::*, px, svg};
use vector_core::gif_favs::{Entry, Favs};

use crate::kit::Tipped as _;
use crate::t;
use crate::theme::*;

const GOLD: u32 = 0xffc83d;
const BOX: f32 = 28.;
const GLYPH: f32 = 15.;
const BURST: f32 = 0.7;
const SHRINK: f32 = 0.26;
const SPARKS: usize = 6;
/// A GIF drawn smaller than this on either side carries no star: it would smother it.
pub const MIN_SIDE: f32 = 120.;

struct Cache {
    favs: Option<Favs>,
    burst: HashMap<String, (web_time::Instant, bool, u64)>,
    serial: u64,
}

thread_local!(static CACHE: RefCell<Cache> = RefCell::new(Cache { favs: None, burst: HashMap::new(), serial: 0 }));

fn with<R>(f: impl FnOnce(&mut Favs) -> R) -> R {
    CACHE.with_borrow_mut(|c| f(c.favs.get_or_insert_with(vector_core::gif_favs::load)))
}

/// The synced set changed under us, or the account did: read it again at the next paint.
pub fn reload() {
    CACHE.with_borrow_mut(|c| c.favs = None);
}

pub fn is_fav(url: &str) -> bool {
    with(|f| f.contains(url))
}

pub fn entries() -> Vec<Entry> {
    with(|f| f.live())
}

pub fn count() -> usize {
    with(|f| f.live().len())
}

/// Favourite or unfavourite `url`. Painted at once; the relays follow in the background.
pub fn toggle(url: &str, size: (u32, u32), thumbhash: Option<String>) -> Result<bool, String> {
    let on = !is_fav(url);
    let now = vector_core::clock::now_ms();
    with(|f| f.set(url, on, size, thumbhash.clone(), now))?;
    CACHE.with_borrow_mut(|c| {
        c.serial += 1;
        let serial = c.serial;
        c.burst.insert(url.to_string(), (web_time::Instant::now(), on, serial));
    });
    let url = url.to_string();
    let _ = crate::backend::run(async move {
        if let Err(e) = vector_core::gif_favs::set(&url, on, size, thumbhash) {
            vector_core::log_warn!("[GifFavs] saving failed: {e}");
        }
    });
    Ok(on)
}

/// How far the last toggle of `url` has played, and which way it went.
fn playing(url: &str) -> Option<(f32, bool, u64)> {
    CACHE.with_borrow_mut(|c| {
        let &(at, on, serial) = c.burst.get(url)?;
        let age = at.elapsed().as_secs_f32();
        if age > BURST + 0.1 {
            c.burst.remove(url);
            return None;
        }
        Some((age, on, serial))
    })
}

fn out(t: f32) -> f32 {
    1. - (1. - t.clamp(0., 1.)).powi(3)
}

fn gold(a: f32) -> gpui::Hsla {
    let mut g = c(GOLD);
    g.a = a.clamp(0., 1.);
    g
}

/// The filled star's scale `age` seconds into a toggle: grown from the centre past full size, then settled.
fn fill_scale(age: f32, on: bool) -> f32 {
    if on {
        let t = age / BURST;
        if t < 0.3 {
            out(t / 0.3) * 1.45
        } else if t < 0.55 {
            1.45 - 0.45 * out((t - 0.3) / 0.25)
        } else {
            1.
        }
    } else {
        1. - (age / SHRINK).clamp(0., 1.).powi(2)
    }
}

/// When the star shows: always, or while its hover group is hovered.
pub enum Vis {
    Always,
    Group(SharedString),
}

/// The star on a GIF's top-right corner. `size` and `thumbhash` are kept with the favourite.
pub fn star(
    url: &str,
    vis: Vis,
    size: (u32, u32),
    thumbhash: Option<String>,
    on_toggled: Rc<dyn Fn(&mut Window, &mut App)>,
) -> AnyElement {
    let fav = is_fav(url);
    let play = playing(url);
    // One frame past the end draws the settled state.
    let moving = play.is_some();
    if moving {
        crate::kit::keep_moving();
        gpui::keyed_volatile();
    }
    let fill: Option<f32> = match play {
        Some((age, on, _)) if age < if on { BURST } else { SHRINK } => Some(fill_scale(age, on)),
        _ => fav.then_some(1.),
    };
    let mut glyphs = div().relative().size(px(BOX)).flex().items_center().justify_center().child(
        svg()
            .path("ui/star-outline.svg")
            .size(px(GLYPH))
            .text_color(white_a(0.85)),
    );
    if let Some(s) = fill.filter(|s| *s > 0.) {
        glyphs = glyphs.child(
            div().absolute().inset_0().flex().items_center().justify_center().child(
                svg()
                    .path("icons/star.svg")
                    .size(px(GLYPH * s))
                    .text_color(gold(1.)),
            ),
        );
    }
    if let Some((age, true, _)) = play {
        let p = ((age / BURST - 0.12) / 0.88).clamp(0., 1.);
        if p > 0. && p < 1. {
            for k in 0..SPARKS {
                // Offset so no spark flies straight up or sideways into the edge.
                let angle = (k as f32 + 0.5) / SPARKS as f32 * std::f32::consts::TAU;
                let dist = 9. + 20. * out(p);
                let side = 7. * (1. - 0.45 * p);
                let (x, y) = (BOX / 2. + angle.cos() * dist - side / 2., BOX / 2. + angle.sin() * dist - side / 2.);
                glyphs = glyphs.child(
                    div().absolute().left(px(x)).top(px(y)).child(
                        svg()
                            .path("icons/star.svg")
                            .size(px(side))
                            .text_color(gold((1. - p).powf(1.4))),
                    ),
                );
            }
        }
    }
    if moving {
        // Asked from inside the keyed row, which is what keeps it from replaying a stale frame.
        glyphs = glyphs.child(
            gpui::canvas(|_, window, _| window.request_animation_frame(), |_, _, _, _| {})
                .absolute()
                .size_0(),
        );
    }
    let target = url.to_string();
    let tip = if fav { t::gif_unfavourite() } else { t::gif_favourite() };
    let button = div()
        .id(SharedString::from(format!("gifstar-{url}")))
        .absolute()
        .top(px(4.))
        .right(px(4.))
        .size(px(BOX))
        .rounded_full()
        .bg(gpui::hsla(0., 0., 0., 0.45))
        .hover(|s| s.bg(gpui::hsla(0., 0., 0., 0.65)))
        .cursor_pointer()
        .tip(tip)
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            if let Err(e) = toggle(&target, size, thumbhash.clone()) {
                vector_core::log_warn!("[GifFavs] {e}");
            }
            on_toggled(window, cx);
        })
        .child(glyphs);
    match vis {
        Vis::Always => button.into_any_element(),
        Vis::Group(name) => button.opacity(0.).group_hover(name, |s| s.opacity(1.)).into_any_element(),
    }
}

/// Whether a picture drawn at `w` by `h` is big enough to carry the star.
pub fn roomy(w: f32, h: f32) -> bool {
    w >= MIN_SIDE && h >= MIN_SIDE
}
