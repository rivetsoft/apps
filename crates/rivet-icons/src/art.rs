//! An app's own artwork, found where the desktop's icon themes keep it (the themes this one
//! inherits, never itself), or Rivet's own icon for the style, and what its colors say: its main
//! color, the plate it's drawn on, and a one-color glyph of it.

use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};

use rivet_look::icons::IconTheme;
use rivet_look::style::Style;

use crate::colors::{Rgb, to_hsl};
use crate::svg::{self, Art};

/// The side, in pixels, a picture is looked at to learn its colors.
const LOOK_PX: u32 = 48;
/// The side a PNG is kept at, and a glyph made from pixels drawn at.
const KEEP_PX: u32 = 128;

/// What a picture's pixels say.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Colors {
    /// Its most colorful hue, as the picture shows it. None for a gray picture.
    pub main: Option<Rgb>,
    /// The color it's drawn on, when it's drawn on a plate of one color.
    pub plate: Option<Rgb>,
}

/// An app's picture, ready to place.
#[derive(Clone, Debug)]
pub struct Found {
    pub art: Art,
    pub colors: Colors,
    /// It's drawn from pixels (a PNG), so recoloring it means drawing it again.
    pixels: Option<(Vec<u8>, u32)>,
    /// The vector picture, for drawing a glyph from.
    source: Option<Vec<u8>>,
}

static NEXT: AtomicU32 = AtomicU32::new(0);

/// A prefix no other picture in this program has, for a picture's ids.
fn prefix() -> String {
    format!("r{}-", NEXT.fetch_add(1, Ordering::Relaxed))
}

impl Found {
    pub fn from_svg(data: &[u8]) -> Option<Found> {
        let tree = resvg::usvg::Tree::from_data(data, &svg::options()).ok()?;
        let px = svg::render_tree(&tree, LOOK_PX)?;
        let art = svg::art(data, &prefix())?;
        Some(Found { art, colors: look(&svg::straight(&px), LOOK_PX), pixels: None, source: Some(data.to_vec()) })
    }

    pub fn from_png(data: &[u8]) -> Option<Found> {
        let img = image::load_from_memory_with_format(data, image::ImageFormat::Png).ok()?.into_rgba8();
        let img = if img.width() > KEEP_PX || img.height() > KEEP_PX { image::imageops::resize(&img, KEEP_PX, KEEP_PX, image::imageops::FilterType::Triangle) } else { img };
        let side = img.width();
        let small = image::imageops::resize(&img, LOOK_PX, LOOK_PX, image::imageops::FilterType::Triangle);
        let colors = look(small.as_raw(), LOOK_PX);
        let art = svg::png_art(img.as_raw(), img.width(), img.height())?;
        Some(Found { art, colors, pixels: Some((img.into_raw(), side)), source: None })
    }

    pub fn open(path: &Path) -> Option<Found> {
        let ext = path.extension()?.to_str()?.to_ascii_lowercase();
        // A picture over 2 MB is no icon worth framing.
        if std::fs::metadata(path).ok()?.len() > 2 << 20 {
            return None;
        }
        let data = std::fs::read(path).ok()?;
        match ext.as_str() {
            "svg" | "svgz" => Found::from_svg(&data),
            "png" => Found::from_png(&data),
            _ => None,
        }
    }

    /// The picture with each color changed by `f`.
    pub fn recolored(&self, f: impl Fn(Rgb) -> Rgb) -> Option<Art> {
        match &self.pixels {
            None => Some(self.art.recolored(f)),
            Some((rgba, side)) => {
                let out: Vec<u8> = rgba
                    .chunks(4)
                    .flat_map(|p| {
                        let [r, g, b] = f([p[0], p[1], p[2]]);
                        [r, g, b, p[3]]
                    })
                    .collect();
                svg::png_art(&out, *side, rgba.len() as u32 / 4 / side)
            }
        }
    }

