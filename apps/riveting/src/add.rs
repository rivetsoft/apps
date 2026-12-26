//! Add a Rivet: one window with the face shown big, a name, a starting role, what the Rivet is
//! for, and its provider and model, beside a preview of its row in the sidebar. Every field has
//! a default, so Create works after a name. The first run opens it too.

use eframe::egui::{self, Color32, Rect, RichText, Sense, Stroke, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::fonts::ui_font;
use rivet_look::theme::{self, r_md};
use rivet_look::windows;

use crate::desk::{Conv, Desk, FACE_COLORS, Face, NewRivet, POSES};
use crate::gui::App;
use crate::provider_view;

/// Starting roles: a title and what the Rivet is for. The last is blank.
const ROLES: [(&str, &str, &str); 6] = [
    ("Planner", "Plans", "Turn what I ask into a plan with steps, keep track of it, and tell me what's next."),
    ("Writer", "Writing", "Draft and edit text in my voice: short, clear and without filler."),
    ("Researcher", "Research", "Look things up for me and come back with what you found and how sure you are."),
    ("Coder", "Code", "Help with code: explain it, write it and review it."),
    ("Errands", "Errands", "Handle the small tasks the others pass on, and report back briefly."),
    ("Blank", "", ""),
];

/// Add a Rivet while it's open.
pub struct Draft {
    pub(crate) name: String,
    title: String,
    purpose: String,
    model: String,
    face: Face,
    role: Option<usize>,
    error: String,
    win: windows::WinState,
}

impl Draft {
    /// A draft with the face no Rivet has yet: the first unused pose, in the first unused color.
    pub fn new(desk: &Desk) -> Draft {
        let poses: Vec<&str> = desk.visible().map(|r| r.face.pose.as_str()).collect();
        let colors: Vec<[u8; 3]> = desk.visible().map(|r| r.face.color).collect();
        let pose = POSES.into_iter().find(|p| !poses.contains(p)).unwrap_or(POSES[desk.rivets.len() % POSES.len()]).to_string();
        let color = FACE_COLORS.into_iter().find(|c| !colors.contains(c)).unwrap_or(FACE_COLORS[desk.rivets.len() % FACE_COLORS.len()]);
        Draft { name: String::new(), title: String::new(), purpose: String::new(), model: String::new(), face: Face { pose, color, picture: String::new() }, role: None, error: String::new(), win: windows::WinState::new(81, Vec2::new(680.0, 540.0)) }
    }
}

impl App {
    pub(crate) fn add_window(&mut self, ctx: &egui::Context) {
        let Some(mut d) = self.add.take() else { return };
        let chrome = windows::Chrome { title: "Add a Rivet".into(), icon: self.icon(ctx, "list-add-symbolic"), close: self.icon(ctx, "window-close-symbolic"), flush: false };
        let accent = ctx.global_style().visuals.selection.bg_fill;
        let status = self.provider_status();
        let all = self.providers();
        let default = provider_view::default_label(&all, &status);
        let mut create = false;
        let mut cancel = false;
        let mut win = std::mem::replace(&mut d.win, windows::WinState::new(0, Vec2::ZERO));
        let shown = windows::show(ctx, &mut win, &chrome, ctx.content_rect().shrink(16.0), Vec2::new(600.0, 470.0), |ui| {
            let v = ui.visuals().clone();
            let weak = v.weak_text_color();
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
            ui.horizontal_top(|ui| {
                // ---- the face, big, with its pose and color to pick
                ui.vertical(|ui| {
                    ui.set_width(196.0);
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(176.0), Sense::hover());
                    self.faces.card(ui, r.shrink(4.0), &d.face.pose, d.face.color);
                    ui.add_space(4.0);
                    ui.label(RichText::new("Pose").size(12.0 * rivet_look::fonts::scale()).color(weak));
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                        for pose in POSES {
                            let (r, resp) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::click());
                            let sel = d.face.pose == pose;
                            if sel || resp.hovered() {
                                ui.painter().rect_stroke(r, r_md(), Stroke::new(if sel { 2.0 } else { 1.0 }, if sel { accent } else { v.widgets.hovered.bg_stroke.color }), egui::StrokeKind::Inside);
                            }
                            self.faces.card(ui, r.shrink(4.0), pose, d.face.color);
                            if resp.role(Role::RadioButton, format!("Pose {pose}")).selected(sel).clicked() {
                                d.face.pose = pose.to_string();
                            }
                        }
                    });
                    ui.add_space(2.0);
                    ui.label(RichText::new("Color").size(12.0 * rivet_look::fonts::scale()).color(weak));
                    ui.horizontal(|ui| {
                        for (i, c) in FACE_COLORS.into_iter().enumerate() {
                            let (r, resp) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::click());
                            let sel = d.face.color == c;
                            ui.painter().circle_filled(r.center(), 10.0, Color32::from_rgb(c[0], c[1], c[2]));
                            ui.painter().circle_stroke(r.center(), if sel { 12.5 } else { 10.0 }, Stroke::new(if sel { 2.0 } else { 1.0 }, if sel { accent } else { v.widgets.noninteractive.bg_stroke.color }));
                            if resp.role(Role::RadioButton, format!("Color {}", i + 1)).selected(sel).clicked() {
                                d.face.color = c;
                            }
                        }
                    });
                });
                ui.add_space(14.0);
                // ---- who it is
                ui.vertical(|ui| {
                    let w = ui.available_width();
                    ui.label(RichText::new("Name").strong());
                    let name = ui.add(egui::TextEdit::singleline(&mut d.name).hint_text("Nova, Ada, Milo…").desired_width(w)).accessible_name("Name");
                    if !self.checking && d.name.is_empty() && ui.ctx().memory(|m| m.focused().is_none()) {
                        name.request_focus();
                    }
                    ui.add_space(4.0);
                    ui.label(RichText::new("Role").strong());
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                        for (i, (label, title, purpose)) in ROLES.iter().enumerate() {
                            if ui.add(egui::Button::selectable(d.role == Some(i), *label)).role(Role::RadioButton, *label).selected(d.role == Some(i)).clicked() {
                                let untouched = d.role.is_some_and(|r| ROLES[r].1 == d.title && ROLES[r].2 == d.purpose) || (d.title.is_empty() && d.purpose.is_empty());
                                d.role = Some(i);
                                if untouched {
                                    d.title = title.to_string();
                                    d.purpose = purpose.to_string();
                                }
                            }
                        }
                    });
                    ui.add(egui::TextEdit::singleline(&mut d.title).hint_text("Title, such as Travel or Invites").desired_width(w)).accessible_name("Title");
                    ui.add_space(4.0);
                    ui.label(RichText::new("What this Rivet is for").strong());
                    ui.add(egui::TextEdit::multiline(&mut d.purpose).hint_text("A sentence or two, in your words. The Rivet reads it before every answer.").desired_rows(3).desired_width(w)).accessible_name("What this Rivet is for");
                    ui.add_space(4.0);
                    ui.label(RichText::new("Provider and model").strong());
                    ui.horizontal(|ui| {
                        provider_view::picker(ui, "add-rivet", &mut d.model, &all, &status, Some(&default), (w - 12.0) / 2.0);
                    });
                });
            });
            ui.add_space(10.0);
            // ---- how it will look, and what happens next
            ui.horizontal(|ui| {
                let card = egui::Frame::NONE.fill(v.faint_bg_color).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(12, 8));
                card.show(ui, |ui| {
                    ui.set_width(250.0);
                    ui.horizontal(|ui| {
                        let (fr, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
                        self.faces.small(ui, Rect::from_min_size(fr.min, Vec2::splat(36.0)), d.face.color);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.horizontal(|ui| {
                                let name = if d.name.trim().is_empty() { "Name" } else { d.name.trim() };
                                ui.label(RichText::new(name).font(ui_font(14.0)).color(v.strong_text_color()));
                                ui.label(RichText::new(d.title.trim()).size(12.0 * rivet_look::fonts::scale()).color(weak));
                            });
                            ui.label(RichText::new("No messages yet").size(12.5 * rivet_look::fonts::scale()).color(weak));
                        });
                    });
                });
                ui.add_space(8.0);
                ui.add(egui::Label::new(RichText::new("How it looks in the sidebar. When you create it, its chat opens, ready for your first message.").size(12.5 * rivet_look::fonts::scale()).color(weak)).wrap());
            });
            if !d.error.is_empty() {
                ui.label(RichText::new(&d.error).color(theme::status(ui.ctx()).danger));
            }
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 32.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let b = rivet_look::widgets::primary(ui, egui::Button::new(RichText::new("Create Rivet").color(ui.visuals().selection.stroke.color)));
                if ui.add_enabled(!d.name.trim().is_empty(), b).on_disabled_hover_text("Give it a name first.").clicked() {
                    create = true;
                }
                if ui.button("Cancel").clicked() {
                    cancel = true;
                }
            });
            if ui.input(|i| i.key_pressed(egui::Key::Enter) && i.modifiers.command) && !d.name.trim().is_empty() {
                create = true;
            }
        });
        d.win = win;
        if create {
            match self.settings.desk.add(NewRivet { name: d.name.clone(), title: d.title.clone(), soul: d.purpose.clone(), model: d.model.clone() }) {
                Ok(id) => {
                    if let Some(r) = self.settings.desk.rivets.iter_mut().find(|r| r.id == id) {
                        r.face = d.face.clone();
                    }
                    self.open_conv(Conv::Chat(id));
                    self.save();
                    return;
                }
                Err(e) => d.error = e,
            }
        }
        if shown.open && !cancel {
            self.add = Some(d);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_rivet_gets_a_face_no_one_has() {
        let desk = Desk::sample();
        let d = Draft::new(&desk);
        assert!(desk.visible().all(|r| r.face.pose != d.face.pose), "{}", d.face.pose);
        assert!(desk.visible().all(|r| r.face.color != d.face.color));
        let first = Draft::new(&Desk::empty());
        assert_eq!((first.face.pose.as_str(), first.face.color), (POSES[0], FACE_COLORS[0]));
    }
}
