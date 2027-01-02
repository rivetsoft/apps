//! The connection editor and the small questions: new folder, rename, delete, replace.

use super::draw::corner;
use eframe::egui::{self, Color32, Key, Sense, Stroke, Vec2};
use rivet_connections::Protocol;
use rivet_look::dialog::{self, Answer, Question};
use rivet_look::palette;
use rivet_look::theme::{paint_tex, r_button, r_md, retro_ink, retro_line, status};

use super::logic::expand;
use super::*;
use rivet_connections::keys::KeyType;
use rivet_i18n::{fmt, t};

/// A filled accent button (the main choice in a dialog).
fn primary(ui: &mut egui::Ui, text: &str) -> bool {
    rivet_look::widgets::primary_button(ui, text).clicked()
}

fn plain(ui: &mut egui::Ui, text: &str) -> bool {
    ui.add(egui::Button::new(text).corner_radius(r_button())).clicked()
}

/// A small group heading inside a dialog.
fn heading(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text).strong().size(13.0 * rivet_look::fonts::scale()).color(ui.visuals().weak_text_color()));
    ui.add_space(6.0);
}

/// A raised text field like Rivet's: a lifted surface, outlined in the accent while typing.
/// True when Enter was pressed in it.
fn field_name(id: &str) -> &'static str {
    match id {
        "f-name" => t!("field-name"),
        "f-cat" => t!("field-category"),
        "f-host" => t!("field-address"),
        "f-port" => t!("field-port"),
        "f-user" => t!("field-user"),
        "f-key" => t!("field-key"),
        "f-remote" => t!("field-remote"),
        "f-local" => t!("field-local"),
        "k-name" => t!("field-file-name"),
        "k-comment" => t!("field-comment"),
        "f-pass" | "k-pass" => t!("field-password"),
        _ => t!("field-text"),
    }
}

fn raised(ui: &mut egui::Ui, id: &str, text: &mut String, hint: &str, width: f32, accent: Color32, focus: bool) -> bool {
    let field_id = egui::Id::unique(("form-field", id));
    let focused = ui.memory(|m| m.has_focus(field_id));
    let resp = raised_frame(ui, focused, accent)
        .inner_margin(egui::Margin::symmetric(10, 6))
        .show(ui, |ui| {
            // The margin (2 × 10) and the outline (2 × 1.5) are outside this width.
            ui.set_width(width - 23.0);
            ui.add(egui::TextEdit::singleline(text).id(field_id).frame(egui::Frame::NONE).hint_text(hint).min_size(Vec2::new(0.0, 22.0)).desired_width(f32::INFINITY)).accessible_name(field_name(id))
        })
        .inner;
    if focus {
        resp.request_focus();
    }
    resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))
}

/// The surface of `raised` and `secret`: lifted, outlined in the accent while typing. In Retro,
/// outlined in ink with a hard shadow.
fn raised_frame(ui: &egui::Ui, focused: bool, accent: Color32) -> egui::Frame {
    let v = ui.visuals();
    let fill = palette::mix(v.window_fill, v.text_color(), 0.06);
    if rivet_look::style::retro(ui.ctx()) {
        let shadow = egui::Shadow { offset: [3, 3], blur: 0, spread: 0, color: retro_ink(v) };
        return egui::Frame::NONE.fill(fill).shadow(shadow).stroke(Stroke::new(1.5, if focused { accent } else { retro_line(v) })).corner_radius(r_button());
    }
    let shadow = egui::Shadow { offset: [0, 1], blur: 6, spread: 0, color: Color32::from_black_alpha(if v.dark_mode { 70 } else { 30 }) };
    egui::Frame::NONE.fill(fill).shadow(shadow).stroke(Stroke::new(1.5, if focused { accent } else { Color32::TRANSPARENT })).corner_radius(r_md())
}

/// Which is newer: the one being sent (Greater) or the one already there (Less). Server
/// listings give the time to the minute (or only the day for old files), so both are compared
/// at that resolution.
fn compare_times(src: &crate::listing::Entry, dst: &crate::listing::Entry) -> std::cmp::Ordering {
    let day_only = |e: &crate::listing::Entry| !e.modified.contains(':');
    let step = if day_only(src) || day_only(dst) { 86_400 } else { 60 };
    (src.mtime.div_euclid(step)).cmp(&dst.mtime.div_euclid(step))
}

/// "16 Nov 2026, 08:43" (or just the day when that's all the server says).
fn full_date(e: &crate::listing::Entry) -> String {
    use chrono::TimeZone;
    match chrono::Local.timestamp_opt(e.mtime, 0).single() {
        Some(t) if e.mtime > 0 => {
            if rivet_i18n::lang() != "en" {
                if e.modified.contains(':') { t!("date-full", date = fmt::date(&t), time = fmt::time(&t)) } else { fmt::date(&t) }
            } else if e.modified.contains(':') {
                t.format("%-d %b %Y, %H:%M").to_string() // check-app: allow (English's form; other languages use rivet_i18n::fmt above)
            } else {
                t.format("%-d %b %Y").to_string() // check-app: allow (English's form; other languages use rivet_i18n::fmt above)
            }
        }
        _ => e.modified.clone(),
    }
}

/// `secret` that can take the keyboard (`focus`).
fn secret_focused(ui: &mut egui::Ui, id: &str, text: &mut String, hint: &str, width: f32, accent: Color32, focus: bool) -> bool {
    let enter = secret(ui, id, text, hint, width, accent);
    if focus {
        ui.memory_mut(|m| m.request_focus(egui::Id::unique(("form-field", id))));
    }
    enter
}

/// "rwxr-xr-x" for a mode.
fn mode_text(mode: u32, dir: bool) -> String {
    let mut s = String::from(if dir { "d" } else { "-" });
    for shift in [6, 3, 0] {
        let m = (mode >> shift) & 7;
        s.push(if m & 4 != 0 { 'r' } else { '-' });
        s.push(if m & 2 != 0 { 'w' } else { '-' });
        s.push(if m & 1 != 0 { 'x' } else { '-' });
    }
    s
}

