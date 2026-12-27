//! One window's own picture on Windows, on the graphics card: not the screen, so nothing over
//! the window is in it and nothing Vector draws can black it out.
//!
//! Windows 11 captures a window as it is. Windows 10 would draw a yellow border round it, so
//! there DWM's live thumbnail of the window is captured instead, as a visual shown nowhere.
//! Only a window in exclusive fullscreen, which DWM doesn't draw, is taken from its screen.
//! None of these loads anything into the window's process or opens it.

use std::cell::Cell;
use std::ffi::c_void;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use windows::Foundation::Metadata::ApiInformation;
use windows::Foundation::TypedEventHandler;
use windows::Graphics::Capture::{
    Direct3D11CaptureFrame, Direct3D11CaptureFramePool, GraphicsCaptureAccess, GraphicsCaptureAccessKind, GraphicsCaptureItem, GraphicsCaptureSession,
};
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Graphics::SizeInt32;
use windows::UI::Composition::{Compositor, Visual};
use windows::Win32::Foundation::{E_NOTIMPL, HWND, POINT, RECT, TRUE};
use windows::Win32::Graphics::Direct3D11::{D3D11_BOX, ID3D11Device, ID3D11Texture2D};
use windows::Win32::Graphics::DirectComposition::IDCompositionDesktopDevice;
use windows::Win32::Graphics::Dwm::{
    DWM_THUMBNAIL_PROPERTIES, DWM_TNP_OPACITY, DWM_TNP_RECTDESTINATION, DWM_TNP_SOURCECLIENTAREAONLY, DWM_TNP_VISIBLE, DWMWA_CLOAK, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute,
    DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_MODE_ROTATION_IDENTITY, DXGI_MODE_ROTATION_UNSPECIFIED};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_ERROR_WAIT_TIMEOUT, DXGI_OUTDUPL_FRAME_INFO, DXGI_OUTPUT_DESC, IDXGIAdapter, IDXGIDevice, IDXGIFactory1, IDXGIOutput, IDXGIOutput1,
    IDXGIOutputDuplication,
};
use windows::Win32::Graphics::Gdi::{ClientToScreen, GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW};
use windows::Win32::System::WinRT::Direct3D11::{CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess};
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;
use windows::Win32::System::WinRT::IActivationFactory;
use windows::Win32::UI::Shell::{QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, DispatchMessageW, GetClientRect, GetForegroundWindow, HWND_BOTTOM, MSG, PM_REMOVE, PeekMessageW, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW,
    SetWindowPos, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP,
};
use windows::core::{Error, GUID, HRESULT, HSTRING, IInspectable, IUnknown, Interface, PCSTR, Result, w};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Road {
    /// The window itself, through Windows.Graphics.Capture.
    Window,
    /// DWM's thumbnail of its client area.
    Thumbnail,
    /// Its part of the screen, through Desktop Duplication.
    Screen,
}

/// A window's pictures as they come. It belongs to the thread that opened it, inside [`with_com`],
/// which must call [`View::next`] or [`pump`] now and then: on Windows 10 it owns a window.
pub struct View {
    page: HWND,
    source: Source,
    last: Cell<Instant>,
    /// When the window was last looked at for having taken the screen, or given it back.
    looked: Cell<Instant>,
}

enum Source {
    Capture(Capture),
    Screen(Screen),
}

/// One picture. The next is drawn only once this is dropped.
pub struct Picture {
    held: Held,
    pub tex: ID3D11Texture2D,
    /// The window's client area within `tex`.
    pub area: D3D11_BOX,
}

enum Held {
    Frame(Direct3D11CaptureFrame),
    Screen(IDXGIOutputDuplication),
}

impl Drop for Picture {
    fn drop(&mut self) {
        let _ = match &self.held {
            Held::Frame(f) => f.Close(),
            // SAFETY: gives back the frame this picture was made of.
            Held::Screen(d) => unsafe { d.ReleaseFrame() },
        };
    }
}

impl View {
    /// `page`'s pictures on `dev`'s card, which should be [`card_of`]'s.
    pub fn open(page: HWND, dev: &ID3D11Device) -> Result<View> {
        if !client(page).is_some_and(|r| shows(&r)) {
            return Err(E_NOTIMPL.into());
        }
        let road = match std::env::var("VECTOR_REPLAY_SOURCE").as_deref() {
            Ok("window") => Road::Window,
            Ok("thumbnail") => Road::Thumbnail,
            Ok("screen") => Road::Screen,
            _ if owns_screen(page) => Road::Screen,
            _ if borderless() => Road::Window,
            _ => Road::Thumbnail,
        };
        // A bordered picture is still the right picture, where the thumbnail can't be had.
        Self::by(road, page, dev).or_else(|e| if road == Road::Thumbnail { Self::by(Road::Window, page, dev) } else { Err(e) })
    }

