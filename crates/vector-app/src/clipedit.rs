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
/// The width of a handle, and the depth of the frame's top and bottom edges.
const CAP: f32 = 16.;
const RIM: f32 = 3.;
/// The shortest range that can be kept.
const SHORTEST: Micros = 500_000;
/// A time this close to a picture's is taken as that picture's.
const SNAP: Micros = 40_000;
/// What an arrow key moves where the next picture is further off than this.
const STEP: Micros = 100_000;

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

/// The range kept, in time: a recording holds one picture for as long as the screen is still,
/// so pictures are too coarse to count in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Range {
    start: Micros,
    end: Micros,
}

/// The boundaries between pictures just before and after `at`.
fn around(index: &Index, at: Micros) -> (Option<Micros>, Option<Micros>) {
    let i = index.frames.partition_point(|&t| t < at);
    let before = i.checked_sub(1).map(|i| index.frames[i]);
    let j = index.frames.partition_point(|&t| t <= at);
    let after = index.frames.get(j).copied().or_else(|| (index.duration > at).then_some(index.duration));
    (before, after)
}

/// `at`, or the picture boundary it all but touches.
fn snap(index: &Index, at: Micros) -> Micros {
    let at = at.clamp(0, index.duration);
    let (before, after) = around(index, at);
    let exact = index.frames.binary_search(&at).is_ok() || at == index.duration;
    let near = [before, after].into_iter().flatten().min_by_key(|t| (t - at).abs());
    match near {
        Some(t) if !exact && (t - at).abs() <= SNAP => t,
        _ => at,
    }
}

/// One arrow press from `at`: the next picture, or a tenth of a second through a still one.
fn step(index: &Index, at: Micros, forward: bool) -> Micros {
    let (before, after) = around(index, at);
    let next = if forward { after } else { before };
    let far = at + if forward { STEP } else { -STEP };
    next.filter(|t| (t - at).abs() <= STEP).unwrap_or(far).clamp(0, index.duration)
}

impl Range {
    fn all(index: &Index) -> Range {
        Range { start: 0, end: index.duration }
    }

    /// `grip` moved to `to`, stopping short of the other end.
    fn moved(self, index: &Index, grip: Grip, to: Micros) -> Range {
        let shortest = SHORTEST.min(index.duration);
        match grip {
            Grip::Start => Range { start: to.min(self.end - shortest).max(0), ..self },
            Grip::End => Range { end: to.max(self.start + shortest).min(index.duration), ..self },
            Grip::Head => self,
        }
    }
}

/// `1:05.3`.
fn clock(us: Micros) -> String {
    let tenths = us.max(0) / 100_000;
    format!("{}:{:02}.{}", tenths / 600, tenths / 10 % 60, tenths % 10) // i18n-exempt: a time
}

/// Where a trim goes: over the original, or a new name in `copy_to` where the original is
/// someone's own file. A trim is always an MP4, so another kind takes a free name beside it.
fn target(source: &Path, copy_to: Option<&Path>) -> PathBuf {
    let stem = source.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    match copy_to {
        Some(dir) => {
            let name = format!("{stem} ({}).mp4", t::trim_file_suffix()); // i18n-exempt: file name
            vector_core::crypto::resolve_unique_filename(dir, &name)
        }
        None if source.extension().is_some_and(|e| e.eq_ignore_ascii_case("mp4")) => source.to_path_buf(),
        None => {
            let name = format!("{stem}.mp4"); // i18n-exempt: file name
            vector_core::crypto::resolve_unique_filename(source.parent().unwrap_or(Path::new("")), &name)
        }
    }
}

pub struct ClipEditor {
    path: PathBuf,
    /// Where a copy is written; without it the trim replaces the file.
    copy_to: Option<PathBuf>,
    videos: Videos,
    index: Option<Arc<Index>>,
    unreadable: bool,
    range: Range,
    stills: Vec<Option<Arc<RenderImage>>>,
    /// The end the arrow keys move.
    active: Grip,
    drag: Option<Grip>,
    /// How far right of the edge it marks a held handle was taken, in pixels.
    grab: f32,
    /// The preview is playing the kept part round and round.
    looping: bool,
    /// The time the preview was last sent to.
    shown: Micros,
    /// Playing resumes when the held playhead is let go.
    resume: bool,
    /// The playhead, in microseconds.
    head: Micros,
    saving: Option<Saving>,
    failed: bool,
    focus: FocusHandle,
    focused: bool,
}

