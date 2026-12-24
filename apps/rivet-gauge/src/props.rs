//! A process's properties: what it is, what it uses, and what it has open, in a window of its
//! own inside the app. Its numbers follow the readings while it's open; the open files are read
//! when it opens and with Refresh.

use eframe::egui::{self, Vec2};
use rivet_i18n::{fmt, t};
use rivet_look::fonts::ui_font;
use rivet_look::prefs::card;
use rivet_look::windows::{self, WinState};
use rivet_meter::{Open, Task};

use crate::app::App;
use crate::pages::{per_second, percent1};

pub struct Props {
    pub task: Task,
    pub open: Vec<(u32, Open)>,
    win: WinState,
}

impl Props {
    /// `live` false (a screenshot) shows sample files instead of reading them.
    pub fn new(task: Task, live: bool) -> Props {
        let open = if live { rivet_meter::open_files(task.pid) } else { crate::sample::open_files() };
        Props { task, open, win: WinState::new(71, Vec2::new(560.0, 520.0)) }
    }
}

fn state_words(s: rivet_meter::State) -> &'static str {
    use rivet_meter::State::*;
    match s {
        Running => t!("state-running"),
        Sleeping => t!("state-sleeping"),
        Waiting => t!("state-waiting"),
        Stopped => t!("state-paused"),
        Zombie => t!("state-zombie"),
        Idle => t!("state-idle"),
    }
}

pub fn window(app: &mut App, ctx: &egui::Context) {
    let Some(mut p) = app.props.take() else { return };
    if let Some(now) = app.reading.tasks.iter().find(|t| t.pid == p.task.pid) {
        p.task = now.clone();
    }
    let t = p.task.clone();
    let chrome = windows::Chrome { title: t!("props-title", name = t.name.as_str()), icon: None, close: None, flush: false };
    let open = &p.open;
    let shown = windows::show(ctx, &mut p.win, &chrome, ctx.content_rect().shrink(24.0), Vec2::new(420.0, 320.0), |ui| {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            card(ui, t!("props-process"), |ui| {
                rivet_look::prefs::grid(ui, "gauge-props", |ui| {
                    let row = |ui: &mut egui::Ui, k: &str, v: String| {
                        ui.label(egui::RichText::new(k).color(ui.visuals().weak_text_color()));
                        ui.add(egui::Label::new(v).wrap());
                        ui.end_row();
                    };
                    row(ui, t!("props-command"), if t.command.is_empty() { t.name.clone() } else { t.command.clone() });
                    if !t.app.is_empty() {
                        row(ui, t!("props-app"), if t.flatpak { t!("props-flatpak", id = t.app.as_str()) } else { t.app.clone() });
                    }
                    row(ui, t!("props-ids"), t!("props-ids-value", pid = t.pid, ppid = t.ppid));
                    row(ui, t!("col-user"), t.user.clone());
                    row(ui, t!("props-state"), state_words(t.state).into());
                    row(ui, t!("props-cpu"), percent1(t.cpu));
                    row(ui, t!("col-memory"), fmt::size(t.memory));
                    row(ui, t!("col-disk"), t!("props-disk-value", read = per_second(t.io.inward), written = per_second(t.io.outward)));
                    row(ui, t!("props-threads"), t.threads.to_string());
                    row(ui, t!("props-nice"), t.nice.to_string());
                    let up = app.reading.uptime.saturating_sub(t.started);
                    row(ui, t!("props-running-for"), if up >= 3600 { t!("duration-hours", hours = up / 3600, minutes = up / 60 % 60) } else { t!("duration-minutes", minutes = (up / 60).max(1)) });
                });
            });
            ui.add_space(12.0);
            let title = t!("props-open", count = open.len());
            card(ui, &title, |ui| {
                if open.is_empty() {
                    ui.label(egui::RichText::new(t!("props-open-none")).color(ui.visuals().weak_text_color()));
                    return;
                }
                for (fd, o) in open.iter().take(200) {
                    let words = match o {
                        Open::File(p) => p.to_string_lossy().into_owned(),
                        Open::Socket(s) => s.clone(),
                        Open::Pipe => t!("props-pipe").into(),
                        Open::Other(s) => s.clone(),
                    };
                    ui.horizontal(|ui| {
                        ui.add_sized(Vec2::new(32.0, 18.0), egui::Label::new(egui::RichText::new(fd.to_string()).font(ui_font(12.5)).color(ui.visuals().weak_text_color())));
                        ui.add(egui::Label::new(egui::RichText::new(words).font(ui_font(13.0))).truncate());
                    });
                }
            });
        });
    });
    if shown.open {
        app.props = Some(p);
    }
}
