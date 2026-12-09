//! The "closed unexpectedly" window every app shows once after a crash: the report as it was
//! saved (with personal details already taken out, see `rivet_xdg::crash`), and ways to share
//! it. Nothing is sent: Report on GitHub opens the app's issue form, filled in, in the browser.
//!
//! An app shows it with one line in its frame, `crash::show_unseen(ctx, &CRASH)`, after
//! `rivet_xdg::crash::install(CRASH)` in `main`.

use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use eframe::egui::{self, Id};
use rivet_xdg::crash::{self, App, Report};

/// The newest report not shown yet, shown once over the window until it's closed. Call it
/// every frame; the first call looks for a report (and marks it shown), the rest only draw it.
/// Screenshot and measuring runs (`rivet_xdg::crash::NO_WRITE`) never show one.
pub fn show_unseen(ctx: &egui::Context, app: &App) {
    show_once(ctx, app, || if crash::NO_WRITE.load(Ordering::Relaxed) { None } else { Notice::unseen(*app) });
}

fn slot_id(app: &App) -> Id {
    Id::unique(("rivet-crash-unseen", app.id))
}

fn show_once(ctx: &egui::Context, app: &App, first: impl FnOnce() -> Option<Notice>) {
    let slot = ctx.data_mut(|d| d.get_temp_mut_or_insert_with(slot_id(app), || Pending(Arc::new(Mutex::new(first())))).clone());
    let Ok(mut held) = slot.0.lock() else { return };
    if let Some(n) = held.as_mut()
        && n.show(ctx)
    {
        *held = None;
    }
}

/// Whether `show_unseen` is showing a report now (so an app can hold back its own first-run
/// windows until it's closed).
pub fn showing(ctx: &egui::Context, app: &App) -> bool {
    ctx.data(|d| d.get_temp::<Pending>(slot_id(app))).is_some_and(|p| p.0.lock().is_ok_and(|n| n.is_some()))
}

/// The notice `show_unseen` keeps between frames.
#[derive(Clone)]
struct Pending(Arc<Mutex<Option<Notice>>>);

pub struct Notice {
    pub app: App,
    pub report: Report,
    copied: bool,
    /// The report was too long for the link and was copied to paste in instead.
    cut: bool,
}

impl Notice {
    /// The newest report not shown yet, marked as shown.
    pub fn unseen(app: App) -> Option<Self> {
        let report = crash::unseen(&app)?;
        crash::mark_seen(&app, &report);
        Some(Self::new(app, report))
    }

    /// The newest report, shown or not (for screenshots and a "show the last report" button).
    pub fn latest(app: App) -> Option<Self> {
        let report = crash::reports(&app).first().and_then(|p| Report::load(p))?;
        Some(Self::new(app, report))
    }

    pub fn new(app: App, report: Report) -> Self {
        Self { app, report, copied: false, cut: false }
    }

    /// Draws the window; true when it's been closed.
    pub fn show(&mut self, ctx: &egui::Context) -> bool {
        let mut close = false;
        let frame = egui::Frame::popup(&ctx.global_style()).inner_margin(egui::Margin::same(22)).corner_radius(crate::theme::r_lg());
        let width = (ctx.content_rect().width() - 80.0).clamp(380.0, 620.0);
        let r = egui::Modal::new(Id::unique("rivet-crash-report")).frame(frame).show(ctx, |ui| {
            ui.set_width(width);
            let v = ui.visuals().clone();
            let name = self.app.name;
            let title = if self.report.closed { format!("{name} closed unexpectedly") } else { format!("{name} ran into a problem") };
            ui.label(egui::RichText::new(title).size(17.0).strong());
            ui.add_space(8.0);
            ui.add(egui::Label::new("A report was saved on this computer. Nothing has been sent anywhere.").wrap());
            ui.add_space(2.0);
            ui.add(egui::Label::new(egui::RichText::new("Names, file paths and addresses are left out, but look it over before you share it.").color(v.weak_text_color())).wrap());
            ui.add_space(12.0);
            // The report itself, selectable.
            egui::Frame::NONE.fill(v.faint_bg_color).corner_radius(crate::theme::r_md()).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                egui::ScrollArea::both().max_height(220.0).auto_shrink([false, true]).show(ui, |ui| {
                    ui.add(egui::Label::new(egui::RichText::new(&self.report.text).monospace().size(11.5)).selectable(true).extend());
                });
            });
            if self.cut {
                ui.add_space(8.0);
                ui.add(egui::Label::new(egui::RichText::new("The report was too long for the link, so it's copied. Paste it into the issue.").color(v.weak_text_color())).wrap());
            }
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                if ui.button(if self.copied { "Copied" } else { "Copy Report" }).clicked() {
                    ui.ctx().copy_text(self.report.text.clone());
                    self.copied = true;
                }
                if ui.button("Open Folder").clicked() {
                    let _ = rivet_xdg::launch::open_url(&crash::dir(&self.app).to_string_lossy());
                }
                if ui.button("Report on GitHub").on_hover_text("Opens a new issue with this report filled in, for you to check and send").clicked() {
                    let (url, full) = self.report.issue_url(&self.app);
                    if !full {
                        ui.ctx().copy_text(self.report.text.clone());
                        self.copied = true;
                        self.cut = true;
                    }
                    let _ = rivet_xdg::launch::open_url(&url);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Close").clicked() {
                        close = true;
                    }
                });
            });
        });
        close || r.should_close()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    const APP: App = App { name: "Rivet Test", id: "test", state: "rivet-test", version: "0.1.0", repo: "https://github.com/o/r" };

    fn report() -> Report {
        Report { path: PathBuf::from("/tmp/crash-20261209-101500.txt"), text: "Rivet Test 0.1.0 crash report\nWhere:   apps/x/src/y.rs:1:1\n".into(), closed: true, place: "apps/x/src/y.rs:1:1".into() }
    }

    fn frame(ctx: &egui::Context, events: Vec<egui::Event>, mut run: impl FnMut(&egui::Context)) {
        let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0))), events, ..Default::default() };
        ctx.run_ui(raw, |ui| run(ui.ctx())).textures_delta.clear();
    }

    #[test]
    fn shown_once_until_closed() {
        let ctx = egui::Context::default();
        let mut looked = 0;
        for _ in 0..3 {
            frame(&ctx, vec![], |ctx| {
                show_once(ctx, &APP, || {
                    looked += 1;
                    Some(Notice::new(APP, report()))
                })
            });
        }
        assert_eq!(looked, 1, "the report is looked for once");
        assert!(showing(&ctx, &APP));
        let esc = egui::Event::Key { key: egui::Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() };
        frame(&ctx, vec![esc], |ctx| show_once(ctx, &APP, || unreachable!()));
        assert!(!showing(&ctx, &APP));
        frame(&ctx, vec![], |ctx| show_once(ctx, &APP, || unreachable!()));
        assert!(!showing(&ctx, &APP));
    }

    #[test]
    fn nothing_to_show() {
        let ctx = egui::Context::default();
        frame(&ctx, vec![], |ctx| show_once(ctx, &APP, || None));
        assert!(!showing(&ctx, &APP));
    }
}
