//! The window: a sidebar of Rivets, the room they share, and the task board.

use std::path::PathBuf;

use eframe::egui::{self, Align, Align2, Color32, Frame, Layout, Margin, RichText, ScrollArea, Stroke, TextEdit, Vec2};
use rivet_look::live::{Choice, LiveLook};
use rivet_look::theme::{self, Mode};

use crate::engine::{Desk, NewRivet, Rivet, Task, TaskState};
use crate::settings::{self, Settings};

pub const ICON_SVG: &str = include_str!("../data/riveting.svg");

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Room,
    Tasks,
}

#[derive(Clone)]
struct Draft {
    name: String,
    title: String,
    soul: String,
    model: String,
    error: String,
}

pub struct App {
    settings: Settings,
    look: LiveLook,
    selected: Option<String>,
    view: View,
    add: Option<Draft>,
    archive: Option<String>,
    note: Option<String>,
    shot: Option<rivet_kit::Shot>,
    checking: bool,
}

impl App {
    pub fn new(cc: &eframe::CreationContext, screenshot: Option<PathBuf>) -> App {
        let checking = screenshot.is_some();
        if checking {
            settings::NO_SAVE.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        let mut settings = if checking { Settings::default() } else { Settings::load() };
        if checking {
            // Checks never follow this computer's desktop, so a render is the same everywhere.
            settings.follow_desktop_colors = false;
            if let Ok(v) = std::env::var("RIVET_RIVETING_THEME") {
                settings.theme = if v == "light" { Mode::Light } else { Mode::Dark };
            } else {
                settings.theme = Mode::Dark;
            }
            // Test hook: RIVET_RIVETING_VIEW=room|tasks|empty|add|archive.
            let view_name = std::env::var("RIVET_RIVETING_VIEW").unwrap_or_else(|_| "room".into());
            settings.desk = if view_name == "empty" { Desk::empty() } else { Desk::sample() };
        }
        let view = match std::env::var("RIVET_RIVETING_VIEW").as_deref() {
            Ok("tasks") if checking => View::Tasks,
            _ => View::Room,
        };
        let selected = settings.desk.visible().next().map(|r| r.id.clone());
        let add = (checking && std::env::var("RIVET_RIVETING_VIEW").as_deref() == Ok("add")).then(Draft::empty);
        let archive = (checking && std::env::var("RIVET_RIVETING_VIEW").as_deref() == Ok("archive")).then(|| selected.clone()).flatten();
        let mut app = App { settings, look: LiveLook::new(), selected, view, add, archive, note: None, shot: screenshot.map(rivet_kit::Shot::new), checking };
        app.look.set_style(app.settings.style);
        let _ = cc;
        app
    }

    fn choice(&self) -> Choice {
        Choice { mode: self.settings.theme, accent: self.settings.accent, follow_desktop_colors: self.settings.follow_desktop_colors, text_size: self.settings.text_size }
    }

    fn save(&mut self) {
        if let Err(e) = self.settings.save() {
            self.note = Some(e);
        }
    }

    fn selected_rivet(&self) -> Option<&Rivet> {
        self.selected.as_ref().and_then(|id| self.settings.desk.visible().find(|r| &r.id == id))
    }
}

impl Draft {
    fn empty() -> Draft {
        Draft { name: String::new(), title: String::new(), soul: String::new(), model: String::new(), error: String::new() }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.look.frame(&ctx, &self.choice(), !self.checking);
        let v = ctx.global_style().visuals.clone();
        let sidebar = Frame::new().fill(v.panel_fill).inner_margin(Margin { left: 10, right: 10, top: 14, bottom: 12 });
        egui::Panel::left("roster").resizable(false).exact_size(248.0).show_separator_line(false).frame(sidebar).show(ui, |ui| self.roster(ui));
        let main = Frame::new().fill(v.window_fill()).inner_margin(Margin::same(0));
        egui::CentralPanel::default().frame(main).show(ui, |ui| self.main_column(ui));
        self.dialogs(&ctx);
        if let Some(shot) = &mut self.shot {
            shot.step(&ctx);
        }
    }
}

impl App {
    fn roster(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("Riveting").size(15.0).strong());
        ui.add_space(12.0);
        let visible: Vec<String> = self.settings.desk.visible().map(|r| r.id.clone()).collect();
        if visible.is_empty() {
            ui.label(RichText::new("No Rivets yet.").color(ui.visuals().weak_text_color()));
            ui.add_space(8.0);
            if ui.button("Add a Rivet").clicked() {
                self.add = Some(Draft::empty());
            }
            return;
        }
        let add_h = 36.0;
        ScrollArea::vertical().max_height((ui.available_height() - add_h).max(40.0)).id_salt("roster-scroll").show(ui, |ui| {
            for id in visible {
                self.row(ui, &id);
            }
        });
        ui.add_space((ui.available_height() - add_h).max(8.0));
        if ui.button("Add a Rivet").clicked() {
            self.add = Some(Draft::empty());
        }
    }