    pub fn by(road: Road, page: HWND, dev: &ID3D11Device) -> Result<View> {
        let source = match road {
            Road::Screen => Source::Screen(Screen::open(page, dev)?),
            _ => Source::Capture(Capture::open(page, dev, road == Road::Thumbnail)?),
        };
        Ok(View { page, source, last: Cell::new(Instant::now()), looked: Cell::new(Instant::now()) })
    }

    pub fn road(&self) -> Road {
        match &self.source {
            Source::Capture(c) if c.thumbnail.is_some() => Road::Thumbnail,
            Source::Capture(_) => Road::Window,
            Source::Screen(_) => Road::Screen,
        }
    }

    /// Whether it should be opened anew: a thumbnail is made for one size of its window, a window
    /// that took the whole screen for itself is seen only there, and a view long without a
    /// picture may have lost its source rather than have a still one.
    pub fn spent(&self) -> bool {
        if self.last.get().elapsed() > QUIET {
            return true;
        }
        if self.looked.get().elapsed() > LOOK {
            self.looked.set(Instant::now());
            if owns_screen(self.page) != (self.road() == Road::Screen) {
                return true;
            }
        }
        match &self.source {
            Source::Capture(c) => c.thumbnail.as_ref().is_some_and(|t| client(self.page).is_some_and(|r| shows(&r) && (r.right - r.left, r.bottom - r.top) != (t.size.Width, t.size.Height))),
            Source::Screen(s) => s.lost.get(),
        }
    }

    /// Drops the picture held since the last was taken: after a pause it shows a moment long gone.
    pub fn forget(&self) {
        if let Source::Capture(c) = &self.source
            && let Ok(f) = c.pool.TryGetNextFrame()
        {
            let _ = f.Close();
        }
    }

    /// The window's next picture, waiting up to `wait` for one.
    pub fn next(&self, wait: Duration) -> Option<Picture> {
        pump();
        let p = match &self.source {
            Source::Capture(c) => c.next(self.page, wait),
            Source::Screen(s) => s.next(self.page, wait),
        }?;
        self.last.set(Instant::now());
        Some(p)
    }
}

/// A window, or a thumbnail of it, through Windows.Graphics.Capture.
struct Capture {
    pool: Direct3D11CaptureFramePool,
    session: GraphicsCaptureSession,
    token: i64,
    rt: IDirect3DDevice,
    size: Cell<SizeInt32>,
    came: Arc<(Mutex<u64>, Condvar)>,
    thumbnail: Option<Thumbnail>,
}

