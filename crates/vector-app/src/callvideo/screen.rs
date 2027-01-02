//! The screen as a picture source: what can be shared (every monitor, every window), a
//! thumbnail of each for the picker, and a capture thread for the one chosen. X11 is read
//! straight off the server; macOS and Windows go through `xcap`; Android lists none yet. Wayland
//! lets no app look for itself: there the desktop asks the person, and hands over their pick.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::Sender;
use std::time::Duration;
use web_time::Instant;

use vector_core::calls::share::ShareSource;
use vector_core::calls::wire::VideoKind;

use super::yuv::I420;
#[cfg(target_os = "linux")]
use crate::capture::cast_linux::{self, Refused, ScreenCast};
use super::{Capture, In, clock_us};

/// The frame rate the ladder wants of the screen; the capture loop paces itself by it.
pub static FPS: AtomicU32 = AtomicU32::new(15);

const THUMB_W: u32 = 320;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target {
    Monitor(u32),
    Window(u32),
    /// Whatever the person picks in the desktop's own dialog.
    #[cfg(target_os = "linux")]
    Desktop,
}

impl Target {
    /// Opening it asks the person, so it can take as long as they do.
    pub fn asks(self) -> bool {
        #[cfg(target_os = "linux")]
        return self == Target::Desktop;
        #[cfg(not(target_os = "linux"))]
        false
    }
}

pub struct Source {
    pub target: Target,
    pub name: String,
    /// A small BGRA picture of it, as it looks now.
    pub thumb: Option<(u32, u32, Vec<u8>)>,
    /// Where its sound comes from.
    pub sound: ShareSource,
}

/// One grab: packed 4-byte pixels, BGRX or RGBA.
struct Grab {
    w: usize,
    h: usize,
    stride: usize,
    bgr: bool,
    data: Vec<u8>,
}

impl Grab {
    fn i420(&self) -> Option<I420> {
        I420::from_rgb(&self.data, self.w, self.h, self.stride, 4, self.bgr)
    }

    fn thumb(&self) -> Option<(u32, u32, Vec<u8>)> {
        let pic = self.i420()?;
        let tw = (THUMB_W as usize).min(pic.w) & !1;
        let th = ((pic.h * tw) / pic.w.max(1)).max(2) & !1;
        let small = pic.scale(tw, th);
        let (y, u, v) = small.planes();
        Some((small.w as u32, small.h as u32, super::yuv::to_bgra(y, u, v, (small.w, small.w / 2), small.w, small.h)))
    }
}

