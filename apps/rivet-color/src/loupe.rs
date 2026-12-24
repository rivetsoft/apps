//! The loupe in the desktop's style. Retro's is `overlay::loupe`: hard edges, a solid shadow and
//! pixel letters. Modern's is a rounded square with a soft shadow; Glass's is a round lens in a
//! frosted rim with a lit edge. Both write the code in the desktop's font. The picker has no
//! window of its own to theme, so the colors, font and style are read from `rivet-look` through
//! an egui context that never shows.
//!
//! Everything here runs as the pointer moves: the font is drawn once for each screen scale, and
//! only the pixels round the loupe are touched.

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
}

/// A style this picker has no drawing for is drawn as Retro.
fn kind(style: Style, glass: Glass) -> Kind {
    match style {
        Style::Modern => Kind::Modern,
        Style::Glass => Kind::Glass(glass),
        _ => Kind::Retro,
    }
}

/// One letter's coverage, a byte a pixel.
struct Letter {
    w: i32,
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
    fonts: Vec<Font>,
}

/// Run one unseen egui pass, keeping the textures it hands out.
fn pass(ctx: &egui::Context, scale: f64, textures: &mut rivet_kit::soft::Textures, f: impl FnMut(&mut egui::Ui)) -> egui::FullOutput {
    let mut raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 60.0))), max_texture_side: Some(4096), ..Default::default() };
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
        Skin { look, kind: kind(style::of(&ctx), glass::of(&ctx).unwrap_or_default()), surface: v.window_fill.to_opaque(), text: v.text_color().to_opaque(), line: v.window_stroke.color, dark: v.dark_mode, fonts: Vec::new() }
    }

    /// The loupe for the pixel at (`x`, `y`), beside it. Returns all it covers.
    pub(crate) fn draw(&mut self, canvas: &mut [u8], pic: &Picture, x: i32, y: i32, scale: f64, cells: i32) -> R {
        if self.kind == Kind::Retro {
            return overlay::loupe(canvas, pic, x, y, scale, cells);
        }
        let at = match self.fonts.iter().position(|f| f.scale == scale) {
            Some(i) => i,
            None => {
                self.fonts.push(font(&self.look, scale));
                self.fonts.len() - 1
            }
        };
        soft(self, &self.fonts[at], canvas, pic, x, y, scale, cells)
    }
}

