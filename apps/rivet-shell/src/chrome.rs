//! How the shell's style (Modern, Retro or Glass) shapes the panel, the dock and pop-ups, beyond
//! their colors: the person's look (corners, opacity, fill, border) is kept, and each style draws
//! the parts on it its own way. Modern: flat capsules with a quiet hover and the accent for what is
//! open. Retro: edges lit from the top left, items raised under the pointer and pressed in when
//! open, sunken wells for the tray and the clock, etched separators. Glass: frosted chips with a
//! lit edge, and a soft glow in the accent for what is active (with the desktop's glow on).
//!
//! Everything here is a few flat shapes, lines and at most one soft shadow per lit item, so it
//! stays cheap on a laptop's integrated graphics.

use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Stroke, Vec2};
use rivet_look::palette::{luminance, mix};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Modern,
    Retro,
    Glass,
}

/// The style a surface is drawn in.
pub fn of(ctx: &egui::Context) -> Kind {
    match rivet_look::style::of(ctx) {
        // Aged Beige's own panel is still to come (APPS-443): Modern's until then, never Retro's.
        rivet_look::style::Style::Modern | rivet_look::style::Style::Beige => Kind::Modern,
        rivet_look::style::Style::Retro => Kind::Retro,
        rivet_look::style::Style::Glass => Kind::Glass,
    }
}

/// What an item is doing: at rest, under the pointer, or with its pop-up open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Rest,
    Hover,
    Open,
}

impl State {
    pub fn of(hot: bool, open: bool) -> State {
        if open {
            State::Open
        } else if hot {
            State::Hover
        } else {
            State::Rest
        }
    }
}

/// The corner radius of an item's fill `h` points thick: a capsule in Modern and Glass, Retro's
/// button corner, square in terminal mode.
pub fn item_radius(kind: Kind, h: f32) -> f32 {
    if rivet_look::theme::square() {
        return 0.0;
    }
    match kind {
        Kind::Retro => 3.0,
        Kind::Modern | Kind::Glass => (h / 2.0).floor(),
    }
}

fn dark(v: &egui::Visuals) -> bool {
    luminance(v.panel_fill) < 0.5
}

/// Retro's lit and shaded edge colors on `fill`.
fn edges(fill: Color32, dark: bool) -> (Color32, Color32) {
    if dark { (mix(fill, Color32::WHITE, 0.24), mix(fill, Color32::BLACK, 0.55)) } else { (mix(fill, Color32::WHITE, 0.85), mix(fill, Color32::BLACK, 0.3)) }
}

/// A bevel along the inside of `r`: lit from the top left, shaded at the bottom right when
/// `raised`, the other way round when sunken. Follows the corners, so it suits any radius.
pub fn bevel(p: &egui::Painter, r: Rect, radius: impl Into<CornerRadius>, fill: Color32, dark: bool, raised: bool, width: f32) {
    let (hi, lo) = edges(fill, dark);
    let (lit, shade) = if raised { (hi, lo) } else { (lo, hi) };
    let radius: CornerRadius = radius.into();
    let inner = r.shrink(width / 2.0);
    let c = egui::epaint::CornerRadiusF32::from(radius);
    let k = |x: f32| (x - width / 2.0).max(0.0);
    let rr = egui::epaint::CornerRadiusF32 { nw: k(c.nw), ne: k(c.ne), sw: k(c.sw), se: k(c.se) };
    let mut ring = Vec::new();
    egui::epaint::tessellator::path::rounded_rectangle(&mut ring, egui::epaint::RoundedRect::new(inner, rr));
    ring.dedup();
    let n = ring.len();
    if n < 2 {
        return;
    }
    let toward = Vec2::new(-1.0, -1.0).normalized();
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        let mid = a + (b - a) / 2.0;
        let d = (b - a).normalized();
        let mut out = Vec2::new(d.y, -d.x);
        if out.dot(mid - inner.center()) < 0.0 {
            out = -out;
        }
        // Lit where it faces the top left, shaded where it faces away, blended round the corners.
        let t = ((out.dot(toward) * 1.6 + 1.0) / 2.0).clamp(0.0, 1.0);
        p.line_segment([a, b], Stroke::new(width, mix(shade, lit, t)));
    }
}

