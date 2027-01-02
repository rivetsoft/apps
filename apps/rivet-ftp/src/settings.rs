//! Rivet FTP's preferences, kept in `~/.config/rivet-ftp/settings` as plain `key=value` lines by
//! `rivet_xdg::settings`, which keeps keys it doesn't know. Checks (screenshot runs) start from the
//! defaults and never save.

use rivet_i18n::t;
use rivet_look::live::Appearance;

/// One thing on the toolbar. The quick-connect field and the menu button can be moved but
/// not removed; the menu button shows only while the menu bar is hidden.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Menu,
    Connections,
    NewConnection,
    QuickConnect,
    Disconnect,
    Up,
    Refresh,
    Home,
    ServerHome,
    NewFolder,
    Upload,
    Download,
    EditRemote,
    Properties,
    ShowHidden,
    Transfers,
    Preferences,
    Separator,
}

impl Tool {
    pub const ALL: [Tool; 18] = [
        Tool::Menu,
        Tool::Connections,
        Tool::NewConnection,
        Tool::QuickConnect,
        Tool::Disconnect,
        Tool::Up,
        Tool::Refresh,
        Tool::Home,
        Tool::ServerHome,
        Tool::NewFolder,
        Tool::Upload,
        Tool::Download,
        Tool::EditRemote,
        Tool::Properties,
        Tool::ShowHidden,
        Tool::Transfers,
        Tool::Preferences,
        Tool::Separator,
    ];

    pub fn default_layout() -> Vec<Tool> {
        use Tool::*;
        vec![Menu, Connections, NewConnection, Separator, QuickConnect, Disconnect, Separator, Upload, Download]
    }

    /// Can't be taken off the toolbar.
    pub fn fixed(self) -> bool {
        matches!(self, Tool::Menu | Tool::QuickConnect)
    }

    pub fn id(self) -> &'static str {
        use Tool::*;
        match self {
            Menu => "menu",
            Connections => "connections",
            NewConnection => "new-connection",
            QuickConnect => "quick-connect",
            Disconnect => "disconnect",
            Up => "up",
            Refresh => "refresh",
            Home => "home",
            ServerHome => "server-home",
            NewFolder => "new-folder",
            Upload => "upload",
            Download => "download",
            EditRemote => "edit",
            Properties => "properties",
            ShowHidden => "show-hidden",
            Transfers => "transfers",
            Preferences => "preferences",
            Separator => "separator",
        }
    }

    pub fn label(self) -> &'static str {
        use Tool::*;
        match self {
            Menu => t!("toolbar-menu"),
            Connections => t!("toolbar-connections"),
            NewConnection => t!("toolbar-new-connection"),
            QuickConnect => t!("toolbar-quick-connect"),
            Disconnect => t!("toolbar-disconnect"),
            Up => t!("toolbar-up"),
            Refresh => t!("toolbar-refresh"),
            Home => t!("toolbar-home"),
            ServerHome => t!("toolbar-server-home"),
            NewFolder => t!("toolbar-new-folder"),
            Upload => t!("toolbar-upload"),
            Download => t!("toolbar-download"),
            EditRemote => t!("toolbar-edit"),
            Properties => t!("toolbar-properties"),
            ShowHidden => t!("toolbar-show-hidden"),
            Transfers => t!("toolbar-transfers"),
            Preferences => t!("toolbar-preferences"),
            Separator => t!("toolbar-separator"),
        }
    }

    /// Icon names to try (symbolic first), and a short text when none is found.
    pub fn icons(self) -> (&'static [&'static str], &'static str) {
        use Tool::*;
        match self {
            Menu => (&[], "Menu"),
            Connections => (&["network-server-symbolic", "network-workgroup-symbolic", "folder-remote-symbolic"], "Sites"),
            NewConnection => (&["list-add-symbolic", "bookmark-new-symbolic", "list-add"], "+"),
            QuickConnect => (&["network-server-symbolic", "network-workgroup-symbolic"], "…"),
            Disconnect => (&["network-offline-symbolic", "process-stop-symbolic", "window-close-symbolic"], "Disconnect"),
            Up => (&["go-up-symbolic", "go-up"], "Up"),
            Refresh => (&["view-refresh-symbolic", "view-refresh"], "Reload"),
            Home => (&["user-home-symbolic", "go-home-symbolic", "user-home"], "Home"),
            ServerHome => (&["folder-remote-symbolic", "network-server-symbolic"], "Srv"),
            NewFolder => (&["folder-new-symbolic", "folder-new"], "+"),
            Upload => (&["document-send-symbolic", "send-to-symbolic", "go-up-symbolic"], "Up"),
            Download => (&["folder-download-symbolic", "document-save-symbolic", "go-down-symbolic"], "Down"),
            EditRemote => (&["document-edit-symbolic", "accessories-text-editor-symbolic", "text-editor-symbolic"], "Edit"),
            Properties => (&["document-properties-symbolic", "dialog-information-symbolic", "document-properties"], "i"),
            ShowHidden => (&["view-reveal-symbolic", "view-visible-symbolic", "eye-open-symbolic"], "Hid"),
            Transfers => (&["network-transmit-receive-symbolic", "view-list-symbolic"], "Q"),
            Preferences => (&["preferences-system-symbolic", "emblem-system-symbolic", "preferences-system"], "Prefs"),
            Separator => (&[], "|"),
        }
    }

    /// Rivet's own glyph for the button, when the icon theme has no icon for it.
    pub fn shared_icon(self) -> Option<rivet_look::glyphs::Glyph> {
        use Tool::*;
        use rivet_look::glyphs::Glyph;
        Some(match self {
            Menu => Glyph::Menu,
            NewConnection | NewFolder => Glyph::Add,
            Disconnect => Glyph::Close,
            Up | Upload => Glyph::Up,
            Download => Glyph::Down,
            Refresh => Glyph::Refresh,
            Properties => Glyph::Info,
            Preferences => Glyph::Settings,
            _ => return None,
        })
    }

    pub fn from_id(s: &str) -> Option<Tool> {
        // "info" was the old name of Properties.
        let s = if s == "info" { "properties" } else { s };
        Tool::ALL.into_iter().find(|t| t.id() == s)
    }
}

