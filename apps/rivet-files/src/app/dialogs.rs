//! Pop-up dialogs: rename, new item, delete confirmations, open with, properties, preferences.

use eframe::egui::{self, Color32, Id, Key, Pos2, Rect, Sense, Stroke, Vec2};
use rivet_i18n::t;
use rivet_look::a11y::{Access, Role};
use rivet_look::prefs;
use std::path::Path;

use super::{ACCENTS, Action, Dialog, PrefsTab, PropsState, RivetApp};
use crate::desktop;
use crate::fsops::{self, OpKind};
use crate::icons;
use crate::keys;
use crate::launch;
use crate::palette;
use crate::places;
use crate::settings::{ThemeChoice, ToolItem, ViewMode};

fn select_stem(ctx: &egui::Context, id: Id, text: &str, is_dir: bool) {
    let (stem, _) = fsops::split_name(text, is_dir);
    if let Some(mut st) = egui::TextEdit::load_state(ctx, id) {
        st.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(stem.chars().count()))));
        st.store(ctx, id);
    }
}

/// A label with a drawn tick (the symbol isn't in every system font).
/// The name field of the Properties window with this id.
pub(super) fn props_name_id(win: u64) -> Id {
    Id::unique(("props-name", win))
}

fn check_label(ui: &mut egui::Ui, text: &str) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(16.0, 16.0), Sense::hover());
    let c = r.center();
    let col = ui.visuals().selection.bg_fill;
    ui.painter().line_segment([c + Vec2::new(-5.0, 0.0), c + Vec2::new(-1.5, 3.5)], Stroke::new(2.0, col));
    ui.painter().line_segment([c + Vec2::new(-1.5, 3.5), c + Vec2::new(5.5, -4.0)], Stroke::new(2.0, col));
    ui.add(egui::Label::new(text).truncate());
}

