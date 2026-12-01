//! The status bar along the bottom of a window: what an app is doing, what went wrong and how to
//! fix it, a line each. It stays empty while there's nothing to say. Rivet Mail and Rivet Calendar
//! share it, so a problem reads the same in both.

use eframe::egui::{self, Rect, Sense, Vec2};

/// What a line is: under way, finished, or a problem that stays until it's fixed or dismissed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Working,
    Done,
    Problem,
}

/// One line. `fix` is the button that fixes it, or empty for none. `detail` is the server's or
/// the system's own words, shown after the plain sentence in weaker text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub who: String,
    pub mark: Mark,
    pub text: String,
    pub detail: String,
    pub fix: String,
}

/// Which button of a line was pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click {
    Fix(usize),
    Dismiss(usize),
}

/// The bottom bar, with the frame Mail and Calendar both use. `id` only tells the lines apart
/// from the rest of the window.
pub fn panel(ui: &mut egui::Ui, id: &str, lines: &[Line]) -> Option<Click> {
    let v = ui.ctx().global_style().visuals.clone();
    let mut act = None;
    egui::Panel::bottom(id).show_separator_line(true).frame(egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin { left: 12, right: 12, top: 3, bottom: 4 })).show(ui, |ui| {
        act = bar(ui, lines);
    });
    act
}

/// The lines themselves, for a bar the app has already placed.
pub fn bar(ui: &mut egui::Ui, lines: &[Line]) -> Option<Click> {
    let v = ui.visuals().clone();
    let warning = crate::theme::status(ui.ctx()).warning;
    let mut act = None;
    ui.set_min_height(24.0);
    for (k, n) in lines.iter().enumerate() {
        ui.horizontal(|ui| {
            ui.set_min_height(24.0);
            ui.spacing_mut().item_spacing.x = 8.0;
            let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
            match n.mark {
                Mark::Working => {
                    egui::Spinner::new().size(13.0).paint_at(ui, Rect::from_center_size(r.center(), Vec2::splat(13.0)));
                }
                Mark::Problem => {
                    ui.painter().circle_filled(r.center(), 7.5, warning);
                    ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, "!", crate::fonts::ui_font(12.0), crate::theme::StatusColors::on(warning));
                }
                Mark::Done => {
                    let c = r.center();
                    let tick = [c + Vec2::new(-5.0, 0.5), c + Vec2::new(-1.5, 4.0), c + Vec2::new(5.0, -4.0)];
                    ui.painter().line(tick.to_vec(), egui::Stroke::new(1.6, v.weak_text_color()));
                }
            }
            if !n.who.is_empty() {
                ui.label(egui::RichText::new(&n.who).size(12.5).strong().color(v.strong_text_color()));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let small = |t: &str| egui::Button::new(egui::RichText::new(t).size(12.5));
                if n.mark != Mark::Working && ui.add(small("Dismiss")).clicked() {
                    act = Some(Click::Dismiss(k));
                }
                if !n.fix.is_empty() && ui.add(small(&n.fix)).clicked() {
                    act = Some(Click::Fix(k));
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    let color = if n.mark == Mark::Problem { v.text_color() } else { v.weak_text_color() };
                    let line = egui::Label::new(egui::RichText::new(&n.text).size(12.5).color(color)).truncate();
                    let r = ui.add(line);
                    if !n.detail.is_empty() && !n.detail.eq_ignore_ascii_case(&n.text) {
                        ui.add(egui::Label::new(egui::RichText::new(&n.detail).size(12.0).color(v.weak_text_color())).truncate()).on_hover_text(n.detail.as_str());
                    } else {
                        r.on_hover_text(n.text.as_str());
                    }
                });
            });
        });
    }
    act
}
