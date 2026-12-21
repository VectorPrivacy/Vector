//! The program overlay's background blur on Windows, drawn entirely on the graphics card: the
//! game's area of the screen goes down a mip chain, through a two-pass Gaussian and into a
//! click-through layer kept just under the overlay. No picture is read out of the card.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::thread::Thread;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Direct3D::Fxc::{D3DCOMPILE_OPTIMIZATION_LEVEL3, D3DCompile};
use windows::Win32::Graphics::Direct3D::{D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST, ID3DBlob};
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::DirectComposition::{DCompositionCreateDevice, IDCompositionDevice, IDCompositionTarget, IDCompositionVisual};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_ALPHA_MODE_PREMULTIPLIED, DXGI_FORMAT, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_UNKNOWN, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Dxgi::{
    DXGI_ERROR_WAIT_TIMEOUT, DXGI_OUTDUPL_FRAME_INFO, DXGI_PRESENT, DXGI_SCALING_STRETCH, DXGI_SWAP_CHAIN_DESC1, DXGI_SWAP_CHAIN_FLAG, DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
    DXGI_USAGE_RENDER_TARGET_OUTPUT, IDXGIDevice, IDXGIFactory2, IDXGIResource, IDXGISwapChain1,
};
use windows::Win32::Graphics::Gdi::{HMONITOR, MONITOR_DEFAULTTONEAREST, MonitorFromWindow};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GW_HWNDNEXT, GetWindow, HTTRANSPARENT, LWA_ALPHA, MA_NOACTIVATE, MSG, PM_REMOVE, PeekMessageW, RegisterClassExW,
    SW_HIDE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW, SetLayeredWindowAttributes, SetWindowPos, ShowWindow, WM_MOUSEACTIVATE, WM_NCHITTEST, WNDCLASSEXW, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::{HSTRING, Interface, PCSTR, PCWSTR, w};

use crate::miniapp::capture_win::{self, Duplication, Excluded, Tap};

/// The fade in and out, as the page blur eases in the browser overlay.
const FADE_IN: f32 = 0.24;
const FADE_OUT: f32 = 0.14;
/// The pause between whole grabs where the screen can't be duplicated.
const GRAB_EVERY: Duration = Duration::from_millis(250);
/// How soon after a present the screen shows it.
const ECHO: Duration = Duration::from_millis(40);

/// A running blur for one overlay; dropping it fades nothing and takes the layer away at once.
pub struct Backdrop {
    px: Arc<AtomicU8>,
    stop: Arc<AtomicBool>,
    thread: Thread,
}

impl Backdrop {
    pub fn start(game: isize, overlay: isize, px: u8) -> Option<Backdrop> {
        let (level, stop) = (Arc::new(AtomicU8::new(px)), Arc::new(AtomicBool::new(false)));
        let (lv, st) = (level.clone(), stop.clone());
        let t = std::thread::Builder::new().name("vector-overlay-backdrop".into()).spawn(move || run(game, overlay, &lv, &st)).ok()?;
        Some(Backdrop { px: level, stop, thread: t.thread().clone() })
    }

    /// Blurs by `px` (0 fades the layer out).
    pub fn set(&self, px: u8) {
        self.px.store(px, Ordering::Relaxed);
        self.thread.unpark();
    }
}

impl Drop for Backdrop {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        self.thread.unpark();
    }
}

