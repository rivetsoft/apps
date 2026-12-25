//! The status bar along the bottom of a window: what an app is doing, what went wrong and how to
//! fix it, a line each. It stays empty while there's nothing to say. Rivet Mail and Rivet Calendar
//! share it, so a problem reads the same in both. An app with no status bar shows the same lines
//! floating over the bottom of its window (`toast`). `Lines` keeps them and takes a finished one
//! down on time, so a note lasts as long in every app.

use eframe::egui::{self, Sense, Vec2};

use crate::a11y::Access;

/// How long a line saying something finished stays up, in seconds.
pub const DONE_FOR: f64 = 6.0;
/// How long a line whose fix is Undo stays up, in seconds.
pub const UNDO_FOR: f64 = 10.0;
/// The fix button that takes back what a line says was done.
pub const UNDO: &str = "Undo";
/// [UNDO] in the person's language.
pub fn undo() -> &'static str {
    rivet_i18n::t!("status-undo")
}
/// The widest a toast gets, in points.
const TOAST_WIDTH: f32 = 520.0;

/// What a line is: under way, finished, or a problem that stays until it's fixed or dismissed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mark {
    Working,
    #[default]
    Done,
    Problem,
}

/// One line. `fix` is the button that fixes it, or empty for none. `detail` is the server's or
/// the system's own words, shown after the plain sentence in weaker text. `slot` tells apart two
/// lines about the same `who` that stay up together (an account's sync problem and its Undo
/// Send); it isn't shown.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Line {
    pub who: String,
    pub mark: Mark,
    pub text: String,
    pub detail: String,
    pub fix: String,
    pub slot: String,
}

impl Line {
    fn new(mark: Mark, text: impl Into<String>) -> Line {
        Line { mark, text: text.into(), ..Line::default() }
    }

    /// Something under way, with a spinner, until the app takes it down.
    pub fn working(text: impl Into<String>) -> Line {
        Line::new(Mark::Working, text)
    }

    /// Something finished. It goes after `DONE_FOR`.
    pub fn done(text: impl Into<String>) -> Line {
        Line::new(Mark::Done, text)
    }

    /// Something finished that can be taken back: its fix is Undo, and it goes after `UNDO_FOR`.
    pub fn undo(text: impl Into<String>) -> Line {
        Line { fix: UNDO.into(), ..Line::new(Mark::Done, text) }
    }

    /// A problem, with the system's own words in `detail` and the button that fixes it in `fix`
    /// (either may be empty). It stays until it's fixed, replaced or dismissed.
    pub fn problem(text: impl Into<String>, detail: impl Into<String>, fix: impl Into<String>) -> Line {
        Line { detail: detail.into(), fix: fix.into(), ..Line::new(Mark::Problem, text) }
    }

    /// The same line, about `who` (an account, a server), named at its start.
    pub fn about(self, who: impl Into<String>) -> Line {
        Line { who: who.into(), ..self }
    }

    /// The same line in its own slot, so it stays up beside the other lines about its `who`.
    pub fn slot(self, slot: impl Into<String>) -> Line {
        Line { slot: slot.into(), ..self }
    }

    /// How long it stays up, in seconds. None while it's under way (the app takes it down when
    /// the work ends) and for a problem (it stays until it's fixed or dismissed).
    pub fn lasts(&self) -> Option<f64> {
        match self.mark {
            Mark::Done if self.fix == UNDO => Some(UNDO_FOR),
            Mark::Done => Some(DONE_FOR),
            Mark::Working | Mark::Problem => None,
        }
    }
}

/// Which button of a line was pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click {
    Fix(usize),
    Dismiss(usize),
}

/// The bottom bar's frame, for an app that lays out its own bar (a page field, a zoom) round
/// the lines.
pub fn frame(v: &egui::Visuals) -> egui::Frame {
    egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin { left: 12, right: 12, top: 3, bottom: 4 })
}

/// The bottom bar, with the frame Mail and Calendar both use. `id` only tells the lines apart
/// from the rest of the window.
pub fn panel(ui: &mut egui::Ui, id: &str, lines: &[Line]) -> Option<Click> {
    let v = ui.ctx().global_style().visuals.clone();
    let mut act = None;
    egui::Panel::bottom(id).show_separator_line(true).frame(frame(&v)).show(ui, |ui| {
        act = bar(ui, lines);
    });
    act
}

/// The lines themselves, for a bar the app has already placed.
pub fn bar(ui: &mut egui::Ui, lines: &[Line]) -> Option<Click> {
    let mut act = None;
    ui.set_min_height(24.0);
    for (k, n) in lines.iter().enumerate() {
        if let Some(c) = row(ui, k, n) {
            act = Some(c);
        }
    }
    act
}

