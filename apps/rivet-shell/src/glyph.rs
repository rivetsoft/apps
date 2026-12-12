//! The shell's small drawn symbols (so they look alike on every icon theme).

use eframe::egui::{self, Color32, Pos2, Rect, Shape, Stroke, Vec2};

use rivet_look::glyphs::{self, Glyph};

/// One of the symbols every Rivet app shares, `size` points square around `c`.
fn shared(p: &egui::Painter, c: Pos2, size: f32, g: Glyph, col: Color32) {
    glyphs::paint(p, Rect::from_center_size(c, Vec2::splat(size)), g, col);
}

pub fn power(p: &egui::Painter, c: Pos2, col: Color32) {
    shared(p, c, 16.0, Glyph::Power, col);
}

pub fn moon(p: &egui::Painter, c: Pos2, col: Color32, _on: bool) {
    shared(p, c, 16.0, Glyph::Moon, col);
}

pub fn refresh(p: &egui::Painter, c: Pos2, col: Color32) {
    shared(p, c, 15.0, Glyph::Refresh, col);
}

/// A play triangle, or pause bars.
pub fn play(p: &egui::Painter, c: Pos2, play: bool, col: Color32) {
    shared(p, c, 13.0, if play { Glyph::Play } else { Glyph::Pause }, col);
}

pub fn skip(p: &egui::Painter, c: Pos2, forward: bool, col: Color32) {
    shared(p, c, 13.0, if forward { Glyph::Next } else { Glyph::Previous }, col);
}

/// A cross `r` from its middle to each corner.
pub fn x(p: &egui::Painter, c: Pos2, r: f32, col: Color32) {
    shared(p, c, r * 3.0, Glyph::Close, col);
}

pub fn check(p: &egui::Painter, c: Pos2, col: Color32) {
    shared(p, c, 13.0, Glyph::Check, col);
}

/// A small padlock (a secured network).
pub fn lock(p: &egui::Painter, c: Pos2, col: Color32) {
    shared(p, c, 11.0, Glyph::Lock, col);
}

pub fn speaker(p: &egui::Painter, c: Pos2, muted: bool, col: Color32) {
    shared(p, c, 16.0, if muted { Glyph::Muted } else { Glyph::Volume(2) }, col);
}

fn arc(p: &egui::Painter, c: Pos2, r: f32, from: f32, to: f32, s: Stroke) {
    let n = 14;
    let pts: Vec<Pos2> = (0..=n)
        .map(|i| {
            let a = from + (to - from) * i as f32 / n as f32;
            c + Vec2::new(a.cos(), a.sin()) * r
        })
        .collect();
    p.add(Shape::line(pts, s));
}

pub fn grid(p: &egui::Painter, c: Pos2, col: Color32) {
    for i in -1..=1 {
        for j in -1..=1 {
            p.circle_filled(c + Vec2::new(i as f32 * 5.0, j as f32 * 5.0), 1.7, col);
        }
    }
}

/// Rivetsoft's mark at 16 px, its hand-tuned pixel master: a rivet tilted in a thin ring, its head
/// slipping out at the top left through a gap in the ring. Ring and shank in the text color, the
/// head in the accent with a lighter shine. The Rivet menu's own symbol.
const RIVET_MARK: [&str; 16] = [
    "................",
    ".....PP.........",
    "...PPPPd.oo.....",
    "..PPPPd....oo...",
    ".PtPPd.......o..",
    ".tPPddd.......o.",
    ".PPd.dd.......o.",
    "..d...dd.......o",
    ".......dd......o",
    "..o.....dd.....o",
    "..o......d.....o",
    "...o..........o.",
    "...o..........o.",
    "....o........o..",
    ".....oo....oo...",
    ".......oooo.....",
];