fn run(game: isize, overlay: isize, px: &AtomicU8, stop: &AtomicBool) {
    let Some(layer) = layer_window() else { return };
    // VECTOR_BACKDROP_SEEN leaves the layer in screenshots, to check its look.
    let seen = std::env::var_os("VECTOR_BACKDROP_SEEN").is_some();
    let _out = (Excluded::new(overlay), (!seen).then(|| Excluded::new(layer.0 as isize)));
    let page = HWND(game as *mut _);
    // SAFETY: a read of the overlay's DPI; 0 for a window already gone.
    let scale = unsafe { GetDpiForWindow(HWND(overlay as *mut _)) }.max(96) as f32 / 96.;
    let mut feed: Option<Feed> = None;
    let (mut shown, mut op, mut sigma) = (false, 0f32, 0f32);
    let mut placed: Option<(RECT, Instant)> = None;
    let mut tick = Instant::now();
    let mut echo: Option<Instant> = None;
    while !stop.load(Ordering::Acquire) {
        pump();
        let want = px.load(Ordering::Relaxed);
        let dt = tick.elapsed().as_secs_f32();
        tick = Instant::now();
        let was = op;
        op = if want > 0 { (op + dt / FADE_IN).min(1.) } else { (op - dt / FADE_OUT).max(0.) };
        if op == 0. && want == 0 {
            if shown {
                // SAFETY: this thread's own window.
                unsafe {
                    let _ = ShowWindow(layer, SW_HIDE);
                }
                shown = false;
                placed = None;
            }
            // Nothing duplicated while hidden: the screen is free for instant replay.
            feed = None;
            std::thread::park_timeout(Duration::from_millis(250));
            continue;
        }
        let Some(area) = capture_win::client(page) else {
            std::thread::park_timeout(Duration::from_millis(100));
            continue;
        };
        // SAFETY: a monitor lookup for a window handle.
        let monitor = unsafe { MonitorFromWindow(page, MONITOR_DEFAULTTONEAREST) };
        if feed.as_ref().is_none_or(|f| f.monitor != monitor) {
            feed = Feed::open(monitor, game, layer);
        }
        let Some(f) = feed.as_mut() else {
            std::thread::park_timeout(Duration::from_millis(1000));
            continue;
        };
        let fading = op != was || (want > 0) != (op == 1.);
        // Seen in screenshots, the layer would be blurred again in each new picture: keep the first.
        let mut fresh = if seen && f.glass.ready() { false } else { f.pull(page, overlay, area, if fading { 4 } else { 50 }) };
        // The screen changes with our own layer too, though captures leave it out: the first
        // picture after a present is that echo, and blurring it again would never settle.
        if fresh && echo.take().is_some_and(|t| t.elapsed() < ECHO) {
            fresh = false;
        }
        let now_sigma = if want > 0 { f32::from(want) * scale } else { sigma };
        let reblur = f.glass.has_mips() && (fresh || now_sigma != sigma);
        sigma = now_sigma;
        if reblur {
            f.glass.blur(sigma);
        }
        if shown && below(overlay) != layer.0 as isize {
            // SAFETY: this thread's window, slotted just below the overlay.
            let _ = unsafe { SetWindowPos(layer, Some(HWND(overlay as *mut _)), 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE) };
        }
        if !f.glass.ready() || !(reblur || op != was || !shown) {
            continue;
        }
        let size = ((area.right - area.left) as u32, (area.bottom - area.top) as u32);
        f.glass.present(op, size);
        echo = Some(Instant::now());
        if placed.is_none_or(|(r, at)| r != area || at.elapsed() > Duration::from_millis(500)) {
            // SAFETY: this thread's window, slotted just below the overlay.
            unsafe {
                let _ = SetWindowPos(
                    layer,
                    Some(HWND(overlay as *mut _)),
                    area.left,
                    area.top,
                    size.0 as i32,
                    size.1 as i32,
                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
            }
            placed = Some((area, Instant::now()));
            shown = true;
        }
    }
    drop(feed);
    // SAFETY: this thread's own window.
    unsafe {
        let _ = DestroyWindow(layer);
    }
}

/// The window next under `w`.
fn below(w: isize) -> isize {
    // SAFETY: a read of the window order.
    unsafe { GetWindow(HWND(w as *mut _), GW_HWNDNEXT) }.map_or(0, |h| h.0 as isize)
}

fn pump() {
    let mut msg = MSG::default();
    // SAFETY: this thread's own message queue.
    unsafe {
        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
            DispatchMessageW(&msg);
        }
    }
}

