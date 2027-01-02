//! The game's pictures for instant replay and screenshots on Windows, taken from its own window
//! (see [`view_win`]) and so never holding the overlay.
//!
//! Pictures stay on the graphics card: cropped, scaled and turned to NV12 by its video processor
//! and encoded by its own encoder. A card without either falls back to reading pictures out.

use std::mem::ManuallyDrop;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::Thread;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HMODULE, HWND, RECT};
use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_UNKNOWN};
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_FORMAT, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_B8G8R8A8_UNORM_SRGB, DXGI_FORMAT_NV12, DXGI_RATIONAL, DXGI_SAMPLE_DESC,
};
use windows::Win32::UI::WindowsAndMessaging::{GA_ROOTOWNER, GetAncestor, GetForegroundWindow, IsIconic, IsWindow};
use windows::core::Interface;

use super::view_win::{self, Picture, View};
use crate::capture::replay::mf_enc::Encoder;
use crate::capture::replay::{Frame, GOP_SECS, Replay, fit};

/// A running capture; dropping it stops it.
pub struct Capture {
    stop: Arc<AtomicBool>,
    thread: Thread,
}

impl Drop for Capture {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        self.thread.unpark();
    }
}

/// Starts feeding `replay` with game window `page`'s pictures.
pub fn start(page: isize, overlay: isize, replay: Arc<Replay>) -> Option<Capture> {
    let stop = Arc::new(AtomicBool::new(false));
    let st = stop.clone();
    let t = std::thread::Builder::new()
        .name("vector-game-capture".into())
        .spawn(move || view_win::with_com(|| feed(HWND(page as *mut _), HWND(overlay as *mut _), &replay, &st)))
        .ok()?;
    Some(Capture { stop, thread: t.thread().clone() })
}

/// How long to wait before looking again at a game that is away, and at one that can't be seen.
const AWAY: Duration = Duration::from_millis(100);
const UNSEEN: Duration = Duration::from_millis(250);

/// A picture as tight, opaque BGRA rows, with its width and height.
type Shot = (Vec<u8>, usize, usize);

/// The games being recorded, each with the screenshots asked of its recording.
static RECORDED: Mutex<Vec<(isize, Vec<Sender<Shot>>)>> = Mutex::new(Vec::new());

fn recorded() -> MutexGuard<'static, Vec<(isize, Vec<Sender<Shot>>)>> {
    RECORDED.lock().unwrap_or_else(|e| e.into_inner())
}

/// A game's place in [`RECORDED`].
struct Recording(isize);

impl Recording {
    fn new(page: HWND) -> Recording {
        recorded().push((page.0 as isize, Vec::new()));
        Recording(page.0 as isize)
    }

    /// Gives picture `p` to whoever asked for a screenshot since the last.
    fn answer(&self, c: &Card, p: &Picture) {
        let asked = recorded().iter_mut().find(|r| r.0 == self.0).map(|r| std::mem::take(&mut r.1)).unwrap_or_default();
        if asked.is_empty() {
            return;
        }
        let Some(shot) = c.shot(p) else { return };
        for tx in asked {
            let _ = tx.send(shot.clone());
        }
    }
}

impl Drop for Recording {
    fn drop(&mut self) {
        let mut r = recorded();
        if let Some(i) = r.iter().position(|r| r.0 == self.0) {
            r.swap_remove(i);
        }
    }
}