impl Capture {
    fn open(page: HWND, dev: &ID3D11Device, by_thumbnail: bool) -> Result<Capture> {
        // SAFETY: WinRT wrappers over this device and a window handle.
        unsafe {
            let rt: IDirect3DDevice = CreateDirect3D11DeviceFromDXGIDevice(&dev.cast::<IDXGIDevice>()?)?.cast()?;
            let thumbnail = by_thumbnail.then(|| Thumbnail::new(page, dev)).transpose()?;
            let item = match &thumbnail {
                Some(t) => GraphicsCaptureItem::CreateFromVisual(&t.root)?,
                None => windows::core::factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?.CreateForWindow(page)?,
            };
            let size = match &thumbnail {
                Some(t) => t.size,
                None => item.Size()?,
            };
            // One picture held: DWM copies the window as often as pictures are taken, not at its refresh rate.
            let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&rt, DirectXPixelFormat::B8G8R8A8UIntNormalized, 1, size)?;
            let session = pool.CreateCaptureSession(&item)?;
            if !by_thumbnail && borderless() {
                // Asks nothing of an unpackaged app; without it the border can't be turned off.
                if let Ok(op) = GraphicsCaptureAccess::RequestAccessAsync(GraphicsCaptureAccessKind::Borderless) {
                    let _ = op.join();
                }
                let _ = session.SetIsBorderRequired(false);
            }
            let _ = session.SetIsCursorCaptureEnabled(false);
            let came = Arc::new((Mutex::new(0u64), Condvar::new()));
            let tell = came.clone();
            let token = pool.FrameArrived(&TypedEventHandler::<Direct3D11CaptureFramePool, IInspectable>::new(move |_, _| {
                *tell.0.lock().unwrap_or_else(|e| e.into_inner()) += 1;
                tell.1.notify_all();
                Ok(())
            }))?;
            let c = Capture { pool, session, token, rt, size: Cell::new(size), came, thumbnail };
            c.session.StartCapture()?;
            Ok(c)
        }
    }

    fn next(&self, page: HWND, wait: Duration) -> Option<Picture> {
        let had = *self.came.0.lock().unwrap_or_else(|e| e.into_inner());
        self.take(page).or_else(|| {
            let g = self.came.0.lock().unwrap_or_else(|e| e.into_inner());
            drop(self.came.1.wait_timeout_while(g, wait, |n| *n == had));
            self.take(page)
        })
    }

    fn take(&self, page: HWND) -> Option<Picture> {
        let frame = self.pool.TryGetNextFrame().ok()?;
        let content = frame.ContentSize().ok()?;
        if content != self.size.get() {
            let _ = frame.Close();
            self.size.set(content);
            let _ = self.pool.Recreate(&self.rt, DirectXPixelFormat::B8G8R8A8UIntNormalized, 1, content);
            return None;
        }
        // SAFETY: the surface's own texture, alive as long as the frame.
        let tex: ID3D11Texture2D = unsafe { frame.Surface().ok()?.cast::<IDirect3DDxgiInterfaceAccess>().ok()?.GetInterface().ok()? };
        let area = match &self.thumbnail {
            Some(_) => Some(D3D11_BOX { left: 0, top: 0, front: 0, right: content.Width as u32, bottom: content.Height as u32, back: 1 }),
            None => {
                let mut b = RECT::default();
                // SAFETY: a read of the window's bounds into a RECT of the size passed.
                unsafe { DwmGetWindowAttribute(page, DWMWA_EXTENDED_FRAME_BOUNDS, (&raw mut b).cast(), size_of::<RECT>() as u32) }.ok()?;
                client(page).and_then(|c| crop(c, (b.left, b.top), (content.Width, content.Height)))
            }
        };
        let Some(area) = area else {
            let _ = frame.Close();
            return None;
        };
        Some(Picture { held: Held::Frame(frame), tex, area })
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        let _ = self.pool.RemoveFrameArrived(self.token);
        let _ = self.session.Close();
        let _ = self.pool.Close();
    }
}

/// The whole screen a window is on. One process duplicates a screen once: a second open fails.
struct Screen {
    dup: IDXGIOutputDuplication,
    origin: (i32, i32),
    size: (i32, i32),
    lost: Cell<bool>,
}

impl Screen {
    fn open(page: HWND, dev: &ID3D11Device) -> Result<Screen> {
        // SAFETY: DXGI enumeration; every interface is owned.
        unsafe {
            let (output, desc) = output_of(page, &dev.cast::<IDXGIDevice>()?.GetAdapter()?).ok_or(Error::from(E_NOTIMPL))?;
            if desc.Rotation != DXGI_MODE_ROTATION_IDENTITY && desc.Rotation != DXGI_MODE_ROTATION_UNSPECIFIED {
                return Err(E_NOTIMPL.into());
            }
            let dup = output.cast::<IDXGIOutput1>()?.DuplicateOutput(dev)?;
            let d = desc.DesktopCoordinates;
            Ok(Screen { dup, origin: (d.left, d.top), size: (d.right - d.left, d.bottom - d.top), lost: Cell::new(false) })
        }
    }

    fn next(&self, page: HWND, wait: Duration) -> Option<Picture> {
        let until = Instant::now() + wait;
        loop {
            let (mut info, mut res) = (DXGI_OUTDUPL_FRAME_INFO::default(), None);
            let left = until.saturating_duration_since(Instant::now());
            // SAFETY: the frame is given back below, or by the picture made of it.
            if let Err(e) = unsafe { self.dup.AcquireNextFrame(left.as_millis() as u32, &mut info, &mut res) } {
                // Anything but a quiet screen is a mode change or a secure desktop: it won't come back.
                self.lost.set(e.code() != DXGI_ERROR_WAIT_TIMEOUT);
                return None;
            }
            // SAFETY: a read of which window is in front.
            if unsafe { GetForegroundWindow() } != page {
                // The screen is no longer the window's alone.
                self.lost.set(true);
            }
            // Without a present, only the pointer moved.
            if !self.lost.get()
                && info.LastPresentTime != 0
                && let Some(tex) = res.and_then(|r| r.cast::<ID3D11Texture2D>().ok())
                && let Some(area) = client(page).and_then(|c| crop(c, self.origin, self.size))
            {
                return Some(Picture { held: Held::Screen(self.dup.clone()), tex, area });
            }
            // SAFETY: gives back the frame acquired above.
            let _ = unsafe { self.dup.ReleaseFrame() };
            if left.is_zero() || self.lost.get() {
                return None;
            }
        }
    }
}