pub fn rivet(p: &egui::Painter, c: Pos2, col: Color32, accent: Color32) {
    let ppp = p.ctx().pixels_per_point();
    let snap = |v: f32| (v * ppp).round() / ppp;
    let origin = Pos2::new(snap(c.x - 8.0), snap(c.y - 8.0));
    let shine = rivet_look::palette::mix(accent, Color32::WHITE, 0.55);
    // Plain quads, not rect_filled: its feathering would fade the one-pixel runs away.
    let mut mesh = egui::Mesh::default();
    for (y, row) in RIVET_MARK.iter().enumerate() {
        let row = row.as_bytes();
        let mut x = 0;
        while x < row.len() {
            let ch = row[x];
            let mut end = x + 1;
            while end < row.len() && row[end] == ch {
                end += 1;
            }
            let fill = match ch {
                b'P' => Some(accent),
                b't' => Some(shine),
                b'd' | b'o' => Some(col),
                _ => None,
            };
            if let Some(fill) = fill {
                let r = Rect::from_min_max(origin + Vec2::new(x as f32, y as f32), origin + Vec2::new(end as f32, y as f32 + 1.0));
                mesh.add_colored_rect(r, fill);
            }
            x = end;
        }
    }
    p.add(Shape::mesh(mesh));
}

pub fn gear(p: &egui::Painter, c: Pos2, col: Color32) {
    let s = Stroke::new(1.7, col);
    p.circle_stroke(c, 5.2, s);
    p.circle_filled(c, 1.8, col);
    for k in 0..8 {
        let a = k as f32 * std::f32::consts::FRAC_PI_4;
        let d = Vec2::new(a.cos(), a.sin());
        p.line_segment([c + d * 5.2, c + d * 7.6], Stroke::new(2.2, col));
    }
}

/// The quick settings item's symbol, as chosen.
pub fn quick(p: &egui::Painter, c: Pos2, col: Color32, icon: crate::config::QuickIcon) {
    use crate::config::QuickIcon;
    match icon {
        QuickIcon::Sliders => sliders(p, c, col),
        QuickIcon::Gear => gear(p, c, col),
        // Two switches: the upper one on (filled, knob to the right), the lower one off.
        QuickIcon::Toggles => {
            let s = Stroke::new(1.5, col);
            let size = Vec2::new(15.0, 7.0);
            let on = Rect::from_center_size(c + Vec2::new(0.0, -4.5), size);
            let off = Rect::from_center_size(c + Vec2::new(0.0, 4.5), size);
            p.rect_filled(on, 3.5, col); // check-app: allow (part of a symbol, at its own scale)
            p.circle_filled(on.right_center() - Vec2::new(3.5, 0.0), 2.0, Color32::from_black_alpha(150));
            p.rect_stroke(off.shrink(0.75), 2.75, s, egui::StrokeKind::Middle); // check-app: allow (part of a symbol, at its own scale)
            p.circle_filled(off.left_center() + Vec2::new(3.5, 0.0), 1.5, col);
        }
        // Four tiles, the first lit.
        QuickIcon::Tiles => {
            let s = Stroke::new(1.5, col);
            for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let r = Rect::from_center_size(c + Vec2::new(dx * 4.5, dy * 4.5), Vec2::splat(7.0));
                if dx < 0.0 && dy < 0.0 {
                    p.rect_filled(r, 1.5, col); // check-app: allow (part of a symbol, at its own scale)
                } else {
                    p.rect_stroke(r.shrink(0.75), 0.75, s, egui::StrokeKind::Middle); // check-app: allow (part of a symbol, at its own scale)
                }
            }
        }
    }
}

/// Three sliders: quick settings.
pub fn sliders(p: &egui::Painter, c: Pos2, col: Color32) {
    let s = Stroke::new(1.6, col);
    for (dy, knob) in [(-5.0, 3.0), (0.0, -3.5), (5.0, 1.0)] {
        p.line_segment([c + Vec2::new(-7.5, dy), c + Vec2::new(7.5, dy)], s);
        p.circle_filled(c + Vec2::new(knob, dy), 2.4, col);
    }
}

