//! Mini App windows on macOS and Windows: a GPUI window each, the OS webview (through wry)
//! laid over its whole content. GPUI runs the platform's own loop, so the views live on its
//! thread; callers post to it.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::OnceLock;
use std::time::Duration;

use futures::StreamExt;
use futures::channel::mpsc;
use gpui::{
    App, AppContext, Bounds, Context, IntoElement, Render, Styled, TitlebarOptions, Window, WindowBounds,
    WindowHandle, WindowOptions, div, px, rgb, size,
};
use wry::{WebContext, WebViewBuilder};

use super::{Event, PlayerSpec, Spec};

type Job = Box<dyn FnOnce(&mut App) + Send>;

static JOBS: OnceLock<mpsc::UnboundedSender<Job>> = OnceLock::new();
static EVENTS: OnceLock<Box<dyn Fn(Event) + Send + Sync>> = OnceLock::new();

thread_local! {
    static OPEN: RefCell<HashMap<String, WindowHandle<Page>>> = RefCell::new(HashMap::new());
    /// The player inside the main window, and that window: [`inline`].
    #[cfg(not(windows))]
    static INLINE: RefCell<Option<(wry::WebView, gpui::AnyWindowHandle)>> = const { RefCell::new(None) };
    #[cfg(windows)]
    static INLINE: RefCell<Option<(std::rc::Rc<inline_win::Player>, gpui::AnyWindowHandle)>> = const { RefCell::new(None) };
}

#[cfg(windows)]
#[path = "inline_win.rs"]
mod inline_win;

pub fn start(events: impl Fn(Event) + Send + Sync + 'static) {
    let _ = EVENTS.set(Box::new(events));
}

/// Serves the host's calls on GPUI's thread from here on.
pub fn attach(cx: &mut App) {
    let (tx, mut rx) = mpsc::unbounded::<Job>();
    if JOBS.set(tx).is_err() {
        return;
    }
    cx.spawn(async move |cx| {
        while let Some(job) = rx.next().await {
            cx.update(job);
        }
    })
    .detach();
}

fn emit(e: Event) {
    if let Some(f) = EVENTS.get() {
        f(e);
    }
}

fn on_ui(f: impl FnOnce(&mut App) + Send + 'static) -> Result<(), String> {
    let jobs = JOBS.get().ok_or_else(|| crate::t::miniapp_not_ready().to_string())?;
    jobs.unbounded_send(Box::new(f)).map_err(|_| crate::t::miniapp_closing().to_string())
}

struct Page {
    view: Option<wry::WebView>,
    /// An isolated app's data store; it must outlive the view.
    _context: Option<WebContext>,
    farewell: String,
    leaving: Cell<bool>,
    /// Asked to close before its web view was built.
    closing: Cell<bool>,
    laid: Cell<(f32, f32)>,
    /// Drawn over the page, which shows through the window's drawing below it.
    #[cfg(target_os = "macos")]
    overlay: Option<gpui::Entity<crate::overlay::Overlay>>,
    /// The page is a native view under the drawing; a player's sits over it and is sized here.
    #[cfg(target_os = "macos")]
    native: bool,
}

impl Page {
    /// A first close leaves the page instead, so unload handlers can send a last update.
    /// False once it has already left.
    fn farewell(&self) -> bool {
        if self.leaving.replace(true) {
            return false;
        }
        if let Some(v) = &self.view {
            let _ = v.load_url(&self.farewell);
            let _ = v.set_visible(false);
        }
        true
    }

    /// Whether a close has to wait for the web view. A window destroyed while WebView2 builds into
    /// it never gets an answer, and every GPUI task queues behind that wait for good.
    fn held(&self) -> bool {
        let building = self.view.is_none();
        if building {
            self.closing.set(true);
        }
        building
    }

    fn leave(&self, window: &mut Window, cx: &mut App) {
        if self.held() {
            return;
        }
        if self.farewell() {
            remove_soon(window, cx);
        } else {
            window.remove_window();
        }
    }
}

fn remove_soon(window: &mut Window, cx: &mut App) {
    window
        .spawn(cx, async move |cx| {
            cx.background_executor().timer(Duration::from_millis(300)).await;
            let _ = cx.update(|window, _| window.remove_window());
        })
        .detach();
}

