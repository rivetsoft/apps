//! Reactions in color. egui's own emoji font is a gray outline, so a reaction is drawn from the
//! desktop's color emoji font instead (Noto Color Emoji or whichever fontconfig names), either
//! its bitmap (CBDT) or its COLR layers painted with tiny-skia, once per emoji and size. With no
//! color emoji font, the reaction falls back to text.

use std::sync::OnceLock;

use eframe::egui::{self, Pos2, Rect};
use rivet_look::fonts::ui_font;
use skrifa::color::{Brush, ColorPainter, ColorStop, CompositeMode, Extend, Transform};
use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::{FontRef, GlyphId, MetadataProvider};
use tiny_skia as ts;

/// The color emoji font's bytes, found once.
fn font_bytes() -> Option<&'static [u8]> {
    static FONT: OnceLock<Option<Vec<u8>>> = OnceLock::new();
    FONT.get_or_init(|| {
        let asked = std::process::Command::new("fc-match").args(["-f", "%{file}", "emoji:color=true"]).output().ok().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).filter(|p| !p.is_empty());
        let known = ["/usr/share/fonts/google-noto-color-emoji-fonts/Noto-COLRv1.ttf", "/usr/share/fonts/google-noto-color-emoji-fonts/NotoColorEmoji.ttf", "/usr/share/fonts/noto/NotoColorEmoji.ttf", "/usr/share/fonts/truetype/noto/NotoColorEmoji.ttf"];
        asked
            .into_iter()
            .chain(known.iter().map(|s| s.to_string()))
            .filter_map(|p| std::fs::read(p).ok())
            .find(|bytes| FontRef::new(bytes).is_ok_and(|f| f.charmap().map('\u{1f44d}').is_some_and(|g| f.color_glyphs().get(g).is_some() || f.bitmap_strikes().glyph_for_size(Size::new(64.0), g).is_some())))
    })
    .as_deref()
}

/// The emoji drawn `px` pixels square, or None when there is no color emoji font or it has no
/// glyph for it.
pub fn raster(emoji: &str, px: u32) -> Option<egui::ColorImage> {
    let font = FontRef::new(font_bytes()?).ok()?;
    let ch = emoji.chars().next()?;
    let gid = font.charmap().map(ch)?;
    if let Some(img) = bitmap(&font, gid, px) {
        return Some(img);
    }
    let glyph = font.color_glyphs().get(gid)?;
    let upem = font.metrics(Size::unscaled(), LocationRef::default()).units_per_em as f32;
    let mut canvas = Canvas::new(&font, px)?;
    // Fit the glyph's clip box, or the em square, into the canvas, with y up as fonts have it.
    let (x0, y0, x1, y1) = match glyph.bounding_box(LocationRef::default(), Size::unscaled()) {
        Some(b) => (b.x_min, b.y_min, b.x_max, b.y_max),
        None => (0.0, -0.12 * upem, upem, 0.88 * upem),
    };
    let side = (x1 - x0).max(y1 - y0).max(1.0);
    let s = px as f32 / side;
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    canvas.base = ts::Transform::from_row(s, 0.0, 0.0, -s, px as f32 / 2.0 - cx * s, px as f32 / 2.0 + cy * s);
    canvas.transforms = vec![canvas.base];
    glyph.paint(LocationRef::default(), &mut canvas).ok()?;
    let pm = canvas.layers.pop()?.0;
    Some(egui::ColorImage::from_rgba_premultiplied([px as usize, px as usize], pm.data()))
}

/// A bitmap font's picture for the glyph, scaled to the canvas.
fn bitmap(font: &FontRef, gid: GlyphId, px: u32) -> Option<egui::ColorImage> {
    let strikes = font.bitmap_strikes();
    if strikes.is_empty() {
        return None;
    }
    let g = strikes.glyph_for_size(Size::new(px as f32), gid)?;
    let src = match g.data {
        skrifa::bitmap::BitmapData::Png(bytes) => ts::Pixmap::decode_png(bytes).ok()?,
        _ => return None,
    };
    let mut out = ts::Pixmap::new(px, px)?;
    let s = px as f32 / src.width().max(src.height()) as f32;
    let (dx, dy) = ((px as f32 - src.width() as f32 * s) / 2.0, (px as f32 - src.height() as f32 * s) / 2.0);
    out.draw_pixmap(0, 0, src.as_ref(), &ts::PixmapPaint { quality: ts::FilterQuality::Bicubic, ..Default::default() }, ts::Transform::from_row(s, 0.0, 0.0, s, dx, dy), None);
    Some(egui::ColorImage::from_rgba_premultiplied([px as usize, px as usize], out.data()))
}