extern "system" fn layer_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        // SAFETY: the default handling for this window's other messages.
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}

/// The click-through layer the blur is shown in, made on (and owned by) the calling thread.
fn layer_window() -> Option<HWND> {
    // SAFETY: class registration and window creation with static strings; the window is destroyed by `run`.
    unsafe {
        let inst = GetModuleHandleW(None).ok()?;
        let class = HSTRING::from(super::zorder_win::BACKDROP_CLASS);
        let registered = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(layer_proc),
            hInstance: inst.into(),
            lpszClassName: PCWSTR(class.as_ptr()),
            ..Default::default()
        };
        // A second registration fails harmlessly: the class is the same.
        RegisterClassExW(&registered);
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_NOREDIRECTIONBITMAP,
            PCWSTR(class.as_ptr()),
            w!(""),
            WS_POPUP,
            0,
            0,
            1,
            1,
            None,
            None,
            Some(inst.into()),
            None,
        )
        .ok()?;
        let _ = SetLayeredWindowAttributes(hwnd, windows::Win32::Foundation::COLORREF(0), 255, LWA_ALPHA);
        Some(hwnd)
    }
}

/// Where the game's pictures come from, and the card they are blurred on.
struct Feed {
    monitor: HMONITOR,
    from: From,
    glass: Glass,
}

enum From {
    /// Instant replay's duplication, shared: the last picture seen and the opened copy.
    Tap { tap: Arc<Tap>, seen: u64, open: Option<(isize, ID3D11Texture2D)> },
    /// A duplication of our own.
    Own(Duplication),
    /// Whole grabs through the CPU, where neither can be had.
    Grab(Option<Instant>),
}

impl Feed {
    fn open(monitor: HMONITOR, game: isize, layer: HWND) -> Option<Feed> {
        let (from, dev, ctx) = if let Some(tap) = Tap::find(monitor) {
            tap.want(game);
            let s = tap.wait(0, 500);
            let (dev, ctx) = capture_win::device_on(s.card).or_else(|| capture_win::device(None))?;
            (From::Tap { tap, seen: 0, open: None }, dev, ctx)
        } else if let Some(d) = Duplication::open(monitor) {
            let (dev, ctx) = (d.dev.clone(), d.ctx.clone());
            (From::Own(d), dev, ctx)
        } else {
            let (dev, ctx) = capture_win::device(None)?;
            (From::Grab(None), dev, ctx)
        };
        let Some(glass) = Glass::new(dev, ctx, layer) else {
            log::warn!("overlay blur: no drawing on this card");
            return None;
        };
        log::info!("overlay blur reads {}", match from { From::Tap { .. } => "instant replay's screen", From::Own(_) => "the screen", From::Grab(_) => "whole grabs" });
        Some(Feed { monitor, from, glass })
    }