/// Hands `replay` the game's picture each time one is due, until `stop`.
fn feed(page: HWND, overlay: HWND, replay: &Replay, stop: &AtomicBool) {
    let recording = Recording::new(page);
    let mut card: Option<Card> = None;
    let mut view: Option<View> = None;
    let (mut was_live, mut told) = (false, false);
    let mut due = Instant::now();
    // SAFETY: a liveness check on a window handle.
    while !stop.load(Ordering::Acquire) && unsafe { IsWindow(Some(page)) }.as_bool() {
        view_win::pump();
        if card.as_ref().is_none_or(|c| lost(&c.dev)) {
            view = None;
            card = Card::new(page);
        }
        let is_here = here(page, overlay);
        if is_here && view.as_ref().is_none_or(View::spent) {
            // The old one goes first: both would hold the window's pictures.
            drop(view.take());
            view = card.as_ref().and_then(|c| match View::open(page, &c.dev) {
                Ok(v) => {
                    log::info!("instant replay sees the game through {:?}", v.road());
                    Some(v)
                }
                Err(e) => {
                    if !std::mem::replace(&mut told, true) {
                        log::warn!("instant replay can't see the game: {e}");
                    }
                    None
                }
            });
        }
        let live = is_here && view.is_some();
        replay.set_live(live);
        let (Some(c), Some(v), true) = (card.as_mut(), view.as_ref(), live) else {
            was_live = false;
            std::thread::park_timeout(if is_here { UNSEEN } else { AWAY });
            continue;
        };
        if !std::mem::replace(&mut was_live, true) {
            v.forget();
        }
        std::thread::sleep(due.saturating_duration_since(Instant::now()));
        let Some(p) = v.next(AWAY) else { continue };
        c.take(&p, replay);
        recording.answer(c, &p);
        drop(p);
        due = (due + Duration::from_secs(1) / replay.spec().fps.max(1)).max(Instant::now());
    }
}

/// Whether the game is there to be recorded. Where windows are captured as they are, only
/// minimising ends that; on Windows 10, so does another window coming to the front.
fn here(page: HWND, overlay: HWND) -> bool {
    // SAFETY: reads of window state.
    unsafe {
        if IsIconic(page).as_bool() {
            return false;
        }
        let fg = GetForegroundWindow();
        view_win::borderless() || fg == page || fg == overlay || GetAncestor(fg, GA_ROOTOWNER) == page
    }
}

/// One picture of game window `page`'s client area.
pub fn grab(page: isize) -> Option<Shot> {
    // A recording has the next one at hand, and may hold the only view of the screen there can be.
    let (tx, rx) = channel();
    if let Some(r) = recorded().iter_mut().find(|r| r.0 == page) {
        r.1.push(tx);
    } else {
        drop(tx);
    }
    if let Ok(shot) = rx.recv_timeout(Duration::from_millis(400)) {
        return Some(shot);
    }
    view_win::with_com(|| {
        let page = HWND(page as *mut _);
        let c = Card::new(page)?;
        let v = View::open(page, &c.dev).map_err(|e| log::warn!("the game can't be seen: {e}")).ok()?;
        // A window that has just changed size gives nothing the first time.
        let p = (0..3).find_map(|_| v.next(Duration::from_millis(300)))?;
        c.shot(&p)
    })
}

/// A graphics card's side of a replay: the device pictures arrive on and what turns them to video.
struct Card {
    dev: ID3D11Device,
    ctx: ID3D11DeviceContext,
    gpu: Option<Gpu>,
    read: Readback,
}

impl Card {
    fn new(page: HWND) -> Option<Card> {
        let (dev, ctx) = device(page)?;
        let gpu = Gpu::new(&dev, &ctx);
        Some(Card { dev, ctx, gpu, read: Readback::default() })
    }

    /// Picture `p`, read out.
    fn shot(&self, p: &Picture) -> Option<Shot> {
        let mut read = Readback::default();
        // SAFETY: the picture is on this device and outlives both calls.
        let mut shot = unsafe { read.copy(&self.dev, &self.ctx, &p.tex, p.area).then(|| read.read(&self.ctx, |n| vec![0; n])).flatten() }?;
        shot.0.chunks_exact_mut(4).for_each(|p| p[3] = 255);
        Some(shot)
    }

    /// Picture `p` into `replay`.
    fn take(&mut self, p: &Picture, replay: &Replay) {
        // SAFETY: the picture is on this device and outlives the calls, which are flushed before it goes.
        unsafe {
            if let Some(g) = self.gpu.as_mut() {
                let pushed = g.push(&self.dev, &self.ctx, &p.tex, p.area, replay);
                self.ctx.Flush();
                if pushed || lost(&self.dev) {
                    return;
                }
                log::info!("instant replay reads pictures out: no video processor or encoder on this card");
                self.gpu = None;
            }
            if self.read.copy(&self.dev, &self.ctx, &p.tex, p.area)
                && let Some((bgra, w, h)) = self.read.read(&self.ctx, |n| replay.buffer(n))
            {
                replay.push_bgra(bgra, w, h, w * 4);
            }
        }
    }
}

