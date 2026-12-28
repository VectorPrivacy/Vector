//! Logging out is permanent for an account whose keys exist nowhere else. The account remembers
//! whether its keys were ever shown in Backup or the account moved to another device; without
//! either, Logout asks once more, then asks for a press-and-hold while the client glitches out.

use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::Duration;

use gpui::prelude::*;
use gpui::{
    Bounds, Context, EventEmitter, FocusHandle, Focusable, FontWeight, KeyDownEvent,
    KeyUpEvent, MouseButton, Pixels, TouchPhase, Window, canvas, div, point, px, size,
};
use web_time::Instant;

use crate::backend;
use crate::kit;
use crate::t;
use crate::theme::*;

const KEY: &str = "account_secured";
/// How long the button is held for.
const HOLD: f32 = 5.;
/// How long the glitch takes to ebb from its worst once the button is let go.
const EBB: f32 = 3.;

/// A transfer arrived on this device: its account exists elsewhere too. Written to the account's
/// own storage once that is open.
static ARRIVED: AtomicBool = AtomicBool::new(false);

pub fn arrived() {
    ARRIVED.store(true, Relaxed);
}

pub fn mark_secured() {
    backend::prefs::set_sql(KEY, "true".into());
}

/// Settles what is waiting to be written; call once the account's storage is open.
pub fn settle() {
    if ARRIVED.swap(false, Relaxed) {
        mark_secured();
    }
}

pub fn secured() -> bool {
    settle();
    backend::prefs::sql(KEY).as_deref() == Some("true")
}

pub enum HoldEvent {
    Done,
    Cancel,
}

pub struct HoldView {
    unsecured: bool,
    p: f32,
    /// Visible corruption: follows the hold up, then fades linearly over `EBB` whatever its level.
    fx: f32,
    fade: f32,
    holding: bool,
    last: Instant,
    finishing: bool,
    transparent: bool,
    focus: FocusHandle,
}

impl EventEmitter<HoldEvent> for HoldView {}

impl Focusable for HoldView {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

impl HoldView {
    pub fn new(unsecured: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        Self { unsecured, p: 0., fx: 0., fade: 0., holding: false, last: Instant::now(), finishing: false, transparent: false, focus }
    }

    fn press(&mut self, cx: &mut Context<Self>) {
        if !self.finishing && !self.holding {
            self.holding = true;
            self.last = Instant::now();
            cx.notify();
        }
    }

    fn release(&mut self, cx: &mut Context<Self>) {
        if self.holding {
            self.holding = false;
            self.fade = self.fx / EBB;
            self.last = Instant::now();
            cx.notify();
        }
    }

    /// Moves the hold on by the time since the last frame.
    fn step(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        let dt = now.duration_since(self.last).as_secs_f32().min(0.1);
        self.last = now;
        if self.finishing {
            return;
        }
        if self.holding {
            self.p = (self.p + dt / HOLD).min(1.);
            self.fx = self.p.powf(2.4);
        } else {
            self.p = (self.p - dt / EBB).max(0.);
            self.fx = (self.fx - dt * self.fade).max(0.);
        }
        if self.p >= 1. {
            self.finishing = true;
            self.holding = false;
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(Duration::from_millis(if crate::motion::reduced() { 150 } else { 450 })).await;
                this.update(cx, |_, cx| cx.emit(HoldEvent::Done)).ok();
            })
            .detach();
        }
    }
}

