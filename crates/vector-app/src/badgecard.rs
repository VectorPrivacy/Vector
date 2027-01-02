//! The badge card (`ui/BadgeCard.svelte`): a badge, what earned it and what it grants, tilting
//! in perspective toward where it is pressed, or with the phone. Each layer is its own plane at
//! its CSS `translateZ` height, so the badge and text stand off the card; the light is the
//! card's sheen quad, lit in the shader. Tilting re-presents the frame: no render or layout.

use std::cell::Cell;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    AnyElement, App, Bounds, Corners, Element, ElementId, FontWeight, GlobalElementId,
    HighlightStyle, InspectorElementId, LayoutId, MouseButton, Pixels, Point, Projection,
    SharedString, StyledText, Window, canvas, div, linear_color_stop, linear_gradient, point, px,
    svg,
};

use crate::backend::badges::Badges;
use crate::profile::Badge;
use crate::t;
use crate::theme::*;

#[derive(Clone, Copy)]
pub enum Run {
    Plain,
    Bold,
    /// The faint italic aside under a description.
    Aside,
}

pub struct Card {
    pub svg: SharedString,
    pub title: SharedString,
    pub subtitle: Option<String>,
    /// Paragraphs of runs, each with the space below it.
    pub desc: Vec<(Vec<(String, Run)>, f32)>,
    /// Bug Hunter's tier rail: the held tier of three.
    pub tier: Option<u8>,
    pub access: SharedString,
    pub opened: web_time::Instant,
    /// When closing began, and how shown the card was then.
    closing: Option<(web_time::Instant, f32)>,
    pub motion: Motion,
}

const OPEN_S: f32 = 0.42;
const CLOSE_S: f32 = 0.26;
const RADIUS: f32 = 22.;
const DOCS: &str = "https://vector-privacy.gitbook.io/vector-privacy/vector-messenger/features/badges";

/// The card's most tilted, in degrees: Tauri's `_BADGE_TILT_DEG`.
const MAX_DEG: f32 = 12.;
/// CSS `perspective` on the card's scene.
const PERSPECTIVE: f32 = 900.;

/// Each plane: its projection slot and its height above the card (CSS `translateZ`).
const CARD: (u8, f32) = (1, 0.);
const BADGE: (u8, f32) = (2, 46.);
const TITLE: (u8, f32) = (3, 26.);
const SUBTITLE: (u8, f32) = (4, 22.);
const TEXT: (u8, f32) = (5, 14.);
const TIERS: (u8, f32) = (6, 12.);
const PLANES: [(u8, f32); 6] = [CARD, BADGE, TITLE, SUBTITLE, TEXT, TIERS];

/// The tilt as shown and where it is heading.
#[derive(Default)]
pub struct Motion {
    /// Where the card is pressed (or the phone leans), from its centre, each axis in -1..1.
    pub target: Point<f32>,
    /// How lit the card is heading to be: 1 under the pointer, the lean under the gyro, 0 at rest.
    pub light: f32,
    shown: Point<f32>,
    lit: f32,
    /// Fast while followed, slow on the spring back.
    settling: bool,
    stepped: Option<web_time::Instant>,
    /// The card's flat bounds as last laid out, which the planes turn about.
    pub at: Rc<Cell<Bounds<Pixels>>>,
    drawn: Option<(Point<f32>, f32, Bounds<Pixels>, f32)>,
}

impl Motion {
    /// Pressed at `p` (window coordinates) over the card.
    pub fn press(&mut self, p: Point<Pixels>) {
        let b = self.at.get();
        if b.size.width <= px(0.) {
            return;
        }
        let x = (f32::from(p.x - b.origin.x) / f32::from(b.size.width)).clamp(0., 1.);
        let y = (f32::from(p.y - b.origin.y) / f32::from(b.size.height)).clamp(0., 1.);
        self.target = point(x * 2. - 1., y * 2. - 1.);
        self.light = 1.;
        self.settling = false;
    }

    /// The phone's lean, in the card's units: the sheen blooms with how far it leans.
    pub fn lean(&mut self, x: f32, y: f32) {
        self.target = point(x, y);
        self.light = (x.abs() + y.abs()).min(1.);
        self.settling = false;
    }

    /// Springs back flat and dark.
    pub fn release(&mut self) {
        self.target = Point::default();
        self.light = 0.;
        self.settling = true;
    }