/// Draws a reaction in `r`: in color when the font allows, else as text. Each emoji and size is
/// drawn once and kept.
pub fn paint(ui: &egui::Ui, painter: &egui::Painter, emoji: &str, r: Rect) {
    let px = (r.width() * ui.ctx().pixels_per_point()).round().max(8.0) as u32;
    let key = egui::Id::unique(("riveting-emoji", emoji, px));
    let tex = ui.ctx().data(|d| d.get_temp::<Option<egui::TextureHandle>>(key)).unwrap_or_else(|| {
        let made = raster(emoji, px).map(|img| ui.ctx().load_texture(format!("emoji-{emoji}-{px}"), img, egui::TextureOptions::LINEAR));
        ui.ctx().data_mut(|d| d.insert_temp(key, made.clone()));
        made
    });
    match tex {
        Some(t) => {
            painter.image(t.id(), r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), egui::Color32::WHITE);
        }
        None => {
            painter.text(r.center(), egui::Align2::CENTER_CENTER, emoji, ui_font(r.height() * 0.85), ui.visuals().text_color());
        }
    }
}

/// A glyph outline as a tiny-skia path, in font units.
struct Pen(ts::PathBuilder);

impl OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to(x, y);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to(x, y);
    }
    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        self.0.quad_to(cx0, cy0, x, y);
    }
    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        self.0.cubic_to(cx0, cy0, cx1, cy1, x, y);
    }
    fn close(&mut self) {
        self.0.close();
    }
}

/// COLR layers painted onto pixmaps: a stack of transforms, clips and layers.
struct Canvas<'a> {
    font: &'a FontRef<'a>,
    palette: Vec<ts::Color>,
    px: u32,
    base: ts::Transform,
    transforms: Vec<ts::Transform>,
    clips: Vec<Option<ts::Mask>>,
    layers: Vec<(ts::Pixmap, CompositeMode)>,
}

impl<'a> Canvas<'a> {
    fn new(font: &'a FontRef<'a>, px: u32) -> Option<Canvas<'a>> {
        let palette = font.color_palettes().get(0).map(|p| p.colors().iter().map(|c| ts::Color::from_rgba8(c.red, c.green, c.blue, c.alpha)).collect()).unwrap_or_default();
        Some(Canvas { font, palette, px, base: ts::Transform::identity(), transforms: Vec::new(), clips: vec![None], layers: vec![(ts::Pixmap::new(px, px)?, CompositeMode::SrcOver)] })
    }

    fn now(&self) -> ts::Transform {
        self.transforms.last().copied().unwrap_or(self.base)
    }

    fn color(&self, index: u16, alpha: f32) -> ts::Color {
        let mut c = self.palette.get(index as usize).copied().unwrap_or(ts::Color::BLACK);
        c.apply_opacity(alpha);
        c
    }

    fn stops(&self, stops: &[ColorStop]) -> Vec<ts::GradientStop> {
        stops.iter().map(|s| ts::GradientStop::new(s.offset.clamp(0.0, 1.0), self.color(s.palette_index, s.alpha))).collect()
    }

    fn clip(&mut self, path: Option<ts::Path>) {
        let t = self.now();
        let mask = path.and_then(|path| match self.clips.last().cloned().flatten() {
            Some(mut m) => {
                m.intersect_path(&path, ts::FillRule::Winding, true, t);
                Some(m)
            }
            None => {
                let mut m = ts::Mask::new(self.px, self.px)?;
                m.fill_path(&path, ts::FillRule::Winding, true, t);
                Some(m)
            }
        });
        self.clips.push(mask.or_else(|| self.clips.last().cloned().flatten()));
    }
}

fn spread(e: Extend) -> ts::SpreadMode {
    match e {
        Extend::Repeat => ts::SpreadMode::Repeat,
        Extend::Reflect => ts::SpreadMode::Reflect,
        _ => ts::SpreadMode::Pad,
    }
}

fn blend(m: CompositeMode) -> ts::BlendMode {
    use ts::BlendMode as B;
    match m {
        CompositeMode::Clear => B::Clear,
        CompositeMode::Src => B::Source,
        CompositeMode::Dest => B::Destination,
        CompositeMode::DestOver => B::DestinationOver,
        CompositeMode::SrcIn => B::SourceIn,
        CompositeMode::DestIn => B::DestinationIn,
        CompositeMode::SrcOut => B::SourceOut,
        CompositeMode::DestOut => B::DestinationOut,
        CompositeMode::SrcAtop => B::SourceAtop,
        CompositeMode::DestAtop => B::DestinationAtop,
        CompositeMode::Xor => B::Xor,
        CompositeMode::Plus => B::Plus,
        CompositeMode::Screen => B::Screen,
        CompositeMode::Overlay => B::Overlay,
        CompositeMode::Darken => B::Darken,
        CompositeMode::Lighten => B::Lighten,
        CompositeMode::ColorDodge => B::ColorDodge,
        CompositeMode::ColorBurn => B::ColorBurn,
        CompositeMode::HardLight => B::HardLight,
        CompositeMode::SoftLight => B::SoftLight,
        CompositeMode::Difference => B::Difference,
        CompositeMode::Exclusion => B::Exclusion,
        CompositeMode::Multiply => B::Multiply,
        CompositeMode::HslHue => B::Hue,
        CompositeMode::HslSaturation => B::Saturation,
        CompositeMode::HslColor => B::Color,
        CompositeMode::HslLuminosity => B::Luminosity,
        _ => B::SourceOver,
    }
}

