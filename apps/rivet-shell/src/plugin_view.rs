//! A plugin's own popup (Shell plugin API 2): the plugin says what the popup holds as a tree of
//! nodes from a closed list (a search field, sections, apps, rows, a choice, text, a scrolling
//! part, a strip along the bottom with the person and the power buttons), and the shell draws
//! it with rivet-look in every style, fills in what only it knows (the apps and their icons, the
//! person's name and picture, the power actions this computer allows), and does the searching,
//! the keyboard and the screen reader's names itself. What the person does is told to the
//! plugin as a `view` event; it answers with a new tree.

use eframe::egui::{self, Align2, Color32, Key, Modifiers, Pos2, Rect, Sense, Stroke, Vec2};
use rivet_i18n::t;
use rivet_look::a11y::{Access, Role};
use rivet_look::palette::mix;
use rivet_look::quick;
use rivet_look::search::{SearchBox, SearchKey};
use rivet_look::theme::{r_md, r_sm};
use rivet_xdg::launch::DesktopApp;
use serde_json::Value;

use crate::plugins::{Event, MenuRow};
use crate::sys::Power;
use crate::ui::{Act, Kit, Model, find_app, hover_fill, one_line, ui_font};

/// The most nodes a view may have.
const MOST: usize = 400;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct View {
    pub width: f32,
    pub height: f32,
    /// Its name, for the screen reader.
    pub title: String,
    /// Told to the plugin (as a `back` action) when Esc is pressed with nothing typed, instead
    /// of closing: a part of the popup to go back from.
    pub back: String,
    /// Words down the left side, drawn in Aged Beige only.
    pub banner: String,
    pub body: Vec<Node>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Layout {
    #[default]
    Grid,
    List,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Group {
    #[default]
    None,
    Category,
    Alpha,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum When {
    #[default]
    Always,
    Marked,
    Unmarked,
}

/// An entry in an app's right-click menu that the plugin is told of.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct AppAction {
    pub id: String,
    pub label: String,
    pub when: When,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Button {
    pub id: String,
    pub label: String,
    /// It goes back: an arrow before the label rather than after it.
    pub back: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Node {
    Search {
        hint: String,
    },
    Section {
        title: String,
        button: Option<Button>,
    },
    /// Apps: every one (None) or these, by desktop id.
    Apps {
        id: String,
        apps: Option<Vec<String>>,
        layout: Layout,
        group: Group,
        columns: usize,
        reorder: bool,
        marked: Vec<String>,
        menu: Vec<AppAction>,
        empty: String,
    },
    Rows {
        id: String,
        rows: Vec<MenuRow>,
        empty: String,
    },
    Choice {
        id: String,
        options: Vec<(String, String)>,
        value: String,
    },
    Text {
        text: String,
        quiet: bool,
    },
    Scroll(Vec<Node>),
    Strip(Vec<Node>),
    User,
    Power(Vec<Power>),
}

/// The longest a text in a view may be, in characters; the rest is cut.
pub const LONGEST: usize = 500;

/// A text, cut to `LONGEST`.
pub fn cut(t: &str) -> String {
    t.chars().take(LONGEST).collect()
}

fn s(v: &Value, k: &str) -> String {
    cut(v.get(k).and_then(|x| x.as_str()).unwrap_or(""))
}

fn b(v: &Value, k: &str) -> bool {
    v.get(k).and_then(|x| x.as_bool()).unwrap_or(false)
}

fn strings(v: &Value, k: &str) -> Vec<String> {
    v.get(k).and_then(|x| x.as_array()).map(|a| a.iter().filter_map(|x| x.as_str()).take(2000).map(cut).collect()).unwrap_or_default()
}

/// A power action by its name in the settings file.
pub fn power_named(name: &str) -> Option<Power> {
    crate::power_ui::actions().into_iter().find(|a| a.key == name).map(|a| a.power)
}

/// The popup a plugin gave, as far as it's one the shell can draw; None for anything else.
pub fn parse(v: &Value) -> Option<View> {
    let body = v.get("body")?.as_array()?;
    let mut left = MOST;
    let num = |k: &str, d: f32| v.get(k).and_then(|x| x.as_f64()).map(|n| n as f32).unwrap_or(d);
    Some(View { width: num("width", 560.0).clamp(280.0, 900.0), height: num("height", 620.0).clamp(200.0, 1000.0), title: s(v, "title"), back: s(v, "back"), banner: s(v, "banner"), body: nodes(body, 0, &mut left) })
}

fn nodes(list: &[Value], depth: usize, left: &mut usize) -> Vec<Node> {
    let mut out = Vec::new();
    for n in list {
        if *left == 0 {
            break;
        }
        *left -= 1;
        if let Some(node) = node(n, depth, left) {
            out.push(node);
        }
    }
    out
}

fn node(n: &Value, depth: usize, left: &mut usize) -> Option<Node> {
    let kids = |k: &str, left: &mut usize| if depth < 2 { n.get(k).and_then(|x| x.as_array()).map(|a| nodes(a, depth + 1, left)).unwrap_or_default() } else { Vec::new() };
    Some(match s(n, "kind").as_str() {
        "search" => Node::Search { hint: s(n, "hint") },
        "section" => Node::Section { title: s(n, "title"), button: n.get("button").map(|x| Button { id: s(x, "id"), label: s(x, "label"), back: b(x, "back") }).filter(|x| !x.id.is_empty() && !x.label.is_empty()) },
        "apps" => Node::Apps {
            id: s(n, "id"),
            apps: match n.get("apps") {
                Some(Value::Array(_)) => Some(strings(n, "apps")),
                _ => None,
            },
            layout: if s(n, "layout") == "list" { Layout::List } else { Layout::Grid },
            group: match s(n, "group").as_str() {
                "category" => Group::Category,
                "alpha" => Group::Alpha,
                _ => Group::None,
            },
            columns: n.get("columns").and_then(|x| x.as_u64()).unwrap_or(0).min(12) as usize,
            reorder: b(n, "reorder"),
            marked: strings(n, "marked"),
            menu: n
                .get("menu")
                .and_then(|x| x.as_array())
                .map(|a| {
                    a.iter()
                        .take(12)
                        .map(|r| AppAction {
                            id: s(r, "id"),
                            label: s(r, "label"),
                            when: match s(r, "when").as_str() {
                                "marked" => When::Marked,
                                "unmarked" => When::Unmarked,
                                _ => When::Always,
                            },
                        })
                        .filter(|r| !r.id.is_empty() && !r.label.is_empty())
                        .collect()
                })
                .unwrap_or_default(),
            empty: s(n, "empty"),
        },
        "rows" => Node::Rows { id: s(n, "id"), rows: crate::plugins::menu_rows(n.get("rows").and_then(|x| x.as_array()).map(|a| a.as_slice()).unwrap_or_default(), 1), empty: s(n, "empty") },
        "choice" => Node::Choice { id: s(n, "id"), options: n.get("options").and_then(|x| x.as_array()).map(|a| a.iter().take(6).map(|o| (s(o, "id"), s(o, "label"))).filter(|(i, l)| !i.is_empty() && !l.is_empty()).collect()).unwrap_or_default(), value: s(n, "value") },
        "text" => Node::Text { text: s(n, "text"), quiet: b(n, "quiet") },
        "scroll" => Node::Scroll(kids("body", left)),
        "strip" => Node::Strip(kids("items", left)),
        "user" => Node::User,
        "power" => Node::Power(strings(n, "actions").iter().filter_map(|a| power_named(a)).collect()),
        _ => return None,
    })
}

/// What the popup keeps while it's open.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct State {
    /// What's typed into its search.
    pub query: String,
    /// The thing the keyboard is on, by its place among what can be chosen.
    pub sel: Option<usize>,
    /// A power action clicked once, waiting for the second click.
    pub confirm: Option<Power>,
    /// An app's right-click menu.
    pub menu: Option<AppMenu>,
    /// An app being dragged along its node: the node and the app.
    pub drag: Option<(String, String)>,
    /// A node's apps in the order the person left them, until the plugin's next answer: the
    /// node, the new order and the one it replaced.
    pub order: Option<(String, Vec<String>, Vec<String>)>,
    /// The keyboard moved last frame: what it's on is scrolled into view.
    pub moved: bool,
}

/// An app's right-click menu: its apps node, the app, where it opens and the row the keys are on.
#[derive(Clone, Debug, PartialEq)]
pub struct AppMenu {
    pub node: String,
    pub app: String,
    pub at: Pos2,
    pub item: Option<usize>,
}

/// Something the keyboard can be on.
#[derive(Clone, Debug, PartialEq)]
enum What {
    App { node: String, app: String, reorder: bool },
    Button { node: String },
    Row { node: String, id: String },
    Choice { node: String, value: String },
    Power(Power),
}

struct Target {
    rect: Rect,
    what: What,
    /// Which part it's in: Tab goes from one part to the next.
    part: usize,
}

fn ev(node: &str, action: &str, more: &[(&str, &str)]) -> Event {
    let mut d = vec![("id", node), ("action", action)];
    d.extend_from_slice(more);
    Event::new("view", &d)
}

/// Every node, the ones in a scrolling part too.
fn all_nodes(view: &View) -> impl Iterator<Item = &Node> {
    view.body.iter().flat_map(|n| match n {
        Node::Scroll(k) | Node::Strip(k) => std::iter::once(n).chain(k.iter()).collect::<Vec<_>>(),
        n => vec![n],
    })
}

/// Esc in the popup: closes an app's menu, empties the search, or goes back (when the plugin
/// asked for that) before the popup closes. True when it was used for one of those.
pub fn escape(ctx: &egui::Context, pid: &str, st: &mut State, m: &mut Model) -> bool {
    let used = if st.menu.is_some() {
        st.menu = None;
        true
    } else if !st.query.is_empty() {
        st.query.clear();
        st.sel = None;
        true
    } else if let Some(back) = view_of(m, pid).map(|v| v.back.clone()).filter(|b| !b.is_empty()) {
        m.acts.push(Act::Plugin(pid.to_string(), ev(&back, "back", &[])));
        st.sel = None;
        true
    } else {
        false
    };
    if used {
        ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
    }
    used
}

fn view_of<'a>(m: &Model<'a>, pid: &str) -> Option<&'a View> {
    crate::plugins::item(&m.extra.plugins, pid).and_then(|i| i.popup.as_ref())
}

/// The popup's size on a screen.
pub fn size(m: &Model, pid: &str, full: Rect) -> Vec2 {
    match view_of(m, pid) {
        Some(v) => Vec2::new(v.width.min(full.width() - 24.0), v.height.min(full.height() - 80.0)),
        None => Vec2::new(320.0, 120.0),
    }
}

/// The freedesktop main categories, in the order they're listed, each with its name.
pub fn categories() -> [(&'static str, &'static str); 11] {
    [
        ("Utility", t!("view-category-accessories")),
        ("Development", t!("view-category-development")),
        ("Education", t!("view-category-education")),
        ("Game", t!("view-category-games")),
        ("Graphics", t!("view-category-graphics")),
        ("Network", t!("view-category-internet")),
        ("Office", t!("view-category-office")),
        ("Science", t!("view-category-science")),
        ("AudioVideo", t!("view-category-sound-and-video")),
        ("Settings", t!("view-category-settings")),
        ("System", t!("view-category-system")),
    ]
}

/// An app's category: its place in `categories` (the last place for Other), and its name.
pub fn category_of(app: &DesktopApp) -> (usize, &'static str) {
    let cats = categories();
    for c in &app.categories {
        let c = match c.as_str() {
            "Audio" | "Video" => "AudioVideo",
            "DesktopSettings" | "HardwareSettings" => "Settings",
            c => c,
        };
        if let Some(k) = cats.iter().position(|(id, _)| *id == c) {
            return (k, cats[k].1);
        }
    }
    (cats.len(), t!("view-category-other"))
}

/// The heading an app is listed under: its category, or its name's first letter.
fn heading_of(app: &DesktopApp, group: Group) -> (usize, String) {
    match group {
        Group::None => (0, String::new()),
        Group::Category => {
            let (k, name) = category_of(app);
            (k, name.to_string())
        }
        Group::Alpha => {
            let c = app.name.chars().next().map(|c| c.to_uppercase().collect::<String>()).unwrap_or_default();
            let c = if !c.is_empty() && c.chars().all(char::is_alphabetic) { c } else { "#".to_string() };
            (0, c)
        }
    }
}

type Order = Option<(String, Vec<String>, Vec<String>)>;

/// The apps a node shows, in order (`order`: the person's new order, until the plugin answers).
fn apps_of<'a>(m: &Model<'a>, id: &str, apps: &Option<Vec<String>>, group: Group, order: &Order) -> Vec<&'a DesktopApp> {
    match apps {
        Some(ids) => {
            let ids = match order {
                Some((n, new, old)) if n == id && old == ids => new,
                _ => ids,
            };
            let mut seen: Vec<&str> = Vec::new();
            ids.iter()
                .filter_map(|i| find_app(m.apps, i))
                .filter(|a| {
                    let new = !seen.contains(&a.id.as_str());
                    seen.push(&a.id);
                    new
                })
                .collect()
        }
        None => {
            let hide = crate::launcher::hidden(m.s, m.apps);
            let mut all: Vec<&DesktopApp> = m.apps.iter().filter(|a| !hide.contains(&a.id.as_str())).collect();
            all.sort_by_cached_key(|a| (heading_of(a, group), a.name.to_lowercase()));
            all
        }
    }
}

