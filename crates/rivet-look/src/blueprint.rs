//! Blueprint: an exploration of a fourth style (docs/styles-explore.md). A technical drawing:
//! navy and cyan (or blue ink on white paper in light), a fine grid on surfaces, hairline edges
//! with registration marks at the corners of floating surfaces, labels in the monospace font,
//! and a dimension line here and there (the launcher's width, a card's).
//!
//! The look file's line: `blueprint=grid=on;dims=on`. `RIVET_BLUEPRINT` overrides it for checks.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::SystemTime;

use eframe::egui::{self, Color32, FontId, Pos2, Rect, Stroke, Vec2};

use crate::palette::mix;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Blueprint {
    /// The fine grid on surfaces.
    pub grid: bool,
    /// Dimension lines, used sparingly.
    pub dims: bool,
}

pub const DEFAULT: Blueprint = Blueprint { grid: true, dims: true };

impl Default for Blueprint {
    fn default() -> Blueprint {
        DEFAULT
    }
}

impl Blueprint {
    pub fn parse(text: &str) -> Blueprint {
        let mut b = DEFAULT;
        for (k, v) in crate::style::pairs(text) {
            match k {
                "grid" => b.grid = crate::style::on_off(v, b.grid),
                "dims" => b.dims = crate::style::on_off(v, b.dims),
                _ => {}
            }
        }
        b
    }

    pub fn line(&self) -> String {
        let b = |x: bool| if x { "on" } else { "off" };
        format!("grid={};dims={}", b(self.grid), b(self.dims))
    }
}

static FILE: Mutex<Option<(Option<SystemTime>, Blueprint)>> = Mutex::new(None);

pub fn desktop() -> Blueprint {
    if let Ok(v) = std::env::var("RIVET_BLUEPRINT") {
        return Blueprint::parse(&v);
    }
    crate::style::cached_line(&FILE, "blueprint", Blueprint::parse)
}

pub fn set_desktop(b: Blueprint) -> std::io::Result<()> {
    *FILE.lock().unwrap_or_else(|e| e.into_inner()) = Some((None, b));
    crate::style::save(|old| crate::style::with_line(old, "blueprint", &b.line()))
}

pub fn of(ctx: &egui::Context) -> Option<Blueprint> {
    (crate::style::of(ctx) == crate::style::Style::Blueprint).then(|| ctx.data(|d| d.get_temp::<Blueprint>(egui::Id::unique("rivet-blueprint-look"))).unwrap_or_default())
}

pub(crate) fn remember(ctx: &egui::Context, b: Blueprint) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("rivet-blueprint-look"), b));
}

/// Whether this program paints the drawing sheet (navy and its grid) behind its panels, so they
/// may let the grid show through (`rivet_kit` does for every app window).
static SHEET: AtomicBool = AtomicBool::new(false);

pub fn set_sheet(on: bool) {
    SHEET.store(on, Ordering::Relaxed);
}

/// Blueprint's inks: paper (content), chrome, pop-ups, rows, text, secondary text, the drawing's
/// line, the grid's line, and the accent.
#[derive(Clone, Copy, Debug)]
pub struct Inks {
    pub paper: Color32,
    pub chrome: Color32,
    pub window: Color32,
    pub faint: Color32,
    pub text: Color32,
    pub weak: Color32,
    pub line: Color32,
    pub grid: Color32,
    pub accent: Color32,
}

pub fn inks(dark: bool) -> Inks {
    let c = |n: u32| Color32::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8);
    if dark {
        Inks { paper: c(0x0b2140), chrome: c(0x0f2a4f), window: c(0x13335e), faint: c(0x0d2547), text: c(0xe4f3ff), weak: c(0xa8cdea), line: c(0x5fd4ec), grid: c(0x5fd4ec).gamma_multiply(0.10), accent: c(0x4fd1e8) }
    } else {
        Inks { paper: c(0xf7fafd), chrome: c(0xe9f0f8), window: c(0xffffff), faint: c(0xf0f5fb), text: c(0x0b2545), weak: c(0x34557a), line: c(0x1f5fa8), grid: c(0x1f5fa8).gamma_multiply(0.09), accent: c(0x1565c0) }
    }
}

