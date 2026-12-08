//! Everything the menus and keyboard shortcuts can do, the menu bar, and the menu button shown
//! when the menu bar is hidden.

use eframe::egui::{self, Key, KeyboardShortcut, Modifiers, Vec2};

use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Cmd {
    NewConnection,
    NewWindow,
    QuickConnect,
    Disconnect,
    Preferences,
    Quit,
    SelectAll,
    Rename,
    Delete,
    NewFolder,
    ToggleMenubar,
    ToggleSidebar,
    ToggleQueue,
    ToggleHidden,
    Refresh,
    EditConnection,
    CopyLocation,
    SortBy(crate::listing::SortCol),
    SortReverse,
    EditRemote,
    Properties,
    Preview,
    NewTab,
    CloseTab,
    NextTab,
    PrevTab,
    Up,
    LocalHome,
    ServerHome,
    SwitchPane,
    TypePath,
    Upload,
    Download,
    ClearFinished,
    Shortcuts,
    About,
}

const CTRL: Modifiers = Modifiers::COMMAND;
const CTRL_SHIFT: Modifiers = Modifiers { shift: true, ..Modifiers::COMMAND };
const ALT: Modifiers = Modifiers::ALT;

/// Shortcuts that work anywhere in the window (also while a text field has the keyboard).
pub(super) const GLOBAL: &[(Modifiers, Key, Cmd)] = &[
    // Shifted ones first: Ctrl+N would also match Ctrl+Shift+N (extra Shift is ignored).
    (CTRL_SHIFT, Key::N, Cmd::NewWindow),
    (CTRL_SHIFT, Key::K, Cmd::NewConnection),
    (CTRL_SHIFT, Key::D, Cmd::Disconnect),
    (CTRL_SHIFT, Key::Tab, Cmd::PrevTab),
    (CTRL, Key::N, Cmd::NewFolder),
    (CTRL, Key::K, Cmd::QuickConnect),
    (CTRL, Key::Comma, Cmd::Preferences),
    (CTRL, Key::Q, Cmd::Quit),
    (CTRL, Key::M, Cmd::ToggleMenubar),
    (Modifiers::NONE, Key::F9, Cmd::ToggleSidebar),
    (Modifiers::NONE, Key::F8, Cmd::ToggleQueue),
    (CTRL, Key::H, Cmd::ToggleHidden),
    (Modifiers::NONE, Key::F5, Cmd::Refresh),
    (ALT, Key::Home, Cmd::LocalHome),
    (CTRL, Key::L, Cmd::TypePath),
    (CTRL, Key::U, Cmd::Upload),
    (CTRL, Key::D, Cmd::Download),
    (Modifiers::NONE, Key::F1, Cmd::Shortcuts),
    (CTRL, Key::T, Cmd::NewTab),
    (CTRL, Key::W, Cmd::CloseTab),
    (CTRL, Key::PageDown, Cmd::NextTab),
    (CTRL, Key::PageUp, Cmd::PrevTab),
    (CTRL, Key::Tab, Cmd::NextTab),
];

/// Shortcuts for the file lists (only when no text field has the keyboard).
pub(super) const LIST: &[(Modifiers, Key, Cmd)] = &[
    (CTRL, Key::A, Cmd::SelectAll),
    (Modifiers::NONE, Key::F2, Cmd::Rename),
    (Modifiers::NONE, Key::Delete, Cmd::Delete),
    (Modifiers::NONE, Key::Backspace, Cmd::Up),
    (ALT, Key::ArrowUp, Cmd::Up),
    (Modifiers::NONE, Key::Tab, Cmd::SwitchPane),
    (Modifiers::NONE, Key::F4, Cmd::EditRemote),
    (Modifiers::NONE, Key::Space, Cmd::Preview),
    (CTRL, Key::I, Cmd::Properties),
];

/// The shortcut shown beside a command in the menus.
pub(super) fn shortcut_for(cmd: Cmd) -> String {
    let Some((m, k, _)) = GLOBAL.iter().chain(LIST).find(|(_, _, c)| *c == cmd) else { return String::new() };
    let mut s = String::new();
    if m.shift {
        s.push_str("Shift+");
    }
    if m.command {
        s.push_str("Ctrl+");
    }
    if m.alt {
        s.push_str("Alt+");
    }
    s.push_str(match k {
        Key::Comma => ",",
        Key::ArrowUp => "Up",
        other => other.name(),
    });
    s
}

