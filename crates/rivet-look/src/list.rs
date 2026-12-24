//! Content lists: rows of files, messages, people or tracks, with one selected style
//! ([`paint_selected`]), one hover and one stripe, as every Rivet app draws them. Side panels
//! use [`sidebar::row`](crate::sidebar::row) instead.
//!
//! [`row`] and [`two_line`] are the plain rows; [`Row`] adds a lead (icon, symbol, avatar or
//! swatch), stripes, bold text, and a tree's indent and disclosure triangle. A list that draws
//! its own rows (Rivet Files', with rubber-band selection) paints each one's background with
//! [`paint`] and writes its text in the [`Ink`] it gives. [`header`] is the sortable column
//! header, and [`disclosure`] the label that folds a group open or shut.

use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};

use crate::a11y::{Access, Role};
use crate::fonts::{Weight, ui_font, ui_font_weight};
use crate::palette::mix;
use crate::theme::{paint_selected, r_sm};
use crate::widgets::{one_line, paint_avatar};

/// A one-line row's height.
pub const ROW: f32 = 28.0;
/// A two-line row's height (a message, a person, a track with its album).
pub const TWO_LINE: f32 = 52.0;
/// The column header's height.
pub const HEADER: f32 = 26.0;
/// How far each level of a tree is indented.
pub const INDENT: f32 = 16.0;

/// The one hover: a faint mix of the text into the surface `bg` under the list.
pub fn hover_fill(v: &egui::Visuals, bg: Color32) -> Color32 {
    mix(bg, v.text_color(), 0.06)
}

/// The stripe behind every second row (`index` odd), fainter than the hover. None for the rows
/// between.
pub fn zebra(v: &egui::Visuals, bg: Color32, index: usize) -> Option<Color32> {
    (index % 2 == 1).then(|| mix(bg, v.text_color(), 0.03))
}

/// The colors to write a row's text in, from [`paint`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ink {
    /// The label.
    pub text: Color32,
    /// Details: a size, a date, a second line.
    pub weak: Color32,
}

/// Paint a row's background on the surface `bg`: the selected tile, else the hover, else the
/// stripe when `stripe` holds the row's index. Gives the colors for its text.
pub fn paint(p: &egui::Painter, r: Rect, v: &egui::Visuals, bg: Color32, selected: bool, hovered: bool, stripe: Option<usize>) -> Ink {
    if selected {
        let text = paint_selected(p, r, r_sm(), v, bg, false);
        let (tile, _) = crate::theme::selected_tile(v, bg);
        let weak = if crate::theme::beige_drawn() { crate::theme::selected_weak(v, text) } else { mix(text, tile, 0.3) };
        return Ink { text, weak };
    }
    if hovered {
        p.rect_filled(r, r_sm(), hover_fill(v, bg));
    } else if let Some(c) = stripe.and_then(|i| zebra(v, bg, i)) {
        p.rect_filled(r, r_sm(), c);
    }
    Ink { text: v.text_color(), weak: v.weak_text_color() }
}