/// A soft glow in `color` round `r`, as the desktop's glowing buttons have (none with the glow off).
pub fn glow(p: &egui::Painter, r: Rect, radius: impl Into<CornerRadius>, color: Color32, strength: f32) {
    if !rivet_look::style::glow() || strength <= 0.0 {
        return;
    }
    p.add(egui::Shadow { offset: [0, 0], blur: 12, spread: 0, color: color.gamma_multiply(strength) }.as_shape(r, radius));
}

/// Glass's frosted chip: a milky fill with a lit line along its top.
fn frost(p: &egui::Painter, r: Rect, radius: f32, v: &egui::Visuals, strong: f32) {
    let dark = dark(v);
    let a = |x: f32| (x * strong).clamp(0.0, 255.0) as u8;
    let fill = if dark { Color32::from_white_alpha(a(22.0)) } else { Color32::from_white_alpha(a(120.0)) };
    p.rect_filled(r, radius, fill);
    let edge = if dark { Color32::from_white_alpha(a(40.0)) } else { Color32::from_black_alpha(a(16.0)) };
    p.rect_stroke(r, radius, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
    let top = Color32::from_white_alpha(if dark { a(60.0) } else { a(230.0) });
    let k = radius.min(r.height() / 2.0);
    p.line_segment([Pos2::new(r.left() + k, r.top() + 0.5), Pos2::new(r.right() - k, r.top() + 0.5)], Stroke::new(1.0, top));
}

/// An item's fill under its symbol or text, for its state: nothing at rest, a quiet capsule
/// under the pointer and the accent when open (Modern), raised then pressed in (Retro), frosted
/// then lit (Glass).
pub fn item(p: &egui::Painter, r: Rect, v: &egui::Visuals, accent: Color32, kind: Kind, state: State) {
    item_in(p, r, item_radius(kind, r.height().min(r.width())), v, accent, kind, state);
}

/// `item` with corners of its own (the dock's tiles, kept concentric with it; Retro's stay its
/// button corner).
pub fn item_in(p: &egui::Painter, r: Rect, radius: f32, v: &egui::Visuals, accent: Color32, kind: Kind, state: State) {
    let radius = if kind == Kind::Retro { item_radius(kind, r.height()) } else { radius };
    let fg = v.text_color();
    let bg = v.panel_fill;
    match (kind, state) {
        (_, State::Rest) => {}
        (Kind::Modern, State::Hover) => {
            p.rect_filled(r, radius, mix(bg, fg, 0.08));
        }
        (Kind::Modern, State::Open) => {
            p.rect_filled(r, radius, mix(bg, accent, 0.22));
        }
        (Kind::Retro, State::Hover) => {
            let fill = mix(bg, fg, 0.05);
            p.rect_filled(r, radius, fill);
            bevel(p, r, radius as u8, fill, dark(v), true, 1.0);
        }
        (Kind::Retro, State::Open) => {
            let fill = mix(bg, Color32::BLACK, if dark(v) { 0.22 } else { 0.08 });
            p.rect_filled(r, radius, fill);
            bevel(p, r, radius as u8, bg, dark(v), false, 1.0);
        }
        (Kind::Glass, State::Hover) => frost(p, r, radius, v, 1.0),
        (Kind::Glass, State::Open) => {
            glow(p, r, radius as u8, accent, 0.35);
            frost(p, r, radius, v, 1.3);
            p.rect_filled(r, radius, accent.gamma_multiply(0.18));
        }
    }
}

/// An item that's always a button, as the launcher is: Retro's raised button (pressed in when
/// open), Glass's frosted chip, Modern's soft tile in the accent. Gives the color its symbol takes.
pub fn plate(p: &egui::Painter, r: Rect, v: &egui::Visuals, accent: Color32, kind: Kind, state: State) -> Color32 {
    let radius = item_radius(kind, r.height().min(r.width()));
    let bg = v.panel_fill;
    match kind {
        Kind::Modern => {
            let t = match state {
                State::Rest => 0.14,
                State::Hover => 0.22,
                State::Open => 0.32,
            };
            let fill = mix(bg, accent, t);
            p.rect_filled(r, radius, fill);
            if rivet_look::theme::contrast(accent, fill) >= 3.0 { accent } else { v.text_color() }
        }
        Kind::Retro => {
            if state == State::Open {
                item(p, r, v, accent, kind, State::Open);
            } else {
                let fill = mix(bg, v.text_color(), if state == State::Hover { 0.1 } else { 0.05 });
                p.rect_filled(r, radius, fill);
                bevel(p, r, radius as u8, fill, dark(v), true, 1.0);
            }
            v.text_color()
        }
        Kind::Glass => {
            if state == State::Open {
                item(p, r, v, accent, kind, State::Open);
            } else {
                if state == State::Hover {
                    glow(p, r, radius as u8, accent, 0.25);
                }
                frost(p, r, radius, v, if state == State::Hover { 1.3 } else { 0.9 });
            }
            v.text_color()
        }
    }
}

/// Glass's frosted chip under a group of things (the tray, the clock, the workspaces' track).
pub fn chip(p: &egui::Painter, r: Rect, v: &egui::Visuals) {
    frost(p, r, item_radius(Kind::Glass, r.height()), v, 0.9);
}

/// Retro's sunken well, holding the tray's icons or the clock, as on a classic panel.
pub fn well(p: &egui::Painter, r: Rect, v: &egui::Visuals) {
    let bg = v.panel_fill;
    let fill = mix(bg, Color32::BLACK, if dark(v) { 0.16 } else { 0.05 });
    let radius = rivet_look::theme::r_xs();
    p.rect_filled(r, radius, fill);
    bevel(p, r, radius, bg, dark(v), false, 1.0);
}

/// Retro's etched separator across the panel at `at` (upright on a top or bottom panel).
pub fn etch(p: &egui::Painter, at: f32, from: f32, to: f32, vert: bool, v: &egui::Visuals) {
    let (hi, lo) = edges(v.panel_fill, dark(v));
    let line = |off: f32, c: Color32| {
        let pts = if vert { [Pos2::new(from, at + off), Pos2::new(to, at + off)] } else { [Pos2::new(at + off, from), Pos2::new(at + off, to)] };
        p.line_segment(pts, Stroke::new(1.0, c));
    };
    line(-0.5, lo);
    line(0.5, hi);
}

/// A workspace's pill (the Pills and Squares styles): its fill, and the color its label takes
/// with how far it's pressed in. Modern: empty ones bare, busy ones a quiet capsule, the one in
/// view the accent. Retro: raised buttons, the one in view pressed in and filled with the accent.
/// Glass: on a frosted track (`chip`), the one in view the accent with a glow. `square` keeps the Squares
/// style's corners.
#[allow(clippy::too_many_arguments)]
pub fn workspace(p: &egui::Painter, r: Rect, v: &egui::Visuals, accent: Color32, kind: Kind, active: bool, busy: bool, hot: bool, square: bool) -> (Color32, Vec2) {
    let fg = v.text_color();
    let weak = v.weak_text_color();
    let bg = v.panel_fill;
    let radius = if square && kind != Kind::Retro { 6.0f32.min(item_radius(kind, r.height())) } else { item_radius(kind, r.height()) };
    match kind {
        Kind::Modern => {
            if active {
                p.rect_filled(r, radius, accent);
                return (rivet_look::theme::on(accent), Vec2::ZERO);
            }
            let t = if hot {
                0.14
            } else if busy {
                0.08
            } else {
                0.0
            };
            if t > 0.0 {
                p.rect_filled(r, radius, mix(bg, fg, t));
            }
            (if busy || hot { fg } else { weak }, Vec2::ZERO)
        }
        Kind::Retro => {
            if active {
                p.rect_filled(r, radius, accent);
                bevel(p, r, radius as u8, accent, luminance(accent) < 0.5, false, 1.0);
                p.rect_stroke(r, radius, Stroke::new(1.0, rivet_look::theme::retro_strong(v)), egui::StrokeKind::Outside);
                return (rivet_look::theme::on(accent), Vec2::splat(1.0));
            }
            if busy || hot {
                let fill = mix(bg, fg, if hot { 0.12 } else { 0.06 });
                p.rect_filled(r, radius, fill);
                bevel(p, r, radius as u8, fill, dark(v), true, 1.0);
                (fg, Vec2::ZERO)
            } else {
                p.rect_stroke(r, radius, Stroke::new(1.0, mix(bg, fg, 0.18)), egui::StrokeKind::Inside);
                (weak, Vec2::ZERO)
            }
        }
        Kind::Glass => {
            if active {
                glow(p, r, radius as u8, accent, 0.55);
                p.rect_filled(r, radius, accent);
                let k = radius.min(r.height() / 2.0);
                p.line_segment([Pos2::new(r.left() + k, r.top() + 1.0), Pos2::new(r.right() - k, r.top() + 1.0)], Stroke::new(1.0, Color32::from_white_alpha(90)));
                return (rivet_look::theme::on(accent), Vec2::ZERO);
            }
            // The others sit bare on the workspaces' frosted track.
            if hot {
                frost(p, r, radius, v, 1.4);
            }
            (if busy || hot { fg } else { weak }, Vec2::ZERO)
        }
    }
}

/// A running app's mark under its icon in the dock: Modern a short bar, Retro a small square
/// outlined in ink, Glass a dot with a glow.
pub fn running(p: &egui::Painter, at: Pos2, color: Color32, kind: Kind, v: &egui::Visuals) {
    match kind {
        Kind::Modern => {
            p.rect_filled(Rect::from_center_size(at, Vec2::new(10.0, 3.0)), 1.5, color);
        }
        Kind::Retro => {
            let r = Rect::from_center_size(at, Vec2::splat(4.0));
            p.rect_filled(r, CornerRadius::ZERO, color);
            p.rect_stroke(r, CornerRadius::ZERO, Stroke::new(1.0, rivet_look::theme::retro_strong(v)), egui::StrokeKind::Outside);
        }
        Kind::Glass => {
            if rivet_look::style::glow() {
                p.add(egui::Shadow { offset: [0, 0], blur: 8, spread: 0, color: color.gamma_multiply(0.7) }.as_shape(Rect::from_center_size(at, Vec2::splat(4.0)), 2));
            }
            p.circle_filled(at, 2.5, color);
        }
    }
}

/// The finish on a surface's face after its fill: Retro's raised edge inside its ink outline, Glass's
/// light along its bottom edge (the top's is the theme's own, `rivet_look::glass::paint_light`);
/// Modern has none.
pub fn finish(p: &egui::Painter, r: Rect, radius: CornerRadius, v: &egui::Visuals, alpha: f32, border: bool) {
    if rivet_look::style::glass(p.ctx()) && alpha > 0.0 {
        // Light caught along the bottom inside edge too, as the edge of a pane of glass.
        let dark = dark(v);
        let k = radius.sw.max(radius.se) as f32;
        let y = r.bottom() - 1.5;
        p.line_segment([Pos2::new(r.left() + k, y), Pos2::new(r.right() - k, y)], Stroke::new(1.0, Color32::from_white_alpha(if dark { 14 } else { 110 })));
        return;
    }
    // Only with its outline: the Borders switch takes the edge off with it.
    if rivet_look::style::retro(p.ctx()) && alpha >= 0.9 && border {
        let inset: u8 = 2;
        let rr = CornerRadius { nw: radius.nw.saturating_sub(inset), ne: radius.ne.saturating_sub(inset), sw: radius.sw.saturating_sub(inset), se: radius.se.saturating_sub(inset) };
        bevel(p, r.shrink(inset as f32), rr, v.panel_fill, dark(v), true, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn states_put_open_first() {
        assert_eq!(State::of(true, true), State::Open);
        assert_eq!(State::of(true, false), State::Hover);
        assert_eq!(State::of(false, false), State::Rest);
    }

    #[test]
    fn retro_keeps_its_button_corner_and_the_others_are_capsules() {
        assert_eq!(item_radius(Kind::Retro, 22.0), 3.0);
        assert_eq!(item_radius(Kind::Modern, 22.0), 11.0);
        assert_eq!(item_radius(Kind::Glass, 23.0), 11.0);
    }

    #[test]
    fn a_bevel_is_lit_and_shaded_the_way_it_stands() {
        let (hi, lo) = edges(Color32::from_gray(60), true);
        assert!(luminance(hi) > luminance(lo));
        let (hi, lo) = edges(Color32::from_gray(230), false);
        assert!(luminance(hi) > luminance(lo));
    }
}
