//! Settings' Panels page, laid out like the panel it edits: a tab for each panel, a live
//! preview of the chosen one, its place (edge, style, screen), and its three zones side by side
//! as columns of items that are dragged to reorder them or move them between zones; "Add Item"
//! offers the items not on the panel yet.

use eframe::egui::{self, Align2, Color32, Id, LayerId, Order, Pos2, Rect, Sense, Stroke, Vec2};
use rivet_i18n::t;
use rivet_look::a11y::{Access, Role};
use rivet_look::palette::mix;
use rivet_look::theme::{r_lg, r_md, r_sm, selected_tile};

use super::{SettingsApp, hint};
use crate::config::{Along, DockHide, Edge};
use crate::glyph;
use crate::panels::{Group, ITEMS, MIN_LENGTH, Paint, PanelCfg, label, zones};
use crate::style::Roles;

/// A change to make after drawing (the lists can't change while they're drawn).
enum Op {
    Select(usize),
    AddPanel,
    /// A sub panel for this panel.
    AddSub(usize),
    /// Sub panel, its new name.
    RenameSub(usize, String),
    Duplicate(usize),
    RemovePanel(usize),
    MovePanel(usize, i32),
    /// Panel; from zone and place; to zone and place (before the item now there).
    MoveItem(usize, (usize, usize), (usize, usize)),
    RemoveItem(usize, usize, usize),
    /// Panel, zone, place: the item there becomes this one (a spacer's size is in its id).
    SetItem(usize, usize, usize, String),
    AddItem(usize, usize, String),
    /// Panel, item: into this group (None: out of its group), or a new one.
    Group(usize, String, Option<usize>),
    NewGroup(usize, String),
    /// Panel, item: the center item kept in the middle (empty: none).
    Anchor(usize, String),
}

/// What's held while an item is dragged: its zone and place.
#[derive(Clone, Copy, PartialEq)]
struct Held(usize, usize);

/// The Add Item list's width.
const ADD_W: f32 = 330.0;
const ROW: f32 = 38.0;
/// Below this a settings card puts each name over its control.
const NARROW_CARD: f32 = 480.0;
/// The narrowest a zone's column is beside the others, for its heading and Add Item.
const NARROW_ZONE: f32 = 170.0;

fn ui_font(size: f32) -> egui::FontId {
    rivet_look::fonts::ui_font(size)
}

/// A panel's name on its tab and in lists: "Panel 2", or a sub panel's own.
fn title(panels: &[PanelCfg], i: usize) -> String {
    match panels.get(i).and_then(|p| p.sub.as_ref()) {
        Some(s) => s.name.clone(),
        None => t!("set-panel-editor-panel-n", n = (i + 1).to_string()),
    }
}

/// A panel's bar on a tab's tiny screen (`inside`), in its row, and the bars beside it there.
fn mini_bars(panels: &[PanelCfg], i: usize, inside: Rect) -> (Option<Rect>, Vec<Rect>) {
    let Some(p) = panels.get(i) else { return (None, Vec::new()) };
    // Edge to edge and with no room around them, so they fit in a few pixels.
    // A Fit panel at its share of a screen, not its length in points.
    let minis: Vec<PanelCfg> = panels.iter().map(|p| PanelCfg { floating: false, lead: 0.0, length: if p.fits() { p.share().round() as u32 } else { p.length }, ..p.clone() }).collect();
    let strip = |row: usize| {
        let at = (row.min(2) * 4) as f32;
        match p.edge {
            Edge::Top => Rect::from_min_size(Pos2::new(inside.left(), inside.top() + at), Vec2::new(inside.width(), 3.0)),
            Edge::Bottom => Rect::from_min_size(Pos2::new(inside.left(), inside.bottom() - 3.0 - at), Vec2::new(inside.width(), 3.0)),
            Edge::Left => Rect::from_min_size(Pos2::new(inside.left() + at, inside.top()), Vec2::new(3.0, inside.height())),
            Edge::Right => Rect::from_min_size(Pos2::new(inside.right() - 3.0 - at, inside.top()), Vec2::new(3.0, inside.height())),
        }
    };
    let screen = |p: &PanelCfg| p.screen.clone();
    match p.sub.as_ref().and_then(|s| s.host) {
        Some(h) => {
            let k = crate::panels::row_of(panels, h, &screen(&panels[h])).map_or(0, |x| x.0);
            (Some(crate::panels::bar_rect(&minis, i, strip(k + 1))), vec![minis[h].bar_rect(strip(k))])
        }
        None if p.sub.is_some() => (None, Vec::new()),
        None => match crate::panels::row_of(panels, i, &screen(p)) {
            Some((k, row)) => (Some(minis[i].bar_rect(strip(k))), row.panels.iter().filter(|j| **j != i).map(|j| minis[*j].bar_rect(strip(k))).collect()),
            None => (Some(minis[i].bar_rect(strip(0))), Vec::new()),
        },
    }
}

/// One line on a panel's row: the panels it shares it with, or the one it would overlap, which
/// moved it to a row of its own.
fn row_hint(panels: &[PanelCfg], i: usize) -> Option<String> {
    let p = panels.get(i).filter(|p| p.sub.is_none() && p.length < 100)?;
    let (_, row) = crate::panels::row_of(panels, i, &p.screen)?;
    let names = |js: Vec<usize>| {
        let mut n: Vec<String> = js.iter().map(|j| t!("set-panel-editor-panel-n", n = (j + 1).to_string())).collect();
        let last = n.pop()?;
        Some(if n.is_empty() { last } else { t!("set-panel-editor-and", first = n.join(t!("set-panel-editor-list-sep")), last = last) })
    };
    if row.panels.len() > 1 {
        return Some(t!("set-panel-editor-shares-a-row", panels = names(row.panels.into_iter().filter(|j| *j != i).collect())?));
    }
    // The panel before it on this edge: the row it would have joined.
    let prev = panels[..i].iter().rposition(|q| q.sub.is_none() && q.edge == p.edge && q.on(&p.screen))?;
    let (_, before) = crate::panels::row_of(panels, prev, &p.screen)?;
    Some(t!("set-panel-editor-overlaps", panels = names(before.panels.into_iter().filter(|j| panels[*j].overlaps(p)).collect())?))
}

fn place(p: &PanelCfg) -> String {
    match &p.sub {
        Some(s) if s.host.is_none() => return t!("set-panel-editor-not-attached").into(),
        Some(s) => return t!("set-panel-editor-under-panel", n = (s.host.unwrap_or(0) + 1).to_string()),
        None => {}
    }
    let edge = p.edge.label();
    let screen = if p.screen.is_empty() { t!("set-panel-editor-every-screen").to_string() } else { p.screen.clone() };
    format!("{edge} · {screen}")
}

