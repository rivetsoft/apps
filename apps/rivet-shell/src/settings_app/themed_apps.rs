//! Applications, Terminals and editors: the programs that take the theme's colours through a
//! file of Rivet's in their settings folder (`themed.rs`), a switch each.

use rivet_i18n::t;
use eframe::egui;

use super::controls::{self, Icon};
use super::{SettingsApp, hint, section};
use crate::themed::{self, Hook, Reload};

impl SettingsApp {
    pub(super) fn themed_apps_section(&mut self, ui: &mut egui::Ui) {
        // Screenshots show every one, as if all were installed.
        let shot = self.shot.is_some();
        let here: Vec<&themed::App> = themed::APPS.iter().filter(|a| shot || a.installed()).collect();
        // Terminals and editors in one card; the system monitor and the chat apps in the next,
        // which is there only when one of them is.
        let (tools, rest): (Vec<&themed::App>, Vec<&themed::App>) = here.into_iter().partition(|a| matches!(a.id, "kitty" | "ghostty" | "alacritty" | "foot" | "zed"));
        section(ui, "Terminals and editors", &mut |ui| self.themed_rows(ui, &tools));
        if !rest.is_empty() {
            section(ui, "Other apps", &mut |ui| self.themed_rows(ui, &rest));
        }
    }

    /// A card's apps, a switch each, with what is still to do under one that's on.
    fn themed_rows(&mut self, ui: &mut egui::Ui, here: &[&themed::App]) {
        let shot = self.shot.is_some();
        {
            if here.is_empty() {
                hint(ui, t!("set-themed-apps-none-of-kitty-ghostty-alacritty-foot-zed-or-btop"));
                return;
            }
            hint(ui, t!("set-themed-apps-each-one-turned-on-changes-with-the-wallpaper"));
            ui.add_space(4.0);
            for a in here {
                let mut on = self.s.themed_apps.iter().any(|id| id == a.id);
                if controls::switch(ui, &mut on, crate::word(&format!("themed-{}", a.id), a.name)).changed() {
                    self.s.themed_apps.retain(|id| id != a.id);
                    if on {
                        self.s.themed_apps.push(a.id.to_string());
                    }
                }
                if !on {
                    continue;
                }
                // What is still to do before it shows, and when a running one catches up.
                let later = match a.reload {
                    Reload::Later => t!("set-themed-apps-it-shows-in-windows-opened-after-a-change"),
                    _ => "",
                };
                ui.indent(("themed", a.id), |ui| match a.hook {
                    Hook::Tell(what) => hint(ui, &format!("{}{later}", crate::word(&format!("themed-{}-tell", a.id), what))),
                    Hook::Line { file, line } | Hook::FirstLine { file, line } => {
                        if !shot && a.hooked() {
                            hint(ui, later.trim());
                            return;
                        }
                        ui.horizontal(|ui| {
                            if controls::button(ui, Icon::Plus, t!("set-themed-apps-add-the-line")).on_hover_text(t!("set-themed-apps-adds-line-to", line = line, file = file)).clicked() && !shot {
                                self.note = a.hook_up().err().map(|e| t!("set-themed-apps-couldnt-add-the-line", file = file, e = e.to_string()));
                                self.note_from = "themed-line";
                            }
                            hint(ui, &format!("{}{later}", t!("set-themed-apps-reads-the-colors-once", app = a.name, file = file, line = line)));
                        });
                    }
                });
            }
            // Only this card's own trouble: the note is shared with other pages.
            if let Some(n) = self.note.as_ref().filter(|_| self.note_from == "themed-line") {
                ui.add_space(4.0);
                ui.add(egui::Label::new(egui::RichText::new(format!("{n}.")).size(12.0 * rivet_look::fonts::scale()).color(rivet_look::theme::status(ui.ctx()).danger)).wrap());
            }
        }
    }

    /// Qt apps, through qt6ct and qt5ct (`rivet_look::qt`): one switch, and the one step left
    /// when qt6ct already had settings of its own.
    pub(super) fn qt_apps_section(&mut self, ui: &mut egui::Ui) {
        use rivet_look::qt::State;
        // Screenshots show it installed and in use.
        let shot = self.shot.is_some();
        // Looked at every two seconds: a few small files.
        let ctx = ui.ctx().clone();
        let key = egui::Id::unique("qt-colors-state");
        let now = ctx.input(|i| i.time);
        let state = match ctx.data(|d| d.get_temp::<(f64, State)>(key)) {
            Some((at, s)) if now - at < 2.0 => s,
            _ => {
                let s = if shot { State::Picked } else { rivet_look::qt::state() };
                ctx.data_mut(|d| d.insert_temp(key, (now, s)));
                s
            }
        };
        section(ui, "Apps built with Qt", &mut |ui| {
            if state == State::Missing {
                hint(ui, t!("set-themed-apps-install-qt6ct-to-give-qt-apps-such-as-ladybird-t"));
                return;
            }
            controls::switch(ui, &mut self.s.qt_colors, t!("set-themed-apps-qt-apps-in-the-themes-colors"));
            if !self.s.qt_colors {
                return;
            }
            let theirs = std::env::var("QT_QPA_PLATFORMTHEME").ok().filter(|t| !shot && !t.is_empty() && !matches!(t.as_str(), "qt5ct" | "qt6ct"));
            if let Some(t) = theirs {
                hint(ui, &t!("set-themed-apps-session-names-qt-theme", theme = t.as_str()));
            } else if state == State::Other {
                ui.horizontal(|ui| {
                    if controls::button(ui, Icon::Plus, t!("set-themed-apps-use-these-colors")).on_hover_text(t!("set-themed-apps-sets-the-color-scheme-in-qt6ct-everything-else-i")).clicked() {
                        self.note = rivet_look::qt::pick().err().map(|e| t!("set-themed-apps-couldnt-set-qt6ct", e = e.to_string()));
                        self.note_from = "qt6ct";
                        ctx.data_mut(|d| d.remove::<(f64, State)>(key));
                    }
                    hint(ui, t!("set-themed-apps-qt6ct-has-colors-of-its-own-chosen"));
                });
            } else {
                hint(ui, t!("set-themed-apps-open-qt-apps-change-within-a-few-seconds-older-o"));
            }
            if let Some(n) = self.note.as_ref().filter(|_| self.note_from == "qt6ct") {
                ui.add_space(4.0);
                ui.add(egui::Label::new(egui::RichText::new(format!("{n}.")).size(12.0 * rivet_look::fonts::scale()).color(rivet_look::theme::status(ui.ctx()).danger)).wrap());
            }
        });
    }
}
