//! Preferences, with its Keyboard and About pages: the shared Preferences window.

use eframe::egui::{self, Sense, Stroke, Vec2};
use rivet_look::prefs::{self, card, grid};
use rivet_look::theme::{paint_tex, r_button};
use rivet_look::{palette, windows};

use super::*;
use crate::settings::OnExists;
use rivet_i18n::t;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Page {
    Appearance,
    Toolbar,
    Transfers,
    Connections,
    Keys,
    Keyboard,
    About,
}

impl Page {
    const ALL: [Page; 7] = [Page::Appearance, Page::Toolbar, Page::Transfers, Page::Connections, Page::Keys, Page::Keyboard, Page::About];
    fn label(self) -> &'static str {
        match self {
            Page::Appearance => "Appearance",
            Page::Toolbar => "Menu and Toolbar",
            Page::Transfers => "Transfers",
            Page::Connections => "Connections",
            Page::Keys => "SSH Keys",
            Page::Keyboard => "Keyboard",
            Page::About => "About",
        }
    }
    /// Its name in the person's language.
    fn words(self) -> &'static str {
        match self {
            Page::Toolbar => t!("page-toolbar"),
            Page::Transfers => t!("page-transfers"),
            Page::Connections => t!("page-connections"),
            Page::Keys => t!("page-keys"),
            p => prefs::standard_page(p.label()),
        }
    }
    /// What the page is for, under its title.
    fn about(self) -> &'static str {
        match self {
            Page::Appearance => t!("prefs-appearance-about"),
            Page::Toolbar => t!("prefs-toolbar-about"),
            Page::Transfers => t!("prefs-transfers-about"),
            Page::Connections => t!("prefs-connections-about"),
            Page::Keys => t!("prefs-keys-about"),
            Page::Keyboard => t!("prefs-keyboard-about"),
            Page::About => "",
        }
    }
    fn icons(self) -> &'static [&'static str] {
        match self {
            Page::Toolbar => &["view-more-horizontal-symbolic", "open-menu-symbolic", "view-more-symbolic", "application-menu-symbolic"],
            Page::Appearance => &["preferences-desktop-appearance-symbolic", "applications-graphics-symbolic", "preferences-desktop-theme"],
            Page::Transfers => &["network-transmit-receive-symbolic", "emblem-synchronizing-symbolic", "view-refresh-symbolic"],
            Page::Connections => &["network-server-symbolic", "network-workgroup-symbolic", "folder-remote-symbolic"],
            Page::Keys => &["dialog-password-symbolic", "channel-secure-symbolic", "security-high-symbolic", "changes-prevent-symbolic"],
            Page::Keyboard => &["preferences-desktop-keyboard-shortcuts-symbolic", "input-keyboard-symbolic"],
            Page::About => &["help-about-symbolic", "dialog-information-symbolic"],
        }
    }
}

pub const ICON: rivet_look::app_icon::AppIcon = rivet_look::app_icon::AppIcon { program: "rivet-ftp", retro: include_str!("../../data/rivet-ftp.svg"), modern: include_str!("../../data/rivet-ftp-modern.svg") };

impl FtpApp {
    pub(super) fn app_icon(&mut self, ctx: &egui::Context) -> Option<egui::TextureHandle> {
        self.app_icon = rivet_look::app_icon::texture(ctx, &ICON, (96.0 * ctx.pixels_per_point()) as u32);
        self.app_icon.clone()
    }

    pub(super) fn windows(&mut self, ctx: &egui::Context) {
        if self.prefs_open {
            self.prefs_window(ctx);
        }
    }