/// A soft gradient in the accent, like a wallpaper, for a preview of part of the desktop.
pub(super) fn backdrop(ui: &egui::Ui, r: Rect) {
    let accent = ui.visuals().selection.bg_fill;
    let base = mix(accent, Color32::BLACK, 0.72);
    let (c1, c2) = (base, mix(base, accent, 0.3));
    let mut mesh = egui::Mesh::default();
    let inner = r.shrink(2.0);
    for (pt, c) in [(inner.left_top(), c1), (inner.right_top(), c2), (inner.right_bottom(), mix(c2, c1, 0.4)), (inner.left_bottom(), mix(c1, Color32::BLACK, 0.15))] {
        mesh.colored_vertex(pt, c);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().rect_filled(r, r_sm(), c1);
    ui.painter().add(egui::Shape::mesh(mesh));
    ui.painter().rect_stroke(r, r_sm(), Stroke::new(1.0, mix(base, Color32::WHITE, 0.08)), egui::StrokeKind::Inside);
}

pub(super) use rivet_look::widgets::{segmented, segmented_rows};

impl SettingsApp {
    pub(super) fn panels_editor(&mut self, ui: &mut egui::Ui) {
        let mut ops: Vec<Op> = Vec::new();
        let v = ui.visuals().clone();
        let accent = v.selection.bg_fill;
        let n = self.s.panels.len();
        self.panel_sel = self.panel_sel.min(n.saturating_sub(1));
        let sel = self.panel_sel;
        // ---- a tab for each panel, and a new one
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
            for (i, p) in self.s.panels.iter().enumerate() {
                let words = [ui_font(13.5), ui_font(11.5)].into_iter().zip([title(&self.s.panels, i), place(p)]).map(|(f, t)| ui.painter().layout_no_wrap(t.to_string(), f, Color32::PLACEHOLDER).size().x).fold(0.0, f32::max);
                let (r, resp) = ui.allocate_exact_size(Vec2::new((46.0 + words + 12.0).max(168.0), 48.0), Sense::click());
                let resp = resp.role(Role::Tab, title(&self.s.panels, i)).selected(i == sel).described(place(p));
                if i == sel {
                    let (fill, stroke) = selected_tile(&v, v.panel_fill);
                    ui.painter().rect_filled(r, r_md(), fill);
                    ui.painter().rect_stroke(r, r_md(), stroke, egui::StrokeKind::Inside);
                } else {
                    ui.painter().rect_filled(r, r_md(), if resp.hovered() { mix(v.faint_bg_color, v.text_color(), 0.06) } else { v.faint_bg_color });
                }
                // A tiny screen with the bar along its edge.
                let scr = Rect::from_center_size(Pos2::new(r.left() + 24.0, r.center().y), Vec2::new(26.0, 18.0));
                ui.painter().rect_stroke(scr, rivet_look::theme::r_xs(), Stroke::new(1.2, v.weak_text_color()), egui::StrokeKind::Inside);
                // As long as its length, where it sits along the edge, in its row: the others in
                // that row faint beside it (a sub panel: under its host).
                let (mine, others) = mini_bars(&self.s.panels, i, scr.shrink(3.0));
                for r in others {
                    ui.painter().rect_filled(r, 1.0, mix(v.faint_bg_color, v.text_color(), 0.35)); // check-app: allow (a panel in a tiny picture of the screen)
                }
                if let Some(r) = mine {
                    ui.painter().rect_filled(r, 1.0, accent); // check-app: allow (a panel in a tiny picture of the screen)
                }
                let (fg, weak) = if i == sel { (rivet_look::theme::selected_text(&v, v.strong_text_color()), rivet_look::theme::selected_weak(&v, v.weak_text_color())) } else { (v.strong_text_color(), v.weak_text_color()) };
                ui.painter().text(Pos2::new(r.left() + 46.0, r.top() + 15.0), Align2::LEFT_CENTER, title(&self.s.panels, i), ui_font(13.5), fg);
                ui.painter().text(Pos2::new(r.left() + 46.0, r.top() + 33.0), Align2::LEFT_CENTER, place(p), ui_font(11.5), weak);
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    ops.push(Op::Select(i));
                }
            }
            let words = ui.painter().layout_no_wrap(t!("set-panel-editor-new-panel-2").to_string(), ui_font(13.0), Color32::PLACEHOLDER).size().x;
            let (r, resp) = ui.allocate_exact_size(Vec2::new((words + 28.0).max(120.0), 48.0), Sense::click());
            let resp = resp.role(Role::Button, t!("set-panel-editor-new-panel"));
            let stroke = Stroke::new(1.0, if resp.hovered() { accent } else { mix(v.panel_fill, v.text_color(), 0.25) });
            ui.painter().rect_stroke(r, r_md(), stroke, egui::StrokeKind::Inside);
            ui.painter().text(r.center(), Align2::CENTER_CENTER, t!("set-panel-editor-new-panel-2"), ui_font(13.0), if resp.hovered() { v.strong_text_color() } else { v.text_color() });
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(t!("set-panel-editor-adds-a-panel-along-the-bottom-of-the-screen")).clicked() {
                ops.push(Op::AddPanel);
            }
        });
        ui.add_space(16.0);
        if let Some(note) = self.note_panel.clone() {
            ui.horizontal(|ui| {
                hint(ui, &note);
                if ui.small_button(t!("set-panel-editor-close")).clicked() {
                    self.note_panel = None;
                }
            });
            ui.add_space(10.0);
        }
        if n == 0 {
            hint(ui, t!("set-panel-editor-no-panels-add-one-to-put-the-clock-the-launcher"));
        } else {
            self.preview(ui, sel);
            ui.add_space(16.0);
            self.place_card(ui, sel, &mut ops);
            ui.add_space(20.0);
            self.zones(ui, sel, &mut ops);
            ui.add_space(20.0);
            if !self.s.settings_simple {
                self.groups_card(ui, sel);
                ui.add_space(20.0);
            }
            self.panel_look_section(ui, sel);
            if !self.s.settings_simple {
                self.handle_section(ui, sel);
            }
        }
        for op in ops {
            match op {
                Op::Select(i) => self.panel_sel = i,
                Op::AddPanel | Op::AddSub(_) => self.panel_sel = self.s.panels.len(),
                Op::Duplicate(_) => self.panel_sel = self.s.panels.len(),
                Op::MovePanel(i, by) => self.panel_sel = (i as i32 + by).clamp(0, n as i32 - 1) as usize,
                _ => {}
            }
            apply(&mut self.s.panels, op);
        }
        // Sub panels follow their hosts (edge, screen), whatever was changed above.
        self.s.tidy_panels();
    }

    /// A sub panel's handle: the tab shown past its panel while it's rolled up, where pausing
    /// the pointer opens it. (Only for one that opens that way.)
    fn handle_section(&mut self, ui: &mut egui::Ui, sel: usize) {
        let edge = self.s.panels[sel].edge;
        let colors = Roles::new(&self.look, &self.s);
        let surface = ui.visuals().panel_fill;
        let Some(sub) = self.s.panels[sel].sub.as_mut().filter(|s| s.reveal && !s.stay) else { return };
        ui.add_space(20.0);
        let h = &mut sub.handle;
        super::section(ui, "Handle", &mut |ui| {
            super::controls::master(ui, &mut h.show, t!("set-panel-editor-show-the-handle"));
            hint(ui, t!("set-panel-editor-shows-past-the-panel-while-the-sub-panel-is-roll"));
            super::controls::rule(ui);
            ui.add_enabled_ui(h.show, |ui| {
                rivet_look::prefs::grid(ui, &format!("shell-sub-handle-{sel}"), |ui| {
                    ui.label(t!("set-panel-editor-shape"));
                    segmented(ui, &mut h.shape, &crate::panels::HandleShape::all());
                    ui.end_row();
                    ui.label(t!("set-panel-editor-length"));
                    ui.add(egui::Slider::new(&mut h.length, crate::panels::HANDLE_LENGTH).suffix(format!(" {}", t!("set-panel-editor-pt")))).accessible_name(t!("set-panel-editor-length"));
                    ui.end_row();
                    ui.label(t!("set-panel-editor-thickness"));
                    ui.add(egui::Slider::new(&mut h.thick, crate::panels::HANDLE_THICK).suffix(format!(" {}", t!("set-panel-editor-pt")))).accessible_name(t!("set-panel-editor-thickness"));
                    ui.end_row();
                    ui.label(t!("set-panel-editor-placed"));
                    let names = if edge.vertical() { [t!("set-panel-editor-top"), t!("set-panel-editor-middle"), t!("set-panel-editor-bottom")] } else { [t!("set-panel-editor-left"), t!("set-panel-editor-center"), t!("set-panel-editor-right")] };
                    segmented(ui, &mut h.along, &[(Along::Start, names[0]), (Along::Center, names[1]), (Along::End, names[2])]);
                    ui.end_row();
                    ui.label(t!("set-panel-editor-from-the-panel"));
                    ui.add(egui::Slider::new(&mut h.offset, crate::panels::HANDLE_OFFSET).suffix(format!(" {}", t!("set-panel-editor-pt")))).accessible_name(t!("set-panel-editor-from-the-panel")).on_hover_text(t!("set-panel-editor-how-far-from-the-panels-bar-it-sits-below-zero-i"));
                    ui.end_row();
                    ui.label(t!("set-panel-editor-opacity"));
                    let mut pct = (h.opacity * 100.0).round();
                    if ui.add(egui::Slider::new(&mut pct, 15.0..=100.0).fixed_decimals(0).suffix("%")).accessible_name(t!("set-panel-editor-opacity")).changed() {
                        h.opacity = pct / 100.0;
                    }
                    ui.end_row();
                    ui.label(t!("set-panel-editor-color"));
                    // Surface: the panel's own colour (outlined, to show over anything).
                    use crate::style::Role;
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        if let Some(r) = super::look_opts::roles(ui, h.color.unwrap_or(Role::Surface), &Role::ALL, &colors, surface, h.show) {
                            h.color = Some(r).filter(|r| *r != Role::Surface);
                        }
                    });
                    ui.end_row();
                });
            });
        });
    }

    /// The chosen panel as it looks, over a strip of the desktop.
    fn preview(&mut self, ui: &mut egui::Ui, sel: usize) {
        let ctx = ui.ctx().clone();
        super::controls::preview_head(ui);
        // A drawer is shown on its own here: as a bar, not as the part that joins its host.
        let mut p = self.s.panels[sel].clone();
        if let Some(sub) = p.sub.as_mut() {
            sub.drawer = false;
        }
        p.lead = 0.0;
        let w = ui.available_width();
        let ph = p.height();
        let down = p.vertical();
        // Drawn as on a screen at least 1200 points wide, then shrunk to fit; a side panel, as
        // on a small screen (1024 by 640) at half its size.
        let (virt_w, scale) = if down { (1024.0f32.min(w / 0.5), 0.5) } else { (w.max(1200.0), w / w.max(1200.0)) };
        let back_h = if down { 640.0 * scale + 10.0 } else { (ph + 34.0) * scale + 10.0 };
        let (r, _) = ui.allocate_exact_size(Vec2::new(virt_w * scale, back_h), Sense::hover());
        super::controls::preview_edge(ui, r);
        backdrop(ui, r);
        let kit = self.preview_kit.get_or_insert_with(|| crate::ui::Kit::new(self.shot.is_none()));
        kit.begin(&ctx, &self.s);
        let status = crate::shot::demo_status();
        let extra = crate::ui::Extra { notes: crate::shot::demo_notes(), notifying: true, user: String::new(), ..Default::default() };
        let mut acts = Vec::new();
        // The panel on its own layer, scaled down onto the preview.
        let layer = LayerId::new(ui.layer_id().order, Id::unique("shell-panel-preview"));
        let y = if p.edge == Edge::Bottom { (back_h - 10.0) / scale - ph } else { 0.0 };
        let virt = match p.edge {
            Edge::Left => Rect::from_min_size(Pos2::new(5.0 / scale, 5.0 / scale), Vec2::new(ph, 640.0)),
            Edge::Right => Rect::from_min_size(Pos2::new(virt_w - 5.0 / scale - ph, 5.0 / scale), Vec2::new(ph, 640.0)),
            _ => Rect::from_min_size(Pos2::new(0.0, y + 5.0 / scale), Vec2::new(virt_w, ph)),
        };
        // The whole list, as its sub panels' buttons need the sub panels to be there.
        let mut s = self.s.clone();
        s.panels[sel] = p.clone();
        let mut m = crate::ui::Model { s: &s, status: &status, extra: &extra, apps: &self.apps, compositor: crate::sys::Compositor::Niri, output: "", acts: &mut acts };
        let mut child = ui.new_child(egui::UiBuilder::new().layer_id(layer).max_rect(virt));
        // Clipped to the preview and to what the page shows of it (in the layer's own, unscaled points).
        let shown = r.intersect(ui.clip_rect());
        child.set_clip_rect(Rect::from_min_max(((shown.min - r.min) / scale).to_pos2(), ((shown.max - r.min) / scale).to_pos2()));
        ctx.set_transform_layer(layer, egui::emath::TSTransform::new(r.min.to_vec2(), scale));
        ctx.set_sublayer(ui.layer_id(), layer);
        crate::bar::panel(&mut child, &mut m, kit, sel);
    }

    /// Where the panel goes: its edge, style and screen; and the panel's own buttons.
    fn place_card(&mut self, ui: &mut egui::Ui, sel: usize, ops: &mut Vec<Op>) {
        let fill = ui.visuals().faint_bg_color;
        let n = self.s.panels.len();
        let screens = self.screens.clone();
        // The panels a sub panel can be attached to.
        let hosts: Vec<(usize, String)> = self.s.panels.iter().enumerate().filter(|(_, p)| p.sub.is_none()).map(|(i, p)| (i, t!("set-panel-editor-panel-n-edge", n = (i + 1).to_string(), edge = p.edge.label()))).collect();
        let is_sub = self.s.panels[sel].sub.is_some();
        let row_note = row_hint(&self.s.panels, sel);
        let simple = self.s.settings_simple;
        egui::Frame::NONE.fill(fill).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(20, 18)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            super::on_card(ui.visuals_mut(), fill);
            // In a narrow window each name sits over its control, and choices that are wider
            // than the card go on to another row, so the page is never wider than the window.
            let width = ui.available_width();
            let narrow = width < NARROW_CARD;
            let fit = if narrow { width } else { f32::INFINITY };
            let caption = |ui: &mut egui::Ui, text: &str| {
                ui.label(text);
                if narrow {
                    ui.end_row();
                }
            };
            let p = &mut self.s.panels[sel];
            let mut no_host = false;
            rivet_look::prefs::grid(ui, &format!("shell-panel-where-{sel}"), |ui| {
                if let Some(sub) = p.sub.as_mut() {
                    caption(ui, t!("set-panel-editor-name"));
                    // Typed into a copy, and taken when it's done (its button follows the name).
                    let id = Id::unique(("shell-sub-name", sel));
                    let mut name = ui.ctx().data(|d| d.get_temp::<String>(id)).unwrap_or_else(|| sub.name.clone());
                    let resp = ui.add(egui::TextEdit::singleline(&mut name).desired_width(200.0)).accessible_name(t!("set-panel-editor-name"));
                    if resp.lost_focus() {
                        ui.ctx().data_mut(|d| d.remove::<String>(id));
                        if name != sub.name {
                            ops.push(Op::RenameSub(sel, name));
                        }
                    } else if resp.has_focus() {
                        ui.ctx().data_mut(|d| d.insert_temp(id, name));
                    }
                    ui.end_row();
                    caption(ui, t!("set-panel-editor-attached-to"));
                    let shown = sub.host.and_then(|h| hosts.iter().find(|x| x.0 == h)).map(|x| x.1.clone()).unwrap_or_else(|| "No Panel".into());
                    egui::ComboBox::from_id_salt(("shell-sub-host", sel))
                        .selected_text(shown)
                        .width(200.0)
                        .show_ui(ui, |ui| {
                            for (i, name) in &hosts {
                                ui.selectable_value(&mut sub.host, Some(*i), name);
                            }
                        })
                        .response
                        .accessible_name(t!("set-panel-editor-attached-to"));
                    ui.end_row();
                    no_host = sub.host.is_none();
                } else {
                    caption(ui, t!("set-panel-editor-position"));
                    segmented_rows(ui, &mut p.edge, &[(Edge::Top, t!("set-panel-editor-top")), (Edge::Bottom, t!("set-panel-editor-bottom")), (Edge::Left, t!("set-panel-editor-left")), (Edge::Right, t!("set-panel-editor-right"))], fit);
                    ui.end_row();
                }
                caption(ui, t!("set-panel-editor-shape"));
                let mut shape = (p.floating, p.islands);
                let shapes: &[((bool, bool), &str)] = &[((true, false), t!("set-panel-editor-floating")), ((false, false), t!("set-panel-editor-edge-to-edge")), ((true, true), t!("set-panel-editor-islands"))];
                segmented_rows(ui, &mut shape, if is_sub { &shapes[..2] } else { shapes }, fit);
                (p.floating, p.islands) = shape;
                ui.end_row();
                if p.islands {
                    if !narrow {
                        ui.label("");
                    }
                    hint(ui, t!("set-panel-editor-each-group-floats-as-its-own-pill-and-clicks-bet"));
                    ui.end_row();
                }
                if !is_sub {
                    caption(ui, t!("set-panel-editor-screen"));
                    egui::ComboBox::from_id_salt(("shell-panel-screen", sel))
                        .selected_text(if p.screen.is_empty() { t!("set-panel-editor-every-screen-2").to_string() } else { p.screen.clone() })
                        .width(200.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut p.screen, String::new(), t!("set-panel-editor-every-screen-2"));
                            let mut names = screens.clone();
                            if !p.screen.is_empty() && !names.contains(&p.screen) {
                                names.push(p.screen.clone());
                            }
                            for s in names {
                                ui.selectable_value(&mut p.screen, s.clone(), s);
                            }
                        })
                        .response
                        .accessible_name(t!("set-panel-editor-screen"));
                    ui.end_row();
                }
                if simple {
                    caption(ui, t!("set-panel-editor-length"));
                    if let Some(i) = super::presets::row_within(ui, &super::presets::LENGTHS, super::presets::length(p), fit) {
                        super::presets::set_length(p, i);
                    }
                    ui.end_row();
                } else {
                    caption(ui, t!("set-panel-editor-length"));
                    let length = |ui: &mut egui::Ui| {
                        let mut fit = p.fits();
                        let mut len = p.length.clamp(MIN_LENGTH, 100);
                        if !fit && ui.add(egui::Slider::new(&mut len, MIN_LENGTH..=100).suffix("%")).accessible_name(t!("set-panel-editor-length")).on_hover_text(t!("set-panel-editor-how-much-of", side = if p.vertical() { "height" } else { "width" })).changed() {
                            p.length = len;
                        }
                        if super::controls::switch(ui, &mut fit, t!("set-panel-editor-fit")).on_hover_text(t!("set-panel-editor-as-long-as-its-items-need")).changed() {
                            p.length = if fit { crate::panels::FIT } else { 30 };
                        }
                    };
                    // The switch goes under the slider where they don't fit side by side.
                    if narrow {
                        ui.vertical(length);
                    } else {
                        ui.horizontal(length);
                    }
                    ui.end_row();
                }
                if p.length < 100 && !simple {
                    caption(ui, t!("set-panel-editor-placed"));
                    let names = if p.vertical() { [t!("set-panel-editor-top"), t!("set-panel-editor-middle"), t!("set-panel-editor-bottom")] } else { [t!("set-panel-editor-left"), t!("set-panel-editor-center"), t!("set-panel-editor-right")] };
                    segmented_rows(ui, &mut p.along, &[(Along::Start, names[0]), (Along::Center, names[1]), (Along::End, names[2])], fit);
                    ui.end_row();
                }
                if !is_sub {
                    caption(ui, t!("set-panel-editor-hide"));
                    segmented_rows(ui, &mut p.hide, &[(DockHide::Never, t!("set-panel-editor-never")), (DockHide::Auto, t!("set-panel-editor-auto-hide")), (DockHide::Smart, t!("set-panel-editor-smart-hide"))], fit);
                    ui.end_row();
                }
            });
            if no_host {
                ui.add_space(4.0);
                hint(ui, t!("set-panel-editor-this-sub-panel-isnt-attached-to-a-panel-so-it-do"));
            } else if let Some(h) = &row_note {
                ui.add_space(4.0);
                hint(ui, h);
            }
            let edge = p.edge;
            if let Some(sub) = p.sub.as_mut() {
                super::controls::rule(ui);
                super::controls::subhead(ui, t!("set-panel-editor-opening"));
                rivet_look::prefs::grid(ui, &format!("shell-sub-open-{sel}"), |ui| {
                    caption(ui, t!("set-panel-editor-when-opened"));
                    let was = sub.stay;
                    segmented_rows(ui, &mut sub.stay, &[(false, t!("set-panel-editor-rolls-back-up")), (true, t!("set-panel-editor-stays-open"))], fit);
                    if sub.stay != was {
                        // Left open from now, or back to rolling up.
                        sub.open = sub.stay;
                    }
                    ui.end_row();
                    if !sub.stay {
                        caption(ui, t!("set-panel-editor-rolls-up-after"));
                        ui.add(egui::Slider::new(&mut sub.secs, crate::panels::SUB_SECS).step_by(0.5).suffix(" s")).accessible_name(t!("set-panel-editor-rolls-up-after")).on_hover_text(t!("set-panel-editor-how-long-it-stays-once-the-pointer-leaves-it"));
                        ui.end_row();
                    }
                });
                ui.add_space(6.0);
                if sub.stay {
                    hint(ui, t!("set-panel-editor-it-stays-open-keeping-its-room-from-windows-unti"));
                } else {
                    super::controls::switch(ui, &mut sub.reveal, t!("set-panel-editor-open-when-the-pointer-pauses", edge = edge.name())).on_hover_text(t!("set-panel-editor-pause-on-that-edge-of-the-panel-or-on-the-small"));
                }
                super::controls::switch(ui, &mut sub.drawer, t!("set-panel-editor-join-it-to-the-panel-like-a-drawer-pulled-out-of"));
                ui.add_enabled_ui(!sub.drawer, |ui| {
                    let mut fit = sub.fit || sub.drawer;
                    if super::controls::switch(ui, &mut fit, t!("set-panel-editor-match-the-panels-length-and-place")).changed() {
                        sub.fit = fit;
                    }
                });
                super::controls::rule(ui);
                super::controls::subhead(ui, t!("set-panel-editor-key"));
                hint(ui, t!("set-panel-editor-bind-this-in-your-compositors-settings"));
                ui.add_space(4.0);
                super::controls::command(ui, t!("set-panel-editor-open-or-close-it"), &format!("rivet-shell msg subpanel {}", sub.name));
            } else {
                let edge = p.edge.name();
                let about = match p.hide {
                    DockHide::Never => String::new(),
                    DockHide::Auto => t!("set-panel-editor-slides-away", edge = edge),
                    DockHide::Smart if super::knows_windows() => t!("set-panel-editor-smart-hide-about", edge = edge),
                    DockHide::Smart => t!("set-panel-editor-smart-hide-needs-niri-hyprland-or-mango-here-it").to_string(),
                };
                if !about.is_empty() {
                    ui.add_space(4.0);
                    hint(ui, &about);
                }
            }
            super::controls::rule(ui);
            let layout = egui::Layout::left_to_right(egui::Align::Center).with_main_wrap(narrow);
            ui.allocate_ui_with_layout(Vec2::new(width, 0.0), layout, |ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(8.0);
                use super::controls::{Icon, button};
                if !is_sub && !simple && button(ui, Icon::Layers, t!("set-panel-editor-add-sub-panel")).on_hover_text(t!("set-panel-editor-a-panel-that-rolls-out-from-under-this-one-when")).clicked() {
                    ops.push(Op::AddSub(sel));
                }
                if button(ui, Icon::Copy, t!("set-panel-editor-duplicate")).clicked() {
                    ops.push(Op::Duplicate(sel));
                }
                if n > 1 {
                    if ui.add_enabled_ui(sel > 0, |ui| button(ui, Icon::Back, t!("set-panel-editor-move-earlier"))).inner.on_hover_text(t!("set-panel-editor-panels-on-the-same-edge-stack-earlier-ones-sit-c")).clicked() {
                        ops.push(Op::MovePanel(sel, -1));
                    }
                    if ui.add_enabled_ui(sel + 1 < n, |ui| button(ui, Icon::Forward, t!("set-panel-editor-move-later"))).inner.clicked() {
                        ops.push(Op::MovePanel(sel, 1));
                    }
                }
                let mut remove = |ui: &mut egui::Ui| {
                    if super::controls::danger(ui, if is_sub { t!("set-panel-editor-remove-sub-panel") } else { t!("set-panel-editor-remove-panel") }).clicked() {
                        ops.push(Op::RemovePanel(sel));
                    }
                };
                if narrow {
                    remove(ui);
                } else {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), remove);
                }
            });
        });
    }

    /// The three zones as columns of items: drag to reorder or move between them.
    fn zones(&mut self, ui: &mut egui::Ui, sel: usize, ops: &mut Vec<Op>) {
        let ctx = ui.ctx().clone();
        let v = ui.visuals().clone();
        let accent = v.selection.bg_fill;
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(t!("set-panel-editor-items")).strong().size(14.5 * rivet_look::fonts::scale()));
            ui.label(egui::RichText::new(t!("set-panel-editor-drag-to-reorder-or-move-between-zones")).color(v.weak_text_color()).size(12.0 * rivet_look::fonts::scale()));
        });
        ui.add_space(6.0);
        let held = egui::DragAndDrop::payload::<Held>(&ctx).map(|h| *h);
        let pointer = ctx.pointer_latest_pos();
        let released = ctx.input(|i| i.pointer.any_released());
        let panel = self.s.panels[sel].clone();
        let all_panels = self.s.panels.clone();
        let gap = 10.0;
        // Side by side while each has room for its items' names; else one under another.
        let widths = zone_widths(ui, &panel, ui.available_width() - gap * 2.0);
        let stacked = widths.is_none();
        let full = ui.available_width();
        let colors = Roles::new(&self.look, &self.s);
        let enabled_plugins = self.s.plugins.clone();
        let settings = &mut self.s;
        // Checks: RIVET_SHELL_ITEM_OPTS=volume opens that item's options.
        // A search opens an item's options once.
        let force_open = self.shot.as_ref().and_then(|_| std::env::var("RIVET_SHELL_ITEM_OPTS").ok()).or_else(|| self.open_item.take());
        let shot_add = self.shot.is_some() && std::env::var("RIVET_SHELL_ADD_ITEM").is_ok_and(|v| v == "1");
        let layout = if stacked { egui::Layout::top_down(egui::Align::Min) } else { egui::Layout::left_to_right(egui::Align::Min) };
        ui.with_layout(layout, |ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(gap);
            for (z, zone) in zones(panel.vertical()).iter().enumerate() {
                let col_w = widths.map_or(full, |w| w[z]);
                ui.allocate_ui_with_layout(Vec2::new(col_w, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.set_width(col_w);
                    let fr = egui::Frame::NONE.fill(v.faint_bg_color).corner_radius(r_lg()).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
                        ui.set_width(col_w - 20.0);
                        ui.spacing_mut().item_spacing.y = 6.0;
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(*zone).strong());
                            ui.label(egui::RichText::new(panel.zones[z].len().to_string()).color(v.weak_text_color()).size(12.0 * rivet_look::fonts::scale()));
                        });
                        let mut rows: Vec<Rect> = Vec::new();
                        let zones = panel.zones.len();
                        for (k, id) in panel.zones[z].iter().enumerate() {
                            let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW), Sense::hover());
                            // Keyed by the item (and which copy, for spacers), so the keyboard stays
                            // on it as it moves.
                            let nth = panel.zones.iter().flatten().take_while(|x| !std::ptr::eq(*x, id)).filter(|x| *x == id).count();
                            let row_id = Id::unique(("panel-item", sel, id.as_str(), nth));
                            // Alt and an arrow key move the item that has the keyboard: up and down
                            // in its zone, left and right to the end of the zone beside.
                            if ui.memory(|m| m.has_focus(row_id)) {
                                let alt = egui::Modifiers::ALT;
                                let to = ui.input_mut(|i| {
                                    if i.consume_key(alt, egui::Key::ArrowUp) {
                                        k.checked_sub(1).map(|t| (z, t))
                                    } else if i.consume_key(alt, egui::Key::ArrowDown) {
                                        (k + 1 < panel.zones[z].len()).then_some((z, k + 2))
                                    } else if i.consume_key(alt, egui::Key::ArrowLeft) {
                                        z.checked_sub(1).map(|t| (t, panel.zones[t].len()))
                                    } else if i.consume_key(alt, egui::Key::ArrowRight) {
                                        (z + 1 < zones).then_some((z + 1, panel.zones[z + 1].len()))
                                    } else {
                                        None
                                    }
                                });
                                if let Some(to) = to {
                                    ops.push(Op::MoveItem(sel, (z, k), to));
                                }
                            }
                            let resp = ui.interact(r, row_id, Sense::click_and_drag()).role(Role::ListBoxOption, label(id)).described(t!("set-displays-alt-and-arrows-move-it"));
                            rows.push(r);
                            resp.dnd_set_drag_payload(Held(z, k));
                            let me = held == Some(Held(z, k));
                            let draw = |p: &egui::Painter, r: Rect, lifted: bool| {
                                let fill = if lifted { mix(v.panel_fill, accent, 0.18) } else { v.panel_fill };
                                p.rect_filled(r, r_md(), fill);
                                if lifted {
                                    p.rect_stroke(r, r_md(), Stroke::new(1.0, accent), egui::StrokeKind::Inside);
                                }
                                // The grip.
                                for (dx, dy) in [(0.0, -4.0), (0.0, 0.0), (0.0, 4.0), (4.0, -4.0), (4.0, 0.0), (4.0, 4.0)] {
                                    p.circle_filled(Pos2::new(r.left() + 10.0 + dx, r.center().y + dy), 1.2, v.weak_text_color());
                                }
                                glyph::item(p, id, Pos2::new(r.left() + 34.0, r.center().y), v.text_color(), accent, settings.quick_icon);
                                // The name has the room the buttons that always show leave it: a
                                // spacer's size, the anchor, the group's chip, the options' gear.
                                let kept = kept(&panel, z, id);
                                // A word longer than the room makes the name a little smaller,
                                // rather than broken in the middle of the word.
                                let name = label(id);
                                let room = r.width() - 52.0 - kept;
                                let longest = name.split_whitespace().map(|w| p.layout_no_wrap(w.to_string(), ui_font(13.0), v.text_color()).size().x).fold(0.0, f32::max);
                                let size = if longest > room { (13.0 * room / longest).max(10.0) } else { 13.0 };
                                let g = crate::ui::wrapped(p, &name, ui_font(size), v.text_color(), room, 2);
                                let at = Pos2::new(r.left() + 52.0, r.center().y - g.size().y / 2.0);
                                // The rest show while the row is pointed at, over the end of a long
                                // name, which stops short of them.
                                let shown = if z == 1 { 108.0 } else { 82.0 };
                                if !lifted && kept < shown && pointer.is_some_and(|x| r.contains(x)) {
                                    let room = Rect::from_min_max(r.min, Pos2::new(r.right() - shown, r.bottom()));
                                    p.with_clip_rect(room.intersect(p.clip_rect())).galley(at, g, v.text_color());
                                } else {
                                    p.galley(at, g, v.text_color());
                                }
                            };
                            if me {
                                // Its place stays as a gap; the row follows the pointer.
                                ui.painter().rect_stroke(r, r_md(), Stroke::new(1.0, mix(v.faint_bg_color, v.text_color(), 0.2)), egui::StrokeKind::Inside);
                                if let Some(pos) = pointer {
                                    let lp = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::unique("shell-item-drag")));
                                    draw(&lp, Rect::from_center_size(pos, r.size()), true);
                                }
                                ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
                                continue;
                            }
                            draw(ui.painter(), r, false);
                            let size = crate::panels::spacer(id);
                            let tip = ITEMS.iter().find(|x| x.0 == id || (size.is_some() && x.0 == "spacer")).map(|x| crate::word(&format!("item-{}-about", x.0), x.2)).unwrap_or(if id.starts_with("sub:") {
                                t!("set-panel-editor-opens-this-sub-panel")
                            } else {
                                t!("set-panel-editor-not-part-of-the-shell-yet")
                            });
                            // Remove, and the item's options (a gear) when it has some, on the right.
                            let xr = Rect::from_center_size(Pos2::new(r.right() - 16.0, r.center().y), Vec2::splat(24.0));
                            let x_resp = ui.interact(xr, ui.scope_id().with(("item-x", z, k)), Sense::click()).role(Role::Button, t!("set-panel-editor-remove-item", item = label(id)));
                            if resp.hovered() || x_resp.hovered() {
                                if x_resp.hovered() {
                                    ui.painter().circle_filled(xr.center(), 11.0, mix(v.panel_fill, v.text_color(), 0.12));
                                }
                                glyph::x(ui.painter(), xr.center(), 4.0, v.weak_text_color());
                            }
                            let x_hot = x_resp.hovered();
                            if x_resp.on_hover_text(t!("set-panel-editor-remove-from-the-panel")).clicked() {
                                ops.push(Op::RemoveItem(sel, z, k));
                            }
                            // A spacer: its size, in the row.
                            if let Some(n) = size {
                                let mut to = n;
                                let dr = Rect::from_center_size(xr.center() - Vec2::new(50.0, 0.0), Vec2::new(60.0, 22.0));
                                // (In a child, so the rows below keep their places.)
                                let mut at = ui.new_child(egui::UiBuilder::new().max_rect(dr).layout(egui::Layout::centered_and_justified(egui::Direction::LeftToRight)));
                                if at.add(egui::DragValue::new(&mut to).range(crate::panels::SPACER).suffix(format!(" {}", t!("set-panel-editor-pt"))).speed(1.0)).on_hover_text(t!("set-panel-editor-width-drag-or-click-to-type-a-value")).changed() {
                                    ops.push(Op::SetItem(sel, z, k, format!("spacer:{to}")));
                                }
                                resp.on_hover_cursor(egui::CursorIcon::Grab).on_hover_text(tip);
                                continue;
                            }
                            let has_opts = super::item_opts::has_options(id);
                            if has_opts {
                                let open = force_open.as_deref() == Some(id.as_str());
                                super::item_opts::gear(ui, xr.center() - Vec2::new(26.0, 0.0), (z, k), id, settings, accent, open);
                            }
                            // Its group: a chip with the group's number in its colours; a ring
                            // while the row is pointed at, to put it in one.
                            let gr = Rect::from_center_size(xr.center() - Vec2::new(52.0, 0.0), Vec2::splat(24.0));
                            let g_resp = ui.interact(gr, ui.scope_id().with(("item-group", z, k)), Sense::click()).role(Role::Button, t!("set-panel-editor-group-of", item = label(id)));
                            let mine = panel.group_of(id);
                            match mine.and_then(|g| panel.groups.get(g).map(|x| (g, x))) {
                                Some((g, group)) => {
                                    let (bg, fg) = swatch(group, &colors, &v);
                                    ui.painter().circle_filled(gr.center(), 9.5, bg);
                                    ui.painter().circle_stroke(gr.center(), 9.5, Stroke::new(1.0, mix(bg, v.text_color(), if g_resp.hovered() { 0.6 } else { 0.25 })));
                                    ui.painter().text(gr.center(), Align2::CENTER_CENTER, (g + 1).to_string(), ui_font(11.0), fg);
                                }
                                None if resp.hovered() || x_hot || g_resp.hovered() => {
                                    let col = if g_resp.hovered() { v.text_color() } else { v.weak_text_color() };
                                    ui.painter().circle_stroke(gr.center(), 8.0, Stroke::new(1.2, col));
                                    ui.painter().circle_filled(gr.center(), 2.0, col);
                                }
                                None => {}
                            }
                            let group_tip = match mine {
                                Some(g) => t!("set-panel-editor-in-group", n = (g + 1).to_string()),
                                None => t!("set-panel-editor-put-in-a-group").to_string(),
                            };
                            let g_resp = g_resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(group_tip);
                            // In the center: the anchor, a pin that keeps this item in the middle.
                            if z == 1 {
                                let ar = Rect::from_center_size(gr.center() - Vec2::new(26.0, 0.0), Vec2::splat(24.0));
                                let on = panel.anchor == *id;
                                let a_resp = ui.interact(ar, ui.scope_id().with(("item-anchor", z, k)), Sense::click()).role(Role::CheckBox, t!("set-panel-editor-anchor-item", item = label(id))).selected(on);
                                if on || resp.hovered() || x_hot || g_resp.hovered() || a_resp.hovered() {
                                    if a_resp.hovered() {
                                        ui.painter().circle_filled(ar.center(), 11.0, mix(v.panel_fill, v.text_color(), 0.12));
                                    }
                                    let col = if on {
                                        accent
                                    } else if a_resp.hovered() {
                                        v.text_color()
                                    } else {
                                        v.weak_text_color()
                                    };
                                    glyph::pin(ui.painter(), ar.center(), col, on);
                                }
                                let tip = if on { t!("set-panel-editor-anchored-in-the-middle") } else { t!("set-panel-editor-anchor-in-the-middle") };
                                if a_resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip).clicked() {
                                    ops.push(Op::Anchor(sel, if on { String::new() } else { id.clone() }));
                                }
                            }
                            egui::Popup::menu(&g_resp).show(|ui| {
                                ui.set_min_width(150.0);
                                for (g, group) in panel.groups.iter().enumerate() {
                                    let names = group.items.iter().filter(|i| *i != id).map(|i| label(i)).collect::<Vec<_>>().join(", ");
                                    let text = if names.is_empty() { t!("set-panel-editor-group-n", n = (g + 1).to_string()) } else { t!("set-panel-editor-group-n-names", n = (g + 1).to_string(), names = names.as_str()) };
                                    if ui.selectable_label(mine == Some(g), text).clicked() {
                                        ops.push(Op::Group(sel, id.clone(), Some(g)));
                                        ui.close();
                                    }
                                }
                                if super::controls::button(ui, super::controls::Icon::Plus, t!("set-panel-editor-new-group")).clicked() {
                                    ops.push(Op::NewGroup(sel, id.clone()));
                                    ui.close();
                                }
                                if mine.is_some() && super::controls::button(ui, super::controls::Icon::Off, t!("set-panel-editor-remove-from-group")).clicked() {
                                    ops.push(Op::Group(sel, id.clone(), None));
                                    ui.close();
                                }
                            });
                            resp.on_hover_cursor(egui::CursorIcon::Grab).on_hover_text(tip);
                        }
                        if panel.zones[z].is_empty() {
                            let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW), Sense::hover());
                            ui.painter().rect_stroke(r, r_md(), Stroke::new(1.0, mix(v.faint_bg_color, v.text_color(), 0.18)), egui::StrokeKind::Inside);
                            ui.painter().text(r.center(), Align2::CENTER_CENTER, t!("set-panel-editor-empty-drop-items-here"), ui_font(12.0), v.weak_text_color());
                            rows.push(Rect::NOTHING);
                        }
                        // Add.
                        let add = ui.add_sized([ui.available_width(), 30.0], egui::Button::new(t!("set-panel-editor-add-item")));
                        // Checks: RIVET_SHELL_ADD_ITEM=1 opens the first zone's.
                        let mut menu = egui::Popup::menu(&add).width(ADD_W + 16.0);
                        if z == 0 && shot_add {
                            menu = menu.open_memory(Some(egui::SetOpenCommand::Bool(true)));
                        }
                        menu.show(|ui| {
                            ui.set_width(ADD_W + 16.0);
                            ui.spacing_mut().item_spacing.y = 2.0;
                            // One choice: its symbol, its name and a line about it, both kept
                            // inside the row (the whole line shows on hover).
                            let choice = |ui: &mut egui::Ui, id: &str, name: &str, what: &str, on: bool| -> bool {
                                let w = ui.available_width();
                                let (r, resp) = ui.allocate_exact_size(Vec2::new(w, 44.0), if on { Sense::hover() } else { Sense::click() });
                                if !ui.is_rect_visible(r) {
                                    return false;
                                }
                                if !on && resp.hovered() {
                                    ui.painter().rect_filled(r, r_sm(), mix(v.panel_fill, v.text_color(), 0.09));
                                }
                                let col = if on { v.weak_text_color().gamma_multiply(0.6) } else { v.text_color() };
                                let c = Pos2::new(r.left() + 22.0, r.center().y);
                                ui.painter().circle_filled(c, 14.0, mix(v.panel_fill, if on { v.text_color() } else { accent }, if on { 0.05 } else { 0.14 }));
                                glyph::item(ui.painter(), id, c, col, if on { col } else { accent }, settings.quick_icon);
                                // "Added" at the row's end, for the ones on the panel.
                                let end = if on {
                                    let g = ui.painter().layout_no_wrap(t!("set-panel-editor-added").into(), ui_font(11.0), v.weak_text_color());
                                    let at = Pos2::new(r.right() - 10.0 - g.size().x, r.center().y - g.size().y / 2.0);
                                    let left = at.x;
                                    ui.painter().galley(at, g, v.weak_text_color());
                                    left - 8.0
                                } else {
                                    r.right() - 10.0
                                };
                                let x = r.left() + 46.0;
                                let g = crate::ui::one_line(ui.painter(), name, ui_font(13.0), col, end - x);
                                ui.painter().galley(Pos2::new(x, r.top() + 13.0 - g.size().y / 2.0), g, col);
                                let sub = if on { v.weak_text_color().gamma_multiply(0.7) } else { v.weak_text_color() };
                                let g = crate::ui::one_line(ui.painter(), what, ui_font(11.5), sub, end - x);
                                let cut = g.elided;
                                ui.painter().galley(Pos2::new(x, r.top() + 31.0 - g.size().y / 2.0), g, sub);
                                let resp = if cut { resp.on_hover_text(what) } else { resp };
                                !on && resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
                            };
                            let room = (ui.ctx().content_rect().height() - 120.0).clamp(180.0, 460.0);
                            egui::ScrollArea::vertical().max_height(room).auto_shrink([false, true]).show(ui, |ui| {
                                ui.set_width(ADD_W);
                                // The ones that can be added first, then the ones already on the panel.
                                let plugins = crate::plugins::found_cached();
                                for added in [false, true] {
                                    let mut any = false;
                                    let mut head = |ui: &mut egui::Ui| {
                                        if added && !std::mem::replace(&mut any, true) {
                                            ui.add_space(6.0);
                                            ui.label(egui::RichText::new(t!("set-panel-editor-on-this-panel")).font(ui_font(10.5)).extra_letter_spacing(0.8).color(v.weak_text_color()));
                                        }
                                    };
                                    for (id, name, what) in ITEMS {
                                        // A panel takes as many spacers as wanted.
                                        let on = *id != "spacer" && panel.has(id);
                                        if on != added {
                                            continue;
                                        }
                                        head(ui);
                                        let (name, what) = (crate::word(&format!("item-{id}"), name), crate::word(&format!("item-{id}-about"), what));
                                        if choice(ui, id, name, what, on) {
                                            ops.push(Op::AddItem(sel, z, if *id == "spacer" { "spacer:16".to_string() } else { id.to_string() }));
                                            ui.close();
                                        }
                                    }
                                    // Sub panels' buttons (not on the sub panel itself).
                                    for (i, sub) in all_panels.iter().enumerate().filter_map(|(i, p)| Some((i, p.sub.as_ref()?))) {
                                        let id = sub.item();
                                        if i == sel || panel.has(&id) != added {
                                            continue;
                                        }
                                        head(ui);
                                        if choice(ui, &id, &sub.name, t!("set-panel-editor-opens-this-sub-panel-right-click-it-to-keep-the"), added) {
                                            ops.push(Op::AddItem(sel, z, id));
                                            ui.close();
                                        }
                                    }
                                    // The plugins turned on (Settings, Plugins), after the shell's own.
                                    for m in plugins.iter().filter(|m| enabled_plugins.contains(&m.id)) {
                                        let id = format!("plugin:{}", m.id);
                                        if panel.has(&id) != added {
                                            continue;
                                        }
                                        head(ui);
                                        let what = if m.description.is_empty() { t!("set-panel-editor-a-plugin") } else { m.description.as_str() };
                                        if choice(ui, &id, &m.name, what, added) {
                                            ops.push(Op::AddItem(sel, z, id));
                                            ui.close();
                                        }
                                    }
                                }
                            });
                        });
                        rows
                    });
                    // Dropping into this column: where among its rows.
                    let rows = fr.inner;
                    let area = fr.response.rect;
                    if let (Some(h), Some(pos)) = (held, pointer)
                        && area.contains(pos)
                    {
                        let at = rows.iter().filter(|r| r.is_positive() && r.center().y < pos.y).count();
                        let y = match rows.get(at) {
                            Some(r) if r.is_positive() => r.top() - 3.0,
                            _ => rows.iter().rev().find(|r| r.is_positive()).map(|r| r.bottom() + 3.0).unwrap_or(area.top() + 40.0),
                        };
                        ui.painter().line_segment([Pos2::new(area.left() + 10.0, y), Pos2::new(area.right() - 10.0, y)], Stroke::new(2.5, accent));
                        if released {
                            egui::DragAndDrop::clear_payload(&ctx);
                            ops.push(Op::MoveItem(sel, (h.0, h.1), (z, at)));
                        }
                    }
                });
            }
        });
        ui.add_space(14.0);
        hint(ui, t!("set-panel-editor-items-that-dont-fit-are-hidden-from-the-middle-o"));
    }
}

