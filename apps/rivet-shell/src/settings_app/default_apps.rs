//! Default Apps: which app opens links, folders and each kind of file, a dropdown a role. The
//! choices go in the desktop's own lists through rivet-xdg, so every app follows them.

use rivet_i18n::t;
use eframe::egui::{self, Vec2};
use rivet_xdg::defaults::Role;
use rivet_xdg::launch::DesktopApp;

use super::{SettingsApp, hint, section};

/// What each role has now: read when the page shows and every two seconds after, so a change
/// made in another app shows here too.
#[derive(Default)]
pub(super) struct State {
    current: Vec<(Role, Option<String>)>,
    read_at: Option<f64>,
    /// Screenshots: Rivet's own apps and a browser, never the computer's.
    sample: Option<Vec<DesktopApp>>,
}

/// Screenshots: the app each role has, the first of these that can take it.
const SHOWN: &[&str] = &["rivet-files.desktop", "rivet-terminal.desktop", "rivet-edit.desktop", "rivet-cinema.desktop", "rivet-longshot.desktop", "rivet-reader.desktop", "rivet-vice.desktop", "rivet-calendar.desktop", "firefox.desktop"];

/// Screenshots: the apps on offer, with their icons from the source tree.
fn sample() -> Vec<DesktopApp> {
    let data = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
    let app = |id: &str, name: &str, cats: &[&str], mimes: &[&str]| DesktopApp {
        id: format!("{id}.desktop"),
        name: name.into(),
        exec: id.into(),
        icon: if id.starts_with("rivet-") { format!("{data}/{id}/data/{id}.svg") } else { id.into() },
        mimes: mimes.iter().map(|m| m.to_string()).collect(),
        categories: cats.iter().map(|c| c.to_string()).collect(),
        terminal: false,
    };
    vec![
        app("firefox", "Firefox", &["Network", "WebBrowser"], &["x-scheme-handler/http", "x-scheme-handler/https", "text/html", "application/xhtml+xml", "application/pdf"]),
        app("rivet-calendar", "Rivet Calendar", &["Office", "Calendar"], &["text/calendar", "x-scheme-handler/webcal"]),
        app("rivet-cinema", "Rivet Cinema", &["AudioVideo"], &["video/mp4", "video/x-matroska", "video/webm", "audio/mpeg", "audio/flac", "audio/ogg"]),
        app("rivet-edit", "Rivet Edit", &["Development", "TextEditor"], &["text/plain", "text/markdown", "inode/directory"]),
        app("rivet-files", "Rivet Files", &["System", "FileManager"], &["inode/directory"]),
        app("rivet-longshot", "Rivet Long Shot", &["Graphics", "Viewer"], &["image/png", "image/jpeg", "image/webp"]),
        app("rivet-notes", "Rivet Notes", &["Office", "TextEditor"], &["text/markdown", "text/plain"]),
        app("rivet-reader", "Rivet Reader", &["Office", "Viewer"], &["application/pdf", "application/x-cbz"]),
        app("rivet-terminal", "Rivet Terminal", &["System", "TerminalEmulator"], &[]),
        app("rivet-vice", "Rivet Vice", &["Utility", "Archiving"], &["application/zip", "application/x-tar", "application/x-7z-compressed"]),
    ]
}

