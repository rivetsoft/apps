//! Pixel: an exploration of a fourth style (docs/styles-explore.md). Modern's layout with 8-bit
//! corners (stepped in whole "pixels" of a chosen size), hard dithered shadows, crisp edges with
//! no smoothing, and headings in a pixel font: Pixelify Sans (SIL Open Font License 1.1, its
//! license in fonts/PixelifySans-OFL.txt), bundled so every app has it.
//!
//! The look file's line: `pixel=size=2;dither=on;font=on`. `RIVET_PIXEL` overrides it for checks.

use std::sync::Mutex;
use std::time::SystemTime;

use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};

use crate::palette::mix;

/// The pixel font, bundled.
pub const FONT: &[u8] = include_bytes!("../fonts/PixelifySans.ttf");
/// Its family's name.
pub const FAMILY: &str = "rivet-pixel";

/// The font's family, for headings drawn in Pixel.
pub fn family() -> egui::FontFamily {
    egui::FontFamily::Name(FAMILY.into())
}

/// Put the pixel font's family in a set of fonts (every Rivet app's fonts carry it, so a heading
/// in it never names a family that isn't there).
pub fn add_family(defs: &mut egui::FontDefinitions) {
    defs.font_data.entry(FAMILY.into()).or_insert_with(|| std::sync::Arc::new(egui::FontData::from_static(FONT)));
    let mut list = vec![FAMILY.to_string()];
    list.extend(defs.families.get(&egui::FontFamily::Proportional).cloned().unwrap_or_default());
    list.dedup();
    defs.families.insert(family(), list);
}

/// Pixel's adjustments.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Pixel {
    /// How big one of the style's pixels is, in points: 2 to 4.
    pub size: u8,
    /// Shadows as a checkerboard of pixels, as old consoles drew them, instead of solid.
    pub dither: bool,
    /// Headings in the pixel font.
    pub font: bool,
}

pub const DEFAULT: Pixel = Pixel { size: 2, dither: true, font: true };

impl Default for Pixel {
    fn default() -> Pixel {
        DEFAULT
    }
}

impl Pixel {
    pub fn parse(text: &str) -> Pixel {
        let mut p = DEFAULT;
        for (k, v) in crate::style::pairs(text) {
            match k {
                "size" => p.size = v.parse::<u8>().map(|n| n.clamp(2, 4)).unwrap_or(p.size),
                "dither" => p.dither = crate::style::on_off(v, p.dither),
                "font" => p.font = crate::style::on_off(v, p.font),
                _ => {}
            }
        }
        p
    }

    pub fn line(&self) -> String {
        let b = |x: bool| if x { "on" } else { "off" };
        format!("size={};dither={};font={}", self.size, b(self.dither), b(self.font))
    }

    /// One pixel, in points.
    pub fn unit(&self) -> f32 {
        self.size as f32
    }
}

static FILE: Mutex<Option<(Option<SystemTime>, Pixel)>> = Mutex::new(None);

/// The desktop's adjustments: `RIVET_PIXEL` when set, else the look file's.
pub fn desktop() -> Pixel {
    if let Ok(v) = std::env::var("RIVET_PIXEL") {
        return Pixel::parse(&v);
    }
    crate::style::cached_line(&FILE, "pixel", Pixel::parse)
}

pub fn set_desktop(p: Pixel) -> std::io::Result<()> {
    *FILE.lock().unwrap_or_else(|e| e.into_inner()) = Some((None, p));
    crate::style::save(|old| crate::style::with_line(old, "pixel", &p.line()))
}

/// The adjustments the window was last themed with, when it is drawn in Pixel.
pub fn of(ctx: &egui::Context) -> Option<Pixel> {
    (crate::style::of(ctx) == crate::style::Style::Pixel).then(|| ctx.data(|d| d.get_temp::<Pixel>(egui::Id::unique("rivet-pixel-look"))).unwrap_or_default())
}

pub(crate) fn remember(ctx: &egui::Context, p: Pixel) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("rivet-pixel-look"), p));
    // Edges are hard: no smoothing at the edge of a shape, so a stepped corner stays stepped.
    ctx.tessellation_options_mut(|o| o.feathering = false);
    if p.font {
        ctx.add_font(egui::epaint::text::FontInsert::new(FAMILY, egui::FontData::from_static(FONT), vec![egui::epaint::text::InsertFontFamily { family: family(), priority: egui::epaint::text::FontPriority::Highest }]));
    }
}