impl Page {
    fn fit(&self, window: &Window) {
        let s = window.viewport_size();
        let now = (f32::from(s.width), f32::from(s.height));
        if self.laid.replace(now) != now
            && let Some(v) = &self.view
        {
            let _ = v.set_bounds(fill(window));
        }
    }
}

impl Render for Page {
    #[cfg(not(target_os = "macos"))]
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.fit(window);
        div().size_full().bg(rgb(0x000000))
    }

    /// The page through a hole the size of the window, and the overlay over it.
    #[cfg(target_os = "macos")]
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        use gpui::ParentElement;
        if !self.native {
            self.fit(window);
            return div().size_full().bg(rgb(0x000000));
        }
        let hole = gpui::canvas(
            |_, _, _| {},
            |bounds, _, window, _| {
                let _ = window.paint_native_view(super::overlay::PAGE_VIEW, bounds, gpui::Corners::default());
            },
        )
        .size_full();
        div()
            .relative()
            .size_full()
            .bg(rgb(0x000000))
            .child(hole)
            .children(self.overlay.clone().map(|o| div().absolute().inset_0().child(o)))
    }
}

fn fill(window: &Window) -> wry::Rect {
    let s = window.viewport_size();
    wry::Rect {
        position: wry::dpi::LogicalPosition::new(0., 0.).into(),
        size: wry::dpi::LogicalSize::new(f64::from(f32::from(s.width)), f64::from(f32::from(s.height))).into(),
    }
}

fn origin(url: &str) -> (String, String) {
    match url::Url::parse(url) {
        Ok(u) => (
            u.scheme().to_string(),
            format!("{}:{:?}", u.host_str().unwrap_or(""), u.port_or_known_default()),
        ),
        Err(_) => (String::new(), String::new()),
    }
}

/// The store every non-isolated app shares: the Tauri client's (WebView2 under
/// app_local_data_dir), so their storage carries over. macOS keys its default store on the
/// bundle identifier, which the two clients share.
#[cfg(windows)]
fn shared_context() -> &'static mut WebContext {
    thread_local! {
        static SHARED: Cell<*mut WebContext> = const { Cell::new(std::ptr::null_mut()) };
    }
    SHARED.with(|c| {
        if c.get().is_null() {
            let dir = dirs::data_local_dir().map(|d| d.join("io.vectorapp"));
            c.set(Box::into_raw(Box::new(WebContext::new(dir))));
        }
        // SAFETY: leaked once on the UI thread; each builder's borrow ends at its build.
        unsafe { &mut *c.get() }
    })
}

/// A window's native handle, carried past the App borrow it was read under.
struct Parent(wry::raw_window_handle::RawWindowHandle);

impl wry::raw_window_handle::HasWindowHandle for Parent {
    fn window_handle(&self) -> Result<wry::raw_window_handle::WindowHandle<'_>, wry::raw_window_handle::HandleError> {
        // SAFETY: read from a window still open; a build into one closed meanwhile fails in the OS.
        Ok(unsafe { wry::raw_window_handle::WindowHandle::borrow_raw(self.0) })
    }
}

fn parent(window: &Window) -> Result<(Parent, wry::Rect), String> {
    use wry::raw_window_handle::HasWindowHandle;
    let raw = HasWindowHandle::window_handle(window).map_err(|e| e.to_string())?.as_raw();
    Ok((Parent(raw), fill(window)))
}

/// Runs `make` once the App is free, then hands its result to the window's view; dropped if the
/// window has gone. WebView2 pumps the thread's messages while it builds, and GPUI work
/// dispatched from there borrows the App: building under the borrow aborts the process.
fn outside_app<V: Render, P: 'static, R: 'static>(
    handle: WindowHandle<V>,
    cx: &mut App,
    probe: impl FnOnce(&Window) -> P + 'static,
    make: impl FnOnce(P) -> R + 'static,
    done: impl FnOnce(&mut V, R, &mut Window, &mut Context<V>) + 'static,
) {
    cx.spawn(async move |cx| {
        let Ok(probed) = handle.update(cx, |_, window, _| probe(window)) else { return };
        let made = make(probed);
        let _ = handle.update(cx, |view, window, cx| done(view, made, window, cx));
    })
    .detach();
}

