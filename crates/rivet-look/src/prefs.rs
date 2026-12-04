//! Preferences, laid out the same in every app: an in-app window with a sidebar of pages on
//! the left and the page's settings on cards on the right. The app keeps which page is open and
//! draws each page; this draws the window around it.

use eframe::egui::{self, Pos2, Rect, Sense, Vec2};

use crate::a11y::{Access, Role};
use crate::fonts::ui_font;
use crate::theme::{paint_tex, r_lg, r_md, r_sm, r_xs, selected_tile};
use crate::windows::{self, WinState};

/// One page in the sidebar.
pub struct Tab<'a> {
    pub label: &'a str,
    pub icon: Option<&'a egui::TextureHandle>,
    /// Set apart from the pages above it by a gap, as About is.
    pub apart: bool,
}

pub struct Shown {
    /// False once it's closed, by its button or Esc.
    pub open: bool,
    /// The page picked in the sidebar this frame.
    pub picked: Option<usize>,
}

/// Draws Preferences on the page at `current`, with the page's name as a heading over it
/// when `heading` is set (About draws its own).
pub fn show(ctx: &egui::Context, win: &mut WinState, tabs: &[Tab], current: usize, heading: bool, page: impl FnOnce(&mut egui::Ui)) -> Shown {
    let chrome = windows::Chrome { title: "Preferences".into(), icon: None, close: None, flush: true };
    let mut picked = None;
    let shown = windows::show(ctx, win, &chrome, ctx.content_rect().shrink(6.0), Vec2::new(560.0, 380.0), |ui| {
        let v = ui.visuals().clone();
        let full_h = ui.available_height();
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let side_fill = windows::sidebar_fill(&v);
            egui::Frame::NONE.fill(side_fill).corner_radius(egui::CornerRadius { sw: r_lg(), ..Default::default() }).inner_margin(egui::Margin { left: 10, right: 10, top: 6, bottom: 4 }).show(ui, |ui| {
                ui.set_width(168.0);
                ui.set_min_height(full_h - 10.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    for (i, tab) in tabs.iter().enumerate() {
                        if tab.apart {
                            ui.add_space(10.0);
                        }
                        let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::click());
                        let sel = i == current;
                        let resp = resp.role(Role::Tab, tab.label).selected(sel);
                        if sel {
                            let (fill, stroke) = selected_tile(&v, side_fill);
                            ui.painter().rect_filled(r, r_sm(), fill);
                            ui.painter().rect_stroke(r, r_sm(), stroke, egui::StrokeKind::Inside);
                        } else if resp.hovered() {
                            ui.painter().rect_filled(r, r_sm(), v.widgets.hovered.weak_bg_fill);
                        }
                        let fg = if sel { v.strong_text_color() } else { v.text_color() };
                        if let Some(t) = tab.icon {
                            paint_tex(ui.painter(), t, Rect::from_center_size(Pos2::new(r.left() + 20.0, r.center().y), Vec2::splat(16.0)), fg);
                        }
                        ui.painter().text(Pos2::new(r.left() + 40.0, r.center().y), egui::Align2::LEFT_CENTER, tab.label, ui_font(13.5), fg);
                        if resp.clicked() {
                            picked = Some(i);
                        }
                    }
                });
            });
            ui.vertical(|ui| {
                egui::ScrollArea::vertical().id_salt(("preferences-page", current)).auto_shrink([false, false]).show(ui, |ui| {
                    egui::Frame::NONE.inner_margin(egui::Margin { left: 26, right: 22, top: 18, bottom: 22 }).show(ui, |ui| {
                        ui.set_width(ui.available_width().max(360.0));
                        ui.spacing_mut().item_spacing = Vec2::new(10.0, 8.0);
                        ui.spacing_mut().button_padding = Vec2::new(10.0, 4.0);
                        if heading && let Some(tab) = tabs.get(current) {
                            ui.label(egui::RichText::new(tab.label).size(20.0).strong());
                            ui.add_space(14.0);
                        }
                        page(ui);
                    });
                });
            });
        });
    });
    let esc = ctx.input(|i| i.key_pressed(egui::Key::Escape)) && ctx.memory(|m| m.focused().is_none());
    Shown { open: shown.open && !esc, picked }
}

/// A group of settings on a card, under its title.
pub fn card(ui: &mut egui::Ui, title: &str, body: impl FnOnce(&mut egui::Ui)) {
    ui.label(egui::RichText::new(title).strong().size(14.5));
    ui.add_space(4.0);
    egui::Frame::NONE.fill(ui.visuals().faint_bg_color).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(18, 16)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        body(ui);
    });
    ui.add_space(22.0);
}

/// A card's settings in two columns: each one's name, then its control.
pub fn grid(ui: &mut egui::Ui, id: &str, body: impl FnOnce(&mut egui::Ui)) {
    egui::Grid::new(id).num_columns(2).spacing([24.0, 14.0]).min_col_width(120.0).show(ui, body);
}

/// The Keyboard page's rows: what each key does, and the key.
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
