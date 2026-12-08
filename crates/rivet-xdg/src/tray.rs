//! A tray icon: a StatusNotifierItem with a dbusmenu menu, what Rivet Shell, KDE, waybar and the
//! other panels show. The app gives its icon, a tooltip and the menu's rows, and hears back when
//! the icon or a row is clicked. The icon registers again whenever a panel (re)starts, and goes
//! away when the [Tray] is dropped. Behind the `portal` feature, which brings the D-Bus code.
//!
//! A desktop with no tray (GNOME without an extension for it) takes nothing: [Tray::shown] says
//! whether a panel has the icon, so the app can say so or open its window instead.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use zbus::blocking::Connection;
use zbus::message::Type as MsgType;
use zbus::zvariant::{OwnedObjectPath, OwnedValue, StructureBuilder, Value};

const WATCHER: &str = "org.kde.StatusNotifierWatcher";
const WATCHER_PATH: &str = "/StatusNotifierWatcher";
const ITEM: &str = "org.kde.StatusNotifierItem";
const ITEM_PATH: &str = "/StatusNotifierItem";
const MENU_PATH: &str = "/MenuBar";
const MENU: &str = "com.canonical.dbusmenu";

/// An icon at a few sizes, each as width, height and ARGB32 pixels in network byte order (what
/// the protocol wants).
pub type Pixmaps = Vec<(i32, i32, Vec<u8>)>;

/// One size of an icon from straight (not premultiplied) RGBA pixels, row by row.
pub fn pixmap(size: u32, rgba: &[[u8; 4]]) -> (i32, i32, Vec<u8>) {
    (size as i32, size as i32, rgba.iter().flat_map(|[r, g, b, a]| [*a, *r, *g, *b]).collect())
}

/// A row of the menu.
#[derive(Clone, Debug, PartialEq)]
pub enum Row {
    /// A row to click, by the id the app hears back. Ids are the app's own; 0 is the menu itself.
    Item {
        id: i32,
        label: String,
        enabled: bool,
    },
    Separator,
}

impl Row {
    pub fn item(id: i32, label: impl Into<String>) -> Row {
        Row::Item { id, label: label.into(), enabled: true }
    }

    pub fn disabled(id: i32, label: impl Into<String>) -> Row {
        Row::Item { id, label: label.into(), enabled: false }
    }
}

/// What the tray shows now.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Look {
    pub tooltip: String,
    /// Shows the attention icon, and asks the panel to draw the eye to it.
    pub attention: bool,
    pub rows: Vec<Row>,
    /// A picture in place of the spec's icon, for an icon that changes with what the app is doing.
    pub icon: Option<Pixmaps>,
}

/// What doesn't change: who the icon is and its pictures.
pub struct Spec {
    /// A name on the session bus only one copy may hold, such as `io.github.ulinaaron.RivetRecap.Tray`.
    pub bus_name: &'static str,
    /// The program's name: `rivet-recap`.
    pub id: &'static str,
    /// The app's name: "Rivet Recap".
    pub title: &'static str,
    /// `ApplicationStatus`, `Communications`, `SystemServices` or `Hardware`.
    pub category: &'static str,
    pub icon: Pixmaps,
    pub attention_icon: Pixmaps,
}

/// What the person did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// A click on the icon.
    Activate,
    /// A middle click.
    SecondaryActivate,
    /// A click on a menu row, by its id.
    Clicked(i32),
}

#[derive(Debug)]
pub enum StartError {
    /// Another copy of the program holds the tray.
    AlreadyRunning,
    NoBus(String),
}

impl std::fmt::Display for StartError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            StartError::AlreadyRunning => write!(f, "the tray is already running"),
            StartError::NoBus(e) => write!(f, "no session bus ({e})"),
        }
    }
}

type OnEvent = Arc<dyn Fn(Event) + Send + Sync>;

struct Shared {
    look: Look,
    revision: u32,
}

struct Item {
    spec: Spec,
    shared: Arc<Mutex<Shared>>,
    on: OnEvent,
}

