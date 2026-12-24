//! The wallpaper chooser on a panel: the pictures in the wallpaper folder as thumbnails, the
//! previous, a random or the next one, and the way to the wallpaper's settings. The panel item's
//! popup and the overview's Wallpaper tab draw it.

use rivet_i18n::t;
use std::path::PathBuf;

use eframe::egui::{self, Align2, Pos2, Rect, Sense, Vec2};

use crate::glyph;
use crate::quick::tool_button;
use crate::ui::{Act, Kit, Model, ui_font};

pub const WIDTH: f32 = 440.0;
const HEAD: f32 = 34.0;
/// The most room the thumbnails take before they scroll.
const GRID: f32 = 320.0;

/// The room the chooser takes at a width: its header, the folders, and the rows of thumbnails the
/// folder has, up to [GRID].
pub fn height(kit: &mut Kit, width: f32) -> f32 {
    let picker = kit.wallpapers();
    let n = picker.count();
    let grid = if n > 0 {
        let (cols, _, th) = crate::wall_pick::cells(width - 8.0);
        let rows = n.div_ceil(cols) as f32;
        (rows * th + (rows - 1.0) * 10.0 + 6.0).min(GRID)
    } else if picker.loading() {
        GRID
    } else {
        40.0
    };
    HEAD + 64.0 + grid
}

pub fn popup(ui: &mut egui::Ui, m: &mut Model, kit: &mut Kit) {
    let v = ui.visuals().clone();
    let accent = kit.accent(m.s);
    let dir = PathBuf::from(&m.s.wallpaper_dir);
    let now = m.s.wallpaper_on(m.output).to_string();
    let picker = kit.wallpapers();
    picker.frame(ui.ctx(), &dir);
    // Thumbnails are made on other threads, which can't ask for a frame themselves.
    if picker.busy() {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
    }
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), HEAD), Sense::hover());
    ui.painter().text(Pos2::new(r.left() + 2.0, r.center().y), Align2::LEFT_CENTER, t!("item-wallpaper"), ui_font(14.5), v.strong_text_color());
    let button = |k: f32| Rect::from_center_size(Pos2::new(r.right() - 16.0 - k * 34.0, r.center().y), Vec2::splat(30.0));
    if tool_button(ui, button(0.0), "wall-settings", t!("wall-pop-wallpaper-settings"), &|p, c, col| glyph::gear(p, c, col)) {
        m.acts.extend([Act::Close, Act::SettingsPage("Wallpaper")]);
    }
    let any = picker.count() > 0;
    for (k, how, tip) in [(3.3, "previous", t!("wall-pop-previous-picture")), (2.3, "random", t!("wall-pop-random-picture")), (1.3, "next", t!("wall-pop-next-picture"))] {
        let draw = |p: &egui::Painter, c: Pos2, col: egui::Color32| match how {
            "random" => glyph::refresh(p, c, col),
            _ => glyph::skip(p, c, how == "next", col),
        };
        if any && tool_button(ui, button(k), how, tip, &draw) {
            m.acts.push(Act::WallpaperStep(m.output.to_string(), how));
        }
    }
    if let Some(d) = picker.folders(ui, &dir, &m.s.wallpaper_dirs) {
        m.acts.push(Act::WallpaperDir(d));
    }
    ui.add_space(8.0);
    if picker.count() == 0 {
        let text = if !dir.is_dir() {
            t!("wall-pick-this-folder-doesnt-exist")
        } else if picker.loading() {
            t!("wall-pick-looking-for-pictures")
        } else {
            t!("wall-pick-no-jpeg-png-or-webp-pictures-here-or-in-its-subf")
        };
        ui.add(egui::Label::new(egui::RichText::new(text).color(v.weak_text_color())).wrap());
        return;
    }
    let room = ui.available_height().max(80.0);
    egui::ScrollArea::vertical().id_salt("shell-wall-pop").max_height(room).auto_shrink([false, false]).show(ui, |ui| {
        if let Some(p) = picker.grid(ui, &now, accent) {
            m.acts.push(Act::Wallpaper(m.output.to_string(), p.to_string_lossy().into_owned()));
        }
    });
}