impl FtpApp {
    pub(super) fn run(&mut self, cmd: Cmd, ctx: &egui::Context) {
        let side = self.focus;
        match cmd {
            Cmd::NewConnection => self.form = Some(Form::blank()),
            Cmd::NewWindow => {
                // Another Rivet FTP window (its own copy of the program).
                if self.shot.is_none()
                    && let Ok(exe) = std::env::current_exe()
                {
                    let r = std::process::Command::new(exe).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn();
                    if let Err(e) = r {
                        self.note = Some((format!("Couldn't open a window: {e}"), true));
                    }
                }
            }
            Cmd::QuickConnect => self.focus_quick = true,
            Cmd::Disconnect => {
                if let Some(c) = &self.conn {
                    let name = c.name.clone();
                    self.disconnect();
                    self.note = Some((format!("Disconnected from {name}."), false));
                }
            }
            Cmd::Preferences => self.prefs_open = !self.prefs_open,
            Cmd::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Cmd::SelectAll => {
                let p = self.pane(side);
                p.selected = p.entries.iter().map(|e| e.name.clone()).collect();
            }
            Cmd::Rename => {
                let sel = self.pane_ref(side).selected_entries();
                if sel.len() == 1 && (side == Side::Local || self.browse.is_some()) {
                    self.prompt = Some(Prompt::Rename(side, sel[0].name.clone(), sel[0].name.clone()));
                }
            }
            Cmd::Delete => {
                let sel = self.remote.selected_entries();
                if side == Side::Remote && !sel.is_empty() {
                    if self.s.confirm_delete {
                        self.prompt = Some(Prompt::Delete(sel));
                    } else {
                        self.delete_remote(sel);
                    }
                }
            }
            Cmd::NewFolder => {
                if side == Side::Local || self.browse.is_some() {
                    self.prompt = Some(Prompt::NewFolder(side, String::new()));
                }
            }
            Cmd::ToggleMenubar => {
                self.s.show_menubar = !self.s.show_menubar;
                self.s.save();
            }
            Cmd::ToggleSidebar => {
                self.s.show_sidebar = !self.s.show_sidebar;
                self.s.save();
            }
            Cmd::ToggleQueue => {
                self.s.show_queue = !self.s.show_queue;
                self.s.save();
            }
            Cmd::ToggleHidden => self.toggle_hidden(),
            Cmd::Refresh => self.reload(side),
            Cmd::EditConnection => {
                if let Some(c) = self.conn.as_ref().and_then(|c| self.store.find(&c.name)).cloned() {
                    self.form = Some(Form::from(&c));
                }
            }
            Cmd::CopyLocation => {
                let p = self.pane_ref(side);
                let sel = p.selected_entries();
                let text = match side {
                    Side::Local => {
                        let base = std::path::Path::new(&p.path);
                        if sel.len() == 1 { base.join(&sel[0].name).display().to_string() } else { p.path.clone() }
                    }
                    Side::Remote => match &self.conn {
                        Some(c) => {
                            let mut c = c.clone();
                            c.remote = Some(if sel.len() == 1 { crate::sftp::join(&p.path, &sel[0].name) } else { p.path.clone() });
                            c.url()
                        }
                        None => String::new(),
                    },
                };
                if !text.is_empty() {
                    ctx.copy_text(text.clone());
                    self.note = Some((format!("Copied {text}"), false));
                }
            }
            Cmd::SortBy(col) => {
                let p = self.pane(side);
                p.sort = crate::listing::Sort { col, desc: if p.sort.col == col { p.sort.desc } else { col != crate::listing::SortCol::Name } };
                let order = p.sort;
                crate::listing::sort_by(std::sync::Arc::make_mut(&mut p.entries).as_mut_slice(), order);
            }
            Cmd::NewTab => self.new_tab(),
            Cmd::CloseTab => self.close_tab(self.active),
            Cmd::NextTab => {
                let n = self.tab_count();
                self.switch_tab((self.active + 1) % n);
            }
            Cmd::PrevTab => {
                let n = self.tab_count();
                self.switch_tab((self.active + n - 1) % n);
            }
            Cmd::Preview => {
                if side == Side::Local || self.transfer.is_some() {
                    self.open_preview(side);
                }
            }
            Cmd::Properties => {
                if side == Side::Local || self.browse.is_some() {
                    self.show_info(side);
                }
            }
            Cmd::EditRemote => {
                let sel = self.remote.selected_entries();
                if side == Side::Remote && sel.len() == 1 && !sel[0].is_dir {
                    self.edit_remote(&sel[0], None);
                }
            }
            Cmd::SortReverse => {
                let p = self.pane(side);
                p.sort.desc = !p.sort.desc;
                let order = p.sort;
                crate::listing::sort_by(std::sync::Arc::make_mut(&mut p.entries).as_mut_slice(), order);
            }
            Cmd::Up => self.go_up(side),
            Cmd::LocalHome => {
                self.focus = Side::Local;
                self.open_local(rivet_xdg::places::home().to_string_lossy().into_owned());
            }
            Cmd::ServerHome => {
                if let Some(h) = self.remote_home.clone() {
                    self.focus = Side::Remote;
                    self.open_remote(h);
                }
            }
            Cmd::SwitchPane => self.focus = side.other(),
            Cmd::TypePath => {
                let p = self.pane(side);
                if !p.path.is_empty() {
                    p.editing = Some(p.path.clone());
                }
            }
            Cmd::Upload => {
                let items = self.local.selected_entries();
                self.transfer_items(Side::Local, items);
            }
            Cmd::Download => {
                let items = self.remote.selected_entries();
                self.transfer_items(Side::Remote, items);
            }
            Cmd::ClearFinished => self.queue.retain(|j| j.state == JobState::Waiting),
            Cmd::Shortcuts => self.keys_open = !self.keys_open,
            Cmd::About => {
                self.prefs_page = super::prefs::Page::About;
                self.prefs_open = true;
            }
        }
    }

