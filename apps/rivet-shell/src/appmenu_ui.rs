//! The app menu item's menus: the Rivet menu (always first), the focused app's own menus read
//! through `appmenu`, and the ones that didn't fit on the panel. Rows are drawn as the tray's
//! menus are, with shortcuts on the right, and submenus open in place with a Back row. Also
//! About This Computer, which the Rivet menu opens.

use rivet_i18n::t;
use eframe::egui::{self, Align2, Key, Pos2, Rect, Sense, Stroke, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::palette::mix;
use rivet_look::theme::r_sm;

use crate::appmenu::Job;
use crate::sys::{Power, Status, Workspace};
use crate::tray::{MenuItem, Toggle};
use crate::ui::{Act, Kit, Model, Popup, PopupKind, hover_fill, ui_font};

/// The Rivet menu.
pub const RIVET: i32 = -1;
/// The Rivet menu with the app's menus under it (on a side panel, where they don't fit).
pub const RIVET_ALL: i32 = -3;
/// The menus that didn't fit, from the one at this index on (`MORE - index`).
pub const MORE: i32 = -100;

const ABOUT: i32 = -10;
const SETTINGS: i32 = -11;
const MANAGER: i32 = -12;
const FORCE_QUIT: i32 = -13;
const LOCK: i32 = -14;
const SUSPEND: i32 = -15;
const LOG_OUT: i32 = -16;
const RESTART: i32 = -17;
const SHUT_DOWN: i32 = -18;

/// Plugins' entries in the Rivet menu (`SLOT - k`, the k-th), and their submenus (`SUB - k`).
const SLOT: i32 = -1000;
const SUB: i32 = -2000;

const ROW: f32 = 32.0;
const SEP: f32 = 13.0;
/// Room around the rows, inside the popup.
pub const PAD: f32 = 10.0;
pub const ABOUT_W: f32 = 340.0;

/// Whether a panel on `output` shows the focused app: only while that screen's workspace in
/// view holds the focused window. Where the compositor doesn't say which workspace has the
/// window, the screen with the focused workspace shows it, and where it has no workspaces,
/// every screen does while a window has the focus.
pub fn shows_app(st: &Status, output: &str) -> bool {
    if st.focus_app.is_empty() && st.focus_pid.is_none() {
        return false;
    }
    let here = |w: &Workspace| output.is_empty() || w.output.is_empty() || w.output == output;
    if let Some(w) = st.focus_ws.as_ref().and_then(|id| st.workspaces.iter().find(|w| !w.id.is_empty() && w.id == *id)) {
        return w.active && here(w);
    }
    st.workspaces.iter().find(|w| w.focused).is_none_or(here)
}

/// The focused app's menus, on a panel that shows the app (`shows_app`).
pub fn app_menus<'a>(m: &Model<'a>) -> &'a [MenuItem] {
    if shows_app(m.status, m.output) { &m.extra.appmenu.menus } else { &[] }
}

/// The focused app's name: its desktop entry's, else its app id. Empty on a panel that doesn't
/// show the app.
pub fn app_name(m: &Model) -> String {
    let id = &m.status.focus_app;
    if id.is_empty() || !shows_app(m.status, m.output) {
        return String::new();
    }
    crate::ui::find_app(m.apps, id).map(|a| a.name.clone()).unwrap_or_else(|| id.rsplit('.').next().unwrap_or(id).to_string())
}

fn on_path(cmd: &str) -> bool {
    use std::sync::{Mutex, OnceLock};
    static SEEN: OnceLock<Mutex<Vec<(String, bool)>>> = OnceLock::new();
    let seen = SEEN.get_or_init(Mutex::default);
    if let Some(&(_, b)) = seen.lock().ok().as_ref().and_then(|s| s.iter().find(|(c, _)| c == cmd)) {
        return b;
    }
    let b = crate::browser::on_path(cmd).is_some();
    if let Ok(mut s) = seen.lock() {
        s.push((cmd.to_string(), b));
    }
    b
}

/// The program that opens Rivet Manager (its old name still runs it), when it's installed.
fn manager() -> Option<&'static str> {
    ["rivet-manager", "rivet-welcome"].into_iter().find(|c| on_path(c))
}

fn row(id: i32, label: impl Into<String>) -> MenuItem {
    MenuItem { id, label: label.into(), enabled: true, ..Default::default() }
}