    fn row(&mut self, ui: &mut egui::Ui, id: &str) {
        let Some(rivet) = self.settings.desk.rivets.iter().find(|r| r.id == id).cloned() else { return };
        let on = self.selected.as_deref() == Some(id);
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 48.0), egui::Sense::click());
        if resp.clicked() {
            self.selected = Some(id.to_string());
        }
        if on || resp.hovered() {
            let (fill, stroke) = theme::selected_tile(ui.visuals(), ui.visuals().panel_fill);
            let fill = if on { fill } else { fill.gamma_multiply(0.45) };
            ui.painter().rect(rect, theme::r_sm(), fill, if on { stroke } else { Stroke::NONE }, egui::StrokeKind::Inside);
        }
        let face = egui::Rect::from_min_size(rect.min + Vec2::new(8.0, 8.0), Vec2::splat(32.0));
        paint_face(ui, face, &rivet);
        let text = rect.shrink2(Vec2::new(48.0, 6.0)).translate(Vec2::new(8.0, 0.0));
        ui.painter().text(text.left_top(), Align2::LEFT_TOP, &rivet.name, rivet_look::fonts::ui_font(13.5), ui.visuals().strong_text_color());
        let title_y = text.left_top() + Vec2::new(0.0, 18.0);
        ui.painter().text(title_y, Align2::LEFT_TOP, &rivet.title, rivet_look::fonts::ui_font(11.5), ui.visuals().weak_text_color());
        if rivet.lead {
            let lead = "Lead";
            let galley = ui.painter().layout_no_wrap(lead.to_string(), rivet_look::fonts::ui_font(11.0), theme::status(ui.ctx()).warning);
            let at = egui::Pos2::new(rect.right() - galley.size().x - 10.0, rect.top() + 8.0);
            ui.painter().galley(at, galley, Color32::TRANSPARENT);
        }
        ui.add_space(2.0);
    }

    fn main_column(&mut self, ui: &mut egui::Ui) {
        let room = self.settings.desk.room.name.clone();
        let title = match self.view {
            View::Room => {
                if room.is_empty() {
                    "Room".into()
                } else {
                    room.clone()
                }
            }
            View::Tasks => {
                if room.is_empty() {
                    "Tasks".into()
                } else {
                    format!("Tasks · {room}")
                }
            }
        };
        let selected = self.selected_rivet().cloned();
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.add_space(16.0);
            ui.label(RichText::new(title).size(16.0).strong());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(12.0);
                let toggle = if self.view == View::Room { "Tasks" } else { "Room" };
                if ui.button(toggle).clicked() {
                    self.view = if self.view == View::Room { View::Tasks } else { View::Room };
                }
                if let Some(r) = &selected {
                    if ui.button("Archive").clicked() {
                        self.archive = Some(r.id.clone());
                    }
                    if !r.lead && ui.button("Make Lead").clicked() && self.settings.desk.make_lead(&r.id) {
                        self.save();
                    }
                }
            });
        });
        ui.add_space(4.0);
        ui.separator();
        if let Some(note) = &self.note {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.add_space(16.0);
                ui.label(RichText::new(note).color(theme::status(ui.ctx()).danger));
            });
        }
        if self.settings.desk.visible().next().is_none() && self.settings.desk.room.lines.is_empty() {
            empty(ui, "No Rivets yet. Add one.");
            return;
        }
        match self.view {
            View::Room => self.room(ui),
            View::Tasks => self.board(ui),
        }
    }

    fn room(&self, ui: &mut egui::Ui) {
        if self.settings.desk.room.lines.is_empty() {
            empty(ui, "Nothing here yet. Name a Rivet with @, or write @everyone and the lead will split it.");
            return;
        }
        ScrollArea::vertical().id_salt("room-scroll").show(ui, |ui| {
            ui.add_space(6.0);
            for line in &self.settings.desk.room.lines {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.add_space(16.0);
                    ui.vertical(|ui| {
                        ui.set_width(ui.available_width() - 16.0);
                        ui.label(RichText::new(&line.speaker).strong());
                        ui.label(RichText::new(&line.text).color(ui.visuals().text_color()));
                        ui.add_space(8.0);
                    });
                });
                let y = ui.cursor().top();
                let stroke = ui.visuals().widgets.noninteractive.bg_stroke;
                ui.painter().hline(ui.min_rect().left() + 16.0..=ui.max_rect().right() - 16.0, y, stroke);
            }
        });
    }

    fn board(&self, ui: &mut egui::Ui) {
        if self.settings.desk.tasks.is_empty() {
            empty(ui, "No tasks yet.");
            return;
        }
        ScrollArea::vertical().id_salt("board-scroll").show(ui, |ui| {
            ui.add_space(12.0);
            for task in &self.settings.desk.tasks {
                ui.horizontal(|ui| {
                    ui.add_space(16.0);
                    task_card(ui, task);
                    ui.add_space(16.0);
                });
                ui.add_space(8.0);
            }
        });
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        self.add_dialog(ctx);
        self.archive_dialog(ctx);
    }

    fn add_dialog(&mut self, ctx: &egui::Context) {
        if self.add.is_none() {
            return;
        }
        let mut open = true;
        let mut submit = false;
        egui::Window::new("Add a Rivet").collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
            ui.set_min_width(320.0);
            let draft = self.add.as_mut().unwrap();
            field(ui, "Name", &mut draft.name);
            field(ui, "Title", &mut draft.title);
            field(ui, "Soul", &mut draft.soul);
            ui.label(RichText::new("A short note about who he is.").size(11.0).color(ui.visuals().weak_text_color()));
            field(ui, "Model", &mut draft.model);
            if !draft.error.is_empty() {
                ui.add_space(4.0);
                ui.label(RichText::new(&draft.error).color(theme::status(ui.ctx()).danger));
            }
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui.button("Add a Rivet").clicked() {
                    submit = true;
                }
                if ui.button("Cancel").clicked() {
                    open = false;
                }
            });
        });
        if submit {
            let draft = self.add.as_ref().unwrap().clone();
            match self.settings.desk.add(NewRivet { name: draft.name, title: draft.title, soul: draft.soul, model: draft.model }) {
                Ok(id) => {
                    self.selected = Some(id);
                    self.add = None;
                    self.note = None;
                    self.save();
                }
                Err(e) => {
                    if let Some(d) = &mut self.add {
                        d.error = e;
                    }
                }
            }
        } else if !open {
            self.add = None;
        }
    }

    fn archive_dialog(&mut self, ctx: &egui::Context) {
        let Some(id) = self.archive.clone() else { return };
        let name = self.settings.desk.rivets.iter().find(|r| r.id == id).map(|r| r.name.clone()).unwrap_or_else(|| "This Rivet".into());
        let mut open = true;
        let mut go = false;
        egui::Window::new(format!("Archive {name}")).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
            ui.set_min_width(300.0);
            ui.label(format!("{name} leaves the sidebar. The room keeps his lines."));
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if rivet_look::widgets::danger_button(ui, "Archive").clicked() {
                    go = true;
                }
                if ui.button("Keep Him").clicked() {
                    open = false;
                }
            });
        });
        if go {
            if self.settings.desk.archive(&id) {
                if self.selected.as_deref() == Some(&id) {
                    self.selected = self.settings.desk.visible().next().map(|r| r.id.clone());
                }
                self.note = None;
                self.save();
            }
            self.archive = None;
        } else if !open {
            self.archive = None;
        }
    }
}