/// The same lines floating over the bottom of the window, for an app with no status bar: on a
/// raised card (the Retro ink in the Retro style), the newest at the bottom. Draws nothing
/// while there are no lines. `id` tells it apart from the rest of the window.
pub fn toast(ctx: &egui::Context, id: &str, lines: &[Line]) -> Option<Click> {
    toast_at(ctx, id, lines, egui::Align2::CENTER_BOTTOM, Vec2::new(0.0, -24.0))
}

/// `toast`, placed elsewhere: at `anchor` of the window, moved by `offset` (a player lifts it
/// above its controls, `CENTER_TOP` puts it under a toolbar).
pub fn toast_at(ctx: &egui::Context, id: &str, lines: &[Line], anchor: egui::Align2, offset: Vec2) -> Option<Click> {
    if lines.is_empty() {
        return None;
    }
    let width = TOAST_WIDTH.min(ctx.content_rect().width() - 48.0).max(200.0);
    let mut act = None;
    egui::Area::new(egui::Id::unique(("rivet-toast", id))).anchor(anchor, offset).order(crate::windows::OVER_CONTENT).show(ctx, |ui| {
        crate::dialog::frame(ctx).inner_margin(egui::Margin { left: 12, right: 8, top: 6, bottom: 6 }).show(ui, |ui| {
            ui.set_width(width);
            act = bar(ui, lines);
        });
    });
    act
}

/// One line of a bar or a toast.
fn row(ui: &mut egui::Ui, k: usize, n: &Line) -> Option<Click> {
    let v = ui.visuals().clone();
    let warning = crate::theme::status(ui.ctx()).warning;
    let mut act = None;
    ui.horizontal(|ui| {
        ui.set_min_height(24.0);
        ui.spacing_mut().item_spacing.x = 8.0;
        let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
        match n.mark {
            Mark::Working => crate::widgets::paint_spinner(ui, r.center(), false),
            Mark::Problem => {
                ui.painter().circle_filled(r.center(), 7.5, warning);
                ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, "!", crate::fonts::ui_font(12.0), crate::theme::on(warning));
            }
            Mark::Done => {
                let c = r.center();
                let tick = [c + Vec2::new(-5.0, 0.5), c + Vec2::new(-1.5, 4.0), c + Vec2::new(5.0, -4.0)];
                ui.painter().line(tick.to_vec(), egui::Stroke::new(1.6, v.weak_text_color()));
            }
        }
        if !n.who.is_empty() {
            ui.label(egui::RichText::new(&n.who).size(12.5 * crate::fonts::scale()).strong().color(v.strong_text_color()));
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let small = |t: &str| egui::Button::new(egui::RichText::new(t).size(12.5 * crate::fonts::scale()));
            if n.mark != Mark::Working && ui.add(small(rivet_i18n::t!("status-dismiss"))).clicked() {
                act = Some(Click::Dismiss(k));
            }
            if !n.fix.is_empty() && ui.add(small(&n.fix)).clicked() {
                act = Some(Click::Fix(k));
            }
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                let color = if n.mark == Mark::Problem { v.text_color() } else { v.weak_text_color() };
                let line = egui::Label::new(egui::RichText::new(&n.text).size(12.5 * crate::fonts::scale()).color(color)).truncate();
                let r = ui.add(line).announce();
                if !n.detail.is_empty() && !n.detail.eq_ignore_ascii_case(&n.text) {
                    ui.add(egui::Label::new(egui::RichText::new(&n.detail).size(12.0 * crate::fonts::scale()).color(v.weak_text_color())).truncate()).on_hover_text(n.detail.as_str());
                } else {
                    r.on_hover_text(n.text.as_str());
                }
            });
        });
    });
    act
}

/// The lines an app has up, each with when it was said, so a finished one goes on time: a done
/// line after `DONE_FOR`, one with Undo after `UNDO_FOR`. Problems stay until they're fixed or
/// dismissed, and work under way until the app ends it. Times are the window's clock.
#[derive(Clone, Debug, Default)]
pub struct Lines {
    /// Each line and when it was said (NaN: posted, and timed from the next frame).
    said: Vec<(Line, f64)>,
}

impl Lines {
    pub fn new() -> Lines {
        Lines::default()
    }

    /// Put up a line, in place of the one about the same `who` and `slot` (an app that says one
    /// thing at a time leaves both empty, so each line replaces the last).
    pub fn say(&mut self, ctx: &egui::Context, line: Line) {
        self.say_at(line, ctx.input(|i| i.time));
    }

