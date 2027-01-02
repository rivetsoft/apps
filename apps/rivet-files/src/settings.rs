//! Preferences saved as simple key=value lines in ~/.config/rivet-files/settings.

use crate::places;
use rivet_i18n::t;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ViewMode {
    Icons,
    List,
    Compact,
    /// Miller columns: the parent folders side by side, each column one level deeper.
    Columns,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SortKey {
    Name,
    Size,
    Type,
    Modified,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ThemeChoice {
    System,
    Light,
    Dark,
}

/// The Peek preview's default height limit.
pub const PEEK_PREVIEW_H: f32 = 280.0;

#[derive(Clone, Debug)]
pub struct Settings {
    pub view: ViewMode,
    pub sort: SortKey,
    pub sort_desc: bool,
    pub folders_first: bool,
    pub show_hidden: bool,
    pub zoom: f32, // icon size in points for the icon view
    pub list_zoom: f32,
    pub decorations: bool,
    /// The icons for files, folders and places: Rivet's own (the default), the desktop's theme or
    /// an installed theme.
    pub icon_theme: rivet_look::icons::IconSet,
    /// UI font family; empty = the desktop's font.
    pub ui_font: String,
    /// The archive format Compress… last used ("zip", "tar.gz"…).
    pub compress_format: String,
    /// UI text size; 0 = follow the desktop's font size.
    pub ui_font_size: f32,
    /// Which palette colour the built-in icons use.
    pub icon_color: IconColor,
    pub theme: ThemeChoice,
    pub show_sidebar: bool,
    /// Sidebar icon size in points; 0 = no icons.
    pub sidebar_icon: f32,
    pub sidebar_tree: bool,
    pub show_statusbar: bool,
    pub show_menubar: bool,
    pub show_thumbnails: bool,
    pub single_click: bool,
    pub confirm_trash: bool,
    pub accent: [u8; 3],
    /// Use the desktop's generated colours (matugen, Noctalia, GTK theme) when available.
    pub follow_desktop_colors: bool,
    /// Modern or Retro of its own (None follows the desktop's).
    pub style: Option<rivet_look::style::Style>,
    /// Accent currently supplied by the desktop palette (not saved).
    pub live_accent: Option<[u8; 3]>,
    pub window_w: f32,
    pub window_h: f32,
    pub sidebar_width: f32,
    /// Put the sidebar on the right of the window instead of the left.
    pub sidebar_right: bool,
    /// Put the toolbar at the bottom of the window.
    pub toolbar_bottom: bool,
    /// Offer Convert / Resize in the right-click menu (needs ffmpeg).
    pub media_tools: bool,
    /// The Bulk Rename module (F2 / right-click with several items selected).
    pub bulk_rename: bool,
    /// Custom right-click actions (`.action` files, see actions.rs).
    pub custom_actions: bool,
    /// Filters (saved in their own file, see filters.rs).
    pub filters: crate::filters::FilterSet,
    /// Put the status bar at the top of the window (under the toolbar when both are there).
    pub statusbar_top: bool,
    /// The Peek panel: details and a large preview of the selected item.
    pub show_peek: bool,
    /// Put the Peek panel on the left (default: right).
    pub peek_left: bool,
    pub peek_width: f32,
    /// Tallest the Peek preview may be (drag the grip under it).
    pub peek_preview_h: f32,
    pub toolbar: Vec<ToolItem>,
    /// Zen mode: the files fill the window; the bars slide in from the edges on hover.
    pub zen: bool,
    /// Terminal mode: monospace text, Nerd Font glyphs for icons, square boxes.
    pub terminal: bool,
    /// The monospace font, for terminal mode and text previews ("" = the system's).
    pub mono_font: String,
    /// Vim-style keys in the file list (j / k, h / l, gg / G, yy / dd / p, / and :).
    pub vim_keys: bool,
    /// What AI assistants may use, on the AI Tools page (docs/app-tools.md).
    pub ai: rivet_tools::Switches,
    /// The keys of every action, with the person's own from the Keyboard page.
    pub keys: rivet_look::keys::Keymap,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            view: ViewMode::Icons,
            sort: SortKey::Name,
            sort_desc: false,
            folders_first: true,
            show_hidden: false,
            zoom: 64.0,
            list_zoom: 22.0,
            decorations: true,
            icon_theme: rivet_look::icons::IconSet::default(),
            ui_font: String::new(),
            compress_format: "zip".into(),
            ui_font_size: 0.0,
            icon_color: IconColor::Primary,
            theme: ThemeChoice::System,
            show_sidebar: true,
            sidebar_icon: 16.0,
            sidebar_tree: false,
            show_statusbar: true,
            show_menubar: true,
            show_thumbnails: true,
            single_click: false,
            confirm_trash: false,
            accent: [0x35, 0x84, 0xe4],
            follow_desktop_colors: true,
            style: None,
            live_accent: None,
            window_w: 1000.0,
            window_h: 640.0,
            sidebar_width: rivet_look::sidebar::NAV_WIDTH,
            sidebar_right: false,
            toolbar_bottom: false,
            media_tools: true,
            bulk_rename: true,
            custom_actions: true,
            filters: Default::default(),
            statusbar_top: false,
            show_peek: false,
            peek_left: false,
            peek_width: 300.0,
            peek_preview_h: PEEK_PREVIEW_H,
            toolbar: ToolItem::default_layout(),
            zen: false,
            terminal: false,
            mono_font: String::new(),
            vim_keys: false,
            ai: rivet_tools::Switches::default(),
            keys: rivet_look::keys::Keymap::new(crate::keys::ALL),
        }
    }
}

