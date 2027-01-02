//! Preferences, laid out the same in every app and like Rivet Shell's Settings: a sidebar of
//! pages the window's full height, with a search field at its top when there are many, and the
//! page beside it under its title and a line on what it's for. The app keeps which page is open
//! and draws each page; this draws the rest.

use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Sense, Stroke, Vec2};

use crate::a11y::{Access, Role};
use crate::fonts::ui_font;
use crate::palette::mix;
use crate::search::{SearchBox, SearchKey};
use crate::theme::{paint_selected, paint_tex, r_md, r_xs};
use crate::windows::{self, WinState};
use rivet_i18n::t;

/// One page in the sidebar.
pub struct Tab<'a> {
    pub label: &'a str,
    pub icon: Option<&'a egui::TextureHandle>,
    /// The symbol drawn when there's no `icon` (the icon theme has none): the Keyboard and
    /// About pages have their own.
    pub glyph: Option<crate::glyphs::Glyph>,
    /// Set apart from the pages above it by a gap, as About is.
    pub apart: bool,
    /// A small heading over this page, starting a group of pages.
    pub group: Option<&'a str>,
    /// What the page is for, on one line under its title.
    pub about: &'a str,
    /// More words the search finds the page by.
    pub keywords: &'a str,
    /// In Modern, the symbol is white on a small rounded tile of this color; in Glass, it sits
    /// in a see-through bubble. Retro and Aged Beige draw it as before.
    pub tile: Option<Color32>,
}

impl<'a> Tab<'a> {
    pub fn new(label: &'a str, icon: Option<&'a egui::TextureHandle>) -> Self {
        let glyph = match label {
            "Keyboard" => Some(crate::glyphs::Glyph::Keyboard),
            "About" => Some(crate::glyphs::Glyph::Info),
            _ if label == t!("prefs-page-keyboard") => Some(crate::glyphs::Glyph::Keyboard),
            _ if label == t!("prefs-page-about") => Some(crate::glyphs::Glyph::Info),
            _ => None,
        };
        Tab { label, icon, glyph, apart: false, group: None, about: "", keywords: "", tile: None }
    }

    /// The symbol drawn when there's no icon.
    pub fn glyph(self, glyph: crate::glyphs::Glyph) -> Self {
        Tab { glyph: Some(glyph), ..self }
    }

    pub fn about(self, about: &'a str) -> Self {
        Tab { about, ..self }
    }

    pub fn apart(self, apart: bool) -> Self {
        Tab { apart, ..self }
    }

    pub fn group(self, name: &'a str) -> Self {
        Tab { group: Some(name), ..self }
    }

    pub fn tile(self, color: Color32) -> Self {
        Tab { tile: Some(color), ..self }
    }

    pub fn keywords(self, keywords: &'a str) -> Self {
        Tab { keywords, ..self }
    }

    fn matches(&self, query: &str) -> bool {
        let hay = format!("{} {} {} {}", self.label, self.about, self.keywords, self.group.unwrap_or("")).to_lowercase();
        query.split_whitespace().all(|w| hay.contains(w))
    }
}

pub struct Shown {
    /// False once it's closed, by its button or Esc.
    pub open: bool,
    /// The page picked in the sidebar this frame.
    pub picked: Option<usize>,
    /// Where the window is on screen.
    pub rect: Option<Rect>,
}

/// From this many pages, the sidebar has a search field.
pub const SEARCH_FROM: usize = 7;
const SIDEBAR_W: f32 = crate::sidebar::NAV_WIDTH;
/// The widest the sidebar grows for a long page name (German's, say).
const SIDEBAR_W_MAX: f32 = 300.0;
/// The narrowest the page beside the sidebar is, its margins counted.
const PAGE_W: f32 = 408.0;

/// Draws Preferences as an in-app window on the page at `current`, with the page's title and
/// what it's for over it when `heading` is set (About draws its own).
pub fn show(ctx: &egui::Context, win: &mut WinState, tabs: &[Tab], current: usize, heading: bool, page: impl FnOnce(&mut egui::Ui)) -> Shown {
    let chrome = windows::Chrome { title: t!("prefs-title").into(), icon: None, close: None, flush: true };
    let typing = ctx.memory(|m| m.focused().is_some());
    let id = window_id(win);
    // Opening takes the keyboard from what's under the window (an editor or a terminal keeps
    // Esc for itself), and closing hands it back.
    let under = id.with(("under", ctx.viewport_id()));
    if crate::dialog::opening(ctx, under) {
        let had = ctx.memory(|m| m.focused());
        if let Some(had) = had {
            ctx.memory_mut(|m| m.surrender_focus(had));
        }
        ctx.data_mut(|d| d.insert_temp(under, had));
    }
    let mut picked = None;
    let shown = windows::show_bare(ctx, win, &chrome, ctx.content_rect().shrink(6.0), Vec2::new(600.0, 400.0), |ui| {
        let r = ui.visuals().window_corner_radius;
        picked = layout(ui, id, tabs, current, heading, CornerRadius { nw: r.nw, sw: r.sw, ..Default::default() }, page);
    });
    let esc = !typing && ctx.input(|i| i.key_pressed(egui::Key::Escape)) && ctx.memory(|m| m.focused().is_none());
    let open = shown.open && !esc;
    if !open {
        give_back(ctx, win);
    }
    Shown { open, picked, rect: shown.rect }
}

