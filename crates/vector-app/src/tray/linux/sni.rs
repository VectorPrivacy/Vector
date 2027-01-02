//! StatusNotifierItem (`org.kde.StatusNotifierItem`) with its menu over `com.canonical.dbusmenu`.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;

use futures::channel::mpsc::UnboundedSender;
use zbus::blocking::Connection;
use zbus::object_server::SignalEmitter;
use zbus::zvariant::{ObjectPath, OwnedValue, StructureBuilder, Value};

use super::{Command, Sendable};
use crate::tray::Event;

const ITEM_PATH: &str = "/StatusNotifierItem";
const MENU_PATH: &str = "/MenuBar";
const WATCHER: &str = "org.kde.StatusNotifierWatcher";
const WATCHER_PATH: &str = "/StatusNotifierWatcher";

const ID_UNREAD: i32 = 1;
const ID_OPEN: i32 = 3;
const ID_QUIT: i32 = 5;

type Pixmaps = Vec<(i32, i32, Vec<u8>)>;

struct Item {
    look: Option<Sendable>,
    events: UnboundedSender<Event>,
}

#[zbus::interface(name = "org.kde.StatusNotifierItem")]
impl Item {
    #[zbus(property)]
    fn category(&self) -> &str {
        "Communications" // i18n-exempt: StatusNotifierItem protocol value
    }

    #[zbus(property)]
    fn id(&self) -> &str {
        "vector"
    }

    #[zbus(property)]
    fn title(&self) -> String {
        self.look.as_ref().map(|l| l.title.clone()).unwrap_or_default()
    }

    #[zbus(property)]
    fn status(&self) -> &str {
        "Active" // i18n-exempt: StatusNotifierItem protocol value
    }

    #[zbus(property)]
    fn window_id(&self) -> i32 {
        0
    }

    #[zbus(property)]
    fn icon_theme_path(&self) -> &str {
        ""
    }

    #[zbus(property)]
    fn icon_name(&self) -> &str {
        ""
    }

    #[zbus(property)]
    fn icon_pixmap(&self) -> Pixmaps {
        self.look.as_ref().map(|l| l.pixmaps.clone()).unwrap_or_default()
    }

    #[zbus(property)]
    fn overlay_icon_name(&self) -> &str {
        ""
    }

    #[zbus(property)]
    fn overlay_icon_pixmap(&self) -> Pixmaps {
        Vec::new()
    }

    #[zbus(property)]
    fn attention_icon_name(&self) -> &str {
        ""
    }

    #[zbus(property)]
    fn attention_icon_pixmap(&self) -> Pixmaps {
        Vec::new()
    }

    #[zbus(property)]
    fn attention_movie_name(&self) -> &str {
        ""
    }

    #[zbus(property)]
    fn tool_tip(&self) -> (String, Pixmaps, String, String) {
        let (title, text) = self.look.as_ref().map(|l| (l.title.clone(), l.tooltip.clone())).unwrap_or_default();
        (String::new(), Vec::new(), title, text)
    }

    #[zbus(property)]
    fn item_is_menu(&self) -> bool {
        false
    }

    #[zbus(property)]
    fn menu(&self) -> ObjectPath<'static> {
        ObjectPath::from_static_str_unchecked(MENU_PATH)
    }

    fn activate(&self, _x: i32, _y: i32) {
        let _ = self.events.unbounded_send(Event::Activate);
    }

    fn secondary_activate(&self, _x: i32, _y: i32) {
        let _ = self.events.unbounded_send(Event::Activate);
    }

    fn context_menu(&self, _x: i32, _y: i32) {}

    fn scroll(&self, _delta: i32, _orientation: &str) {}

    fn provide_xdg_activation_token(&self, token: String) {
        gpui::hand_activation_token(token);
    }

    #[zbus(signal)]
    async fn new_icon(emitter: &SignalEmitter<'_>) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn new_tool_tip(emitter: &SignalEmitter<'_>) -> zbus::Result<()>;

    #[zbus(signal)]
    async fn new_title(emitter: &SignalEmitter<'_>) -> zbus::Result<()>;
}

/// One dbusmenu node: id, properties, children (each a variant holding another node).
#[derive(serde::Serialize, zvariant::Type)]
struct Layout(i32, HashMap<String, OwnedValue>, Vec<OwnedValue>);

struct Menu {
    look: Option<Sendable>,
    revision: u32,
    events: UnboundedSender<Event>,
}

