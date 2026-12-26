//! A Rivet changing a Rivet's name, title or face. A change the person hasn't let it make on its
//! own waits as a card at the end of the chat or room it was asked in, showing the Rivet before
//! and after; only Apply Change makes it. A change it may make on its own, and one the person
//! applied, is a line in the conversation with Undo. On Burrow Bubble the server keeps the cards
//! and makes the changes, so every device shows the same ones.

use eframe::egui::{self, RichText, Sense, Stroke, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::theme::r_md;
use rivet_team::changes::{self, Ask, Change, Look, Words};
use rivet_team::desk::{Conv, FACE_COLORS};
use serde_json::json;

use crate::gui::App;

impl App {
    /// The change cards waiting in this conversation.
    pub(crate) fn change_cards(&mut self, ui: &mut egui::Ui, conv: &Conv) {
        let waiting: Vec<Change> = self.settings.desk.changes_in(conv).into_iter().cloned().collect();
        let v = ui.visuals().clone();
        let accent = v.selection.bg_fill;
        let weak = v.weak_text_color();
        let mut answer: Option<(String, bool)> = None;
        for c in waiting {
            let from = self.settings.desk.rivet(&c.from).cloned();
            let asker = from.as_ref().map_or("A Rivet".to_string(), |r| r.name.clone());
            ui.add_space(12.0);
            let frame = egui::Frame::NONE.fill(rivet_look::palette::mix(v.extreme_bg_color, accent, if v.dark_mode { 0.1 } else { 0.07 })).corner_radius(r_md()).stroke(Stroke::new(1.0, accent.gamma_multiply(0.6))).inner_margin(egui::Margin::symmetric(14, 10));
            frame.show(ui, |ui| {
                ui.set_width(ui.available_width().min(580.0));
                ui.horizontal_top(|ui| {
                    if let Some(r) = &from {
                        let (rect, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
                        self.faces.small_face(ui, rect, &r.face);
                    }
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        ui.label(RichText::new(format!("Change {}?", c.before.name)).size(12.0 * rivet_look::fonts::scale()).strong().color(accent));
                        ui.label(RichText::new(format!("{asker} wants to {}", changes::describe(&c, Words::Asks))).strong().color(v.strong_text_color()));
                        if !c.why.is_empty() {
                            ui.add(egui::Label::new(RichText::new(format!("\u{201c}{}\u{201d}", c.why)).italics()).wrap());
                        }
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            self.look_tile(ui, &c.before, "Now", &c);
                            ui.label(RichText::new("\u{2192}").size(18.0 * rivet_look::fonts::scale()).color(weak));
                            self.look_tile(ui, &c.after, "After", &c);
                        });
                        ui.add_space(2.0);
                        ui.horizontal(|ui| {
                            if ui.add(rivet_look::widgets::primary(ui, egui::Button::new(RichText::new("Apply Change").color(ui.visuals().selection.stroke.color)))).on_hover_text(format!("Change {} as shown", c.before.name)).clicked() {
                                answer = Some((c.id.clone(), true));
                            }
                            if ui.button("No Thanks").clicked() {
                                answer = Some((c.id.clone(), false));
                            }
                        });
                    });
                });
            });
        }
        if let Some((id, apply)) = answer {
            self.answer_change(&id, apply);
        }
    }

    /// A Rivet as it is or would be: its face, name and title, what changes in the strong color.
    fn look_tile(&mut self, ui: &mut egui::Ui, look: &Look, label: &str, c: &Change) {
        let v = ui.visuals().clone();
        let weak = v.weak_text_color();
        let parts = c.parts();
        let strong = |part: &str| if label == "After" && parts.contains(&part) { v.strong_text_color() } else { weak };
        egui::Frame::NONE
            .fill(v.faint_bg_color)
            .stroke(v.widgets.noninteractive.bg_stroke)
            .corner_radius(r_md())
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.set_width(150.0);
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
                    self.faces.card_face(ui, rect, &look.face);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.label(RichText::new(label).size(11.0 * rivet_look::fonts::scale()).color(weak));
                        ui.add(egui::Label::new(RichText::new(&look.name).strong().color(strong("name"))).truncate());
                        ui.add(egui::Label::new(RichText::new(&look.title).size(12.5 * rivet_look::fonts::scale()).color(strong("title"))).truncate());
                    });
                });
            })
            .response
            .role(Role::Group, format!("{label}: {}, {}", look.name, look.title));
    }

    /// The person's answer to a change card. On Burrow Bubble the server makes the change, and the
    /// window hears it back.
    pub(crate) fn answer_change(&mut self, id: &str, apply: bool) {
        if self.checking {
            return;
        }
        if self.settings.on_cloud {
            if self.cloud.online != Some(true) {
                self.note = Some("Burrow Bubble can't be reached, so the change wasn't answered. Try again once it's back.".into());
                return;
            }
            self.cloud.call(&self.ctx, "POST", format!("/api/v1/riveting/changes/{id}"), Some(json!({ "apply": apply })));
            return;
        }
        match self.settings.desk.answer_change(id, apply) {
            Ok(()) => self.save(),
            Err(why) => self.note = Some(why),
        }
    }

    /// Undo on a change's line: the Rivet goes back to how it was.
    pub(crate) fn undo_change(&mut self, id: &str) {
        if self.checking {
            return;
        }
        if self.settings.on_cloud {
            if self.cloud.online != Some(true) {
                self.note = Some("Burrow Bubble can't be reached, so the change stays until it's back.".into());
                return;
            }
            self.cloud.call(&self.ctx, "POST", format!("/api/v1/riveting/changes/{id}/undo"), None);
            return;
        }
        match self.settings.desk.undo_change(id) {
            Ok(()) => self.save(),
            Err(why) => self.note = Some(why),
        }
    }

    /// Screenshot scenes change and change-made: Nova asking to rename Kai and give it a new
    /// face, as a card, or with its switch on, made at once with a line that can be undone.
    pub(crate) fn sample_change(&mut self, scene: &str) {
        use rivet_team::desk::{Line, PERSON};
        let nova = Conv::Chat("nova".into());
        let desk = &mut self.settings.desk;
        let at = desk.lines(&nova).iter().map(|l| l.at).max().unwrap_or(0);
        desk.push(&nova, Line { at: at + 60, ..Line::said(PERSON, "Kai's doing all the bookings now. Can you give it a name and title that fit?") });
        desk.push(&nova, Line { at: at + 120, secs: 3, ..Line::said("Nova", "Juno, for bookings, and a face to match.") });
        if scene == "change-made"
            && let Some(r) = desk.rivets.iter_mut().find(|r| r.id == "nova")
        {
            r.may.others = true;
        }
        let ask = Ask { rivet: "Kai".into(), name: "Juno".into(), title: "Bookings".into(), pose: Some("terminal".into()), color: Some(FACE_COLORS[4]), why: "Kai books every table now, so the name should say so.".into(), ..Ask::default() };
        if let Err(e) = desk.ask_change("nova", &nova, &ask, None) {
            eprintln!("sample change: {e}");
        }
        // Renders keep the sample's own times, not today's.
        if let Some(l) = desk.lines_mut(&nova).and_then(|l| l.last_mut()).filter(|l| l.change.is_some()) {
            l.at = at + 120;
        }
        self.open = Some(nova);
    }
}
