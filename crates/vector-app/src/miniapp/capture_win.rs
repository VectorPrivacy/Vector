//! The game's pictures for instant replay on Windows, never the overlay's. Where Windows can
//! capture one window without drawing its yellow border round it (11 and later), the game's own
//! window is captured. Elsewhere the game's part of the screen is duplicated, with the overlay
//! kept out of every capture and pictures taken only while the game is in front.
//!
//! Pictures stay on the graphics card: cropped, scaled and turned to NV12 by its video processor
//! and encoded by its own encoder. A card without either falls back to reading pictures out.

use std::mem::ManuallyDrop;
use std::sync::{Arc, Condvar, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::Duration;

use windows::Foundation::Metadata::ApiInformation;
use windows::Foundation::TypedEventHandler;
use windows::Graphics::Capture::{Direct3D11CaptureFramePool, GraphicsCaptureAccess, GraphicsCaptureAccessKind, GraphicsCaptureItem, GraphicsCaptureSession};
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Graphics::SizeInt32;
use windows::Win32::Foundation::{HMODULE, HWND, POINT, RECT};
use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_UNKNOWN};
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dwm::{DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_FORMAT, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_B8G8R8A8_UNORM_SRGB, DXGI_FORMAT_NV12, DXGI_MODE_ROTATION_IDENTITY, DXGI_MODE_ROTATION_UNSPECIFIED, DXGI_RATIONAL,
    DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_ERROR_WAIT_TIMEOUT, DXGI_OUTDUPL_FRAME_INFO, IDXGIAdapter, IDXGIAdapter1, IDXGIDevice, IDXGIFactory1, IDXGIOutput1, IDXGIOutputDuplication,
    IDXGIResource,
};
use windows::Win32::Graphics::Gdi::{ClientToScreen, HMONITOR, MONITOR_DEFAULTTONEAREST, MonitorFromWindow};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::System::WinRT::Direct3D11::{CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess};
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;
use windows::Win32::UI::WindowsAndMessaging::{
    GA_ROOTOWNER, GetAncestor, GetClientRect, GetForegroundWindow, IsIconic, IsWindow, SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE,
    WDA_NONE,
};
use windows::core::{HSTRING, IInspectable, Interface, Ref};

use crate::capture::replay::mf_enc::Encoder;
use crate::capture::replay::{Frame, GOP_SECS, Replay, fit};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Source {
    /// The game's own window, through Windows.Graphics.Capture.
    Window,
    /// The game's area of its screen, through Desktop Duplication.
    Screen,
}

/// A running capture; dropping it stops it.
pub struct Capture {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
    _excluded: Option<Excluded>,
    pub source: Source,
}

/// The overlay kept out of screen captures while any of these lives for it.
pub struct Excluded(isize);

static EXCLUDED: std::sync::Mutex<Vec<(isize, u32)>> = std::sync::Mutex::new(Vec::new());

impl Excluded {
    pub fn new(overlay: isize) -> Excluded {
        let mut e = EXCLUDED.lock().unwrap_or_else(|e| e.into_inner());
        match e.iter_mut().find(|(w, _)| *w == overlay) {
            Some((_, n)) => *n += 1,
            None => {
                e.push((overlay, 1));
                // SAFETY: the overlay is this process's own window.
                if let Err(e) = unsafe { SetWindowDisplayAffinity(HWND(overlay as *mut _), WDA_EXCLUDEFROMCAPTURE) } {
                    log::warn!("the overlay shows in captures: {e}");
                }
            }
        }
        Excluded(overlay)
    }
}

impl Drop for Excluded {
    fn drop(&mut self) {
        let mut e = EXCLUDED.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(i) = e.iter().position(|(w, _)| *w == self.0) {
            e[i].1 -= 1;
            if e[i].1 == 0 {
                e.swap_remove(i);
                // SAFETY: this process's window, or one already gone, which the call reports.
                let _ = unsafe { SetWindowDisplayAffinity(HWND(self.0 as *mut _), WDA_NONE) };
            }
        }
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(t) = self.thread.take() {
            t.thread().unpark();
        }
    }
}