impl RivetApp {
    /// Compress…: a name, a format (with a one-line hint each), and where it goes.
    /// Returns true when the dialog should close.
    fn compress_dialog(&mut self, ctx: &egui::Context) -> bool {
        use crate::archive::Format;
        let Dialog::Compress { paths, name, format, focus } = &mut self.dialog else { return true };
        let mut ok = false;
        let mut cancel = false;
        let r = rivet_look::dialog::modal(ctx, "compress", |ui| {
            ui.set_width(420.0);
            let v = ui.visuals().clone();
            ui.label(egui::RichText::new(t!("compress-title")).heading());
            ui.add_space(2.0);
            let first = paths[0].file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            ui.label(egui::RichText::new(t!("compress-what", count = paths.len(), name = first)).color(v.weak_text_color()));
            ui.add_space(14.0);
            ui.label(egui::RichText::new(t!("compress-name")).small().color(v.weak_text_color()));
            let field_bg = crate::palette::mix(v.window_fill, v.text_color(), 0.06);
            egui::Frame::NONE.fill(field_bg).corner_radius(super::r_md()).inner_margin(egui::Margin::symmetric(10, 5)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    let ext_w = ui.painter().layout_no_wrap(format.ext().into(), egui::TextStyle::Body.resolve(ui.style()), Color32::WHITE).size().x;
                    let resp = ui.add(egui::TextEdit::singleline(name).frame(egui::Frame::NONE).desired_width(ui.available_width() - ext_w - 8.0));
                    if *focus {
                        resp.request_focus();
                        *focus = false;
                    }
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        ok = true;
                    }
                    ui.label(egui::RichText::new(format.ext()).color(v.weak_text_color()));
                });
            });
            ui.add_space(12.0);
            ui.label(egui::RichText::new(t!("compress-format")).small().color(v.weak_text_color()));
            ui.add_space(2.0);
            for f in Format::ALL {
                let avail = f.available();
                let chosen = *format == f;
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 40.0), if avail { Sense::click() } else { Sense::hover() });
                let resp = resp.role(Role::RadioButton, f.ext().trim_start_matches('.')).toggled(chosen).described(if avail { f.hint().to_string() } else { t!("compress-not-installed").into() });
                if chosen {
                    let (fill, stroke) = super::selected_tile(&v, v.window_fill);
                    ui.painter().rect(rect, super::r_sm(), fill, stroke, egui::StrokeKind::Inside);
                } else if resp.hovered() {
                    ui.painter().rect_filled(rect, super::r_sm(), v.widgets.hovered.weak_bg_fill);
                }
                let fg = if avail { v.text_color() } else { v.weak_text_color().gamma_multiply(0.6) };
                let (fg, sub) = if chosen { (rivet_look::theme::selected_text(&v, fg), rivet_look::theme::selected_weak(&v, v.weak_text_color())) } else { (fg, v.weak_text_color()) };
                let dot = if chosen { rivet_look::theme::selected_text(&v, v.selection.bg_fill) } else { fg };
                // radio dot
                let c = Pos2::new(rect.left() + 18.0, rect.center().y);
                ui.painter().circle_stroke(c, 6.5, Stroke::new(1.5, dot));
                if chosen {
                    ui.painter().circle_filled(c, 3.5, dot);
                }
                let x = rect.left() + 36.0;
                ui.painter().text(Pos2::new(x, rect.top() + 6.0), egui::Align2::LEFT_TOP, f.ext().trim_start_matches('.'), crate::fonts::ui_font(13.5), fg);
                let hint = if avail { f.hint().to_string() } else { t!("compress-not-installed").into() };
                ui.painter().text(Pos2::new(x, rect.top() + 22.0), egui::Align2::LEFT_TOP, hint, crate::fonts::ui_font(11.5), sub);
                if resp.clicked() {
                    *format = f;
                }
            }
            ui.add_space(14.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.spacing_mut().button_padding = Vec2::new(14.0, 5.0);
                if ui.add_enabled_ui(!name.trim().is_empty() && format.available(), |ui| rivet_look::widgets::primary_button(ui, t!("button-create"))).inner.clicked() {
                    ok = true;
                }
                if ui.button(rivet_look::dialog::cancel()).clicked() {
                    cancel = true;
                }
            });
        });
        if cancel || r.should_close() {
            return true;
        }
        if !ok {
            return false;
        }
        let name = name.trim().to_string();
        if name.contains('/') {
            self.dialog = Dialog::Message(t!("error-invalid-name-title").into(), t!("error-name-slash").into());
            return false;
        }
        let (paths, format) = (paths.clone(), *format);
        let Some(dir) = paths.first().and_then(|p| p.parent()).map(|d| d.to_path_buf()) else { return true };
        let archive = crate::fsops::unique_target(&dir, &dir.join(format!("{name}{}", format.ext())));
        self.s.compress_format = format.ext().trim_start_matches('.').to_string();
        self.dirty_settings = true;
        self.ops.push(crate::archive::spawn_compress(paths, archive, format));
        true
    }

    pub(super) fn dialogs(&mut self, ctx: &egui::Context) {
        let mut close = false;
        let mut next: Option<Dialog> = None;
        let dir = self.current_dir();
        // New Folder / New Document: its icon (textures need &mut self, so before the match).
        let new_icon = match &self.dialog {
            Dialog::NewItem { folder: true, .. } => self.icon(ctx, &["folder"], 40.0),
            Dialog::NewItem { template: Some(t), .. } => {
                let mime = self.mime.guess(t, false, false);
                let names = self.mime.icon_names(&mime);
                let refs: Vec<&str> = names.iter().map(|s| s.as_str()).chain(["text-x-generic"]).collect();
                self.icon(ctx, &refs, 40.0)
            }
            Dialog::NewItem { .. } => self.icon(ctx, &["text-x-generic", "text-plain"], 40.0),
            _ => None,
        };
        let accent = super::accent_color(&self.s);
        let terminal = self.s.terminal;
        let picking = crate::picker::active();
        match &mut self.dialog {
            Dialog::None => {}
            Dialog::Rename { path, text, focus } => {
                let r = rivet_look::dialog::modal(ctx, "rename", |ui| {
                    ui.set_width(380.0);
                    ui.heading(t!("rename-title"));
                    ui.add_space(12.0);
                    let v = ui.visuals().clone();
                    let field_bg = crate::palette::mix(v.window_fill, v.text_color(), 0.06);
                    let resp = egui::Frame::NONE.fill(field_bg).corner_radius(super::r_md()).inner_margin(egui::Margin::symmetric(10, 7)).show(ui, |ui| ui.add(egui::TextEdit::singleline(text).frame(egui::Frame::NONE).desired_width(f32::INFINITY))).inner;
                    if *focus {
                        resp.request_focus();
                        select_stem(ctx, resp.id, text, path.is_dir());
                        *focus = false;
                    }
                    let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                    ui.add_space(18.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        ui.spacing_mut().button_padding = Vec2::new(14.0, 5.0);
                        let ok = rivet_look::widgets::primary_button(ui, t!("button-rename")).clicked() || enter;
                        let cancel = ui.button(rivet_look::dialog::cancel()).clicked();
                        (ok, cancel)
                    })
                    .inner
                });
                let (ok, cancel) = r.inner;
                if ok {
                    let new = text.trim();
                    if new.is_empty() || new.contains('/') {
                        next = Some(Dialog::Message(t!("error-invalid-name-title").into(), t!("error-name-empty-or-slash").into()));
                    } else {
                        let target = path.with_file_name(new);
                        if target != *path {
                            match crate::rename::one(path, &target) {
                                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                                    next = Some(Dialog::Message(t!("error-name-used-title").into(), t!("error-name-used-folder", name = new)));
                                }
                                Err(e) => {
                                    next = Some(Dialog::Message(t!("error-rename-title").into(), t!("error-rename", name = new, error = e.to_string())));
                                }
                                Ok(()) => {
                                    self.history.record(crate::undo::Step::Renamed(path.clone(), target.clone()));
                                    let t = &mut self.tabs[self.active];
                                    t.reload(&self.mime, &self.s);
                                    t.selected.clear();
                                    t.selected.insert(target.clone());
                                    t.scroll_to = Some(target);
                                }
                            }
                        }
                        close = true;
                    }
                }
                if cancel || r.should_close() {
                    close = true;
                }
            }
            Dialog::NewItem { folder, text, focus, template } => {
                // What's wrong with the name, checked as you type (None = fine to create).
                let name = text.trim().to_string();
                let problem: Option<String> = if name.is_empty() {
                    Some(String::new())
                } else if name.contains('/') {
                    Some(t!("new-problem-slash").into())
                } else if name == "." || name == ".." {
                    Some(t!("new-problem-dots").into())
                } else if dir.as_ref().is_some_and(|d| d.join(&name).symlink_metadata().is_ok()) {
                    Some(t!("new-problem-exists", name = name.as_str()))
                } else {
                    None
                };
                let r = rivet_look::dialog::modal(ctx, "newitem", |ui| {
                    ui.set_width(400.0);
                    let v = ui.visuals().clone();
                    // Icon, title, and where it goes.
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 12.0;
                        if let Some(t) = &new_icon {
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::hover());
                            super::paint_tex(ui.painter(), t, r, Color32::WHITE);
                        }
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.label(egui::RichText::new(if *folder { t!("new-folder-title") } else { t!("new-document-title") }).heading().color(v.strong_text_color()));
                            let here = dir.as_ref().and_then(|d| d.file_name().map(|n| n.to_string_lossy().to_string())).unwrap_or_else(|| "/".into());
                            ui.label(egui::RichText::new(t!("new-in-folder", folder = here)).color(v.weak_text_color()));
                        });
                    });
                    ui.add_space(16.0);
                    // The name, on a raised field outlined in the accent while you type.
                    let field_id = Id::unique("newitem-name");
                    let focused = ui.memory(|m| m.has_focus(field_id));
                    let bad = problem.as_ref().is_some_and(|p| !p.is_empty());
                    let danger = super::status(ui.ctx()).danger;
                    let (fill, shadow, mut stroke) = if terminal {
                        (v.extreme_bg_color, egui::Shadow::NONE, super::tui_line(&v))
                    } else {
                        (crate::palette::mix(v.window_fill, v.text_color(), 0.06), egui::Shadow { offset: [0, 1], blur: 6, spread: 0, color: Color32::from_black_alpha(if v.dark_mode { 70 } else { 30 }) }, Stroke::new(1.5, Color32::TRANSPARENT))
                    };
                    if bad {
                        stroke = Stroke::new(1.5, danger);
                    } else if focused {
                        stroke = Stroke::new(1.5, accent);
                    }
                    let resp = egui::Frame::NONE
                        .fill(fill)
                        .shadow(shadow)
                        .stroke(stroke)
                        .corner_radius(super::r_md())
                        .inner_margin(egui::Margin::symmetric(12, 6))
                        .show(ui, |ui| ui.add(egui::TextEdit::singleline(text).id(field_id).frame(egui::Frame::NONE).font(crate::fonts::ui_font(15.0)).min_size(Vec2::new(0.0, 24.0)).desired_width(f32::INFINITY).hint_text(if *folder { t!("new-folder-hint") } else { t!("new-file-hint") })))
                        .inner;
                    if *focus {
                        resp.request_focus();
                        select_stem(ctx, resp.id, text, *folder);
                        *focus = false;
                    }
                    // One quiet line under the field: what's wrong, or a heads-up about hidden names.
                    ui.add_space(6.0);
                    let note = match &problem {
                        Some(p) if !p.is_empty() => Some((p.clone(), danger)),
                        None if name.starts_with('.') => Some((t!("new-hidden-note").to_string(), v.weak_text_color())),
                        _ => None,
                    };
                    let (note_text, note_color) = note.unwrap_or((String::new(), v.weak_text_color()));
                    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 16.0), Sense::hover());
                    ui.painter().text(r.left_center() + Vec2::new(2.0, 0.0), egui::Align2::LEFT_CENTER, note_text, crate::fonts::ui_font(12.0), note_color);
                    let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                    ui.add_space(14.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        ui.spacing_mut().button_padding = Vec2::new(14.0, 5.0);
                        let ok = ui.add_enabled_ui(problem.is_none(), |ui| rivet_look::widgets::primary_button(ui, t!("button-create"))).inner.clicked() || (enter && problem.is_none());
                        let cancel = ui.button(rivet_look::dialog::cancel()).clicked();
                        (ok, cancel)
                    })
                    .inner
                });
                let (ok, cancel) = r.inner;
                if ok {
                    if let Some(d) = &dir {
                        let p = d.join(&name);
                        let res = if *folder {
                            std::fs::create_dir(&p)
                        } else if let Some(t) = template {
                            std::fs::copy(t, &p).map(|_| ())
                        } else {
                            std::fs::File::create(&p).map(|_| ())
                        };
                        match res {
                            Ok(()) => {
                                self.history.record(crate::undo::Step::Created(p.clone()));
                                if picking && *folder {
                                    // Picking: a new folder is somewhere to put things, so go in.
                                    self.pending.push(Action::Navigate(crate::model::Location::Dir(p)));
                                } else {
                                    let t = &mut self.tabs[self.active];
                                    t.reload(&self.mime, &self.s);
                                    t.selected.clear();
                                    t.selected.insert(p.clone());
                                    t.scroll_to = Some(p);
                                }
                            }
                            Err(e) => next = Some(Dialog::Message(t!("error-create-title").into(), t!("error-create", name = name.as_str(), error = e.to_string()))),
                        }
                    }
                    close = true;
                }
                if cancel || r.should_close() {
                    close = true;
                }
            }
            Dialog::ConfirmDelete(_) => {
                close = self.delete_dialog(ctx);
            }
            Dialog::Compress { .. } => {
                close = self.compress_dialog(ctx);
            }
            Dialog::BulkRename(_) => {
                close = self.bulk_rename_dialog(ctx);
            }
            Dialog::Convert(_) => {
                close = self.convert_dialog(ctx);
            }
            Dialog::Resize(_) => {
                close = self.resize_dialog(ctx);
            }
            Dialog::ExtractPastLimit { archive, into } => {
                let (archive, into) = (archive.clone(), into.clone());
                let name = archive.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let (title, line, yes) = rivet_archive::past_limit_question(&name);
                match rivet_look::dialog::confirm(ctx, "extractpastlimit", &rivet_look::dialog::Question::new(&title, &yes).line(&line)) {
                    Some(rivet_look::dialog::Answer::Yes) => {
                        self.ops.push(crate::archive::spawn_extract(vec![archive], into, crate::archive::Limit::NONE));
                        close = true;
                    }
                    Some(rivet_look::dialog::Answer::No) => close = true,
                    None => {}
                }
            }
            Dialog::ConfirmEmptyTrash => {
                let n = std::fs::read_dir(places::trash_dir().join("files")).map(|r| r.count()).unwrap_or(0);
                let line = t!("empty-trash-line", count = n);
                let q = rivet_look::dialog::Question::danger(t!("empty-trash-title"), t!("menu-empty-trash")).line(&line);
                match rivet_look::dialog::confirm(ctx, "emptytrash", &q) {
                    Some(rivet_look::dialog::Answer::Yes) => {
                        self.ops.push(fsops::spawn_op(OpKind::EmptyTrash, vec![], None));
                        close = true;
                    }
                    Some(rivet_look::dialog::Answer::No) => close = true,
                    None => {}
                }
            }
            Dialog::ConfirmClose => {
                let line = match self.ops.first() {
                    Some(op) => t!("close-line", action = op.kind.verb()),
                    None => String::new(),
                };
                let q = rivet_look::dialog::Question::danger(t!("close-title"), t!("close-yes")).line(&line).no(t!("close-no"));
                match rivet_look::dialog::confirm(ctx, "confirmclose", &q) {
                    Some(rivet_look::dialog::Answer::Yes) => {
                        for op in &self.ops {
                            op.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
                        }
                        self.allow_close = true;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        close = true;
                    }
                    Some(rivet_look::dialog::Answer::No) => close = true,
                    // Everything finished while asking: close as asked.
                    None if self.ops.is_empty() => {
                        self.allow_close = true;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        close = true;
                    }
                    None => {}
                }
            }
            Dialog::Message(title, body) => {
                let shown = rivet_look::dialog::info(ctx, "msg", title, |ui| {
                    egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| ui.label(egui::RichText::new(body.as_str()).color(ui.visuals().weak_text_color())));
                });
                if shown {
                    close = true;
                }
            }
            Dialog::RenameBookmark { idx, text } => {
                let q = rivet_look::dialog::Question::new(t!("bookmark-rename-title"), t!("button-rename"));
                match rivet_look::dialog::ask(ctx, "renamebm", &q, text, t!("bookmark-rename-hint")) {
                    Some(rivet_look::dialog::Answer::Yes) => {
                        if let Some(b) = self.bookmarks.get_mut(*idx) {
                            b.label = text.trim().to_string();
                            let _ = places::rename_bookmark(&b.path, &b.label);
                        }
                        close = true;
                    }
                    Some(rivet_look::dialog::Answer::No) => close = true,
                    None => {}
                }
            }
            Dialog::OpenWith { .. } => {
                close = self.open_with_dialog(ctx);
            }
            Dialog::Crash(n) => {
                close = n.show(ctx);
            }
        }
        if let Some(n) = next {
            self.dialog = n;
        } else if close {
            self.dialog = Dialog::None;
        }
    }

    /// The delete confirmation: what's affected, how big it is, and a safe default.
    fn delete_dialog(&mut self, ctx: &egui::Context) -> bool {
        // Icons first (needs &mut self), then the dialog itself.
        let preview: Vec<(String, Option<egui::TextureHandle>)> = {
            let Dialog::ConfirmDelete(d) = &self.dialog else { return true };
            d.paths.iter().take(5).cloned().collect::<Vec<_>>()
        }
        .into_iter()
        .map(|p| {
            let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| p.display().to_string());
            let tex = crate::model::Entry::from_path(p, &self.mime).and_then(|e| self.entry_texture(ctx, &e, 48.0));
            (name, tex)
        })
        .collect();
        let Dialog::ConfirmDelete(d) = &self.dialog else { return true };
        let n = d.paths.len();
        let title = t!("delete-title", count = n, name = preview[0].0.as_str());
        let size = rivet_i18n::fmt::size(d.bytes);
        let size = if d.partial { t!("delete-size-at-least", size = size) } else { size };
        let kind = match (d.folders > 0, d.files > 0) {
            (true, true) => "both",
            (true, false) => "folders",
            _ => "files",
        };
        let summary = t!("delete-summary", kind = kind, folders = d.folders, files = d.files, size = size);
        let (allow_trash, permanent_default) = (d.allow_trash, d.permanent_default);

        let mut choice: Option<bool> = None; // Some(true) = permanently, Some(false) = trash
        let enter = rivet_look::widgets::return_default(ctx);
        let r = rivet_look::dialog::modal(ctx, "confirmdel", |ui| {
            ui.set_width(440.0);
            let v = ui.visuals().clone();
            ui.horizontal(|ui| {
                if let Some(Some(t)) = preview.first().map(|p| p.1.clone()) {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(52.0), Sense::hover());
                    super::paint_tex(ui.painter(), &t, r.shrink(2.0), Color32::WHITE);
                    if n > 1 {
                        // A count badge on the icon.
                        let c = r.right_bottom() - Vec2::splat(6.0);
                        ui.painter().circle_filled(c, 10.0, v.selection.bg_fill);
                        ui.painter().text(c, egui::Align2::CENTER_CENTER, n.min(99).to_string(), crate::fonts::ui_font(11.0), rivet_look::theme::on(v.selection.bg_fill));
                    }
                    ui.add_space(8.0);
                }
                ui.vertical(|ui| {
                    ui.add(egui::Label::new(egui::RichText::new(&title).heading()).truncate());
                    ui.label(egui::RichText::new(&summary).color(v.weak_text_color()));
                });
            });
            if n > 1 {
                ui.add_space(8.0);
                egui::Frame::NONE.fill(v.faint_bg_color).corner_radius(super::r_sm()).inner_margin(egui::Margin::symmetric(10, 8)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    for (name, tex) in &preview {
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
                            if let Some(t) = tex {
                                super::paint_tex(ui.painter(), t, r, Color32::WHITE);
                            }
                            ui.add(egui::Label::new(name.as_str()).truncate());
                        });
                    }
                    if n > preview.len() {
                        ui.label(egui::RichText::new(t!("delete-more", count = n - preview.len())).color(v.weak_text_color()));
                    }
                });
            }
            ui.add_space(10.0);
            let danger = super::status(ctx).danger;
            let warn = danger;
            if allow_trash {
                ui.label(egui::RichText::new(t!("delete-trash-line")).color(v.weak_text_color()));
            } else {
                ui.label(egui::RichText::new(t!("delete-permanent-line")).color(warn));
            }
            ui.add_space(12.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.spacing_mut().button_padding = Vec2::new(12.0, 5.0);
                // Rightmost: Move to Trash, which Return picks. Return never deletes permanently.
                let mut clicked_cancel = false;
                if permanent_default {
                    if rivet_look::widgets::danger_button(ui, t!("button-delete-permanently")).clicked() {
                        choice = Some(true);
                    }
                    if allow_trash && ui.button(t!("button-move-to-trash")).clicked() {
                        choice = Some(false);
                    }
                } else {
                    if rivet_look::widgets::primary_button(ui, t!("button-move-to-trash")).clicked() {
                        choice = Some(false);
                    }
                    if rivet_look::widgets::danger_button(ui, t!("button-delete-permanently")).clicked() {
                        choice = Some(true);
                    }
                }
                if ui.button(rivet_look::dialog::keep()).clicked() {
                    clicked_cancel = true;
                }
                clicked_cancel
            })
            .inner
        });
        // Return moves to the Trash, unless Tab has put the keyboard on another button. Where
        // only deleting permanently is offered, Return keeps the files.
        if choice.is_none() && !r.inner && enter {
            if permanent_default {
                return true;
            }
            choice = Some(false);
        }
        let paths = match &self.dialog {
            Dialog::ConfirmDelete(d) => d.paths.clone(),
            _ => return true,
        };
        match choice {
            Some(true) => {
                self.ops.push(fsops::spawn_op(OpKind::Delete, paths, None));
                true
            }
            Some(false) => {
                self.ops.push(fsops::spawn_op(OpKind::Trash, paths, None));
                true
            }
            None => r.inner || r.should_close(),
        }
    }

    fn open_with_dialog(&mut self, ctx: &egui::Context) -> bool {
        // Gather everything first (needs &mut self for icons), then draw.
        let (paths, mime, show_all, filter) = match &self.dialog {
            Dialog::OpenWith { paths, mime, show_all, filter, .. } => (paths.clone(), mime.clone(), *show_all, filter.to_lowercase()),
            _ => return true,
        };
        let desc = self.mime.describe(&mime);
        let default_id = launch::default_app(&self.apps, &mime).map(|a| a.id.clone());
        let mut recommended: Vec<usize> = launch::apps_for(&self.apps, &mime).into_iter().filter_map(|a| self.apps.iter().position(|x| x.id == a.id)).collect();
        // The current default app is always offered, even when it doesn't list this type.
        if let Some(d) = default_id.as_ref().and_then(|id| self.apps.iter().position(|x| &x.id == id))
            && !recommended.contains(&d)
        {
            recommended.insert(0, d);
        }
        let matches = |i: &usize| filter.is_empty() || self.apps[*i].name.to_lowercase().contains(&filter);
        let mut rec: Vec<usize> = recommended.iter().copied().filter(matches).collect();
        // The current default goes first.
        rec.sort_by_key(|i| Some(&self.apps[*i].id) != default_id.as_ref());
        let others: Vec<usize> = if show_all || rec.is_empty() && !filter.is_empty() { (0..self.apps.len()).filter(|i| !recommended.contains(i)).filter(matches).take(300).collect() } else { Vec::new() };
        let ppp = ctx.pixels_per_point();
        let px = (28.0 * ppp) as u32;
        let mut icons: std::collections::HashMap<usize, Option<egui::TextureHandle>> = Default::default();
        for i in rec.iter().chain(others.iter()) {
            let icon = self.apps[*i].icon.clone();
            let t = if icon.starts_with('/') { self.icons.texture_from_path(ctx, Path::new(&icon), px) } else { self.icons.app_texture(ctx, &[icon.as_str(), "application-x-executable"], px) };
            icons.insert(*i, t);
        }
        let file_icon = paths.first().and_then(|p| crate::model::Entry::from_path(p.clone(), &self.mime)).and_then(|e| self.entry_texture(ctx, &e, 48.0));
        let search_icon = self.icon(ctx, &["edit-find-symbolic", "system-search-symbolic"], 16.0);
        let names: Vec<(usize, String, bool)> = rec.iter().chain(others.iter()).map(|i| (*i, self.apps[*i].name.clone(), Some(&self.apps[*i].id) == default_id.as_ref())).collect();
        let n_rec = rec.len();

        let Dialog::OpenWith { show_all, filter, chosen, remember, focus, .. } = &mut self.dialog else { return true };
        let mut launch_now = false;
        let mut cancel = false;
        let r = rivet_look::dialog::modal(ctx, "openwith", |ui| {
            ui.set_width(460.0);
            let v = ui.visuals().clone();
            // ---- header: the file and its type
            ui.horizontal(|ui| {
                if let Some(t) = &file_icon {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(48.0), Sense::hover());
                    super::paint_tex(ui.painter(), t, r, Color32::WHITE);
                    ui.add_space(8.0);
                }
                ui.vertical(|ui| {
                    let what = t!("open-with-title", count = paths.len(), name = paths[0].file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default());
                    ui.add(egui::Label::new(egui::RichText::new(what).heading()).truncate());
                    ui.label(egui::RichText::new(&desc).color(v.weak_text_color()));
                });
            });
            ui.add_space(12.0);
            // ---- search
            rivet_look::search::SearchBox::new(filter, "files-open-with", t!("open-with-search")).icon(search_icon.as_ref()).focus(std::mem::take(focus)).show(ui);
            ui.add_space(10.0);
            // ---- list
            egui::ScrollArea::vertical().max_height(300.0).auto_shrink([false, true]).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                if names.is_empty() {
                    ui.add_space(20.0);
                    ui.vertical_centered(|ui| ui.label(egui::RichText::new(t!("open-with-none")).color(v.weak_text_color())));
                    ui.add_space(20.0);
                }
                for (row, (i, name, is_default)) in names.iter().enumerate() {
                    if row == 0 && n_rec > 0 {
                        ui.label(egui::RichText::new(t!("open-with-recommended")).small().strong().color(v.weak_text_color()));
                    }
                    if row == n_rec {
                        ui.add_space(6.0);
                        ui.label(egui::RichText::new(t!("open-with-other")).small().strong().color(v.weak_text_color()));
                    }
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 40.0), Sense::click());
                    let selected = *chosen == Some(*i);
                    let resp = resp.role(Role::ListBoxOption, name.as_str()).selected(selected);
                    let resp = if *is_default { resp.described(t!("open-with-default")) } else { resp };
                    if selected {
                        let (fill, stroke) = super::selected_tile(&v, v.window_fill);
                        ui.painter().rect_filled(rect, super::r_sm(), fill);
                        ui.painter().rect_stroke(rect, super::r_sm(), stroke, egui::StrokeKind::Inside);
                    } else if resp.hovered() {
                        ui.painter().rect_filled(rect, super::r_sm(), v.widgets.hovered.weak_bg_fill);
                    }
                    let ir = Rect::from_center_size(Pos2::new(rect.left() + 24.0, rect.center().y), Vec2::splat(28.0));
                    if let Some(Some(t)) = icons.get(i) {
                        super::paint_tex(ui.painter(), t, ir, Color32::WHITE);
                    }
                    let fg = if selected { rivet_look::theme::selected_text(&v, v.text_color()) } else { v.text_color() };
                    let galley = ui.painter().layout_no_wrap(name.clone(), crate::fonts::ui_font(13.5), fg);
                    ui.painter().galley(Pos2::new(ir.right() + 12.0, rect.center().y - galley.size().y / 2.0), galley, fg);
                    if *is_default {
                        let tag = ui.painter().layout_no_wrap(t!("open-with-default").into(), crate::fonts::ui_font(11.0), v.weak_text_color());
                        let tr = Rect::from_min_size(Pos2::new(rect.right() - tag.size().x - 22.0, rect.center().y - 9.0), Vec2::new(tag.size().x + 14.0, 18.0));
                        ui.painter().rect_filled(tr, super::r_md(), crate::palette::mix(v.window_fill, v.text_color(), 0.08));
                        ui.painter().galley(Pos2::new(tr.left() + 7.0, tr.center().y - tag.size().y / 2.0), tag, v.weak_text_color());
                    }
                    if resp.clicked() {
                        *chosen = Some(*i);
                    }
                    if resp.double_clicked() {
                        *chosen = Some(*i);
                        launch_now = true;
                    }
                }
            });
            ui.add_space(12.0);
            // ---- footer
            // The checkbox goes on a line of its own when it and the buttons don't fit on one.
            let width = |s: &str| ui.painter().layout_no_wrap(s.to_string(), egui::TextStyle::Button.resolve(ui.style()), Color32::WHITE).size().x;
            let fits = width(t!("open-with-remember")) + 40.0 + width(t!("button-open")) + width(rivet_look::dialog::cancel()) + 2.0 * 28.0 + 8.0 < ui.available_width();
            if !fits {
                ui.checkbox(remember, t!("open-with-remember"));
            }
            ui.horizontal(|ui| {
                if fits {
                    ui.checkbox(remember, t!("open-with-remember"));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    ui.spacing_mut().button_padding = Vec2::new(14.0, 5.0);
                    if ui.add_enabled_ui(chosen.is_some(), |ui| rivet_look::widgets::primary_button(ui, t!("button-open"))).inner.clicked() {
                        launch_now = true;
                    }
                    if ui.button(rivet_look::dialog::cancel()).clicked() {
                        cancel = true;
                    }
                });
            });
            ui.add_space(2.0);
            let label = if *show_all { t!("open-with-show-recommended") } else { t!("open-with-show-all") };
            if ui.add(egui::Label::new(egui::RichText::new(label).small().color(v.hyperlink_color)).sense(Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                *show_all = !*show_all;
            }
        });
        if ctx.input(|i| i.key_pressed(Key::Enter)) && chosen.is_some() && !cancel {
            launch_now = true;
        }
        if launch_now && let Some(i) = *chosen {
            if *remember {
                let id = self.apps[i].id.clone();
                match launch::set_default_app(&id, &mime) {
                    Ok(()) => self.flash(&t!("flash-default-app", app = self.apps[i].name.as_str(), kind = desc.as_str())),
                    Err(e) => self.flash(&e),
                }
            }
            self.pending.push(Action::Launch(i, paths));
            return true;
        }
        cancel || r.should_close()
    }

    /// All open Properties windows.
    pub(super) fn properties_windows(&mut self, ctx: &egui::Context) {
        let mut list = std::mem::take(&mut self.props);
        list.retain_mut(|(win, st)| self.properties_window(ctx, win, st));
        // Windows opened meanwhile (none normally) go after the existing ones.
        list.append(&mut self.props);
        self.props = list;
    }

    /// One Properties window; returns false once it is closed.
    fn properties_window(&mut self, ctx: &egui::Context, win: &mut super::windows::WinState, st: &mut PropsState) -> bool {
        let tex = {
            st.entry.clone().and_then(|e| {
                let names = if e.is_dir {
                    let s = places::special_folder_icon(&e.path, &self.user_dirs).unwrap_or("folder");
                    vec![s.to_string(), "folder".into()]
                } else {
                    self.mime.icon_names(&e.mime)
                };
                let refs: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
                let ppp = ctx.pixels_per_point();
                self.icons.texture(ctx, &refs, (64.0 * ppp) as u32)
            })
        };
        let desc = st.entry.as_ref().map(|e| self.mime.describe(&e.mime)).unwrap_or_default();
        let mut apply_mode: Option<u32> = None;
        let mut rename: Option<String> = None;
        // Just "Properties": the name is right below in the window, and long names
        // would crowd the title bar.
        let title = t!("props-title").to_string();
        let mut chrome = self.window_chrome(&title, &["document-properties-symbolic", "dialog-information-symbolic"], ctx);
        if let Some(t) = &tex {
            chrome.icon = Some(t.clone());
        }
        let area = self.window_area(ctx);
        let created = std::fs::metadata(&st.path).ok().and_then(|m| m.created().ok());
        let accessed = std::fs::metadata(&st.path).ok().and_then(|m| m.accessed().ok());
        let name_id = props_name_id(win.id);
        let shown = super::windows::show(ctx, win, &chrome, area, Vec2::new(420.0, 300.0), |ui| {
            let v = ui.visuals().clone();
            let weak = v.weak_text_color();
            let card_fill = v.faint_bg_color;
            ui.spacing_mut().item_spacing = Vec2::new(10.0, 8.0);
            ui.add_space(6.0);
            // ---- header: icon, editable name, one-line summary
            ui.horizontal(|ui| {
                if let Some(t) = &tex {
                    ui.add(egui::Image::from_texture(t).fit_to_exact_size(Vec2::splat(56.0)));
                }
                ui.add_space(6.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    let field_bg = crate::palette::mix(v.window_fill, v.text_color(), 0.06);
                    let r = egui::Frame::NONE
                        .fill(field_bg)
                        .corner_radius(super::r_md())
                        .inner_margin(egui::Margin::symmetric(10, 6))
                        .show(ui, |ui| ui.add(egui::TextEdit::singleline(&mut st.name).id(name_id).frame(egui::Frame::NONE).font(crate::fonts::ui_font(15.0)).desired_width(f32::INFINITY)))
                        .inner;
                    if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        rename = Some(st.name.clone());
                    }
                    // Esc puts the name back, and is spent: the next one closes the window.
                    if r.lost_focus() && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)) {
                        st.name = st.path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "/".into());
                    }
                    let summary = match &st.entry {
                        Some(e) if e.is_dir => match st.size {
                            Some((bytes, count, _)) => t!("props-summary-folder", kind = desc.as_str(), count = count, size = rivet_i18n::fmt::size(bytes)),
                            None => desc.clone(),
                        },
                        Some(e) => t!("props-summary-file", kind = desc.as_str(), size = rivet_i18n::fmt::size(e.size)),
                        None => desc.clone(),
                    };
                    ui.label(egui::RichText::new(summary).color(weak));
                });
            });
            ui.add_space(14.0);
            // ---- segmented Basic / Permissions switch
            let (track, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.0), Sense::hover());
            ui.painter().rect_filled(track, super::r_md(), card_fill);
            let half = track.width() / 2.0;
            for (i, label) in [t!("props-basic"), t!("props-permissions")].into_iter().enumerate() {
                let r = Rect::from_min_size(track.min + Vec2::new(half * i as f32, 0.0), Vec2::new(half, track.height())).shrink(3.0);
                let resp = ui.interact(r, ui.scope_id().with(("props-tab", i)), Sense::click()).role(Role::Tab, label).selected(st.tab == i as u8);
                if st.tab == i as u8 {
                    let (fill, stroke) = super::selected_tile(&v, card_fill);
                    ui.painter().rect_filled(r, super::r_sm(), fill);
                    ui.painter().rect_stroke(r, super::r_sm(), stroke, egui::StrokeKind::Inside);
                } else if resp.hovered() {
                    ui.painter().rect_filled(r, super::r_sm(), v.widgets.hovered.weak_bg_fill);
                }
                let fg = if st.tab == i as u8 { rivet_look::theme::selected_text(&v, v.strong_text_color()) } else { v.text_color() };
                ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, label, crate::fonts::ui_font(13.5), fg);
                if resp.clicked() {
                    st.tab = i as u8;
                }
            }
            ui.add_space(14.0);
            // A titled card of rows.
            let card = |ui: &mut egui::Ui, title: &str, body: &mut dyn FnMut(&mut egui::Ui)| {
                ui.label(egui::RichText::new(title.to_uppercase()).size(10.5 * rivet_look::fonts::scale()).strong().color(weak));
                egui::Frame::NONE.fill(card_fill).corner_radius(super::r_md()).inner_margin(egui::Margin::symmetric(16, 12)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    body(ui);
                });
                ui.add_space(12.0);
            };
            let rows = |ui: &mut egui::Ui, id: &str, rows: Vec<(&str, String, Option<String>)>| {
                egui::Grid::new(id).num_columns(2).spacing([18.0, 10.0]).min_col_width(92.0).show(ui, |ui| {
                    for (k, val, sub) in rows {
                        // Label and value both top-aligned, so two-line values line up.
                        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| ui.label(egui::RichText::new(k).color(weak)));
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.add(egui::Label::new(val).wrap());
                            if let Some(sub) = sub {
                                ui.label(egui::RichText::new(sub).small().color(weak));
                            }
                        });
                        ui.end_row();
                    }
                });
            };
            let fmt = |t: std::time::SystemTime| rivet_i18n::fmt::date_time_long(&chrono::DateTime::<chrono::Local>::from(t));
            egui::ScrollArea::vertical().auto_shrink([false, true]).show(ui, |ui| {
                if st.tab == 0 {
                    card(ui, t!("props-general"), &mut |ui| {
                        let mut list: Vec<(&str, String, Option<String>)> = Vec::new();
                        if let Some(e) = &st.entry {
                            list.push((t!("props-type"), desc.clone(), (!e.is_dir).then(|| e.mime.clone())));
                            if e.is_dir {
                                let val = match st.size {
                                    Some((bytes, count, complete)) => {
                                        if complete {
                                            t!("props-contents", count = count, size = rivet_i18n::fmt::size(bytes))
                                        } else {
                                            t!("props-contents-more", count = count, size = rivet_i18n::fmt::size(bytes))
                                        }
                                    }
                                    None => t!("props-counting").into(),
                                };
                                list.push((t!("props-contents-label"), val, None));
                            } else {
                                list.push((t!("props-size"), rivet_i18n::fmt::size(e.size), (e.size >= 1000).then(|| t!("props-bytes", count = e.size))));
                            }
                            if e.is_link {
                                list.push((t!("props-link-to"), std::fs::read_link(&e.path).map(|p| p.display().to_string()).unwrap_or_default(), None));
                            }
                        }
                        list.push((t!("props-location"), st.path.parent().map(|p| p.display().to_string()).unwrap_or_else(|| "/".into()), None));
                        rows(ui, "props-general", list);
                    });
                    card(ui, t!("props-dates"), &mut |ui| {
                        let mut list: Vec<(&str, String, Option<String>)> = Vec::new();
                        if let Some(m) = st.entry.as_ref().and_then(|e| e.modified) {
                            list.push((t!("props-modified"), fmt(m), None));
                        }
                        if let Some(c) = created {
                            list.push((t!("props-created"), fmt(c), None));
                        }
                        if let Some(a) = accessed {
                            list.push((t!("props-last-opened"), fmt(a), None));
                        }
                        rows(ui, "props-dates", list);
                    });
                } else {
                    card(ui, t!("props-ownership"), &mut |ui| {
                        rows(ui, "props-owner", vec![(t!("props-owner"), st.owner.clone(), None), (t!("props-group"), st.group.clone(), None)]);
                    });
                    let is_dir = st.entry.as_ref().is_some_and(|e| e.is_dir);
                    card(ui, t!("props-access"), &mut |ui| {
                        let mut mode = st.mode;
                        egui::Grid::new("props-perms").num_columns(4).spacing([32.0, 12.0]).min_col_width(64.0).show(ui, |ui| {
                            ui.label("");
                            for h in [t!("props-read"), t!("props-write"), if is_dir { t!("props-open") } else { t!("props-run") }] {
                                ui.label(egui::RichText::new(h).color(weak));
                            }
                            ui.end_row();
                            for (who, shift) in [(t!("props-owner"), 6), (t!("props-group"), 3), (t!("props-others"), 0)] {
                                ui.label(who);
                                for bit in [4u32, 2, 1] {
                                    let mask = bit << shift;
                                    let mut on = mode & mask != 0;
                                    if ui.checkbox(&mut on, "").changed() {
                                        if on { mode |= mask } else { mode &= !mask }
                                    }
                                }
                                ui.end_row();
                            }
                        });
                        if mode != st.mode {
                            st.mode = mode;
                            apply_mode = Some(mode);
                        }
                        ui.add_space(4.0);
                        let rwx: String = [6, 3, 0].iter().flat_map(|s| [(4, 'r'), (2, 'w'), (1, 'x')].map(|(b, c)| if st.mode >> s & b != 0 { c } else { '-' })).collect();
                        ui.label(egui::RichText::new(format!("{rwx}  ·  {:04o}", st.mode & 0o7777)).small().monospace().color(weak));
                    });
                }
            });
        });
        if let Some(r) = shown.rect {
            self.window_rects.push(r);
        }
        st.front = shown.front;
        let open = shown.open;
        let path = st.path.clone();
        if let Some(m) = apply_mode {
            use std::os::unix::fs::PermissionsExt;
            if let Err(e) = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(m & 0o7777)) {
                self.message(t!("error-permissions-title"), &e.to_string());
                return open;
            }
            self.reload_all();
        }
        if rename.is_some() && fsops::in_trash(&path) {
            // As with Rename: an item in the Trash keeps the name its note goes by.
            st.name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        } else if let Some(n) = rename {
            let n = n.trim().to_string();
            if !n.is_empty() && !n.contains('/') {
                let target = path.with_file_name(&n);
                if target != path {
                    match crate::rename::one(&path, &target) {
                        Ok(()) => {
                            self.history.record(crate::undo::Step::Renamed(path.clone(), target.clone()));
                            st.path = target;
                            self.reload_all();
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                            self.message(t!("error-name-used-title"), &t!("error-already-exists", name = n.as_str()));
                            return open;
                        }
                        Err(e) => {
                            self.message(t!("error-could-not-rename-title"), &e.to_string());
                            return open;
                        }
                    }
                }
            }
        }
        open
    }

    pub(super) fn prefs_window(&mut self, ctx: &egui::Context) {
        let mut open = self.prefs_open;
        // Keyboard: while Preferences has focus (and no text field or dialog does), ↑/↓ move
        // between its pages, Home/End jump to the first/last, Esc closes it. Taken here so
        // the file view behind doesn't also react.
        // Esc in a text field (or an open list) first leaves that; egui drops the focus before we
        // get here, so look at whether one was active last frame.
        let busy = self.prefs_busy_last || ctx.egui_wants_keyboard_input() || egui::Popup::is_any_open(ctx);
        if self.prefs_focus && matches!(self.dialog, Dialog::None) && !busy {
            let none = egui::Modifiers::NONE;
            let (up, down, home, end, esc) = ctx.input_mut(|i| (i.consume_key(none, Key::ArrowUp), i.consume_key(none, Key::ArrowDown), i.consume_key(none, Key::Home), i.consume_key(none, Key::End), i.consume_key(none, Key::Escape)));
            let all = PrefsTab::ALL;
            let at = all.iter().position(|t| *t == self.prefs_tab).unwrap_or(0);
            if up && at > 0 {
                self.prefs_tab = all[at - 1];
            }
            if down && at + 1 < all.len() {
                self.prefs_tab = all[at + 1];
            }
            if home {
                self.prefs_tab = all[0];
            }
            if end {
                self.prefs_tab = all[all.len() - 1];
            }
            if esc {
                open = false;
            }
        }
        if !self.fonts_listed {
            self.fonts_listed = true;
            self.font_families = crate::fonts::families();
            self.mono_families = crate::fonts::mono_families();
        }
        if self.installed_themes.is_empty() {
            self.installed_themes = icons::installed_themes();
        }
        let mut new_theme: Option<icons::IconSet> = None;
        let mut matugen_msg: Option<String> = None;
        let mut system_msg: Option<String> = None;
        let mut link_result: Option<Result<String, String>> = None;
        let mut changed = false;
        let mut resort = false;
        let mut win = std::mem::replace(&mut self.prefs_win, super::windows::WinState::new(0, Vec2::ZERO));
        // Test hook: RIVET_PREFS_SCROLL=PX opens Preferences scrolled down (for screenshots).
        let scroll_to = std::env::var("RIVET_PREFS_SCROLL").ok().and_then(|v| v.parse::<f32>().ok());
        let tab_now = self.prefs_tab;
        let mut show_crash: Option<std::path::PathBuf> = None;
        let mut picker_change: Option<bool> = None;
        self.app_icon_texture(ctx);
        let about_icon = self.app_icon.clone();
        let tab_icons: Vec<Option<egui::TextureHandle>> = PrefsTab::ALL.iter().map(|t| self.icon(ctx, t.icons(), 16.0)).collect();
        let tabs: Vec<prefs::Tab> = PrefsTab::ALL.iter().zip(&tab_icons).map(|(t, icon)| prefs::Tab::new(t.title(), icon.as_ref()).about(t.about()).apart(*t == PrefsTab::About)).collect();
        let shown = prefs::show(ctx, &mut win, &tabs, PrefsTab::ALL.iter().position(|t| *t == tab_now).unwrap_or(0), tab_now != PrefsTab::About, |ui| {
            let weak = ui.visuals().weak_text_color();
            if let Some(y) = scroll_to
                && !ui.data(|d| d.get_temp::<bool>(egui::Id::unique("rivet-prefs-scrolled")).unwrap_or(false))
            {
                ui.data_mut(|d| d.insert_temp(egui::Id::unique("rivet-prefs-scrolled"), true));
                ui.scroll_with_delta(Vec2::new(0.0, -y));
            }
            let hint = |ui: &mut egui::Ui, text: &str| {
                ui.add(egui::Label::new(egui::RichText::new(text).small().color(weak)).wrap());
            };
            match tab_now {
                PrefsTab::Appearance => {
                    prefs::card(ui, t!("prefs-style"), |ui| {
                        changed |= rivet_look::style::choice(ui, &mut self.s.style);
                    });
                    prefs::card(ui, t!("prefs-desktop-colors"), |ui| {
                        changed |= ui.checkbox(&mut self.s.follow_desktop_colors, egui::RichText::new(t!("prefs-follow-desktop-colors")).strong()).changed();
                        ui.add_space(6.0);
                        match (&self.palette, palette::follows(self.palette.as_ref(), self.s.follow_desktop_colors)) {
                            (Some(p), true) => {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    for c in [p.accent, p.window_bg, p.view_bg, p.window_fg].into_iter().flatten() {
                                        let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                                        ui.painter().rect_filled(r, super::r_xs(), c);
                                        ui.painter().rect_stroke(r, super::r_xs(), Stroke::new(1.0, weak), egui::StrokeKind::Inside);
                                    }
                                    ui.add_space(4.0);
                                    ui.label(egui::RichText::new(p.source_label()).small().color(weak)).on_hover_text(p.source.display().to_string());
                                });
                            }
                            (None, true) => hint(ui, t!("prefs-no-color-file")),
                            _ => {}
                        }
                        ui.horizontal(|ui| {
                            if ui.button(t!("prefs-add-matugen")).on_hover_text(t!("prefs-add-matugen-tip")).clicked() {
                                match palette::install_matugen_template() {
                                    Ok(msg) => matugen_msg = Some(msg),
                                    Err(e) => matugen_msg = Some(t!("prefs-matugen-failed", error = e.to_string())),
                                }
                            }
                            if ui.button(t!("prefs-copy-template")).on_hover_text(t!("prefs-copy-template-tip")).clicked() {
                                ui.ctx().copy_text(palette::MATUGEN_TEMPLATE.to_string());
                                matugen_msg = Some(t!("prefs-template-copied").into());
                            }
                        });
                    });
                    let manual = palette::shown(self.palette.as_ref(), self.s.follow_desktop_colors).is_none();
                    prefs::card(ui, t!("prefs-colors"), |ui| {
                        egui::Grid::new("prefs-look").num_columns(2).spacing([24.0, 18.0]).min_col_width(120.0).show(ui, |ui| {
                            ui.label(t!("prefs-light-or-dark"));
                            ui.add_enabled_ui(manual, |ui| {
                                changed |= rivet_look::widgets::segmented(ui, &mut self.s.theme, &[(ThemeChoice::System, t!("prefs-follow-system")), (ThemeChoice::Light, t!("prefs-light")), (ThemeChoice::Dark, t!("prefs-dark"))]).changed();
                            });
                            ui.end_row();
                            // Terminal mode: the same layout, dressed like a terminal program.
                            ui.label(t!("prefs-mode"));
                            ui.vertical(|ui| {
                                changed |= rivet_look::widgets::segmented(ui, &mut self.s.terminal, &[(false, t!("prefs-mode-standard")), (true, t!("prefs-mode-terminal"))]).changed();
                                // Only when something's missing: without a Nerd Font the icons stay as they are.
                                if self.s.terminal && self.nerd_font.is_none() {
                                    hint(ui, t!("prefs-nerd-font-hint"));
                                }
                            });
                            ui.end_row();
                            ui.label(t!("prefs-accent"));
                            ui.add_enabled_ui(manual, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 8.0;
                                    for (c, name) in ACCENTS {
                                        let (r, resp) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
                                        let resp = resp.role(Role::RadioButton, rivet_look::theme::accent_words(name)).toggled(self.s.accent == c);
                                        let col = Color32::from_rgb(c[0], c[1], c[2]);
                                        let col = if manual { col } else { col.gamma_multiply(0.4) };
                                        ui.painter().circle_filled(r.center(), 9.0, col);
                                        if self.s.accent == c {
                                            ui.painter().circle_stroke(r.center(), 11.0, Stroke::new(2.0, ui.visuals().strong_text_color()));
                                        }
                                        if resp.on_hover_text(name).clicked() && manual {
                                            self.s.accent = c;
                                            changed = true;
                                        }
                                    }
                                });
                            });
                            ui.end_row();
                        });
                    });
                    prefs::card(ui, t!("prefs-icons"), |ui| {
                        egui::Grid::new("prefs-look-icons").num_columns(2).spacing([24.0, 16.0]).min_col_width(120.0).show(ui, |ui| {
                            ui.label(t!("prefs-icon-theme"));
                            let sys = t!("prefs-system-named", name = self.system_icon_theme.as_str());
                            let builtin_label = t!("prefs-rivet-icons").to_string();
                            let current = match &self.s.icon_theme {
                                icons::IconSet::Rivet => builtin_label.clone(),
                                icons::IconSet::System => sys.clone(),
                                icons::IconSet::Theme(t) => t.clone(),
                            };
                            egui::ComboBox::from_id_salt("icontheme").selected_text(current).width(260.0).show_ui(ui, |ui| {
                                if ui.selectable_label(self.s.icon_theme.is_rivet(), builtin_label).on_hover_text(t!("prefs-rivet-icons-tip")).clicked() {
                                    new_theme = Some(icons::IconSet::Rivet);
                                }
                                ui.separator();
                                if ui.selectable_label(self.s.icon_theme == icons::IconSet::System, sys).clicked() {
                                    new_theme = Some(icons::IconSet::System);
                                }
                                for t in &self.installed_themes {
                                    if ui.selectable_label(matches!(&self.s.icon_theme, icons::IconSet::Theme(n) if n == t), t).clicked() {
                                        new_theme = Some(icons::IconSet::Theme(t.clone()));
                                    }
                                }
                            });
                            ui.end_row();
                            if self.s.icon_theme.is_rivet() {
                                ui.label(t!("prefs-icon-color"));
                                ui.horizontal(|ui| {
                                    use crate::settings::IconColor;
                                    let primary = super::accent_color(&self.s);
                                    let pal = palette::shown(self.palette.as_ref(), self.s.follow_desktop_colors).cloned();
                                    for choice in IconColor::ALL {
                                        let sw = match choice {
                                            IconColor::Primary => primary,
                                            IconColor::Secondary => pal.as_ref().and_then(|p| p.secondary).unwrap_or_else(|| crate::builtin_icons::derive_secondary(primary)),
                                            IconColor::Tertiary => pal.as_ref().and_then(|p| p.tertiary).unwrap_or_else(|| crate::builtin_icons::derive_tertiary(primary)),
                                        };
                                        let sel = self.s.icon_color == choice;
                                        let resp = ui.add(egui::Button::new(format!("      {}", choice.label())).selected(sel));
                                        // A swatch dot inside the button, before the label.
                                        let r = resp.rect;
                                        ui.painter().circle_filled(r.left_center() + Vec2::new(13.0, 0.0), 5.5, sw);
                                        if resp.clicked() {
                                            self.s.icon_color = choice;
                                            changed = true;
                                        }
                                    }
                                });
                                ui.end_row();
                            }
                        });
                    });
                    prefs::card(ui, t!("prefs-typography"), |ui| {
                        egui::Grid::new("prefs-look-text").num_columns(2).spacing([24.0, 16.0]).min_col_width(120.0).show(ui, |ui| {
                            // UI font family and size.
                            ui.label(t!("prefs-font"));
                            let system_name = crate::fonts::desktop_font_cached().map(|(f, _)| f).unwrap_or_else(|| "Sans".into());
                            changed |= rivet_look::widgets::font_picker(ui, "uifont", &mut self.s.ui_font, &self.font_families, &mut self.font_filter, &t!("prefs-system-named", name = system_name));
                            ui.end_row();
                            // The monospace font: text previews, and everything in terminal mode.
                            ui.label(t!("prefs-mono-font"));
                            let mono_system = t!("prefs-system-named", name = crate::fonts::system_mono_name());
                            changed |= rivet_look::widgets::font_picker(ui, "monofont", &mut self.s.mono_font, &self.mono_families, &mut self.mono_filter, &mono_system);
                            ui.end_row();
                            ui.label(t!("prefs-text-size"));
                            ui.horizontal(|ui| {
                                let system_size = crate::fonts::desktop_font_cached().map(|(_, pt)| crate::fonts::points_to_ui(pt)).unwrap_or(crate::fonts::BASE_SIZE);
                                let mut size = if self.s.ui_font_size > 0.0 { self.s.ui_font_size } else { system_size };
                                if ui.add(egui::Slider::new(&mut size, 10.0..=22.0).step_by(0.5).show_value(true)).changed() {
                                    self.s.ui_font_size = size;
                                    changed = true;
                                }
                                let following = self.s.ui_font_size == 0.0;
                                if ui.add_enabled(!following, egui::Button::new(t!("prefs-use-system-size"))).clicked() {
                                    self.s.ui_font_size = 0.0;
                                    changed = true;
                                }
                            });
                            ui.end_row();
                        });
                    });
                    prefs::card(ui, t!("prefs-window"), |ui| {
                        egui::Grid::new("prefs-window").num_columns(2).spacing([24.0, 16.0]).min_col_width(120.0).show(ui, |ui| {
                            ui.label(t!("prefs-title-bar"));
                            changed |= rivet_look::widgets::segmented(ui, &mut self.s.decorations, &[(true, t!("prefs-title-bar-system")), (false, t!("prefs-title-bar-app"))]).changed();
                            ui.end_row();
                            ui.label(t!("prefs-toolbar"));
                            changed |= rivet_look::widgets::segmented(ui, &mut self.s.toolbar_bottom, &[(false, t!("prefs-top")), (true, t!("prefs-bottom"))]).changed();
                            ui.end_row();
                            ui.label(t!("prefs-status-bar"));
                            ui.horizontal(|ui| {
                                let mut pick = if !self.s.show_statusbar {
                                    0
                                } else if self.s.statusbar_top {
                                    1
                                } else {
                                    2
                                };
                                let before = pick;
                                rivet_look::widgets::segmented(ui, &mut pick, &[(0, t!("prefs-off")), (1, t!("prefs-top")), (2, t!("prefs-bottom"))]);
                                if pick != before {
                                    self.s.show_statusbar = pick != 0;
                                    if pick != 0 {
                                        self.s.statusbar_top = pick == 1;
                                    }
                                    changed = true;
                                }
                            });
                            ui.end_row();
                            ui.label(t!("prefs-sidebar"));
                            changed |= rivet_look::widgets::segmented(ui, &mut self.s.sidebar_right, &[(false, t!("prefs-left")), (true, t!("prefs-right"))]).changed();
                            ui.end_row();
                            ui.label(t!("prefs-peek-panel"));
                            ui.horizontal(|ui| {
                                let mut pick = if !self.s.show_peek {
                                    0
                                } else if self.s.peek_left {
                                    1
                                } else {
                                    2
                                };
                                let before = pick;
                                rivet_look::widgets::segmented(ui, &mut pick, &[(0, t!("prefs-off")), (1, t!("prefs-left")), (2, t!("prefs-right"))]);
                                if pick != before {
                                    self.s.show_peek = pick != 0;
                                    if pick != 0 {
                                        self.s.peek_left = pick == 1;
                                    }
                                    changed = true;
                                }
                            });
                            ui.end_row();
                        });
                    });
                }
                PrefsTab::Views => {
                    prefs::card(ui, t!("prefs-folders"), |ui| {
                        egui::Grid::new("prefs-views").num_columns(2).spacing([18.0, 10.0]).min_col_width(110.0).show(ui, |ui| {
                            ui.label(t!("prefs-default-view"));
                            changed |= rivet_look::widgets::segmented(ui, &mut self.s.view, &[(ViewMode::Icons, keys::ICONS.words()), (ViewMode::List, keys::LIST.words()), (ViewMode::Compact, keys::COMPACT.words()), (ViewMode::Columns, keys::COLUMNS.words())]).changed();
                            ui.end_row();
                        });
                        ui.add_space(4.0);
                        resort |= ui.checkbox(&mut self.s.show_hidden, t!("prefs-show-hidden")).changed();
                        resort |= ui.checkbox(&mut self.s.folders_first, t!("prefs-folders-first")).changed();
                        changed |= ui.checkbox(&mut self.s.show_thumbnails, t!("prefs-show-thumbnails")).changed();
                        ui.horizontal(|ui| {
                            ui.label(t!("prefs-sidebar-icons"));
                            ui.add_space(10.0);
                            changed |= rivet_look::widgets::segmented(ui, &mut self.s.sidebar_icon, &[(0.0, t!("prefs-off")), (16.0, t!("prefs-small")), (20.0, t!("prefs-medium")), (24.0, t!("prefs-large"))]).changed();
                        });
                    });
                }
                PrefsTab::Behavior => {
                    prefs::card(ui, t!("prefs-opening-deleting"), |ui| {
                        changed |= ui.checkbox(&mut self.s.single_click, t!("prefs-single-click")).changed();
                        changed |= ui.checkbox(&mut self.s.confirm_trash, t!("prefs-confirm-trash")).changed();
                    });
                    prefs::card(ui, t!("prefs-keyboard-card"), |ui| {
                        changed |= ui.checkbox(&mut self.s.vim_keys, t!("prefs-vim-keys")).changed();
                        if self.s.vim_keys && ui.button(t!("prefs-show-keys")).clicked() {
                            self.prefs_tab = PrefsTab::Keyboard;
                        }
                    });
                }
                PrefsTab::Menu => {
                    prefs::card(ui, t!("prefs-menu-bar"), |ui| {
                        changed |= ui.checkbox(&mut self.s.show_menubar, t!("prefs-show-menu-bar")).changed();
                    });
                    prefs::card(ui, t!("prefs-toolbar"), |ui| {
                        let fg = ui.visuals().text_color();
                        let icons = &mut self.icons;
                        let all: Vec<ToolItem> = ToolItem::ALL.into_iter().filter(|t| *t != ToolItem::Terminal || !places::in_flatpak()).collect();
                        changed |= rivet_look::toolbar::editor(ui, &mut self.s.toolbar, &all, &ToolItem::default_layout(), |ui, r, item| {
                            let (names, fb) = item.icons();
                            let px = (16.0 * ui.ctx().pixels_per_point()) as u32;
                            let tex = if names.is_empty() { None } else { icons.texture(ui.ctx(), names, px) };
                            match tex {
                                Some(t) => super::paint_tex(ui.painter(), &t, r.shrink(1.0), fg),
                                None if item == ToolItem::Menu => {
                                    let c = r.center();
                                    for dy in [-4.0f32, 0.0, 4.0] {
                                        ui.painter().line_segment([c + Vec2::new(-6.0, dy), c + Vec2::new(6.0, dy)], Stroke::new(1.6, fg));
                                    }
                                }
                                None if item == ToolItem::Filters => {
                                    super::filterview::paint_funnel(ui.painter(), r.center(), 14.0, fg);
                                }
                                None if item == ToolItem::FlexSpace => rivet_look::toolbar::paint_flexible_space(ui.painter(), r, weak),
                                None if item == ToolItem::Separator => {
                                    let c = r.center();
                                    ui.painter().line_segment([c - Vec2::new(0.0, 7.0), c + Vec2::new(0.0, 7.0)], Stroke::new(1.5, weak));
                                }
                                None => {
                                    ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, fb, crate::fonts::ui_font(12.0), fg);
                                }
                            }
                        });
                    });
                }
                PrefsTab::Modules => {
                    // One list: each module is a name, a line about it, and a switch.
                    // Look again while this page is open, so installing ffmpeg is noticed.
                    let known = crate::media::recheck();
                    let ffmpeg = known.clone().flatten();
                    if matches!(known, Some(None)) && self.s.media_tools {
                        // The module can't work without ffmpeg: switch it off.
                        self.s.media_tools = false;
                        changed = true;
                    }
                    let warn = super::status(ui.ctx()).warning;
                    let card_fill = ui.visuals().faint_bg_color;
                    egui::Frame::NONE.fill(card_fill).corner_radius(super::r_md()).inner_margin(egui::Margin::symmetric(18, 6)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        let row = |ui: &mut egui::Ui, title: &str, about: egui::RichText, on: &mut bool, enabled: bool| -> bool {
                            let mut flipped = false;
                            ui.horizontal(|ui| {
                                ui.set_min_height(58.0);
                                ui.vertical(|ui| {
                                    ui.set_max_width((ui.available_width() - 64.0).max(160.0));
                                    ui.add_space(10.0);
                                    ui.spacing_mut().item_spacing.y = 3.0;
                                    ui.label(egui::RichText::new(title).strong().size(14.0 * rivet_look::fonts::scale()));
                                    ui.label(about);
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    flipped = rivet_look::widgets::switch(ui, on, enabled, title).changed();
                                });
                            });
                            flipped
                        };
                        changed |= row(ui, t!("module-bulk-rename"), egui::RichText::new(t!("module-bulk-rename-about")).color(weak), &mut self.s.bulk_rename, true);
                        ui.separator();
                        let about = match ffmpeg {
                            Some(_) => egui::RichText::new(t!("module-media-about")).color(weak),
                            None => egui::RichText::new(t!("module-media-missing")).color(warn),
                        };
                        if row(ui, t!("module-media"), about, &mut self.s.media_tools, ffmpeg.is_some()) {
                            changed = true;
                        }
                        ui.separator();
                        let n = crate::actions::all().len();
                        let about = egui::RichText::new(if n == 0 { t!("module-actions-about").to_string() } else { t!("module-actions-count", count = n) }).color(weak);
                        changed |= row(ui, t!("module-actions"), about, &mut self.s.custom_actions, true);
                        if self.s.custom_actions {
                            ui.horizontal(|ui| {
                                let folder = crate::actions::own_folder();
                                if ui.button(t!("module-actions-folder")).on_hover_text(folder.display().to_string()).clicked() {
                                    let _ = std::fs::create_dir_all(&folder);
                                    let _ = crate::launch::open_url(&folder.to_string_lossy());
                                }
                                let example = folder.join("make-executable.action");
                                if !example.exists() && ui.button(t!("module-actions-example")).on_hover_text(t!("module-actions-example-tip")).clicked() {
                                    let _ = std::fs::create_dir_all(&folder);
                                    let _ = std::fs::write(&example, crate::actions::EXAMPLE);
                                }
                            });
                            ui.add_space(8.0);
                        }
                    });
                }
                PrefsTab::System => {
                    // One row per item: name · status · actions on the right. Where they don't fit
                    // on one line, the status goes under the name, and in a narrower window still
                    // the actions go under both.
                    let row = |ui: &mut egui::Ui, name: &str, sub: Option<String>, ok: Option<bool>, status: &str, actions: &mut dyn FnMut(&mut egui::Ui)| {
                        // The actions' width, as drawn last.
                        let id = ui.scope_id().with(("system-row", name));
                        let acts: f32 = ui.data(|d| d.get_temp(id)).unwrap_or(0.0);
                        let gap = ui.spacing().item_spacing.x;
                        let avail = ui.available_width();
                        let font = egui::TextStyle::Body.resolve(ui.style());
                        let word = name.split_whitespace().map(|w| ui.painter().layout_no_wrap(w.to_string(), font.clone(), weak).size().x).fold(0.0, f32::max);
                        let status_w = ui.painter().layout_no_wrap(status.to_string(), font, weak).size().x + if ok == Some(true) { 16.0 + gap } else { 0.0 };
                        let one_line = 190.0 + gap + status_w + if acts > 0.0 { gap + acts } else { 0.0 } <= avail;
                        let stacked = !one_line && avail - acts - gap < word.max(130.0);
                        let title = |ui: &mut egui::Ui| {
                            ui.add(egui::Label::new(name).wrap());
                            if let Some(sub) = &sub {
                                ui.label(egui::RichText::new(sub).small().monospace().color(weak));
                            }
                        };
                        let state = |ui: &mut egui::Ui| match ok {
                            Some(true) => check_label(ui, status),
                            _ => {
                                ui.add(egui::Label::new(egui::RichText::new(status).color(weak)).wrap());
                            }
                        };
                        let mut buttons = |ui: &mut egui::Ui| {
                            // Their own width, however much room they were offered.
                            let before = ui.min_rect().width();
                            actions(ui);
                            let used = ui.min_rect().width() - before;
                            if (used - acts).abs() > 0.5 {
                                ui.data_mut(|d| d.insert_temp(id, used));
                                ui.ctx().request_repaint();
                            }
                        };
                        ui.horizontal(|ui| {
                            ui.set_min_height(34.0);
                            if one_line {
                                let col = if sub.is_some() { egui::Layout::top_down(egui::Align::Min) } else { egui::Layout::left_to_right(egui::Align::Center) };
                                ui.allocate_ui_with_layout(Vec2::new(190.0, 34.0), col, |ui| {
                                    ui.set_width(190.0);
                                    ui.spacing_mut().item_spacing.y = 1.0;
                                    title(ui);
                                });
                                // The buttons first, from the right.
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    buttons(ui);
                                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), state);
                                });
                            } else {
                                let width = if stacked { avail } else { avail - acts - gap };
                                ui.allocate_ui_with_layout(Vec2::new(width, 34.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                                    ui.set_width(width);
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    title(ui);
                                    ui.horizontal(state);
                                });
                                if !stacked {
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), &mut buttons);
                                }
                            }
                        });
                        if stacked {
                            ui.allocate_ui_with_layout(Vec2::new(avail, 24.0), egui::Layout::right_to_left(egui::Align::Center), &mut buttons);
                        }
                    };
                    if !places::in_flatpak() {
                        prefs::card(ui, t!("system-desktop"), |ui| {
                            let installed = desktop::is_installed();
                            row(ui, t!("system-launcher"), None, Some(installed), if installed { t!("system-added") } else { t!("system-not-added") }, &mut |ui| {
                                if installed {
                                    if ui.add(rivet_look::widgets::with_role(ui, egui::Button::new(t!("button-remove")), rivet_look::glow::Role::Danger)).clicked() {
                                        system_msg = Some(desktop::uninstall().map(|_| t!("system-launcher-removed").to_string()).unwrap_or_else(|e| e));
                                    }
                                    if ui.button(t!("system-update")).on_hover_text(t!("system-update-tip")).clicked() {
                                        system_msg = Some(desktop::install().map(|_| t!("system-launcher-updated").to_string()).unwrap_or_else(|e| e));
                                    }
                                } else if ui.button(t!("system-add")).clicked() {
                                    system_msg = Some(desktop::install().map(|_| t!("system-launcher-added").to_string()).unwrap_or_else(|e| e));
                                }
                            });
                            ui.separator();
                            let default = desktop::is_default_file_manager();
                            row(ui, t!("system-default-manager"), None, Some(default), if default { "Rivet" } else { t!("system-another-app") }, &mut |ui| {
                                if !default && ui.button(t!("system-make-default")).clicked() {
                                    system_msg = Some(desktop::set_default_file_manager().map(|_| t!("system-default-done").to_string()).unwrap_or_else(|e| e));
                                }
                            });
                        });
                    }
                    if !places::in_flatpak() {
                        prefs::card(ui, t!("system-terminal-command"), |ui| {
                            let spots = [(desktop::LinkSpot::User, t!("system-this-account"), t!("system-link")), (desktop::LinkSpot::System, t!("system-everyone"), t!("system-link"))];
                            for (n, (spot, name, button)) in spots.into_iter().enumerate() {
                                if n > 0 {
                                    ui.separator();
                                }
                                let path = spot.path();
                                let home = crate::places::home();
                                let shown = match path.strip_prefix(&home) {
                                    Ok(r) => format!("~/{}", r.display()),
                                    Err(_) => path.display().to_string(),
                                };
                                let state = desktop::link_state(spot);
                                let (ok, status) = match &state {
                                    desktop::LinkState::ThisBuild => (Some(true), t!("system-linked")),
                                    desktop::LinkState::NotALink => (None, t!("system-by-package")),
                                    desktop::LinkState::Elsewhere(_) => (Some(false), t!("system-other-copy")),
                                    desktop::LinkState::Missing => (Some(false), t!("system-not-linked")),
                                };
                                row(ui, name, Some(shown), ok, status, &mut |ui| match &state {
                                    desktop::LinkState::ThisBuild => {
                                        if ui.add(rivet_look::widgets::with_role(ui, egui::Button::new(t!("button-remove")), rivet_look::glow::Role::Danger)).clicked() {
                                            link_result = Some(desktop::unlink_command(spot).map(|_| t!("system-unlinked", path = spot.path().display().to_string())));
                                        }
                                    }
                                    desktop::LinkState::NotALink => {}
                                    _ => {
                                        let tip = if spot == desktop::LinkSpot::System { t!("system-needs-password") } else { t!("system-no-password") };
                                        if ui.button(button).on_hover_text(tip).clicked() {
                                            link_result = Some(desktop::link_command_here(spot));
                                            if matches!(link_result, Some(Err(_))) {
                                                ui.ctx().copy_text(desktop::link_command(spot));
                                            }
                                        }
                                    }
                                });
                            }
                        });
                    }
                    // Rivet as the "Open" / "Save" window other apps show.
                    if !places::in_flatpak() {
                        prefs::card(ui, t!("system-file-picker"), |ui| {
                            let status = crate::portal_setup::status();
                            let (ok, text) = match &status {
                                crate::portal_setup::Status::On => (Some(true), "Rivet".to_string()),
                                crate::portal_setup::Status::Off(Some(other)) => (None, t!("system-another-app-named", name = other.as_str())),
                                crate::portal_setup::Status::Off(None) => (None, t!("system-another-app").to_string()),
                                crate::portal_setup::Status::Unavailable(why) => (Some(false), why.clone()),
                            };
                            row(ui, t!("system-open-save"), None, ok, &text, &mut |ui| match &status {
                                crate::portal_setup::Status::On => {
                                    if ui.button(t!("system-stop-rivet")).on_hover_text(t!("system-stop-rivet-tip")).clicked() {
                                        picker_change = Some(false);
                                    }
                                }
                                crate::portal_setup::Status::Off(_) => {
                                    if ui.button(t!("system-use-rivet")).on_hover_text(t!("system-use-rivet-tip")).clicked() {
                                        picker_change = Some(true);
                                    }
                                }
                                crate::portal_setup::Status::Unavailable(_) => {}
                            });
                        });
                    }
                    // Reports from crashes, kept on this computer only.
                    prefs::card(ui, t!("system-crash-reports"), |ui| {
                        let reports = crate::crash::reports();
                        let folder = crate::crash::dir();
                        let shown = match folder.strip_prefix(crate::places::home()) {
                            Ok(r) => format!("~/{}", r.display()),
                            Err(_) => folder.display().to_string(),
                        };
                        let status = if reports.is_empty() { t!("system-crash-none").to_string() } else { t!("system-crash-saved", count = reports.len()) };
                        row(ui, t!("system-crash-saved-here"), Some(shown), None, &status, &mut |ui| {
                            if let Some(newest) = reports.first() {
                                if ui.button(t!("system-show-latest")).clicked() {
                                    show_crash = Some(newest.clone());
                                }
                                if ui.button(t!("system-open-folder")).clicked() {
                                    let _ = crate::launch::open_url(&folder.to_string_lossy());
                                }
                            }
                        });
                    });
                }
                PrefsTab::Tools => changed |= prefs::tools(ui, "Rivet Files", "files", &crate::mcp::tools(), &mut self.s.ai),
                PrefsTab::Plugins => rivet_ext::ui::page(ui, &mut self.plugins.host, "Rivet Files"),
                PrefsTab::Keyboard => {
                    let fixed: Vec<rivet_look::keys::Fixed> = crate::keys::FIXED.iter().chain(if self.s.vim_keys { crate::keys::VIM_KEYS } else { &[] }).copied().collect();
                    changed |= rivet_look::keys::page(ui, "files", &mut self.s.keys, &fixed);
                }
                PrefsTab::About => {
                    prefs::about(ui, about_icon.as_ref(), "Rivet Files", env!("CARGO_PKG_VERSION"), t!("about-line"));
                    ui.vertical_centered(|ui| {
                        ui.add_space(6.0);
                        ui.label(egui::RichText::new(t!("about-icon-theme", name = self.icons.name.as_str())).small().color(weak));
                    });
                }
            }
        });
        if let Some(i) = shown.picked {
            self.prefs_tab = PrefsTab::ALL[i];
        }
        if let Some(on) = picker_change {
            let r = if on { crate::portal_setup::enable() } else { crate::portal_setup::disable() };
            if let Err(e) = r {
                self.message(t!("error-file-picker-title"), &e);
            }
        }
        if let Some(r) = show_crash.and_then(|p| crate::crash::Report::load(&p)) {
            self.dialog = Dialog::Crash(Box::new(rivet_look::crash::Notice::new(crate::crash::APP, r)));
        }
        self.prefs_win = win;
        if let Some(r) = shown.rect {
            self.window_rects.push(r);
            self.prefs_rect = Some(r);
        }
        if !shown.open {
            open = false;
        }
        if let Some(t) = new_theme {
            self.set_icon_set(t);
        }
        if let Some(m) = matugen_msg {
            self.flash(&m);
        }
        match link_result {
            Some(Ok(m)) => self.flash(&m),
            Some(Err(e)) => self.message(t!("error-command-title"), &e),
            None => {}
        }
        if let Some(m) = system_msg {
            self.flash(&m);
            self.apps = crate::launch::all_apps();
        }
        if resort {
            self.resort_all();
        }
        if changed {
            self.dirty_settings = true;
        }
        self.prefs_open = open;
        self.prefs_busy_last = ctx.egui_wants_keyboard_input() || egui::Popup::is_any_open(ctx);
    }
}
