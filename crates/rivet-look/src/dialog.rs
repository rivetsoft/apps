//! A question over the window, in one frame for every app: its title, one line under it, and
//! buttons named for what they do. `confirm` asks yes or no; `ask` asks for a name or another
//! line of text. A destructive question (`Question::danger`) shows its action as an outlined
//! danger button beside "Keep It". Esc and a click outside keep things as they are, and Return
//! never confirms a destructive question: it keeps, unless the person moved the keyboard to the
//! action's own button first.

use std::hash::Hash;

use eframe::egui::{self, Key, Modifiers, Vec2};

use crate::fonts::ui_font;
use crate::theme::{StatusColors, r_button, r_lg, retro_frame, retro_ink};

/// The other button of a destructive question.
pub const KEEP: &str = "Keep It";
/// The other button of any other question.
pub const CANCEL: &str = "Cancel";
/// A dialog's width inside its margin, in points.
pub const WIDTH: f32 = 420.0;

/// The button a question was answered with: the action, or the other one (also Esc, a click
/// outside, and Return on a destructive question).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Yes,
    No,
}

/// What a dialog asks. Name `yes` for what it does ("Delete", "Create Folder"), never "OK".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Question<'a> {
    pub title: &'a str,
    /// One line under the title (empty: none): what happens, or what can't be undone.
    pub line: &'a str,
    pub yes: &'a str,
    pub no: &'a str,
    pub danger: bool,
}