fn plain(id: &str) -> String {
    id.trim_end_matches(".desktop").to_string()
}

const ICON: f32 = 36.0;
const GAP: f32 = 4.0;
const ROW: f32 = 36.0;
const HEAD: f32 = 26.0;
const STRIP: f32 = 56.0;
const BANNER: f32 = 30.0;

/// The tiles' size in a grid of `cols` across `w`.
fn tile(w: f32, cols: usize) -> Vec2 {
    Vec2::new(((w - (cols as f32 - 1.0) * GAP) / cols as f32).floor(), ICON + 44.0)
}

fn cols_for(w: f32, asked: usize) -> usize {
    if asked > 0 { asked } else { ((w + GAP) / (84.0 + GAP)).floor().max(1.0) as usize }
}

/// How tall a node is drawn, for the room a scrolling part leaves for what comes after it.
fn height_of(n: &Node, m: &Model, w: f32, order: &Order) -> f32 {
    match n {
        Node::Search { .. } => 40.0 + 10.0,
        Node::Section { .. } => 32.0,
        Node::Choice { .. } => 36.0,
        Node::Text { .. } => 24.0,
        Node::Strip(_) | Node::User | Node::Power(_) => STRIP + 2.0,
        Node::Rows { rows, .. } => rows.iter().map(|r| if r.heading { HEAD } else if r.sub.is_empty() { ROW } else { ROW + 6.0 } + 2.0).sum::<f32>().max(ROW),
        Node::Apps { id, apps, layout, group, columns, .. } => {
            let list = apps_of(m, id, apps, *group, order);
            match layout {
                Layout::Grid => {
                    let c = cols_for(w, *columns);
                    (list.len().div_ceil(c).max(1) as f32) * (tile(w, c).y + GAP)
                }
                Layout::List => {
                    let mut heads: Vec<String> = list.iter().map(|a| heading_of(a, *group).1).collect();
                    heads.dedup();
                    list.len().max(1) as f32 * (ROW + 2.0) + if *group == Group::None { 0.0 } else { heads.len() as f32 * (HEAD + 2.0) }
                }
            }
        }
        Node::Scroll(kids) => kids.iter().map(|k| height_of(k, m, w, order)).sum(),
    }
}

