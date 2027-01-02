//! Pictures and clips popped out of the app into windows of their own: the same decoded image,
//! the same clip and its decoder, drawn by that window alone.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;
use web_time::Instant;

use gpui::prelude::*;
use gpui::{App, Bounds, Context, FocusHandle, KeyDownEvent, Pixels, Size, TitlebarOptions, WeakEntity, Window, WindowBounds, WindowHandle, WindowOptions, div, px, size};

use crate::audio::AudioInputSpec;
use crate::media::Media;
use crate::ui::VectorApp;
use crate::video::Act;

/// Desktops only: a phone or a browser tab has one window.
const SUPPORTED: bool = cfg!(not(any(target_os = "android", target_family = "wasm")));

/// A second window in Game Mode covers Vector with no way to close it.
pub fn supported() -> bool {
    SUPPORTED && !crate::steam::game_mode()
}

const TITLE: &str = "Vector"; // i18n-exempt: the app's name

thread_local! {
    static CLIPS: RefCell<HashMap<String, WindowHandle<ClipWindow>>> = RefCell::default();
}

/// `natural` points fitted to 80% of the display, grown to `min` with its shape kept.
fn sized(natural: (f32, f32), display: Option<Size<Pixels>>, min: (f32, f32)) -> Size<Pixels> {
    let (dw, dh) = display.map_or((1280., 800.), |s| (f32::from(s.width), f32::from(s.height)));
    let (w, h) = (natural.0.max(1.), natural.1.max(1.));
    let s = (dw * 0.8 / w).min(dh * 0.8 / h).min(1.);
    let (w, h) = (w * s, h * s);
    let g = (min.0 / w).max(min.1 / h).max(1.);
    size(px((w * g).min(dw).round()), px((h * g).min(dh).round()))
}

/// A window `natural` image pixels big, on the display `from` is on.
fn options(natural: (u32, u32), clip: bool, from: &Window, cx: &App) -> WindowOptions {
    let k = from.scale_factor().max(1.);
    let display = from.display(cx);
    let room = display.as_ref().map(|d| d.bounds().size);
    let min = size(px(240.), px(160.));
    // A clip's window leaves its control bar room for every button.
    let least = if clip { (480., 270.) } else { (320., 200.) };
    let fitted = sized((natural.0 as f32 / k, natural.1 as f32 / k), room, least);
    WindowOptions {
        titlebar: Some(TitlebarOptions { title: Some(TITLE.into()), ..Default::default() }),
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(display.map(|d| d.id()), fitted, cx))),
        window_min_size: Some(min),
        app_id: Some("io.vectorapp".into()),
        // Media plays at its own rate while another window has the keyboard, as picture in picture does.
        inactive_frame_interval: None,
        ..Default::default()
    }
}

/// The viewer's picture in a window of its own.
pub fn open_image(hand: crate::viewer::Handoff, from: &Window, cx: &mut App) {
    let opts = options(hand.shown_size(), false, from, cx);
    match cx.open_window(opts, |window, cx| {
        window.set_animate_unfocused(true);
        cx.new(|cx| crate::viewer::Viewer::windowed(hand, window, cx))
    }) {
        Ok(handle) => {
            let _ = handle.update(cx, |_, window, _| window.activate_window());
        }
        Err(e) => log::warn!("[mediawin] picture window: {e}"),
    }
}

/// Brings a clip's window to the front; false when it has none.
pub fn front_clip(att: &str, cx: &mut App) -> bool {
    let Some(handle) = CLIPS.with(|c| c.borrow().get(att).copied()) else { return false };
    handle.update(cx, |_, window, _| window.activate_window()).is_ok()
}

/// A clip's window draws again: something outside it changed the clip.
pub fn refresh_clip(att: &str, cx: &mut App) {
    if let Some(handle) = CLIPS.with(|c| c.borrow().get(att).copied()) {
        let _ = handle.update(cx, |_, _, cx| cx.notify());
    }
}

/// The window a clip was popped out from, which gets the keyboard back when the clip's closes.
#[derive(Clone, Copy)]
pub struct Back {
    pub window: gpui::AnyWindowHandle,
    /// It fills the screen, and leaving full screen closes it.
    pub full: bool,
}

/// A clip in a window of its own; the caller has already popped it in [`crate::video::Videos`].
#[allow(clippy::too_many_arguments)]
pub fn open_clip(att: String, input: Option<AudioInputSpec>, natural: (u32, u32), media: Rc<RefCell<Media>>, app: WeakEntity<VectorApp>, back: Option<Back>, from: &Window, cx: &mut App) -> bool {
    let opts = options(natural, true, from, cx);
    let key = att.clone();
    let return_to = back;
    let made = cx.open_window(opts, |window, cx| {
        window.set_animate_unfocused(true);
        cx.new(|cx| {
            let focus = cx.focus_handle();
            window.focus(&focus, cx);
            let (gone, held, owner) = (att.clone(), media.clone(), app.clone());
            cx.on_release(move |_, cx| {
                CLIPS.with(|c| c.borrow_mut().remove(&gone));
                held.borrow_mut().videos.unpop(&gone);
                owner.update(cx, |app, cx| app.clip_window_closed(cx)).ok();
                if let Some(to) = return_to {
                    let _ = to.window.update(cx, |_, window, _| window.activate_window());
                }
            })
            .detach();
            ClipWindow { att: att.clone(), input: input.clone(), media: media.clone(), app: app.clone(), focus, wake_at: Rc::new(Cell::new(None)), full_only: return_to.is_some_and(|b| b.full) }
        })
    });
    match made {
        Ok(handle) => {
            CLIPS.with(|c| c.borrow_mut().insert(key, handle));
            let _ = handle.update(cx, |_, window, _| {
                window.activate_window();
                if return_to.is_some_and(|b| b.full) && !window.is_fullscreen() {
                    window.toggle_fullscreen();
                }
            });
            true
        }
        Err(e) => {
            log::warn!("[mediawin] clip window: {e}");
            false
        }
    }
}