fn path() -> std::path::PathBuf {
    places::config_home().join("rivet-files/settings")
}

impl Settings {
    pub fn load() -> Self {
        let mut s = Settings { filters: crate::filters::FilterSet::load(), ..Default::default() };
        let file = rivet_xdg::settings::Settings::read(&path());
        for (k, _) in Settings::default().pairs() {
            let Some(v) = file.get(k) else { continue };
            let b = v == "true";
            let f = v.parse::<f32>().ok();
            match k {
                "view" => {
                    s.view = match v {
                        "list" => ViewMode::List,
                        "compact" => ViewMode::Compact,
                        "columns" => ViewMode::Columns,
                        _ => ViewMode::Icons,
                    }
                }
                "sort" => {
                    s.sort = match v {
                        "size" => SortKey::Size,
                        "type" => SortKey::Type,
                        "modified" => SortKey::Modified,
                        _ => SortKey::Name,
                    }
                }
                "sort_desc" => s.sort_desc = b,
                "folders_first" => s.folders_first = b,
                "show_hidden" => s.show_hidden = b,
                "zoom" => s.zoom = f.unwrap_or(s.zoom).clamp(24.0, 256.0),
                "list_zoom" => s.list_zoom = f.unwrap_or(s.list_zoom).clamp(16.0, 64.0),
                "decorations" => s.decorations = b,
                "icon_theme" => s.icon_theme = rivet_look::icons::IconSet::from_setting(v),
                "ui_font" => s.ui_font = v.to_string(),
                "compress_format" => s.compress_format = v.to_string(),
                "ui_font_size" => s.ui_font_size = f.unwrap_or(0.0).clamp(0.0, 28.0),
                "icon_color" => s.icon_color = IconColor::from_id(v),
                "theme" => {
                    s.theme = match v {
                        "light" => ThemeChoice::Light,
                        "dark" => ThemeChoice::Dark,
                        _ => ThemeChoice::System,
                    }
                }
                "show_sidebar" => s.show_sidebar = b,
                "sidebar_icon" => {
                    s.sidebar_icon = match f.unwrap_or(16.0) {
                        x if x <= 0.0 => 0.0,
                        x if x < 18.0 => 16.0,
                        x if x < 22.0 => 20.0,
                        _ => 24.0,
                    }
                }
                "sidebar_tree" => s.sidebar_tree = b,
                "show_statusbar" => s.show_statusbar = b,
                "show_menubar" => s.show_menubar = rivet_menu::bar::shown(Some(v), "rivet-files"),
                "show_thumbnails" => s.show_thumbnails = b,
                "single_click" => s.single_click = b,
                "confirm_trash" => s.confirm_trash = b,
                "follow_desktop_colors" => s.follow_desktop_colors = b,
                "style" => s.style = rivet_look::style::parse_override(v),
                "accent" => {
                    let h = v.trim_start_matches('#');
                    if h.len() == 6
                        && let Ok(n) = u32::from_str_radix(h, 16)
                    {
                        s.accent = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
                    }
                }
                "window_w" => s.window_w = f.unwrap_or(s.window_w).max(400.0),
                "window_h" => s.window_h = f.unwrap_or(s.window_h).max(300.0),
                "toolbar" => s.toolbar = parse_toolbar(v),
                "sidebar_right" => s.sidebar_right = b,
                "toolbar_bottom" => s.toolbar_bottom = b,
                "media_tools" => s.media_tools = b,
                "bulk_rename" => s.bulk_rename = b,
                "custom_actions" => s.custom_actions = b,
                "statusbar_top" => s.statusbar_top = b,
                "show_peek" => s.show_peek = b,
                "peek_left" => s.peek_left = b,
                "zen" => s.zen = b,
                "terminal" => s.terminal = b,
                "vim_keys" => s.vim_keys = b,
                "mono_font" => s.mono_font = v.to_string(),
                "peek_preview_h" => s.peek_preview_h = f.unwrap_or(PEEK_PREVIEW_H).clamp(100.0, 1200.0),
                "peek_width" => s.peek_width = f.unwrap_or(s.peek_width).clamp(200.0, 700.0),
                "sidebar_width" => s.sidebar_width = f.unwrap_or(s.sidebar_width).clamp(120.0, 500.0),
                _ => {}
            }
        }
        // Before Rivet's set was the default, choosing it was `builtin_icons=true` beside the theme.
        if file.get("builtin_icons") == Some("true") {
            s.icon_theme = rivet_look::icons::IconSet::Rivet;
        }
        s.ai = rivet_tools::Switches::from_file(&file);
        s.keys = rivet_look::keys::Keymap::load(crate::keys::ALL, &file);
        s
    }

