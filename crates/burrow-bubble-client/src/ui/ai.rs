//! The AI access switches, drawn the same in every app: the app's switch for its Burrow Bubble
//! section, an item's switch, and the tag on items AI can't see. Changes run on a thread
//! (`ai::Shared`); a frame never waits.

use crate::ai::Shared;
use egui::{RichText, Sense, Vec2};
use rivet_i18n::t;

/// The tag's words, and the tooltip and name of the mark on an item AI can't see, in English.
/// Show [hidden_text] instead.
pub const HIDDEN: &str = "Hidden from AI";

/// [HIDDEN] in the person's language.
pub fn hidden_text() -> &'static str {
    t!("hidden-from-ai")
}

/// The app's switch, its hint and the last error. Off and greyed out until the server's
/// answer is in.
pub fn app_switch(ui: &mut egui::Ui, shared: &Shared, app: &str) {
    let weak = ui.visuals().weak_text_color();
    let access = shared.access();
    let mut on = access.as_ref().is_some_and(|a| a.app(app).on);
    if ui.add_enabled(access.is_some() && !shared.busy(), egui::Checkbox::new(&mut on, t!("ai-allow"))).changed() {
        shared.set_app(app, on);
    }
    ui.add(egui::Label::new(RichText::new(t!("ai-allow-hint")).small().color(weak)).wrap());
    error(ui, shared);
}

/// An item's switch, when the server lists the item. The Rivet memories vault shows it on and
/// greyed out, with why.
pub fn item_switch(ui: &mut egui::Ui, shared: &Shared, app: &str, id: &str) {
    let Some(item) = shared.access().and_then(|a| a.item(app, id).cloned()) else { return };
    if item.memories {
        ui.add_enabled(false, egui::Checkbox::new(&mut true, t!("ai-can-read")));
        ui.add(egui::Label::new(RichText::new(t!("ai-memories")).small().color(ui.visuals().weak_text_color())).wrap());
        return;
    }
    let mut on = item.ai;
    let r = ui.add_enabled(!shared.busy(), egui::Checkbox::new(&mut on, t!("ai-can-read")));
    if r.changed() {
        shared.set_item(app, id, Some(on));
    }
}

/// The last change's error, if it failed.
pub fn error(ui: &mut egui::Ui, shared: &Shared) {
    if let Some(e) = shared.error() {
        ui.add(egui::Label::new(RichText::new(e).small().color(ui.visuals().error_fg_color)).wrap());
    }
}

/// The mark beside an item's name AI can't see: Rivet's crossed-out spark (`Icon::AiOff`) in
/// `rect`, faint, saying "Hidden from AI" on hover and to a screen reader. Call it after
/// anything under it that takes clicks (a row's own interact), or its tooltip never shows.
pub fn hidden_icon(ui: &mut egui::Ui, rect: egui::Rect, id: egui::Id) -> egui::Response {
    use rivet_look::a11y::{Access, Role};
    rivet_look::icon::paint(ui.painter(), rect, rivet_look::icon::Icon::AiOff, ui.visuals().weak_text_color(), false);
    ui.interact(rect, id, Sense::hover()).role(Role::Image, hidden_text()).tip(hidden_text())
}

/// The small "Hidden from AI" tag beside an item's name: an ink tag in Retro, an outlined one
/// otherwise.
pub fn hidden_tag(ui: &mut egui::Ui) -> egui::Response {
    let v = ui.visuals().clone();
    if rivet_look::style::retro(ui.ctx()) {
        let font = rivet_look::ink::mono(10.0);
        let s = rivet_look::ink::tag_size(ui.painter(), hidden_text(), font.clone());
        let (r, resp) = ui.allocate_exact_size(s + Vec2::new(4.0, 4.0), Sense::hover());
        rivet_look::ink::tag(ui.painter(), r.center() - Vec2::new(1.0, 1.0), hidden_text(), font, v.widgets.inactive.weak_bg_fill, 0.0);
        return resp;
    }
    egui::Frame::NONE.stroke(egui::Stroke::new(1.0, v.weak_text_color())).corner_radius(rivet_look::theme::r_xs()).inner_margin(egui::Margin::symmetric(6, 1)).show(ui, |ui| ui.label(RichText::new(hidden_text()).small().color(v.weak_text_color()))).response
}
