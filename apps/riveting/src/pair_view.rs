//! The pairing window: this computer joins a Rivet Cloud server with a code a paired device
//! shows (on the server's page, Pair a Device, then Computer).

use crate::gui::App;
use crate::remote::Done;
use eframe::egui;
use egui::{RichText, Vec2};
use rivet_look::windows;

pub(crate) struct PairDraft {
    pub address: String,
    pub code: String,
    pub name: String,
    pub error: Option<String>,
    pub busy: bool,
    pub win: windows::WinState,
}

impl PairDraft {
    pub fn new(address: &str) -> PairDraft {
        let name = std::fs::read_to_string("/etc/hostname").map(|h| h.trim().to_string()).unwrap_or_default();
        PairDraft { address: address.to_string(), code: String::new(), name, error: None, busy: false, win: windows::WinState::new(86, Vec2::new(420.0, 300.0)) }
    }
}

impl App {
    pub(crate) fn pair_window(&mut self, ctx: &egui::Context) {
        let Some(mut p) = self.cloud.pair.take() else { return };
        let chrome = windows::Chrome { title: "Pair This Computer".into(), icon: None, close: self.icon(ctx, "window-close-symbolic"), flush: false };
        let mut go = false;
        let mut cancel = false;
        let shown = windows::show(ctx, &mut p.win, &chrome, ctx.content_rect().shrink(16.0), Vec2::new(420.0, 300.0), |ui| {
            let weak = ui.visuals().weak_text_color();
            ui.add(egui::Label::new("On a device that's already paired, open the server's page and choose Pair a Device, then Computer, for a code.").wrap());
            ui.add_space(10.0);
            for (label, value, hint) in [("Server address", &mut p.address, "https://cloud.example.com"), ("Pairing code", &mut p.code, "000 000"), ("This computer's name", &mut p.name, "Laptop")] {
                ui.label(RichText::new(label).size(12.5).color(weak));
                let field = ui.add(egui::TextEdit::singleline(value).hint_text(hint).desired_width(f32::INFINITY));
                go |= field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                ui.add_space(6.0);
            }
            if let Some(e) = &p.error {
                ui.add(egui::Label::new(RichText::new(e).color(ui.visuals().error_fg_color)).wrap());
            }
            ui.add_space(8.0);
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 30.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let label = if p.busy { "Pairing…" } else { "Pair" };
                go |= ui.add_enabled(!p.busy, egui::Button::new(label)).clicked();
                cancel = ui.button("Cancel").clicked();
            });
        });
        if cancel || !shown.open {
            return;
        }
        if go && !p.busy && !self.checking {
            p.busy = true;
            p.error = None;
            let (address, code, name) = (p.address.clone(), p.code.clone(), p.name.clone());
            self.cloud.run(ctx, move || Done::Paired(rivet_cloud_client::Server::pair(&address, &code, &name)));
        }
        self.cloud.pair = Some(p);
    }
}