/// The room on an item's row that the buttons that always show take from its name: a spacer's
/// size, the anchor, the group's chip, the options' gear.
fn kept(panel: &PanelCfg, z: usize, id: &str) -> f32 {
    if crate::panels::spacer(id).is_some() {
        100.0
    } else if z == 1 && panel.anchor == id {
        108.0
    } else if panel.group_of(id).is_some() {
        82.0
    } else if super::item_opts::has_options(id) {
        56.0
    } else {
        8.0
    }
}

/// How wide each zone's column is, side by side in `room`: thirds, or more for a zone whose
/// items' names need it to be read whole. None when they don't all fit, and go one under another.
fn zone_widths(ui: &egui::Ui, panel: &PanelCfg, room: f32) -> Option<[f32; 3]> {
    let wide = |s: &str| ui.painter().layout_no_wrap(s.to_string(), ui_font(13.0), Color32::PLACEHOLDER).size().x;
    let need: [f32; 3] = std::array::from_fn(|z| {
        panel.zones[z].iter().fold(NARROW_ZONE, |most, id| {
            // A name takes two lines at most, broken between words.
            let name = label(id);
            let longest = name.split_whitespace().map(wide).fold(0.0, f32::max);
            most.max(72.0 + kept(panel, z, id) + longest.max(wide(&name) / 2.0 + 8.0))
        })
    });
    let third = room / 3.0;
    if need.iter().all(|n| *n <= third) {
        return Some([third; 3]);
    }
    let spare = (room - need.iter().sum::<f32>()) / 3.0;
    (spare >= 0.0).then(|| need.map(|n| n + spare))
}