/// What a frame of the popup gathers as it draws.
struct Frame<'k> {
    targets: Vec<Target>,
    part: usize,
    sel: Option<usize>,
    /// The thing chosen this frame (a click), to do once the drawing is done.
    chosen: Option<What>,
    /// A drag let go: the node, the app and the place it was dropped.
    drop: Option<(String, String, usize)>,
    /// An app's menu asked for (a right-click): the node, the app, where.
    menu: Option<(String, String, Pos2)>,
    kit: &'k mut Kit,
    accent: Color32,
    kind: crate::chrome::Kind,
    moved: bool,
    /// The search field, whose active descendant is the thing the keyboard is on.
    search: Option<egui::Id>,
}

impl Frame<'_> {
    /// A place for something that can be chosen: whether the keyboard is on it.
    fn add(&mut self, rect: Rect, what: What) -> bool {
        let k = self.targets.len();
        self.targets.push(Target { rect, what, part: self.part });
        self.sel == Some(k)
    }

    /// Tell the screen reader which thing the keyboard is on, from the search field.
    fn active(&self, ctx: &egui::Context, resp: &egui::Response) {
        if let Some(id) = self.search {
            ctx.accesskit_node_builder(id, |n| n.set_active_descendant(resp.id.accesskit_id()));
        }
    }
}

/// The chosen thing's fill: the selection's, or a hover.
fn mark(p: &egui::Painter, r: Rect, chosen: bool, hot: bool, v: &egui::Visuals) {
    if chosen {
        rivet_look::theme::paint_selected(p, r, r_md(), v, v.panel_fill, false);
    } else if hot {
        hover_fill(p, r, v);
    }
}

fn ink(chosen: bool, v: &egui::Visuals) -> Color32 {
    if chosen { rivet_look::theme::selected_text(v, v.text_color()) } else { v.text_color() }
}

pub fn popup(ui: &mut egui::Ui, pid: &str, st: &mut State, focus: bool, m: &mut Model, kit: &mut Kit) {
    let Some(view) = view_of(m, pid).cloned() else {
        m.acts.push(Act::Close);
        return;
    };
    ui.visuals_mut().text_cursor.blink = false;
    ui.spacing_mut().interact_size.y = 24.0;
    ui.spacing_mut().item_spacing = Vec2::new(GAP, 2.0);
    let v = ui.visuals().clone();
    let kind = crate::chrome::of(ui.ctx());
    // The order the person dragged in stays until the plugin says otherwise.
    if let Some((node, _, old)) = &st.order
        && !all_nodes(&view).any(|n| matches!(n, Node::Apps { id, apps: Some(a), .. } if id == node && a == old))
    {
        st.order = None;
    }
    let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(ui.max_rect()).layout(egui::Layout::top_down(egui::Align::Min)));
    // Aged Beige: the words down the left side, on the title bar's gradient.
    if kind == crate::chrome::Kind::Beige && !view.banner.is_empty() {
        let full = ui.max_rect();
        let band = Rect::from_min_size(full.min, Vec2::new(BANNER, full.height()));
        let c = rivet_look::beige::of(&v);
        let col = rivet_look::beige::paint_title(ui.painter(), band, &c, true);
        let g = ui.painter().layout_no_wrap(view.banner.clone(), ui_font(19.0), col);
        let at = Pos2::new(band.center().x - g.size().y / 2.0, band.bottom() - 10.0);
        ui.painter().add(egui::epaint::TextShape::new(at, g, col).with_angle(-std::f32::consts::FRAC_PI_2));
        let rest = Rect::from_min_max(Pos2::new(band.right() + 10.0, full.top()), full.max);
        ui = ui.new_child(egui::UiBuilder::new().max_rect(rest).layout(egui::Layout::top_down(egui::Align::Min)));
        ui.spacing_mut().item_spacing = Vec2::new(GAP, 2.0);
    }
    let ui = &mut ui;
    let accent = kit.accent(m.s);
    let mut f = Frame { targets: Vec::new(), part: 0, sel: st.sel, chosen: None, drop: None, menu: None, kit, accent, kind, moved: std::mem::take(&mut st.moved), search: None };
    let w = ui.available_width();
    let searching = !st.query.trim().is_empty();
    let mut key: Option<SearchKey> = None;
    let mut results_drawn = false;
    for (i, n) in view.body.iter().enumerate() {
        f.part += 1;
        let after = &view.body[i + 1..];
        // While something is typed, the results take the place of everything but the strip
        // along the bottom.
        if searching && !matches!(n, Node::Search { .. } | Node::Strip(_) | Node::User | Node::Power(_)) {
            if !results_drawn {
                results_drawn = true;
                let tail: f32 = after.iter().filter(|x| matches!(x, Node::Strip(_) | Node::User | Node::Power(_))).map(|x| height_of(x, m, w, &st.order)).sum();
                results(ui, &view, pid, &mut f, m, &st.query, tail);
            }
            continue;
        }
        match n {
            Node::Search { hint } => {
                let well = mix(v.panel_fill, v.text_color(), 0.07);
                let hint = if hint.is_empty() { t!("view-type-to-search") } else { hint.as_str() };
                let before = st.query.clone();
                let in_results = st.sel.is_some() && st.query.is_empty();
                let out = SearchBox::new(&mut st.query, ("plugin-view-search", pid.to_string()), hint).size(40.0, 15.0).fill(well).hold_focus(true).focus(focus).results(true, in_results || st.sel.is_some()).show(ui);
                f.search = Some(out.response.id);
                key = out.key;
                if st.query != before {
                    st.sel = if st.query.trim().is_empty() { None } else { Some(0) };
                    f.sel = st.sel;
                }
                ui.add_space(10.0);
            }
            _ => {
                let tail: f32 = after.iter().map(|x| height_of(x, m, w, &st.order)).sum();
                draw(ui, n, pid, st, &mut f, m, tail);
            }
        }
    }
    let targets = std::mem::take(&mut f.targets);
    // The menu of an app opened with a right-click (or the menu key).
    if let Some((node, app, at)) = f.menu.take() {
        st.menu = Some(AppMenu { node, app, at, item: None });
    }
    let mut menu_choice: Option<Vec<Act>> = None;
    if let Some(mn) = st.menu.clone() {
        menu_choice = app_menu(ui, pid, &view, st, mn, m);
    }
    // The keyboard: arrows go to the nearest thing that way, Tab to the next part, Enter does
    // it, the menu key opens an app's menu, Ctrl and an arrow moves an app along its node.
    if st.menu.is_none() && menu_choice.is_none() {
        let k = |key: Key, mods: Modifiers| ui.input_mut(|i| i.consume_key(mods, key));
        let (mut up, mut down, mut left, mut right, mut enter) = (k(Key::ArrowUp, Modifiers::NONE), k(Key::ArrowDown, Modifiers::NONE), false, false, k(Key::Enter, Modifiers::NONE));
        if st.query.is_empty() || st.sel.is_some() {
            left = k(Key::ArrowLeft, Modifiers::NONE);
            right = k(Key::ArrowRight, Modifiers::NONE);
        }
        match key {
            Some(SearchKey::Up) => up = true,
            Some(SearchKey::Down) => down = true,
            Some(SearchKey::Left) => left = true,
            Some(SearchKey::Right) => right = true,
            Some(SearchKey::Enter) => enter = true,
            _ => {}
        }
        let tab = k(Key::Tab, Modifiers::NONE);
        let back_tab = k(Key::Tab, Modifiers::SHIFT);
        let n = targets.len();
        let now = st.sel.filter(|s| *s < n);
        let mut next = now;
        if n > 0 {
            if up || down || left || right {
                next = Some(match now {
                    None => 0,
                    Some(c) => step(
                        &targets,
                        c,
                        if left {
                            -1
                        } else if right {
                            1
                        } else {
                            0
                        },
                        if up {
                            -1
                        } else if down {
                            1
                        } else {
                            0
                        },
                    )
                    .unwrap_or(c),
                });
            }
            if tab || back_tab {
                next = Some(tab_to(&targets, now, back_tab));
            }
        }
        if next != now {
            st.sel = next;
            st.moved = true;
            st.confirm = None;
            ui.ctx().request_repaint();
        }
        // Ctrl and an arrow: the app chosen moves along its node.
        if let Some(c) = st.sel.filter(|c| *c < n)
            && let What::App { node, app, reorder: true } = &targets[c].what
        {
            let by = if k(Key::ArrowLeft, Modifiers::COMMAND) || k(Key::ArrowUp, Modifiers::COMMAND) {
                -1
            } else if k(Key::ArrowRight, Modifiers::COMMAND) || k(Key::ArrowDown, Modifiers::COMMAND) {
                1
            } else {
                0
            };
            if by != 0 {
                let mine: Vec<usize> = (0..n).filter(|j| matches!(&targets[*j].what, What::App { node: x, .. } if x == node)).collect();
                if let Some(at) = mine.iter().position(|j| *j == c) {
                    let to = (at as i32 + by).clamp(0, mine.len() as i32 - 1) as usize;
                    if to != at {
                        f.drop = Some((node.clone(), app.clone(), to));
                        st.sel = Some(mine[to]);
                    }
                }
            }
        }
        // The menu key, or Shift+F10: the chosen app's menu.
        if (k(Key::Menu, Modifiers::NONE) || k(Key::F10, Modifiers::SHIFT))
            && let Some(c) = st.sel.filter(|c| *c < n)
            && let What::App { node, app, .. } = &targets[c].what
        {
            st.menu = Some(AppMenu { node: node.clone(), app: app.clone(), at: targets[c].rect.center_bottom(), item: Some(0) });
            ui.ctx().request_repaint();
        }
        if enter {
            let c = st.sel.filter(|c| *c < n).or((searching && n > 0).then_some(0));
            if let Some(c) = c {
                f.chosen = Some(targets[c].what.clone());
            }
        }
    }
    if let Some((node, app, to)) = f.drop.take() {
        reorder(pid, &view, st, &node, &app, to, m);
    }
    if let Some(acts) = menu_choice {
        m.acts.extend(acts);
    }
    if let Some(what) = f.chosen.take() {
        choose(pid, what, st, m);
    }
}

