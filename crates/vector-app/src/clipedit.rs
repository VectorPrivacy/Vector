//! The trim editor: a filmstrip with a handle at each end of what's kept, the picture at
//! whichever one is moving, and the kept part playing on a loop.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Duration;

use gpui::prelude::*;
use gpui::{
    AnyElement, Bounds, Context, CursorStyle, EventEmitter, FocusHandle, FontWeight, HitboxBehavior, KeyDownEvent, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ObjectFit, Pixels, RenderImage, SharedString, TouchDragEvent, TouchPhase, Window,
    canvas, div, px, svg,
};

use crate::audio::AudioInputSpec;
use crate::clipcut::{self, Index, Micros};
use crate::t;
use crate::theme::{ACCENT, TEXT, c, ca, white_a};
use crate::video::{Act, Videos};

/// The preview's key in its own player.
const KEY: &str = "trim";
const STILLS: usize = 14;
const STRIP_H: f32 = 56.;
const HANDLE: f32 = 14.;
/// The shortest range that can be kept.
const SHORTEST: Micros = 500_000;
/// The lengths offered as one-press ranges, from the end back, in seconds.
const LASTS: [u64; 4] = [15, 30, 60, 120];

pub const AVAILABLE: bool = true;

pub enum Event {
    /// Written: where.
    Saved(PathBuf),
    Closed,
}

impl EventEmitter<Event> for ClipEditor {}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Grip {
    Start,
    End,
    Head,
}

struct Saving {
    /// Thousandths.
    done: Arc<AtomicU32>,
    stop: Arc<AtomicBool>,
}

/// The range kept, as pictures: from `start` up to but not including `end`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Range {
    start: usize,
    end: usize,
}

fn time_of(index: &Index, frame: usize) -> Micros {
    index.frames.get(frame).copied().unwrap_or(index.duration)
}

/// The boundary between pictures nearest `at`.
fn edge(index: &Index, at: Micros) -> usize {
    let after = index.frames.partition_point(|&t| t < at);
    if after > 0 && at - time_of(index, after - 1) <= time_of(index, after) - at { after - 1 } else { after }
}

impl Range {
    fn all(index: &Index) -> Range {
        Range { start: 0, end: index.frames.len() }
    }

    /// The last `len` of the clip.
    fn last(index: &Index, len: Micros) -> Range {
        let end = index.frames.len();
        Range { start: edge(index, (index.duration - len).max(0)).min(end.saturating_sub(1)), end }
    }

    /// `grip` moved to the boundary `to`, stopping short of the other end.
    fn moved(self, index: &Index, grip: Grip, to: usize) -> Range {
        let n = index.frames.len();
        let shortest = SHORTEST.min(index.duration);
        match grip {
            Grip::Start => {
                let limit = time_of(index, self.end) - shortest;
                let last = index.frames.partition_point(|&t| t <= limit).saturating_sub(1);
                Range { start: to.min(last), ..self }
            }
            Grip::End => {
                let limit = time_of(index, self.start) + shortest;
                let first = index.frames.partition_point(|&t| t < limit);
                Range { end: to.clamp(first.min(n), n), ..self }
            }
            Grip::Head => self,
        }
    }
}

/// `1:05.3`.
fn clock(us: Micros) -> String {
    let tenths = us.max(0) / 100_000;
    format!("{}:{:02}.{}", tenths / 600, tenths / 10 % 60, tenths % 10) // i18n-exempt: a time
}

/// Where a saved trim goes: the original's place, or a new name in `into`.
fn target(source: &Path, into: &Path, replace: bool) -> PathBuf {
    if replace {
        return source.with_extension("mp4");
    }
    let stem = source.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let name = format!("{stem} ({}).mp4", t::trim_file_suffix()); // i18n-exempt: file name
    vector_core::crypto::resolve_unique_filename(into, &name)
}

pub struct ClipEditor {
    path: PathBuf,
    /// Where a copy is written.
    into: PathBuf,
    videos: Videos,
    index: Option<Arc<Index>>,
    unreadable: bool,
    range: Range,
    stills: Vec<Option<Arc<RenderImage>>>,
    /// The end the arrow keys move.
    active: Grip,
    drag: Option<Grip>,
    /// The playhead, in microseconds.
    head: Micros,
    replace: bool,
    saving: Option<Saving>,
    failed: bool,
    focus: FocusHandle,
    focused: bool,
    wake: bool,
}