/// Give the keyboard back to what had it before the window opened, for an app that closes
/// Preferences itself (its Preferences key pressed again).
pub fn give_back(ctx: &egui::Context, win: &WinState) {
    let under = window_id(win).with(("under", ctx.viewport_id()));
    if let Some(had) = ctx.data_mut(|d| d.remove_temp::<Option<egui::Id>>(under)).flatten() {
        ctx.memory_mut(|m| {
            if m.focused().is_none() {
                m.request_focus(had);
            }
        });
    }
}

fn window_id(win: &WinState) -> egui::Id {
    egui::Id::unique(("preferences", win.id))
}

/// Types `query` into the sidebar's search, for checks that show it.
pub fn set_search(ctx: &egui::Context, win: &WinState, query: &str) {
    ctx.data_mut(|d| d.insert_temp(window_id(win).with("search"), query.to_string()));
}

/// What an app whose sidebar does more than pick pages adds to [`layout_with`]: Shell's
/// Settings, with its way back to the overview and a search that finds single settings.
#[derive(Default)]
pub struct Side<'a> {
    /// A row over the pages, picked as `tabs.len()`.
    pub top: Option<Tab<'a>>,
    /// What's typed in the search, when the app keeps it; else it's kept here.
    pub query: Option<&'a mut String>,
    /// The search box's hint, "Search preferences" when none is given.
    pub hint: Option<&'a str>,
    /// The search box's id (`SearchBox::new`'s), so a box elsewhere with the same one hands
    /// the keyboard over.
    pub search_id: Option<&'a str>,
    /// Draws what the search finds in place of the pages it matches, given what's typed, the
    /// key the box handed on and whether what's typed changed.
    #[allow(clippy::type_complexity)]
    pub results: Option<&'a mut dyn FnMut(&mut egui::Ui, &str, Option<SearchKey>, bool)>,
    /// The page scrolled this far down, for checks.
    pub scroll: Option<f32>,
    /// Drawn at the top right of the page's title, its width kept clear of the title: a
    /// control for the whole window, such as Shell Settings' Simple and Advanced switch.
    #[allow(clippy::type_complexity)]
    pub corner: Option<(f32, &'a mut dyn FnMut(&mut egui::Ui))>,
    /// The open page's sections, nested under its row.
    pub sections: Option<Sections<'a>>,
}

/// A page's sections in the sidebar, under the page's own row: `names` in the page's order,
/// `on` the one in view, and `picked` set to the one clicked. Shown from two sections.
pub struct Sections<'a> {
    pub names: &'a [String],
    pub on: Option<usize>,
    pub picked: &'a mut Option<usize>,
}

/// The sidebar and the page, filling `ui`: what [`show`] draws inside its window, for an app
/// whose settings are a view of its own window rather than a window. `corner` rounds the
/// sidebar's outer corners. Returns the page picked this frame.
pub fn layout(ui: &mut egui::Ui, id: egui::Id, tabs: &[Tab], current: usize, heading: bool, corner: CornerRadius, page: impl FnOnce(&mut egui::Ui)) -> Option<usize> {
    layout_with(ui, id, tabs, current, heading, corner, Side::default(), page)
}

