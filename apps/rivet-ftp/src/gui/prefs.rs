//! Preferences, with its Keyboard and About pages: the shared Preferences window.

use eframe::egui::{self, Sense, Stroke, Vec2};
use rivet_look::prefs::{self, card, grid};
use rivet_look::theme::{paint_tex, r_button};
use rivet_look::{palette, windows};

use super::menus::{Cmd, GLOBAL, LIST, shortcut_for};
use super::*;
use crate::settings::OnExists;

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
    /// What the page is for, under its title.
    fn about(self) -> &'static str {
        match self {
            Page::Appearance => "The style, colors and text size, and what the window shows",
            Page::Toolbar => "Whether the menu bar shows, and the toolbar's buttons",
            Page::Transfers => "What happens when you send, edit or delete files",
            Page::Connections => "Your saved servers, and reaching them from a terminal",
            Page::Keys => "The keys you log in to servers with",
            Page::Keyboard => "Keys and what they do",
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

pub const ICON_SVG: &str = include_str!("../../data/rivet-ftp.svg");

impl FtpApp {
    pub(super) fn app_icon(&mut self, ctx: &egui::Context) -> Option<egui::TextureHandle> {
        if self.app_icon.is_none() {
            let px = (96.0 * ctx.pixels_per_point()) as u32;
            self.app_icon = rivet_look::icons::render_svg(ICON_SVG.as_bytes(), px).map(|img| ctx.load_texture("rivet-ftp-icon", img, egui::TextureOptions::LINEAR));
        }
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
        let tabs: Vec<prefs::Tab> = Page::ALL.iter().zip(&tab_icons).map(|(p, icon)| prefs::Tab::new(p.label(), icon.as_ref()).about(p.about()).apart(*p == Page::About)).collect();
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
                    card(ui, "Window", |ui| {
                        ui.checkbox(&mut self.s.show_sidebar, "Saved connections beside the panes");
                        ui.checkbox(&mut self.s.show_queue, "Transfers under the panes");
                        ui.checkbox(&mut self.s.show_hidden, "Hidden files");
                    });
                }
                Page::Toolbar => {
                    use crate::settings::Tool;
                    card(ui, "Menu bar", |ui| {
                        ui.checkbox(&mut self.s.show_menubar, "Show the menu bar");
                        hint(ui, "Hidden, its menus fold into the toolbar's menu button (Ctrl+M).");
                    });
                    let tex: Vec<(Tool, Option<egui::TextureHandle>)> = Tool::ALL.iter().map(|t| (*t, if t.icons().0.is_empty() { None } else { self.named_icon(ui.ctx(), t.icons().0) })).collect();
                    card(ui, "Toolbar", |ui| {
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
                        hint(ui, "Buttons before Quick Connect sit on its left, the rest on its right.");
                    });
                }
                Page::Transfers => {
                    card(ui, "Sending files", |ui| {
                        grid(ui, "ftp-send", |ui| {
                            ui.label("If it's already there");
                            ui.horizontal(|ui| {
                                ui.selectable_value(&mut self.s.on_exists, OnExists::Ask, "Ask");
                                ui.selectable_value(&mut self.s.on_exists, OnExists::Replace, "Replace");
                                ui.selectable_value(&mut self.s.on_exists, OnExists::Skip, "Skip");
                            });
                            ui.end_row();
                            ui.label("Double-click a file");
                            ui.horizontal(|ui| {
                                ui.selectable_value(&mut self.s.double_click_sends, true, "Sends it across");
                                ui.selectable_value(&mut self.s.double_click_sends, false, "Only selects it");
                            });
                            ui.end_row();
                        });
                        ui.add_space(14.0);
                        ui.checkbox(&mut self.s.clear_finished, "Remove finished transfers from the list");
                    });
                    let editors: Vec<(String, String)> = {
                        let apps = self.apps();
                        let mut v: Vec<(String, String)> = rivet_xdg::launch::apps_for(apps, "text/plain").into_iter().map(|a| (a.id.clone(), a.name.clone())).collect();
                        v.sort_by_key(|a| a.1.to_lowercase());
                        v.dedup_by(|a, b| a.0 == b.0);
                        v
                    };
                    card(ui, "Editing server files", |ui| {
                        grid(ui, "ftp-edit", |ui| {
                            ui.label("Open them with");
                            let current = editors.iter().find(|(id, _)| *id == self.s.editor).map(|(_, n)| n.clone()).unwrap_or_else(|| "The default app for each type".into());
                            egui::ComboBox::from_id_salt("ftp-editor").width(260.0).selected_text(current).show_ui(ui, |ui| {
                                rivet_menu::menu_style(ui);
                                if ui.selectable_label(self.s.editor.is_empty(), "The default app for each type").clicked() {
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
                        hint(ui, "Open a server file with F4, and each save goes back to the server.");
                    });
                    card(ui, "Deleting", |ui| {
                        ui.checkbox(&mut self.s.confirm_delete, "Ask before deleting files on the server");
                        hint(ui, "Files deleted on a server can't be brought back.");
                    });
                    card(ui, "This computer", |ui| {
                        grid(ui, "ftp-local", |ui| {
                            ui.label("Start in");
                            ui.horizontal(|ui| {
                                ui.selectable_value(&mut self.s.remember_local, true, "Where you left off");
                                ui.selectable_value(&mut self.s.remember_local, false, "Your home folder");
                            });
                            ui.end_row();
                        });
                        hint(ui, "A saved connection with its own local folder always opens there.");
                    });
                }
                Page::Connections => {
                    let items = self.store.items.clone();
                    let current = self.conn.as_ref().map(|c| c.name.clone());
                    let server_icon = self.named_icon(ui.ctx(), &["network-server-symbolic", "network-workgroup-symbolic"]);
                    card(ui, "Saved connections", |ui| {
                        if items.is_empty() {
                            hint(ui, "None yet.");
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
                                        (Some(k), _) => format!(" · key {}", std::path::Path::new(k).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()),
                                        (None, rivet_connections::Protocol::Sftp) => " · usual keys".into(),
                                        _ => String::new(),
                                    };
                                    ui.label(egui::RichText::new(format!("{kind} · {}{key}", c.target())).small().color(weak));
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    if ui.button("Remove").clicked() {
                                        remove = Some(c.name.clone());
                                    }
                                    if ui.button("Edit…").clicked() {
                                        edit = Some(c.name.clone());
                                    }
                                    let here = current.as_deref() == Some(c.name.as_str());
                                    if ui.add_enabled(!here, egui::Button::new(if here { "Connected" } else { "Connect" })).clicked() {
                                        open = Some(c.name.clone());
                                    }
                                });
                            });
                        }
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            if ui.button("New Connection…").clicked() {
                                self.form = Some(Form::blank());
                            }
                        });
                    });
                    let store_path = rivet_xdg::text::tidy_path(&self.store.path);
                    let ssh_path = rivet_xdg::text::tidy_path(&self.store.ssh_config_path());
                    let example = items.iter().find(|c| c.ssh_config_block().is_some()).map(|c| c.alias()).unwrap_or_else(|| "NAME".into());
                    card(ui, "From a terminal", |ui| {
                        grid(ui, "ftp-term", |ui| {
                            ui.label("Log in with ssh");
                            chip(ui, &format!("rivet-ftp ssh {example}"));
                            ui.end_row();
                            ui.label("Use plain ssh, scp, rsync and git");
                            chip(ui, &format!("Include {ssh_path}"));
                            ui.end_row();
                        });
                        ui.add_space(10.0);
                        hint(ui, "Put the Include line near the top of ~/.ssh/config.");
                    });
                    card(ui, "Where they're kept", |ui| {
                        ui.label(egui::RichText::new(&store_path).monospace().size(12.5));
                        ui.add_space(2.0);
                        hint(ui, "Plain text that only you can read, with no passwords in it.");
                    });
                }
                Page::Keys => {
                    let keys = self.keys.clone();
                    let loading = self.keys_rx.is_some();
                    let sftp: Vec<rivet_connections::Connection> = self.store.items.iter().filter(|c| c.protocol == rivet_connections::Protocol::Sftp).cloned().collect();
                    let key_icon = self.named_icon(ui.ctx(), &["dialog-password-symbolic", "channel-secure-symbolic", "security-high-symbolic"]);
                    let users: Vec<Vec<String>> = keys.iter().map(|k| self.key_users(k)).collect();
                    let mut copy_id: Option<String> = None;
                    card(ui, "Your keys", |ui| {
                        if loading && keys.is_empty() {
                            ui.horizontal(|ui| {
                                rivet_look::widgets::spinner(ui);
                                ui.label(egui::RichText::new("Looking in ~/.ssh…").color(weak));
                            });
                        } else if keys.is_empty() {
                            ui.label("You don't have any SSH keys yet.");
                            hint(ui, "A key logs you in to servers without a password.");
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
                                // The buttons sit on the right; the text gets the rest.
                                let text_w = (ui.available_width() - 270.0).max(160.0);
                                ui.vertical(|ui| {
                                    ui.set_width(text_w);
                                    ui.spacing_mut().item_spacing.y = 3.0;
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 6.0;
                                        ui.label(egui::RichText::new(&k.name).strong());
                                        rivet_look::widgets::tag(ui, &k.kind_label(), weak);
                                        match k.passphrase {
                                            Some(true) => {
                                                rivet_look::widgets::tag(ui, "Passphrase", weak);
                                            }
                                            Some(false) => {
                                                rivet_look::widgets::tag(ui, "No passphrase", weak);
                                            }
                                            None => {}
                                        }
                                        if k.in_agent {
                                            rivet_look::widgets::tag(ui, "In ssh agent", v.selection.bg_fill);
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
                                    let used_text = if used.is_empty() { "Not used by a saved connection".to_string() } else { format!("Used by {}", used.join(", ")) };
                                    ui.label(egui::RichText::new(used_text).small().color(weak));
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                if ui.add_enabled(k.public.is_some(), egui::Button::new("Copy Public Key")).on_hover_text("Safe to share: paste it into a server's list of keys").clicked()
                                    && let Some(pk) = &k.public
                                {
                                    ui.ctx().copy_text(pk.clone());
                                    self.say(format!("Copied the public key of {}", k.name), false);
                                }
                                ui.add_enabled_ui(k.public.is_some() && !sftp.is_empty(), |ui| {
                                    ui.menu_button("Add to Server", |ui| {
                                        rivet_menu::menu_style(ui);
                                        ui.label(egui::RichText::new("Opens a terminal: log in once with your password").small().color(weak));
                                        ui.separator();
                                        for c in &sftp {
                                            if ui.button(&c.name).on_hover_text(c.target()).clicked() {
                                                copy_id = Some(rivet_connections::keys::copy_id_command(k, c));
                                                ui.close();
                                            }
                                        }
                                    })
                                    .response
                                    .on_disabled_hover_text("Save an SFTP connection first");
                                });
                                });
                            });
                        }
                        ui.add_space(14.0);
                        ui.horizontal(|ui| {
                            if ui.button("New Key…").clicked() {
                                self.new_key = Some(NewKey::new(false));
                            }
                            if ui.button("Look Again").on_hover_text("Read ~/.ssh again").clicked() {
                                let ctx = ui.ctx().clone();
                                self.reload_keys(&ctx);
                            }
                        });
                    });
                    card(ui, "How keys are used", |ui| {
                        hint(ui, "Choose a key in each connection's settings; without one, ssh tries its usual keys.");
                        ui.add_space(4.0);
                        hint(ui, "Rivet FTP never sends a private key anywhere.");
                    });
                    if let Some(cmd) = copy_id
                        && let Err(e) = rivet_xdg::launch::run_shell(&cmd, None, true)
                    {
                        self.say(format!("Couldn't open a terminal: {e}"), true);
                    }
                }
                Page::Keyboard => {
                    let mut rows: Vec<(&str, String)> = vec![("Move through the list", "Up / Down".into()), ("Extend the selection", "Shift+Up / Down".into()), ("Open a folder, or send a file across", "Enter".into())];
                    for (_, _, c) in GLOBAL.iter().chain(LIST) {
                        rows.push((cmd_label(*c), shortcut_for(*c)));
                    }
                    let keys: Vec<(&str, &str)> = rows.iter().map(|(w, k)| (*w, k.as_str())).collect();
                    card(ui, "Keys", |ui| prefs::keys(ui, "ftp-keys", &keys));
                }
                Page::About => prefs::about(ui, about_icon.as_ref(), "Rivet FTP", env!("CARGO_PKG_VERSION"), "Transfer files to and from your servers, side by side."),
            }
            if let Some(name) = remove
                && let Some(gone) = self.store.remove(&name)
            {
                match self.store.save() {
                    Ok(()) => self.say(format!("Removed \"{}\".", gone.name), false),
                    Err(e) => self.say(format!("Couldn't save: {e}"), true),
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
            ui.add(egui::Label::new(egui::RichText::new(text).monospace().size(12.5)).truncate()).on_hover_text(text);
        });
        if ui.small_button("Copy").on_hover_text("Copy to the clipboard").clicked() {
            ui.ctx().copy_text(text.to_string());
        }
    });
}