pub fn bell(p: &egui::Painter, c: Pos2, col: Color32, off: bool) {
    let s = Stroke::new(1.6, col);
    use std::f32::consts::PI;
    arc(p, c + Vec2::new(0.0, -1.5), 4.5, PI, 2.0 * PI, s);
    p.line_segment([c + Vec2::new(-4.5, -1.5), c + Vec2::new(-5.5, 4.0)], s);
    p.line_segment([c + Vec2::new(4.5, -1.5), c + Vec2::new(5.5, 4.0)], s);
    p.line_segment([c + Vec2::new(-7.0, 4.0), c + Vec2::new(7.0, 4.0)], s);
    p.circle_filled(c + Vec2::new(0.0, 6.5), 1.5, col);
    p.circle_filled(c + Vec2::new(0.0, -7.0), 1.1, col);
    if off {
        p.line_segment([c + Vec2::new(-7.0, -7.0), c + Vec2::new(7.0, 7.0)], Stroke::new(1.8, col));
    }
}

pub fn sun(p: &egui::Painter, c: Pos2, col: Color32) {
    p.circle_stroke(c, 3.6, Stroke::new(1.6, col));
    for k in 0..8 {
        let a = k as f32 * std::f32::consts::FRAC_PI_4;
        let d = Vec2::new(a.cos(), a.sin());
        p.line_segment([c + d * 5.8, c + d * 7.8], Stroke::new(1.5, col));
    }
}

/// A pencil, slanting up to the right: edit.
pub fn pencil(p: &egui::Painter, c: Pos2, col: Color32) {
    let s = Stroke::new(1.4, col);
    let (a, b) = (Vec2::new(0.71, -0.71), Vec2::new(0.71, 0.71));
    let tip = c - a * 6.5;
    let (l, r) = (tip + a * 3.0 - b * 1.9, tip + a * 3.0 + b * 1.9);
    p.add(Shape::closed_line(vec![tip, l, l + a * 8.5, r + a * 8.5, r], s));
    p.line_segment([l + a * 6.5, r + a * 6.5], s);
}

/// A push pin, upright; filled when pinned.
pub fn pin(p: &egui::Painter, c: Pos2, col: Color32, filled: bool) {
    let s = Stroke::new(1.4, col);
    let body = vec![c + Vec2::new(-2.5, -7.0), c + Vec2::new(2.5, -7.0), c + Vec2::new(2.5, -2.5), c + Vec2::new(5.0, 1.0), c + Vec2::new(-5.0, 1.0), c + Vec2::new(-2.5, -2.5)];
    if filled {
        p.add(Shape::convex_polygon(body, col, Stroke::NONE));
    } else {
        p.add(Shape::closed_line(body, s));
    }
    p.line_segment([c + Vec2::new(0.0, 1.0), c + Vec2::new(0.0, 7.5)], s);
}

/// A four-pointed sparkle and a small one: AI. Curved sides, drawn as an outline.
pub fn spark(p: &egui::Painter, c: Pos2, col: Color32) {
    let star = |c: Pos2, r: f32| -> Vec<Pos2> {
        // Each side bows in towards the middle (a quadratic curve through a point near it).
        let tips = [Vec2::new(0.0, -r), Vec2::new(r, 0.0), Vec2::new(0.0, r), Vec2::new(-r, 0.0)];
        let mut pts = Vec::new();
        for i in 0..4 {
            let (a, b) = (tips[i], tips[(i + 1) % 4]);
            let k = (a + b) * 0.16;
            for s in 0..6 {
                let t = s as f32 / 6.0;
                pts.push(c + a * (1.0 - t) * (1.0 - t) + k * 2.0 * t * (1.0 - t) + b * t * t);
            }
        }
        pts
    };
    p.add(Shape::closed_line(star(c + Vec2::new(-1.5, 1.5), 7.0), Stroke::new(1.5, col)));
    p.add(Shape::convex_polygon(star(c + Vec2::new(5.5, -5.5), 2.8).into_iter().step_by(6).collect(), col, Stroke::NONE));
}

pub fn bluetooth(p: &egui::Painter, c: Pos2, col: Color32, _on: bool) {
    let pts = vec![c + Vec2::new(-4.5, -4.0), c + Vec2::new(4.0, 3.5), c + Vec2::new(0.0, 7.5), c + Vec2::new(0.0, -7.5), c + Vec2::new(4.0, -3.5), c + Vec2::new(-4.5, 4.0)];
    p.add(Shape::line(pts, Stroke::new(1.6, col)));
}