/// [`layout`], with what `side` adds to the sidebar.
#[allow(clippy::too_many_arguments)]
pub fn layout_with(ui: &mut egui::Ui, id: egui::Id, tabs: &[Tab], current: usize, heading: bool, corner: CornerRadius, mut side: Side, page: impl FnOnce(&mut egui::Ui)) -> Option<usize> {
    let v = ui.visuals().clone();
    let full_h = ui.available_height();
    let fill = windows::sidebar_fill(&v);
    let scroll = side.scroll;
    let top_right = side.corner.take();
    let mut picked = None;
    let widest = tabs.iter().map(|t| ui.painter().layout_no_wrap(t.label.to_string(), ui_font(13.5), Color32::WHITE).size().x + 54.0).fold(SIDEBAR_W - 24.0, f32::max);
    // The search box's hint is longer than any page's name in some languages: the sidebar
    // widens for it while the page keeps its room, and a narrower window has a shorter hint.
    let searched = tabs.len() >= SEARCH_FROM || side.search_id.is_some();
    let hint = if searched { crate::search::width_for(ui, side.hint.unwrap_or(t!("prefs-search"))) } else { 0.0 };
    let spare = (ui.available_width() - PAGE_W - 24.0).max(0.0);
    let side_w = widest.max(hint.min(spare)).min(SIDEBAR_W_MAX - 24.0);
    if hint > side_w {
        side.hint = Some(t!("prefs-search-short"));
    }
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        egui::Frame::NONE.fill(fill).corner_radius(corner).inner_margin(egui::Margin { left: 12, right: 12, top: 14, bottom: 8 }).show(ui, |ui| {
            ui.set_width(side_w);
            ui.set_min_height(full_h - 22.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                picked = sidebar(ui, id, tabs, current, fill, side);
            });
        });
        ui.vertical(|ui| {
            // The title stays put and the page scrolls under it, clear of the close button.
            if heading && let Some(tab) = tabs.get(current) {
                egui::Frame::NONE.inner_margin(egui::Margin { left: 26, right: 52, top: 18, bottom: 0 }).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let Some((w, draw)) = top_right else {
                        title(ui, tab, current);
                        return;
                    };
                    // Retro's title is a sticker the width of the page, with the control on it;
                    // Modern's words stop short of the control.
                    let retro = crate::theme::retro();
                    let (left, right) = (ui.max_rect().left(), ui.max_rect().right());
                    // A title too narrow for its words and the control: the control gets a row
                    // of its own above it.
                    let words = if retro { retro_title_width(ui, tab) } else { ui.painter().layout_no_wrap(tab.label.to_string(), ui_font(21.0), Color32::WHITE).size().x + 16.0 };
                    if left + words + w + 24.0 > right {
                        let (row, _) = ui.allocate_exact_size(Vec2::new(right - left, 40.0), Sense::hover());
                        let at = Rect::from_min_max(Pos2::new(right - w - 24.0, row.top()), Pos2::new(right - 24.0, row.bottom() - 8.0));
                        ui.scope_builder(egui::UiBuilder::new().max_rect(at).layout(egui::Layout::right_to_left(egui::Align::Center)), |ui| draw(ui));
                        title(ui, tab, current);
                        return;
                    }
                    let top = ui.cursor().top();
                    ui.scope(|ui| {
                        if !retro {
                            ui.set_max_width(right - left - w - 16.0);
                        }
                        title(ui, tab, current);
                    });
                    let bottom = if retro { top + 76.0 } else { ui.min_rect().bottom() };
                    let at = Rect::from_min_max(Pos2::new(right - w - if retro { 24.0 } else { 0.0 }, top), Pos2::new(right - if retro { 24.0 } else { 0.0 }, bottom));
                    ui.scope_builder(egui::UiBuilder::new().max_rect(at).layout(egui::Layout::right_to_left(egui::Align::Center)), |ui| draw(ui));
                });
            }
            let mut area = egui::ScrollArea::vertical().id_salt(id.with(("page", current))).auto_shrink([false, false]);
            if let Some(y) = scroll {
                area = area.vertical_scroll_offset(y);
            }
            area.show(ui, |ui| {
                egui::Frame::NONE.inner_margin(egui::Margin { left: 26, right: 22, top: if heading { 0 } else { 18 }, bottom: 22 }).show(ui, |ui| {
                    ui.set_width(ui.available_width().max(PAGE_W - 48.0));
                    ui.spacing_mut().item_spacing = Vec2::new(10.0, 8.0);
                    ui.spacing_mut().button_padding = Vec2::new(10.0, 4.0);
                    page(ui);
                });
            });
        });
    });
    picked
}

/// A page's place in the sidebar of the layout `id`, for the keyboard to be put on it; the
/// row over the pages (`Side::top`) is at `tabs.len()`.
pub fn row_id(id: egui::Id, index: usize) -> egui::Id {
    id.with(("row", index))
}