/// Where Tab (or Shift+Tab) goes: the first thing of the next part (or the one before).
fn tab_to(t: &[Target], now: Option<usize>, back: bool) -> usize {
    let mut parts: Vec<usize> = t.iter().map(|x| x.part).collect();
    parts.dedup();
    let here = now.map(|c| t[c].part);
    let at = here.and_then(|p| parts.iter().position(|x| *x == p));
    let to = match (at, back) {
        (None, false) => 0,
        (None, true) => parts.len() - 1,
        (Some(a), false) => (a + 1) % parts.len(),
        (Some(a), true) => (a + parts.len() - 1) % parts.len(),
    };
    t.iter().position(|x| x.part == parts[to]).unwrap_or(0)
}

/// The nearest thing from `from` in a direction: along its row for left and right (else the
/// one before or after), the nearest row up or down and the nearest in it.
fn step(t: &[Target], from: usize, dx: i32, dy: i32) -> Option<usize> {
    let c = t[from].rect.center();
    let along = |x: &Target| (x.rect.center().x - c.x).abs();
    if dx != 0 {
        let same = |r: &Rect| (r.center().y - c.y).abs() < t[from].rect.height() / 2.0;
        let pick = t.iter().enumerate().filter(|(j, x)| *j != from && same(&x.rect) && (x.rect.center().x - c.x) * dx as f32 > 1.0).min_by(|a, b| along(a.1).total_cmp(&along(b.1))).map(|(j, _)| j);
        return pick.or_else(|| if dx < 0 { from.checked_sub(1) } else { Some(from + 1).filter(|j| *j < t.len()) });
    }
    let ahead: Vec<(usize, &Target)> = t.iter().enumerate().filter(|(_, x)| (x.rect.center().y - c.y) * dy as f32 > 2.0).collect();
    let row = ahead.iter().map(|(_, x)| (x.rect.center().y - c.y).abs()).fold(f32::INFINITY, f32::min);
    ahead.into_iter().filter(|(_, x)| ((x.rect.center().y - c.y).abs() - row).abs() < 4.0).min_by(|a, b| along(a.1).total_cmp(&along(b.1))).map(|(j, _)| j)
}

/// What choosing a thing does.
fn choose(pid: &str, what: What, st: &mut State, m: &mut Model) {
    match what {
        What::App { node, app, .. } => {
            m.acts.push(Act::Plugin(pid.to_string(), ev(&node, "launch", &[("app", &app)])));
            m.acts.push(Act::Launch(app));
        }
        What::Button { node } => {
            st.sel = None;
            m.acts.push(Act::Plugin(pid.to_string(), ev(&node, "click", &[])));
        }
        What::Row { node, id } => {
            m.acts.push(Act::Plugin(pid.to_string(), ev(&node, "click", &[("value", &id)])));
            m.acts.push(Act::Close);
        }
        What::Choice { node, value } => m.acts.push(Act::Plugin(pid.to_string(), ev(&node, "choose", &[("value", &value)]))),
        What::Power(p) => {
            let sure = crate::power_ui::actions().iter().any(|a| a.power == p && a.asks);
            if sure && m.s.power_confirm && st.confirm != Some(p) {
                st.confirm = Some(p);
            } else {
                st.confirm = None;
                m.acts.push(Act::Power(p));
            }
        }
    }
}

/// An app moved to place `to` in its node: shown there at once, and the plugin is told.
fn reorder(pid: &str, view: &View, st: &mut State, node: &str, app: &str, to: usize, m: &mut Model) {
    let Some(Node::Apps { apps: Some(ids), group, id, .. }) = all_nodes(view).find(|n| matches!(n, Node::Apps { id, .. } if id == node)) else { return };
    let mut shown: Vec<String> = apps_of(m, id, &Some(ids.clone()), *group, &st.order).iter().map(|a| plain(&a.id)).collect();
    let Some(from) = shown.iter().position(|a| a == app) else { return };
    let moved = shown.remove(from);
    shown.insert(to.min(shown.len()), moved);
    st.order = Some((node.to_string(), shown, ids.clone()));
    m.acts.push(Act::Plugin(pid.to_string(), ev(node, "move", &[("app", app), ("to", &to.to_string())])));
}