#[cfg(target_os = "linux")]
mod imp {
    use super::{Grab, ShareSource, Target};
    use x11rb::connection::Connection;
    use x11rb::protocol::randr::ConnectionExt as _;
    use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _, ImageFormat, Window};
    use x11rb::rust_connection::RustConnection;

    pub fn wayland() -> bool {
        std::env::var_os("WAYLAND_DISPLAY").is_some()
    }

    pub struct Session {
        conn: RustConnection,
        root: Window,
    }

    fn err(e: impl std::fmt::Display) -> String {
        e.to_string()
    }

    impl Session {
        pub fn open() -> Result<Self, String> {
            if std::env::var_os("DISPLAY").is_none() {
                return Err(crate::t::call_share_unavailable().into());
            }
            let (conn, n) = x11rb::connect(None).map_err(|_| crate::t::call_share_unavailable().to_string())?;
            let root = conn.setup().roots[n].root;
            Ok(Self { conn, root })
        }

        fn atom(&self, name: &str) -> Option<u32> {
            Some(self.conn.intern_atom(false, name.as_bytes()).ok()?.reply().ok()?.atom)
        }

        fn rects(&self) -> Vec<(u32, String, (i16, i16, u16, u16))> {
            let Ok(Ok(r)) = self.conn.randr_get_monitors(self.root, true).map(|c| c.reply()) else {
                let g = self.conn.get_geometry(self.root).ok().and_then(|c| c.reply().ok());
                return g.map(|g| vec![(0, crate::t::call_share_entire_screen().into(), (0, 0, g.width, g.height))]).unwrap_or_default();
            };
            r.monitors
                .iter()
                .enumerate()
                .map(|(i, m)| {
                    let name = self
                        .conn
                        .get_atom_name(m.name)
                        .ok()
                        .and_then(|c| c.reply().ok())
                        .map(|n| String::from_utf8_lossy(&n.name).into_owned())
                        .unwrap_or_else(|| crate::t::call_share_screen(i + 1).to_string());
                    (i as u32, name, (m.x, m.y, m.width, m.height))
                })
                .collect()
        }

        fn name_of(&self, w: Window) -> Option<String> {
            let utf8 = self.atom("UTF8_STRING")?;
            let net = self.atom("_NET_WM_NAME")?;
            let read = |prop: u32, ty: u32| {
                let r = self.conn.get_property(false, w, prop, ty, 0, 1024).ok()?.reply().ok()?;
                (!r.value.is_empty()).then(|| String::from_utf8_lossy(&r.value).into_owned())
            };
            read(net, utf8).or_else(|| read(AtomEnum::WM_NAME.into(), AtomEnum::STRING.into()))
        }

        pub fn sound_of(&self, t: Target) -> ShareSource {
            let Target::Window(id) = t else { return ShareSource::System };
            let pid = self
                .atom("_NET_WM_PID")
                .and_then(|a| self.conn.get_property(false, id, a, AtomEnum::CARDINAL, 0, 1).ok()?.reply().ok())
                .and_then(|r| r.value32()?.next());
            // Zero names no process, so a window that gives none gets no sound rather than everything's.
            ShareSource::Window { id, pid: pid.unwrap_or(0) }
        }

        pub fn list(&self) -> Vec<(Target, String)> {
            // XWayland's root window is empty: only the windows on it have pictures.
            let screens = if wayland() { Vec::new() } else { self.rects() };
            let mut out: Vec<(Target, String)> = screens.into_iter().map(|(i, name, _)| (Target::Monitor(i), name)).collect();
            if out.len() == 1 {
                out[0].1 = crate::t::call_share_entire_screen().into();
            }
            let Some(list) = self.atom("_NET_CLIENT_LIST") else { return out };
            let Ok(Ok(r)) = self.conn.get_property(false, self.root, list, AtomEnum::WINDOW, 0, 4096).map(|c| c.reply()) else { return out };
            for w in r.value32().into_iter().flatten() {
                let Some(g) = self.conn.get_geometry(w).ok().and_then(|c| c.reply().ok()) else { continue };
                if g.width < 32 || g.height < 32 {
                    continue;
                }
                if let Some(name) = self.name_of(w) {
                    out.push((Target::Window(w), name));
                }
            }
            out
        }

        pub fn grab(&self, t: Target) -> Result<Grab, String> {
            let (drawable, (x, y, w, h)) = match t {
                Target::Monitor(i) => (self.root, self.rects().into_iter().find(|r| r.0 == i).ok_or_else(|| crate::t::call_share_screen_gone().to_string())?.2),
                Target::Window(w) => {
                    let g = self.conn.get_geometry(w).map_err(err)?.reply().map_err(|_| crate::t::call_share_window_closed().to_string())?;
                    (w, (0, 0, g.width, g.height))
                }
                Target::Desktop => return Err(crate::t::call_share_unavailable().into()),
            };
            let img = self.conn.get_image(ImageFormat::Z_PIXMAP, drawable, x, y, w, h, !0).map_err(err)?.reply().map_err(err)?;
            let (w, h) = (w as usize, h as usize);
            if img.data.len() < w * h * 4 {
                return Err(crate::t::call_share_pixel_format().into());
            }
            Ok(Grab { w, h, stride: img.data.len() / h, bgr: true, data: img.data })
        }
    }
}

#[cfg(target_os = "android")]
mod imp {
    use super::{Grab, ShareSource, Target};

    pub struct Session;

    impl Session {
        pub fn open() -> Result<Self, String> {
            Err(crate::t::call_share_unavailable().to_string())
        }

        pub fn list(&self) -> Vec<(Target, String)> {
            Vec::new()
        }

        pub fn sound_of(&self, _t: Target) -> ShareSource {
            ShareSource::System
        }

        pub fn grab(&self, _t: Target) -> Result<Grab, String> {
            Err(crate::t::call_share_unavailable().to_string())
        }
    }
}

#[cfg(not(any(target_os = "linux", target_os = "android")))]
mod imp {
    use super::{Grab, ShareSource, Target};

    pub struct Session;