/// The pages, in their groups, or those the search finds. Up and Down go from page to page,
/// each opening as it's reached.
fn sidebar(ui: &mut egui::Ui, id: egui::Id, tabs: &[Tab], current: usize, fill: Color32, side: Side) -> Option<usize> {
    let Side { top, query: kept, hint, search_id, mut results, sections, .. } = side;
    let mut picked = None;
    let qid = id.with("search");
    let mut own: String = ui.data(|d| d.get_temp(qid)).unwrap_or_default();
    let keep_here = kept.is_none();
    let query = match kept {
        Some(q) => q,
        None => &mut own,
    };
    let mut key = None;
    let mut changed = false;
    let mut box_id = None;
    if tabs.len() >= SEARCH_FROM || search_id.is_some() {
        let salt = search_id.map(egui::Id::unique).unwrap_or(qid.with("field"));
        box_id = Some(egui::Id::unique(salt));
        let out = SearchBox::new(query, salt, hint.unwrap_or(t!("prefs-search"))).results(true, false).show(ui);
        (key, changed) = (out.key, out.changed);
        ui.add_space(10.0);
    }
    if keep_here {
        ui.data_mut(|d| d.insert_temp(qid, query.clone()));
    }
    let q = query.trim().to_lowercase();
    let mut shown: Vec<usize> = Vec::new();
    let mut sub = None;
    egui::ScrollArea::vertical().id_salt(id.with("pages")).auto_shrink([false, false]).show(ui, |ui| {
        if q.is_empty() {
            if let Some(t) = &top
                && row(ui, t, false, fill, row_id(id, tabs.len()), true)
            {
                picked = Some(tabs.len());
            }
            for (i, tab) in tabs.iter().enumerate() {
                if tab.apart {
                    ui.add_space(14.0);
                }
                if let Some(name) = tab.group {
                    group_label(ui, name);
                }
                if row(ui, tab, i == current, fill, row_id(id, i), false) {
                    picked = Some(i);
                }
                shown.push(i);
                if i == current
                    && let Some(s) = &sections
                    && s.names.len() > 1
                {
                    for (k, name) in s.names.iter().enumerate() {
                        if section_row(ui, name, s.on == Some(k), fill, row_id(id, i).with(("section", k))) {
                            sub = Some(k);
                        }
                    }
                    ui.add_space(4.0);
                }
            }
            return;
        }
        if let Some(draw) = results.as_mut() {
            draw(ui, &q, key, changed);
            return;
        }
        let hits: Vec<usize> = (0..tabs.len()).filter(|i| tabs[*i].matches(&q)).collect();
        if hits.is_empty() {
            ui.add_space(6.0);
            ui.label(egui::RichText::new(t!("prefs-no-pages")).size(12.5 * crate::fonts::scale()).color(ui.visuals().weak_text_color()));
        }
        if key == Some(SearchKey::Enter)
            && let Some(first) = hits.first()
        {
            picked = Some(*first);
        }
        if key == Some(SearchKey::Down)
            && let Some(first) = hits.first()
        {
            ui.memory_mut(|m| m.request_focus(row_id(id, *first)));
        }
        for i in hits {
            if row(ui, &tabs[i], i == current, fill, row_id(id, i), false) {
                picked = Some(i);
            }
            shown.push(i);
        }
    });
    // Up and Down from a page's row: the next page, opened; up from the first, the row over
    // the pages, or the search box.
    let focused = ui.memory(|m| m.focused());
    let at = focused.and_then(|f| shown.iter().position(|i| row_id(id, *i) == f));
    let on_top = top.is_some() && focused == Some(row_id(id, tabs.len()));
    if at.is_some() || on_top {
        let (up, down) = ui.input_mut(|i| (i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp), i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown)));
        let to = match (at, up, down) {
            (None, _, true) => shown.first().copied(),
            (Some(a), _, true) => shown.get(a + 1).copied(),
            (Some(a), true, _) if a > 0 => shown.get(a - 1).copied(),
            _ => None,
        };
        if let Some(t) = to {
            picked = Some(t);
            ui.memory_mut(|m| m.request_focus(row_id(id, t)));
        } else if up && at == Some(0) {
            let back = if top.is_some() { Some(row_id(id, tabs.len())) } else { box_id };
            if let Some(b) = back {
                ui.memory_mut(|m| m.request_focus(b));
            }
        }
    }
    if let (Some(k), Some(s)) = (sub, sections) {
        *s.picked = Some(k);
    }
    picked
}

/// One of the open page's sections, indented under its row on a thin line, the one in view
/// marked along the line in the accent. True when it's clicked.
fn section_row(ui: &mut egui::Ui, name: &str, on: bool, side: Color32, id: egui::Id) -> bool {
    let v = ui.visuals().clone();
    // A long name takes a second row. The text's left edge is 39 in, and 4 are kept on the right.
    let room = ui.available_width() - 43.0;
    let mut job = egui::text::LayoutJob::simple(name.to_string(), ui_font(12.5), Color32::PLACEHOLDER, room);
    job.wrap.max_rows = 2;
    let g = ui.painter().layout_job(job);
    let extra = g.size().y - g.rows.first().map_or(0.0, |r| r.rect().height());
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0 + extra), Sense::hover());
    let resp = ui.interact(r, id, Sense::click()).role(Role::Link, name).selected(on);
    if resp.gained_focus() {
        resp.scroll_to_me(None);
    }
    let x = r.left() + 21.0;
    let retro = crate::theme::retro();
    let line = if retro { crate::theme::retro_frame(&v) } else { mix(side, v.text_color(), 0.16) };
    let p = ui.painter();
    p.line_segment([Pos2::new(x, r.top()), Pos2::new(x, r.bottom())], Stroke::new(if retro { 2.0 } else { 1.0 }, line));
    let body = Rect::from_min_max(Pos2::new(x + 10.0, r.top() + 1.0), Pos2::new(r.right(), r.bottom() - 1.0));
    if resp.hovered() || resp.has_focus() {
        p.rect_filled(body, r_md(), mix(side, v.text_color(), 0.07));
    }
    let fg = if on {
        let mark = v.selection.bg_fill;
        p.rect_filled(Rect::from_center_size(Pos2::new(x, r.center().y), Vec2::new(if retro { 4.0 } else { 3.0 }, 16.0)), 1.5, mark);
        v.strong_text_color()
    } else {
        v.text_color().gamma_multiply(0.8)
    };
    p.galley(Pos2::new(body.left() + 8.0, r.center().y - g.size().y / 2.0), g, fg);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// A small heading over a group of pages, as Shell's Settings has.