/// The grid's spacing, in points, and every how many lines one is stronger.
pub const STEP: f32 = 12.0;
pub const MAJOR: i32 = 5;

/// Blueprint over Modern's visuals: its own inks (the desktop's palette and accent are left out),
/// hairline edges in the drawing's line, no shadows, small corners.
pub(crate) fn apply(v: &mut egui::Visuals, b: &Blueprint, dark: bool) {
    let k = inks(dark);
    // Where the program paints the sheet behind its panels, they let the grid show through.
    let see = |c: Color32| if b.grid && SHEET.load(Ordering::Relaxed) { crate::glass::with_alpha(c, 0.9) } else { c };
    v.extreme_bg_color = see(k.paper);
    v.panel_fill = see(k.chrome);
    v.window_fill = k.window;
    v.faint_bg_color = k.faint;
    v.text_edit_bg_color = Some(mix(k.paper, k.line, 0.05));
    v.weak_text_color = Some(k.weak);
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.fg_stroke.color = k.text;
        w.expansion = 0.0;
    }
    v.widgets.noninteractive.bg_fill = k.chrome;
    v.widgets.noninteractive.weak_bg_fill = k.chrome;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, mix(k.chrome, k.line, 0.35));
    for (w, t) in [(&mut v.widgets.inactive, 0.08), (&mut v.widgets.hovered, 0.18), (&mut v.widgets.active, 0.3), (&mut v.widgets.open, 0.14)] {
        w.weak_bg_fill = mix(k.chrome, k.line, t);
        w.bg_fill = mix(k.window, k.line, t + 0.15);
        w.bg_stroke = Stroke::new(1.0, mix(k.chrome, k.line, (0.55 + t + if dark { 0.0 } else { 0.2 }).min(1.0)));
    }
    v.window_stroke = Stroke::new(1.0, mix(k.window, k.line, 0.8));
    v.window_shadow = egui::Shadow::NONE;
    v.popup_shadow = egui::Shadow { offset: [0, 0], blur: 0, spread: 0, color: Color32::TRANSPARENT };
    v.selection.bg_fill = k.accent;
    v.selection.stroke = Stroke::new(1.0, crate::theme::on(k.accent));
    v.hyperlink_color = if dark { k.line } else { k.accent };
}

/// The grid over `r`, clipped to it: fine lines every `STEP` points from `origin`, every
/// `MAJOR`th a little stronger.
pub fn paint_grid(p: &egui::Painter, r: Rect, origin: Pos2, dark: bool) {
    let k = inks(dark);
    let p = p.with_clip_rect(r.intersect(p.clip_rect()));
    let major = k.grid.gamma_multiply(1.9);
    let mut mesh = egui::Mesh::default();
    let first = |o: f32, lo: f32| ((lo - o) / STEP).floor() as i32;
    let (ix, iy) = (first(origin.x, r.left()), first(origin.y, r.top()));
    let mut i = ix;
    loop {
        let x = origin.x + i as f32 * STEP;
        if x > r.right() {
            break;
        }
        let c = if i.rem_euclid(MAJOR) == 0 { major } else { k.grid };
        mesh.add_colored_rect(Rect::from_min_max(Pos2::new(x.round(), r.top()), Pos2::new(x.round() + 1.0, r.bottom())), c);
        i += 1;
    }
    let mut j = iy;
    loop {
        let y = origin.y + j as f32 * STEP;
        if y > r.bottom() {
            break;
        }
        let c = if j.rem_euclid(MAJOR) == 0 { major } else { k.grid };
        mesh.add_colored_rect(Rect::from_min_max(Pos2::new(r.left(), y.round()), Pos2::new(r.right(), y.round() + 1.0)), c);
        j += 1;
    }
    p.add(egui::Shape::mesh(mesh));
}