fn sep(id: i32) -> MenuItem {
    MenuItem { id, separator: true, ..Default::default() }
}

/// The Rivet menu's rows; an entry whose program is missing is left out.
pub fn rivet_rows(m: &Model) -> Vec<MenuItem> {
    let mut rows = vec![row(ABOUT, t!("appmenu-ui-about-this-computer")), sep(-30), row(SETTINGS, t!("appmenu-ui-settings"))];
    if manager().is_some() {
        rows.push(row(MANAGER, "Rivet Manager…"));
    }
    let name = app_name(m);
    if m.status.focus_pid.is_some() && !name.is_empty() {
        rows.push(sep(-31));
        rows.push(row(FORCE_QUIT, t!("appmenu-ui-force-quit", name = name.as_str())));
    }
    rows.push(sep(-32));
    // Elsewhere than Linux, offered() says what this system can do.
    let systemd = !cfg!(target_os = "linux") || on_path("systemctl");
    for (p, key, _, _) in crate::power_ui::offered(m.s) {
        if m.s.power_hide.iter().any(|h| h == key) {
            continue;
        }
        let (id, label) = match p {
            Power::Lock => (LOCK, t!("appmenu-ui-lock")),
            Power::Suspend if systemd => (SUSPEND, t!("appmenu-ui-suspend")),
            Power::LogOut => (LOG_OUT, t!("appmenu-ui-log-out")),
            Power::Restart if systemd => (RESTART, t!("appmenu-ui-restart")),
            Power::ShutDown if systemd => (SHUT_DOWN, t!("appmenu-ui-shut-down")),
            _ => continue,
        };
        rows.push(row(id, label));
    }
    // Plugins' entries last, below all of the shell's own.
    let slots = slot_rows(m);
    if !slots.is_empty() {
        rows.push(sep(-34));
        rows.extend(slots);
    }
    rows
}

/// Every plugin's entries for the Rivet menu, in order: the plugin, the submenu it goes under
/// (empty: none), its label, and its id.
fn slots(m: &Model) -> Vec<(String, String, String, String)> {
    // A plugin's own entries, and its own submenu, are named with it (`Item::slot_label`).
    let under = |it: &crate::plugins::Item, u: &str| if it.official || u.is_empty() { u.to_string() } else { t!("plugin-slot-from", label = u, plugin = it.name.as_str()).to_string() };
    m.extra.plugins.iter().filter(|(_, it)| !it.failed).flat_map(|(pid, it)| it.slots.iter().filter(|s| s.menu == "rivet").map(move |s| (pid.clone(), under(it, &s.under), it.slot_label(s), s.id.clone()))).collect()
}

/// Plugins' entries as rows: each where it was given, those with the same `under` gathered in
/// one submenu at the first one's place.
fn slot_rows(m: &Model) -> Vec<MenuItem> {
    let mut rows: Vec<MenuItem> = Vec::new();
    let mut subs: Vec<String> = Vec::new();
    for (k, (_, under, label, _)) in slots(m).into_iter().enumerate() {
        let entry = row(SLOT - k as i32, label);
        if under.is_empty() {
            rows.push(entry);
            continue;
        }
        match subs.iter().position(|u| *u == under) {
            Some(g) => {
                if let Some(r) = rows.iter_mut().find(|r| r.id == SUB - g as i32) {
                    r.children.push(entry);
                }
            }
            None => {
                subs.push(under.clone());
                let mut parent = row(SUB - (subs.len() - 1) as i32, under);
                parent.children.push(entry);
                rows.push(parent);
            }
        }
    }
    rows
}

/// A popup's rows before any submenu is opened.
pub fn rows(m: &Model, menu: i32) -> Vec<MenuItem> {
    let app = app_menus(m);
    match menu {
        RIVET => rivet_rows(m),
        RIVET_ALL => {
            let mut r = rivet_rows(m);
            if !app.is_empty() {
                r.insert(0, sep(-33));
                for (i, a) in app.iter().enumerate() {
                    r.insert(i, a.clone());
                }
            }
            r
        }
        n if n <= MORE => app.iter().skip((MORE - n) as usize).cloned().collect(),
        id => app.iter().find(|a| a.id == id).map(|a| a.children.clone()).unwrap_or_default(),
    }
}

