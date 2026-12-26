//! A Rivet suggesting a new Rivet: the card at the end of the chat or room it suggested it in,
//! with who it would be. Only Make Rivet makes it; the Rivet who suggested it then asks it what
//! it wanted first, in a side conversation. On Burrow Bubble the server keeps the card, so the
//! same card shows on every device and an answer on one closes it on the others.

use eframe::egui::{self, RichText, Sense, Stroke, Vec2};
use rivet_look::theme::r_md;
use rivet_team::board::Suggestion;
use rivet_team::desk::{Conv, NewRivet, Offer, Rivet};
use serde_json::json;

use crate::gui::App;

impl App {
    /// The cards waiting in this conversation.
    pub(crate) fn offer_cards(&mut self, ui: &mut egui::Ui, conv: &Conv) {
        let offers: Vec<Offer> = self.settings.desk.offers_in(conv).into_iter().cloned().collect();
        let v = ui.visuals().clone();
        let accent = v.selection.bg_fill;
        let weak = v.weak_text_color();
        let mut answer: Option<(String, bool)> = None;
        for o in offers {
            let from = self.settings.desk.rivet(&o.from).cloned();
            let name = from.as_ref().map_or("A Rivet".to_string(), |r| r.name.clone());
            let probe = from.as_ref().map(|r| Rivet { model: o.new.model.clone(), name: o.new.name.clone(), ..r.clone() });
            let model = probe.as_ref().map(|r| self.answers_with(r)).filter(|m| !m.is_empty());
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
                        ui.label(RichText::new("Make a new Rivet?").size(12.0 * rivet_look::fonts::scale()).strong().color(accent));
                        ui.label(RichText::new(format!("{name} suggests {}, {}", o.new.name, o.new.title)).strong().color(v.strong_text_color()));
                        if !o.why.is_empty() {
                            ui.add(egui::Label::new(RichText::new(format!("\u{201c}{}\u{201d}", o.why)).italics()).wrap());
                        }
                        if !o.new.soul.is_empty() {
                            ui.add(egui::Label::new(RichText::new(format!("Soul: {}", o.new.soul)).small()).wrap());
                        }
                        let answers = match &model {
                            Some(m) if !o.new.model.is_empty() => format!("Answers with {m}."),
                            _ => "Answers with the default model.".to_string(),
                        };
                        ui.label(RichText::new(answers).small().color(weak));
                        if !o.first.is_empty() {
                            ui.add(egui::Label::new(RichText::new(format!("Once it's made, {name} asks it: \u{201c}{}\u{201d}", o.first)).small().color(weak)).wrap());
                        }
                        ui.horizontal(|ui| {
                            if ui.add(rivet_look::widgets::primary(ui, egui::Button::new(RichText::new("Make Rivet").color(ui.visuals().selection.stroke.color)))).on_hover_text(format!("Add {} to the sidebar", o.new.name)).clicked() {
                                answer = Some((o.id.clone(), true));
                            }
                            if ui.button("No Thanks").clicked() {
                                answer = Some((o.id.clone(), false));
                            }
                        });
                    });
                });
            });
        }
        if let Some((id, make)) = answer {
            self.answer_offer(&id, make);
        }
    }

    /// The person's answer to a card. On Burrow Bubble the server makes the Rivet, and the window
    /// hears it back; here the Rivet is made and asked what its maker wanted first.
    pub(crate) fn answer_offer(&mut self, id: &str, make: bool) {
        if self.checking {
            return;
        }
        if self.settings.on_cloud {
            if self.cloud.online != Some(true) {
                self.note = Some("Burrow Bubble can't be reached, so the suggestion wasn't answered. Try again once it's back.".into());
                return;
            }
            self.cloud.call(&self.ctx, "POST", format!("/api/v1/riveting/offers/{id}"), Some(json!({ "make": make })));
            return;
        }
        let Some(o) = self.settings.desk.offers.iter().find(|o| o.id == id).cloned() else { return };
        match self.settings.desk.answer_offer(id, make) {
            Ok(Some(new)) => {
                let pick = self.pick();
                self.team.introduce(&mut self.settings.desk, &o.from, &new, &o.first, &pick);
                self.save();
            }
            Ok(None) => self.save(),
            Err(why) => self.note = Some(why),
        }
    }

    /// Screenshot scene new-rivet: Nova suggesting Juno in Nova's chat.
    pub(crate) fn sample_offer(&mut self) {
        let s = Suggestion {
            new: NewRivet { name: "Juno".into(), title: "Reviews".into(), soul: "Curious and careful. Reads every review before saying a word.".into(), model: String::new() },
            first: "Which of Lilia, Misi and Olmsted is quietest on a Saturday night?".into(),
            why: "None of us keeps up with reviews, and Sam wants somewhere quiet.".into(),
            refused: None,
        };
        let nova = Conv::Chat("nova".into());
        let _ = self.settings.desk.offer("nova", &nova, &s);
        self.open = Some(nova);
    }
}
