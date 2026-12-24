//! How the shell's style (Modern, Retro or Glass) shapes the panel, the dock and pop-ups, beyond
//! their colors: the person's look (corners, opacity, fill, border) is kept, and each style draws
//! the parts on it its own way. Modern: flat capsules with a quiet hover and the accent for what is
//! open. Retro: the website's stickers, an ink line and a hard shadow, that items stand on under
//! the pointer and sink into when open, with the tray and the clock on stickers of their own and
//! the workspace in view pressed down in the accent. Glass: frosted chips with a
//! lit edge, and a soft glow in the accent for what is active (with the desktop's glow on).
//! Aged Beige: a late-90s taskbar from rivet-look's `beige` bevels, square two-tone buttons that
//! press in, the tray and clock in thin sunken wells, grips beside the launcher and workspaces,
//! and on dark a gloss with a line of the accent.
//!
//! Everything here is a few flat shapes, lines and at most one soft shadow per lit item, so it
//! stays cheap on a laptop's integrated graphics.

use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Stroke, Vec2};
use rivet_look::beige::{self, Bevel};
use rivet_look::palette::{luminance, mix};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Modern,
    Retro,
    Glass,
    Beige,
}

/// The style a surface is drawn in.
pub fn of(ctx: &egui::Context) -> Kind {
    match rivet_look::style::of(ctx) {
        rivet_look::style::Style::Modern => Kind::Modern,
        rivet_look::style::Style::Retro => Kind::Retro,
        rivet_look::style::Style::Glass => Kind::Glass,
        rivet_look::style::Style::Beige => Kind::Beige,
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
/// button corner, square in Aged Beige and in terminal mode.
pub fn item_radius(kind: Kind, h: f32) -> f32 {
    if rivet_look::theme::square() {
        return 0.0;
    }
    match kind {
        Kind::Beige => 0.0,
        Kind::Retro => 3.0,
        Kind::Modern | Kind::Glass => (h / 2.0).floor(),
    }
}

fn dark(v: &egui::Visuals) -> bool {
    luminance(v.panel_fill) < 0.5
}

/// Retro's sticker, as the website's: a fill inside an ink line, standing off a hard shadow down
/// and to the right by `lift` points (0: pressed down into it).
fn sticker(p: &egui::Painter, r: Rect, radius: f32, v: &egui::Visuals, fill: Color32, line: Color32, lift: f32) {
    if lift > 0.0 {
        p.rect_filled(r.translate(Vec2::splat(lift)), radius, rivet_look::theme::retro_ink(v));
    }
    p.rect_filled(r, radius, fill);
    p.rect_stroke(r, radius, Stroke::new(1.5, line), egui::StrokeKind::Inside);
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
/// under the pointer and the accent when open (Modern), a sticker on its shadow then sunk into it
/// (Retro), raised then pressed in (Aged Beige), frosted then lit (Glass).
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
        (Kind::Retro, State::Hover) => sticker(p, r, radius, v, mix(bg, fg, 0.06), rivet_look::theme::retro_line(v), 2.0),
        (Kind::Retro, State::Open) => sticker(p, r, radius, v, mix(bg, accent, 0.35), rivet_look::theme::retro_strong(v), 0.0),
        (Kind::Beige, State::Hover) => {
            let c = beige::of(v);
            beige::paint_filled(p, r, c.face, Bevel::Thin, &c);
        }
        (Kind::Beige, State::Open) => {
            let c = beige::of(v);
            beige::paint_filled(p, r, c.light, Bevel::Pressed, &c);
        }
        (Kind::Glass, State::Hover) => frost(p, r, radius, v, 1.0),
        (Kind::Glass, State::Open) => {
            glow(p, r, radius as u8, accent, 0.35);
            frost(p, r, radius, v, 1.3);
            p.rect_filled(r, radius, accent.gamma_multiply(0.18));
        }
    }
}

/// An item that's always a button, as the launcher is: Retro's sticker in the accent (sunk in when
/// open), Aged Beige's raised button, Glass's frosted chip, Modern's soft tile in the accent. Gives the color its symbol takes.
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
            // A sticker in the accent, on its shadow; sunk into it while open.
            let line = rivet_look::theme::retro_strong(v);
            let fill = if state == State::Hover { mix(accent, Color32::WHITE, 0.15) } else { accent };
            sticker(p, r, radius, v, fill, line, if state == State::Open { 0.0 } else { 2.0 });
            rivet_look::theme::on(fill)
        }
        Kind::Beige => {
            // The raised button at the panel's end that presses in, its symbol in the accent.
            let c = beige::of(v);
            let (fill, bevel) = match state {
                State::Open => (c.light, Bevel::Pressed),
                State::Hover => (mix(c.face, c.highlight, 0.25), Bevel::Raised),
                State::Rest => (c.face, Bevel::Raised),
            };
            beige::paint_filled(p, r, fill, bevel, &c);
            if rivet_look::theme::contrast(c.accent, fill) >= 3.0 { c.accent } else { c.text }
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

/// Aged Beige's thin sunken well, holding the tray's icons or the clock.
pub fn tray_well(p: &egui::Painter, r: Rect, v: &egui::Visuals) {
    let c = beige::of(v);
    beige::paint_filled(p, r, c.face, Bevel::ThinSunken, &c);
}

/// Aged Beige's grip across the panel at `at`: a thin raised bar, as beside a taskbar's buttons.
pub fn grip(p: &egui::Painter, at: f32, from: f32, to: f32, vert: bool, v: &egui::Visuals) {
    let c = beige::of(v);
    let r = if vert { Rect::from_min_max(Pos2::new(from, at - 1.5), Pos2::new(to, at + 1.5)) } else { Rect::from_min_max(Pos2::new(at - 1.5, from), Pos2::new(at + 1.5, to)) };
    beige::paint(p, r, Bevel::Thin, &c);
}

/// Retro's tag holding the tray's icons or the clock: a quiet sticker on a small shadow. Gives
/// the room it took for its shadow, so what's on it can sit on its face.
pub fn tag(p: &egui::Painter, r: Rect, v: &egui::Visuals) -> Rect {
    let r = Rect::from_min_max(r.min, r.max - Vec2::splat(2.0));
    sticker(p, r, rivet_look::theme::r_xs() as f32, v, mix(v.panel_fill, v.text_color(), 0.04), rivet_look::theme::retro_line(v), 2.0);
    r
}

/// A workspace's pill (the Pills and Squares styles): its fill, and the color its label takes
/// with how far it's pressed in. Modern: empty ones bare, busy ones a quiet capsule, the one in
/// view the accent. Retro: stickers on their shadows, the one in view pressed down into its shadow
/// in the accent. Aged Beige: taskbar buttons, the one in view pressed in.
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
            // Each a sticker standing off its shadow; the one in view pressed down onto it.
            let up = Rect::from_min_max(r.min, r.max - Vec2::splat(2.0));
            if active {
                sticker(p, up.translate(Vec2::splat(2.0)), radius, v, accent, rivet_look::theme::retro_strong(v), 0.0);
                return (rivet_look::theme::on(accent), Vec2::splat(1.0));
            }
            if busy || hot {
                sticker(p, up, radius, v, mix(bg, fg, if hot { 0.12 } else { 0.05 }), rivet_look::theme::retro_line(v), 2.0);
                (fg, Vec2::new(-1.0, -1.0))
            } else {
                p.rect_stroke(up, radius, Stroke::new(1.0, mix(bg, fg, 0.25)), egui::StrokeKind::Inside);
                (weak, Vec2::new(-1.0, -1.0))
            }
        }
        Kind::Beige => {
            // Taskbar buttons: raised, the one in view pressed in on a lighter face with its
            // name in the accent; empty ones flat until pointed at.
            let c = beige::of(v);
            if active {
                beige::paint_filled(p, r, c.light, Bevel::Pressed, &c);
                let col = if rivet_look::theme::contrast(c.accent, c.light) >= 4.5 { c.accent } else { c.text };
                return (col, Vec2::splat(1.0));
            }
            if busy {
                beige::paint_filled(p, r, if hot { mix(c.face, c.highlight, 0.25) } else { c.face }, Bevel::Raised, &c);
                (c.text, Vec2::ZERO)
            } else {
                if hot {
                    beige::paint_filled(p, r, c.face, Bevel::Thin, &c);
                }
                (c.weak, Vec2::ZERO)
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
        Kind::Beige => {
            let c = beige::of(v);
            let r = Rect::from_center_size(at, Vec2::new(8.0, 4.0));
            beige::paint_filled(p, r, color, Bevel::Thin, &c);
        }
        Kind::Glass => {
            if rivet_look::style::glow() {
                p.add(egui::Shadow { offset: [0, 0], blur: 8, spread: 0, color: color.gamma_multiply(0.7) }.as_shape(Rect::from_center_size(at, Vec2::splat(4.0)), 2));
            }
            p.circle_filled(at, 2.5, color);
        }
    }
}

