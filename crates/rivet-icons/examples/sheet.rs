//! A comparison sheet of the theme: the same apps, folders and files in each shape, finish,
//! tile color, app style and folder style, drawn in memory with rivet-kit's renderer.
//!
//! ```sh
//! cargo run -p rivet-icons --example sheet -- OUT.png [modern|retro|glass] [SCHEME]
//! ```
//!
//! SCHEME is one of rivet-look's schemes (`Nord`, `Gruvbox Light`…); without one, the desktop's
//! colors. `RIVET_ICONS_APPS=a,b,c` names the apps shown; `RIVET_ICONS_INHERITS` the themes their
//! artwork comes from (Adwaita, so each app's own).

use eframe::egui::{self, Color32, Pos2, Rect, Vec2};
use rivet_icons::art::Finder;
use rivet_icons::colors::Colors;
use rivet_icons::drawn::Painter;
use rivet_icons::{AppStyle, Finish, Folders, Options, Resolved, Shape, Tiles, theme};
use rivet_look::style::Style;

const PX: u32 = 56;

struct Row {
    label: String,
    icons: Vec<egui::ColorImage>,
}

fn draw(svg: &str) -> egui::ColorImage {
    rivet_look::icons::render_svg(svg.as_bytes(), PX).unwrap_or_else(|| egui::ColorImage::filled([PX as usize; 2], Color32::RED))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.first().cloned().unwrap_or_else(|| "sheet.png".into());
    let style = args.get(1).and_then(|s| Style::parse(s)).unwrap_or_else(rivet_look::style::desktop);
    let scheme = args.get(2).and_then(|n| rivet_look::schemes::Scheme::by_name(n));
    let colors = match scheme {
        Some(s) => Colors::from_palette(rivet_look::palette::from_css(&s.palette_css()).as_ref()),
        None => Colors::desktop(),
    };
    let apps: Vec<String> = std::env::var("RIVET_ICONS_APPS").ok().map(|v| v.split(',').map(String::from).collect()).unwrap_or_else(|| ["rivet-files", "rivet-terminal", "kitty", "mpv", "org.ladybird.Ladybird", "syncthing"].map(String::from).to_vec());
    let inherits: Vec<String> = std::env::var("RIVET_ICONS_INHERITS").ok().map(|v| v.split(',').map(String::from).collect()).unwrap_or_else(|| vec!["Adwaita".into()]);
    let base = Options::default().resolve(style);
    let mut finder = Finder::new(&inherits, style);
    let mut row = |label: String, r: Resolved, names: &[&str]| {
        let p = Painter::new(colors, r);
        Row { label, icons: names.iter().map(|n| draw(&theme::preview(&mut finder, &p, n))).collect() }
    };
    let app_names: Vec<&str> = apps.iter().map(String::as_str).collect();
    let mut with_folder = app_names.clone();
    with_folder.extend(["folder", "user-home", "folder-download"]);
    let mut rows = Vec::new();
    rows.push(row(format!("{} as it comes", style.name()), base, &with_folder));
    for &shape in Shape::ALL {
        rows.push(row(format!("Shape: {}", shape.name()), Resolved { shape, ..base }, &with_folder));
    }
    for &finish in Finish::ALL {
        rows.push(row(format!("Finish: {}", finish.name()), Resolved { finish, ..base }, &with_folder));
    }
    for strength in [0.0, 1.0] {
        rows.push(row(format!("Strength: {}%", (strength * 100.0) as u32), Resolved { strength, ..base }, &with_folder));
    }
    for &tiles in Tiles::ALL {
        rows.push(row(format!("Tiles: {}", tiles.name()), Resolved { tiles, apps: AppStyle::Color, ..base }, &app_names));
    }
    for &apps in AppStyle::ALL {
        rows.push(row(format!("Apps: {}", apps.name()), Resolved { apps, ..base }, &app_names));
    }
    let places = ["folder", "folder-open", "user-home", "user-desktop", "folder-documents", "folder-download", "folder-music", "folder-pictures", "folder-videos", "user-trash", "user-trash-full"];
    let files = ["text-x-generic", "application-pdf", "image-x-generic", "audio-x-generic", "video-x-generic", "package-x-generic", "text-x-source", "text-x-script", "x-office-spreadsheet", "x-office-presentation", "font-x-generic"];
    for &folders in Folders::ALL {
        rows.push(row(format!("Folders: {}", folders.name()), Resolved { folders, ..base }, &places));
        rows.push(row(format!("Files: {}", folders.name()), Resolved { folders, ..base }, &files));
    }
    let p = Painter::new(colors, base);
    let variants: Vec<egui::ColorImage> = rivet_icons::drawn::FOLDER_COLORS
        .iter()
        .filter(|(n, _)| *n != "gray")
        .map(|(_, hue)| {
            let fill = hue.map(|h| rivet_icons::colors::in_tune(h, colors.accent)).unwrap_or(colors.quiet());
            draw(&p.place(rivet_icons::drawn::Place::Folder(None), Some(fill)))
        })
        .collect();
    rows.push(Row { label: "Folder colors".into(), icons: variants });

    let width = 170.0 + 12.0 * (PX as f32 + 10.0);
    let height = 60.0 + rows.len() as f32 * (PX as f32 + 10.0);
    let bg = Color32::from_rgb(colors.surface[0], colors.surface[1], colors.surface[2]);
    let fg = Color32::from_rgb(colors.on_surface[0], colors.on_surface[1], colors.on_surface[2]);
    let ctx = egui::Context::default();
    let mut textures = rivet_kit::soft::Textures::default();
    let mut handles: Vec<Vec<egui::TextureHandle>> = Vec::new();
    let title = format!("Rivet Dynamic: {} style, {}", style.name(), scheme.map_or("the desktop's colors", |s| s.name));
    let mut image = None;
    for frame in 0..3 {
        let raw = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(width, height))), max_texture_side: Some(8192), ..Default::default() };
        let mut out = ctx.run_ui(raw, |ui| {
            if handles.is_empty() {
                handles = rows.iter().enumerate().map(|(i, r)| r.icons.iter().enumerate().map(|(j, img)| ui.ctx().load_texture(format!("i{i}-{j}"), img.clone(), egui::TextureOptions::LINEAR)).collect()).collect();
            }
            let painter = ui.painter();
            painter.rect_filled(Rect::from_min_size(Pos2::ZERO, Vec2::new(width, height)), 0.0, bg);
            painter.text(Pos2::new(16.0, 18.0), egui::Align2::LEFT_TOP, &title, egui::FontId::proportional(18.0), fg);
            for (i, (r, tex)) in rows.iter().zip(&handles).enumerate() {
                let y = 60.0 + i as f32 * (PX as f32 + 10.0);
                painter.text(Pos2::new(16.0, y + PX as f32 / 2.0), egui::Align2::LEFT_CENTER, &r.label, egui::FontId::proportional(13.0), fg);
                for (j, t) in tex.iter().enumerate() {
                    let at = Rect::from_min_size(Pos2::new(170.0 + j as f32 * (PX as f32 + 10.0), y), Vec2::splat(PX as f32));
                    painter.image(t.id(), at, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                }
            }
        });
        let mut delta = std::mem::take(&mut out.textures_delta);
        textures.update(&delta);
        delta.clear();
        if frame == 2 {
            let prims = ctx.tessellate(out.shapes, out.pixels_per_point);
            image = Some(rivet_kit::soft::render(&prims, &textures, [width as usize, height as usize], [0.0, 0.0, 0.0, 1.0]));
        }
    }
    rivet_kit::save_png(std::path::Path::new(&out), &image.expect("drawn")).expect("saved");
    println!("{out}");
}