fn field(ui: &mut egui::Ui, label: &str, text: &mut String) {
    ui.add_space(6.0);
    ui.label(label);
    ui.add(TextEdit::singleline(text).desired_width(300.0));
}

fn empty(ui: &mut egui::Ui, text: &str) {
    ui.add_space(28.0);
    ui.horizontal(|ui| {
        ui.add_space(16.0);
        ui.label(RichText::new(text).color(ui.visuals().weak_text_color()));
    });
}

/// A letter on a color, until a pose from `docs/mascot/scenes-retro/` is wired.
fn paint_face(ui: &egui::Ui, rect: egui::Rect, rivet: &Rivet) {
    let retro = theme::retro();
    let radius = if retro { 4.0 } else { 8.0 };
    let ink = if retro { theme::retro_ink(ui.visuals()) } else { Color32::TRANSPARENT };
    rivet_look::ink::sticker(ui.painter(), rect, &rivet_look::ink::Sticker { fill: rivet.face.color32(), ink, shadow: ink, radius, tilt: 0.0, lift: if retro { 2.0 } else { 0.0 }, line: if retro { 1.5 } else { 0.0 } });
    let letter = rivet.face.letter.to_string();
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, letter, rivet_look::fonts::ui_font(15.0), rivet_look::ink::on(rivet.face.color32()));
}

fn task_card(ui: &mut egui::Ui, task: &Task) {
    let v = ui.visuals().clone();
    let retro = theme::retro();
    let stroke = Stroke::new(if retro { 1.5 } else { 1.0 }, if retro { theme::retro_line(&v) } else { v.widgets.noninteractive.bg_stroke.color });
    let fill = rivet_look::palette::mix(v.extreme_bg_color, v.panel_fill, 0.55);
    let frame = Frame::new().fill(fill).stroke(stroke).corner_radius(theme::r_sm()).inner_margin(Margin::same(12));
    frame.show(ui, |ui| {
        ui.set_min_width((ui.available_width() - 8.0).max(120.0));
        ui.vertical(|ui| {
            ui.label(RichText::new(&task.title).strong());
            let state = task.state.label();
            let color = match task.state {
                TaskState::Done => theme::status(ui.ctx()).success,
                TaskState::Live => theme::status(ui.ctx()).info,
                TaskState::NeedsYou => theme::status(ui.ctx()).warning,
            };
            ui.label(RichText::new(format!("{} · {state}", task.rivet)).color(color).size(12.0));
        });
    });
}

#[cfg(test)]
mod face_tests {
    #[test]
    fn the_face_comment_points_at_the_mascot_set() {
        let src = include_str!("gui.rs");
        assert!(src.contains("docs/mascot/scenes-retro/"));
    }
}
