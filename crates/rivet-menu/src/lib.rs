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

#![forbid(unsafe_code)]

mod export;
pub mod standard;

pub use export::AppMenu;
pub use rivet_look::keys::{Action, Keymap};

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

/// How wide a menu is at least, in the bar, the hamburger and on a right-click.
pub const MENU_WIDTH: f32 = 220.0;
/// The room around a menu row's label.
pub const ROW_PADDING: egui::Vec2 = egui::Vec2::new(10.0, 5.0);
/// The gap between menu rows.
pub const ROW_GAP: f32 = 3.0;

/// The look of every in-window menu: the bar's menus, the hamburger and right-click menus. Wide
/// enough for shortcuts, with room around each row, and wider still rather than wrap a row. An
/// app never sets a menu's width or padding of its own.
pub fn menu_style(ui: &mut egui::Ui) {
    ui.set_min_width(MENU_WIDTH);
    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
    ui.spacing_mut().button_padding = ROW_PADDING;
    ui.spacing_mut().item_spacing.y = ROW_GAP;
}

/// A right-click menu on `resp`, written as the bar's menus are: `rows` runs while it's open,
/// against [Menus], in [menu_style]. A [Menus::menu] inside it is a submenu. True while open.
///
/// ```ignore
/// rivet_menu::context(&resp, |m| {
///     if m.item("Rename", "F2", true) {
///         self.rename(&file);
///     }
/// });
/// ```
pub fn context(resp: &egui::Response, rows: impl FnOnce(&mut Menus)) -> bool {
    resp.context_menu(|ui| rows(&mut Menus::popup(ui))).is_some()
}

/// [context] opened at `at` instead of the pointer: a menu for something small (a dot, a row)
/// or opened from the keyboard (Shift+F10). The same flat rows as [context]; it opens below
/// `at`, or above when there's no room. `open` opens it this frame. True while open.
pub fn context_at(ctx: &egui::Context, id: egui::Id, at: egui::Pos2, layer: egui::LayerId, open: bool, rows: impl FnOnce(&mut Menus)) -> bool {
    egui::Popup::new(id, ctx.clone(), egui::PopupAnchor::Position(at), layer)
        .kind(egui::PopupKind::Menu)
        .layout(egui::Layout::top_down_justified(egui::Align::Min))
        .style(egui::containers::menu::menu_style)
        .align(egui::RectAlign::BOTTOM_START)
        .align_alternatives(&[egui::RectAlign::TOP_START])
        .open_memory(open.then_some(egui::SetOpenCommand::Bool(true)))
        .show(|ui| rows(&mut Menus::popup(ui)))
        .is_some()
}

/// The three-bar menu button of an app without a menu bar, opening the app's menus (the same
/// function the bar and the App Menu draw from), each top-level menu as a submenu.
///
/// ```ignore
/// rivet_menu::hamburger(ui, "Menu", |m| self.menus(m));
/// ```
pub fn hamburger(ui: &mut egui::Ui, tip: &str, rows: impl FnOnce(&mut Menus)) -> egui::Response {
    rivet_look::toolbar::menu_button(ui, tip, |ui| rows(&mut Menus::popup(ui)))
}

/// Where an app's menus are drawn this frame. [AppMenu::placement] gives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placement {
    /// The in-window menu bar ([Menus::draw]).
    Bar,
    /// The toolbar's three-bar button ([hamburger]).
    Hamburger,
    /// On the panel's App Menu: neither the bar nor the hamburger is drawn.
    Panel,
}

impl Placement {
    /// Where the menus go, from the app's menu bar setting ([bar::shown]) and whether a panel
    /// shows them ([AppMenu::shown]).
    pub fn of(bar: bool, on_panel: bool) -> Placement {
        if on_panel {
            Placement::Panel
        } else if bar {
            Placement::Bar
        } else {
            Placement::Hamburger
        }
    }
}

/// The menu bar switch every app with menus reads from its settings file. The bar is on by
/// default only in the apps people use with it (Files, Edit, Notes, FTP and Mail); every other app
/// opens with its hamburger, and a person can turn the bar on in any of them.
pub mod bar {
    /// The settings key: `show_menubar=true` or `false`.
    pub const KEY: &str = "show_menubar";
    /// The programs whose bar is on when the key isn't set (Files is the `rivet-files` program).
    pub const ON_BY_DEFAULT: &[&str] = &["rivet-files", "rivet-edit", "rivet-notes", "rivet-ftp", "rivet-mail"];
    /// The shortcut that shows and hides the bar.
    pub const SHORTCUT: &str = "Ctrl+M";

    /// Whether `program` shows its bar before a person chooses.
    pub fn default_for(program: &str) -> bool {
        ON_BY_DEFAULT.contains(&program)
    }

