//! Linux Mini App windows: WebKitGTK webviews in a process of their own, so the app never
//! loads WebKit and a crashed page takes only its windows down. Driven over stdin/stdout by
//! `miniapp/host_proc.rs`; it exits when the app closes the pipe.

#[cfg(not(target_os = "linux"))]
fn main() {}

// The app's side of the pipe uses parts this side doesn't.
#[cfg(target_os = "linux")]
#[path = "../miniapp/wire.rs"]
#[allow(dead_code)]
mod wire;

// The client's key tables: this side reads only the evdev ones.
#[cfg(target_os = "linux")]
#[path = "../overlay/keys.rs"]
#[allow(dead_code)]
mod keys;

#[cfg(target_os = "linux")]
#[path = "../headers.rs"]
#[allow(dead_code)]
mod headers;

#[cfg(target_os = "linux")]
#[path = "../capture/replay.rs"]
#[allow(dead_code)]
mod replay;

#[cfg(target_os = "linux")]
#[path = "../miniapp/input_layer.rs"]
mod input_layer;

#[cfg(target_os = "linux")]
#[path = "../miniapp/overlay_layer.rs"]
mod overlay_layer;

#[cfg(target_os = "linux")]
#[path = "../capture/cast_linux.rs"]
#[allow(dead_code)]
mod cast;

#[cfg(target_os = "linux")]
#[path = "../miniapp/pad_layout.rs"]
mod pad_layout;

#[cfg(target_os = "linux")]
#[path = "../miniapp/sound_priority.rs"]
mod sound_priority;

#[cfg(target_os = "linux")]
#[path = "../miniapp/program_host.rs"]
mod program_host;

#[cfg(target_os = "linux")]
fn main() {
    // The app asks whether this binary's libraries load at all, and can play sound.
    if std::env::args_os().nth(1).is_some_and(|a| a == "--probe") {
        std::process::exit(if has_sound() { 0 } else { 1 });
    }
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    if args.first().is_some_and(|a| a == "--pick") {
        std::process::exit(pick::run(&args[1..]));
    }
    host::run();
}

/// Whether WebKitGTK's GStreamer has the parts a page's sound needs. Distros can leave them out.
#[cfg(target_os = "linux")]
fn has_sound() -> bool {
    use std::ffi::{CStr, c_char, c_void};
    unsafe {
        // WebKitGTK has it loaded already.
        let lib = libc::dlopen(c"libgstreamer-1.0.so.0".as_ptr(), libc::RTLD_NOW);
        if lib.is_null() {
            return false;
        }
        let init = libc::dlsym(lib, c"gst_init".as_ptr());
        let find = libc::dlsym(lib, c"gst_element_factory_find".as_ptr());
        if init.is_null() || find.is_null() {
            return false;
        }
        let init: extern "C" fn(*mut c_void, *mut c_void) = std::mem::transmute(init);
        let find: extern "C" fn(*const c_char) -> *mut c_void = std::mem::transmute(find);
        init(std::ptr::null_mut(), std::ptr::null_mut());
        let needs: [&CStr; 4] = [c"appsrc", c"audioconvert", c"autoaudiosink", c"decodebin"];
        needs.iter().all(|name| !find(name.as_ptr()).is_null())
    }
}

/// `--pick <open|open-many|folder|save> <title> <accept> <cancel> <folder> <name> [<filter> <ext,ext>]…`:
/// a file chooser for Gamescope, which shows only windows of the game's own processes, so never
/// the system's. Prints what was picked, NUL after each.
#[cfg(target_os = "linux")]
mod pick {
    use std::ffi::OsString;
    use std::io::Write;
    use std::os::unix::ffi::OsStrExt;

    use gtk::prelude::*;