pub fn cup(p: &egui::Painter, c: Pos2, col: Color32, _on: bool) {
    let s = Stroke::new(1.6, col);
    let body = vec![c + Vec2::new(-6.0, -2.0), c + Vec2::new(-5.0, 5.5), c + Vec2::new(3.0, 5.5), c + Vec2::new(4.0, -2.0), c + Vec2::new(-6.0, -2.0)];
    p.add(Shape::line(body, s));
    use std::f32::consts::PI;
    arc(p, c + Vec2::new(4.5, 1.2), 2.6, -PI / 2.0, PI / 2.0, s);
    for dx in [-3.0, 1.0] {
        p.line_segment([c + Vec2::new(dx, -7.5), c + Vec2::new(dx, -4.5)], Stroke::new(1.4, col));
    }
}

/// A window over another (floating windows): the front one filled when it is on.
pub fn floating(p: &egui::Painter, c: Pos2, col: Color32, on: bool) {
    let back = egui::Rect::from_min_size(c + Vec2::new(-7.0, -7.0), Vec2::new(9.5, 8.0));
    let front = egui::Rect::from_min_size(c + Vec2::new(-2.5, -1.0), Vec2::new(9.5, 8.0));
    p.rect_stroke(back, 1.5, Stroke::new(1.5, col), egui::StrokeKind::Middle); // check-app: allow (part of a symbol, at its own scale)
    p.rect_filled(front.expand(1.5), 2.5, if on { col } else { Color32::TRANSPARENT }); // check-app: allow (part of a symbol, at its own scale)
    p.rect_stroke(front, 1.5, Stroke::new(1.5, col), egui::StrokeKind::Middle); // check-app: allow (part of a symbol, at its own scale)
}

/// Windows in columns side by side, the middle one in front.
pub fn columns(p: &egui::Painter, c: Pos2, col: Color32) {
    let s = Stroke::new(1.5, col);
    for x in [-7.0, 3.0] {
        p.rect_stroke(egui::Rect::from_min_size(c + Vec2::new(x, -6.5), Vec2::new(4.0, 13.0)), 1.0, s, egui::StrokeKind::Middle); // check-app: allow (part of a symbol, at its own scale)
    }
    p.rect_filled(egui::Rect::from_min_size(c + Vec2::new(-1.75, -7.25), Vec2::new(3.5, 14.5)), 1.0, col); // check-app: allow (part of a symbol, at its own scale)
}

/// Windows in rows one under the other.
pub fn rows(p: &egui::Painter, c: Pos2, col: Color32) {
    let s = Stroke::new(1.5, col);
    for y in [-7.0, 3.0] {
        p.rect_stroke(egui::Rect::from_min_size(c + Vec2::new(-6.5, y), Vec2::new(13.0, 4.0)), 1.0, s, egui::StrokeKind::Middle); // check-app: allow (part of a symbol, at its own scale)
    }
    p.rect_filled(egui::Rect::from_min_size(c + Vec2::new(-7.25, -1.75), Vec2::new(14.5, 3.5)), 1.0, col); // check-app: allow (part of a symbol, at its own scale)
}

/// A small arrow head, pointing right or left.
pub fn chevron(p: &egui::Painter, c: Pos2, col: Color32, right: bool) {
    let d = if right { 1.0 } else { -1.0 };
    p.add(Shape::line(vec![c + Vec2::new(-2.0 * d, -4.5), c + Vec2::new(2.5 * d, 0.0), c + Vec2::new(-2.0 * d, 4.5)], Stroke::new(1.6, col)));
}

pub fn bolt(p: &egui::Painter, c: Pos2, col: Color32, _on: bool) {
    let pts = vec![c + Vec2::new(1.5, -8.0), c + Vec2::new(-5.0, 1.0), c + Vec2::new(-0.5, 1.0), c + Vec2::new(-1.5, 8.0), c + Vec2::new(5.0, -1.0), c + Vec2::new(0.5, -1.0), c + Vec2::new(1.5, -8.0)];
    p.add(Shape::line(pts, Stroke::new(1.5, col)));
}