    /// A Store app's window belongs to the frame host; the app, and its sound, is the child's.
    #[cfg(windows)]
    fn owner(id: u32, pid: u32) -> u32 {
        use windows::Win32::Foundation::{HWND, LPARAM};
        use windows::Win32::UI::WindowsAndMessaging::{EnumChildWindows, GetClassNameW, GetWindowThreadProcessId};
        use windows::core::BOOL;

        unsafe extern "system" fn other(child: HWND, found: LPARAM) -> BOOL {
            // SAFETY: `found` is the pair below, alive for the whole enumeration.
            let found = unsafe { &mut *(found.0 as *mut (u32, u32)) };
            let mut pid = 0;
            // SAFETY: a window the system just handed us.
            unsafe { GetWindowThreadProcessId(child, Some(&mut pid)) };
            if pid != 0 && pid != found.0 {
                found.1 = pid;
                return false.into();
            }
            true.into()
        }

        let window = HWND(id as usize as *mut _);
        let mut class = [0u16; 64];
        // SAFETY: reads the class name into our buffer.
        let n = unsafe { GetClassNameW(window, &mut class) } as usize;
        if String::from_utf16_lossy(&class[..n]) != "ApplicationFrameWindow" {
            return pid;
        }
        let mut found = (pid, pid);
        // SAFETY: the callback only runs during this call.
        let _ = unsafe { EnumChildWindows(Some(window), Some(other), LPARAM(&mut found as *mut _ as isize)) };
        found.1
    }

    fn grab_of(img: image::RgbaImage) -> Grab {
        let (w, h) = (img.width() as usize, img.height() as usize);
        Grab { w, h, stride: w * 4, bgr: false, data: img.into_raw() }
    }

    impl Session {
        pub fn open() -> Result<Self, String> {
            Ok(Self)
        }

        pub fn list(&self) -> Vec<(Target, String)> {
            let mut out = Vec::new();
            if let Ok(ms) = xcap::Monitor::all() {
                let one = ms.len() == 1;
                for (i, m) in ms.iter().enumerate() {
                    let Ok(id) = m.id() else { continue };
                    let name = if one { crate::t::call_share_entire_screen().into() } else { m.friendly_name().or_else(|_| m.name()).unwrap_or_else(|_| crate::t::call_share_screen(i + 1).to_string()) };
                    out.push((Target::Monitor(id), name));
                }
            }
            if let Ok(ws) = xcap::Window::all() {
                for w in ws {
                    if w.is_minimized().unwrap_or(true) || w.width().unwrap_or(0) < 32 || w.height().unwrap_or(0) < 32 {
                        continue;
                    }
                    let (Ok(id), Ok(title)) = (w.id(), w.title()) else { continue };
                    if title.is_empty() {
                        continue;
                    }
                    let app = w.app_name().unwrap_or_default();
                    out.push((Target::Window(id), if app.is_empty() || app == title { title } else { crate::t::call_share_window(&*app, &*title).to_string() }));
                }
            }
            out
        }

        pub fn sound_of(&self, t: Target) -> ShareSource {
            let Target::Window(id) = t else { return ShareSource::System };
            let pid = xcap::Window::all().ok().and_then(|ws| ws.into_iter().find(|w| w.id().ok() == Some(id))?.pid().ok()).unwrap_or(0);
            #[cfg(windows)]
            let pid = owner(id, pid);
            ShareSource::Window { id, pid }
        }

        pub fn grab(&self, t: Target) -> Result<Grab, String> {
            match t {
                Target::Monitor(id) => {
                    let m = xcap::Monitor::all().map_err(|e| e.to_string())?.into_iter().find(|m| m.id().ok() == Some(id)).ok_or_else(|| crate::t::call_share_screen_gone().to_string())?;
                    m.capture_image().map(grab_of).map_err(|e| e.to_string())
                }
                Target::Window(id) => {
                    let w = xcap::Window::all().map_err(|e| e.to_string())?.into_iter().find(|w| w.id().ok() == Some(id)).ok_or_else(|| crate::t::call_share_window_closed().to_string())?;
                    w.capture_image().map(grab_of).map_err(|e| e.to_string())
                }
            }
        }
    }
}

/// Everything that can be shared, each with a thumbnail. Slow (a grab apiece): call it off
/// the UI thread.
pub fn sources() -> Result<Vec<Source>, String> {
    #[cfg(target_os = "linux")]
    if imp::wayland() {
        if cast_linux::available() {
            return Ok(vec![Source { target: Target::Desktop, name: String::new(), thumb: None, sound: ShareSource::System }]);
        }
        // Without the portal, windows still on X11 are all there is.
        return listed().ok().filter(|l| !l.is_empty()).ok_or_else(|| crate::t::call_share_needs_portal().to_string());
    }
    listed()
}