fn rows_at(rows: &[MenuItem], path: &[i32]) -> Vec<MenuItem> {
    let mut now = rows.to_vec();
    for id in path {
        match now.iter().find(|r| r.id == *id) {
            Some(r) => now = r.children.clone(),
            None => return Vec::new(),
        }
    }
    now
}

fn sub(r: &MenuItem) -> bool {
    !r.children.is_empty()
}

/// The popup's size: as wide as its longest row and shortcut, as tall as its rows.
pub fn size(ctx: &egui::Context, m: &Model, menu: i32, path: &[i32]) -> Vec2 {
    let rows = rows_at(&rows(m, menu), path);
    let w =
        ctx.fonts_mut(|f| rows.iter().filter(|r| !r.separator).map(|r| f.layout_no_wrap(r.label.clone(), ui_font(13.5), egui::Color32::WHITE).size().x + if r.keys.is_empty() { 0.0 } else { f.layout_no_wrap(r.keys.clone(), ui_font(12.0), egui::Color32::WHITE).size().x + 28.0 }).fold(0.0, f32::max));
    let back = if path.is_empty() { 0.0 } else { ROW + SEP };
    let h: f32 = rows.iter().map(|r| if r.separator { SEP } else { ROW }).sum::<f32>().max(ROW);
    Vec2::new((w + 30.0 + 30.0 + PAD * 2.0).clamp(200.0, 440.0), h + back + PAD * 2.0)
}

/// What choosing a row does.
fn choose(r: &MenuItem, path: &mut Vec<i32>, sel: &mut Option<usize>, keyboard: bool, m: &mut Model) {
    if sub(r) {
        path.push(r.id);
        *sel = keyboard.then_some(0);
        if r.id > 0 {
            m.acts.push(Act::AppMenu(Job::Open(r.id)));
        }
        return;
    }
    if r.id > 0 {
        m.acts.push(Act::AppMenu(Job::Click(r.id)));
        m.acts.push(Act::Close);
        return;
    }
    let ask = |p: Power| if m.s.power_confirm { Act::Open(Popup::at(PopupKind::Power { confirm: Some(p) }, f32::NAN, m.output)) } else { Act::Power(p) };
    let act = match r.id {
        ABOUT => Act::Open(Popup::at(PopupKind::About, f32::NAN, m.output)),
        SETTINGS => Act::Settings,
        MANAGER => match manager() {
            Some(cmd) => Act::Spawn(cmd.into()),
            None => Act::Close,
        },
        FORCE_QUIT => match m.status.focus_pid {
            Some(pid) => Act::ForceQuit(pid),
            None => Act::Close,
        },
        LOCK => Act::Power(Power::Lock),
        SUSPEND => Act::Power(Power::Suspend),
        LOG_OUT => ask(Power::LogOut),
        RESTART => ask(Power::Restart),
        SHUT_DOWN => ask(Power::ShutDown),
        id if id <= SLOT && id > SUB => match slots(m).into_iter().nth((SLOT - id) as usize) {
            Some((pid, _, _, sid)) => Act::Plugin(pid, crate::plugins::Event::new("slot", &[("menu", "rivet"), ("id", &sid)])),
            None => return,
        },
        _ => return,
    };
    let opens = matches!(act, Act::Open(_));
    m.acts.push(act);
    if !opens {
        m.acts.push(Act::Close);
    }
}