/// A shield (a VPN): filled when it is on.
pub fn vpn(p: &egui::Painter, c: Pos2, col: Color32, on: bool) {
    let pts = vec![c + Vec2::new(0.0, -7.5), c + Vec2::new(6.0, -5.0), c + Vec2::new(6.0, 0.5), c + Vec2::new(3.5, 5.0), c + Vec2::new(0.0, 7.5), c + Vec2::new(-3.5, 5.0), c + Vec2::new(-6.0, 0.5), c + Vec2::new(-6.0, -5.0)];
    if on {
        p.add(Shape::convex_polygon(pts, col, Stroke::NONE));
    } else {
        p.add(Shape::closed_line(pts, Stroke::new(1.5, col)));
    }
}

pub fn mic(p: &egui::Painter, c: Pos2, col: Color32, muted: bool) {
    let s = Stroke::new(1.6, col);
    p.rect_stroke(Rect::from_center_size(c + Vec2::new(0.0, -2.5), Vec2::new(5.5, 10.0)), 2.75, s, egui::StrokeKind::Middle);
    use std::f32::consts::PI;
    arc(p, c + Vec2::new(0.0, -1.0), 6.0, 0.0, PI, s);
    p.line_segment([c + Vec2::new(0.0, 5.0), c + Vec2::new(0.0, 8.0)], s);
    if muted {
        p.line_segment([c + Vec2::new(-7.0, -7.0), c + Vec2::new(7.0, 7.0)], Stroke::new(1.8, col));
    }
}

pub fn contrast(p: &egui::Painter, c: Pos2, col: Color32) {
    use std::f32::consts::PI;
    p.circle_stroke(c, 7.0, Stroke::new(1.6, col));
    let pts: Vec<Pos2> = (0..=12)
        .map(|i| {
            let a = -PI / 2.0 + PI * i as f32 / 12.0;
            c + Vec2::new(a.cos(), a.sin()) * 7.0
        })
        .collect();
    p.add(Shape::convex_polygon(pts, col, Stroke::NONE));
}

/// A battery, 20 wide with its tip, centred on `c`.
pub fn battery(p: &egui::Painter, c: Pos2, pct: u32, charging: bool, col: Color32, accent: Color32) {
    let body = Rect::from_center_size(c - Vec2::new(1.0, 0.0), Vec2::new(17.0, 10.0));
    p.rect_stroke(body, 2.5, Stroke::new(1.5, col), egui::StrokeKind::Inside); // check-app: allow (part of a symbol, at its own scale)
    p.rect_filled(Rect::from_min_size(Pos2::new(body.right() + 1.0, c.y - 2.5), Vec2::new(2.0, 5.0)), 1.0, col);
    let inner = body.shrink(2.5);
    let w = inner.width() * (pct as f32 / 100.0).clamp(0.05, 1.0);
    p.rect_filled(Rect::from_min_size(inner.min, Vec2::new(w, inner.height())), 1.0, if charging { accent } else { col });
}

pub fn wifi(p: &egui::Painter, c: Pos2, col: Color32) {
    use std::f32::consts::PI;
    let base = c + Vec2::new(0.0, 5.0);
    for r in [5.0, 9.0] {
        arc(p, base, r, -PI * 0.78, -PI * 0.22, Stroke::new(1.7, col));
    }
    p.circle_filled(base + Vec2::new(0.0, -1.0), 1.7, col);
}

/// Wi-Fi with its strength (0–100): the arcs it doesn't reach are faint.
pub fn wifi_signal(p: &egui::Painter, c: Pos2, col: Color32, signal: u8) {
    use std::f32::consts::PI;
    let base = c + Vec2::new(0.0, 5.0);
    let faint = col.gamma_multiply(0.28);
    for (r, need) in [(5.0, 35), (9.0, 65)] {
        arc(p, base, r, -PI * 0.78, -PI * 0.22, Stroke::new(1.7, if signal >= need { col } else { faint }));
    }
    p.circle_filled(base + Vec2::new(0.0, -1.0), 1.7, col);
}

