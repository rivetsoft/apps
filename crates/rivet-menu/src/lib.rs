//! An app's menus, written once. The app writes them as egui menus are written, against
//! [Menus] instead of an `egui::Ui`:
//!
//! ```ignore
//! fn menus(&mut self, m: &mut Menus) {
//!     m.menu("File", |m| {
//!         if m.item("New Window", "Shift+Ctrl+N", true) {
//!             self.new_window();
//!         }
//!     });
//! }
//! ```
//!
//! [Menus::draw] draws them as the window's own menu bar. When a panel shows apps' menus (Rivet
//! Shell's app menu item, or any viewer that owns the AppMenu registrar), [AppMenu] records the
//! same function as a tree for dbusmenu instead, and a click on the panel is played back through
//! it on the app's own thread, so the very same `if m.item(…)` runs. docs/app-menu.md has the
//! design.

mod export;

pub use export::AppMenu;

/// What kind of row a [Node] is.
#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Item,
    /// A checkbox row, and whether it's checked.
    Check(bool),
    /// One of a set of choices, and whether it's the chosen one.
    Radio(bool),
    Separator,
    /// A row that opens more rows (`Node::children`). Every top-level menu is one.
    Submenu,
    /// A line that can't be chosen ("Nothing yet").
    Note,
}

/// One row of a recorded menu.
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    /// Given in the order the rows were written, from 1 (0 is the menu bar itself).
    pub id: i32,
    pub kind: Kind,
    pub label: String,
    /// The shortcut as the app shows it ("Shift+Ctrl+N"), or empty.
    pub keys: String,
    pub enabled: bool,
    pub children: Vec<Node>,
}

/// The rows being recorded, and the click being played back.
#[derive(Default)]
pub(crate) struct Recorder {
    /// The open levels: the bar, then each menu being written.
    stack: Vec<Vec<Node>>,
    next: i32,
    /// The row clicked on the panel: its id and the label it was shown with.
    fire: Option<(i32, String)>,
    pub(crate) fired: bool,
}

impl Recorder {
    pub(crate) fn new(fire: Option<(i32, String)>) -> Recorder {
        Recorder { stack: vec![Vec::new()], next: 1, fire, fired: false }
    }

    pub(crate) fn finish(mut self) -> Vec<Node> {
        self.stack.pop().unwrap_or_default()
    }

    fn push(&mut self, kind: Kind, label: &str, keys: &str, enabled: bool) -> bool {
        let id = self.next;
        self.next += 1;
        let hit = enabled && kind != Kind::Separator && self.fire.as_ref().is_some_and(|(i, l)| *i == id && l == label);
        if hit {
            self.fire = None;
            self.fired = true;
        }
        if let Some(level) = self.stack.last_mut() {
            level.push(Node { id, kind, label: label.to_string(), keys: keys.to_string(), enabled, children: Vec::new() });
        }
        hit
    }
}

enum Inner<'a> {
    Draw { ui: &'a mut egui::Ui, style: &'a dyn Fn(&mut egui::Ui) },
    Record(&'a mut Recorder),
}

/// Where an app writes its menus: drawn into the window, or recorded for the panel.
pub struct Menus<'a> {
    inner: Inner<'a>,
}

/// The look of an in-window menu: wide enough for shortcuts, with room around each row.
pub fn menu_style(ui: &mut egui::Ui) {
    ui.set_min_width(230.0);
    ui.spacing_mut().button_padding = egui::Vec2::new(10.0, 5.0);
    ui.spacing_mut().item_spacing.y = 3.0;
}

impl<'a> Menus<'a> {
    /// Draw into a menu bar (`egui::MenuBar::new().ui(ui, |ui| self.menus(&mut Menus::draw(ui)))`),
    /// each menu in [menu_style].
    pub fn draw(ui: &'a mut egui::Ui) -> Menus<'a> {
        Menus { inner: Inner::Draw { ui, style: &menu_style } }
    }

    /// Draw with a menu style of the app's own, applied inside every menu and submenu.
    pub fn draw_styled(ui: &'a mut egui::Ui, style: &'a dyn Fn(&mut egui::Ui)) -> Menus<'a> {
        Menus { inner: Inner::Draw { ui, style } }
    }