fn draw(ui: &mut egui::Ui, n: &Node, pid: &str, st: &mut State, f: &mut Frame, m: &mut Model, tail: f32) {
    let v = ui.visuals().clone();
    match n {
        Node::Search { .. } => {}
        Node::Section { title, button } => {
            let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::hover());
            let p = ui.painter().clone();
            if f.kind == crate::chrome::Kind::Retro && !title.is_empty() {
                // Retro: the title on a little sticker of its own.
                let g = p.layout_no_wrap(title.clone(), ui_font(12.5), v.strong_text_color());
                let tag = Rect::from_min_size(Pos2::new(r.left() + 2.0, r.center().y - 11.0), Vec2::new(g.size().x + 18.0, 24.0));
                let tag = crate::chrome::tag(&p, tag, &v);
                p.galley(tag.center() - g.size() / 2.0, g, v.strong_text_color());
            } else {
                p.text(Pos2::new(r.left() + 6.0, r.center().y), Align2::LEFT_CENTER, title, ui_font(13.5), v.strong_text_color());
            }
            if let Some(btn) = button {
                let label = if btn.back { format!("‹  {}", btn.label) } else { format!("{}  ›", btn.label) };
                let g = p.layout_no_wrap(label, ui_font(12.5), v.text_color());
                let br = Rect::from_min_max(Pos2::new(r.right() - g.size().x - 22.0, r.top() + 2.0), Pos2::new(r.right(), r.bottom() - 2.0));
                let resp = ui.interact(br, egui::Id::unique(("pv-btn", pid.to_string(), btn.id.clone())), Sense::click()).role(Role::Button, btn.label.as_str());
                let chosen = f.add(br, What::Button { node: btn.id.clone() });
                let resp = resp.selected(chosen);
                if chosen {
                    f.active(ui.ctx(), &resp);
                }
                let fg = if f.kind == crate::chrome::Kind::Beige {
                    let c = rivet_look::beige::of(&v);
                    rivet_look::beige::paint_filled(&p, br, c.face, if resp.is_pointer_button_down_on() { rivet_look::beige::Bevel::Pressed } else { rivet_look::beige::Bevel::Raised }, &c);
                    if chosen {
                        rivet_look::beige::paint_focus(&p, br.shrink(3.0), c.text);
                    }
                    c.text
                } else if f.kind == crate::chrome::Kind::Retro {
                    // Retro: a sticker in the accent on its shadow, pressed down while chosen.
                    crate::chrome::plate(&p, br, &v, f.accent, f.kind, crate::chrome::State::of(resp.hovered(), chosen))
                } else {
                    crate::chrome::item_in(&p, br, r_sm() as f32, &v, f.accent, f.kind, crate::chrome::State::of(resp.hovered(), chosen));
                    v.text_color()
                };
                let g = p.layout_no_wrap(g.text().to_string(), ui_font(12.5), fg);
                p.galley(br.center() - g.size() / 2.0, g, fg);
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    f.chosen = Some(What::Button { node: btn.id.clone() });
                }
            }
        }
        Node::Text { text, quiet } => {
            let col = if *quiet { v.weak_text_color() } else { v.text_color() };
            let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::hover());
            let g = one_line(ui.painter(), text, ui_font(12.5), col, r.width() - 12.0);
            ui.painter().galley(Pos2::new(r.left() + 6.0, r.center().y - g.size().y / 2.0), g, col);
        }
        Node::Choice { id, options, value } => {
            let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::hover());
            let n = options.len().max(1) as f32;
            let w = (r.width() - (n - 1.0) * GAP) / n;
            let p = ui.painter().clone();
            if f.kind == crate::chrome::Kind::Beige {
                let c = rivet_look::beige::of(&v);
                rivet_look::beige::paint_filled(&p, r, c.well, rivet_look::beige::Bevel::Thin, &c);
            } else {
                p.rect_filled(r, r_md(), mix(v.panel_fill, v.text_color(), 0.05));
            }
            for (k, (oid, label)) in options.iter().enumerate() {
                let or = Rect::from_min_size(Pos2::new(r.left() + k as f32 * (w + GAP), r.top()), Vec2::new(w, r.height())).shrink(2.0);
                let on = oid == value;
                let resp = ui.interact(or, egui::Id::unique(("pv-choice", pid.to_string(), id.clone(), oid.clone())), Sense::click()).role(Role::Tab, label.as_str()).selected(on);
                let chosen = f.add(or, What::Choice { node: id.clone(), value: oid.clone() });
                if chosen {
                    f.active(ui.ctx(), &resp);
                }
                let fg = if on {
                    match f.kind {
                        crate::chrome::Kind::Beige => {
                            let c = rivet_look::beige::of(&v);
                            rivet_look::beige::paint_filled(&p, or, c.face, rivet_look::beige::Bevel::Raised, &c);
                            c.text
                        }
                        _ => {
                            let fill = rivet_look::theme::paint_selected(&p, or, r_md(), &v, v.panel_fill, true);
                            rivet_look::theme::on(fill)
                        }
                    }
                } else {
                    if resp.hovered() {
                        hover_fill(&p, or, &v);
                    }
                    v.text_color()
                };
                if chosen {
                    p.rect_stroke(or, r_md(), Stroke::new(1.5, f.accent), egui::StrokeKind::Inside);
                }
                p.text(or.center(), Align2::CENTER_CENTER, label, ui_font(12.5), fg);
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    f.chosen = Some(What::Choice { node: id.clone(), value: oid.clone() });
                }
            }
            ui.add_space(4.0);
        }
        Node::Rows { id, rows, empty } => {
            if rows.is_empty() && !empty.is_empty() {
                let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW), Sense::hover());
                ui.painter().text(Pos2::new(r.left() + 10.0, r.center().y), Align2::LEFT_CENTER, empty, ui_font(12.5), v.weak_text_color());
            }
            for row in rows {
                if row.heading {
                    heading(ui, &row.label, f.kind, &v);
                    continue;
                }
                row_ui(ui, id, row, f, &v);
            }
        }
        Node::Apps { id, apps, layout, group, columns, reorder, empty, .. } => {
            let list = apps_of(m, id, apps, *group, &st.order);
            if list.is_empty() {
                let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW + 20.0), Sense::hover());
                if !empty.is_empty() {
                    ui.painter().rect_stroke(r.shrink(2.0), r_md(), Stroke::new(1.0, v.weak_text_color().gamma_multiply(0.35)), egui::StrokeKind::Inside);
                    ui.painter().text(r.center(), Align2::CENTER_CENTER, empty, ui_font(12.5), v.weak_text_color());
                }
                return;
            }
            match layout {
                Layout::Grid => grid(ui, pid, id, &list, *columns, *reorder, st, f, &v),
                Layout::List => {
                    let mut last = None;
                    for a in list {
                        let (_, head) = heading_of(a, *group);
                        if *group != Group::None && last.as_ref() != Some(&head) {
                            heading(ui, &head, f.kind, &v);
                            last = Some(head);
                        }
                        app_row(ui, id, a, false, f, &v);
                    }
                }
            }
        }
        Node::Scroll(kids) => {
            let h = (ui.available_height() - tail).max(60.0);
            egui::ScrollArea::vertical().id_salt(("pv-scroll", pid.to_string())).auto_shrink([false, false]).max_height(h).show(ui, |ui| {
                for k in kids {
                    f.part += 1;
                    draw(ui, k, pid, st, f, m, 0.0);
                }
            });
        }
        Node::Strip(items) => strip(ui, items, st, f, m),
        Node::User | Node::Power(_) => strip(ui, std::slice::from_ref(n), st, f, m),
    }
}

/// A small heading over a group of rows, with a line after it.
fn heading(ui: &mut egui::Ui, text: &str, kind: crate::chrome::Kind, v: &egui::Visuals) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), HEAD), Sense::hover());
    let col = if kind == crate::chrome::Kind::Retro { v.strong_text_color() } else { v.weak_text_color() };
    let g = ui.painter().layout_no_wrap(text.to_string(), ui_font(11.5), col);
    let y = r.bottom() - 8.0;
    let gw = g.size().x;
    ui.painter().galley(Pos2::new(r.left() + 6.0, y - g.size().y / 2.0), g, col);
    if r.left() + 14.0 + gw < r.right() - 4.0 {
        ui.painter().hline(r.left() + 14.0 + gw..=r.right() - 4.0, y, Stroke::new(1.0, mix(v.panel_fill, v.text_color(), 0.1)));
    }
}