pub fn wired(p: &egui::Painter, c: Pos2, col: Color32) {
    let s = Stroke::new(1.6, col);
    p.rect_stroke(Rect::from_center_size(c + Vec2::new(0.0, 2.0), Vec2::new(14.0, 8.0)), 1.5, s, egui::StrokeKind::Inside);
    p.line_segment([c + Vec2::new(0.0, -2.0), c + Vec2::new(0.0, -7.0)], s);
    for dx in [-3.5, 0.0, 3.5] {
        p.line_segment([c + Vec2::new(dx, 1.0), c + Vec2::new(dx, 3.5)], Stroke::new(1.2, col));
    }
}

pub fn clock(p: &egui::Painter, c: Pos2, col: Color32) {
    let s = Stroke::new(1.6, col);
    p.circle_stroke(c, 7.0, s);
    p.line_segment([c, c + Vec2::new(0.0, -4.5)], s);
    p.line_segment([c, c + Vec2::new(3.5, 1.5)], s);
}

/// A chip: processor and memory.
pub fn chip(p: &egui::Painter, c: Pos2, col: Color32) {
    let s = Stroke::new(1.5, col);
    p.rect_stroke(Rect::from_center_size(c, Vec2::splat(10.0)), 2.0, s, egui::StrokeKind::Middle);
    p.rect_filled(Rect::from_center_size(c, Vec2::splat(4.0)), 1.0, col);
    for d in [-3.0, 0.0, 3.0] {
        for (a, b) in [(Vec2::new(d, -5.0), Vec2::new(d, -7.5)), (Vec2::new(d, 5.0), Vec2::new(d, 7.5)), (Vec2::new(-5.0, d), Vec2::new(-7.5, d)), (Vec2::new(5.0, d), Vec2::new(7.5, d))] {
            p.line_segment([c + a, c + b], Stroke::new(1.2, col));
        }
    }
}

/// Lines of text: a window's title.
pub fn title(p: &egui::Painter, c: Pos2, col: Color32) {
    let s = Stroke::new(1.6, col);
    p.rect_stroke(Rect::from_center_size(c, Vec2::new(16.0, 12.0)), 2.0, s, egui::StrokeKind::Middle);
    p.line_segment([c + Vec2::new(-8.0, -2.5), c + Vec2::new(8.0, -2.5)], s);
    p.line_segment([c + Vec2::new(-4.5, 2.0), c + Vec2::new(4.5, 2.0)], Stroke::new(1.3, col));
}

/// Three pills: workspaces.
pub fn pills(p: &egui::Painter, c: Pos2, col: Color32, accent: Color32) {
    p.rect_filled(Rect::from_center_size(c + Vec2::new(-5.0, 0.0), Vec2::new(8.0, 6.0)), 3.0, accent);
    p.circle_filled(c + Vec2::new(3.0, 0.0), 2.6, col);
    p.circle_filled(c + Vec2::new(8.5, 0.0), 2.6, col);
}

/// The system tray: an up chevron over a row of three small app squares.
pub fn tray(p: &egui::Painter, c: Pos2, col: Color32, accent: Color32) {
    let s = Stroke::new(1.6, col);
    p.line_segment([c + Vec2::new(-4.0, -3.0), c + Vec2::new(0.0, -7.0)], s);
    p.line_segment([c + Vec2::new(0.0, -7.0), c + Vec2::new(4.0, -3.0)], s);
    for (i, dx) in [-6.0f32, 0.0, 6.0].into_iter().enumerate() {
        p.rect_filled(Rect::from_center_size(c + Vec2::new(dx, 4.0), Vec2::splat(4.5)), 1.2, if i == 1 { accent } else { col });
    }
}

/// A dock: three app squares on a shelf.
pub fn dock(p: &egui::Painter, c: Pos2, col: Color32, accent: Color32) {
    for (i, dx) in [-6.0f32, 0.0, 6.0].into_iter().enumerate() {
        p.rect_filled(Rect::from_center_size(c + Vec2::new(dx, -1.5), Vec2::splat(4.5)), 1.2, if i == 0 { accent } else { col });
    }
    p.line_segment([c + Vec2::new(-9.0, 3.5), c + Vec2::new(9.0, 3.5)], Stroke::new(1.6, col));
}

