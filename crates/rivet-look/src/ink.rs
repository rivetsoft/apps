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

/// Ink or white, whichever reads on `fill`, by a plain brightness cut. New code uses
/// [`crate::theme::on`], which measures contrast.
pub fn on(fill: Color32) -> Color32 {
    if crate::palette::luminance(fill) > 0.45 { INK } else { Color32::WHITE }
}

/// How far Retro's hard shadow falls under a box, right and down, in points.
pub const RETRO_LIFT: i8 = 4;
/// The width of Retro's line round a box.
pub const RETRO_LINE: f32 = 1.5;

/// The Retro box, for a card, a bar, a popover or a floating panel: `frame` with the button
/// corner, the theme's frame ink round it and a hard shadow under it, its fill and margins kept.
/// Use it in place of writing the corner, the stroke and the shadow out by hand.
pub fn retro_frame(frame: egui::Frame, v: &egui::Visuals) -> egui::Frame {
    let shadow = egui::Shadow { offset: [RETRO_LIFT; 2], blur: 0, spread: 0, color: crate::theme::retro_ink(v) };
    frame.corner_radius(crate::theme::r_button()).stroke(Stroke::new(RETRO_LINE, crate::theme::retro_frame(v))).shadow(shadow)
}

/// `frame` as a Retro box ([`retro_frame`]) when the window is drawn Retro, and as it is in
/// Modern.
pub fn framed(frame: egui::Frame, v: &egui::Visuals) -> egui::Frame {
    if crate::theme::retro() { retro_frame(frame, v) } else { frame }
}

/// A picture in a rounded square, outlined.
pub fn picture(p: &egui::Painter, r: Rect, tex: egui::TextureId, radius: f32, ink: Color32, line: f32) {
    p.add(RectShape::filled(r, corners(radius), Color32::WHITE).with_texture(tex, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0))));
    p.add(RectShape::stroke(r, corners(radius), Stroke::new(line, ink), StrokeKind::Inside));
}

/// A halftone screen, as on the website's stickers and icons: dots on a grid turned 45°, growing
/// across the shape from `from` to `to` (0 is no dot, 1 is dots just touching) in the
/// direction `toward`.
#[derive(Clone, Copy)]
pub struct Halftone {
    pub dot: Color32,
    /// From one dot to the next along a row, in points.
    pub spacing: f32,
    pub from: f32,
    pub to: f32,
    pub toward: Vec2,
}

/// Fill `r` (its corners rounded by `radius`) with a halftone screen. Draw it over a fill and
/// under the outline.
pub fn halftone(p: &egui::Painter, r: Rect, radius: f32, h: &Halftone) {
    let p = p.with_clip_rect(p.clip_rect().intersect(r));
    if !p.clip_rect().is_positive() {
        return;
    }
    let s = h.spacing.max(3.0);
    let dir = if h.toward.length_sq() > 0.0 { h.toward.normalized() } else { Vec2::X };
    let along = |c: Pos2| c.to_vec2().dot(dir);
    let ends = [r.left_top(), r.right_top(), r.left_bottom(), r.right_bottom()].map(along);
    let lo = ends.iter().copied().fold(f32::INFINITY, f32::min);
    let span = (ends.iter().copied().fold(f32::NEG_INFINITY, f32::max) - lo).max(1.0);
    // Neighbours on the turned grid are s/√2 apart, so a dot of this radius just touches them.
    let full = s * std::f32::consts::FRAC_1_SQRT_2 / 2.0;
    let radius = radius.min(r.width().min(r.height()) / 2.0);
    let rows = (r.height() / (s / 2.0)).ceil() as i32;
    for j in 0..=rows {
        let y = r.top() + j as f32 * s / 2.0;
        let mut x = r.left() + if j % 2 == 1 { s / 2.0 } else { 0.0 };
        while x <= r.right() {
            let c = Pos2::new(x, y);
            x += s;
            let t = ((along(c) - lo) / span).clamp(0.0, 1.0);
            let d = (h.from + (h.to - h.from) * t) * full;
            if d < 0.4 {
                continue;
            }
            // Leave out the dots past a rounded corner.
            let cx = c.x.clamp(r.left() + radius, r.right() - radius);
            let cy = c.y.clamp(r.top() + radius, r.bottom() - radius);
            if (c - Pos2::new(cx, cy)).length() > radius - d.min(radius) {
                continue;
            }
            p.circle_filled(c, d, h.dot);
        }
    }
}

/// A sticker with a halftone screen on it: its shadow, its fill, the dots, then its outline.
/// The dots are laid straight, so give it a sticker with no tilt.
pub fn halftone_sticker(p: &egui::Painter, r: Rect, s: &Sticker, h: &Halftone) {
    sticker(p, r, &Sticker { line: 0.0, ..*s });
    halftone(p, r, s.radius, h);
    p.add(RectShape::stroke(r, corners(s.radius), Stroke::new(s.line, s.ink), StrokeKind::Inside));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retro_frame_keeps_the_fill_and_margins_and_adds_the_box() {
        let v = egui::Visuals::dark();
        let base = egui::Frame::NONE.fill(Color32::RED).inner_margin(egui::Margin::same(12));
        let f = retro_frame(base, &v);
        assert_eq!(f.fill, Color32::RED);
        assert_eq!(f.inner_margin, egui::Margin::same(12));
        assert_eq!(f.stroke, Stroke::new(RETRO_LINE, crate::theme::retro_frame(&v)));
        assert_eq!(f.shadow.offset, [RETRO_LIFT, RETRO_LIFT]);
        assert_eq!(f.shadow.blur, 0);
        assert_eq!(f.corner_radius, CornerRadius::same(crate::theme::r_button()));
    }
}
