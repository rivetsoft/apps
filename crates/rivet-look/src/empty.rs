//! What a whole page shows while it has nothing in it (no notes in a vault, no mail in a folder,
//! no files open): an icon, a title saying what will appear here, one line on how, and at most
//! one button that does it. The same size and place in every app. A pane inside a page (a
//! sidebar, a list beside the content) uses `sidebar::empty` instead.

use eframe::egui::{self, Vec2};

use crate::fonts::ui_font;

/// The title's size, in points.
pub const TITLE: f32 = 18.0;
/// How far down the page it starts, as a share of the page's height.
pub const TOP: f32 = 0.3;
/// The icon's size, in points.
pub const ICON: f32 = 48.0;
/// The widest its words run, in points.
const WIDTH: f32 = 420.0;

/// The empty state of a page, filling the space left in `ui`: `icon` (tinted like weak text;
/// None for none), `title`, `line` (empty: none) and the button `action` (empty: none),
/// centered, starting 30% from the top. True when the button was pressed.
pub fn page(ui: &mut egui::Ui, icon: Option<&egui::TextureHandle>, title: &str, line: &str, action: &str) -> bool {
    let v = ui.visuals().clone();
    let mut pressed = false;
    ui.add_space(ui.available_height() * TOP);
    ui.vertical_centered(|ui| {
        let width = WIDTH.min(ui.available_width());
        ui.allocate_ui_with_layout(Vec2::new(width, 0.0), egui::Layout::top_down(egui::Align::Center), |ui| {
            if let Some(t) = icon {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(ICON), egui::Sense::hover());
                crate::theme::paint_tex(ui.painter(), t, r, v.weak_text_color());
                ui.add_space(12.0);
            }
            ui.label(egui::RichText::new(title).font(ui_font(TITLE)).color(v.strong_text_color()));
            if !line.is_empty() {
                ui.add_space(6.0);
                ui.label(egui::RichText::new(line).font(ui_font(13.5)).color(v.weak_text_color()));
            }
            if !action.is_empty() {
                ui.add_space(16.0);
                ui.spacing_mut().button_padding = Vec2::new(16.0, 7.0);
                pressed = ui.add(egui::Button::new(action).corner_radius(crate::theme::r_button())).clicked();
            }
        });
    });
    pressed
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Pos2, RawInput, Rect};

    /// Where each line of text was drawn in a page of `h` points, and its size.
    fn texts(h: f32, action: &str) -> Vec<(String, Pos2, f32)> {
        let ctx = egui::Context::default();
        let mut out = ctx.run_ui(RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(900.0, h))), ..Default::default() }, |ui| {
            egui::Frame::NONE.show(ui, |ui| {
                page(ui, None, "No notes yet", "Notes you write appear here.", action);
            });
        });
        out.textures_delta.clear();
        out.shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Text(t) => Some((t.galley.text().to_string(), t.pos, t.galley.job.sections.first().map_or(0.0, |s| s.format.font_id.size))),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_title_is_eighteen_points_and_starts_thirty_percent_down() {
        for h in [600.0, 900.0] {
            let all = texts(h, "New Note");
            let (_, at, size) = all.iter().find(|t| t.0 == "No notes yet").expect("the title is drawn").clone();
            assert_eq!(size, TITLE * crate::fonts::scale());
            assert!((at.y - h * TOP).abs() < 12.0, "title at {} in a page of {h}", at.y);
            assert!((at.x - 450.0).abs() < 100.0, "centered: {at:?}");
            assert!(all.iter().any(|t| t.0 == "New Note"));
        }
    }

    #[test]
    fn no_action_draws_no_button() {
        assert_eq!(texts(600.0, "").len(), 2);
    }
}