pub fn menu(ui: &mut egui::Ui, menu: i32, path: &mut Vec<i32>, sel: &mut Option<usize>, m: &mut Model) {
    let v = ui.visuals().clone();
    ui.spacing_mut().item_spacing.y = 0.0;
    let w = ui.available_width();
    let rows = rows_at(&rows(m, menu), path);
    // The arrow keys: up and down the rows, into and out of submenus, along the panel's menus.
    let live: Vec<usize> = rows.iter().enumerate().filter(|(_, r)| !r.separator && r.enabled).map(|(i, _)| i).collect();
    let (up, down, left, right, enter) = ui.input(|i| (i.key_pressed(Key::ArrowUp), i.key_pressed(Key::ArrowDown), i.key_pressed(Key::ArrowLeft), i.key_pressed(Key::ArrowRight), i.key_pressed(Key::Enter) || i.key_pressed(Key::Space)));
    let at = sel.and_then(|s| live.iter().position(|&i| i == s));
    if (up || down) && !live.is_empty() {
        let n = live.len();
        let next = match at {
            None => {
                if down {
                    0
                } else {
                    n - 1
                }
            }
            Some(p) => {
                if down {
                    (p + 1) % n
                } else {
                    (p + n - 1) % n
                }
            }
        };
        *sel = Some(live[next]);
    }
    let picked = sel.and_then(|s| rows.get(s)).filter(|r| r.enabled && !r.separator).cloned();
    if enter && let Some(r) = &picked {
        choose(r, path, sel, true, m);
        return;
    }
    if right {
        match &picked {
            Some(r) if sub(r) => {
                choose(r, path, sel, true, m);
                return;
            }
            _ => m.acts.push(Act::AppMenuStep(1)),
        }
    }
    if left {
        if path.pop().is_some() {
            *sel = Some(0);
            return;
        }
        m.acts.push(Act::AppMenuStep(-1));
    }
    if rows.is_empty() {
        let (r, _) = ui.allocate_exact_size(Vec2::new(w, ROW), Sense::hover());
        ui.painter().text(Pos2::new(r.left() + 12.0, r.center().y), Align2::LEFT_CENTER, t!("appmenu-ui-no-menu"), ui_font(13.5), v.weak_text_color());
        return;
    }
    if !path.is_empty() {
        let (r, resp) = ui.allocate_exact_size(Vec2::new(w, ROW), Sense::click());
        let resp = resp.role(Role::MenuItem, t!("appmenu-ui-back"));
        if resp.hovered() {
            hover_fill(ui.painter(), r, &v);
        }
        let c = Pos2::new(r.left() + 16.0, r.center().y);
        let s = Stroke::new(1.6, v.text_color());
        ui.painter().line_segment([c + Vec2::new(3.0, -5.0), c + Vec2::new(-2.0, 0.0)], s);
        ui.painter().line_segment([c + Vec2::new(-2.0, 0.0), c + Vec2::new(3.0, 5.0)], s);
        ui.painter().text(Pos2::new(r.left() + 30.0, r.center().y), Align2::LEFT_CENTER, t!("appmenu-ui-back"), ui_font(13.5), v.text_color());
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            path.pop();
            *sel = None;
        }
        separator(ui, w, &v);
    }
    for (i, row) in rows.iter().enumerate() {
        if row.separator {
            separator(ui, w, &v);
            continue;
        }
        let (r, resp) = ui.allocate_exact_size(Vec2::new(w, ROW), if row.enabled { Sense::click() } else { Sense::hover() });
        let resp = resp.role(Role::MenuItem, row.label.clone());
        if row.enabled && resp.hovered() && ui.input(|i| i.pointer.delta() != Vec2::ZERO) {
            *sel = Some(i);
        }
        if row.enabled && (*sel == Some(i) || resp.hovered()) {
            hover_fill(ui.painter(), r, &v);
        }
        let col = if row.enabled { v.text_color() } else { v.weak_text_color().gamma_multiply(0.7) };
        let p = ui.painter();
        let mc = Pos2::new(r.left() + 16.0, r.center().y);
        match row.toggle {
            Toggle::Check => {
                p.rect_stroke(Rect::from_center_size(mc, Vec2::splat(12.0)), r_sm().min(3), Stroke::new(1.2, col), egui::StrokeKind::Inside);
                if row.checked {
                    crate::glyph::check(p, mc, col);
                }
            }
            Toggle::Radio => {
                p.circle_stroke(mc, 6.0, Stroke::new(1.2, col));
                if row.checked {
                    p.circle_filled(mc, 3.0, col);
                }
            }
            Toggle::None => {}
        }
        let keys_w = if row.keys.is_empty() || sub(row) {
            0.0
        } else {
            let g = p.layout_no_wrap(row.keys.clone(), ui_font(12.0), v.weak_text_color());
            let kw = g.size().x;
            p.galley(Pos2::new(r.right() - 12.0 - kw, r.center().y - g.size().y / 2.0), g, v.weak_text_color());
            kw + 20.0
        };
        let label = crate::ui::one_line(p, &row.label, ui_font(13.5), col, r.width() - 50.0 - keys_w);
        p.galley(Pos2::new(r.left() + 30.0, r.center().y - label.size().y / 2.0), label, col);
        if sub(row) {
            let c = Pos2::new(r.right() - 14.0, r.center().y);
            let s = Stroke::new(1.6, col);
            p.line_segment([c + Vec2::new(-3.0, -5.0), c + Vec2::new(2.0, 0.0)], s);
            p.line_segment([c + Vec2::new(2.0, 0.0), c + Vec2::new(-3.0, 5.0)], s);
        }
        if row.enabled && resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            choose(row, path, sel, false, m);
            return;
        }
    }
}