pub struct ClipWindow {
    att: String,
    input: Option<AudioInputSpec>,
    media: Rc<RefCell<Media>>,
    app: WeakEntity<VectorApp>,
    focus: FocusHandle,
    wake_at: Rc<Cell<Option<Instant>>>,
    /// Opened to fill the screen for another window (a game's): leaving full screen closes it.
    full_only: bool,
}

impl ClipWindow {
    fn act(&mut self, act: Act, window: &mut Window, cx: &mut Context<Self>) {
        match act {
            Act::Fullscreen if self.full_only => window.remove_window(),
            Act::Fullscreen => window.toggle_fullscreen(),
            Act::PopOut => {}
            act => {
                let toggle = matches!(act, Act::Toggle);
                let prev = self.media.borrow().videos.playing().map(String::from);
                self.media.borrow_mut().videos.act(&self.att, self.input.clone(), act);
                if toggle {
                    let att = self.att.clone();
                    self.app.update(cx, |app, cx| app.clip_window_played(prev, &att, cx)).ok();
                }
            }
        }
        cx.notify();
    }

    /// The clip's next redraw: the next vsync when due within one, else a timer for its frame.
    fn wake(&self, due: Duration, window: &mut Window, cx: &mut Context<Self>) {
        if due <= Duration::from_millis(6) {
            window.request_animation_frame();
            return;
        }
        let at = Instant::now() + due;
        if self.wake_at.get().is_some_and(|t| t <= at + Duration::from_millis(1)) {
            return;
        }
        self.wake_at.set(Some(at));
        let wake_at = self.wake_at.clone();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(due).await;
            if wake_at.get() == Some(at) {
                wake_at.set(None);
            }
            this.update(cx, |_, cx| cx.notify()).ok();
        })
        .detach();
    }
}

impl Render for ClipWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Pictures and video keep their own dark surround on every ground.
        crate::kit::true_colors(self.draw(window, cx))
    }
}

impl ClipWindow {
    fn draw(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let due = {
            let mut media = self.media.borrow_mut();
            // The app's own retirees wait for it: their frames sit in its atlas, not this one's.
            let theirs = std::mem::take(&mut media.videos.retired);
            media.videos.follow(&self.att, self.input.as_ref());
            let due = media.videos.tick_where(Some(&self.att));
            for old in std::mem::replace(&mut media.videos.retired, theirs) {
                let _ = window.drop_image(old.clone());
                media.videos.recycle(old);
            }
            due
        };
        if let Some(due) = due {
            self.wake(due, window, cx);
        }
        let view = window.viewport_size();
        let (vw, vh) = (f32::from(view.width), f32::from(view.height));
        let media = self.media.borrow();
        let clip = media.videos.clip(&self.att).map(|clip| {
            let aspect = clip.aspect();
            let w = vw.min(vh * aspect);
            let me = cx.entity().downgrade();
            let on: crate::video::OnAct = Rc::new(move |a, window, cx| {
                me.update(cx, |v, cx| v.act(a, window, cx)).ok();
            });
            let bar = crate::video::Bar { pop: false, full: window.is_fullscreen() };
            crate::video::view_with(&format!("win-{}", self.att), clip, false, Some((w, w / aspect)), (0., 0.), on, bar)
        });
        div()
            .id("clip-window")
            .track_focus(&self.focus)
            .size_full()
            .bg(gpui::black())
            .flex()
            .items_center()
            .justify_center()
            .on_key_down(cx.listener(|v, e: &KeyDownEvent, window, cx| match e.keystroke.key.as_str() {
                "space" => v.act(Act::Toggle, window, cx),
                "escape" if v.full_only => window.remove_window(),
                "escape" if window.is_fullscreen() => window.toggle_fullscreen(),
                _ => {}
            }))
            .children(clip)
            .children(crate::chrome::resize_handles(window))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_big_picture_fits_the_display_with_its_shape() {
        let s = sized((4000., 2000.), Some(size(px(1000.), px(1000.))), (320., 200.));
        assert_eq!((f32::from(s.width), f32::from(s.height)), (800., 400.));
    }

    #[test]
    fn a_small_picture_grows_to_the_least_window() {
        let s = sized((100., 50.), Some(size(px(1000.), px(1000.))), (320., 200.));
        assert_eq!((f32::from(s.width), f32::from(s.height)), (400., 200.));
    }
}