    /// The picture as a glyph of one color: its shape without the plate it's drawn on.
    pub fn glyph(&self, color: Rgb) -> Option<Art> {
        let (rgba, side) = match (&self.pixels, &self.source) {
            (Some((rgba, side)), _) => (rgba.clone(), *side),
            (None, Some(data)) => (svg::straight(&svg::render(data, KEEP_PX)?), KEEP_PX),
            _ => return None,
        };
        let alpha = glyph_alpha(&rgba, self.colors.plate);
        let out: Vec<u8> = alpha.iter().flat_map(|a| [color[0], color[1], color[2], *a]).collect();
        svg::png_art(&out, side, alpha.len() as u32 / side)
    }
}

/// How much of each pixel is glyph: all that isn't the plate's color, or the whole shape when
/// there's no plate.
fn glyph_alpha(rgba: &[u8], plate: Option<Rgb>) -> Vec<u8> {
    rgba.chunks(4)
        .map(|p| {
            let a = p[3] as f32;
            let part = match plate {
                Some(c) => ((dist([p[0], p[1], p[2]], c) - 50.0) / 40.0).clamp(0.0, 1.0),
                None => 1.0,
            };
            (a * part).round() as u8
        })
        .collect()
}

fn dist(a: Rgb, b: Rgb) -> f32 {
    let d = |i: usize| a[i] as f32 - b[i] as f32;
    (d(0) * d(0) + d(1) * d(1) + d(2) * d(2)).sqrt()
}

/// What a picture's pixels (straight RGBA, `side` square) say about its colors.
pub fn look(rgba: &[u8], side: u32) -> Colors {
    let side = side as usize;
    let px = |x: usize, y: usize| {
        let i = (y * side + x) * 4;
        ([rgba[i], rgba[i + 1], rgba[i + 2]], rgba[i + 3])
    };
    // The main color: the hue with the most color in it, weighted by how much each pixel has.
    const BINS: usize = 24;
    let mut weight = [0f32; BINS];
    let mut sum = [[0f32; 3]; BINS];
    let mut solid = 0usize;
    for y in 0..side {
        for x in 0..side {
            let (c, a) = px(x, y);
            if a < 128 {
                continue;
            }
            solid += 1;
            let (h, s, l) = to_hsl(c);
            let chroma = s * (1.0 - (2.0 * l - 1.0).abs());
            if chroma < 0.12 {
                continue;
            }
            let b = ((h * BINS as f32) as usize).min(BINS - 1);
            weight[b] += chroma;
            for i in 0..3 {
                sum[b][i] += c[i] as f32 * chroma;
            }
        }
    }
    let total: f32 = weight.iter().sum();
    let main = (solid > 0 && total / solid as f32 > 0.06).then(|| {
        let best = (0..BINS).max_by(|a, b| weight[*a].total_cmp(&weight[*b])).unwrap_or(0);
        let w = weight[best].max(1e-3);
        sum[best].map(|v| (v / w).round().clamp(0.0, 255.0) as u8)
    });
    // The plate: a picture mostly covered, whose edge is all one color.
    let mut edge: Vec<Rgb> = Vec::new();
    let step = (side / 16).max(1);
    for i in (side / 4..side - side / 4).step_by(step) {
        let row: Vec<usize> = (0..side).filter(|&x| px(x, i).1 > 200).collect();
        let col: Vec<usize> = (0..side).filter(|&y| px(i, y).1 > 200).collect();
        if let (Some(&a), Some(&b)) = (row.first(), row.last()) {
            edge.push(px((a + 2).min(side - 1), i).0);
            edge.push(px(b.saturating_sub(2), i).0);
        }
        if let (Some(&a), Some(&b)) = (col.first(), col.last()) {
            edge.push(px(i, (a + 2).min(side - 1)).0);
            edge.push(px(i, b.saturating_sub(2)).0);
        }
    }
    let covered = solid as f32 / (side * side) as f32;
    let mean_of = |cs: &[Rgb]| -> Rgb { std::array::from_fn(|i| (cs.iter().map(|c| c[i] as f32).sum::<f32>() / cs.len().max(1) as f32).round() as u8) };
    let by_edge = (covered > 0.3 && edge.len() >= 8)
        .then(|| {
            let mean = mean_of(&edge);
            let near = edge.iter().filter(|c| dist(**c, mean) < 36.0).count();
            (near as f32 / edge.len() as f32 > 0.8).then_some(mean)
        })
        .flatten();
    // Else the color most of the shape is, give or take a gradient: a plate whose edge is drawn
    // in another color (a rim, a shadow).
    let plate = by_edge.or_else(|| {
        if covered < 0.3 {
            return None;
        }
        let mut bins = std::collections::HashMap::<u16, Vec<Rgb>>::new();
        for y in 0..side {
            for x in 0..side {
                let (c, a) = px(x, y);
                if a > 200 {
                    bins.entry(((c[0] as u16 >> 5) << 6) | ((c[1] as u16 >> 5) << 3) | (c[2] as u16 >> 5)).or_default().push(c);
                }
            }
        }
        let (_, top) = bins.iter().max_by_key(|(_, v)| v.len())?;
        let center = mean_of(top);
        let all: Vec<Rgb> = bins.values().flatten().copied().collect();
        let near: Vec<Rgb> = all.iter().copied().filter(|c| dist(*c, center) < 48.0).collect();
        (near.len() as f32 / solid.max(1) as f32 > 0.4).then(|| mean_of(&near))
    });
    Colors { main, plate }
}