    /// Steps toward the target; whether it is still moving.
    fn step(&mut self) -> bool {
        let now = web_time::Instant::now();
        let dt = self.stepped.map_or(1. / 60., |t| (now - t).as_secs_f32().min(0.1));
        self.stepped = Some(now);
        // Time constants for CSS's 0.1 s ease-out follow and its 0.6 s spring back.
        let tau = if self.settling { 0.13 } else { 0.045 };
        let k = 1. - (-dt / tau).exp();
        self.shown.x += (self.target.x - self.shown.x) * k;
        self.shown.y += (self.target.y - self.shown.y) * k;
        self.lit += (self.light - self.lit) * (1. - (-dt / 0.1).exp());
        let near = |a: f32, b: f32| (a - b).abs() < 5e-4;
        let done = near(self.shown.x, self.target.x) && near(self.shown.y, self.target.y) && near(self.lit, self.light);
        if done {
            self.shown = self.target;
            self.lit = self.light;
            self.stepped = None;
        }
        !done
    }

    /// Steps and sets every plane's projection; whether to step again next frame.
    pub fn apply(&mut self, window: &mut Window) -> bool {
        let moving = self.step();
        let at = self.at.get();
        let scale = window.scale_factor();
        let key = (self.shown, self.lit, at, scale);
        if self.drawn == Some(key) {
            return moving;
        }
        self.drawn = Some(key);
        let (x, y) = (self.shown.x, self.shown.y);
        let flat = x == 0. && y == 0.;
        // Pressed at the top, the top leans away (CSS rotateX); at the right, the right does.
        let rx = (-y * MAX_DEG).to_radians();
        let ry = (x * MAX_DEG).to_radians();
        let c = at.center();
        let center = point(gpui::ScaledPixels(f32::from(c.x) * scale), gpui::ScaledPixels(f32::from(c.y) * scale));
        for (slot, z) in PLANES {
            // Light: the highlight's centre, its strength, then the rim's lean (the near edges).
            let light = if slot == CARD.0 { [(x + 1.) / 2., (y + 1.) / 2., self.lit, -x, -y, 0.] } else { [0.; 6] };
            let p = if flat && light[2] == 0. {
                Projection::IDENTITY
            } else {
                Projection::tilt(center, rx, ry, z * scale, PERSPECTIVE * scale, light)
            };
            window.set_projection(slot, p);
        }
        moving
    }
}

/// Every plane back to flat, for the next card to open from.
pub fn flatten(window: &mut Window) {
    for (slot, _) in PLANES {
        window.set_projection(slot, Projection::IDENTITY);
    }
}

/// `child` painted through a projection slot: its quads, text and pictures draw on that plane.
/// With `at`, records the flat bounds it was laid out in.
struct Plane {
    slot: u8,
    at: Option<Rc<Cell<Bounds<Pixels>>>>,
    child: AnyElement,
}

fn plane(slot: u8, child: impl IntoElement) -> Plane {
    Plane { slot, at: None, child: child.into_any_element() }
}

impl Element for Plane {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, window: &mut Window, cx: &mut App) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, bounds: Bounds<Pixels>, _: &mut (), window: &mut Window, cx: &mut App) {
        if let Some(at) = &self.at {
            at.set(bounds);
        }
        self.child.prepaint(window, cx);
    }

    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), _: &mut (), window: &mut Window, cx: &mut App) {
        let slot = self.slot;
        window.with_projection(slot, |window| self.child.paint(window, cx));
    }
}

impl Card {
    pub fn of(which: Badge, b: Badges) -> Self {
        let p = |s: &str| (s.to_string(), Run::Plain);
        let (svg, title, subtitle, desc, tier, access): (
            String,
            _,
            _,
            Vec<(Vec<(String, Run)>, f32)>,
            _,
            _,
        ) = match which {
            Badge::Inviter => (
                "icons/vector_badge_placeholder.svg".into(),
                t::badge_inviter(),
                None,
                vec![(bold_runs(&t::badge_inviter_text(b.invites)), 0.)],
                None,
                SharedString::default(),
            ),
            Badge::Fawkes => (
                "icons/fawkes_mask.svg".into(),
                t::badge_fawkes(),
                None,
                vec![
                    (vec![p(&t::badge_fawkes_text())], 21.),
                    (vec![(t::badge_fawkes_aside().to_string(), Run::Aside)], 0.),
                ],
                None,
                t::badge_full_access(),
            ),
            Badge::BugHunter => (
                format!("icons/bughunter_{}.svg", b.bug.clamp(1, 3)),
                t::badge_bug_hunter(),
                Some(t::badge_tier(b.bug).to_string()),
                vec![(vec![p(&t::badge_bug_hunter_text())], 0.)],
                Some(b.bug),
                if b.bug >= 3 {
                    t::badge_full_access()
                } else {
                    t::badge_partial_access()
                },
            ),
            Badge::V2026 => (
                "icons/vforvector2026.svg".into(),
                t::badge_fawkes(),
                Some(t::badge_v2026_edition().to_string()),
                vec![
                    (vec![p(&t::badge_v2026_text())], 10.),
                    (vec![p(&t::badge_v2026_quote())], 0.),
                ],
                None,
                t::badge_partial_access(),
            ),
        };
        Self {
            svg: svg.into(),
            title,
            subtitle,
            desc,
            tier,
            access,
            opened: web_time::Instant::now(),
            closing: None,
            motion: Motion::default(),
        }
    }

