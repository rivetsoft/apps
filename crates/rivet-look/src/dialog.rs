//! A question over the window, in one frame for every app: its title, one line under it, and
//! buttons named for what they do. `confirm` asks yes or no; `ask` asks for a name or another
//! line of text. A destructive question (`Question::danger`) shows its action as an outlined
//! danger button beside "Keep It". Esc and a click outside keep things as they are, and Return
//! never confirms a destructive question: it keeps, unless the person moved the keyboard to the
//! action's own button first. `choose` adds a third answer that loses something (Don't Save),
//! A question made with `letters` also takes Y for its action and N for the other button.
//! `ask_secret` asks for a password, `info` shows facts with one Close button, and `modal` is a
//! dialog the app lays out itself, in the same frame.

use std::hash::Hash;

use eframe::egui::{self, Key, Modifiers, Vec2};

use crate::fonts::ui_font;
use crate::theme::{StatusColors, r_button, r_lg, retro_frame, retro_ink};

/// The other button of a destructive question.
pub const KEEP: &str = "Keep It";
/// The other button of any other question.
pub const CANCEL: &str = "Cancel";
/// [KEEP] in the person's language.
pub fn keep() -> &'static str {
    rivet_i18n::t!("dialog-keep")
}

/// [CANCEL] in the person's language.
pub fn cancel() -> &'static str {
    rivet_i18n::t!("dialog-cancel")
}

/// [CLOSE] in the person's language.
pub fn close() -> &'static str {
    rivet_i18n::t!("dialog-close")
}

/// A dialog's width inside its margin, in points.
pub const WIDTH: f32 = 420.0;

/// `WIDTH`, or less where the window is too narrow for it.
fn width(ui: &egui::Ui) -> f32 {
    fitted(ui.ctx().content_rect().width())
}

/// A dialog's width in a window `window` wide: room either side for its margin and the edge,
/// and never so narrow that its buttons can't sit in a row.
fn fitted(window: f32) -> f32 {
    WIDTH.min(window - 72.0).max(240.0)
}

/// The button a question was answered with: the action, or the other one (also Esc, a click
/// outside, and Return on a destructive question).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Yes,
    No,
}

/// The button a three-answer question (`choose`) was answered with: the action, the one that
/// loses something (Don't Save), or the one that keeps things as they are (also Esc and a click
/// outside).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Yes,
    Lose,
    Keep,
}

/// The button that closes an `info` sheet.
pub const CLOSE: &str = "Close";

/// What a dialog asks. Name `yes` for what it does ("Delete", "Create Folder"), never "OK".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Question<'a> {
    pub title: &'a str,
    /// One line under the title (empty: none): what happens, or what can't be undone.
    pub line: &'a str,
    pub yes: &'a str,
    pub no: &'a str,
    pub danger: bool,
    /// Y answers Yes and N answers No, and the buttons show them.
    pub letters: bool,
}