    /// Write the settings this window changed since `base` (what it loaded or last saved) into
    /// the file, keeping everything else as it is on disk. Each window is its own process with
    /// its own copy, so writing the whole copy would undo what another window changed since.
    pub fn save(&self, base: &Settings) {
        let changed = self.changed_since(base);
        if changed.is_empty() && self.ai == base.ai && self.keys == base.keys {
            return;
        }
        let p = path();
        let mut disk = rivet_xdg::settings::Settings::read(&p);
        for (k, v) in &changed {
            disk.set(k, v);
        }
        if changed.iter().any(|(k, _)| *k == "icon_theme") {
            disk.remove("builtin_icons");
        }
        if self.ai != base.ai {
            self.ai.store(&mut disk);
        }
        if self.keys != base.keys {
            self.keys.store(&mut disk);
        }
        if let Err(e) = disk.write(&p) {
            eprintln!("rivet-files: couldn't save the settings: {e}");
        }
    }

    /// The keys whose values differ from `base`'s, with their new values.
    fn changed_since(&self, base: &Settings) -> Vec<(&'static str, String)> {
        let before = base.pairs();
        self.pairs().into_iter().filter(|(k, v)| before.iter().find(|(b, _)| b == k).is_none_or(|(_, bv)| bv != v)).collect()
    }