fn webview(spec: &Spec, parent: &Parent, bounds: wry::Rect) -> Result<(wry::WebView, Option<WebContext>), String> {
    let first = match &spec.isolated {
        Some(i) => i.boot_url.clone(),
        None => spec.url.clone(),
    };
    let (own_scheme, own_host) = origin(&first);
    let ipc_label = spec.label.clone();
    let scheme_label = spec.label.clone();
    #[cfg(windows)]
    let mut context = spec.isolated.as_ref().map(|i| WebContext::new(Some(i.data_dir.clone())));
    #[cfg(not(windows))]
    let mut context: Option<WebContext> = None;
    let mut builder = match context.as_mut() {
        Some(c) => WebViewBuilder::new_with_web_context(c),
        #[cfg(windows)]
        None => WebViewBuilder::new_with_web_context(shared_context()),
        #[cfg(not(windows))]
        None => WebViewBuilder::new(),
    };
    #[cfg(target_os = "macos")]
    if spec.isolated.is_some() {
        use wry::WebViewBuilderExtDarwin;
        let store = spec.isolated.as_ref().and_then(|i| i.data_dir.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        builder = match vector_media::miniapps::isolated::store_identifier(&store) {
            Some(id) => builder.with_data_store_identifier(id),
            None => builder.with_incognito(true),
        };
    }
    builder = builder
        .with_initialization_script_for_main_only(spec.init.clone(), false)
        .with_asynchronous_custom_protocol("webxdc".into(), move |_, request, responder| {
            vector_media::miniapps::serve(&scheme_label, request, move |response| responder.respond(response));
        })
        .with_ipc_handler(move |request| emit(Event::Ipc(ipc_label.clone(), request.into_body())))
        .with_navigation_handler(move |url| {
            let ok = origin(&url) == (own_scheme.clone(), own_host.clone());
            if !ok {
                vector_core::log_warn!("[MiniApp] blocked navigation to {url}");
            }
            ok
        })
        .with_devtools(cfg!(debug_assertions))
        .with_focused(true)
        .with_bounds(bounds)
        .with_url(&first);
    // WKWebView has no say over its menu but the page's own.
    #[cfg(target_os = "macos")]
    {
        builder = builder.with_initialization_script_for_main_only(include_str!("text_menu.js"), false);
    }
    let hash = spec.hash.clone();
    builder = builder.with_permission_handler(move |kind| permission(&hash, kind));
    let view = builder.build_as_child(parent).map_err(|e| e.to_string())?;
    #[cfg(target_os = "macos")]
    super::pointer_lock::grant(&view);
    #[cfg(windows)]
    text_menu_only(&view);
    Ok((view, context))
}

/// The browser's menu only for text: over a game it offers Back and Refresh. The page has its
/// right-click before any menu is asked for.
#[cfg(windows)]
fn text_menu_only(view: &wry::WebView) {
    use webview2_com::ContextMenuRequestedEventHandler;
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_11;
    use windows::core::{BOOL, Interface};
    use wry::WebViewExtWindows;
    let Ok(web) = view.webview().cast::<ICoreWebView2_11>() else { return };
    let handler = ContextMenuRequestedEventHandler::create(Box::new(|_, args| {
        let Some(args) = args else { return Ok(()) };
        let (mut editable, mut selected) = (BOOL::default(), BOOL::default());
        // SAFETY: the event's own objects, read inside its handler.
        unsafe {
            let target = args.ContextMenuTarget()?;
            target.IsEditable(&mut editable)?;
            target.HasSelection(&mut selected)?;
            if !editable.as_bool() && !selected.as_bool() {
                args.SetHandled(true)?;
            }
        }
        Ok(())
    }));
    let mut token = 0;
    // SAFETY: a live view, on the thread that made it; the handler goes with the view.
    let _ = unsafe { web.add_ContextMenuRequested(&handler, &mut token) };
}

/// The page's own capture prompts, answered from what the user granted the app: its script can
/// be bypassed, this can't. Anything else is refused.
fn permission(hash: &str, kind: wry::PermissionKind) -> wry::PermissionResponse {
    let want = match kind {
        wry::PermissionKind::Microphone => "microphone",
        wry::PermissionKind::Camera => "camera",
        wry::PermissionKind::DisplayCapture => "display-capture",
        _ => return wry::PermissionResponse::Deny,
    };
    let granted = vector_core::db::miniapps::get_miniapp_granted_permissions(hash).unwrap_or_default();
    if granted.split(',').any(|p| p.trim() == want) { wry::PermissionResponse::Allow } else { wry::PermissionResponse::Deny }
}

fn build(spec: Spec, cx: &mut App) -> Result<(), String> {
    let opts = WindowOptions {
        titlebar: Some(TitlebarOptions { title: Some(spec.title.clone().into()), ..Default::default() }),
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size(px(480.), px(640.)), cx))),
        window_min_size: Some(size(px(320.), px(480.))),
        ..Default::default()
    };
    let label = spec.label.clone();
    let isolated = spec.isolated.as_ref().map(|i| i.id);
    let farewell = spec.farewell.clone();
    let handle = cx
        .open_window(opts, |window, cx| {
            let laid = Cell::new((f32::from(window.viewport_size().width), f32::from(window.viewport_size().height)));
            cx.new(|cx| {
                let label = label.clone();
                cx.on_release(move |_, _cx| {
                    if let Some(id) = isolated {
                        vector_media::miniapps::isolated::stop_if(&label, id);
                    }
                    OPEN.with(|o| o.borrow_mut().remove(&label));
                    #[cfg(target_os = "macos")]
                    super::overlay::forget(&label);
                    #[cfg(windows)]
                    super::overlay::close(&label, _cx);
                    emit(Event::Closed(label));
                })
                .detach();
                Page {
                    view: None,
                    _context: None,
                    farewell,
                    leaving: Cell::new(false),
                    laid,
                    closing: Cell::new(false),
                    #[cfg(target_os = "macos")]
                    overlay: None,
                    #[cfg(target_os = "macos")]
                    native: false,
                }
            })
        })
        .map_err(|e| e.to_string())?;
    let _ = handle.update(cx, |_, window, cx| {
        // Read through the entity: the window is taken while it answers.
        let me = cx.entity().downgrade();
        window.on_window_should_close(cx, move |window, cx| {
            let Some(page) = me.upgrade() else { return true };
            let page = page.read(cx);
            if page.held() {
                return false;
            }
            if !page.farewell() {
                return true;
            }
            remove_soon(window, cx);
            false
        });
        window.activate_window();
    });
    OPEN.with(|o| o.borrow_mut().insert(spec.label.clone(), handle));
    let failed = spec.label.clone();
    let make = move |p: Result<(Parent, wry::Rect), String>| p.and_then(|(p, at)| webview(&spec, &p, at));
    outside_app(handle, cx, parent, make, move |page, made, window, _cx| match made {
        Ok((view, context)) => {
            if page.closing.get() {
                drop(view);
                return window.remove_window();
            }
            #[cfg(target_os = "macos")]
            {
                super::overlay::attach(&failed, &view, window);
                page.native = true;
                // The game holds the keyboard whenever its window is key and the overlay is shut.
                let label = failed.clone();
                _cx.observe_window_activation(window, move |page, window, cx| {
                    crate::overlay::front::set(&label, page.overlay.is_some() && window.is_window_active());
                    if window.is_window_active() && !page.overlay.as_ref().is_some_and(|o| o.read(cx).open) {
                        super::overlay::give_keys(&label);
                    }
                })
                .detach();
                let (label, me) = (failed.clone(), _cx.entity().downgrade());
                window.on_next_frame(move |_, cx| {
                    // The summon key may have beaten the first frame: an open overlay keeps the keyboard.
                    if me.upgrade().is_some_and(|p| !p.read(cx).overlay.as_ref().is_some_and(|o| o.read(cx).open)) {
                        super::overlay::give_keys(&label);
                    }
                });
            }
            #[cfg(not(target_os = "macos"))]
            let _ = view.set_bounds(fill(window));
            page.view = Some(view);
            page._context = context;
            #[cfg(windows)]
            crate::overlay::host::changed();
        }
        Err(e) => {
            vector_core::log_warn!("[MiniApp] window failed: {e}");
            emit(Event::Failed(failed, e));
            window.remove_window();
        }
    });
    Ok(())
}