/// A group's colours as its chip and card show them: background (the panel's own when it has
/// none) and text.
fn swatch(g: &Group, colors: &Roles, v: &egui::Visuals) -> (Color32, Color32) {
    let paint = |p: Paint| match p {
        Paint::Auto => None,
        Paint::Role(r) => Some(colors.get(r, v.panel_fill)),
        Paint::Custom([r, g, b]) => Some(Color32::from_rgb(r, g, b)),
    };
    let soft = mix(v.panel_fill, v.text_color(), 0.14);
    let bg = g.bg.map(|p| mix(v.panel_fill, paint(p).unwrap_or(soft), g.opacity)).unwrap_or(v.panel_fill);
    let solid = g.bg.is_some_and(|p| p != Paint::Auto);
    (bg, paint(g.fg).unwrap_or(if solid { crate::ui::on(bg) } else { v.text_color() }))
}

/// A group's colour: the worded choices ("None" for a background, then `auto`, what leaving it to
/// the shell is called here), and one button for a colour of its own. It shows the colour chosen
/// and opens the palette's roles to pick from, with a picker for any other below them.
fn paints(ui: &mut egui::Ui, id: (usize, usize, &str), value: &mut Option<Paint>, with_none: bool, auto: &str, colors: &Roles) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        if with_none && ui.selectable_label(value.is_none(), t!("set-panel-editor-none")).clicked() {
            *value = None;
        }
        if ui.selectable_label(*value == Some(Paint::Auto), auto).clicked() {
            *value = Some(Paint::Auto);
        }
        ui.add_space(4.0);
        let surface = ui.visuals().panel_fill;
        let own = match *value {
            Some(Paint::Custom([r, g, b])) => Some((format!("#{r:02X}{g:02X}{b:02X}"), Color32::from_rgb(r, g, b))),
            Some(Paint::Role(role)) => Some((role.label().to_string(), colors.get(role, surface))),
            _ => None,
        };
        let resp = super::look_opts::swatch_button(ui, own.as_ref().map(|o| o.1), own.as_ref().map_or(t!("set-panel-editor-color"), |o| o.0.as_str()), true);
        if own.is_some() {
            ui.painter().rect_stroke(resp.rect, r_sm(), Stroke::new(2.0, ui.visuals().selection.bg_fill), egui::StrokeKind::Inside);
        }
        let popup = egui::Popup::from_toggle_button_response(&resp).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).gap(6.0);
        // Checks: RIVET_SHELL_GROUP_PICK=bg (or fg) shows that row's colours open.
        let popup = if crate::config::NO_SAVE.load(std::sync::atomic::Ordering::Relaxed) && std::env::var("RIVET_SHELL_GROUP_PICK").as_deref() == Ok(id.2) { popup.open_memory(Some(egui::SetOpenCommand::Bool(true))) } else { popup };
        popup.show(|ui| {
            ui.push_id(id, |ui| {
                let chosen = match *value {
                    Some(Paint::Role(r)) => Some(r),
                    _ => None,
                };
                if let Some(r) = super::look_opts::role_grid(ui, chosen, &crate::style::Role::ALL, colors, surface) {
                    *value = Some(Paint::Role(r));
                    ui.close();
                }
                ui.add_space(4.0);
                // Any colour: starting from the one chosen, or the primary.
                let mut c = own.as_ref().map_or(colors.primary, |o| o.1);
                if any_color(ui, &mut c) {
                    *value = Some(Paint::Custom([c.r(), c.g(), c.b()]));
                }
            });
        });
    });
}

