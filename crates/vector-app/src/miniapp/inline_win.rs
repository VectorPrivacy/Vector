//! The link card's player inside the main window on Windows: a WebView2 composition controller
//! drawn into the visual the window composites below its drawing, so the card's rounding and
//! anything drawn over it (menus) show over the video. Its presses come from the window.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::{
    AddScriptToExecuteOnDocumentCreatedCompletedHandler, CoreWebView2EnvironmentOptions,
    CreateCoreWebView2CompositionControllerCompletedHandler, CreateCoreWebView2EnvironmentCompletedHandler,
    ContainsFullScreenElementChangedEventHandler, CursorChangedEventHandler, ExecuteScriptCompletedHandler, NavigationStartingEventHandler,
    NewWindowRequestedEventHandler, WebMessageReceivedEventHandler, take_pwstr,
};
use windows62::Win32::Foundation::{HWND, POINT, RECT};
use windows62::Win32::UI::WindowsAndMessaging::HCURSOR;
use windows62::core::{HSTRING, IUnknown, Interface, PWSTR};

use super::{Event, emit};

/// `VECTOR_INLINE_TRACE=1`: each step of the player's setup on stderr, and page captures in the temp folder.
fn tracing() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VECTOR_INLINE_TRACE").is_some_and(|v| v != "0"))
}

macro_rules! trace {
    ($($a:tt)*) => {
        if tracing() {
            eprintln!("[inline] {}", format!($($a)*)); // i18n-exempt: dev log
        }
    };
}

/// Writes what the page shows to `%TEMP%\vector-inline-<name>.png`.
fn capture(webview: &ICoreWebView2, name: &str) {
    if !tracing() {
        return;
    }
    use windows62::Win32::System::Com::{STGM_CREATE, STGM_READWRITE};
    use windows62::Win32::UI::Shell::SHCreateStreamOnFileEx;
    let path = std::env::temp_dir().join(format!("vector-inline-{name}.png")); // i18n-exempt: dev file
    // SAFETY: a file stream handed to the webview, released when its capture completes.
    unsafe {
        let made = SHCreateStreamOnFileEx(&HSTRING::from(path.as_os_str()), (STGM_CREATE | STGM_READWRITE).0, 0x80, true, None);
        let Ok(stream) = made else { return trace!("capture stream failed") };
        let name = name.to_string();
        let keep = stream.clone();
        let done = webview2_com::CapturePreviewCompletedHandler::create(Box::new(move |r| {
            trace!("capture {name}: {r:?}");
            drop(keep);
            Ok(())
        }));
        let r = webview.CapturePreview(COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG, &stream, &done);
        trace!("capture start: {r:?}");
    }
}

// i18n-exempt: script
const IPC_SHIM: &str = "Object.defineProperty(window,'ipc',{value:Object.freeze({postMessage:s=>window.chrome.webview.postMessage(s)})});";
// i18n-exempt: browser switches
const ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --autoplay-policy=no-user-gesture-required";

thread_local! {
    /// The players' browser, shared by every inline player this run.
    static ENV: RefCell<Env> = const { RefCell::new(Env::None) };
}

enum Env {
    None,
    Waiting(Vec<Box<dyn FnOnce(Result<ICoreWebView2Environment, String>)>>),
    Ready(ICoreWebView2Environment),
}

/// Runs `then` with the players' browser, starting it the first time.
fn with_env(then: impl FnOnce(Result<ICoreWebView2Environment, String>) + 'static) {
    if let Some(env) = ENV.with(|e| match &*e.borrow() {
        Env::Ready(env) => Some(env.clone()),
        _ => None,
    }) {
        return then(Ok(env));
    }
    let start = ENV.with(|e| {
        let mut e = e.borrow_mut();
        match &mut *e {
            Env::Waiting(w) => {
                w.push(Box::new(then));
                false
            }
            _ => {
                *e = Env::Waiting(vec![Box::new(then)]);
                true
            }
        }
    });
    if !start {
        return;
    }
    let done = |made: Result<ICoreWebView2Environment, String>| {
        let waiting = ENV.with(|e| {
            let mut e = e.borrow_mut();
            let prev = std::mem::replace(&mut *e, match &made {
                Ok(env) => Env::Ready(env.clone()),
                Err(_) => Env::None,
            });
            match prev {
                Env::Waiting(w) => w,
                _ => Vec::new(),
            }
        });
        for f in waiting {
            f(made.clone());
        }
    };
    let dir = dirs::data_local_dir().map(|d| d.join("io.vectorapp").join("player")).unwrap_or_default();
    let options = CoreWebView2EnvironmentOptions::default();
    // SAFETY: the options object is ours; the handler runs once, on this thread.
    let started = unsafe {
        options.set_additional_browser_arguments(ARGS.to_string());
        CreateCoreWebView2EnvironmentWithOptions(
            windows62::core::PCWSTR::null(),
            &HSTRING::from(dir.as_os_str()),
            &ICoreWebView2EnvironmentOptions::from(options),
            &CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(move |code, env| {
                trace!("environment ready: {code:?}");
                done(code.map_err(|e| e.to_string()).and_then(|_| env.ok_or_else(|| "no WebView2 environment".to_string()))); // i18n-exempt: developer error
                Ok(())
            })),
        )
    };
    trace!("environment at {}: {started:?}", dir.display());
    if let Err(e) = started {
        let waiting = ENV.with(|en| match std::mem::replace(&mut *en.borrow_mut(), Env::None) {
            Env::Waiting(w) => w,
            _ => Vec::new(),
        });
        for f in waiting {
            f(Err(e.to_string()));
        }
    }
}

