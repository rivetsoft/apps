//! The overview: what clicking the clock opens when it's asked to. A dashboard of cards the
//! person arranges, then tabs holding the same views the panel's own popups do: the player, the
//! calendar, quick settings, the weather and the wallpaper.

use rivet_i18n::t;
use rivet_look::a11y::{Access, Role};
use rivet_look::palette::mix;
use rivet_look::theme::{r_lg, r_md, selected_tile};

use chrono::{Local, NaiveDate};
use eframe::egui::{self, Align2, Color32, Pos2, Rect, Sense, Stroke, Vec2};

use crate::config::{DashItem, DashKind, OverviewTab, Settings};
use crate::glyph;
use crate::ui::{Act, Kit, Model, card, hover_fill, one_line, ui_font};

pub const WIDTH: f32 = 620.0;
pub const PAD: f32 = 14.0;
const TABS: f32 = 34.0;
const HEAD_GAP: f32 = 10.0;
/// Room under the last card for its shadow.
const SHADOW: f32 = 5.0;
/// Between cards.
const GAP: f32 = 10.0;
const CARD_PAD: f32 = 12.0;
/// A plugin's card shows this many of its menu's rows.
const PLUGIN_ROWS: usize = 4;
const PLUGIN_HEAD: f32 = 26.0;
const PLUGIN_ROW: f32 = 28.0;
/// The tallest the calendar's list and the events card grow.
const EVENTS_MOST: f32 = 26.0 + 2.0 * 24.0 + 4.0 * 30.0;
const MEDIA_CARD: f32 = 74.0;
/// What the overview shows: the dashboard (None) or a tab.
pub type Tab = Option<OverviewTab>;

/// Where each card goes in a column `width` wide, given its height and whether it spans both
/// columns: each half card in the shorter column, a wide one under both. Gives the rectangles,
/// from (0, 0), and the height of it all.
fn place(cards: &[(f32, bool)], width: f32) -> (Vec<Rect>, f32) {
    let half = (width - GAP) / 2.0;
    let mut ends = [0.0f32; 2];
    let rects = cards
        .iter()
        .map(|&(h, wide)| {
            if wide {
                let y = ends[0].max(ends[1]);
                ends = [y + h + GAP; 2];
                Rect::from_min_size(Pos2::new(0.0, y), Vec2::new(width, h))
            } else {
                let k = usize::from(ends[1] < ends[0]);
                let y = ends[k];
                ends[k] = y + h + GAP;
                Rect::from_min_size(Pos2::new(k as f32 * (half + GAP), y), Vec2::new(half, h))
            }
        })
        .collect();
    (rects, (ends[0].max(ends[1]) - GAP).max(0.0))
}

/// The item at `from` moved to `to`.
pub fn moved(items: &[DashItem], from: usize, to: usize) -> Vec<DashItem> {
    let mut v = items.to_vec();
    if from < v.len() && to < v.len() {
        let it = v.remove(from);
        v.insert(to, it);
    }
    v
}

fn plugin<'a>(m: &'a Model, id: &str) -> Option<&'a crate::plugins::Item> {
    m.extra.plugins.iter().find(|(p, _)| p == id).map(|(_, i)| i)
}

fn rows(it: &crate::plugins::Item) -> impl Iterator<Item = &crate::plugins::MenuRow> {
    it.menu.iter().filter(|r| !r.label.is_empty()).take(PLUGIN_ROWS)
}

fn title(kind: &DashKind) -> String {
    match kind {
        DashKind::Clock => t!("config-clock").into(),
        DashKind::Events => t!("config-events").into(),
        DashKind::Media => t!("config-now-playing").into(),
        DashKind::Weather => t!("config-weather").into(),
        DashKind::Toggles => t!("quick-toggles").into(),
        DashKind::System => t!("config-system").into(),
        DashKind::Plugin(id) => crate::panels::label(&format!("plugin:{id}")),
    }
}

/// How many columns of switches a card of this width has.
fn toggle_columns(width: f32) -> usize {
    if width >= 500.0 { 3 } else { 1 }
}

