//! What a compositor draws behind a Glass surface, for screenshots: a picture blurred as
//! Softcore's blur does it (shrunk by halves and grown back, each step smearing a little), its
//! colors raised a little and its lightness squeezed into Glass's band (`rivet_look::glass`).
//! Nothing here runs in a real session; there the compositor does it.

use eframe::egui::{Color32, ColorImage};

/// Each pixel the mean of a 2×2 block.
fn halve(img: &ColorImage) -> ColorImage {
    let [w, h] = img.size;
    let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
    let mut px = Vec::with_capacity(nw * nh);
    for y in 0..nh {
        for x in 0..nw {
            let mut s = [0u32; 4];
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let c = img.pixels[(y * 2 + dy).min(h - 1) * w + (x * 2 + dx).min(w - 1)];
                for (i, v) in [c.r(), c.g(), c.b(), c.a()].into_iter().enumerate() {
                    s[i] += v as u32;
                }
            }
            px.push(Color32::from_rgba_premultiplied((s[0] / 4) as u8, (s[1] / 4) as u8, (s[2] / 4) as u8, (s[3] / 4) as u8));
        }
    }
    ColorImage::new([nw, nh], px)
}

/// A 3×3 box smear, `n` times.
fn smear(img: &mut ColorImage, n: usize) {
    let [w, h] = img.size;
    for _ in 0..n {
        let src = img.pixels.clone();
        for y in 0..h {
            for x in 0..w {
                let mut s = [0u32; 4];
                let mut k = 0;
                for dy in -1i32..=1 {
                    for dx in -1i32..=1 {
                        let (xx, yy) = ((x as i32 + dx).clamp(0, w as i32 - 1) as usize, (y as i32 + dy).clamp(0, h as i32 - 1) as usize);
                        let c = src[yy * w + xx];
                        for (i, v) in [c.r(), c.g(), c.b(), c.a()].into_iter().enumerate() {
                            s[i] += v as u32;
                        }
                        k += 1;
                    }
                }
                img.pixels[y * w + x] = Color32::from_rgba_premultiplied((s[0] / k) as u8, (s[1] / k) as u8, (s[2] / k) as u8, (s[3] / k) as u8);
            }
        }
    }
}

/// Bilinear sample of `img` at (u, v) in 0..1.
fn sample(img: &ColorImage, u: f32, v: f32) -> [f32; 3] {
    let [w, h] = img.size;
    let (x, y) = ((u * w as f32 - 0.5).clamp(0.0, (w - 1) as f32), (v * h as f32 - 0.5).clamp(0.0, (h - 1) as f32));
    let (x0, y0) = (x.floor() as usize, y.floor() as usize);
    let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
    let (fx, fy) = (x - x0 as f32, y - y0 as f32);
    let at = |xx: usize, yy: usize| {
        let c = img.pixels[yy * w + xx];
        [c.r() as f32, c.g() as f32, c.b() as f32]
    };
    let (a, b, c, d) = (at(x0, y0), at(x1, y0), at(x0, y1), at(x1, y1));
    [0, 1, 2].map(|i| (a[i] * (1.0 - fx) + b[i] * fx) * (1.0 - fy) + (c[i] * (1.0 - fx) + d[i] * fx) * fy)
}

/// `img` blurred at `strength` (1 to 10, as Softcore's), the same size.
pub fn blur(img: &ColorImage, strength: u8) -> ColorImage {
    let s = strength.clamp(1, 10) as usize;
    let halvings = 1 + s / 2;
    let mut small = img.clone();
    for _ in 0..halvings {
        small = halve(&small);
    }
    smear(&mut small, 1 + s % 2 * 2);
    let [w, h] = img.size;
    let px = (0..w * h)
        .map(|i| {
            let (x, y) = (i % w, i / w);
            let [r, g, b] = sample(&small, (x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32);
            Color32::from_rgb(r as u8, g as u8, b as u8)
        })
        .collect();
    ColorImage::new([w, h], px)
}

/// `img` with its saturation raised by `sat` and its lightness squeezed into `band` (0 to 1).
pub fn band(img: &ColorImage, band: (f32, f32), sat: f32) -> ColorImage {
    let px = img
        .pixels
        .iter()
        .map(|c| {
            let [r, g, b] = [c.r(), c.g(), c.b()].map(|v| v as f32 / 255.0);
            let l = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            let [r, g, b] = [r, g, b].map(|v| (l + (v - l) * sat).clamp(0.0, 1.0));
            let nl = band.0 + l * (band.1 - band.0);
            let k = if l > 0.0 { nl / l } else { 0.0 };
            let [r, g, b] = [r, g, b].map(|v| if l > 0.0 { (v * k).clamp(0.0, 1.0) } else { nl });
            Color32::from_rgb((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8)
        })
        .collect();
    ColorImage::new(img.size, px)
}

/// A picture scaled to cover `size` (its middle kept), as a wallpaper is shown.
pub fn cover(img: &ColorImage, size: [usize; 2]) -> ColorImage {
    let [tw, th] = img.size.map(|v| v as f32);
    let [w, h] = size;
    let (sx, sy) = if tw / th > w as f32 / h as f32 { (w as f32 / h as f32 * th / tw, 1.0) } else { (1.0, h as f32 / w as f32 * tw / th) };
    let px = (0..w * h)
        .map(|i| {
            let (x, y) = (i % w, i / w);
            let u = 0.5 + ((x as f32 + 0.5) / w as f32 - 0.5) * sx;
            let v = 0.5 + ((y as f32 + 0.5) / h as f32 - 0.5) * sy;
            let [r, g, b] = sample(img, u, v);
            Color32::from_rgb(r as u8, g as u8, b as u8)
        })
        .collect();
    ColorImage::new(size, px)
}

/// The part of `img` at `at`, `size` big (what is outside it is black).
pub fn crop(img: &ColorImage, at: [usize; 2], size: [usize; 2]) -> ColorImage {
    let [w, h] = img.size;
    let px = (0..size[0] * size[1])
        .map(|i| {
            let (x, y) = (at[0] + i % size[0], at[1] + i / size[0]);
            if x < w && y < h { img.pixels[y * w + x] } else { Color32::BLACK }
        })
        .collect();
    ColorImage::new(size, px)
}

/// The backdrop for a glass surface over `wall`: blurred, raised and banded for a dark or light
/// surface, as Softcore would draw it (`banded` false: a compositor that only blurs).
pub fn glass_backdrop(wall: &ColorImage, strength: u8, dark: bool, banded: bool, wallpaper_tint: bool) -> ColorImage {
    // RIVET_GLASS_NOBLUR=1: a compositor that shows what is behind without blurring it.
    let b = if std::env::var("RIVET_GLASS_NOBLUR").as_deref() == Ok("1") { wall.clone() } else { blur(wall, strength) };
    let sat = if wallpaper_tint { 1.6 } else { 1.15 };
    let range = if !banded {
        (0.0, 1.0)
    } else if dark {
        rivet_look::glass::BAND_DARK
    } else {
        rivet_look::glass::BAND_LIGHT
    };
    band(&b, range, sat)
}

/// A PNG file as an image.
pub fn load(path: &std::path::Path) -> Option<ColorImage> {
    let img = image::open(path).ok()?.into_rgba8();
    Some(ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw()))
}