    /// Whether `program` shows its bar, from the key's value in its settings file (`None` when
    /// it isn't there; anything but `true`, `1`, `false` or `0` counts as not there).
    pub fn shown(value: Option<&str>, program: &str) -> bool {
        match value.map(str::trim) {
            Some("true" | "1") => true,
            Some("false" | "0") => false,
            _ => default_for(program),
        }
    }
}

impl<'a> Menus<'a> {
    /// Draw into a menu bar (`egui::MenuBar::new().ui(ui, |ui| self.menus(&mut Menus::draw(ui)))`),
    /// each menu in [menu_style].
    pub fn draw(ui: &'a mut egui::Ui) -> Menus<'a> {
        Menus { inner: Inner::Draw { ui, style: &menu_style } }
    }

    /// Draw the rows straight into an open popup (a right-click menu, the hamburger, a button's
    /// menu), in [menu_style]; a [Menus::menu] in it is a submenu. [context] and [hamburger] use
    /// it, so an app rarely needs it.
    pub fn popup(ui: &'a mut egui::Ui) -> Menus<'a> {
        menu_style(ui);
        Menus { inner: Inner::Draw { ui, style: &menu_style } }
    }

    /// Draw with a menu style of the app's own, applied inside every menu and submenu. Kept for
    /// the apps that still pass their own copy (Files, FTP) until they draw with [Menus::draw];
    /// new code uses [Menus::draw], so every menu has the one [menu_style].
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

    /// `item`, with a line shown when the pointer rests on it in the window ("Opens it in your
    /// web browser"). The panel's App Menu shows the row without it.
    pub fn item_tip(&mut self, label: &str, keys: &str, enabled: bool, tip: &str) -> bool {
        match &mut self.inner {
            Inner::Draw { ui, .. } => {
                let b = egui::Button::new(label);
                let b = if keys.is_empty() { b } else { b.shortcut_text(keys) };
                let r = ui.add_enabled(enabled, b);
                let r = if enabled { r.on_hover_text(tip) } else { r.on_disabled_hover_text(tip) };
                let hit = r.clicked();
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
                let hit = radio_row(ui, on, label, keys);
                if hit {
                    ui.close();
                }
                hit
            }
            Inner::Record(r) => r.push(Kind::Radio(on), label, keys, true),
        }
    }

    /// A row for an action ([rivet_look::keys::Action]): its words, and the key it has now in
    /// `keys`, so a key the person changed shows in the window and on the panel at once.
    /// True when it was chosen; the app runs the action as it does for the key.
    pub fn action(&mut self, keys: &Keymap, action: &Action, enabled: bool) -> bool {
        self.item(action.words(), &keys.shown(action), enabled)
    }

    /// [Menus::action] as a row with a checkbox (a setting the action flips).
    pub fn action_check(&mut self, keys: &Keymap, action: &Action, on: bool) -> bool {
        self.check(action.words(), &keys.shown(action), on)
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
    if rivet_look::theme::beige_drawn() {
        // Aged Beige: a well with a tick, as its check boxes are, which shows on a lit row too.
        rivet_look::beige::paint_check(ui.painter(), r, on, &rivet_look::beige::of(v));
    } else if on {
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

/// A menu row with a dot that's filled when `on` (one of a set of choices), and its shortcut:
/// true when clicked. Drawn like `check_row`, so the chosen row is marked, not filled.
pub fn radio_row(ui: &mut egui::Ui, on: bool, label: &str, keys: &str) -> bool {
    use egui::{Pos2, Stroke};
    use rivet_look::a11y::{Access, Role};
    let btn = egui::Button::new(format!("        {label}"));
    let btn = if keys.is_empty() { btn } else { btn.shortcut_text(keys) };
    let resp = ui.add(btn).role(Role::RadioButton, label).selected(on);
    let v = ui.visuals();
    let c = Pos2::new(resp.rect.left() + 13.0, resp.rect.center().y);
    if rivet_look::theme::beige_drawn() {
        // Aged Beige: a round well with a dot, as its radio buttons are.
        let b = rivet_look::beige::of(v);
        ui.painter().circle(c, 6.5, b.well, rivet_look::beige::stroke(rivet_look::beige::Bevel::Sunken, &b));
        if on {
            ui.painter().circle_filled(c, 2.6, b.text);
        }
    } else if on {
        ui.painter().circle_filled(c, 6.5, v.selection.bg_fill);
        ui.painter().circle_filled(c, 2.6, v.selection.stroke.color);
    } else {
        ui.painter().circle_stroke(c, 6.0, Stroke::new(1.2, v.weak_text_color()));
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
    fn the_bar_is_on_by_default_in_five_apps() {
        for p in ["rivet-files", "rivet-edit", "rivet-notes", "rivet-ftp", "rivet-mail"] {
            assert!(bar::shown(None, p), "{p}");
            assert!(!bar::shown(Some("false"), p), "{p}");
            assert!(bar::shown(Some("maybe"), p), "{p}");
        }
        for p in ["rivet-terminal", "rivet-calendar", "rivet-contacts", "rivet-cinema"] {
            assert!(!bar::shown(None, p), "{p}");
            assert!(bar::shown(Some("true"), p), "{p}");
            assert!(bar::shown(Some(" 1 "), p), "{p}");
        }
    }

    #[test]
    fn the_panel_takes_the_menus_from_bar_and_hamburger() {
        assert_eq!(Placement::of(true, false), Placement::Bar);
        assert_eq!(Placement::of(false, false), Placement::Hamburger);
        assert_eq!(Placement::of(true, true), Placement::Panel);
        assert_eq!(Placement::of(false, true), Placement::Panel);
        assert_eq!(AppMenu::inert().placement(true), Placement::Bar);
        assert_eq!(AppMenu::shown_for_check().placement(false), Placement::Panel);
    }

    const SCREEN: egui::Rect = egui::Rect { min: egui::Pos2::ZERO, max: egui::Pos2::new(600.0, 400.0) };

    fn run(ctx: &egui::Context, events: Vec<egui::Event>, draw: impl FnMut(&mut egui::Ui)) {
        let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(SCREEN), events, ..Default::default() }, draw);
        out.textures_delta.clear();
    }

    fn press(at: egui::Pos2, button: egui::PointerButton, pressed: bool) -> Vec<egui::Event> {
        vec![egui::Event::PointerMoved(at), egui::Event::PointerButton { pos: at, button, pressed, modifiers: egui::Modifiers::NONE }]
    }

    /// What the menu showed in one frame: its width, and where its first row was.
    #[derive(Default)]
    struct Seen {
        width: f32,
        first: Option<egui::Pos2>,
        chosen: Vec<&'static str>,
        open: bool,
    }

    fn rows(m: &mut Menus, seen: &mut Seen) {
        if let Some(ui) = m.ui() {
            seen.width = ui.min_rect().width().max(ui.available_width());
            seen.first = Some(ui.next_widget_position() + egui::Vec2::new(20.0, 2.0));
            assert_eq!(ui.spacing().button_padding, ROW_PADDING);
        }
        if m.item("Rename", "F2", true) {
            seen.chosen.push("rename");
        }
        m.separator();
        m.menu("Open With", |m| {
            m.item("Rivet Edit", "", true);
        });
    }

    fn right_click_frame(ctx: &egui::Context, events: Vec<egui::Event>) -> Seen {
        let mut seen = Seen::default();
        run(ctx, events, |ui| {
            let resp = ui.add_sized([200.0, 40.0], egui::Label::new("A file").sense(egui::Sense::click()));
            seen.open = context(&resp, |m| rows(m, &mut seen));
        });
        seen
    }

    #[test]
    fn a_right_click_menu_is_written_as_menus_are() {
        let ctx = egui::Context::default();
        let on = egui::Pos2::new(30.0, 20.0);
        assert!(!right_click_frame(&ctx, Vec::new()).open);
        right_click_frame(&ctx, press(on, egui::PointerButton::Secondary, true));
        right_click_frame(&ctx, press(on, egui::PointerButton::Secondary, false));
        let seen = right_click_frame(&ctx, Vec::new());
        assert!(seen.open);
        assert!(seen.width >= MENU_WIDTH, "{}", seen.width);
        let row = seen.first.unwrap();
        right_click_frame(&ctx, press(row, egui::PointerButton::Primary, true));
        let seen = right_click_frame(&ctx, press(row, egui::PointerButton::Primary, false));
        assert_eq!(seen.chosen, ["rename"]);
        assert!(!right_click_frame(&ctx, Vec::new()).open, "choosing a row closes the menu");
    }

    #[test]
    fn the_hamburger_draws_the_same_menus() {
        let ctx = egui::Context::default();
        let frame = |events: Vec<egui::Event>| {
            let mut ran = Vec::new();
            let mut menus = 0;
            run(&ctx, events, |ui| {
                hamburger(ui, "Menu", |m| {
                    menus += 1;
                    assert!(!m.recording());
                    let width = m.ui().map(|ui| ui.min_rect().width().max(ui.available_width())).unwrap_or(0.0);
                    assert!(width >= MENU_WIDTH, "{width}");
                    sample(m, false, &mut ran);
                });
            });
            menus
        };
        let at = egui::Pos2::new(10.0, 10.0);
        assert_eq!(frame(Vec::new()), 0);
        frame(press(at, egui::PointerButton::Primary, true));
        frame(press(at, egui::PointerButton::Primary, false));
        assert_eq!(frame(Vec::new()), 1);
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
