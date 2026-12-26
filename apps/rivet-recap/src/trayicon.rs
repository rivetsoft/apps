//! Recap's tray icon: a speech bubble with a meeting's notes in it, in the panel's ink, with a
//! red dot while it records and dots in place of the lines while it transcribes. The pictures
//! are the symbolic icons in `data/`, Retro's and Modern's (a thin line with a tone), drawn in
//! the desktop's style; a tray takes pixels, so the ink is chosen here for a light or a dark
//! panel.

use rivet_look::palette;
use rivet_xdg::tray;

pub const IDLE: &str = include_str!("../data/rivet-recap-symbolic.svg");
pub const RECORDING: &str = include_str!("../data/rivet-recap-recording-symbolic.svg");
pub const TRANSCRIBING: &str = include_str!("../data/rivet-recap-transcribing-symbolic.svg");
pub const IDLE_MODERN: &str = include_str!("../data/rivet-recap-modern-symbolic.svg");
pub const RECORDING_MODERN: &str = include_str!("../data/rivet-recap-recording-modern-symbolic.svg");
pub const TRANSCRIBING_MODERN: &str = include_str!("../data/rivet-recap-transcribing-modern-symbolic.svg");

/// The color the icons are drawn in, replaced by the panel's ink.
const DRAWN_IN: &str = "#222222"; // check-app: allow: tray pixels, not the window: the color the SVGs are drawn in

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shown {
    Idle,
    Recording,
    Transcribing,
}

impl Shown {
    fn source(self) -> &'static str {
        self.source_in(rivet_look::style::desktop())
    }

    /// The picture for a style.
    pub fn source_in(self, style: rivet_look::style::Style) -> &'static str {
        let (retro, modern) = match self {
            Shown::Idle => (IDLE, IDLE_MODERN),
            Shown::Recording => (RECORDING, RECORDING_MODERN),
            Shown::Transcribing => (TRANSCRIBING, TRANSCRIBING_MODERN),
        };
        // Retro alone has pictures of its own; Glass and Aged Beige draw Modern's, as the apps' icons do.
        if style == rivet_look::style::Style::Retro { retro } else { modern }
    }
}

/// The ink for a panel: light on a dark one, Rivet's ink on a light one.
pub fn ink(dark_panel: bool) -> &'static str {
    if dark_panel { "#f2eef0" } else { "#24121b" } // check-app: allow: tray pixels for the panel, drawn in another process with no egui visuals
}

/// The icon's SVG in the panel's ink.
pub fn svg(shown: Shown, dark_panel: bool) -> String {
    shown.source().replace(DRAWN_IN, ink(dark_panel))
}

/// The icon at `px` pixels, straight RGBA.
pub fn rgba(shown: Shown, dark_panel: bool, px: u32) -> Option<Vec<[u8; 4]>> {
    let img = rivet_look::icons::render_svg(svg(shown, dark_panel).as_bytes(), px)?;
    Some(img.pixels.iter().map(|p| p.to_srgba_unmultiplied()).collect())
}

/// The sizes a panel picks from.
pub fn pixmaps(shown: Shown, dark_panel: bool) -> tray::Pixmaps {
    [16u32, 22, 24, 32, 48, 64].into_iter().filter_map(|px| Some(tray::pixmap(px, &rgba(shown, dark_panel, px)?))).collect()
}

/// Whether the panel is dark: the desktop's colors (its header bar, else its window), else the
/// GTK settings' dark preference.
pub fn panel_dark() -> bool {
    let (pal, _) = palette::load();
    pal.and_then(|p| p.headerbar_bg.or(p.window_bg)).map(|c| palette::luminance(c) < 0.5).unwrap_or_else(palette::prefers_dark)
}

/// For checks: each state at 16, 22 and 24 px on a light and on a dark panel, at their size and
/// blown up eight times, as `tray-light.png` and `tray-dark.png` in `dir`.
pub fn shots(dir: &std::path::Path) -> Result<(), String> {
    use eframe::egui::{Color32, ColorImage};
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    const SIZES: [u32; 3] = [16, 22, 24];
    const ZOOM: usize = 8;
    const PAD: usize = 12;
    let states = [Shown::Idle, Shown::Recording, Shown::Transcribing];
    for dark in [false, true] {
        let panel = if dark { Color32::from_rgb(0x24, 0x1f, 0x22) } else { Color32::from_rgb(0xec, 0xe8, 0xea) }; // check-app: allow: a stand-in panel behind the tray icons on the --tray-icons contact sheet
        let cell = 24 * ZOOM + PAD;
        let (w, h) = (PAD + SIZES.len() * (cell + 24 + PAD), PAD + states.len() * cell);
        let mut img = ColorImage::filled([w, h], panel);
        for (row, shown) in states.into_iter().enumerate() {
            let mut x = PAD;
            for px in SIZES {
                let pixels = rgba(shown, dark, px).ok_or("couldn't draw the icon")?;
                let n = px as usize;
                let y0 = PAD + row * cell + (24 - n) * ZOOM / 2;
                for (i, p) in pixels.iter().enumerate() {
                    let (sx, sy) = (i % n, i / n);
                    let c = blend(panel, *p);
                    for dy in 0..ZOOM {
                        for dx in 0..ZOOM {
                            img[(x + sx * ZOOM + dx, y0 + sy * ZOOM + dy)] = c;
                        }
                    }
                    img[(x + 24 * ZOOM + PAD / 2 + sx, PAD + row * cell + (24 - n) / 2 + sy)] = c;
                }
                x += cell + 24 + PAD;
            }
        }
        rivet_kit::save_png(&dir.join(format!("tray-{}.png", if dark { "dark" } else { "light" })), &img)?;
    }
    Ok(())
}

fn blend(under: eframe::egui::Color32, [r, g, b, a]: [u8; 4]) -> eframe::egui::Color32 {
    let t = a as f32 / 255.0;
    let mix = |o: u8, n: u8| (o as f32 * (1.0 - t) + n as f32 * t).round() as u8;
    eframe::egui::Color32::from_rgb(mix(under.r(), r), mix(under.g(), g), mix(under.b(), b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_state_draws_in_the_panels_ink() {
        for shown in [Shown::Idle, Shown::Recording, Shown::Transcribing] {
            assert!(shown.source().contains(DRAWN_IN), "{shown:?} isn't drawn in the replaceable ink");
            for dark in [false, true] {
                let s = svg(shown, dark);
                assert!(!s.contains(DRAWN_IN) && s.contains(ink(dark)));
                let px = rgba(shown, dark, 16).unwrap();
                assert_eq!(px.len(), 256);
                assert!(px.iter().any(|p| p[3] > 200));
            }
        }
    }

    #[test]
    fn only_the_recording_icon_has_a_red_dot() {
        let red = |shown| rgba(shown, true, 24).unwrap().iter().any(|[r, g, b, a]| *a > 200 && *r > 200 && *g < 110 && *b < 110);
        assert!(red(Shown::Recording));
        assert!(!red(Shown::Idle) && !red(Shown::Transcribing));
        assert_ne!(rgba(Shown::Idle, true, 16), rgba(Shown::Transcribing, true, 16));
    }
}