    /// Brings in the game's newest picture, waiting up to `wait_ms`; whether one came.
    fn pull(&mut self, page: HWND, overlay: isize, area: RECT, wait_ms: u32) -> bool {
        let g = &mut self.glass;
        match &mut self.from {
            From::Tap { tap, seen, open } => {
                let s = tap.wait(*seen, wait_ms);
                if s.seq == *seen || s.handle == 0 {
                    return false;
                }
                *seen = s.seq;
                if open.as_ref().is_none_or(|(h, _)| *h != s.handle) {
                    let mut t: Option<ID3D11Texture2D> = None;
                    // SAFETY: a handle the duplicating loop shared from a texture it keeps alive while published.
                    let opened = unsafe { g.dev.OpenSharedResource(windows::Win32::Foundation::HANDLE(s.handle as *mut _), &mut t) };
                    *open = opened.ok().and(t).map(|t| (s.handle, t));
                }
                let Some((_, pic)) = open else { return false };
                let b = D3D11_BOX { left: 0, top: 0, front: 0, right: s.size.0, bottom: s.size.1, back: 1 };
                g.take(pic, b)
            }
            From::Own(d) => {
                let mut info = DXGI_OUTDUPL_FRAME_INFO::default();
                let mut res: Option<IDXGIResource> = None;
                // SAFETY: the duplication is this feed's; the frame is released below.
                match unsafe { d.dup.AcquireNextFrame(wait_ms, &mut info, &mut res) } {
                    Ok(()) => {}
                    Err(e) if e.code() == DXGI_ERROR_WAIT_TIMEOUT => return false,
                    Err(_) => {
                        // Lost to a mode change or a secure desktop: start over on the next turn.
                        self.monitor = HMONITOR::default();
                        return false;
                    }
                }
                let tex = res.as_ref().and_then(|r| r.cast::<ID3D11Texture2D>().ok());
                let took = match (tex, capture_win::crop(area, d.origin, d.size)) {
                    (Some(tex), Some(b)) if info.LastPresentTime != 0 || !g.has_mips() => g.take(&tex, b),
                    _ => false,
                };
                drop(res);
                // SAFETY: releases the frame acquired above.
                let _ = unsafe { d.dup.ReleaseFrame() };
                took
            }
            From::Grab(last) => {
                if last.is_some_and(|l| l.elapsed() < GRAB_EVERY) {
                    std::thread::sleep(Duration::from_millis(u64::from(wait_ms)));
                    return false;
                }
                *last = Some(Instant::now());
                let Some((bgra, w, h)) = capture_win::grab(page.0 as isize, overlay) else { return false };
                g.upload(&bgra, w as u32, h as u32)
            }
        }
    }
}

impl Drop for Feed {
    fn drop(&mut self) {
        if let From::Tap { tap, .. } = &self.from {
            tap.want(0);
        }
    }
}

// i18n-exempt: HLSL
const SHADER: &str = r"
Texture2D src : register(t0);
SamplerState smp : register(s0);
cbuffer Params : register(b0) { float2 texel; float2 dir; float sigma; float lod; float radius; float opacity; };
struct V { float4 pos : SV_Position; float2 uv : TEXCOORD0; };
V vs(uint id : SV_VertexID) {
    V o;
    float2 uv = float2((id << 1) & 2, id & 2);
    o.uv = uv;
    o.pos = float4(uv * float2(2, -2) + float2(-1, 1), 0, 1);
    return o;
}
float4 blur(V i) : SV_Target {
    float3 acc = 0;
    float sum = 0;
    [loop] for (int k = -16; k <= 16; k++) {
        if (abs(k) > radius) continue;
        float w = exp(-(k * k) / (2 * sigma * sigma));
        acc += w * src.SampleLevel(smp, i.uv + dir * texel * k, lod).rgb;
        sum += w;
    }
    return float4(acc / sum, 1);
}
float4 show(V i) : SV_Target {
    return float4(src.SampleLevel(smp, i.uv, 0).rgb * opacity, opacity);
}
";

/// `Pass` in [`SHADER`].
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Pass {
    texel: [f32; 2],
    dir: [f32; 2],
    sigma: f32,
    lod: f32,
    radius: f32,
    opacity: f32,
}

struct Target {
    _tex: ID3D11Texture2D,
    rtv: ID3D11RenderTargetView,
    srv: ID3D11ShaderResourceView,
    size: (u32, u32),
}

/// The blur itself: shaders, the mip chain the game's picture lands in, two passes and the
/// layer's swap chain.
struct Glass {
    dev: ID3D11Device,
    ctx: ID3D11DeviceContext,
    swap: IDXGISwapChain1,
    swap_size: (u32, u32),
    _comp: (IDCompositionDevice, IDCompositionTarget, IDCompositionVisual),
    vs: ID3D11VertexShader,
    blur_ps: ID3D11PixelShader,
    show_ps: ID3D11PixelShader,
    pass: ID3D11Buffer,
    sampler: ID3D11SamplerState,
    /// The game's picture and its mip chain: texture, view, size, levels.
    mips: Option<(ID3D11Texture2D, ID3D11ShaderResourceView, (u32, u32), u32)>,
    across: Option<Target>,
    done: Option<Target>,
}