    /// Every saved setting, as the file's keys and values.
    fn pairs(&self) -> Vec<(&'static str, String)> {
        let view = match self.view {
            ViewMode::Icons => "icons",
            ViewMode::List => "list",
            ViewMode::Compact => "compact",
            ViewMode::Columns => "columns",
        };
        let sort = match self.sort {
            SortKey::Name => "name",
            SortKey::Size => "size",
            SortKey::Type => "type",
            SortKey::Modified => "modified",
        };
        let theme = match self.theme {
            ThemeChoice::System => "system",
            ThemeChoice::Light => "light",
            ThemeChoice::Dark => "dark",
        };
        vec![
            ("view", view.to_string()),
            ("sort", sort.to_string()),
            ("sort_desc", self.sort_desc.to_string()),
            ("folders_first", self.folders_first.to_string()),
            ("show_hidden", self.show_hidden.to_string()),
            ("zoom", self.zoom.to_string()),
            ("list_zoom", self.list_zoom.to_string()),
            ("decorations", self.decorations.to_string()),
            ("icon_theme", self.icon_theme.setting().to_string()),
            ("ui_font", self.ui_font.to_string()),
            ("ui_font_size", self.ui_font_size.to_string()),
            ("icon_color", self.icon_color.id().to_string()),
            ("theme", theme.to_string()),
            ("show_sidebar", self.show_sidebar.to_string()),
            ("sidebar_icon", self.sidebar_icon.to_string()),
            ("sidebar_tree", self.sidebar_tree.to_string()),
            ("show_statusbar", self.show_statusbar.to_string()),
            ("show_menubar", self.show_menubar.to_string()),
            ("show_thumbnails", self.show_thumbnails.to_string()),
            ("single_click", self.single_click.to_string()),
            ("confirm_trash", self.confirm_trash.to_string()),
            ("follow_desktop_colors", self.follow_desktop_colors.to_string()),
            ("style", rivet_look::style::override_name(self.style).to_string()),
            ("accent", format!("#{:02x}{:02x}{:02x}", self.accent[0], self.accent[1], self.accent[2])),
            ("window_w", self.window_w.to_string()),
            ("window_h", self.window_h.to_string()),
            ("sidebar_width", self.sidebar_width.to_string()),
            ("toolbar", toolbar_string(&self.toolbar).to_string()),
            ("compress_format", self.compress_format.to_string()),
            ("sidebar_right", self.sidebar_right.to_string()),
            ("show_peek", self.show_peek.to_string()),
            ("peek_left", self.peek_left.to_string()),
            ("peek_width", self.peek_width.to_string()),
            ("peek_preview_h", self.peek_preview_h.to_string()),
            ("toolbar_bottom", self.toolbar_bottom.to_string()),
            ("statusbar_top", self.statusbar_top.to_string()),
            ("media_tools", self.media_tools.to_string()),
            ("bulk_rename", self.bulk_rename.to_string()),
            ("zen", self.zen.to_string()),
            ("terminal", self.terminal.to_string()),
            ("mono_font", self.mono_font.to_string()),
            ("vim_keys", self.vim_keys.to_string()),
            ("custom_actions", self.custom_actions.to_string()),
        ]
    }
}

/// Something that can be placed on the toolbar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolItem {
    Back,
    Forward,
    Up,
    Reload,
    Home,
    Computer,
    EditLocation,
    PathBar,
    Search,
    ViewIcons,
    ViewList,
    ViewCompact,
    ViewColumns,
    NewFolder,
    NewTab,
    Terminal,
    ShowHidden,
    Trash,
    Properties,
    Bookmark,
    Sidebar,
    Peek,
    Filters,
    Separator,
    /// Takes up the free width, shared with the location bar and any other flexible space.
    FlexSpace,
    /// The hamburger menu, shown only while the menu bar is hidden.
    Menu,
}

impl ToolItem {
    pub const ALL: [ToolItem; 26] = [
        ToolItem::Back,
        ToolItem::Forward,
        ToolItem::Up,
        ToolItem::Reload,
        ToolItem::Home,
        ToolItem::Computer,
        ToolItem::EditLocation,
        ToolItem::PathBar,
        ToolItem::Search,
        ToolItem::ViewIcons,
        ToolItem::ViewList,
        ToolItem::ViewCompact,
        ToolItem::ViewColumns,
        ToolItem::NewFolder,
        ToolItem::NewTab,
        ToolItem::Terminal,
        ToolItem::ShowHidden,
        ToolItem::Trash,
        ToolItem::Properties,
        ToolItem::Bookmark,
        ToolItem::Sidebar,
        ToolItem::Peek,
        ToolItem::Filters,
        ToolItem::Separator,
        ToolItem::FlexSpace,
        ToolItem::Menu,
    ];

    /// The default layout (classic file-manager toolbar).
    pub fn default_layout() -> Vec<ToolItem> {
        use ToolItem::*;
        vec![Back, Forward, Up, Separator, Reload, Home, Computer, Separator, EditLocation, PathBar, Search, Separator, ViewIcons, ViewList, ViewCompact, ViewColumns, Menu]
    }