impl Render for HoldView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.step(cx);
        let p = self.p;
        let reduced = crate::motion::reduced();
        let fx = self.fx;
        let torn = NATIVE && !reduced && fx > 0.004;
        if torn != self.transparent {
            self.transparent = torn;
            window.set_background_appearance(if torn {
                gpui::WindowBackgroundAppearance::Transparent
            } else {
                gpui::WindowBackgroundAppearance::Opaque
            });
        }
        if self.holding || p > 0. || fx > 0. || self.finishing {
            window.request_animation_frame();
        }
        let left = (1. - p) * HOLD;
        let label = if self.finishing {
            t::logout_hold_done()
        } else if self.holding {
            t::logout_hold_left(format!("{left:.1}s"))
        } else {
            t::logout_hold_idle()
        };
        let text = if self.unsecured { t::logout_hold_text_unsecured() } else { t::logout_hold_text() };

        let ring = canvas(
            |_, _, _| {},
            move |bounds: Bounds<Pixels>, _, window, _| paint_ring(bounds, p, window),
        )
        .size(px(34.))
        .flex_shrink_0();

        let on = self.holding;
        // A finger reaches the mouse listeners only as a tap, once it lifts.
        let finger = cx.weak_entity();
        let hold = div()
            .id("logout-hold")
            .debug_selector(|| "logout-hold".into())
            .relative()
            .track_focus(&self.focus)
            .flex()
            .items_center()
            .gap(px(10.))
            .pl(px(9.))
            .pr(px(18.))
            .py(px(8.))
            .rounded_full()
            .bg(c(DANGER).opacity(if on { 0.30 } else { 0.16 }))
            .text_color(c(DANGER))
            .font_weight(FontWeight::BOLD)
            .cursor_pointer()
            .child(ring)
            .child(label)
            .child(kit::touch_claim("logout-hold", move |phase, _, _, cx| {
                finger.update(cx, |v, cx| match phase {
                    TouchPhase::Started => v.press(cx),
                    TouchPhase::Moved => {}
                    TouchPhase::Ended | TouchPhase::Cancelled => v.release(cx),
                })
                .ok();
            }))
            .on_mouse_down(MouseButton::Left, cx.listener(|v, _, _, cx| v.press(cx)))
            .on_mouse_up(MouseButton::Left, cx.listener(|v, _, _, cx| v.release(cx)))
            .on_mouse_up_out(MouseButton::Left, cx.listener(|v, _, _, cx| v.release(cx)));

        let card = kit::modal_card()
            .p(px(30.))
            .w(px(440.))
            .max_w_full()
            .font_family(INTER)
            .text_color(c(TEXT))
            .items_center()
            .child(crate::pic::img_fit("icons/vector_warning.svg", 100.).h(px(100.)).w(px(100.)).mb(px(18.)))
            .child(div().font_weight(FontWeight::BOLD).text_size(px(24.)).line_height(px(28.)).text_center().child(t::logout_hold_title()))
            .child(div().mt(px(14.)).mb(px(20.)).text_center().child(kit::rich(&text)))
            .child(
                div()
                    .flex()
                    .justify_center()
                    .items_center()
                    .gap(px(10.))
                    .child(
                        kit::dialog_button("logout-hold-cancel", t::dialog_cancel(), false)
                            .on_click(cx.listener(|_, _, _, cx| cx.emit(HoldEvent::Cancel))),
                    )
                    .child(hold),
            );

        let seed = (Instant::now().duration_since(*crate::attachments::EPOCH).as_millis() / 70) as u64;
        let glitch = (!reduced && fx > 0.004).then(|| {
            canvas(|_, _, _| {}, move |bounds: Bounds<Pixels>, _, window, _| paint_glitch(bounds, fx, seed as u32, window))
                .absolute()
                .inset_0()
        });

        gpui::deferred(
            div()
                .id("logout-hold-root")
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .p(px(10.))
                .bg(ca(0, 0, 0, 0.12))
                .occlude()
                .key_context("LogoutHold")
                .on_key_down(cx.listener(|v, e: &KeyDownEvent, _, cx| match e.keystroke.key.as_str() {
                    "space" | "enter" if !e.is_held => v.press(cx),
                    "escape" => cx.emit(HoldEvent::Cancel),
                    _ => {}
                }))
                .on_key_up(cx.listener(|v, e: &KeyUpEvent, _, cx| {
                    if matches!(e.keystroke.key.as_str(), "space" | "enter") {
                        v.release(cx);
                    }
                }))
                .children(glitch)
                .child(card),
        )
        .with_priority(15)
    }
}

