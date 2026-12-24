//! Dock rows of the theme: the same apps as a dock shows them, in each app style and shape, on a
//! dark and a light desktop, drawn in memory with rivet-kit's renderer.
//!
//! ```sh
//! cargo run -p rivet-icons --example dock -- OUT.png
//! ```
//!
//! `RIVET_ICONS_APPS=a,b,c` names the apps (icon names or paths); `RIVET_ICONS_INHERITS` the
//! themes their artwork comes from.

use eframe::egui::{self, Color32, Pos2, Rect, Vec2};
use rivet_icons::art::Finder;
use rivet_icons::colors::Colors;
use rivet_icons::drawn::Painter;
use rivet_icons::{AppStyle, Options, Resolved, Shape, Tiles, theme};
use rivet_look::style::Style;

const PX: u32 = 48;
const GAP: f32 = 10.0;
const LABEL: f32 = 230.0;

struct Row {
    label: String,
    dark: bool,
    icons: Vec<egui::ColorImage>,
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "dock.png".into());
    let apps: Vec<String> = std::env::var("RIVET_ICONS_APPS").ok().map(|v| v.split(',').map(String::from).collect()).unwrap_or_else(|| ["firefox", "rivet-files", "rivet-terminal", "rivet-edit", "rivet-notes", "mpv"].map(String::from).to_vec());
    let inherits: Vec<String> = std::env::var("RIVET_ICONS_INHERITS").ok().map(|v| v.split(',').map(String::from).collect()).unwrap_or_else(|| vec!["Adwaita".into()]);
    let mut rows = Vec::new();
    for (scheme, dark) in [("Rivet", true), ("One Light", false)] {
        let s = rivet_look::schemes::Scheme::by_name(scheme).expect("a scheme");
        let colors = Colors::from_palette(rivet_look::palette::from_css(&s.palette_css()).as_ref());
        let mut wanted: Vec<(String, Resolved)> = Vec::new();
        for style in Style::ALL.iter() {
            let base = Options::default().resolve(*style);
            wanted.push((format!("{}, Match style", style.name()), base));
            for apps in [AppStyle::Color, AppStyle::Tinted] {
                wanted.push((format!("{}, apps: {}", style.name(), apps.name()), Resolved { apps, ..base }));
            }
        }
        let modern = Options::default().resolve(Style::Modern);
        for shape in Shape::ALL {
            wanted.push((format!("Modern, {}", shape.name()), Resolved { shape: *shape, ..modern }));
        }
        wanted.push(("Modern, logo tiles".into(), Resolved { tiles: Tiles::Logo, ..modern }));
        wanted.push(("Modern, ring tiles".into(), Resolved { tiles: Tiles::Ring, ..modern }));
        for (label, r) in wanted {
            let mut finder = Finder::new(&inherits, r.style);
            let p = Painter::new(colors, r);
            let icons = apps.iter().map(|n| rivet_look::icons::render_svg(theme::preview(&mut finder, &p, n).as_bytes(), PX).unwrap_or_else(|| egui::ColorImage::filled([PX as usize; 2], Color32::RED))).collect();
            rows.push(Row { label: format!("{label}, {}", if dark { "dark" } else { "light" }), dark, icons });
        }
    }

    let n = apps.len() as f32;
    let width = LABEL + n * (PX as f32 + GAP) + 30.0;
    let step = PX as f32 + 26.0;
    let height = 20.0 + rows.len() as f32 * step;
    let ctx = egui::Context::default();
    let mut textures = rivet_kit::soft::Textures::default();
    let mut handles: Vec<Vec<egui::TextureHandle>> = Vec::new();
    let mut image = None;
    for frame in 0..3 {
        let raw = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(width, height))), max_texture_side: Some(8192), ..Default::default() };
        let mut o = ctx.run_ui(raw, |ui| {
            if handles.is_empty() {
                handles = rows.iter().enumerate().map(|(i, r)| r.icons.iter().enumerate().map(|(j, img)| ui.ctx().load_texture(format!("i{i}-{j}"), img.clone(), egui::TextureOptions::LINEAR)).collect()).collect();
            }
            let painter = ui.painter();
            painter.rect_filled(Rect::from_min_size(Pos2::ZERO, Vec2::new(width, height)), 0.0, Color32::from_rgb(0x30, 0x2a, 0x30));
            for (i, (r, tex)) in rows.iter().zip(&handles).enumerate() {
                let y = 10.0 + i as f32 * step;
                let (wall, bar, fg) = if r.dark { (Color32::from_rgb(0x1c, 0x16, 0x1b), Color32::from_rgba_unmultiplied(0x3a, 0x30, 0x36, 230), Color32::from_gray(225)) } else { (Color32::from_rgb(0xc9, 0xd6, 0xe3), Color32::from_rgba_unmultiplied(0xf4, 0xf6, 0xfa, 200), Color32::from_gray(30)) };
                painter.rect_filled(Rect::from_min_size(Pos2::new(0.0, y - 10.0), Vec2::new(width, step)), 0.0, wall);
                painter.text(Pos2::new(12.0, y + PX as f32 / 2.0 + 3.0), egui::Align2::LEFT_CENTER, &r.label, egui::FontId::proportional(13.0), fg);
                painter.rect_filled(Rect::from_min_size(Pos2::new(LABEL - 8.0, y - 3.0), Vec2::new(n * (PX as f32 + GAP) + 6.0, PX as f32 + 12.0)), 14.0, bar);
                for (j, t) in tex.iter().enumerate() {
                    let at = Rect::from_min_size(Pos2::new(LABEL + j as f32 * (PX as f32 + GAP), y + 3.0), Vec2::splat(PX as f32));
                    painter.image(t.id(), at, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                }
            }
        });
        let mut delta = std::mem::take(&mut o.textures_delta);
        textures.update(&delta);
        delta.clear();
        if frame == 2 {
            let prims = ctx.tessellate(o.shapes, o.pixels_per_point);
            image = Some(rivet_kit::soft::render(&prims, &textures, [width as usize, height as usize], [0.0, 0.0, 0.0, 1.0]));
        }
    }
    rivet_kit::save_png(std::path::Path::new(&out), &image.expect("drawn")).expect("saved");
    println!("{out}");
}