/// Starts feeding `replay` with game window `page`'s pictures; `overlay` is kept out of them.
pub fn start(page: isize, overlay: isize, replay: Arc<Replay>) -> Option<Capture> {
    let source = match std::env::var("VECTOR_REPLAY_SOURCE").as_deref() {
        Ok("window") => Source::Window,
        Ok("screen") => Source::Screen,
        _ if borderless_window_capture() => Source::Window,
        _ => Source::Screen,
    };
    let excluded = (source == Source::Screen).then(|| Excluded::new(overlay));
    let stop = Arc::new(AtomicBool::new(false));
    let thread = std::thread::Builder::new()
        .name("vector-game-capture".into())
        .spawn({
            let stop = stop.clone();
            move || {
                // SAFETY: balanced below on this thread.
                let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
                match source {
                    Source::Window => window(page, &replay, &stop),
                    Source::Screen => screen(page, overlay, &replay, &stop),
                }
                if com {
                    // SAFETY: balances the initialisation above.
                    unsafe { CoUninitialize() };
                }
            }
        })
        .ok()?;
    log::info!("instant replay captures the game's {}", if source == Source::Window { "window" } else { "screen area" });
    Some(Capture { stop, thread: Some(thread), _excluded: excluded, source })
}

/// Whether this Windows lets one window be captured without the yellow border.
fn borderless_window_capture() -> bool {
    static ANSWER: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    // Asked once on a thread of its own: WinRT activation from the UI thread pumps messages, which
    // re-enters GPUI mid-update.
    *ANSWER.get_or_init(|| {
        std::thread::spawn(|| {
            // SAFETY: balanced below on this thread.
            let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
            let yes = GraphicsCaptureSession::IsSupported().unwrap_or(false)
                && ApiInformation::IsPropertyPresent(&HSTRING::from("Windows.Graphics.Capture.GraphicsCaptureSession"), &HSTRING::from("IsBorderRequired")).unwrap_or(false);
            if com {
                // SAFETY: pairs the CoInitializeEx above.
                unsafe { CoUninitialize() };
            }
            yes
        })
        .join()
        .unwrap_or(false)
    })
}