/// The output of `adapter` that window `page` is on.
fn output_of(page: HWND, adapter: &IDXGIAdapter) -> Option<(IDXGIOutput, DXGI_OUTPUT_DESC)> {
    // SAFETY: a monitor lookup and DXGI enumeration; every interface is owned.
    unsafe {
        let monitor = MonitorFromWindow(page, MONITOR_DEFAULTTONEAREST);
        (0..).map_while(|i| adapter.EnumOutputs(i).ok()).find_map(|o| o.GetDesc().ok().filter(|d| d.Monitor == monitor).map(|d| (o, d)))
    }
}

/// The graphics card driving the screen `page` is on.
pub fn card_of(page: HWND) -> Option<IDXGIAdapter> {
    // SAFETY: DXGI enumeration; every interface is owned.
    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1().ok()?;
        (0..).map_while(|i| factory.EnumAdapters(i).ok()).find(|a| output_of(page, a).is_some())
    }
}

/// Whether `page` has its screen to itself, past DWM: no picture of the window alone exists then,
/// and nothing else shows on that screen.
pub fn owns_screen(page: HWND) -> bool {
    // SAFETY: reads of window, screen and shell state.
    unsafe {
        let mut m = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        GetForegroundWindow() == page
            && SHQueryUserNotificationState().is_ok_and(|s| s == QUNS_RUNNING_D3D_FULL_SCREEN)
            && GetMonitorInfoW(MonitorFromWindow(page, MONITOR_DEFAULTTONEAREST), &mut m).as_bool()
            && client(page) == Some(m.rcMonitor)
    }
}

const SMALLEST: i32 = 16;
/// How long a view may give nothing before it is opened anew.
const QUIET: Duration = Duration::from_secs(5);
/// How often a window is looked at for taking the screen for itself.
const LOOK: Duration = Duration::from_millis(200);

/// Whether a client area holds a picture: a minimised window's holds none.
fn shows(r: &RECT) -> bool {
    r.right - r.left >= SMALLEST && r.bottom - r.top >= SMALLEST
}

/// DWM's live picture of a window's client area, in a visual tree shown nowhere.
struct Thumbnail {
    root: Visual,
    compositor: Compositor,
    _device: IDCompositionDesktopDevice,
    host: HWND,
    size: SizeInt32,
}

/// `DwmpCreateSharedThumbnailVisual`, exported from dwmapi by ordinal only: to, of, flags,
/// properties, composition device, visual out, thumbnail out.
type SharedVisual = unsafe extern "system" fn(HWND, HWND, u32, *const DWM_THUMBNAIL_PROPERTIES, *mut c_void, *mut *mut c_void, *mut isize) -> HRESULT;
const SHARED_VISUAL: usize = 147;

/// `IInteropCompositorFactoryPartner::CreateInteropCompositor`, first after IInspectable's six:
/// a compositor whose visuals DWM's can sit among. This, rendering device, callback, id, out.
type MakeCompositor = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void, *const GUID, *mut *mut c_void) -> HRESULT;
const COMPOSITOR_PARTNER: GUID = GUID::from_u128(0x22118adf_23f1_4801_bcfa_66cbf48cc51b);