    pub fn run(args: &[OsString]) -> i32 {
        let [mode, title, accept, cancel, folder, name, filters @ ..] = args else { return 2 };
        if gtk::init().is_err() {
            return 2;
        }
        if let Some(settings) = gtk::Settings::default() {
            settings.set_gtk_application_prefer_dark_theme(true);
        }
        let text = |s: &OsString| s.to_string_lossy().into_owned();
        let action = match text(mode).as_str() {
            "folder" => gtk::FileChooserAction::SelectFolder,
            "save" => gtk::FileChooserAction::Save,
            _ => gtk::FileChooserAction::Open,
        };
        let dialog = gtk::FileChooserDialog::new(Some(&text(title)), None::<&gtk::Window>, action);
        dialog.add_button(&text(cancel), gtk::ResponseType::Cancel);
        dialog.add_button(&text(accept), gtk::ResponseType::Accept);
        dialog.set_select_multiple(mode == "open-many");
        if !folder.is_empty() {
            dialog.set_current_folder(folder);
        }
        if action == gtk::FileChooserAction::Save {
            dialog.set_current_name(&*text(name));
            dialog.set_do_overwrite_confirmation(true);
        }
        for pair in filters.chunks_exact(2) {
            let filter = gtk::FileFilter::new();
            filter.set_name(Some(&text(&pair[0])));
            for ext in text(&pair[1]).split(',') {
                let either: String = ext.chars().map(|c| if c.is_ascii_alphabetic() { format!("[{}{}]", c.to_ascii_lowercase(), c.to_ascii_uppercase()) } else { c.to_string() }).collect();
                filter.add_pattern(&format!("*.{either}"));
            }
            dialog.add_filter(filter);
        }
        dialog.fullscreen();
        if dialog.run() != gtk::ResponseType::Accept {
            return 1;
        }
        let mut out = std::io::stdout().lock();
        for path in dialog.filenames() {
            if out.write_all(path.as_os_str().as_bytes()).and_then(|()| out.write_all(b"\0")).is_err() {
                return 2;
            }
        }
        0
    }
}