    /// Shortcuts: the global ones always, the list ones when no text field or dialog has the
    /// keyboard.
    pub(super) fn shortcuts(&mut self, ctx: &egui::Context) {
        if self.preview.is_some() || self.form.is_some() || self.prompt.is_some() || self.new_key.is_some() {
            return;
        }
        let typing = ctx.memory(|m| m.focused().is_some());
        let mut hits = Vec::new();
        ctx.input_mut(|i| {
            for (m, k, c) in GLOBAL {
                if i.consume_shortcut(&KeyboardShortcut::new(*m, *k)) {
                    hits.push(*c);
                }
            }
            if !typing {
                for (m, k, c) in LIST {
                    if i.consume_shortcut(&KeyboardShortcut::new(*m, *k)) {
                        hits.push(*c);
                    }
                }
            }
        });
        for c in hits {
            self.run(c, ctx);
        }
    }

    /// A menu item that runs a command, with its shortcut beside it.
    fn item(&mut self, m: &mut rivet_menu::Menus, ctx: &egui::Context, label: &str, cmd: Cmd, enabled: bool) {
        if m.item(label, &shortcut_for(cmd), enabled) {
            self.run(cmd, ctx);
        }
    }

    /// A menu item with a check box in front.
    fn toggle(&mut self, m: &mut rivet_menu::Menus, ctx: &egui::Context, on: bool, label: &str, cmd: Cmd) {
        if m.check(label, &shortcut_for(cmd), on) {
            self.run(cmd, ctx);
        }
    }