    pub fn id(self) -> &'static str {
        use ToolItem::*;
        match self {
            Back => "back",
            Forward => "forward",
            Up => "up",
            Reload => "reload",
            Home => "home",
            Computer => "computer",
            EditLocation => "edit-location",
            PathBar => "path",
            Search => "search",
            ViewIcons => "view-icons",
            ViewList => "view-list",
            ViewCompact => "view-compact",
            ViewColumns => "view-columns",
            NewFolder => "new-folder",
            NewTab => "new-tab",
            Terminal => "terminal",
            ShowHidden => "show-hidden",
            Trash => "trash",
            Properties => "properties",
            Bookmark => "bookmark",
            Sidebar => "sidebar",
            Peek => "peek",
            Filters => "filters",
            Separator => "separator",
            FlexSpace => "flex",
            Menu => "menu",
        }
    }

    pub fn label(self) -> &'static str {
        use ToolItem::*;
        match self {
            Back => t!("tool-item-back"),
            Forward => t!("tool-item-forward"),
            Up => t!("tool-item-up"),
            Reload => t!("tool-item-reload"),
            Home => t!("tool-item-home"),
            Computer => t!("tool-item-computer"),
            EditLocation => t!("tool-item-editlocation"),
            PathBar => t!("tool-item-pathbar"),
            Search => t!("tool-item-search"),
            ViewIcons => t!("tool-item-viewicons"),
            ViewList => t!("tool-item-viewlist"),
            ViewCompact => t!("tool-item-viewcompact"),
            ViewColumns => t!("tool-item-viewcolumns"),
            NewFolder => t!("tool-item-newfolder"),
            NewTab => t!("tool-item-newtab"),
            Terminal => t!("tool-item-terminal"),
            ShowHidden => t!("tool-item-showhidden"),
            Trash => t!("tool-item-trash"),
            Properties => t!("tool-item-properties"),
            Bookmark => t!("tool-item-bookmark"),
            Sidebar => t!("tool-item-sidebar"),
            Peek => t!("tool-item-peek"),
            Filters => t!("tool-item-filters"),
            Separator => t!("tool-item-separator"),
            FlexSpace => t!("tool-item-flexspace"),
            Menu => t!("tool-item-menu"),
        }
    }

    /// Icon names to try, plus a text fallback.
    pub fn icons(self) -> (&'static [&'static str], &'static str) {
        use ToolItem::*;
        match self {
            Back => (&["go-previous-symbolic", "go-previous"], "◀"),
            Forward => (&["go-next-symbolic", "go-next"], "▶"),
            Up => (&["go-up-symbolic", "go-up"], "▲"),
            Reload => (&["view-refresh-symbolic", "view-refresh"], "⟳"),
            Home => (&["user-home-symbolic", "go-home-symbolic", "user-home"], "⌂"),
            Computer => (&["computer-symbolic", "drive-harddisk-symbolic", "computer"], "/"),
            EditLocation => (&["document-edit-symbolic", "edit-symbolic", "text-editor-symbolic"], "✎"),
            PathBar => (&["folder-symbolic", "folder"], "…"),
            Search => (&["edit-find-symbolic", "system-search-symbolic", "edit-find"], "🔍"),
            ViewIcons => (&["view-grid-symbolic", "view-app-grid-symbolic"], "▦"),
            ViewList => (&["view-list-symbolic", "view-list"], "☰"),
            ViewCompact => (&["view-compact-symbolic", "view-more-horizontal-symbolic"], "▥"),
            ViewColumns => (&["rivet-columns-symbolic", "view-column-symbolic"], "▤"),
            NewFolder => (&["folder-new-symbolic", "folder-new"], "+"),
            NewTab => (&["tab-new-symbolic", "tab-new", "list-add-symbolic"], "+"),
            Terminal => (&["utilities-terminal-symbolic", "terminal-symbolic", "utilities-terminal"], ">_"),
            ShowHidden => (&["view-reveal-symbolic", "view-visible-symbolic", "eye-open-symbolic"], "👁"),
            Trash => (&["user-trash-symbolic", "user-trash"], "🗑"),
            Properties => (&["document-properties-symbolic", "dialog-information-symbolic", "document-properties"], "i"),
            Bookmark => (&["bookmark-new-symbolic", "starred-symbolic", "bookmark-new"], "★"),
            Sidebar => (&["sidebar-show-symbolic", "view-sidebar-symbolic", "view-dual-symbolic"], "◧"),
            Peek => (&["view-reveal-symbolic", "view-visible-symbolic", "document-properties-symbolic"], "i"),
            // Drawn as a funnel by the toolbar (the same in every icon theme).
            Filters => (&[], " "),
            Separator => (&[], "|"),
            FlexSpace => (&[], "↔"),
            Menu => (&[], "≡"),
        }
    }

    pub fn from_id(s: &str) -> Option<ToolItem> {
        ToolItem::ALL.into_iter().find(|t| t.id() == s)
    }

    /// Approximate width on the toolbar, used to size the location bar.
    pub fn width(self) -> f32 {
        match self {
            ToolItem::Separator => 12.0,
            ToolItem::PathBar | ToolItem::FlexSpace => 0.0,
            _ => 39.0,
        }
    }
}