fn card_height(item: &DashItem, width: f32, m: &Model) -> f32 {
    match &item.kind {
        DashKind::Clock => 112.0,
        DashKind::Events => 2.0 * CARD_PAD + crate::board::upcoming_height(m).min(EVENTS_MOST),
        DashKind::Media => MEDIA_CARD,
        DashKind::Weather if m.extra.weather.message().is_some() => MEDIA_CARD,
        DashKind::Weather => crate::weather_ui::card_height(&m.extra.weather),
        DashKind::Toggles => 2.0 * CARD_PAD + 22.0 + crate::quick::toggles_height(m, toggle_columns(width)),
        DashKind::System => crate::board::system_height(m) + crate::board::HEAD + 4.0,
        DashKind::Plugin(id) => {
            let n = plugin(m, id).map_or(0, |i| rows(i).count());
            2.0 * CARD_PAD + PLUGIN_HEAD + n as f32 * PLUGIN_ROW
        }
    }
}

/// The dashboard's items drawn now: all of them while arranging, else those with something
/// behind them (a plugin that's off has no card).
fn shown<'a>(m: &'a Model, edit: bool) -> Vec<(usize, &'a DashItem)> {
    m.s.overview_items
        .iter()
        .enumerate()
        .filter(|(_, i)| match &i.kind {
            DashKind::Plugin(id) => edit || plugin(m, id).is_some_and(|p| !p.hidden),
            _ => true,
        })
        .collect()
}

fn layout(m: &Model, edit: bool, width: f32) -> (Vec<(usize, DashItem)>, Vec<Rect>, f32) {
    let list: Vec<(usize, DashItem)> = shown(m, edit).into_iter().map(|(i, it)| (i, it.clone())).collect();
    let sizes: Vec<(f32, bool)> = list.iter().map(|(_, it)| (card_height(it, if it.wide { width } else { (width - GAP) / 2.0 }, m), it.wide)).collect();
    let (rects, h) = place(&sizes, width);
    (list, rects, h)
}

/// What can still be added to the dashboard: built-ins and the plugins that are on.
fn addable(m: &Model) -> Vec<DashKind> {
    let have = |k: &DashKind| m.s.overview_items.iter().any(|i| &i.kind == k);
    let plugins = m.extra.plugins.iter().filter(|(_, i)| !i.hidden).map(|(id, _)| DashKind::Plugin(id.clone()));
    DashKind::BUILT_IN.into_iter().chain(plugins).filter(|k| !have(k)).collect()
}

fn footer_height(m: &Model, ctx: &egui::Context, width: f32) -> f32 {
    let widths: Vec<f32> = addable(m).iter().map(|k| chip_width(ctx, &title(k))).collect();
    if widths.is_empty() {
        return SHADOW;
    }
    let mut lines = 1.0;
    let mut x = 0.0;
    for w in widths {
        if x > 0.0 && x + w > width {
            (x, lines) = (0.0, lines + 1.0);
        }
        x += w + 6.0;
    }
    10.0 + 20.0 + lines * 34.0
}

fn chip_width(ctx: &egui::Context, text: &str) -> f32 {
    ctx.fonts_mut(|f| f.layout_no_wrap(text.to_string(), ui_font(12.5), Color32::WHITE).size().x) + 34.0
}

fn content_height(m: &Model, kit: &mut Kit, ctx: &egui::Context, tab: Tab, month: i32, day: Option<NaiveDate>, edit: bool) -> f32 {
    let width = WIDTH - 2.0 * PAD;
    match tab {
        None => {
            let (list, _, h) = layout(m, edit, width);
            if edit {
                h + footer_height(m, ctx, width)
            } else if list.is_empty() {
                60.0
            } else {
                h + SHADOW
            }
        }
        Some(OverviewTab::Media) if m.status.media.is_some() => crate::media_pop::height(m) - 2.0 * crate::media_pop::PAD + 16.0,
        Some(OverviewTab::Media) => 96.0,
        Some(OverviewTab::Calendar) => {
            let right = match day {
                Some(d) if crate::ui::has_calendar(m) => crate::ui::day_list_height(m, d),
                _ => crate::board::upcoming_height(m).min(EVENTS_MOST + 60.0),
            };
            crate::ui::grid_height(month).max(right) + 4.0
        }
        Some(OverviewTab::Quick) => crate::quick::height(m, ctx) - 2.0 * crate::quick::PAD,
        Some(OverviewTab::Weather) => crate::weather_ui::popup_height(m) - 28.0,
        Some(OverviewTab::Wallpaper) => crate::wall_pop::height(kit, WIDTH - 2.0 * PAD),
    }
}

