//! Mini App windows on Linux, hosted by `vector-app-miniapp` beside the app: WebKitGTK and
//! GTK load there, on first open, and never here. Its `webxdc://` requests are answered here,
//! where the packages live.

use std::collections::HashMap;
use std::io::BufWriter;
use std::process::{ChildStdin, Command, Stdio};
use std::sync::{Mutex, OnceLock};

use super::wire::{self, FromHost, ToHost};
use super::{Event, PlayerSpec, Spec};

struct Host {
    stdin: BufWriter<ChildStdin>,
    /// Open windows, with the loopback host an isolated one holds.
    open: HashMap<String, Option<u64>>,
    generation: u64,
}

static HOST: Mutex<Option<Host>> = Mutex::new(None);
/// Programs' overlays: a host of their own on X11 (XWayland under Wayland), where windows can
/// sit over another app's and keys can be taken globally.
static PROGRAMS: Mutex<Option<Host>> = Mutex::new(None);

fn host_for(msg: &ToHost) -> &'static Mutex<Option<Host>> {
    if msg.label().is_some_and(crate::programs::is_program) { &PROGRAMS } else { &HOST }
}
static EVENTS: OnceLock<Box<dyn Fn(Event) + Send + Sync>> = OnceLock::new();

pub fn start(events: impl Fn(Event) + Send + Sync + 'static) {
    let _ = EVENTS.set(Box::new(events));
}

fn emit(e: Event) {
    if let Some(f) = EVENTS.get() {
        f(e);
    }
}

/// Sends to the host. A window being opened is registered first, starting the host if need
/// be; anything else is dropped while no host runs.
fn post(msg: &ToHost, body: &[u8], opening: Option<(&str, Option<u64>)>) -> Result<(), String> {
    let slot = host_for(msg);
    let mut host = slot.lock().map_err(|_| "Mini App host lock poisoned".to_string())?; // i18n-exempt: developer error
    if host.is_none() {
        if opening.is_none() {
            return Ok(());
        }
        *host = Some(launch(std::ptr::eq(slot, &PROGRAMS))?);
    }
    let h = host.as_mut().expect("host set above");
    if let Some((label, isolated)) = opening {
        h.open.insert(label.to_string(), isolated);
    }
    wire::write(&mut h.stdin, msg, body).map_err(|e| format!("Mini App host unreachable: {e}")) // i18n-exempt: developer error
}

/// Points the host at the AppImage's own WebKitGTK on a system that can't load it from its own
/// libraries. The system's comes first: it matches its drivers and gets security updates.
fn bundled_webkit(cmd: &mut Command, exe: &std::path::Path, helper: &std::path::Path) {
    let Some(root) = exe.parent().and_then(|bin| bin.parent()).map(|usr| usr.join("vector-webkit")) else { return };
    let lib = root.join("lib");
    if !lib.is_dir() {
        return;
    }
    static SYSTEM: OnceLock<bool> = OnceLock::new();
    let system = *SYSTEM.get_or_init(|| {
        // LD_BIND_NOW: a system WebKitGTK too old for the host fails here, not mid-game. So does
        // one without the GStreamer plugins that give a page its sound.
        Command::new(helper).arg("--probe").env("LD_BIND_NOW", "1").stderr(Stdio::null()).status().is_ok_and(|s| s.success()) // i18n-exempt: arguments
    });
    if system {
        return;
    }
    let mut search = lib.clone().into_os_string();
    if let Some(old) = std::env::var_os("LD_LIBRARY_PATH").filter(|v| !v.is_empty()) {
        search.push(":");
        search.push(old);
    }
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").filter(|v| !v.is_empty()).map_or_else(std::env::temp_dir, Into::into); // i18n-exempt: environment name
    // The working directory is what the bundled library's helper paths are relative to.
    cmd.current_dir(&root)
        .env("LD_LIBRARY_PATH", search) // i18n-exempt: environment name
        .env("GDK_BACKEND", "x11") // i18n-exempt: environment value
        .env("GIO_MODULE_DIR", lib.join("gio-modules")) // i18n-exempt: environment name
        .env("GST_PLUGIN_SYSTEM_PATH_1_0", lib.join("gstreamer-1.0")) // i18n-exempt: environment name
        .env("GST_PLUGIN_SCANNER_1_0", lib.join("gstreamer-1.0/gst-plugin-scanner")) // i18n-exempt: environment name
        // The mount point is new on every start, so this list is never kept with the system's.
        .env("GST_REGISTRY_1_0", runtime.join("vector-gstreamer.bin")) // i18n-exempt: environment name
        .env_remove("GST_PLUGIN_PATH_1_0") // i18n-exempt: environment name
        .env_remove("GST_PLUGIN_PATH") // i18n-exempt: environment name
        .env("GSETTINGS_SCHEMA_DIR", root.join("share/glib-2.0/schemas")) // i18n-exempt: environment name
        .env("GTK_PATH", lib.join("gtk-3.0")) // i18n-exempt: environment name
        .env("GTK_IM_MODULE_FILE", lib.join("gtk-3.0/3.0.0/immodules.cache")) // i18n-exempt: environment name
        .env("GDK_PIXBUF_MODULE_FILE", lib.join("gdk-pixbuf-2.0/2.10.0/loaders.cache")); // i18n-exempt: environment name
}