/// A clipboard: a board with its clip at the top and lines of writing.
pub fn clipboard(p: &egui::Painter, c: Pos2, col: Color32) {
    let s = Stroke::new(1.5, col);
    p.rect_stroke(Rect::from_center_size(c + Vec2::new(0.0, 1.0), Vec2::new(12.0, 14.0)), 2.0, s, egui::StrokeKind::Middle);
    p.rect_filled(Rect::from_center_size(c + Vec2::new(0.0, -6.0), Vec2::new(6.0, 3.5)), 1.0, col);
    for dy in [0.0, 3.5] {
        p.line_segment([c + Vec2::new(-3.0, dy), c + Vec2::new(3.0, dy)], Stroke::new(1.3, col));
    }
}

/// A puzzle piece of sorts: a plugin.
pub fn plugin(p: &egui::Painter, c: Pos2, col: Color32) {
    let s = Stroke::new(1.5, col);
    p.rect_stroke(Rect::from_center_size(c + Vec2::new(-1.0, 1.0), Vec2::splat(11.0)), 2.0, s, egui::StrokeKind::Middle);
    p.circle_stroke(c + Vec2::new(4.5, -4.5), 2.5, s);
}

/// A panel item's symbol, by id.
pub fn item(p: &egui::Painter, id: &str, c: Pos2, col: Color32, accent: Color32, quick_icon: crate::config::QuickIcon) {
    match id {
        "launcher" => grid(p, c, col),
        "workspaces" => pills(p, c, col, accent),
        "window-title" => title(p, c, col),
        "app-menu" => rivet(p, c, col, accent),
        "clock" => clock(p, c, col),
        "media" => play(p, c, true, col),
        "system" => chip(p, c, col),
        "volume" => speaker(p, c + Vec2::new(1.5, 0.0), false, col),
        "brightness" => sun(p, c, col),
        "network" => wifi(p, c, col),
        "bluetooth" => bluetooth(p, c, col, true),
        "ai" => spark(p, c, col),
        "softcore" => columns(p, c, col),
        "weather" => crate::weather_ui::icon(p, c, 18.0, crate::weather::Sky::PartlyCloudy, true, col, accent),
        "battery" => battery(p, c, 70, false, col, accent),
        "notifications" => bell(p, c, col, false),
        "clipboard" => clipboard(p, c, col),
        "quick-settings" => quick(p, c, col, quick_icon),
        "power" => power(p, c, col),
        "tray" => tray(p, c, col, accent),
        "dock" => dock(p, c, col, accent),
        s if s.starts_with("spacer") => {
            // Room between two ends.
            let st = Stroke::new(1.5, col);
            for x in [-6.5, 6.5] {
                p.line_segment([c + Vec2::new(x, -5.0), c + Vec2::new(x, 5.0)], st);
            }
            p.line_segment([c + Vec2::new(-3.5, 0.0), c + Vec2::new(3.5, 0.0)], Stroke::new(1.5, col.gamma_multiply(0.55)));
        }
        _ => plugin(p, c, col),
    }
}

/// A package: a box seen from above a corner, `r` from its middle to a point.
pub fn package(p: &egui::Painter, c: Pos2, r: f32, col: Color32) {
    let s = Stroke::new((r * 0.22).clamp(1.0, 1.5), col);
    let (w, h) = (r * 0.87, r * 0.5);
    let top = c + Vec2::new(0.0, -r);
    let (ur, lr, bot) = (c + Vec2::new(w, -h), c + Vec2::new(w, h), c + Vec2::new(0.0, r));
    let (ll, ul) = (c + Vec2::new(-w, h), c + Vec2::new(-w, -h));
    p.add(Shape::closed_line(vec![top, ur, lr, bot, ll, ul], s));
    // The edges that meet at the near corner.
    p.line_segment([ul, c], s);
    p.line_segment([ur, c], s);
    p.line_segment([c, bot], s);
}