/// Any colour: a square of shades and a strip of hues, and its hex code to type. The hue is kept
/// apart, so it stays where it was while the colour is grey, white or black.
fn any_color(ui: &mut egui::Ui, c: &mut Color32) -> bool {
    use egui::ecolor::HsvaGamma;
    const W: f32 = 196.0;
    let id = ui.scope_id().with("any-color");
    let mut hsv = HsvaGamma::from(*c);
    let hue: f32 = ui.data(|d| d.get_temp(id)).filter(|_| hsv.s == 0.0 || hsv.v == 0.0).unwrap_or(hsv.h);
    hsv.h = hue;
    let mut changed = false;
    let v = ui.visuals().clone();
    let at = |h: f32, s: f32, val: f32| Color32::from(HsvaGamma { h, s, v: val, a: 1.0 });
    // Shades: across from grey to full colour, up from black to bright.
    let (r, resp) = ui.allocate_exact_size(Vec2::new(W, 120.0), Sense::click_and_drag());
    let resp = resp.role(Role::Slider, t!("set-panel-editor-shade"));
    const N: usize = 16;
    let mut mesh = egui::Mesh::default();
    for j in 0..=N {
        for i in 0..=N {
            let (s, val) = (i as f32 / N as f32, 1.0 - j as f32 / N as f32);
            mesh.colored_vertex(Pos2::new(r.left() + s * r.width(), r.top() + (1.0 - val) * r.height()), at(hsv.h, s, val));
        }
    }
    for j in 0..N as u32 {
        for i in 0..N as u32 {
            let k = j * (N as u32 + 1) + i;
            mesh.add_triangle(k, k + 1, k + N as u32 + 2);
            mesh.add_triangle(k, k + N as u32 + 2, k + N as u32 + 1);
        }
    }
    ui.painter().add(egui::Shape::mesh(mesh));
    ui.painter().rect_stroke(r, egui::CornerRadius::ZERO, Stroke::new(1.0, v.widgets.inactive.bg_stroke.color), egui::StrokeKind::Outside);
    if let Some(p) = resp.interact_pointer_pos() {
        hsv.s = ((p.x - r.left()) / r.width()).clamp(0.0, 1.0);
        hsv.v = (1.0 - (p.y - r.top()) / r.height()).clamp(0.0, 1.0);
        changed = true;
    }
    let mark = Pos2::new(r.left() + hsv.s * r.width(), r.top() + (1.0 - hsv.v) * r.height());
    ui.painter().circle_stroke(mark, 5.0, Stroke::new(2.0, crate::ui::on(at(hsv.h, hsv.s, hsv.v))));
    ui.add_space(4.0);
    // Hues.
    let (r, resp) = ui.allocate_exact_size(Vec2::new(W, 14.0), Sense::click_and_drag());
    let resp = resp.role(Role::Slider, t!("set-panel-editor-hue"));
    let mut mesh = egui::Mesh::default();
    for i in 0..=36u32 {
        let h = i as f32 / 36.0;
        let x = r.left() + h * r.width();
        mesh.colored_vertex(Pos2::new(x, r.top()), at(h, 1.0, 1.0));
        mesh.colored_vertex(Pos2::new(x, r.bottom()), at(h, 1.0, 1.0));
        if i > 0 {
            let k = i * 2;
            mesh.add_triangle(k - 2, k - 1, k);
            mesh.add_triangle(k - 1, k + 1, k);
        }
    }
    ui.painter().add(egui::Shape::mesh(mesh));
    if let Some(p) = resp.interact_pointer_pos() {
        hsv.h = ((p.x - r.left()) / r.width()).clamp(0.0, 1.0);
        changed = true;
    }
    let x = r.left() + hsv.h * r.width();
    ui.painter().rect_stroke(Rect::from_center_size(Pos2::new(x, r.center().y), Vec2::new(6.0, r.height() + 4.0)), 2.0, Stroke::new(2.0, v.strong_text_color()), egui::StrokeKind::Middle);
    ui.add_space(6.0);
    if changed {
        *c = Color32::from(hsv);
    }
    // Its hex code, typed: taken once it is a whole one.
    let hex = |c: Color32| format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b());
    let tid = id.with("hex");
    let mut text = ui.data(|d| d.get_temp::<String>(tid)).filter(|_| !changed).unwrap_or_else(|| hex(*c));
    let edit = ui.add(egui::TextEdit::singleline(&mut text).desired_width(W).font(egui::FontId::monospace(13.0))).accessible_name(t!("set-panel-editor-hex-code"));
    let digits = text.trim().trim_start_matches('#');
    if edit.changed()
        && digits.len() == 6
        && let Ok(n) = u32::from_str_radix(digits, 16)
    {
        *c = Color32::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8);
        hsv = HsvaGamma::from(*c);
        changed = true;
    }
    if !edit.has_focus() {
        text = hex(*c);
    }
    ui.data_mut(|d| {
        d.insert_temp(tid, text);
        d.insert_temp(id, hsv.h);
    });
    changed
}