pub fn player(spec: PlayerSpec) -> Result<(), String> {
    on_ui(move |cx| {
        let label = spec.label;
        if let Some(handle) = OPEN.with(|o| o.borrow().get(label).copied()) {
            let done = handle.update(cx, |page, window, _| {
                if let Some(v) = &page.view {
                    let _ = v.load_url(&spec.url);
                }
                if !spec.hidden {
                    window.set_window_title(&spec.title);
                    window.resize(size(px(spec.size.0), px(spec.size.1)));
                    window.activate_window();
                }
            });
            if done.is_ok() {
                return;
            }
        }
        if let Err(e) = build_player(spec, cx) {
            vector_core::log_warn!("[Player] window failed: {e}");
            emit(Event::Failed(label.into(), e));
        }
    })
}

fn build_player(spec: PlayerSpec, cx: &mut App) -> Result<(), String> {
    let label = spec.label;
    let opts = WindowOptions {
        titlebar: Some(TitlebarOptions { title: Some(spec.title.clone().into()), ..Default::default() }),
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size(px(spec.size.0), px(spec.size.1)), cx))),
        show: !spec.hidden,
        focus: !spec.hidden,
        ..Default::default()
    };
    let handle = cx
        .open_window(opts, |window, cx| {
            let laid = Cell::new((f32::from(window.viewport_size().width), f32::from(window.viewport_size().height)));
            cx.new(|cx| {
                cx.on_release(move |_, _| {
                    OPEN.with(|o| o.borrow_mut().remove(label));
                    emit(Event::Closed(label.into()));
                })
                .detach();
                Page {
                    view: None,
                    _context: None,
                    farewell: String::new(),
                    leaving: Cell::new(true),
                    laid,
                    closing: Cell::new(false),
                    #[cfg(target_os = "macos")]
                    overlay: None,
                    #[cfg(target_os = "macos")]
                    native: false,
                }
            })
        })
        .map_err(|e| e.to_string())?;
    let _ = handle.update(cx, |_, window, cx| {
        let me = cx.entity().downgrade();
        window.on_window_should_close(cx, move |_, cx| me.upgrade().is_none_or(|page| !page.read(cx).held()));
        if !spec.hidden {
            window.activate_window();
        }
    });
    OPEN.with(|o| o.borrow_mut().insert(label.into(), handle));
    let make = move |p: Result<(Parent, wry::Rect), String>| {
        let (parent, bounds) = p?;
        let page = spec.url.clone();
        WebViewBuilder::new()
            .with_incognito(true)
            .with_autoplay(true)
            .with_initialization_script_for_main_only(super::PLAYER_SHIM.to_string(), true)
            .with_ipc_handler(|request| emit(Event::Player(request.into_body())))
            .with_navigation_handler(move |url| super::player_may_load(&url, &page))
            .with_new_window_req_handler(|url, _| {
                emit(Event::Browse(url));
                wry::NewWindowResponse::Deny
            })
            .with_bounds(bounds)
            .with_url(&spec.url)
            .build_as_child(&parent)
            .map_err(|e| e.to_string())
    };
    outside_app(handle, cx, parent, make, move |page, made, window, _| match made {
        Ok(view) => {
            if page.closing.get() {
                drop(view);
                return window.remove_window();
            }
            let _ = view.set_bounds(fill(window));
            page.view = Some(view);
        }
        Err(e) => {
            vector_core::log_warn!("[Player] window failed: {e}");
            emit(Event::Failed(label.into(), e));
            window.remove_window();
        }
    });
    Ok(())
}

