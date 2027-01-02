//! A window drawn into memory: each frame goes to a sink for another process to composite. It
//! renders on the GPU device the process's windows already share, and only when something in it
//! changed, paced to 60 fps while it animates.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{
    BackgroundExecutor, Bounds, Capslock, DevicePixels, DispatchEventResult, ForegroundExecutor,
    FrameRequestSource, FrameSink, GpuSpecs, Modifiers, OffscreenFrame, Pixels, PlatformAtlas,
    PlatformDisplay, PlatformInput, PlatformInputHandler, PlatformWindow, Point, PromptButton,
    PromptLevel, RequestFrameOptions, Scene, Size, WindowAppearance, WindowBackgroundAppearance,
    WindowBounds, WindowControlArea, WindowParams, WindowVisibility, size,
};
use gpui_wgpu::{GpuContext, WgpuOffscreenRenderer};

const FRAME: Duration = Duration::from_micros(16_667);
const COLLECT_EVERY: Duration = Duration::from_millis(1);

fn hand(sink: &mut Option<FrameSink>) -> impl FnMut(&[u8], u32, u32, [u32; 4]) {
    move |pixels, width, height, damage| {
        if let Some(sink) = sink.as_mut() {
            sink(OffscreenFrame { pixels, width, height, damage });
        }
    }
}

#[derive(Default)]
struct Callbacks {
    request_frame: Option<Box<dyn FnMut(RequestFrameOptions)>>,
    input: Option<Box<dyn FnMut(PlatformInput) -> DispatchEventResult>>,
    resize: Option<Box<dyn FnMut(Size<Pixels>, f32)>>,
    close: Option<Box<dyn FnOnce()>>,
}

struct State {
    bounds: Bounds<Pixels>,
    scale: f32,
    title: String,
    input_handler: Option<PlatformInputHandler>,
    sink: Option<FrameSink>,
    renderer: WgpuOffscreenRenderer,
}

pub(crate) struct OffscreenWindow {
    state: Rc<RefCell<State>>,
    callbacks: Rc<RefCell<Callbacks>>,
    /// A frame is already on its way: wakes in between are folded into it.
    pending: Rc<Cell<bool>>,
    last_frame: Rc<Cell<Option<Instant>>>,
    /// A task is waiting on a frame's pixels.
    collecting: Rc<Cell<bool>>,
    foreground: ForegroundExecutor,
    background: BackgroundExecutor,
}

impl raw_window_handle::HasWindowHandle for OffscreenWindow {
    fn window_handle(&self) -> Result<raw_window_handle::WindowHandle<'_>, raw_window_handle::HandleError> {
        Err(raw_window_handle::HandleError::NotSupported)
    }
}

impl raw_window_handle::HasDisplayHandle for OffscreenWindow {
    fn display_handle(&self) -> Result<raw_window_handle::DisplayHandle<'_>, raw_window_handle::HandleError> {
        Err(raw_window_handle::HandleError::NotSupported)
    }
}

impl OffscreenWindow {
    pub(crate) fn new(
        params: WindowParams,
        scale: f32,
        gpu: &GpuContext,
        foreground: ForegroundExecutor,
        background: BackgroundExecutor,
    ) -> anyhow::Result<Self> {
        let renderer = WgpuOffscreenRenderer::new(gpu)?;
        Ok(Self {
            state: Rc::new(RefCell::new(State {
                bounds: params.bounds,
                scale,
                title: String::new(),
                input_handler: None,
                sink: None,
                renderer,
            })),
            callbacks: Rc::default(),
            pending: Rc::default(),
            last_frame: Rc::default(),
            collecting: Rc::default(),
            foreground,
            background,
        })
    }

    /// Hands the sink the frame on the GPU once it arrives. Waiting for it here would hold up
    /// input for as long as a game keeps the GPU busy.
    fn collect_later(&self) {
        if self.collecting.replace(true) {
            return;
        }
        let (state, collecting, bg) = (Rc::downgrade(&self.state), self.collecting.clone(), self.background.clone());
        self.foreground
            .spawn(async move {
                loop {
                    bg.timer(COLLECT_EVERY).await;
                    let Some(state) = state.upgrade() else { break };
                    let mut s = state.borrow_mut();
                    let State { renderer, sink, .. } = &mut *s;
                    match renderer.collect(false, &mut hand(sink)) {
                        Ok(true) => continue,
                        Ok(false) => break,
                        Err(e) => {
                            log::warn!("offscreen frame lost: {e:#}");
                            break;
                        }
                    }
                }
                collecting.set(false);
            })
            .detach();
    }

