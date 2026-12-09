//! Showing an app's menus on a panel: a dbusmenu server for the menus, registered with
//! `com.canonical.AppMenu.Registrar` whenever something owns that name (Rivet Shell does while
//! its app menu item is on a panel). While registered, [AppMenu::shown] is true and the app hides
//! its own menu bar; when the registrar goes, it's false again and the bar comes back.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use zbus::blocking::Connection;
use zbus::message::Type as MsgType;
use zbus::zvariant::{OwnedObjectPath, OwnedValue, StructureBuilder, Value};

use crate::{Kind, Menus, Node, Recorder};

const REGISTRAR: &str = "com.canonical.AppMenu.Registrar";
const REGISTRAR_PATH: &str = "/com/canonical/AppMenu/Registrar";
const MENU: &str = "com.canonical.dbusmenu";
const MENU_PATH: &str = "/MenuBar";
/// How often the menus are recorded again while the window is busy, at most.
const REFRESH: Duration = Duration::from_millis(250);
/// How long the panel's AboutToShow waits for the app to record its menus afresh.
const FRESH_WAIT: Duration = Duration::from_millis(150);

#[derive(Default)]
struct State {
    tree: Vec<Node>,
    revision: u32,
    /// Clicks from the panel, waiting for the app's next frame: id and the label shown.
    clicks: Vec<(i32, String)>,
    /// The panel is about to show a menu: record afresh on the next frame.
    want_fresh: bool,
    /// Counts recordings, so AboutToShow knows one happened.
    recorded: u64,
    last: Option<Instant>,
}

struct Shared {
    state: Mutex<State>,
    fresh: Condvar,
    shown: AtomicBool,
    /// The app's context, and the window that plays clicks back (the last to call `frame`).
    ctx: Mutex<Option<(egui::Context, egui::ViewportId)>>,
    conn: Mutex<Option<Connection>>,
}

impl Shared {
    fn repaint(&self) {
        if let Ok(c) = self.ctx.lock()
            && let Some((c, vp)) = c.as_ref()
        {
            c.request_repaint_of(*vp);
        }
    }
}

/// What an app holds to put its menus on a panel. Cheap to clone; every clone is the same one.
#[derive(Clone)]
pub struct AppMenu {
    shared: Arc<Shared>,
}

impl Default for AppMenu {
    fn default() -> Self {
        AppMenu::inert()
    }
}

impl AppMenu {
    /// One that never shows on a panel (screenshots, tests, no session bus).
    pub fn inert() -> AppMenu {
        AppMenu { shared: Arc::new(Shared { state: Mutex::default(), fresh: Condvar::new(), shown: AtomicBool::new(false), ctx: Mutex::new(None), conn: Mutex::new(None) }) }
    }

    /// One that says a panel shows the menus, for screenshots of a window without its bar.
    pub fn shown_for_check() -> AppMenu {
        let me = AppMenu::inert();
        me.shared.shown.store(true, Ordering::Relaxed);
        me
    }

    /// Serve the menus and follow the registrar, on threads of their own. Without a session bus
    /// it stays inert, and the app keeps its menu bar.
    pub fn start() -> AppMenu {
        let me = AppMenu::inert();
        let shared = me.shared.clone();
        let _ = std::thread::Builder::new().name("app menu".into()).spawn(move || run(shared));
        me
    }

    /// Whether a panel shows the menus now, so the window leaves its own menu bar out.
    pub fn shown(&self) -> bool {
        self.shared.shown.load(Ordering::Relaxed)
    }

    /// Where the app draws its menus this frame, given its menu bar setting ([crate::bar::shown]).
    pub fn placement(&self, bar: bool) -> crate::Placement {
        crate::Placement::of(bar, self.shown())
    }