    /// The menus, written once: drawn as the menu bar, or shown on the panel by Rivet Shell's
    /// app menu (rivet-menu).
    pub(super) fn menus(&mut self, m: &mut rivet_menu::Menus, ctx: &egui::Context) {
        use crate::listing::SortCol;
        let connected = self.browse.is_some() && !self.connecting;
        let saved_conn = self.conn.as_ref().is_some_and(|c| self.store.find(&c.name).is_some());
        let sel_local = !self.local.selected.is_empty();
        let sel_remote = !self.remote.selected.is_empty();
        let focus = self.focus;
        let sel_focus = self.pane_ref(focus).selected.len();
        let can_edit = focus == Side::Local || connected;
        m.menu("File", |m| {
            self.item(m, ctx, "Create New Folder", Cmd::NewFolder, can_edit);
            let one_file = focus == Side::Remote && connected && self.remote.selected_entries().first().is_some_and(|e| !e.is_dir) && sel_remote && self.remote.selected.len() == 1;
            self.item(m, ctx, "Preview", Cmd::Preview, sel_focus > 0 && (focus == Side::Local || connected));
            self.item(m, ctx, "Open in Editor", Cmd::EditRemote, one_file);
            self.item(m, ctx, "Properties", Cmd::Properties, sel_focus > 0 && (focus == Side::Local || connected));
            m.separator();
            self.item(m, ctx, "New Window", Cmd::NewWindow, true);
            self.item(m, ctx, "New Tab", Cmd::NewTab, true);
            self.item(m, ctx, "New Connection…", Cmd::NewConnection, true);
            m.menu("Connect To", |m| {
                if self.store.items.is_empty() {
                    m.note("No saved connections");
                }
                for c in self.store.items.clone() {
                    if m.item(&c.name, "", true) {
                        self.open_connection(c, ctx, false);
                    }
                }
            });
            self.item(m, ctx, "Quick Connect", Cmd::QuickConnect, true);
            self.item(m, ctx, "Edit Connection…", Cmd::EditConnection, saved_conn);
            self.item(m, ctx, "Disconnect", Cmd::Disconnect, self.conn.is_some());
            m.separator();
            self.item(m, ctx, if self.tab_count() > 1 { "Close Tab" } else { "Close Tab (Disconnect)" }, Cmd::CloseTab, self.tab_count() > 1 || self.conn.is_some());
            self.item(m, ctx, "Close Window", Cmd::Quit, true);
        });
        m.menu("Edit", |m| {
            self.item(m, ctx, "Select All", Cmd::SelectAll, true);
            self.item(m, ctx, "Copy Location", Cmd::CopyLocation, focus == Side::Local || connected);
            m.separator();
            self.item(m, ctx, "Rename…", Cmd::Rename, can_edit && sel_focus == 1);
            self.item(m, ctx, "Delete from Server…", Cmd::Delete, focus == Side::Remote && connected && sel_focus > 0);
            m.separator();
            self.item(m, ctx, "Preferences", Cmd::Preferences, true);
        });
        m.menu("View", |m| {
            self.item(m, ctx, "Reload", Cmd::Refresh, true);
            m.separator();
            self.toggle(m, ctx, self.s.show_hidden, "Show Hidden Files", Cmd::ToggleHidden);
            self.toggle(m, ctx, self.s.show_sidebar, "Connections", Cmd::ToggleSidebar);
            self.toggle(m, ctx, self.s.show_queue, "Transfers", Cmd::ToggleQueue);
            // The menu bar can't be turned back on from the panel, so only the window's own has it.
            if !m.recording() {
                self.toggle(m, ctx, self.s.show_menubar, "Menubar", Cmd::ToggleMenubar);
            }
            m.separator();
            m.menu("Sort Items", |m| {
                let sort = self.pane_ref(focus).sort;
                for (col, label) in [(SortCol::Name, "By Name"), (SortCol::Size, "By Size"), (SortCol::Modified, "By Modification Date")] {
                    if m.radio(label, &shortcut_for(Cmd::SortBy(col)), sort.col == col) {
                        self.run(Cmd::SortBy(col), ctx);
                    }
                }
                m.separator();
                self.toggle(m, ctx, sort.desc, "Reversed Order", Cmd::SortReverse);
            });
        });
        m.menu("Go", |m| {
            self.item(m, ctx, "Open Parent", Cmd::Up, true);
            m.separator();
            self.item(m, ctx, "Home", Cmd::LocalHome, true);
            self.item(m, ctx, "Server Home", Cmd::ServerHome, connected);
            m.separator();
            self.item(m, ctx, "Location…", Cmd::TypePath, focus == Side::Local || connected);
            self.item(m, ctx, "Other Pane", Cmd::SwitchPane, true);
        });
        m.menu("Transfer", |m| {
            self.item(m, ctx, "Upload", Cmd::Upload, connected && sel_local);
            self.item(m, ctx, "Download", Cmd::Download, connected && sel_remote);
            m.separator();
            let finished = self.queue.iter().any(|j| j.state != JobState::Waiting);
            self.item(m, ctx, "Clear Finished", Cmd::ClearFinished, finished);
        });
        m.menu("Help", |m| {
            self.item(m, ctx, "Keyboard Shortcuts", Cmd::Shortcuts, true);
            m.separator();
            self.item(m, ctx, "About Rivet FTP", Cmd::About, true);
        });
    }
}

pub(super) fn menu_style(ui: &mut egui::Ui) {
    ui.set_min_width(220.0);
    ui.spacing_mut().button_padding = Vec2::new(10.0, 5.0);
    ui.spacing_mut().item_spacing.y = 3.0;
}