impl SettingsApp {
    /// The panel's groups: each one's items, colours, and how many show before the rest fold.
    fn groups_card(&mut self, ui: &mut egui::Ui, sel: usize) {
        let colors = Roles::new(&self.look, &self.s);
        let v = ui.visuals().clone();
        let p = &mut self.s.panels[sel];
        p.tidy_groups();
        let (bar, side) = (p.bar().round() as u32, p.vertical());
        super::section(ui, "Groups", &mut |ui| {
            if p.groups.is_empty() {
                hint(ui, t!("set-panel-editor-to-make-a-group-point-at-an-item-above-and-click"));
                return;
            }
            hint(ui, t!("set-panel-editor-to-move-an-item-to-another-group-click-its-numbe"));
            ui.add_space(6.0);
            super::controls::switch(ui, &mut p.fuse, t!("set-panel-editor-groups-that-touch-fuse-into-one-shape"));
            ui.add_space(12.0);
            // The groups as tabs; one's settings show at a time.
            let sel_id = egui::Id::unique(("shell-group-sel", sel));
            let mut g = ui.data(|d| d.get_temp::<usize>(sel_id)).unwrap_or(0).min(p.groups.len() - 1);
            // Checks: RIVET_SHELL_GROUP=2 shows the second group's settings.
            if crate::config::NO_SAVE.load(std::sync::atomic::Ordering::Relaxed)
                && let Some(n) = std::env::var("RIVET_SHELL_GROUP").ok().and_then(|n| n.parse::<usize>().ok())
            {
                g = n.saturating_sub(1).min(p.groups.len() - 1);
            }
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(12.0, 12.0);
                ui.add_space(3.0);
                for (i, group) in p.groups.iter().enumerate() {
                    let v = ui.visuals().clone();
                    let on = i == g;
                    // As the page's buttons, and the chosen one in the accent as a segmented
                    // switch's choice is.
                    let col = if on { v.selection.stroke.color } else { v.text_color() };
                    let names = group.items.iter().map(|i| label(i)).collect::<Vec<_>>().join(", ");
                    let text = crate::ui::one_line(ui.painter(), &format!("{}   {names}", i + 1), ui_font(12.5), col, 230.0);
                    let cut = text.elided;
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(text.size().x + 24.0, 30.0), Sense::click());
                    let resp = resp.role(Role::RadioButton, t!("set-panel-editor-group-n-colon-names", n = (i + 1).to_string(), names = names.as_str())).selected(on);
                    let p = ui.painter();
                    if on {
                        p.rect_filled(r, r_md(), v.selection.bg_fill);
                    } else {
                        let w = if resp.hovered() { &v.widgets.hovered } else { &v.widgets.inactive };
                        p.rect_filled(r, r_md(), w.weak_bg_fill);
                        p.rect_stroke(r, r_md(), w.bg_stroke, egui::StrokeKind::Inside);
                    }
                    p.galley(Pos2::new(r.left() + 12.0, r.center().y - text.size().y / 2.0), text, col);
                    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                    let resp = if cut { resp.on_hover_text(names) } else { resp };
                    if resp.clicked() {
                        g = i;
                    }
                }
            });
            ui.data_mut(|d| d.insert_temp(sel_id, g));
            ui.add_space(12.0);
            let mut remove = None;
            {
                let group = &mut p.groups[g];
                rivet_look::prefs::grid(ui, &format!("shell-group-{sel}-{g}"), |ui| {
                    ui.label(t!("set-panel-editor-background"));
                    ui.horizontal(|ui| {
                        paints(ui, (sel, g, "bg"), &mut group.bg, true, t!("set-panel-editor-soft"), &colors);
                        if group.bg.is_some() {
                            ui.add_space(10.0);
                            ui.checkbox(&mut group.gradient, egui::RichText::new(t!("set-panel-editor-fade")).color(v.weak_text_color()).size(12.5 * rivet_look::fonts::scale())).on_hover_text(t!("set-panel-editor-fades-the-background-to-a-darker-shade-along-the"));
                        }
                    });
                    ui.end_row();
                    ui.label(t!("set-panel-editor-opacity"));
                    let mut o = (group.opacity * 100.0).round();
                    let (lo, hi) = (*crate::panels::GROUP_OPACITY.start() * 100.0, *crate::panels::GROUP_OPACITY.end() * 100.0);
                    if ui.add_enabled(group.bg.is_some(), egui::Slider::new(&mut o, lo..=hi).step_by(5.0).fixed_decimals(0).suffix("%")).accessible_name(t!("set-panel-editor-group-background-opacity")).changed() {
                        group.opacity = o / 100.0;
                    }
                    ui.end_row();
                    ui.label(t!("set-panel-editor-text"));
                    let mut fg = Some(group.fg);
                    paints(ui, (sel, g, "fg"), &mut fg, false, t!("set-panel-editor-automatic"), &colors);
                    group.fg = fg.unwrap_or_default();
                    ui.end_row();
                    ui.label(if side { t!("set-panel-editor-width") } else { t!("set-panel-editor-height") });
                    ui.horizontal(|ui| {
                        let mut own = group.height.is_some();
                        segmented(ui, &mut own, &[(false, t!("set-panel-editor-the-panels")), (true, t!("set-panel-editor-its-own"))]);
                        match (own, group.height) {
                            (false, _) => group.height = None,
                            // Starting from what it has now: the panel's items' height.
                            (true, None) => group.height = Some(bar.saturating_sub(8).max(crate::panels::GROUP_MIN)),
                            (true, Some(_)) => {}
                        }
                        if let Some(h) = group.height.as_mut() {
                            *h = (*h).clamp(crate::panels::GROUP_MIN, bar.max(crate::panels::GROUP_MIN));
                            ui.add(egui::Slider::new(h, crate::panels::GROUP_MIN..=bar.max(crate::panels::GROUP_MIN)).suffix(format!(" {}", t!("set-panel-editor-pt"))))
                                .accessible_name(t!("set-panel-editor-group-height"))
                                .on_hover_text(t!("set-panel-editor-at-the-panels-height-the-group-fills-the-panel-e"));
                        }
                    });
                    ui.end_row();
                    ui.label(t!("set-panel-editor-size"));
                    let sizes = crate::panels::GroupSize::ALL.map(|s| (s, s.label()));
                    segmented(ui, &mut group.size, &sizes);
                    ui.end_row();
                    ui.label(if side { t!("set-panel-editor-min-height") } else { t!("set-panel-editor-min-width") });
                    let most = *crate::panels::GROUP_MIN_LEN.end();
                    ui.add(egui::Slider::new(&mut group.min, 0..=most).step_by(10.0).custom_formatter(|n, _| if n == 0.0 { t!("set-panel-editor-off").into() } else { t!("set-look-opts-radius-pt", n = n.to_string()) }))
                        .accessible_name(t!("set-panel-editor-group-min-length"))
                        .on_hover_text(t!("set-panel-editor-keeps-the-group-at-least-this-long"));
                    ui.end_row();
                    if group.min > 0 {
                        ui.label(t!("set-panel-editor-align"));
                        let aligns = crate::panels::GroupAlign::ALL.map(|a| (a, a.label(side)));
                        segmented(ui, &mut group.align, &aligns);
                        ui.end_row();
                    }
                    ui.label(t!("set-panel-editor-shows"));
                    ui.horizontal(|ui| {
                        let text = |n: u32| match n {
                            0 => t!("set-panel-editor-all-its-items").to_string(),
                            1 => t!("set-panel-editor-its-first-item").to_string(),
                            n => t!("set-panel-editor-its-first-items", n = n),
                        };
                        egui::ComboBox::from_id_salt(("shell-group-show", sel, g))
                            .selected_text(text(group.show))
                            .width(160.0)
                            .show_ui(ui, |ui| {
                                for n in 0..=6 {
                                    ui.selectable_value(&mut group.show, n, text(n));
                                }
                            })
                            .response
                            .accessible_name(t!("set-panel-editor-group-shows"));
                        if group.show > 0 {
                            ui.label(egui::RichText::new(t!("set-panel-editor-the-rest-fold-behind-an-arrow")).color(v.weak_text_color()).size(12.0 * rivet_look::fonts::scale()));
                        }
                    });
                    ui.end_row();
                });
                ui.add_space(10.0);
                if super::controls::button(ui, super::controls::Icon::Off, &t!("set-panel-editor-ungroup-n", n = (g + 1).to_string())).on_hover_text(t!("set-panel-editor-its-items-stay-on-the-panel")).clicked() {
                    remove = Some(g);
                }
            }
            if let Some(g) = remove {
                p.groups.remove(g);
            }
        });
    }
}