/// The drawing sheet behind a whole window: its paper, and the grid on it.
pub fn paint_sheet(ctx: &egui::Context) {
    let Some(b) = of(ctx).filter(|_| SHEET.load(Ordering::Relaxed)) else { return };
    let dark = ctx.global_style().visuals.dark_mode;
    let r = ctx.content_rect();
    let p = ctx.layer_painter(egui::LayerId::background());
    p.rect_filled(r, 0.0, inks(dark).paper);
    if b.grid {
        paint_grid(&p, r, Pos2::ZERO, dark);
    }
}

/// Registration marks at a floating surface's corners: short crossing lines just past them.
pub fn paint_marks(p: &egui::Painter, r: Rect, color: Color32) {
    let s = Stroke::new(1.0, color);
    let (a, b) = (4.0, 9.0);
    for (c, dx, dy) in [(r.left_top(), -1.0, -1.0), (r.right_top(), 1.0, -1.0), (r.left_bottom(), -1.0, 1.0), (r.right_bottom(), 1.0, 1.0)] {
        p.line_segment([c + Vec2::new(dx * a, 0.0), c + Vec2::new(dx * b, 0.0)], s);
        p.line_segment([c + Vec2::new(0.0, dy * a), c + Vec2::new(0.0, dy * b)], s);
    }
}

/// A dimension line along `from` to `to` (horizontal), with end ticks, arrowheads and the
/// measure written in its middle on a gap in the line.
pub fn paint_dimension(p: &egui::Painter, from: Pos2, to: Pos2, text: &str, color: Color32, bg: Color32) {
    let s = Stroke::new(1.0, color);
    let y = from.y;
    for x in [from.x, to.x] {
        p.line_segment([Pos2::new(x, y - 5.0), Pos2::new(x, y + 5.0)], s);
    }
    let g = p.layout_no_wrap(text.to_string(), FontId::monospace(10.0), color);
    let mid = (from.x + to.x) / 2.0;
    let gap = g.size().x / 2.0 + 6.0;
    p.line_segment([Pos2::new(from.x, y), Pos2::new(mid - gap, y)], s);
    p.line_segment([Pos2::new(mid + gap, y), Pos2::new(to.x, y)], s);
    for (x, d) in [(from.x, 1.0), (to.x, -1.0)] {
        p.add(egui::Shape::convex_polygon(vec![Pos2::new(x, y), Pos2::new(x + d * 6.0, y - 2.5), Pos2::new(x + d * 6.0, y + 2.5)], color, Stroke::NONE));
    }
    let tr = Rect::from_center_size(Pos2::new(mid, y), g.size() + Vec2::new(4.0, 0.0));
    p.rect_filled(tr, 0.0, bg);
    p.galley(tr.center() - g.size() / 2.0, g, color);
}

/// Blueprint's adjustments, under Style on every Appearance page. True when one changed.
pub fn adjustments(ui: &mut egui::Ui, save: bool) -> bool {
    let mut b = desktop();
    let was = b;
    crate::widgets::switch_row(ui, &mut b.grid, true, "Grid", "Fine lines on surfaces, like drafting paper.");
    ui.add_space(6.0);
    crate::widgets::switch_row(ui, &mut b.dims, true, "Dimension lines", "Measurements on a few surfaces, like the launcher.");
    if b == was {
        return false;
    }
    if save {
        let _ = set_desktop(b);
    }
    *FILE.lock().unwrap_or_else(|e| e.into_inner()) = Some((None, b));
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::contrast;

    #[test]
    fn reads_its_line() {
        assert_eq!(Blueprint::parse(""), DEFAULT);
        assert_eq!(Blueprint::parse("grid=off"), Blueprint { grid: false, dims: true });
    }

    #[test]
    fn text_reads_on_every_surface_with_the_grid_under_it() {
        for dark in [true, false] {
            let k = inks(dark);
            for s in [k.paper, k.chrome, k.window, k.faint] {
                // The grid's strongest line over the surface: the worst place text can sit.
                let worst = crate::glass::over(k.line, 0.19, s);
                assert!(contrast(k.text, worst) >= 7.0, "dark={dark} text on {s:?}: {}", contrast(k.text, worst));
                assert!(contrast(k.weak, worst) >= 4.5, "dark={dark} secondary on {s:?}: {}", contrast(k.weak, worst));
            }
        }
    }
}