fn compile(entry: PCSTR, target: PCSTR) -> Option<ID3DBlob> {
    let (mut code, mut errors) = (None, None);
    // SAFETY: the source is a static string; the blobs are owned.
    if let Err(e) = unsafe { D3DCompile(SHADER.as_ptr().cast(), SHADER.len(), None, None, None, entry, target, D3DCOMPILE_OPTIMIZATION_LEVEL3, 0, &mut code, Some(&mut errors)) } {
        let said = errors.as_ref().map(|b| String::from_utf8_lossy(bytes(b)).into_owned()).unwrap_or_default();
        log::warn!("overlay blur shader: {e} {said}");
        return None;
    }
    code
}

fn bytes(b: &ID3DBlob) -> &[u8] {
    // SAFETY: the blob's own buffer, alive as long as the blob.
    unsafe { std::slice::from_raw_parts(b.GetBufferPointer().cast(), b.GetBufferSize()) }
}

impl Glass {
    fn new(dev: ID3D11Device, ctx: ID3D11DeviceContext, layer: HWND) -> Option<Glass> {
        // SAFETY: object creation on `dev`; every output is an owned interface.
        unsafe {
            let (vsb, blb, shb) = (compile(windows::core::s!("vs"), windows::core::s!("vs_4_0"))?, compile(windows::core::s!("blur"), windows::core::s!("ps_4_0"))?, compile(windows::core::s!("show"), windows::core::s!("ps_4_0"))?);
            let (mut vs, mut blur_ps, mut show_ps) = (None, None, None);
            dev.CreateVertexShader(bytes(&vsb), None, Some(&mut vs)).ok()?;
            dev.CreatePixelShader(bytes(&blb), None, Some(&mut blur_ps)).ok()?;
            dev.CreatePixelShader(bytes(&shb), None, Some(&mut show_ps)).ok()?;
            let mut pass = None;
            let desc = D3D11_BUFFER_DESC {
                ByteWidth: size_of::<Pass>() as u32,
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
                ..Default::default()
            };
            dev.CreateBuffer(&desc, None, Some(&mut pass)).ok()?;
            let mut sampler = None;
            let sd = D3D11_SAMPLER_DESC {
                Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR,
                AddressU: D3D11_TEXTURE_ADDRESS_CLAMP,
                AddressV: D3D11_TEXTURE_ADDRESS_CLAMP,
                AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
                MaxLOD: f32::MAX,
                ..Default::default()
            };
            dev.CreateSamplerState(&sd, Some(&mut sampler)).ok()?;
            let dxgi: IDXGIDevice = dev.cast().ok()?;
            let factory: IDXGIFactory2 = dxgi.GetAdapter().ok()?.GetParent().ok()?;
            let sc = DXGI_SWAP_CHAIN_DESC1 {
                Width: 16,
                Height: 16,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                BufferCount: 2,
                Scaling: DXGI_SCALING_STRETCH,
                SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
                AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
                ..Default::default()
            };
            let swap = factory.CreateSwapChainForComposition(&dev, &sc, None).ok()?;
            let comp: IDCompositionDevice = DCompositionCreateDevice(&dxgi).ok()?;
            let target = comp.CreateTargetForHwnd(layer, true).ok()?;
            let visual = comp.CreateVisual().ok()?;
            visual.SetContent(&swap).ok()?;
            target.SetRoot(&visual).ok()?;
            comp.Commit().ok()?;
            Some(Glass {
                dev,
                ctx,
                swap,
                swap_size: (16, 16),
                _comp: (comp, target, visual),
                vs: vs?,
                blur_ps: blur_ps?,
                show_ps: show_ps?,
                pass: pass?,
                sampler: sampler?,
                mips: None,
                across: None,
                done: None,
            })
        }
    }