impl ColorPainter for Canvas<'_> {
    fn push_transform(&mut self, t: Transform) {
        let next = self.now().pre_concat(ts::Transform::from_row(t.xx, t.yx, t.xy, t.yy, t.dx, t.dy));
        self.transforms.push(next);
    }

    fn pop_transform(&mut self) {
        self.transforms.pop();
    }

    fn push_clip_glyph(&mut self, glyph_id: GlyphId /* check-app: allow skrifa's ColorPainter trait method, not an icon */) {
        let mut pen = Pen(ts::PathBuilder::new());
        let path = self.font.outline_glyphs().get(glyph_id).and_then(|g| g.draw(DrawSettings::unhinted(Size::unscaled(), LocationRef::default()), &mut pen).ok()).and_then(|_| pen.0.finish());
        self.clip(path);
    }

    fn push_clip_box(&mut self, b: skrifa::metrics::BoundingBox) {
        let path = ts::Rect::from_ltrb(b.x_min, b.y_min, b.x_max, b.y_max).map(ts::PathBuilder::from_rect);
        self.clip(path);
    }

    fn pop_clip(&mut self) {
        if self.clips.len() > 1 {
            self.clips.pop();
        }
    }

    fn fill(&mut self, brush: Brush<'_>) {
        let t = self.now();
        let shader = match brush {
            Brush::Solid { palette_index, alpha } => ts::Shader::SolidColor(self.color(palette_index, alpha)),
            Brush::LinearGradient { p0, p1, color_stops, extend } => {
                let stops = self.stops(color_stops);
                let first = stops.first().map(|_| self.color(color_stops[0].palette_index, color_stops[0].alpha)).unwrap_or(ts::Color::TRANSPARENT);
                ts::LinearGradient::new(ts::Point::from_xy(p0.x, p0.y), ts::Point::from_xy(p1.x, p1.y), stops, spread(extend), t).unwrap_or(ts::Shader::SolidColor(first))
            }
            Brush::RadialGradient { c0, r0, c1, r1, color_stops, extend } => {
                let stops = self.stops(color_stops);
                let first = stops.first().map(|_| self.color(color_stops[0].palette_index, color_stops[0].alpha)).unwrap_or(ts::Color::TRANSPARENT);
                ts::RadialGradient::new(ts::Point::from_xy(c0.x, c0.y), r0.max(0.0), ts::Point::from_xy(c1.x, c1.y), r1.max(0.0), stops, spread(extend), t).unwrap_or(ts::Shader::SolidColor(first))
            }
            Brush::SweepGradient { c0, start_angle, end_angle, color_stops, extend } => {
                let stops = self.stops(color_stops);
                let first = stops.first().map(|_| self.color(color_stops[0].palette_index, color_stops[0].alpha)).unwrap_or(ts::Color::TRANSPARENT);
                ts::SweepGradient::new(ts::Point::from_xy(c0.x, c0.y), start_angle, end_angle, stops, spread(extend), t).unwrap_or(ts::Shader::SolidColor(first))
            }
        };
        let paint = ts::Paint { shader, anti_alias: true, ..Default::default() };
        let full = ts::Rect::from_xywh(0.0, 0.0, self.px as f32, self.px as f32).unwrap_or(ts::Rect::from_xywh(0.0, 0.0, 1.0, 1.0).unwrap());
        let mask = self.clips.last().cloned().flatten();
        if let Some((pm, _)) = self.layers.last_mut() {
            pm.fill_rect(full, &paint, ts::Transform::identity(), mask.as_ref());
        }
    }

    fn push_layer(&mut self, mode: CompositeMode) {
        if let Some(pm) = ts::Pixmap::new(self.px, self.px) {
            self.layers.push((pm, mode));
        }
    }

    fn pop_layer(&mut self) {
        if self.layers.len() < 2 {
            return;
        }
        let Some((top, mode)) = self.layers.pop() else { return };
        if let Some((below, _)) = self.layers.last_mut() {
            below.draw_pixmap(0, 0, top.as_ref(), &ts::PixmapPaint { blend_mode: blend(mode), ..Default::default() }, ts::Transform::identity(), None);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_reaction_is_drawn_in_color_when_the_desktop_has_a_color_emoji_font() {
        let Some(img) = super::raster("👍", 48) else {
            eprintln!("no color emoji font here; reactions fall back to text");
            return;
        };
        let colored = img.pixels.iter().filter(|p| p.a() > 200 && (p.r() as i32 - p.b() as i32).abs() > 40).count();
        assert!(colored > 100, "the thumbs up has color: {colored} colored pixels");
    }
}