#[cfg(target_os = "linux")]
mod host {
    use std::cell::{Cell, RefCell};
    use std::collections::HashMap;
    use std::rc::Rc;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicU64, Ordering};

    use gtk::glib;
    use gtk::prelude::*;
    use wry::http::{Request, Response};
    use wry::{RequestAsyncResponder, WebContext, WebViewBuilder, WebViewBuilderExtUnix, WebViewExtUnix};

    use crate::overlay_layer;
    use crate::pad_layout;
    use crate::program_host;
    use crate::sound_priority;
    use crate::wire::{self, FromHost, Open, ToHost};

    const CRASHED: &str = "Mini App Crashed Unexpectedly";

    struct Window {
        window: gtk::Window,
        view: wry::WebView,
        /// An isolated app's data store; it must outlive the view.
        _context: Option<WebContext>,
        /// Whether Vector's overlay goes over the page (Mini Apps only, not players).
        overlaid: bool,
        layer: RefCell<Option<Rc<overlay_layer::Layer>>>,
    }

    thread_local! {
        static OPEN: RefCell<HashMap<String, Window>> = RefCell::new(HashMap::new());
        static SHARED: std::cell::Cell<*mut WebContext> = const { std::cell::Cell::new(std::ptr::null_mut()) };
    }

    /// The store every non-isolated app shares: the Tauri client's (its webviews default to
    /// app_local_data_dir), so their storage carries over between the clients.
    fn shared_context() -> &'static mut WebContext {
        SHARED.with(|c| {
            if c.get().is_null() {
                let dir = dirs::data_local_dir().map(|d| d.join("io.vectorapp"));
                c.set(Box::into_raw(Box::new(WebContext::new(dir))));
            }
            // SAFETY: leaked once on the GTK thread; each builder's borrow ends at its build.
            unsafe { &mut *c.get() }
        })
    }

    static OUT: Mutex<Option<std::io::Stdout>> = Mutex::new(None);
    static PENDING: Mutex<Option<HashMap<u64, RequestAsyncResponder>>> = Mutex::new(None);
    static NEXT: AtomicU64 = AtomicU64::new(1);

    fn send(msg: &FromHost, body: &[u8]) {
        if let Ok(mut out) = OUT.lock()
            && let Some(out) = out.as_mut()
            && wire::write(&mut out.lock(), msg, body).is_err()
        {
            std::process::exit(0);
        }
    }

    fn warn(what: &str) {
        eprintln!("[MiniApp host] {what}");
    }

    /// Before GTK or any thread starts, as the desktop client does.
    fn webkit_env() {
        let user_chose = std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_some()
            || std::env::var_os("WEBKIT_DMABUF_RENDERER_FORCE_SHM").is_some();
        // SAFETY: single-threaded here; the getters read the linked WebKitGTK's version.
        unsafe {
            if !user_chose {
                // DMA-BUF hand-off garbles on some GPUs. Shared memory avoids it; with the renderer
                // off instead, a page that captures the mouse is never painted again.
                let webkit = (webkit2gtk::ffi::webkit_get_major_version(), webkit2gtk::ffi::webkit_get_minor_version());
                if webkit >= (2, 44) {
                    std::env::set_var("WEBKIT_DMABUF_RENDERER_FORCE_SHM", "1");
                } else {
                    std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
                }
            }
            // WebKitGTK keeps SharedArrayBuffer off even in a cross-origin isolated page unless JSC enables it.
            std::env::set_var("JSC_useSharedArrayBuffer", "1");
        }
    }

    pub fn run() {
        webkit_env();
        if let Err(e) = gtk::init() {
            warn(&format!("GTK unavailable: {e}"));
            std::process::exit(2);
        }
        *OUT.lock().unwrap_or_else(|e| e.into_inner()) = Some(std::io::stdout());
        program_host::init(send);
        *PENDING.lock().unwrap_or_else(|e| e.into_inner()) = Some(HashMap::new());
        let ctx = glib::MainContext::default();
        std::thread::Builder::new()
            .name("miniapp-pipe".into())
            .spawn(move || {
                let mut input = std::io::stdin().lock();
                while let Ok((msg, body)) = wire::read::<ToHost>(&mut input) {
                    if let ToHost::Reply { id, status, headers } = msg {
                        reply(id, status, headers, body);
                        continue;
                    }
                    ctx.invoke(move || handle(msg));
                }
                std::process::exit(0);
            })
            .expect("pipe thread");
        gtk::main();
    }

    fn reply(id: u64, status: u16, headers: Vec<(String, String)>, body: Vec<u8>) {
        let Some(responder) = PENDING.lock().ok().and_then(|mut p| p.as_mut()?.remove(&id)) else { return };
        let mut r = Response::builder().status(status);
        for (k, v) in headers {
            r = r.header(k, v);
        }
        match r.body(body) {
            Ok(r) => responder.respond(r),
            Err(_) => responder.respond(Response::builder().status(500).body(Vec::new()).unwrap()),
        }
    }

    fn handle(msg: ToHost) {
        match msg {
            ToHost::Open(spec) => {
                let label = spec.label.clone();
                if let Err(error) = build(spec) {
                    warn(&format!("window failed: {error}"));
                    send(&FromHost::Failed { label, error }, &[]);
                }
            }
            ToHost::Player { label, title, url, size, init, hidden } => player(label, title, url, size, init, hidden),
            ToHost::Focus { label, navigate } => with(&label, |o| {
                if let Some(url) = navigate {
                    let _ = o.view.load_url(&url);
                }
                // Gamescope ignores activation and shows its newest window.
                if std::env::var_os("GAMESCOPE_WAYLAND_DISPLAY").is_some() { // i18n-exempt: environment name
                    o.window.hide();
                }
                o.window.show();
                o.window.present();
            }),
            ToHost::Eval { label, js } => with(&label, |o| {
                let _ = o.view.evaluate_script(&js);
            }),
            ToHost::Destroy { label } => {
                if let Some(w) = window_of(&label) {
                    unsafe { w.destroy() };
                }
            }
            ToHost::Close { label } => {
                if let Some(w) = window_of(&label) {
                    w.close();
                }
            }
            ToHost::Reply { .. } => {}
            ToHost::Program { label, xid, frame, front, under } => {
                if program_host::on_x11() {
                    program_host::place(&label, xid, frame, front, under, send);
                }
            }
            ToHost::ProgramGone { label } => program_host::gone(&label),
            ToHost::CastToken { label, token } => program_host::cast_token(&label, token),
            ToHost::Overlay { label, shm, keys } if program_host::layer(&label).is_some() => {
                if let Some(l) = program_host::layer(&label) {
                    l.configure(shm, keys);
                }
                program_host::keys_changed(&label);
            }
            ToHost::OverlayFrame { label, size, scale, damage, ink } if program_host::layer(&label).is_some() => {
                if let Some(l) = program_host::layer(&label) {
                    l.frame(size, scale, damage, ink, send);
                }
            }
            ToHost::OverlayInput { label, open } if program_host::layer(&label).is_some() => {
                if open {
                    program_host::rezoom();
                }
                if let Some(l) = program_host::layer(&label) {
                    l.input(open);
                }
            }
            ToHost::Cursor { label, at } if program_host::layer(&label).is_some() => {
                if let Some(l) = program_host::layer(&label) {
                    l.point(at);
                }
            }
            ToHost::Replay { label, spec } if program_host::layer(&label).is_some() => program_host::replay(&label, spec),
            ToHost::SaveClip { id, label, path } if program_host::layer(&label).is_some() => program_host::save_clip(&label, path, move |r| saved(id, r)),
            ToHost::Screenshot { id, label, path } if program_host::layer(&label).is_some() => program_host::screenshot(&label, path, move |r| saved(id, r)),
            ToHost::Overlay { label, shm, keys } => with(&label, |o| {
                if !o.overlaid {
                    return;
                }
                let mut layer = o.layer.borrow_mut();
                let l = layer.get_or_insert_with(|| overlay_layer::attach_page(&label, &o.view.webview(), &o.window, send));
                l.configure(shm, keys);
            }),
            ToHost::OverlayFrame { label, size, scale, damage, ink } => {
                let mut shown = false;
                with(&label, |o| {
                    if let Some(l) = o.layer.borrow().as_ref() {
                        l.frame(size, scale, damage, ink, send);
                        shown = true;
                    }
                });
                if !shown {
                    send(&FromHost::OverlayShown { label }, &[]);
                }
            }
            ToHost::OverlayInput { label, open } => with(&label, |o| {
                if let Some(l) = o.layer.borrow().as_ref() {
                    l.input(open);
                }
            }),
            ToHost::OverlayPress { label, area } => with(&label, |o| {
                if let Some(l) = o.layer.borrow().as_ref() {
                    l.press_area(area);
                }
            }),
            ToHost::Cursor { label, at } => with(&label, |o| {
                if let Some(l) = o.layer.borrow().as_ref() {
                    l.point(at);
                }
            }),
            ToHost::OverlayGone { label } => with(&label, |o| {
                if let Some(l) = o.layer.borrow_mut().take() {
                    l.retire(o.view.webview());
                }
            }),
            ToHost::Replay { label, spec } => with(&label, |o| {
                if let Some(l) = o.layer.borrow().as_ref() {
                    l.replay(spec, o.view.webview());
                }
            }),
            ToHost::SaveClip { id, label, path } => {
                let mut layer = None;
                with(&label, |o| layer = o.layer.borrow().clone());
                match layer {
                    Some(l) => l.save_clip(path, move |r| saved(id, r)),
                    None => saved(id, Err("no game window".into())),
                }
            }
            ToHost::Screenshot { id, label, path } => {
                let mut view = None;
                with(&label, |o| view = Some(o.view.webview()));
                match view {
                    Some(v) => overlay_layer::screenshot(&v, path, move |r| saved(id, r)),
                    None => saved(id, Err("no game window".into())),
                }
            }
        }
    }

    fn saved(id: u64, r: Result<u32, String>) {
        let (secs, error) = match r {
            Ok(s) => (s, None),
            Err(e) => (0, Some(e)),
        };
        send(&FromHost::Saved { id, secs, error }, &[]);
    }

    /// Held apart from the table: destroying a window takes it out of the table at once.
    fn window_of(label: &str) -> Option<gtk::Window> {
        OPEN.with(|o| o.borrow().get(label).map(|open| open.window.clone()))
    }

    fn with(label: &str, f: impl FnOnce(&Window)) {
        OPEN.with(|o| {
            if let Some(open) = o.borrow().get(label) {
                f(open);
            }
        })
    }

    fn serve(label: wry::WebViewId, request: Request<Vec<u8>>, responder: RequestAsyncResponder) {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        if let Ok(mut p) = PENDING.lock()
            && let Some(p) = p.as_mut()
        {
            p.insert(id, responder);
        }
        let (parts, body) = request.into_parts();
        let headers = parts
            .headers
            .iter()
            .filter_map(|(k, v)| Some((k.to_string(), v.to_str().ok()?.to_string())))
            .collect();
        let msg = FromHost::Serve {
            id,
            label: label.to_string(),
            method: parts.method.to_string(),
            uri: parts.uri.to_string(),
            headers,
        };
        send(&msg, &body);
    }

    fn build(spec: Open) -> Result<(), String> {
        let window = gtk::Window::new(gtk::WindowType::Toplevel);
        window.set_title(&spec.title);
        window.set_default_size(480, 640);
        window.set_size_request(320, 480);
        let body = gtk::Box::new(gtk::Orientation::Vertical, 0);
        window.add(&body);
        fill_under_gamescope(&window, &body, &spec.title);
        let (own_scheme, own_host) = origin(&spec.url);
        let ipc_label = spec.label.clone();
        let mut context = spec.isolated.as_ref().map(|i| WebContext::new(Some(i.data_dir.clone())));
        let web_context = match context.as_mut() {
            Some(c) => c,
            None => shared_context(),
        };
        // A scheme belongs to its context, so the shared one has a single handler for every
        // window, told apart by the view that asks.
        let serving = web_context.is_custom_protocol_registered("webxdc");
        let mut builder = WebViewBuilder::new_with_web_context(web_context).with_id(&spec.label);
        if !serving {
            builder = builder.with_asynchronous_custom_protocol("webxdc".into(), serve);
        }
        let blank_first = spec.isolated.is_some();
        builder = builder
            .with_initialization_script_for_main_only(spec.init.clone(), false)
            .with_initialization_script_for_main_only(pad_layout::script(), false)
            .with_ipc_handler(move |request| {
                send(&FromHost::Ipc { label: ipc_label.clone(), body: request.into_body() }, &[]);
            })
            .with_navigation_handler(move |url| {
                let ok = origin(&url) == (own_scheme.clone(), own_host.clone()) || (blank_first && url == "about:blank");
                if !ok {
                    warn(&format!("blocked navigation to {url}"));
                }
                ok
            })
            .with_devtools(cfg!(debug_assertions))
            .with_url(if blank_first { "about:blank" } else { &spec.url });
        if let Some((host, port)) = spec.proxy.as_ref().filter(|_| !blank_first) {
            builder = builder.with_proxy_config(wry::ProxyConfig::Socks5(wry::ProxyEndpoint {
                host: host.clone(),
                port: port.to_string(),
            }));
        }
        let view = builder.build_gtk(&body).map_err(|e| e.to_string())?;
        free_when_destroyed(&view);
        overlay_layer::mend_partial_draws(&view.webview());
        raise_sound(&view);
        text_menu_only(&view);
        // Blank first: the null proxy, with this origin exempt, must be in place before the app runs.
        if let Some(i) = &spec.isolated {
            use webkit2gtk::{NetworkProxyMode, NetworkProxySettings, WebContextExt, WebViewExt, WebsiteDataManagerExt};
            let inner = view.webview();
            vector_media::miniapps::isolated::enable_web_storage(&inner);
            let Some(manager) = inner.context().and_then(|c| c.website_data_manager()) else {
                unsafe { window.destroy() };
                return Err("could not isolate the Mini App's network".into());
            };
            let hosts: Vec<&str> = i.bypass.iter().map(String::as_str).collect();
            let mut settings = NetworkProxySettings::new(Some(i.sink.as_str()), &hosts);
            manager.set_network_proxy_settings(NetworkProxyMode::Custom, Some(&mut settings));
            view.load_url(&i.boot_url).map_err(|e| e.to_string())?;
        }

        // A crashed page would leave a blank window: it goes, and the app says why.
        {
            use webkit2gtk::WebViewExt;
            let label = spec.label.clone();
            let w = window.clone();
            view.webview().connect_web_process_terminated(move |_, _| {
                send(&FromHost::Failed { label: label.clone(), error: CRASHED.into() }, &[]);
                unsafe { w.destroy() };
            });
        }

        // A first close leaves the page instead, so unload handlers can send a last update.
        let leaving = Rc::new(Cell::new(false));
        let label = spec.label.clone();
        let farewell = spec.farewell.clone();
        window.connect_delete_event(move |w, _| {
            if leaving.replace(true) {
                return glib::Propagation::Proceed;
            }
            with(&label, |open| {
                let _ = open.view.load_url(&farewell);
            });
            w.hide();
            let w = w.clone();
            // Destroyed outright: a second close is dropped while anything holds a grab.
            glib::timeout_add_local_once(std::time::Duration::from_millis(300), move || {
                unsafe { w.destroy() };
            });
            glib::Propagation::Stop
        });
        let label = spec.label.clone();
        window.connect_is_active_notify(move |w| send(&FromHost::Front { label: label.clone(), on: w.is_active() }, &[]));
        let label = spec.label.clone();
        window.connect_destroy(move |_| {
            OPEN.with(|o| o.borrow_mut().remove(&label));
            send(&FromHost::Closed { label: label.clone() }, &[]);
        });
        window.show_all();
        window.present();
        OPEN.with(|o| {
            o.borrow_mut().insert(spec.label, Window { window, view, _context: context, overlaid: true, layer: RefCell::new(None) })
        });
        Ok(())
    }

    fn player(label: String, title: String, url: String, size: (f32, f32), init: String, hidden: bool) {
        let reused = OPEN.with(|o| match o.borrow().get(&label) {
            Some(open) => {
                let _ = open.view.load_url(&url);
                if !hidden {
                    open.window.set_title(&title);
                    open.window.resize(size.0 as i32, size.1 as i32);
                    open.window.present();
                }
                true
            }
            None => false,
        });
        if reused {
            return;
        }
        if let Err(error) = build_player(&label, &title, &url, size, init, hidden) {
            warn(&format!("player window failed: {error}"));
            send(&FromHost::Failed { label, error }, &[]);
        }
    }

    /// Its own ephemeral context: no Mini App's null proxy, and nothing kept between plays.
    /// A hidden one is realised but never mapped: its page runs, nothing shows.
    fn build_player(label: &str, title: &str, url: &str, size: (f32, f32), init: String, hidden: bool) -> Result<(), String> {
        let window = gtk::Window::new(gtk::WindowType::Toplevel);
        window.set_title(title);
        window.set_default_size(size.0 as i32, size.1 as i32);
        let body = gtk::Box::new(gtk::Orientation::Vertical, 0);
        window.add(&body);
        if !hidden {
            fill_under_gamescope(&window, &body, title);
        }
        let own = origin(url);
        let view = WebViewBuilder::new()
            .with_incognito(true)
            .with_autoplay(true)
            .with_initialization_script_for_main_only(init, true)
            .with_ipc_handler(|request| send(&FromHost::Player { body: request.into_body() }, &[]))
            // The page, and the provider frame it embeds: nothing else loads.
            .with_navigation_handler(move |url| origin(&url) == own || provider_frame(&url))
            .with_new_window_req_handler(|url, _| {
                send(&FromHost::Browse { url }, &[]);
                wry::NewWindowResponse::Deny
            })
            .with_url(url)
            .build_gtk(&body)
            .map_err(|e| e.to_string())?;
        free_when_destroyed(&view);
        overlay_layer::mend_partial_draws(&view.webview());
        let gone = label.to_string();
        window.connect_destroy(move |_| {
            OPEN.with(|o| o.borrow_mut().remove(&gone));
            send(&FromHost::Closed { label: gone.clone() }, &[]);
        });
        if hidden {
            body.show_all();
            window.realize();
        } else {
            window.show_all();
            window.present();
        }
        OPEN.with(|o| o.borrow_mut().insert(label.into(), Window { window, view, _context: None, overlaid: false, layer: RefCell::new(None) }));
        Ok(())
    }

    /// Gamescope draws no title bar and only scales a small window up, so there the window
    /// fills the screen and carries its own way out, above the page rather than over it.
    fn fill_under_gamescope(window: &gtk::Window, body: &gtk::Box, title: &str) {
        if std::env::var_os("GAMESCOPE_WAYLAND_DISPLAY").is_none() {
            return;
        }
        let bar = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let name = gtk::Label::new(Some(title));
        name.set_ellipsize(gtk::pango::EllipsizeMode::End);
        name.set_margin_start(12);
        bar.pack_start(&name, false, false, 0);
        let close = gtk::Button::with_label("\u{2715}"); // i18n-exempt: a symbol
        close.set_size_request(56, 36);
        close.set_can_focus(false);
        let w = window.clone();
        close.connect_clicked(move |_| w.close());
        bar.pack_end(&close, false, false, 0);
        body.pack_start(&bar, false, false, 0);
        let css = gtk::CssProvider::new();
        // i18n-exempt: style sheet
        let style = b"#game-bar{background:#0a0a0a;border-bottom:1px solid #1c1c1c}#game-bar label{color:#d0d0d0}#game-bar button{background:none;border:none;border-radius:0;box-shadow:none;text-shadow:none;color:#d0d0d0}#game-bar button:active{background:#c42b1c;color:#fff}";
        if css.load_from_data(style).is_ok() {
            bar.set_widget_name("game-bar");
            for widget in [bar.upcast_ref::<gtk::Widget>(), name.upcast_ref(), close.upcast_ref()] {
                widget.style_context().add_provider(&css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
            }
        }
        window.fullscreen();
    }

    /// The browser's menu only for text: over a game it offers Back and Reload. The page has
    /// its right-click before any menu is asked for.
    fn text_menu_only(view: &wry::WebView) {
        use webkit2gtk::{HitTestResultExt, WebViewExt};
        view.webview().connect_context_menu(|_, _, _, hit| !(hit.context_is_editable() || hit.context_is_selection()));
    }

    /// Each time the page starts to sound, and once more for threads made just after, such as a
    /// reverb's.
    fn raise_sound(view: &wry::WebView) {
        use webkit2gtk::WebViewExt;
        view.webview().connect_is_playing_audio_notify(|v| {
            if v.is_playing_audio() {
                sound_priority::raise();
                glib::timeout_add_seconds_local_once(3, sound_priority::raise);
            }
        });
    }

    /// wry's IPC closure holds the view, which holds the closure's content manager: the ring
    /// keeps a closed window's page and web process alive until the handler comes off.
    fn free_when_destroyed(view: &wry::WebView) {
        view.webview().connect_destroy(|w| {
            use webkit2gtk::WebViewExt;
            use webkit2gtk::glib::{gobject_ffi, prelude::*, subclass::SignalId, translate::IntoGlib};
            let Some(manager) = w.user_content_manager() else { return };
            let Some(signal) = SignalId::lookup("script-message-received", manager.type_()) else { return };
            // SAFETY: a live object, matched by signal alone, so no pointer is compared.
            unsafe {
                gobject_ffi::g_signal_handlers_disconnect_matched(
                    manager.as_ptr().cast(),
                    gobject_ffi::G_SIGNAL_MATCH_ID,
                    signal.into_glib(),
                    0,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                );
            }
        });
    }

    /// A YouTube or SoundCloud embed over https: the frame a player page holds.
    fn provider_frame(url: &str) -> bool {
        url::Url::parse(url).is_ok_and(|u| u.scheme() == "https" && matches!(u.host_str(), Some("www.youtube-nocookie.com" | "w.soundcloud.com")))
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
}