#[derive(Default)]
struct State {
    composition: Option<ICoreWebView2CompositionController>,
    controller: Option<ICoreWebView2Controller>,
    webview: Option<ICoreWebView2>,
    target: Option<IUnknown>,
    commit: Option<Box<dyn Fn()>>,
    size: Option<(i32, i32)>,
    /// The page the player was opened at: navigations stay on its origin or the video's frames.
    page: String,
    closed: bool,
}

/// One inline player.
pub struct Player {
    state: Rc<RefCell<State>>,
    cursor: Rc<Cell<isize>>,
}

impl Player {
    /// The player page at `url`, in a controller of `hwnd`'s: it shows once the window hands it a visual.
    pub fn open(url: String, hwnd: isize) -> Rc<Player> {
        let player = Rc::new(Player { state: Rc::new(RefCell::new(State { page: url, ..Default::default() })), cursor: Rc::new(Cell::new(0)) });
        let state = Rc::downgrade(&player.state);
        let cursor = Rc::downgrade(&player.cursor);
        with_env(move |env| {
            let made = env.and_then(|env| create(env, HWND(hwnd as _), state.clone(), cursor));
            if let Err(e) = made {
                vector_core::log_warn!("[Player] inline failed: {e}");
                emit(Event::Failed(super::super::INLINE.into(), e));
            }
        });
        player
    }

    pub fn load(&self, url: String) {
        let mut s = self.state.borrow_mut();
        s.page = url;
        if let Some(w) = &s.webview {
            // SAFETY: a plain navigation on the UI thread.
            let _ = unsafe { w.Navigate(&HSTRING::from(s.page.as_str())) };
        }
    }

    pub fn eval(&self, js: &str) {
        if let Some(w) = &self.state.borrow().webview {
            let done = ExecuteScriptCompletedHandler::create(Box::new(|_, _| Ok(())));
            // SAFETY: a script run on the UI thread; the result is dropped.
            let _ = unsafe { w.ExecuteScript(&HSTRING::from(js), &done) };
        }
    }

    pub fn close(&self) {
        let mut s = self.state.borrow_mut();
        s.closed = true;
        if let Some(c) = s.controller.take() {
            // SAFETY: closing our own controller once.
            let _ = unsafe { c.Close() };
        }
        s.composition = None;
        s.webview = None;
        s.target = None;
        s.commit = None;
    }
}

impl gpui::CompositedView for Player {
    fn connect(&self, visual: *mut std::ffi::c_void, commit: Box<dyn Fn()>) {
        let mut s = self.state.borrow_mut();
        // SAFETY: the window hands an IDCompositionVisual it keeps alive; we hold a reference too.
        s.target = unsafe { IUnknown::from_raw_borrowed(&visual) }.cloned();
        trace!("connect: visual {visual:?}, controller {}", s.composition.is_some());
        s.commit = Some(commit);
        wire(&s);
    }

    fn place(&self, size: Option<(i32, i32)>) {
        let mut s = self.state.borrow_mut();
        trace!("place {size:?}");
        s.size = size;
        bounds(&s);
    }

