//! Widgets, on the two boards that hold them: the desktop, under the windows, and the HUD,
//! which opens over them from a key or a corner of the screen. Both are the same list of placed
//! widgets, drawn the same way; each board can be edited, where a widget is dragged to move it,
//! dragged by its corner to resize it, put on every display or only this one, or taken away.

use chrono::Local;
use eframe::egui::{self, Align2, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use rivet_i18n::t;
use rivet_look::a11y::{Access, Role};
use rivet_look::palette::mix;
use rivet_look::search::SearchKey;
use rivet_look::theme::{r_lg, r_md};

use crate::config::{Board, Edge, Placed, Side, WidgetKind};
use crate::ui::{Act, Kit, Model, card, find_app, hover_fill, one_line, ui_font};

/// A card's see-through, over the wallpaper or the HUD's backdrop.
const CARD: f32 = 0.82;
/// The corner of a widget that resizes it, in edit mode.
const GRIP: f32 = 22.0;
/// The grid widgets lock to while they're arranged: this many columns across the room, rows as
/// near to square as fit, and this much room left between two widgets side by side.
const GRID_COLS: f32 = 24.0;
const GRID_GAP: f32 = 12.0;
/// The room between the stacked desktop widgets that haven't been moved.
const STACK_GAP: f32 = 14.0;
/// On the HUD: the room between two cards, a card's padding, its header's row, and the height
/// of a widget folded to one line because it has nothing to show.
const HUD_GAP: f32 = 16.0;
const HUD_PAD: f32 = 14.0;
pub(crate) const HEAD: f32 = 26.0;
const FOLDED: f32 = 46.0;
/// A line saying what to do to fill a widget: room for it on two lines.
pub(crate) const HINT: f32 = 44.0;
/// How long the HUD takes to fade in, in seconds.
const FADE: f32 = 0.16;

/// The HUD's room below its widgets, for its Edit button.
const HUD_FOOT: f32 = 30.0;

/// The room widgets have on a screen: the screen less its panels, with a margin (and on the
/// HUD, its Edit button's row).
pub fn area(m: &Model, full: Rect, board: Board) -> Rect {
    let side = |e: Edge| crate::panels::room(&m.s.panels, m.output, e);
    let foot = if board == Board::Hud { HUD_FOOT } else { 0.0 };
    let r = Rect::from_min_max(Pos2::new(full.left() + side(Edge::Left) + 28.0, full.top() + side(Edge::Top) + 24.0), Pos2::new(full.right() - side(Edge::Right) - 28.0, full.bottom() - side(Edge::Bottom) - 24.0 - foot));
    if r.is_positive() { r } else { full }
}

/// The clock's two lines at a size, and the room they take.
pub(crate) fn clock_lines(p: &egui::Painter, scale: f32, fg: Color32, format: &str) -> (std::sync::Arc<egui::Galley>, std::sync::Arc<egui::Galley>, Vec2) {
    let now = Local::now();
    let t = p.layout_no_wrap(now.format(rivet_lockscreen::face::time_part(format)).to_string(), ui_font(64.0 * scale), fg);
    let d = p.layout_no_wrap(crate::ui::weekday_month_day(&now), ui_font(17.0 * scale), fg.gamma_multiply(0.88));
    let size = Vec2::new(t.size().x.max(d.size().x + 3.0 * scale), t.size().y + d.size().y - 4.0 * scale);
    (t, d, size)
}

/// The system card's height: three rows, the last with a bar under it only for the battery.
pub(crate) fn system_height(m: &Model) -> f32 {
    16.0 + 8.0 + 2.0 * 36.0 + if m.status.battery.is_some() { 15.0 } else { 8.0 } + 16.0
}

/// A widget's own size, which it has until it's resized.
fn natural(kind: WidgetKind, p: &egui::Painter, m: &Model) -> Vec2 {
    match kind {
        WidgetKind::Clock => clock_lines(p, 1.0, Color32::WHITE, &m.s.clock_format).2,
        WidgetKind::System => Vec2::new(280.0, system_height(m)),
        WidgetKind::Weather => Vec2::new(280.0, crate::weather_ui::card_height(&m.extra.weather)),
        WidgetKind::Media => Vec2::new(crate::media_pop::WIDTH, crate::media_pop::height(m).max(140.0)),
        WidgetKind::Calendar => Vec2::new(300.0, 300.0),
        WidgetKind::Events => Vec2::new(300.0, 260.0),
        WidgetKind::Apps => Vec2::new(540.0, 420.0),
    }
}

/// The smallest a widget can be made.
fn smallest(kind: WidgetKind) -> Vec2 {
    match kind {
        WidgetKind::Clock => Vec2::new(90.0, 44.0),
        WidgetKind::Apps => Vec2::new(200.0, 160.0),
        WidgetKind::Calendar => Vec2::new(240.0, 240.0),
        _ => Vec2::new(200.0, 110.0),
    }
}

/// Where a widget is in `area`: its size (its own, or the fraction of the room it was given)
/// and its place (the fraction of the room left over it was put at). One that hasn't been moved
/// is next in the stack on the desktop (`stack`: the next free place), or in the HUD's middle.
fn rect_of(w: &Placed, own: Vec2, area: Rect, side: Side, stack: &mut f32) -> Rect {
    let size = w.size.map(|(fw, fh)| Vec2::new(area.width() * fw, area.height() * fh)).unwrap_or(own).max(smallest(w.kind)).min(area.size());
    let room = (area.size() - size).max(Vec2::ZERO);
    let min = match (w.at, w.board) {
        (Some((fx, fy)), _) => area.min + Vec2::new(room.x * fx, room.y * fy),
        (None, Board::Desktop) => {
            let y = (*stack).min(area.top() + room.y);
            *stack += size.y + STACK_GAP;
            Pos2::new(if side == Side::Left { area.left() } else { area.right() - size.x }, y)
        }
        (None, Board::Hud) => area.min + room / 2.0,
    };
    Rect::from_min_size(min, size)
}

/// A rectangle in `area` as the fractions a widget is kept as: its place in the room left over,
/// and its size.
fn fractions(r: Rect, area: Rect) -> ((f32, f32), (f32, f32)) {
    let room = (area.size() - r.size()).max(Vec2::ZERO);
    let part = |d: f32, of: f32| if of > 0.5 { (d / of).clamp(0.0, 1.0) } else { 0.0 };
    ((part(r.left() - area.left(), room.x), part(r.top() - area.top(), room.y)), (part(r.width(), area.width()), part(r.height(), area.height())))
}

/// A grid cell's size in `area`, the gap after it counted in (so the last column ends at the
/// room's edge with no gap past it).
fn grid_cell(area: Rect) -> Vec2 {
    let w = (area.width() + GRID_GAP) / GRID_COLS;
    let rows = ((area.height() + GRID_GAP) / w).round().max(1.0);
    Vec2::new(w, (area.height() + GRID_GAP) / rows)
}

/// A rectangle locked to the grid: its top left on a grid line, and, when it's being sized
/// (`size`), as wide and tall as a whole number of cells less the gap. Kept inside the room.
fn snapped(r: Rect, area: Rect, size: bool, small: Vec2) -> Rect {
    let cell = grid_cell(area);
    let dims = if size {
        let n = ((r.size() + Vec2::splat(GRID_GAP)) / cell).round().max(((small + Vec2::splat(GRID_GAP)) / cell).ceil());
        (n * cell - Vec2::splat(GRID_GAP)).min(area.size())
    } else {
        r.size()
    };
    // The furthest line it can start on and still fit.
    let last = ((area.size() - dims) / cell + Vec2::splat(0.001)).floor().max(Vec2::ZERO);
    let at = ((r.min - area.min) / cell).round().clamp(Vec2::ZERO, last);
    Rect::from_min_size(area.min + at * cell, dims)
}

// ------------------------------------------------------------------ what each widget draws

fn clock(p: &egui::Painter, r: Rect, format: &str) {
    let fg = Color32::WHITE;
    let own = clock_lines(p, 1.0, fg, format).2;
    // As large as its room lets it be, in its own proportions.
    let scale = (r.width() / own.x).min(r.height() / own.y).clamp(0.2, 6.0);
    let (t, d, _) = clock_lines(p, scale, fg, format);
    // A soft shadow behind the text, so it reads on any picture.
    for (g, at) in [(t.clone(), r.min), (d, r.min + Vec2::new(3.0 * scale, t.size().y - 4.0 * scale))] {
        p.galley(at + Vec2::new(0.0, 1.0), g.clone(), Color32::from_black_alpha(70));
        p.galley(at, g, fg);
    }
}

/// The system's readings. `head`: under a header (on the HUD).
pub(crate) fn system(p: &egui::Painter, r: Rect, m: &Model, kit: &Kit, v: &egui::Visuals, head: bool) {
    let st = m.status;
    // On a light card the palette's paler bars are darkened, so they still show.
    let lift = |c: Color32| if v.dark_mode { c } else { mix(c, v.strong_text_color(), 0.3) };
    let accent = lift(kit.accent(m.s));
    let p = p.with_clip_rect(r.intersect(p.clip_rect()));
    let pad = 16.0;
    if head {
        header(&p, r, t!("board-system"), v);
    }
    let first = pad + 8.0 + if head { HEAD + 4.0 } else { 0.0 };
    // The rows stack from the top: a little more room between them in a taller card, never
    // spread over it, so any height left over is empty at the foot.
    let step = ((r.height() - first - pad - if st.battery.is_some() { 15.0 } else { 8.0 }) / 2.0).clamp(36.0, 42.0);
    let (txt, weak) = (v.text_color(), v.weak_text_color());
    let (bar2, bar3) = (lift(kit.tone(m.s, crate::style::Slot::Bar2)), lift(kit.tone(m.s, crate::style::Slot::Bar3)));
    let row = |label: &str, value: String, frac: f32, yy: f32, accent: Color32| {
        p.text(Pos2::new(r.left() + pad, yy), Align2::LEFT_CENTER, label, ui_font(12.5), weak);
        p.text(Pos2::new(r.right() - pad, yy), Align2::RIGHT_CENTER, value, ui_font(12.5), txt);
        let bar = Rect::from_min_size(Pos2::new(r.left() + pad, yy + 10.0), Vec2::new(r.width() - 2.0 * pad, 5.0));
        p.rect_filled(bar, bar.height() / 2.0, mix(v.panel_fill, txt, 0.12));
        p.rect_filled(Rect::from_min_size(bar.min, Vec2::new(bar.width() * frac.clamp(0.0, 1.0), bar.height())), 3.0, accent);
    };
    let ys = [r.top() + first, r.top() + first + step, r.top() + first + 2.0 * step];
    row(t!("board-processor"), format!("{:.0}%", st.cpu), st.cpu / 100.0, ys[0], accent);
    let (used, total) = st.mem;
    let gb = |b: u64| b as f32 / (1u64 << 30) as f32;
    row(t!("board-memory"), t!("board-memory-of", used = rivet_i18n::fmt::decimal(gb(used) as f64, 1), total = rivet_i18n::fmt::decimal(gb(total) as f64, 0)), if total > 0 { used as f32 / total as f32 } else { 0.0 }, ys[1], bar2);
    match st.battery {
        Some((pct, charging)) => row(t!("board-battery"), if charging { t!("board-percent-charging", percent = pct.to_string()) } else { format!("{pct}%") }, pct as f32 / 100.0, ys[2], bar3),
        None => {
            let up = crate::sys::uptime();
            p.text(Pos2::new(r.left() + pad, ys[2]), Align2::LEFT_CENTER, t!("board-up-for"), ui_font(12.5), weak);
            // As Quick Settings says it: days past the first day.
            let up = if up >= 86400 { t!("board-uptime-days", days = up / 86400, hours = up / 3600 % 24) } else { t!("board-uptime-hours", hours = up / 3600, minutes = up / 60 % 60) };
            p.text(Pos2::new(r.right() - pad, ys[2]), Align2::RIGHT_CENTER, up, ui_font(12.5), txt);
        }
    }
}

/// A card's inside as a place to lay things out, cut off at the card's edge.
pub(crate) fn inside(ui: &mut egui::Ui, r: Rect, pad: f32) -> egui::Ui {
    let mut c = ui.new_child(egui::UiBuilder::new().max_rect(r.shrink(pad)).layout(egui::Layout::top_down(egui::Align::Min)));
    c.set_clip_rect(r.shrink(1.0).intersect(ui.clip_rect()));
    c
}

/// The events coming up, soonest first, each day under its name: from the plugins that give
/// the calendar its events. A click opens one in its app.
fn events(ui: &mut egui::Ui, r: Rect, m: &mut Model, accent: Color32) {
    let mut c = inside(ui, r, 14.0);
    upcoming(&mut c, m, accent);
}

/// The events from today on, soonest first, with the plugin each came from.
pub(crate) fn coming(m: &Model) -> Vec<(String, crate::plugins::DayEvent)> {
    let today = Local::now().date_naive();
    let mut list: Vec<(String, crate::plugins::DayEvent)> = m.extra.plugins.iter().flat_map(|(id, it)| it.events.iter().filter(|e| e.day.is_some_and(|d| d >= today)).map(move |e| (id.clone(), e.clone()))).collect();
    list.sort_by(|a, b| (a.1.day, !a.1.time.is_empty(), &a.1.time).cmp(&(b.1.day, !b.1.time.is_empty(), &b.1.time)));
    list
}

/// How tall [`upcoming`] draws every event coming up: its header, each day's name and each event.
pub(crate) fn upcoming_height(m: &Model) -> f32 {
    let list = coming(m);
    if list.is_empty() {
        return 26.0 + if crate::ui::has_calendar(m) { 34.0 } else { HINT };
    }
    let days = list.iter().map(|(_, e)| e.day).collect::<std::collections::BTreeSet<_>>().len();
    26.0 + days as f32 * 24.0 + list.len() as f32 * 30.0
}

/// "Coming Up", then the events from today on under each day's name, as many as fit.
pub(crate) fn upcoming(c: &mut egui::Ui, m: &mut Model, accent: Color32) {
    let v = c.visuals().clone();
    c.spacing_mut().item_spacing.y = 0.0;
    let w = c.available_width();
    let (hr, _) = c.allocate_exact_size(Vec2::new(w, 26.0), Sense::hover());
    c.painter().text(Pos2::new(hr.left() + 2.0, hr.center().y - 2.0), Align2::LEFT_CENTER, t!("board-coming-up"), ui_font(12.5), v.weak_text_color());
    let today = Local::now().date_naive();
    let list = coming(m);
    if list.is_empty() {
        if crate::ui::has_calendar(m) {
            let g = crate::ui::wrapped(c.painter(), t!("board-nothing-coming-up"), ui_font(13.0), v.weak_text_color(), w - 4.0, 3);
            c.painter().galley(Pos2::new(hr.left() + 2.0, hr.bottom() + 6.0), g, v.weak_text_color());
        } else {
            let (lr, _) = c.allocate_exact_size(Vec2::new(w, HINT), Sense::hover());
            if hint(c, lr, t!("board-turn-on-a-calendar-plugin-to-see-events-here"), "hud-plugins") {
                m.acts.extend([Act::Close, Act::SettingsPage("Plugins")]);
            }
        }
        return;
    }
    let mut open: Option<(String, String)> = None;
    let mut join: Option<String> = None;
    let mut day = None;
    for (pid, e) in &list {
        // No part of a row past the card's foot.
        if c.available_height() < if day != e.day { 54.0 } else { 30.0 } {
            break;
        }
        if day != e.day {
            day = e.day;
            let name = match e.day {
                Some(d) if d == today => t!("board-today").to_string(),
                Some(d) if d == today + chrono::Duration::days(1) => t!("board-tomorrow").to_string(),
                Some(d) => crate::ui::weekday_day_month(&d),
                None => String::new(),
            };
            let (dr, _) = c.allocate_exact_size(Vec2::new(w, 24.0), Sense::hover());
            c.painter().text(Pos2::new(dr.left() + 2.0, dr.center().y + 2.0), Align2::LEFT_CENTER, name, ui_font(11.5), v.weak_text_color());
        }
        let (row, resp) = c.allocate_exact_size(Vec2::new(w, 30.0), Sense::click());
        if crate::ui::join_button(c, row, e) {
            join = Some(e.join.clone());
        }
        let resp = resp.role(Role::Button, e.title.as_str()).described(e.time.as_str());
        if resp.hovered() {
            hover_fill(c.painter(), row, &v);
        }
        let col = e.color.map(|[r, g, b]| Color32::from_rgb(r, g, b)).unwrap_or(accent);
        c.painter().rect_filled(Rect::from_min_size(Pos2::new(row.left() + 4.0, row.top() + 7.0), Vec2::new(3.0, row.height() - 14.0)), 1.5, col);
        let time = if e.time.is_empty() { t!("board-all-day") } else { e.time.as_str() };
        let tg = c.painter().layout_no_wrap(time.to_string(), ui_font(11.5), v.weak_text_color());
        c.painter().galley(Pos2::new(row.left() + 14.0, row.center().y - tg.size().y / 2.0), tg, v.weak_text_color());
        let g = one_line(c.painter(), &e.title, ui_font(13.0), v.text_color(), row.width() - 84.0 - crate::ui::join_room(e));
        c.painter().galley(Pos2::new(row.left() + 72.0, row.center().y - g.size().y / 2.0), g, v.text_color());
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && join.is_none() {
            open = Some((pid.clone(), e.id.clone()));
        }
    }
    if let Some(url) = join {
        m.acts.push(Act::Close);
        m.acts.push(Act::OpenUrl(url));
        return;
    }
    if let Some((pid, id)) = open {
        m.acts.push(Act::Close);
        m.acts.push(Act::Plugin(pid, crate::plugins::Event::new("open", &[("id", &id)])));
    }
}

/// The apps `query` finds (all of them when it's empty), the launcher's favorites first, and
/// none the launcher hides.
fn found<'a>(m: &'a Model, query: &str) -> Vec<&'a rivet_xdg::launch::DesktopApp> {
    let q = query.trim().to_lowercase();
    let hide = crate::launcher::hidden(m.s, m.apps);
    let favs: Vec<&rivet_xdg::launch::DesktopApp> = m.s.launch_favorite_apps.iter().filter_map(|id| find_app(m.apps, id)).collect();
    let rest = m.apps.iter().filter(|a| !favs.iter().any(|f| f.id == a.id));
    favs.iter().copied().chain(rest).filter(|a| !hide.contains(&a.id.as_str()) && (q.is_empty() || a.name.to_lowercase().contains(&q))).collect()
}