/// `raised`, for a password: the text is hidden.
fn secret(ui: &mut egui::Ui, id: &str, text: &mut String, hint: &str, width: f32, accent: Color32) -> bool {
    let field_id = egui::Id::unique(("form-field", id));
    let focused = ui.memory(|m| m.has_focus(field_id));
    let resp = raised_frame(ui, focused, accent)
        .inner_margin(egui::Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.set_width(width - 23.0);
            ui.add(egui::TextEdit::singleline(text).id(field_id).password(true).frame(egui::Frame::NONE).hint_text(hint).min_size(Vec2::new(0.0, 22.0)).desired_width(f32::INFINITY)).accessible_name(field_name(id))
        })
        .inner;
    resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))
}

impl FtpApp {
    pub(super) fn dialogs(&mut self, ctx: &egui::Context) {
        self.form_dialog(ctx);
        self.new_key_dialog(ctx);
        self.prompt_dialog(ctx);
    }

    fn form_dialog(&mut self, ctx: &egui::Context) {
        let Some(mut form) = self.form.take() else { return };
        let mut keep = true;
        let mut save: Option<bool> = None; // Some(connect afterwards)
        let icon = self.app_icon(ctx);
        let cats = self.store.categories();
        self.want_keys(ctx);
        let keys = self.keys.clone();
        let mut make_key = false;
        // A key typed by hand that isn't in ~/.ssh shows as a file.
        if !form.key.is_empty() && !keys.iter().any(|k| expand(&form.key) == k.path) {
            form.key_other = true;
        }
        let accent = ctx.global_style().visuals.selection.bg_fill;
        // Checks: RIVET_FTP_KEYRING=1 draws the password row as if a keyring were there.
        let shot_keyring = self.shot.is_some() && std::env::var_os("RIVET_FTP_KEYRING").is_some();
        let chrome = form.chrome;
        // Laid out here (a whole form), in the shared dialog frame.
        let shown = rivet_look::dialog::modal(ctx, "conn-form", |ui| {
            // Wide enough that the line under the title stays on one line.
            let line_w = ui.painter().layout_no_wrap(t!("form-line").to_string(), egui::TextStyle::Body.resolve(ui.style()), Color32::WHITE).size().x;
            ui.set_width((line_w + 52.0).clamp(460.0, 560.0));
            let v = ui.visuals().clone();
            let weak = v.weak_text_color();
            let editing = form.original.is_some();
            // Icon, title, and what it's for.
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                if let Some(t) = &icon {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::hover());
                    paint_tex(ui.painter(), t, r, Color32::WHITE);
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(egui::RichText::new(if editing { t!("form-edit-title") } else { t!("form-new-title") }).heading().color(v.strong_text_color()));
                    ui.label(egui::RichText::new(t!("form-line")).color(weak));
                });
            });
            ui.add_space(18.0);

            let mut enter = false;
            let labels = [t!("form-name"), t!("form-category"), t!("form-type"), t!("form-address"), t!("form-user"), t!("form-key"), t!("form-password"), t!("form-remote"), t!("form-local"), t!("form-tls"), t!("form-mode")];
            let label_w = labels.iter().map(|l| ui.painter().layout_no_wrap(l.to_string(), rivet_look::fonts::ui_font(13.5), Color32::WHITE).size().x + 12.0).fold(104.0, f32::max);
            let row = |ui: &mut egui::Ui, label: &str, body: &mut dyn FnMut(&mut egui::Ui)| {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::new(label_w, 37.0), Sense::hover());
                    ui.painter().text(r.left_center(), egui::Align2::LEFT_CENTER, label, rivet_look::fonts::ui_font(13.5), v.text_color());
                    body(ui);
                });
                // Close enough that every field of an FTPS connection fits in a 720-pixel window.
                ui.add_space(4.0);
            };
            let first = !form.focused_once;
            form.focused_once = true;
            if first
                && let Some(name) = &form.original
                && !crate::settings::held()
            {
                form.has_saved = rivet_connections::secrets::lookup(name, rivet_connections::secrets::Kind::Password).is_some();
            }
            // The fields scroll when the window is too short for all of them. What's around them
            // (title, buttons, margins) was measured in the last frame.
            let most = (ctx.content_rect().height() - 24.0 - if chrome > 0.0 { chrome } else { 230.0 }).max(120.0);
            let fields = egui::ScrollArea::vertical().max_height(most).auto_shrink([false, true]).show(ui, |ui| {
                row(ui, t!("form-name"), &mut |ui| {
                    let w = ui.available_width();
                    enter |= raised(ui, "f-name", &mut form.name, t!("form-name-hint"), w, accent, first)
                });
                row(ui, t!("form-category"), &mut |ui| {
                    // Type a new one, or pick one already in use.
                    let w = ui.available_width() - if cats.is_empty() { 0.0 } else { 40.0 };
                    enter |= raised(ui, "f-cat", &mut form.category, t!("conn-category-none"), w, accent, false);
                    if !cats.is_empty() {
                        ui.add_space(4.0);
                        // A drawn chevron (the same in every font).
                        let btn = egui::Button::new("").min_size(Vec2::new(34.0, 34.0)).corner_radius(corner(rivet_look::style::retro(ui.ctx()), r_md()));
                        let r = egui::containers::menu::MenuButton::from_button(btn).ui(ui, |ui| {
                            rivet_menu::menu_style(ui);
                            if ui.selectable_label(form.category.is_empty(), t!("conn-category-none")).clicked() {
                                form.category.clear();
                                ui.close();
                            }
                            ui.separator();
                            for k in &cats {
                                if ui.selectable_label(form.category.eq_ignore_ascii_case(k), k).clicked() {
                                    form.category = k.clone();
                                    ui.close();
                                }
                            }
                        });
                        let c = r.0.rect.center();
                        let st = Stroke::new(1.8, ui.visuals().text_color());
                        ui.painter().line_segment([c + Vec2::new(-4.5, -2.0), c + Vec2::new(0.0, 2.5)], st);
                        ui.painter().line_segment([c + Vec2::new(0.0, 2.5), c + Vec2::new(4.5, -2.0)], st);
                        r.0.accessible_name(t!("form-categories")).on_hover_text(t!("form-categories"));
                    }
                });
                ui.add_space(8.0);
                heading(ui, t!("form-server"));
                row(ui, t!("form-type"), &mut |ui| {
                    ui.spacing_mut().button_padding = Vec2::new(12.0, 6.0);
                    for (p, label) in [(Protocol::Sftp, "SFTP"), (Protocol::Ftps, "FTPS"), (Protocol::Ftp, "FTP")] {
                        let tip = match p {
                            Protocol::Sftp => t!("form-sftp-tip"),
                            Protocol::Ftps => t!("form-ftps-tip"),
                            Protocol::Ftp => t!("form-ftp-tip"),
                        };
                        ui.selectable_value(&mut form.protocol, p, label).on_hover_text(tip);
                    }
                });
                if form.protocol == Protocol::Ftps {
                    row(ui, t!("form-tls"), &mut |ui| {
                        ui.spacing_mut().button_padding = Vec2::new(12.0, 6.0);
                        ui.selectable_value(&mut form.implicit, false, t!("form-tls-explicit")).on_hover_text(t!("form-tls-explicit-tip"));
                        ui.selectable_value(&mut form.implicit, true, t!("form-tls-implicit")).on_hover_text(t!("form-tls-implicit-tip"));
                    });
                }
                row(ui, t!("form-address"), &mut |ui| {
                    let usual = if form.protocol == Protocol::Ftps && form.implicit { rivet_connections::IMPLICIT_PORT } else { form.protocol.default_port() };
                    let port_hint = t!("form-port-hint", port = usual.to_string());
                    let port_w = ui.painter().layout_no_wrap(port_hint.clone(), rivet_look::fonts::ui_font(13.5), Color32::WHITE).size().x + 44.0;
                    let w = ui.available_width() - port_w.max(88.0) - 4.0;
                    enter |= raised(ui, "f-host", &mut form.host, "example.com", w, accent, false);
                    ui.add_space(4.0);
                    let w = ui.available_width();
                    enter |= raised(ui, "f-port", &mut form.port, &port_hint, w, accent, false);
                });
                row(ui, t!("form-user"), &mut |ui| {
                    let w = ui.available_width();
                    enter |= raised(ui, "f-user", &mut form.user, t!("form-user-hint"), w, accent, false)
                });
                if form.protocol != Protocol::Sftp {
                    row(ui, t!("form-mode"), &mut |ui| {
                        ui.spacing_mut().button_padding = Vec2::new(12.0, 6.0);
                        ui.selectable_value(&mut form.active, false, t!("form-mode-passive")).on_hover_text(t!("form-mode-passive-tip"));
                        ui.selectable_value(&mut form.active, true, t!("form-mode-active")).on_hover_text(t!("form-mode-active-tip"));
                    });
                }
                if form.protocol == Protocol::Sftp {
                    row(ui, t!("form-key"), &mut |ui| {
                        // A key from ~/.ssh, the usual ones, or a file typed in.
                        let current = keys.iter().find(|k| !form.key.is_empty() && expand(&form.key) == k.path);
                        let label = match (current, form.key.is_empty(), form.key_other) {
                            (_, true, false) => t!("form-key-auto").to_string(),
                            (Some(k), _, false) => format!("{}   {}", k.name, k.kind_label()),
                            _ => t!("form-key-other").to_string(),
                        };
                        let w = ui.available_width();
                        // Dressed like the raised fields around it.
                        let fill = palette::mix(ui.visuals().window_fill, ui.visuals().text_color(), 0.06);
                        let retro = rivet_look::style::retro(ui.ctx());
                        let line = retro_line(ui.visuals());
                        let st = ui.style_mut();
                        st.spacing.interact_size.y = 34.0;
                        st.spacing.button_padding = Vec2::new(10.0, 8.0);
                        for wv in [&mut st.visuals.widgets.inactive, &mut st.visuals.widgets.hovered, &mut st.visuals.widgets.active, &mut st.visuals.widgets.open] {
                            wv.corner_radius = egui::CornerRadius::same(corner(retro, r_md()));
                            wv.bg_stroke = if retro { Stroke::new(1.5, line) } else { Stroke::NONE };
                        }
                        st.visuals.widgets.inactive.weak_bg_fill = fill;
                        st.visuals.widgets.hovered.weak_bg_fill = palette::mix(fill, st.visuals.widgets.hovered.weak_bg_fill, 0.5);
                        st.visuals.widgets.open.weak_bg_fill = fill;
                        egui::ComboBox::from_id_salt("f-key-pick").width(w - 8.0).height(320.0).selected_text(label).show_ui(ui, |ui| {
                            rivet_menu::menu_style(ui);
                            if ui.selectable_label(form.key.is_empty() && !form.key_other, t!("form-key-auto")).clicked() {
                                form.key.clear();
                                form.key_other = false;
                            }
                            if !keys.is_empty() {
                                ui.separator();
                            }
                            for k in &keys {
                                let on = current.is_some_and(|c| c.path == k.path) && !form.key_other;
                                let mut text = format!("{}   {}", k.name, k.kind_label());
                                if k.passphrase == Some(true) {
                                    text.push_str(&format!(" · {}", t!("form-key-passphrase")));
                                }
                                if ui.selectable_label(on, text).on_hover_text(if k.comment.is_empty() { k.short_path() } else { format!("{}\n{}", k.short_path(), k.comment) }).clicked() {
                                    form.key = k.short_path();
                                    form.key_other = false;
                                }
                            }
                            ui.separator();
                            if ui.selectable_label(form.key_other, t!("form-key-other-pick")).clicked() {
                                form.key_other = true;
                            }
                            if ui.button(t!("form-key-new")).clicked() {
                                make_key = true;
                            }
                        });
                    });
                    if form.key_other {
                        row(ui, "", &mut |ui| {
                            let w = ui.available_width();
                            enter |= raised(ui, "f-key", &mut form.key, "~/.ssh/my_key", w, accent, false)
                        });
                    }
                }
                // A password kept in the keyring (never in the connections file).
                let keyring = (rivet_connections::secrets::available() && !crate::settings::held()) || shot_keyring;
                if keyring {
                    row(ui, t!("form-password"), &mut |ui| {
                        if form.has_saved && !form.forget {
                            ui.label(egui::RichText::new(t!("form-password-saved")).color(weak));
                            if ui.add(rivet_look::widgets::with_role(ui, egui::Button::new(t!("form-forget")), rivet_look::glow::Role::Danger)).on_hover_text(t!("form-forget-tip")).clicked() {
                                form.forget = true;
                            }
                        } else {
                            let w = ui.available_width();
                            enter |= secret_focused(ui, "f-pass", &mut form.password, t!("form-password-hint"), w, accent, false);
                        }
                    });
                }
                ui.add_space(8.0);
                heading(ui, t!("form-folders"));
                row(ui, t!("form-remote"), &mut |ui| {
                    let w = ui.available_width();
                    enter |= raised(ui, "f-remote", &mut form.remote, t!("form-remote-hint"), w, accent, false)
                });
                row(ui, t!("form-local"), &mut |ui| {
                    let w = ui.available_width();
                    enter |= raised(ui, "f-local", &mut form.local, t!("form-local-hint"), w, accent, false)
                });
            });

            if form.protocol == Protocol::Sftp {
                ui.add_space(6.0);
                ui.add(egui::Label::new(egui::RichText::new(t!("form-sftp-line")).size(12.0 * rivet_look::fonts::scale()).color(weak)).wrap());
            }
            if let Some(e) = &form.error {
                ui.add_space(4.0);
                ui.label(egui::RichText::new(e).color(status(ctx).danger));
            }
            ui.add_space(18.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.spacing_mut().button_padding = Vec2::new(14.0, 6.0);
                if primary(ui, t!("form-save-connect")) || enter {
                    save = Some(true);
                }
                if plain(ui, t!("form-save")) {
                    save = Some(false);
                }
                if plain(ui, t!("cancel")) || ui.input(|i| i.key_pressed(Key::Escape)) {
                    keep = false;
                }
            });
            fields.inner_rect.height()
        });
        form.chrome = shown.response.rect.height() - shown.inner;
        if make_key && self.new_key.is_none() {
            self.new_key = Some(NewKey::new(true));
        }
        if let Some(connect) = save {
            match form.build() {
                Err(e) => form.error = Some(e),
                Ok(c) => {
                    let clash = self.store.find(&c.name).is_some_and(|o| Some(&o.name) != form.original.as_ref());
                    if clash {
                        form.error = Some(t!("form-exists", name = c.name.as_str()));
                    } else {
                        let backup = self.store.items.clone();
                        if let Some(old) = &form.original {
                            self.store.remove(old);
                        }
                        let saved = self.store.add(c.clone(), true).and_then(|_| self.store.save().map_err(|e| t!("said-cant-save", error = e.to_string())));
                        match saved {
                            Ok(()) => {
                                keep = false;
                                self.say(t!("said-saved", name = c.name.as_str()), false);
                                if !crate::settings::held() {
                                    use rivet_connections::secrets;
                                    if let Some(old) = form.original.as_ref().filter(|o| **o != c.name) {
                                        secrets::rename(old, &c.name);
                                    }
                                    if form.forget {
                                        secrets::clear(&c.name);
                                    }
                                    if !form.password.is_empty()
                                        && let Err(e) = secrets::store(&c.name, secrets::Kind::Password, &form.password)
                                    {
                                        self.say(t!("said-saved-no-password", name = c.name.as_str(), error = e.to_string()), true);
                                    }
                                }
                                if connect {
                                    self.connect(c, ctx);
                                } else if self.conn.as_ref().is_some_and(|k| k.host == c.host && self.store.find(&k.name).is_none()) {
                                    // The quick connection now has a name.
                                    self.conn = Some(c);
                                }
                            }
                            Err(e) => {
                                self.store.items = backup;
                                form.error = Some(e);
                            }
                        }
                    }
                }
            }
        }
        if keep {
            self.form = Some(form);
        }
    }

    fn new_key_dialog(&mut self, ctx: &egui::Context) {
        let Some(mut nk) = self.new_key.take() else { return };
        let mut keep = true;
        let mut create = false;
        let accent = ctx.global_style().visuals.selection.bg_fill;
        let icon = self.icons.texture(ctx, &["dialog-password", "channel-secure", "security-high", "dialog-password-symbolic"], (40.0 * ctx.pixels_per_point()) as u32);
        rivet_look::dialog::modal(ctx, "new-key", |ui| {
            ui.set_width(440.0);
            let v = ui.visuals().clone();
            let weak = v.weak_text_color();
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                if let Some(t) = &icon {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::hover());
                    paint_tex(ui.painter(), t, r, Color32::WHITE);
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(egui::RichText::new(t!("key-title")).heading().color(v.strong_text_color()));
                    ui.label(egui::RichText::new(t!("key-line")).color(weak));
                });
            });
            ui.add_space(18.0);
            let labels = [t!("key-file-name"), t!("form-type"), t!("key-comment"), t!("key-passphrase"), t!("key-repeat")];
            let label_w = labels.iter().map(|l| ui.painter().layout_no_wrap(l.to_string(), rivet_look::fonts::ui_font(13.5), Color32::WHITE).size().x + 12.0).fold(104.0, f32::max);
            let mut enter = false;
            let row = |ui: &mut egui::Ui, label: &str, body: &mut dyn FnMut(&mut egui::Ui)| {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::new(label_w, 37.0), Sense::hover());
                    ui.painter().text(r.left_center(), egui::Align2::LEFT_CENTER, label, rivet_look::fonts::ui_font(13.5), v.text_color());
                    body(ui);
                });
                ui.add_space(6.0);
            };
            let first = !nk.focused_once;
            nk.focused_once = true;
            row(ui, t!("key-file-name"), &mut |ui| {
                let w = ui.available_width();
                enter |= raised(ui, "k-name", &mut nk.name, "id_ed25519", w, accent, first)
            });
            row(ui, t!("form-type"), &mut |ui| {
                ui.spacing_mut().button_padding = Vec2::new(12.0, 6.0);
                let before = nk.kind;
                ui.selectable_value(&mut nk.kind, KeyType::Ed25519, "Ed25519").on_hover_text(t!("key-ed25519-tip")); // check-app: allow (key type names)
                ui.selectable_value(&mut nk.kind, KeyType::Rsa4096, "RSA 4096").on_hover_text(t!("key-rsa-tip")); // check-app: allow (key type names)
                // Keep the suggested file name in step with the type.
                if nk.kind != before {
                    let dir = rivet_connections::keys::ssh_dir();
                    if nk.name == rivet_connections::keys::suggest_name(&dir, before) {
                        nk.name = rivet_connections::keys::suggest_name(&dir, nk.kind);
                    }
                }
            });
            row(ui, t!("key-comment"), &mut |ui| {
                let w = ui.available_width();
                enter |= raised(ui, "k-comment", &mut nk.comment, "you@this-computer", w, accent, false)
            });
            row(ui, t!("key-passphrase"), &mut |ui| {
                let w = ui.available_width();
                enter |= secret(ui, "k-pass", &mut nk.pass, t!("key-passphrase-hint"), w, accent)
            });
            row(ui, t!("key-repeat"), &mut |ui| {
                let w = ui.available_width();
                enter |= secret(ui, "k-pass2", &mut nk.pass2, "", w, accent)
            });
            ui.add_space(4.0);
            ui.add(egui::Label::new(egui::RichText::new(t!("key-passphrase-line")).size(12.0 * rivet_look::fonts::scale()).color(weak)).wrap());
            if let Some(e) = &nk.error {
                ui.add_space(4.0);
                ui.label(egui::RichText::new(e).color(status(ctx).danger));
            }
            ui.add_space(18.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.spacing_mut().button_padding = Vec2::new(14.0, 6.0);
                if primary(ui, t!("key-create")) || enter {
                    create = true;
                }
                if plain(ui, t!("cancel")) || ui.input(|i| i.key_pressed(Key::Escape)) {
                    keep = false;
                }
            });
        });
        if create {
            let name = nk.name.trim().to_string();
            nk.error = if nk.pass != nk.pass2 {
                Some(t!("key-different").into())
            } else {
                match rivet_connections::keys::generate(&rivet_connections::keys::ssh_dir(), &name, nk.kind, nk.comment.trim(), &nk.pass) {
                    Ok(_) => {
                        keep = false;
                        self.say(t!("said-made-key", name = name.as_str()), false);
                        if nk.for_form
                            && let Some(f) = self.form.as_mut()
                        {
                            f.key = format!("~/.ssh/{name}");
                            f.key_other = false;
                        }
                        self.reload_keys(ctx);
                        None
                    }
                    Err(e) => Some(e),
                }
            };
        }
        if keep {
            self.new_key = Some(nk);
        }
    }

    fn prompt_dialog(&mut self, ctx: &egui::Context) {
        let Some(prompt) = self.prompt.take() else { return };
        // The plain questions are the shared dialogs.
        let prompt = match self.ask_prompt(ctx, prompt) {
            Some(p) => p,
            None => return,
        };
        let mut next: Option<Prompt> = None;
        let px = (36.0 * ctx.pixels_per_point()) as u32;
        let lock_icon = matches!(prompt, Prompt::Secret(_)).then(|| self.icons.texture(ctx, &["dialog-password", "channel-secure", "security-high"], px)).flatten();
        let (info_icon, info_kind) = match &prompt {
            Prompt::Info(i) => {
                let mime = if i.entry.is_dir { "inode/directory".to_string() } else { self.mime.guess_by_name(std::path::Path::new(&i.entry.name)).unwrap_or_else(|| "application/octet-stream".into()) };
                let names = self.mime.icon_names(&mime);
                let refs: Vec<&str> = names.iter().map(|s| s.as_str()).chain(["text-x-generic"]).collect();
                let kind = if i.entry.is_dir { t!("kind-folder").to_string() } else { self.mime.describe(&mime) };
                let kind = if i.side == Side::Local { t!("info-kind-local", kind = kind) } else { t!("info-kind-server", kind = kind) };
                (self.files.texture(ctx, &refs, px), kind)
            }
            _ => (None, String::new()),
        };
        // Return is the highlighted button when no field or button has the keyboard.
        let ret = rivet_look::widgets::return_default(ctx);
        // Laid out here (a password, permissions, a three-way choice), in the shared dialog frame.
        rivet_look::dialog::modal(ctx, "prompt", |ui| {
            ui.set_width(dialog::WIDTH);
            let esc = ui.input(|i| i.key_pressed(Key::Escape));
            match prompt {
                Prompt::Secret(mut ask) => {
                    use rivet_connections::secrets::Kind;
                    let v = ui.visuals().clone();
                    let key_name = ask.conn.key.as_deref().and_then(|k| std::path::Path::new(k).file_name().map(|n| n.to_string_lossy().into_owned())).unwrap_or_default();
                    let (title, hint_text) = match ask.kind {
                        Kind::Password => (t!("ask-password", target = ask.conn.target()), t!("field-password")),
                        Kind::Passphrase => (t!("ask-passphrase", key = key_name.as_str()), t!("ask-passphrase-hint")),
                    };
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 12.0;
                        if let Some(t) = &lock_icon {
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
                            paint_tex(ui.painter(), t, r, Color32::WHITE);
                        }
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.label(egui::RichText::new(&title).heading().color(v.strong_text_color()));
                            ui.label(egui::RichText::new(t!("ask-line", name = ask.conn.name.as_str())).color(v.weak_text_color()));
                        });
                    });
                    ui.add_space(14.0);
                    if ask.wrong {
                        ui.label(egui::RichText::new(t!("ask-wrong")).color(status(ctx).danger));
                        ui.add_space(4.0);
                    }
                    let first = !ask.focused_once;
                    ask.focused_once = true;
                    let w = ui.available_width();
                    let accent = v.selection.bg_fill;
                    let enter = secret_focused(ui, "secret-ask", &mut ask.text, hint_text, w, accent, first);
                    ui.add_space(8.0);
                    if rivet_connections::secrets::available() && !crate::settings::held() {
                        ui.checkbox(&mut ask.remember, t!("ask-remember"));
                    } else {
                        ui.label(egui::RichText::new(t!("ask-no-keyring")).small().color(v.weak_text_color()));
                    }
                    // Test hook for checks: type this in and connect.
                    let test = std::env::var("RIVET_FTP_SECRET_TEST").ok().filter(|_| self.shot.is_some() && ask.text.is_empty() && !ask.wrong);
                    if let Some(t) = &test {
                        ask.text = t.clone();
                    }
                    ui.add_space(14.0);
                    let (mut ok, mut cancel) = (false, false);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().button_padding = Vec2::new(14.0, 6.0);
                        ok = primary(ui, t!("conn-connect"));
                        cancel = plain(ui, t!("cancel"));
                    });
                    if (ok || enter || test.is_some()) && !ask.text.is_empty() {
                        let secret = match ask.kind {
                            Kind::Password => crate::session::Secret { password: Some(ask.text.clone()), passphrase: None },
                            Kind::Passphrase => crate::session::Secret { password: None, passphrase: Some(ask.text.clone()) },
                        };
                        if ask.remember {
                            self.remember.push((ask.conn.name.clone(), ask.kind, ask.text.clone()));
                        }
                        self.open_session(ask.conn.clone(), Some(secret), ctx);
                    } else if !(cancel || esc) {
                        next = Some(Prompt::Secret(ask));
                    }
                }
                Prompt::Info(mut info) => {
                    let v = ui.visuals().clone();
                    let weak = v.weak_text_color();
                    let retro = rivet_look::style::retro(ui.ctx());
                    // Retro: the box is outlined in ink.
                    let boxed = if retro { Stroke::new(1.5, retro_line(&v)) } else { Stroke::NONE };
                    let e = info.entry.clone();
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 12.0;
                        if let Some(t) = &info_icon {
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
                            paint_tex(ui.painter(), t, r, Color32::WHITE);
                        }
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.add(egui::Label::new(egui::RichText::new(&e.name).heading().color(v.strong_text_color())).truncate());
                            ui.label(egui::RichText::new(&info_kind).color(weak));
                        });
                    });
                    ui.add_space(14.0);
                    egui::Grid::new("info-grid").num_columns(2).spacing([18.0, 8.0]).show(ui, |ui| {
                        if !e.is_dir {
                            ui.label(egui::RichText::new(t!("column-size")).color(weak));
                            // The exact count too, unless the short form already is it ("56 bytes").
                            let short = fmt::size(e.size);
                            ui.label(if e.size < 1000 { short } else { t!("info-size-bytes", size = short, bytes = e.size) });
                            ui.end_row();
                        }
                        ui.label(egui::RichText::new(t!("column-modified")).color(weak));
                        ui.label(crate::listing::shown_date(&e));
                        ui.end_row();
                        ui.label(egui::RichText::new(t!("info-where")).color(weak));
                        ui.horizontal(|ui| {
                            ui.add(egui::Label::new(&info.location).truncate()).on_hover_text(&info.location);
                        });
                        ui.end_row();
                        if !e.owner.is_empty() {
                            ui.label(egui::RichText::new(t!("info-owner")).color(weak));
                            ui.label(if e.group.is_empty() { e.owner.clone() } else { t!("info-owner-group", owner = e.owner.as_str(), group = e.group.as_str()) });
                            ui.end_row();
                        }
                    });
                    ui.add_space(14.0);
                    ui.label(egui::RichText::new(t!("info-permissions")).strong());
                    ui.add_space(4.0);
                    egui::Frame::NONE.fill(v.faint_bg_color).corner_radius(corner(retro, r_md())).stroke(boxed).inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        egui::Grid::new("perm-grid").num_columns(4).spacing([22.0, 8.0]).show(ui, |ui| {
                            ui.label("");
                            for h in [t!("perm-read"), t!("perm-write"), if e.is_dir { t!("perm-open") } else { t!("perm-run") }] {
                                ui.label(egui::RichText::new(h).color(weak));
                            }
                            ui.end_row();
                            for (who, shift) in [(t!("perm-owner"), 6), (t!("perm-group"), 3), (t!("perm-everyone"), 0)] {
                                ui.label(who);
                                for bit in [4u32, 2, 1] {
                                    let mask = bit << shift;
                                    let mut on = info.mode & mask != 0;
                                    if ui.checkbox(&mut on, "").changed() {
                                        info.mode = if on { info.mode | mask } else { info.mode & !mask };
                                    }
                                }
                                ui.end_row();
                            }
                        });
                        ui.add_space(6.0);
                        ui.label(egui::RichText::new(format!("{:03o}   {}", info.mode, mode_text(info.mode, e.is_dir))).monospace().color(weak));
                    });
                    if e.is_dir {
                        ui.add_space(6.0);
                        ui.checkbox(&mut info.recursive, t!("perm-recursive"));
                        if info.recursive {
                            ui.label(egui::RichText::new(t!("perm-recursive-line")).small().color(weak));
                        }
                    }
                    ui.add_space(14.0);
                    let changed = info.mode != (e.mode & 0o777) || info.recursive;
                    let (mut ok, mut cancel) = (false, false);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().button_padding = Vec2::new(14.0, 6.0);
                        ok = ui.add_enabled(changed, egui::Button::new(egui::RichText::new(t!("apply")).color(if changed { v.selection.stroke.color } else { weak })).fill(if changed { v.selection.bg_fill } else { v.widgets.inactive.weak_bg_fill }).corner_radius(r_button())).clicked();
                        cancel = plain(ui, t!("close"));
                    });
                    // Test hook for checks: RIVET_FTP_CHMOD=755 applies these permissions.
                    let hook = std::env::var("RIVET_FTP_CHMOD").ok().filter(|_| self.shot.is_some()).and_then(|m| u32::from_str_radix(&m, 8).ok());
                    if let Some(m) = hook {
                        self.apply_mode(info.side, &e, m, false);
                    } else if ok || (ret && changed && !cancel) {
                        self.apply_mode(info.side, &e, info.mode, info.recursive);
                    } else if !(cancel || esc || ret) {
                        next = Some(Prompt::Info(info));
                    }
                }
                Prompt::NewFolder(..) | Prompt::Rename(..) | Prompt::Delete(_) | Prompt::NewCategory(..) | Prompt::RenameCategory(..) | Prompt::EditConflict(_) | Prompt::Certificate(_) => {}
                Prompt::Replace(mut p) => {
                    let v = ui.visuals().clone();
                    let weak = v.weak_text_color();
                    let retro = rivet_look::style::retro(ui.ctx());
                    // Retro: the box is outlined in ink.
                    let boxed = if retro { Stroke::new(1.5, retro_line(&v)) } else { Stroke::NONE };
                    let n = p.clashes.len();
                    let (from, there) = if p.dir == Dir::Up { (t!("clash-from-local"), t!("clash-on-server")) } else { (t!("clash-from-server"), t!("clash-on-local")) };
                    ui.heading(match (n, p.dir == Dir::Up) {
                        (1, true) => t!("clash-one-server", name = p.clashes[0].as_str()),
                        (1, false) => t!("clash-one-local", name = p.clashes[0].as_str()),
                        (n, true) => t!("clash-many-server", count = n),
                        (n, false) => t!("clash-many-local", count = n),
                    });
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(t!("clash-line")).color(weak));
                    ui.add_space(10.0);
                    let mut older = 0;
                    egui::ScrollArea::vertical().max_height(300.0).auto_shrink([false, true]).show(ui, |ui| {
                        for name in &p.clashes {
                            let Some(src) = p.items.iter().find(|e| e.name == *name) else { continue };
                            let Some(dst) = p.existing.iter().find(|e| e.name == *name) else { continue };
                            let newer = compare_times(src, dst);
                            if newer == std::cmp::Ordering::Less || newer == std::cmp::Ordering::Equal {
                                older += 1;
                            }
                            egui::Frame::NONE.fill(v.faint_bg_color).corner_radius(corner(retro, r_md())).stroke(boxed).inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.add(egui::Label::new(egui::RichText::new(name).strong()).truncate());
                                ui.add_space(4.0);
                                egui::Grid::new(("clash", name.as_str())).num_columns(3).spacing([16.0, 4.0]).show(ui, |ui| {
                                    for (label, e, is_newer) in [(from, src, newer == std::cmp::Ordering::Greater), (there, dst, newer == std::cmp::Ordering::Less)] {
                                        ui.label(egui::RichText::new(label).color(weak));
                                        ui.label(if e.is_dir { t!("kind-folder").to_string() } else { fmt::size(e.size) });
                                        ui.horizontal(|ui| {
                                            ui.label(full_date(e));
                                            if is_newer {
                                                rivet_look::widgets::tag(ui, t!("clash-newer"), status(ctx).success);
                                            }
                                        });
                                        ui.end_row();
                                    }
                                });
                                let note = match (newer, src.size == dst.size && !src.is_dir) {
                                    (std::cmp::Ordering::Equal, true) => Some(t!("clash-same")),
                                    (std::cmp::Ordering::Equal, false) => Some(t!("clash-same-time")),
                                    _ => None,
                                };
                                if let Some(t) = note {
                                    ui.add_space(2.0);
                                    ui.label(egui::RichText::new(t).small().color(weak));
                                }
                            });
                            ui.add_space(6.0);
                        }
                    });
                    ui.add_space(8.0);
                    let (mut replace, mut newer_only, mut skip, mut cancel) = (false, false, false, false);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        replace = primary(ui, if n == 1 { t!("clash-replace") } else { t!("clash-replace-all") });
                        // Only worth offering when it would leave some out and send others.
                        if older > 0 && older < n {
                            newer_only = ui.add(egui::Button::new(t!("clash-replace-older")).corner_radius(r_button())).on_hover_text(t!("clash-replace-older-tip")).clicked();
                        }
                        skip = plain(ui, if p.items.len() > n { t!("clash-skip") } else { t!("clash-keep") });
                        cancel = plain(ui, t!("cancel"));
                    });
                    if replace {
                        self.enqueue(p, true);
                    } else if newer_only {
                        // Keep the ones that are as new or newer there; replace the rest.
                        let keep: Vec<String> = p
                            .clashes
                            .iter()
                            .filter(|name| {
                                let src = p.items.iter().find(|e| &e.name == *name);
                                let dst = p.existing.iter().find(|e| &e.name == *name);
                                matches!((src, dst), (Some(s), Some(d)) if compare_times(s, d) != std::cmp::Ordering::Greater)
                            })
                            .cloned()
                            .collect();
                        p.clashes = keep;
                        self.enqueue(p, false);
                    } else if skip {
                        if p.items.len() > n {
                            self.enqueue(p, false);
                        }
                    } else if !(cancel || esc || ret) {
                        next = Some(Prompt::Replace(p));
                    }
                }
            }
        });
        if next.is_some() {
            self.prompt = next;
        }
    }

    /// The questions the shared dialogs ask: a name, or yes or no. Gives back any other prompt,
    /// and nothing once this one is answered or still open (it's put back).
    fn ask_prompt(&mut self, ctx: &egui::Context, prompt: Prompt) -> Option<Prompt> {
        match prompt {
            Prompt::NewFolder(side, mut name) => match dialog::ask(ctx, "ftp-new-folder", &Question::new(t!("ask-new-folder"), t!("create")), &mut name, t!("ask-folder-name")) {
                Some(Answer::Yes) => self.new_folder(side, &name),
                Some(Answer::No) => {}
                None => self.prompt = Some(Prompt::NewFolder(side, name)),
            },
            Prompt::Rename(side, old, mut name) => match dialog::ask(ctx, "ftp-rename", &Question::new(t!("ask-rename"), t!("rename")), &mut name, t!("ask-new-name")) {
                Some(Answer::Yes) => self.rename(side, &old, &name),
                Some(Answer::No) => {}
                None => self.prompt = Some(Prompt::Rename(side, old, name)),
            },
            Prompt::Delete(items) => {
                let title = if items.len() == 1 { t!("ask-delete-one", name = items[0].name.as_str()) } else { t!("ask-delete-many", count = items.len()) };
                let q = Question::danger(&title, t!("delete")).line(t!("ask-delete-line"));
                match dialog::confirm(ctx, "ftp-delete", &q) {
                    Some(Answer::Yes) => self.delete_remote(items),
                    Some(Answer::No) => {}
                    None => self.prompt = Some(Prompt::Delete(items)),
                }
            }
            Prompt::NewCategory(conn, mut name) => {
                let line = t!("ask-category-for", name = conn.as_str());
                match dialog::ask(ctx, "ftp-new-category", &Question::new(t!("ask-new-category"), t!("create")).line(&line), &mut name, t!("ask-category-hint")) {
                    Some(Answer::Yes) => self.set_category(&conn, Some(name.trim().to_string())),
                    Some(Answer::No) => {}
                    None => self.prompt = Some(Prompt::NewCategory(conn, name)),
                }
            }
            Prompt::RenameCategory(old, mut name) => {
                // Left empty, its connections leave the category, so the field may be empty.
                let mut enter = false;
                let q = Question::new(t!("ask-rename-category"), t!("rename")).line(t!("ask-rename-category-line"));
                let answer = dialog::confirm_with(ctx, "ftp-rename-category", &q, |ui| {
                    let r = ui.add(egui::TextEdit::singleline(&mut name).hint_text(t!("ask-category-name")).desired_width(f32::INFINITY)).accessible_name(t!("ask-category-name"));
                    if !r.has_focus() && !r.lost_focus() {
                        r.request_focus();
                    }
                    enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                });
                match (answer, enter) {
                    (Some(Answer::Yes), _) | (None, true) => self.rename_category(&old, &name),
                    (Some(Answer::No), _) => {}
                    (None, false) => self.prompt = Some(Prompt::RenameCategory(old, name)),
                }
            }
            Prompt::Certificate(ask) => {
                let server = ask.conn.host.clone();
                let title = if ask.previous.is_some() { t!("cert-changed", server = server.as_str()) } else { t!("cert-ask", server = server.as_str()) };
                let q = match &ask.previous {
                    Some(_) => Question::danger(&title, t!("cert-trust-new")).line(t!("cert-changed-line")),
                    None => Question::new(&title, t!("cert-trust")).line(t!("cert-ask-line")),
                }
                .no(t!("cert-dont-connect"));
                let answer = dialog::confirm_with(ctx, "ftp-certificate", &q, |ui| {
                    let weak = ui.visuals().weak_text_color();
                    let mono = egui::FontId::monospace(12.5);
                    let fingerprint = |ui: &mut egui::Ui, label: &str, fp: &str| {
                        ui.label(egui::RichText::new(label).size(12.0 * rivet_look::fonts::scale()).color(weak));
                        ui.add(egui::Label::new(egui::RichText::new(rivet_connections::certs::shown(fp)).font(mono.clone())).selectable(true));
                    };
                    match &ask.previous {
                        Some(old) => {
                            fingerprint(ui, t!("cert-before"), old);
                            ui.add_space(6.0);
                            fingerprint(ui, t!("cert-now"), &ask.fingerprint);
                        }
                        None => fingerprint(ui, t!("cert-fingerprint"), &ask.fingerprint),
                    }
                });
                match answer {
                    Some(Answer::Yes) => self.trust_certificate(ask),
                    Some(Answer::No) => self.say(t!("said-cert-not-trusted", server = server.as_str()), true),
                    None => self.prompt = Some(Prompt::Certificate(ask)),
                }
            }
            Prompt::EditConflict(i) => {
                let name = self.edits.get(i).map(|e| e.remote.rsplit('/').next().unwrap_or("").to_string()).unwrap_or_default();
                let title = t!("ask-conflict", name = name.as_str());
                let q = Question::danger(&title, t!("ask-conflict-yes")).line(t!("ask-conflict-line")).no(t!("ask-conflict-no"));
                match dialog::confirm(ctx, "ftp-edit-conflict", &q) {
                    Some(Answer::Yes) if i < self.edits.len() => self.upload_edit(i),
                    Some(_) => {
                        // Keep watching; the next save asks again.
                        if let Some(ed) = self.edits.get_mut(i) {
                            ed.state = super::edit::EditState::Watching;
                        }
                    }
                    None => self.prompt = Some(Prompt::EditConflict(i)),
                }
            }
            other => return Some(other),
        }
        None
    }
}