/// A row of a `rows` node: its icon, its words and the line under them.
fn row_ui(ui: &mut egui::Ui, node: &str, row: &MenuRow, f: &mut Frame, v: &egui::Visuals) {
    let h = if row.sub.is_empty() { ROW } else { ROW + 6.0 };
    let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::click());
    let resp = resp.role(Role::ListBoxOption, row.label.as_str());
    let chosen = f.add(r, What::Row { node: node.to_string(), id: row.id.clone() });
    let resp = resp.selected(chosen);
    let resp = if row.sub.is_empty() { resp } else { resp.described(row.sub.clone()) };
    if chosen {
        f.active(ui.ctx(), &resp);
        if f.moved {
            ui.scroll_to_rect(r, None);
        }
    }
    let p = ui.painter().clone();
    mark(&p, r, chosen, resp.hovered(), v);
    let mut x = r.left() + 10.0;
    if !row.icon.is_empty() {
        if let Some(t) = f.kit.named_icon(ui.ctx(), &row.icon, 22.0) {
            p.image(t.id(), Rect::from_center_size(Pos2::new(x + 11.0, r.center().y), Vec2::splat(22.0)), Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        }
        x += 32.0;
    }
    let fg = ink(chosen, v);
    let weak = if chosen { rivet_look::theme::selected_weak(v, v.weak_text_color()) } else { v.weak_text_color() };
    let room = r.right() - x - 10.0;
    let g = one_line(&p, &row.label, ui_font(13.5), fg, room);
    if row.sub.is_empty() {
        p.galley(Pos2::new(x, r.center().y - g.size().y / 2.0), g, fg);
    } else {
        p.galley(Pos2::new(x, r.top() + 4.0), g, fg);
        let g = one_line(&p, &row.sub, ui_font(11.5), weak, room);
        p.galley(Pos2::new(x, r.top() + 23.0), g, weak);
    }
    if !row.id.is_empty() && resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        f.chosen = Some(What::Row { node: node.to_string(), id: row.id.clone() });
    }
}

/// An app as a row of a list (or of the search's results).
fn app_row(ui: &mut egui::Ui, node: &str, a: &DesktopApp, result: bool, f: &mut Frame, v: &egui::Visuals) {
    let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW), Sense::click());
    let resp = resp.role(Role::ListBoxOption, a.name.as_str());
    let chosen = f.add(r, What::App { node: node.to_string(), app: plain(&a.id), reorder: false });
    let resp = resp.selected(chosen);
    if chosen {
        f.active(ui.ctx(), &resp);
        if f.moved {
            ui.scroll_to_rect(r, None);
        }
    }
    let p = ui.painter().clone();
    mark(&p, r, chosen, resp.hovered(), v);
    if let Some(t) = f.kit.app_icon(ui.ctx(), a, 24.0) {
        p.image(t.id(), Rect::from_center_size(Pos2::new(r.left() + 22.0, r.center().y), Vec2::splat(24.0)), Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
    }
    let fg = ink(chosen, v);
    let g = one_line(&p, &a.name, ui_font(13.5), fg, r.width() - 110.0);
    p.galley(Pos2::new(r.left() + 44.0, r.center().y - g.size().y / 2.0), g, fg);
    if result && chosen {
        let weak = rivet_look::theme::selected_weak(v, v.weak_text_color());
        p.text(Pos2::new(r.right() - 10.0, r.center().y), Align2::RIGHT_CENTER, t!("launcher-enter"), ui_font(11.5), weak);
    }
    if resp.secondary_clicked() {
        f.menu = Some((node.to_string(), plain(&a.id), resp.interact_pointer_pos().unwrap_or(r.center_bottom())));
    }
    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        f.chosen = Some(What::App { node: node.to_string(), app: plain(&a.id), reorder: false });
    }
}

/// Apps as a grid of tiles, which can be dragged into another order when the node allows.
#[allow(clippy::too_many_arguments)]
fn grid(ui: &mut egui::Ui, pid: &str, node: &str, list: &[&DesktopApp], columns: usize, reorder: bool, st: &mut State, f: &mut Frame, v: &egui::Visuals) {
    let w = ui.available_width();
    let cols = cols_for(w, columns);
    let size = tile(w, cols);
    let rows = list.len().div_ceil(cols);
    let (area, _) = ui.allocate_exact_size(Vec2::new(w, rows as f32 * (size.y + GAP) - GAP), Sense::hover());
    let slot = |k: usize| Rect::from_min_size(Pos2::new(area.left() + (k % cols) as f32 * (size.x + GAP), area.top() + (k / cols) as f32 * (size.y + GAP)), size);
    // While an app is dragged, the others make room where it would land.
    let held = st.drag.as_ref().filter(|(n, _)| n == node).map(|(_, a)| a.clone());
    let pointer = ui.input(|i| i.pointer.interact_pos());
    let mut order: Vec<&DesktopApp> = list.to_vec();
    let mut land = None;
    if let (Some(h), Some(pos)) = (&held, pointer)
        && let Some(from) = order.iter().position(|a| plain(&a.id) == *h)
    {
        let to = (0..list.len()).min_by(|a, b| slot(*a).center().distance(pos).total_cmp(&slot(*b).center().distance(pos))).unwrap_or(from);
        let a = order.remove(from);
        order.insert(to, a);
        land = Some(to);
    }
    let up = !ui.input(|i| i.pointer.primary_down());
    for (k, a) in order.iter().enumerate() {
        let r = slot(k);
        let id = plain(&a.id);
        let sense = if reorder { Sense::click_and_drag() } else { Sense::click() };
        let resp = ui.interact(r, egui::Id::unique(("pv-tile", pid.to_string(), node.to_string(), id.clone())), sense).role(Role::ListBoxOption, a.name.as_str());
        let chosen = f.add(r, What::App { node: node.to_string(), app: id.clone(), reorder });
        let resp = resp.selected(chosen);
        let resp = if reorder { resp.described(t!("view-drag-or-ctrl-arrows-to-move")) } else { resp };
        if chosen {
            f.active(ui.ctx(), &resp);
            if f.moved {
                ui.scroll_to_rect(r, None);
            }
        }
        let carried = held.as_deref() == Some(id.as_str());
        let p = ui.painter().clone();
        if carried {
            crate::chrome::item_in(&p, r, r_md() as f32, v, f.accent, f.kind, crate::chrome::State::Open);
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        } else {
            mark(&p, r, chosen, resp.hovered() && held.is_none(), v);
        }
        let tex = f.kit.app_icon(ui.ctx(), a, ICON);
        crate::launcher::draw_tile(&p, r, &a.name, tex, ICON, v, ink(chosen && !carried, v), None);
        if reorder && resp.drag_started() {
            st.drag = Some((node.to_string(), id.clone()));
        }
        if resp.secondary_clicked() {
            f.menu = Some((node.to_string(), id.clone(), resp.interact_pointer_pos().unwrap_or(r.center_bottom())));
        }
        if held.is_none() && resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            f.chosen = Some(What::App { node: node.to_string(), app: id.clone(), reorder });
        }
    }
    if let (Some(h), true) = (held, up) {
        st.drag = None;
        if let Some(to) = land
            && list.iter().position(|a| plain(&a.id) == h) != Some(to)
        {
            f.drop = Some((node.to_string(), h, to));
        }
    }
}