impl rivet_look::toolbar::Item for ToolItem {
    fn label(self) -> &'static str {
        ToolItem::label(self)
    }

    fn anchor(self) -> bool {
        self == ToolItem::PathBar
    }

    /// The location bar and the menu button can be moved but not removed.
    fn fixed(self) -> bool {
        matches!(self, ToolItem::PathBar | ToolItem::Menu)
    }

    fn repeats(self) -> bool {
        matches!(self, ToolItem::Separator | ToolItem::FlexSpace)
    }
}

pub fn parse_toolbar(v: &str) -> Vec<ToolItem> {
    let mut out: Vec<ToolItem> = Vec::new();
    for t in v.split(',').filter_map(|x| ToolItem::from_id(x.trim())) {
        if matches!(t, ToolItem::Separator | ToolItem::FlexSpace) || !out.contains(&t) {
            out.push(t);
        }
    }
    if !out.contains(&ToolItem::PathBar) {
        out.push(ToolItem::PathBar);
    }
    // Older layouts had the menu button fixed at the far right.
    if !out.contains(&ToolItem::Menu) {
        out.push(ToolItem::Menu);
    }
    out
}

pub fn toolbar_string(v: &[ToolItem]) -> String {
    v.iter().map(|t| t.id()).collect::<Vec<_>>().join(",")
}

/// The palette colour Rivet's own icons are painted with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum IconColor {
    Primary,
    Secondary,
    Tertiary,
}

impl IconColor {
    pub const ALL: [IconColor; 3] = [IconColor::Primary, IconColor::Secondary, IconColor::Tertiary];
    pub fn id(self) -> &'static str {
        match self {
            IconColor::Primary => "primary",
            IconColor::Secondary => "secondary",
            IconColor::Tertiary => "tertiary",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            IconColor::Primary => t!("icon-color-primary"),
            IconColor::Secondary => t!("icon-color-secondary"),
            IconColor::Tertiary => t!("icon-color-tertiary"),
        }
    }
    pub fn from_id(v: &str) -> Self {
        match v {
            "secondary" => IconColor::Secondary,
            "tertiary" => IconColor::Tertiary,
            _ => IconColor::Primary,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_save_keeps_other_windows_changes() {
        // Two windows load the same file; the first changes the toolbar and saves.
        let base = Settings::default();
        let mut first = base.clone();
        first.toolbar = parse_toolbar("back,forward");
        let changed_by_first = first.changed_since(&base);
        assert_eq!(changed_by_first.len(), 1);
        let mut disk = rivet_xdg::settings::Settings::parse("future_key=1\n");
        for (k, v) in &changed_by_first {
            disk.set(k, v);
        }
        // The second, still holding the old toolbar, changes only the zoom.
        let mut second = base.clone();
        second.zoom = 96.0;
        for (k, v) in &second.changed_since(&base) {
            disk.set(k, v);
        }
        assert_eq!(disk.get("toolbar"), Some(toolbar_string(&first.toolbar).as_str()));
        assert_eq!(disk.get("zoom"), Some("96"));
        assert_eq!(disk.get("future_key"), Some("1"));
    }
}