fn apply(panels: &mut Vec<PanelCfg>, op: Op) {
    match op {
        Op::Select(_) => {}
        Op::AddPanel => {
            // The first one on top; then along the bottom.
            panels.push(if panels.is_empty() { PanelCfg::default() } else { PanelCfg::new_bottom() });
        }
        Op::AddSub(host) => {
            crate::panels::add_sub(panels, host);
        }
        Op::RenameSub(i, name) => crate::panels::rename_sub(panels, i, &name),
        Op::Duplicate(i) => {
            // (A sub panel's copy gets a name of its own.)
            let copy = panels[i].clone();
            panels.push(copy);
            crate::panels::tidy(panels);
        }
        Op::RemovePanel(i) => crate::panels::remove(panels, i),
        Op::MovePanel(i, by) => {
            let j = (i as i32 + by).clamp(0, panels.len() as i32 - 1) as usize;
            crate::panels::swap(panels, i, j);
        }
        Op::MoveItem(p, (fz, fk), (tz, mut tk)) => {
            if fk >= panels[p].zones[fz].len() {
                return;
            }
            let id = panels[p].zones[fz].remove(fk);
            if fz == tz && fk < tk {
                tk -= 1;
            }
            let zone = &mut panels[p].zones[tz];
            zone.insert(tk.min(zone.len()), id);
            panels[p].tidy_groups();
        }
        Op::SetItem(p, z, k, id) => {
            if let Some(it) = panels[p].zones[z].get_mut(k) {
                *it = id;
            }
        }
        Op::RemoveItem(p, z, k) => {
            panels[p].zones[z].remove(k);
            panels[p].tidy_groups();
        }
        Op::Group(p, id, g) => panels[p].set_group(&id, g),
        Op::NewGroup(p, id) => {
            panels[p].groups.push(Group { bg: Some(Paint::Auto), ..Group::default() });
            let g = panels[p].groups.len() - 1;
            panels[p].set_group(&id, Some(g));
        }
        Op::AddItem(p, z, id) => panels[p].zones[z].push(id),
        Op::Anchor(p, id) => panels[p].anchor = id,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edits() {
        let mut ps = vec![PanelCfg::default()];
        apply(&mut ps, Op::AddPanel);
        assert_eq!(ps[1].edge, Edge::Bottom);
        // The clock from the center to the right zone's start, then to the end of the left.
        apply(&mut ps, Op::MoveItem(0, (1, 0), (2, 0)));
        assert_eq!(ps[0].zones[2][0], "clock");
        let left = ps[0].zones[0].len();
        apply(&mut ps, Op::MoveItem(0, (2, 0), (0, left)));
        assert_eq!(ps[0].zones[0].last().map(String::as_str), Some("clock"));
        // Within a zone: the first item dropped after the second.
        let first = ps[0].zones[0][0].clone();
        apply(&mut ps, Op::MoveItem(0, (0, 0), (0, 2)));
        assert_eq!(ps[0].zones[0][1], first);
        apply(&mut ps, Op::AddItem(1, 0, "system".into()));
        apply(&mut ps, Op::Duplicate(1));
        assert!(ps[2].has("system"));
        apply(&mut ps, Op::MovePanel(1, -1));
        assert!(ps[0].has("system"));
        apply(&mut ps, Op::RemovePanel(0));
        assert_eq!(ps.len(), 2);
        // A new group from one item; a second joins it; taking both off the panel ends it.
        let mut ps = vec![PanelCfg::default()];
        apply(&mut ps, Op::NewGroup(0, "volume".into()));
        apply(&mut ps, Op::Group(0, "network".into(), Some(0)));
        assert_eq!(ps[0].groups[0].items, ["volume", "network"]);
        apply(&mut ps, Op::Group(0, "volume".into(), None));
        let k = ps[0].zones[2].iter().position(|i| i == "network").unwrap();
        apply(&mut ps, Op::RemoveItem(0, 2, k));
        assert!(ps[0].groups.is_empty());
    }

    #[test]
    fn one_anchor_per_panel() {
        let mut ps = vec![PanelCfg::default()];
        ps[0].zones[1] = vec!["weather".into(), "clock".into()];
        apply(&mut ps, Op::Anchor(0, "clock".into()));
        assert_eq!(ps[0].anchor, "clock");
        // Picking another moves it.
        apply(&mut ps, Op::Anchor(0, "weather".into()));
        assert_eq!(ps[0].anchor, "weather");
        assert!(ps[0].text().contains(";anchor=weather"));
        // Out of the center, it's no anchor.
        apply(&mut ps, Op::MoveItem(0, (1, 0), (2, 0)));
        assert!(ps[0].anchor.is_empty());
        apply(&mut ps, Op::Anchor(0, "clock".into()));
        apply(&mut ps, Op::RemoveItem(0, 1, 0));
        assert!(ps[0].anchor.is_empty());
        assert!(!ps[0].text().contains("anchor"));
    }
}