/// Whether `dev` is gone: its card was reset, or its driver replaced.
pub(crate) fn lost(dev: &ID3D11Device) -> bool {
    // SAFETY: a read of the device's state.
    unsafe { dev.GetDeviceRemovedReason() }.is_err()
}

/// A device on the card that drives the screen `page` is on.
pub(crate) fn device(page: HWND) -> Option<(ID3D11Device, ID3D11DeviceContext)> {
    let adapter = view_win::card_of(page);
    let driver = if adapter.is_some() { D3D_DRIVER_TYPE_UNKNOWN } else { D3D_DRIVER_TYPE_HARDWARE };
    // SAFETY: plain device creation; the outputs are owned interfaces.
    unsafe {
        let make = |flags| {
            let (mut dev, mut ctx) = (None, None);
            D3D11CreateDevice(adapter.as_ref(), driver, HMODULE::default(), flags, None, D3D11_SDK_VERSION, Some(&mut dev), None, Some(&mut ctx)).ok()?;
            Some((dev?, ctx?))
        };
        let (dev, ctx) = make(D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_VIDEO_SUPPORT).or_else(|| make(D3D11_CREATE_DEVICE_BGRA_SUPPORT))?;
        // The card's encoder works on the device from threads of its own.
        if let Ok(mt) = dev.cast::<ID3D11Multithread>() {
            let _ = mt.SetMultithreadProtected(true);
        }
        Some((dev, ctx))
    }
}

/// NV12 pictures the encoder may still be reading: a picture is drawn again this many later.
const IN_FLIGHT: usize = 6;

/// Crop, scale, convert and encode on the graphics card: no picture is ever read out of it.
struct Gpu {
    vdev: ID3D11VideoDevice,
    vctx: ID3D11VideoContext,
    proc: Option<Proc>,
    /// The encoder and the size, bitrate and frame rate it was opened for.
    enc: Option<(Encoder, Tuned)>,
    /// Set until the first access units of a newly opened encoder reach the ring.
    fresh: bool,
    next_key: u64,
    frames: Vec<Frame>,
}

type Tuned = ((usize, usize), u32, u32);

struct Proc {
    vp: ID3D11VideoProcessor,
    from: (u32, u32),
    to: (u32, u32),
    /// The game's area copied out of the captured picture, as the processor reads it.
    crop: (ID3D11Texture2D, ID3D11VideoProcessorInputView, DXGI_FORMAT),
    outs: Vec<(ID3D11Texture2D, ID3D11VideoProcessorOutputView)>,
    next: usize,
}

fn rect((w, h): (u32, u32)) -> RECT {
    RECT { left: 0, top: 0, right: w as i32, bottom: h as i32 }
}

impl Gpu {
    fn new(dev: &ID3D11Device, ctx: &ID3D11DeviceContext) -> Option<Gpu> {
        if std::env::var_os("VECTOR_REPLAY_GPU").is_some_and(|v| v == "0") {
            return None;
        }
        Some(Gpu { vdev: dev.cast().ok()?, vctx: ctx.cast().ok()?, proc: None, enc: None, fresh: false, next_key: 0, frames: Vec::new() })
    }