pub(crate) fn device(adapter: Option<&IDXGIAdapter1>) -> Option<(ID3D11Device, ID3D11DeviceContext)> {
    let adapter: Option<IDXGIAdapter> = adapter.and_then(|a| a.cast().ok());
    let driver = if adapter.is_some() { D3D_DRIVER_TYPE_UNKNOWN } else { D3D_DRIVER_TYPE_HARDWARE };
    // SAFETY: plain device creation; the outputs are owned interfaces.
    unsafe {
        let make = |flags| {
            let (mut dev, mut ctx) = (None, None);
            D3D11CreateDevice(adapter.as_ref(), driver, HMODULE::default(), flags, None, D3D11_SDK_VERSION, Some(&mut dev), None, Some(&mut ctx)).ok()?;
            Some((dev?, ctx?))
        };
        let (dev, ctx) = make(D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_VIDEO_SUPPORT).or_else(|| make(D3D11_CREATE_DEVICE_BGRA_SUPPORT))?;
        // Window capture hands frames over on whichever pool thread is free.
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

// SAFETY: Media Foundation transforms and D3D11 video objects are free-threaded; every call is
// made under the one lock that owns this.
unsafe impl Send for Gpu {}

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

/// The game window's client area on screen, in device pixels.
pub(crate) fn client(page: HWND) -> Option<RECT> {
    let mut r = RECT::default();
    // SAFETY: plain reads of a window's geometry, valid from any thread.
    unsafe {
        GetClientRect(page, &mut r).ok()?;
        let mut at = POINT { x: 0, y: 0 };
        if !ClientToScreen(page, &mut at).as_bool() {
            return None;
        }
        Some(RECT { left: at.x, top: at.y, right: at.x + r.right, bottom: at.y + r.bottom })
    }
}

/// `r` moved by `-origin` and clipped to `(w, h)`: a copy box, None when nothing of it is left.
pub(crate) fn crop(r: RECT, origin: (i32, i32), (w, h): (i32, i32)) -> Option<D3D11_BOX> {
    let (l, t) = ((r.left - origin.0).max(0), (r.top - origin.1).max(0));
    let (rt, b) = ((r.right - origin.0).min(w), (r.bottom - origin.1).min(h));
    (rt - l >= 16 && b - t >= 16).then_some(D3D11_BOX { left: l as u32, top: t as u32, front: 0, right: rt as u32, bottom: b as u32, back: 1 })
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

    /// The last copy, into one of `replay`'s spare buffers.
    unsafe fn read(&self, ctx: &ID3D11DeviceContext, replay: &Replay) -> Option<(Vec<u8>, usize, usize)> {
        unsafe { self.read_into(ctx, |n| replay.buffer(n)) }
    }

    unsafe fn read_into(&self, ctx: &ID3D11DeviceContext, buffer: impl FnOnce(usize) -> Vec<u8>) -> Option<(Vec<u8>, usize, usize)> {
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

/// Window capture: frames arrive on the pool's own threads until `stop`.
fn window(page: isize, replay: &Arc<Replay>, stop: &AtomicBool) {
    let Some(live) = WindowCapture::start(page, replay.clone()) else {
        log::warn!("window capture failed; instant replay holds nothing for this game");
        return;
    };
    // SAFETY: a liveness check on a window handle.
    while !stop.load(Ordering::Acquire) && unsafe { IsWindow(Some(HWND(page as *mut _))) }.as_bool() {
        // A minimised window sends no pictures.
        replay.set_live(!unsafe { IsIconic(HWND(page as *mut _)) }.as_bool());
        std::thread::park_timeout(Duration::from_millis(100));
    }
    drop(live);
}

struct WindowCapture {
    pool: Direct3D11CaptureFramePool,
    session: GraphicsCaptureSession,
    token: i64,
}

impl Drop for WindowCapture {
    fn drop(&mut self) {
        let _ = self.pool.RemoveFrameArrived(self.token);
        let _ = self.session.Close();
        let _ = self.pool.Close();
    }
}

struct Shared {
    dev: ID3D11Device,
    ctx: ID3D11DeviceContext,
    size: SizeInt32,
    read: Readback,
    gpu: Option<Gpu>,
}

/// The WinRT face of `dev` that capture pools are made on.
unsafe fn winrt_device(dev: &ID3D11Device) -> windows::core::Result<IDirect3DDevice> {
    unsafe { CreateDirect3D11DeviceFromDXGIDevice(&dev.cast::<IDXGIDevice>()?)?.cast() }
}

impl WindowCapture {
    fn start(page: isize, replay: Arc<Replay>) -> Option<WindowCapture> {
        let (dev, ctx) = device(None)?;
        // SAFETY: WinRT wrappers over this device and the game's window.
        unsafe {
            let winrt = winrt_device(&dev).ok()?;
            let interop = windows::core::factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>().ok()?;
            let item: GraphicsCaptureItem = interop.CreateForWindow(HWND(page as *mut _)).ok()?;
            let size = item.Size().ok()?;
            let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&winrt, DirectXPixelFormat::B8G8R8A8UIntNormalized, 2, size).ok()?;
            let session = pool.CreateCaptureSession(&item).ok()?;
            // Asks nothing of an unpackaged app; without it the border can't be turned off.
            if let Ok(op) = GraphicsCaptureAccess::RequestAccessAsync(GraphicsCaptureAccessKind::Borderless) {
                let _ = op.get();
            }
            let _ = session.SetIsBorderRequired(false);
            let _ = session.SetIsCursorCaptureEnabled(false);
            let gpu = Gpu::new(&dev, &ctx);
            let shared = std::sync::Mutex::new(Shared { dev, ctx, size, read: Readback::default(), gpu });
            let handler = TypedEventHandler::<Direct3D11CaptureFramePool, IInspectable>::new(move |pool: Ref<Direct3D11CaptureFramePool>, _| {
                let Some(pool) = pool.as_ref() else { return Ok(()) };
                let frame = pool.TryGetNextFrame()?;
                let Ok(mut s) = shared.lock() else { return Ok(()) };
                let content = frame.ContentSize()?;
                if content.Width != s.size.Width || content.Height != s.size.Height {
                    s.size = content;
                    pool.Recreate(&winrt_device(&s.dev)?, DirectXPixelFormat::B8G8R8A8UIntNormalized, 2, content)?;
                    return Ok(());
                }
                if !replay.wants() {
                    return Ok(());
                }
                let tex: ID3D11Texture2D = frame.Surface()?.cast::<IDirect3DDxgiInterfaceAccess>()?.GetInterface()?;
                let hwnd = HWND(page as *mut _);
                let mut bounds = RECT::default();
                if DwmGetWindowAttribute(hwnd, DWMWA_EXTENDED_FRAME_BOUNDS, &mut bounds as *mut RECT as *mut _, std::mem::size_of::<RECT>() as u32).is_err() {
                    return Ok(());
                }
                let Some(b) = client(hwnd).and_then(|c| crop(c, (bounds.left, bounds.top), (content.Width, content.Height))) else { return Ok(()) };
                let Shared { dev, ctx, read, gpu, .. } = &mut *s;
                if let Some(g) = gpu.as_mut() {
                    if g.push(dev, ctx, &tex, b, &replay) {
                        return Ok(());
                    }
                    log::info!("instant replay reads pictures out: no video processor or encoder on this card");
                    *gpu = None;
                }
                if read.copy(dev, ctx, &tex, b)
                    && let Some((bgra, w, h)) = read.read(ctx, &replay)
                {
                    replay.push_bgra(bgra, w, h, w * 4);
                }
                Ok(())
            });
            let token = pool.FrameArrived(&handler).ok()?;
            session.StartCapture().ok()?;
            Some(WindowCapture { pool, session, token })
        }
    }
}

/// One screen's duplication on a device of the graphics card that drives it.
pub(crate) struct Duplication {
    pub(crate) dev: ID3D11Device,
    pub(crate) ctx: ID3D11DeviceContext,
    pub(crate) dup: IDXGIOutputDuplication,
    pub(crate) monitor: HMONITOR,
    pub(crate) origin: (i32, i32),
    pub(crate) size: (i32, i32),
}

impl Duplication {
    pub(crate) fn open(monitor: HMONITOR) -> Option<Duplication> {
        // SAFETY: DXGI enumeration; every interface is owned.
        unsafe {
            let factory: IDXGIFactory1 = CreateDXGIFactory1().ok()?;
            for ai in 0.. {
                let Ok(adapter) = factory.EnumAdapters1(ai) else { break };
                for oi in 0.. {
                    let Ok(output) = adapter.EnumOutputs(oi) else { break };
                    let Ok(desc) = output.GetDesc() else { continue };
                    if desc.Monitor != monitor {
                        continue;
                    }
                    if desc.Rotation != DXGI_MODE_ROTATION_IDENTITY && desc.Rotation != DXGI_MODE_ROTATION_UNSPECIFIED {
                        return None;
                    }
                    let (dev, ctx) = device(Some(&adapter))?;
                    let dup = output.cast::<IDXGIOutput1>().ok()?.DuplicateOutput(&dev).ok()?;
                    let d = desc.DesktopCoordinates;
                    return Some(Duplication { dev, ctx, dup, monitor, origin: (d.left, d.top), size: (d.right - d.left, d.bottom - d.top) });
                }
            }
            None
        }
    }
}

/// A screen instant replay is already duplicating, handed on to the overlay's backdrop: a screen
/// duplicated twice in one process feeds only the first, so the game's area is copied into a
/// picture another device on the same card can open.
pub(crate) struct Tap {
    pub(crate) monitor: isize,
    state: Mutex<TapState>,
    fresh: Condvar,
}

#[derive(Default, Clone, Copy)]
pub(crate) struct TapState {
    /// The game window whose area is wanted; 0 while nothing wants one.
    pub(crate) page: isize,
    /// The shared picture: its handle (0 for none), size and the card it lives on.
    pub(crate) handle: isize,
    pub(crate) size: (u32, u32),
    pub(crate) card: i64,
    pub(crate) seq: u64,
}

static TAPS: Mutex<Vec<Arc<Tap>>> = Mutex::new(Vec::new());

impl Tap {
    pub(crate) fn find(monitor: HMONITOR) -> Option<Arc<Tap>> {
        TAPS.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|t| t.monitor == monitor.0 as isize).cloned()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, TapState> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(crate) fn want(&self, page: isize) {
        self.lock().page = page;
    }

    /// The state once a picture newer than `seen` is in, or after `ms` without one.
    pub(crate) fn wait(&self, seen: u64, ms: u32) -> TapState {
        let g = self.lock();
        let (g, _) = self.fresh.wait_timeout_while(g, Duration::from_millis(u64::from(ms)), |s| s.seq == seen).unwrap_or_else(|e| e.into_inner());
        *g
    }

    fn bump(&self, f: impl FnOnce(&mut TapState)) {
        let mut g = self.lock();
        f(&mut g);
        g.seq += 1;
        drop(g);
        self.fresh.notify_all();
    }
}

/// A duplicating loop's end of a [`Tap`].
struct Tapped {
    tap: Arc<Tap>,
    pic: Option<ID3D11Texture2D>,
}

impl Tapped {
    fn open(monitor: HMONITOR) -> Tapped {
        let tap = Arc::new(Tap { monitor: monitor.0 as isize, state: Mutex::new(TapState::default()), fresh: Condvar::new() });
        TAPS.lock().unwrap_or_else(|e| e.into_inner()).push(tap.clone());
        Tapped { tap, pic: None }
    }

    /// Copies the wanted game's area out of `frame`, if a backdrop wants it.
    fn feed(&mut self, d: &Duplication, frame: &ID3D11Texture2D) {
        let page = self.tap.lock().page;
        if page == 0 {
            self.pic = None;
            return;
        }
        let Some(b) = client(HWND(page as *mut _)).and_then(|c| crop(c, d.origin, d.size)) else { return };
        let size = (b.right - b.left, b.bottom - b.top);
        // SAFETY: the textures are made on, and copied with, the duplication's own device.
        unsafe {
            let made = self.pic.as_ref().map(|p| {
                let mut desc = D3D11_TEXTURE2D_DESC::default();
                p.GetDesc(&mut desc);
                (desc.Width, desc.Height)
            });
            if made != Some(size) {
                self.pic = None;
                let mut desc = D3D11_TEXTURE2D_DESC::default();
                frame.GetDesc(&mut desc);
                let want = D3D11_TEXTURE2D_DESC {
                    Width: size.0,
                    Height: size.1,
                    MipLevels: 1,
                    ArraySize: 1,
                    Format: desc.Format,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    Usage: D3D11_USAGE_DEFAULT,
                    BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
                    CPUAccessFlags: 0,
                    MiscFlags: D3D11_RESOURCE_MISC_SHARED.0 as u32,
                };
                let mut t = None;
                if d.dev.CreateTexture2D(&want, None, Some(&mut t)).is_err() {
                    return;
                }
                let Some(t) = t else { return };
                let Ok(handle) = t.cast::<IDXGIResource>().and_then(|r| r.GetSharedHandle()) else { return };
                let card = card_of(&d.dev).unwrap_or(0);
                self.tap.bump(|s| {
                    s.handle = handle.0 as isize;
                    s.size = size;
                    s.card = card;
                });
                self.pic = Some(t);
            }
            let Some(pic) = &self.pic else { return };
            d.ctx.CopySubresourceRegion(pic, 0, 0, 0, 0, frame, 0, Some(&b));
            d.ctx.Flush();
        }
        self.tap.bump(|_| {});
    }
}

impl Drop for Tapped {
    fn drop(&mut self) {
        TAPS.lock().unwrap_or_else(|e| e.into_inner()).retain(|t| !Arc::ptr_eq(t, &self.tap));
        self.tap.bump(|s| s.handle = 0);
    }
}

/// The card `dev` runs on, as its adapter's LUID.
fn card_of(dev: &ID3D11Device) -> Option<i64> {
    // SAFETY: reads of the device's adapter description.
    unsafe {
        let l = dev.cast::<IDXGIDevice>().ok()?.GetAdapter().ok()?.GetDesc().ok()?.AdapterLuid;
        Some((i64::from(l.HighPart) << 32) | i64::from(l.LowPart))
    }
}

/// A device on card `card` (from [`card_of`]).
pub(crate) fn device_on(card: i64) -> Option<(ID3D11Device, ID3D11DeviceContext)> {
    // SAFETY: DXGI enumeration; every interface is owned.
    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1().ok()?;
        for ai in 0.. {
            let adapter = factory.EnumAdapters1(ai).ok()?;
            let l = adapter.GetDesc1().ok()?.AdapterLuid;
            if (i64::from(l.HighPart) << 32) | i64::from(l.LowPart) == card {
                return device(Some(&adapter));
            }
        }
        None
    }
}

/// One picture of game window `page`'s client area as tight BGRA rows, with `overlay` kept out.
pub fn grab(page: isize, overlay: isize) -> Option<(Vec<u8>, usize, usize)> {
    let hwnd = HWND(page as *mut _);
    let area = client(hwnd)?;
    let _excluded = Excluded::new(overlay);
    // SAFETY: balanced below on this thread.
    let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
    let shot = duplicated(hwnd, area).or_else(|| gdi(area));
    if com {
        // SAFETY: balances the initialisation above.
        unsafe { CoUninitialize() };
    }
    shot
}

/// Through Desktop Duplication: a few fresh frames in, so the overlay's exclusion has landed.
fn duplicated(hwnd: HWND, area: RECT) -> Option<(Vec<u8>, usize, usize)> {
    // SAFETY: the duplication and its device are this function's; each frame is released before the next.
    unsafe {
        let d = Duplication::open(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST))?;
        let b = crop(area, d.origin, d.size)?;
        let mut read = Readback::default();
        let (mut copied, mut fresh, mut idle) = (false, 0, 0);
        let until = std::time::Instant::now() + Duration::from_millis(700);
        while std::time::Instant::now() < until && fresh < 3 && idle < 2 {
            let mut info = DXGI_OUTDUPL_FRAME_INFO::default();
            let mut res: Option<IDXGIResource> = None;
            match d.dup.AcquireNextFrame(120, &mut info, &mut res) {
                Ok(()) => {}
                Err(e) if e.code() == DXGI_ERROR_WAIT_TIMEOUT => {
                    idle += usize::from(copied);
                    continue;
                }
                Err(_) => return None,
            }
            if let Some(tex) = res.as_ref().and_then(|r| r.cast::<ID3D11Texture2D>().ok())
                && (info.LastPresentTime != 0 || !copied)
                && read.copy(&d.dev, &d.ctx, &tex, b)
            {
                copied = true;
                fresh += 1;
            }
            drop(res);
            let _ = d.dup.ReleaseFrame();
        }
        if !copied {
            return None;
        }
        read.read_into(&d.ctx, |n| vec![0; n])
    }
}

/// Through GDI, where duplication is busy or refused: slower, and blind to exclusive fullscreen.
fn gdi(area: RECT) -> Option<(Vec<u8>, usize, usize)> {
    use windows::Win32::Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CAPTUREBLT, CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC,
        ReleaseDC, SRCCOPY, SelectObject,
    };
    let (w, h) = (area.right - area.left, area.bottom - area.top);
    if w < 16 || h < 16 {
        return None;
    }
    // SAFETY: every GDI object made here is selected out and deleted before returning.
    unsafe {
        let screen = GetDC(None);
        let mem = CreateCompatibleDC(Some(screen));
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() },
            ..Default::default()
        };
        let mut bits: *mut std::ffi::c_void = std::ptr::null_mut();
        let out = match CreateDIBSection(Some(mem), &info, DIB_RGB_COLORS, &mut bits, None, 0) {
            Ok(bmp) if !bits.is_null() => {
                let old = SelectObject(mem, bmp.into());
                let ok = BitBlt(mem, 0, 0, w, h, Some(screen), area.left, area.top, SRCCOPY | CAPTUREBLT).is_ok();
                let px = ok.then(|| {
                    let mut v = std::slice::from_raw_parts(bits as *const u8, (w * h * 4) as usize).to_vec();
                    v.chunks_exact_mut(4).for_each(|p| p[3] = 255);
                    (v, w as usize, h as usize)
                });
                SelectObject(mem, old);
                let _ = DeleteObject(bmp.into());
                px
            }
            _ => None,
        };
        let _ = DeleteDC(mem);
        ReleaseDC(None, screen);
        out
    }
}

