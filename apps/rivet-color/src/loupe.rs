//! The loupe in the desktop's style. Retro's is `overlay::loupe`: hard edges, a solid shadow and
//! pixel letters. Modern's is a rounded square with a soft shadow; Glass's is a round lens in a
//! frosted rim with a lit edge; Aged Beige's is a square, raised in two-tone bevels with the
//! pixels sunk into it and the code on a band that fades from deep blue to teal, with no shadow.
//! All three write the code in the desktop's font. The picker has no
//! window of its own to theme, so the colors, font and style are read from `rivet-look` through
//! an egui context that never shows.
//!
//! Everything here runs as the pointer moves, so what doesn't move is worked out once: the
//! font for each screen scale, and for each scale and zoom the loupe's shape (`Mask`), what each
//! pixel round it takes from the screen, the frost, the enlarged pixels and its own paint. A move
//! then only blends those, and fills the window with the enlarged pixels.

use eframe::egui::{self, Color32};
use rivet_look::glass::{self, Glass};
use rivet_look::live::{Appearance, LiveLook};
use rivet_look::style::{self, Style};

use crate::color::Rgb;
use crate::overlay::{self, Picture, R};

/// The letters a color's code is written with.
const LETTERS: &str = "#0123456789abcdef";
/// The code's size, in logical pixels.
const TEXT: f32 = 15.0;
/// Around the middle pixel, and past the edge of the screen.
const DARK: [u8; 3] = [0x14, 0x14, 0x14];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Retro,
    Modern,
    Glass(Glass),
    Beige,
}

/// A style this picker has no drawing for is drawn as Retro.
fn kind(style: Style, glass: Glass) -> Kind {
    match style {
        Style::Modern => Kind::Modern,
        Style::Glass => Kind::Glass(glass),
        Style::Beige => Kind::Beige,
        _ => Kind::Retro,
    }
}

/// One letter's coverage, a byte a pixel, `w` pixels across; the next letter starts `advance`
/// pixels on.
struct Letter {
    w: i32,
    advance: f32,
    px: Vec<u8>,
}

struct Font {
    scale: f64,
    h: i32,
    letters: Vec<Letter>,
}

/// How the loupe is drawn on this desktop, now.
pub struct Skin {
    look: Appearance,
    kind: Kind,
    surface: Color32,
    text: Color32,
    line: Color32,
    dark: bool,
    /// Aged Beige's colors, for its loupe.
    beige: rivet_look::beige::Colors,
    fonts: Vec<Font>,
    /// The shapes worked out last, newest at the end.
    masks: Vec<Mask>,
}

/// Run one unseen egui pass, keeping the textures it hands out.
fn pass(ctx: &egui::Context, scale: f64, textures: &mut rivet_kit::soft::Textures, f: impl FnMut(&mut egui::Ui)) -> egui::FullOutput {
    let mut raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 60.0))), max_texture_side: Some(4096), ..Default::default() };
    if let Some(v) = raw.viewports.get_mut(&egui::ViewportId::ROOT) {
        v.native_pixels_per_point = Some(scale as f32);
    }
    let mut out = ctx.run_ui(raw, f);
    let mut delta = std::mem::take(&mut out.textures_delta);
    textures.update(&delta);
    delta.clear();
    out
}

/// An egui context themed as the app's windows are.
fn themed(look: &Appearance, scale: f64, textures: &mut rivet_kit::soft::Textures) -> egui::Context {
    let ctx = egui::Context::default();
    let mut live = LiveLook::new();
    live.set_style(look.style);
    let choice = look.choice();
    pass(&ctx, scale, textures, |ui| live.frame(ui.ctx(), &choice, false));
    ctx
}

impl Skin {
    pub fn read(look: Appearance) -> Skin {
        let ctx = themed(&look, 1.0, &mut Default::default());
        let v = ctx.global_style().visuals.clone();
        Skin { look, kind: kind(style::of(&ctx), glass::of(&ctx).unwrap_or_default()), surface: v.window_fill.to_opaque(), text: v.text_color().to_opaque(), line: v.window_stroke.color, dark: v.dark_mode, beige: rivet_look::beige::of(&v), fonts: Vec::new(), masks: Vec::new() }
    }