fn group_label(ui: &mut egui::Ui, name: &str) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::hover());
    ui.painter().text(Pos2::new(r.left() + 12.0, r.bottom() - 9.0), egui::Align2::LEFT_CENTER, name.to_uppercase(), ui_font(10.5), ui.visuals().weak_text_color().gamma_multiply(0.8));
}

/// One page in the sidebar: its symbol and its name in the text color, as an app's sidebar
/// draws them. True when it's clicked. `quiet`: the symbol in the weak text color, for the row
/// over the pages.
fn row(ui: &mut egui::Ui, tab: &Tab, sel: bool, side: Color32, id: egui::Id, quiet: bool) -> bool {
    let v = ui.visuals().clone();
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::hover());
    let resp = ui.interact(r, id, Sense::click()).role(Role::Tab, tab.label).selected(sel);
    if resp.gained_focus() {
        resp.scroll_to_me(None);
    }
    let fg = if sel {
        paint_selected(ui.painter(), r, r_md(), &v, side, true)
    } else {
        if resp.hovered() {
            ui.painter().rect_filled(r, r_md(), mix(side, v.text_color(), 0.07));
        }
        v.text_color()
    };
    let tint = if quiet && !sel { v.weak_text_color() } else { fg };
    let style = crate::style::of(ui.ctx());
    if let (Some(t), Some(fill), crate::style::Style::Modern) = (tab.icon, tab.tile, style) {
        let c = Pos2::new(r.left() + 21.0, r.center().y);
        ui.painter().rect_filled(Rect::from_center_size(c, Vec2::splat(22.0)), 6.0, fill);
        paint_tex(ui.painter(), t, Rect::from_center_size(c, Vec2::splat(14.0)), Color32::WHITE);
    } else if let Some(t) = tab.icon {
        let at = Rect::from_center_size(Pos2::new(r.left() + 21.0, r.center().y), Vec2::splat(16.0));
        if tab.tile.is_some() && style == crate::style::Style::Glass {
            glass_bubble(ui.painter(), at.center(), 12.0, &v);
        }
        crate::icon::paint_tone(ui.painter(), t.id(), at, tint, sel);
        paint_tex(ui.painter(), t, at, tint);
    } else if let Some(g) = tab.glyph {
        crate::glyphs::paint(ui.painter(), Rect::from_center_size(Pos2::new(r.left() + 21.0, r.center().y), Vec2::splat(16.0)), g, tint);
    }
    ui.painter().text(Pos2::new(r.left() + 42.0, r.center().y), egui::Align2::LEFT_CENTER, tab.label, ui_font(13.5), fg);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// Glass's see-through bubble behind a symbol, `radius` points around `c`: a little lighter than
/// the surface when it's dark and a little darker when it's light, with a faint rim.
pub fn glass_bubble(p: &egui::Painter, c: Pos2, radius: f32, v: &egui::Visuals) {
    let (fill, rim) = if v.dark_mode { (Color32::from_white_alpha(18), Color32::from_white_alpha(34)) } else { (Color32::from_black_alpha(12), Color32::from_black_alpha(24)) };
    p.circle(c, radius, fill, Stroke::new(1.0, rim));
}

/// How far Retro's title sticker needs to reach for its symbol and words.
fn retro_title_width(ui: &egui::Ui, tab: &Tab) -> f32 {
    let p = ui.painter();
    let label = p.layout_no_wrap(tab.label.to_string(), crate::ink::heavy(22.0), Color32::WHITE).size().x;
    let about = if tab.about.is_empty() { 0.0 } else { p.layout_no_wrap(tab.about.to_string(), ui_font(12.5), Color32::WHITE).size().x };
    (if tab.icon.is_some() { 68.0 } else { 24.0 }) + label.max(about) + 32.0
}