    /// Call every frame with the app's menus: plays back clicks from the panel (running their
    /// actions here, on the app's thread) and tells the panel when the menus changed. Does
    /// nothing while no panel shows them. An app with several windows in one process calls it
    /// from the one last focused.
    pub fn frame(&self, ctx: &egui::Context, mut menus: impl FnMut(&mut Menus)) {
        if let Ok(mut c) = self.shared.ctx.lock()
            && c.as_ref().is_none_or(|(_, vp)| *vp != ctx.viewport_id())
        {
            *c = Some((ctx.clone(), ctx.viewport_id()));
        }
        if !self.shown() {
            return;
        }
        let busy = ctx.input(|i| !i.events.is_empty() || i.pointer.any_down());
        let (clicks, want) = {
            let Ok(mut s) = self.shared.state.lock() else { return };
            let due = s.last.is_none_or(|t| t.elapsed() >= REFRESH);
            let want = s.want_fresh || s.tree.is_empty() || !s.clicks.is_empty() || (busy && due);
            if busy && !due {
                ctx.request_repaint_after(REFRESH);
            }
            (std::mem::take(&mut s.clicks), want)
        };
        if !want {
            return;
        }
        for c in clicks {
            let mut r = Recorder::new(Some(c));
            menus(&mut Menus::record(&mut r));
        }
        let mut r = Recorder::new(None);
        menus(&mut Menus::record(&mut r));
        self.publish(r.finish());
    }

    /// Ask the panel to open the first menu, with the keyboard in it (F10 in the window).
    pub fn open_on_panel(&self) {
        let first = self.shared.state.lock().ok().and_then(|s| s.tree.first().map(|n| n.id)).unwrap_or(0);
        if let Ok(c) = self.shared.conn.lock()
            && let Some(c) = c.as_ref()
        {
            let _ = c.emit_signal(None::<&str>, MENU_PATH, MENU, "ItemActivationRequested", &(first, 0u32));
        }
    }

    /// F10 while the panel shows the menus: open them there. True when it did.
    pub fn keys(&self, ctx: &egui::Context) -> bool {
        if self.shown() && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F10)) {
            self.open_on_panel();
            return true;
        }
        false
    }

    fn publish(&self, tree: Vec<Node>) {
        let rev = {
            let Ok(mut s) = self.shared.state.lock() else { return };
            s.want_fresh = false;
            s.recorded += 1;
            s.last = Some(Instant::now());
            let changed = s.tree != tree;
            if changed {
                s.tree = tree;
                s.revision += 1;
            }
            self.shared.fresh.notify_all();
            changed.then_some(s.revision)
        };
        if let Some(rev) = rev
            && let Ok(c) = self.shared.conn.lock()
            && let Some(c) = c.as_ref()
        {
            let _ = c.emit_signal(None::<&str>, MENU_PATH, MENU, "LayoutUpdated", &(rev, 0i32));
        }
    }
}

fn set_shown(shared: &Shared, on: bool) {
    if shared.shown.swap(on, Ordering::Relaxed) != on {
        if let Ok(mut s) = shared.state.lock() {
            s.tree.clear();
        }
        shared.repaint();
    }
}

fn register(conn: &Connection) -> bool {
    let Ok(path) = OwnedObjectPath::try_from(MENU_PATH) else { return false };
    conn.call_method(Some(REGISTRAR), REGISTRAR_PATH, Some(REGISTRAR), "RegisterWindow", &(0u32, path)).is_ok()
}

fn run(shared: Arc<Shared>) {
    let server = Server { shared: shared.clone() };
    let Ok(conn) = zbus::blocking::connection::Builder::session().and_then(|b| b.method_timeout(Duration::from_secs(3)).serve_at(MENU_PATH, server)).and_then(|b| b.build()) else { return };
    if let Ok(mut c) = shared.conn.lock() {
        *c = Some(conn.clone());
    }
    let Ok(rule) = zbus::MatchRule::builder().msg_type(MsgType::Signal).sender("org.freedesktop.DBus").and_then(|b| b.interface("org.freedesktop.DBus")).and_then(|b| b.member("NameOwnerChanged")).and_then(|b| b.arg(0, REGISTRAR)) else { return };
    let Ok(it) = zbus::blocking::MessageIterator::for_match_rule(rule.build(), &conn, Some(16)) else { return };
    // Already there when the app starts.
    let owned = conn.call_method(Some("org.freedesktop.DBus"), "/org/freedesktop/DBus", Some("org.freedesktop.DBus"), "NameHasOwner", &(REGISTRAR,)).ok().and_then(|m| m.body().deserialize::<bool>().ok()).unwrap_or(false);
    if owned {
        set_shown(&shared, register(&conn));
    }
    for m in it.flatten() {
        if let Ok((_, _, new)) = m.body().deserialize::<(String, String, String)>() {
            set_shown(&shared, !new.is_empty() && register(&conn));
        }
    }
}