fn separator(ui: &mut egui::Ui, w: f32, v: &egui::Visuals) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(w, SEP), Sense::hover());
    ui.painter().line_segment([Pos2::new(r.left() + 12.0, r.center().y), Pos2::new(r.right() - 12.0, r.center().y)], Stroke::new(1.0, mix(v.panel_fill, v.text_color(), 0.12)));
}

// ------------------------------------------------------------------ About This Computer

/// What About This Computer lists, read once.
struct Facts {
    system: String,
    logo: String,
    host: String,
    cpu: String,
    kernel: String,
}

fn facts() -> &'static Facts {
    static F: std::sync::OnceLock<Facts> = std::sync::OnceLock::new();
    F.get_or_init(|| {
        let release = std::fs::read_to_string("/etc/os-release").or_else(|_| std::fs::read_to_string("/usr/lib/os-release")).unwrap_or_default();
        let field = |k: &str| release.lines().find_map(|l| l.strip_prefix(k)).map(|v| v.trim().trim_matches('"').to_string()).unwrap_or_default();
        let system = [field("PRETTY_NAME="), field("NAME=")].into_iter().find(|s| !s.is_empty()).unwrap_or_else(|| "Linux".into());
        let model = rivet_xdg::system::cpu_model().unwrap_or_default();
        let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
        let cpu = if model.is_empty() { t!("appmenu-ui-threads", threads = threads) } else { t!("appmenu-ui-model-threads", model = model.as_str(), threads = threads) };
        Facts { system, logo: field("LOGO="), host: rivet_xdg::system::host_name().unwrap_or_default(), cpu, kernel: rivet_xdg::system::kernel_release().unwrap_or_default() }
    })
}

fn uptime(secs: u64) -> String {
    let (d, h, mi) = (secs / 86_400, secs / 3600 % 24, secs / 60 % 60);
    match (d, h) {
        (0, 0) => t!("appmenu-ui-up-minutes", minutes = mi),
        (0, _) => t!("appmenu-ui-up-hours", hours = h, minutes = mi),
        _ => t!("appmenu-ui-up-days", days = d, hours = h),
    }
}

fn gb(bytes: u64) -> String {
    t!("appmenu-ui-gb", size = rivet_i18n::fmt::decimal(bytes as f64 / 1e9, 1))
}

const LOGO: f32 = 64.0;
const LINE: f32 = 24.0;

fn lines(m: &Model) -> Vec<(&'static str, String)> {
    let f = facts();
    let mut v = vec![(t!("appmenu-ui-computer"), f.host.clone()), (t!("appmenu-ui-processor"), f.cpu.clone())];
    if m.status.mem.1 > 0 {
        v.push((t!("appmenu-ui-memory"), gb(m.status.mem.1)));
    }
    v.push((t!("appmenu-ui-desktop"), t!("appmenu-ui-desktop-on", version = env!("CARGO_PKG_VERSION"), compositor = m.compositor.name())));
    v.push((t!("appmenu-ui-kernel"), f.kernel.clone()));
    v.push((t!("appmenu-ui-up"), uptime(crate::sys::uptime())));
    v.retain(|(_, t)| !t.is_empty());
    v
}

pub fn about_height(m: &Model) -> f32 {
    14.0 + LOGO + 12.0 + 30.0 + 10.0 + lines(m).len() as f32 * LINE + 14.0
}

/// The system's logo (the one the launcher's System symbol uses).
pub fn logo_names() -> Vec<String> {
    [facts().logo.as_str(), "distributor-logo", "start-here"].into_iter().filter(|n| !n.is_empty()).map(String::from).collect()
}