    /// How shown the card is (0..1, eased) and whether that is still changing. Closing plays
    /// the opening backwards, from wherever the opening had reached.
    pub fn shown(&self) -> (f32, bool) {
        match self.closing {
            Some((at, from)) => {
                let u = (at.elapsed().as_secs_f32() / CLOSE_S).min(1.);
                (from * (1. - u * u * u), u < 1.)
            }
            None => {
                let t = (self.opened.elapsed().as_secs_f32() / OPEN_S).min(1.);
                (1. - (1. - t).powi(3), t < 1.)
            }
        }
    }

    /// Starts closing, the tilt springing back flat as it fades; false if already closing.
    pub fn close(&mut self) -> bool {
        if self.closing.is_some() {
            return false;
        }
        self.closing = Some((web_time::Instant::now(), self.shown().0));
        self.motion.release();
        true
    }

    pub fn closing(&self) -> bool {
        self.closing.is_some()
    }

    /// Whether the closing has played out, so the card can go.
    pub fn closed(&self) -> bool {
        self.closing.is_some() && !self.shown().1
    }
}

/// A message's `<b>` spans as bold runs, the rest plain.
fn bold_runs(text: &str) -> Vec<(String, Run)> {
    let mut runs = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find("<b>") {
        let after = &rest[open + 3..];
        let close = after.find("</b>").unwrap_or(after.len());
        if open > 0 {
            runs.push((rest[..open].to_string(), Run::Plain));
        }
        runs.push((after[..close].to_string(), Run::Bold));
        rest = after.get(close + 4..).unwrap_or("");
    }
    if !rest.is_empty() {
        runs.push((rest.to_string(), Run::Plain));
    }
    runs
}

fn paragraph(runs: &[(String, Run)]) -> AnyElement {
    let mut text = String::new();
    let mut highlights = Vec::new();
    let mut aside = false;
    for (t, kind) in runs {
        let start = text.len();
        text.push_str(t);
        match kind {
            Run::Plain => {}
            Run::Bold => highlights.push((
                start..text.len(),
                HighlightStyle {
                    font_weight: Some(FontWeight::BOLD),
                    color: Some(c(0xf6f6f6)),
                    ..Default::default()
                },
            )),
            Run::Aside => aside = true,
        }
    }
    let line = div().w_full().text_center();
    if aside {
        return line
            .text_size(px(13.))
            .italic()
            .opacity(0.5)
            .child(text)
            .into_any_element();
    }
    line.child(StyledText::new(text).with_highlights(highlights))
        .into_any_element()
}

/// The card's shadow, drawn flat and filled: tilting uncovers what lies under the flat card,
/// where a box shadow is cut out.
fn shadow() -> impl IntoElement {
    canvas(
        |_, _, _| {},
        |bounds, _, window, _| {
            window.paint_drop_shadows(
                bounds,
                Corners::all(px(RADIUS)),
                &[gpui::BoxShadow {
                    color: gpui::black().opacity(0.6),
                    offset: point(px(0.), px(24.)),
                    blur_radius: px(70.),
                    spread_radius: px(0.),
                    inset: false,
                }],
            );
        },
    )
    .absolute()
    .size_full()
}

pub enum Ev {
    Close,
    Pointer(Point<Pixels>),
    Leave,
}