/// Where an arrow key takes the choice in a grid of `n` apps, `cols` across: Down from the
/// search box chooses the first, Up from the top row goes back to the box (`None`), and Down on
/// the row before a short last row lands on its last app.
fn step_in_grid(chosen: Option<usize>, key: SearchKey, cols: usize, n: usize) -> Option<usize> {
    let cols = cols.max(1);
    let Some(i) = chosen else { return (key == SearchKey::Down && n > 0).then_some(0) };
    match key {
        SearchKey::Up => i.checked_sub(cols),
        SearchKey::Down if i + cols < n => Some(i + cols),
        SearchKey::Down if i / cols < (n - 1) / cols => Some(n - 1),
        SearchKey::Left => Some(i.saturating_sub(1)),
        SearchKey::Right => Some((i + 1).min(n - 1)),
        _ => Some(i),
    }
}

/// The HUD's search box over its apps, and the app chosen in them with the arrow keys.
type Search<'a> = (&'a mut String, &'a mut Option<usize>);

/// A grid of apps, as many across as fit, scrolling when there are more. `typed`: what has
/// been typed on the HUD, which narrows them; `search`: the HUD's search box, drawn over the
/// first of them.
fn apps(ui: &mut egui::Ui, r: Rect, m: &mut Model, kit: &mut Kit, typed: &str, search: Option<Search>, idx: usize) {
    let v = ui.visuals().clone();
    let mut c = inside(ui, r, 12.0);
    // The launcher's size, so the icons it has made already serve here too.
    let icon = m.s.launch_icon as f32;
    let (tile, gap) = (Vec2::new(icon + 52.0, icon + 50.0), 6.0);
    let (mut key, mut pick) = (None, None);
    let query = match search {
        Some((query, chosen)) => {
            // Raised a little off the card, as see-through as it is.
            let fill = if v.dark_mode { mix(v.panel_fill, v.text_color(), 0.08) } else { mix(v.panel_fill, Color32::WHITE, 0.6) };
            let out = rivet_look::search::SearchBox::new(query, "hud-search", t!("board-search-apps")).size(38.0, 15.0).fill(fill.gamma_multiply(CARD)).hold_focus(true).results(true, chosen.is_some()).show(&mut c);
            if out.changed {
                *chosen = None;
            }
            c.add_space(10.0);
            if out.key == Some(SearchKey::Close) {
                m.acts.push(Act::Close);
            }
            key = out.key;
            pick = Some(chosen);
            query.clone()
        }
        None => typed.to_string(),
    };
    let list = found(m, &query);
    let w = c.available_width();
    let cols = (((w + gap) / (tile.x + gap)).floor() as usize).max(1);
    let mut launch = None;
    let mut moved = false;
    if let Some(chosen) = pick.as_deref_mut() {
        *chosen = chosen.filter(|i| *i < list.len());
        match key {
            Some(SearchKey::Close) | None => {}
            // Enter opens the app chosen, or the first one found.
            Some(SearchKey::Enter) => launch = chosen.or((!query.trim().is_empty()).then_some(0)).and_then(|i| list.get(i)).map(|a| a.id.clone()),
            Some(k) => {
                let to = step_in_grid(*chosen, k, cols, list.len());
                moved = to != *chosen;
                *chosen = to;
            }
        }
    }
    let chosen = pick.and_then(|p| *p);
    if list.is_empty() {
        let at = c.available_rect_before_wrap();
        c.painter().text(Pos2::new(at.left() + 4.0, at.top() + 14.0), Align2::LEFT_CENTER, t!("board-no-app-has-that-in-its-name"), ui_font(13.0), v.weak_text_color());
        return;
    }
    let rows = list.len().div_ceil(cols);
    // The grid in the middle of the card's width.
    let left = ((w - (cols as f32 * (tile.x + gap) - gap)) / 2.0).max(0.0);
    let accent = kit.accent(m.s);
    egui::ScrollArea::vertical().id_salt(("board-apps", idx)).auto_shrink([false, false]).show(&mut c, |ui| {
        let (grid, _) = ui.allocate_exact_size(Vec2::new(w, rows as f32 * (tile.y + gap) - gap), Sense::hover());
        for (k, a) in list.iter().enumerate() {
            let tr = Rect::from_min_size(grid.min + Vec2::new(left + (k % cols) as f32 * (tile.x + gap), (k / cols) as f32 * (tile.y + gap)), tile);
            if chosen == Some(k) && moved {
                ui.scroll_to_rect(tr, None);
            }
            if !ui.is_rect_visible(tr) {
                continue;
            }
            let resp = ui.interact(tr, egui::Id::unique(("board-app", idx, &a.id)), Sense::click()).role(Role::Button, a.name.as_str());
            if chosen == Some(k) {
                // The app the arrow keys chose, marked as the launcher marks its chosen row.
                if rivet_look::style::retro(ui.ctx()) {
                    rivet_look::theme::paint_selected(ui.painter(), tr, r_md(), &v, v.panel_fill, false);
                } else {
                    ui.painter().rect_filled(tr, r_md(), accent.gamma_multiply(0.22));
                    ui.painter().rect_stroke(tr, r_md(), Stroke::new(1.0, accent.gamma_multiply(0.6)), egui::StrokeKind::Inside);
                }
            } else if resp.hovered() {
                ui.painter().rect_filled(tr, r_md(), mix(v.panel_fill, v.text_color(), 0.08));
            }
            let tex = kit.app_icon(ui.ctx(), a, icon);
            crate::launcher::draw_tile(ui.painter(), tr, &a.name, tex, icon, &v, v.text_color(), None);
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                launch = Some(a.id.clone());
            }
        }
    });
    if let Some(id) = launch {
        m.acts.push(Act::Close);
        m.acts.push(Act::Launch(id));
    }
}