/// The page's title and what it's for; in Retro, on a sticker in the page's own color.
fn title(ui: &mut egui::Ui, tab: &Tab, index: usize) {
    let v = ui.visuals().clone();
    if crate::theme::retro() {
        let (line, shade) = (crate::theme::retro_strong(&v), crate::theme::retro_ink(&v));
        let fill = crate::style::drawn(ui.ctx()).bold(index);
        let on = crate::ink::on(fill);
        let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 84.0), Sense::hover());
        let card = Rect::from_min_size(r.min, r.size() - Vec2::new(8.0, 8.0));
        let p = ui.painter();
        let dots = crate::ink::Halftone { dot: mix(fill, crate::ink::INK, 0.4), spacing: 10.0, from: -0.8, to: 1.0, toward: Vec2::new(1.0, 0.25) };
        crate::ink::halftone_sticker(p, card, &crate::ink::Sticker { fill, ink: line, shadow: shade, radius: r_md() as f32, tilt: 0.0, lift: 5.0, line: 2.0 }, &dots);
        let x = if let Some(t) = tab.icon {
            paint_tex(p, t, Rect::from_center_size(Pos2::new(card.left() + 36.0, card.center().y), Vec2::splat(30.0)), on);
            card.left() + 68.0
        } else {
            card.left() + 24.0
        };
        if tab.about.is_empty() {
            p.text(Pos2::new(x, card.center().y), egui::Align2::LEFT_CENTER, tab.label, crate::ink::heavy(22.0), on);
        } else {
            // What the page is for, on a second row where it's longer than the sticker is wide;
            // the title moves up to keep both centered.
            let mut job = egui::text::LayoutJob::simple(tab.about.to_string(), ui_font(12.5), on, card.right() - x - 20.0);
            job.wrap.max_rows = 2;
            let about = p.layout_job(job);
            let lift = if about.rows.len() > 1 { about.rows[0].rect().height() / 2.0 } else { 0.0 };
            p.text(Pos2::new(x, card.center().y - 11.0 - lift), egui::Align2::LEFT_CENTER, tab.label, crate::ink::heavy(22.0), on);
            let first = about.rows[0].rect().height() / 2.0;
            p.galley(Pos2::new(x, card.center().y + 13.0 - lift - first), about, on);
        }
        ui.add_space(18.0);
        return;
    }
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        ui.add(egui::Label::new(egui::RichText::new(tab.label).size(21.0 * crate::fonts::scale()).strong()).selectable(false));
        if !tab.about.is_empty() {
            ui.add(egui::Label::new(egui::RichText::new(tab.about).size(12.5 * crate::fonts::scale()).color(v.weak_text_color())).selectable(false).wrap());
        }
    });
    ui.add_space(18.0);
}

/// A group of settings on a card, under its title; in Retro, the title on a tag.
pub fn card(ui: &mut egui::Ui, title: &str, body: impl FnOnce(&mut egui::Ui)) {
    card_rect(ui, title, body);
}

/// [`card`], giving where the card is, for an app that marks one (a search result's).
pub fn card_rect(ui: &mut egui::Ui, title: &str, body: impl FnOnce(&mut egui::Ui)) -> Rect {
    if crate::theme::retro() {
        let i = title.bytes().map(usize::from).sum::<usize>();
        crate::ink::tag_heading(ui, title, 13.5, crate::style::drawn(ui.ctx()).bold(i), i);
        ui.add_space(8.0);
    } else {
        ui.label(egui::RichText::new(title).strong().size(15.0 * crate::fonts::scale()));
        ui.add_space(6.0);
    }
    let r = egui::Frame::NONE.fill(ui.visuals().faint_bg_color).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(20, 18)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        body(ui);
    });
    ui.add_space(28.0);
    r.response.rect
}

/// The Appearance page every app shows, as cards: the style, following the desktop's colors, and
/// light or dark, the accent and the text size when it doesn't. `palette` is `LiveLook::palette`.
/// True when something changed, for the app to save its settings.
pub fn appearance(ui: &mut egui::Ui, palette: Option<&crate::palette::Palette>, a: &mut crate::live::Appearance) -> bool {
    use crate::theme::{ACCENTS, Mode};
    let before = *a;
    let weak = ui.visuals().weak_text_color();
    card(ui, t!("appearance-style"), |ui| {
        crate::style::choice(ui, &mut a.style);
    });
    card(ui, t!("appearance-desktop-colors"), |ui| {
        ui.checkbox(&mut a.follow_desktop_colors, t!("appearance-follow-desktop-colors"));
        if let (Some(p), true) = (palette, crate::palette::follows(palette, a.follow_desktop_colors)) {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                for c in [p.accent, p.window_bg, p.view_bg, p.window_fg].into_iter().flatten() {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                    ui.painter().rect_filled(r, r_xs(), c);
                    ui.painter().rect_stroke(r, r_xs(), Stroke::new(1.0, weak), egui::StrokeKind::Inside);
                }
                ui.label(egui::RichText::new(p.source_label()).small().color(weak));
            });
        }
    });
    let manual = crate::palette::shown(palette, a.follow_desktop_colors).is_none();
    card(ui, t!("appearance-colors"), |ui| {
        grid(ui, "rivet-appearance", |ui| {
            ui.label(t!("appearance-light-or-dark"));
            ui.add_enabled_ui(manual, |ui| {
                crate::widgets::segmented(ui, &mut a.mode, &[(Mode::System, t!("appearance-follow-system")), (Mode::Light, t!("appearance-light")), (Mode::Dark, t!("appearance-dark"))]);
            });
            ui.end_row();
            ui.label(t!("appearance-accent"));
            ui.add_enabled_ui(manual, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    for (c, name) in ACCENTS {
                        let name = crate::theme::accent_words(name);
                        let (r, resp) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
                        let col = Color32::from_rgb(c[0], c[1], c[2]);
                        ui.painter().circle_filled(r.center(), 9.0, if manual { col } else { col.gamma_multiply(0.4) });
                        if a.accent == c {
                            ui.painter().circle_stroke(r.center(), 11.0, Stroke::new(2.0, ui.visuals().strong_text_color()));
                        }
                        if resp.role(Role::RadioButton, name).selected(a.accent == c).on_hover_text(name).clicked() && manual {
                            a.accent = c;
                        }
                    }
                });
            });
            ui.end_row();
            ui.label(t!("appearance-text-size"));
            crate::widgets::segmented(ui, &mut a.text_size, &[(0.0, t!("appearance-text-like-desktop")), (12.5, t!("appearance-text-small")), (13.5, t!("appearance-text-medium")), (15.0, t!("appearance-text-large"))]);
            ui.end_row();
        });
        if !manual {
            ui.add_space(10.0);
            ui.add(egui::Label::new(egui::RichText::new(t!("appearance-desktop-in-charge")).small().color(weak)).wrap());
        }
    });
    *a != before
}