fn owned(v: Value<'_>) -> OwnedValue {
    v.try_to_owned().unwrap_or_else(|_| OwnedValue::from(0u8))
}

impl Menu {
    /// (id, properties) for every item, the root first.
    fn items(&self) -> Vec<(i32, HashMap<String, OwnedValue>)> {
        let Some(look) = self.look.as_ref() else {
            return vec![(0, HashMap::from([("children-display".into(), owned(Value::from("submenu")))]))];
        };
        let label = |text: &str, enabled: bool| {
            HashMap::from([("label".to_string(), owned(Value::from(text.to_string()))), ("enabled".to_string(), owned(Value::from(enabled)))])
        };
        let separator = || HashMap::from([("type".to_string(), owned(Value::from("separator")))]);
        let mut items = vec![(0, HashMap::from([("children-display".into(), owned(Value::from("submenu")))]))];
        if !look.unread_line.is_empty() {
            items.push((ID_UNREAD, label(&look.unread_line, false)));
            items.push((ID_UNREAD + 1, separator()));
        }
        items.push((ID_OPEN, label(&look.open, true)));
        items.push((ID_OPEN + 1, separator()));
        items.push((ID_QUIT, label(&look.quit, true)));
        items
    }

    fn node(id: i32, props: HashMap<String, OwnedValue>) -> OwnedValue {
        let children: Vec<Value<'static>> = Vec::new();
        let props: HashMap<String, Value<'static>> = props.into_iter().map(|(k, v)| (k, Value::from(v))).collect();
        let structure = StructureBuilder::new().add_field(id).add_field(props).add_field(children).build();
        match structure {
            Ok(s) => owned(Value::from(s)),
            Err(_) => OwnedValue::from(0u8),
        }
    }
}

#[zbus::interface(name = "com.canonical.dbusmenu")]
impl Menu {
    fn get_layout(&self, parent_id: i32, _recursion_depth: i32, _property_names: Vec<String>) -> (u32, Layout) {
        let mut items = self.items();
        let (_, root_props) = items.remove(0);
        let children = if parent_id == 0 { items.into_iter().map(|(id, props)| Menu::node(id, props)).collect() } else { Vec::new() };
        (self.revision, Layout(parent_id, if parent_id == 0 { root_props } else { HashMap::new() }, children))
    }

    fn get_group_properties(&self, ids: Vec<i32>, _property_names: Vec<String>) -> Vec<(i32, HashMap<String, OwnedValue>)> {
        self.items().into_iter().filter(|(id, _)| ids.is_empty() || ids.contains(id)).collect()
    }

    fn get_property(&self, id: i32, name: String) -> zbus::fdo::Result<OwnedValue> {
        self.items()
            .into_iter()
            .find(|(i, _)| *i == id)
            .and_then(|(_, mut props)| props.remove(&name))
            .ok_or_else(|| zbus::fdo::Error::InvalidArgs(name))
    }

    fn event(&self, id: i32, event_id: &str, _data: OwnedValue, _timestamp: u32) {
        if event_id != "clicked" {
            return;
        }
        let event = match id {
            ID_OPEN => Event::Open,
            ID_QUIT => Event::Quit,
            _ => return,
        };
        let _ = self.events.unbounded_send(event);
    }

    fn event_group(&self, events: Vec<(i32, String, OwnedValue, u32)>) -> Vec<i32> {
        for (id, event_id, data, timestamp) in events {
            self.event(id, &event_id, data, timestamp);
        }
        Vec::new()
    }

    fn about_to_show(&self, _id: i32) -> bool {
        false
    }

    fn about_to_show_group(&self, _ids: Vec<i32>) -> (Vec<i32>, Vec<i32>) {
        (Vec::new(), Vec::new())
    }

    #[zbus(property)]
    fn version(&self) -> u32 {
        3
    }

    #[zbus(property)]
    fn text_direction(&self) -> &str {
        "ltr"
    }

    #[zbus(property, name = "Status")]
    fn menu_status(&self) -> &str {
        "normal"
    }

    #[zbus(property)]
    fn icon_theme_path(&self) -> Vec<String> {
        Vec::new()
    }

