//! The colors the theme is painted in, from the desktop's live palette (`rivet_look::palette`:
//! a scheme or accent chosen in Rivet Shell, or the colors matugen and other generators make
//! from the wallpaper), and the small color arithmetic the drawing needs.

use rivet_look::palette;

/// Red, green and blue.
pub type Rgb = [u8; 3];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colors {
    pub accent: Rgb,
    /// Text on the accent.
    pub on_accent: Rgb,
    /// The window's background, and its text.
    pub surface: Rgb,
    pub on_surface: Rgb,
    pub secondary: Rgb,
    pub tertiary: Rgb,
    pub dark: bool,
}

fn rgb(c: eframe::egui::Color32) -> Rgb {
    [c.r(), c.g(), c.b()]
}

impl Colors {
    /// The desktop's colors now: its palette where there is one, else Rivet's first accent on
    /// the usual gray, light or dark as the desktop asks.
    pub fn desktop() -> Colors {
        let (pal, _) = palette::load();
        Colors::from_palette(pal.as_ref())
    }

    pub fn from_palette(pal: Option<&palette::Palette>) -> Colors {
        use eframe::egui::Color32;
        let dark = pal.map_or_else(palette::prefers_dark, |p| p.is_dark());
        let [r, g, b] = rivet_look::theme::ACCENTS[0].0;
        let accent = pal.and_then(|p| p.accent).unwrap_or(Color32::from_rgb(r, g, b));
        let [sr, sg, sb] = rivet_look::theme::SURFACES[if dark { 0 } else { 1 }];
        let surface = pal.and_then(|p| p.window_bg.or(p.view_bg)).unwrap_or(Color32::from_rgb(sr, sg, sb));
        let on_surface = pal.and_then(|p| p.window_fg.or(p.view_fg)).unwrap_or(if dark { Color32::from_gray(0xd6) } else { Color32::from_gray(0x2a) });
        let on_accent = pal.and_then(|p| p.accent_fg).unwrap_or_else(|| palette::on_fill(accent));
        let made = palette::made_roles(accent);
        Colors { accent: rgb(accent), on_accent: rgb(on_accent), surface: rgb(surface), on_surface: rgb(on_surface), secondary: rgb(pal.and_then(|p| p.secondary).unwrap_or(made.0)), tertiary: rgb(pal.and_then(|p| p.tertiary).unwrap_or(made.1)), dark }
    }

    /// A short text that differs whenever the colors do.
    pub fn key(&self) -> String {
        [self.accent, self.on_accent, self.surface, self.on_surface, self.secondary, self.tertiary].iter().map(|c| hex(*c)).collect::<Vec<_>>().join("") + if self.dark { "d" } else { "l" }
    }

    /// A tile's quiet color: a step from the surface toward its text.
    pub fn quiet(&self) -> Rgb {
        mix(self.surface, self.on_surface, if self.dark { 0.14 } else { 0.07 })
    }
}

/// `#rrggbb`.
pub fn hex(c: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

pub fn parse_hex(v: &str) -> Option<Rgb> {
    let v = v.trim().trim_start_matches('#');
    let n = (v.len() == 6).then(|| u32::from_str_radix(v, 16).ok()).flatten()?;
    Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}

/// `a` moved `t` of the way to `b`.
pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round().clamp(0.0, 255.0) as u8)
}

pub const WHITE: Rgb = [255, 255, 255];
pub const BLACK: Rgb = [0, 0, 0];

/// Lighter by `t` (toward white), or darker for a negative `t`.
pub fn shade(c: Rgb, t: f32) -> Rgb {
    if t >= 0.0 { mix(c, WHITE, t) } else { mix(c, BLACK, -t) }
}

/// Perceived lightness from 0 to 1.
pub fn luma(c: Rgb) -> f32 {
    (0.2126 * c[0] as f32 + 0.7152 * c[1] as f32 + 0.0722 * c[2] as f32) / 255.0
}

/// WCAG's relative luminance.
fn luminance(c: Rgb) -> f32 {
    let l = |v: u8| {
        let v = v as f32 / 255.0;
        if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * l(c[0]) + 0.7152 * l(c[1]) + 0.0722 * l(c[2])
}

pub fn contrast(a: Rgb, b: Rgb) -> f32 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// White or near-black, whichever reads better on `fill`.
pub fn on(fill: Rgb) -> Rgb {
    let ink = [0x1b, 0x1b, 0x1f];
    if contrast(WHITE, fill) >= contrast(ink, fill) { WHITE } else { ink }
}

/// Hue (0 to 1), saturation and lightness.
pub fn to_hsl(c: Rgb) -> (f32, f32, f32) {
    let [r, g, b] = c.map(|v| v as f32 / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let l = (max + min) / 2.0;
    if max - min < 1e-6 {
        return (0.0, 0.0, l);
    }
    let d = max - min;
    let s = if l > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };
    let h = if max == r {
        (g - b) / d + if g < b { 6.0 } else { 0.0 }
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    (h / 6.0, s, l)
}

pub fn from_hsl(h: f32, s: f32, l: f32) -> Rgb {
    let (s, l) = (s.clamp(0.0, 1.0), l.clamp(0.0, 1.0));
    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;
    let f = |t: f32| {
        let t = t.rem_euclid(1.0);
        let v = if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        };
        (v * 255.0).round().clamp(0.0, 255.0) as u8
    };
    [f(h + 1.0 / 3.0), f(h), f(h - 1.0 / 3.0)]
}

/// A hue at the accent's strength: what a folder variant or a file type is painted in, so it
/// sits with the theme whatever the theme is.
pub fn in_tune(hue: f32, accent: Rgb) -> Rgb {
    let (_, s, l) = to_hsl(accent);
    from_hsl(hue, s.clamp(0.45, 0.8), l.clamp(0.42, 0.62))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hsl_round_trips() {
        for c in [[0xe6, 0x61, 0x00], [0x35, 0x84, 0xe4], [0x2e, 0xc2, 0x7e], [0x80, 0x80, 0x80]] {
            let (h, s, l) = to_hsl(c);
            let back = from_hsl(h, s, l);
            assert!(back.iter().zip(c).all(|(a, b)| (*a as i32 - b as i32).abs() <= 1), "{c:?} came back as {back:?}");
        }
    }

    #[test]
    fn text_reads_on_its_fill() {
        assert_eq!(on([0x10, 0x20, 0x40]), WHITE);
        assert_ne!(on([0xf6, 0xf5, 0xf4]), WHITE);
        assert_eq!(parse_hex("#e66100"), Some([0xe6, 0x61, 0x00]));
    }
}