    /// `say`, from code with no `egui::Context` at hand (a worker's reply, a settings change): the
    /// line's time starts at the next frame that shows the lines.
    pub fn post(&mut self, line: Line) {
        self.say_at(line, f64::NAN);
    }

    fn say_at(&mut self, line: Line, now: f64) {
        self.said.retain(|(l, _)| l.who != line.who || l.slot != line.slot);
        self.said.push((line, now));
    }

    /// Take down the work under way about `who` (in no slot of its own), once it has ended
    /// without a line of its own.
    pub fn done_working(&mut self, who: &str) {
        self.said.retain(|(l, _)| l.who != who || !l.slot.is_empty() || l.mark != Mark::Working);
    }

    /// Take down every line about `who`.
    pub fn clear(&mut self, who: &str) {
        self.said.retain(|(l, _)| l.who != who);
    }

    /// Take down the line about `who` in `slot`, leaving its other lines up.
    pub fn clear_slot(&mut self, who: &str, slot: &str) {
        self.said.retain(|(l, _)| l.who != who || l.slot != slot);
    }

    pub fn is_empty(&self) -> bool {
        self.said.is_empty()
    }

    /// The lines up now, oldest first.
    pub fn lines(&self) -> impl Iterator<Item = &Line> {
        self.said.iter().map(|(l, _)| l)
    }

    /// Take down the lines whose time is up. Gives the seconds until the next one goes.
    fn expire_at(&mut self, now: f64) -> Option<f64> {
        for (_, at) in self.said.iter_mut().filter(|(_, at)| at.is_nan()) {
            *at = now;
        }
        self.said.retain(|(l, at)| l.lasts().is_none_or(|t| now - at < t));
        self.said.iter().filter_map(|(l, at)| l.lasts().map(|t| t - (now - at))).reduce(f64::min)
    }