fn listed() -> Result<Vec<Source>, String> {
    let s = imp::Session::open()?;
    Ok(s.list()
        .into_iter()
        .map(|(target, name)| Source { target, name, thumb: s.grab(target).ok().and_then(|g| g.thumb()), sound: s.sound_of(target) })
        .collect())
}

/// How often a picture that isn't changing is sent again: a peer who asks for a keyframe, or who
/// saw the first one blurred, has only these to get it from.
#[cfg(target_os = "linux")]
const STILL_GAP: Duration = Duration::from_millis(250);

/// Has the desktop ask what to share, and shares it until the capture is dropped, its window
/// closes or the person stops it from the desktop. None when they pick nothing. Blocks until they
/// answer.
#[cfg(target_os = "linux")]
fn open_chosen(to: Sender<In>) -> Result<Option<Capture>, String> {
    let failed = |e: &dyn std::fmt::Display| {
        log::warn!("screen share: {e}");
        crate::t::call_screen_failed().to_string()
    };
    let cast = match ScreenCast::chosen() {
        Ok(c) => c,
        Err(Refused::Declined) => return Ok(None),
        Err(e) => return Err(failed(&e)),
    };
    let mut turned = Vec::new();
    let mut read = move |f: cast_linux::Frame| {
        if f.turn == 0 {
            return I420::from_rgb(f.data, f.w, f.h, f.stride, 4, f.bgr);
        }
        let (w, h) = f.upright(&mut turned);
        I420::from_rgb(&turned, w, h, w * 4, 4, true)
    };
    // Some desktops send nothing until something on the screen moves: only a cast that ended is a
    // failure.
    let first = cast.next(Duration::from_secs(1), &mut read).flatten();
    if !cast.alive() {
        return Err(failed(&"it ended as it began")); // i18n-exempt: log only
    }
    let stop = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&stop);
    crate::thread::Builder::new()
        .name("screen".into())
        .spawn(move || {
            let mut pic = first.map(Arc::new);
            loop {
                let t0 = Instant::now();
                if let Some(pic) = &pic
                    && to.send(In::Frame { kind: VideoKind::Screen, pic: Arc::clone(pic), ts_us: clock_us() }).is_err()
                {
                    return;
                }
                let gap = Duration::from_secs_f32(1. / FPS.load(Ordering::Relaxed).clamp(1, 60) as f32);
                std::thread::sleep(gap.saturating_sub(t0.elapsed()));
                if flag.load(Ordering::Relaxed) {
                    return;
                }
                if let Some(new) = cast.next(STILL_GAP.saturating_sub(gap), &mut read).flatten() {
                    pic = Some(Arc::new(new));
                }
                if flag.load(Ordering::Relaxed) {
                    return;
                }
                if !cast.alive() {
                    log::info!("screen share ended from outside");
                    let _ = to.send(In::SourceLost(VideoKind::Screen));
                    return;
                }
            }
        })
        .map_err(|e| e.to_string())?;
    Ok(Some(Capture { stop, release: None }))
}

/// Shares `target` until the capture is dropped; a source that disappears ends it. None when the
/// person was asked and picked nothing.
pub fn open(target: Target, to: Sender<In>) -> Result<Option<Capture>, String> {
    #[cfg(target_os = "linux")]
    if target == Target::Desktop {
        return open_chosen(to);
    }
    let first = imp::Session::open()?.grab(target)?;
    drop(first);
    let stop = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&stop);
    crate::thread::Builder::new()
        .name("screen".into())
        .spawn(move || {
            let Ok(s) = imp::Session::open() else { return };
            let mut failures = 0;
            while !flag.load(Ordering::Relaxed) {
                let t0 = Instant::now();
                match s.grab(target) {
                    Ok(g) => {
                        failures = 0;
                        if let Some(pic) = g.i420().map(Arc::new)
                            && to.send(In::Frame { kind: VideoKind::Screen, pic, ts_us: clock_us() }).is_err()
                        {
                            break;
                        }
                    }
                    Err(e) => {
                        failures += 1;
                        if failures > 10 {
                            log::warn!("screen capture ended: {e}");
                            let _ = to.send(In::SourceLost(VideoKind::Screen));
                            break;
                        }
                    }
                }
                let gap = Duration::from_secs_f32(1. / FPS.load(Ordering::Relaxed).clamp(1, 60) as f32);
                std::thread::sleep(gap.saturating_sub(t0.elapsed()));
            }
        })
        .map_err(|e| e.to_string())?;
    Ok(Some(Capture { stop, release: None }))
}