#[zbus::interface(name = "org.kde.StatusNotifierItem")]
impl Item {
    #[zbus(property)]
    fn category(&self) -> String {
        self.spec.category.into()
    }
    #[zbus(property)]
    fn id(&self) -> String {
        self.spec.id.into()
    }
    #[zbus(property)]
    fn title(&self) -> String {
        self.spec.title.into()
    }
    #[zbus(property)]
    fn status(&self) -> String {
        status(self.shared.lock().map(|s| s.look.attention).unwrap_or(false)).into()
    }
    #[zbus(property)]
    fn window_id(&self) -> i32 {
        0
    }
    /// Pixels only: the icon may not be in the icon theme (a fresh install, or run from a build).
    #[zbus(property)]
    fn icon_name(&self) -> String {
        String::new()
    }
    #[zbus(property)]
    fn icon_pixmap(&self) -> Pixmaps {
        self.shared.lock().ok().and_then(|s| s.look.icon.clone()).unwrap_or_else(|| self.spec.icon.clone())
    }
    #[zbus(property)]
    fn attention_icon_name(&self) -> String {
        String::new()
    }
    #[zbus(property)]
    fn attention_icon_pixmap(&self) -> Pixmaps {
        self.spec.attention_icon.clone()
    }
    #[zbus(property)]
    fn overlay_icon_name(&self) -> String {
        String::new()
    }
    #[zbus(property)]
    fn overlay_icon_pixmap(&self) -> Pixmaps {
        Vec::new()
    }
    #[zbus(property)]
    fn tool_tip(&self) -> (String, Pixmaps, String, String) {
        let tip = self.shared.lock().map(|s| s.look.tooltip.clone()).unwrap_or_default();
        (String::new(), Vec::new(), self.spec.title.into(), tip)
    }
    #[zbus(property)]
    fn item_is_menu(&self) -> bool {
        false
    }
    #[zbus(property)]
    fn menu(&self) -> OwnedObjectPath {
        OwnedObjectPath::try_from(MENU_PATH).expect("a valid path")
    }

    fn activate(&self, _x: i32, _y: i32) {
        (self.on)(Event::Activate);
    }
    fn secondary_activate(&self, _x: i32, _y: i32) {
        (self.on)(Event::SecondaryActivate);
    }
    fn context_menu(&self, _x: i32, _y: i32) {}
    fn scroll(&self, _delta: i32, _orientation: String) {}
}

fn status(attention: bool) -> &'static str {
    if attention { "NeedsAttention" } else { "Active" }
}

/// A dbusmenu row: id, properties, children.
type MenuLayout = (i32, HashMap<String, OwnedValue>, Vec<OwnedValue>);

struct Menu {
    shared: Arc<Mutex<Shared>>,
    on: OnEvent,
}

fn owned(v: Value<'_>) -> OwnedValue {
    OwnedValue::try_from(v).unwrap_or_else(|_| OwnedValue::from(0i32))
}

/// The menu's rows as dbusmenu properties. Separators get ids after the app's own.
fn properties(rows: &[Row]) -> Vec<(i32, HashMap<String, OwnedValue>)> {
    let mut sep = 10_000;
    rows.iter()
        .map(|r| match r {
            Row::Item { id, label, enabled } => (*id, HashMap::from([("label".to_string(), owned(Value::from(label.as_str()))), ("enabled".to_string(), owned(Value::from(*enabled))), ("visible".to_string(), owned(Value::from(true)))])),
            Row::Separator => {
                sep += 1;
                (sep, HashMap::from([("type".to_string(), owned(Value::from("separator")))]))
            }
        })
        .collect()
}

fn layout_row(id: i32, props: HashMap<String, OwnedValue>) -> Option<OwnedValue> {
    let props: HashMap<String, Value> = props.into_iter().map(|(k, v)| (k, Value::from(v))).collect();
    let s = StructureBuilder::new().add_field(id).add_field(props).add_field(Vec::<Value>::new()).build().ok()?;
    OwnedValue::try_from(Value::from(s)).ok()
}

impl Menu {
    fn rows(&self) -> Vec<(i32, HashMap<String, OwnedValue>)> {
        self.shared.lock().map(|s| properties(&s.look.rows)).unwrap_or_default()
    }

