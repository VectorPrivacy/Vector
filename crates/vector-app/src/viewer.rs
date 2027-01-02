//! `ImageViewer`: a picture full screen, wheel- or pinch-zoomed, dragged to pan and
//! turned in quarter steps. It opens on the render already on screen and swaps in a full
//! decode when there is a better one.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use web_time::Instant;

use gpui::prelude::*;
use gpui::{AnimationExt, Bounds, Context, EventEmitter, FocusHandle, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PinchEvent, Pixels, Point, RenderImage, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase, Window, canvas, div, point, px, svg};
use crate::kit::Tipped as _;
use crate::pic::img;

use image::Frame;

use crate::theme::{INTER, c};

/// What opens the viewer: the picture on screen, and where a sharper one comes from.
#[derive(Clone)]
pub struct Open {
    pub image: Arc<RenderImage>,
    /// Natural size, in image pixels.
    pub w: u32,
    pub h: u32,
    pub full: Option<Full>,
}

#[derive(Clone)]
pub struct Full {
    pub hash: Option<[u8; 32]>,
    pub path: Option<PathBuf>,
    pub ext: String,
    /// A linked picture, fetched again from what the link cache keeps.
    pub url: Option<String>,
}

impl Full {
    pub fn linked(url: &str) -> Self {
        Self { hash: None, path: None, ext: String::new(), url: Some(url.to_string()) }
    }
}

pub struct Closed;

/// Sharper copies land on whichever viewer shows the picture now: a popped-out one, once it leaves.
type Sink = Rc<RefCell<gpui::WeakEntity<Viewer>>>;

/// A viewer's picture as it stands, for a window of its own: nothing decoded again.
pub struct Handoff {
    image: Arc<RenderImage>,
    cut: Option<Cut>,
    w: u32,
    h: u32,
    turns: u8,
    stream: Option<crate::media::Stream>,
    sink: Sink,
}

impl Handoff {
    /// Its size as it shows, turns included, in image pixels.
    pub fn shown_size(&self) -> (u32, u32) {
        if self.turns % 2 == 1 { (self.h, self.w) } else { (self.w, self.h) }
    }
}

/// The longest side a full decode of an animation keeps, in pixels.
const FULL_MAX: (u32, u32) = (4096, 4096);
/// The most pixels a full decode of a still keeps, whatever its shape: a long comic stays sharp.
const FULL_AREA: u64 = 4096 * 4096;
/// The longest side one texture takes on every GPU we draw with; a longer still is cut in tiles.
const TILE: u32 = 4096;
/// How long a pointer stays still on a word before it selects rather than pans.
const HOLD: Duration = Duration::from_millis(150);
/// How far a held pointer may wander, in points, and still count as still.
const HOLD_SLOP: f32 = 6.;
/// The highlight's settle onto a held word: its length, and the extra it starts with.
const LANDING: Duration = Duration::from_millis(160);
const LANDING_GROW: f32 = 5.;
const MIN_SCALE: f32 = 0.5;
const MAX_SCALE: f32 = 5.;
/// How far zoom goes past one image pixel to one physical pixel.
const PAST_NATIVE: f32 = 8.;

/// A piece of the shown picture: its pixels and where they sit, in shown pixels.
#[derive(Clone)]
struct Tile {
    image: Arc<RenderImage>,
    r: [u32; 4],
}

/// A still too long for one texture, held only as its tiles.
#[derive(Clone)]
pub struct Cut {
    /// Turned as the picture shows.
    tiles: Vec<Tile>,
    /// The picture's size unturned.
    w: u32,
    h: u32,
}

impl Cut {
    fn shown_size(&self, turns: u8) -> (u32, u32) {
        if turns % 2 == 1 { (self.h, self.w) } else { (self.w, self.h) }
    }

    /// The same picture a quarter turn further counter-clockwise, `turns` being where it stands.
    fn turn(&mut self, turns: u8) {
        let (sw, _) = self.shown_size(turns);
        for t in &mut self.tiles {
            let s = t.image.size(0);
            let Some(buf) = t.image.as_bytes(0).and_then(|b| image::RgbaImage::from_raw(s.width.0 as u32, s.height.0 as u32, b.into_owned())) else {
                continue;
            };
            let buf = image::imageops::rotate270(&buf);
            t.image = Arc::new(RenderImage::from_frames(vec![gpui::ImageFrame::compact(Frame::new(buf))].into()));
            let [x0, y0, x1, y1] = t.r;
            t.r = [y0, sw - x1, y1, sw - x0];
        }
    }

    /// Fills `out` with unturned row `y` from column `from` as BGRA, reading the tiles as `turns` stands them.
    /// Tiles are expanded as rows reach them and let go once rows have passed them.
    fn reader(&self, turns: u8) -> impl FnMut(usize, usize, &mut [u8]) + '_ {
        let (w, h) = (self.w as usize, self.h as usize);
        let mut open: Vec<Option<std::borrow::Cow<'_, [u8]>>> = vec![None; self.tiles.len()];
        let mut last = 0usize;
        move |y, from, out| {
            for (x, dst) in (from..w).zip(out.chunks_exact_mut(4)) {
                let (sx, sy) = match turns {
                    1 => (y, w - 1 - x),
                    2 => (w - 1 - x, h - 1 - y),
                    3 => (h - 1 - y, x),
                    _ => (x, y),
                };
                let inside = |t: &Tile| {
                    let [x0, y0, x1, y1] = t.r.map(|v| v as usize);
                    (x0..x1).contains(&sx) && (y0..y1).contains(&sy)
                };
                if !inside(&self.tiles[last]) {
                    let Some(i) = self.tiles.iter().position(inside) else { continue };
                    last = i;
                }
                let t = &self.tiles[last];
                let bytes = open[last].get_or_insert_with(|| t.image.as_bytes(0).unwrap_or_default());
                let tw = (t.r[2] - t.r[0]) as usize;
                let at = ((sy - t.r[1] as usize) * tw + sx - t.r[0] as usize) * 4;
                if let Some(px) = bytes.get(at..at + 4) {
                    dst.copy_from_slice(px);
                }
            }
            for (t, held) in self.tiles.iter().zip(&mut open) {
                // The first unturned row past this tile.
                let end = match turns {
                    1 => t.r[2] as usize,
                    2 => h - t.r[1] as usize,
                    3 => h - t.r[0] as usize,
                    _ => t.r[3] as usize,
                };
                if y + 1 >= end {
                    *held = None;
                }
            }
        }
    }
}

/// The pixels Live Text reads: the held picture, or its tiles as they stand turned.
#[derive(Clone)]
struct ReadPixels {
    image: Arc<RenderImage>,
    cut: Option<Cut>,
    turns: u8,
}

impl ReadPixels {
    /// `f` with a row source over the unturned picture; None for a frame with no BGRA to read.
    fn with_rows<T>(&self, f: impl FnOnce(&mut dyn FnMut(usize, usize, &mut [u8])) -> T) -> Option<T> {
        match &self.cut {
            Some(c) => Some(f(&mut c.reader(self.turns))),
            None => {
                let size = self.image.size(0);
                let bytes = self.image.as_bytes(0)?;
                Some(f(&mut crate::livetext::rows_of(&*bytes, size.width.0.max(0) as usize)))
            }
        }
    }
}

/// The box a still of `w` x `h` decodes within: its own shape, at most `FULL_AREA` pixels.
fn full_max(w: u32, h: u32) -> (u32, u32) {
    if w == 0 || h == 0 {
        return FULL_MAX;
    }
    let area = u64::from(w) * u64::from(h);
    let s = if area > FULL_AREA { (FULL_AREA as f64 / area as f64).sqrt() } else { 1. };
    // Square, so an orientation the header turns still fits the same area.
    let side = (f64::from(w.max(h)) * s).ceil() as u32;
    (side, side)
}