/// The About page every app shows, last in Preferences' sidebar (`Tab::apart`, with no heading):
/// the app's icon, name, version and publisher, one line on what it is, and a link to its source.
pub fn about(ui: &mut egui::Ui, icon: Option<&egui::TextureHandle>, name: &str, version: &str, line: &str) {
    let weak = ui.visuals().weak_text_color();
    ui.vertical_centered(|ui| {
        ui.add_space(24.0);
        if let Some(t) = icon {
            ui.add(egui::Image::from_texture(t).fit_to_exact_size(Vec2::splat(96.0)));
        }
        ui.add_space(10.0);
        ui.label(egui::RichText::new(name).size(22.0 * crate::fonts::scale()).strong());
        ui.label(egui::RichText::new(t!("about-version", version = version)).color(weak));
        ui.label(egui::RichText::new(t!("about-publisher")).color(weak));
        ui.add_space(14.0);
        ui.label(line);
        ui.add_space(14.0);
        ui.hyperlink_to(t!("about-source"), "https://github.com/rivetsoft/apps");
    });
}

/// The AI Tools page every app with tools shows (docs/app-tools.md): whether AI tools may use
/// the app, whether a change waits for the person's OK, and each tool with what it does, whether
/// it reads or changes, and its own switch. `id` is the front of the tools' names (`notes`, empty
/// for rivet-tui's own). True when a switch changed, for the app to save its settings.
pub fn tools(ui: &mut egui::Ui, app: &str, id: &str, tools: &[rivet_tools::Tool], s: &mut rivet_tools::Switches) -> bool {
    use rivet_tools::Effect;
    let before = s.clone();
    let weak = ui.visuals().weak_text_color();
    let status = crate::theme::status(ui.ctx());
    card(ui, t!("tools-access"), |ui| {
        crate::widgets::switch_row(ui, &mut s.on, true, &t!("tools-let-use", app = app), t!("tools-let-use-about"));
        ui.add_space(12.0);
        crate::widgets::switch_row(ui, &mut s.ask, s.on, t!("tools-ask"), t!("tools-ask-about"));
    });
    card(ui, t!("tools-tools"), |ui| {
        for (i, t) in tools.iter().enumerate() {
            if i > 0 {
                ui.add_space(12.0);
            }
            let name = rivet_tools::full_name(id, t.name);
            let mut on = !s.off.contains(&name);
            let (title, about) = tool_words(t);
            let row = crate::widgets::switch_row_with(ui, &mut on, s.on, title, &about, |ui| {
                let (word, color) = match t.effect {
                    Effect::ReadsPrivate if s.ask => (t!("tools-asks-first"), status.warning),
                    Effect::Reads | Effect::ReadsPrivate => (t!("tools-reads"), status.info),
                    Effect::Changes if s.ask => (t!("tools-asks-first"), status.warning),
                    Effect::Changes => (t!("tools-changes"), status.warning),
                    Effect::Destroys => (t!("tools-always-asks"), status.danger),
                };
                crate::widgets::tag(ui, word, color);
            });
            if row.changed() {
                s.set(&name, on);
            }
        }
        if !s.on {
            ui.add_space(10.0);
            ui.label(egui::RichText::new(t!("tools-off-hint", app = app)).small().color(weak));
        }
    });
    // An app's own tool server; rivet-tui's own tools (no id) are set up from rivet-tui.
    if !id.is_empty() {
        card(ui, t!("tools-connect"), |ui| tools_setup(ui, s.on));
    }
    *s != before
}

/// Copy MCP setup: the lines an AI app's settings need, with the command that runs this copy of
/// the app however it was installed (`rivet_tools::own_setup`), for this app alone or for every
/// Rivetsoft app.
fn tools_setup(ui: &mut egui::Ui, enabled: bool) {
    let weak = ui.visuals().weak_text_color();
    let copied_at = ui.scope_id().with("tools-setup-copied");
    let now = ui.input(|i| i.time);
    let copied = ui.data(|d| d.get_temp::<f64>(copied_at)).is_some_and(|at| now - at < 2.0);
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            for (all, label) in [(true, t!("tools-copy-all")), (false, t!("tools-copy-this"))] {
                if ui.add_enabled(enabled, egui::Button::new(label)).clicked()
                    && let Some(text) = rivet_tools::own_setup(all)
                {
                    ui.ctx().copy_text(text);
                    ui.data_mut(|d| d.insert_temp(copied_at, now));
                    ui.ctx().request_repaint_after(std::time::Duration::from_secs(2));
                }
                ui.add_space(6.0);
            }
            ui.add_space(6.0);
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                let text = if enabled { ui.visuals().strong_text_color() } else { weak };
                ui.add(egui::Label::new(egui::RichText::new(t!("tools-copy")).color(text)).selectable(false).wrap());
                let hint = if copied { t!("tools-copied") } else { t!("tools-copy-about") };
                ui.add(egui::Label::new(egui::RichText::new(hint).small().color(weak)).selectable(false).wrap());
            });
        });
    });
}