    fn clicked(&self, id: i32) {
        let known = self.shared.lock().map(|s| s.look.rows.iter().any(|r| matches!(r, Row::Item { id: i, enabled: true, .. } if *i == id))).unwrap_or(false);
        if known {
            (self.on)(Event::Clicked(id));
        }
    }
}

#[zbus::interface(name = "com.canonical.dbusmenu")]
impl Menu {
    fn get_layout(&self, parent_id: i32, _recursion_depth: i32, _property_names: Vec<String>) -> (u32, MenuLayout) {
        let rev = self.shared.lock().map(|s| s.revision).unwrap_or(0);
        let root = HashMap::from([("children-display".to_string(), owned(Value::from("submenu")))]);
        let kids = if parent_id == 0 { self.rows().into_iter().filter_map(|(id, p)| layout_row(id, p)).collect() } else { Vec::new() };
        (rev, (parent_id, if parent_id == 0 { root } else { HashMap::new() }, kids))
    }
    fn get_group_properties(&self, ids: Vec<i32>, _property_names: Vec<String>) -> Vec<(i32, HashMap<String, OwnedValue>)> {
        self.rows().into_iter().filter(|(id, _)| ids.is_empty() || ids.contains(id)).collect()
    }
    fn get_property(&self, id: i32, name: String) -> OwnedValue {
        self.rows().into_iter().find(|(i, _)| *i == id).and_then(|(_, mut p)| p.remove(&name)).unwrap_or_else(|| owned(Value::from("")))
    }
    fn event(&self, id: i32, event_id: String, _data: OwnedValue, _timestamp: u32) {
        if event_id == "clicked" {
            self.clicked(id);
        }
    }
    fn event_group(&self, events: Vec<(i32, String, OwnedValue, u32)>) -> Vec<i32> {
        for (id, ev, _, _) in events {
            if ev == "clicked" {
                self.clicked(id);
            }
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
    fn text_direction(&self) -> String {
        "ltr".into()
    }
    #[zbus(property)]
    fn status(&self) -> String {
        "normal".into()
    }
    #[zbus(property)]
    fn icon_theme_path(&self) -> Vec<String> {
        Vec::new()
    }
}

/// A tray icon on the session bus, there until dropped.
pub struct Tray {
    conn: Connection,
    shared: Arc<Mutex<Shared>>,
    item_name: String,
}

impl Tray {
    /// Put the icon up. `on` is called on the bus's own thread for each click: send it on to
    /// the app's loop rather than doing the work there.
    pub fn start(spec: Spec, look: Look, on: impl Fn(Event) + Send + Sync + 'static) -> Result<Tray, StartError> {
        let bus_name = spec.bus_name;
        let on: OnEvent = Arc::new(on);
        let shared = Arc::new(Mutex::new(Shared { look, revision: 1 }));
        let item = Item { spec, shared: shared.clone(), on: on.clone() };
        let menu = Menu { shared: shared.clone(), on };
        let conn = zbus::blocking::connection::Builder::session().and_then(|b| b.method_timeout(Duration::from_secs(5)).serve_at(ITEM_PATH, item)).and_then(|b| b.serve_at(MENU_PATH, menu)).and_then(|b| b.build()).map_err(|e| StartError::NoBus(e.to_string()))?;
        use zbus::fdo::{RequestNameFlags, RequestNameReply};
        if !matches!(conn.request_name_with_flags(bus_name, RequestNameFlags::DoNotQueue.into()), Ok(RequestNameReply::PrimaryOwner | RequestNameReply::AlreadyOwner)) {
            return Err(StartError::AlreadyRunning);
        }
        let item_name = format!("org.kde.StatusNotifierItem-{}-1", std::process::id());
        let _ = conn.request_name(item_name.as_str());
        // The panel may start after this, or restart: register whenever a watcher appears.
        if let Ok(rule) = zbus::MatchRule::builder().msg_type(MsgType::Signal).sender("org.freedesktop.DBus").and_then(|b| b.interface("org.freedesktop.DBus")).and_then(|b| b.member("NameOwnerChanged")).and_then(|b| b.arg(0, WATCHER))
            && let Ok(it) = zbus::blocking::MessageIterator::for_match_rule(rule.build(), &conn, Some(16))
        {
            let (c, name) = (conn.clone(), item_name.clone());
            let _ = std::thread::Builder::new().name("tray watcher".into()).spawn(move || {
                for m in it.flatten() {
                    if let Ok((_, _, new)) = m.body().deserialize::<(String, String, String)>()
                        && !new.is_empty()
                    {
                        register(&c, &name);
                    }
                }
            });
        }
        register(&conn, &item_name);
        Ok(Tray { conn, shared, item_name })
    }

    /// Whether a panel shows tray icons now.
    pub fn shown(&self) -> bool {
        self.conn.call_method(Some(WATCHER), WATCHER_PATH, Some("org.freedesktop.DBus.Properties"), "Get", &(WATCHER, "IsStatusNotifierHostRegistered")).ok().and_then(|m| m.body().deserialize::<zbus::zvariant::OwnedValue>().ok()).and_then(|v| bool::try_from(v).ok()).unwrap_or(false)
    }

    /// Show `look`, telling the panel what changed. Showing the same again does nothing.
    pub fn show(&self, look: Look) {
        let (attention, rev, tip, icon, menu) = {
            let Ok(mut s) = self.shared.lock() else { return };
            if s.look == look {
                return;
            }
            let tip = s.look.tooltip != look.tooltip;
            let icon = s.look.attention != look.attention || s.look.icon != look.icon;
            let menu = s.look.rows != look.rows;
            s.revision += 1;
            s.look = look;
            (s.look.attention, s.revision, tip, icon, menu)
        };
        let emit = |path: &str, iface: &str, name: &str| {
            let _ = self.conn.emit_signal(None::<&str>, path, iface, name, &());
        };
        if icon {
            let _ = self.conn.emit_signal(None::<&str>, ITEM_PATH, ITEM, "NewStatus", &(status(attention),));
            emit(ITEM_PATH, ITEM, "NewIcon");
            emit(ITEM_PATH, ITEM, "NewAttentionIcon");
        }
        if tip {
            emit(ITEM_PATH, ITEM, "NewToolTip");
        }
        if menu {
            let _ = self.conn.emit_signal(None::<&str>, MENU_PATH, MENU, "LayoutUpdated", &(rev, 0i32));
        }
    }

    /// The tray's connection, for notifications and other calls the app makes on the same bus.
    pub fn connection(&self) -> &Connection {
        &self.conn
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        let _ = self.conn.call_method(Some(WATCHER), WATCHER_PATH, Some(WATCHER), "UnregisterStatusNotifierItem", &(self.item_name.as_str(),));
    }
}

fn register(conn: &Connection, name: &str) -> bool {
    conn.call_method(Some(WATCHER), WATCHER_PATH, Some(WATCHER), "RegisterStatusNotifierItem", &(name,)).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixels_go_out_as_argb() {
        let (w, h, data) = pixmap(1, &[[1, 2, 3, 4]]);
        assert_eq!((w, h, data), (1, 1, vec![4, 1, 2, 3]));
    }

    #[test]
    fn menu_rows_and_clicks() {
        let heard: Arc<Mutex<Vec<Event>>> = Arc::default();
        let h = heard.clone();
        let rows = vec![Row::item(1, "Record"), Row::disabled(2, "Stop Recording"), Row::Separator, Row::item(3, "Quit")];
        let menu = Menu { shared: Arc::new(Mutex::new(Shared { look: Look { tooltip: String::new(), attention: false, rows, icon: None }, revision: 1 })), on: Arc::new(move |e| h.lock().unwrap().push(e)) };
        let props = menu.rows();
        assert_eq!(props.len(), 4);
        let label = props[0].1.get("label").and_then(|v| String::try_from(v.try_clone().ok()?).ok());
        assert_eq!(label.as_deref(), Some("Record"));
        assert!(props[2].1.contains_key("type"));
        assert_eq!(menu.get_layout(0, -1, vec![]).1.2.len(), 4);
        menu.clicked(1);
        menu.clicked(2);
        menu.clicked(99);
        assert_eq!(*heard.lock().unwrap(), vec![Event::Clicked(1)]);
    }
}