/// The shadow's ink.
pub fn ink(dark: bool) -> Color32 {
    if dark { Color32::from_black_alpha(220) } else { crate::ink::INK.gamma_multiply(0.75) }
}

/// Pixel over Modern's visuals: square shapes (the corners are stepped where Rivet draws its own
/// surfaces), edges a pixel thick, hard shadows a step down and right, headings in the pixel font.
pub(crate) fn apply(v: &mut egui::Visuals, p: &Pixel, dark: bool) {
    let u = p.unit();
    let fg = v.text_color();
    let bg = v.panel_fill;
    let frame = mix(bg, fg, if dark { 0.5 } else { 0.6 });
    let control = mix(bg, fg, if dark { 0.42 } else { 0.5 });
    v.window_stroke = Stroke::new(u, frame);
    v.window_corner_radius = egui::CornerRadius::ZERO;
    v.menu_corner_radius = egui::CornerRadius::ZERO;
    v.window_shadow = egui::Shadow { offset: [(2.0 * u) as i8, (2.0 * u) as i8], blur: 0, spread: 0, color: ink(dark) };
    v.popup_shadow = egui::Shadow { offset: [u as i8, u as i8], blur: 0, spread: 0, color: ink(dark) };
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, mix(bg, fg, 0.22));
    for (w, c) in [(&mut v.widgets.inactive, control), (&mut v.widgets.hovered, fg), (&mut v.widgets.active, fg), (&mut v.widgets.open, control)] {
        w.bg_stroke = Stroke::new(u.min(2.0), c);
        w.corner_radius = egui::CornerRadius::ZERO;
        w.expansion = 0.0;
    }
    v.widgets.noninteractive.corner_radius = egui::CornerRadius::ZERO;
}

/// The heading font: the pixel font at a size on its grid.
pub fn heading_size(size: f32) -> f32 {
    (size / 4.0).round().max(3.0) * 4.0
}

/// The bands that make `r` with corners stepped twice by `u` (an 8-bit rounded corner), none
/// overlapping, top to bottom.
pub fn bands(r: Rect, u: f32) -> Vec<Rect> {
    let (x0, x1, y0, y1) = (r.left(), r.right(), r.top(), r.bottom());
    if r.width() < 6.0 * u || r.height() < 6.0 * u {
        return vec![r];
    }
    vec![
        Rect::from_min_max(Pos2::new(x0 + 2.0 * u, y0), Pos2::new(x1 - 2.0 * u, y0 + u)),
        Rect::from_min_max(Pos2::new(x0 + u, y0 + u), Pos2::new(x1 - u, y0 + 2.0 * u)),
        Rect::from_min_max(Pos2::new(x0, y0 + 2.0 * u), Pos2::new(x1, y1 - 2.0 * u)),
        Rect::from_min_max(Pos2::new(x0 + u, y1 - 2.0 * u), Pos2::new(x1 - u, y1 - u)),
        Rect::from_min_max(Pos2::new(x0 + 2.0 * u, y1 - u), Pos2::new(x1 - 2.0 * u, y1)),
    ]
}

/// The outline of `bands`, as a closed path.
pub fn outline(r: Rect, u: f32) -> Vec<Pos2> {
    let (x0, x1, y0, y1) = (r.left(), r.right(), r.top(), r.bottom());
    if r.width() < 6.0 * u || r.height() < 6.0 * u {
        return vec![r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()];
    }
    let p = Pos2::new;
    vec![
        p(x0 + 2.0 * u, y0),
        p(x1 - 2.0 * u, y0),
        p(x1 - 2.0 * u, y0 + u),
        p(x1 - u, y0 + u),
        p(x1 - u, y0 + 2.0 * u),
        p(x1, y0 + 2.0 * u),
        p(x1, y1 - 2.0 * u),
        p(x1 - u, y1 - 2.0 * u),
        p(x1 - u, y1 - u),
        p(x1 - 2.0 * u, y1 - u),
        p(x1 - 2.0 * u, y1),
        p(x0 + 2.0 * u, y1),
        p(x0 + 2.0 * u, y1 - u),
        p(x0 + u, y1 - u),
        p(x0 + u, y1 - 2.0 * u),
        p(x0, y1 - 2.0 * u),
        p(x0, y0 + 2.0 * u),
        p(x0 + u, y0 + 2.0 * u),
        p(x0 + u, y0 + u),
        p(x0 + 2.0 * u, y0 + u),
    ]
}