/// The popup's height, before the screen's room cuts it.
pub fn height(m: &Model, kit: &mut Kit, ctx: &egui::Context, tab: Tab, month: i32, day: Option<NaiveDate>, edit: bool) -> f32 {
    2.0 * PAD + TABS + HEAD_GAP + content_height(m, kit, ctx, tab, month, day, edit)
}

/// The tabs shown: the dashboard, then the ones turned on.
fn tabs(s: &Settings) -> Vec<Tab> {
    std::iter::once(None).chain(s.overview_tabs.iter().filter(|t| t.1).map(|t| Some(t.0))).collect()
}

/// A pill: lit when `on`, as a selected item is in the apps (a sticker with a shadow in Retro).
fn pill(ui: &mut egui::Ui, r: Rect, text: &str, on: bool, id: egui::Id) -> egui::Response {
    let v = ui.visuals().clone();
    let resp = ui.interact(r, id, Sense::click()).role(Role::Button, text).selected(on);
    if on {
        let (fill, stroke) = selected_tile(&v, v.panel_fill);
        if rivet_look::theme::retro() {
            ui.painter().rect_filled(r.translate(Vec2::splat(2.0)), r_md(), rivet_look::theme::retro_ink(&v));
        }
        ui.painter().rect_filled(r, r_md(), fill);
        ui.painter().rect_stroke(r, r_md(), stroke, egui::StrokeKind::Inside);
    } else if resp.hovered() {
        ui.painter().rect_filled(r, r_md(), mix(v.panel_fill, v.text_color(), 0.09));
    }
    let col = if on { rivet_look::theme::selected_text(&v, v.strong_text_color()) } else { v.text_color() };
    let g = crate::ui::wrapped(ui.painter(), text, ui_font(12.5), col, r.width() - 6.0, 2);
    if g.rows.len() == 1 {
        let g = one_line(ui.painter(), text, ui_font(12.5), col, r.width() - 8.0);
        ui.painter().galley(r.center() - g.size() / 2.0, g, col);
    } else {
        // Each row centered in the pill.
        let top = r.center().y - g.size().y / 2.0;
        for row in &g.rows {
            let words: String = row.glyphs.iter().map(|c| c.chr).collect();
            ui.painter().text(Pos2::new(r.center().x, top + row.rect().center().y), egui::Align2::CENTER_CENTER, words.trim(), ui_font(12.5), col);
        }
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// The most a tab may be wide for all of them to fit in `room`: the narrow ones keep their
/// width and the wide ones share what's left.
fn widest_that_fits(wants: &[f32], room: f32) -> f32 {
    let mut sorted = wants.to_vec();
    sorted.sort_by(f32::total_cmp);
    let mut left = room;
    for (i, w) in sorted.iter().enumerate() {
        let share = left / (sorted.len() - i) as f32;
        if *w > share {
            return share;
        }
        left -= w;
    }
    f32::INFINITY
}

fn tab_bar(ui: &mut egui::Ui, tab: &mut Tab, edit: &mut bool, m: &Model) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), TABS), Sense::hover());
    let list = tabs(m.s);
    let arrange = if tab.is_none() { if *edit { t!("overview-done") } else { t!("overview-customize") } } else { "" };
    let end = if arrange.is_empty() { 0.0 } else { chip_width(ui.ctx(), arrange) - 8.0 };
    // Each as wide as its name; when they don't all fit, the widest give way first.
    let names: Vec<&str> = list.iter().map(|t| t.map_or(t!("overview-home"), OverviewTab::label)).collect();
    let wants: Vec<f32> = names.iter().map(|n| chip_width(ui.ctx(), n) - 10.0).collect();
    let gaps = 4.0 * list.len().saturating_sub(1) as f32;
    let room = r.width() - end - 8.0 - gaps;
    // First all of them narrowed alike, while each still holds its name on one row; past that,
    // the widest give way and their names take two rows, the pills growing into the bar's margin.
    let fit = (room / wants.iter().sum::<f32>()).min(1.0);
    let held = wants.iter().all(|w| w * fit - 8.0 >= w - 24.0);
    let widths: Vec<f32> = if held { wants.iter().map(|w| w * fit).collect() } else { wants.iter().map(|w| w.min(widest_that_fits(&wants, room))).collect() };
    let (top, tall) = if held { (r.top() + 2.0, TABS - 6.0) } else { (r.top(), TABS - 2.0) };
    let mut x = r.left();
    for (k, t) in list.iter().enumerate() {
        let br = Rect::from_min_size(Pos2::new(x, top), Vec2::new(widths[k], tall));
        x = br.right() + 4.0;
        if pill(ui, br, names[k], *tab == *t, egui::Id::unique(("overview-tab", k))).clicked() {
            *tab = *t;
            *edit = false;
        }
    }
    if !arrange.is_empty() {
        let br = Rect::from_min_size(Pos2::new(r.right() - end, top), Vec2::new(end, tall));
        if pill(ui, br, arrange, *edit, egui::Id::unique("overview-arrange")).clicked() {
            *edit = !*edit;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn popup(ui: &mut egui::Ui, tab: &mut Tab, month: &mut i32, day: &mut Option<NaiveDate>, drag: &mut Option<(u8, u32)>, edit: &mut bool, m: &mut Model, kit: &mut Kit) {
    ui.spacing_mut().item_spacing.y = 0.0;
    // A tab turned off while it was in view.
    if tab.is_some_and(|t| !m.s.overview_tabs.iter().any(|x| x.0 == t && x.1)) {
        *tab = None;
    }
    tab_bar(ui, tab, edit, m);
    ui.add_space(HEAD_GAP);
    let v = ui.visuals().clone();
    let accent = kit.accent(m.s);
    match *tab {
        None => {
            egui::ScrollArea::vertical().id_salt("overview-dashboard").auto_shrink([false, false]).show(ui, |ui| dashboard(ui, tab, *edit, m, kit));
        }
        Some(OverviewTab::Media) => {
            let r = ui.available_rect_before_wrap().shrink2(Vec2::new(4.0, 8.0));
            let mut c = ui.new_child(egui::UiBuilder::new().max_rect(r).layout(egui::Layout::top_down(egui::Align::Min)));
            crate::media_pop::popup(&mut c, m, kit);
        }
        Some(OverviewTab::Calendar) => {
            let all = ui.available_rect_before_wrap();
            let left = Rect::from_min_size(all.min, Vec2::new(280.0, all.height()));
            let mut c = ui.new_child(egui::UiBuilder::new().max_rect(left).layout(egui::Layout::top_down(egui::Align::Min)));
            let events = crate::ui::calendar_grid(&mut c, month, day, accent, m);
            let right = Rect::from_min_max(Pos2::new(left.right() + 18.0, all.top()), all.max);
            ui.painter().vline(left.right() + 8.0, all.y_range(), Stroke::new(1.0, mix(v.panel_fill, v.text_color(), 0.08)));
            let mut c = ui.new_child(egui::UiBuilder::new().max_rect(right).layout(egui::Layout::top_down(egui::Align::Min)));
            c.set_clip_rect(right.intersect(ui.clip_rect()));
            match *day {
                Some(d) if events => crate::ui::day_list(&mut c, d, accent, m),
                _ => crate::board::upcoming(&mut c, m, accent),
            }
        }
        Some(OverviewTab::Quick) => {
            egui::ScrollArea::vertical().id_salt("overview-quick").auto_shrink([false, false]).show(ui, |ui| crate::quick::quick_settings(ui, drag, m, kit));
        }
        Some(OverviewTab::Weather) => {
            egui::ScrollArea::vertical().id_salt("overview-weather").auto_shrink([false, false]).show(ui, |ui| crate::weather_ui::popup(ui, m, kit));
        }
        Some(OverviewTab::Wallpaper) => crate::wall_pop::popup(ui, m, kit),
    }
}

/// The card's surface: the HUD's, with its hard shadow in Retro.
fn backing(p: &egui::Painter, r: Rect, v: &egui::Visuals) {
    if rivet_look::theme::retro() {
        crate::ui::hard_shadow(p, r, r_lg().into(), rivet_look::theme::retro_ink(v));
    }
    card(p, r, v, 1.0, r_lg());
    if !rivet_look::theme::retro() {
        p.rect_filled(r, r_lg(), mix(v.panel_fill, v.text_color(), 0.035));
    }
}

fn heading(p: &egui::Painter, r: Rect, text: &str, v: &egui::Visuals) {
    p.text(Pos2::new(r.left() + CARD_PAD + 2.0, r.top() + CARD_PAD + 6.0), Align2::LEFT_CENTER, text, ui_font(12.5), v.weak_text_color());
}

fn contents(ui: &mut egui::Ui, r: Rect, kind: &DashKind, tab: &mut Tab, m: &mut Model, kit: &mut Kit) {
    let v = ui.visuals().clone();
    let accent = kit.accent(m.s);
    let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
    let note = |p: &egui::Painter, text: &str| {
        let g = crate::ui::wrapped(p, text, ui_font(12.5), v.weak_text_color(), r.width() - 2.0 * CARD_PAD, 2);
        p.galley(Pos2::new(r.left() + CARD_PAD, r.center().y - g.size().y / 2.0), g, v.weak_text_color());
    };
    match kind {
        DashKind::Clock => {
            let resp = ui.interact(r, egui::Id::unique("overview-clock"), Sense::click()).role(Role::Button, t!("config-calendar"));
            let now = Local::now();
            let big = p.layout_no_wrap(now.format("%H:%M").to_string(), ui_font(48.0), v.strong_text_color()); // check-app: allow (as the HUD's clock, 24-hour in every language)
            let date = one_line(&p, &crate::ui::weekday_month_day(&now), ui_font(14.0), v.weak_text_color(), r.width() - 2.0 * CARD_PAD);
            let h = big.size().y + date.size().y;
            p.galley(Pos2::new(r.left() + CARD_PAD, r.center().y - h / 2.0), big.clone(), v.strong_text_color());
            p.galley(Pos2::new(r.left() + CARD_PAD + 2.0, r.center().y - h / 2.0 + big.size().y), date, v.weak_text_color());
            if m.s.overview_tabs.contains(&(OverviewTab::Calendar, true)) && resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                *tab = Some(OverviewTab::Calendar);
            }
        }
        DashKind::Events => {
            let mut c = crate::board::inside(ui, r, CARD_PAD);
            crate::board::upcoming(&mut c, m, accent);
        }
        DashKind::Media => match m.status.media.clone() {
            Some(md) => {
                let mut c = crate::board::inside(ui, r, 8.0);
                let playing = kit.tone(m.s, crate::style::Slot::Dot);
                crate::quick::media_row(&mut c, &md, playing, m.acts);
            }
            None => note(&p, t!("board-nothing-is-playing")),
        },
        DashKind::Weather => match m.extra.weather.message() {
            Some(text) => {
                let line = r.shrink(6.0);
                if m.extra.weather.state == crate::weather::State::NoPlace {
                    if crate::board::hint(ui, line, t!("board-choose-a-place-in-settings"), "overview-weather") {
                        m.acts.extend([Act::Close, Act::SettingsPage("System User")]);
                    }
                } else {
                    note(&p, text);
                }
            }
            None => crate::weather_ui::card(&p, r, &m.extra.weather, m.s.weather_units, crate::weather_ui::Tones::of(&v, accent)),
        },
        DashKind::Toggles => {
            heading(&p, r, t!("quick-toggles"), &v);
            let mut c = crate::board::inside(ui, Rect::from_min_max(r.min + Vec2::new(0.0, 22.0), r.max), CARD_PAD);
            c.spacing_mut().item_spacing.y = 0.0;
            let tone = kit.tone(m.s, crate::style::Slot::Toggle);
            let cols = toggle_columns(r.width());
            crate::quick::toggle_grid(&mut c, m, cols, tone, accent);
        }
        DashKind::System => crate::board::system(&p, r, m, kit, &v, true),
        DashKind::Plugin(id) => plugin_card(ui, r, id, m, kit),
    }
}

/// A plugin's card: its icon, name and text (a click is the item's click), then the first rows
/// of its menu (a click is the row's).
fn plugin_card(ui: &mut egui::Ui, r: Rect, id: &str, m: &mut Model, kit: &mut Kit) {
    let v = ui.visuals().clone();
    let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
    let Some(it) = plugin(m, id).cloned() else {
        heading(&p, r, &crate::panels::label(&format!("plugin:{id}")), &v);
        p.text(Pos2::new(r.left() + CARD_PAD + 2.0, r.top() + CARD_PAD + 24.0), Align2::LEFT_CENTER, t!("overview-turned-off-in-plugins"), ui_font(12.0), v.weak_text_color());
        return;
    };
    let head = Rect::from_min_size(r.min + Vec2::new(CARD_PAD - 4.0, CARD_PAD - 4.0), Vec2::new(r.width() - 2.0 * CARD_PAD + 8.0, PLUGIN_HEAD));
    let resp = ui.interact(head, egui::Id::unique(("overview-plugin", id)), Sense::click()).role(Role::Button, it.name.as_str());
    if resp.hovered() {
        hover_fill(&p, head, &v);
    }
    let mut x = head.left() + 6.0;
    if let Some(t) = (!it.icon.is_empty()).then(|| kit.named_icon(ui.ctx(), &it.icon, 16.0)).flatten() {
        p.image(t.id(), Rect::from_center_size(Pos2::new(x + 8.0, head.center().y), Vec2::splat(16.0)), Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        x += 24.0;
    }
    let text = one_line(&p, &it.text, ui_font(12.5), v.text_color(), head.width() / 2.0);
    let name = one_line(&p, &it.name, ui_font(13.0), v.strong_text_color(), head.right() - x - text.size().x - 14.0);
    p.galley(Pos2::new(x, head.center().y - name.size().y / 2.0), name, v.strong_text_color());
    p.galley(Pos2::new(head.right() - 6.0 - text.size().x, head.center().y - text.size().y / 2.0), text, v.text_color());
    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        m.acts.push(Act::Plugin(id.to_string(), crate::plugins::Event::new("click", &[("button", "left")])));
    }
    let mut y = head.bottom();
    for (k, row) in rows(&it).enumerate() {
        let line = Rect::from_min_size(Pos2::new(head.left(), y), Vec2::new(head.width(), PLUGIN_ROW));
        y = line.bottom();
        if row.heading {
            p.text(Pos2::new(line.left() + 6.0, line.center().y), Align2::LEFT_CENTER, &row.label, ui_font(11.5), v.weak_text_color());
            continue;
        }
        let acts = !row.id.is_empty() || !row.rows.is_empty();
        let resp = ui.interact(line, egui::Id::unique(("overview-row", id, k)), if acts { Sense::click() } else { Sense::hover() });
        let resp = if acts { resp.role(Role::Button, row.label.as_str()) } else { resp };
        if acts && resp.hovered() {
            hover_fill(&p, line, &v);
        }
        let sub = one_line(&p, &row.sub, ui_font(11.5), v.weak_text_color(), line.width() * 0.45);
        let col = if row.quiet { v.weak_text_color() } else { v.text_color() };
        let g = one_line(&p, &row.label, ui_font(12.5), col, line.width() - sub.size().x - 24.0);
        p.galley(Pos2::new(line.left() + 6.0, line.center().y - g.size().y / 2.0), g, col);
        p.galley(Pos2::new(line.right() - 6.0 - sub.size().x, line.center().y - sub.size().y / 2.0), sub, v.weak_text_color());
        if acts && resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            if row.rows.is_empty() {
                m.acts.push(Act::Plugin(id.to_string(), crate::plugins::Event::new("menu", &[("id", &row.id)])));
                m.acts.push(Act::Close);
            } else {
                // Rows of its own: in the item's menu.
                m.acts.push(Act::Open(crate::ui::Popup::at(crate::ui::PopupKind::Plugin { id: id.to_string() }, f32::NAN, m.output)));
            }
        }
    }
}