impl<'a> Question<'a> {
    /// A question whose action is `yes`, beside Cancel. Return answers it with `yes`.
    pub fn new(title: &'a str, yes: &'a str) -> Question<'a> {
        Question { title, line: "", yes, no: CANCEL, danger: false }
    }

    /// A question whose action removes or loses something: `yes` is an outlined danger button,
    /// beside Keep It, and Return keeps.
    pub fn danger(title: &'a str, yes: &'a str) -> Question<'a> {
        Question { title, line: "", yes, no: KEEP, danger: true }
    }

    /// The line under the title.
    pub fn line(self, line: &'a str) -> Question<'a> {
        Question { line, ..self }
    }

    /// The other button, named for what it keeps ("Keep Editing") when Keep It or Cancel doesn't fit.
    pub fn no(self, no: &'a str) -> Question<'a> {
        Question { no, ..self }
    }
}

/// The frame of a dialog, and of anything else raised over the window (a toast): the raised
/// surface and its shadow, or in the Retro style the ink outline and a hard shadow.
pub fn frame(ctx: &egui::Context) -> egui::Frame {
    let style = ctx.global_style();
    let f = egui::Frame::window(&style).inner_margin(egui::Margin::same(24));
    if crate::style::retro(ctx) {
        let v = &style.visuals;
        f.corner_radius(r_button()).stroke(egui::Stroke::new(1.5, retro_frame(v))).shadow(egui::Shadow { offset: [4, 4], blur: 0, spread: 0, color: retro_ink(v) })
    } else {
        f.corner_radius(r_lg())
    }
}

/// Ask a yes-or-no question. Call it every frame while the question is open; it gives the
/// answer in the frame it's answered, and the app then stops calling it.
pub fn confirm(ctx: &egui::Context, id: impl Hash + std::fmt::Debug, q: &Question) -> Option<Answer> {
    show(ctx, egui::Id::unique(id), q, true, |_| false)
}

/// `confirm`, with more under the line before the buttons: a check box, a list of what is
/// about to go.
pub fn confirm_with(ctx: &egui::Context, id: impl Hash + std::fmt::Debug, q: &Question, body: impl FnOnce(&mut egui::Ui)) -> Option<Answer> {
    show(ctx, egui::Id::unique(id), q, true, |ui| {
        body(ui);
        false
    })
}

/// Ask for a line of text: a field named `label` (also its hint), with the keyboard in it from
/// the start. The action waits until something is typed, and Return in the field answers with
/// it, except on a destructive question.
pub fn ask(ctx: &egui::Context, id: impl Hash + std::fmt::Debug, q: &Question, text: &mut String, label: &str) -> Option<Answer> {
    let id = egui::Id::unique(id);
    let ready = !text.trim().is_empty();
    let opening = opening(ctx, id);
    let danger = q.danger;
    show(ctx, id, q, ready, |ui| {
        let r = ui.add(egui::TextEdit::singleline(text).id(id.with("field")).hint_text(label).desired_width(f32::INFINITY)).accessible_name(label);
        if opening {
            r.request_focus();
        }
        let enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        if enter && danger {
            r.request_focus();
        }
        enter && !danger && !text.trim().is_empty()
    })
}

/// True in the first frame a dialog is shown (it wasn't shown the frame before).
fn opening(ctx: &egui::Context, id: egui::Id) -> bool {
    let pass = ctx.cumulative_pass_nr();
    let key = id.with("rivet-dialog-shown");
    let last = ctx.data_mut(|d| {
        let last = d.get_temp::<u64>(key);
        d.insert_temp(key, pass);
        last
    });
    last.is_none_or(|l| l + 1 < pass)
}

/// The dialog: `body` goes under the line and gives true to answer Yes. `ready` is whether
/// the action can be taken yet.
fn show(ctx: &egui::Context, id: egui::Id, q: &Question, ready: bool, body: impl FnOnce(&mut egui::Ui) -> bool) -> Option<Answer> {
    // Return with no control holding the keyboard: the action, or Keep It when it's destructive.
    let ret = crate::widgets::return_default(ctx) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
    let mut answer = match (ret, q.danger) {
        (true, true) => Some(Answer::No),
        (true, false) if ready => Some(Answer::Yes),
        _ => None,
    };
    let shown = egui::Modal::new(id).frame(frame(ctx)).show(ctx, |ui| {
        ui.set_width(WIDTH);
        let v = ui.visuals().clone();
        ui.label(egui::RichText::new(q.title).heading().color(v.strong_text_color()));
        if !q.line.is_empty() {
            ui.add_space(4.0);
            ui.label(egui::RichText::new(q.line).font(ui_font(13.5)).color(v.weak_text_color()));
        }
        ui.add_space(14.0);
        if body(ui) {
            answer = Some(Answer::Yes);
        }
        ui.add_space(18.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().button_padding = Vec2::new(16.0, 7.0);
            let yes = ui.add_enabled_ui(ready, |ui| if q.danger { crate::widgets::danger_button(ui, q.yes) } else { primary(ui, q.yes) }).inner;
            if yes.clicked() {
                answer = Some(Answer::Yes);
            }
            if ui.add(egui::Button::new(q.no).corner_radius(r_button())).clicked() {
                answer = Some(Answer::No);
            }
        });
    });
    if answer.is_none() && shown.should_close() {
        answer = Some(Answer::No);
    }
    answer
}