/// A still with a side longer than `TILE`, cut into tiles no side of which passes it; any other
/// picture back as it is.
fn cut(image: RenderImage) -> Result<Cut, RenderImage> {
    let size = image.size(0);
    let (w, h) = (size.width.0.max(0) as u32, size.height.0.max(0) as u32);
    if image.frame_count() != 1 || (w <= TILE && h <= TILE) {
        return Err(image);
    }
    let (cols, rows) = (w.div_ceil(TILE), h.div_ceil(TILE));
    // Even pieces, so no sliver of a tile is left at the end.
    let (tw, th) = (w.div_ceil(cols), h.div_ceil(rows));
    let rects: Vec<[u32; 4]> = (0..rows)
        .flat_map(|r| (0..cols).map(move |c| [c * tw, r * th, ((c + 1) * tw).min(w), ((r + 1) * th).min(h)]))
        .collect();
    let tiles = image.into_tiles(&rects)?.into_iter().zip(rects).map(|(image, r)| Tile { image: Arc::new(image), r }).collect();
    Ok(Cut { tiles, w, h })
}

pub struct Viewer {
    focus: FocusHandle,
    image: Arc<RenderImage>,
    w: u32,
    h: u32,
    /// Quarter turns counter-clockwise.
    turns: u8,
    /// `image` turned by `turns`, drawn as is.
    shown: Arc<RenderImage>,
    /// The full decode when it is too long for one texture; `image` then stays the preview.
    cut: Option<Cut>,
    /// The window's physical pixels per logical pixel, as last drawn.
    density: f32,
    scale: f32,
    /// The visual box's top-left in the container.
    t: Point<f32>,
    /// The container, as last laid out.
    area: Bounds<Pixels>,
    /// Image drag: the grab point less the translation.
    drag: Option<Point<f32>>,
    /// A pointer down on the picture that is neither a pan nor a selection yet, and whether
    /// it is on a word.
    holding: Option<(Point<f32>, bool)>,
    /// Which press the running hold timer belongs to.
    hold_seq: u32,
    /// When a hold last took a word, for the highlight settling onto it.
    took: Option<Instant>,
    /// Where a pinch's fingers last met.
    pinch_at: Option<Point<f32>>,
    /// A picture pinched below its fitted size, on its way back.
    spring: Option<crate::pull::Eased>,
    /// Where a panning finger last was.
    pan_at: Option<Point<f32>>,
    /// Backdrop press: where it began, and whether it has become a drag.
    press: Option<(Point<f32>, bool)>,
    opened: Instant,
    zoomed_at: Option<Instant>,
    settled: bool,
    /// A long animation, played from its bytes at the size the window can show it.
    stream: Option<crate::media::Stream>,
    /// The stream's shown frame, swapped into the presented frame without redrawing the viewer.
    live: Option<gpui::LiveImage>,
    /// A step of the stream is already due.
    armed: bool,
    sink: Sink,
    /// In a window of its own: fitted to it, closed by the window.
    windowed: bool,
    text: crate::livetext::Live,
    /// Bumped by every read, so a zone pass for an older copy stops.
    text_gen: u64,
    /// A sharper page that waits for the selection on the current one to end.
    text_pending: Option<(ocr::TextResult, (u32, u32))>,
    /// A sharper copy is still on its way, and the words wait for it.
    full_pending: bool,
    /// When the words were found, for the line hints' fade.
    found: Option<Instant>,
    over_text: bool,
    watching: bool,
    /// Where the Copy menu was opened on the words.
    menu: Option<Point<Pixels>>,
    /// The floating copy button just copied, and shows a tick for a moment.
    copied: bool,
}

impl EventEmitter<Closed> for Viewer {}