impl SettingsApp {
    pub(super) fn default_apps_page(&mut self, ui: &mut egui::Ui) {
        let shot = self.shot.is_some();
        if shot && self.defaults.sample.is_none() {
            self.defaults.sample = Some(sample());
        }
        let now = ui.input(|i| i.time);
        let all: &[DesktopApp] = self.defaults.sample.as_deref().unwrap_or(&self.apps);
        if self.defaults.read_at.is_none_or(|t| now - t > 2.0) {
            self.defaults.read_at = Some(now);
            self.defaults.current = Role::ALL
                .iter()
                .map(|&role| {
                    // Screenshots: Rivet's own app wherever there is one, never what this computer has.
                    let id = if shot { role.apps(all).into_iter().min_by_key(|a| SHOWN.iter().position(|s| *s == a.id).unwrap_or(usize::MAX)).map(|a| a.id.clone()) } else { role.current(all).map(|a| a.id.clone()) };
                    (role, id)
                })
                .collect();
        }
        // Each role's apps, the one it has now among them even when it doesn't say it opens the type.
        let rows: Vec<(Role, Option<String>, Vec<DesktopApp>)> = self
            .defaults
            .current
            .iter()
            .map(|(role, id)| {
                let mut apps: Vec<DesktopApp> = role.apps(all).into_iter().cloned().collect();
                if let Some(cur) = id.as_ref().filter(|id| !apps.iter().any(|a| &a.id == *id)).and_then(|id| all.iter().find(|a| &a.id == id)) {
                    apps.insert(0, cur.clone());
                }
                (*role, id.clone(), apps)
            })
            .collect();
        let ctx = ui.ctx().clone();
        let icons: Vec<Vec<Option<egui::TextureHandle>>> = rows.iter().map(|(_, _, apps)| apps.iter().map(|a| self.app_texture(&ctx, a, 20.0)).collect()).collect();
        let mut picked: Option<(Role, DesktopApp)> = None;
        section(ui, "Default apps", &mut |ui| {
            rivet_look::prefs::grid(ui, "shell-default-apps", |ui| {
                for ((role, id, apps), icons) in rows.iter().zip(&icons) {
                    ui.label(role.label());
                    ui.horizontal(|ui| {
                        if apps.is_empty() {
                            hint(ui, &t!("set-default-apps-no-app-installed", lower = role.label().to_lowercase()));
                            return;
                        }
                        let at = apps.iter().position(|a| Some(&a.id) == id.as_ref());
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(20.0), egui::Sense::hover());
                        if let Some(t) = at.and_then(|i| icons[i].as_ref()) {
                            ui.painter().image(t.id(), r, egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0)), egui::Color32::WHITE);
                        }
                        let shown = at.map_or(t!("set-default-apps-none-chosen"), |i| apps[i].name.as_str());
                        egui::ComboBox::from_id_salt(("shell-default-app", *role as u8))
                            .selected_text(shown)
                            .width(240.0)
                            .height(360.0)
                            .show_ui(ui, |ui| {
                                for (i, a) in apps.iter().enumerate() {
                                    let on = Some(i) == at;
                                    let b = match &icons[i] {
                                        Some(t) => egui::Button::selectable(on, (egui::Image::from_texture(t).fit_to_exact_size(Vec2::splat(18.0)), a.name.as_str())),
                                        None => egui::Button::selectable(on, a.name.as_str()),
                                    };
                                    if ui.add(b).clicked() && !on {
                                        picked = Some((*role, a.clone()));
                                    }
                                }
                            })
                            .response
                            .accessible_name(role.label());
                    });
                    ui.end_row();
                }
            });
            ui.add_space(8.0);
            hint(ui, t!("set-default-apps-every-app-that-opens-links-and-files-follows-the"));
            if let Some(n) = self.note.as_ref().filter(|_| self.note_from == "default-apps") {
                ui.add_space(4.0);
                ui.add(egui::Label::new(egui::RichText::new(n.as_str()).size(12.0 * rivet_look::fonts::scale()).color(rivet_look::theme::status(ui.ctx()).danger)).wrap());
            }
        });
        let Some((role, app)) = picked else { return };
        let saved = if shot { Ok(()) } else { role.choose(&app) };
        match saved {
            Ok(()) => {
                if let Some(c) = self.defaults.current.iter_mut().find(|(r, _)| *r == role) {
                    c.1 = Some(app.id.clone());
                }
                self.note = None;
            }
            Err(e) => {
                self.note = Some(t!("set-default-apps-couldnt-change", lower = role.label().to_lowercase(), e = e.to_string()));
                self.note_from = "default-apps";
            }
        }
    }
}