/// Whether the game, its overlay or a window the game owns is the one in front.
fn in_front(page: HWND, overlay: HWND) -> bool {
    // SAFETY: reads of window state.
    unsafe {
        let fg = GetForegroundWindow();
        !IsIconic(page).as_bool() && (fg == page || fg == overlay || GetAncestor(fg, GA_ROOTOWNER) == page)
    }
}

/// Screen duplication: pictures of the game's area, taken here until `stop`.
fn screen(page: isize, overlay: isize, replay: &Replay, stop: &AtomicBool) {
    let hwnd = HWND(page as *mut _);
    let mut dup: Option<Duplication> = None;
    let mut read = Readback::default();
    let mut gpu: Option<Gpu> = None;
    let mut tapped: Option<Tapped> = None;
    // SAFETY: the duplication and its device are this thread's; a frame is released before the next.
    unsafe {
        while !stop.load(Ordering::Acquire) && IsWindow(Some(hwnd)).as_bool() {
            let live = in_front(hwnd, HWND(overlay as *mut _));
            replay.set_live(live);
            let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            if dup.as_ref().is_none_or(|d| d.monitor != monitor) {
                dup = Duplication::open(monitor);
                read = Readback::default();
                gpu = dup.as_ref().and_then(|d| Gpu::new(&d.dev, &d.ctx));
                tapped = dup.as_ref().map(|_| Tapped::open(monitor));
                if dup.is_none() {
                    std::thread::park_timeout(Duration::from_millis(1000));
                    continue;
                }
            }
            let Some(d) = dup.as_mut() else { continue };
            let mut info = DXGI_OUTDUPL_FRAME_INFO::default();
            let mut res: Option<IDXGIResource> = None;
            match d.dup.AcquireNextFrame(100, &mut info, &mut res) {
                Ok(()) => {}
                Err(e) if e.code() == DXGI_ERROR_WAIT_TIMEOUT => continue,
                Err(_) => {
                    // Lost to a mode change, a secure desktop or a fullscreen switch: start over.
                    dup = None;
                    std::thread::park_timeout(Duration::from_millis(100));
                    continue;
                }
            }
            let tex = res.as_ref().and_then(|r| r.cast::<ID3D11Texture2D>().ok());
            if info.LastPresentTime != 0
                && let (Some(t), Some(tex)) = (tapped.as_mut(), &tex)
            {
                t.feed(d, tex);
            }
            let mut copied = false;
            if info.LastPresentTime != 0
                && live
                && replay.wants()
                && let Some(tex) = &tex
                && let Some(b) = client(hwnd).and_then(|c| crop(c, d.origin, d.size))
            {
                if let Some(g) = gpu.as_mut()
                    && !g.push(&d.dev, &d.ctx, tex, b, replay)
                {
                    log::info!("instant replay reads pictures out: no video processor or encoder on this card");
                    gpu = None;
                }
                if gpu.is_none() {
                    copied = read.copy(&d.dev, &d.ctx, tex, b);
                }
            }
            drop(tex);
            drop(res);
            let _ = d.dup.ReleaseFrame();
            if copied && let Some((bgra, w, h)) = read.read(&d.ctx, replay) {
                replay.push_bgra(bgra, w, h, w * 4);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_copy_box_is_the_game_area_clipped_to_the_picture() {
        let game = RECT { left: 110, top: 140, right: 910, bottom: 740 };
        let b = crop(game, (100, 100), (1000, 600)).unwrap();
        assert_eq!((b.left, b.top, b.right, b.bottom), (10, 40, 810, 600));
        assert!(crop(game, (2000, 0), (1920, 1080)).is_none(), "a game off this screen gives nothing");
    }
}