    pub(crate) fn record(r: &'a mut Recorder) -> Menus<'a> {
        Menus { inner: Inner::Record(r) }
    }

    /// Whether the rows are being recorded for the panel rather than drawn.
    pub fn recording(&self) -> bool {
        matches!(self.inner, Inner::Record(_))
    }

    /// The window's `Ui` while drawing, for something only the in-window menu has.
    pub fn ui(&mut self) -> Option<&mut egui::Ui> {
        match &mut self.inner {
            Inner::Draw { ui, .. } => Some(ui),
            Inner::Record(_) => None,
        }
    }

    /// A menu (on the bar) or a submenu (inside one). Drawing, `rows` runs only while it's open.
    pub fn menu(&mut self, label: &str, rows: impl FnOnce(&mut Menus)) {
        match &mut self.inner {
            Inner::Draw { ui, style } => {
                let style = *style;
                ui.menu_button(label, |ui| {
                    style(ui);
                    rows(&mut Menus { inner: Inner::Draw { ui, style } });
                });
            }
            Inner::Record(r) => {
                r.push(Kind::Submenu, label, "", true);
                r.stack.push(Vec::new());
                rows(&mut Menus { inner: Inner::Record(r) });
                let kids = r.stack.pop().unwrap_or_default();
                if let Some(last) = r.stack.last_mut().and_then(|l| l.last_mut()) {
                    last.children = kids;
                }
            }
        }
    }

    /// A row that does something; true when it was chosen (in the window or on the panel).
    pub fn item(&mut self, label: &str, keys: &str, enabled: bool) -> bool {
        match &mut self.inner {
            Inner::Draw { ui, .. } => {
                let b = egui::Button::new(label);
                let b = if keys.is_empty() { b } else { b.shortcut_text(keys) };
                let hit = ui.add_enabled(enabled, b).clicked();
                if hit {
                    ui.close();
                }
                hit
            }
            Inner::Record(r) => r.push(Kind::Item, label, keys, enabled),
        }
    }

    /// A row with a checkbox; true when it was chosen (the app flips the setting).
    pub fn check(&mut self, label: &str, keys: &str, on: bool) -> bool {
        match &mut self.inner {
            Inner::Draw { ui, .. } => {
                let hit = check_row(ui, on, label, keys);
                if hit {
                    ui.close();
                }
                hit
            }
            Inner::Record(r) => r.push(Kind::Check(on), label, keys, true),
        }
    }

    /// One of a set of choices; true when it was chosen.
    pub fn radio(&mut self, label: &str, keys: &str, on: bool) -> bool {
        match &mut self.inner {
            Inner::Draw { ui, .. } => {
                let b = egui::Button::selectable(on, label);
                let b = if keys.is_empty() { b } else { b.shortcut_text(keys) };
                let hit = ui.add(b).clicked();
                if hit {
                    ui.close();
                }
                hit
            }
            Inner::Record(r) => r.push(Kind::Radio(on), label, keys, true),
        }
    }

    pub fn separator(&mut self) {
        match &mut self.inner {
            Inner::Draw { ui, .. } => {
                ui.separator();
            }
            Inner::Record(r) => {
                r.push(Kind::Separator, "", "", true);
            }
        }
    }

    /// A line that can't be chosen, such as an empty list's "Nothing yet".
    pub fn note(&mut self, text: &str) {
        match &mut self.inner {
            Inner::Draw { ui, .. } => {
                ui.label(egui::RichText::new(text).weak());
            }
            Inner::Record(r) => {
                r.push(Kind::Note, text, "", false);
            }
        }
    }
}

/// A menu row with a box that's ticked when `on`, and its shortcut: true when clicked.
pub fn check_row(ui: &mut egui::Ui, on: bool, label: &str, keys: &str) -> bool {
    use egui::{Pos2, Rect, Stroke, Vec2};
    let btn = egui::Button::new(format!("        {label}"));
    let btn = if keys.is_empty() { btn } else { btn.shortcut_text(keys) };
    let resp = ui.add(btn);
    let v = ui.visuals();
    let r = Rect::from_center_size(Pos2::new(resp.rect.left() + 13.0, resp.rect.center().y), Vec2::splat(13.0));
    if on {
        ui.painter().rect_filled(r, 3.0, v.selection.bg_fill);
        let c = r.center();
        let s = Stroke::new(1.6, v.selection.stroke.color);
        ui.painter().line_segment([c + Vec2::new(-3.5, 0.0), c + Vec2::new(-1.0, 2.8)], s);
        ui.painter().line_segment([c + Vec2::new(-1.0, 2.8), c + Vec2::new(3.8, -2.8)], s);
    } else {
        ui.painter().rect_stroke(r, 3.0, Stroke::new(1.2, v.weak_text_color()), egui::StrokeKind::Inside);
    }
    resp.clicked()
}

/// A shortcut as dbusmenu has it: one list per key press, modifiers then the key
/// ("Shift+Ctrl+N" → `[["Shift", "Control", "N"]]`, "Ctrl++" → `[["Control", "plus"]]`).
pub fn shortcut(keys: &str) -> Vec<Vec<String>> {
    let keys = keys.trim();
    if keys.is_empty() {
        return Vec::new();
    }
    let (body, plus) = match keys.strip_suffix("++") {
        Some(b) => (b, true),
        None => (keys, keys == "+"),
    };
    let mut press: Vec<String> = if keys == "+" {
        Vec::new()
    } else {
        body.split('+')
            .filter(|p| !p.is_empty())
            .map(|p| match p {
                "Ctrl" => "Control".to_string(),
                "Meta" => "Super".to_string(),
                p => p.to_string(),
            })
            .collect()
    };
    if plus {
        press.push("plus".into());
    }
    vec![press]
}

/// A shortcut from dbusmenu, as the apps write them ("Shift+Ctrl+N").
pub fn shortcut_text(presses: &[Vec<String>]) -> String {
    presses
        .iter()
        .map(|p| {
            p.iter()
                .map(|k| match k.as_str() {
                    "Control" => "Ctrl",
                    "plus" => "+",
                    "minus" => "-",
                    k => k,
                })
                .collect::<Vec<_>>()
                .join("+")
        })
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(m: &mut Menus, hidden: bool, ran: &mut Vec<&'static str>) {
        m.menu("File", |m| {
            if m.item("New Window", "Shift+Ctrl+N", true) {
                ran.push("new window");
            }
            m.separator();
            if m.item("Close", "Ctrl+W", false) {
                ran.push("close");
            }
        });
        m.menu("View", |m| {
            if m.check("Show Hidden Files", "Ctrl+H", hidden) {
                ran.push("hidden");
            }
            m.menu("Sort", |m| {
                if m.radio("By Name", "", true) {
                    ran.push("by name");
                }
            });
        });
    }

    fn record(fire: Option<(i32, &str)>, ran: &mut Vec<&'static str>) -> (Vec<Node>, bool) {
        let mut r = Recorder::new(fire.map(|(i, l)| (i, l.to_string())));
        sample(&mut Menus::record(&mut r), true, ran);
        let fired = r.fired;
        (r.finish(), fired)
    }

    #[test]
    fn records_the_tree_in_order() {
        let (tree, _) = record(None, &mut Vec::new());
        assert_eq!(tree.iter().map(|n| (n.id, n.label.as_str())).collect::<Vec<_>>(), [(1, "File"), (5, "View")]);
        let file = &tree[0];
        assert_eq!(file.kind, Kind::Submenu);
        assert_eq!(file.children.iter().map(|n| n.id).collect::<Vec<_>>(), [2, 3, 4]);
        assert_eq!(file.children[0].keys, "Shift+Ctrl+N");
        assert_eq!(file.children[1].kind, Kind::Separator);
        assert!(!file.children[2].enabled);
        let view = &tree[1];
        assert_eq!(view.children[0].kind, Kind::Check(true));
        assert_eq!(view.children[1].children[0], Node { id: 8, kind: Kind::Radio(true), label: "By Name".into(), keys: String::new(), enabled: true, children: Vec::new() });
    }

    #[test]
    fn a_click_runs_the_same_code() {
        let mut ran = Vec::new();
        assert!(record(Some((6, "Show Hidden Files")), &mut ran).1);
        assert_eq!(ran, ["hidden"]);
        // A menu that changed since: the id now names another row, so nothing runs.
        let mut ran = Vec::new();
        assert!(!record(Some((6, "New Window")), &mut ran).1);
        assert!(ran.is_empty());
        // A disabled row never runs.
        assert!(!record(Some((4, "Close")), &mut ran).1);
        assert!(ran.is_empty());
    }

    #[test]
    fn shortcuts_both_ways() {
        assert_eq!(shortcut("Shift+Ctrl+N"), vec![vec!["Shift".to_string(), "Control".into(), "N".into()]]);
        assert_eq!(shortcut("Ctrl++"), vec![vec!["Control".to_string(), "plus".into()]]);
        assert_eq!(shortcut("Ctrl+-"), vec![vec!["Control".to_string(), "-".into()]]);
        assert!(shortcut("").is_empty());
        for k in ["Shift+Ctrl+N", "Ctrl++", "F1", "Alt+Left", "Ctrl+-"] {
            assert_eq!(shortcut_text(&shortcut(k)), k);
        }
    }
}
