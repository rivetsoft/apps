//! Listings' covers in a list: read on a thread of their own (downloaded and kept by
//! [crate::store::Store::cover]), made into textures as they arrive, and drawn beside each
//! listing. Until a cover is there, or when a listing has none it could use, a quiet tile with
//! the plugin's first letter stands in for it, the same size, so nothing moves when it arrives.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use egui::{Color32, CornerRadius, Rect, Sense, Vec2};

use crate::store::{COVER_SIZE, Listing};

/// The covers for a list, by listing id, shared with the thread that reads them.
#[derive(Clone, Default)]
pub struct Covers {
    got: Arc<Mutex<HashMap<String, egui::TextureHandle>>>,
    asked: Arc<Mutex<Vec<String>>>,
}

impl Covers {
    /// Read the covers of these listings that haven't been asked for yet, one after another on
    /// a thread: `read` gives a listing's cover as a file (see [crate::store::Store::cover]).
    pub fn load(&self, ctx: &egui::Context, list: &[Listing], read: impl Fn(&Listing) -> Option<PathBuf> + Send + 'static) {
        let todo: Vec<Listing> = {
            let mut asked = self.asked.lock().unwrap_or_else(|e| e.into_inner());
            let new: Vec<Listing> = list.iter().filter(|l| !l.cover.is_empty() && !asked.contains(&l.id)).cloned().collect();
            asked.extend(new.iter().map(|l| l.id.clone()));
            new
        };
        if todo.is_empty() {
            return;
        }
        let (got, ctx) = (self.got.clone(), ctx.clone());
        std::thread::spawn(move || {
            for l in todo {
                let Some(img) = read(&l).and_then(|p| rivet_look::icons::load_picture(&p, 640)) else { continue };
                let tex = ctx.load_texture(format!("rivet-ext-cover-{}", l.id), img, egui::TextureOptions::LINEAR);
                got.lock().unwrap_or_else(|e| e.into_inner()).insert(l.id.clone(), tex);
                ctx.request_repaint();
            }
        });
    }

    /// Forget every cover, so the next [Covers::load] reads them again.
    pub fn clear(&self) {
        self.got.lock().unwrap_or_else(|e| e.into_inner()).clear();
        self.asked.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }

    /// Draw a listing's cover `width` points wide (at the cover's shape, 16:9).
    pub fn show(&self, ui: &mut egui::Ui, l: &Listing, width: f32) -> egui::Response {
        let size = Vec2::new(width, width * COVER_SIZE.1 as f32 / COVER_SIZE.0 as f32);
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        if ui.is_rect_visible(rect) {
            let radius = CornerRadius::same(rivet_look::theme::r_md());
            let tex = self.got.lock().unwrap_or_else(|e| e.into_inner()).get(&l.id).cloned();
            match tex {
                Some(tex) => {
                    egui::Image::new(&tex).corner_radius(radius).paint_at(ui, rect);
                }
                None => stand_in(ui, rect, radius, &l.name),
            }
            let line = ui.visuals().widgets.noninteractive.bg_stroke;
            ui.painter().rect_stroke(rect, radius, line, egui::StrokeKind::Inside);
        }
        response
    }
}

/// What shows where a cover isn't: the plugin's first letter on a quiet tile.
fn stand_in(ui: &egui::Ui, rect: Rect, radius: CornerRadius, name: &str) {
    let v = ui.visuals();
    ui.painter().rect_filled(rect, radius, v.faint_bg_color);
    let letter: String = name.chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default();
    let color = Color32::from_rgba_unmultiplied(v.weak_text_color().r(), v.weak_text_color().g(), v.weak_text_color().b(), 160);
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, letter, rivet_look::fonts::ui_font(rect.height() * 0.42), color);
}
