//! Everything the menus and keyboard shortcuts can do, the menu bar, and the menu button shown
//! when the menu bar is hidden.

use eframe::egui;
use rivet_look::keys::{Action, Scope};

use crate::keys;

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

/// The command each action runs: a key, a menu row and the toolbar all reach [FtpApp::run].
const BINDINGS: &[(Action, Cmd)] = &[
    (keys::NEW_FOLDER, Cmd::NewFolder),
    (keys::PREVIEW, Cmd::Preview),
    (keys::OPEN_IN_EDITOR, Cmd::EditRemote),
    (keys::PROPERTIES, Cmd::Properties),
    (keys::NEW_WINDOW, Cmd::NewWindow),
    (keys::NEW_TAB, Cmd::NewTab),
    (keys::NEW_CONNECTION, Cmd::NewConnection),
    (keys::QUICK_CONNECT, Cmd::QuickConnect),
    (keys::EDIT_CONNECTION, Cmd::EditConnection),
    (keys::DISCONNECT, Cmd::Disconnect),
    (keys::CLOSE_TAB, Cmd::CloseTab),
    (keys::CLOSE_WINDOW, Cmd::Quit),
    (keys::SELECT_ALL, Cmd::SelectAll),
    (keys::COPY_LOCATION, Cmd::CopyLocation),
    (keys::RENAME, Cmd::Rename),
    (keys::DELETE, Cmd::Delete),
    (keys::PREFERENCES, Cmd::Preferences),
    (keys::RELOAD, Cmd::Refresh),
    (keys::HIDDEN_FILES, Cmd::ToggleHidden),
    (keys::SIDEBAR, Cmd::ToggleSidebar),
    (keys::TRANSFERS, Cmd::ToggleQueue),
    (keys::MENU_BAR, Cmd::ToggleMenubar),
    (keys::SORT_NAME, Cmd::SortBy(crate::listing::SortCol::Name)),
    (keys::SORT_SIZE, Cmd::SortBy(crate::listing::SortCol::Size)),
    (keys::SORT_MODIFIED, Cmd::SortBy(crate::listing::SortCol::Modified)),
    (keys::SORT_REVERSED, Cmd::SortReverse),
    (keys::UP, Cmd::Up),
    (keys::HOME, Cmd::LocalHome),
    (keys::SERVER_HOME, Cmd::ServerHome),
    (keys::LOCATION, Cmd::TypePath),
    (keys::OTHER_PANE, Cmd::SwitchPane),
    (keys::NEXT_TAB, Cmd::NextTab),
    (keys::PREVIOUS_TAB, Cmd::PrevTab),
    (keys::UPLOAD, Cmd::Upload),
    (keys::DOWNLOAD, Cmd::Download),
    (keys::CLEAR_FINISHED, Cmd::ClearFinished),
    (keys::KEYBOARD_SHORTCUTS, Cmd::Shortcuts),
    (keys::ABOUT, Cmd::About),
];

fn cmd_of(id: &str) -> Option<Cmd> {
    BINDINGS.iter().find(|(a, _)| a.id == id).map(|(_, c)| *c)
}

