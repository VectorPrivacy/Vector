//! `QrScanner.svelte` + `scan.js`: the camera full screen behind a viewfinder, and the first
//! Vector QR it reads routed where it leads.

use std::sync::Arc;

use crate::t;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, TryRecvError, sync_channel};
use std::time::Duration;
use web_time::Instant;

use futures::StreamExt;
use futures::channel::mpsc::{UnboundedSender, unbounded};
use gpui::prelude::*;
use gpui::{AnyElement, Context, RenderImage, Task, Window, div, px};
use crate::pic::img;

use super::VectorApp;
use crate::callvideo::{self, In, VideoKind};
use crate::theme::*;

/// Decoding is the costly half: a few reads a second find a code as fast as a hand holds still.
const DECODE_EVERY: Duration = Duration::from_millis(100);
/// The preview's width: enough for a phone-sized window without painting a full frame.
const PREVIEW_W: usize = 960;
const NUDGE_GAP: Duration = Duration::from_secs(3);

pub(super) struct Scanner {
    capture: Option<callvideo::Capture>,
    pub frame: Option<Arc<RenderImage>>,
    pub retired: Vec<Arc<RenderImage>>,
    nudged: Option<Instant>,
    _task: Task<()>,
}

enum Out {
    Frame(Arc<RenderImage>),
    Read(String),
    /// The exposure compensation the reader now wants, in stops.
    Expose(f32),
    Lost,
}

fn preview(pic: &callvideo::yuv::I420) -> Option<Arc<RenderImage>> {
    let pic = if pic.w > PREVIEW_W { pic.scale(PREVIEW_W, pic.h * PREVIEW_W / pic.w) } else { pic.clone() };
    let (yp, u, v) = pic.planes();
    let bgra = callvideo::yuv::to_bgra(yp, u, v, (pic.w, pic.w / 2), pic.w, pic.h);
    let buf = image::RgbaImage::from_raw(pic.w as u32, pic.h as u32, bgra)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(buf)])))
}

/// The luma of one frame for the reading thread.
struct Look {
    luma: Vec<u8>,
    w: usize,
    h: usize,
}

/// Reads codes on a thread of its own, so the preview never waits on a hard frame.
struct Decoder {
    looks: SyncSender<Look>,
    busy: Arc<AtomicBool>,
}

impl Decoder {
    fn new(out: UnboundedSender<Out>) -> Self {
        let (looks, rx) = sync_channel::<Look>(1);
        let busy = Arc::new(AtomicBool::new(false));
        let done = busy.clone();
        crate::thread::Builder::new()
            .name("qr-read".into())
            .spawn(move || {
                let mut reader = crate::qrread::Reader::default();
                let mut exposure = reader.exposure();
                loop {
                    match crate::thread::recv_timeout(&rx, Duration::from_secs(1)) {
                        Ok(look) => {
                            if let Some(text) = reader.read(&look.luma, look.w, look.h) {
                                let _ = out.unbounded_send(Out::Read(text.trim().to_string()));
                            }
                            if reader.exposure() != exposure {
                                exposure = reader.exposure();
                                let _ = out.unbounded_send(Out::Expose(exposure));
                            }
                            done.store(false, Ordering::Release);
                        }
                        Err(RecvTimeoutError::Timeout) => {}
                        Err(RecvTimeoutError::Disconnected) => return,
                    }
                }
            })
            .ok();
        Self { looks, busy }
    }

    /// A frame offered while the last is still being read is skipped, never queued.
    fn offer(&self, luma: &[u8], w: usize, h: usize) {
        if !self.busy.swap(true, Ordering::AcqRel) && self.looks.try_send(Look { luma: luma.to_vec(), w, h }).is_err() {
            self.busy.store(false, Ordering::Release);
        }
    }
}

/// Shows a frame and offers it to be read for a code. False once there is nothing more to scan.
fn scan(got: In, decoder: &Decoder, last: &mut Instant, out: &UnboundedSender<Out>) -> bool {
    match got {
        In::Frame { pic, .. } => {
            if let Some(image) = preview(&pic)
                && out.unbounded_send(Out::Frame(image)).is_err()
            {
                return false;
            }
            if last.elapsed() >= DECODE_EVERY {
                *last = Instant::now();
                decoder.offer(&pic.data[..pic.w * pic.h], pic.w, pic.h);
            }
            true
        }
        In::SourceLost(_) => {
            let _ = out.unbounded_send(Out::Lost);
            false
        }
        _ => true,
    }
}