/// The search's results: the apps whose names match, then the rows of the popup that do.
fn results(ui: &mut egui::Ui, view: &View, pid: &str, f: &mut Frame, m: &mut Model, query: &str, tail: f32) {
    let v = ui.visuals().clone();
    let q = query.trim().to_string();
    let hide = crate::launcher::hidden(m.s, m.apps);
    let mut apps: Vec<(i32, &DesktopApp)> = m.apps.iter().filter(|a| !hide.contains(&a.id.as_str())).filter_map(|a| quick::fuzzy_score(&a.name, &q).or_else(|| a.categories.iter().find_map(|c| quick::fuzzy_score(c, &q)).map(|s| s - 2000)).map(|s| (s, a))).collect();
    apps.sort_by_key(|(s, a)| (std::cmp::Reverse(*s), a.name.to_lowercase()));
    apps.truncate(40);
    let rows: Vec<(String, MenuRow)> = all_nodes(view)
        .flat_map(|n| match n {
            Node::Rows { id, rows, .. } => rows.iter().filter(|r| !r.heading && !r.id.is_empty()).map(|r| (id.clone(), r.clone())).collect(),
            _ => Vec::new(),
        })
        .filter(|(_, r)| quick::fuzzy_score(&r.label, &q).is_some())
        .take(12)
        .collect();
    // The node the results' apps belong to, for their menu: the one with every app.
    let node = all_nodes(view)
        .find_map(|n| match n {
            Node::Apps { id, apps: None, .. } => Some(id.clone()),
            _ => None,
        })
        .unwrap_or_else(|| "search".to_string());
    let h = (ui.available_height() - tail).max(60.0);
    egui::ScrollArea::vertical().id_salt(("pv-results", pid.to_string())).auto_shrink([false, false]).max_height(h).show(ui, |ui| {
        if !apps.is_empty() {
            heading(ui, t!("view-apps"), f.kind, &v);
        }
        for (_, a) in &apps {
            app_row(ui, &node, a, true, f, &v);
        }
        if !rows.is_empty() {
            f.part += 1;
            heading(ui, t!("view-other-results"), f.kind, &v);
        }
        for (n, r) in &rows {
            row_ui(ui, n, r, f, &v);
        }
        if apps.is_empty() && rows.is_empty() {
            ui.add_space(8.0);
            ui.label(egui::RichText::new(t!("launcher-no-apps-match")).color(v.weak_text_color()));
        }
    });
}

/// The strip along the bottom: the person on the left, the power buttons on the right.
fn strip(ui: &mut egui::Ui, items: &[Node], st: &mut State, f: &mut Frame, m: &mut Model) {
    let v = ui.visuals().clone();
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), STRIP), Sense::hover());
    let p = ui.painter().clone();
    if f.kind == crate::chrome::Kind::Beige {
        let c = rivet_look::beige::of(&v);
        p.hline(r.x_range(), r.top() + 3.0, Stroke::new(1.0, c.shadow));
        p.hline(r.x_range(), r.top() + 4.0, Stroke::new(1.0, c.highlight));
    } else {
        p.hline(r.x_range(), r.top() + 3.0, Stroke::new(1.0, mix(v.panel_fill, v.text_color(), 0.1)));
    }
    let body = Rect::from_min_max(Pos2::new(r.left(), r.top() + 8.0), r.max);
    let danger = rivet_look::theme::status(ui.ctx()).danger;
    f.part += 1;
    // The power buttons first, from the right, so the person's name knows its room. They're
    // listed in their order (for the keyboard), so placed from the left of their own run.
    let offered = crate::power_ui::offered(m.s);
    let mut right = body.right();
    for n in items {
        let Node::Power(list) = n else { continue };
        let shown: Vec<(Power, &'static str)> = list.iter().filter_map(|pw| offered.iter().find(|a| a.power == *pw).map(|a| (a.power, a.label))).collect();
        let start = right - shown.len() as f32 * 42.0;
        for (k, (pw, label)) in shown.into_iter().enumerate() {
            let br = Rect::from_min_size(Pos2::new(start + k as f32 * 42.0 + 2.0, body.center().y - 19.0), Vec2::splat(38.0));
            let asking = st.confirm == Some(pw);
            let name = if asking { t!("power-ui-click-again-to", action = label) } else { label.to_string() };
            let resp = ui.interact(br, egui::Id::unique(("pv-power", label)), Sense::click()).role(Role::Button, name.clone());
            let chosen = f.add(br, What::Power(pw));
            let resp = resp.selected(chosen);
            let resp = if asking { resp.announce() } else { resp };
            if chosen {
                f.active(ui.ctx(), &resp);
            }
            let col = if asking {
                p.rect_filled(br, r_md(), danger.gamma_multiply(0.22));
                danger
            } else if f.kind == crate::chrome::Kind::Beige {
                let c = rivet_look::beige::of(&v);
                rivet_look::beige::paint_filled(&p, br.shrink(2.0), c.face, if resp.is_pointer_button_down_on() { rivet_look::beige::Bevel::Pressed } else { rivet_look::beige::Bevel::Raised }, &c);
                if chosen {
                    rivet_look::beige::paint_focus(&p, br.shrink(5.0), c.text);
                }
                c.text
            } else if f.kind == crate::chrome::Kind::Retro {
                // Retro: each a little sticker, lifted on its shadow; the one chosen in the accent.
                if resp.hovered() || chosen {
                    crate::chrome::plate(&p, br.shrink(3.0), &v, f.accent, f.kind, crate::chrome::State::Hover)
                } else {
                    crate::chrome::tag(&p, br.shrink(3.0), &v);
                    v.text_color()
                }
            } else {
                crate::chrome::item_in(&p, br.shrink(2.0), r_md() as f32, &v, f.accent, f.kind, crate::chrome::State::of(resp.hovered(), false));
                if chosen {
                    p.rect_stroke(br.shrink(2.0), r_md(), Stroke::new(1.5, f.accent), egui::StrokeKind::Inside);
                }
                v.text_color()
            };
            crate::power_ui::icon(&p, br.center(), 1.0, pw, col);
            if resp.on_hover_text(name).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                f.chosen = Some(What::Power(pw));
            }
        }
        right = start - 8.0;
    }
    if items.iter().any(|n| matches!(n, Node::User)) {
        let av = Rect::from_center_size(Pos2::new(body.left() + 22.0, body.center().y), Vec2::splat(34.0));
        match f.kit.avatar(ui.ctx()) {
            Some(t) => {
                egui::Image::new((t.id(), av.size())).corner_radius(av.width() / 2.0).paint_at(ui, av);
            }
            None => {
                p.circle_filled(av.center(), 17.0, mix(v.panel_fill, f.accent, 0.35));
                let initial = m.extra.user.chars().next().map(|c| c.to_uppercase().collect::<String>()).unwrap_or_default();
                p.text(av.center(), Align2::CENTER_CENTER, initial, ui_font(15.0), v.strong_text_color());
            }
        }
        // A power action waiting for its second click says so here.
        let (text, col) = match st.confirm.and_then(|c| crate::power_ui::actions().into_iter().find(|a| a.power == c)) {
            Some(a) => (t!("power-ui-click-again-to", action = a.label), danger),
            None => (m.extra.user.clone(), v.strong_text_color()),
        };
        let g = one_line(&p, &text, ui_font(13.5), col, (right - av.right() - 16.0).max(20.0));
        p.galley(Pos2::new(av.right() + 10.0, body.center().y - g.size().y / 2.0), g, col);
    }
}