/// The code's letters in the desktop's font, at a screen's scale.
fn font(look: &Appearance, scale: f64) -> Font {
    let mut textures = rivet_kit::soft::Textures::default();
    let ctx = themed(look, scale, &mut textures);
    let id = egui::FontId::proportional(TEXT); // check-app: allow (the loupe is one size, whatever the text size)
    let mut sizes = Vec::new();
    // A cell for each letter, wide enough for any of them.
    let cell = egui::vec2(TEXT * 1.5, TEXT * 2.0);
    let out = pass(&ctx, scale, &mut textures, |ui| {
        sizes.clear();
        for (i, c) in LETTERS.chars().enumerate() {
            let galley = ui.painter().layout_no_wrap(c.to_string(), id.clone(), Color32::WHITE);
            sizes.push(galley.size());
            ui.painter().galley(egui::pos2(i as f32 * cell.x, 0.0), galley, Color32::WHITE);
        }
    });
    let width = (cell.x * LETTERS.len() as f32 * scale as f32).ceil() as usize;
    let height = (cell.y * scale as f32).ceil() as usize;
    let prims = ctx.tessellate(out.shapes, out.pixels_per_point);
    let image = rivet_kit::soft::render_scaled(&prims, &textures, [width, height], [0.0, 0.0, 0.0, 1.0], scale as f32);
    let h = (sizes.iter().map(|s| s.y).fold(0.0, f32::max) * scale as f32).ceil().min(height as f32) as i32;
    let letters = sizes
        .iter()
        .enumerate()
        .map(|(i, size)| {
            let left = (i as f32 * cell.x * scale as f32).round() as usize;
            let w = (size.x * scale as f32).ceil() as usize;
            let px = (0..h as usize).flat_map(|y| (0..w).map(move |x| (x, y))).map(|(x, y)| image.pixels[y * width + left + x].r()).collect();
            Letter { w: w as i32, px }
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
        let mut px: Vec<Mix> = (0..w * h)
            .map(|i| {
                let (x0, y0) = (at.x + (i % w) * block, at.y + (i / w) * block);
                let mut sum = [0.0; 3];
                for y in y0..y0 + block {
                    for x in x0..x0 + block {
                        let c = read(&pic.px, pic.w, x.clamp(0, pic.w - 1), y.clamp(0, pic.h - 1));
                        (0..3).for_each(|k| sum[k] += c[k]);
                    }
                }
                sum.map(|s| s / (block * block) as f32)
            })
            .collect();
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

/// Where the parts of a Modern or Glass loupe go.
struct Layout {
    /// The lens with its rim, and the square of enlarged pixels inside it.
    lens: Shape,
    window: Shape,
    grid: R,
    cell: i32,
    label: R,
    label_radius: i32,
    cover: R,
    blur: f32,
    drop: f32,
}

fn layout(kind: Kind, font: &Font, pic: &Picture, x: i32, y: i32, scale: f64, cells: i32) -> Layout {
    let px = |v: f64| (v * scale).round().max(1.0) as i32;
    let glassy = matches!(kind, Kind::Glass(_));
    let cell = (px(150.0) / cells).max(1);
    let n = cell * cells;
    let rim = px(if glassy { 9.0 } else { 5.0 });
    let side = n + rim * 2;
    let (gap, label_h, off) = (px(8.0), px(32.0), px(22.0));
    // Glass's label is a pill round its words, as wide for any color; Modern's is the lens's width.
    let widest = font.letters.iter().map(|l| l.w).max().unwrap_or(0);
    let label_w = if glassy { (widest * 7 + px(18.0) + px(8.0) + px(28.0)).max(px(96.0)) } else { side };
    let w = side.max(label_w);
    let h = side + gap + label_h;
    let bx = if x + off + w <= pic.w { x + off } else { x - off - w };
    let by = if y + off + h <= pic.h { y + off } else { y - off - h };
    let (bx, by) = (bx.clamp(0, (pic.w - w).max(0)), by.clamp(0, (pic.h - h).max(0)));
    let lens = R { x: bx + (w - side) / 2, y: by, w: side, h: side };
    let grid = R { x: lens.x + rim, y: lens.y + rim, w: n, h: n };
    let label = R { x: bx + (w - label_w) / 2, y: by + side + gap, w: label_w, h: label_h };
    let (outer, inner, label_radius) = if glassy { (side, n, label_h) } else { (px(18.0), px(13.0), px(10.0)) };
    // The soft shadow reaches this far; less than `off`, so it never covers the picked pixel.
    let (blur, drop) = (px(13.0), px(5.0));
    let pad = blur + drop;
    Layout { lens: Shape::of(lens, outer), window: Shape::of(grid, inner), grid, cell, label, label_radius, cover: R { x: bx - pad, y: by - pad, w: w + pad * 2, h: h + pad * 2 }, blur: blur as f32, drop: drop as f32 }
}

#[allow(clippy::too_many_arguments)]
fn soft(skin: &Skin, font: &Font, canvas: &mut [u8], pic: &Picture, x: i32, y: i32, scale: f64, cells: i32) -> R {
    let px = |v: f64| (v * scale).round().max(1.0) as i32;
    let l = layout(skin.kind, font, pic, x, y, scale, cells);
    let label = Shape::of(l.label, l.label_radius);
    let frost = matches!(skin.kind, Kind::Glass(_)).then(|| Frost::new(pic, l.cover, px(4.0)));
    // How solid Glass's rim and label are, from the desktop's Clarity and Reduce transparency.
    let (rim_tint, label_tint) = match skin.kind {
        Kind::Glass(g) => (if g.reduce { 0.92 } else { 0.5 - 0.35 * g.clarity as f32 / 100.0 }, glass::alpha_over(&g, skin.surface, skin.text, skin.dark, glass::POPUP, true, false)),
        _ => (1.0, 1.0),
    };
    let edge = match skin.kind {
        Kind::Glass(g) => g.edge as f32 / 100.0,
        _ => 0.0,
    };
    let shade = if skin.dark { 0.45 } else { 0.28 };
    let surface = of(skin.surface);
    let white = [255.0; 3];
    let line_alpha = skin.line.a() as f32 / 255.0;
    let line = {
        let [r, g, b, _] = skin.line.to_srgba_unmultiplied();
        [r as f32, g as f32, b as f32]
    };
    let half = cells / 2;
    let colors: Vec<Mix> = (0..cells * cells).map(|i| pic.at(x - half + i % cells, y - half + i / cells).map_or(of(Color32::from_rgb(DARK[0], DARK[1], DARK[2])), |c| [c.0 as f32, c.1 as f32, c.2 as f32])).collect();
    // A surface's paint at a point `d` outside its edge (so negative within).
    let paint = |shape: &Shape, tint: f32, d: f32, fx: f32, fy: f32, ix: i32, iy: i32| -> Mix {
        match &frost {
            Some(frost) => {
                let mut c = mix(frost.at(ix, iy), surface, tint);
                // The light from the top left, down the face and caught on the rim.
                let (nx, ny) = ((fx - shape.cx) / shape.hw, (fy - shape.cy) / shape.hh);
                let facing = (-(nx + ny) * 0.7).clamp(0.0, 1.0);
                c = mix(c, white, 0.05 + 0.08 * facing);
                let rim = (1.0 - (d / scale as f32 + 0.9).abs()).clamp(0.0, 1.0);
                mix(c, white, rim * (0.3 + 0.25 * edge + 0.45 * facing).min(1.0))
            }
            None => {
                let rim = (1.0 - (d + 0.5 * scale as f32).abs() / scale as f32).clamp(0.0, 1.0);
                mix(surface, line, rim * line_alpha)
            }
        }
    };
    let c = l.cover;
    let deep = 1.5 * scale as f32;
    for iy in c.y.max(0)..(c.y + c.h).min(pic.h) {
        let fy = iy as f32 + 0.5;
        for ix in c.x.max(0)..(c.x + c.w).min(pic.w) {
            let fx = ix as f32 + 0.5;
            // Well inside the window there is only the enlarged pixel, and that is most of it.
            if l.window.distance(fx, fy) <= -deep {
                let (i, j) = ((ix - l.grid.x) / l.cell, (iy - l.grid.y) / l.cell);
                write(canvas, pic.w, ix, iy, colors[(j * cells + i) as usize]);
                continue;
            }
            let (dl, db) = (l.lens.distance(fx, fy), label.distance(fx, fy));
            let near = l.lens.distance(fx, fy - l.drop).min(label.distance(fx, fy - l.drop));
            let t = ((l.blur - near) / (l.blur * 2.0)).clamp(0.0, 1.0);
            let mut out = mix(read(&pic.px, pic.w, ix, iy), [0.0; 3], shade * t * t * (3.0 - 2.0 * t));
            let cover = (0.5 - dl).clamp(0.0, 1.0);
            if cover > 0.0 {
                let through = l.window.cover(fx, fy);
                let mut face = if through < 1.0 { paint(&l.lens, rim_tint, dl, fx, fy, ix, iy) } else { [0.0; 3] };
                if through > 0.0 {
                    let i = ((ix - l.grid.x) / l.cell).clamp(0, cells - 1);
                    let j = ((iy - l.grid.y) / l.cell).clamp(0, cells - 1);
                    let mut seen = colors[(j * cells + i) as usize];
                    if frost.is_some() {
                        // The inner lip of the rim.
                        let lip = (1.0 + l.window.distance(fx, fy) / scale as f32).clamp(0.0, 1.0);
                        seen = mix(seen, white, lip * (0.35 + 0.4 * edge));
                    }
                    face = mix(face, seen, through);
                }
                out = mix(out, face, cover);
            }
            let cover = (0.5 - db).clamp(0.0, 1.0);
            if cover > 0.0 {
                out = mix(out, paint(&label, label_tint, db, fx, fy, ix, iy), cover);
            }
            write(canvas, pic.w, ix, iy, out);
        }
    }
    // The middle pixel: white inside dark, so it shows on any color.
    let mid = R { x: l.grid.x + half * l.cell, y: l.grid.y + half * l.cell, w: l.cell, h: l.cell };
    let t = px(1.5);
    overlay::frame(canvas, pic, R { x: mid.x - t, y: mid.y - t, w: mid.w + 2 * t, h: mid.h + 2 * t }, t, [DARK[2], DARK[1], DARK[0], 0xff]);
    overlay::frame(canvas, pic, mid, t.min(l.cell / 3).max(1), [0xff; 4]);
    // The swatch and the code, in the middle of the label.
    let color = pic.at(x, y).unwrap_or(Rgb(0, 0, 0));
    let letters: Vec<&Letter> = color.hex().chars().filter_map(|c| LETTERS.find(c)).map(|i| &font.letters[i]).collect();
    let (sw, gap) = (px(18.0), px(8.0));
    let width = sw + gap + letters.iter().map(|l| l.w).sum::<i32>();
    let left = l.label.x + (l.label.w - width) / 2;
    let swatch = R { x: left, y: l.label.y + (l.label.h - sw) / 2, w: sw, h: sw };
    let round = Shape::of(swatch, if frost.is_some() { sw } else { px(5.0) });
    let ink = of(skin.text);
    let fill = [color.0 as f32, color.1 as f32, color.2 as f32];
    for iy in swatch.y.max(0)..(swatch.y + sw).min(pic.h) {
        for ix in swatch.x.max(0)..(swatch.x + sw).min(pic.w) {
            let (fx, fy) = (ix as f32 + 0.5, iy as f32 + 0.5);
            let d = round.distance(fx, fy);
            // A faint ring, so a color like the label's own still shows.
            let ring = (d / scale as f32 + 1.0).clamp(0.0, 1.0) * 0.3;
            write(canvas, pic.w, ix, iy, mix(read(canvas, pic.w, ix, iy), mix(fill, ink, ring), round.cover(fx, fy)));
        }
    }
    let top = l.label.y + (l.label.h - font.h) / 2;
    let mut at = left + sw + gap;
    for letter in letters {
        for (i, a) in letter.px.iter().enumerate().filter(|(_, a)| **a > 0) {
            let (ix, iy) = (at + i as i32 % letter.w, top + i as i32 / letter.w);
            if ix >= 0 && iy >= 0 && ix < pic.w && iy < pic.h {
                write(canvas, pic.w, ix, iy, mix(read(canvas, pic.w, ix, iy), ink, *a as f32 / 255.0));
            }
        }
        at += letter.w;
    }
    overlay::clip(c, pic.w, pic.h).unwrap_or(c)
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
        for kind in [Kind::Modern, Kind::Glass(Glass::default())] {
            let mut skin = skin(kind);
            for scale in [1.0, 1.5, 2.0] {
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
    fn the_enlarged_pixels_are_the_screens_own() {
        for kind in [Kind::Modern, Kind::Glass(Glass::default())] {
            let mut skin = skin(kind);
            let pic = picture(800, 600);
            let mut canvas = pic.px.clone();
            skin.draw(&mut canvas, &pic, 100, 100, 1.0, 9);
            let l = layout(kind, &skin.fonts[0], &pic, 100, 100, 1.0, 9);
            // A cell beside the middle one, at its own middle: exactly the screen's color.
            let (ix, iy) = (l.grid.x + 3 * l.cell + l.cell / 2, l.grid.y + 4 * l.cell + l.cell / 2);
            let i = ((iy * pic.w + ix) * 4) as usize;
            let j = ((100 * pic.w + 99) * 4) as usize;
            assert_eq!(canvas[i..i + 4], pic.px[j..j + 4], "{kind:?}");
        }
    }

    #[test]
    fn the_code_has_every_letter_in_the_desktop_font() {
        let f = font(&crate::settings::Settings::default().look, 2.0);
        assert_eq!(f.letters.len(), LETTERS.len());
        assert!(f.letters.iter().all(|l| l.w > 0 && l.px.iter().any(|a| *a > 128)));
    }

    #[test]
    fn each_style_has_its_loupe() {
        assert_eq!(kind(Style::Retro, Glass::default()), Kind::Retro);
        assert_eq!(kind(Style::Modern, Glass::default()), Kind::Modern);
        assert_eq!(kind(Style::Glass, Glass::default()), Kind::Glass(Glass::default()));
    }
}