/// The player page at `url` in a webview below `window`'s drawing, shown where it paints the
/// hole for [`super::INLINE_VIEW`]; one at a time, the next loading in its place.
#[cfg(target_os = "macos")]
pub fn inline(url: String, window: gpui::AnyWindowHandle) -> Result<(), String> {
    on_ui(move |cx| {
        let reused = INLINE.with(|i| match &*i.borrow() {
            Some((view, w)) if *w == window => view.load_url(&url).is_ok(),
            _ => false,
        });
        if reused {
            return;
        }
        drop_inline(cx);
        let made = window.update(cx, |_, w, _| -> Result<wry::WebView, String> {
            let page = url.clone();
            let view = WebViewBuilder::new()
                .with_incognito(true)
                .with_autoplay(true)
                .with_focused(false)
                .with_initialization_script_for_main_only(super::PLAYER_SHIM.to_string(), true)
                .with_ipc_handler(|request| emit(Event::Inline(request.into_body())))
                .with_navigation_handler(move |u| super::player_may_load(&u, &page))
                .with_new_window_req_handler(|u, _| {
                    emit(Event::Browse(u));
                    wry::NewWindowResponse::Deny
                })
                .with_bounds(wry::Rect {
                    position: wry::dpi::LogicalPosition::new(0., 0.).into(),
                    size: wry::dpi::LogicalSize::new(640., 360.).into(),
                })
                .with_url(&url)
                .build_as_child(w)
                .map_err(|e| e.to_string())?;
            {
                use wry::WebViewExtMacOS;
                let wk = view.webview();
                w.attach_native_view(super::INLINE_VIEW, objc2::rc::Retained::as_ptr(&wk) as *mut std::ffi::c_void);
            }
            w.refresh();
            Ok(view)
        });
        match made.map_err(|e| e.to_string()).and_then(|m| m) {
            Ok(view) => INLINE.with(|i| *i.borrow_mut() = Some((view, window))),
            Err(e) => {
                vector_core::log_warn!("[Player] inline failed: {e}");
                emit(Event::Failed(super::INLINE.into(), e));
            }
        }
    })
}