    /// The loupe for the pixel at (`x`, `y`), beside it. Returns all it covers.
    pub(crate) fn draw(&mut self, canvas: &mut [u8], pic: &Picture, x: i32, y: i32, scale: f64, cells: i32) -> R {
        if self.kind == Kind::Retro {
            return overlay::loupe(canvas, pic, x, y, scale, cells);
        }
        let f = match self.fonts.iter().position(|f| f.scale == scale) {
            Some(i) => i,
            None => {
                self.fonts.push(font(&self.look, scale));
                self.fonts.len() - 1
            }
        };
        let m = match self.masks.iter().position(|m| m.scale == scale && m.cells == cells) {
            Some(i) => i,
            None => {
                let m = Mask::new(self, &self.fonts[f], scale, cells);
                // Two kept: a screen's zoom and the one before, or two screens of different scales.
                if self.masks.len() >= 2 {
                    self.masks.remove(0);
                }
                self.masks.push(m);
                self.masks.len() - 1
            }
        };
        let ink = if self.kind == Kind::Beige { of(self.beige.title_text) } else { of(self.text) };
        paint(&self.masks[m], &self.fonts[f], ink, canvas, pic, x, y)
    }
}

/// The code's letters in the desktop's font, at a screen's scale.
fn font(look: &Appearance, scale: f64) -> Font {
    let mut textures = rivet_kit::soft::Textures::default();
    let ctx = themed(look, scale, &mut textures);
    let id = egui::FontId::proportional(TEXT); // check-app: allow (the loupe is one size, whatever the text size)
    let mut sizes = Vec::new();
    // A cell for each letter, wide enough for any of them and a whole number of pixels across,
    // so each letter starts on a pixel at any scale.
    let cell_px = (TEXT * 1.5 * scale as f32).ceil();
    let cell = egui::vec2(cell_px / scale as f32, TEXT * 2.0);
    let out = pass(&ctx, scale, &mut textures, |ui| {
        sizes.clear();
        for (i, c) in LETTERS.chars().enumerate() {
            let galley = ui.painter().layout_no_wrap(c.to_string(), id.clone(), Color32::WHITE);
            sizes.push(galley.size());
            ui.painter().galley(egui::pos2(i as f32 * cell.x, 0.0), galley, Color32::WHITE);
        }
    });
    let width = cell_px as usize * LETTERS.len();
    let height = (cell.y * scale as f32).ceil() as usize;
    let prims = ctx.tessellate(out.shapes, out.pixels_per_point);
    let image = rivet_kit::soft::render_scaled(&prims, &textures, [width, height], [0.0, 0.0, 0.0, 1.0], scale as f32);
    let h = (sizes.iter().map(|s| s.y).fold(0.0, f32::max) * scale as f32).ceil().min(height as f32) as i32;
    let letters = sizes
        .iter()
        .enumerate()
        .map(|(i, size)| {
            let (left, w) = (i * cell_px as usize, cell_px as usize);
            let px = (0..h as usize).flat_map(|y| (0..w).map(move |x| (x, y))).map(|(x, y)| image.pixels[y * width + left + x].r()).collect();
            Letter { w: w as i32, advance: size.x * scale as f32, px }
        })
        .collect();
    Font { scale, h, letters }
}

/// A rounded rectangle, by its middle and half sizes; a circle when the corners take it all.
#[derive(Clone, Copy)]
struct Shape {
    cx: f32,
    cy: f32,
    hw: f32,
    hh: f32,
    r: f32,
}

impl Shape {
    fn of(r: R, radius: i32) -> Shape {
        let (hw, hh) = (r.w as f32 / 2.0, r.h as f32 / 2.0);
        Shape { cx: r.x as f32 + hw, cy: r.y as f32 + hh, hw, hh, r: (radius as f32).min(hw).min(hh) }
    }

    /// How far outside the edge a point is (negative inside).
    fn distance(&self, x: f32, y: f32) -> f32 {
        let qx = (x - self.cx).abs() - (self.hw - self.r);
        let qy = (y - self.cy).abs() - (self.hh - self.r);
        let (ox, oy) = (qx.max(0.0), qy.max(0.0));
        // Only a corner needs the root, and this runs for every pixel as the pointer moves.
        let out = if ox > 0.0 && oy > 0.0 { (ox * ox + oy * oy).sqrt() } else { ox + oy };
        out + qx.max(qy).min(0.0) - self.r
    }

    /// How much of the pixel at (`x`, `y`) it covers.
    fn cover(&self, x: f32, y: f32) -> f32 {
        (0.5 - self.distance(x, y)).clamp(0.0, 1.0)
    }
}

type Mix = [f32; 3];