/// A tool's title and what it does, in the person's language when the app has them as
/// `tool-NAME` and `tool-NAME-about` messages (its catalog registered with rivet_i18n::register).
fn tool_words(t: &rivet_tools::Tool) -> (&'static str, String) {
    let title = rivet_i18n::find(&format!("tool-{}", t.name)).unwrap_or(t.title);
    let about = rivet_i18n::find(&format!("tool-{}-about", t.name)).map(str::to_string).unwrap_or_else(|| t.about().to_string());
    (title, about)
}

/// The name of a page every app's Preferences has, in the person's language: "Keyboard",
/// "About", "Appearance", "General" or "AI Tools" (anything else is given back as it is).
pub fn standard_page(english: &'static str) -> &'static str {
    match english {
        "Keyboard" => t!("prefs-page-keyboard"),
        "About" => t!("prefs-page-about"),
        "Appearance" => t!("prefs-page-appearance"),
        "General" => t!("prefs-page-general"),
        "AI Tools" => t!("prefs-page-ai-tools"),
        other => other,
    }
}

/// A card's settings in two columns: each one's name, then its control.
pub fn grid(ui: &mut egui::Ui, id: &str, body: impl FnOnce(&mut egui::Ui)) {
    egui::Grid::new(id).num_columns(2).spacing([24.0, 14.0]).min_col_width(120.0).show(ui, body);
}

/// The Keyboard page of an app whose keys are declared as actions ([crate::keys]): every action
/// with its keys, changed, added to and reset by the person.
pub use crate::keys::page as keymap_page;

/// The Keyboard page's rows: what each key does, and the key. For the apps whose keys aren't
/// declared as actions yet; [keymap_page] replaces it.
pub fn keys(ui: &mut egui::Ui, id: &str, keys: &[(&str, &str)]) {
    grid(ui, id, |ui| {
        for (what, k) in keys {
            ui.label(*what);
            egui::Frame::NONE.fill(ui.visuals().extreme_bg_color).corner_radius(r_xs()).inner_margin(egui::Margin::symmetric(8, 2)).show(ui, |ui| {
                ui.label(egui::RichText::new(*k).monospace());
            });
            ui.end_row();
        }
    });
}

#[cfg(test)]
mod keyboard_tests {
    use super::*;
    use eframe::egui::{Event, EventFilter, Key, Modifiers, RawInput};

    /// One frame of an app whose editor holds the keyboard and keeps Esc for itself, with
    /// Preferences over it when `prefs`. Gives whether Preferences is still open.
    fn frame(ctx: &egui::Context, win: &mut WinState, prefs: bool, key: Option<Key>) -> bool {
        let events = key.map(|key| Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }).into_iter().collect();
        let mut open = prefs;
        let mut full = ctx.run_ui(RawInput { events, ..Default::default() }, |ui| {
            let editor = editor();
            ui.interact(ui.max_rect(), editor, egui::Sense::click());
            ui.memory_mut(|m| {
                if !prefs && m.focused().is_none() {
                    m.request_focus(editor);
                }
                m.set_focus_lock_filter(editor, EventFilter { escape: true, ..Default::default() });
            });
            if prefs {
                open = show(ui.ctx(), win, &[Tab::new("General", None)], 0, true, |ui| {
                    ui.label("Page");
                })
                .open;
            }
        });
        full.textures_delta.clear();
        open
    }

    fn editor() -> egui::Id {
        egui::Id::unique("editor")
    }

    #[test]
    fn esc_closes_preferences_opened_over_an_editor_and_gives_it_the_keyboard_back() {
        let ctx = egui::Context::default();
        let mut win = WinState::new(1, Vec2::new(720.0, 540.0));
        frame(&ctx, &mut win, false, None);
        frame(&ctx, &mut win, false, None);
        assert_eq!(ctx.memory(|m| m.focused()), Some(editor()));
        assert!(frame(&ctx, &mut win, true, None));
        assert!(frame(&ctx, &mut win, true, None));
        assert_eq!(ctx.memory(|m| m.focused()), None);
        assert!(!frame(&ctx, &mut win, true, Some(Key::Escape)));
        frame(&ctx, &mut win, false, None);
        assert_eq!(ctx.memory(|m| m.focused()), Some(editor()));
    }
}