fn mesh_of(rects: impl IntoIterator<Item = Rect>, color: Color32) -> egui::Shape {
    let mut mesh = egui::Mesh::default();
    for r in rects {
        mesh.add_colored_rect(r, color);
    }
    egui::Shape::mesh(mesh)
}

/// A surface in Pixel: its shadow (dithered, or solid), its fill with stepped corners, and its
/// edge a pixel thick on the same steps.
pub fn paint_surface(p: &egui::Painter, r: Rect, fill: Color32, edge: Option<Stroke>, px: &Pixel, dark: bool, shadow: bool) {
    let u = px.unit();
    if shadow {
        paint_shadow(p, r, u, ink(dark), px.dither);
    }
    p.add(mesh_of(bands(r, u), fill));
    if let Some(s) = edge {
        let w = s.width.max(u.min(2.0));
        let inner = r.shrink(w / 2.0);
        p.add(egui::Shape::closed_line(outline(inner, u), Stroke::new(w, s.color)));
    }
}

/// A shadow two pixels down and right of `r`, only where it shows past it: a checkerboard of pixels
/// with `dither`, else solid.
pub fn paint_shadow(p: &egui::Painter, r: Rect, u: f32, color: Color32, dither: bool) {
    let o = 2.0 * u;
    let s = r.translate(Vec2::splat(o));
    if !dither {
        let right = Rect::from_min_max(Pos2::new(r.right(), s.top() + 2.0 * u), Pos2::new(s.right(), s.bottom() - 2.0 * u));
        let below = Rect::from_min_max(Pos2::new(s.left() + 2.0 * u, r.bottom()), Pos2::new(s.right() - 2.0 * u, s.bottom()));
        p.add(mesh_of([right, below], color));
        return;
    }
    let mut cells = Vec::new();
    let cols = (s.width() / u).ceil() as i32;
    let rows = (s.height() / u).ceil() as i32;
    for j in 0..rows {
        for i in 0..cols {
            let c = Rect::from_min_size(Pos2::new(s.left() + i as f32 * u, s.top() + j as f32 * u), Vec2::splat(u));
            // Outside the surface, inside the shadow's own stepped shape, on the checkerboard.
            let inside_surface = c.left() < r.right() && c.top() < r.bottom();
            let corner = (i < 2 && j >= rows - 2) || (i >= cols - 2 && j < 2) || (i >= cols - 2 && j >= rows - 2) || (i >= cols - 1 && j >= rows - 3) || (i >= cols - 3 && j >= rows - 1);
            if !inside_surface && !corner && (i + j) % 2 == 0 {
                cells.push(c);
            }
        }
    }
    p.add(mesh_of(cells, color));
}

/// Pixel's adjustments, under Style on every Appearance page. True when one changed.
pub fn adjustments(ui: &mut egui::Ui, save: bool) -> bool {
    let mut p = desktop();
    let was = p;
    crate::prefs::grid(ui, "rivet-pixel", |ui| {
        ui.label("Pixel size");
        crate::widgets::segmented(ui, &mut p.size, &[(2, "Small"), (3, "Medium"), (4, "Large")]);
        ui.end_row();
    });
    ui.add_space(8.0);
    crate::widgets::switch_row(ui, &mut p.dither, true, "Dithered shadows", "");
    ui.add_space(6.0);
    crate::widgets::switch_row(ui, &mut p.font, true, "Pixel font for headings", "");
    if p == was {
        return false;
    }
    if save {
        let _ = set_desktop(p);
    }
    *FILE.lock().unwrap_or_else(|e| e.into_inner()) = Some((None, p));
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_its_line_and_keeps_sizes_in_range() {
        assert_eq!(Pixel::parse(""), DEFAULT);
        assert_eq!(Pixel::parse("size=9;dither=off"), Pixel { size: 4, dither: false, font: true });
        assert_eq!(Pixel::parse(&DEFAULT.line()), DEFAULT);
    }

    #[test]
    fn the_bands_cover_the_stepped_shape_once() {
        let r = Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 60.0));
        let area: f32 = bands(r, 2.0).iter().map(|b| b.area()).sum();
        // Each corner leaves out three pixels of 2x2 points.
        assert_eq!(area, 100.0 * 60.0 - 4.0 * 3.0 * 4.0);
    }
}