impl ClipEditor {
    pub fn new(path: PathBuf, copy_to: Option<PathBuf>, cx: &mut Context<Self>) -> Self {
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
            copy_to,
            videos: Videos::default(),
            index: None,
            unreadable: false,
            range: Range { start: 0, end: 0 },
            stills: vec![None; STILLS],
            active: Grip::Start,
            drag: None,
            grab: 0.,
            looping: false,
            shown: 0,
            resume: false,
            head: 0,
            saving: None,
            failed: false,
            focus: cx.focus_handle(),
            focused: false,
        }
    }

    /// Stops the preview and its sound: the editor is off screen or going.
    pub fn hush(&mut self) {
        self.pause();
    }

    fn pause(&mut self) {
        self.looping = false;
        self.videos.pause(KEY);
    }

    fn input(&self) -> AudioInputSpec {
        AudioInputSpec::File(self.path.clone())
    }

    /// The preview's time for `at`, a millisecond in: the player counts whole ones.
    fn preview_ms(at: Micros) -> u64 {
        at as u64 / 1000 + 1
    }

    /// Shows the picture on screen at `at`: live under a held handle, else to play on from.
    fn seek(&mut self, at: Micros) {
        (self.head, self.shown) = (at, at);
        let input = Some(self.input());
        if self.drag.is_some() {
            self.videos.scrub_to(KEY, input, Self::preview_ms(at));
        } else {
            self.videos.scrub_end(KEY, input, Self::preview_ms(at));
        }
    }

    fn play(&mut self) {
        self.looping = true;
        if self.videos.playing().is_none() {
            let input = self.input();
            self.videos.act(KEY, Some(input), Act::Toggle);
        }
    }

    fn play_pause(&mut self) {
        if self.index.is_none() {
            return;
        }
        if self.looping {
            self.pause();
            return;
        }
        // From where the playhead was left, or the start when that is outside what's kept.
        if self.head < self.range.start || self.head + STEP >= self.range.end {
            self.seek(self.range.start);
        }
        self.play();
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
                    e.seek(e.shown);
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
        if self.looping
            && self.drag.is_none()
            && let Some(clip) = self.videos.clip(KEY)
        {
            let at = clip.position() as Micros * 1000;
            if at >= self.range.end || (!clip.playing && !clip.loading) {
                self.seek(self.range.start);
                self.play();
            } else {
                self.head = at.max(self.range.start);
            }
        }
        // Every frame while anything moves: the playhead runs on where the picture holds still.
        if self.looping || next.is_some_and(|d| d.is_zero()) {
            window.request_animation_frame();
        }
    }

    /// Moves `grip` to `at` and shows the picture there.
    fn drag_to(&mut self, grip: Grip, at: Micros, cx: &mut Context<Self>) {
        let Some(index) = &self.index else { return };
        self.failed = false;
        let was = self.range;
        match grip {
            Grip::Head => {
                let at = at.clamp(0, index.duration);
                if at != self.head {
                    self.seek(at);
                }
            }
            _ => {
                self.range = was.moved(index, grip, snap(index, at));
                if self.range != was {
                    self.show(grip);
                }
            }
        }
        cx.notify();
    }

    /// The first picture kept, or the last.
    fn show(&mut self, grip: Grip) {
        if grip == Grip::Start {
            self.seek(self.range.start);
        } else {
            // Two milliseconds short: the picture at `end` itself is the first one cut.
            self.seek((self.range.end - 2_000).max(0));
            self.head = self.range.end;
        }
    }

    fn press(&mut self, grip: Grip, grab: f32, at: Micros, cx: &mut Context<Self>) {
        self.resume = grip == Grip::Head && self.looping;
        self.pause();
        self.drag = Some(grip);
        self.grab = grab;
        if grip == Grip::Head {
            self.drag_to(grip, at, cx);
        } else {
            self.active = grip;
            self.show(grip);
            cx.notify();
        }
    }

    fn release(&mut self, cx: &mut Context<Self>) {
        if self.drag.take().is_none() {
            return;
        }
        let input = Some(self.input());
        self.videos.scrub_end(KEY, input, Self::preview_ms(self.shown));
        // Outside what's kept, playing would only jump back to the start.
        if std::mem::take(&mut self.resume) && self.head >= self.range.start && self.head < self.range.end {
            self.play();
        }
        cx.notify();
    }

    /// The active end a picture, or a second, earlier or later.
    fn nudge(&mut self, by: i64, seconds: bool, cx: &mut Context<Self>) {
        let Some(index) = &self.index else { return };
        let at = if self.active == Grip::Start { self.range.start } else { self.range.end };
        let to = if seconds { snap(index, at + by * 1_000_000) } else { step(index, at, by > 0) };
        self.range = self.range.moved(index, self.active, to);
        self.pause();
        self.show(self.active);
        cx.notify();
    }

    /// Sets `grip` to where the playhead is.
    fn mark(&mut self, grip: Grip, cx: &mut Context<Self>) {
        let Some(index) = &self.index else { return };
        self.range = self.range.moved(index, grip, snap(index, self.head));
        self.active = grip;
        cx.notify();
    }

    /// Stops a save under way, or else closes.
    pub fn close(&mut self, cx: &mut Context<Self>) {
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
        let Range { start: from, end: to } = self.range;
        let saving = Saving { done: Arc::default(), stop: Arc::default() };
        let (done, stop) = (saving.done.clone(), saving.stop.clone());
        self.saving = Some(saving);
        self.failed = false;
        self.looping = false;
        self.videos.stop(KEY);
        let (source, replace) = (self.path.clone(), self.copy_to.is_none());
        let out = target(&source, self.copy_to.as_deref());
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
        let a = self.range.start as f32 / total;
        let b = self.range.end as f32 / total;
        let head = self.head as f32 / total;
        let stills = self.stills.iter().map(|s| {
            div().flex_1().h_full().overflow_hidden().bg(white_a(0.05)).children(
                s.clone().map(|i| crate::pic::img(gpui::ImageSource::Render(i)).size_full().object_fit(ObjectFit::Cover)),
            )
        });
        let film = || div().absolute().top(px(RIM)).bottom(px(RIM));
        // One handle: a grip in the middle of the frame's thick side.
        let grip = |end: Grip| {
            let lit = self.drag == Some(end) || (self.drag.is_none() && self.active == end);
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .w(px(CAP))
                .flex()
                .items_center()
                .justify_center()
                .child(div().w(px(if lit { 4. } else { 3. })).h(px(if lit { 24. } else { 18. })).rounded_full().bg(ca(0, 0, 0, if lit { 0.75 } else { 0.45 })))
        };
        // The handles and the edges joining them are one outline, drawn over the pictures.
        let frame = div().absolute().top_0().bottom_0().left(gpui::relative(a)).w(gpui::relative(b - a)).child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(px(-CAP))
                .right(px(-CAP))
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(px(9.))
                        .border_color(c(ACCENT))
                        .border_t(px(RIM))
                        .border_b(px(RIM))
                        .border_l(px(CAP))
                        .border_r(px(CAP)),
                )
                .child(grip(Grip::Start).left_0())
                .child(grip(Grip::End).right_0()),
        );
        let duration = index.duration;
        let drag = self.drag;
        let me = cx.entity();
        let pointer = canvas(
            |bounds, window, _| {
                let reach = Bounds::new(
                    gpui::point(bounds.origin.x - px(CAP + 8.), bounds.origin.y - px(8.)),
                    gpui::size(bounds.size.width + px((CAP + 8.) * 2.), bounds.size.height + px(16.)),
                );
                window.insert_hitbox(reach, HitboxBehavior::Normal)
            },
            move |bounds: Bounds<Pixels>, hitbox, window, _| {
                let (x0, w) = (f32::from(bounds.origin.x), f32::from(bounds.size.width).max(1.));
                let at = move |x: Pixels| (((f32::from(x) - x0) / w).clamp(0., 1.) as f64 * duration as f64) as Micros;
                // What a press at `x` takes, and how far right of that end's edge it landed.
                // The handles sit outside the range, so a press on one is never on the other.
                let taken = move |x: Pixels| {
                    let x = f32::from(x) - x0;
                    let (left, right) = (a * w, b * w);
                    let start = (left - CAP - 8. ..=left + 4.).contains(&x);
                    let end = (right - 4. ..=right + CAP + 8.).contains(&x);
                    let nearer_start = (x - (left - CAP / 2.)).abs() <= (x - (right + CAP / 2.)).abs();
                    match (start, end) {
                        (true, false) => (Grip::Start, x - left),
                        (false, true) => (Grip::End, x - right),
                        (true, true) if nearer_start => (Grip::Start, x - left),
                        (true, true) => (Grip::End, x - right),
                        (false, false) => (Grip::Head, 0.),
                    }
                };
                let held = drag.is_some_and(|g| g != Grip::Head);
                let over = hitbox.is_hovered(window) && taken(window.mouse_position().x).0 != Grip::Head;
                window.set_cursor_style(if held || (drag.is_none() && over) { CursorStyle::ResizeLeftRight } else { CursorStyle::PointingHand }, &hitbox);
                // The cursor follows what's under it, which only a move tells.
                let hit = hitbox.clone();
                window.on_mouse_event(move |e: &MouseMoveEvent, phase, window, _| {
                    if phase.bubble() && !e.dragging() && hit.is_hovered(window) && (taken(e.position.x).0 != Grip::Head) != over {
                        window.refresh();
                    }
                });
                let (entity, hit) = (me.clone(), hitbox.clone());
                window.on_mouse_event(move |e: &MouseDownEvent, phase, window, cx| {
                    if phase.bubble() && e.button == MouseButton::Left && hit.is_hovered(window) {
                        cx.stop_propagation();
                        let (g, grab) = taken(e.position.x);
                        entity.update(cx, |ed, cx| ed.press(g, grab, at(e.position.x), cx));
                    }
                });
                let entity = me.clone();
                window.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
                    if phase.bubble() && e.dragging() {
                        entity.update(cx, |ed, cx| {
                            if let Some(g) = ed.drag {
                                ed.drag_to(g, at(e.position.x - px(ed.grab)), cx);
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
                            let (g, grab) = taken(e.position.x);
                            entity.update(cx, |ed, cx| ed.press(g, grab, at(e.position.x), cx));
                        }
                        TouchPhase::Moved => entity.update(cx, |ed, cx| {
                            if let Some(g) = ed.drag {
                                ed.drag_to(g, at(e.position.x - px(ed.grab)), cx);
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
            .px(px(CAP))
            .py(px(4.))
            .child(
                div()
                    .relative()
                    .h(px(STRIP_H))
                    .w_full()
                    .child(film().left_0().right_0().rounded(px(6.)).overflow_hidden().flex().children(stills))
                    .child(film().left_0().w(gpui::relative(a)).bg(ca(0, 0, 0, 0.68)))
                    .child(film().right_0().w(gpui::relative(1. - b)).bg(ca(0, 0, 0, 0.68)))
                    .child(frame)
                    // A held handle is the playhead: a line beside it would only double its edge.
                    .when(!matches!(self.drag, Some(Grip::Start | Grip::End)), |d| {
                        d.child(div().absolute().top(px(-4.)).bottom(px(-4.)).left(gpui::relative(head)).ml(px(-1.5)).w(px(3.)).rounded_full().bg(gpui::white()).border_color(ca(0, 0, 0, 0.35)))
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
        let h = ((w - 32.) * 9. / 16.).min(vh - if narrow { 290. } else { 250. }).max(120.);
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
            let Range { start: from, end: to } = self.range;
            let whole = self.range == Range::all(&index);
            let saving = self.saving.as_ref().map(|s| s.done.load(Ordering::Relaxed));
            let playing = self.looping;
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
            let save_label = match saving {
                Some(done) => t::trim_saving(u64::from(done) / 10),
                None => t::trim_save(),
            };
            let footer = div()
                .flex()
                .justify_end()
                .gap(px(8.))
                .child(press("trim-cancel", t::dialog_cancel(), false, true).on_click(cx.listener(|e, _, _, cx| e.close(cx))))
                .child(press("trim-save", save_label, true, saving.is_none() && !whole).on_click(cx.listener(|e, _, _, cx| e.save(cx))));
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

    /// A recording of a screen that changed twice.
    fn still() -> Index {
        Index { frames: vec![0, 12_000_000, 12_033_333], duration: 20_000_000 }
    }

    #[test]
    fn a_handle_stops_half_a_second_short_of_the_other() {
        let i = index();
        let all = Range::all(&i);
        assert_eq!(all.moved(&i, Grip::Start, 99_000_000).start, 9_500_000);
        assert_eq!(all.moved(&i, Grip::End, 0).end, 500_000);
        assert_eq!(all.moved(&i, Grip::End, 99_000_000).end, 10_000_000);
    }

    #[test]
    fn a_still_picture_does_not_hold_the_handles() {
        let i = still();
        assert_eq!(Range::all(&i).moved(&i, Grip::Start, snap(&i, 4_200_000)).start, 4_200_000);
        assert_eq!(snap(&i, 11_980_000), 12_000_000);
        assert_eq!(snap(&i, 19_990_000), 20_000_000);
        assert_eq!(step(&i, 4_000_000, true), 4_100_000);
        assert_eq!(step(&i, 4_000_000, false), 3_900_000);
    }

    #[test]
    fn an_arrow_walks_the_pictures_where_there_are_some() {
        let i = index();
        assert_eq!(step(&i, 0, true), 33_333);
        assert_eq!(step(&i, 33_333, false), 0);
        assert_eq!(step(&i, 10_000_000, true), 10_000_000);
        assert_eq!(clock(65_340_000), "1:05.3");
    }

    #[test]
    fn a_clip_is_trimmed_in_place_and_a_person_s_file_is_copied() {
        let clip = Path::new("/clips/a.mp4");
        assert_eq!(target(clip, None), clip);
        assert_eq!(target(Path::new("/clips/a.mov"), None), Path::new("/clips/a.mp4"));
        assert_ne!(target(clip, Some(Path::new("/elsewhere"))), clip);
    }
}
