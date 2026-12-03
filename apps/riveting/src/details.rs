//! The open Rivet's details, in a sidebar on the right of its chat: its face, name and title,
//! provider, replies and soul, its computer, its integrations, and archiving it. Every change is saved at once.
//! Preferences keeps what isn't one Rivet's.

use eframe::egui::{self, Color32, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::theme::r_md;
use rivet_team::desk::FACE_COLORS;

use crate::desk::{Conv, Edit, Replies, Rivet};
use crate::gui::App;
use crate::provider_view;

/// What is typed for the Rivet `id`, kept between frames.
pub struct Details {
    id: Option<String>,
    edit: Edit,
    error: String,
    pub(crate) computer: crate::computer_view::ComputerUi,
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
            d = Details { id: Some(r.id.clone()), edit: Edit { name: r.name.clone(), title: r.title.clone(), soul: r.soul.clone(), model: r.model.clone(), replies: r.replies }, to_computer: d.to_computer, computer: if d.id.is_none() { d.computer } else { Default::default() }, ..Details::default() };
        }
        let weak = ui.visuals().weak_text_color();
        let status = self.provider_status();
        let mut typed = false;
        let mut archive = false;
        let mut computer = None;
        let computer_ui = d.computer.clone();
        let to_computer = std::mem::take(&mut d.to_computer);
        let mut color = None;
        let label = |ui: &mut egui::Ui, text: &str| {
            ui.label(RichText::new(text).size(12.0).color(weak));
        };
        // A group of fields on a faint card, with its name above it.
        let group = |ui: &mut egui::Ui, title: &str, add: &mut dyn FnMut(&mut egui::Ui)| {
            ui.add_space(14.0);
            ui.label(RichText::new(title).size(12.5).strong().color(ui.visuals().strong_text_color()));
            ui.add_space(2.0);
            let v = ui.visuals().clone();
            egui::Frame::NONE.fill(v.faint_bg_color).stroke(v.widgets.noninteractive.bg_stroke).corner_radius(r_md()).inner_margin(10).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 4.0;
                add(ui);
            });
        };
        egui::ScrollArea::vertical().id_salt("riveting-details").auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            ui.vertical_centered(|ui| {
                ui.add_space(4.0);
                let (fr, _) = ui.allocate_exact_size(Vec2::splat(96.0), Sense::hover());
                self.faces.card(ui, fr.shrink(2.0), &r.face.pose, r.face.color);
                ui.add_space(4.0);
                ui.label(RichText::new(&r.name).size(18.0).strong());
                if !r.title.is_empty() {
                    ui.label(RichText::new(&r.title).color(weak));
                }
                ui.add_space(4.0);
                // The face's colors, the one in use ringed.
                let (gap, dot) = (8.0, 20.0);
                let n = FACE_COLORS.len() as f32;
                let (row, _) = ui.allocate_exact_size(Vec2::new(n * dot + (n - 1.0) * gap, dot + 4.0), Sense::hover());
                for (k, c) in FACE_COLORS.into_iter().enumerate() {
                    let rect = Rect::from_min_size(Pos2::new(row.left() + k as f32 * (dot + gap), row.top() + 2.0), Vec2::splat(dot));
                    let resp = ui.interact(rect, ui.scope_id().with(("face-color", k)), Sense::click());
                    let on = c == r.face.color;
                    let p = ui.painter();
                    p.circle_filled(rect.center(), dot / 2.0 - 1.0, Color32::from_rgb(c[0], c[1], c[2]));
                    if on || resp.hovered() {
                        p.circle_stroke(rect.center(), dot / 2.0 + 1.5, Stroke::new(2.0, if on { ui.visuals().strong_text_color() } else { weak }));
                    }
                    let resp = resp.role(Role::RadioButton, format!("Color {}", k + 1)).selected(on).on_hover_text("Use this color");
                    if resp.clicked() && !on {
                        color = Some(c);
                    }
                }
            });
            group(ui, "Who", &mut |ui| {
                for (name, text, h) in [("Name", &mut d.edit.name, "What you call this Rivet"), ("Title", &mut d.edit.title, "What this Rivet does")] {
                    label(ui, name);
                    typed |= ui.add(egui::TextEdit::singleline(text).hint_text(h).desired_width(f32::INFINITY)).accessible_name(name).changed();
                }
            });
            group(ui, "How it answers", &mut |ui| {
                let w = ui.available_width();
                label(ui, "Provider");
                let default = provider_view::default_label(&self.settings.providers, &status);
                typed |= provider_view::picker(ui, "details-rivet", &mut d.edit.model, &self.settings.providers, &status, Some(&default), w);
                label(ui, "Replies");
                egui::ComboBox::from_id_salt("riveting-details-replies").selected_text(d.edit.replies.label()).width(w).show_ui(ui, |ui| {
                    for choice in Replies::ALL {
                        typed |= ui.selectable_value(&mut d.edit.replies, choice, choice.label()).changed();
                    }
                });
            });
            if !d.error.is_empty() {
                ui.label(RichText::new(&d.error).color(rivet_look::theme::status(ui.ctx()).danger));
            }
            group(ui, "Soul", &mut |ui| {
                typed |= ui.add(egui::TextEdit::multiline(&mut d.edit.soul).hint_text("How this Rivet thinks and talks").desired_rows(9).desired_width(f32::INFINITY)).accessible_name("Soul").changed();
                ui.add(egui::Label::new(RichText::new("This Rivet reads it, with its title, before every answer.").small().color(weak)).wrap());
            });
            if !self.settings.on_cloud {
                if to_computer {
                    ui.scroll_to_cursor(Some(egui::Align::Min));
                }
                let mut picked = None;
                group(ui, "Computer", &mut |ui| picked = self.computer_section(ui, &r, &computer_ui));
                computer = picked;
            }
            if !self.settings.on_cloud {
                group(ui, "Integrations", &mut |ui| self.integrations_section(ui, &r.id));
            }
            ui.add_space(16.0);
            ui.separator();
            let tip = format!("{} leaves the sidebar. Its chat and memory are kept, and you can restore it.", r.name);
            let resp = ui.add(egui::Button::new(RichText::new(format!("Archive {}…", r.name)).color(weak)).frame(false)).on_hover_text(tip);
            archive = resp.clicked();
            ui.add_space(8.0);
        });
        if let Some(c) = color
            && let Some(x) = self.settings.desk.rivets.iter_mut().find(|x| x.id == r.id)
        {
            x.face.color = c;
            self.save();
        }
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