    fn has_mips(&self) -> bool {
        self.mips.is_some()
    }

    fn ready(&self) -> bool {
        self.done.is_some()
    }

    /// The mip chain, remade for a picture of `size` in `format`.
    fn mips_for(&mut self, size: (u32, u32), format: DXGI_FORMAT) -> Option<&(ID3D11Texture2D, ID3D11ShaderResourceView, (u32, u32), u32)> {
        if self.mips.as_ref().is_none_or(|m| m.2 != size) {
            self.mips = None;
            let levels = 32 - size.0.min(size.1).max(1).leading_zeros();
            let want = D3D11_TEXTURE2D_DESC {
                Width: size.0,
                Height: size.1,
                MipLevels: levels,
                ArraySize: 1,
                Format: format,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32,
                CPUAccessFlags: 0,
                MiscFlags: D3D11_RESOURCE_MISC_GENERATE_MIPS.0 as u32,
            };
            // SAFETY: texture and view creation on this glass's device.
            unsafe {
                let mut t = None;
                self.dev.CreateTexture2D(&want, None, Some(&mut t)).ok()?;
                let t = t?;
                let mut v = None;
                self.dev.CreateShaderResourceView(&t, None, Some(&mut v)).ok()?;
                self.mips = Some((t, v?, size, levels));
            }
        }
        self.mips.as_ref()
    }

    /// Copies box `b` of `src` (a picture on this card) in as the game's newest picture.
    fn take(&mut self, src: &ID3D11Texture2D, b: D3D11_BOX) -> bool {
        let mut desc = D3D11_TEXTURE2D_DESC::default();
        // SAFETY: a read of the source's description.
        unsafe { src.GetDesc(&mut desc) };
        let ctx = self.ctx.clone();
        let Some((t, v, ..)) = self.mips_for((b.right - b.left, b.bottom - b.top), desc.Format) else { return false };
        // SAFETY: both textures live on this device; the box lies inside `src`.
        unsafe {
            ctx.CopySubresourceRegion(t, 0, 0, 0, 0, src, 0, Some(&b));
            ctx.GenerateMips(v);
        }
        true
    }

    /// Takes tight BGRA rows of `w` by `h` as the game's newest picture.
    fn upload(&mut self, bgra: &[u8], w: u32, h: u32) -> bool {
        let ctx = self.ctx.clone();
        let Some((t, v, ..)) = self.mips_for((w, h), DXGI_FORMAT_B8G8R8A8_UNORM) else { return false };
        // SAFETY: `bgra` holds `h` rows of `w * 4` bytes, the top level's exact size.
        unsafe {
            ctx.UpdateSubresource(t, 0, None, bgra.as_ptr().cast(), w * 4, 0);
            ctx.GenerateMips(v);
        }
        true
    }

    fn target(dev: &ID3D11Device, slot: &mut Option<Target>, size: (u32, u32)) -> Option<()> {
        if slot.as_ref().is_some_and(|t| t.size == size) {
            return Some(());
        }
        *slot = None;
        let want = D3D11_TEXTURE2D_DESC {
            Width: size.0,
            Height: size.1,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32,
            CPUAccessFlags: 0,
            MiscFlags: 0,
        };
        // SAFETY: creation on `dev`; every output is owned.
        unsafe {
            let mut tex = None;
            dev.CreateTexture2D(&want, None, Some(&mut tex)).ok()?;
            let tex = tex?;
            let (mut rtv, mut srv) = (None, None);
            dev.CreateRenderTargetView(&tex, None, Some(&mut rtv)).ok()?;
            dev.CreateShaderResourceView(&tex, None, Some(&mut srv)).ok()?;
            *slot = Some(Target { _tex: tex, rtv: rtv?, srv: srv?, size });
        }
        Some(())
    }