/// The action of a question that loses nothing: filled with the accent.
fn primary(ui: &mut egui::Ui, text: &str) -> egui::Response {
    let accent = ui.visuals().selection.bg_fill;
    ui.add(egui::Button::new(egui::RichText::new(text).color(StatusColors::on(accent))).fill(accent).corner_radius(r_button()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Event, RawInput};

    fn key(key: Key) -> Event {
        Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }
    }

    /// One frame with the dialog open and `events` coming in. Gives its answer.
    fn frame(ctx: &egui::Context, events: Vec<Event>, mut show: impl FnMut(&egui::Context) -> Option<Answer>) -> Option<Answer> {
        let mut out = None;
        let mut full = ctx.run_ui(RawInput { events, ..Default::default() }, |ui| out = show(ui.ctx()));
        full.textures_delta.clear();
        out
    }

    fn delete(ctx: &egui::Context) -> Option<Answer> {
        confirm(ctx, "delete", &Question::danger("Delete “notes.txt”?", "Delete").line("This can't be undone."))
    }

    fn create(ctx: &egui::Context) -> Option<Answer> {
        confirm(ctx, "create", &Question::new("Close without saving?", "Close"))
    }

    #[test]
    fn a_destructive_question_offers_keep_it_and_others_cancel() {
        assert_eq!(Question::danger("Delete?", "Delete"), Question { title: "Delete?", line: "", yes: "Delete", no: KEEP, danger: true });
        assert_eq!(Question::new("Rename?", "Rename").no, CANCEL);
        assert_eq!(Question::new("Close?", "Close").no("Keep Editing").no, "Keep Editing");
    }

    #[test]
    fn return_never_confirms_a_destructive_question() {
        let ctx = egui::Context::default();
        // The Return that opened it doesn't answer it.
        assert_eq!(frame(&ctx, vec![key(Key::Enter)], delete), None);
        frame(&ctx, vec![], delete);
        // Return keeps.
        assert_eq!(frame(&ctx, vec![key(Key::Enter)], delete), Some(Answer::No));
    }

    #[test]
    fn return_answers_any_other_question_with_its_action() {
        let ctx = egui::Context::default();
        assert_eq!(frame(&ctx, vec![key(Key::Enter)], create), None);
        frame(&ctx, vec![], create);
        assert_eq!(frame(&ctx, vec![key(Key::Enter)], create), Some(Answer::Yes));
    }

    #[test]
    fn esc_keeps() {
        for q in [delete as fn(&egui::Context) -> Option<Answer>, create] {
            let ctx = egui::Context::default();
            frame(&ctx, vec![], q);
            frame(&ctx, vec![], q);
            assert_eq!(frame(&ctx, vec![key(Key::Escape)], q), Some(Answer::No));
        }
    }

    #[test]
    fn the_action_is_the_first_button_tab_reaches_and_return_presses_it() {
        let ctx = egui::Context::default();
        frame(&ctx, vec![], delete);
        frame(&ctx, vec![key(Key::Tab)], delete);
        frame(&ctx, vec![], delete);
        assert_eq!(frame(&ctx, vec![key(Key::Enter)], delete), Some(Answer::Yes));
        // And the next stop is Keep It.
        let ctx = egui::Context::default();
        frame(&ctx, vec![], delete);
        frame(&ctx, vec![key(Key::Tab)], delete);
        frame(&ctx, vec![key(Key::Tab)], delete);
        frame(&ctx, vec![], delete);
        assert_eq!(frame(&ctx, vec![key(Key::Enter)], delete), Some(Answer::No));
    }

    #[test]
    fn ask_starts_in_its_field_and_waits_for_a_name() {
        let ctx = egui::Context::default();
        let mut name = String::new();
        let mut new_folder = |ctx: &egui::Context| ask(ctx, "new-folder", &Question::new("New Folder", "Create"), &mut name, "Folder name");
        frame(&ctx, vec![], &mut new_folder);
        assert_eq!(ctx.memory(|m| m.focused()), Some(egui::Id::unique("new-folder").with("field")));
        // Nothing typed: Return does nothing.
        assert_eq!(frame(&ctx, vec![key(Key::Enter)], &mut new_folder), None);
        frame(&ctx, vec![], &mut new_folder);
        let id = egui::Id::unique("new-folder").with("field");
        ctx.memory_mut(|m| m.request_focus(id));
        frame(&ctx, vec![Event::Text("Photos".into())], &mut new_folder);
        assert_eq!(frame(&ctx, vec![key(Key::Enter)], &mut new_folder), Some(Answer::Yes));
        drop(new_folder);
        assert_eq!(name, "Photos");
    }

    #[test]
    fn return_in_the_field_of_a_destructive_question_answers_nothing() {
        let ctx = egui::Context::default();
        let mut typed = String::new();
        let mut erase = |ctx: &egui::Context| ask(ctx, "erase", &Question::danger("Erase the drive?", "Erase"), &mut typed, "Drive name");
        frame(&ctx, vec![], &mut erase);
        frame(&ctx, vec![Event::Text("Backup".into())], &mut erase);
        assert_eq!(frame(&ctx, vec![key(Key::Enter)], &mut erase), None);
        frame(&ctx, vec![], &mut erase);
        assert_eq!(ctx.memory(|m| m.focused()), Some(egui::Id::unique("erase").with("field")));
    }
}