    /// Area `b` of captured picture `src` into `replay`. False when this card can't, for the
    /// capture to read pictures out instead from then on.
    unsafe fn push(&mut self, dev: &ID3D11Device, ctx: &ID3D11DeviceContext, src: &ID3D11Texture2D, b: D3D11_BOX, replay: &Replay) -> bool {
        unsafe {
            let from = ((b.right - b.left) & !1, (b.bottom - b.top) & !1);
            let spec = replay.spec();
            let to = fit(from.0 as usize, from.1 as usize, spec.max);
            if to.0 < 16 || to.1 < 16 {
                return true;
            }
            let want = (to, spec.kbps, spec.fps);
            if self.enc.as_ref().is_none_or(|(_, had)| *had != want) {
                self.enc = None;
                let Some(e) = Encoder::on_gpu(dev, to, spec.kbps, spec.fps, GOP_SECS) else { return false };
                self.enc = Some((e, want));
                self.fresh = true;
                self.next_key = 0;
            }
            let mut desc = D3D11_TEXTURE2D_DESC::default();
            src.GetDesc(&mut desc);
            let to32 = (to.0 as u32, to.1 as u32);
            if self.proc.as_ref().is_none_or(|p| p.from != from || p.to != to32 || p.crop.2 != desc.Format) {
                self.proc = None;
                let Some(p) = Proc::new(dev, &self.vdev, &self.vctx, desc.Format, from, to32, spec.fps) else { return false };
                self.proc = Some(p);
            }
            let (Some(p), Some((e, _))) = (self.proc.as_mut(), self.enc.as_mut()) else { return false };
            let area = D3D11_BOX { left: b.left, top: b.top, front: 0, right: b.left + from.0, bottom: b.top + from.1, back: 1 };
            ctx.CopySubresourceRegion(&p.crop.0, 0, 0, 0, 0, src, 0, Some(&area));
            let (out, view) = &p.outs[p.next];
            p.next = (p.next + 1) % p.outs.len();
            let stream = D3D11_VIDEO_PROCESSOR_STREAM { Enable: true.into(), pInputSurface: ManuallyDrop::new(Some(p.crop.1.clone())), ..Default::default() };
            let drawn = self.vctx.VideoProcessorBlt(&p.vp, view, 0, std::slice::from_ref(&stream));
            let D3D11_VIDEO_PROCESSOR_STREAM { pInputSurface, .. } = stream;
            drop(ManuallyDrop::into_inner(pInputSurface));
            if drawn.is_err() {
                return false;
            }
            let at_us = replay.stamp();
            let key = at_us >= self.next_key;
            if key {
                self.next_key = at_us + (GOP_SECS * 1e6) as u64;
            }
            e.encode_texture(out, at_us, key, &mut self.frames);
            if !self.frames.is_empty() {
                replay.push_encoded(to, std::mem::take(&mut self.fresh), &mut self.frames);
            }
            true
        }
    }
}

impl Proc {
    unsafe fn new(dev: &ID3D11Device, vdev: &ID3D11VideoDevice, vctx: &ID3D11VideoContext, format: DXGI_FORMAT, from: (u32, u32), to: (u32, u32), fps: u32) -> Option<Proc> {
        unsafe {
            let rate = DXGI_RATIONAL { Numerator: fps.max(1), Denominator: 1 };
            let content = D3D11_VIDEO_PROCESSOR_CONTENT_DESC {
                InputFrameFormat: D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE,
                InputFrameRate: rate,
                InputWidth: from.0,
                InputHeight: from.1,
                OutputFrameRate: rate,
                OutputWidth: to.0,
                OutputHeight: to.1,
                Usage: D3D11_VIDEO_USAGE_OPTIMAL_SPEED,
            };
            let en = vdev.CreateVideoProcessorEnumerator(&content).ok()?;
            let can = |f: DXGI_FORMAT, how: D3D11_VIDEO_PROCESSOR_FORMAT_SUPPORT| en.CheckVideoProcessorFormat(f).is_ok_and(|s| s & how.0 as u32 != 0);
            if !can(format, D3D11_VIDEO_PROCESSOR_FORMAT_SUPPORT_INPUT) || !can(DXGI_FORMAT_NV12, D3D11_VIDEO_PROCESSOR_FORMAT_SUPPORT_OUTPUT) {
                return None;
            }
            let vp = vdev.CreateVideoProcessor(&en, 0).ok()?;
            vctx.VideoProcessorSetStreamFrameFormat(&vp, 0, D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE);
            vctx.VideoProcessorSetStreamSourceRect(&vp, 0, true, Some(&rect(from)));
            vctx.VideoProcessorSetStreamDestRect(&vp, 0, true, Some(&rect(to)));
            vctx.VideoProcessorSetOutputTargetRect(&vp, true, Some(&rect(to)));
            vctx.VideoProcessorSetStreamAutoProcessingMode(&vp, 0, false);
            // Full-range RGB in; BT.709 limited range out, as the encoder is told.
            vctx.VideoProcessorSetStreamColorSpace(&vp, 0, &D3D11_VIDEO_PROCESSOR_COLOR_SPACE { _bitfield: 0 });
            vctx.VideoProcessorSetOutputColorSpace(&vp, &D3D11_VIDEO_PROCESSOR_COLOR_SPACE { _bitfield: (1 << 2) | (1 << 4) });
            let texture = |(w, h): (u32, u32), format: DXGI_FORMAT, bind: D3D11_BIND_FLAG| {
                let desc = D3D11_TEXTURE2D_DESC {
                    Width: w,
                    Height: h,
                    MipLevels: 1,
                    ArraySize: 1,
                    Format: format,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    Usage: D3D11_USAGE_DEFAULT,
                    BindFlags: bind.0 as u32,
                    CPUAccessFlags: 0,
                    MiscFlags: 0,
                };
                let mut t = None;
                dev.CreateTexture2D(&desc, None, Some(&mut t)).ok()?;
                t
            };
            let crop = texture(from, format, D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE)?;
            let in_desc = D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC {
                FourCC: 0,
                ViewDimension: D3D11_VPIV_DIMENSION_TEXTURE2D,
                Anonymous: D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC_0 { Texture2D: D3D11_TEX2D_VPIV { MipSlice: 0, ArraySlice: 0 } },
            };
            let mut input = None;
            vdev.CreateVideoProcessorInputView(&crop, &en, &in_desc, Some(&mut input)).ok()?;
            let out_desc = D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC {
                ViewDimension: D3D11_VPOV_DIMENSION_TEXTURE2D,
                Anonymous: D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC_0 { Texture2D: D3D11_TEX2D_VPOV { MipSlice: 0 } },
            };
            let mut outs = Vec::with_capacity(IN_FLIGHT);
            for _ in 0..IN_FLIGHT {
                let t = texture(to, DXGI_FORMAT_NV12, D3D11_BIND_RENDER_TARGET)?;
                let mut v = None;
                vdev.CreateVideoProcessorOutputView(&t, &en, &out_desc, Some(&mut v)).ok()?;
                outs.push((t, v?));
            }
            Some(Proc { vp, from, to, crop: (crop, input?, format), outs, next: 0 })
        }
    }
}