/// A dbusmenu row: id, properties, children.
type Layout = (i32, HashMap<String, OwnedValue>, Vec<OwnedValue>);

fn owned(v: Value<'_>) -> OwnedValue {
    OwnedValue::try_from(v).unwrap_or_else(|_| OwnedValue::from(0i32))
}

/// A label as dbusmenu has it: underscores mark mnemonics, so the app's own are doubled.
fn label(s: &str) -> String {
    s.replace('_', "__")
}

pub(crate) fn properties(n: &Node) -> HashMap<String, OwnedValue> {
    let mut p = HashMap::new();
    let mut put = |k: &str, v: Value<'_>| {
        p.insert(k.to_string(), owned(v));
    };
    match &n.kind {
        Kind::Separator => {
            put("type", Value::from("separator"));
            return p;
        }
        Kind::Check(on) | Kind::Radio(on) => {
            put("toggle-type", Value::from(if matches!(n.kind, Kind::Check(_)) { "checkmark" } else { "radio" }));
            put("toggle-state", Value::from(i32::from(*on)));
        }
        Kind::Submenu => put("children-display", Value::from("submenu")),
        Kind::Item | Kind::Note => {}
    }
    put("label", Value::from(label(&n.label)));
    if !n.enabled {
        put("enabled", Value::from(false));
    }
    let keys = crate::shortcut(&n.keys);
    if !keys.is_empty() {
        put("shortcut", Value::from(keys));
    }
    p
}

fn layout(id: i32, props: HashMap<String, OwnedValue>, kids: &[Node], depth: i32) -> Layout {
    let children = if depth == 0 { Vec::new() } else { kids.iter().filter_map(|k| layout_value(k, depth - 1)).collect() };
    (id, props, children)
}

fn layout_value(n: &Node, depth: i32) -> Option<OwnedValue> {
    let (id, props, kids) = layout(n.id, properties(n), &n.children, depth);
    let props: HashMap<String, Value> = props.into_iter().map(|(k, v)| (k, Value::from(v))).collect();
    let kids: Vec<Value> = kids.into_iter().map(Value::from).collect();
    let s = StructureBuilder::new().add_field(id).add_field(props).add_field(kids).build().ok()?;
    OwnedValue::try_from(Value::from(s)).ok()
}

fn find(nodes: &[Node], id: i32) -> Option<&Node> {
    nodes.iter().find_map(|n| if n.id == id { Some(n) } else { find(&n.children, id) })
}

fn each<'a>(nodes: &'a [Node], out: &mut Vec<&'a Node>) {
    for n in nodes {
        out.push(n);
        each(&n.children, out);
    }
}

pub(crate) fn get_layout(tree: &[Node], revision: u32, parent: i32, depth: i32) -> (u32, Layout) {
    if parent == 0 {
        let root = HashMap::from([("children-display".to_string(), owned(Value::from("submenu")))]);
        return (revision, layout(0, root, tree, depth));
    }
    match find(tree, parent) {
        Some(n) => (revision, layout(n.id, properties(n), &n.children, depth)),
        None => (revision, (parent, HashMap::new(), Vec::new())),
    }
}

struct Server {
    shared: Arc<Shared>,
}

impl Server {
    fn clicked(&self, id: i32) {
        let Ok(mut s) = self.shared.state.lock() else { return };
        let Some(n) = find(&s.tree, id) else { return };
        if !n.enabled || matches!(n.kind, Kind::Submenu | Kind::Separator | Kind::Note) {
            return;
        }
        let shown = n.label.clone();
        s.clicks.push((id, shown));
        drop(s);
        self.shared.repaint();
    }
}