/// The player page at `url` composited below `window`'s drawing, shown where it paints the hole
/// for [`super::INLINE_VIEW`]; one at a time, the next loading in its place.
#[cfg(windows)]
pub fn inline(url: String, window: gpui::AnyWindowHandle) -> Result<(), String> {
    on_ui(move |cx| {
        let reused = INLINE.with(|i| match &*i.borrow() {
            Some((player, w)) if *w == window => {
                player.load(url.clone());
                true
            }
            _ => false,
        });
        if reused {
            return;
        }
        drop_inline(cx);
        let made = window.update(cx, |_, w, _| -> Result<std::rc::Rc<inline_win::Player>, String> {
            use raw_window_handle::{HasWindowHandle, RawWindowHandle};
            let hwnd = match w.window_handle().map_err(|e| e.to_string())?.as_raw() {
                RawWindowHandle::Win32(h) => h.hwnd.get(),
                _ => return Err(crate::t::miniapp_unsupported().to_string()),
            };
            let player = inline_win::Player::open(url.clone(), hwnd);
            w.attach_composited_view(super::INLINE_VIEW, player.clone());
            w.refresh();
            Ok(player)
        });
        match made.map_err(|e| e.to_string()).and_then(|m| m) {
            Ok(player) => INLINE.with(|i| *i.borrow_mut() = Some((player, window))),
            Err(e) => {
                vector_core::log_warn!("[Player] inline failed: {e}");
                emit(Event::Failed(super::INLINE.into(), e));
            }
        }
    })
}

/// Takes the inline player out of its window and drops it.
fn drop_inline(cx: &mut App) -> bool {
    let Some((view, window)) = INLINE.with(|i| i.borrow_mut().take()) else { return false };
    let _ = window.update(cx, |_, w, _| {
        w.detach_native_view(super::INLINE_VIEW);
        w.refresh();
    });
    #[cfg(windows)]
    view.close();
    drop(view);
    true
}

pub fn open(spec: Spec) -> Result<(), String> {
    on_ui(move |cx| {
        let label = spec.label.clone();
        if let Err(e) = build(spec, cx) {
            vector_core::log_warn!("[MiniApp] window failed: {e}");
            emit(Event::Failed(label, e));
        }
    })
}