/// WebKit writes sound only just ahead of the speakers, so a long PipeWire cycle crackles.
/// A larger minimum request makes the server queue more.
fn pulse_props(theirs: Option<String>) -> String {
    const OURS: &str = "pulse.min.req=2048/48000"; // i18n-exempt: PipeWire property
    match theirs.filter(|v| !v.is_empty()) {
        Some(v) if v.contains("pulse.min.req") => v, // i18n-exempt: PipeWire property
        Some(v) => format!("{v} {OURS}"),
        None => OURS.into(),
    }
}

/// The helper, set to load on this system.
pub(crate) fn helper() -> Result<Command, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let helper = exe.with_file_name("vector-app-miniapp");
    let mut cmd = Command::new(&helper);
    bundled_webkit(&mut cmd, &exe, &helper);
    Ok(cmd)
}

fn launch(programs: bool) -> Result<Host, String> {
    static GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let helper = exe.with_file_name("vector-app-miniapp");
    let mut cmd = Command::new(&helper);
    if programs {
        cmd.env("GDK_BACKEND", "x11"); // i18n-exempt: environment value
        #[cfg(target_os = "linux")]
        if !crate::programs::wayland_linux::gdk_scale_is_meant() {
            cmd.env_remove("GDK_SCALE").env_remove("GDK_DPI_SCALE");
        }
    }
    bundled_webkit(&mut cmd, &exe, &helper);
    cmd.env("PULSE_PROP", pulse_props(std::env::var("PULSE_PROP").ok())); // i18n-exempt: environment name
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| format!("Mini Apps need {}: {e}", helper.display()))?; // i18n-exempt: developer error
    let stdin = child.stdin.take().expect("piped stdin");
    let mut stdout = child.stdout.take().expect("piped stdout");
    let generation = GENERATION.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
    crate::thread::Builder::new()
        .name("miniapp-host".into())
        .spawn(move || {
            while let Ok((msg, body)) = wire::read::<FromHost>(&mut stdout) {
                on_message(msg, body);
            }
            let _ = child.wait();
            if programs {
                let mut h = PROGRAMS.lock().unwrap_or_else(|e| e.into_inner());
                if h.as_ref().is_some_and(|h| h.generation == generation) {
                    *h = None;
                    drop(h);
                    // A crash: the overlays come back on the next look.
                    crate::programs::helper_gone();
                }
            } else {
                gone(generation);
            }
        })
        .map_err(|e| e.to_string())?;
    Ok(Host { stdin: BufWriter::new(stdin), open: HashMap::new(), generation })
}

/// The host exited: every window it held is closed, and a crash says so once.
fn gone(generation: u64) {
    let labels: Vec<_> = match HOST.lock() {
        Ok(mut h) if h.as_ref().is_some_and(|h| h.generation == generation) => {
            h.take().map(|h| h.open.into_iter().collect()).unwrap_or_default()
        }
        _ => return,
    };
    let mut told = false;
    for (label, isolated) in labels {
        if told {
            closed(label, isolated);
            continue;
        }
        told = true;
        if let Some(id) = isolated {
            vector_media::miniapps::isolated::stop_if(&label, id);
        }
        emit(Event::Failed(label, crate::t::miniapp_crashed().into()));
    }
}

fn closed(label: String, isolated: Option<u64>) {
    if let Some(id) = isolated {
        vector_media::miniapps::isolated::stop_if(&label, id);
    }
    emit(Event::Closed(label));
}

fn on_message(msg: FromHost, body: Vec<u8>) {
    match msg {
        FromHost::Ipc { label, body } => emit(Event::Ipc(label, body)),
        FromHost::Closed { label } => {
            super::overlay::note(FromHost::Front { label: label.clone(), on: false });
            let isolated = HOST.lock().ok().and_then(|mut h| h.as_mut()?.open.remove(&label)).flatten();
            closed(label, isolated);
        }
        FromHost::Failed { label, error } => {
            let isolated = HOST.lock().ok().and_then(|mut h| h.as_mut()?.open.remove(&label)).flatten();
            if let Some(id) = isolated {
                vector_media::miniapps::isolated::stop_if(&label, id);
            }
            emit(Event::Failed(label, error));
        }
        FromHost::Player { body } => emit(Event::Player(body)),
        FromHost::Browse { url } => emit(Event::Browse(url)),
        FromHost::Serve { id, label, method, uri, headers } => serve(id, &label, method, uri, headers, body),
        m @ (FromHost::Front { .. } | FromHost::Hotkey { .. } | FromHost::Dismiss { .. } | FromHost::KeyTaken { .. } | FromHost::CastToken { .. } | FromHost::OverlayInput { .. } | FromHost::OverlaySize { .. } | FromHost::OverlayShown { .. } | FromHost::Saved { .. }) => {
            super::overlay::note(m)
        }
    }
}