pub fn view(
    card: &Card,
    window: &Window,
    cx: &App,
    on: impl Fn(Ev, &mut Window, &mut App) + Clone + 'static,
) -> AnyElement {
    let ease = card.shown().0;
    let tiers = card.tier.map(|held| {
        let mut row = div()
            .mt(px(18.))
            .flex()
            .items_center()
            .justify_center()
            .gap(px(8.));
        for n in 1..=3u8 {
            let filled = n <= held;
            row = row.child(
                div()
                    .size(px(40.))
                    .flex_shrink_0()
                    .when(!filled, |d| d.opacity(0.35))
                    .child(
                        crate::kit::sharp_svg(format!("icons/bughunter_{n}.svg"), 40., window, cx)
                            .grayscale(!filled),
                    ),
            );
            if n < 3 {
                row = row.child(
                    div()
                        .w(px(20.))
                        .h(px(3.))
                        .rounded(px(2.))
                        .flex_shrink_0()
                        .bg(if held >= n + 1 {
                            c(ACCENT)
                        } else {
                            white_a(0.15)
                        }),
                );
            }
        }
        plane(TIERS.0, row)
    });
    let access = (!card.access.is_empty()).then(|| {
        plane(
            TEXT.0,
            div()
                .id("badge-access")
                .mt(px(20.))
                .flex()
                .items_center()
                .justify_center()
                .gap(px(7.))
                .cursor_pointer()
                .on_click(|_, _, cx| cx.open_url(DOCS))
                .text_color(c(ACCENT))
                .text_size(px(15.))
                .line_height(px(16.))
                .font_weight(FontWeight::MEDIUM)
                .child(
                    svg()
                        .path("ui/award.svg")
                        .size(px(16.))
                        .flex_shrink_0()
                        .text_color(c(ACCENT)),
                )
                .child(card.access.clone()),
        )
    });
    let close = on.clone();
    let track = on.clone();
    let leave = on;
    let body = div()
        .id("badge-card")
        .relative()
        .w(px(358.))
        .pt(px(36.))
        .px(px(28.))
        .pb(px(28.))
        .rounded(px(RADIUS))
        .border_1()
        .border_color(c(0x393b3c))
        .bg(linear_gradient(
            160.,
            linear_color_stop(c(0x171717), 0.),
            linear_color_stop(c(0x16181a), 1.),
        ))
        .font_family(INTER)
        .text_size(px(14.))
        .line_height(px(21.))
        .text_color(c(0xb2b2b2))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_mouse_move(move |e, w, cx| track(Ev::Pointer(e.position), w, cx))
        .on_hover(move |hovered, w, cx| {
            if !*hovered {
                leave(Ev::Leave, w, cx)
            }
        })
        // .badge-card-holo + .badge-card-glare: lit in the shader from the card plane's light.
        .child(
            div()
                .absolute()
                .inset_0()
                .rounded(px(RADIUS))
                .bg(gpui::projected_sheen(gpui::white())),
        )
        .child(plane(
            BADGE.0,
            div()
                .flex()
                .justify_center()
                .mb(px(18.))
                .child(crate::kit::sharp_svg(card.svg.clone(), 172., window, cx)),
        ))
        .child(plane(
            TITLE.0,
            div()
                .w_full()
                .text_center()
                .font_weight(FontWeight::BOLD)
                .text_size(px(20.))
                .line_height(px(24.))
                .text_color(c(0xffffff))
                .mb(px(10.))
                .child(card.title.clone()),
        ))
        .children(card.subtitle.clone().map(|s| {
            plane(
                SUBTITLE.0,
                div()
                    .w_full()
                    .mt(px(-4.))
                    .mb(px(12.))
                    .flex()
                    .justify_center()
                    .text_size(px(13.))
                    .line_height(px(24.))
                    .text_color(c(0x8a8a8a))
                    .child(crate::kit::spaced(&s, 0.78)),
            )
        }))
        .child(plane(
            TEXT.0,
            div().w_full().flex().flex_col().children(
                card.desc
                    .iter()
                    .map(|(runs, gap)| div().mb(px(*gap)).child(paragraph(runs))),
            ),
        ))
        .children(tiers)
        .children(access);
    let mut card_plane = plane(CARD.0, body);
    card_plane.at = Some(card.motion.at.clone());
    div()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .bg(gpui::black().opacity(0.72 * ease))
        .occlude()
        .on_mouse_down(MouseButton::Left, move |_, w, cx| close(Ev::Close, w, cx))
        .child(
            div()
                .relative()
                .opacity(ease)
                .top(px(10. * (1. - ease)))
                .child(shadow())
                .child(card_plane),
        )
        .into_any_element()
}