pub fn about(ui: &mut egui::Ui, m: &mut Model, kit: &mut Kit) {
    let v = ui.visuals().clone();
    let r = ui.max_rect();
    let p = ui.painter();
    let c = Pos2::new(r.center().x, r.top() + LOGO / 2.0);
    match kit.system_logo(ui.ctx(), LOGO) {
        Some(t) => {
            p.image(t.id(), Rect::from_center_size(c, Vec2::splat(LOGO)), Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), egui::Color32::WHITE);
        }
        None => {
            p.circle_filled(c, LOGO / 2.0, mix(v.panel_fill, v.text_color(), 0.08));
            crate::glyph::rivet(p, c, v.text_color(), kit.accent(m.s));
        }
    }
    let title_y = r.top() + LOGO + 12.0 + 15.0;
    p.text(Pos2::new(r.center().x, title_y), Align2::CENTER_CENTER, &facts().system, ui_font(17.0), v.strong_text_color());
    let mut y = title_y + 15.0 + 10.0 + LINE / 2.0;
    let mid = r.left() + 100.0;
    for (k, t) in lines(m) {
        p.text(Pos2::new(mid - 10.0, y), Align2::RIGHT_CENTER, k, ui_font(12.5), v.weak_text_color());
        let g = crate::ui::one_line(p, &t, ui_font(12.5), v.text_color(), r.right() - mid);
        p.galley(Pos2::new(mid, y - g.size().y / 2.0), g, v.text_color());
        y += LINE;
    }
    let _ = ui.allocate_rect(r, Sense::hover()).role(Role::Dialog, t!("appmenu-ui-about-this-computer"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uptime_words() {
        assert_eq!(uptime(59), "0 minutes");
        assert_eq!(uptime(61), "1 minute");
        assert_eq!(uptime(3 * 3600 + 120), "3 hours, 2 minutes");
        assert_eq!(uptime(86_400 + 3600), "1 day, 1 hour");
    }

    fn ws(id: &str, output: &str, active: bool, focused: bool) -> Workspace {
        Workspace { key: id.into(), id: id.into(), label: id.into(), active, busy: true, output: output.into(), focused, floating: None, vertical: None }
    }

    fn focused_on(ws: Option<&str>, workspaces: Vec<Workspace>) -> Status {
        Status { focus_app: "rivet-files".into(), focus_pid: Some(42), focus_ws: ws.map(String::from), workspaces, ..Default::default() }
    }

    #[test]
    fn app_shows_on_its_screen_only() {
        let st = focused_on(Some("1"), vec![ws("1", "DP-1", true, true), ws("2", "DP-1", false, false), ws("3", "HDMI-A-1", true, false)]);
        assert!(shows_app(&st, "DP-1"));
        assert!(!shows_app(&st, "HDMI-A-1"));
        // A panel on every screen (no output named) shows it.
        assert!(shows_app(&st, ""));
    }

    #[test]
    fn app_hidden_when_its_workspace_is_out_of_view() {
        // The window's workspace isn't the one in view on its screen.
        let st = focused_on(Some("2"), vec![ws("1", "DP-1", true, true), ws("2", "DP-1", false, false)]);
        assert!(!shows_app(&st, "DP-1"));
        assert!(!shows_app(&st, ""));
    }

    #[test]
    fn nothing_focused_shows_no_app() {
        let st = Status { workspaces: vec![ws("1", "DP-1", true, true)], ..Default::default() };
        assert!(!shows_app(&st, "DP-1"));
        assert!(!shows_app(&Status::default(), ""));
    }

    #[test]
    fn without_the_window_workspace_the_focused_screen_shows_it() {
        // Sway: no workspace for the window, but the focused workspace is known.
        let mut a = ws("1", "DP-1", true, true);
        let mut b = ws("2", "HDMI-A-1", true, false);
        (a.id, b.id) = (String::new(), String::new());
        let st = focused_on(None, vec![a, b]);
        assert!(shows_app(&st, "DP-1"));
        assert!(!shows_app(&st, "HDMI-A-1"));
        // A workspace id that isn't in the list falls back the same way.
        let st = Status { focus_ws: Some("9".into()), ..st };
        assert!(shows_app(&st, "DP-1"));
        assert!(!shows_app(&st, "HDMI-A-1"));
    }

    #[test]
    fn no_workspaces_shows_the_focused_app_everywhere() {
        let st = focused_on(None, Vec::new());
        assert!(shows_app(&st, "DP-1"));
        assert!(shows_app(&st, "HDMI-A-1"));
        // By app id alone, where the compositor gives no process.
        let st = Status { focus_pid: None, ..st };
        assert!(shows_app(&st, "DP-1"));
    }
}