/// A small square button on a card being arranged.
fn tool(ui: &mut egui::Ui, at: Pos2, id: egui::Id, tip: &str, draw: &dyn Fn(&egui::Painter, Pos2, Color32)) -> bool {
    let v = ui.visuals().clone();
    let r = Rect::from_center_size(at, Vec2::splat(26.0));
    let resp = ui.interact(r, id, Sense::click()).role(Role::Button, tip);
    ui.painter().rect_filled(r, r_md(), mix(v.panel_fill, v.text_color(), if resp.hovered() { 0.2 } else { 0.1 }));
    draw(ui.painter(), r.center(), v.strong_text_color());
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip).clicked()
}

fn arrow(p: &egui::Painter, c: Pos2, col: Color32, right: bool) {
    let k = if right { 1.0 } else { -1.0 };
    p.add(egui::Shape::line(vec![c + Vec2::new(-2.0 * k, -4.5), c + Vec2::new(2.5 * k, 0.0), c + Vec2::new(-2.0 * k, 4.5)], Stroke::new(1.6, col)));
}

/// One long card (make it wide) or two side by side (make it narrow).
fn width_symbol(p: &egui::Painter, c: Pos2, col: Color32, wide: bool) {
    let halves: &[(f32, f32)] = if wide { &[(-7.0, 7.0)] } else { &[(-7.0, -1.0), (1.0, 7.0)] };
    for &(from, to) in halves {
        p.rect_filled(Rect::from_min_max(c + Vec2::new(from, -4.0), c + Vec2::new(to, 4.0)), 1.5, col);
    }
}