/// What sits at the start of a row.
#[derive(Clone, Copy, Default)]
pub enum Lead<'a> {
    #[default]
    None,
    /// A picture in its own colors: a file's icon, a cover.
    Icon(&'a egui::TextureHandle),
    /// A symbolic icon, drawn in the text's color.
    Symbol(&'a egui::TextureHandle),
    /// A person: their initials on a circle of `color` (see [`crate::widgets::avatar_color`]).
    Avatar { name: &'a str, color: Color32 },
    /// A dot in a calendar's, an address book's or a group's color.
    Swatch(Color32),
}

/// A list row. Build it, then [`Row::show`] it:
/// `Row::new("Trip.zip").lead(Lead::Icon(&t)).detail("2.1 MB").selected(on).stripe(i).show(ui)`.
/// With [`Row::second`] it is a two-line row.
pub struct Row<'a> {
    label: &'a str,
    detail: &'a str,
    sub: &'a str,
    lead: Lead<'a>,
    selected: bool,
    strong: bool,
    stripe: Option<usize>,
    bg: Option<Color32>,
    tree: Option<(usize, Option<&'a mut bool>)>,
}

impl<'a> Row<'a> {
    pub fn new(label: &'a str) -> Self {
        Row { label, detail: "", sub: "", lead: Lead::None, selected: false, strong: false, stripe: None, bg: None, tree: None }
    }

    /// Words at the right end of the first line, in the weak color: a size, a date, a count.
    pub fn detail(mut self, text: &'a str) -> Self {
        self.detail = text;
        self
    }

    /// A second line under the label (a message's first words, an address). Makes the row
    /// [`TWO_LINE`] high.
    pub fn second(mut self, text: &'a str) -> Self {
        self.sub = text;
        self
    }

    pub fn lead(mut self, lead: Lead<'a>) -> Self {
        self.lead = lead;
        self
    }

    pub fn selected(mut self, on: bool) -> Self {
        self.selected = on;
        self
    }

    /// The label in bold: an unread message, a folder with something new.
    pub fn strong(mut self, on: bool) -> Self {
        self.strong = on;
        self
    }

    /// The row's place in the list, for the stripe on every second row.
    pub fn stripe(mut self, index: usize) -> Self {
        self.stripe = Some(index);
        self
    }

    /// The surface under the list, when it isn't the panel's fill.
    pub fn on(mut self, bg: Color32) -> Self {
        self.bg = Some(bg);
        self
    }

    /// A row in a tree, `depth` levels in. With `open`, a triangle that folds it open or shut
    /// (a click on it flips `open` and never chooses the row); without, the triangle's place is
    /// left empty so leaves line up with folders.
    pub fn tree(mut self, depth: usize, open: Option<&'a mut bool>) -> Self {
        self.tree = Some((depth, open));
        self
    }

    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let v = ui.visuals().clone();
        let bg = self.bg.unwrap_or(v.panel_fill);
        let two = !self.sub.is_empty();
        let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), if two { TWO_LINE } else { ROW }), Sense::click());
        let role = if self.tree.is_some() { Role::TreeItem } else { Role::ListItem };
        let mut resp = resp.role(role, self.label).selected(self.selected);
        let ink = paint(ui.painter(), r, &v, bg, self.selected, resp.hovered(), self.stripe);
        let mut x = r.left() + 8.0;
        if let Some((depth, open)) = self.tree {
            x += depth as f32 * INDENT;
            if let Some(open) = open {
                let tri = Rect::from_center_size(Pos2::new(x + 6.0, r.center().y), Vec2::splat(16.0));
                let t = ui.interact(tri, resp.id.with("open"), Sense::click());
                let t = t.role(Role::Button, if *open { rivet_i18n::t!("list-collapse") } else { rivet_i18n::t!("list-expand") }).expanded(*open);
                if t.clicked() {
                    *open = !*open;
                }
                resp = resp.expanded(*open);
                paint_disclosure(ui.painter(), tri.center(), *open, if t.hovered() { ink.text } else { ink.weak });
            }
            x += 16.0;
        }
        let size = if two { 32.0 } else { 16.0 };
        let c = Pos2::new(x + size / 2.0, r.center().y);
        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        let p = ui.painter();
        let led = !matches!(self.lead, Lead::None);
        match self.lead {
            Lead::None => {}
            Lead::Icon(t) => {
                p.image(t.id(), Rect::from_center_size(c, Vec2::splat(size)), uv, Color32::WHITE);
            }
            Lead::Symbol(t) => {
                crate::theme::paint_tex(p, t, Rect::from_center_size(c, Vec2::splat(16.0)), ink.text);
            }
            Lead::Avatar { name, color } => paint_avatar(p, &v, c, size / 2.0, name, color),
            Lead::Swatch(col) => {
                p.circle_filled(c, 5.0, col);
            }
        }
        if led {
            x += size + 8.0;
        }
        let mut right = r.right() - 10.0;
        let line = if two { r.top() + 17.0 } else { r.center().y };
        if !self.detail.is_empty() {
            let g = p.layout_no_wrap(self.detail.to_string(), ui_font(12.0), ink.weak);
            right -= g.size().x;
            p.galley(Pos2::new(right, line - g.size().y / 2.0), g, ink.weak);
            right -= 10.0;
        }
        let bold = ui_font_weight(14.0, Weight::Bold);
        let font = if self.strong && ui.ctx().fonts(|f| f.definitions().families.contains_key(&bold.family)) { bold } else { ui_font(14.0) };
        let g = one_line(p, self.label, font, ink.text, right - x);
        p.galley(Pos2::new(x, line - g.size().y / 2.0), g, ink.text);
        if two {
            let g = one_line(p, self.sub, ui_font(13.0), ink.weak, r.right() - 10.0 - x);
            p.galley(Pos2::new(x, r.top() + 36.0 - g.size().y / 2.0), g, ink.weak);
        }
        resp
    }
}

/// A one-line row: an icon in its own colors, the label, and `detail` at the right when it
/// isn't empty. Click it to choose it; the app keeps which ones are chosen.
pub fn row(ui: &mut egui::Ui, icon: Option<&egui::TextureHandle>, label: &str, detail: &str, selected: bool) -> egui::Response {
    Row::new(label).lead(icon.map_or(Lead::None, Lead::Icon)).detail(detail).selected(selected).show(ui)
}

