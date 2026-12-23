//! The player's buttons, showing Rivet's painted glyphs (`rivet_look::glyphs`) at the sizes the
//! controls over a video need.

use eframe::egui::{self, Color32, Rect, Sense, Stroke, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::glyphs::{self, Glyph};
use rivet_look::theme::{r_button, retro_ink, retro_line};

/// A square button showing a glyph; `on` draws it in the accent (a mode that is on).
pub fn button(ui: &mut egui::Ui, g: Glyph, size: f32, tip: &str, on: bool, accent: Color32) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let v = ui.visuals().clone();
    if resp.hovered() {
        ui.painter().rect_filled(r, r_button(), rivet_look::list::hover_fill(&v, v.panel_fill));
    }
    glyphs::paint(ui.painter(), r.shrink(size * 0.27), g, if on { accent } else { v.text_color() });
    let name = tip.split(" (").next().and_then(|t| t.split(':').next()).unwrap_or(tip);
    let resp = resp.role(Role::Button, name).described(tip);
    let resp = if matches!(g, Glyph::Queue | Glyph::OnTop | Glyph::Shuffle | Glyph::Repeat | Glyph::RepeatOne) { resp.toggled(on) } else { resp };
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip)
}

/// The big round play or pause button.
pub fn big_button(ui: &mut egui::Ui, playing: bool, size: f32, accent: Color32) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let fill = if resp.hovered() { rivet_look::palette::mix(accent, Color32::WHITE, 0.12) } else { accent };
    // Retro: a sticker, with a hard shadow and an ink outline.
    let retro = rivet_look::style::retro(ui.ctx());
    let v = ui.visuals().clone();
    if retro {
        ui.painter().circle_filled(r.center() + Vec2::splat(3.0), size / 2.0 - 1.5, retro_ink(&v));
    }
    ui.painter().circle_filled(r.center(), size / 2.0, fill);
    if retro {
        ui.painter().circle_stroke(r.center(), size / 2.0 - 0.75, Stroke::new(1.5, retro_line(&v)));
    }
    let g = if playing { Glyph::Pause } else { Glyph::Play };
    let inner = Rect::from_center_size(r.center() + Vec2::new(if playing { 0.0 } else { size * 0.03 }, 0.0), Vec2::splat(size * 0.4));
    glyphs::paint(ui.painter(), inner, g, rivet_look::theme::on(accent));
    let resp = resp.role(Role::Button, if playing { crate::t!("tip-pause") } else { crate::t!("tip-play") }).described(crate::t!("described-space"));
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(if playing { crate::t!("tip-pause-space") } else { crate::t!("tip-play-space") })
}