impl ClipEditor {
    pub fn new(path: PathBuf, into: PathBuf, cx: &mut Context<Self>) -> Self {
        let read = path.clone();
        cx.spawn(async move |this, cx| {
            let index = cx.background_executor().spawn(async move { clipcut::index(&read) }).await;
            let stills = this
                .update(cx, |e, cx| {
                    cx.notify();
                    match index {
                        Ok(index) if index.frames.len() > 1 => {
                            e.range = Range::all(&index);
                            let at: Vec<u64> = (0..STILLS).map(|i| (index.duration * i as i64 / STILLS as i64 / 1000) as u64).collect();
                            e.index = Some(Arc::new(index));
                            Some((e.path.clone(), at))
                        }
                        _ => {
                            e.unreadable = true;
                            None
                        }
                    }
                })
                .ok()
                .flatten();
            let Some((path, at)) = stills else { return };
            let (tx, mut rx) = futures::channel::mpsc::unbounded();
            cx.background_executor()
                .spawn(async move {
                    crate::video::stills(&path, (160, 112), &at, &mut |i, image| tx.unbounded_send((i, image)).is_ok());
                })
                .detach();
            use futures::StreamExt as _;
            while let Some((i, image)) = rx.next().await {
                let alive = this.update(cx, |e, cx| {
                    e.stills[i] = Some(Arc::new(RenderImage::new(vec![image::Frame::new(image)])));
                    cx.notify();
                });
                if alive.is_err() {
                    return;
                }
            }
        })
        .detach();
        Self {
            path,
            into,
            videos: Videos::default(),
            index: None,
            unreadable: false,
            range: Range { start: 0, end: 0 },
            stills: vec![None; STILLS],
            active: Grip::Start,
            drag: None,
            head: 0,
            replace: false,
            saving: None,
            failed: false,
            focus: cx.focus_handle(),
            focused: false,
            wake: false,
        }
    }

    /// Stops the preview and its sound: the editor is off screen or going.
    pub fn hush(&mut self) {
        self.videos.pause(KEY);
    }

    fn input(&self) -> AudioInputSpec {
        AudioInputSpec::File(self.path.clone())
    }

    fn playing(&self) -> bool {
        self.videos.playing().is_some()
    }

    fn duration_ms(&self) -> u64 {
        self.videos.clip(KEY).map_or(0, |c| c.duration())
    }

    /// Shows the picture at `at`, wherever playback is.
    fn seek(&mut self, at: Micros) {
        self.head = at;
        let total = self.duration_ms();
        if total == 0 {
            return;
        }
        // The decoder shows the first picture within 34 ms before what it is asked for.
        let ms = at as u64 / 1000 + 33;
        let f = ms.min(total) as f32 / total as f32;
        let input = self.input();
        self.videos.act(KEY, Some(input.clone()), Act::Seek(f, false));
        self.videos.act(KEY, Some(input), Act::Seek(f, true));
    }

    fn play_pause(&mut self) {
        let Some(index) = &self.index else { return };
        if self.playing() {
            self.videos.pause(KEY);
            return;
        }
        let (from, to) = (time_of(index, self.range.start), time_of(index, self.range.end));
        // From where the playhead was left, or the start when that is outside what's kept.
        if self.head < from || self.head + 100_000 >= to {
            self.seek(from);
        }
        let input = self.input();
        self.videos.act(KEY, Some(input), Act::Toggle);
    }