    fn waker(&self) -> Rc<dyn Fn()> {
        let callbacks = self.callbacks.clone();
        let pending = self.pending.clone();
        let last = self.last_frame.clone();
        let fg = self.foreground.clone();
        let bg = self.background.clone();
        let collecting = self.collecting.clone();
        Rc::new(move || {
            if pending.replace(true) {
                return;
            }
            let wait = last.get().map_or(Duration::ZERO, |at| FRAME.saturating_sub(at.elapsed()));
            let (callbacks, pending, last, bg, collecting) = (callbacks.clone(), pending.clone(), last.clone(), bg.clone(), collecting.clone());
            fg.spawn(async move {
                if !wait.is_zero() {
                    bg.timer(wait).await;
                }
                // Drawing over a frame still on the GPU would wait for it.
                while collecting.get() {
                    bg.timer(COLLECT_EVERY).await;
                }
                pending.set(false);
                last.set(Some(Instant::now()));
                let cb = callbacks.borrow_mut().request_frame.take();
                if let Some(mut cb) = cb {
                    cb(RequestFrameOptions {
                        require_presentation: false,
                        force_render: false,
                        signal_at: None,
                        vsync_at: None,
                        signal_source: FrameRequestSource::LocalSchedule,
                    });
                    let mut c = callbacks.borrow_mut();
                    if c.request_frame.is_none() {
                        c.request_frame = Some(cb);
                    }
                }
            })
            .detach();
        })
    }
}

impl PlatformWindow for OffscreenWindow {
    fn bounds(&self) -> Bounds<Pixels> {
        self.state.borrow().bounds
    }

    fn is_maximized(&self) -> bool {
        false
    }

    fn window_bounds(&self) -> WindowBounds {
        WindowBounds::Windowed(self.bounds())
    }

    fn content_size(&self) -> Size<Pixels> {
        self.bounds().size
    }

    fn resize(&mut self, to: Size<Pixels>) {
        let scale = self.state.borrow().scale;
        self.set_offscreen_size(to, scale);
    }

    fn set_offscreen_size(&self, to: Size<Pixels>, scale: f32) {
        {
            let mut s = self.state.borrow_mut();
            if s.bounds.size == to && s.scale == scale {
                return;
            }
            s.bounds.size = to;
            s.scale = scale;
        }
        // Told once the caller's update returns: it holds the app.
        let callbacks = self.callbacks.clone();
        let wake = self.waker();
        self.foreground
            .spawn(async move {
                let cb = callbacks.borrow_mut().resize.take();
                if let Some(mut cb) = cb {
                    cb(to, scale);
                    callbacks.borrow_mut().resize.get_or_insert(cb);
                }
                wake();
            })
            .detach();
    }

    fn scale_factor(&self) -> f32 {
        self.state.borrow().scale
    }

    fn appearance(&self) -> WindowAppearance {
        WindowAppearance::Dark
    }

    fn display(&self) -> Option<Rc<dyn PlatformDisplay>> {
        None
    }

    fn mouse_position(&self) -> Point<Pixels> {
        Point::default()
    }

    fn modifiers(&self) -> Modifiers {
        Modifiers::default()
    }

    fn capslock(&self) -> Capslock {
        Capslock::default()
    }

    fn set_input_handler(&mut self, input_handler: PlatformInputHandler) {
        self.state.borrow_mut().input_handler = Some(input_handler);
    }

    fn take_input_handler(&mut self) -> Option<PlatformInputHandler> {
        self.state.borrow_mut().input_handler.take()
    }

    fn prompt(&self, _: PromptLevel, _: &str, _: Option<&str>, _: &[PromptButton]) -> Option<futures::channel::oneshot::Receiver<usize>> {
        None
    }

    fn activate(&self) {}

    // The host decides what has the keyboard; while it hands input here, this window has it.
    fn is_active(&self) -> bool {
        true
    }

    fn visibility(&self) -> WindowVisibility {
        WindowVisibility::Visible
    }

    fn is_hovered(&self) -> bool {
        true
    }

