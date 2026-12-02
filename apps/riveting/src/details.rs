//! The open Rivet's details, in a sidebar on the right of its chat: its face, name and title,
//! provider, replies and soul, its computer, and archiving it. Every change is saved at once.
//! Preferences keeps what isn't one Rivet's.

use eframe::egui::{self, RichText, Sense, Vec2};

use crate::desk::{Conv, Edit, Replies, Rivet};
use crate::gui::App;
use crate::provider_view;

/// What is typed for the Rivet `id`, kept between frames.
pub struct Details {
    id: Option<String>,
    edit: Edit,
    error: String,
    computer: crate::computer_view::ComputerUi,
    /// Scroll to the Computer section once (a screenshot hook).
    pub(crate) to_computer: bool,
}

impl Default for Details {
    fn default() -> Self {
        Details { id: None, edit: Edit { name: String::new(), title: String::new(), soul: String::new(), model: String::new(), replies: Replies::Default }, error: String::new(), computer: Default::default(), to_computer: false }
    }
}

impl Details {
    /// The model picker changed Rivet `id`'s model: what is typed here follows, so the next
    /// change made here doesn't put the old one back.
    pub(crate) fn model_changed(&mut self, id: &str, model: &str) {
        if self.id.as_deref() == Some(id) {
            self.edit.model = model.to_string();
        }
    }
}

/// How wide the sidebar is.
pub const WIDTH: f32 = 320.0;

/// Whether the window is wide enough for the details beside the chat.
pub fn fits(ctx: &egui::Context) -> bool {
    ctx.content_rect().width() >= 960.0
}

impl App {
    /// The Rivet whose details show: the open chat's, unless it's archived.
    pub(crate) fn details_rivet(&self) -> Option<Rivet> {
        let Some(Conv::Chat(id)) = &self.open else { return None };
        self.settings.desk.visible().find(|r| &r.id == id).cloned()
    }

    /// Opens the chat with the Rivet `id`, with its details showing.
    pub(crate) fn show_details(&mut self, id: &str) {
        self.open_conv(Conv::Chat(id.to_string()));
        self.details_open = true;
    }

    pub(crate) fn details_panel(&mut self, ui: &mut egui::Ui) {
        let Some(r) = self.details_rivet() else { return };
        let mut d = std::mem::take(&mut self.details);
        if d.id.as_deref() != Some(r.id.as_str()) {
            d = Details { id: Some(r.id.clone()), edit: Edit { name: r.name.clone(), title: r.title.clone(), soul: r.soul.clone(), model: r.model.clone(), replies: r.replies }, to_computer: d.to_computer, ..Details::default() };
        }
        let weak = ui.visuals().weak_text_color();
        let status = self.provider_status();
        let mut typed = false;
        let mut archive = false;
        let mut computer = None;
        let computer_ui = d.computer.clone();
        let to_computer = std::mem::take(&mut d.to_computer);
        let hint = |ui: &mut egui::Ui, text: &str| {
            ui.add(egui::Label::new(RichText::new(text).small().color(weak)).wrap());
        };
        let heading = |ui: &mut egui::Ui, text: &str| {
            ui.add_space(12.0);
            ui.label(RichText::new(text).size(12.0).strong().color(weak));
        };
        egui::ScrollArea::vertical().id_salt("riveting-details").auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            let w = ui.available_width();
            ui.vertical_centered(|ui| {
                ui.add_space(4.0);
                let (fr, _) = ui.allocate_exact_size(Vec2::splat(96.0), Sense::hover());
                self.faces.card(ui, fr.shrink(2.0), &r.face.pose, r.face.color);
                ui.add_space(4.0);
                ui.label(RichText::new(&r.name).size(18.0).strong());
                if !r.title.is_empty() {
                    ui.label(RichText::new(&r.title).color(weak));
                }
            });
            for (label, text, h) in [("Name", &mut d.edit.name, "What you call this Rivet"), ("Title", &mut d.edit.title, "What this Rivet does")] {
                heading(ui, label);
                typed |= ui.add(egui::TextEdit::singleline(text).hint_text(h).desired_width(w)).accessible_name(label).changed();
            }
            heading(ui, "Provider");
            let default = provider_view::default_label(&self.settings.providers, &status);
            typed |= provider_view::picker(ui, "details-rivet", &mut d.edit.model, &self.settings.providers, &status, Some(&default), w);
            heading(ui, "Replies");
            egui::ComboBox::from_id_salt("riveting-details-replies").selected_text(d.edit.replies.label()).width(w).show_ui(ui, |ui| {
                for choice in Replies::ALL {
                    typed |= ui.selectable_value(&mut d.edit.replies, choice, choice.label()).changed();
                }
            });
            if !d.error.is_empty() {
                ui.label(RichText::new(&d.error).color(rivet_look::theme::status(ui.ctx()).danger));
            }
            heading(ui, "Soul");
            typed |= ui.add(egui::TextEdit::multiline(&mut d.edit.soul).hint_text("How this Rivet thinks and talks").desired_rows(5).desired_width(w)).accessible_name("Soul").changed();
            hint(ui, "This Rivet reads it, with its title, before every answer.");
            if !self.settings.on_cloud {
                heading(ui, "Computer");
                if to_computer {
                    ui.scroll_to_cursor(Some(egui::Align::Min));
                }
                computer = self.computer_section(ui, &r, &computer_ui);
            }
            heading(ui, "Archive");
            hint(ui, &format!("{} leaves the sidebar. Its chat and memory are kept, and you can restore it.", r.name));
            ui.add_space(4.0);
            archive = rivet_look::widgets::danger_button(ui, "Archive Rivet…").clicked();
            ui.add_space(8.0);
        });
        if typed {
            match self.settings.desk.edit(&r.id, d.edit.clone()) {
                Ok(()) => d.error.clear(),
                Err(e) => d.error = e,
            }
            self.save();
        }
        if let Some(c) = computer
            && let Some(x) = self.settings.desk.rivets.iter_mut().find(|x| x.id == r.id)
        {
            x.computer = c;
            self.save();
        }
        if archive {
            self.ask_archive(r.id.clone());
        }
        self.details = d;
    }
}