fn action_of(cmd: Cmd) -> Option<&'static Action> {
    BINDINGS.iter().find(|(_, c)| *c == cmd).map(|(a, _)| a)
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
                        self.say(t!("said-cant-open-window", error = e.to_string()), true);
                    }
                }
            }
            Cmd::QuickConnect => self.focus_quick = true,
            Cmd::Disconnect => {
                if let Some(c) = &self.conn {
                    let name = c.name.clone();
                    self.disconnect();
                    self.say(t!("said-disconnected", name = name), false);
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
                            c.remote = Some(if sel.len() == 1 { crate::session::join(&p.path, &sel[0].name) } else { p.path.clone() });
                            c.url()
                        }
                        None => String::new(),
                    },
                };
                if !text.is_empty() {
                    ctx.copy_text(text.clone());
                    self.say(t!("said-copied", text = text.as_str()), false);
                }
            }
            Cmd::SortBy(col) => {
                let p = self.pane(side);
                let order = crate::listing::Sort { col, desc: if p.sort.col == col { p.sort.desc } else { col != crate::listing::SortCol::Name } };
                p.resort(order);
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
                let order = crate::listing::Sort { desc: !p.sort.desc, ..p.sort };
                p.resort(order);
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
            Cmd::Shortcuts => {
                self.prefs_page = super::prefs::Page::Keyboard;
                self.prefs_open = true;
            }
            Cmd::About => {
                self.prefs_page = super::prefs::Page::About;
                self.prefs_open = true;
            }
        }
    }

    /// The keys: those that work anywhere always, the file lists' when no text field or dialog
    /// has the keyboard.
    pub(super) fn shortcuts(&mut self, ctx: &egui::Context) {
        if self.preview.is_some() || self.form.is_some() || self.prompt.is_some() || self.new_key.is_some() {
            return;
        }
        let typing = ctx.memory(|m| m.focused().is_some());
        let hits = self.s.keys.take(ctx, |s| match s {
            Scope::Window => true,
            Scope::Browse => !typing,
            Scope::Text => false,
        });
        for c in hits.into_iter().filter_map(cmd_of) {
            self.run(c, ctx);
        }
    }

    /// The key a command has now, as the menus and tooltips show it.
    pub(super) fn shortcut_for(&self, cmd: Cmd) -> String {
        action_of(cmd).map(|a| self.s.keys.shown(a)).unwrap_or_default()
    }

    /// A tooltip's words, with the command's key after them when it has one.
    pub(super) fn tip(&self, text: &str, cmd: Cmd) -> String {
        match self.shortcut_for(cmd) {
            k if k.is_empty() => text.to_string(),
            k => t!("tip-with-keys", tip = text, keys = k),
        }
    }

    /// A menu item that runs a command, with its shortcut beside it.
    fn item(&mut self, m: &mut rivet_menu::Menus, ctx: &egui::Context, cmd: Cmd, enabled: bool) {
        let Some(a) = action_of(cmd) else { return };
        if m.action(&self.s.keys, a, enabled) {
            self.run(cmd, ctx);
        }
    }

    /// A menu item with a check box in front.
    fn toggle(&mut self, m: &mut rivet_menu::Menus, ctx: &egui::Context, on: bool, cmd: Cmd) {
        let Some(a) = action_of(cmd) else { return };
        if m.action_check(&self.s.keys, a, on) {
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
        m.menu(t!("menu-file"), |m| {
            self.item(m, ctx, Cmd::NewFolder, can_edit);
            let one_file = focus == Side::Remote && connected && self.remote.selected_entries().first().is_some_and(|e| !e.is_dir) && sel_remote && self.remote.selected.len() == 1;
            self.item(m, ctx, Cmd::Preview, sel_focus > 0 && (focus == Side::Local || connected));
            self.item(m, ctx, Cmd::EditRemote, one_file);
            self.item(m, ctx, Cmd::Properties, sel_focus > 0 && (focus == Side::Local || connected));
            m.separator();
            self.item(m, ctx, Cmd::NewWindow, true);
            self.item(m, ctx, Cmd::NewTab, true);
            self.item(m, ctx, Cmd::NewConnection, true);
            m.menu(t!("menu-connect-to"), |m| {
                if self.store.items.is_empty() {
                    m.note(t!("side-empty"));
                }
                for c in self.store.items.clone() {
                    if m.item(&c.name, "", true) {
                        self.open_connection(c, ctx, false);
                    }
                }
            });
            self.item(m, ctx, Cmd::QuickConnect, true);
            self.item(m, ctx, Cmd::EditConnection, saved_conn);
            self.item(m, ctx, Cmd::Disconnect, self.conn.is_some());
            m.separator();
            let label = if self.tab_count() > 1 { t!("menu-close-tab") } else { t!("menu-close-tab-disconnect") };
            if m.item(label, &self.s.keys.shown(&keys::CLOSE_TAB), self.tab_count() > 1 || self.conn.is_some()) {
                self.run(Cmd::CloseTab, ctx);
            }
            self.item(m, ctx, Cmd::Quit, true);
        });
        m.menu(t!("menu-edit"), |m| {
            self.item(m, ctx, Cmd::SelectAll, true);
            self.item(m, ctx, Cmd::CopyLocation, focus == Side::Local || connected);
            m.separator();
            self.item(m, ctx, Cmd::Rename, can_edit && sel_focus == 1);
            self.item(m, ctx, Cmd::Delete, focus == Side::Remote && connected && sel_focus > 0);
            m.separator();
            self.item(m, ctx, Cmd::Preferences, true);
        });
        m.menu(t!("menu-view"), |m| {
            self.item(m, ctx, Cmd::Refresh, true);
            m.separator();
            self.toggle(m, ctx, self.s.show_hidden, Cmd::ToggleHidden);
            self.toggle(m, ctx, self.s.show_sidebar, Cmd::ToggleSidebar);
            self.toggle(m, ctx, self.s.show_queue, Cmd::ToggleQueue);
            // The menu bar can't be turned back on from the panel, so only the window's own has it.
            if !m.recording() {
                self.toggle(m, ctx, self.s.show_menubar, Cmd::ToggleMenubar);
            }
            m.separator();
            m.menu(t!("menu-sort"), |m| {
                let sort = self.pane_ref(focus).sort;
                for (col, label) in [(SortCol::Name, t!("menu-sort-name")), (SortCol::Size, t!("menu-sort-size")), (SortCol::Modified, t!("menu-sort-modified"))] {
                    if m.radio(label, &self.shortcut_for(Cmd::SortBy(col)), sort.col == col) {
                        self.run(Cmd::SortBy(col), ctx);
                    }
                }
                m.separator();
                self.toggle(m, ctx, sort.desc, Cmd::SortReverse);
            });
        });
        m.menu(t!("menu-go"), |m| {
            self.item(m, ctx, Cmd::Up, true);
            m.separator();
            self.item(m, ctx, Cmd::LocalHome, true);
            self.item(m, ctx, Cmd::ServerHome, connected);
            m.separator();
            self.item(m, ctx, Cmd::TypePath, focus == Side::Local || connected);
            self.item(m, ctx, Cmd::SwitchPane, true);
        });
        m.menu(t!("menu-transfer"), |m| {
            self.item(m, ctx, Cmd::Upload, connected && sel_local);
            self.item(m, ctx, Cmd::Download, connected && sel_remote);
            m.separator();
            let finished = self.queue.iter().any(|j| j.state != JobState::Waiting);
            self.item(m, ctx, Cmd::ClearFinished, finished);
        });
        m.menu(t!("menu-help"), |m| {
            self.item(m, ctx, Cmd::Shortcuts, true);
            m.separator();
            self.item(m, ctx, Cmd::About, true);
        });
    }
}