/// Finds apps' pictures in the desktop's icon themes. One per thread: each keeps what it found.
pub struct Finder {
    theme: IconTheme,
    style: Style,
}

impl Finder {
    /// Looking in `inherits` (the first theme, and what it inherits, then Adwaita and hicolor),
    /// with Rivet's own icons drawn for `style`.
    pub fn new(inherits: &[String], style: Style) -> Finder {
        let first = inherits.iter().find(|n| *n != crate::FOLDER).map_or("hicolor", |n| n.as_str());
        Finder { theme: IconTheme::new(first), style }
    }

    /// An app's picture by its icon's name or path.
    pub fn app(&mut self, icon: &str) -> Option<Found> {
        if let Some(own) = rivet_look::app_icon::known(icon) {
            return Found::from_svg(own.svg(self.style).as_bytes());
        }
        if icon.starts_with('/') {
            return Found::open(Path::new(icon));
        }
        let (_, path) = self.theme.find(&[icon], 128)?;
        Found::open(&path)
    }

    /// An app's symbolic icon, where it or a theme has one.
    pub fn symbolic(&mut self, icon: &str) -> Option<Art> {
        if icon.starts_with('/') || icon.is_empty() {
            return None;
        }
        let name = format!("{icon}-symbolic");
        let (_, path) = self.theme.find(&[&name], 128)?;
        let data = std::fs::read(&path).ok()?;
        svg::art(&data, &prefix())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(side: u32, f: impl Fn(u32, u32) -> [u8; 4]) -> Vec<u8> {
        (0..side * side).flat_map(|i| f(i % side, i / side)).collect()
    }

    #[test]
    fn finds_the_plate_and_the_main_color() {
        // A white mark on a blue plate.
        let p = picture(48, |x, y| if (20..28).contains(&x) && (10..38).contains(&y) { [255, 255, 255, 255] } else { [0x20, 0x60, 0xe0, 255] });
        let c = look(&p, 48);
        assert_eq!(c.plate, Some([0x20, 0x60, 0xe0]));
        assert!(c.main.is_some_and(|m| m[2] > m[0]));
        let alpha = glyph_alpha(&p, c.plate);
        assert_eq!(alpha[(20 * 48 + 22) * 4 / 4], 255, "the mark stays");
        assert_eq!(alpha[0], 0, "the plate goes");
    }

    #[test]
    fn a_gray_picture_on_nothing_has_neither() {
        let p = picture(48, |x, y| if (x as i32 - 24).pow(2) + (y as i32 - 24).pow(2) < 64 { [90, 90, 90, 255] } else { [0, 0, 0, 0] });
        assert_eq!(look(&p, 48), Colors { main: None, plate: None });
    }
}