fn paint_ring(bounds: Bounds<Pixels>, fill: f32, window: &mut Window) {
    use std::f32::consts::TAU;
    let center = bounds.center();
    let r_out = f32::from(bounds.size.width.min(bounds.size.height)) / 2.;
    let r_in = r_out - 4.;
    let arc = |from: f32, to: f32| -> Option<gpui::Path<Pixels>> {
        let steps = (((to - from).abs() / TAU * 96.).ceil() as usize).max(2);
        let at = |r: f32, a: f32| point(center.x + px(r * a.sin()), center.y - px(r * a.cos()));
        let mut pts = Vec::with_capacity(steps * 2 + 2);
        for k in 0..=steps {
            pts.push(at(r_out, from + (to - from) * k as f32 / steps as f32));
        }
        for k in (0..=steps).rev() {
            pts.push(at(r_in, from + (to - from) * k as f32 / steps as f32));
        }
        let mut b = gpui::PathBuilder::fill();
        b.add_polygon(&pts, true);
        b.build().ok()
    };
    let split = fill.clamp(0., 1.) * TAU;
    if fill < 1.
        && let Some(path) = arc(split, TAU)
    {
        window.paint_path(path, c(DANGER).opacity(0.25));
    }
    if fill > 0.
        && let Some(path) = arc(0., split.max(0.02))
    {
        window.paint_path(path, c(DANGER));
    }
}

/// Renderers that tear the frame itself (the rest paint a lookalike over it).
const NATIVE: bool = cfg!(any(target_os = "linux", target_os = "android", target_os = "macos", target_os = "windows", target_arch = "wasm32"));

/// A small seeded generator: the same seed paints the same frame, so the mess holds still for a
/// moment between flickers.
struct Rng(u32);

impl Rng {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x6D2B_79F5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        ((t ^ (t >> 14)) as f64 / 4_294_967_296.) as f32
    }
}

fn quad(window: &mut Window, bounds: Bounds<Pixels>, x: f32, y: f32, w: f32, h: f32, color: gpui::Hsla) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let (bw, bh) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let (x0, y0) = (x.max(0.), y.max(0.));
    let (x1, y1) = ((x + w).min(bw), (y + h).min(bh));
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    window.paint_quad(gpui::fill(
        Bounds::new(point(px(ox + x0), px(oy + y0)), size(px(x1 - x0), px(y1 - y0))),
        color,
    ));
}

