//! How long the whole session has gone without keyboard or pointer input: GNOME's idle monitor,
//! else the Wayland compositor's idle notifications, else X11's screen saver extension.

use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_registry, wl_seat};
use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop};
use wayland_protocols::ext::idle_notify::v1::client::{ext_idle_notification_v1 as notification, ext_idle_notifier_v1 as notifier};
use x11rb::connection::Connection as _;
use x11rb::protocol::screensaver::ConnectionExt as _;

/// `None` where nothing tells. `quiet` is the shortest absence the caller cares about: Wayland
/// only says that it has passed, so less reads as none.
pub fn idle_secs(quiet: Duration) -> Option<f64> {
    if let Some(ms) = gnome() {
        return Some(ms as f64 / 1000.);
    }
    // Under Wayland, XWayland sees only its own windows' input, so X can't answer there.
    if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        return wayland(quiet);
    }
    x11()
}

fn gnome() -> Option<u64> {
    static BUS: LazyLock<Option<zbus::blocking::Connection>> = LazyLock::new(|| zbus::blocking::Connection::session().ok());
    let name = "org.gnome.Mutter.IdleMonitor"; // i18n-exempt: a bus name
    let path = "/org/gnome/Mutter/IdleMonitor/Core"; // i18n-exempt: an object path
    BUS.as_ref()?.call_method(Some(name), path, Some(name), "GetIdletime", &()).ok()?.body().deserialize().ok() // i18n-exempt: a method
}

fn x11() -> Option<f64> {
    static X: LazyLock<Option<(x11rb::rust_connection::RustConnection, u32)>> = LazyLock::new(|| {
        let (conn, screen) = x11rb::connect(None).ok()?;
        let root = conn.setup().roots.get(screen)?.root;
        Some((conn, root))
    });
    let (conn, root) = X.as_ref()?;
    let info = conn.screensaver_query_info(*root).ok()?.reply().ok()?;
    Some(f64::from(info.ms_since_user_input) / 1000.)
}

#[derive(Default)]
struct Seen {
    idled: Option<Instant>,
    gone: bool,
}

struct Watch(Arc<Mutex<Seen>>);

impl Dispatch<notification::ExtIdleNotificationV1, ()> for Watch {
    fn event(state: &mut Self, _: &notification::ExtIdleNotificationV1, event: notification::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        let idled = match event {
            notification::Event::Idled => Some(Instant::now()),
            _ => None,
        };
        state.0.lock().unwrap_or_else(|e| e.into_inner()).idled = idled;
    }
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Watch {
    fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

delegate_noop!(Watch: ignore wl_seat::WlSeat);
delegate_noop!(Watch: ignore notifier::ExtIdleNotifierV1);

/// Asks the compositor to report `after` without input, on a thread that sleeps until it does.
fn watch(after: Duration) -> Option<Arc<Mutex<Seen>>> {
    let conn = Connection::connect_to_env().ok()?;
    let (globals, mut queue) = registry_queue_init::<Watch>(&conn).ok()?;
    let qh = queue.handle();
    let seat: wl_seat::WlSeat = globals.bind(&qh, 1..=1, ()).ok()?;
    let idle: notifier::ExtIdleNotifierV1 = globals.bind(&qh, 1..=2, ()).ok()?;
    let ms = u32::try_from(after.as_millis()).ok()?;
    // A game holds off the screen saver; only version 2 can ask about input regardless.
    if wayland_client::Proxy::version(&idle) >= 2 {
        idle.get_input_idle_notification(ms, &seat, &qh, ());
    } else {
        idle.get_idle_notification(ms, &seat, &qh, ());
    }
    conn.flush().ok()?;
    let seen = Arc::new(Mutex::new(Seen::default()));
    let mut state = Watch(seen.clone());
    std::thread::Builder::new()
        .name("idle".into())
        .spawn(move || {
            while queue.blocking_dispatch(&mut state).is_ok() {}
            state.0.lock().unwrap_or_else(|e| e.into_inner()).gone = true;
        })
        .ok()?;
    Some(seen)
}

fn wayland(quiet: Duration) -> Option<f64> {
    static SEEN: Mutex<Vec<(Duration, Option<Arc<Mutex<Seen>>>)>> = Mutex::new(Vec::new());
    let seen = {
        let mut watches = SEEN.lock().unwrap_or_else(|e| e.into_inner());
        match watches.iter().find(|(after, _)| *after == quiet) {
            Some((_, seen)) => seen.clone(),
            None => {
                let seen = watch(quiet);
                watches.push((quiet, seen.clone()));
                seen
            }
        }
    }?;
    let seen = seen.lock().unwrap_or_else(|e| e.into_inner());
    (!seen.gone).then(|| seen.idled.map_or(0., |at| (quiet + at.elapsed()).as_secs_f64()))
}