/// A card's header: its name, small, at its top left (as Quick Settings names its groups).
fn header(p: &egui::Painter, card: Rect, text: &str, v: &egui::Visuals) {
    p.text(Pos2::new(card.left() + HUD_PAD + 2.0, card.top() + HUD_PAD + HEAD / 2.0 - 2.0), Align2::LEFT_CENTER, text, ui_font(12.5), v.weak_text_color());
}

/// A line that says what to do to fill a widget, which does it when clicked. Gives whether it was.
pub(crate) fn hint(ui: &mut egui::Ui, r: Rect, text: &str, id: &str) -> bool {
    let v = ui.visuals().clone();
    let resp = ui.interact(r, ui.unique_id().with(id), Sense::click()).role(Role::Button, text);
    if resp.hovered() {
        hover_fill(ui.painter(), r, &v);
    }
    let mut g = crate::ui::wrapped(ui.painter(), text, ui_font(12.5), v.text_color(), r.width() - 28.0, 2);
    // Three smaller rows in the same height, for a language that needs them.
    if g.elided {
        g = crate::ui::wrapped(ui.painter(), text, ui_font(11.0), v.text_color(), r.width() - 28.0, 3);
    }
    ui.painter().galley(Pos2::new(r.left() + 8.0, r.center().y - g.size().y / 2.0), g, v.text_color());
    crate::glyph::chevron(ui.painter(), Pos2::new(r.right() - 12.0, r.center().y), v.weak_text_color(), true);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// A card on the HUD: as anywhere, and in Retro with a hard shadow that shows on its dark
/// backdrop (the ink one under every Retro card doesn't).
fn hud_card(p: &egui::Painter, r: Rect, v: &egui::Visuals, accent: Color32) {
    if rivet_look::style::retro(p.ctx()) {
        crate::ui::hard_shadow(p, r, r_lg().into(), accent.gamma_multiply(0.55));
    }
    card(p, r, v, CARD, r_lg());
}

/// A HUD widget with nothing to show is folded to one line: no player, or no weather yet.
fn folded(kind: WidgetKind, m: &Model) -> bool {
    match kind {
        WidgetKind::Media => m.status.media.is_none(),
        WidgetKind::Weather => m.extra.weather.message().is_some(),
        _ => false,
    }
}

/// The month the HUD's calendar shows (from this one) and the day picked in it, while it's up.
fn calendar_state(ctx: &egui::Context, idx: usize) -> (i32, Option<chrono::NaiveDate>) {
    ctx.data(|d| d.get_temp::<(i32, Option<chrono::NaiveDate>)>(egui::Id::unique(("board-calendar", idx)))).unwrap_or((0, None))
}

/// A HUD card's height for what it shows at width `w`, the least it can be given, and whether
/// it takes the room left in its column (the apps).
fn hud_height(kind: WidgetKind, idx: usize, w: f32, p: &egui::Painter, m: &Model) -> (f32, f32, bool) {
    if folded(kind, m) {
        return (FOLDED, FOLDED, false);
    }
    match kind {
        WidgetKind::Clock => {
            let own = clock_lines(p, 1.0, Color32::WHITE, &m.s.clock_format).2;
            let h = own.y * (w / own.x).min(1.0);
            (h, h, false)
        }
        WidgetKind::System => {
            let h = system_height(m) + HEAD + 4.0;
            (h, h, false)
        }
        WidgetKind::Weather => {
            let h = crate::weather_ui::card_height(&m.extra.weather);
            (h, h, false)
        }
        WidgetKind::Media => {
            let h = crate::media_pop::height(m) + HEAD;
            (h, h, false)
        }
        WidgetKind::Calendar => {
            let (month, day) = calendar_state(p.ctx(), idx);
            let grid = 2.0 * HUD_PAD + crate::ui::grid_height(month);
            let list = match day {
                _ if !crate::ui::has_calendar(m) => 16.0 + HINT,
                Some(d) => crate::ui::day_list_height(m, d),
                None => 16.0 + upcoming_height(m),
            };
            // At the least, the month and one event (or what it says instead).
            (grid + list, grid + (16.0 + 26.0 + 30.0f32).min(list), false)
        }
        WidgetKind::Events => (2.0 * HUD_PAD + upcoming_height(m), 2.0 * HUD_PAD + 26.0 + 34.0, false),
        WidgetKind::Apps => {
            let icon = m.s.launch_icon as f32;
            // The search box and a row of apps, at the least; it takes what its column has left.
            let h = 24.0 + 48.0 + icon + 50.0;
            (h, h, true)
        }
    }
}

/// One widget, in its rectangle. `hud`: on the HUD, where cards have headers and a widget with
/// nothing to show is one line.
#[allow(clippy::too_many_arguments)]
fn draw(ui: &mut egui::Ui, kind: WidgetKind, r: Rect, m: &mut Model, kit: &mut Kit, typed: &str, search: Option<Search>, idx: usize, hud: bool) {
    let v = ui.visuals().clone();
    let accent = kit.accent(m.s);
    let p = ui.painter().clone();
    let bg = |p: &egui::Painter| if hud { hud_card(p, r, &v, accent) } else { card(p, r, &v, CARD, r_lg()) };
    if hud && folded(kind, m) {
        bg(&p);
        let line = r.shrink2(Vec2::new(6.0, 6.0));
        match kind {
            WidgetKind::Weather if m.extra.weather.state == crate::weather::State::NoPlace => {
                if hint(ui, line, t!("board-choose-a-place-in-settings"), "hud-weather") {
                    m.acts.extend([Act::Close, Act::SettingsPage("Widgets")]);
                }
            }
            _ => {
                let text = if kind == WidgetKind::Media { t!("board-nothing-is-playing") } else { m.extra.weather.message().unwrap_or_default() };
                let g = one_line(&p, text, ui_font(12.5), v.weak_text_color(), line.width() - 16.0);
                p.galley(Pos2::new(line.left() + 8.0, line.center().y - g.size().y / 2.0), g, v.weak_text_color());
            }
        }
        return;
    }
    match kind {
        WidgetKind::Clock => clock(&p, r, &m.s.clock_format),
        WidgetKind::System => {
            bg(&p);
            system(&p, r, m, kit, &v, hud);
            if let Some(app) = crate::ui::gauge(m.apps) {
                let open = t!("board-open-app", app = "Rivet Gauge");
                let resp = ui.interact(r, ui.unique_id().with(("board-system-open", idx)), Sense::click()).role(Role::Button, open.clone());
                if resp.on_hover_text(open).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    if hud {
                        m.acts.push(Act::Close);
                    }
                    m.acts.push(Act::Launch(app));
                }
            }
        }
        WidgetKind::Weather => {
            bg(&p);
            crate::weather_ui::card(&p.with_clip_rect(r.intersect(p.clip_rect())), r, &m.extra.weather, m.s.weather_units, crate::weather_ui::Tones::of(&v, accent));
        }
        WidgetKind::Media => {
            bg(&p);
            let top = if hud {
                header(&p, r, t!("board-now-playing"), &v);
                HEAD
            } else {
                0.0
            };
            let mut c = inside(ui, Rect::from_min_max(r.min + Vec2::new(0.0, top), r.max), crate::media_pop::PAD);
            crate::media_pop::popup(&mut c, m, kit);
        }
        WidgetKind::Calendar => {
            bg(&p);
            let mut c = inside(ui, r, 14.0);
            // The month it shows and the day picked are the widget's own, while it's up.
            let id = egui::Id::unique(("board-calendar", idx));
            let (mut month, mut day) = calendar_state(ui.ctx(), idx);
            if hud {
                // The month, then the day picked or, with none, what's coming up: the calendar
                // and Coming Up in one card.
                if crate::ui::calendar_grid(&mut c, &mut month, &mut day, accent, m) {
                    match day {
                        Some(d) => crate::ui::day_list(&mut c, d, accent, m),
                        None => {
                            let (line, _) = c.allocate_exact_size(Vec2::new(c.available_width(), 16.0), Sense::hover());
                            c.painter().hline(line.x_range(), line.center().y, Stroke::new(1.0, mix(v.panel_fill, v.text_color(), 0.08)));
                            let mut list = c.new_child(egui::UiBuilder::new().max_rect(c.available_rect_before_wrap()).layout(egui::Layout::top_down(egui::Align::Min)));
                            list.set_clip_rect(c.clip_rect());
                            upcoming(&mut list, m, accent);
                        }
                    }
                } else {
                    c.add_space(16.0);
                    let (lr, _) = c.allocate_exact_size(Vec2::new(c.available_width(), HINT), Sense::hover());
                    if hint(&mut c, lr, t!("board-turn-on-a-calendar-plugin-to-see-events-here"), "hud-plugins") {
                        m.acts.extend([Act::Close, Act::SettingsPage("Plugins")]);
                    }
                }
            } else {
                crate::ui::calendar(&mut c, &mut month, &mut day, accent, m);
            }
            ui.ctx().data_mut(|d| d.insert_temp(id, (month, day)));
        }
        WidgetKind::Events => {
            bg(&p);
            events(ui, r, m, accent);
        }
        WidgetKind::Apps => {
            bg(&p);
            apps(ui, r, m, kit, typed, search, idx);
        }
    }
}