    fn mouse(&self, msg: u32, keys: u32, data: u32, at: (i32, i32)) {
        if msg == 0x0201
            && let Some(w) = &self.state.borrow().webview
        {
            trace!("press at {at:?}");
            capture(w, "pressed");
        }
        if let Some(c) = &self.state.borrow().composition {
            // SAFETY: input for our own controller, on the UI thread.
            let _ = unsafe {
                c.SendMouseInput(
                    COREWEBVIEW2_MOUSE_EVENT_KIND(msg as i32),
                    COREWEBVIEW2_MOUSE_EVENT_VIRTUAL_KEYS(keys as i32),
                    data,
                    POINT { x: at.0, y: at.1 },
                )
            };
        }
    }

    fn cursor(&self) -> isize {
        self.cursor.get()
    }
}

/// Hosts the controller in the window's visual, once both are here.
fn wire(s: &State) {
    if let (Some(c), Some(t)) = (&s.composition, &s.target) {
        // SAFETY: our controller into the window's visual, committed on its device.
        let r = unsafe { c.SetRootVisualTarget(t) };
        trace!("root visual target: {r:?}");
        if r.is_ok()
            && let Some(commit) = &s.commit
        {
            commit();
        }
    }
}

fn bounds(s: &State) {
    let Some(c) = &s.controller else { return };
    // SAFETY: size and visibility of our own controller.
    unsafe {
        if let Some((w, h)) = s.size {
            let r = c.SetBounds(RECT { left: 0, top: 0, right: w, bottom: h });
            trace!("bounds {w}x{h}: {r:?}");
        }
        let r = c.SetIsVisible(s.size.is_some());
        trace!("visible {}: {r:?}", s.size.is_some());
    }
}

fn create(env: ICoreWebView2Environment, hwnd: HWND, state: Weak<RefCell<State>>, cursor: Weak<Cell<isize>>) -> Result<(), String> {
    if state.upgrade().is_none_or(|s| s.borrow().closed) {
        return Ok(());
    }
    let handler = CreateCoreWebView2CompositionControllerCompletedHandler::create(Box::new(move |code, made| {
        let Some(state) = state.upgrade() else {
            if let Some(c) = made.and_then(|m| m.cast::<ICoreWebView2Controller>().ok()) {
                // SAFETY: a controller nobody wants any more, closed once.
                let _ = unsafe { c.Close() };
            }
            return Ok(());
        };
        trace!("controller ready: {code:?}");
        let ready = code.map_err(|e| e.to_string()).and_then(|_| made.ok_or_else(|| "no controller".to_string())); // i18n-exempt: developer error
        match ready.and_then(|c| setup(c, &state, cursor)) {
            Ok(()) => {}
            Err(e) => {
                vector_core::log_warn!("[Player] inline failed: {e}");
                emit(Event::Failed(super::super::INLINE.into(), e));
            }
        }
        Ok(())
    }));
    // SAFETY: controller creation on the UI thread; the handler runs once, later, on it.
    unsafe {
        if let Ok(env10) = env.cast::<ICoreWebView2Environment10>() {
            let opts = env10.CreateCoreWebView2ControllerOptions().map_err(|e| e.to_string())?;
            opts.SetIsInPrivateModeEnabled(true).map_err(|e| e.to_string())?;
            if let Ok(o3) = opts.cast::<ICoreWebView2ControllerOptions3>() {
                let _ = o3.SetDefaultBackgroundColor(COREWEBVIEW2_COLOR { A: 255, R: 0, G: 0, B: 0 });
            }
            env10.CreateCoreWebView2CompositionControllerWithOptions(hwnd, &opts, &handler).map_err(|e| e.to_string())
        } else {
            let env3 = env.cast::<ICoreWebView2Environment3>().map_err(|e| e.to_string())?;
            env3.CreateCoreWebView2CompositionController(hwnd, &handler).map_err(|e| e.to_string())
        }
    }
}