    fn background_appearance(&self) -> WindowBackgroundAppearance {
        WindowBackgroundAppearance::Transparent
    }

    fn set_title(&mut self, title: &str) {
        self.state.borrow_mut().title = title.to_owned();
    }

    fn get_title(&self) -> String {
        self.state.borrow().title.clone()
    }

    fn set_background_appearance(&self, _: WindowBackgroundAppearance) {}

    fn minimize(&self) {}

    fn zoom(&self) {}

    fn toggle_fullscreen(&self) {}

    fn is_fullscreen(&self) -> bool {
        false
    }

    fn frame_waker(&self) -> Option<Rc<dyn Fn()>> {
        Some(self.waker())
    }

    fn on_request_frame(&self, callback: Box<dyn FnMut(RequestFrameOptions)>) {
        self.callbacks.borrow_mut().request_frame = Some(callback);
        (self.waker())();
    }

    fn on_input(&self, callback: Box<dyn FnMut(PlatformInput) -> DispatchEventResult>) {
        self.callbacks.borrow_mut().input = Some(callback);
    }

    fn inject_input(&self, input: PlatformInput) {
        let callbacks = self.callbacks.clone();
        let state = self.state.clone();
        self.foreground
            .spawn(async move {
                let cb = callbacks.borrow_mut().input.take();
                let Some(mut cb) = cb else { return };
                let result = cb(input.clone());
                callbacks.borrow_mut().input.get_or_insert(cb);
                if !result.propagate {
                    return;
                }
                // Typed text reaches the focused field as the platform's own windows insert it.
                if let PlatformInput::KeyDown(event) = input
                    && event.keystroke.modifiers.is_subset_of(&Modifiers::shift())
                    && let Some(text) = event.keystroke.key_char.clone()
                {
                    let handler = state.borrow_mut().input_handler.take();
                    if let Some(mut handler) = handler {
                        handler.replace_text_in_range(None, &text);
                        state.borrow_mut().input_handler.get_or_insert(handler);
                    }
                }
            })
            .detach();
    }

    fn on_active_status_change(&self, _: Box<dyn FnMut(bool)>) {}

    fn on_visibility_change(&self, _: Box<dyn FnMut(WindowVisibility)>) {}

    fn on_hover_status_change(&self, _: Box<dyn FnMut(bool)>) {}

    fn on_resize(&self, callback: Box<dyn FnMut(Size<Pixels>, f32)>) {
        self.callbacks.borrow_mut().resize = Some(callback);
    }

    fn on_moved(&self, _: Box<dyn FnMut()>) {}

    fn on_display_changed(&self, _: Box<dyn FnMut()>) {}

    fn on_should_close(&self, _: Box<dyn FnMut() -> bool>) {}

    fn on_close(&self, callback: Box<dyn FnOnce()>) {
        self.callbacks.borrow_mut().close = Some(callback);
    }

    fn on_hit_test_window_control(&self, _: Box<dyn FnMut() -> Option<WindowControlArea>>) {}

    fn on_appearance_changed(&self, _: Box<dyn FnMut()>) {}

    fn draw(&self, scene: &Scene) {
        let mut s = self.state.borrow_mut();
        let device = size(
            DevicePixels((f32::from(s.bounds.size.width) * s.scale).round() as i32),
            DevicePixels((f32::from(s.bounds.size.height) * s.scale).round() as i32),
        );
        let State { renderer, sink, .. } = &mut *s;
        if let Err(e) = renderer.render(scene, device, &mut hand(sink)) {
            log::warn!("offscreen frame failed: {e:#}");
        }
        drop(s);
        self.collect_later();
    }

    fn sprite_atlas(&self) -> Arc<dyn PlatformAtlas> {
        self.state.borrow().renderer.sprite_atlas()
    }

    fn is_subpixel_rendering_supported(&self) -> bool {
        false
    }

    fn update_ime_position(&self, _: Bounds<Pixels>) {}

    fn gpu_specs(&self) -> Option<GpuSpecs> {
        None
    }

    fn set_frame_sink(&self, sink: FrameSink) {
        self.state.borrow_mut().sink = Some(sink);
        (self.waker())();
    }
}

impl Drop for OffscreenWindow {
    fn drop(&mut self) {
        let close = self.callbacks.borrow_mut().close.take();
        if let Some(close) = close {
            close();
        }
    }
}