// ------------------------------------------------------------------ the HUD's columns

/// A HUD card to lay out: which widget, the rectangle its place and size ask for, how tall what
/// it shows is, the least it can be, and whether it takes the room its column has left.
#[derive(Clone, Copy, Debug)]
struct Slot {
    idx: usize,
    want: Rect,
    h: f32,
    min: f32,
    grow: bool,
}

/// The HUD's cards in columns: those whose places are side by side are in one column, as wide
/// as the widest, in the order they are from the top; each as tall as what it shows. A column
/// that doesn't fit gives a card to the column with the most room, then takes its cards down
/// toward the least they can be; the apps take what their column has left.
fn columns(slots: &[Slot], area: Rect) -> Vec<(usize, Rect)> {
    let mut sorted: Vec<Slot> = slots.to_vec();
    sorted.sort_by(|a, b| a.want.center().x.total_cmp(&b.want.center().x));
    let mut cols: Vec<(f32, f32, Vec<Slot>)> = Vec::new();
    for s in sorted {
        let joins = cols.last().is_some_and(|(l, r, _)| {
            let overlap = r.min(s.want.right()) - l.max(s.want.left());
            overlap >= 0.5 * (r - l).min(s.want.width())
        });
        match cols.last_mut() {
            Some((l, r, list)) if joins => {
                (*l, *r) = (l.min(s.want.left()), r.max(s.want.right()));
                list.push(s);
            }
            _ => cols.push((s.want.left(), s.want.right(), vec![s])),
        }
    }
    // Side by side, never over each other.
    for i in 1..cols.len() {
        let before = cols[i - 1].1;
        if cols[i].0 < before + HUD_GAP {
            cols[i].0 = (before + HUD_GAP).min(cols[i].1 - 120.0);
        }
    }
    for c in &mut cols {
        c.2.sort_by(|a, b| a.want.top().total_cmp(&b.want.top()));
    }
    let room = area.height();
    // The least a column's cards can be given.
    let need = |list: &[Slot]| list.iter().map(|s| s.min).sum::<f32>() + HUD_GAP * list.len().saturating_sub(1) as f32;
    // Too much for a column even with its cards at their least: its last card that isn't the
    // apps goes where it fits, to a column without the apps first.
    for _ in 0..slots.len() {
        let Some(from) = (0..cols.len()).find(|&i| need(&cols[i].2) > room && cols[i].2.len() > 1) else { break };
        let Some(k) = cols[from].2.iter().rposition(|s| !s.grow) else { break };
        let card = cols[from].2[k];
        let to = (0..cols.len()).filter(|&i| i != from && need(&cols[i].2) + HUD_GAP + card.h <= room).min_by_key(|&i| (cols[i].2.iter().any(|s| s.grow), (need(&cols[i].2) * 10.0) as i64));
        let Some(to) = to else { break };
        cols[from].2.remove(k);
        cols[to].2.push(card);
    }
    let mut out = Vec::new();
    for (l, r, list) in &cols {
        let mut hs: Vec<f32> = list.iter().map(|s| if s.grow { s.min } else { s.h }).collect();
        let gaps = HUD_GAP * list.len().saturating_sub(1) as f32;
        let over = hs.iter().sum::<f32>() + gaps - room;
        if over > 0.0 {
            // Each card that can be shorter gives its share, by how much it can give.
            let slack: f32 = list.iter().zip(&hs).map(|(s, h)| h - s.min).sum();
            let take = (over / slack.max(0.001)).min(1.0);
            for (h, s) in hs.iter_mut().zip(list) {
                *h -= (*h - s.min) * take;
            }
            // Still too tall: all of them, alike.
            let left = hs.iter().sum::<f32>() + gaps - room;
            if left > 0.0 {
                let k = (room - gaps).max(0.0) / (room - gaps + left);
                hs.iter_mut().for_each(|h| *h *= k);
            }
        } else {
            let grow = list.iter().filter(|s| s.grow).count();
            for (h, s) in hs.iter_mut().zip(list) {
                if s.grow {
                    *h += -over / grow as f32;
                }
            }
        }
        let mut y = area.top();
        for (s, h) in list.iter().zip(hs) {
            out.push((s.idx, Rect::from_min_size(Pos2::new(*l, y), Vec2::new(r - l, h))));
            y += h + HUD_GAP;
        }
    }
    out
}