/// Newest frame only: a slow decode drops what queued behind it rather than falling behind.
#[cfg(not(target_family = "wasm"))]
fn pump(rx: Receiver<In>, out: UnboundedSender<Out>) {
    let mut last = Instant::now() - DECODE_EVERY;
    let decoder = Decoder::new(out.clone());
    loop {
        let mut newest = match rx.recv() {
            Ok(m) => m,
            Err(_) => return,
        };
        loop {
            match rx.try_recv() {
                Ok(m) => newest = m,
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return,
            }
        }
        if !scan(newest, &decoder, &mut last, &out) {
            return;
        }
    }
}

/// The browser's frames are looked for on a timer, on the page's thread they arrive on.
#[cfg(target_family = "wasm")]
async fn pump(rx: Receiver<In>, out: UnboundedSender<Out>) {
    let mut last = Instant::now() - DECODE_EVERY;
    let decoder = Decoder::new(out.clone());
    while !out.is_closed() {
        callvideo::pause(66).await;
        let mut newest = None;
        loop {
            match rx.try_recv() {
                Ok(m) => newest = Some(m),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return,
            }
        }
        if newest.is_some_and(|got| !scan(got, &decoder, &mut last, &out)) {
            return;
        }
    }
}

impl VectorApp {
    pub(super) fn open_qr_scanner(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        if self.scanner.is_some() {
            return;
        }
        // Fixtures stand in for the camera, except on an Android test build, which checks it.
        if !self.live && !cfg!(all(target_os = "android", feature = "test-build")) {
            self.scanner = Some(Scanner { capture: None, frame: None, retired: Vec::new(), nudged: None, _task: Task::ready(()) });
            cx.notify();
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let (out_tx, mut out_rx) = unbounded();
        #[cfg(not(target_family = "wasm"))]
        let opening = cx.background_spawn(async move { callvideo::open_back_camera(VideoKind::Camera, tx) });
        // The page's camera is reachable only from the page's own thread.
        #[cfg(target_family = "wasm")]
        let opening = Task::ready(callvideo::open_back_camera(VideoKind::Camera, tx));
        #[cfg(not(target_family = "wasm"))]
        crate::thread::Builder::new()
            .name("qr-scan".into())
            .spawn(move || pump(rx, out_tx))
            .ok();
        #[cfg(target_family = "wasm")]
        wasm_bindgen_futures::spawn_local(pump(rx, out_tx));
        let task = cx.spawn(async move |this, cx| {
            let capture = opening.await;
            let ok = this
                .update(cx, |app, cx| match (capture, app.scanner.as_mut()) {
                    (Ok(c), Some(s)) => {
                        s.capture = Some(c);
                        true
                    }
                    (Ok(_), None) => false,
                    (Err(e), _) => {
                        app.scanner = None;
                        log::warn!("qr scanner: {e}");
                        // The opener's errors are written for the user: blocked, silent or failed.
                        app.show_toast(&e, cx);
                        false
                    }
                })
                .unwrap_or(false);
            if !ok {
                return;
            }
            while let Some(out) = out_rx.next().await {
                let alive = this
                    .update(cx, |app, cx| {
                        let Some(s) = app.scanner.as_mut() else { return false };
                        match out {
                            Out::Frame(image) => {
                                if let Some(old) = s.frame.replace(image) {
                                    s.retired.push(old);
                                }
                                cx.notify();
                            }
                            Out::Read(text) => app.route_scanned(text, cx),
                            Out::Expose(stops) => callvideo::set_scan_exposure(stops),
                            Out::Lost => {
                                app.close_qr_scanner(cx);
                                app.show_toast(&t::qrscan_camera_unavailable(), cx);
                                return false;
                            }
                        }
                        true
                    })
                    .unwrap_or(false);
                if !alive {
                    return;
                }
            }
        });
        self.scanner = Some(Scanner { capture: None, frame: None, retired: Vec::new(), nudged: None, _task: task });
        cx.notify();
    }

    pub(super) fn close_qr_scanner(&mut self, cx: &mut Context<Self>) {
        if let Some(mut s) = self.scanner.take() {
            s.capture = None;
            self.retired_frames.extend(s.frame.take());
            self.retired_frames.append(&mut s.retired);
        }
        cx.notify();
    }

    /// `routeScannedQr`: a sign-in code sends this account to that device; a link opens its
    /// place; an npub or a wrapped invite opens as typed into New Message would.
    fn route_scanned(&mut self, text: String, cx: &mut Context<Self>) {
        let transfer = text.trim_start().to_lowercase().starts_with("vector transfer code:"); // i18n-exempt: QR protocol prefix
        let link = (!transfer).then(|| vector_core::deep_link::parse_deep_link(text.trim())).flatten();
        let invite = crate::newchat::invite_key(&text);
        let go = crate::newchat::go_link(&text);
        let npub = text
            .split(|c: char| !c.is_ascii_alphanumeric())
            .find(|w| w.len() == 63 && w.starts_with("npub1"))
            .map(str::to_string);
        if !transfer && link.is_none() && invite.is_none() && go.is_none() && npub.is_none() {
            let now = Instant::now();
            if let Some(s) = self.scanner.as_mut()
                && s.nudged.is_none_or(|t| now - t >= NUDGE_GAP)
            {
                s.nudged = Some(now);
                self.show_toast(&t::qrscan_not_vector(), cx);
            }
            return;
        }
        self.close_qr_scanner(cx);
        self.new_chat = None;
        let view = cx.entity().downgrade();
        cx.defer(move |cx| {
            let Some(app) = view.upgrade() else { return };
            let Some(window) = cx.active_window() else { return };
            let _ = window.update(cx, |_, window, cx| {
                app.update(cx, |app, cx| {
                    if transfer {
                        // The card open on a phone being set up scanned for its own sign-in.
                        app.security.update(cx, |f, cx| {
                            let send = !f.receiving();
                            f.join_scanned(send, &text, cx)
                        });
                    } else if let Some(a) = link {
                        app.open_deep_link(a, window, cx);
                    } else if let Some(key) = invite {
                        app.preview_invite_link(key, window, cx);
                    } else if let Some(g) = go {
                        app.open_go_link(g, window, cx);
                    } else if let Some(n) = npub {
                        app.open_profile(n, cx);
                    }
                    cx.notify();
                })
            });
        });
    }

    /// `.qr-scanner`: the camera behind a dimmed viewfinder, a hint, and Cancel.
    pub(super) fn qr_scanner_view(&self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let s = self.scanner.as_ref()?;
        let vp = window.viewport_size();
        let (w, h) = (f32::from(vp.width), f32::from(vp.height));
        let side = (w * 0.7).min(280.);
        let (left, top) = ((w - side) / 2., (h - side) / 2. - 20.);
        let veil = gpui::black().opacity(0.55);
        let view = div()
                .id("qr-scanner")
                .occlude()
                .absolute()
                .inset_0()
                .bg(gpui::black())
                .children(s.frame.clone().map(|f| img(f).absolute().inset_0().size_full().object_fit(gpui::ObjectFit::Cover)))
                .child(div().absolute().left_0().right_0().top_0().h(px(top)).bg(veil))
                .child(div().absolute().left_0().right_0().top(px(top + side)).bottom_0().bg(veil))
                .child(div().absolute().left_0().w(px(left)).top(px(top)).h(px(side)).bg(veil))
                .child(div().absolute().left(px(left + side)).right_0().top(px(top)).h(px(side)).bg(veil))
                .child(
                    div()
                        .absolute()
                        .left(px(left))
                        .top(px(top))
                        .size(px(side))
                        .rounded(px(18.))
                        .border_2()
                        .border_color(c(ACCENT)),
                )
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .top(px(top + side + 18.))
                        .flex()
                        .justify_center()
                        .text_size(px(14.))
                        .text_color(white_a(0.85))
                        .child(t::qrscan_point()),
                )
                .child(
                    div()
                        .id("qr-scanner-cancel")
                        .absolute()
                        .bottom(px(28.))
                        .left(px((w - (w * 0.8).min(360.)) / 2.))
                        .w(px((w * 0.8).min(360.)))
                        .py(px(12.))
                        .rounded(px(12.))
                        .bg(c(ACCENT))
                        .flex()
                        .justify_center()
                        .text_size(px(16.))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(c(0x000000))
                        .cursor_pointer()
                        .on_click(cx.listener(|app, _, _, cx| app.close_qr_scanner(cx)))
                        .child(t::dialog_cancel()),
                );
        // Over the transfer card that can open it.
        Some(gpui::deferred(view).with_priority(12).into_any_element())
    }
}