fn dashboard(ui: &mut egui::Ui, tab: &mut Tab, edit: bool, m: &mut Model, kit: &mut Kit) {
    let v = ui.visuals().clone();
    let width = ui.available_width();
    let (list, rects, h) = layout(m, edit, width);
    let extra = if edit { footer_height(m, ui.ctx(), width) } else { 0.0 };
    let (all, _) = ui.allocate_exact_size(Vec2::new(width, (h + extra.max(SHADOW)).max(48.0)), Sense::hover());
    let rects: Vec<Rect> = rects.into_iter().map(|r| r.translate(all.min.to_vec2())).collect();
    if list.is_empty() && !edit {
        let g = crate::ui::wrapped(ui.painter(), t!("overview-nothing-here-yet"), ui_font(13.0), v.weak_text_color(), width - 20.0, 2);
        ui.painter().galley(Pos2::new(all.center().x - g.size().x / 2.0, all.top() + 16.0), g, v.weak_text_color());
        return;
    }
    let pointer = ui.input(|i| i.pointer.latest_pos());
    let held: Option<usize> = ui.ctx().data(|d| d.get_temp(egui::Id::unique("overview-held")));
    let mut change: Option<Vec<DashItem>> = None;
    for (k, ((i, item), r)) in list.iter().zip(&rects).enumerate() {
        let (i, r) = (*i, *r);
        backing(ui.painter(), r, &v);
        if !edit {
            contents(ui, r, &item.kind, tab, m, kit);
            continue;
        }
        // Its contents as a picture, not to be clicked, under a layer that takes the pointer.
        let mut c = ui.new_child(egui::UiBuilder::new().max_rect(all).id_salt(("overview-preview", k)));
        c.disable();
        contents(&mut c, r, &item.kind, tab, m, kit);
        ui.painter().rect_filled(r, r_lg(), v.panel_fill.gamma_multiply(0.86));
        let resp = ui.interact(r, egui::Id::unique(("overview-card", k)), Sense::click_and_drag()).role(Role::Button, title(&item.kind));
        if resp.drag_started() {
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::unique("overview-held"), i));
        }
        let target = held.is_some_and(|h| h != i) && pointer.is_some_and(|p| r.contains(p));
        let accent = kit.accent(m.s);
        let line = if target || held == Some(i) || resp.hovered() { Stroke::new(2.0, accent) } else { Stroke::new(1.0, mix(v.panel_fill, v.text_color(), 0.25)) };
        ui.painter().rect_stroke(r, r_lg(), line, egui::StrokeKind::Inside);
        if target
            && let Some(from) = held
            && ui.input(|i| i.pointer.any_released())
        {
            change = Some(moved(&m.s.overview_items, from, i));
        }
        resp.on_hover_cursor(egui::CursorIcon::Grab);
        let name = one_line(ui.painter(), &title(&item.kind), ui_font(13.5), v.strong_text_color(), r.width() - 24.0);
        // In the middle of what's left under the buttons.
        let label = Rect::from_center_size(Pos2::new(r.center().x, r.center().y + 12.0), name.size());
        ui.painter().rect_filled(label.expand2(Vec2::new(10.0, 4.0)), r_lg(), v.panel_fill);
        ui.painter().galley(label.min, name, v.strong_text_color());
        let at = |n: f32| Pos2::new(r.right() - 21.0 - n * 29.0, r.top() + 20.0);
        if tool(ui, at(0.0), egui::Id::unique(("overview-remove", k)), t!("overview-remove"), &|p, c, col| glyph::x(p, c, 4.0, col)) {
            let mut items = m.s.overview_items.clone();
            items.remove(i);
            change = Some(items);
        }
        let tip = if item.wide { t!("overview-make-narrow") } else { t!("overview-make-wide") };
        if tool(ui, at(1.0), egui::Id::unique(("overview-width", k)), tip, &|p, c, col| width_symbol(p, c, col, !item.wide)) {
            let mut items = m.s.overview_items.clone();
            items[i].wide = !items[i].wide;
            change = Some(items);
        }
        if k + 1 < list.len() && tool(ui, at(2.0), egui::Id::unique(("overview-later", k)), t!("overview-move-later"), &|p, c, col| arrow(p, c, col, true)) {
            change = Some(moved(&m.s.overview_items, i, list[k + 1].0));
        }
        if k > 0 && tool(ui, at(3.0), egui::Id::unique(("overview-earlier", k)), t!("overview-move-earlier"), &|p, c, col| arrow(p, c, col, false)) {
            change = Some(moved(&m.s.overview_items, i, list[k - 1].0));
        }
    }
    if held.is_some() && ui.input(|i| !i.pointer.primary_down()) {
        ui.ctx().data_mut(|d| d.remove::<usize>(egui::Id::unique("overview-held")));
    }
    if edit && !addable(m).is_empty() {
        let top = all.top() + h + 10.0;
        ui.painter().text(Pos2::new(all.left() + 2.0, top + 8.0), Align2::LEFT_CENTER, t!("overview-add"), ui_font(12.5), v.weak_text_color());
        let (mut x, mut y) = (all.left(), top + 20.0);
        for (k, kind) in addable(m).into_iter().enumerate() {
            let name = title(&kind);
            let w = chip_width(ui.ctx(), &name);
            if x > all.left() && x + w > all.right() {
                (x, y) = (all.left(), y + 34.0);
            }
            let r = Rect::from_min_size(Pos2::new(x, y + 2.0), Vec2::new(w, 28.0));
            x = r.right() + 6.0;
            if pill(ui, r, &format!("+ {name}"), false, egui::Id::unique(("overview-add", k))).clicked() {
                let mut items = m.s.overview_items.clone();
                items.push(DashItem { wide: matches!(kind, DashKind::Toggles), kind });
                change = Some(items);
            }
            ui.painter().rect_stroke(r, r_md(), Stroke::new(1.0, mix(v.panel_fill, v.text_color(), 0.2)), egui::StrokeKind::Inside);
        }
    }
    if let Some(items) = change {
        m.acts.push(Act::OverviewItems(items));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_fill_the_shorter_column_and_wide_ones_go_under_both() {
        let (r, h) = place(&[(100.0, false), (40.0, false), (40.0, false), (30.0, true)], 210.0);
        assert_eq!(r.iter().map(|r| (r.left(), r.top(), r.width())).collect::<Vec<_>>(), [(0.0, 0.0, 100.0), (110.0, 0.0, 100.0), (110.0, 50.0, 100.0), (0.0, 110.0, 210.0)]);
        assert_eq!(h, 140.0);
        assert_eq!(place(&[], 200.0).1, 0.0);
    }

    #[test]
    fn items_move_to_another_place() {
        let items = crate::config::default_dash();
        let v = moved(&items, 0, 2);
        assert_eq!(v[2], items[0]);
        assert_eq!(v.len(), items.len());
        assert_eq!(moved(&items, 0, 99), items);
    }
}