/// The HUD's cards as last drawn, for the keys that move between them.
fn hud_cards_id() -> egui::Id {
    egui::Id::unique("hud-cards")
}

// ------------------------------------------------------------------ a board, and editing it

/// A widget held in edit mode: which, the rectangle it had when it was taken, and whether it's
/// being resized (else moved).
#[derive(Clone, Copy)]
struct Held {
    idx: usize,
    from: Rect,
    resize: bool,
    /// Where the pointer pressed it: kept here, since by the frame the button is let go egui
    /// no longer says, and the place to save is worked out on that frame.
    origin: Pos2,
}

fn held_id() -> egui::Id {
    egui::Id::unique("board-held")
}

fn picked_id() -> egui::Id {
    egui::Id::unique("board-picked")
}

/// A small button drawn on a board: its label on a pill. Gives its rectangle and whether it
/// was clicked. `strong`: on the accent.
fn chip(ui: &mut egui::Ui, at: Pos2, label: &str, id: egui::Id, strong: Option<Color32>) -> (Rect, bool) {
    let v = ui.visuals().clone();
    let g = ui.painter().layout_no_wrap(label.to_string(), ui_font(12.5), v.text_color());
    let r = Rect::from_min_size(at, Vec2::new(g.size().x + 22.0, 28.0));
    let resp = ui.interact(r, id, Sense::click()).role(Role::Button, label);
    let fill = match strong {
        Some(a) => {
            if resp.hovered() {
                mix(a, v.text_color(), 0.12)
            } else {
                a
            }
        }
        None => mix(v.panel_fill, v.text_color(), if resp.hovered() { 0.16 } else { 0.08 }),
    };
    ui.painter().rect_filled(r, rivet_look::theme::r_lg(), fill);
    let col = strong.map(crate::ui::on).unwrap_or(v.text_color());
    ui.painter().text(r.center(), Align2::CENTER_CENTER, label, ui_font(12.5), col);
    (r, resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked())
}

/// How wide a chip with this label is.
fn chip_width(ui: &egui::Ui, label: &str) -> f32 {
    ui.painter().layout_no_wrap(label.to_string(), ui_font(12.5), Color32::WHITE).size().x + 22.0
}

/// The widgets of a board on this screen, each in its place. `search`: the HUD's search box,
/// over its first Apps widget. In edit mode (`edit`) nothing in them answers the pointer: they
/// are moved, resized, set to every display or this one, and taken away.
fn widgets(ui: &mut egui::Ui, board: Board, edit: bool, mut search: Option<Search>, focus: Option<usize>, m: &mut Model, kit: &mut Kit) {
    let typed = search.as_ref().map(|(q, _)| q.to_string()).unwrap_or_default();
    let full = ui.max_rect();
    let area = area(m, full, board);
    let p = ui.painter().clone();
    let accent = kit.accent(m.s);
    let v = ui.visuals().clone();
    let pointer = ui.input(|i| i.pointer.latest_pos());
    let held: Option<Held> = if edit { ui.ctx().data(|d| d.get_temp(held_id())) } else { None };
    let mut picked: Option<usize> = if edit { ui.ctx().data(|d| d.get_temp(picked_id())) } else { None };
    let grid = edit && if board == Board::Hud { m.s.hud_grid } else { m.s.desktop_grid };
    // The grid shows while something is held: a dot where its lines cross.
    if grid && held.is_some() {
        let cell = grid_cell(area);
        let (cols, rows) = ((area.width() / cell.x).round() as usize + 1, (area.height() / cell.y).round() as usize + 1);
        for i in 0..cols {
            for j in 0..rows {
                p.circle_filled(area.min + Vec2::new(i as f32 * cell.x, j as f32 * cell.y), 1.5, Color32::from_white_alpha(70));
            }
        }
    }
    let mut stack = area.top();
    let hud = board == Board::Hud;
    let mut list: Vec<(usize, Placed)> = m.s.widgets.iter().cloned().enumerate().filter(|(_, w)| w.board == board && w.on(m.output)).collect();
    // On the HUD the calendar lists what's coming up itself: Coming Up beside it would say it twice.
    if hud && list.iter().any(|(_, w)| w.kind == WidgetKind::Calendar) {
        list.retain(|(_, w)| w.kind != WidgetKind::Events);
    }
    // The one held is drawn last, over the rest.
    list.sort_by_key(|(i, _)| held.is_some_and(|h| h.idx == *i));
    // The HUD's cards in columns, each as tall as what it shows.
    let laid: Vec<(usize, Rect)> = if hud {
        let slots: Vec<Slot> = list
            .iter()
            .map(|(idx, w)| {
                let want = rect_of(w, natural(w.kind, &p, m), area, m.s.widget_side, &mut area.top());
                let (h, min, grow) = hud_height(w.kind, *idx, want.width(), &p, m);
                Slot { idx: *idx, want, h, min, grow }
            })
            .collect();
        columns(&slots, area)
    } else {
        Vec::new()
    };
    if hud {
        let kinds: Vec<(usize, WidgetKind, Rect)> = laid.iter().filter_map(|(i, r)| Some((*i, m.s.widgets.get(*i)?.kind, *r))).collect();
        ui.ctx().data_mut(|d| d.insert_temp(hud_cards_id(), kinds));
    }
    let mut bar: Option<(usize, Placed, Rect)> = None;
    for (idx, w) in &list {
        let (idx, small) = (*idx, smallest(w.kind));
        let mut r = match laid.iter().find(|(i, _)| *i == idx) {
            Some((_, r)) => *r,
            None => rect_of(w, natural(w.kind, &p, m), area, m.s.widget_side, &mut stack),
        };
        // Held: where the pointer has taken it, or the size it has been dragged to.
        let mine = held.filter(|h| h.idx == idx);
        if let (Some(h), Some(now)) = (mine, pointer) {
            let by = now - h.origin;
            r = if h.resize && hud {
                // On the HUD only its width: its height is what it shows.
                let max = area.right() - h.from.left();
                Rect::from_min_size(h.from.min, Vec2::new((h.from.width() + by.x).max(small.x).min(max.max(small.x)), h.from.height()))
            } else if h.resize {
                let max = area.max - h.from.min;
                Rect::from_min_size(h.from.min, (h.from.size() + by).max(small).min(max.max(small)))
            } else {
                let room = (area.size() - h.from.size()).max(Vec2::ZERO);
                Rect::from_min_size((h.from.min + by).clamp(area.min, area.min + room), h.from.size())
            };
            if grid {
                // Sized once, it keeps to whole cells; at its own size only its corner locks.
                r = snapped(r, area, h.resize || w.size.is_some(), small);
            }
        }
        let search = if w.kind == WidgetKind::Apps { search.take() } else { None };
        draw(ui, w.kind, r, m, kit, &typed, search, idx, hud);
        // The card the keyboard is on, ringed as the launcher rings what's chosen.
        if focus == Some(idx) && !edit {
            p.rect_stroke(r.expand(3.0), r_lg(), Stroke::new(2.0, accent), egui::StrokeKind::Outside);
        }
        if !edit {
            continue;
        }
        // Over what it drew, so the widget itself takes the pointer and nothing in it does.
        let body = ui.interact(r, egui::Id::unique(("board-move", idx)), Sense::click_and_drag()).role(Role::GenericContainer, t!("board-widget"));
        let grip = Rect::from_min_max(r.max - Vec2::splat(GRIP), r.max);
        let corner = ui.interact(grip, egui::Id::unique(("board-size", idx)), Sense::click_and_drag()).role(Role::Button, t!("board-resize-widget"));
        for (resp, resize) in [(&body, false), (&corner, true)] {
            if resp.drag_started() || resp.clicked() {
                picked = Some(idx);
            }
            if resp.drag_started()
                && let Some(origin) = ui.input(|i| i.pointer.press_origin()).or(pointer)
            {
                ui.ctx().data_mut(|d| d.insert_temp(held_id(), Held { idx, from: r, resize, origin }));
            }
        }
        if mine.is_some() && (body.drag_stopped() || corner.drag_stopped()) {
            ui.ctx().data_mut(|d| d.remove::<Held>(held_id()));
            let (at, size) = fractions(r, area);
            // Moved only, it keeps its own size; resized once, it keeps the size it was given.
            let size = (mine.is_some_and(|h| h.resize) || w.size.is_some()).then_some(size);
            m.acts.push(Act::WidgetPut(idx, Placed { at: Some(at), size, ..w.clone() }));
        }
        let chosen = picked == Some(idx);
        let line = if chosen { Stroke::new(2.0, accent) } else { Stroke::new(1.0, Color32::from_white_alpha(110)) };
        p.rect_stroke(r.expand(3.0), r_lg(), line, egui::StrokeKind::Outside);
        // The corner to drag: three short lines across it.
        let gc = if chosen || corner.hovered() { accent } else { Color32::from_white_alpha(170) };
        for k in 1..=3 {
            let d = k as f32 * 4.5;
            p.line_segment([Pos2::new(r.right() - d - 2.0, r.bottom() - 3.0), Pos2::new(r.right() - 3.0, r.bottom() - d - 2.0)], Stroke::new(1.5, gc));
        }
        if corner.hovered() || mine.is_some_and(|h| h.resize) {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeNwSe);
        } else if mine.is_some() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        } else if body.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        }
        if chosen && held.is_none() {
            bar = Some((idx, w.clone(), r));
        }
    }
    if !edit {
        return;
    }
    // The chosen widget's own row: which displays it's on, its own size again, and away.
    if let Some((idx, w, r)) = bar {
        let here = !m.output.is_empty();
        let on = if w.output.is_empty() { t!("board-on-every-display").to_string() } else { t!("board-only-on", display = w.output.as_str()) };
        #[derive(Clone, Copy)]
        enum Chip {
            Displays,
            OwnSize,
            Remove,
        }
        let mut labels = vec![(Chip::Displays, on), (Chip::Remove, t!("board-remove").to_string())];
        if w.size.is_some() {
            labels.insert(1, (Chip::OwnSize, t!("board-its-own-size").to_string()));
        }
        let width: f32 = labels.iter().map(|(_, l)| chip_width(ui, l) + 6.0).sum::<f32>() + 6.0;
        // Under it; over it at the screen's foot; inside its top when it's as tall as the
        // screen (clear of the bar along the top either way).
        let y = if r.bottom() + 46.0 <= full.bottom() {
            r.bottom() + 9.0
        } else if r.top() - 49.0 >= full.top() + 60.0 {
            r.top() - 49.0
        } else {
            r.top() + 10.0
        };
        let back = Rect::from_min_size(Pos2::new(r.left().clamp(full.left() + 4.0, (full.right() - width - 4.0).max(full.left() + 4.0)), y), Vec2::new(width, 40.0));
        card(&p, back, &v, 0.98, 20.0);
        let mut x = back.left() + 6.0;
        for (what, l) in labels {
            let (cr, clicked) = chip(ui, Pos2::new(x, back.top() + 6.0), &l, egui::Id::unique(("board-chip", idx, &l)), None);
            x = cr.right() + 6.0;
            if !clicked {
                continue;
            }
            match what {
                Chip::Remove => {
                    picked = None;
                    m.acts.push(Act::WidgetRemove(idx));
                }
                Chip::OwnSize => m.acts.push(Act::WidgetPut(idx, Placed { size: None, ..w.clone() })),
                // Every display, or the one this is being edited on (when it's known).
                Chip::Displays if w.output.is_empty() && here => m.acts.push(Act::WidgetPut(idx, Placed { output: m.output.to_string(), ..w.clone() })),
                Chip::Displays => m.acts.push(Act::WidgetPut(idx, Placed { output: String::new(), ..w.clone() })),
            }
        }
    }
    // The board's own bar, at the top: what is being edited, what can be added, and Done.
    let title = if board == Board::Hud { t!("board-editing-the-hud") } else { t!("board-editing-the-desktops-widgets") };
    // One of a kind shows on a screen at a time.
    let has_calendar = list.iter().any(|(_, w)| w.kind == WidgetKind::Calendar);
    let addable: Vec<WidgetKind> = WidgetKind::ALL.into_iter().filter(|k| !list.iter().any(|(_, w)| w.kind == *k) && !(hud && has_calendar && *k == WidgetKind::Events)).collect();
    let tg = p.layout_no_wrap(title.to_string(), ui_font(14.0), v.strong_text_color());
    let adds: f32 = addable.iter().map(|k| chip_width(ui, &t!("board-add", widget = k.label())) + 6.0).sum();
    let done = chip_width(ui, t!("board-done"));
    let lock = chip_width(ui, t!("board-lock-to-grid")) + 6.0;
    let one_row = 16.0 + tg.size().x + 16.0 + adds + lock + done + 10.0;
    let wide = one_row.min(full.width() - 16.0);
    let two = one_row > full.width() - 16.0;
    let back = Rect::from_min_size(Pos2::new(full.center().x - wide / 2.0, full.top() + 10.0), Vec2::new(wide, if two { 76.0 } else { 44.0 }));
    card(&p, back, &v, 0.98, 22.0);
    p.galley(Pos2::new(back.left() + 16.0, back.top() + 22.0 - tg.size().y / 2.0), tg.clone(), v.strong_text_color());
    let (mut x, y) = if two { (back.left() + 10.0, back.top() + 42.0) } else { (back.left() + 16.0 + tg.size().x + 16.0, back.top() + 8.0) };
    for k in addable {
        let (cr, clicked) = chip(ui, Pos2::new(x, y), &t!("board-add", widget = k.label()), egui::Id::unique(("board-add", k)), None);
        x = cr.right() + 6.0;
        if clicked {
            // In the middle, at its own size, to be dragged from there.
            m.acts.push(Act::WidgetAdd(Placed { at: Some((0.5, 0.5)), ..Placed::new(k, board) }));
        }
    }
    // On: in the accent's tint. Dragged widgets then keep to the grid's lines.
    let (_, clicked) = chip(ui, Pos2::new(back.right() - done - 8.0 - lock, back.top() + 8.0), t!("board-lock-to-grid"), egui::Id::unique("board-grid"), grid.then(|| mix(v.panel_fill, accent, 0.55)));
    if clicked {
        m.acts.push(Act::BoardGrid(board, !grid));
    }
    let (_, clicked) = chip(ui, Pos2::new(back.right() - done - 8.0, back.top() + 8.0), t!("board-done"), egui::Id::unique("board-done"), Some(accent));
    if clicked {
        m.acts.push(Act::BoardDone);
    }
    ui.ctx().data_mut(|d| match picked {
        Some(i) => {
            d.insert_temp(picked_id(), i);
        }
        None => d.remove::<usize>(picked_id()),
    });
}