#[zbus::interface(name = "com.canonical.dbusmenu")]
impl Server {
    fn get_layout(&self, parent_id: i32, recursion_depth: i32, _property_names: Vec<String>) -> (u32, Layout) {
        let Ok(s) = self.shared.state.lock() else { return (0, (parent_id, HashMap::new(), Vec::new())) };
        get_layout(&s.tree, s.revision, parent_id, recursion_depth)
    }
    fn get_group_properties(&self, ids: Vec<i32>, _property_names: Vec<String>) -> Vec<(i32, HashMap<String, OwnedValue>)> {
        let Ok(s) = self.shared.state.lock() else { return Vec::new() };
        let mut all = Vec::new();
        each(&s.tree, &mut all);
        all.into_iter().filter(|n| ids.is_empty() || ids.contains(&n.id)).map(|n| (n.id, properties(n))).collect()
    }
    fn get_property(&self, id: i32, name: String) -> OwnedValue {
        let Ok(s) = self.shared.state.lock() else { return owned(Value::from("")) };
        find(&s.tree, id).and_then(|n| properties(n).remove(&name)).unwrap_or_else(|| owned(Value::from("")))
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
    /// The panel is about to show a menu: have the app record its menus afresh (enabled rows,
    /// labels such as "Undo Rename"), waiting a moment for it. True when they changed.
    fn about_to_show(&self, _id: i32) -> bool {
        let Ok(mut s) = self.shared.state.lock() else { return false };
        let (rev, n) = (s.revision, s.recorded);
        s.want_fresh = true;
        drop(s);
        self.shared.repaint();
        let Ok(s) = self.shared.state.lock() else { return false };
        let Ok((s, _)) = self.shared.fresh.wait_timeout_while(s, FRESH_WAIT, |s| s.recorded == n) else { return false };
        s.revision != rev
    }
    fn about_to_show_group(&self, ids: Vec<i32>) -> (Vec<i32>, Vec<i32>) {
        let changed = self.about_to_show(0);
        (if changed { ids } else { Vec::new() }, Vec::new())
    }
    #[zbus(signal)]
    async fn layout_updated(em: &zbus::object_server::SignalEmitter<'_>, revision: u32, parent: i32) -> zbus::Result<()>;
    #[zbus(signal)]
    async fn item_activation_requested(em: &zbus::object_server::SignalEmitter<'_>, id: i32, timestamp: u32) -> zbus::Result<()>;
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

#[cfg(test)]
mod tests {
    use super::*;

    fn tree() -> Vec<Node> {
        let mut r = Recorder::new(None);
        let mut m = Menus::record(&mut r);
        m.menu("File", |m| {
            m.item("New_Thing", "Ctrl+N", true);
            m.separator();
            m.check("Hidden", "", true);
        });
        m.menu("Help", |m| {
            m.item("About", "", false);
        });
        r.finish()
    }

    fn str_prop(p: &HashMap<String, OwnedValue>, k: &str) -> Option<String> {
        p.get(k).and_then(|v| String::try_from(v.try_clone().ok()?).ok())
    }

    #[test]
    fn layout_for_dbusmenu() {
        let t = tree();
        let (rev, (id, props, kids)) = get_layout(&t, 7, 0, -1);
        assert_eq!((rev, id, kids.len()), (7, 0, 2));
        assert_eq!(str_prop(&props, "children-display").as_deref(), Some("submenu"));
        // Depth 1: the menus without their rows.
        let (_, (_, _, top)) = get_layout(&t, 7, 0, 1);
        assert_eq!(top.len(), 2);
        let (_, (id, props, rows)) = get_layout(&t, 7, 1, -1);
        assert_eq!((id, rows.len()), (1, 3));
        assert_eq!(str_prop(&props, "label").as_deref(), Some("File"));
        let new = properties(&t[0].children[0]);
        assert_eq!(str_prop(&new, "label").as_deref(), Some("New__Thing"));
        assert!(new.contains_key("shortcut"));
        assert_eq!(str_prop(&properties(&t[0].children[1]), "type").as_deref(), Some("separator"));
        assert_eq!(str_prop(&properties(&t[0].children[2]), "toggle-type").as_deref(), Some("checkmark"));
        assert!(properties(&t[1].children[0]).contains_key("enabled"));
    }

    #[test]
    fn clicks_wait_for_the_app() {
        let am = AppMenu::inert();
        am.shared.state.lock().unwrap().tree = tree();
        let server = Server { shared: am.shared.clone() };
        server.event(2, "clicked".into(), owned(Value::from(0i32)), 0);
        server.event(6, "clicked".into(), owned(Value::from(0i32)), 0);
        server.event(1, "clicked".into(), owned(Value::from(0i32)), 0);
        assert_eq!(am.shared.state.lock().unwrap().clicks, vec![(2, "New_Thing".to_string())]);
    }
}