    /// One full-screen triangle from `src` into `rtv` with `pass`.
    fn draw(&self, rtv: &ID3D11RenderTargetView, size: (u32, u32), src: &ID3D11ShaderResourceView, ps: &ID3D11PixelShader, pass: Pass) {
        // SAFETY: every object belongs to this device; the views are unbound before returning.
        unsafe {
            let c = &self.ctx;
            c.UpdateSubresource(&self.pass, 0, None, (&raw const pass).cast(), 0, 0);
            c.OMSetRenderTargets(Some(&[Some(rtv.clone())]), None);
            c.RSSetViewports(Some(&[D3D11_VIEWPORT { Width: size.0 as f32, Height: size.1 as f32, MaxDepth: 1., ..Default::default() }]));
            c.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            c.IASetInputLayout(None);
            c.VSSetShader(&self.vs, None);
            c.PSSetShader(ps, None);
            c.PSSetConstantBuffers(0, Some(&[Some(self.pass.clone())]));
            c.PSSetSamplers(0, Some(&[Some(self.sampler.clone())]));
            c.PSSetShaderResources(0, Some(&[Some(src.clone())]));
            c.OMSetBlendState(None, None, u32::MAX);
            c.Draw(3, 0);
            c.PSSetShaderResources(0, Some(&[None]));
            c.OMSetRenderTargets(None, None);
        }
    }

    /// Blurs the game's newest picture by `sigma` device pixels.
    fn blur(&mut self, sigma: f32) {
        let Some((_, mips, size, levels)) = self.mips.clone() else { return };
        // The chain shrinks the picture until about three texels of blur are left to do here.
        let level = ((sigma / 3.).max(1.).log2().floor() as u32).min(levels - 1);
        let small = ((size.0 >> level).max(1), (size.1 >> level).max(1));
        let left = (sigma / (1u32 << level) as f32).max(0.5);
        let dev = self.dev.clone();
        if Self::target(&dev, &mut self.across, small).is_none() || Self::target(&dev, &mut self.done, small).is_none() {
            self.done = None;
            return;
        }
        let (Some(a), Some(d)) = (self.across.as_ref(), self.done.as_ref()) else { return };
        let texel = [1. / small.0 as f32, 1. / small.1 as f32];
        let pass = Pass { texel, dir: [1., 0.], sigma: left, lod: level as f32, radius: (left * 3.).ceil().min(16.), opacity: 1. };
        self.draw(&a.rtv, small, &mips, &self.blur_ps, pass);
        self.draw(&d.rtv, small, &a.srv, &self.blur_ps, Pass { dir: [0., 1.], lod: 0., ..pass });
    }

    /// Shows the blurred picture across the layer's `size` at `opacity`.
    fn present(&mut self, opacity: f32, size: (u32, u32)) {
        let size = (size.0.max(1), size.1.max(1));
        // SAFETY: the swap chain's buffers are only referenced inside this call.
        unsafe {
            if self.swap_size != size {
                if self.swap.ResizeBuffers(2, size.0, size.1, DXGI_FORMAT_UNKNOWN, DXGI_SWAP_CHAIN_FLAG(0)).is_err() {
                    return;
                }
                self.swap_size = size;
            }
            let Ok(back) = self.swap.GetBuffer::<ID3D11Texture2D>(0) else { return };
            let mut rtv = None;
            if self.dev.CreateRenderTargetView(&back, None, Some(&mut rtv)).is_err() {
                return;
            }
            let (Some(rtv), Some(done)) = (rtv, self.done.as_ref()) else { return };
            self.draw(&rtv, size, &done.srv, &self.show_ps, Pass { opacity, ..Default::default() });
            drop(rtv);
            drop(back);
            let _ = self.swap.Present(1, DXGI_PRESENT(0));
        }
    }
}