/// The desktop's widgets, on the wallpaper.
pub fn desktop(ui: &mut egui::Ui, m: &mut Model, kit: &mut Kit) {
    widgets(ui, Board::Desktop, false, None, None, m, kit);
}

/// The desktop's widgets being edited, over the windows: on the wallpaper again (the shell puts
/// it behind this), a little darker.
pub fn desktop_edit(ui: &mut egui::Ui, m: &mut Model, kit: &mut Kit) {
    let full = ui.max_rect();
    ui.painter().rect_filled(full, egui::CornerRadius::ZERO, Color32::from_black_alpha(70));
    // A click on nothing lets go of the widget chosen.
    if ui.interact(full, egui::Id::unique("board-back"), Sense::CLICK).role(Role::GenericContainer, t!("board-desktop")).clicked() {
        ui.ctx().data_mut(|d| d.remove::<usize>(picked_id()));
    }
    if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        m.acts.push(Act::Close);
    }
    widgets(ui, Board::Desktop, true, None, None, m, kit);
}

/// What a key does on a HUD card: the next event, play or pause, or where to fill it in.
fn card_act(kind: WidgetKind, m: &mut Model) {
    match kind {
        WidgetKind::Calendar | WidgetKind::Events if !crate::ui::has_calendar(m) => m.acts.extend([Act::Close, Act::SettingsPage("Plugins")]),
        WidgetKind::Calendar | WidgetKind::Events => {
            if let Some((pid, e)) = coming(m).into_iter().next() {
                m.acts.extend([Act::Close, Act::Plugin(pid, crate::plugins::Event::new("open", &[("id", &e.id)]))]);
            }
        }
        WidgetKind::Media if m.status.media.is_some() => m.acts.push(Act::Media(crate::mpris::Cmd::PlayPause)),
        WidgetKind::Weather if m.extra.weather.state == crate::weather::State::NoPlace => m.acts.extend([Act::Close, Act::SettingsPage("Widgets")]),
        _ => {}
    }
}

/// The card the keyboard goes to from `from` (None: the apps' search box) among `cards` as last
/// drawn: Tab the next in reading order (down each column, then the next column), Shift+Tab the
/// one before, an arrow the nearest that way. Lands on None for the apps.
fn step_card(cards: &[(usize, WidgetKind, Rect)], from: Option<usize>, key: egui::Key, back: bool) -> Option<usize> {
    let apps = cards.iter().find(|c| c.1 == WidgetKind::Apps).map(|c| c.0);
    let at = from.or(apps);
    let mut order: Vec<&(usize, WidgetKind, Rect)> = cards.iter().collect();
    order.sort_by(|a, b| (a.2.left(), a.2.top()).partial_cmp(&(b.2.left(), b.2.top())).unwrap_or(std::cmp::Ordering::Equal));
    let here = order.iter().position(|c| Some(c.0) == at);
    let to = match key {
        egui::Key::Tab => {
            let n = order.len() as i64;
            let i = here.map(|i| i as i64).unwrap_or(-1) + if back { -1 } else { 1 };
            order.get(i.rem_euclid(n.max(1)) as usize).map(|c| c.0)
        }
        _ => {
            let Some(c) = here.map(|i| order[i]) else { return from };
            let d = match key {
                egui::Key::ArrowUp => Vec2::new(0.0, -1.0),
                egui::Key::ArrowDown => Vec2::new(0.0, 1.0),
                egui::Key::ArrowLeft => Vec2::new(-1.0, 0.0),
                _ => Vec2::new(1.0, 0.0),
            };
            // The nearest card whose middle is that way, one beside it (overlapping across the
            // way it goes) before one off to the side.
            let off = |o: Rect| {
                let (a, b) = if d.x != 0.0 { (o.y_range(), c.2.y_range()) } else { (o.x_range(), c.2.x_range()) };
                (a.min.max(b.min) - a.max.min(b.max)).max(0.0)
            };
            order
                .iter()
                .filter(|o| o.0 != c.0 && (o.2.center() - c.2.center()).dot(d) > 1.0)
                .min_by(|a, b| {
                    let cost = |o: &&&(usize, WidgetKind, Rect)| (o.2.center() - c.2.center()).dot(d) + off(o.2) * 10.0;
                    cost(a).total_cmp(&cost(b))
                })
                .map(|o| o.0)
                .or(Some(c.0))
        }
    };
    to.filter(|i| Some(*i) != apps)
}