impl rivet_look::toolbar::Item for Tool {
    fn label(self) -> &'static str {
        Tool::label(self)
    }
    fn anchor(self) -> bool {
        self == Tool::QuickConnect
    }
    fn fixed(self) -> bool {
        Tool::fixed(self)
    }
    fn repeats(self) -> bool {
        self == Tool::Separator
    }
}

/// "menu,new-connection,quick-connect" → the tools; unknown names are skipped, and the fixed
/// ones are put back if a hand-edited file lost them.
pub fn parse_toolbar(v: &str) -> Vec<Tool> {
    let mut t: Vec<Tool> = v.split(',').filter_map(|s| Tool::from_id(s.trim())).collect();
    if !t.contains(&Tool::QuickConnect) {
        t.push(Tool::QuickConnect);
    }
    if !t.contains(&Tool::Menu) {
        t.insert(0, Tool::Menu);
    }
    t
}

/// What to do when a file being sent is already there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, rivet_app::Keyed)]
pub enum OnExists {
    #[default]
    Ask,
    Replace,
    Skip,
}

#[derive(Clone, Debug, PartialEq, rivet_app::Settings)]
#[settings(program = "rivet-ftp", words)]
pub struct Settings {
    /// The style, light or dark, the accent, the desktop's colors and the text size.
    #[look]
    pub look: Appearance,
    #[menubar]
    pub show_menubar: bool,
    #[key("show_sidebar", default = true)]
    pub show_sidebar: bool,
    #[key("show_queue", default = true)]
    pub show_queue: bool,
    #[key("show_hidden")]
    pub show_hidden: bool,
    #[key("on_exists")]
    pub on_exists: OnExists,
    /// Double-clicking a file sends it to the other side.
    #[key("double_click_sends", default = true)]
    pub double_click_sends: bool,
    #[key("confirm_delete", default = true)]
    pub confirm_delete: bool,
    #[key("clear_finished")]
    pub clear_finished: bool,
    /// Transfer speed limit in Kbit/s; 0 is off.
    #[key("speed_limit_kbit")]
    pub speed_limit_kbit: u32,
    /// Start the local pane where it was last time (else the home folder).
    #[key("remember_local", default = true)]
    pub remember_local: bool,
    #[key("last_local")]
    pub last_local: String,
    /// Desktop app id of the editor for server files; empty: the default app for each type.
    #[key("editor")]
    pub editor: String,
    #[key("toolbar", default = Tool::default_layout(), with = toolbar)]
    pub toolbar: Vec<Tool>,
    /// Sidebar categories shown folded up.
    #[key("collapsed", with = rivet_app::settings::units)]
    pub collapsed: Vec<String>,
    /// Each action's keys, with the person's changes (`keys.ID=` lines).
    #[keys(crate::keys::ALL)]
    pub keys: rivet_look::keys::Keymap,
    /// What AI assistants may use, on the AI Tools page (docs/app-tools.md).
    #[ai]
    pub ai: rivet_tools::Switches,
    /// The file as it was read, so keys this version doesn't know are written back unchanged.
    #[file]
    file: rivet_app::settings::File,
}

/// The toolbar's tools by id, with commas between ([parse_toolbar]).
mod toolbar {
    use rivet_app::settings::File;

    use super::Tool;

    pub fn read(file: &File, key: &str) -> Option<Vec<Tool>> {
        file.get(key).map(super::parse_toolbar)
    }

    pub fn write(tools: &[Tool], file: &mut File, key: &str) {
        file.set(key, tools.iter().map(|t| t.id()).collect::<Vec<_>>().join(","));
    }
}

/// Settings are never written from now on (screenshot runs and checks).
pub fn hold() {
    rivet_xdg::settings::hold();
}

/// Whether settings, passwords and keys are left alone (screenshot runs and checks).
pub fn held() -> bool {
    rivet_xdg::settings::held()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toolbar_round_trip() {
        let t = Tool::default_layout();
        let text: Vec<&str> = t.iter().map(|x| x.id()).collect();
        assert_eq!(parse_toolbar(&text.join(",")), t);
        // Fixed tools come back; unknown names are skipped.
        assert_eq!(parse_toolbar("upload,nonsense"), vec![Tool::Menu, Tool::Upload, Tool::QuickConnect]);
    }

    #[test]
    fn old_files_read_as_they_are_and_keep_unknown_keys() {
        let f = rivet_xdg::settings::Settings::parse("theme=dark\naccent=#3584e4\nshow_menubar=false\non_exists=skip\ntoolbar=menu,upload\ncollapsed=A\u{1f}B\nfuture_key=1\n");
        let mut s = Settings::from_file(f);
        assert_eq!(s.look.mode, rivet_look::theme::Mode::Dark);
        assert_eq!(s.look.accent, [0x35, 0x84, 0xe4]);
        assert!(!s.show_menubar);
        assert_eq!(s.on_exists, OnExists::Skip);
        assert_eq!(s.collapsed, vec!["A".to_string(), "B".to_string()]);
        assert_eq!(s.toolbar, vec![Tool::Menu, Tool::Upload, Tool::QuickConnect]);
        s.show_hidden = true;
        let look = s.look;
        look.store(&mut s.file);
        assert_eq!(s.file.get("future_key"), Some("1"));
        assert!(Settings::default().show_menubar);
    }
}