/// A two-line row: an icon, the label with `detail` at the right of it, and `sub` under both.
pub fn two_line(ui: &mut egui::Ui, icon: Option<&egui::TextureHandle>, label: &str, detail: &str, sub: &str, selected: bool) -> egui::Response {
    Row::new(label).lead(icon.map_or(Lead::None, Lead::Icon)).detail(detail).second(sub).selected(selected).show(ui)
}

/// Paint the triangle that folds something open or shut, centered on `c`: pointing down when
/// `open`, right when shut. Drawn, because fonts' arrow glyphs vary and some fonts lack them.
pub fn paint_disclosure(p: &egui::Painter, c: Pos2, open: bool, color: Color32) {
    let pts = if open { vec![c + Vec2::new(-4.0, -2.0), c + Vec2::new(4.0, -2.0), c + Vec2::new(0.0, 3.0)] } else { vec![c + Vec2::new(-2.0, -4.0), c + Vec2::new(-2.0, 4.0), c + Vec2::new(3.0, 0.0)] };
    p.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
}

/// A label behind a disclosure triangle that folds a group open or shut. A click flips `open`.
pub fn disclosure(ui: &mut egui::Ui, open: &mut bool, text: impl Into<egui::WidgetText>) -> egui::Response {
    let text: egui::WidgetText = text.into();
    let name = text.text().to_string();
    let galley = text.into_galley(ui, Some(egui::TextWrapMode::Truncate), (ui.available_width() - 16.0).max(20.0), egui::TextStyle::Body);
    let (r, resp) = ui.allocate_exact_size(Vec2::new(16.0 + galley.size().x, galley.size().y.max(20.0)), Sense::click());
    let mut resp = resp.role(Role::Button, name);
    if resp.clicked() {
        *open = !*open;
        resp.mark_changed();
    }
    let resp = resp.expanded(*open);
    let v = ui.visuals();
    let col = if resp.hovered() { v.strong_text_color() } else { v.text_color() };
    paint_disclosure(ui.painter(), Pos2::new(r.left() + 6.0, r.center().y), *open, col);
    ui.painter().galley_with_override_text_color(Pos2::new(r.left() + 16.0, r.center().y - galley.size().y / 2.0), galley, col);
    resp
}

/// Which column a list is sorted by, and which way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sort<K> {
    pub key: K,
    pub descending: bool,
}

impl<K: PartialEq + Copy> Sort<K> {
    /// A click on `key`'s heading: the column it's sorted by turns around; another column sorts
    /// from the top.
    pub fn click(&mut self, key: K) {
        if self.key == key {
            self.descending = !self.descending;
        } else {
            self.key = key;
            self.descending = false;
        }
    }
}

/// One column of a [`header`]: its heading, its width, and the key a click on it sorts by
/// (None: it doesn't sort).
#[derive(Clone, Copy, Debug)]
pub struct Column<'a, K> {
    pub title: &'a str,
    pub width: f32,
    pub sort: Option<K>,
}

/// Paint the arrow beside a sorted column's heading, centered on `c`: up for ascending.
pub fn paint_sort_arrow(p: &egui::Painter, c: Pos2, descending: bool, color: Color32) {
    let pts = if descending { vec![c + Vec2::new(-4.0, -2.0), c + Vec2::new(4.0, -2.0), c + Vec2::new(0.0, 3.0)] } else { vec![c + Vec2::new(-4.0, 2.0), c + Vec2::new(4.0, 2.0), c + Vec2::new(0.0, -3.0)] };
    p.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
}