/// The HUD: its widgets over everything, on a dark, blurred backdrop, fading in as it opens
/// (`opened`; None: shown at once). Its search box, over its apps, has the keyboard: typing
/// narrows them, the arrow keys choose one and Enter opens it (or the first). Tab goes from card
/// to card (`card`), where the arrow keys move between cards and Enter does the card's own thing;
/// Esc goes back to the search box. Esc there clears it, then closes the HUD, as a click on nothing does.
#[allow(clippy::too_many_arguments)]
pub fn hud(ui: &mut egui::Ui, edit: &mut bool, query: &mut String, pick: &mut Option<usize>, card: &mut Option<usize>, opened: Option<std::time::Instant>, m: &mut Model, kit: &mut Kit) {
    let full = ui.max_rect();
    // Fading in from its first frame (which takes longest, making what it shows), unless
    // motion is turned down.
    let t = match opened {
        Some(at) if ui.style().animation_time > 0.0 => {
            let id = egui::Id::unique("hud-fade");
            let first = ui.ctx().data_mut(|d| match d.get_temp::<(std::time::Instant, std::time::Instant)>(id) {
                Some((was, first)) if was == at => first,
                _ => {
                    d.insert_temp(id, (at, std::time::Instant::now()));
                    std::time::Instant::now()
                }
            });
            (first.elapsed().as_secs_f32() / FADE).min(1.0)
        }
        _ => 1.0,
    };
    if t < 1.0 {
        ui.ctx().request_repaint();
        ui.multiply_opacity(1.0 - (1.0 - t) * (1.0 - t));
    }
    let mut v = ui.visuals().clone();
    // The backdrop: what's under it blurred where the compositor can, and darkened.
    v.panel_fill = Color32::BLACK;
    crate::ui::surface(ui.painter(), full, &v, 0.74, 0.0, crate::ui::outline(ui.ctx(), true, false));
    let back = ui.interact(full, egui::Id::unique("board-back"), Sense::CLICK).role(Role::GenericContainer, t!("board-desktop"));
    if *edit {
        let esc = ui.input(|i| i.key_pressed(egui::Key::Escape));
        if back.clicked() {
            ui.ctx().data_mut(|d| d.remove::<usize>(picked_id()));
        }
        if esc {
            m.acts.push(Act::BoardDone);
        }
        widgets(ui, Board::Hud, true, None, None, m, kit);
        return;
    }
    // The keys for moving between cards, taken before the search box sees them.
    let cards: Vec<(usize, WidgetKind, Rect)> = ui.ctx().data(|d| d.get_temp(hud_cards_id())).unwrap_or_default();
    *card = card.filter(|i| cards.iter().any(|c| c.0 == *i));
    let shift = ui.input(|i| i.modifiers.shift);
    if ui.input_mut(|i| i.consume_key(egui::Modifiers::SHIFT, egui::Key::Tab) || i.consume_key(egui::Modifiers::NONE, egui::Key::Tab)) {
        *card = step_card(&cards, *card, egui::Key::Tab, shift);
        *pick = None;
    }
    if let Some(on) = *card {
        for key in [egui::Key::ArrowUp, egui::Key::ArrowDown, egui::Key::ArrowLeft, egui::Key::ArrowRight] {
            if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key)) {
                *card = step_card(&cards, Some(on), key, false);
            }
        }
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter) || i.consume_key(egui::Modifiers::NONE, egui::Key::Space))
            && let Some(kind) = cards.iter().find(|c| c.0 == on).map(|c| c.1)
        {
            card_act(kind, m);
        }
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            *card = None;
        }
    }
    let esc = ui.input(|i| i.key_pressed(egui::Key::Escape));
    // With apps, Esc is the search box's: it clears it first, then closes.
    let has_apps = m.s.widgets.iter().any(|w| w.board == Board::Hud && w.kind == WidgetKind::Apps && w.on(m.output));
    if (esc && !has_apps) || back.clicked() || back.secondary_clicked() {
        m.acts.push(Act::Close);
    }
    widgets(ui, Board::Hud, false, Some((query, pick)), *card, m, kit);
    // In the row kept for it under the widgets, at their right edge.
    let label = t!("board-edit");
    let room = area(m, full, Board::Hud);
    let at = Pos2::new(room.right() - chip_width(ui, label), room.bottom() + (HUD_FOOT + 24.0 - 28.0) / 2.0);
    if chip(ui, at, label, egui::Id::unique("board-edit"), None).1 {
        query.clear();
        *pick = None;
        *card = None;
        *edit = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The arrow keys in the HUD's grid of apps: 10 apps, 4 across (rows of 4, 4 and 2).
    #[test]
    fn the_arrow_keys_move_through_the_apps_and_back_to_the_search_box() {
        let go = |from, key| step_in_grid(from, key, 4, 10);
        assert_eq!(go(None, SearchKey::Down), Some(0), "Down from the box chooses the first app");
        assert_eq!(go(None, SearchKey::Up), None);
        assert_eq!(go(Some(1), SearchKey::Down), Some(5));
        assert_eq!(go(Some(6), SearchKey::Down), Some(9), "a short last row: its last app");
        assert_eq!(go(Some(9), SearchKey::Down), Some(9));
        assert_eq!(go(Some(5), SearchKey::Up), Some(1));
        assert_eq!(go(Some(2), SearchKey::Up), None, "Up from the top row goes back to the box");
        assert_eq!(go(Some(0), SearchKey::Left), Some(0));
        assert_eq!(go(Some(9), SearchKey::Right), Some(9));
        assert_eq!(go(Some(3), SearchKey::Right), Some(4));
        assert_eq!(step_in_grid(None, SearchKey::Down, 4, 0), None, "nothing found, nothing to choose");
    }

    /// The apps widget and the HUD leave out what the launcher hides, favorites included.
    #[test]
    fn the_apps_grid_leaves_out_hidden_apps() {
        let app = |id: &str, name: &str| rivet_xdg::launch::DesktopApp { id: id.into(), name: name.into(), exec: String::new(), icon: String::new(), mimes: Vec::new(), categories: Vec::new(), terminal: false };
        let apps = [app("firefox.desktop", "Firefox"), app("htop.desktop", "Htop"), app("vim.desktop", "Vim")];
        let s = crate::config::Settings { launch_favorite_apps: vec!["htop".into(), "vim".into()], launch_hidden_apps: vec!["htop.desktop".into()], ..crate::config::Settings::default() };
        let (status, extra, mut acts) = (crate::sys::Status::default(), crate::ui::Extra::default(), Vec::new());
        let m = Model { s: &s, status: &status, extra: &extra, apps: &apps, compositor: crate::sys::Compositor::Other, output: "", acts: &mut acts };
        let names = |q: &str| found(&m, q).iter().map(|a| a.name.as_str()).collect::<Vec<_>>();
        assert_eq!(names(""), ["Vim", "Firefox"]);
        assert!(names("htop").is_empty(), "search doesn't find it either");
    }

    /// A widget pressed, dragged and let go in edit mode is saved where it was let go (the
    /// frame the button comes up is the one that saves it).
    #[test]
    fn a_dragged_widget_stays_where_it_is_dropped() {
        let s = crate::config::Settings { widgets: vec![Placed::new(WidgetKind::System, Board::Desktop)], panels: Vec::new(), ..Default::default() };
        let (status, extra) = (crate::sys::Status::default(), crate::ui::Extra::default());
        let full = Rect::from_min_size(Pos2::ZERO, Vec2::new(1200.0, 800.0));
        let ctx = egui::Context::default();
        let mut kit = Kit::new(false);
        let mut time = 0.0;
        let mut frame = |events: Vec<egui::Event>| {
            let mut acts = Vec::new();
            time += 0.05;
            let raw = egui::RawInput { screen_rect: Some(full), time: Some(time), events, ..Default::default() };
            let mut out = ctx.run_ui(raw, |ui| {
                kit.begin(ui.ctx(), &s);
                let mut m = Model { s: &s, status: &status, extra: &extra, apps: &[], compositor: crate::sys::Compositor::Other, output: "", acts: &mut acts };
                desktop_edit(ui, &mut m, &mut kit);
            });
            out.textures_delta.clear();
            acts
        };
        let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        // The card starts at the top left of the room: pressed 50 points in, carried 300 by 200.
        let (from, to) = (Pos2::new(78.0, 74.0), Pos2::new(378.0, 274.0));
        frame(vec![egui::Event::PointerMoved(from)]);
        frame(vec![button(from, true)]);
        for k in 1..=5 {
            assert!(frame(vec![egui::Event::PointerMoved(from + (to - from) * (k as f32 / 5.0))]).is_empty());
        }
        let acts = frame(vec![button(to, false)]);
        let [Act::WidgetPut(0, w)] = acts.as_slice() else { panic!("{acts:?}") };
        let mut stack = 0.0;
        let r = rect_of(w, Vec2::new(280.0, system_height(&Model { s: &s, status: &status, extra: &extra, apps: &[], compositor: crate::sys::Compositor::Other, output: "", acts: &mut Vec::new() })), area_of(full), Side::Left, &mut stack);
        assert!((r.left() - 328.0).abs() < 1.0 && (r.top() - 224.0).abs() < 1.0, "{r:?}");
        assert_eq!(w.size, None);
    }

    /// The HUD a new setup has, laid out in columns at a size: (widget, rectangle) for each, and the room.
    fn new_setup_hud(w: f32, h: f32, media: f32) -> (Vec<(WidgetKind, Rect)>, Rect) {
        let area = Rect::from_min_max(Pos2::new(28.0, 64.0), Pos2::new(w - 28.0, h - 24.0 - HUD_FOOT));
        let list: Vec<Placed> = crate::config::default_widgets().into_iter().filter(|w| w.board == Board::Hud).collect();
        let slots: Vec<Slot> = list
            .iter()
            .enumerate()
            .map(|(idx, p)| {
                let want = rect_of(p, Vec2::new(300.0, 300.0), area, Side::Left, &mut 0.0);
                let (h, min, grow) = match p.kind {
                    WidgetKind::Clock => (95.0, 95.0, false),
                    WidgetKind::Calendar => (620.0, 330.0, false),
                    WidgetKind::Apps => (170.0, 170.0, true),
                    WidgetKind::Media => (media, media, false),
                    WidgetKind::Weather => (237.0, 237.0, false),
                    _ => (160.0, 160.0, false),
                };
                Slot { idx, want, h, min, grow }
            })
            .collect();
        (columns(&slots, area).into_iter().map(|(i, r)| (list[i].kind, r)).collect(), area)
    }

    /// The HUD's cards fit the screen, none over another, at a laptop's size and a desktop's,
    /// playing (a tall card) or not (folded to a line); the apps take the rest of their column.
    #[test]
    fn the_huds_columns_fit_with_nothing_cut_off() {
        for (w, h) in [(1920.0, 1080.0), (1280.0, 800.0), (1366.0, 768.0)] {
            for media in [312.0, FOLDED] {
                let (cards, area) = new_setup_hud(w, h, media);
                assert_eq!(cards.len(), 6);
                for (k, r) in &cards {
                    assert!(area.expand(0.5).contains_rect(*r), "{k:?} {r:?} outside {area:?} at {w}x{h}");
                }
                for (i, a) in cards.iter().enumerate() {
                    for b in &cards[i + 1..] {
                        assert!(!a.1.shrink(0.5).intersects(b.1.shrink(0.5)), "{:?} over {:?} at {w}x{h}", a.0, b.0);
                    }
                }
                let apps = cards.iter().find(|c| c.0 == WidgetKind::Apps).unwrap().1;
                assert!((apps.bottom() - area.bottom()).abs() < 0.5 && (apps.top() - area.top()).abs() < 0.5, "the apps fill their column");
                // Nothing squeezed below what it shows, but the calendar's list.
                for (k, r) in &cards {
                    let least = match k {
                        WidgetKind::Calendar => 330.0,
                        WidgetKind::Apps => 170.0,
                        WidgetKind::Clock => 95.0,
                        WidgetKind::Media => media,
                        WidgetKind::Weather => 237.0,
                        _ => 160.0,
                    };
                    assert!(r.height() >= least - 0.5, "{k:?} squeezed to {} at {w}x{h}", r.height());
                }
            }
        }
        // On a big screen each card is in the column its place asks for: the calendar under the clock.
        let (cards, _) = new_setup_hud(1920.0, 1080.0, 312.0);
        let at = |k: WidgetKind| cards.iter().find(|c| c.0 == k).unwrap().1;
        assert!(at(WidgetKind::Calendar).left() == at(WidgetKind::Clock).left() && at(WidgetKind::Calendar).top() > at(WidgetKind::Clock).bottom());
        assert!(at(WidgetKind::System).left() == at(WidgetKind::Media).left());
    }

    /// Tab goes down each column and on to the next, round to the start; an arrow goes to the
    /// card that way; the apps are the search box (None).
    #[test]
    fn the_keyboard_goes_from_card_to_card() {
        let r = |x: f32, y: f32| Rect::from_min_size(Pos2::new(x, y), Vec2::new(100.0, 100.0));
        let cards = [(0, WidgetKind::Clock, r(0.0, 0.0)), (1, WidgetKind::Calendar, r(0.0, 120.0)), (2, WidgetKind::Apps, Rect::from_min_size(Pos2::new(120.0, 0.0), Vec2::new(100.0, 220.0))), (3, WidgetKind::Media, r(240.0, 0.0)), (4, WidgetKind::System, r(240.0, 120.0))];
        let tab = |from| step_card(&cards, from, egui::Key::Tab, false);
        assert_eq!(tab(None), Some(3), "from the search box, the card after the apps");
        assert_eq!(tab(Some(3)), Some(4));
        assert_eq!(tab(Some(4)), Some(0), "round to the start");
        assert_eq!(tab(Some(1)), None, "the apps: back to the search box");
        assert_eq!(step_card(&cards, None, egui::Key::Tab, true), Some(1));
        assert_eq!(step_card(&cards, Some(3), egui::Key::ArrowDown, false), Some(4));
        assert_eq!(step_card(&cards, Some(4), egui::Key::ArrowLeft, false), None, "left of the system card: the apps");
        assert_eq!(step_card(&cards, Some(1), egui::Key::ArrowUp, false), Some(0));
        assert_eq!(step_card(&cards, Some(0), egui::Key::ArrowUp, false), Some(0), "nothing above: stays");
    }

    /// The room with no panels.
    fn area_of(full: Rect) -> Rect {
        Rect::from_min_max(full.min + Vec2::new(28.0, 24.0), full.max - Vec2::new(28.0, 24.0))
    }

    #[test]
    fn a_place_and_size_come_back_as_they_were_kept() {
        let area = Rect::from_min_size(Pos2::new(28.0, 60.0), Vec2::new(1200.0, 700.0));
        let mut stack = area.top();
        let w = Placed { at: Some((0.5, 1.0)), size: Some((0.25, 0.4)), ..Placed::new(WidgetKind::Calendar, Board::Hud) };
        let r = rect_of(&w, Vec2::new(300.0, 300.0), area, Side::Left, &mut stack);
        assert_eq!(r.size(), Vec2::new(300.0, 280.0));
        assert!((r.bottom() - area.bottom()).abs() < 0.01 && (r.center().x - area.center().x).abs() < 0.01);
        let (at, size) = fractions(r, area);
        assert!((at.0 - 0.5).abs() < 1e-4 && (at.1 - 1.0).abs() < 1e-4 && (size.0 - 0.25).abs() < 1e-4 && (size.1 - 0.4).abs() < 1e-4);
        // Not moved: desktop widgets stack down the side chosen, and the HUD's sit in its middle.
        let a = rect_of(&Placed::new(WidgetKind::System, Board::Desktop), Vec2::new(280.0, 120.0), area, Side::Right, &mut stack);
        let b = rect_of(&Placed::new(WidgetKind::Weather, Board::Desktop), Vec2::new(280.0, 200.0), area, Side::Right, &mut stack);
        assert_eq!((a.right(), a.top(), b.top()), (area.right(), area.top(), area.top() + 120.0 + STACK_GAP));
        let c = rect_of(&Placed::new(WidgetKind::Events, Board::Hud), Vec2::new(300.0, 260.0), area, Side::Left, &mut stack);
        assert_eq!(c.center(), area.center());
        // Locked to the grid: its corner on a line, whole cells with the gap between, in the room.
        let cell = grid_cell(area);
        assert!((cell.x - (1200.0 + GRID_GAP) / 24.0).abs() < 1e-3 && (cell.y - cell.x).abs() < cell.x * 0.1);
        let g = snapped(Rect::from_min_size(area.min + Vec2::new(cell.x * 2.4, cell.y * 0.6), Vec2::new(cell.x * 5.1, cell.y * 3.6)), area, true, Vec2::new(90.0, 44.0));
        assert!((g.left() - (area.left() + 2.0 * cell.x)).abs() < 0.01 && (g.top() - (area.top() + cell.y)).abs() < 0.01);
        assert!((g.width() - (5.0 * cell.x - GRID_GAP)).abs() < 0.01 && (g.height() - (4.0 * cell.y - GRID_GAP)).abs() < 0.01);
        // The last column ends at the room's edge, and nothing is pushed past it.
        let far = snapped(Rect::from_min_size(area.max, Vec2::new(cell.x * 3.0 - GRID_GAP, 100.0)), area, false, Vec2::ZERO);
        assert!((far.right() - area.right()).abs() < 0.01 && far.bottom() <= area.bottom() + 0.01);
        // Never smaller than it can be, nor bigger than the room.
        let tiny = Placed { size: Some((0.02, 0.02)), ..Placed::new(WidgetKind::Apps, Board::Hud) };
        assert_eq!(rect_of(&tiny, Vec2::ZERO, area, Side::Left, &mut stack).size(), smallest(WidgetKind::Apps));
    }
}