    /// Runs the preview: probe, frames, and back to the start at the end of the range.
    fn run(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.videos.scale = window.scale_factor();
        let input = self.input();
        self.videos.want_probe(KEY, &input);
        for work in std::mem::take(&mut self.videos.queue) {
            let done = crate::video::run(work);
            cx.spawn(async move |this, cx| {
                let Ok(crate::video::WorkDone::Probed(att, info)) = done.await else { return };
                this.update(cx, |e, cx| {
                    e.videos.probed(att, info);
                    e.videos.size_for(KEY, (1280., 720.));
                    e.seek(0);
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
        let next = self.videos.tick();
        for old in std::mem::take(&mut self.videos.retired) {
            let _ = window.drop_image(old.clone());
            self.videos.recycle(old);
        }
        if let Some(index) = &self.index
            && self.drag.is_none()
            && let Some(clip) = self.videos.clip(KEY)
        {
            let (from, to) = (time_of(index, self.range.start), time_of(index, self.range.end));
            let at = clip.position() as Micros * 1000;
            if clip.playing {
                self.head = at.min(to);
                // The player's own clock may stop a hair short of the index's last picture.
                if at >= to || at + 1000 >= clip.duration() as Micros * 1000 {
                    self.seek(from);
                    window.request_animation_frame();
                }
            }
        }
        match next {
            Some(d) if d.is_zero() => window.request_animation_frame(),
            Some(d) if !self.wake => {
                self.wake = true;
                cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(d.max(Duration::from_millis(4))).await;
                    this.update(cx, |e, cx| {
                        e.wake = false;
                        cx.notify();
                    })
                    .ok();
                })
                .detach();
            }
            _ => {}
        }
    }

    /// Moves `grip` to the boundary nearest `at` and shows the picture there.
    fn drag_to(&mut self, grip: Grip, at: Micros, cx: &mut Context<Self>) {
        let Some(index) = &self.index else { return };
        self.failed = false;
        let was = self.range;
        match grip {
            Grip::Head => {
                let at = at.clamp(0, index.duration);
                let t = time_of(index, index.frame_at(at));
                if t != self.head {
                    self.seek(t);
                }
            }
            _ => {
                self.range = was.moved(index, grip, edge(index, at));
                if self.range != was {
                    let shown = if grip == Grip::Start { self.range.start } else { self.range.end - 1 };
                    let t = time_of(index, shown);
                    self.seek(t);
                }
            }
        }
        cx.notify();
    }

    fn press(&mut self, grip: Grip, at: Micros, cx: &mut Context<Self>) {
        self.drag = Some(grip);
        if grip != Grip::Head {
            self.active = grip;
        }
        self.videos.pause(KEY);
        self.drag_to(grip, at, cx);
    }

    fn release(&mut self, cx: &mut Context<Self>) {
        if self.drag.take().is_some() {
            cx.notify();
        }
    }

    /// The active end a picture, or a second, earlier or later.
    fn nudge(&mut self, by: i64, seconds: bool, cx: &mut Context<Self>) {
        let Some(index) = &self.index else { return };
        let at = if self.active == Grip::Start { self.range.start } else { self.range.end };
        let to = if seconds {
            edge(index, (time_of(index, at) + by * 1_000_000).clamp(0, index.duration))
        } else {
            (at as i64 + by).clamp(0, index.frames.len() as i64) as usize
        };
        let t = time_of(index, to);
        let grip = self.active;
        self.videos.pause(KEY);
        self.drag_to(grip, t, cx);
    }

    /// Sets `grip` to where the playhead is.
    fn mark(&mut self, grip: Grip, cx: &mut Context<Self>) {
        let Some(index) = &self.index else { return };
        let frame = index.frame_at(self.head) + usize::from(grip == Grip::End);
        self.range = self.range.moved(index, grip, frame);
        self.active = grip;
        cx.notify();
    }

    fn pick(&mut self, range: Range, cx: &mut Context<Self>) {
        let Some(index) = &self.index else { return };
        self.range = range;
        self.failed = false;
        self.active = Grip::Start;
        let from = time_of(index, range.start);
        self.videos.pause(KEY);
        self.seek(from);
        self.play_pause();
        cx.notify();
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        match &self.saving {
            Some(s) => s.stop.store(true, Ordering::Relaxed),
            None => {
                self.videos.stop(KEY);
                cx.emit(Event::Closed);
            }
        }
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let Some(index) = &self.index else { return };
        if self.saving.is_some() || self.range == Range::all(index) {
            return;
        }
        let (from, to) = (time_of(index, self.range.start), time_of(index, self.range.end));
        let saving = Saving { done: Arc::default(), stop: Arc::default() };
        let (done, stop) = (saving.done.clone(), saving.stop.clone());
        self.saving = Some(saving);
        self.failed = false;
        self.videos.stop(KEY);
        let (source, replace) = (self.path.clone(), self.replace);
        let out = target(&source, &self.into, replace);
        let job = cx.background_executor().spawn(async move {
            let res = clipcut::cut(&source, &out, from, to, |f| {
                done.store((f * 1000.) as u32, Ordering::Relaxed);
                !stop.load(Ordering::Relaxed)
            });
            if res.is_ok() && replace && out != source {
                let _ = std::fs::remove_file(&source);
            }
            res.map(|cut| {
                log::info!("[trim] {} pictures copied, {} encoded", cut.copied, cut.encoded);
                out
            })
        });
        cx.spawn(async move |this, cx| {
            let res = job.await;
            this.update(cx, |e, cx| {
                e.saving = None;
                match res {
                    Ok(out) => cx.emit(Event::Saved(out)),
                    Err(clipcut::Error::Cancelled) => {}
                    Err(clipcut::Error::Failed(why)) => {
                        log::warn!("[trim] {why}");
                        e.failed = true;
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        // The bar fills while the file is written.
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_millis(50)).await;
                let still = this.update(cx, |e, cx| {
                    cx.notify();
                    e.saving.is_some()
                });
                if !matches!(still, Ok(true)) {
                    return;
                }
            }
        })
        .detach();
        cx.notify();
    }

    fn key(&mut self, e: &KeyDownEvent, cx: &mut Context<Self>) {
        let k = e.keystroke.key.as_str();
        match k {
            "escape" => self.close(cx),
            _ if self.saving.is_some() => {}
            "space" => self.play_pause(),
            "left" => self.nudge(-1, e.keystroke.modifiers.shift, cx),
            "right" => self.nudge(1, e.keystroke.modifiers.shift, cx),
            "i" | "[" => self.mark(Grip::Start, cx),
            "o" | "]" => self.mark(Grip::End, cx),
            "tab" => self.active = if self.active == Grip::Start { Grip::End } else { Grip::Start },
            "enter" => self.save(cx),
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }

    /// The filmstrip and its handles. Pointer input reads against the strip's own bounds.
    fn strip(&self, index: &Index, cx: &mut Context<Self>) -> AnyElement {
        let total = index.duration.max(1) as f32;
        let a = time_of(index, self.range.start) as f32 / total;
        let b = time_of(index, self.range.end) as f32 / total;
        let head = self.head as f32 / total;
        let playing = self.playing();
        let stills = self.stills.iter().map(|s| {
            div().flex_1().h_full().overflow_hidden().bg(white_a(0.05)).children(
                s.clone().map(|i| crate::pic::img(gpui::ImageSource::Render(i)).size_full().object_fit(ObjectFit::Cover)),
            )
        });
        let shade = || div().absolute().top_0().bottom_0().bg(ca(0, 0, 0, 0.68));
        let handle = |grip: Grip| {
            let lit = self.drag == Some(grip) || (self.drag.is_none() && self.active == grip);
            div()
                .absolute()
                .top(px(-3.))
                .bottom(px(-3.))
                .w(px(HANDLE))
                .rounded(px(5.))
                .bg(c(ACCENT))
                .when(lit, |d| d.border_2().border_color(white_a(0.95)))
                .flex()
                .items_center()
                .justify_center()
                .child(div().w(px(2.)).h(px(20.)).rounded(px(1.)).bg(ca(0, 0, 0, 0.55)))
        };
        let duration = index.duration;
        let drag = self.drag;
        let me = cx.entity();
        let pointer = canvas(
            |bounds, window, _| {
                let reach = Bounds::new(
                    gpui::point(bounds.origin.x - px(HANDLE), bounds.origin.y - px(8.)),
                    gpui::size(bounds.size.width + px(HANDLE * 2.), bounds.size.height + px(16.)),
                );
                window.insert_hitbox(reach, HitboxBehavior::Normal)
            },
            move |bounds: Bounds<Pixels>, hitbox, window, _| {
                window.set_cursor_style(if drag.is_some() { CursorStyle::ResizeLeftRight } else { CursorStyle::PointingHand }, &hitbox);
                let (x0, w) = (f32::from(bounds.origin.x), f32::from(bounds.size.width).max(1.));
                let at = move |x: Pixels| (((f32::from(x) - x0) / w).clamp(0., 1.) as f64 * duration as f64) as Micros;
                // The handles sit outside the range, so a press on one is never on the other.
                let grip = move |x: Pixels| {
                    let x = f32::from(x) - x0;
                    let (left, right) = (a * w, b * w);
                    if (left - HANDLE - 4. ..=left + 3.).contains(&x) {
                        Grip::Start
                    } else if (right - 3. ..=right + HANDLE + 4.).contains(&x) {
                        Grip::End
                    } else {
                        Grip::Head
                    }
                };
                // A handle is held by its middle, half its width outside the edge it marks.
                let target = move |g: Grip, x: Pixels| match g {
                    Grip::Start => at(x + px(HANDLE / 2.)),
                    Grip::End => at(x - px(HANDLE / 2.)),
                    Grip::Head => at(x),
                };
                let (entity, hit) = (me.clone(), hitbox.clone());
                window.on_mouse_event(move |e: &MouseDownEvent, phase, window, cx| {
                    if phase.bubble() && e.button == MouseButton::Left && hit.is_hovered(window) {
                        cx.stop_propagation();
                        let g = grip(e.position.x);
                        entity.update(cx, |ed, cx| ed.press(g, target(g, e.position.x), cx));
                    }
                });
                let entity = me.clone();
                window.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
                    if phase.bubble() && e.dragging() {
                        entity.update(cx, |ed, cx| {
                            if let Some(g) = ed.drag {
                                ed.drag_to(g, target(g, e.position.x), cx);
                            }
                        });
                    }
                });
                let entity = me.clone();
                window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
                    if phase.bubble() {
                        entity.update(cx, |ed, cx| ed.release(cx));
                    }
                });
                let (entity, hit) = (me.clone(), hitbox.clone());
                window.on_mouse_event(move |e: &TouchDragEvent, phase, window, cx| {
                    if !phase.bubble() {
                        return;
                    }
                    match e.phase {
                        TouchPhase::Started if !window.default_prevented() && hit.is_hovered(window) => {
                            window.prevent_default();
                            let g = grip(e.position.x);
                            entity.update(cx, |ed, cx| ed.press(g, target(g, e.position.x), cx));
                        }
                        TouchPhase::Moved => entity.update(cx, |ed, cx| {
                            if let Some(g) = ed.drag {
                                ed.drag_to(g, target(g, e.position.x), cx);
                            }
                        }),
                        TouchPhase::Ended | TouchPhase::Cancelled => entity.update(cx, |ed, cx| ed.release(cx)),
                        _ => {}
                    }
                });
            },
        )
        .absolute()
        .size_full();
        div()
            .px(px(HANDLE))
            .py(px(4.))
            .child(
                div()
                    .relative()
                    .h(px(STRIP_H))
                    .w_full()
                    .child(div().absolute().inset_0().rounded(px(4.)).overflow_hidden().flex().children(stills))
                    .child(shade().left_0().w(gpui::relative(a)))
                    .child(shade().right_0().w(gpui::relative(1. - b)))
                    .child(div().absolute().top(px(-3.)).bottom(px(-3.)).left(gpui::relative(a)).w(gpui::relative(b - a)).border_t_3().border_b_3().border_color(c(ACCENT)))
                    .child(handle(Grip::Start).left(gpui::relative(a)).ml(px(-HANDLE)))
                    .child(handle(Grip::End).left(gpui::relative(b)))
                    .when(playing || self.drag == Some(Grip::Head) || (head > a + 0.002 && head < b - 0.002), |d| {
                        d.child(div().absolute().top(px(-5.)).bottom(px(-5.)).left(gpui::relative(head)).ml(px(-1.)).w(px(2.)).rounded(px(1.)).bg(gpui::white()))
                    })
                    .child(pointer),
            )
            .into_any_element()
    }
}

fn readout(label: SharedString, value: String, strong: bool) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(2.))
        .child(div().text_size(px(11.)).text_color(c(0x8a8a8a)).child(label))
        .child(div().text_size(px(if strong { 17. } else { 14. })).when(strong, |d| d.font_weight(FontWeight::SEMIBOLD)).text_color(c(TEXT)).child(value))
}