    #[zbus(signal)]
    async fn layout_updated(emitter: &SignalEmitter<'_>, revision: u32, parent: i32) -> zbus::Result<()>;
}

/// Registers with the watcher; true once a host (a panel) is there to show the item.
fn register(conn: &Connection, name: &str) -> bool {
    let called = conn.call_method(Some(WATCHER), WATCHER_PATH, Some(WATCHER), "RegisterStatusNotifierItem", &(name,));
    if let Err(e) = called {
        log::info!("tray: StatusNotifierWatcher refused the item: {e}");
        return false;
    }
    let host = zbus::blocking::fdo::PropertiesProxy::builder(conn)
        .destination(WATCHER)
        .and_then(|b| b.path(WATCHER_PATH))
        .and_then(|b| b.build())
        .and_then(|p| p.get(zbus::names::InterfaceName::from_static_str_unchecked(WATCHER), "IsStatusNotifierHostRegistered").map_err(Into::into));
    // A watcher too old to say is taken at its word.
    host.ok().and_then(|v| bool::try_from(v).ok()).unwrap_or(true)
}

/// Serves the item until `Stop`. With no watcher on the bus, hands the commands back so another
/// tray can take them.
pub(super) fn run(rx: Receiver<Command>, events: UnboundedSender<Event>, shown: Arc<AtomicBool>) -> Result<(), Receiver<Command>> {
    let Ok(conn) = Connection::session() else { return Err(rx) };
    let dbus = zbus::blocking::fdo::DBusProxy::new(&conn);
    let watched = dbus
        .as_ref()
        .ok()
        .and_then(|d| d.name_has_owner(zbus::names::BusName::from_static_str(WATCHER).ok()?).ok())
        .unwrap_or(false);
    if !watched {
        log::info!("tray: no StatusNotifierWatcher on the session bus");
        return Err(rx);
    }
    let mut name = format!("org.kde.StatusNotifierItem-{}-1", std::process::id());
    let served = conn.object_server().at(ITEM_PATH, Item { look: None, events: events.clone() }).is_ok()
        && conn.object_server().at(MENU_PATH, Menu { look: None, revision: 1, events: events.clone() }).is_ok()
        && (conn.request_name(name.as_str()).is_ok() || crate::flatpak::sandboxed());
    if !served {
        return Err(rx);
    }
    // A sandbox may not own that name; watchers take the connection's own just as well.
    if crate::flatpak::sandboxed() && let Some(unique) = conn.unique_name() {
        name = unique.to_string();
    }
    shown.store(register(&conn, &name), Ordering::Release);
    log::info!("tray: StatusNotifierItem {name} (host shown: {})", shown.load(Ordering::Acquire));

    // A panel restarting brings a new watcher: register with it again.
    {
        let conn = conn.clone();
        let name = name.clone();
        let shown = shown.clone();
        // spawn-detached: watches the bus for the tray's watcher; ends with the connection.
        let _ = std::thread::Builder::new().name("tray-watch".into()).spawn(move || {
            let Ok(dbus) = zbus::blocking::fdo::DBusProxy::new(&conn) else { return };
            let Ok(changes) = dbus.receive_name_owner_changed_with_args(&[(0, WATCHER)]) else { return };
            for change in changes {
                let Ok(args) = change.args() else { continue };
                let present = args.new_owner().is_some();
                shown.store(present && register(&conn, &name), Ordering::Release);
            }
        });
    }

    let item = conn.object_server().interface::<_, Item>(ITEM_PATH).ok();
    let menu = conn.object_server().interface::<_, Menu>(MENU_PATH).ok();
    while let Ok(command) = rx.recv() {
        match command {
            Command::Update(look) => {
                let look = *look;
                if let Some(item) = item.as_ref() {
                    item.get_mut().look = Some(look.clone());
                    let e = item.signal_emitter();
                    let _ = zbus::block_on(async {
                        Item::new_icon(e).await?;
                        Item::new_tool_tip(e).await?;
                        Item::new_title(e).await
                    });
                }
                if let Some(menu) = menu.as_ref() {
                    let revision = {
                        let mut m = menu.get_mut();
                        m.look = Some(look);
                        m.revision += 1;
                        m.revision
                    };
                    let _ = zbus::block_on(Menu::layout_updated(menu.signal_emitter(), revision, 0));
                }
            }
            Command::Stop => break,
        }
    }
    shown.store(false, Ordering::Release);
    let _ = conn.release_name(name.as_str());
    let _ = conn.object_server().remove::<Item, _>(ITEM_PATH);
    let _ = conn.object_server().remove::<Menu, _>(MENU_PATH);
    Ok(())
}