    /// Take down the lines whose time is up, and ask for a frame when the next one is due.
    fn tick(&mut self, ctx: &egui::Context) {
        if let Some(left) = self.expire_at(ctx.input(|i| i.time)) {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(left.max(0.05)));
        }
    }

    /// What a click did: a dismissed line is taken down here; a line whose fix was pressed is
    /// taken down and given back, for the app to do the fix.
    fn answer(&mut self, click: Option<Click>) -> Option<Line> {
        match click? {
            Click::Dismiss(k) => {
                self.said.remove(k);
                None
            }
            Click::Fix(k) => Some(self.said.remove(k).0),
        }
    }

    /// Show the lines in a status bar at the bottom of `ui` (as `panel`). Gives the line whose
    /// fix was pressed.
    pub fn panel(&mut self, ui: &mut egui::Ui, id: &str) -> Option<Line> {
        self.tick(ui.ctx());
        let lines: Vec<Line> = self.lines().cloned().collect();
        let click = panel(ui, id, &lines);
        self.answer(click)
    }

    /// Show the lines as a toast (as `toast`). Gives the line whose fix was pressed.
    pub fn toast(&mut self, ctx: &egui::Context, id: &str) -> Option<Line> {
        self.toast_at(ctx, id, egui::Align2::CENTER_BOTTOM, Vec2::new(0.0, -24.0))
    }

    /// Show the lines as a toast placed elsewhere (as `toast_at`).
    pub fn toast_at(&mut self, ctx: &egui::Context, id: &str, anchor: egui::Align2, offset: Vec2) -> Option<Line> {
        self.tick(ctx);
        let lines: Vec<Line> = self.lines().cloned().collect();
        let click = toast_at(ctx, id, &lines, anchor, offset);
        self.answer(click)
    }

    /// Show the lines in a bar the app lays out itself (as `bar`). Gives the line whose fix was
    /// pressed.
    pub fn bar(&mut self, ui: &mut egui::Ui) -> Option<Line> {
        self.tick(ui.ctx());
        let lines: Vec<Line> = self.lines().cloned().collect();
        let click = bar(ui, &lines);
        self.answer(click)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_done_line_goes_after_six_seconds_and_undo_after_ten() {
        assert_eq!(Line::done("Copied.").lasts(), Some(DONE_FOR));
        assert_eq!(Line::undo("Moved to the trash.").lasts(), Some(UNDO_FOR));
        assert_eq!(Line::undo("Moved to the trash.").fix, UNDO);
        assert_eq!(Line::problem("Couldn't connect.", "timed out", "Retry").lasts(), None);
        assert_eq!(Line::working("Copying…").lasts(), None);
        assert_eq!((DONE_FOR, UNDO_FOR), (6.0, 10.0));
    }

    #[test]
    fn lines_go_on_time_and_problems_stay() {
        let mut l = Lines::new();
        l.say_at(Line::done("Saved.").about("a"), 0.0);
        l.say_at(Line::undo("Deleted 3 notes.").about("b"), 0.0);
        l.say_at(Line::problem("Couldn't sync.", "", "Retry").about("c"), 0.0);
        l.say_at(Line::working("Syncing…").about("d"), 0.0);
        assert_eq!(l.expire_at(1.0), Some(5.0));
        assert_eq!(l.lines().count(), 4);
        assert_eq!(l.expire_at(6.5), Some(3.5));
        assert_eq!(l.lines().map(|n| n.who.as_str()).collect::<Vec<_>>(), ["b", "c", "d"]);
        assert_eq!(l.expire_at(10.5), None);
        assert_eq!(l.lines().map(|n| n.who.as_str()).collect::<Vec<_>>(), ["c", "d"]);
        assert_eq!(l.expire_at(10_000.0), None);
        assert_eq!(l.lines().count(), 2);
        l.done_working("d");
        assert_eq!(l.lines().map(|n| n.who.as_str()).collect::<Vec<_>>(), ["c"]);
    }

    #[test]
    fn a_new_line_replaces_the_one_about_the_same_thing() {
        let mut l = Lines::new();
        l.say_at(Line::working("Copying…"), 0.0);
        l.say_at(Line::done("Copied."), 1.0);
        assert_eq!(l.lines().cloned().collect::<Vec<_>>(), [Line::done("Copied.")]);
        l.say_at(Line::problem("Couldn't sign in.", "", "Sign In Again").about("me@example.com"), 2.0);
        assert_eq!(l.lines().count(), 2);
        l.clear("me@example.com");
        assert_eq!(l.lines().count(), 1);
    }

    #[test]
    fn a_line_in_its_own_slot_stays_beside_the_others_about_the_same_who() {
        let mut l = Lines::new();
        l.say_at(Line::problem("Couldn't sync.", "", "Retry").about("me@example.com"), 0.0);
        l.say_at(Line::undo("Sending in 4 seconds.").about("me@example.com").slot("sending"), 0.0);
        assert_eq!(l.lines().count(), 2);
        l.say_at(Line::undo("Sending in 3 seconds.").about("me@example.com").slot("sending"), 1.0);
        assert_eq!(l.lines().count(), 2);
        l.clear_slot("me@example.com", "sending");
        assert_eq!(l.lines().map(|n| n.text.as_str()).collect::<Vec<_>>(), ["Couldn't sync."]);
    }

    #[test]
    fn a_posted_line_is_timed_from_the_next_frame() {
        let mut l = Lines::new();
        l.post(Line::done("Saved."));
        assert_eq!(l.expire_at(100.0), Some(DONE_FOR));
        assert_eq!(l.expire_at(105.0), Some(1.0));
        assert_eq!(l.expire_at(106.5), None);
        assert!(l.is_empty());
    }

    #[test]
    fn a_fix_gives_the_line_back_and_dismiss_takes_it_down() {
        let mut l = Lines::new();
        l.say_at(Line::undo("Deleted.").about("a"), 0.0);
        l.say_at(Line::done("Saved.").about("b"), 0.0);
        assert_eq!(l.answer(Some(Click::Fix(0))), Some(Line::undo("Deleted.").about("a")));
        assert_eq!(l.answer(Some(Click::Dismiss(0))), None);
        assert!(l.is_empty());
    }

    /// One frame of an 800×600 window with a toast. Gives how many shapes it drew.
    fn run(ctx: &egui::Context, lines: &[Line]) -> usize {
        let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(800.0, 600.0))), ..Default::default() }, |ui| {
            toast(ui.ctx(), "test", lines);
        });
        out.textures_delta.clear();
        out.shapes.iter().filter(|s| !matches!(s.shape, egui::Shape::Noop)).count()
    }

    #[test]
    fn a_toast_floats_over_the_bottom_and_shows_nothing_when_empty() {
        let ctx = egui::Context::default();
        assert_eq!(run(&ctx, &[]), 0);
        run(&ctx, &[Line::undo("Moved 2 files to the trash.")]);
        run(&ctx, &[Line::undo("Moved 2 files to the trash.")]);
        let r = ctx.memory(|m| m.area_rect(egui::Id::unique(("rivet-toast", "test")))).expect("the toast is shown");
        assert!(r.width() <= TOAST_WIDTH + 40.0, "{r:?}");
        assert!((r.center().x - 400.0).abs() < 1.0, "centered: {r:?}");
        assert!(r.bottom() <= 600.0 - 20.0 && r.bottom() > 500.0, "at the bottom: {r:?}");
    }
}