/// An app's menu: the plugin's entries for it, the dock's pin, and what other plugins put in
/// apps' menus. What was chosen comes back.
fn app_menu(ui: &mut egui::Ui, pid: &str, view: &View, st: &mut State, mut mn: AppMenu, m: &mut Model) -> Option<Vec<Act>> {
    let Some(app) = find_app(m.apps, &mn.app).cloned() else {
        st.menu = None;
        return None;
    };
    let id = plain(&app.id);
    let mut items: Vec<(String, Vec<Act>)> = Vec::new();
    for n in all_nodes(view) {
        if let Node::Apps { id: node, marked, menu, .. } = n {
            let on = marked.iter().any(|x| find_app(m.apps, x).is_some_and(|a| a.id == app.id));
            for a in menu {
                let fits = match a.when {
                    When::Always => true,
                    When::Marked => on,
                    When::Unmarked => !on,
                };
                if fits && !items.iter().any(|(l, _)| *l == a.label) {
                    items.push((a.label.clone(), vec![Act::Plugin(pid.to_string(), ev(node, "menu", &[("value", &a.id), ("app", &id)]))]));
                }
            }
        }
    }
    let pinned = m.s.dock_apps.iter().any(|d| find_app(m.apps, d).is_some_and(|a| a.id == app.id));
    items.push(if pinned { (t!("launcher-unpin-from-dock").to_string(), vec![Act::Unpin(id.clone())]) } else { (t!("launcher-pin-to-dock").to_string(), vec![Act::Pin(id.clone())]) });
    for (other, label, ev) in crate::plugins::slots_in(&m.extra.plugins, "app", &[("app", &id)]) {
        if other != pid {
            items.push((label, vec![Act::Plugin(other, ev)]));
        }
    }
    let (up, down, enter) = ui.input_mut(|i| (i.consume_key(Modifiers::NONE, Key::ArrowUp), i.consume_key(Modifiers::NONE, Key::ArrowDown), i.consume_key(Modifiers::NONE, Key::Enter)));
    let last = items.len().saturating_sub(1);
    if down {
        mn.item = Some(mn.item.map_or(0, |k| (k + 1).min(last)));
    }
    if up {
        mn.item = Some(mn.item.map_or(0, |k| k.saturating_sub(1)));
    }
    let mut picked = if enter { mn.item.and_then(|k| items.get(k)).map(|(_, a)| a.clone()) } else { None };
    let area = egui::Area::new(egui::Id::unique(("pv-app-menu", pid.to_string()))).order(egui::Order::Foreground).fixed_pos(mn.at).constrain(true).show(ui.ctx(), |ui| {
        egui::Frame::menu(ui.style()).show(ui, |ui| {
            // As wide as its longest label: an Area's available width grows with what's in it.
            let font = egui::TextStyle::Button.resolve(ui.style());
            let widest = items.iter().map(|(l, _)| l.as_str()).chain([app.name.as_str()]).map(|l| ui.fonts_mut(|f| f.layout_no_wrap(l.to_string(), font.clone(), Color32::WHITE).size().x)).fold(0.0, f32::max);
            ui.set_width((widest + 24.0).clamp(190.0, 360.0));
            ui.label(egui::RichText::new(&app.name).font(ui_font(12.0)).color(ui.visuals().weak_text_color()));
            for (k, (label, acts)) in items.iter().enumerate() {
                let resp = ui.add(egui::Button::new(label.as_str()).selected(mn.item == Some(k)).min_size(Vec2::new(ui.available_width(), 26.0))).role(Role::MenuItem, label.as_str());
                if resp.clicked() {
                    picked = Some(acts.clone());
                }
            }
        })
    });
    let outside = ui.input(|i| i.pointer.any_pressed()) && !area.response.contains_pointer();
    st.menu = if picked.is_some() || outside { None } else { Some(mn) };
    picked
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(id: &str, name: &str, cats: &[&str]) -> DesktopApp {
        DesktopApp { id: format!("{id}.desktop"), name: name.into(), categories: cats.iter().map(|c| c.to_string()).collect(), exec: String::new(), icon: String::new(), mimes: Vec::new(), terminal: false }
    }

    #[test]
    fn long_texts_are_cut() {
        let long = "é".repeat(LONGEST * 4);
        let v = serde_json::json!({"title": long, "body": [{"kind":"text","text": long}, {"kind":"apps","id":"a","apps":[long]}]});
        let view = parse(&v).unwrap();
        assert_eq!(view.title.chars().count(), LONGEST);
        assert!(matches!(&view.body[0], Node::Text { text, .. } if text.chars().count() == LONGEST));
        assert!(matches!(&view.body[1], Node::Apps { apps: Some(a), .. } if a[0].chars().count() == LONGEST));
    }

    #[test]
    fn reads_a_view_and_leaves_out_what_it_doesnt_know() {
        let v: Value = serde_json::from_str(r#"{"width":10,"back":"home","body":[{"kind":"search"},{"kind":"marquee"},{"kind":"apps","id":"pinned","apps":["a","b"],"reorder":true,"menu":[{"id":"unpin","label":"Unpin","when":"marked"},{"id":"x"}]},{"kind":"strip","items":[{"kind":"user"},{"kind":"power","actions":["lock","fly","shutdown"]}]}]}"#).unwrap();
        let view = parse(&v).unwrap();
        assert_eq!(view.width, 280.0);
        assert_eq!(view.back, "home");
        assert_eq!(view.body.len(), 3);
        match &view.body[1] {
            Node::Apps { apps: Some(a), reorder: true, menu, .. } => {
                assert_eq!(a, &["a", "b"]);
                assert_eq!(menu.len(), 1);
                assert_eq!(menu[0].when, When::Marked);
            }
            n => panic!("{n:?}"),
        }
        assert_eq!(view.body[2], Node::Strip(vec![Node::User, Node::Power(vec![Power::Lock, Power::ShutDown])]));
        assert!(parse(&serde_json::json!({"width": 400})).is_none(), "no body, no popup");
    }

    #[test]
    fn a_view_has_a_limit() {
        let many: Vec<Value> = (0..1000).map(|_| serde_json::json!({"kind":"text","text":"x"})).collect();
        let view = parse(&serde_json::json!({ "body": many })).unwrap();
        assert_eq!(view.body.len(), MOST);
        // Nested no deeper than two.
        let deep = serde_json::json!({"body":[{"kind":"scroll","body":[{"kind":"scroll","body":[{"kind":"scroll","body":[{"kind":"user"}]}]}]}]});
        assert_eq!(parse(&deep).unwrap().body, vec![Node::Scroll(vec![Node::Scroll(vec![Node::Scroll(vec![])])])]);
    }

    #[test]
    fn categories_and_letters() {
        assert_eq!(category_of(&app("f", "Files", &["System", "FileManager"])).0, 10);
        assert_eq!(category_of(&app("p", "Player", &["Video"])).0, 8);
        assert_eq!(category_of(&app("q", "Odd", &["Whatever"])).0, categories().len());
        assert_eq!(heading_of(&app("a", "ark", &[]), Group::Alpha).1, "A");
        assert_eq!(heading_of(&app("a", "7zip", &[]), Group::Alpha).1, "#");
    }

    fn t(x: f32, y: f32, part: usize) -> Target {
        Target { rect: Rect::from_center_size(Pos2::new(x, y), Vec2::splat(20.0)), what: What::Power(Power::Lock), part }
    }

    #[test]
    fn arrows_go_to_the_nearest_thing_that_way() {
        // Two rows of three, and a button under them.
        let ts = vec![t(0.0, 0.0, 1), t(30.0, 0.0, 1), t(60.0, 0.0, 1), t(0.0, 30.0, 1), t(30.0, 30.0, 1), t(55.0, 70.0, 2)];
        assert_eq!(step(&ts, 0, 1, 0), Some(1));
        assert_eq!(step(&ts, 2, 1, 0), Some(3), "past a row's end, the next one");
        assert_eq!(step(&ts, 1, 0, 1), Some(4));
        assert_eq!(step(&ts, 2, 0, 1), Some(4), "the nearest in the row under it");
        assert_eq!(step(&ts, 4, 0, 1), Some(5));
        assert_eq!(step(&ts, 5, 0, -1), Some(4));
        assert_eq!(step(&ts, 0, 0, -1), None);
        assert_eq!(tab_to(&ts, Some(1), false), 5);
        assert_eq!(tab_to(&ts, Some(5), false), 0);
        assert_eq!(tab_to(&ts, None, true), 5);
    }
}