fn mix(a: Mix, b: Mix, t: f32) -> Mix {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn of(c: Color32) -> Mix {
    [c.r() as f32, c.g() as f32, c.b() as f32]
}

fn read(px: &[u8], w: i32, x: i32, y: i32) -> Mix {
    let i = ((y * w + x) * 4) as usize;
    [px[i + 2] as f32, px[i + 1] as f32, px[i] as f32]
}

fn add(a: Mix, b: Mix) -> Mix {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn times(a: Mix, t: f32) -> Mix {
    [a[0] * t, a[1] * t, a[2] * t]
}

fn write(px: &mut [u8], w: i32, x: i32, y: i32, c: Mix) {
    let i = ((y * w + x) * 4) as usize;
    px[i..i + 4].copy_from_slice(&[(c[2] + 0.5) as u8, (c[1] + 0.5) as u8, (c[0] + 0.5) as u8, 0xff]);
}

/// The screen under a rectangle, out of focus: averaged into blocks, then blurred.
struct Frost {
    at: R,
    block: i32,
    w: i32,
    h: i32,
    px: Vec<Mix>,
}

impl Frost {
    fn new(pic: &Picture, at: R, block: i32) -> Frost {
        let (w, h) = ((at.w + block - 1) / block, (at.h + block - 1) / block);
        // Every other pixel of each block, each way, is enough under the blur that follows.
        let step = (block / 2).max(1);
        let taken = ((block + step - 1) / step).pow(2) as f32;
        let mut sums = vec![[0u32; 3]; (w * h) as usize];
        for by in 0..h {
            for y in (0..block).step_by(step as usize) {
                let sy = (at.y + by * block + y).clamp(0, pic.h - 1);
                let row = &pic.px[(sy * pic.w * 4) as usize..((sy + 1) * pic.w * 4) as usize];
                for bx in 0..w {
                    let s = &mut sums[(by * w + bx) as usize];
                    for x in (0..block).step_by(step as usize) {
                        let i = ((at.x + bx * block + x).clamp(0, pic.w - 1) * 4) as usize;
                        s[0] += row[i + 2] as u32;
                        s[1] += row[i + 1] as u32;
                        s[2] += row[i] as u32;
                    }
                }
            }
        }
        let mut px: Vec<Mix> = sums.iter().map(|s| s.map(|v| v as f32 / taken)).collect();
        // Across, then down, twice over.
        for pass in 0..4 {
            let from = px.clone();
            for y in 0..h {
                for x in 0..w {
                    let mut sum = [0.0; 3];
                    for d in -2..=2 {
                        let (sx, sy) = if pass % 2 == 0 { ((x + d).clamp(0, w - 1), y) } else { (x, (y + d).clamp(0, h - 1)) };
                        let c = from[(sy * w + sx) as usize];
                        (0..3).for_each(|k| sum[k] += c[k]);
                    }
                    px[(y * w + x) as usize] = sum.map(|s| s / 5.0);
                }
            }
        }
        Frost { at, block, w, h, px }
    }

    /// Smoothly between the blocks.
    fn at(&self, x: i32, y: i32) -> Mix {
        let along = |v: i32, len: i32| {
            let f = (((v as f32 + 0.5) / self.block as f32) - 0.5).clamp(0.0, (len - 1) as f32);
            (f as i32, (f as i32 + 1).min(len - 1), f.fract())
        };
        let (x0, x1, tx) = along(x - self.at.x, self.w);
        let (y0, y1, ty) = along(y - self.at.y, self.h);
        let p = |x: i32, y: i32| self.px[(y * self.w + x) as usize];
        mix(mix(p(x0, y0), p(x1, y0), tx), mix(p(x0, y1), p(x1, y1), tx), ty)
    }
}

/// Where the parts of a Modern, Glass or Aged Beige loupe go, from its top left corner: the same wherever it
/// is, for a screen scale and a zoom.
struct Geometry {
    w: i32,
    h: i32,
    /// The lens with its rim, the square of enlarged pixels inside it, and the label.
    lens: R,
    grid: R,
    cell: i32,
    label: R,
    outer: i32,
    inner: i32,
    label_radius: i32,
    /// How far the soft shadow reaches past the loupe, how soft it is and how far it falls.
    pad: i32,
    blur: f32,
    drop: f32,
}

fn geometry(kind: Kind, font: &Font, scale: f64, cells: i32) -> Geometry {
    let px = |v: f64| (v * scale).round().max(1.0) as i32;
    let glassy = matches!(kind, Kind::Glass(_));
    let cell = (px(150.0) / cells).max(1);
    let n = cell * cells;
    let rim = px(match kind {
        Kind::Glass(_) => 9.0,
        Kind::Beige => 8.0,
        _ => 5.0,
    });
    let side = n + rim * 2;
    let (gap, label_h) = (px(8.0), px(32.0));
    // Glass's label is a pill round its words, as wide for any color; Modern's is the lens's width.
    let widest = font.letters.iter().map(|l| l.advance).fold(0.0, f32::max).ceil() as i32;
    let label_w = if glassy { (widest * 7 + px(18.0) + px(8.0) + px(28.0)).max(px(96.0)) } else { side };
    let w = side.max(label_w);
    let lens = R { x: (w - side) / 2, y: 0, w: side, h: side };
    let (outer, inner, label_radius) = match kind {
        Kind::Glass(_) => (side, n, label_h),
        Kind::Beige => (0, 0, 0),
        _ => (px(18.0), px(13.0), px(10.0)),
    };
    let (blur, drop) = (px(13.0), px(5.0));
    Geometry { w, h: side + gap + label_h, lens, grid: R { x: lens.x + rim, y: rim, w: n, h: n }, cell, label: R { x: (w - label_w) / 2, y: side + gap, w: label_w, h: label_h }, outer, inner, label_radius, pad: blur + drop, blur: blur as f32, drop: drop as f32 }
}

/// The loupe's top left corner for the pixel at (`x`, `y`): below and right of it, or the other
/// side where the screen ends, and far enough that its shadow never covers the pixel.
fn place(g: &Geometry, pic: &Picture, x: i32, y: i32, scale: f64) -> (i32, i32) {
    let off = ((22.0 * scale).round() as i32).max(g.pad + 1);
    let bx = if x + off + g.w <= pic.w { x + off } else { x - off - g.w };
    let by = if y + off + g.h <= pic.h { y + off } else { y - off - g.h };
    (bx.clamp(0, (pic.w - g.w).max(0)), by.clamp(0, (pic.h - g.h).max(0)))
}

/// A pixel of the loupe that blends what's under it: `a` of the screen, `b` of the frost, `c`
/// of the enlarged pixel it's over, and `k`, its own paint and light.
struct Blend {
    x: u16,
    y: u16,
    a: f32,
    b: f32,
    c: f32,
    k: Mix,
}

/// The loupe's shape for a screen scale and a zoom, in pixels from the top left of all it covers
/// (the loupe, `pad` from there).
struct Mask {
    scale: f64,
    cells: i32,
    g: Geometry,
    /// Pixels the shadow only darkens, with what's left of the screen.
    shade: Vec<(u16, u16, f32)>,
    blend: Vec<Blend>,
    /// Runs of a row that are only the enlarged pixels: the row, from and to.
    clear: Vec<(u16, u16, u16)>,
    frosted: bool,
    /// Square corners: Aged Beige's swatch too.
    square: bool,
}

impl Mask {
    fn new(skin: &Skin, font: &Font, scale: f64, cells: i32) -> Mask {
        let g = geometry(skin.kind, font, scale, cells);
        let p = g.pad;
        let shift = |r: R| R { x: r.x + p, y: r.y + p, ..r };
        let (lens, window, label) = (Shape::of(shift(g.lens), g.outer), Shape::of(shift(g.grid), g.inner), Shape::of(shift(g.label), g.label_radius));
        let s = scale as f32;
        let frosted = matches!(skin.kind, Kind::Glass(_));
        // How solid Glass's rim and label are, from the desktop's Clarity and Reduce transparency.
        let (rim_tint, label_tint, edge) = match skin.kind {
            Kind::Glass(gl) => (if gl.reduce { 0.92 } else { 0.5 - 0.35 * gl.clarity as f32 / 100.0 }, glass::alpha_over(&gl, skin.surface, skin.text, skin.dark, glass::POPUP, true, false), gl.edge as f32 / 100.0),
            _ => (1.0, 1.0, 0.0),
        };
        let beige = skin.kind == Kind::Beige;
        // Aged Beige's loupe casts no shadow.
        let shade = if beige {
            0.0
        } else if skin.dark {
            0.45
        } else {
            0.28
        };
        let (surface, white) = (of(skin.surface), [255.0; 3]);
        let line_alpha = skin.line.a() as f32 / 255.0;
        let [lr, lg, lb, _] = skin.line.to_srgba_unmultiplied();
        let line = [lr as f32, lg as f32, lb as f32];
        // A surface's paint at a point `d` outside its edge (so negative within): how much of the
        // frost, and the rest.
        let paint = |shape: &Shape, tint: f32, d: f32, fx: f32, fy: f32| -> (f32, Mix) {
            if frosted {
                // The light from the top left, down the face and caught on the rim.
                let (nx, ny) = ((fx - shape.cx) / shape.hw, (fy - shape.cy) / shape.hh);
                let facing = (-(nx + ny) * 0.7).clamp(0.0, 1.0);
                let rim = (1.0 - (d / s + 0.9).abs()).clamp(0.0, 1.0);
                let keep = (1.0 - (0.05 + 0.08 * facing)) * (1.0 - rim * (0.3 + 0.25 * edge + 0.45 * facing).min(1.0));
                ((1.0 - tint) * keep, add(times(surface, tint * keep), times(white, 1.0 - keep)))
            } else {
                let rim = (1.0 - (d + 0.5 * s).abs() / s).clamp(0.0, 1.0);
                (0.0, mix(surface, line, rim * line_alpha))
            }
        };
        // Aged Beige's paint: the face, raised in two tones round its edge (light along the top
        // and left, dark along the bottom and right) and, round the enlarged pixels, sunk the
        // other way; the label is the title bar's band.
        let c = skin.beige;
        let tone = |k: Color32| of(k);
        let bevel = |shape: &Shape, d: f32, fx: f32, fy: f32, sunk: bool| -> Option<Mix> {
            let depth = -d / s;
            if !(0.0..2.0).contains(&depth) {
                return None;
            }
            let (top, left) = (fy - (shape.cy - shape.hh), fx - (shape.cx - shape.hw));
            let (bottom, right) = ((shape.cy + shape.hh) - fy, (shape.cx + shape.hw) - fx);
            let lit = top.min(left) <= bottom.min(right);
            let outer = depth < 1.0;
            Some(tone(match (sunk, lit, outer) {
                (false, true, true) => c.light,
                (false, true, false) => c.highlight,
                (false, false, true) => c.dark,
                (false, false, false) => c.shadow,
                (true, true, true) => c.shadow,
                (true, true, false) => c.dark,
                (true, false, true) => c.highlight,
                (true, false, false) => c.light,
            }))
        };
        let face = |fx: f32, fy: f32, d: f32| -> Mix {
            if let Some(k) = bevel(&lens, d, fx, fy, false) {
                return k;
            }
            // Just outside the enlarged pixels, two pixels sunk into the face.
            let w = window.distance(fx, fy);
            if w > 0.0
                && let Some(k) = bevel(&Shape { hw: window.hw + 2.0 * s, hh: window.hh + 2.0 * s, ..window }, w - 2.0 * s, fx, fy, true)
            {
                return k;
            }
            tone(c.face)
        };
        let band = |fx: f32, fy: f32, d: f32| -> Mix {
            if -d / s < 1.0 {
                return tone(c.dark);
            }
            let t = if c.dark_mode { (fy - (label.cy - label.hh)) / (label.hh * 2.0) } else { (fx - (label.cx - label.hw)) / (label.hw * 2.0) };
            mix(tone(c.title[0]), tone(c.title[1]), t.clamp(0.0, 1.0))
        };
        let deep = 1.5 * s;
        let (w, h) = (g.w + 2 * p, g.h + 2 * p);
        let mut m = Mask { scale, cells, shade: Vec::new(), blend: Vec::new(), clear: Vec::new(), frosted, square: beige, g };
        let g = &m.g;
        for y in 0..h {
            let fy = y as f32 + 0.5;
            let mut run: Option<i32> = None;
            for x in 0..=w {
                let fx = x as f32 + 0.5;
                if x < w && window.distance(fx, fy) <= -deep {
                    run.get_or_insert(x);
                    continue;
                }
                if let Some(from) = run.take() {
                    m.clear.push((y as u16, from as u16, x as u16));
                }
                if x == w {
                    break;
                }
                let near = lens.distance(fx, fy - g.drop).min(label.distance(fx, fy - g.drop));
                let t = ((g.blur - near) / (g.blur * 2.0)).clamp(0.0, 1.0);
                let a = 1.0 - shade * t * t * (3.0 - 2.0 * t);
                let (dl, db) = (lens.distance(fx, fy), label.distance(fx, fy));
                let (cl, cb) = ((0.5 - dl).clamp(0.0, 1.0), (0.5 - db).clamp(0.0, 1.0));
                if cl == 0.0 && cb == 0.0 {
                    if a < 1.0 {
                        m.shade.push((x as u16, y as u16, a));
                    }
                    continue;
                }
                let mut px = Blend { x: x as u16, y: y as u16, a, b: 0.0, c: 0.0, k: [0.0; 3] };
                if cl > 0.0 {
                    let through = window.cover(fx, fy);
                    let (fb, fk) = if through >= 1.0 {
                        (0.0, [0.0; 3])
                    } else if beige {
                        (0.0, face(fx, fy, dl))
                    } else {
                        paint(&lens, rim_tint, dl, fx, fy)
                    };
                    // The inner lip of Glass's rim, over the enlarged pixels.
                    let lip = if frosted { (1.0 + window.distance(fx, fy) / s).clamp(0.0, 1.0) * (0.35 + 0.4 * edge) } else { 0.0 };
                    px.a *= 1.0 - cl;
                    px.b = fb * (1.0 - through) * cl;
                    px.c = (1.0 - lip) * through * cl;
                    px.k = add(times(fk, (1.0 - through) * cl), times(white, lip * through * cl));
                }
                if cb > 0.0 {
                    let (fb, fk) = if beige { (0.0, band(fx, fy, db)) } else { paint(&label, label_tint, db, fx, fy) };
                    px.a *= 1.0 - cb;
                    px.b = px.b * (1.0 - cb) + fb * cb;
                    px.c *= 1.0 - cb;
                    px.k = add(times(px.k, 1.0 - cb), times(fk, cb));
                }
                m.blend.push(px);
            }
        }
        m
    }
}

/// The loupe for the pixel at (`x`, `y`), from its mask. Returns all it covers.
fn paint(m: &Mask, font: &Font, ink: Mix, canvas: &mut [u8], pic: &Picture, x: i32, y: i32) -> R {
    let (g, scale, cells) = (&m.g, m.scale, m.cells);
    let px = |v: f64| (v * scale).round().max(1.0) as i32;
    let (bx, by) = place(g, pic, x, y, scale);
    let cover = R { x: bx - g.pad, y: by - g.pad, w: g.w + 2 * g.pad, h: g.h + 2 * g.pad };
    let grid = R { x: g.grid.x + g.pad, y: g.grid.y + g.pad, ..g.grid };
    let half = cells / 2;
    let dark = [DARK[0] as f32, DARK[1] as f32, DARK[2] as f32];
    let colors: Vec<Mix> = (0..cells * cells).map(|i| pic.at(x - half + i % cells, y - half + i / cells).map_or(dark, |c| [c.0 as f32, c.1 as f32, c.2 as f32])).collect();
    let bgra: Vec<[u8; 4]> = colors.iter().map(|c| [c[2] as u8, c[1] as u8, c[0] as u8, 0xff]).collect();
    let cell_of = |mx: i32, my: i32| (((my - grid.y) / g.cell).clamp(0, cells - 1) * cells + ((mx - grid.x) / g.cell).clamp(0, cells - 1)) as usize;
    let on = |ix: i32, iy: i32| ix >= 0 && iy >= 0 && ix < pic.w && iy < pic.h;
    let frost = m.frosted.then(|| Frost::new(pic, cover, px(4.0)));
    for &(mx, my, a) in &m.shade {
        let (ix, iy) = (cover.x + mx as i32, cover.y + my as i32);
        if on(ix, iy) {
            write(canvas, pic.w, ix, iy, times(read(&pic.px, pic.w, ix, iy), a));
        }
    }
    for b in &m.blend {
        let (ix, iy) = (cover.x + b.x as i32, cover.y + b.y as i32);
        if !on(ix, iy) {
            continue;
        }
        let mut out = add(times(read(&pic.px, pic.w, ix, iy), b.a), b.k);
        if b.b > 0.0
            && let Some(f) = &frost
        {
            out = add(out, times(f.at(ix, iy), b.b));
        }
        if b.c > 0.0 {
            out = add(out, times(colors[cell_of(b.x as i32, b.y as i32)], b.c));
        }
        write(canvas, pic.w, ix, iy, out);
    }
    for &(my, from, to) in &m.clear {
        let iy = cover.y + my as i32;
        if iy < 0 || iy >= pic.h {
            continue;
        }
        for mx in from as i32..to as i32 {
            let ix = cover.x + mx;
            if ix >= 0 && ix < pic.w {
                let i = ((iy * pic.w + ix) * 4) as usize;
                canvas[i..i + 4].copy_from_slice(&bgra[cell_of(mx, my as i32)]);
            }
        }
    }
    // The middle pixel: white inside dark, so it shows on any color.
    let grid = R { x: bx + g.grid.x, y: by + g.grid.y, ..g.grid };
    let mid = R { x: grid.x + half * g.cell, y: grid.y + half * g.cell, w: g.cell, h: g.cell };
    let t = px(1.5);
    overlay::frame(canvas, pic, R { x: mid.x - t, y: mid.y - t, w: mid.w + 2 * t, h: mid.h + 2 * t }, t, [DARK[2], DARK[1], DARK[0], 0xff]);
    overlay::frame(canvas, pic, mid, t.min(g.cell / 3).max(1), [0xff; 4]);
    // The swatch and the code, in the middle of the label.
    let label = R { x: bx + g.label.x, y: by + g.label.y, ..g.label };
    let color = pic.at(x, y).unwrap_or(Rgb(0, 0, 0));
    let letters: Vec<&Letter> = color.hex().chars().filter_map(|c| LETTERS.find(c)).map(|i| &font.letters[i]).collect();
    let (sw, gap) = (px(18.0), px(8.0));
    let width = sw + gap + letters.iter().map(|l| l.advance).sum::<f32>().round() as i32;
    let left = label.x + (label.w - width) / 2;
    let swatch = R { x: left, y: label.y + (label.h - sw) / 2, w: sw, h: sw };
    let round = Shape::of(
        swatch,
        if m.frosted {
            sw
        } else if m.square {
            0
        } else {
            px(5.0)
        },
    );
    let fill = [color.0 as f32, color.1 as f32, color.2 as f32];
    for iy in swatch.y.max(0)..(swatch.y + sw).min(pic.h) {
        for ix in swatch.x.max(0)..(swatch.x + sw).min(pic.w) {
            let (fx, fy) = (ix as f32 + 0.5, iy as f32 + 0.5);
            // A faint ring, so a color like the label's own still shows.
            let ring = (round.distance(fx, fy) / scale as f32 + 1.0).clamp(0.0, 1.0) * 0.3;
            write(canvas, pic.w, ix, iy, mix(read(canvas, pic.w, ix, iy), mix(fill, ink, ring), round.cover(fx, fy)));
        }
    }
    let top = label.y + (label.h - font.h) / 2;
    let mut at = (left + sw + gap) as f32;
    for letter in letters {
        let x0 = at.round() as i32;
        for (i, a) in letter.px.iter().enumerate().filter(|(_, a)| **a > 0) {
            let (ix, iy) = (x0 + i as i32 % letter.w, top + i as i32 / letter.w);
            if on(ix, iy) {
                write(canvas, pic.w, ix, iy, mix(read(canvas, pic.w, ix, iy), ink, *a as f32 / 255.0));
            }
        }
        at += letter.advance;
    }
    overlay::clip(cover, pic.w, pic.h).unwrap_or(cover)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(w: i32, h: i32) -> Picture {
        let px = (0..w * h).flat_map(|i| [(i % 256) as u8, (i / 7 % 256) as u8, 40, 0xff]).collect();
        Picture { w, h, px }
    }

    fn skin(kind: Kind) -> Skin {
        let mut skin = Skin::read(crate::settings::Settings::default().look);
        skin.kind = kind;
        skin
    }

    #[test]
    fn modern_and_glass_stay_on_screen_off_the_picked_pixel_and_clean_up() {
        for kind in [Kind::Modern, Kind::Glass(Glass::default()), Kind::Beige] {
            let mut skin = skin(kind);
            for scale in [1.0, 1.25, 1.5, 1.75, 2.0] {
                let pic = picture(1200, 900);
                for (x, y) in [(3, 3), (1196, 896), (600, 450), (1196, 3)] {
                    let mut canvas = pic.px.clone();
                    let r = skin.draw(&mut canvas, &pic, x, y, scale, 17);
                    assert!(r.x >= 0 && r.y >= 0 && r.x + r.w <= 1200 && r.y + r.h <= 900, "{kind:?} {r:?}");
                    assert!(!(x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h), "{kind:?} at {scale} covers {x},{y}: {r:?}");
                    assert_ne!(canvas, pic.px);
                    overlay::restore(&mut canvas, &pic, r);
                    assert_eq!(canvas, pic.px, "{kind:?} drew outside {r:?}");
                }
            }
        }
    }

    #[test]
    fn the_enlarged_pixels_are_the_screens_own_at_every_scale() {
        for kind in [Kind::Modern, Kind::Glass(Glass::default()), Kind::Beige] {
            let mut skin = skin(kind);
            for scale in [1.0, 1.25, 1.5, 2.0] {
                let pic = picture(800, 600);
                let mut canvas = pic.px.clone();
                skin.draw(&mut canvas, &pic, 100, 100, scale, 9);
                let font = skin.fonts.iter().find(|f| f.scale == scale).unwrap();
                let g = geometry(kind, font, scale, 9);
                let (bx, by) = place(&g, &pic, 100, 100, scale);
                // Cells but the middle one, at their own middle: exactly the screen's color. Glass's
                // round window shows the corners' cells only in part.
                let cells: &[(i32, i32)] = if kind != Kind::Glass(Glass::default()) { &[(0, 0), (3, 4), (8, 8), (8, 0), (0, 8)] } else { &[(0, 4), (4, 0), (3, 4), (8, 4), (4, 8)] };
                for &(i, j) in cells {
                    let (ix, iy) = (bx + g.grid.x + i * g.cell + g.cell / 2, by + g.grid.y + j * g.cell + g.cell / 2);
                    let a = ((iy * pic.w + ix) * 4) as usize;
                    let b = (((96 + j) * pic.w + 96 + i) * 4) as usize;
                    assert_eq!(canvas[a..a + 4], pic.px[b..b + 4], "{kind:?} at {scale}, cell {i},{j}");
                }
            }
        }
    }

    #[test]
    fn a_move_draws_what_a_fresh_loupe_would() {
        for kind in [Kind::Modern, Kind::Glass(Glass::default()), Kind::Beige] {
            let pic = picture(900, 700);
            let mut moved = skin(kind);
            let mut canvas = pic.px.clone();
            let r = moved.draw(&mut canvas, &pic, 300, 300, 1.5, 13);
            overlay::restore(&mut canvas, &pic, r);
            moved.draw(&mut canvas, &pic, 340, 280, 1.5, 13);
            let mut fresh = pic.px.clone();
            skin(kind).draw(&mut fresh, &pic, 340, 280, 1.5, 13);
            assert!(canvas == fresh, "{kind:?}");
        }
    }

    #[test]
    fn retro_is_drawn_as_it_always_was() {
        let mut skin = skin(Kind::Retro);
        let pic = picture(800, 600);
        for scale in [1.0, 1.25, 2.0] {
            let (mut ours, mut before) = (pic.px.clone(), pic.px.clone());
            assert_eq!(skin.draw(&mut ours, &pic, 200, 150, scale, 13), overlay::loupe(&mut before, &pic, 200, 150, scale, 13));
            assert!(ours == before);
        }
    }

    #[test]
    fn the_code_has_every_letter_in_the_desktop_font() {
        for scale in [1.0, 1.25, 2.0] {
            let f = font(&crate::settings::Settings::default().look, scale);
            assert_eq!(f.letters.len(), LETTERS.len());
            assert!(f.letters.iter().all(|l| l.advance > 0.0 && l.advance <= l.w as f32 && l.px.iter().any(|a| *a > 128)), "{scale}");
        }
    }

    #[test]
    fn aged_beige_has_its_own_loupe_with_no_shadow() {
        let pic = picture(800, 600);
        let draw = |kind: Kind| {
            let mut canvas = pic.px.clone();
            let r = skin(kind).draw(&mut canvas, &pic, 200, 150, 1.0, 13);
            (r, canvas)
        };
        let (r, beige) = draw(Kind::Beige);
        assert!(beige != draw(Kind::Retro).1 && beige != draw(Kind::Modern).1);
        // Nothing past the loupe is darkened: the pixels it covers but doesn't paint are the screen's.
        let s = skin(Kind::Beige);
        let font = font(&s.look, 1.0);
        let g = geometry(Kind::Beige, &font, 1.0, 13);
        let (bx, by) = place(&g, &pic, 200, 150, 1.0);
        for (ix, iy) in [(bx - 2, by + 10), (bx + g.w + 1, by + 10), (bx + 10, by + g.h + 1), (r.x, r.y)] {
            let i = ((iy * pic.w + ix) * 4) as usize;
            assert_eq!(beige[i..i + 4], pic.px[i..i + 4], "{ix},{iy}");
        }
    }

    #[test]
    fn each_style_has_its_loupe() {
        assert_eq!(kind(Style::Retro, Glass::default()), Kind::Retro);
        assert_eq!(kind(Style::Modern, Glass::default()), Kind::Modern);
        assert_eq!(kind(Style::Glass, Glass::default()), Kind::Glass(Glass::default()));
        assert_eq!(kind(Style::Beige, Glass::default()), Kind::Beige);
    }
}