impl<'a> Question<'a> {
    /// A question whose action is `yes`, beside Cancel. Return answers it with `yes`.
    pub fn new(title: &'a str, yes: &'a str) -> Question<'a> {
        Question { title, line: "", yes, no: cancel(), danger: false, letters: false }
    }

    /// A question whose action removes or loses something: `yes` is an outlined danger button,
    /// beside Keep It, and Return keeps.
    pub fn danger(title: &'a str, yes: &'a str) -> Question<'a> {
        Question { title, line: "", yes, no: keep(), danger: true, letters: false }
    }

    /// The line under the title.
    pub fn line(self, line: &'a str) -> Question<'a> {
        Question { line, ..self }
    }

    /// The other button, named for what it keeps ("Keep Editing") when Keep It or Cancel doesn't fit.
    pub fn no(self, no: &'a str) -> Question<'a> {
        Question { no, ..self }
    }

    /// Y for the action and N for the other button, as terminals ask before closing. Only for
    /// a question with no text field, and not for one that deletes files.
    pub fn letters(self) -> Question<'a> {
        Question { letters: true, ..self }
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

/// A short form under the title (a name and its icon): `confirm_with` whose action waits for
/// `ready`, and whose `body` gives true to answer it (Return in its field), as `ask` does.
pub fn form(ctx: &egui::Context, id: impl Hash + std::fmt::Debug, q: &Question, ready: bool, body: impl FnOnce(&mut egui::Ui) -> bool) -> Option<Answer> {
    show(ctx, egui::Id::unique(id), q, ready, body)
}

/// Ask for a line of text: a field named `label` (also its hint), with the keyboard in it from
/// the start. The action waits until something is typed, and Return in the field answers with
/// it, except on a destructive question.
pub fn ask(ctx: &egui::Context, id: impl Hash + std::fmt::Debug, q: &Question, text: &mut String, label: &str) -> Option<Answer> {
    ask_field(ctx, egui::Id::unique(id), q, text, label, false)
}

/// `ask` for a password or another secret: the field shows dots.
pub fn ask_secret(ctx: &egui::Context, id: impl Hash + std::fmt::Debug, q: &Question, text: &mut String, label: &str) -> Option<Answer> {
    ask_field(ctx, egui::Id::unique(id), q, text, label, true)
}

/// A question with three answers: the action (`q.yes`, Return with nothing focused), `lose`,
/// which loses something and is drawn as a danger button ("Don't Save"), and `q.no`, which keeps
/// things as they are (Esc, a click outside).
pub fn choose(ctx: &egui::Context, id: impl Hash + std::fmt::Debug, q: &Question, lose: &str) -> Option<Choice> {
    let ret = crate::widgets::return_default(ctx);
    let mut choice = ret.then_some(Choice::Yes);
    let shown = egui::Modal::new(egui::Id::unique(id)).frame(frame(ctx)).show(ctx, |ui| {
        ui.set_width(width(ui));
        heading(ui, q.title, q.line);
        ui.add_space(18.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().button_padding = Vec2::new(16.0, 7.0);
            if primary(ui, q.yes).clicked() {
                choice = Some(Choice::Yes);
            }
            if ui.add(egui::Button::new(q.no).corner_radius(r_button())).clicked() {
                choice = Some(Choice::Keep);
            }
            if crate::widgets::danger_button(ui, lose).clicked() {
                choice = Some(Choice::Lose);
            }
        });
    });
    if choice.is_none() && shown.should_close() {
        choice = Some(Choice::Keep);
    }
    // A Return on a focused button has been seen by it; nothing under the dialog gets it.
    crate::widgets::spend_return(ctx);
    choice
}

/// Facts about something (a file's properties, a video's details) with one Close button: a
/// title, then `body`. True in the frame it's closed (Close, Return, Esc or a click outside).
pub fn info(ctx: &egui::Context, id: impl Hash + std::fmt::Debug, title: &str, body: impl FnOnce(&mut egui::Ui)) -> bool {
    let ret = crate::widgets::return_default(ctx);
    let mut closed = ret;
    let shown = egui::Modal::new(egui::Id::unique(id)).frame(frame(ctx)).show(ctx, |ui| {
        ui.set_width(width(ui));
        heading(ui, title, "");
        ui.add_space(14.0);
        body(ui);
        ui.add_space(18.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().button_padding = Vec2::new(16.0, 7.0);
            if primary(ui, close()).clicked() {
                closed = true;
            }
        });
    });
    crate::widgets::spend_return(ctx);
    closed || shown.should_close()
}

/// A dialog the app lays out itself (a form, a list with choices), raised over the window in
/// `frame`. The app draws its own buttons; the response's `should_close` is Esc or a click
/// outside. An app with its own keys for Return takes it afterwards (`widgets::spend_return`).
pub fn modal<R>(ctx: &egui::Context, id: impl Hash + std::fmt::Debug, body: impl FnOnce(&mut egui::Ui) -> R) -> egui::ModalResponse<R> {
    egui::Modal::new(egui::Id::unique(id)).frame(frame(ctx)).show(ctx, body)
}

/// A dialog's title, and the line under it (empty: none).
fn heading(ui: &mut egui::Ui, title: &str, line: &str) {
    let v = ui.visuals().clone();
    ui.label(egui::RichText::new(title).heading().color(v.strong_text_color()));
    if !line.is_empty() {
        ui.add_space(4.0);
        ui.label(egui::RichText::new(line).font(ui_font(13.5)).color(v.weak_text_color()));
    }
}