/// To the helper about a window it already holds; dropped while none runs.
pub(super) fn send(msg: &ToHost) {
    let _ = post(msg, &[], None);
}

/// A program's overlay placed (made on first sight) or gone: the programs' host starts on first use.
pub fn program(msg: &ToHost) {
    let opening = match msg {
        ToHost::Program { label, .. } => Some((label.as_str(), None)),
        _ => None,
    };
    if let Err(e) = post(msg, &[], opening) {
        log::warn!("program overlay host: {e}");
    }
    // The last game gone: the helper exits with its pipe, and GTK's memory with it.
    if let ToHost::ProgramGone { label } = msg {
        let mut h = PROGRAMS.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(host) = h.as_mut() {
            host.open.remove(label);
            if host.open.is_empty() {
                *h = None;
            }
        }
    }
}

fn serve(id: u64, label: &str, method: String, uri: String, headers: Vec<(String, String)>, body: Vec<u8>) {
    let mut req = http::Request::builder().method(method.as_str()).uri(uri.as_str());
    for (k, v) in &headers {
        req = req.header(k, v);
    }
    let Ok(req) = req.body(body) else {
        let _ = post(&ToHost::Reply { id, status: 400, headers: Vec::new() }, &[], None);
        return;
    };
    vector_media::miniapps::serve(label, req, move |response| {
        let (parts, body) = response.into_parts();
        let headers = parts
            .headers
            .iter()
            .filter_map(|(k, v)| Some((k.to_string(), v.to_str().ok()?.to_string())))
            .collect();
        let _ = post(&ToHost::Reply { id, status: parts.status.as_u16(), headers }, &body, None);
    });
}

pub fn open(spec: Spec) -> Result<(), String> {
    let isolated_id = spec.isolated.as_ref().map(|i| i.id);
    let label = spec.label.clone();
    let isolated = spec.isolated.map(|i| {
        let mut bypass = vec![format!("localhost:{}", i.port)];
        if let Some(rt) = vector_media::miniapps::isolated::rt_ws_port() {
            bypass.push(format!("127.0.0.1:{rt}"));
        }
        wire::Isolated { data_dir: i.data_dir, boot_url: i.boot_url, sink: i.sink, bypass }
    });
    let msg = ToHost::Open(wire::Open {
        label: spec.label,
        title: spec.title,
        url: spec.url,
        init: spec.init,
        farewell: spec.farewell,
        proxy: spec.proxy,
        isolated,
    });
    post(&msg, &[], Some((&label, isolated_id)))
}

pub fn player(spec: PlayerSpec) -> Result<(), String> {
    let label = spec.label;
    let msg = ToHost::Player { label: label.into(), title: spec.title, url: spec.url, size: spec.size, init: super::PLAYER_SHIM.into(), hidden: spec.hidden };
    post(&msg, &[], Some((label, None)))
}

pub fn focus(label: &str, navigate: Option<String>) {
    let _ = post(&ToHost::Focus { label: label.into(), navigate }, &[], None);
}

pub fn eval(label: &str, js: String) {
    let _ = post(&ToHost::Eval { label: label.into(), js }, &[], None);
}

/// Gone at once, with no farewell page: an account swap.
pub fn destroy(label: &str) {
    let _ = post(&ToHost::Destroy { label: label.into() }, &[], None);
}

pub fn close(label: &str) {
    let _ = post(&ToHost::Close { label: label.into() }, &[], None);
}

/// Runs `f` on a GLib main loop thread of the app's own, started on first use: D-Bus signal
/// subscriptions deliver to the context that was current when they subscribed.
pub fn on_glib(f: impl FnOnce() + Send + 'static) -> Result<(), String> {
    use gtk::glib;
    static CONTEXT: OnceLock<Option<glib::MainContext>> = OnceLock::new();
    let ctx = CONTEXT.get_or_init(|| {
        let (tx, rx) = std::sync::mpsc::sync_channel(1);
        let spawned = crate::thread::Builder::new().name("glib".into()).spawn(move || {
            let ctx = glib::MainContext::new();
            let main = glib::MainLoop::new(Some(&ctx), false);
            let _ = ctx.with_thread_default(|| {
                let _ = tx.send(ctx.clone());
                main.run();
            });
        });
        spawned.ok().and_then(|_| rx.recv().ok())
    });
    ctx.as_ref().ok_or_else(|| "no GLib thread".to_string())?.invoke(f); // i18n-exempt: developer error
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::pulse_props;

    #[test]
    fn adds_the_buffer_beside_what_is_set() {
        assert_eq!(pulse_props(None), "pulse.min.req=2048/48000");
        assert_eq!(pulse_props(Some("media.role=game".into())), "media.role=game pulse.min.req=2048/48000");
        assert_eq!(pulse_props(Some("pulse.min.req=3072/48000".into())), "pulse.min.req=3072/48000");
    }
}
