//! The file picker (when this window answers another app's Open / Save request), laid out like
//! GNOME's: a header bar with Cancel, the title and the Open / Save button; a name field under it
//! when saving; the file-type list along the bottom when the app offers one.

use std::path::PathBuf;

use eframe::egui::{self, Align2, Id, Key, Pos2, Sense, Vec2};

use super::{Action, RivetApp};
use crate::model::{Entry, Location};
use crate::picker::{self, Answer, Mode};
use rivet_i18n::t;

impl RivetApp {
    /// The asking app's name ("Firefox"), from its launcher entry.
    fn picker_app_name(&self) -> Option<String> {
        let id = picker::request()?.app.trim().to_string();
        if id.is_empty() {
            return None;
        }
        let bare = |s: &str| s.trim_end_matches(".desktop").to_lowercase();
        self.apps.iter().find(|a| bare(&a.id) == bare(&id)).map(|a| a.name.clone())
    }

    /// The title across the top (and the app asking, under it). Call right after the window
    /// header so it sits at the very top.
    pub(super) fn picker_header(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let Some(req) = picker::request() else { return };
        let fill = ctx.global_style().visuals.panel_fill;
        let app = self.picker_app_name();
        egui::Panel::top("picker-head").show_separator_line(false).frame(egui::Frame::NONE.fill(fill).inner_margin(egui::Margin { left: 12, right: 12, top: 6, bottom: 0 })).show(ui, |ui| {
            let v = ui.visuals().clone();
            // One line: the title, then the app asking in lighter type ("Save As · Firefox").
            let mut job = egui::text::LayoutJob::default();
            let fmt = |size: f32, color| egui::TextFormat { font_id: crate::fonts::ui_font(size), color, valign: egui::Align::Center, ..Default::default() };
            job.append(&req.window_title(), 0.0, fmt(14.0, v.strong_text_color()));
            if let Some(a) = &app {
                job.append(&format!("  ·  {a}"), 0.0, fmt(12.5, v.weak_text_color()));
            }
            let g = ui.painter().layout_job(job);
            let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), g.size().y.max(18.0)), Sense::hover());
            ui.painter().galley(Pos2::new(rect.center().x - g.size().x / 2.0, rect.center().y - g.size().y / 2.0), g, v.strong_text_color());
        });
    }

    /// The bottom strip: the name field when saving (or what's chosen), the app's file types,
    /// Cancel and Open / Save. Call before the other panels so it sits outermost.
    pub(super) fn picker_bar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let Some(req) = picker::request() else { return };
        self.picker_bar_for(ui, ctx, req);
    }

    fn picker_bar_for(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, req: &picker::Request) {
        let fill = ctx.global_style().visuals.panel_fill;
        let mut accept = false;
        let mut cancel = false;
        let resort = egui::Panel::bottom("picker").show_separator_line(false).frame(egui::Frame::NONE.fill(fill).inner_margin(egui::Margin::symmetric(14, 10))).show(ui, |ui| {
            let types = !req.filters.is_empty() && !req.folders_only();
            // The file-type list the app offered: beside the buttons, or on a row of its own
            // above them where the window is too narrow for the name field, the list and the
            // buttons side by side (a half-width column), so nothing overlaps.
            let narrow = types && req.mode == Mode::Save && ui.available_width() < 700.0;
            let type_list = |ui: &mut egui::Ui| {
                let current = picker::chosen_filter();
                let shown = current.and_then(|i| req.filters.get(i)).map(|f| f.name.clone()).unwrap_or_else(|| t!("picker-all-files").into());
                let mut pick = current;
                egui::ComboBox::from_id_salt("picker-type").selected_text(shown).width(170.0).show_ui(ui, |ui| {
                    for (i, f) in req.filters.iter().enumerate() {
                        ui.selectable_value(&mut pick, Some(i), f.name.as_str());
                    }
                });
                if pick == current {
                    return false;
                }
                picker::set_chosen_filter(pick);
                true
            };
            let mut resort = false;
            if narrow {
                ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 32.0), egui::Layout::right_to_left(egui::Align::Center), |ui| resort |= type_list(ui));
                ui.add_space(6.0);
            }
            ui.horizontal(|ui| {
                ui.set_min_height(32.0);
                ui.spacing_mut().item_spacing.x = 8.0;
                let v = ui.visuals().clone();
                if req.mode == Mode::Save {
                    ui.label(egui::RichText::new(t!("picker-name")).size(14.5 * rivet_look::fonts::scale()).strong().color(v.strong_text_color()));
                    // The same raised surface as the location bar (a plain box in terminal mode),
                    // outlined in the accent while you type in it.
                    let field_id = Id::unique("picker-name");
                    let focused = ui.memory(|m| m.has_focus(field_id));
                    let accent = super::accent_color(&self.s);
                    let (field_bg, shadow, mut stroke) = if self.s.terminal {
                        (v.extreme_bg_color, egui::Shadow::NONE, super::tui_line(&v))
                    } else {
                        (
                            crate::palette::mix(v.window_fill, v.text_color(), 0.04),
                            egui::Shadow { offset: [0, 1], blur: 6, spread: 0, color: egui::Color32::from_black_alpha(if v.dark_mode { 90 } else { 40 }) },
                            egui::Stroke::new(1.5, egui::Color32::TRANSPARENT),
                        )
                    };
                    if focused {
                        stroke = egui::Stroke::new(1.5, accent);
                    }
                    // As wide as the strip allows, leaving room for the types list and buttons.
                    let reserve = if types && !narrow { 420.0 } else { 220.0 };
                    let width = (ui.available_width() - reserve).clamp(120.0, 700.0);
                    let out = egui::Frame::NONE
                        .fill(field_bg)
                        .shadow(shadow)
                        .stroke(stroke)
                        .corner_radius(super::r_md())
                        .inner_margin(egui::Margin::symmetric(12, 5))
                        .show(ui, |ui| {
                            egui::TextEdit::singleline(&mut self.pick_name)
                                .id(field_id)
                                .frame(egui::Frame::NONE)
                                .font(crate::fonts::ui_font(15.0))
                                .align(Align2::LEFT_CENTER)
                                .min_size(Vec2::new(0.0, 26.0))
                                .desired_width(width)
                                .hint_text(t!("new-file-hint"))
                                .show(ui)
                        })
                        .inner;
                    // First time: focus the name with the part before the extension selected.
                    if self.pick_focus {
                        self.pick_focus = false;
                        out.response.request_focus();
                        let stem = self.pick_name.rfind('.').filter(|&i| i > 0).unwrap_or(self.pick_name.len());
                        let mut state = out.state.clone();
                        let stem_chars = self.pick_name[..stem].chars().count();
                        state.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(stem_chars))));
                        state.store(ui.ctx(), out.response.id);
                    }
                    if out.response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        accept = true;
                    }
                }
                let summary = self.picker_summary();
                if !summary.is_empty() {
                    ui.label(egui::RichText::new(summary).color(v.weak_text_color()));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let c = v.selection.bg_fill;
                    let btn = egui::Button::new(egui::RichText::new(req.accept_label()).color(v.selection.stroke.color).strong()).fill(c).min_size(Vec2::new(84.0, 32.0));
                    if ui.add_enabled(self.picker_ready(), btn).clicked() {
                        accept = true;
                    }
                    if ui.add(egui::Button::new(rivet_look::dialog::cancel()).min_size(Vec2::new(80.0, 32.0))).on_hover_text("Esc").clicked() { // check-app: allow (a key name)
                        cancel = true;
                    }
                    if types && !narrow {
                        ui.add_space(6.0);
                        resort |= type_list(ui);
                    }
                });
            });
            resort
        });
        if resort.inner {
            self.resort_all();
        }
        // Esc closes the picker when there's nothing else for it to do.
        let idle = matches!(self.dialog, super::Dialog::None)
            && !self.search_open
            && !self.path_editing
            && self.tab().selected.is_empty()
            && self.pick_confirm.is_none()
            && self.spotlight.is_none()
            && self.actions.is_none()
            && !ctx.egui_wants_keyboard_input();
        if idle && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)) {
            cancel = true;
        }
        if cancel {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if accept {
            self.picker_accept(ctx);
        }
        self.picker_confirm(ctx);
    }

    /// Right-click on an item while picking: choose it, and a few harmless extras.
    pub(super) fn picker_item_menu(&mut self, ui: &mut egui::Ui, e: &Entry) {
        if !self.tab().selected.contains(&e.path) {
            let t = self.tab_mut();
            t.selected.clear();
            t.selected.insert(e.path.clone());
        }
        let Some(req) = picker::request() else { return };
        if e.is_dir {
            if ui.button(t!("picker-open-folder")).clicked() {
                self.pending.push(Action::Navigate(Location::Dir(e.path.clone())));
            }
        } else if req.mode == Mode::Open && !req.directory {
            if ui.button(req.accept_label()).clicked() {
                self.pending.push(Action::Open(e.path.clone()));
            }
        } else if req.mode == Mode::Save && ui.button(t!("picker-use-name")).clicked() {
            self.pick_name = e.name.clone();
        }
        ui.separator();
        if ui.button(crate::keys::RENAME.words()).clicked() {
            self.pending.push(Action::Rename(e.path.clone()));
        }
        if ui.button(crate::keys::COPY_LOCATION.words()).clicked() {
            self.pending.push(Action::CopyLocation);
        }
        ui.separator();
        self.picker_hidden_toggle(ui);
    }

    /// Right-click on empty space while picking.
    pub(super) fn picker_background_menu(&mut self, ui: &mut egui::Ui) {
        if self.current_dir().is_some() && ui.button(t!("new-folder-title")).clicked() {
            self.pending.push(Action::NewFolder);
        }
        self.picker_hidden_toggle(ui);
    }

    fn picker_hidden_toggle(&mut self, ui: &mut egui::Ui) {
        if Self::menu_toggle(ui, &mut self.s.show_hidden, crate::keys::HIDDEN_FILES.words(), &self.s.keys.shown(&crate::keys::HIDDEN_FILES)) {
            self.pending.push(Action::Resort);
        }
    }

    /// "2 files selected", "Choose a folder", …
    fn picker_summary(&self) -> String {
        let Some(req) = picker::request() else { return String::new() };
        let sel = self.tab().selected_entries();
        if req.folders_only() {
            let folder = match sel.iter().find(|e| e.is_dir) {
                Some(e) => e.name.clone(),
                None => self.current_dir().and_then(|d| d.file_name().map(|n| n.to_string_lossy().to_string())).unwrap_or_else(|| "/".into()),
            };
            return match req.mode {
                Mode::SaveFiles => t!("picker-save-into", count = req.files.len(), folder = folder),
                _ => t!("picker-folder", folder = folder),
            };
        }
        // Saving: the path bar already says where.
        if req.mode == Mode::Save {
            return String::new();
        }
        let files = sel.iter().filter(|e| !e.is_dir).count();
        match files {
            0 if req.multiple => t!("picker-choose-files").into(),
            0 => t!("picker-choose-file").into(),
            1 => format!("“{}”", sel.iter().find(|e| !e.is_dir).map(|e| e.name.as_str()).unwrap_or("")),
            n => t!("picker-files-selected", count = n),
        }
    }

    fn picker_ready(&self) -> bool {
        let Some(req) = picker::request() else { return false };
        match req.mode {
            Mode::Save => {
                let n = self.pick_name.trim();
                !n.is_empty() && !n.contains('/') && self.current_dir().is_some()
            }
            _ if req.folders_only() => self.current_dir().is_some() || self.tab().selected_entries().iter().any(|e| e.is_dir),
            _ => self.tab().selected_entries().iter().any(|e| !e.is_dir),
        }
    }

    /// Double-click / Enter on an item while picking.
    pub(super) fn picker_open(&mut self, ctx: &egui::Context, p: &std::path::Path) {
        let Some(req) = picker::request() else { return };
        if p.is_dir() {
            self.navigate(Location::Dir(p.to_path_buf()));
            return;
        }
        match req.mode {
            Mode::Save => {
                if let Some(n) = p.file_name() {
                    self.pick_name = n.to_string_lossy().to_string();
                }
            }
            Mode::Open if !req.directory => self.picker_accept(ctx),
            _ => {}
        }
    }

    fn picker_accept(&mut self, ctx: &egui::Context) {
        let Some(req) = picker::request() else { return };
        if !self.picker_ready() || self.picked {
            return;
        }
        let here = self.current_dir();
        let sel = self.tab().selected_entries();
        match req.mode {
            Mode::Open if !req.directory => {
                let mut files: Vec<PathBuf> = sel.iter().filter(|e| !e.is_dir).map(|e| e.path.clone()).collect();
                if !req.multiple {
                    files.truncate(1);
                }
                self.picker_done(ctx, files);
            }
            Mode::Open => {
                let dirs: Vec<&crate::model::Entry> = sel.iter().filter(|e| e.is_dir).copied().collect();
                let chosen = match dirs.as_slice() {
                    [one] => vec![one.path.clone()],
                    many if req.multiple && !many.is_empty() => many.iter().map(|e| e.path.clone()).collect(),
                    _ => here.into_iter().collect(),
                };
                self.picker_done(ctx, chosen);
            }
            Mode::Save => {
                let Some(dir) = here else { return };
                let target = dir.join(self.pick_name.trim());
                if target.is_dir() {
                    // A folder's name: go into it instead.
                    self.navigate(Location::Dir(target));
                    self.pick_name.clear();
                } else if target.exists() {
                    self.pick_confirm = Some(vec![target]);
                } else {
                    self.picker_done(ctx, vec![target]);
                }
            }
            Mode::SaveFiles => {
                let dir = match sel.iter().find(|e| e.is_dir) {
                    Some(e) if sel.len() == 1 => e.path.clone(),
                    _ => match here {
                        Some(d) => d,
                        None => return,
                    },
                };
                let clash: Vec<PathBuf> = req.files.iter().map(|n| dir.join(n)).filter(|p| p.exists()).collect();
                if clash.is_empty() {
                    self.picker_done(ctx, vec![dir]);
                } else {
                    self.pick_confirm = Some(std::iter::once(dir).chain(clash).collect());
                }
            }
        }
    }

    /// "Replace?" before saving over existing files.
    fn picker_confirm(&mut self, ctx: &egui::Context) {
        let Some(paths) = self.pick_confirm.clone() else { return };
        let Some(req) = picker::request() else { return };
        // SaveFiles keeps the folder first, then the files that already exist.
        let (answer, clash): (Vec<PathBuf>, Vec<PathBuf>) = match req.mode {
            Mode::SaveFiles => (paths[..1].to_vec(), paths[1..].to_vec()),
            _ => (paths.clone(), paths.clone()),
        };
        let name = |p: &PathBuf| p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let (title, body) = if clash.len() == 1 {
            (t!("picker-replace-one", name = name(&clash[0])), t!("picker-replace-one-body").to_string())
        } else {
            (t!("picker-replace-many", count = clash.len()), t!("picker-replace-many-body", names = clash.iter().take(3).map(name).collect::<Vec<_>>().join(", ")))
        };
        let mut go = false;
        let mut back = false;
        let enter = rivet_look::widgets::return_default(ctx);
        let r = rivet_look::dialog::modal(ctx, "picker-replace", |ui| {
            ui.set_width(380.0);
            ui.label(egui::RichText::new(title).heading());
            ui.add_space(8.0);
            ui.add(egui::Label::new(body).wrap());
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let danger = super::status(ui.ctx()).danger;
                    if ui.add(egui::Button::new(egui::RichText::new(t!("picker-replace")).color(rivet_look::theme::on(danger))).fill(danger)).clicked() {
                        go = true;
                    }
                    if ui.button(rivet_look::dialog::cancel()).clicked() {
                        back = true;
                    }
                });
            });
        });
        if r.should_close() {
            back = true;
        }
        if go || (enter && !back) {
            self.pick_confirm = None;
            self.picker_done(ctx, answer);
        } else if back {
            self.pick_confirm = None;
        }
    }

    fn picker_done(&mut self, ctx: &egui::Context, paths: Vec<PathBuf>) {
        if paths.is_empty() {
            return;
        }
        if let Some(d) = self.current_dir() {
            picker::remember_folder(&d);
        }
        self.picked = true;
        picker::finish(Answer { paths, filter: picker::chosen_filter() });
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    /// The Save strip at a window's width: where the name field ends up, and the screen's height.
    fn name_field_at(width: f32) -> (egui::Rect, f32) {
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let dir = std::env::temp_dir().join(format!("rivet-files-pickbar-{}-{width}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut app = RivetApp::new(&cc, Settings::default(), Some(dir.clone()), Some(dir.join("unused.png")), None);
        let filter = |name: &str, glob: &str| picker::TypeFilter { name: name.into(), globs: vec![glob.into()], mimes: Vec::new() };
        let req = picker::Request { mode: Mode::Save, name: "page.html".into(), filters: vec![filter("Web page, complete", "*.html"), filter("Text files", "*.txt")], current_filter: Some(0), ..Default::default() };
        let height = 720.0;
        let screen = egui::Rect::from_min_size(Pos2::ZERO, Vec2::new(width, height));
        for _ in 0..3 {
            let raw = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
            let mut out = ctx.run_ui(raw, |ui| {
                let ctx = ui.ctx().clone();
                app.picker_bar_for(ui, &ctx, &req);
            });
            out.textures_delta.clear();
        }
        let _ = std::fs::remove_dir_all(&dir);
        (ctx.read_response(Id::unique("picker-name")).expect("the name field is drawn").rect, height)
    }

    #[test]
    fn the_save_strip_keeps_its_name_field_and_buttons_at_any_width() {
        for width in [1100.0, 700.0, 640.0, 560.0, 480.0] {
            let (field, height) = name_field_at(width);
            assert!(field.top() > height - 140.0 && field.bottom() <= height, "at {width}: the name field is at {field:?}, not along the bottom");
            assert!(field.right() <= width - 160.0, "at {width}: no room is left for Cancel and Save beside the name field ({field:?})");
        }
    }
}