impl Viewer {
    pub fn new(open: Open, live: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        // An animation draws no larger than the window, at its pixel density.
        let room = {
            let (v, k) = (window.viewport_size(), window.scale_factor());
            let side = |p: Pixels| ((f32::from(p) * k).ceil() as u32).clamp(1, FULL_MAX.0);
            (side(v.width), side(v.height))
        };
        let sink: Sink = Rc::new(RefCell::new(cx.weak_entity()));
        let has_full = open.full.is_some();
        if let Some(full) = open.full.clone() {
            let have = open.image.clone();
            let max = if have.frame_count() > 1 { FULL_MAX } else { full_max(open.w, open.h) };
            let target = sink.clone();
            cx.spawn(async move |_, cx| {
                let bytes = if let Some(url) = full.url.clone() {
                    if url.starts_with("https://") {
                        crate::backend::run(crate::backend::inline::image(url)).await.ok().flatten()
                    } else {
                        cx.background_executor().spawn(async move { crate::pic::load(url).await.ok() }).await
                    }
                } else if live {
                    let path = full
                        .path
                        .as_ref()
                        .map(|p| p.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    crate::backend::run(crate::backend::attachments::bytes(full.hash, path))
                        .await
                        .ok()
                        .flatten()
                } else {
                    let path = full.path.clone();
                    cx.background_executor()
                        .spawn(async move { path.and_then(|p| crate::pic::read(p).ok()) })
                        .await
                };
                let Some(bytes) = bytes else { return };
                let bytes = Arc::new(bytes);
                // An animation the chat already holds whole is the very copy a decode would make.
                if have.frame_count() > 1 && crate::media::holds_whole(&have, &bytes) {
                    return;
                }
                let ext = match &full.url {
                    Some(_) => crate::backend::inline::sniff(&bytes).unwrap_or("png").to_string(),
                    None => full.ext.clone(),
                };
                let Some((image, w, h, stream, cut)) = cx
                    .background_executor()
                    .spawn(async move {
                        Some(match crate::media::decode_or_stream(bytes, &ext, max, false, room)? {
                            crate::media::Picture::Held(image, w, h) => {
                                match cut(image) {
                                    Ok(c) => (None, w, h, None, Some(c)),
                                    Err(image) => (Some(Arc::new(image)), w, h, None, None),
                                }
                            }
                            crate::media::Picture::Stream(s) => (Some(s.current.clone()), s.w, s.h, Some(s), None),
                        })
                    })
                    .await
                else {
                    return;
                };
                let this = target.borrow().clone();
                this.update(cx, |v, cx| {
                    v.full_pending = false;
                    // A sharper copy of the same picture: the box on screen stays put.
                    if (w, h) == (v.w, v.h) {
                        if let Some(mut c) = cut {
                            for t in 0..v.turns {
                                c.turn(t);
                            }
                            v.cut = Some(c);
                        } else if let Some(image) = image {
                            v.image = image;
                            v.shown = turned(&v.image, v.turns);
                        }
                        v.live = stream.as_ref().map(|_| Rc::new(RefCell::new(v.shown.clone())));
                        v.stream = stream;
                        cx.notify();
                        v.read_text(cx);
                    }
                })
                .ok();
            })
            .detach();
        }
        let tip = cx.entity().downgrade();
        cx.spawn(async move |_, cx| {
            for wait in [500, 500, 500, 1500, 300] {
                cx.background_executor()
                    .timer(Duration::from_millis(wait))
                    .await;
                if tip.update(cx, |_, cx| cx.notify()).is_err() {
                    return;
                }
            }
        })
        .detach();
        Self {
            focus,
            cut: None,
            density: window.scale_factor(),
            shown: open.image.clone(),
            image: open.image,
            w: open.w,
            h: open.h,
            turns: 0,
            scale: 1.,
            t: point(0., 0.),
            area: Bounds::default(),
            drag: None,
            holding: None,
            hold_seq: 0,
            took: None,
            pinch_at: None,
            pan_at: None,
            spring: None,
            press: None,
            opened: Instant::now(),
            zoomed_at: Some(Instant::now()),
            settled: false,
            stream: None,
            live: None,
            armed: false,
            sink,
            windowed: false,
            text: Default::default(),
            text_gen: 0,
            text_pending: None,
            full_pending: has_full,
            found: None,
            over_text: false,
            menu: None,
            copied: false,
            watching: false,
        }
    }

    /// The picture as it stands, for a window of its own; this viewer closes after.
    pub fn handoff(&mut self) -> Handoff {
        Handoff { image: self.image.clone(), cut: self.cut.take(), w: self.w, h: self.h, turns: self.turns, stream: self.stream.take(), sink: self.sink.clone() }
    }

    /// The viewer filling a window of its own, on what [`Viewer::handoff`] carried.
    pub fn windowed(hand: Handoff, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        cx.observe_window_bounds(window, |_, _, cx| cx.notify()).detach();
        *hand.sink.borrow_mut() = cx.weak_entity();
        let shown = turned(&hand.image, hand.turns);
        let live = hand.stream.as_ref().map(|_| Rc::new(RefCell::new(shown.clone())));
        Self {
            focus,
            cut: hand.cut,
            density: window.scale_factor(),
            shown,
            image: hand.image,
            w: hand.w,
            h: hand.h,
            turns: hand.turns,
            scale: 1.,
            t: point(0., 0.),
            area: Bounds::default(),
            drag: None,
            holding: None,
            hold_seq: 0,
            took: None,
            pinch_at: None,
            pan_at: None,
            spring: None,
            press: None,
            opened: Instant::now(),
            zoomed_at: None,
            settled: false,
            stream: hand.stream,
            live,
            armed: false,
            sink: hand.sink,
            windowed: true,
            text: Default::default(),
            text_gen: 0,
            text_pending: None,
            full_pending: false,
            found: None,
            over_text: false,
            menu: None,
            copied: false,
            watching: false,
        }
    }

    /// The picture's words, found off the UI thread; again on a much sharper copy.
    fn read_text(&mut self, cx: &mut Context<Self>) {
        if !crate::livetext::SUPPORTED || self.text.busy() || self.stream.is_some() || self.image.frame_count() != 1 {
            return;
        }
        let (w, h) = match &self.cut {
            Some(c) => (c.w, c.h),
            None => {
                let size = self.image.size(0);
                (size.width.0.max(0) as u32, size.height.0.max(0) as u32)
            }
        };
        if self.text.started() && (self.text.selected() || !self.text.wants_sharper(u64::from(w) * u64::from(h))) {
            return;
        }
        if !crate::livetext::ready() {
            if crate::livetext::setup_failed() {
                return;
            }
            crate::livetext::setup();
            // Where setup can't start, a watch would redraw the viewer for as long as it is open.
            if crate::livetext::setting_up().is_some() {
                self.watch_setup(cx);
            }
            return;
        }
        self.text.begin(u64::from(w) * u64::from(h));
        self.text_gen += 1;
        self.text_pending = None;
        let epoch = self.text_gen;
        let pixels = ReadPixels { image: self.image.clone(), cut: self.cut.clone(), turns: self.turns };
        let me = cx.entity().downgrade();
        cx.spawn(async move |_, cx| {
            let first = pixels.clone();
            let found = cx
                .background_executor()
                .spawn(async move { first.with_rows(|row| crate::livetext::read_lines(w, h, row)).flatten() })
                .await;
            let zoned = me
                .update(cx, |v, cx| {
                    let (lines, src) = found.unwrap_or_default();
                    let zoned = (v.text_gen == epoch && crate::livetext::needs_zones(w, h) && src.0 > 0)
                        .then(|| crate::livetext::Zoned::new(w, h, lines.clone(), src));
                    let page = ocr::layout::assemble(lines);
                    let seen = !page.words.is_empty();
                    v.text.land(page, if src == (0, 0) { (w, h) } else { src });
                    v.found = seen.then(Instant::now);
                    cx.notify();
                    zoned
                })
                .ok()
                .flatten();
            if let Some(mut zoned) = zoned {
                // Sharper, zone by zone, nearest the view first; each lands as it is read.
                loop {
                    let next = me
                        .update(cx, |v, _| (v.text_gen == epoch).then(|| zoned.next(v.view_in_picture(w, h))).flatten())
                        .ok()
                        .flatten();
                    let Some((i, zone)) = next else { break };
                    let px = pixels.clone();
                    let lines = cx
                        .background_executor()
                        .spawn(async move { px.with_rows(|row| crate::livetext::read_zone(zone, row)).flatten() })
                        .await
                        .unwrap_or_default();
                    zoned.land(i, lines);
                    let page = zoned.page();
                    let live = me
                        .update(cx, |v, cx| {
                            if v.text_gen != epoch {
                                return false;
                            }
                            v.text_pending = Some((page, (w, h)));
                            v.land_pending();
                            cx.notify();
                            true
                        })
                        .unwrap_or(false);
                    if !live {
                        break;
                    }
                }
            }
            let idle = crate::tradeoffs::model_idle(crate::livetext::IDLE);
            cx.background_executor()
                .spawn({
                    let timer = cx.background_executor().timer(idle);
                    async move {
                        timer.await;
                        crate::livetext::unload_if_idle(idle);
                    }
                })
                .detach();
        })
        .detach();
    }

    /// A sharper page lands once no selection or drag on the words would be lost to it.
    fn land_pending(&mut self) {
        if self.text.selected() || self.text.drag.is_some() {
            return;
        }
        if let Some((page, src)) = self.text_pending.take() {
            self.text.land(page, src);
        }
    }

    /// What the window shows of the picture, in unturned picture pixels of a `w` x `h` copy.
    fn view_in_picture(&self, w: u32, h: u32) -> ocr::Rect {
        let (sw, sh) = self.visual();
        let f = crate::livetext::Frame { t: (self.t.x, self.t.y), vis: (sw, sh), src: (w as f32, h as f32), turns: self.turns };
        let (cw, ch) = (f32::from(self.area.size.width), f32::from(self.area.size.height));
        let (ax, ay) = f.to_src(0., 0.);
        let (bx, by) = f.to_src(cw, ch);
        let (w, h) = (w as f32, h as f32);
        ocr::Rect::new(ax.min(bx).clamp(0., w), ay.min(by).clamp(0., h), ax.max(bx).clamp(0., w), ay.max(by).clamp(0., h))
    }

    /// Redraws as Vector Vision's setup gets further, and once more when it is done, which reads the words.
    fn watch_setup(&mut self, cx: &mut Context<Self>) {
        if std::mem::replace(&mut self.watching, true) {
            return;
        }
        let me = cx.entity().downgrade();
        cx.spawn(async move |_, cx| {
            let mut shown = None;
            loop {
                cx.background_executor().timer(Duration::from_millis(250)).await;
                let more = me
                    .update(cx, |v, cx| {
                        let percent = crate::livetext::setting_up().map(|p| p / 10);
                        let running = percent.is_some();
                        if !running || percent != shown {
                            shown = percent;
                            cx.notify();
                        }
                        v.watching = running;
                        running
                    })
                    .unwrap_or(false);
                if !more {
                    return;
                }
            }
        })
        .detach();
    }

    /// A pointer down on the picture: movement pans it, and staying still on a word selects.
    fn arm_hold(&mut self, at: Point<f32>, cx: &mut Context<Self>) {
        let on_text = self.text.has_text() && self.text.word_at(&self.frame(), at.x, at.y, crate::livetext::GRAB).is_some();
        self.holding = Some((at, on_text));
        self.hold_seq = self.hold_seq.wrapping_add(1);
        if !on_text {
            return;
        }
        let seq = self.hold_seq;
        cx.spawn(async move |me, cx| {
            cx.background_executor().timer(HOLD).await;
            me.update(cx, |v, cx| {
                if v.hold_seq != seq {
                    return;
                }
                let Some((at, _)) = v.holding else { return };
                if v.text.hold(&v.frame(), at.x, at.y) {
                    v.holding = None;
                    v.took = Some(Instant::now());
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Whether a drag can move the picture: zoomed in, or past the container's edges.
    fn pannable(&self) -> bool {
        let (sw, sh) = self.visual();
        self.scale > 1. || sw > f32::from(self.area.size.width) + 0.5 || sh > f32::from(self.area.size.height) + 0.5
    }

    /// The pointer a press in progress owns, wherever it has wandered to.
    fn held_cursor(&self) -> Option<gpui::CursorStyle> {
        if self.text.drag.is_some() {
            Some(gpui::CursorStyle::IBeam)
        } else if (self.drag.is_some() || matches!(self.holding, Some((_, false)))) && self.pannable() {
            Some(gpui::CursorStyle::ClosedHand)
        } else {
            None
        }
    }

    /// The pointer over the picture.
    fn picture_cursor(&self) -> gpui::CursorStyle {
        self.held_cursor().unwrap_or_else(|| {
            if self.over_text && self.drag.is_none() {
                gpui::CursorStyle::IBeam
            } else if self.pannable() && self.drag.is_none() {
                gpui::CursorStyle::OpenHand
            } else {
                gpui::CursorStyle::Arrow
            }
        })
    }

    fn frame(&self) -> crate::livetext::Frame {
        let (sw, sh) = self.visual();
        crate::livetext::Frame { t: (self.t.x, self.t.y), vis: (sw, sh), src: self.text.src(), turns: self.turns }
    }

    fn copy_text(&self, cx: &mut Context<Self>) {
        if let Some(text) = self.text.text() {
            cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
        }
    }

    /// Copy and Select All over text selected by finger.
    fn selection_bar(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        use crate::touchsel::Act;
        let (copy, all, read) = (cx.entity().downgrade(), cx.entity().downgrade(), cx.entity().downgrade());
        let copy: Act = std::rc::Rc::new(move |_, cx| {
            copy.update(cx, |v, cx| {
                v.copy_text(cx);
                v.text.clear();
                cx.notify();
            })
            .ok();
        });
        let all: Act = std::rc::Rc::new(move |_, cx| {
            all.update(cx, |v, cx| {
                v.text.select_all();
                cx.notify();
            })
            .ok();
        });
        crate::touchsel::overlay(
            "picture-sel",
            move |bounds, window, cx| {
                let v = read.upgrade()?;
                let [x0, y0, x1, y1] = v.read(cx).text.area(&v.read(cx).frame())?;
                let insets = window.insets().effective();
                Some(crate::touchsel::Ends {
                    start: None,
                    end: None,
                    line: px(0.),
                    area: Bounds::from_corners(bounds.origin + point(px(x0), px(y0)), bounds.origin + point(px(x1), px(y1))),
                    within: bounds,
                    space: Bounds::new(point(insets.left, insets.top), crate::kit::safe_size(window)),
                })
            },
            crate::touchsel::Actions { plain: vec![(crate::t::menus_copy(), copy), (crate::t::composer_select_all(), all)], style: None },
            true,
            None,
        )
    }

    fn copy_and_tick(&mut self, cx: &mut Context<Self>) {
        self.copy_text(cx);
        self.copied = true;
        cx.notify();
        let me = cx.entity().downgrade();
        cx.spawn(async move |_, cx| {
            cx.background_executor().timer(Duration::from_millis(1200)).await;
            me.update(cx, |v, cx| {
                v.copied = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn pop_out(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let hand = self.handoff();
        crate::mediawin::open_image(hand, window, cx);
        self.close(cx);
    }

    /// The stream's due frame swapped into the presented frame, and its next step armed.
    fn step_stream(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(s) = self.stream.as_mut() else { return };
        let now = Instant::now();
        s.seen = now;
        let mut retired = Vec::new();
        let due = s.tick(now, window.animations_run(), &mut retired);
        if !retired.is_empty() {
            self.image = s.current.clone();
            let old = std::mem::replace(&mut self.shown, turned(&self.image, self.turns));
            if let Some(live) = &self.live {
                *live.borrow_mut() = self.shown.clone();
                window.present_live();
            }
            if self.turns != 0 {
                let _ = window.drop_image(old);
            }
            for old in retired {
                let _ = window.drop_image(old);
            }
        }
        let Some(due) = due else { return };
        if std::mem::replace(&mut self.armed, true) {
            return;
        }
        let me = cx.entity().downgrade();
        let step = move |window: &mut Window, cx: &mut gpui::App| {
            me.update(cx, |v, cx| {
                v.armed = false;
                v.step_stream(window, cx);
            })
            .ok();
        };
        // A frame early, so the swap lands on the frame it is due for.
        match due.checked_sub(std::time::Duration::from_millis(8)) {
            None => window.on_next_frame(step),
            Some(wait) => cx
                .spawn_in(window, async move |_, cx| {
                    cx.background_executor().timer(wait).await;
                    cx.update(|window, _| window.on_next_frame(step)).ok();
                })
                .detach(),
        }
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        cx.emit(Closed);
    }

    /// The image's box at scale 1: its natural size, no larger than 95% of the window. A
    /// window of its own fits it whole, larger too, as the window is the picture's frame.
    fn base(&self) -> (f32, f32) {
        let (w, h) = (self.w.max(1) as f32, self.h.max(1) as f32);
        // Fitted as it stands, on its side too.
        let swap = self.windowed && self.turns % 2 == 1;
        let (w, h) = if swap { (h, w) } else { (w, h) };
        let room = if self.windowed { 1. } else { 0.95 };
        let (mw, mh) = (
            f32::from(self.area.size.width) * room,
            f32::from(self.area.size.height) * room,
        );
        let s = (mw / w).min(mh / h);
        let s = if self.windowed { s } else { s.min(1.) };
        let (w, h) = if swap { (h, w) } else { (w, h) };
        (w * s, h * s)
    }

    /// The visual box, axes swapped when a quarter turn stands it on its side.
    fn visual(&self) -> (f32, f32) {
        let (w, h) = self.base();
        let (w, h) = if self.turns % 2 == 1 { (h, w) } else { (w, h) };
        (w * self.scale, h * self.scale)
    }

    /// `updateTransform`: at rest a fitting axis centres; zoomed it only stays on screen.
    fn clamp(&mut self) {
        let (cw, ch) = (
            f32::from(self.area.size.width),
            f32::from(self.area.size.height),
        );
        let (sw, sh) = self.visual();
        let rest = self.scale <= 1.;
        let axis = |t: f32, s: f32, c: f32| {
            if s <= c {
                if rest {
                    (c - s) / 2.
                } else {
                    t.clamp(0., c - s)
                }
            } else {
                t.clamp(c - s, 0.)
            }
        };
        self.t = point(axis(self.t.x, sw, cw), axis(self.t.y, sh, ch));
    }

    fn local(&self, p: Point<Pixels>) -> Point<f32> {
        point(
            f32::from(p.x - self.area.origin.x),
            f32::from(p.y - self.area.origin.y),
        )
    }

    fn wheel(&mut self, e: &ScrollEvent, window: &Window, cx: &mut Context<Self>) {
        // A finger drags the picture; only a wheel or trackpad zooms by scrolling.
        if e.source == ScrollSource::Touch {
            if e.touch_phase == TouchPhase::Started {
                self.pan_at = Some(self.local(e.position));
            }
            // A scroll step holds to one axis, so a picture follows the finger itself; the
            // fling after it lifts has only the steps.
            let step = e.delta.pixel_delta(px(16.));
            let mut d = point(f32::from(step.x), f32::from(step.y));
            if let Some(finger) = window.touch_position() {
                let finger = self.local(finger);
                if let Some(last) = self.pan_at.replace(finger) {
                    d = point(finger.x - last.x, finger.y - last.y);
                }
            }
            if self.scale > 1. {
                self.t = point(self.t.x + d.x, self.t.y + d.y);
                self.clamp();
                cx.notify();
            }
            return;
        }
        let dy = match e.delta {
            ScrollDelta::Pixels(p) => -f32::from(p.y),
            ScrollDelta::Lines(l) => -l.y * 50.,
        };
        if dy == 0. {
            return;
        }
        let factor = (-dy * 0.0035).exp().clamp(0.87, 1.15);
        self.zoom(factor, self.local(e.position), cx);
    }

    fn pinch(&mut self, e: &PinchEvent, cx: &mut Context<Self>) {
        let cur = self.local(e.position);
        match e.phase {
            TouchPhase::Started => {
                self.spring = None;
                self.pinch_at = Some(cur);
            }
            TouchPhase::Moved => {
                // The picture follows the fingers' midpoint as they move.
                if let Some(last) = self.pinch_at.replace(cur) {
                    self.t = point(self.t.x + cur.x - last.x, self.t.y + cur.y - last.y);
                }
            }
            TouchPhase::Ended | TouchPhase::Cancelled => {
                self.pinch_at = None;
                if self.scale < 1. {
                    let mut back = crate::pull::Eased::at(self.scale);
                    back.go(1.);
                    self.spring = Some(back);
                    cx.notify();
                }
            }
        }
        if e.delta != 0. {
            self.zoom((1. + e.delta).clamp(0.5, 2.), cur, cx);
        }
    }

    /// Scales by `factor`, the picture point under `cur` staying under it.
    fn zoom(&mut self, factor: f32, cur: Point<f32>, cx: &mut Context<Self>) {
        self.spring = None;
        let scale = (self.scale * factor).clamp(MIN_SCALE, self.max_scale());
        let at = point(
            (cur.x - self.t.x) / self.scale,
            (cur.y - self.t.y) / self.scale,
        );
        self.scale = scale;
        self.t = point(cur.x - at.x * scale, cur.y - at.y * scale);
        self.clamp();
        self.zoomed_at = Some(Instant::now());
        let me = cx.entity().downgrade();
        cx.spawn(async move |_, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(1000))
                .await;
            me.update(cx, |_, cx| cx.notify()).ok();
            cx.background_executor()
                .timer(Duration::from_millis(220))
                .await;
            me.update(cx, |_, cx| cx.notify()).ok();
        })
        .detach();
        cx.notify();
    }

    /// Past 500% for a picture with more pixels than that shows: on to one of its pixels a
    /// physical pixel, then `PAST_NATIVE` times further.
    fn max_scale(&self) -> f32 {
        let (bw, bh) = self.base();
        let (w, h) = (self.w.max(1) as f32, self.h.max(1) as f32);
        let (w, h) = if self.windowed && self.turns % 2 == 1 { (h, w) } else { (w, h) };
        let native = (w / bw.max(1.)).max(h / bh.max(1.)) / self.density.max(1.);
        (native * PAST_NATIVE).max(MAX_SCALE)
    }

    fn rotate(&mut self, cx: &mut Context<Self>) {
        if let Some(c) = &mut self.cut {
            c.turn(self.turns);
        }
        self.turns = (self.turns + 1) % 4;
        self.shown = turned(&self.image, self.turns);
        if let Some(live) = &self.live {
            *live.borrow_mut() = self.shown.clone();
        }
        self.clamp();
        cx.notify();
    }
}

/// The picture turned `turns` quarter turns counter-clockwise, frame by frame.
fn turned(image: &Arc<RenderImage>, turns: u8) -> Arc<RenderImage> {
    if turns == 0 {
        return image.clone();
    }
    let frames: Vec<Frame> = (0..image.frame_count())
        .filter_map(|i| {
            let size = image.size(i);
            let buf = image::RgbaImage::from_raw(
                size.width.0 as u32,
                size.height.0 as u32,
                image.as_bytes(i)?.to_vec(),
            )?;
            let buf = match turns {
                1 => image::imageops::rotate270(&buf),
                2 => image::imageops::rotate180(&buf),
                _ => image::imageops::rotate90(&buf),
            };
            Some(Frame::from_parts(buf, 0, 0, image.delay(i)))
        })
        .collect();
    if frames.is_empty() {
        return image.clone();
    }
    let compact = image.frame_count() > 1;
    Arc::new(RenderImage::animation(
        frames.into_iter().map(|f| if compact { gpui::ImageFrame::compact(f) } else { f.into() }).collect(),
    ))
}

/// A fade between `from` and `to` seconds after `t0`, `dur` long at each end.
fn shown_for(t0: Instant, from: f32, to: f32, dur: f32) -> f32 {
    let e = t0.elapsed().as_secs_f32();
    if e < from || e > to + dur {
        0.
    } else if e < from + dur {
        (e - from) / dur
    } else if e > to {
        1. - (e - to) / dur
    } else {
        1.
    }
}

fn pill(text: impl Into<gpui::SharedString>, opacity: f32) -> gpui::Div {
    div()
        .absolute()
        .left_0()
        .right_0()
        .flex()
        .justify_center()
        .opacity(opacity)
        .child(
            div()
                .px(px(16.))
                .py(px(8.))
                .rounded(px(20.))
                .bg(gpui::black().opacity(0.7))
                .text_size(px(12.))
                .line_height(px(24.))
                .text_color(c(0xffffff))
                .child(text.into()),
        )
}

fn round_button(id: &'static str) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .size(px(40.))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .bg(gpui::rgba(0x17171770))
        .hover(|s| s.bg(c(0x171717)))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
}

impl Render for Viewer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Pictures and video keep their own dark surround on every ground.
        let picture = crate::kit::true_colors(self.draw(window, cx)).into_any_element();
        match self.windowed.then(|| crate::chrome::resize_handles(window)).flatten() {
            Some(handles) => div().size_full().relative().child(picture).child(handles).into_any_element(),
            None => picture,
        }
    }
}

impl Viewer {
    fn draw(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        if self.text_pending.is_some() {
            self.land_pending();
        }
        self.step_stream(window, cx);
        // Its own window is the picture's area: fitted to this frame's size, not the last measure.
        if self.windowed {
            let full = Bounds::new(point(px(0.), px(0.)), window.viewport_size());
            if self.area != full {
                self.area = full;
                self.clamp();
                self.settled = true;
            }
        }
        self.density = window.scale_factor();
        if let Some(mut back) = self.spring {
            self.scale = back.get(window);
            self.spring = back.moving().then_some(back);
            self.clamp();
        }
        let me = cx.entity().downgrade();
        let (sw, sh) = self.visual();
        let settled = self.settled;
        if settled && (!self.full_pending || self.opened.elapsed().as_secs_f32() > 1.5) {
            self.read_text(cx);
        }
        let tiled = self.cut.as_ref().map(|c| (c.tiles.clone(), c.shown_size(self.turns)));
        let image = self.shown.clone();
        let held = self.held_cursor();

        let measure = {
            let me = me.clone();
            canvas(
                move |bounds, _, cx| {
                    me.update(cx, |v, cx| {
                        if v.area != bounds {
                            v.area = bounds;
                            v.clamp();
                            v.settled = true;
                            cx.notify();
                        }
                    })
                    .ok();
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0()
        };

        let picture = crate::nativemenu::picture(div(), &image)
            .id("viewer-image")
            .absolute()
            .left(px(self.t.x))
            .top(px(self.t.y))
            .w(px(sw))
            .h(px(sh))
            .when(!settled, |d| d.invisible())
            .cursor(self.picture_cursor())
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|v, e: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    let p = v.local(e.position);
                    v.holding = None;
                    // A finger has its own long press, and a double click already means the text.
                    let direct = crate::touchsel::touch() || e.click_count > 1;
                    if direct && v.text.has_text() && v.text.press(&v.frame(), p.x, p.y, e.click_count) {
                        cx.notify();
                        return;
                    }
                    if crate::touchsel::touch() {
                        v.drag = Some(point(p.x - v.t.x, p.y - v.t.y));
                    } else {
                        v.arm_hold(p, cx);
                    }
                    cx.notify();
                }),
            )
            .child(match self.live.clone() {
                Some(live) => canvas(
                    |_, _, _| {},
                    move |b, _, window, _| {
                        let _ = window.paint_live_image(b, gpui::Corners::default(), live);
                    },
                )
                .size_full()
                .into_any_element(),
                None => match tiled {
                    Some((tiles, (cw, ch))) => div()
                        .size_full()
                        .relative()
                        .children(tiles.into_iter().map(move |t| {
                            // Whole points, overlapping rather than leaving a hairline between tiles.
                            let (fx, fy) = (sw / cw as f32, sh / ch as f32);
                            let [x0, y0, x1, y1] = t.r.map(|v| v as f32);
                            let (l, tp) = ((x0 * fx).floor(), (y0 * fy).floor());
                            img(t.image)
                                .absolute()
                                .left(px(l))
                                .top(px(tp))
                                .w(px((x1 * fx).ceil() - l))
                                .h(px((y1 * fy).ceil() - tp))
                        }))
                        .into_any_element(),
                    None => img(image).size_full().into_any_element(),
                },
            });

        let hint = self.found.map_or(0., |t| 1. - (t.elapsed().as_secs_f32() / 1.4).min(1.));
        let quads = if self.text.has_text() { self.text.quads(&self.frame(), hint > 0.) } else { Vec::new() };
        let landing = self.took.map_or(0., |t| 1. - (t.elapsed().as_secs_f32() / LANDING.as_secs_f32()).min(1.));
        if landing > 0. {
            window.request_slide_frame();
        }
        let fingers = cx.entity().downgrade();
        let marks = canvas(
            |b, window, _| crate::touchsel::touch().then(|| window.insert_hitbox(b, gpui::HitboxBehavior::Normal)),
            move |b, hitbox, window, _| {
                use crate::livetext::Kind;
                if let Some(hitbox) = hitbox {
                    finger_text(fingers, hitbox, window);
                }
                for q in &quads {
                    // Whole device pixels, so boxes that share an edge leave no seam.
                    let device = window.scale_factor();
                    let grow = if q.kind == Kind::Fill { LANDING_GROW * landing * landing } else { 0. };
                    let [x0, y0, x1, y1] = q.rect;
                    let [x0, y0, x1, y1] = [x0 - grow, y0 - grow, x1 + grow, y1 + grow].map(|v| (v * device).round() / device);
                    let [tl, tr, br, bl] = q.radii.map(px);
                    let colour = match q.kind {
                        Kind::Hint => gpui::white().opacity(0.2 * hint),
                        Kind::Fill => c(0x3b82f6).opacity(0.42),
                        Kind::Stem | Kind::Knob => c(0x3b82f6),
                        Kind::Ring => gpui::white().opacity(0.95),
                    };
                    window.paint_quad(
                        gpui::fill(Bounds::new(b.origin + point(px(x0), px(y0)), gpui::size(px(x1 - x0), px(y1 - y0))), colour)
                            .corner_radii(gpui::Corners { top_left: tl, top_right: tr, bottom_right: br, bottom_left: bl }),
                    );
                }
            },
        )
        .absolute()
        .inset_0();
        if hint > 0. {
            window.request_slide_frame();
        }
        let tip = shown_for(self.opened, 0.5, 3.0, 0.3);
        let zoom = self
            .zoomed_at
            .map(|t| {
                shown_for(t, 0., 1., 0.2).max(if t.elapsed().as_secs_f32() < 0.2 {
                    1.
                } else {
                    0.
                })
            })
            .unwrap_or(0.);
        let fading = tip > 0. && tip < 1. || zoom > 0. && zoom < 1.;
        if fading {
            window.request_slide_frame();
        }
        let pct = format!("{}%", (self.scale * 100.).round() as i32);

        let windowed = self.windowed;
        let close = (!windowed).then(|| round_button("viewer-close")
            .absolute()
            .top(px(20.))
            .right(px(20.))
            .on_click(cx.listener(|v, _, _, cx| v.close(cx)))
            .child(
                svg()
                    .path("ui/viewer-close.svg")
                    .size(px(20.))
                    .text_color(c(0xffffff)),
            ));
        let pop = (!windowed && crate::mediawin::supported()).then(|| {
            round_button("viewer-popout")
                .p(px(10.))
                .tip(crate::t::media_pop_out())
                .on_click(cx.listener(|v, _, window, cx| v.pop_out(window, cx)))
                .child(svg().path("ui/media-popout.svg").size_full().text_color(c(0xffffff)))
        });
        let controls = div()
            .absolute()
            .top(px(if windowed { 20. } else { 70. }))
            .right(px(20.))
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                round_button("viewer-rotate")
                    .p(px(9.))
                    .on_click(cx.listener(|v, _, _, cx| v.rotate(cx)))
                    .child(
                        svg()
                            .path("ui/viewer-rotate.svg")
                            .size_full()
                            .text_color(c(0xffffff)),
                    ),
            )
            .children(pop);

        let view = window.viewport_size();
        let selection_bar = (crate::touchsel::touch() && self.text.selected() && self.menu.is_none()).then(|| self.selection_bar(cx));
        let copy_button = self.text.button_at(&self.frame(), 40., (f32::from(view.width), f32::from(view.height))).filter(|_| !crate::touchsel::touch()).map(|(x, y)| {
            round_button("viewer-copy")
                .absolute()
                .left(px(x))
                .top(px(y))
                .bg(c(0x1e1e1e))
                .border_1()
                .border_color(c(0x393b3c))
                .on_click(cx.listener(|v, _, _, cx| v.copy_and_tick(cx)))
                .child(
                    svg()
                        .path(if self.copied { "icons/check.svg" } else { "icons/copy.svg" })
                        .size(px(18.))
                        .text_color(c(0xffffff)),
                )
        });

        div()
            .id("image-viewer")
            .track_focus(&self.focus)
            .absolute()
            .inset_0()
            .bg(gpui::black().opacity(if windowed { 1. } else { 0.95 }))
            .font_family(INTER)
            .when_some(held.or((!windowed).then_some(gpui::CursorStyle::PointingHand)), |d, cursor| d.cursor(cursor))
            .occlude()
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|v, e: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    if cfg!(not(target_os = "android")) && v.text.has_text() && v.text.grab_word(&v.frame(), f32::from(e.position.x), f32::from(e.position.y)) {
                        v.menu = Some(e.position);
                        cx.notify();
                    }
                }),
            )
            // Copy and Select All arrive as the app's actions (keys and Edit menu); handled here
            // before the root's chat-selection copy sees them.
            .on_action(cx.listener(|v, _: &crate::composer::Copy, _, cx| v.copy_text(cx)))
            .on_action(cx.listener(|v, _: &crate::composer::SelectAll, _, cx| {
                if v.text.select_all() {
                    cx.notify();
                }
            }))
            .on_key_down(cx.listener(|v, e: &KeyDownEvent, window, cx| {
                let key = e.keystroke.key.as_str();
                if key == "escape" {
                    if v.menu.take().is_some() {
                        cx.notify();
                    } else if v.text.clear() {
                        cx.notify();
                    } else if !v.windowed {
                        v.close(cx);
                    } else if window.is_fullscreen() {
                        window.toggle_fullscreen();
                    }
                }
                cx.stop_propagation();
            }))
            .on_scroll(cx.listener(|v, e: &ScrollEvent, window, cx| {
                cx.stop_propagation();
                v.wheel(e, window, cx)
            }))
            .on_pinch(cx.listener(|v, e: &PinchEvent, _, cx| {
                cx.stop_propagation();
                v.pinch(e, cx)
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|v, e: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    let p = v.local(e.position);
                    if v.text.selected() {
                        if crate::touchsel::touch() {
                            // A tap that only drops a selection keeps the viewer open.
                            v.text.press(&v.frame(), p.x, p.y, 1);
                            cx.notify();
                            return;
                        }
                        v.text.clear();
                        cx.notify();
                    }
                    v.press = Some((p, false));
                }),
            )
            .on_mouse_move(cx.listener(|v, e: &MouseMoveEvent, _, cx| {
                let p = v.local(e.position);
                if v.text.drag.is_some() {
                    if v.text.drag_to(&v.frame(), p.x, p.y) {
                        cx.notify();
                    }
                    return;
                }
                if let Some((at, _)) = v.holding {
                    if e.pressed_button != Some(MouseButton::Left) {
                        v.holding = None;
                    } else if (p.x - at.x).hypot(p.y - at.y) > HOLD_SLOP {
                        v.holding = None;
                        v.drag = Some(point(at.x - v.t.x, at.y - v.t.y));
                    } else {
                        return;
                    }
                }
                let over = v.text.has_text() && v.text.over_text(&v.frame(), p.x, p.y);
                if over != v.over_text {
                    v.over_text = over;
                    cx.notify();
                }
                if let Some(start) = v.drag {
                    v.t = point(p.x - start.x, p.y - start.y);
                    v.clamp();
                    cx.notify();
                } else if let Some((start, dragged)) = v.press.as_mut()
                    && ((p.x - start.x).powi(2) + (p.y - start.y).powi(2)).sqrt() > 5.
                {
                    *dragged = true;
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|v, e: &MouseUpEvent, _, cx| {
                    let p = v.local(e.position);
                    v.over_text = v.text.has_text() && v.text.over_text(&v.frame(), p.x, p.y);
                    if v.text.release() {
                        v.press = None;
                        cx.notify();
                    } else if v.holding.take().is_some() {
                        // A click that neither held nor moved drops the selection.
                        if v.text.clear() {
                            cx.notify();
                        }
                    } else if v.drag.take().is_some() {
                        cx.notify();
                    } else if let Some((_, dragged)) = v.press.take()
                        && !dragged
                        && !v.windowed
                    {
                        v.close(cx);
                    }
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|v, _: &MouseUpEvent, _, cx| {
                    v.press = None;
                    v.holding = None;
                    if v.text.release() | v.drag.take().is_some() {
                        cx.notify();
                    }
                }),
            )
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .overflow_hidden()
                    .keep_ltr()
                    .child(measure)
                    .child(picture)
                    .child(marks),
            )
            .children(copy_button)
            .children(selection_bar)
            .children(self.menu.map(|at| {
                let (pick, shut) = (cx.entity().downgrade(), cx.entity().downgrade());
                let items = [
                    crate::kit::MenuItem::new(crate::t::menus_copy(), ""),
                    crate::kit::MenuItem::divider(),
                    crate::kit::MenuItem::new(crate::t::composer_select_all(), ""),
                ];
                crate::kit::context_menu(
                    at,
                    &items,
                    move |ix, _, cx| {
                        pick.update(cx, |v, cx| {
                            v.menu = None;
                            if ix == 0 {
                                v.copy_text(cx);
                            } else {
                                v.text.select_all();
                            }
                            cx.notify();
                        })
                        .ok();
                    },
                    |_, _, _, _| {},
                    Default::default(),
                    None,
                    crate::kit::safe_size(window).height,
                    move |_, cx| {
                        shut.update(cx, |v, cx| {
                            v.menu = None;
                            cx.notify();
                        })
                        .ok();
                    },
                )
            }))
            .children(close)
            .child(controls)
            .child(pill(pct, zoom).bottom(px(20.)))
            .children(crate::livetext::setting_up().map(|p| pill(crate::t::vision_setting_up(p / 10).to_string(), 1.).bottom(px(64.))))
            .child(pill(if cfg!(target_os = "android") { crate::t::viewer_pinch_zoom() } else { crate::t::viewer_scroll_zoom() }, tip).top(px(20.)))
            .with_animation(
                "viewer-fade",
                gpui::Animation::new(Duration::from_millis(200)),
                |d, t| d.opacity(t),
            )
    }
}

/// A finger on a picture's text: its handles drag from the first touch, so the picture doesn't
/// pan under them, and a press held on a word selects it and sweeps.
fn finger_text(view: gpui::WeakEntity<Viewer>, hitbox: gpui::Hitbox, window: &mut Window) {
    let (drag, held, spot) = (view.clone(), view, hitbox.clone());
    window.on_mouse_event(move |e: &gpui::TouchDragEvent, phase, window, cx| {
        if !phase.bubble() {
            return;
        }
        let taken = window.default_prevented();
        drag.update(cx, |v, cx| {
            let p = v.local(e.position);
            let frame = v.frame();
            match e.phase {
                gpui::TouchPhase::Started if !taken && spot.is_hovered(window) && v.text.grip(&frame, p.x, p.y) => {
                    v.press = None;
                    window.prevent_default();
                    cx.notify();
                }
                gpui::TouchPhase::Started => {}
                gpui::TouchPhase::Moved => {
                    if v.text.drag_to(&frame, p.x, p.y) {
                        cx.notify();
                    }
                }
                _ => {
                    if v.text.release() {
                        cx.notify();
                    }
                }
            }
        })
        .ok();
    });
    window.on_mouse_event(move |e: &gpui::LongPressEvent, phase, window, cx| {
        if !phase.bubble() {
            return;
        }
        held.update(cx, |v, cx| {
            let p = v.local(e.position);
            let frame = v.frame();
            match e.phase {
                gpui::TouchPhase::Started if hitbox.is_hovered(window) && v.text.hold(&frame, p.x, p.y) => {
                    v.press = None;
                    v.drag = None;
                    window.prevent_default();
                    cx.stop_propagation();
                    cx.notify();
                }
                gpui::TouchPhase::Started => {}
                gpui::TouchPhase::Moved => {
                    if v.text.drag_to(&frame, p.x, p.y) {
                        cx.notify();
                    }
                }
                _ => {
                    if v.text.release() {
                        cx.notify();
                    }
                }
            }
        })
        .ok();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_still_decodes_whole_and_a_huge_one_within_the_area() {
        assert_eq!(full_max(740, 16000), (16000, 16000));
        let (side, _) = full_max(1000, 40000);
        let (w, h) = (u64::from(side) / 40, u64::from(side));
        assert!(w * h <= FULL_AREA && w * h > FULL_AREA * 99 / 100, "{side}");
        assert_eq!(full_max(0, 10), FULL_MAX);
    }

    fn picture(w: u32, h: u32) -> (RenderImage, Vec<u8>) {
        // Colours past 256 so the tiles stay BGRA-like through compaction and back.
        let bytes: Vec<u8> = (0..w * h).flat_map(|i| [(i % 251) as u8, (i / 7 % 241) as u8, (i % 239) as u8, 255]).collect();
        let buf = image::RgbaImage::from_raw(w, h, bytes.clone()).unwrap();
        (RenderImage::from_frames(vec![gpui::ImageFrame::compact(Frame::new(buf))].into()), bytes)
    }

    #[test]
    fn packing_in_place_keeps_every_pixel() {
        for count in [257u32, 258, 259, 260, 1023, 4096] {
            let mut bgra: Vec<u8> = (0..count).flat_map(|i| [i as u8, (i / 3) as u8, (i / 256 + 7) as u8, 255]).collect();
            for clear in [false, true] {
                if clear {
                    *bgra.last_mut().unwrap() = 254;
                }
                let buf = image::RgbaImage::from_raw(count, 1, bgra.clone()).unwrap();
                let frame = gpui::ImageFrame::opaque_compact(Frame::new(buf));
                assert_eq!(frame.held_bytes(), count as usize * if clear { 4 } else { 3 });
                assert_eq!(*RenderImage::from_frames(vec![frame].into()).as_bytes(0).unwrap(), bgra);
            }
        }
    }

    #[test]
    fn tiles_cover_a_tall_still_exactly() {
        let (w, h) = (300u32, 9000u32);
        let (image, bytes) = picture(w, h);
        let c = cut(image).ok().unwrap();
        assert_eq!(c.tiles.len(), 3);
        let mut joined = Vec::new();
        for t in &c.tiles {
            let s = t.image.size(0);
            assert!(s.width.0 as u32 <= TILE && s.height.0 as u32 <= TILE);
            joined.extend_from_slice(&t.image.as_bytes(0).unwrap());
        }
        assert_eq!(joined, bytes);
        assert!(cut(picture(300, 4000).0).is_err());
    }

    #[test]
    fn turned_tiles_read_back_as_the_unturned_picture() {
        let (w, h) = (5000u32, 4500u32);
        let (image, bytes) = picture(w, h);
        let mut c = cut(image).ok().unwrap();
        assert_eq!(c.tiles.len(), 4);
        for turns in 0..4u8 {
            let (sw, sh) = c.shown_size(turns);
            for t in &c.tiles {
                let s = t.image.size(0);
                assert_eq!((s.width.0 as u32, s.height.0 as u32), (t.r[2] - t.r[0], t.r[3] - t.r[1]));
                assert!(t.r[2] <= sw && t.r[3] <= sh);
            }
            let mut part = vec![0u8; 700 * 4];
            c.reader(turns)(4000, 4300, &mut part);
            assert_eq!(part, bytes[(4000 * w as usize + 4300) * 4..(4000 * w as usize + 5000) * 4], "turns {turns} part");
            let mut read = c.reader(turns);
            let mut row = vec![0u8; w as usize * 4];
            for y in [0usize, 1, 2249, 2250, 4499] {
                read(y, 0, &mut row);
                assert_eq!(row, bytes[y * w as usize * 4..(y + 1) * w as usize * 4], "turns {turns} row {y}");
            }
            drop(read);
            c.turn(turns);
        }
    }

    /// A windowed viewer on a blank 400x200 picture with one word, and where that word is on screen.
    fn with_a_word(cx: &mut gpui::TestAppContext) -> (gpui::Entity<Viewer>, Point<Pixels>, &mut gpui::VisualTestContext) {
        let buf = image::RgbaImage::from_raw(400, 200, vec![255; 400 * 200 * 4]).unwrap();
        let image = Arc::new(RenderImage::from_frames(vec![gpui::ImageFrame::compact(Frame::new(buf))].into()));
        let (viewer, cx) = cx.add_window_view(|window, cx| {
            let mut v = Viewer::new(Open { image, w: 400, h: 200, full: None }, false, window, cx);
            v.windowed = true;
            let rect = ocr::Rect::new(100., 80., 300., 120.);
            let word = ocr::Word { text: "held".into(), rect, line: 0, block: 0 };
            v.text.begin(400 * 200);
            v.text.land(ocr::TextResult { words: vec![word], lines: vec![rect] }, (400, 200));
            v
        });
        cx.run_until_parked();
        let at = viewer.read_with(cx, |v, _| {
            let (x, y) = v.frame().to_local(200., 100.);
            point(v.area.origin.x + px(x), v.area.origin.y + px(y))
        });
        (viewer, at, cx)
    }

    #[gpui::test]
    fn a_still_pointer_takes_the_word_it_is_on(cx: &mut gpui::TestAppContext) {
        let (viewer, at, cx) = with_a_word(cx);
        let none = gpui::Modifiers::default();
        cx.simulate_mouse_down(at, MouseButton::Left, none);
        cx.simulate_mouse_move(at + point(px(3.), px(2.)), MouseButton::Left, none);
        assert!(!viewer.read_with(cx, |v, _| v.text.selected()));
        cx.executor().advance_clock(HOLD);
        cx.run_until_parked();
        cx.simulate_mouse_up(at, MouseButton::Left, none);
        assert_eq!(viewer.read_with(cx, |v, _| v.text.text()).as_deref(), Some("held"));
        // A click on the picture drops it.
        cx.simulate_click(at, none);
        assert!(!viewer.read_with(cx, |v, _| v.text.selected()));
    }

    #[gpui::test]
    fn a_dragged_or_clicked_word_is_not_selected(cx: &mut gpui::TestAppContext) {
        let (viewer, at, cx) = with_a_word(cx);
        let none = gpui::Modifiers::default();
        // Zoomed about the word, so the picture has room to pan either way.
        let start = viewer.update(cx, |v, cx| {
            let anchor = v.local(at);
            v.zoom(4., anchor, cx);
            v.t
        });
        cx.run_until_parked();
        cx.simulate_mouse_down(at, MouseButton::Left, none);
        cx.simulate_mouse_move(at - point(px(40.), px(0.)), MouseButton::Left, none);
        cx.executor().advance_clock(HOLD);
        cx.run_until_parked();
        cx.simulate_mouse_up(at - point(px(40.), px(0.)), MouseButton::Left, none);
        let (selected, moved) = viewer.read_with(cx, |v, _| (v.text.selected(), v.t.x - start.x));
        assert!(!selected);
        assert!((moved + 40.).abs() < 0.5, "{moved}");
        // Released early, the timer finds nothing to take.
        cx.simulate_click(at, none);
        cx.executor().advance_clock(HOLD);
        cx.run_until_parked();
        assert!(!viewer.read_with(cx, |v, _| v.text.selected()));
    }

    #[gpui::test]
    fn the_cursor_says_what_a_press_will_do(cx: &mut gpui::TestAppContext) {
        use gpui::CursorStyle::{Arrow, ClosedHand, IBeam, OpenHand};
        let (viewer, at, cx) = with_a_word(cx);
        let none = gpui::Modifiers::default();
        let cursor = |cx: &mut gpui::VisualTestContext| viewer.read_with(cx, |v, _| v.picture_cursor());
        // A place on the picture, in its own pixels; the word spans y 80 to 120.
        let spot = |cx: &mut gpui::VisualTestContext, y: f32| {
            viewer.read_with(cx, |v, _| {
                let (x, y) = v.frame().to_local(200., y);
                point(v.area.origin.x + px(x), v.area.origin.y + px(y))
            })
        };
        let off = spot(cx, 160.);
        cx.simulate_mouse_move(off, None, none);
        assert_eq!(cursor(cx), Arrow);
        cx.simulate_mouse_move(at, None, none);
        assert_eq!(cursor(cx), IBeam);
        viewer.update(cx, |v, cx| {
            let anchor = v.local(at);
            v.zoom(1.5, anchor, cx);
        });
        cx.run_until_parked();
        let off = spot(cx, 160.);
        cx.simulate_mouse_move(off, None, none);
        assert_eq!(cursor(cx), OpenHand);
        cx.simulate_mouse_down(off, MouseButton::Left, none);
        assert_eq!(cursor(cx), ClosedHand);
        cx.simulate_mouse_up(off, MouseButton::Left, none);
        assert_eq!(cursor(cx), OpenHand);
        // On a word the I-beam stays until the press turns out to be a drag.
        cx.simulate_mouse_move(at, None, none);
        cx.simulate_mouse_down(at, MouseButton::Left, none);
        assert_eq!(cursor(cx), IBeam);
        cx.simulate_mouse_move(at + point(px(40.), px(0.)), MouseButton::Left, none);
        assert_eq!(cursor(cx), ClosedHand);
        cx.simulate_mouse_up(at + point(px(40.), px(0.)), MouseButton::Left, none);
        // A held word keeps it through the sweep, off the text too.
        let at = spot(cx, 100.);
        cx.simulate_mouse_move(at, None, none);
        cx.simulate_mouse_down(at, MouseButton::Left, none);
        cx.executor().advance_clock(HOLD);
        cx.run_until_parked();
        assert_eq!(cursor(cx), IBeam);
        let away = spot(cx, 160.);
        cx.simulate_mouse_move(away, MouseButton::Left, none);
        assert_eq!(cursor(cx), IBeam);
        cx.simulate_mouse_up(away, MouseButton::Left, none);
        assert_eq!(cursor(cx), OpenHand);
    }
}