fn setup(composition: ICoreWebView2CompositionController, state: &Rc<RefCell<State>>, cursor: Weak<Cell<isize>>) -> Result<(), String> {
    let err = |e: windows62::core::Error| e.to_string();
    let controller = composition.cast::<ICoreWebView2Controller>().map_err(err)?;
    if state.borrow().closed {
        // SAFETY: closing the controller we were just handed.
        let _ = unsafe { controller.Close() };
        return Ok(());
    }
    // SAFETY: setup of our own controller and webview on the UI thread; each handler is
    // registered for the controller's whole life.
    unsafe {
        let webview = controller.CoreWebView2().map_err(err)?;
        let settings = webview.Settings().map_err(err)?;
        let _ = settings.SetIsStatusBarEnabled(false);
        let _ = settings.SetAreDefaultContextMenusEnabled(false);
        let _ = settings.SetIsZoomControlEnabled(false);
        let _ = settings.SetAreDevToolsEnabled(cfg!(debug_assertions));
        if let Ok(c2) = controller.cast::<ICoreWebView2Controller2>() {
            let _ = c2.SetDefaultBackgroundColor(COREWEBVIEW2_COLOR { A: 255, R: 0, G: 0, B: 0 });
        }
        let mut token = 0i64;
        for script in [IPC_SHIM, super::super::PLAYER_SHIM] {
            let done = AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(|_, _| Ok(())));
            webview.AddScriptToExecuteOnDocumentCreated(&HSTRING::from(script), &done).map_err(err)?;
        }
        webview
            .add_WebMessageReceived(
                &WebMessageReceivedEventHandler::create(Box::new(|_, args| {
                    if let Some(args) = args {
                        let mut body = PWSTR::null();
                        if args.TryGetWebMessageAsString(&mut body).is_ok() {
                            emit(Event::Inline(take_pwstr(body)));
                        }
                    }
                    Ok(())
                })),
                &mut token,
            )
            .map_err(err)?;
        let pages = Rc::downgrade(state);
        webview
            .add_NavigationStarting(
                &NavigationStartingEventHandler::create(Box::new(move |_, args| {
                    if let Some(args) = args {
                        let mut uri = PWSTR::null();
                        args.Uri(&mut uri)?;
                        let uri = take_pwstr(uri);
                        let ok = pages.upgrade().is_some_and(|s| super::super::player_may_load(&uri, &s.borrow().page));
                        args.SetCancel(!ok)?;
                    }
                    Ok(())
                })),
                &mut token,
            )
            .map_err(err)?;
        webview
            .add_NewWindowRequested(
                &NewWindowRequestedEventHandler::create(Box::new(|_, args| {
                    if let Some(args) = args {
                        let mut uri = PWSTR::null();
                        args.Uri(&mut uri)?;
                        emit(Event::Browse(take_pwstr(uri)));
                        args.SetHandled(true)?;
                    }
                    Ok(())
                })),
                &mut token,
            )
            .map_err(err)?;
        webview
            .add_ContainsFullScreenElementChanged(
                &ContainsFullScreenElementChangedEventHandler::create(Box::new(|w, _| {
                    if let Some(w) = w {
                        let mut on = windows62::core::BOOL::default();
                        if w.ContainsFullScreenElement(&mut on).is_ok() {
                            emit(Event::Inline(format!(r#"{{"vectorPlayer":"fullscreen","on":{}}}"#, on.as_bool())));
                        }
                    }
                    Ok(())
                })),
                &mut token,
            )
            .map_err(err)?;
        composition
            .add_CursorChanged(
                &CursorChangedEventHandler::create(Box::new(move |sender, _| {
                    if let (Some(c), Some(cell)) = (sender, cursor.upgrade()) {
                        let mut h = HCURSOR::default();
                        if c.Cursor(&mut h).is_ok() {
                            cell.set(h.0 as isize);
                        }
                    }
                    Ok(())
                })),
                &mut token,
            )
            .map_err(err)?;
        let url = {
            let mut s = state.borrow_mut();
            s.composition = Some(composition);
            s.controller = Some(controller);
            s.webview = Some(webview.clone());
            wire(&s);
            bounds(&s);
            HSTRING::from(s.page.as_str())
        };
        if tracing() {
            webview
                .add_NavigationCompleted(
                    &webview2_com::NavigationCompletedEventHandler::create(Box::new(|w, args| {
                        if let Some(args) = args {
                            let mut ok = windows62::core::BOOL::default();
                            let mut status = COREWEBVIEW2_WEB_ERROR_STATUS::default();
                            let _ = args.IsSuccess(&mut ok);
                            let _ = args.WebErrorStatus(&mut status);
                            trace!("navigation completed: ok {} status {}", ok.as_bool(), status.0);
                        }
                        if let Some(w) = w {
                            capture(&w, "loaded");
                        }
                        Ok(())
                    })),
                    &mut token,
                )
                .map_err(err)?;
            webview
                .add_ProcessFailed(
                    &webview2_com::ProcessFailedEventHandler::create(Box::new(|_, args| {
                        let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
                        if let Some(args) = args {
                            let _ = args.ProcessFailedKind(&mut kind);
                        }
                        trace!("process failed: {}", kind.0);
                        Ok(())
                    })),
                    &mut token,
                )
                .map_err(err)?;
        }
        trace!("navigate {}", url);
        webview.Navigate(&url).map_err(err)?;
    }
    Ok(())
}