impl Thumbnail {
    fn new(page: HWND, dev: &ID3D11Device) -> Result<Thumbnail> {
        // The two private calls below are known to have this shape on Windows 10 2004 to 22H2.
        if !ApiInformation::IsApiContractPresentByMajor(&HSTRING::from("Windows.Foundation.UniversalApiContract"), 10)? || borderless() {
            return Err(E_NOTIMPL.into());
        }
        let r = client(page).filter(shows).ok_or(Error::from(E_NOTIMPL))?;
        let size = SizeInt32 { Width: r.right - r.left, Height: r.bottom - r.top };
        // SAFETY: both private calls are typed as above and only made on the builds checked for;
        // every pointer they give back is owned by the wrapper made from it.
        unsafe {
            let shared: SharedVisual =
                std::mem::transmute(GetProcAddress(LoadLibraryW(w!("dwmapi.dll"))?, PCSTR(SHARED_VISUAL as *const u8)).ok_or(Error::from(E_NOTIMPL))?);
            let factory: IActivationFactory = windows::core::factory::<Compositor, IActivationFactory>()?;
            let mut partner = std::ptr::null_mut();
            factory.query(&COMPOSITOR_PARTNER, &mut partner).ok()?;
            let partner = IUnknown::from_raw(partner);
            let make: MakeCompositor = std::mem::transmute(*(*(partner.as_raw() as *const *const usize)).add(6));
            let dxgi: IDXGIDevice = dev.cast()?;
            let mut c = std::ptr::null_mut();
            make(partner.as_raw(), dxgi.as_raw(), std::ptr::null_mut(), &Compositor::IID, &mut c).ok()?;
            let compositor = Compositor::from_raw(c);
            let device: IDCompositionDesktopDevice = compositor.cast()?;
            let host = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, w!("Static"), w!(""), WS_POPUP, 0, 0, 1, 1, None, None, Some(GetModuleHandleW(None)?.into()), None)?; // i18n-exempt: a system window class
            let made = || {
                // DWM draws a thumbnail only for a window it shows: this one is up, but cloaked.
                let cloak = TRUE;
                DwmSetWindowAttribute(host, DWMWA_CLOAK, (&raw const cloak).cast(), size_of_val(&cloak) as u32)?;
                SetWindowPos(host, Some(HWND_BOTTOM), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW)?;
                let props = DWM_THUMBNAIL_PROPERTIES {
                    dwFlags: DWM_TNP_VISIBLE | DWM_TNP_OPACITY | DWM_TNP_RECTDESTINATION | DWM_TNP_SOURCECLIENTAREAONLY,
                    rcDestination: RECT { left: 0, top: 0, right: size.Width, bottom: size.Height },
                    rcSource: RECT::default(),
                    opacity: 255,
                    fVisible: true.into(),
                    fSourceClientAreaOnly: true.into(),
                };
                let (mut v, mut id) = (std::ptr::null_mut(), 0isize);
                shared(host, page, 2, &props, device.as_raw(), &mut v, &mut id).ok()?;
                if v.is_null() {
                    return Err(Error::from(E_NOTIMPL));
                }
                let picture: Visual = IUnknown::from_raw(v).cast()?;
                let root = compositor.CreateContainerVisual()?;
                let mut wh = root.Size()?;
                (wh.X, wh.Y) = (size.Width as f32, size.Height as f32);
                root.SetSize(wh)?;
                picture.SetSize(wh)?;
                root.Children()?.InsertAtTop(&picture)?;
                device.Commit()?;
                root.cast::<Visual>()
            };
            match made() {
                Ok(root) => Ok(Thumbnail { root, compositor, _device: device, host, size }),
                Err(e) => {
                    let _ = compositor.Close();
                    let _ = DestroyWindow(host);
                    Err(e)
                }
            }
        }
    }
}

impl Drop for Thumbnail {
    fn drop(&mut self) {
        let _ = self.compositor.Close();
        // SAFETY: a window this thread made.
        let _ = unsafe { DestroyWindow(self.host) };
    }
}

/// Runs `f` with COM up on this thread, which must not be the UI's. Views live and die within it.
pub fn with_com<T>(f: impl FnOnce() -> T) -> T {
    // SAFETY: balanced below on this thread.
    let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
    let out = f();
    if com {
        // SAFETY: pairs the initialisation above.
        unsafe { CoUninitialize() };
    }
    out
}

/// This thread's own window messages.
pub fn pump() {
    let mut msg = MSG::default();
    // SAFETY: this thread's own message queue.
    unsafe {
        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
            DispatchMessageW(&msg);
        }
    }
}

/// Whether this Windows lets one window be captured without the yellow border. Asks WinRT:
/// never from the UI thread, where that pumps messages.
pub fn borderless() -> bool {
    static ANSWER: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ANSWER.get_or_init(|| {
        GraphicsCaptureSession::IsSupported().unwrap_or(false)
            && ApiInformation::IsPropertyPresent(&HSTRING::from("Windows.Graphics.Capture.GraphicsCaptureSession"), &HSTRING::from("IsBorderRequired")).unwrap_or(false)
    })
}

/// A window's client area on screen, in device pixels.
pub fn client(page: HWND) -> Option<RECT> {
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
fn crop(r: RECT, origin: (i32, i32), (w, h): (i32, i32)) -> Option<D3D11_BOX> {
    let (l, t) = ((r.left - origin.0).max(0), (r.top - origin.1).max(0));
    let (rt, b) = ((r.right - origin.0).min(w), (r.bottom - origin.1).min(h));
    (rt - l >= SMALLEST && b - t >= SMALLEST).then_some(D3D11_BOX { left: l as u32, top: t as u32, front: 0, right: rt as u32, bottom: b as u32, back: 1 })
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