/// The client coming apart, painted over it: tracking bands, runs of scanlines, flat macroblocks,
/// dead columns and holes into the dark. Only what is drawn changes; nothing underneath does.
fn paint_glitch(bounds: Bounds<Pixels>, e: f32, seed: u32, window: &mut Window) {
    if e <= 0.004 {
        return;
    }
    let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let green = |a: f32| ca(89, 252, 179, a.clamp(0., 1.));
    let dark = |a: f32| ca(6, 8, 7, a.clamp(0., 1.));
    let tick = seed;
    if NATIVE {
        window.paint_glitch(bounds, gpui::Glitch { amount: e, seed, holes: true });
    }
    let mut r = Rng(tick.wrapping_mul(2654435761));

    let bands = 1 + (e * 7.) as u32;
    for _ in 0..bands {
        let (y, bh) = (r.next() * h, 6. + r.next() * 60. * e);
        quad(window, bounds, 0., y, w, bh, green(0.04 + r.next() * 0.16 * e));
        quad(window, bounds, 0., y + bh, w, 1. + r.next() * 3., dark(0.3 + 0.5 * e));
    }

    for _ in 0..(e * 14.) as u32 {
        let (y, n) = (r.next() * h, 3 + (r.next() * 18.) as u32);
        let (x, len) = (r.next() * w * 0.5, w * (0.2 + r.next() * 0.8));
        for k in 0..n {
            let color = if r.next() < 0.5 { dark(0.7) } else { green(0.12 + r.next() * 0.35) };
            quad(window, bounds, x, y + k as f32 * 3., len * (0.6 + r.next() * 0.4), 1.5, color);
        }
    }

    let grid = 16. + ((r.next() * 3.) as u32 * 8) as f32;
    for _ in 0..(e.powf(1.5) * 160.) as u32 {
        let (gx, gy) = (((r.next() * w / grid) as u32) as f32 * grid, ((r.next() * h / grid) as u32) as f32 * grid);
        let k = r.next();
        let bw = if k < 0.35 { grid * (2 + (r.next() * 10.) as u32) as f32 } else { grid };
        let color = if k < 0.45 {
            if NATIVE { green(0.1) } else { dark(0.9) }
        } else if k < 0.8 {
            ca(20 + (r.next() * 40.) as u8, 60 + (r.next() * 130.) as u8, 40 + (r.next() * 80.) as u8, 0.35 + r.next() * 0.5)
        } else {
            green(0.15 + r.next() * 0.4)
        };
        quad(window, bounds, gx, gy, bw, if k < 0.2 { grid * 0.5 } else { grid }, color);
    }

    // Holes: the client simply is not there.
    for i in 0..if NATIVE { 0 } else { (e.powf(1.3) * 60.) as u32 } {
        let mut s = Rng(if i % 2 == 0 { i.wrapping_mul(131).wrapping_add(7) } else { tick.wrapping_mul(977).wrapping_add(i) });
        let k = s.next();
        let (bw, bh) = if k < 0.5 {
            ((20. + s.next() * 150.) * (0.5 + e), (8. + s.next() * 70.) * (0.5 + e))
        } else if k < 0.8 {
            ((120. + s.next() * 500.) * (0.4 + e), 2. + s.next() * 8.)
        } else {
            (3. + s.next() * 12., (80. + s.next() * 380.) * (0.4 + e))
        };
        quad(window, bounds, s.next() * w - bw / 2., s.next() * h - bh / 2., bw, bh, c(0x000000));
    }
    if e > 0.7 && !NATIVE {
        for i in 0..((e - 0.7) * 30.) as u32 {
            let mut s = Rng(i.wrapping_mul(53).wrapping_add(11));
            quad(window, bounds, s.next() * w * 0.9, s.next() * h * 0.9, w * (0.08 + s.next() * 0.25), h * (0.05 + s.next() * 0.2), c(0x000000));
        }
    }

    if e > 0.5 {
        for _ in 0..((e - 0.5) * 40.) as u32 {
            let color = if r.next() < 0.5 { dark(0.85) } else { green(0.5) };
            quad(window, bounds, r.next() * w, 0., 1. + r.next() * 3., h * (0.3 + r.next() * 0.7), color);
        }
    }
    if e > 0.75 {
        quad(window, bounds, 0., 0., w, h, green((e - 0.75) * 0.5));
    }
}

pub fn unsecured_popup() -> kit::Popup {
    let mut popup = kit::Popup::notice(t::logout_unsecured_title());
    popup.text = Some(t::logout_unsecured_text());
    popup.confirm = t::logout_unsecured_backup();
    popup.cancel = Some(t::logout_unsecured_continue());
    popup
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn a_finger_holds_the_button_until_it_lifts(cx: &mut gpui::TestAppContext) {
        let (view, cx) = cx.add_window_view(|window, cx| HoldView::new(false, window, cx));
        cx.run_until_parked();
        let at = cx.debug_bounds("logout-hold").expect("the button is drawn").center();
        let finger = |cx: &mut gpui::VisualTestContext, phase| {
            cx.simulate_event(gpui::TouchEvent { id: gpui::TouchId(1), phase, position: at, ..Default::default() });
        };
        finger(cx, TouchPhase::Started);
        assert!(view.read_with(cx, |v, _| v.holding));
        finger(cx, TouchPhase::Moved);
        assert!(view.read_with(cx, |v, _| v.holding), "a finger is never quite still");
        finger(cx, TouchPhase::Ended);
        assert!(!view.read_with(cx, |v, _| v.holding));
    }
}