/// The finish on a surface's face after its fill: Glass's light along its bottom edge (the top's is
/// the theme's own, `rivet_look::glass::paint_light`), Aged Beige's window bevel; Modern and Retro
/// (whose ink line and hard shadow are the surface's own) have none. True when it drew the
/// surface's edge itself.
pub fn finish(p: &egui::Painter, r: Rect, radius: CornerRadius, v: &egui::Visuals, alpha: f32) -> bool {
    if rivet_look::style::beige(p.ctx()) && alpha >= 0.9 {
        // Aged Beige: a window's two-tone bevel stands for the outline, and the dark look's gloss.
        let c = beige::of(v);
        beige::paint_filled(p, r, v.panel_fill.gamma_multiply(alpha), Bevel::Window, &c);
        return true;
    }
    if rivet_look::style::glass(p.ctx()) && alpha > 0.0 {
        // Light caught along the bottom inside edge too, as the edge of a pane of glass.
        let dark = dark(v);
        let k = radius.sw.max(radius.se) as f32;
        let y = r.bottom() - 1.5;
        p.line_segment([Pos2::new(r.left() + k, y), Pos2::new(r.right() - k, y)], Stroke::new(1.0, Color32::from_white_alpha(if dark { 14 } else { 110 })));
    }
    false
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
        assert_eq!(item_radius(Kind::Beige, 22.0), 0.0);
    }
}