fn cmd_label(c: Cmd) -> &'static str {
    match c {
        Cmd::NewConnection => "New connection",
        Cmd::NewWindow => "New window",
        Cmd::QuickConnect => "Quick connect",
        Cmd::Disconnect => "Disconnect",
        Cmd::Preferences => "Preferences",
        Cmd::Quit => "Quit",
        Cmd::SelectAll => "Select everything",
        Cmd::Rename => "Rename",
        Cmd::Delete => "Delete on the server",
        Cmd::NewFolder => "New folder",
        Cmd::ToggleMenubar => "Show or hide the menu bar",
        Cmd::ToggleSidebar => "Show or hide saved connections",
        Cmd::ToggleQueue => "Show or hide transfers",
        Cmd::ToggleHidden => "Show or hide hidden files",
        Cmd::Refresh => "Refresh",
        Cmd::EditConnection => "Edit the connection",
        Cmd::CopyLocation => "Copy the location",
        Cmd::SortBy(_) => "Sort",
        Cmd::SortReverse => "Reverse the order",
        Cmd::EditRemote => "Open a server file in an editor",
        Cmd::Properties => "Properties and permissions",
        Cmd::Preview => "Preview (pictures, video, music, code)",
        Cmd::NewTab => "New tab",
        Cmd::CloseTab => "Close the tab",
        Cmd::NextTab => "Next tab",
        Cmd::PrevTab => "Previous tab",
        Cmd::Up => "Up a folder",
        Cmd::LocalHome => "Home folder",
        Cmd::ServerHome => "Server home",
        Cmd::SwitchPane => "Other pane",
        Cmd::TypePath => "Type a path",
        Cmd::Upload => "Upload the selection",
        Cmd::Download => "Download the selection",
        Cmd::ClearFinished => "Clear finished transfers",
        Cmd::Shortcuts => "Keyboard shortcuts",
        Cmd::About => "About",
    }
}