fn with(label: String, f: impl FnOnce(&mut Page, &mut Window, &mut App) + Send + 'static) {
    let _ = on_ui(move |cx| {
        let Some(handle) = OPEN.with(|o| o.borrow().get(&label).copied()) else { return };
        let _ = handle.update(cx, |page, window, cx| f(page, window, cx));
    });
}

/// Runs `f` on GPUI's thread.
#[cfg(target_os = "macos")]
pub(super) fn on_app(f: impl FnOnce(&mut App) + Send + 'static) {
    let _ = on_ui(f);
}

/// Puts an overlay in each open game's window and takes it out of the rest: whether any is up.
/// The overlay a game's own window carries, which is no window root.
#[cfg(target_os = "macos")]
pub fn overlay_of(window: gpui::AnyWindowHandle, cx: &App) -> Option<gpui::Entity<crate::overlay::Overlay>> {
    window.downcast::<Page>()?.read(cx).ok()?.overlay.clone()
}

#[cfg(target_os = "macos")]
pub(super) fn overlays(games: Vec<crate::overlay::Game>, cx: &mut App) -> bool {
    let open: Vec<(String, WindowHandle<Page>)> = OPEN.with(|o| o.borrow().iter().map(|(l, h)| (l.clone(), *h)).collect());
    let mut any = false;
    for (label, handle) in open {
        let game = games.iter().find(|g| g.label == label).cloned();
        super::overlay::arm(&label, game.is_some());
        let _ = handle.update(cx, |page, window, cx| {
            match (game, page.overlay.clone()) {
                (Some(game), Some(o)) => o.update(cx, |o, cx| {
                    if o.game != game {
                        o.game = game;
                        cx.notify();
                    }
                }),
                (Some(game), None) => {
                    let o = cx.new(|cx| crate::overlay::Overlay::new(game, cx));
                    let host = std::rc::Rc::new(super::overlay::MacHost { label: label.clone() });
                    o.update(cx, |o, _| o.set_host(host));
                    page.overlay = Some(o);
                    let replay = crate::overlay::saved().borrow().replay.clone();
                    crate::capture::configure(&label, &replay);
                    cx.notify();
                }
                (None, Some(o)) => {
                    // Turned off with its game still up: shut first, so the page resumes.
                    o.update(cx, |o, cx| o.set_open(false, window, cx));
                    page.overlay = None;
                    crate::capture::stop(&label);
                    cx.notify();
                }
                (None, None) => {}
            }
            crate::overlay::front::set(&label, page.overlay.is_some() && window.is_window_active());
            any |= page.overlay.is_some();
        });
    }
    any
}

/// A shortcut caught before game `label`'s page: [`crate::overlay::keys`]'s `which`.
#[cfg(target_os = "macos")]
pub(super) fn overlay_key(label: String, which: usize) {
    with(label, move |page, window, cx| {
        let key = crate::overlay::keys().get(which).map(|(k, _)| *k);
        if let (Some(o), Some(key)) = (page.overlay.clone(), key) {
            o.update(cx, |o, cx| o.key(key, window, cx));
        }
    });
}

/// Puts an overlay over each open game's window and takes it off the rest: whether any is up.
#[cfg(windows)]
pub(super) fn overlays(games: Vec<crate::overlay::Game>, cx: &mut App) -> bool {
    let open: Vec<(String, WindowHandle<Page>)> = OPEN.with(|o| o.borrow().iter().map(|(l, h)| (l.clone(), *h)).collect());
    let mut any = false;
    for (label, handle) in open {
        let game = games.iter().find(|g| g.label == label).cloned();
        match (game, super::overlay::has(&label)) {
            (Some(game), Some(o)) => {
                let _ = o.update(cx, |o, _, cx| {
                    if o.game != game {
                        o.game = game;
                        cx.notify();
                    }
                });
            }
            (Some(game), None) => {
                let _ = handle.update(cx, |page, window, cx| {
                    if let Some(view) = &page.view {
                        super::overlay::open(&label, view, game, window, cx);
                    }
                });
            }
            (None, Some(_)) => super::overlay::close(&label, cx),
            (None, None) => {}
        }
        any |= super::overlay::has(&label).is_some();
    }
    any
}