impl Render for ClipEditor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !std::mem::replace(&mut self.focused, true) {
            window.focus(&self.focus, cx);
        }
        self.run(window, cx);
        let view = window.viewport_size();
        let (vw, vh) = (f32::from(view.width), f32::from(view.height));
        let w = (vw - 24.).clamp(280., 760.);
        let narrow = w < 520.;
        // What the rest of the card takes, above and below the picture.
        let h = ((w - 32.) * 9. / 16.).min(vh - if narrow { 330. } else { 290. }).max(120.);
        let press = |id: &'static str, label: SharedString, primary: bool, live: bool| {
            div()
                .id(id)
                .h(px(34.))
                .px(px(16.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(8.))
                .text_size(px(13.5))
                .font_weight(FontWeight::SEMIBOLD)
                .map(|d| if primary { d.bg(c(ACCENT)).text_color(ca(0, 0, 0, 0.9)) } else { d.bg(white_a(0.08)).text_color(c(TEXT)) })
                .when(!live, |d| d.opacity(0.4))
                .when(live, |d| d.cursor_pointer().hover(|d| d.opacity(0.85)))
                .child(label)
        };
        let picture = self.videos.clip(KEY).and_then(|c| c.picture());
        let stage = div()
            .id("trim-stage")
            .relative()
            .w_full()
            .h(px(h))
            .rounded(px(10.))
            .overflow_hidden()
            .bg(gpui::black())
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .on_click(cx.listener(|e, _, _, cx| {
                e.play_pause();
                cx.notify();
            }))
            .children(picture.map(|i| crate::pic::img(gpui::ImageSource::Render(i)).absolute().inset_0().size_full().object_fit(ObjectFit::Contain)))
            .when(self.unreadable, |d| d.child(div().text_color(c(0x9a9a9a)).child(t::trim_unreadable())));

        let body = self.index.clone().map(|index| {
            let (from, to) = (time_of(&index, self.range.start), time_of(&index, self.range.end));
            let whole = self.range == Range::all(&index);
            let saving = self.saving.as_ref().map(|s| s.done.load(Ordering::Relaxed));
            let lasts = LASTS.iter().filter(|&&s| (s as i64 * 1_000_000) < index.duration).map(|&s| {
                let range = Range::last(&index, s as i64 * 1_000_000);
                let on = self.range == range;
                let length = if s < 120 { t::overlay_secs(s) } else { t::overlay_mins(s / 60) };
                div()
                    .id(("trim-last", s as usize))
                    .h(px(28.))
                    .px(px(12.))
                    .flex()
                    .items_center()
                    .rounded_full()
                    .border_1()
                    .border_color(if on { c(ACCENT) } else { white_a(0.12) })
                    .text_size(px(12.5))
                    .text_color(c(TEXT))
                    .cursor_pointer()
                    .hover(|d| d.bg(white_a(0.07)))
                    .on_click(cx.listener(move |e, _, _, cx| e.pick(range, cx)))
                    .child(t::trim_last(length.as_ref()))
                    .into_any_element()
            });
            let lasts: Vec<AnyElement> = lasts.collect();
            let reset = (!whole).then(|| {
                let all = Range::all(&index);
                div()
                    .id("trim-whole")
                    .h(px(28.))
                    .px(px(12.))
                    .flex()
                    .items_center()
                    .text_size(px(12.5))
                    .text_color(c(0x9a9a9a))
                    .cursor_pointer()
                    .hover(|d| d.text_color(c(TEXT)))
                    .on_click(cx.listener(move |e, _, _, cx| e.pick(all, cx)))
                    .child(t::trim_whole())
            });
            let playing = self.playing();
            let play = div()
                .id("trim-play")
                .size(px(40.))
                .rounded_full()
                .bg(white_a(0.1))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|d| d.bg(white_a(0.16)))
                .aria_label(if playing { t::trim_pause() } else { t::trim_play() })
                .on_click(cx.listener(|e, _, _, cx| {
                    e.play_pause();
                    cx.notify();
                }))
                .child(svg().path(if playing { "ui/m3d-pause.svg" } else { "ui/m3d-play.svg" }).size(px(16.)).text_color(c(TEXT)));
            let replace = div()
                .id("trim-replace")
                .flex()
                .items_center()
                .gap(px(8.))
                .cursor_pointer()
                .on_click(cx.listener(|e, _, _, cx| {
                    e.replace = !e.replace;
                    cx.notify();
                }))
                .child(crate::filepreview::neon_toggle(self.replace))
                .child(div().text_size(px(13.)).text_color(c(0xb4b4b4)).child(t::trim_replace()));
            let save_label = match saving {
                Some(done) => t::trim_saving(u64::from(done) / 10),
                None => t::trim_save(),
            };
            let footer = div()
                .flex()
                .when(narrow, |d| d.flex_col().items_stretch())
                .when(!narrow, |d| d.items_center().justify_between())
                .gap(px(10.))
                .child(replace)
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .gap(px(8.))
                        .child(press("trim-cancel", t::dialog_cancel(), false, true).on_click(cx.listener(|e, _, _, cx| e.close(cx))))
                        .child(press("trim-save", save_label, true, saving.is_none() && !whole).on_click(cx.listener(|e, _, _, cx| e.save(cx)))),
                );
            div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(self.strip(&index, cx))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(readout(t::trim_start(), clock(from), false))
                        .child(div().flex().items_center().gap(px(20.)).child(play).child(readout(t::trim_selected(), clock(to - from), true)))
                        .child(readout(t::trim_end(), clock(to), false)),
                )
                .child(div().flex().flex_wrap().justify_center().gap(px(8.)).children(lasts).children(reset))
                .when(self.failed, |d| d.child(div().text_size(px(13.)).text_color(c(0xff6b6b)).child(t::trim_failed())))
                .child(footer)
        });

        div()
            .id("trim-backdrop")
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .bg(ca(0, 0, 0, 0.72))
            .font_family(crate::theme::INTER)
            .text_color(c(TEXT))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|e, k: &KeyDownEvent, _, cx| e.key(k, cx)))
            .child(
                div()
                    .id("trim-card")
                    .w(px(w))
                    .p(px(16.))
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .rounded(px(16.))
                    .bg(c(0x121212))
                    .border_1()
                    .border_color(white_a(0.09))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(div().text_size(px(16.)).font_weight(FontWeight::SEMIBOLD).child(t::trim_title()))
                            .child(
                                div()
                                    .id("trim-close")
                                    .size(px(26.))
                                    .rounded_full()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .hover(|d| d.bg(white_a(0.1)))
                                    .aria_label(t::dialog_cancel())
                                    .on_click(cx.listener(|e, _, _, cx| e.close(cx)))
                                    .child(svg().path("ui/chrome-close.svg").size(px(12.)).text_color(c(TEXT))),
                            ),
                    )
                    .child(stage)
                    .children(body),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index() -> Index {
        Index { frames: (0..300).map(|n| n * 1_000_000 / 30).collect(), duration: 10_000_000 }
    }

    #[test]
    fn a_handle_stops_half_a_second_short_of_the_other() {
        let i = index();
        let all = Range::all(&i);
        assert_eq!(all.moved(&i, Grip::Start, 299).start, 285);
        assert_eq!(all.moved(&i, Grip::End, 0).end, 15);
        assert_eq!(all.moved(&i, Grip::End, 999).end, 300);
    }

    #[test]
    fn the_last_seconds_end_where_the_clip_does() {
        let i = index();
        assert_eq!(Range::last(&i, 3_000_000), Range { start: 210, end: 300 });
        assert_eq!(Range::last(&i, 60_000_000), Range::all(&i));
    }

    #[test]
    fn an_edge_is_the_nearest_between_pictures() {
        let i = index();
        assert_eq!(edge(&i, 0), 0);
        assert_eq!(edge(&i, 30_000), 1);
        assert_eq!(edge(&i, 9_999_000), 300);
        assert_eq!(clock(65_340_000), "1:05.3");
    }
}
