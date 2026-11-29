//! Rivet's sticker look, drawn with egui shapes: cards and tags with a dark outline and a hard
//! shadow, tilted a little, as on the website and in the apps' headings. Every corner comes
//! from one radius (the person's), so a square look stays square.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontFamily, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
    epaint::{RectShape, TextShape},
};

/// The website's ink: outlines, hard shadows and text on light stickers.
pub const INK: Color32 = Color32::from_rgb(0x24, 0x12, 0x1b);

/// How a sticker is cut and stuck down.
#[derive(Clone, Copy)]
pub struct Sticker {
    pub fill: Color32,
    pub ink: Color32,
    pub shadow: Color32,
    pub radius: f32,
    /// Turned this much, in degrees, clockwise.
    pub tilt: f32,
    /// How far its hard shadow falls, right and down.
    pub lift: f32,
    pub line: f32,
}

fn corners(r: f32) -> CornerRadius {
    CornerRadius::same(r.clamp(0.0, 255.0).round() as u8)
}

/// A card or a tag: its shadow, then it.
pub fn sticker(p: &egui::Painter, r: Rect, s: &Sticker) {
    let angle = s.tilt.to_radians();
    if s.lift > 0.0 {
        p.add(RectShape::filled(r.translate(Vec2::splat(s.lift)), corners(s.radius), s.shadow).with_angle(angle));
    }
    p.add(RectShape::new(r, corners(s.radius), s.fill, Stroke::new(s.line, s.ink), StrokeKind::Inside).with_angle(angle));
}

/// The heavy face: the interface font's bold, when it has one.
pub fn heavy(size: f32) -> FontId {
    FontId::new(size, crate::live::editor_bold_family())
}

pub fn mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

/// How big a line of text is.
pub fn measure(p: &egui::Painter, text: &str, font: FontId) -> Vec2 {
    p.layout_no_wrap(text.to_string(), font, Color32::WHITE).size()
}

/// A line of text centered on `c`, turned `tilt` degrees about its middle. `weight` thickens
/// it by drawing it a hair to either side, for faces without a bold.
pub fn text(p: &egui::Painter, c: Pos2, text: &str, font: FontId, color: Color32, tilt: f32, weight: f32) {
    let g = p.layout_no_wrap(text.to_string(), font, color);
    let pos = c - g.size() / 2.0;
    let angle = tilt.to_radians();
    let offsets: &[Vec2] = if weight > 0.0 { &[Vec2::new(-weight, 0.0), Vec2::new(weight, 0.0), Vec2::new(0.0, -weight * 0.5), Vec2::ZERO] } else { &[Vec2::ZERO] };
    for o in offsets {
        p.add(TextShape::new(pos + *o, g.clone(), color).with_angle_and_anchor(angle, Align2::CENTER_CENTER));
    }
}

/// A line of text with a hard shadow under it, for text straight on the wallpaper.
#[allow(clippy::too_many_arguments)]
pub fn text_lifted(p: &egui::Painter, c: Pos2, s: &str, font: FontId, color: Color32, shadow: Color32, lift: f32, weight: f32) {
    text(p, c + Vec2::splat(lift), s, font.clone(), shadow, 0.0, weight);
    text(p, c, s, font, color, 0.0, weight);
}

/// Ink or white, whichever reads on `fill`.
pub fn on(fill: Color32) -> Color32 {
    if crate::palette::luminance(fill) > 0.45 { INK } else { Color32::WHITE }
}

/// A picture in a rounded square, outlined.
pub fn picture(p: &egui::Painter, r: Rect, tex: egui::TextureId, radius: f32, ink: Color32, line: f32) {
    p.add(RectShape::filled(r, corners(radius), Color32::WHITE).with_texture(tex, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0))));
    p.add(RectShape::stroke(r, corners(radius), Stroke::new(line, ink), StrokeKind::Inside));
}


/// How a tag sits: its size around `text` in `font`.
pub fn tag_size(p: &egui::Painter, text: &str, font: FontId) -> Vec2 {
    measure(p, text, font) + Vec2::new(18.0, 8.0)
}

/// A tag sticker with a line of text, centered on `c`: `fill`, ink outline and a hard shadow,
/// tilted `tilt` degrees. Gives its rect (untilted).
pub fn tag(p: &egui::Painter, c: Pos2, text_s: &str, font: FontId, fill: Color32, tilt: f32) -> Rect {
    let r = Rect::from_center_size(c, tag_size(p, text_s, font.clone()));
    sticker(p, r, &Sticker { fill, ink: INK, shadow: INK, radius: crate::theme::r_xs() as f32, tilt, lift: 3.0, line: 1.5 });
    text(p, c, text_s, font, on(fill), tilt, 0.0);
    r
}

/// A heading as a tag, laid out in a ui: mono, on `fill`, a little crooked. `i` picks the tilt,
/// so headings one after another lean different ways.
pub fn tag_heading(ui: &mut egui::Ui, text_s: &str, size: f32, fill: Color32, i: usize) -> egui::Response {
    let font = mono(size);
    let s = tag_size(ui.painter(), text_s, font.clone());
    let (r, resp) = ui.allocate_exact_size(s + Vec2::new(4.0, 6.0), Sense::hover());
    let tilt = [-1.5, 1.0, -1.0, 1.5][i % 4];
    tag(ui.painter(), r.left_center() + Vec2::new(s.x / 2.0 + 1.0, -1.0), text_s, font, fill, tilt);
    resp
}

/// A surface in the Retro style: a hard shadow `lift` points down and right, then the fill with
/// an ink outline.
pub fn card(p: &egui::Painter, r: Rect, radius: impl Into<CornerRadius>, fill: Color32, line: f32, lift: f32) {
    let radius = radius.into();
    if lift > 0.0 {
        p.rect_filled(r.translate(Vec2::splat(lift)), radius, INK);
    }
    p.rect(r, radius, fill, Stroke::new(line, INK), StrokeKind::Inside);
}