fn ask_field(ctx: &egui::Context, id: egui::Id, q: &Question, text: &mut String, label: &str, secret: bool) -> Option<Answer> {
    let ready = !text.trim().is_empty();
    let opening = opening(ctx, id);
    let danger = q.danger;
    show(ctx, id, q, ready, |ui| {
        let r = ui.add(egui::TextEdit::singleline(text).id(id.with("field")).hint_text(label).password(secret).desired_width(f32::INFINITY)).accessible_name(label);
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
pub(crate) fn opening(ctx: &egui::Context, id: egui::Id) -> bool {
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
    let ret = crate::widgets::return_default(ctx);
    let mut answer = match (ret, q.danger) {
        (true, true) => Some(Answer::No),
        (true, false) if ready => Some(Answer::Yes),
        _ => None,
    };
    if q.letters && ready {
        answer = letter(ctx, id).or(answer);
    }
    let shown = egui::Modal::new(id).frame(frame(ctx)).show(ctx, |ui| {
        ui.set_width(width(ui));
        heading(ui, q.title, q.line);
        ui.add_space(14.0);
        if body(ui) {
            answer = Some(Answer::Yes);
        }
        ui.add_space(18.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().button_padding = Vec2::new(16.0, 7.0);
            let hint = |k: &'static str| q.letters.then_some(k);
            let yes = ui.add_enabled_ui(ready, |ui| if q.danger { crate::widgets::danger_button_hinted(ui, q.yes, hint("Y")) } else { primary_hinted(ui, q.yes, hint("Y")) }).inner;
            if yes.clicked() {
                answer = Some(Answer::Yes);
            }
            let mut no = egui::Button::new(q.no).corner_radius(r_button());
            if let Some(k) = hint("N") {
                no = no.shortcut_text(k);
            }
            if ui.add(no).clicked() {
                answer = Some(Answer::No);
            }
        });
    });
    if answer.is_none() && shown.should_close() {
        answer = Some(Answer::No);
    }
    // A Return in the field or on a focused button stops at the dialog.
    crate::widgets::spend_return(ctx);
    answer
}

/// The answer a Y or N press gives a `letters` question, taken out of the input with the text
/// it typed, so nothing under the dialog gets it. A press in the dialog's first frame was meant
/// for what was there before.
fn letter(ctx: &egui::Context, id: egui::Id) -> Option<Answer> {
    if opening(ctx, id.with("letters")) {
        return None;
    }
    ctx.input_mut(|i| {
        let yes = i.consume_key(Modifiers::NONE, Key::Y);
        let no = i.consume_key(Modifiers::NONE, Key::N);
        i.events.retain(|e| !matches!(e, egui::Event::Text(t) if matches!(t.as_str(), "y" | "Y" | "n" | "N")));
        if no { Some(Answer::No) } else { yes.then_some(Answer::Yes) }
    })
}

/// The action of a question that loses nothing: filled with the accent.
fn primary(ui: &mut egui::Ui, text: &str) -> egui::Response {
    primary_hinted(ui, text, None)
}

/// `primary` with the key that presses it beside its words.
fn primary_hinted(ui: &mut egui::Ui, text: &str, key: Option<&str>) -> egui::Response {
    use egui::class::HasClasses as _;
    let accent = ui.visuals().selection.bg_fill;
    let mut button = egui::Button::new(egui::RichText::new(text).color(StatusColors::on(accent))).fill(accent).corner_radius(r_button()).with_class(crate::theme::PRIMARY);
    if let Some(k) = key {
        button = button.shortcut_text(egui::RichText::new(k).color(StatusColors::on(accent)));
    }
    ui.add(button)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dialog_keeps_its_width_unless_the_window_is_too_narrow() {
        assert_eq!([fitted(1280.0), fitted(492.0), fitted(340.0), fitted(100.0)], [WIDTH, WIDTH, 268.0, 240.0]);
    }
    use eframe::egui::{Event, RawInput};

    fn key(key: Key) -> Event {
        Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }
    }

    /// One frame with the dialog open and `events` coming in. Gives its answer.
    fn frame<T>(ctx: &egui::Context, events: Vec<Event>, mut show: impl FnMut(&egui::Context) -> Option<T>) -> Option<T> {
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
        assert_eq!(Question::danger("Delete?", "Delete"), Question { title: "Delete?", line: "", yes: "Delete", no: KEEP, danger: true, letters: false });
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
    fn a_return_the_dialog_had_reaches_nothing_under_it() {
        // Whether Return is still there for what draws after the dialog.
        let left = |ctx: &egui::Context, events: Vec<Event>, show: &mut dyn FnMut(&egui::Context)| {
            frame(ctx, events, |ctx| {
                show(ctx);
                Some(ctx.input(|i| i.key_pressed(Key::Enter)))
            })
        };
        let ctx = egui::Context::default();
        let mut name = String::from("notes.txt");
        let mut field = |ctx: &egui::Context| {
            ask(ctx, "rename", &Question::new("Rename", "Rename"), &mut name, "Name");
        };
        left(&ctx, vec![], &mut field);
        left(&ctx, vec![], &mut field);
        assert_eq!(left(&ctx, vec![key(Key::Enter)], &mut field), Some(false), "typed in the field");
        // Tab puts the keyboard on a button, which answers to Return itself.
        let ctx = egui::Context::default();
        let mut buttons = |ctx: &egui::Context| {
            delete(ctx);
        };
        left(&ctx, vec![], &mut buttons);
        left(&ctx, vec![key(Key::Tab)], &mut buttons);
        left(&ctx, vec![], &mut buttons);
        assert!(ctx.memory(|m| m.focused()).is_some());
        assert_eq!(left(&ctx, vec![key(Key::Enter)], &mut buttons), Some(false), "on a button");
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
    fn y_and_n_answer_a_question_that_takes_them_and_no_other() {
        fn close(ctx: &egui::Context) -> Option<Answer> {
            confirm(ctx, "close", &Question::danger("Close the pane?", "Close Pane").letters())
        }
        for (k, answer) in [(Key::Y, Answer::Yes), (Key::N, Answer::No)] {
            let ctx = egui::Context::default();
            // A letter already on its way when the question opens doesn't answer it.
            assert_eq!(frame(&ctx, vec![key(k)], close), None);
            frame(&ctx, vec![], close);
            assert_eq!(frame(&ctx, vec![key(k)], close), Some(answer));
        }
        // Without `letters` they're no answer, and Ctrl+Y never is.
        let ctx = egui::Context::default();
        frame(&ctx, vec![], delete);
        frame(&ctx, vec![], delete);
        assert_eq!(frame(&ctx, vec![key(Key::Y)], delete), None);
        let ctx = egui::Context::default();
        frame(&ctx, vec![], close);
        frame(&ctx, vec![], close);
        let ctrl = Event::Key { key: Key::Y, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::COMMAND };
        assert_eq!(frame(&ctx, vec![ctrl], close), None);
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

    fn save(ctx: &egui::Context) -> Option<Choice> {
        choose(ctx, "save", &Question::new("Save changes to “notes.txt”?", "Save"), "Don't Save")
    }

    #[test]
    fn a_three_answer_question_saves_on_return_and_keeps_on_esc() {
        let ctx = egui::Context::default();
        frame(&ctx, vec![], save);
        assert_eq!(frame(&ctx, vec![key(Key::Enter)], save), Some(Choice::Yes));
        let ctx = egui::Context::default();
        frame(&ctx, vec![], save);
        frame(&ctx, vec![], save);
        assert_eq!(frame(&ctx, vec![key(Key::Escape)], save), Some(Choice::Keep));
    }

    #[test]
    fn an_info_sheet_closes_on_return_and_esc() {
        for k in [Key::Enter, Key::Escape] {
            let ctx = egui::Context::default();
            let mut sheet = |ctx: &egui::Context| {
                info(ctx, "props", "Properties", |ui| {
                    ui.label("12 pages");
                })
            };
            assert!(!frame_bool(&ctx, vec![], &mut sheet));
            frame_bool(&ctx, vec![], &mut sheet);
            assert!(frame_bool(&ctx, vec![key(k)], &mut sheet));
        }
    }

    fn frame_bool(ctx: &egui::Context, events: Vec<Event>, mut show: impl FnMut(&egui::Context) -> bool) -> bool {
        let mut out = false;
        let mut full = ctx.run_ui(RawInput { events, ..Default::default() }, |ui| out = show(ui.ctx()));
        full.textures_delta.clear();
        out
    }

    #[test]
    fn ask_secret_hides_what_is_typed() {
        let ctx = egui::Context::default();
        let mut pw = String::new();
        let mut unlock = |ctx: &egui::Context| ask_secret(ctx, "unlock", &Question::new("Unlock “guide.pdf”", "Unlock"), &mut pw, "Password");
        frame(&ctx, vec![], &mut unlock);
        frame(&ctx, vec![Event::Text("hunter2".into())], &mut unlock);
        assert_eq!(frame(&ctx, vec![key(Key::Enter)], &mut unlock), Some(Answer::Yes));
        drop(unlock);
        assert_eq!(pw, "hunter2");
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