    fn prefs_window(&mut self, ctx: &egui::Context) {
        let tab_icons: Vec<Option<egui::TextureHandle>> = Page::ALL.iter().map(|p| self.named_icon(ctx, p.icons())).collect();
        let about_icon = self.app_icon(ctx);
        let mut win = std::mem::replace(&mut self.prefs_win, windows::WinState::new(0, Vec2::ZERO));
        let page_now = self.prefs_page;
        if page_now == Page::Keys || page_now == Page::Connections {
            self.want_keys(ctx);
        }
        let before = self.s.clone();
        let tabs: Vec<prefs::Tab> = Page::ALL.iter().zip(&tab_icons).map(|(p, icon)| prefs::Tab::new(p.words(), icon.as_ref()).about(p.about()).apart(*p == Page::About)).collect();
        let shown = prefs::show(ctx, &mut win, &tabs, Page::ALL.iter().position(|p| *p == page_now).unwrap_or(0), page_now != Page::About, |ui| {
            let v = ui.visuals().clone();
            let weak = v.weak_text_color();
            let hint = |ui: &mut egui::Ui, text: &str| {
                ui.add(egui::Label::new(egui::RichText::new(text).small().color(weak)).wrap());
            };
            let mut remove: Option<String> = None;
            let mut edit: Option<String> = None;
            let mut open: Option<String> = None;
            match page_now {
                Page::Appearance => {
                    let pal = self.look.palette().cloned();
                    prefs::appearance(ui, pal.as_ref(), &mut self.s.look);
                    card(ui, t!("prefs-window"), |ui| {
                        ui.checkbox(&mut self.s.show_sidebar, t!("prefs-show-sidebar"));
                        ui.checkbox(&mut self.s.show_queue, t!("prefs-show-queue"));
                        ui.checkbox(&mut self.s.show_hidden, t!("prefs-show-hidden"));
                    });
                }
                Page::Toolbar => {
                    use crate::settings::Tool;
                    card(ui, t!("prefs-menubar"), |ui| {
                        ui.checkbox(&mut self.s.show_menubar, t!("prefs-show-menubar"));
                        hint(ui, t!("prefs-menubar-hint"));
                    });
                    let tex: Vec<(Tool, Option<egui::TextureHandle>)> = Tool::ALL.iter().map(|t| (*t, if t.icons().0.is_empty() { None } else { self.named_icon(ui.ctx(), t.icons().0) })).collect();
                    card(ui, t!("prefs-toolbar"), |ui| {
                        let fg = v.text_color();
                        rivet_look::toolbar::editor(ui, &mut self.s.toolbar, &Tool::ALL, &Tool::default_layout(), |ui, r, t| {
                            match (tex.iter().find(|(x, _)| *x == t).and_then(|(_, tx)| tx.as_ref()), t.shared_icon()) {
                                (Some(tx), _) => paint_tex(ui.painter(), tx, r.shrink(1.0), fg),
                                (None, Some(g)) => rivet_look::glyphs::paint(ui.painter(), r.shrink(1.0), g, fg),
                                (None, None) => {
                                    let c = r.center();
                                    ui.painter().line_segment([c - Vec2::new(0.0, 7.0), c + Vec2::new(0.0, 7.0)], Stroke::new(1.5, weak));
                                }
                            }
                        });
                        ui.add_space(6.0);
                        hint(ui, t!("prefs-toolbar-hint"));
                    });
                }
                Page::Transfers => {
                    card(ui, t!("prefs-sending"), |ui| {
                        grid(ui, "ftp-send", |ui| {
                            ui.label(t!("prefs-on-exists"));
                            ui.horizontal(|ui| {
                                ui.selectable_value(&mut self.s.on_exists, OnExists::Ask, t!("prefs-ask"));
                                ui.selectable_value(&mut self.s.on_exists, OnExists::Replace, t!("clash-replace"));
                                ui.selectable_value(&mut self.s.on_exists, OnExists::Skip, t!("prefs-skip"));
                            });
                            ui.end_row();
                            ui.label(t!("prefs-double-click"));
                            ui.horizontal(|ui| {
                                ui.selectable_value(&mut self.s.double_click_sends, true, t!("prefs-double-click-sends"));
                                ui.selectable_value(&mut self.s.double_click_sends, false, t!("prefs-double-click-selects"));
                            });
                            ui.end_row();
                            ui.label(t!("prefs-speed"));
                            ui.horizontal(|ui| {
                                ui.add(egui::DragValue::new(&mut self.s.speed_limit_kbit).range(0..=1_000_000).speed(10.0)).accessible_name(t!("prefs-speed-name"));
                                ui.label(if self.s.speed_limit_kbit == 0 { t!("prefs-speed-off") } else { "Kbit/s" });
                            });
                            ui.end_row();
                        });
                        ui.add_space(8.0);
                        hint(ui, t!("prefs-speed-hint"));
                        ui.add_space(14.0);
                        ui.checkbox(&mut self.s.clear_finished, t!("prefs-clear-finished"));
                    });
                    let editors: Vec<(String, String)> = {
                        let apps = self.apps();
                        let mut v: Vec<(String, String)> = rivet_xdg::launch::apps_for(apps, "text/plain").into_iter().map(|a| (a.id.clone(), a.name.clone())).collect();
                        v.sort_by_key(|a| a.1.to_lowercase());
                        v.dedup_by(|a, b| a.0 == b.0);
                        v
                    };
                    card(ui, t!("prefs-editing"), |ui| {
                        grid(ui, "ftp-edit", |ui| {
                            ui.label(t!("prefs-editor"));
                            let current = editors.iter().find(|(id, _)| *id == self.s.editor).map(|(_, n)| n.clone()).unwrap_or_else(|| t!("prefs-editor-default").into());
                            egui::ComboBox::from_id_salt("ftp-editor").width(260.0).selected_text(current).show_ui(ui, |ui| {
                                rivet_menu::menu_style(ui);
                                if ui.selectable_label(self.s.editor.is_empty(), t!("prefs-editor-default")).clicked() {
                                    self.s.editor.clear();
                                }
                                ui.separator();
                                for (id, name) in &editors {
                                    if ui.selectable_label(self.s.editor == *id, name).clicked() {
                                        self.s.editor = id.clone();
                                    }
                                }
                            });
                            ui.end_row();
                        });
                        ui.add_space(8.0);
                        hint(ui, t!("prefs-editor-hint"));
                    });
                    card(ui, t!("prefs-deleting"), |ui| {
                        ui.checkbox(&mut self.s.confirm_delete, t!("prefs-confirm-delete"));
                        hint(ui, t!("prefs-delete-hint"));
                    });
                    card(ui, t!("prefs-local"), |ui| {
                        grid(ui, "ftp-local", |ui| {
                            ui.label(t!("prefs-start-in"));
                            ui.horizontal(|ui| {
                                ui.selectable_value(&mut self.s.remember_local, true, t!("prefs-start-last"));
                                ui.selectable_value(&mut self.s.remember_local, false, t!("tip-home"));
                            });
                            ui.end_row();
                        });
                        hint(ui, t!("prefs-start-hint"));
                    });
                }
                Page::Connections => {
                    let items = self.store.items.clone();
                    let current = self.conn.as_ref().map(|c| c.name.clone());
                    let server_icon = self.named_icon(ui.ctx(), &["network-server-symbolic", "network-workgroup-symbolic"]);
                    card(ui, t!("prefs-saved"), |ui| {
                        if items.is_empty() {
                            hint(ui, t!("prefs-saved-none"));
                        }
                        for (i, c) in items.iter().enumerate() {
                            if i > 0 {
                                ui.add_space(4.0);
                                ui.separator();
                                ui.add_space(4.0);
                            }
                            ui.horizontal(|ui| {
                                if let Some(t) = &server_icon {
                                    let (r, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
                                    paint_tex(ui.painter(), t, r, v.text_color());
                                }
                                ui.add_space(4.0);
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.0;
                                    ui.label(egui::RichText::new(&c.name).strong());
                                    let kind = c.protocol.scheme().to_uppercase();
                                    let key = match (&c.key, c.protocol) {
                                        (Some(k), _) => format!(" · {}", t!("prefs-saved-key", key = std::path::Path::new(k).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())),
                                        (None, rivet_connections::Protocol::Sftp) => format!(" · {}", t!("prefs-saved-usual-keys")),
                                        _ => String::new(),
                                    };
                                    ui.label(egui::RichText::new(format!("{kind} · {}{key}", c.target())).small().color(weak));
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    if ui.add(rivet_look::widgets::with_role(ui, egui::Button::new(t!("conn-remove")), rivet_look::glow::Role::Danger)).clicked() {
                                        remove = Some(c.name.clone());
                                    }
                                    if ui.button(t!("conn-edit")).clicked() {
                                        edit = Some(c.name.clone());
                                    }
                                    let here = current.as_deref() == Some(c.name.as_str());
                                    if ui.add_enabled(!here, egui::Button::new(if here { t!("state-connected") } else { t!("conn-connect") })).clicked() {
                                        open = Some(c.name.clone());
                                    }
                                });
                            });
                        }
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            if ui.button(t!("action-new_connection")).clicked() {
                                self.form = Some(Form::blank());
                            }
                        });
                    });
                    let store_path = rivet_xdg::text::tidy_path(&self.store.path);
                    let ssh_path = rivet_xdg::text::tidy_path(&self.store.ssh_config_path());
                    let example = items.iter().find(|c| c.ssh_config_block().is_some()).map(|c| c.alias()).unwrap_or_else(|| "NAME".into());
                    card(ui, t!("prefs-terminal"), |ui| {
                        grid(ui, "ftp-term", |ui| {
                            ui.label(t!("prefs-terminal-ssh"));
                            chip(ui, &format!("rivet-ftp ssh {example}"));
                            ui.end_row();
                            ui.label(t!("prefs-terminal-include"));
                            chip(ui, &format!("Include {ssh_path}"));
                            ui.end_row();
                        });
                        ui.add_space(10.0);
                        hint(ui, t!("prefs-terminal-hint"));
                    });
                    card(ui, t!("prefs-kept"), |ui| {
                        ui.label(egui::RichText::new(&store_path).monospace().size(12.5 * rivet_look::fonts::scale()));
                        ui.add_space(2.0);
                        hint(ui, t!("prefs-kept-hint"));
                    });
                }
                Page::Keys => {
                    let keys = self.keys.clone();
                    let loading = self.keys_rx.is_some();
                    let sftp: Vec<rivet_connections::Connection> = self.store.items.iter().filter(|c| c.protocol == rivet_connections::Protocol::Sftp).cloned().collect();
                    let key_icon = self.named_icon(ui.ctx(), &["dialog-password-symbolic", "channel-secure-symbolic", "security-high-symbolic"]);
                    let users: Vec<Vec<String>> = keys.iter().map(|k| self.key_users(k)).collect();
                    let mut copy_id: Option<String> = None;
                    card(ui, t!("prefs-keys"), |ui| {
                        if loading && keys.is_empty() {
                            ui.horizontal(|ui| {
                                rivet_look::widgets::spinner(ui);
                                ui.label(egui::RichText::new(t!("prefs-keys-looking")).color(weak));
                            });
                        } else if keys.is_empty() {
                            ui.label(t!("prefs-keys-none"));
                            hint(ui, t!("prefs-keys-none-hint"));
                        }
                        for (i, k) in keys.iter().enumerate() {
                            if i > 0 {
                                ui.add_space(6.0);
                                ui.separator();
                                ui.add_space(6.0);
                            }
                            ui.horizontal(|ui| {
                                if let Some(t) = &key_icon {
                                    let (r, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
                                    paint_tex(ui.painter(), t, r, v.text_color());
                                }
                                ui.add_space(4.0);
                                // The buttons sit under the text, so neither crowds the other.
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 3.0;
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 6.0;
                                        ui.label(egui::RichText::new(&k.name).strong());
                                        rivet_look::widgets::tag(ui, &k.kind_label(), weak);
                                        match k.passphrase {
                                            Some(true) => {
                                                rivet_look::widgets::tag(ui, t!("prefs-key-passphrase"), weak);
                                            }
                                            Some(false) => {
                                                rivet_look::widgets::tag(ui, t!("prefs-key-no-passphrase"), weak);
                                            }
                                            None => {}
                                        }
                                        if k.in_agent {
                                            rivet_look::widgets::tag(ui, t!("prefs-key-agent"), v.selection.bg_fill);
                                        }
                                    });
                                    let mut line = String::new();
                                    if !k.comment.is_empty() {
                                        line.push_str(&k.comment);
                                    }
                                    if !k.fingerprint.is_empty() {
                                        if !line.is_empty() {
                                            line.push_str("  ·  ");
                                        }
                                        line.push_str(&k.fingerprint);
                                    }
                                    ui.add(egui::Label::new(egui::RichText::new(line).small().color(weak)).truncate());
                                    let used = &users[i];
                                    let used_text = if used.is_empty() { t!("prefs-key-unused").to_string() } else { t!("prefs-key-used", names = used.join(", ")) };
                                    ui.label(egui::RichText::new(used_text).small().color(weak));
                                    ui.add_space(4.0);
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 6.0;
                                        if ui.add_enabled(k.public.is_some(), egui::Button::new(t!("prefs-key-copy"))).on_hover_text(t!("prefs-key-copy-tip")).clicked()
                                            && let Some(pk) = &k.public
                                        {
                                            ui.ctx().copy_text(pk.clone());
                                            self.say(t!("said-copied-key", name = k.name.as_str()), false);
                                        }
                                        ui.add_enabled_ui(k.public.is_some() && !sftp.is_empty(), |ui| {
                                            ui.menu_button(t!("prefs-key-add"), |ui| {
                                                rivet_menu::menu_style(ui);
                                                ui.label(egui::RichText::new(t!("prefs-key-add-line")).small().color(weak));
                                                ui.separator();
                                                for c in &sftp {
                                                    if ui.button(&c.name).on_hover_text(c.target()).clicked() {
                                                        copy_id = Some(rivet_connections::keys::copy_id_command(k, c));
                                                        ui.close();
                                                    }
                                                }
                                            })
                                            .response
                                            .on_disabled_hover_text(t!("prefs-key-add-off"));
                                        });
                                    });
                                });
                            });
                        }
                        ui.add_space(14.0);
                        ui.horizontal(|ui| {
                            if ui.button(t!("form-key-new")).clicked() {
                                self.new_key = Some(NewKey::new(false));
                            }
                            if ui.button(t!("prefs-keys-again")).on_hover_text(t!("prefs-keys-again-tip")).clicked() {
                                let ctx = ui.ctx().clone();
                                self.reload_keys(&ctx);
                            }
                        });
                    });
                    card(ui, t!("prefs-keys-how"), |ui| {
                        hint(ui, t!("prefs-keys-how-1"));
                        ui.add_space(4.0);
                        hint(ui, t!("prefs-keys-how-2"));
                    });
                    if let Some(cmd) = copy_id
                        && let Err(e) = rivet_xdg::launch::run_shell(&cmd, None, true)
                    {
                        self.say(t!("said-cant-open-terminal", error = e.to_string()), true);
                    }
                }
                Page::Keyboard => {
                    rivet_look::keys::page(ui, "ftp-keys", &mut self.s.keys, crate::keys::FIXED);
                }
                Page::About => prefs::about(ui, about_icon.as_ref(), "Rivet FTP", env!("CARGO_PKG_VERSION"), t!("about-line")),
            }
            if let Some(name) = remove
                && let Some(gone) = self.store.remove(&name)
            {
                match self.store.save() {
                    Ok(()) => self.say(t!("said-removed", name = gone.name.as_str()), false),
                    Err(e) => self.say(t!("said-cant-save", error = e.to_string()), true),
                }
            }
            if let Some(name) = edit
                && let Some(c) = self.store.find(&name)
            {
                self.form = Some(Form::from(c));
            }
            if let Some(name) = open
                && let Some(c) = self.store.find(&name).cloned()
            {
                let ctx = ui.ctx().clone();
                self.open_connection(c, &ctx, false);
            }
        });
        self.prefs_win = win;
        if let Some(i) = shown.picked {
            self.prefs_page = Page::ALL[i];
        }
        if !shown.open {
            self.prefs_open = false;
        }
        if self.s != before {
            if self.s.show_hidden != before.show_hidden {
                self.reload_local();
                self.reload_remote();
            }
            self.s.save();
        }
    }
}

/// A command in a quiet box, with a Copy button beside it.
fn chip(ui: &mut egui::Ui, text: &str) {
    ui.horizontal(|ui| {
        let v = ui.visuals().clone();
        egui::Frame::NONE.fill(palette::mix(v.faint_bg_color, v.text_color(), 0.06)).corner_radius(r_button()).inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
            // Long paths are shortened (the whole line is in the tooltip and on Copy).
            ui.set_max_width(250.0);
            ui.add(egui::Label::new(egui::RichText::new(text).monospace().size(12.5 * rivet_look::fonts::scale())).truncate()).on_hover_text(text);
        });
        if ui.small_button(t!("prefs-copy")).on_hover_text(t!("prefs-copy-tip")).clicked() {
            ui.ctx().copy_text(text.to_string());
        }
    });
}