/// The column headings over a list, [`HEADER`] high and as wide as the space. A click on a
/// heading with a key sorts by it, or turns the order around; gives true when `sort` changed.
/// Columns of width 0 are left out, so a narrow pane can drop them.
pub fn header<K: PartialEq + Copy>(ui: &mut egui::Ui, columns: &[Column<K>], sort: &mut Sort<K>) -> bool {
    let v = ui.visuals().clone();
    let (whole, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), HEADER), Sense::hover());
    ui.painter().rect_filled(whole, r_sm(), mix(v.panel_fill, v.text_color(), 0.04));
    let mut changed = false;
    let mut x = whole.left();
    for (i, col) in columns.iter().enumerate().filter(|(_, c)| c.width > 0.0) {
        let r = Rect::from_min_size(Pos2::new(x, whole.top()), Vec2::new(col.width, HEADER));
        x += col.width;
        let sorted = col.sort.is_some_and(|k| k == sort.key);
        let cell = ui.interact(r, resp.id.with(i), if col.sort.is_some() { Sense::click() } else { Sense::hover() });
        let cell = cell.role(Role::ColumnHeader, col.title);
        if sorted {
            use egui::accesskit::SortDirection;
            ui.ctx().accesskit_node_builder(cell.id, |n| n.set_sort_direction(if sort.descending { SortDirection::Descending } else { SortDirection::Ascending }));
        }
        if col.sort.is_some() && cell.hovered() {
            ui.painter().rect_filled(r, r_sm(), hover_fill(&v, v.panel_fill));
        }
        let g = one_line(ui.painter(), col.title, ui_font(12.5), v.strong_text_color(), col.width - if sorted { 32.0 } else { 16.0 });
        let at = Pos2::new(r.left() + 8.0, r.center().y - g.size().y / 2.0);
        let end = at.x + g.size().x;
        ui.painter().with_clip_rect(r.intersect(ui.clip_rect())).galley(at, g, v.strong_text_color());
        if sorted {
            paint_sort_arrow(ui.painter(), Pos2::new(end + 10.0, r.center().y), sort.descending, v.strong_text_color());
        }
        if let Some(k) = col.sort
            && cell.clicked()
        {
            sort.click(k);
            changed = true;
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(ctx: &egui::Context, click: Option<Pos2>, mut draw: impl FnMut(&mut egui::Ui)) {
        let mut events = Vec::new();
        if let Some(pos) = click {
            events.push(egui::Event::PointerMoved(pos));
            for pressed in [true, false] {
                events.push(egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() });
            }
        }
        let raw = egui::RawInput { events, screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 300.0))), ..Default::default() };
        let mut out = ctx.run_ui(raw, |ui| draw(ui));
        out.textures_delta.clear();
    }

    #[test]
    fn rows_are_the_standard_heights() {
        let ctx = egui::Context::default();
        let mut hs = Vec::new();
        frame(&ctx, None, |ui| {
            hs = vec![row(ui, None, "notes.md", "4 KB", false).rect.height(), two_line(ui, None, "Sam", "09:12", "Lunch at noon?", true).rect.height()];
        });
        assert_eq!(hs, vec![ROW, TWO_LINE]);
    }

    #[test]
    fn a_click_on_the_triangle_folds_without_choosing_the_row() {
        let ctx = egui::Context::default();
        let mut open = false;
        let mut chosen = false;
        let mut rect = Rect::NOTHING;
        for _ in 0..2 {
            frame(&ctx, None, |ui| rect = Row::new("Photos").tree(0, Some(&mut open)).show(ui).rect);
        }
        frame(&ctx, Some(Pos2::new(rect.left() + 14.0, rect.center().y)), |ui| chosen = Row::new("Photos").tree(0, Some(&mut open)).show(ui).clicked());
        assert!(open && !chosen);
        frame(&ctx, Some(Pos2::new(rect.right() - 20.0, rect.center().y)), |ui| chosen = Row::new("Photos").tree(0, Some(&mut open)).show(ui).clicked());
        assert!(open && chosen);
    }

    #[test]
    fn sorting_by_a_column_and_turning_it_around() {
        #[derive(Clone, Copy, PartialEq, Debug)]
        enum K {
            Name,
            Size,
        }
        let mut s = Sort { key: K::Name, descending: false };
        s.click(K::Name);
        assert_eq!(s, Sort { key: K::Name, descending: true });
        s.click(K::Size);
        assert_eq!(s, Sort { key: K::Size, descending: false });

        let ctx = egui::Context::default();
        let cols = [Column { title: "Name", width: 200.0, sort: Some(K::Name) }, Column { title: "Kind", width: 0.0, sort: None }, Column { title: "Size", width: 100.0, sort: Some(K::Size) }];
        let mut changed = false;
        for _ in 0..2 {
            frame(&ctx, None, |ui| changed = header(ui, &cols, &mut s));
        }
        assert!(!changed);
        frame(&ctx, Some(Pos2::new(250.0, HEADER / 2.0)), |ui| changed = header(ui, &cols, &mut s));
        assert!(changed);
        assert_eq!(s, Sort { key: K::Size, descending: true });
    }

    #[test]
    fn only_every_second_row_is_striped_and_the_hover_is_stronger() {
        let v = egui::Visuals::dark();
        let bg = v.panel_fill;
        assert!(zebra(&v, bg, 0).is_none());
        let stripe = zebra(&v, bg, 1).unwrap();
        assert_ne!(stripe, bg);
        assert!(crate::theme::contrast(hover_fill(&v, bg), bg) > crate::theme::contrast(stripe, bg));
    }

    #[test]
    fn the_disclosure_flips_on_a_click() {
        let ctx = egui::Context::default();
        let mut open = false;
        let mut rect = Rect::NOTHING;
        for _ in 0..2 {
            frame(&ctx, None, |ui| rect = disclosure(ui, &mut open, "Details").rect);
        }
        frame(&ctx, Some(rect.center()), |ui| {
            disclosure(ui, &mut open, "Details");
        });
        assert!(open);
    }
}