/// A shortcut caught before game `label`'s page: [`crate::overlay::keys`]'s `which`.
#[cfg(windows)]
pub(super) fn overlay_key(label: String, which: usize) {
    let _ = on_ui(move |cx| {
        let key = crate::overlay::keys().get(which).map(|(k, _)| *k);
        if let (Some(o), Some(key)) = (super::overlay::has(&label), key) {
            let _ = o.update(cx, |o, window, cx| o.key(key, window, cx));
        }
    });
}

pub fn focus(label: &str, navigate: Option<String>) {
    with(label.to_string(), move |page, window, _| {
        if let (Some(url), Some(v)) = (navigate, &page.view) {
            let _ = v.load_url(&url);
        }
        window.activate_window();
    });
}

pub fn eval(label: &str, js: String) {
    if label == super::INLINE {
        let _ = on_ui(move |_| {
            INLINE.with(|i| {
                if let Some((view, _)) = &*i.borrow() {
                    #[cfg(windows)]
                    view.eval(&js);
                    #[cfg(not(windows))]
                    let _ = view.evaluate_script(&js);
                }
            })
        });
        return;
    }
    with(label.to_string(), move |page, _, _| {
        if let Some(v) = &page.view {
            let _ = v.evaluate_script(&js);
        }
    });
}

/// Gone at once, with no farewell page: an account swap.
pub fn destroy(label: &str) {
    if label == super::INLINE {
        let _ = on_ui(|cx| {
            if drop_inline(cx) {
                emit(Event::Closed(super::INLINE.into()));
            }
        });
        return;
    }
    with(label.to_string(), |page, window, _| {
        if !page.held() {
            window.remove_window();
        }
    });
}

#[cfg(target_os = "macos")]
pub fn warm_soon() {
    static ASKED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    static ON: OnceLock<bool> = OnceLock::new();
    if !*ON.get_or_init(|| std::env::var_os("VECTOR_XDC_WARM").is_some_and(|v| v != "0"))
        || ASKED.swap(true, std::sync::atomic::Ordering::Relaxed)
    {
        return;
    }
    let _ = on_ui(|cx| {
        cx.spawn(async move |cx| {
            cx.background_executor().timer(Duration::from_millis(1500)).await;
            let _ = cx.update(|_| warm_webkit());
        })
        .detach();
    });
}

/// A webview made and dropped: WebKit sets up its process pool and default store once a process.
#[cfg(target_os = "macos")]
fn warm_webkit() {
    use objc2::msg_send;
    use objc2::runtime::{AnyClass, AnyObject};
    let (Some(config), Some(view)) = (AnyClass::get(c"WKWebViewConfiguration"), AnyClass::get(c"WKWebView")) else {
        return;
    };
    let at = std::time::Instant::now();
    // SAFETY: on the main thread; both classes are WebKit's, each object is released once.
    unsafe {
        let config: *mut AnyObject = msg_send![config, new];
        let frame = objc2_foundation::NSRect::ZERO;
        let made: *mut AnyObject = msg_send![view, alloc];
        let made: *mut AnyObject = msg_send![made, initWithFrame: frame, configuration: config];
        if !made.is_null() {
            let _: () = msg_send![made, release];
        }
        let _: () = msg_send![config, release];
    }
    log::debug!("webkit warmed in {:?}", at.elapsed());
}

pub fn close(label: &str) {
    with(label.to_string(), |page, window, cx| page.leave(window, cx));
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Blank(Option<u32>);

    impl Render for Blank {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
        }
    }

    #[gpui::test]
    fn a_webview_build_may_reenter_the_app(cx: &mut gpui::TestAppContext) {
        let handle = cx.add_window(|_, _| Blank(None));
        let reentry = cx.to_async();
        cx.update(|cx| {
            outside_app(
                handle,
                cx,
                |_| 1u32,
                // What WebView2's message pump does mid-build: run GPUI work that borrows the App.
                move |probed| reentry.update(|_| probed + 6),
                |view, made, _, _| view.0 = Some(made),
            )
        });
        cx.run_until_parked();
        assert_eq!(handle.update(cx, |view, _, _| view.0).unwrap(), Some(7));
    }
}