/// Copies part of a GPU picture into a CPU-readable one, then reads it out as tight BGRA rows.
#[derive(Default)]
struct Readback {
    staging: Option<ID3D11Texture2D>,
    size: (u32, u32),
}

impl Readback {
    /// Queues the copy of `b` out of `src`; [`Self::read`] waits for it.
    unsafe fn copy(&mut self, dev: &ID3D11Device, ctx: &ID3D11DeviceContext, src: &ID3D11Texture2D, b: D3D11_BOX) -> bool {
        unsafe {
            let mut desc = D3D11_TEXTURE2D_DESC::default();
            src.GetDesc(&mut desc);
            if desc.Format != DXGI_FORMAT_B8G8R8A8_UNORM && desc.Format != DXGI_FORMAT_B8G8R8A8_UNORM_SRGB {
                return false;
            }
            let (w, h) = (b.right - b.left, b.bottom - b.top);
            if self.staging.is_none() || self.size != (w, h) {
                let want = D3D11_TEXTURE2D_DESC {
                    Width: w,
                    Height: h,
                    MipLevels: 1,
                    ArraySize: 1,
                    Format: desc.Format,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    Usage: D3D11_USAGE_STAGING,
                    BindFlags: 0,
                    CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                    MiscFlags: 0,
                };
                let mut t = None;
                if dev.CreateTexture2D(&want, None, Some(&mut t)).is_err() {
                    return false;
                }
                self.staging = t;
                self.size = (w, h);
            }
            let Some(st) = &self.staging else { return false };
            ctx.CopySubresourceRegion(st, 0, 0, 0, 0, src, 0, Some(&b));
            true
        }
    }

    /// The last copy, into a buffer from `buffer`.
    unsafe fn read(&self, ctx: &ID3D11DeviceContext, buffer: impl FnOnce(usize) -> Vec<u8>) -> Option<(Vec<u8>, usize, usize)> {
        unsafe {
            let st = self.staging.as_ref()?;
            let (w, h) = (self.size.0 as usize, self.size.1 as usize);
            let mut m = D3D11_MAPPED_SUBRESOURCE::default();
            ctx.Map(st, 0, D3D11_MAP_READ, 0, Some(&mut m)).ok()?;
            let row = w * 4;
            let mut out = buffer(row * h);
            for y in 0..h {
                std::ptr::copy_nonoverlapping((m.pData as *const u8).add(y * m.RowPitch as usize), out.as_mut_ptr().add(y * row), row);
            }
            ctx.Unmap(st, 0);
            Some((out, w, h))
        }
    }
}
