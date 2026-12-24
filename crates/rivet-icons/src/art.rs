//! An app's own artwork, found where the desktop's icon themes keep it (the themes this one
//! inherits, never itself), or Rivet's own icon for the style, what its colors say (its main
//! color and the plate it's drawn on), and where on its canvas it's drawn.

use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};

use rivet_look::icons::IconTheme;
use rivet_look::style::Style;

use crate::colors::{Rgb, to_hsl};
use crate::svg::{self, Art};

/// The side, in pixels, a picture is looked at to learn its colors.
const LOOK_PX: u32 = 48;
/// The side a PNG is kept at.
const KEEP_PX: u32 = 128;
/// The side a picture is looked at to learn where it's drawn.
const BOUNDS_PX: u32 = 96;

/// What a picture's pixels say.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Colors {
    /// Its most colorful hue, as the picture shows it. None for a gray picture.
    pub main: Option<Rgb>,
    /// The color it's drawn on, when it's drawn on a plate of one color.
    pub plate: Option<Rgb>,
}

/// Where a picture is drawn on its square canvas, in parts of the canvas's side: the box round
/// what shows, and how far from that box's middle it reaches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub reach: f32,
}

impl Bounds {
    /// The whole canvas.
    pub const ALL: Bounds = Bounds { left: 0.0, top: 0.0, right: 1.0, bottom: 1.0, reach: std::f32::consts::FRAC_1_SQRT_2 };

    /// The box round the pixels that show (straight RGBA, `side` square): a faint shadow or
    /// glow doesn't count.
    pub fn of(rgba: &[u8], side: u32) -> Bounds {
        let side = side as usize;
        let shows = |x: usize, y: usize| rgba[(y * side + x) * 4 + 3] > 40;
        let (mut l, mut t, mut r, mut b) = (side, side, 0, 0);
        for y in 0..side {
            for x in 0..side {
                if shows(x, y) {
                    (l, t, r, b) = (l.min(x), t.min(y), r.max(x + 1), b.max(y + 1));
                }
            }
        }
        if l >= r || t >= b {
            return Bounds::ALL;
        }
        let k = side as f32;
        let (cx, cy) = ((l + r) as f32 / 2.0, (t + b) as f32 / 2.0);
        let mut reach2 = 0f32;
        for y in t..b {
            for x in l..r {
                if shows(x, y) {
                    let (dx, dy) = ((x as f32 + 0.5 - cx).abs() + 0.5, (y as f32 + 0.5 - cy).abs() + 0.5);
                    reach2 = reach2.max(dx * dx + dy * dy);
                }
            }
        }
        Bounds { left: l as f32 / k, top: t as f32 / k, right: r as f32 / k, bottom: b as f32 / k, reach: reach2.sqrt() / k }
    }

    /// The longer side of the box.
    pub fn span(&self) -> f32 {
        (self.right - self.left).max(self.bottom - self.top).max(1e-3)
    }
}

/// An app's picture, ready to place.
#[derive(Clone, Debug)]
pub struct Found {
    pub art: Art,
    pub colors: Colors,
    pub bounds: Bounds,
    /// How dark its darkest parts are and how light its lightest (0 to 1), leaving out the
    /// few darkest and lightest pixels.
    pub lightness: (f32, f32),
    /// It's drawn from pixels (a PNG), so recoloring it means drawing it again.
    pixels: Option<(Vec<u8>, u32)>,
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
        let bounds = svg::render_tree(&tree, BOUNDS_PX).map_or(Bounds::ALL, |p| Bounds::of(&svg::straight(&p), BOUNDS_PX));
        let px = svg::straight(&px);
        Some(Found { art, colors: look(&px, LOOK_PX), bounds, lightness: lightness(&px), pixels: None })
    }

    pub fn from_png(data: &[u8]) -> Option<Found> {
        let img = image::load_from_memory_with_format(data, image::ImageFormat::Png).ok()?.into_rgba8();
        let img = if img.width() > KEEP_PX || img.height() > KEEP_PX { image::imageops::resize(&img, KEEP_PX, KEEP_PX, image::imageops::FilterType::Triangle) } else { img };
        let side = img.width();
        let small = image::imageops::resize(&img, LOOK_PX, LOOK_PX, image::imageops::FilterType::Triangle);
        let colors = look(small.as_raw(), LOOK_PX);
        let art = svg::png_art(img.as_raw(), img.width(), img.height())?;
        let bounds = if img.width() == img.height() { Bounds::of(img.as_raw(), side) } else { Bounds::ALL };
        Some(Found { art, colors, bounds, lightness: lightness(small.as_raw()), pixels: Some((img.into_raw(), side)) })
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
}

/// The lightness of a picture's darkest and lightest parts (straight RGBA): the 5th and 95th
/// percentiles of the pixels that show.
pub fn lightness(rgba: &[u8]) -> (f32, f32) {
    let mut l: Vec<f32> = rgba.chunks(4).filter(|p| p[3] > 128).map(|p| crate::colors::luma([p[0], p[1], p[2]])).collect();
    if l.len() < 4 {
        return (0.0, 1.0);
    }
    l.sort_by(f32::total_cmp);
    let at = |q: f32| l[((l.len() - 1) as f32 * q).round() as usize];
    (at(0.05), at(0.95))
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
    }

    #[test]
    fn finds_where_a_picture_is_drawn() {
        // A disc of radius 16 at (40, 40), and a faint glow that doesn't count.
        let p = picture(96, |x, y| {
            let d = (x as f32 + 0.5 - 40.0).hypot(y as f32 + 0.5 - 40.0);
            if d < 16.0 {
                [200, 30, 30, 255]
            } else if d < 30.0 {
                [0, 0, 0, 20]
            } else {
                [0, 0, 0, 0]
            }
        });
        let b = Bounds::of(&p, 96);
        assert!((b.left - 24.0 / 96.0).abs() < 0.02 && (b.right - 56.0 / 96.0).abs() < 0.02, "{b:?}");
        assert!((b.span() - 32.0 / 96.0).abs() < 0.03 && (b.reach - 16.0 / 96.0).abs() < 0.02, "{b:?}");
        assert_eq!(Bounds::of(&picture(8, |_, _| [0; 4]), 8), Bounds::ALL);
    }

    #[test]
    fn a_gray_picture_on_nothing_has_neither() {
        let p = picture(48, |x, y| if (x as i32 - 24).pow(2) + (y as i32 - 24).pow(2) < 64 { [90, 90, 90, 255] } else { [0, 0, 0, 0] });
        assert_eq!(look(&p, 48), Colors { main: None, plate: None });
    }
}
