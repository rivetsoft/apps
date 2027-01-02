//! `rivet-shell settings`: the shell's settings in a window like the other Rivet apps'
//! Preferences (a sidebar of pages, titled cards). Every change is saved at once; the running
//! shell notices the file change and follows.

use rivet_i18n::t;
use rivet_look::a11y::{Access, Role};
use std::path::PathBuf;

use eframe::egui::{self, Color32, Pos2, Rect, Sense, Vec2};
use rivet_look::chooser::{Ask, Chooser, Filter};
use rivet_look::icons::IconTheme;
use rivet_look::live::LiveLook;
use rivet_look::theme::Mode;
use rivet_look::{palette, prefs};
use rivet_xdg::launch::DesktopApp;

use crate::config::{Board, DockHide, Placed, Settings, Side, Transition, WidgetKind};
use crate::ui::find_app;

mod access_page;
mod appearance;
mod browser_colors;
mod burrow_page;
mod colors;
mod connect;
mod controls;
mod cursor_pick;
mod datetime_page;
mod default_apps;
mod desktop_page;
mod displays;
mod dynamic_icons;
mod font_pick;
mod icon_pick;
mod idle_lock;
mod inputs;
mod item_opts;
mod launcher;
mod login_page;
mod look_opts;
mod nav;
mod net_more;
mod night;
mod notes_preview;
mod palette_pick;
mod panel_editor;
mod passwords_page;
mod plugins;
mod presets;
mod printers_page;
mod privacy_page;
mod profiles_page;
mod region_page;
mod remote;
mod search;
mod search_menu;
mod shortcuts;
mod softcore_page;
mod sound;
mod startup_page;
mod themed_apps;
mod title_bars;
mod updates_page;
mod user_page;
mod vpn_page;
mod wallpaper;
mod weather_opts;
mod window_look;

/// The page asked for on the command line.
pub static OPEN_PAGE: std::sync::OnceLock<String> = std::sync::OnceLock::new();

pub const ICON: rivet_look::app_icon::AppIcon = rivet_look::app_icon::AppIcon { program: "rivet-shell", retro: include_str!("../data/rivet-shell.svg"), modern: include_str!("../data/rivet-shell-modern.svg") };

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Page {
    /// The person: their picture, and the place the weather is for.
    User,
    /// Online Accounts: the accounts every Rivet app can use, the same page as Rivet Manager's.
    Accounts,
    /// Rivet Lockbox's saved passwords: only there when it's installed.
    Passwords,
    /// Pairing this computer with a Burrow Bubble server, and how each app's sync is going.
    BurrowBubble,
    /// Import / Export: the setup as a profile, exported, imported, and kept on Burrow Bubble.
    Profiles,
    #[default]
    Wallpaper,
    Appearance,
    /// Other programs that take the theme's colours.
    Applications,
    /// Wi-Fi: only there with NetworkManager.
    Network,
    /// Only there with BlueZ and an adapter.
    Bluetooth,
    /// Only there with NetworkManager, Tailscale or ZeroTier.
    Vpn,
    /// Only there with PipeWire's or PulseAudio's control program.
    Sound,
    /// CUPS' printers and their queues.
    Printers,
    Panel,
    Dock,
    Widgets,
    /// The overview and the HUD.
    Desktop,
    Launcher,
    Notifications,
    /// The clipboard history.
    Clipboard,
    /// The app for each role: web browser, terminal, music and the rest.
    DefaultApps,
    Displays,
    /// Layouts, key repeat, the on-screen keyboard and input methods.
    Keyboard,
    /// Only there where the shell can set the pointer (Softcore).
    Mouse,
    /// Only there with a touchpad, where the shell can set it.
    Touchpad,
    /// A pen tablet's or a touchscreen's: only there with one.
    PenTouch,
    /// High contrast, the text size for every app and less motion.
    Accessibility,
    /// Updates: only there with Rivet Manager.
    Updates,
    /// The login screen: only there with Rivet Greeter.
    LoginScreen,
    /// What opens at sign-in: only there where the session runs it.
    Startup,
    /// The clock and time zone.
    DateTime,
    /// The language and formats: only there where the computer lists its locales.
    Region,
    Idle,
    Plugins,
    /// What AI assistants may do with the shell's tools.
    Tools,
    /// What apps asked through the desktop portal: only there where Rivet Shell answers it.
    Privacy,
    /// Softcore's own settings: only there under Softcore.
    Softcore,
    About,
}

impl Page {
    const ALL: [Page; 38] = [
        Page::User,
        Page::Accounts,
        Page::Passwords,
        Page::BurrowBubble,
        Page::Profiles,
        Page::Wallpaper,
        Page::Appearance,
        Page::Applications,
        Page::Network,
        Page::Bluetooth,
        Page::Vpn,
        Page::Sound,
        Page::Printers,
        Page::Panel,
        Page::Dock,
        Page::Widgets,
        Page::Desktop,
        Page::Launcher,
        Page::Notifications,
        Page::Clipboard,
        Page::DefaultApps,
        Page::Privacy,
        Page::Startup,
        Page::LoginScreen,
        Page::Updates,
        Page::Displays,
        Page::Keyboard,
        Page::Mouse,
        Page::Touchpad,
        Page::PenTouch,
        Page::Accessibility,
        Page::DateTime,
        Page::Region,
        Page::Idle,
        Page::Plugins,
        Page::Tools,
        Page::Softcore,
        Page::About,
    ];
    /// The pages in the sidebar's order, as shown there.
    fn in_order() -> Vec<Page> {
        nav::GROUPS.iter().flat_map(|(_, pages)| pages.iter().copied()).filter(|p| p.shown()).collect()
    }

    /// Whether the page is in the sidebar and in search: all but the ones for a compositor
    /// that isn't running or for programs that aren't installed. Screenshots show every one.
    fn shown(self) -> bool {
        use std::sync::OnceLock;
        static HAS: OnceLock<[bool; 9]> = OnceLock::new();
        let has = |i: usize| {
            HAS.get_or_init(|| {
                let shot = std::env::args().any(|a| a == "--screenshot");
                let there = |cmd: &str| shot || crate::browser::on_path(cmd).is_some();
                [
                    there("nmcli"),
                    there("bluetoothctl") && (shot || std::fs::read_dir("/sys/class/bluetooth").is_ok_and(|mut d| d.next().is_some())),
                    there("pactl"),
                    shot || crate::vpn::any_installed(),
                    shot || crate::region::available(),
                    shot || crate::keyring::installed(),
                    shot || startup_page::available(),
                    shot || crate::login_screen::program().is_some(),
                    shot || crate::updates::manager().is_some(),
                ]
            })[i]
        };
        match self {
            Page::Softcore => softcore_page::available(),
            Page::Mouse | Page::Touchpad | Page::PenTouch => softcore_page::available() && inputs::has_cards(self, inputs::plugged()),
            Page::Privacy => std::env::args().any(|a| a == "--screenshot") || crate::portal::store::answering(),
            Page::Network => has(0),
            Page::Bluetooth => has(1),
            Page::Sound => has(2),
            Page::Vpn => has(3),
            Page::Region => has(4),
            Page::Passwords => has(5),
            Page::Startup => has(6),
            Page::LoginScreen => has(7),
            Page::Updates => has(8),
            _ => true,
        }
    }

    /// Its name's message, or its name when that's never translated.
    fn label_id(self) -> Result<&'static str, &'static str> {
        match self {
            Page::User => Ok("settings-system-user"),
            Page::Accounts => Ok("settings-online-accounts"),
            Page::Passwords => Ok("settings-passwords"),
            Page::BurrowBubble => Err("Burrow Bubble"),
            Page::Profiles => Ok("settings-import-export"),
            Page::Wallpaper => Ok("settings-wallpaper"),
            Page::Appearance => Ok("settings-appearance"),
            Page::Applications => Ok("settings-applications"),
            Page::Network => Ok("settings-network"),
            Page::Bluetooth => Err("Bluetooth"),
            Page::Vpn => Err("VPN"),
            Page::Sound => Ok("settings-sound"),
            Page::Printers => Ok("settings-printers"),
            Page::Panel => Ok("settings-panels"),
            Page::Dock => Ok("settings-dock"),
            Page::Widgets => Ok("settings-widgets"),
            Page::Desktop => Ok("settings-desktop"),
            Page::Launcher => Ok("settings-launcher"),
            Page::Notifications => Ok("settings-notifications"),
            Page::Clipboard => Ok("settings-clipboard"),
            Page::DefaultApps => Ok("settings-default-apps"),
            Page::Privacy => Ok("settings-privacy"),
            Page::Startup => Ok("settings-startup-apps"),
            Page::LoginScreen => Ok("settings-login-screen"),
            Page::Updates => Ok("settings-updates"),
            Page::Displays => Ok("settings-displays"),
            Page::Accessibility => Ok("settings-accessibility"),
            Page::Keyboard => Ok("settings-keyboard"),
            Page::Mouse => Ok("settings-mouse"),
            Page::Touchpad => Ok("settings-touchpad"),
            Page::PenTouch => Ok("settings-pen-touch"),
            Page::DateTime => Ok("settings-date-time"),
            Page::Region => Ok("settings-region-language"),
            Page::Idle => Ok("settings-idle-lock"),
            Page::Plugins => Ok("settings-plugins"),
            Page::Tools => Ok("settings-ai-tools"),
            Page::Softcore => Err("Softcore"),
            Page::About => Ok("settings-about"),
        }
    }

    fn label(self) -> &'static str {
        self.label_id().map_or_else(|name| name, |id| crate::I18N.text(id))
    }

    /// Its name in English, which search matches too.
    pub fn english(self) -> &'static str {
        self.label_id().map_or_else(|name| name, |id| crate::I18N.english(id).unwrap_or(id))
    }
}

pub struct SettingsApp {
    s: Settings,
    /// The Displays page's screens and what's being changed.
    disp: displays::State,
    look: LiveLook,
    /// The settings file's time when last read or written here, and when it was last looked at:
    /// a change from elsewhere (the shell's own, `rivet-shell msg wallpaper random`) is taken in,
    /// not written over.
    s_mtime: Option<std::time::SystemTime>,
    s_checked: f64,
    /// A board the shell is to be asked to open for editing, once this frame's changes are saved.
    board_ask: Option<&'static str>,
    icons: IconTheme,
    /// The icon theme setting `icons` was made for.
    icon_key: String,
    page: Page,
    /// Showing the overview of every page, not one page with the sidebar.
    home: bool,
    /// The keyboard is what's being used (Tab or an arrow since the last click): the focused
    /// control shows a ring, and is scrolled to.
    kb: bool,
    /// The control focused at the last look, to scroll to a new one once.
    kb_focus_was: Option<egui::Id>,
    /// A page in the sidebar to put the keyboard on next frame (moved to by a key).
    focus_page: Option<Page>,
    /// The Network and Bluetooth pages' lists, and the Sound page's devices.
    conn: connect::State,
    sound: sound::State,
    defaults: default_apps::State,
    /// The name of the program screenshots are edited in (None: none is installed), and when
    /// it was last looked for: once every two seconds, so one installed meanwhile shows up.
    editor: (Option<String>, Option<f64>),
    user: user_page::State,
    accounts: rivet_accounts::ui::page::Page,
    burrow: burrow_page::State,
    profiles: profiles_page::State,
    vpn: vpn_page::State,
    net: net_more::State,
    printers: printers_page::State,
    privacy: privacy_page::State,
    passwords: passwords_page::State,
    datetime: datetime_page::State,
    region: region_page::State,
    startup: startup_page::State,
    login: login_page::State,
    updates: updates_page::State,
    inputs: inputs::Inputs,
    apps: Vec<DesktopApp>,
    /// The wallpaper folder's pictures and thumbnails.
    picker: crate::wall_pick::Picker,
    /// The desktop's file picker, and what it was asked for.
    file_picker: Chooser<Want>,
    store: plugins::Store,
    /// The screen pictures are being chosen for (none: every screen without its own).
    wall_screen: String,
    add_filter: String,
    /// What's typed to find an app to hide from the launcher.
    hide_filter: String,
    /// The screens panels can be put on (output names).
    screens: Vec<String>,
    /// The panel being edited on the Panels page, and the look its preview is drawn with.
    panel_sel: usize,
    preview_kit: Option<crate::ui::Kit>,
    note: Option<String>,
    /// Which card made the note, so only that card shows it.
    note_from: &'static str,
    app_icon: Option<egui::TextureHandle>,
    shot: Option<rivet_kit::Shot>,
    /// The Accessibility page's choices, as last written to the look file.
    access: rivet_look::a11y::Desktop,
    /// Checks: a folder of demo pictures (never the person's).
    demo_dir: Option<PathBuf>,
    /// The sidebar's search: what's typed, the result the arrow keys mark, the one last picked.
    search: String,
    search_sel: usize,
    search_chosen: Option<&'static str>,
    /// A panel item whose options to open (a search picked one of them).
    open_item: Option<String>,
    /// Said at the top of the Panels page (a search picked an item no panel has).
    note_panel: Option<String>,
    /// The section last picked in the sidebar, marked there until the page is scrolled.
    section_pin: Option<(Page, String)>,
    /// Screenshots: the title bar choices made in the window, which they never save.
    decor: Option<rivet_look::decor::Choice>,
}

impl SettingsApp {
    pub fn new(_cc: &eframe::CreationContext, shot: Option<PathBuf>) -> SettingsApp {
        let mut s = Settings::load();
        let mut demo_dir = None;
        let mut sub_sel = None;
        if shot.is_some() {
            crate::config::NO_SAVE.store(true, std::sync::atomic::Ordering::Relaxed);
            rivet_media::thumbs::NO_WRITE.store(true, std::sync::atomic::Ordering::Relaxed);
            s = Settings::default();
            // Checks: RIVET_SHELL_VIEW=simple shows the Simple view; without it, Advanced.
            s.settings_simple = std::env::var("RIVET_SHELL_VIEW").as_deref() == Ok("simple");
            // RIVET_SHELL_WEATHER=1: the weather widget on, with a place chosen (none: with no
            // place yet). RIVET_SHELL_WEATHER_FIND: see weather_opts.
            if let Ok(w) = std::env::var("RIVET_SHELL_WEATHER") {
                if !s.widgets.iter().any(|w| w.board == Board::Desktop && w.kind == WidgetKind::Weather) {
                    s.widgets.push(Placed::new(WidgetKind::Weather, Board::Desktop));
                }
                s.weather_units = crate::weather::Units::Metric;
                if w != "none" {
                    (s.weather_place, s.weather_at) = ("Portland, Oregon, United States".into(), Some((45.52, -122.68)));
                }
                weather_opts::preload();
            }
            // RIVET_SHELL_NIGHT=sunset|times: how Night Light is scheduled, with a place chosen.
            if let Ok(how) = std::env::var("RIVET_SHELL_NIGHT") {
                s.night_schedule = crate::night::Schedule::parse(&how);
                (s.weather_place, s.weather_at) = ("Portland, Oregon, United States".into(), Some((45.52, -122.68)));
            }
            let d = std::env::temp_dir().join(format!("rivet-shell-demo-{}", std::process::id()));
            let _ = std::fs::create_dir_all(&d);
            if let Some(p) = crate::wall::demo_folder(&d) {
                s.wallpaper = p.to_string_lossy().into_owned();
            }
            s.wallpaper_dir = d.to_string_lossy().into_owned();
            if std::env::var("RIVET_SHELL_PANELS").as_deref() == Ok("2") {
                s.panels.push(crate::panels::PanelCfg { screen: "HDMI-A-1".into(), ..crate::panels::PanelCfg::new_bottom() });
            }
            // RIVET_SHELL_SPACER=40: a spacer that size after the first panel's first item.
            if let (Some(n), Some(p)) = (std::env::var("RIVET_SHELL_SPACER").ok().and_then(|n| n.parse::<u32>().ok()), s.panels.first_mut()) {
                p.zones[0].insert(1.min(p.zones[0].len()), format!("spacer:{n}"));
            }
            // RIVET_SHELL_SPACE=20:0: the first panel's offset from its edge, and its room before windows.
            if let (Some((o, g)), Some(p)) = (std::env::var("RIVET_SHELL_SPACE").ok().and_then(|v| v.split_once(':').map(|(o, g)| (o.parse().ok(), g.parse().ok()))), s.panels.first_mut()) {
                (p.offset, p.gap) = (o, g);
            }
            // RIVET_SHELL_FONTS=base:panel:launcher sets the three fonts (a part left empty follows).
            if let Ok(f) = std::env::var("RIVET_SHELL_FONTS") {
                let mut it = f.split(':').map(str::to_string);
                (s.font, s.launcher_font) = (it.next().unwrap_or_default(), {
                    let p = it.next().unwrap_or_default();
                    if let Some(first) = s.panels.first_mut() {
                        first.font = p;
                    }
                    it.next().unwrap_or_default()
                });
            }
            // RIVET_SHELL_SIZE=48:10: the first panel's thickness, and the room between its items.
            if let (Some((a, b)), Some(p)) = (std::env::var("RIVET_SHELL_SIZE").ok().and_then(|v| v.split_once(':').map(|(a, b)| (a.parse().ok(), b.parse().ok()))), s.panels.first_mut()) {
                (p.size, p.spacing) = (a, b);
            }
            // RIVET_SHELL_ROLES=3584e4:e5a50a: a style and accent of the shell's own, with this
            // secondary and tertiary (a part left empty is made from the accent).
            if let Ok(r) = std::env::var("RIVET_SHELL_ROLES") {
                let (a, b) = r.split_once(':').unwrap_or((&r, ""));
                let hex = |h: &str| u32::from_str_radix(h, 16).ok().filter(|_| h.len() == 6).map(|n| [(n >> 16) as u8, (n >> 8) as u8, n as u8]);
                (s.follow_desktop_colors, s.secondary, s.tertiary) = (false, hex(a), hex(b));
                s.palette.clear();
            }
            // RIVET_SHELL_COLORS=2: how much the secondary and tertiary colours are used.
            if let Some(n) = std::env::var("RIVET_SHELL_COLORS").ok().and_then(|n| n.parse().ok()) {
                s.color_use = n;
            }
            // RIVET_SHELL_EDGE=left, RIVET_SHELL_LEN=60, RIVET_SHELL_HIDE=auto shape the first panel.
            if let (Ok(e), Some(p)) = (std::env::var("RIVET_SHELL_EDGE"), s.panels.first_mut()) {
                p.edge = crate::config::Edge::from(&e);
            }
            if let (Ok(l), Some(p)) = (std::env::var("RIVET_SHELL_LEN"), s.panels.first_mut()) {
                p.length = crate::panels::parse_length(&l);
            }
            if let (Ok(h), Some(p)) = (std::env::var("RIVET_SHELL_HIDE"), s.panels.first_mut()) {
                p.hide = DockHide::from(&h);
            }
            // RIVET_SHELL_ROW=3|over|fit: three panels sharing the top row (see panels::demo_row).
            if let Ok(r) = std::env::var("RIVET_SHELL_ROW") {
                crate::panels::demo_row(&mut s.panels, r == "over", r == "fit");
            }
            // RIVET_SHELL_PANEL_LINES="edge=top;…|edge=top;…": the panels, as the settings file's panel lines.
            if let Ok(l) = std::env::var("RIVET_SHELL_PANEL_LINES") {
                s.panels = l.split('|').map(crate::panels::PanelCfg::parse).collect();
            }
            // RIVET_SHELL_PANEL_LOOK=opacity=0: every panel's own look.
            if let Ok(l) = std::env::var("RIVET_SHELL_PANEL_LOOK") {
                for p in s.panels.iter_mut().filter(|p| p.sub.is_none()) {
                    p.look = crate::style::Style::parse(&l, '=', ';');
                }
            }
            // RIVET_SHELL_SUB=open|stay: a sub panel under the first panel, chosen on the Panels page.
            if let Ok(how) = std::env::var("RIVET_SHELL_SUB")
                && let Some(i) = crate::panels::add_sub(&mut s.panels, 0)
            {
                let list = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
                s.panels[i].zones = [list(&["dock"]), Vec::new(), list(&["system", "ai"])];
                if let Some(sub) = s.panels[i].sub.as_mut() {
                    (sub.stay, sub.open) = (how == "stay", how == "stay");
                }
                crate::panels::rename_sub(&mut s.panels, i, t!("settings-shortcuts"));
                s.tidy_panels();
                sub_sel = Some(i);
            }
            demo_dir = Some(d);
            // RIVET_SHELL_TEXT=15 sets the text size.
            if let Some(pt) = std::env::var("RIVET_SHELL_TEXT").ok().and_then(|t| t.parse().ok()) {
                s.text_size = pt;
            }
            // RIVET_SHELL_ITEM_OPTS=ID opens an item's options; it's put on the panel first.
            if let Ok(id) = std::env::var("RIVET_SHELL_ITEM_OPTS")
                && let Some(p) = s.panels.first_mut()
                && !p.has(&id)
            {
                p.zones[2].insert(0, id);
            }
            // Checks: a chosen palette (its file isn't written in checks; `rivet-shell palette` does that).
            // Checks: an icon theme, by name.
            if let Ok(i) = std::env::var("RIVET_SHELL_ICONS") {
                s.icon_theme = i;
            }
            // Checks: the shell's own surface colour, dark and light alike (rrggbb).
            if let Some(n) = std::env::var("RIVET_SHELL_SURFACE").ok().and_then(|h| u32::from_str_radix(&h, 16).ok()) {
                let c = Some([(n >> 16) as u8, (n >> 8) as u8, n as u8]);
                (s.surface_dark, s.surface_light) = (c, c);
            }
            if let Ok(p) = std::env::var("RIVET_SHELL_PALETTE") {
                s.choose_palette(&p);
            }
            match std::env::var("RIVET_SHELL_THEME").as_deref() {
                Ok("light") => (s.theme, s.follow_desktop_colors) = (Mode::Light, false),
                Ok("dark") => (s.theme, s.follow_desktop_colors) = (Mode::Dark, false),
                _ => {}
            }
            // Checks: RIVET_SHELL_ACCENT=rrggbb, as the desktop picture takes it.
            if let Some(n) = std::env::var("RIVET_SHELL_ACCENT").ok().and_then(|h| u32::from_str_radix(h.trim_start_matches('#'), 16).ok()) {
                (s.accent, s.follow_desktop_colors) = ([(n >> 16) as u8, (n >> 8) as u8, n as u8], false);
            }
            // Checks: groups on the first panel (as in its line of the settings file).
            if let Ok(g) = std::env::var("RIVET_SHELL_GROUPS") {
                s.panels[0].groups = g.split(';').map(crate::panels::Group::parse).collect();
            }
            // Checks: RIVET_SHELL_PLUGINS_ON=notes,disk turns those plugins on.
            if let Ok(p) = std::env::var("RIVET_SHELL_PLUGINS_ON") {
                s.plugins = p.split(',').map(String::from).collect();
                s.set_plugin("notes", "vault", "~/Documents/Notes");
            }
            // Checks: RIVET_SHELL_HIDDEN=htop,vim lists apps hidden from the launcher.
            if let Ok(h) = std::env::var("RIVET_SHELL_HIDDEN") {
                s.launch_hidden_apps = h.split(',').map(String::from).collect();
            }
            // Checks: a look for the panels and dock (as in the settings file).
            if let Ok(l) = std::env::var("RIVET_SHELL_LOOK") {
                s.look = crate::style::Style::parse(&l, '=', ';');
            }
            // Checks: the notification cards' corner and width, and their look, as in the shell's pictures.
            if let Ok(o) = std::env::var("RIVET_SHELL_NOTE_STYLE") {
                let mut parts = o.split(',');
                s.note_place = crate::config::NotePlace::from(parts.next().unwrap_or_default());
                s.note_width = crate::config::LaunchSize::from(parts.next().unwrap_or_default());
            }
            if let Ok(l) = std::env::var("RIVET_SHELL_NOTE_LOOK") {
                s.note_look = crate::style::Style::parse(&l, '=', ';');
            }
            // Checks: programs turned on under Applications (RIVET_SHELL_THEMED=kitty,zed).
            if let Ok(l) = std::env::var("RIVET_SHELL_THEMED") {
                s.themed_apps = l.split(',').map(String::from).collect();
            }
            // Checks: the dock's own look, so its Reset buttons show (RIVET_SHELL_DOCK_LOOK=radius=4).
            if let Ok(l) = std::env::var("RIVET_SHELL_DOCK_LOOK") {
                s.dock_look = crate::style::Style::parse(&l, '=', ';');
            }
        }
        let shot_mode = shot.is_some();
        // Checks: RIVET_SHELL_PAGE=Dock opens on that page; without it the window opens on the
        // overview of every page, as it does for a person. Appearance/Icons opens one of its parts.
        let asked = std::env::var("RIVET_SHELL_PAGE").ok().or_else(|| OPEN_PAGE.get().cloned());
        let home = asked.is_none();
        let link = asked.unwrap_or_default();
        let whole = Page::ALL.into_iter().any(|x| x.english().eq_ignore_ascii_case(link.trim()));
        let (named, part) = if whole { (link.as_str(), "") } else { link.split_once('/').unwrap_or((&link, "")) };
        let page = Page::ALL.into_iter().find(|x| x.english().eq_ignore_ascii_case(named.trim()) && x.shown()).unwrap_or_default();
        if page == Page::Appearance
            && let Some(p) = appearance::Part::named(part)
        {
            search::jump(&_cc.egui_ctx, p.cards()[0]);
        }
        // Checks: RIVET_SHELL_TRACE=KEY outlines a Softcore setting as its mark does (with
        // RIVET_SHELL_PAGE=Softcore and RIVET_SHELL_SOFTCORE naming its card).
        if let Some(key) = std::env::var("RIVET_SHELL_TRACE").ok().filter(|_| shot_mode) {
            search::reveal(&_cc.egui_ctx, &format!("softcore:{key}"));
        }
        let mut apps = rivet_xdg::launch::all_apps();
        apps.sort_by_key(|a| a.name.to_lowercase());
        apps.dedup_by(|a, b| a.id == b.id);
        SettingsApp {
            s,
            look: LiveLook::new(),
            s_mtime: crate::config::mtime(),
            s_checked: 0.0,
            board_ask: None,
            icons: IconTheme::new(&rivet_look::icons::detect_system_theme()),
            icon_key: String::new(),
            page,
            home,
            conn: connect::State::new(shot_mode),
            sound: sound::State::new(shot_mode),
            defaults: Default::default(),
            editor: (None, None),
            user: user_page::State::new(shot_mode),
            vpn: vpn_page::State::new(shot_mode),
            net: net_more::State::new(shot_mode),
            printers: printers_page::State::new(shot_mode),
            privacy: privacy_page::State::new(shot_mode),
            passwords: passwords_page::State::new(shot_mode),
            datetime: datetime_page::State::new(shot_mode),
            region: region_page::State::new(shot_mode),
            startup: startup_page::State::new(shot_mode),
            login: login_page::State::new(shot_mode),
            updates: updates_page::State::new(shot_mode),
            inputs: inputs::Inputs::new(),
            // Checks: RIVET_SHELL_ACCOUNTS=add opens Add Account on the Online Accounts page.
            // Checks: RIVET_SHELL_CLOUD=none shows a computer not paired yet, =off paired with sync off.
            burrow: burrow_page::State::new(shot_mode),
            profiles: profiles_page::State::new(shot_mode),
            accounts: if shot_mode { rivet_accounts::ui::page::Page::sample_named(&std::env::var("RIVET_SHELL_ACCOUNTS").unwrap_or_default()) } else { Default::default() },
            apps,
            picker: Default::default(),
            file_picker: Chooser::default(),
            // Checks: RIVET_SHELL_PLUGIN_REMOVING=ID shows the question Remove asks.
            store: plugins::Store::asking(std::env::var("RIVET_SHELL_PLUGIN_REMOVING").ok().filter(|_| shot.is_some())),
            wall_screen: std::env::var("RIVET_SHELL_WALL_SCREEN").ok().filter(|_| shot.is_some()).unwrap_or_default(),
            add_filter: String::new(),
            hide_filter: String::new(),
            screens: if shot.is_some() { vec!["DP-1".into(), "HDMI-A-1".into()] } else { crate::sys::screens(crate::sys::Compositor::detect()) },
            panel_sel: sub_sel.unwrap_or(0),
            preview_kit: None,
            note: None,
            note_from: "",
            app_icon: None,
            access: access_page::load(shot_mode),
            shot: shot.map(rivet_kit::Shot::new),
            demo_dir,
            search: std::env::var("RIVET_SHELL_SEARCH").ok().filter(|_| shot_mode).unwrap_or_default(),
            search_sel: 0,
            search_chosen: None,
            // Checks: RIVET_SHELL_KB=1 starts with the keyboard on the page's place in the
            // sidebar, to see the focus ring.
            kb: shot_mode && std::env::var_os("RIVET_SHELL_KB").is_some(),
            kb_focus_was: None,
            focus_page: if shot_mode && std::env::var_os("RIVET_SHELL_KB").is_some() { Some(page) } else { None },
            open_item: None,
            note_panel: None,
            section_pin: None,
            decor: None,
            disp: Default::default(),
        }
    }

    fn app_texture(&mut self, ctx: &egui::Context, a: &DesktopApp, px: f32) -> Option<egui::TextureHandle> {
        let size = (px * ctx.pixels_per_point()).round() as u32;
        let own = if a.icon.starts_with('/') {
            self.icons.texture_from_path(ctx, std::path::Path::new(&a.icon), size)
        } else if a.icon.is_empty() {
            None
        } else {
            self.icons.texture(ctx, &[a.icon.as_str()], size)
        };
        own.or_else(|| self.icons.texture(ctx, &["application-x-executable"], size))
    }
}

impl Drop for SettingsApp {
    fn drop(&mut self) {
        if let Some(d) = &self.demo_dir {
            let _ = std::fs::remove_dir_all(d);
        }
    }
}

/// A card of settings under its title, as every app's Preferences has, outlined a moment when
/// a search picked it.
fn section(ui: &mut egui::Ui, title: &str, body: &mut dyn FnMut(&mut egui::Ui)) {
    let fill = ui.visuals().faint_bg_color;
    let words = search::section_words(title);
    let r = prefs::card_rect(ui, &words, |ui| {
        on_card(ui.visuals_mut(), fill);
        body(ui);
        #[cfg(test)]
        empty_cards::note(ui, title);
    });
    search::mark(ui, title, r);
    nav::seen(ui, title, &words, r);
}

/// Controls on a card: wells, rails and outlines set from the card's own color, so fields,
/// sliders and buttons stand out from it whatever palette the desktop has. The theme's own
/// control colors are made from the window background and can land within a few shades of a card.
pub(super) fn on_card(v: &mut egui::Visuals, card: egui::Color32) {
    let fg = v.text_color();
    let at = |t: f32| palette::mix(card, fg, t);
    v.text_edit_bg_color = Some(at(0.06));
    let w = &mut v.widgets;
    w.inactive.bg_fill = at(0.2); // slider rails, checkbox boxes
    w.inactive.weak_bg_fill = at(0.07);
    w.inactive.bg_stroke = egui::Stroke::new(1.0, at(0.16));
    w.hovered.bg_fill = at(0.26);
    w.hovered.weak_bg_fill = at(0.12);
    w.hovered.bg_stroke = egui::Stroke::new(1.0, at(0.3));
    w.active.bg_fill = at(0.3);
    w.active.weak_bg_fill = at(0.16);
    w.active.bg_stroke = egui::Stroke::new(1.0, at(0.34));
}

/// Whether the compositor tells the shell which workspaces have windows (niri, Hyprland, mango),
/// which Smart Hide and the dock's open-app dots need. Screenshots draw as if it does.
pub(super) fn knows_windows() -> bool {
    use crate::sys::Compositor;
    matches!(Compositor::detect(), Compositor::Niri | Compositor::Softcore | Compositor::Hyprland | Compositor::Mango) || std::env::args().any(|a| a == "--screenshot")
}

/// The room the Simple and Advanced switch takes at the window's top right.
pub(super) const VIEW_W: f32 = 160.0;

/// Simple or Advanced, at the window's top right.
fn view_switch(ui: &mut egui::Ui, simple: &mut bool) {
    panel_editor::segmented(ui, simple, &[(true, t!("settings-simple")), (false, t!("settings-advanced"))]).on_hover_text(t!("settings-simple-folds-fine-controls-into-presets-advanced"));
}

/// A Keys row that lists several commands, as one row for each.
fn one_command_rows(cmd: &str) -> Option<Vec<(&'static str, &'static str)>> {
    Some(match cmd {
        "rivet-shell msg volume up | down | mute" => vec![("rivet-shell msg volume up", t!("settings-volume-up")), ("rivet-shell msg volume down", t!("settings-volume-down")), ("rivet-shell msg volume mute", t!("settings-mute"))],
        "rivet-shell msg brightness up | down" => vec![("rivet-shell msg brightness up", t!("settings-brightness-up")), ("rivet-shell msg brightness down", t!("settings-brightness-down"))],
        "rivet-shell msg media play-pause | next | previous" => vec![("rivet-shell msg media play-pause", t!("settings-play-pause")), ("rivet-shell msg media next", t!("settings-next-track")), ("rivet-shell msg media previous", t!("settings-previous-track"))],
        "rivet-shell msg wallpaper random | next | previous" => vec![("rivet-shell msg wallpaper random", t!("settings-random-wallpaper")), ("rivet-shell msg wallpaper next", t!("settings-next-wallpaper")), ("rivet-shell msg wallpaper previous", t!("settings-previous-wallpaper"))],
        _ => return None,
    })
}

fn hint(ui: &mut egui::Ui, text: &str) {
    // A choice whose label says it all passes "", and nothing is drawn.
    if text.is_empty() {
        return;
    }
    let weak = ui.visuals().weak_text_color();
    ui.add(egui::Label::new(egui::RichText::new(text).size(12.0 * rivet_look::fonts::scale()).color(weak)).wrap());
}

impl SettingsApp {
    /// The cards of the page that's open.
    fn draw_page(&mut self, ui: &mut egui::Ui, accent: egui::Color32) {
        match self.page {
            Page::Wallpaper => self.wallpaper_page(ui, accent),
            Page::Appearance => self.appearance_page(ui),
            Page::Applications => {
                self.themed_apps_section(ui);
                self.qt_apps_section(ui);
                self.browser_colors_section(ui);
            }
            Page::Network => self.network_page(ui),
            Page::Bluetooth => self.bluetooth_page(ui),
            Page::Vpn => self.vpn_page(ui),
            Page::Sound => self.sound_page(ui),
            Page::User => self.user_page(ui, accent),
            Page::Accounts => self.accounts.show(ui, &section, !self.s.settings_simple),
            Page::BurrowBubble => self.burrow_page(ui),
            Page::Profiles => self.profiles_page(ui),
            Page::Panel => self.panel_page(ui),
            Page::Dock => self.dock_page(ui),
            Page::Widgets => self.widgets_page(ui),
            Page::Desktop => self.desktop_page(ui),
            Page::Launcher => self.launcher_page(ui),
            Page::Notifications => self.notifications_page(ui),
            Page::Clipboard => self.clipboard_page(ui),
            Page::DefaultApps => self.default_apps_page(ui),
            Page::Privacy => self.privacy_page(ui),
            Page::Displays => self.displays_page(ui, accent),
            Page::Keyboard => self.keyboard_page(ui),
            Page::Mouse => self.mouse_page(ui),
            Page::Touchpad => self.touchpad_page(ui),
            Page::PenTouch => self.pen_page(ui),
            Page::Printers => self.printers_page(ui),
            Page::Passwords => self.passwords_page(ui),
            Page::Accessibility => self.access_page(ui, accent),
            Page::DateTime => self.datetime_page(ui),
            Page::Region => self.region_page(ui),
            Page::Startup => self.startup_page(ui),
            Page::LoginScreen => self.login_page(ui),
            Page::Updates => self.updates_page(ui),
            Page::Idle => self.idle_page(ui),
            Page::Plugins => self.plugins_page(ui),
            Page::Tools => {
                rivet_look::prefs::tools(ui, "Rivet Shell", "shell", &crate::mcp::tools(), &mut self.s.ai_tools);
            }
            Page::Softcore => self.softcore_page(ui, accent),
            Page::About => self.about_page(ui),
        }
    }
}

impl eframe::App for SettingsApp {
    /// Checks: RIVET_SHELL_DRAG=x1,y1,x2,y2 presses at the first point, drags to the second and lets
    /// go (add ",hold" to keep holding, to see the drag mid-way).
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        let Some(shot) = &self.shot else { return };
        let Ok(spec) = std::env::var("RIVET_SHELL_DRAG") else { return };
        let n: Vec<f32> = spec.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        if n.len() < 4 {
            return;
        }
        let (a, b) = (Pos2::new(n[0], n[1]), Pos2::new(n[2], n[3]));
        let f = shot.frames();
        let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
        match f {
            30 => raw.events.extend([egui::Event::PointerMoved(a), button(a, true)]),
            31..=60 => raw.events.push(egui::Event::PointerMoved(a + (b - a) * ((f - 30) as f32 / 30.0))),
            62 if !spec.ends_with("hold") => raw.events.push(button(b, false)),
            _ => {}
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let live = self.shot.is_none();
        shortcuts::settle(&ctx);
        softcore_page::listen(&ctx);
        // An Input page Softcore turns out to have nothing for isn't stayed on.
        if !self.home && matches!(self.page, Page::Mouse | Page::Touchpad | Page::PenTouch) && !self.page.shown() {
            self.home = true;
        }
        // Changed from elsewhere since it was read here: read it again (twice a second, and not
        // mid-press, when a change of this window's own may be on its way).
        let now = ctx.input(|i| i.time);
        if live && now - self.s_checked >= 0.5 && !ctx.input(|i| i.pointer.any_down()) {
            self.s_checked = now;
            let m = crate::config::mtime();
            if m != self.s_mtime {
                self.s_mtime = m;
                self.s = Settings::load();
            }
        }
        if live {
            // Less often while another window has the keyboard: nothing here is being used.
            let focused = ctx.input(|i| i.focused);
            ctx.request_repaint_after(std::time::Duration::from_millis(if focused { 500 } else { 2000 }));
        }
        self.look.set_fonts(&ctx, &self.s.font, "", "");
        self.s.set_surfaces(&mut self.look);
        self.look.frame(&ctx, &self.s.choice(), live);
        if self.s.icon_theme != self.icon_key {
            self.icon_key = self.s.icon_theme.clone();
            self.icons = crate::ui::icon_theme(&self.s);
            self.preview_kit = None;
        }
        let v = ctx.global_style().visuals.clone();
        let accent = self.look.accent(&self.s.choice());
        self.icons.set_builtin(Some(rivet_look::builtin_icons::BuiltinColors { accent, bg: v.extreme_bg_color, fg: v.text_color(), dark: v.dark_mode }));
        self.app_icon = rivet_look::app_icon::texture(&ctx, &ICON, (96.0 * ctx.pixels_per_point()) as u32);
        let before = self.s.clone();
        self.file_picker.watch(frame);
        if let Some((want, paths)) = self.file_picker.show(&ctx) {
            self.chosen(&ctx, want, paths);
        }
        ctx.data_mut(|d| d.insert_temp(egui::Id::unique(item_opts::PICKER_BUSY), self.file_picker.busy() || self.shot.is_some()));
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::F)) {
            ctx.memory_mut(|m| m.request_focus(search::field_id()));
        }
        // The overview takes the whole window; typing in its search brings the sidebar and its
        // results, and clearing the search brings the overview back.
        let overview = self.home && self.search.trim().is_empty();
        self.keys(&ctx, overview);
        let overview = self.home && self.search.trim().is_empty();
        // Networks, devices and sound are read only while their page shows.
        self.conn.tend(
            &ctx,
            match self.page {
                Page::Network if !overview => crate::radio::WIFI,
                Page::Bluetooth if !overview => crate::radio::BT,
                _ => crate::radio::NONE,
            },
        );
        self.sound.tend(&ctx, self.page == Page::Sound && !overview);
        if overview {
            self.search_chosen = None;
            egui::CentralPanel::default().frame(egui::Frame::NONE.fill(v.panel_fill)).show(ui, |ui| {
                let r = ui.max_rect();
                let view_w = VIEW_W * rivet_look::fonts::scale();
                let at = Rect::from_min_size(Pos2::new(r.right() - view_w - 24.0, r.top() + 26.0), Vec2::new(view_w, 32.0));
                let mut corner = ui.new_child(egui::UiBuilder::new().max_rect(at).layout(egui::Layout::right_to_left(egui::Align::Center)));
                view_switch(&mut corner, &mut self.s.settings_simple);
                if let Some(p) = nav::overview(ui, &mut self.search, accent, &mut self.icons) {
                    self.page = p;
                    self.home = false;
                }
            });
        }
        if !overview {
            let order = Page::in_order();
            let current = order.iter().position(|p| *p == self.page).unwrap_or(0);
            // The keyboard put on a page's row (moved to by a key), or on All Settings.
            if let Some(p) = self.focus_page.take() {
                let at = order.iter().position(|x| *x == p).unwrap_or(0);
                ctx.memory_mut(|m| m.request_focus(prefs::row_id(nav::layout_id(), at)));
            }
            let px = (16.0 * ctx.pixels_per_point()).round() as u32;
            let icons: Vec<Option<egui::TextureHandle>> = order.iter().map(|p| self.icons.symbolic(&ctx, nav::icon_name(*p), px)).collect();
            let back = self.icons.symbolic(&ctx, "go-previous-symbolic", px);
            let mut grouped = Vec::new();
            let tabs: Vec<prefs::Tab> = order
                .iter()
                .zip(&icons)
                .map(|(p, t)| {
                    let mut tab = prefs::Tab::new(p.label(), t.as_ref()).about(nav::about(*p)).tile(nav::tile_color(accent, *p));
                    match nav::group(*p) {
                        "" => tab = tab.apart(true),
                        g if !grouped.contains(&g) => {
                            grouped.push(g);
                            tab = tab.group(g);
                        }
                        _ => {}
                    }
                    tab
                })
                .collect();
            let mut query = std::mem::take(&mut self.search);
            let (mut sel, chosen, simple_now) = (self.search_sel, self.search_chosen, self.s.settings_simple);
            let mut go: Option<&'static search::Entry> = None;
            let mut results = |ui: &mut egui::Ui, q: &str, key: Option<rivet_look::search::SearchKey>, changed: bool| {
                if changed {
                    sel = 0;
                }
                let hits = search::find(q);
                go = search::results(ui, &hits, &mut sel, key, chosen, simple_now);
            };
            // Checks: RIVET_SHELL_SCROLL=600 shows the page scrolled that far down.
            let scroll = self.shot.as_ref().and_then(|_| std::env::var("RIVET_SHELL_SCROLL").ok()).and_then(|y| y.parse::<f32>().ok());
            let mut simple = self.s.settings_simple;
            let mut view = |ui: &mut egui::Ui| view_switch(ui, &mut simple);
            // The page's sections as it drew them last frame, under its row in the sidebar.
            if ctx.input(|i| i.smooth_scroll_delta.y != 0.0) || self.section_pin.as_ref().is_some_and(|(p, _)| *p != self.page) {
                self.section_pin = None;
            }
            let spy = nav::sections(&ctx, self.page, self.section_pin.as_ref().map(|(_, t)| t.as_str()));
            let mut sub = None;
            let sections = spy.as_ref().map(|s| prefs::Sections { names: &s.names, on: s.on, picked: &mut sub });
            let side = prefs::Side {
                top: Some(prefs::Tab::new(t!("settings-all-settings"), back.as_ref())),
                query: Some(&mut query),
                hint: Some(t!("settings-search-settings")),
                search_id: Some(search::FIELD),
                results: Some(&mut results),
                scroll,
                corner: Some((VIEW_W * rivet_look::fonts::scale(), &mut view)),
                sections,
            };
            let mut picked = None;
            let page_now = self.page;
            egui::CentralPanel::default().frame(egui::Frame::NONE.fill(v.panel_fill)).show(ui, |ui| {
                picked = prefs::layout_with(ui, nav::layout_id(), &tabs, current, self.page != Page::About, egui::CornerRadius::ZERO, side, |ui| {
                    nav::begin(ui, page_now);
                    self.draw_page(ui, accent);
                });
            });
            // A Softcore setting's mark clicked on a topical card: to it on the Softcore page.
            if let Some(key) = softcore_page::take_trace(&ctx) {
                self.page = Page::Softcore;
                self.home = false;
                softcore_page::trace(&ctx, &key);
            }
            if let (Some(k), Some(s)) = (sub, &spy)
                && let Some(title) = s.targets.get(k)
            {
                if self.page == Page::Softcore {
                    softcore_page::open_card(title);
                }
                search::jump(&ctx, title);
                self.section_pin = Some((self.page, title.clone()));
            }
            self.s.settings_simple = simple;
            self.search = query;
            self.search_sel = sel;
            if self.search.trim().is_empty() {
                self.search_chosen = None;
            }
            match picked {
                Some(i) if i == order.len() => self.home = true,
                Some(i) => {
                    self.page = order[i];
                    self.home = false;
                }
                None => {}
            }
            if let Some(en) = go {
                self.go(&ctx, en);
            }
        }
        if self.page == Page::Plugins && !overview {
            self.plugin_overlay(&ctx);
        }
        if let Some(start) = ctx.data_mut(|d| d.remove_temp::<Option<PathBuf>>(egui::Id::unique(item_opts::ASK_LAUNCHER_ICON))) {
            let icons = Filter::new(t!("settings-pictures-and-drawings")).exts(&["png", "jpg", "jpeg", "webp", "svg"]).mimes(&["image/png", "image/jpeg", "image/webp", "image/svg+xml"]);
            self.file_picker.ask(Want::LauncherIcon, Ask::open(t!("settings-launcher-icon")).filter(icons).in_folder(start.as_deref()));
        }
        if let Some(start) = ctx.data_mut(|d| d.remove_temp::<Option<PathBuf>>(egui::Id::unique(item_opts::ASK_RIVET_ICON))) {
            let icons = Filter::new(t!("settings-pictures-and-drawings")).exts(&["png", "jpg", "jpeg", "webp", "svg"]).mimes(&["image/png", "image/jpeg", "image/webp", "image/svg+xml"]);
            self.file_picker.ask(Want::RivetIcon, Ask::open(t!("settings-rivet-menu-icon")).filter(icons).in_folder(start.as_deref()));
        }
        if self.s != before {
            self.s.save();
            self.s_mtime = crate::config::mtime();
            // The shell looks for changes twice a second; tell it, so a change shows at once.
            if self.shot.is_none() {
                let _ = crate::ipc::send("changed");
            }
        }
        // Asked to arrange a board: the shell opens it, over this window.
        if let Some(ask) = self.board_ask.take()
            && self.shot.is_none()
        {
            let _ = crate::ipc::send(ask);
        }
        self.focus_ring(&ctx, accent);
        if live {
            rivet_look::crash::show_unseen(&ctx, &crate::CRASH);
        }
        if let Some(shot) = self.shot.as_mut() {
            shot.step(&ctx);
        }
    }
}

impl SettingsApp {
    /// The keys that work anywhere in the window: the next or previous page (Ctrl+Page Down
    /// and Up, or Alt+Down and Up), and back to All Settings (Alt+Left, or Esc when nothing is
    /// being typed and no menu is open). Also notes whether the keyboard is in use.
    fn keys(&mut self, ctx: &egui::Context, overview: bool) {
        ctx.input(|i| {
            if i.pointer.any_pressed() {
                self.kb = false;
            }
            let moving = |k: &egui::Key| matches!(k, egui::Key::Tab | egui::Key::ArrowUp | egui::Key::ArrowDown | egui::Key::ArrowLeft | egui::Key::ArrowRight);
            if i.events.iter().any(|e| matches!(e, egui::Event::Key { key, pressed: true, .. } if moving(key))) {
                self.kb = true;
            }
        });
        let typing = ctx.text_edit_focused();
        let menu = egui::Popup::is_any_open(ctx) || self.store.open;
        let (next, prev, back) = ctx.input_mut(|i| {
            let next = i.consume_key(egui::Modifiers::COMMAND, egui::Key::PageDown) || i.consume_key(egui::Modifiers::ALT, egui::Key::ArrowDown);
            let prev = i.consume_key(egui::Modifiers::COMMAND, egui::Key::PageUp) || i.consume_key(egui::Modifiers::ALT, egui::Key::ArrowUp);
            let back = i.consume_key(egui::Modifiers::ALT, egui::Key::ArrowLeft) || (!typing && !menu && !overview && i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
            (next, prev, back)
        });
        if back {
            self.home = true;
            self.search.clear();
            return;
        }
        if next || prev {
            let order = Page::in_order();
            let at = order.iter().position(|x| *x == self.page).unwrap_or(0);
            let to = match (overview, next) {
                (true, true) => order.first(),
                (true, false) => order.last(),
                (false, true) => order.get(at + 1),
                (false, false) => at.checked_sub(1).and_then(|a| order.get(a)),
            };
            if let Some(&t) = to {
                self.page = t;
                self.home = false;
                // The keyboard follows in the sidebar, when it was there.
                if ctx.memory(|m| m.focused()).is_some_and(|id| (0..order.len()).any(|i| prefs::row_id(nav::layout_id(), i) == id)) {
                    self.focus_page = Some(t);
                }
            }
        }
    }

    /// A ring around what the keyboard is on, while the keyboard is in use, and the page
    /// scrolled to it when it's new.
    fn focus_ring(&mut self, ctx: &egui::Context, accent: egui::Color32) {
        let focused = ctx.memory(|m| m.focused());
        if !self.kb {
            self.kb_focus_was = focused;
            return;
        }
        let Some(id) = focused else { return };
        let Some(r) = ctx.read_response(id) else { return };
        if self.kb_focus_was != Some(id) {
            self.kb_focus_was = Some(id);
            r.scroll_to_me(None);
            ctx.request_repaint();
        }
        // The search field shows its own focus.
        if id == search::field_id() {
            return;
        }
        let shown = r.interact_rect;
        if shown.is_positive() {
            ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("settings-focus-ring"))).rect_stroke(shown.expand(2.0), rivet_look::theme::r_md(), egui::Stroke::new(2.0, accent), egui::StrokeKind::Outside);
        }
    }
}

impl SettingsApp {
    /// Open a search result: its page, its card (outlined a moment), or its panel item's options.
    fn go(&mut self, ctx: &egui::Context, en: &'static search::Entry) {
        self.page = en.page;
        self.home = false;
        self.search_chosen = Some(en.title);
        // Simple has no control for it: Advanced does.
        if en.advanced {
            self.s.settings_simple = false;
        }
        self.note_panel = None;
        if let Some(id) = en.item {
            if let Some(i) = self.s.panels.iter().position(|p| p.has(id)) {
                self.panel_sel = i;
                self.open_item = Some(id.to_string());
            } else {
                self.note_panel = Some(t!("settings-not-on-a-panel", item = crate::panels::label(id)));
            }
        } else if !en.section.is_empty() {
            search::reveal(ctx, en.section);
        }
    }

    fn wallpaper_page(&mut self, ui: &mut egui::Ui, accent: Color32) {
        self.picture_section(ui, accent);
        section(ui, "Transition", &mut |ui| {
            rivet_look::prefs::grid(ui, "shell-wall-transition", |ui| {
                ui.label(t!("settings-a-new-picture"));
                let choices: Vec<(Transition, &str)> = Transition::ALL.iter().map(|t| (*t, t.label())).collect();
                panel_editor::segmented_rows(ui, &mut self.s.wall_transition, &choices, ui.available_width());
                ui.end_row();
                if self.s.settings_simple {
                    if self.s.wall_transition != Transition::None {
                        ui.label(t!("settings-speed"));
                        if let Some(i) = presets::row(ui, &presets::WALL_SPEEDS, presets::wall_speed(&self.s)) {
                            presets::set_wall_speed(&mut self.s, i);
                        }
                        ui.end_row();
                    }
                    return;
                }
                ui.label(t!("settings-takes"));
                ui.add_enabled_ui(self.s.wall_transition != Transition::None, |ui| {
                    let mut secs = self.s.wall_transition_ms as f32 / 1000.0;
                    if ui.add(egui::Slider::new(&mut secs, 0.2..=3.0).step_by(0.1).suffix(" s")).accessible_name(t!("settings-takes")).changed() {
                        self.s.wall_transition_ms = (secs * 1000.0).round() as u32;
                    }
                });
                ui.end_row();
            });
            ui.add_space(6.0);
            hint(
                ui,
                match self.s.wall_transition {
                    Transition::None => t!("settings-the-new-picture-replaces-the-old-at-once"),
                    Transition::Fade => t!("settings-the-new-picture-fades-in-over-the-old"),
                    Transition::Wipe => t!("settings-a-soft-edge-sweeps-across-left-to-right"),
                    Transition::Slide => t!("settings-the-new-picture-comes-in-from-the-right-pushing"),
                    Transition::Grow => t!("settings-the-new-picture-opens-from-the-middle-in-a-circl"),
                },
            );
        });
    }

    fn appearance_page(&mut self, ui: &mut egui::Ui) {
        // In the order of its parts (appearance::Part), which the sidebar names under the page.
        ui.scope(|ui| {
            rivet_look::a11y::picture_only(ui);
            self.colors_preview(ui);
        });
        self.style_section(ui);
        self.colors_section(ui);
        self.color_use_section(ui);
        self.text_section(ui);
        self.icons_section(ui);
        self.dynamic_icons_section(ui);
        cursor_pick::cursor_section(ui);
        self.look_section(ui);
        self.borders_section(ui);
        self.motion_section(ui);
        self.title_bars_section(ui);
        self.window_look_section(ui);
    }

    fn style_section(&mut self, ui: &mut egui::Ui) {
        let live = self.shot.is_none();
        section(ui, "Style", &mut |ui| {
            rivet_look::prefs::grid(ui, "shell-style", |ui| {
                ui.label(t!("settings-style"));
                let mut style = rivet_look::style::desktop();
                let was = style;
                panel_editor::segmented(ui, &mut style, &rivet_look::style::Style::ALL.map(|s| (s, s.label())));
                // Screenshots never save; a live window writes the desktop's look file, which
                // every Rivet app is watching.
                if style != was
                    && live
                    && let Err(e) = rivet_look::style::set_desktop(style)
                {
                    self.note = Some(t!("settings-couldnt-save-the-style", e = e.to_string()));
                    self.note_from = "";
                }
                ui.end_row();
                if style == rivet_look::style::Style::Retro {
                    ui.label(t!("settings-retro"));
                    let mut strength = rivet_look::style::strength();
                    let was = strength;
                    panel_editor::segmented(ui, &mut strength, &rivet_look::style::Strength::ALL.map(|s| (s, s.label())));
                    if strength != was
                        && live
                        && let Err(e) = rivet_look::style::set_strength(strength)
                    {
                        self.note = Some(t!("settings-couldnt-save-the-style", e = e.to_string()));
                        self.note_from = "";
                    }
                    ui.end_row();
                }
            });
            ui.add_space(8.0);
            if rivet_look::style::desktop() == rivet_look::style::Style::Glass {
                hint(ui, t!("settings-glass-draws-the-shell-and-every-rivet-app-on-see"));
                if let Some(l) = rivet_look::glass::fallback_line() {
                    hint(ui, l);
                }
                ui.add_space(10.0);
                if self.s.settings_simple {
                    let mut g = rivet_look::glass::desktop();
                    let was = g;
                    rivet_look::prefs::grid(ui, "shell-glass-simple", |ui| {
                        ui.label(t!("settings-glass"));
                        if let Some(i) = presets::row(ui, &presets::GLASSES, presets::glass(&g)) {
                            presets::set_glass(&mut g, i);
                        }
                        ui.end_row();
                        ui.label(t!("settings-tint"));
                        panel_editor::segmented(ui, &mut g.tint, &rivet_look::glass::Tint::ALL.map(|t| (t, t.label())));
                        ui.end_row();
                    });
                    controls::switch(ui, &mut g.reduce, t!("settings-reduce-transparency"));
                    if g != was
                        && live
                        && let Err(e) = rivet_look::glass::set_desktop(g)
                    {
                        self.note = Some(t!("settings-couldnt-save-the-style", e = e.to_string()));
                        self.note_from = "";
                    }
                } else {
                    rivet_look::glass::adjustments(ui, live, true);
                }
            } else if rivet_look::style::desktop() == rivet_look::style::Style::Beige {
                hint(ui, t!("settings-warm-beige-with-beveled-buttons-and-title-bars"));
            } else if rivet_look::style::desktop() == rivet_look::style::Style::Retro {
                hint(
                    ui,
                    match rivet_look::style::strength() {
                        rivet_look::style::Strength::Calm => t!("settings-retro-draws-the-shell-and-every-rivet-app-with-q"),
                        rivet_look::style::Strength::Loud => t!("settings-retro-draws-the-shell-and-every-rivet-app-with-i"),
                    },
                );
            }
            ui.add_space(10.0);
            let mut glow = rivet_look::style::glow();
            if controls::switch(ui, &mut glow, t!("settings-glowing-buttons")).changed()
                && live
                && let Err(e) = rivet_look::style::set_glow(glow)
            {
                self.note = Some(t!("settings-couldnt-save-the-style", e = e.to_string()));
                self.note_from = "";
            }
            hint(ui, t!("settings-glowing-buttons-about"));
        });
    }

    fn color_use_section(&mut self, ui: &mut egui::Ui) {
        section(ui, "Color use", &mut |ui| {
            rivet_look::prefs::grid(ui, "shell-color-use", |ui| {
                ui.label(t!("settings-other-theme-colors"));
                panel_editor::segmented(ui, &mut self.s.color_use, &[(0, t!("settings-accent-only")), (1, t!("settings-some")), (2, t!("settings-a-lot"))]);
                ui.end_row();
            });
            if self.s.settings_simple {
                return;
            }
            ui.add_space(14.0);
            // What each colour is on at this setting, beside the colour itself.
            let colors = crate::style::Roles::new(&self.look, &self.s);
            let rows = [
                (t!("settings-accent"), colors.primary, if self.s.color_use == 0 { t!("settings-everything-highlighted") } else { t!("settings-everything-else-highlighted") }),
                (
                    t!("settings-secondary"),
                    colors.secondary,
                    match self.s.color_use {
                        0 => "",
                        1 => t!("settings-switches-and-quick-settings-that-are-on-the-memo"),
                        _ => t!("settings-switches-and-quick-settings-that-are-on-the-memo-2"),
                    },
                ),
                (
                    t!("settings-tertiary"),
                    colors.tertiary,
                    match self.s.color_use {
                        0 => "",
                        1 => t!("settings-notifications-the-battery-bar"),
                        _ => t!("settings-notifications-the-battery-bar-running-app-dots-n"),
                    },
                ),
            ];
            let (text, weak) = (ui.visuals().text_color(), ui.visuals().weak_text_color());
            for (name, color, on) in rows {
                let used = !on.is_empty();
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::new(16.0, 16.0), Sense::hover());
                    if used {
                        ui.painter().circle_filled(r.center(), 7.0, color);
                    } else {
                        ui.painter().circle_stroke(r.center(), 6.5, egui::Stroke::new(1.0, weak));
                    }
                    ui.add_space(4.0);
                    let (nr, _) = ui.allocate_exact_size(Vec2::new(84.0, 16.0), Sense::hover());
                    ui.painter().text(nr.left_center(), egui::Align2::LEFT_CENTER, name, egui::TextStyle::Body.resolve(ui.style()), if used { text } else { weak });
                    ui.add(egui::Label::new(egui::RichText::new(if used { on } else { t!("settings-not-used") }).color(weak)).wrap());
                });
                ui.add_space(4.0);
            }
            // Where the two colours come from: the theme, or (without them there) the accent.
            let own = self.s.own_roles();
            let from_theme = (own.0.is_some() && own.1.is_some()) || (self.s.follow_desktop_colors && self.look.palette().is_some_and(|p| p.secondary.is_some() && p.tertiary.is_some()));
            if self.s.color_use > 0 && self.s.follow_desktop_colors && palette::matugen_template_outdated() {
                ui.add_space(8.0);
                hint(ui, t!("settings-matugen-out-of-date"));
                ui.add_space(4.0);
                if controls::button(ui, controls::Icon::Reset, t!("settings-update-rivets-colors")).on_hover_text(t!("settings-updates-rivets-colors-in-matugen-and-recolors-th")).clicked() {
                    self.note = Some(match palette::install_matugen_template() {
                        Ok(_) => {
                            let pic = std::path::PathBuf::from(self.s.matugen_picture());
                            if self.s.makes_colors() && pic.is_file() {
                                crate::wall::run_matugen(&pic, self.s.color_mode, &self.s.scheme_type, self.s.matugen_contrast, |_| {});
                                t!("settings-template-updated-remaking-the-colors-now").to_string()
                            } else {
                                t!("settings-template-updated-the-colors-change-the-next-time").to_string()
                            }
                        }
                        Err(e) => t!("settings-couldnt-update-matugens-template", e = e.to_string()),
                    });
                    self.note_from = "";
                }
            } else if self.s.color_use > 0 && !from_theme && (self.s.follow_desktop_colors || !self.s.palette.is_empty()) {
                ui.add_space(8.0);
                hint(ui, t!("settings-this-theme-has-no-secondary-or-tertiary-color-so"));
            }
        });
    }

    fn text_section(&mut self, ui: &mut egui::Ui) {
        section(ui, "Text", &mut |ui| {
            rivet_look::prefs::grid(ui, "shell-text", |ui| {
                ui.label(t!("settings-font"));
                ui.horizontal(|ui| {
                    font_pick::font_pick(ui, "shell-font", &mut self.s.font, &t!("settings-like-the-desktop-name", name = font_pick::desktop_name()));
                    if !self.s.font.is_empty() && controls::reset(ui).clicked() {
                        self.s.font.clear();
                    }
                });
                ui.end_row();
                ui.label(t!("settings-text-size"));
                panel_editor::segmented(ui, &mut self.s.text_size, &[(0.0, t!("settings-like-the-desktop")), (12.5, t!("settings-small")), (13.5, t!("settings-medium")), (15.0, t!("settings-large"))]);
                ui.end_row();
            });
        });
    }

    fn panel_page(&mut self, ui: &mut egui::Ui) {
        self.panels_editor(ui);
    }

    fn clipboard_page(&mut self, ui: &mut egui::Ui) {
        section(ui, "Clipboard history", &mut |ui| {
            controls::master(ui, &mut self.s.clip_on, t!("settings-keep-a-history-of-what-you-copy"));
            hint(ui, t!("settings-turning-this-off-forgets-every-copy-pinned-ones"));
            controls::rule(ui);
            let on = self.s.clip_on;
            let s = &mut self.s;
            ui.add_enabled_ui(on, |ui| {
                rivet_look::prefs::grid(ui, "shell-clip", |ui| {
                    ui.label(t!("settings-copies-to-keep"));
                    ui.add(egui::Slider::new(&mut s.clip_length, crate::clip::LENGTH));
                    ui.end_row();
                });
                hint(ui, t!("settings-pinned-copies-dont-count-toward-this"));
                ui.add_space(8.0);
                controls::switch(ui, &mut s.clip_keep, t!("settings-keep-the-history-after-a-restart"));
                hint(ui, t!("settings-its-saved-on-this-computer-readable-only-by-your"));
            });
            controls::rule(ui);
            hint(ui, t!("settings-add-the-clipboard-item-on-the-panels-page-or-typ"));
        });
    }

    /// What happens to a screenshot's notification: shown with Edit Image, or the picture opened
    /// in the editor at once. Screenshots draw as if Rivet Snip is installed.
    fn screenshots_section(&mut self, ui: &mut egui::Ui) {
        let now = ui.input(|i| i.time);
        if self.editor.1.is_none_or(|t| now - t > 2.0) {
            self.editor = (if self.shot.is_some() { Some("Rivet Snip".into()) } else { rivet_xdg::edit::find(&self.apps, &self.s.picture_editor).map(|e| e.name) }, Some(now));
        }
        let editor = self.editor.0.clone();
        let on = self.s.notifications;
        let s = &mut self.s;
        section(ui, "Screenshots", &mut |ui| {
            use crate::config::AfterShot;
            let name = editor.as_deref().unwrap_or("Rivet Snip");
            let open = t!("settings-open-in", name = name);
            ui.add_enabled_ui(on && editor.is_some(), |ui| {
                rivet_look::prefs::grid(ui, "shell-shots", |ui| {
                    ui.label(t!("settings-after-a-screenshot"));
                    panel_editor::segmented(ui, &mut s.after_shot, &[(AfterShot::Notify, t!("settings-show-a-notification")), (AfterShot::Edit, open.as_str())]);
                    ui.end_row();
                });
            });
            ui.add_space(6.0);
            let says = match (on, &editor, s.after_shot) {
                (false, ..) => t!("settings-this-works-while-the-shell-shows-apps-notificati").to_string(),
                (_, None, _) => t!("settings-install-rivet-snip-to-edit-screenshots").to_string(),
                (_, Some(_), AfterShot::Notify) => t!("settings-edit-image-opens-in", name = name),
                (_, Some(_), AfterShot::Edit) => t!("settings-the-notification-goes-to-the-history-in-quick-se").to_string(),
            };
            hint(ui, &says);
        });
    }

    fn notifications_page(&mut self, ui: &mut egui::Ui) {
        section(ui, "Notifications", &mut |ui| {
            controls::master(ui, &mut self.s.notifications, t!("settings-show-apps-notifications"));
            hint(ui, t!("settings-past-notifications-stay-in-quick-settings"));
            controls::rule(ui);
            if self.s.notifications {
                ui.scope(|ui| {
                    rivet_look::a11y::picture_only(ui);
                    self.notes_preview(ui);
                });
                ui.add_space(10.0);
            }
            let on = self.s.notifications;
            let s = &mut self.s;
            ui.add_enabled_ui(on, |ui| {
                rivet_look::prefs::grid(ui, "shell-notes", |ui| {
                    use crate::config::{LaunchSize, NotePlace};
                    ui.label(t!("settings-where"));
                    let places = [(NotePlace::ByPanel, t!("settings-by-the-panel")), (NotePlace::TopLeft, t!("settings-top-left")), (NotePlace::TopRight, t!("settings-top-right")), (NotePlace::BottomLeft, t!("settings-bottom-left")), (NotePlace::BottomRight, t!("settings-bottom-right"))];
                    let shown = places.iter().find(|(p, _)| *p == s.note_place).map_or("", |(_, l)| l);
                    egui::ComboBox::from_id_salt("shell-note-place")
                        .selected_text(shown)
                        .width(200.0)
                        .show_ui(ui, |ui| {
                            for (p, l) in places {
                                ui.selectable_value(&mut s.note_place, p, l);
                            }
                        })
                        .response
                        .accessible_name(t!("settings-where"));
                    ui.end_row();
                    ui.label(t!("settings-width"));
                    panel_editor::segmented(ui, &mut s.note_width, &[(LaunchSize::Small, t!("settings-narrow")), (LaunchSize::Medium, t!("settings-medium")), (LaunchSize::Large, t!("settings-wide"))]);
                    ui.end_row();
                    if s.settings_simple {
                        ui.label(t!("settings-stays"));
                        if let Some(i) = presets::row(ui, &presets::NOTE_STAYS, presets::note_stay(s)) {
                            presets::set_note_stay(s, i);
                        }
                        ui.end_row();
                        return;
                    }
                    ui.label(t!("settings-stays-for"));
                    ui.add(egui::Slider::new(&mut s.note_secs, 2..=60).suffix(" s")).accessible_name(t!("settings-stays-for"));
                    ui.end_row();
                    ui.label(t!("settings-at-most"));
                    ui.add(egui::Slider::new(&mut s.note_max, 1..=8).suffix(format!(" {}", t!("settings-on-screen")))).accessible_name(t!("settings-at-most"));
                    ui.end_row();
                });
                ui.add_space(6.0);
                hint(ui, t!("settings-apps-that-ask-for-their-own-time-keep-it-and-urg"));
            });
        });
        self.portal_notifications_section(ui);
        self.screenshots_section(ui);
        self.note_look_section(ui);
        section(ui, "Volume and brightness pop-up", &mut |ui| {
            controls::master(ui, &mut self.s.osd, t!("settings-show-volume-and-brightness-as-they-change"));
            controls::rule(ui);
            let on = self.s.osd;
            let s = &mut self.s;
            ui.add_enabled_ui(on, |ui| {
                controls::switch(ui, &mut s.osd_keys, t!("settings-show-caps-lock-and-num-lock-turning-on-and-off"));
                ui.add_space(8.0);
                rivet_look::prefs::grid(ui, "shell-osd", |ui| {
                    use crate::config::{LaunchSize, OsdPlace};
                    use crate::style::Role;
                    ui.label(t!("settings-where"));
                    panel_editor::segmented(ui, &mut s.osd_place, &[(OsdPlace::Top, t!("settings-top")), (OsdPlace::Middle, t!("settings-middle")), (OsdPlace::Bottom, t!("settings-bottom"))]);
                    ui.end_row();
                    ui.label(t!("settings-size"));
                    panel_editor::segmented(ui, &mut s.osd_size, &[(LaunchSize::Small, t!("settings-small")), (LaunchSize::Medium, t!("settings-medium")), (LaunchSize::Large, t!("settings-large"))]);
                    ui.end_row();
                    if s.settings_simple {
                        return;
                    }
                    ui.label(t!("settings-bar-color"));
                    panel_editor::segmented(ui, &mut s.osd_color, &[(None, t!("settings-like-sliders")), (Some(Role::Primary), t!("settings-primary")), (Some(Role::Secondary), t!("settings-secondary")), (Some(Role::Tertiary), t!("settings-tertiary"))]);
                    ui.end_row();
                    ui.label(t!("settings-stays-for"));
                    ui.add(egui::Slider::new(&mut s.osd_secs, 0.5..=5.0).step_by(0.5).fixed_decimals(1).suffix(" s")).accessible_name(t!("settings-stays-for"));
                    ui.end_row();
                });
            });
        });
        // Under Softcore, the keys it has for these; elsewhere, commands to bind to keys, for
        // people who set up their own compositor (Advanced only).
        let simple = self.s.settings_simple;
        let mut rows = vec![
            ("rivet-shell msg launcher", t!("settings-the-launcher")),
            ("rivet-shell msg control-center", t!("settings-quick-settings")),
            ("rivet-shell msg volume up | down | mute", t!("settings-volume")),
            ("rivet-shell msg brightness up | down", t!("settings-brightness")),
            ("rivet-shell msg media play-pause | next | previous", t!("settings-music-and-video")),
            ("rivet-shell msg dnd", t!("settings-do-not-disturb")),
            ("rivet-shell msg clipboard", t!("settings-the-clipboard-history")),
            ("rivet-shell msg wallpaper random | next | previous", t!("settings-another-wallpaper")),
            ("rivet-shell msg power", t!("settings-the-power-menu")),
            ("rivet-shell msg lock", t!("settings-lock-the-screen")),
        ];
        // Keys are given to one command each, so Softcore's rows are one each too.
        if shortcuts::editable() {
            rows = rows.into_iter().flat_map(|row| one_command_rows(row.0).unwrap_or_else(|| vec![row])).collect();
        }
        let cmds: Vec<&str> = rows.iter().map(|(cmd, _)| *cmd).collect();
        if simple && !shortcuts::any(&cmds) {
            return;
        }
        section(ui, "Keys", &mut |ui| {
            shortcuts::lead(ui, &cmds, t!("settings-bind-these-in-your-compositors-settings"));
            ui.add_space(6.0);
            for &(cmd, what) in &rows {
                shortcuts::row(ui, simple, what, cmd);
            }
        });
    }

    fn dock_page(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let knows_windows = knows_windows();
        section(ui, "Dock", &mut |ui| {
            controls::master(ui, &mut self.s.dock, t!("settings-show-the-dock"));
            controls::rule(ui);
            ui.add_enabled_ui(self.s.dock, |ui| {
                rivet_look::prefs::grid(ui, "shell-dock", |ui| {
                    if self.s.settings_simple {
                        ui.label(t!("settings-size"));
                        if let Some(i) = presets::row(ui, &presets::DOCK_SIZES, presets::dock_size(&self.s)) {
                            presets::set_dock_size(&mut self.s, i);
                        }
                    } else {
                        ui.label(t!("settings-icon-size"));
                        ui.add(egui::Slider::new(&mut self.s.dock_icon, 28.0..=80.0).step_by(2.0).suffix(format!(" {}", t!("settings-pt")))).accessible_name(t!("settings-icon-size"));
                    }
                    ui.end_row();
                    ui.label(t!("settings-hide"));
                    panel_editor::segmented(ui, &mut self.s.dock_hide, &[(DockHide::Never, t!("settings-never")), (DockHide::Auto, t!("settings-auto-hide")), (DockHide::Smart, t!("settings-smart-hide"))]);
                    ui.end_row();
                });
                hint(
                    ui,
                    match self.s.dock_hide {
                        DockHide::Never => "",
                        DockHide::Auto => t!("settings-the-dock-slides-away-until-you-move-the-pointer"),
                        DockHide::Smart => {
                            if knows_windows {
                                t!("settings-the-dock-shows-on-an-empty-workspace-and-slides")
                            } else {
                                t!("settings-smart-hide-needs-niri-hyprland-or-mango-here-it")
                            }
                        }
                    },
                );
                controls::rule(ui);
                ui.add_enabled_ui(self.s.dock_hide == DockHide::Never, |ui| {
                    controls::switch(ui, &mut self.s.dock_reserve, t!("settings-keep-windows-clear-of-the-dock"));
                });
                if knows_windows {
                    controls::switch(ui, &mut self.s.dock_running, t!("settings-a-dot-under-apps-with-windows-open"));
                    controls::switch(ui, &mut self.s.dock_open_apps, t!("settings-show-open-apps-that-arent-pinned"));
                    controls::switch(ui, &mut self.s.dock_places, t!("settings-downloads-and-trash-at-the-end"));
                }
            });
        });
        self.dock_look_section(ui);
        let pinned: Vec<(String, Option<DesktopApp>)> = self.s.dock_apps.iter().map(|id| (id.clone(), find_app(&self.apps, id).cloned())).collect();
        let icons: Vec<Option<egui::TextureHandle>> = pinned.iter().map(|(_, a)| a.as_ref().and_then(|a| self.app_texture(&ctx, a, 24.0))).collect();
        let mut op: Option<(usize, i32)> = None;
        let mut add: Option<String> = None;
        let candidates: Vec<(String, String)> = self
            .apps
            .iter()
            .filter(|a| !self.s.dock_apps.iter().any(|d| find_app(&self.apps, d).is_some_and(|x| x.id == a.id)))
            .filter(|a| self.add_filter.is_empty() || a.name.to_lowercase().contains(&self.add_filter.to_lowercase()))
            .take(200)
            .map(|a| (a.id.trim_end_matches(".desktop").to_string(), a.name.clone()))
            .collect();
        // A pinned Rivet app that isn't installed can be had from Rivet Manager, when that is.
        let shot = self.shot.is_some();
        let manager = shot || crate::browser::on_path("rivet-manager").is_some();
        section(ui, "Pinned apps", &mut |ui| {
            let n = pinned.len();
            for (i, (id, a)) in pinned.iter().enumerate() {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::hover());
                    if let Some(t) = &icons[i] {
                        ui.painter().image(t.id(), r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                    }
                    match a {
                        Some(a) => ui.label(&a.name),
                        None => {
                            let name = pin_name(id);
                            ui.label(egui::RichText::new(t!("settings-not-installed", name = name.as_str())).color(ui.visuals().weak_text_color()))
                        }
                    };
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        let wanted = a.is_none() && manager && rivet_app(id).is_some();
                        if rivet_look::widgets::trash_button(ui).tip(t!("settings-unpin")).clicked() {
                            op = Some((i, 0));
                        }
                        if rivet_look::widgets::arrow_button(ui, false, i + 1 < n).role(Role::Button, t!("settings-move-right")).on_hover_text(t!("settings-move-right-2")).clicked() {
                            op = Some((i, 1));
                        }
                        if rivet_look::widgets::arrow_button(ui, true, i > 0).role(Role::Button, t!("settings-move-left")).on_hover_text(t!("settings-move-left-2")).clicked() {
                            op = Some((i, -1));
                        }
                        if wanted {
                            ui.add_space(6.0);
                            if controls::button(ui, controls::Icon::Download, t!("settings-install-in-rivet-manager")).clicked() && !shot {
                                crate::sys::spawn("rivet-manager", &[]);
                            }
                        }
                    });
                });
            }
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                rivet_look::search::SearchBox::new(&mut self.add_filter, "shell-dock-add-filter", t!("settings-find-an-app-to-pin")).width(hint_width(ui, t!("settings-find-an-app-to-pin"))).show(ui);
                egui::ComboBox::from_id_salt("shell-dock-add")
                    .selected_text(t!("settings-pin"))
                    .width(220.0)
                    .height(360.0)
                    .show_ui(ui, |ui| {
                        for (id, name) in &candidates {
                            if ui.selectable_label(false, name).clicked() {
                                add = Some(id.clone());
                            }
                        }
                    })
                    .response
                    .accessible_name(t!("settings-pin-an-app"));
            });
        });
        if let Some((i, d)) = op {
            match d {
                0 => {
                    self.s.dock_apps.remove(i);
                }
                -1 => self.s.dock_apps.swap(i, i - 1),
                _ => self.s.dock_apps.swap(i, i + 1),
            }
        }
        if let Some(id) = add {
            self.s.dock_apps.push(id);
        }
    }

    /// The widgets on a board, by name.
    fn widget_names(&self, board: Board) -> String {
        let mut out: Vec<&str> = Vec::new();
        for w in self.s.widgets.iter().filter(|w| w.board == board) {
            if !out.contains(&w.kind.label()) {
                out.push(w.kind.label());
            }
        }
        if out.is_empty() { t!("settings-none-yet").to_string() } else { out.join(", ") }
    }

    fn widgets_page(&mut self, ui: &mut egui::Ui) {
        section(ui, "On the desktop", &mut |ui| {
            rivet_look::prefs::grid(ui, "shell-widgets", |ui| {
                ui.label(t!("settings-widgets"));
                ui.label(self.widget_names(Board::Desktop));
                ui.end_row();
                ui.label(t!("settings-side"));
                panel_editor::segmented(ui, &mut self.s.widget_side, &[(Side::Left, t!("settings-left")), (Side::Right, t!("settings-right"))]);
                ui.end_row();
            });
            ui.add_space(8.0);
            hint(ui, t!("settings-editing-shows-the-desktop-over-your-windows-drag"));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if controls::button(ui, controls::Icon::Out, t!("settings-edit-widgets")).clicked() {
                    self.board_ask = Some("widgets edit");
                }
                let moved = self.s.widgets.iter().any(|w| w.board == Board::Desktop && (w.at.is_some() || w.size.is_some()));
                if moved && controls::button(ui, controls::Icon::Reset, t!("settings-reset-positions")).on_hover_text(t!("settings-puts-the-widgets-back-at-their-own-sizes-on-the")).clicked() {
                    for w in self.s.widgets.iter_mut().filter(|w| w.board == Board::Desktop) {
                        (w.at, w.size) = (None, None);
                    }
                }
            });
        });
        // The weather's place and units are the person's, on the Profile page.
        if self.s.shows_weather() {
            if self.s.weather_at.is_none() {
                hint(ui, t!("settings-the-weather-widget-has-no-place-yet"));
                ui.add_space(4.0);
            }
            if controls::button(ui, controls::Icon::Forward, t!("settings-weather-place-and-units")).clicked() {
                self.page = Page::User;
                search::reveal(ui.ctx(), "Weather");
            }
        }
    }

    fn about_page(&mut self, ui: &mut egui::Ui) {
        prefs::about(ui, self.app_icon.as_ref(), "Rivet Shell", env!("CARGO_PKG_VERSION"), t!("settings-a-panel-dock-widgets-and-wallpaper-for-wayland-d"));
        let weak = ui.visuals().weak_text_color();
        let shot = self.shot.is_some();
        ui.vertical_centered(|ui| {
            ui.add_space(6.0);
            ui.hyperlink_to(t!("settings-about-docs"), "https://rivetsoft.github.io/docs/");
            ui.add_space(6.0);
            ui.hyperlink_to(t!("settings-about-report-a-problem"), concat!(env!("CARGO_PKG_REPOSITORY"), "/issues/new"));
            ui.add_space(18.0);
            for line in about_lines(shot) {
                ui.label(egui::RichText::new(line).color(weak));
            }
        });
    }
}

/// Under About's links: Softcore's version when it runs the session, then the system and its
/// kernel. Read once; screenshots show a sample, never this computer's.
fn about_lines(shot: bool) -> &'static [String] {
    static LINES: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    LINES.get_or_init(|| {
        let mut out = Vec::new();
        if softcore_page::available() {
            let version = if shot { Some("0.1.0".to_string()) } else { crate::softcore::ask(&["--version"]).ok().and_then(|v| v.lines().next().and_then(|l| l.split_whitespace().last()).map(str::to_string)) };
            if let Some(v) = version {
                out.push(format!("Softcore {v}")); // check-app: allow
            }
        }
        if shot {
            out.push("Fedora Linux 43 · 6.17.4".to_string()); // check-app: allow
            return out;
        }
        let release = std::fs::read_to_string("/etc/os-release").or_else(|_| std::fs::read_to_string("/usr/lib/os-release")).unwrap_or_default();
        let field = |k: &str| release.lines().find_map(|l| l.strip_prefix(k)).map(|v| v.trim().trim_matches('"').to_string()).unwrap_or_default();
        let system = [field("PRETTY_NAME="), field("NAME=")].into_iter().find(|s| !s.is_empty());
        let kernel = rivet_xdg::system::kernel_release();
        let line = [system, kernel].into_iter().flatten().collect::<Vec<_>>().join(" · ");
        if !line.is_empty() {
            out.push(line);
        }
        out
    })
}

/// The Rivet apps by their desktop ids, for naming one that isn't installed.
const RIVET_APPS: &[(&str, &str)] = &[
    ("rivet-files", "Rivet Files"),
    ("rivet-terminal", "Rivet Terminal"),
    ("rivet-edit", "Rivet Edit"),
    ("rivet-notes", "Rivet Notes"),
    ("rivet-ftp", "Rivet FTP"),
    ("rivet-snip", "Rivet Snip"),
    ("rivet-vice", "Rivet Vice"),
    ("rivet-cinema", "Rivet Cinema"),
    ("rivet-calendar", "Rivet Calendar"),
    ("rivet-color", "Rivet Color"),
    ("rivet-longshot", "Rivet Long Shot"),
    ("rivet-reader", "Rivet Reader"),
    ("rivet-manager", "Rivet Manager"),
];

/// A Rivet app's name from its desktop id.
fn rivet_app(id: &str) -> Option<&'static str> {
    let id = id.trim_end_matches(".desktop");
    RIVET_APPS.iter().find(|(i, _)| *i == id).map(|(_, name)| *name)
}

/// A name for a pinned app that isn't installed: a Rivet app's own, else the id's last part
/// with a capital ("org.mozilla.firefox" is Firefox).
fn pin_name(id: &str) -> String {
    if let Some(name) = rivet_app(id) {
        return name.to_string();
    }
    let last = id.trim_end_matches(".desktop").rsplit('.').next().unwrap_or(id);
    let mut c = last.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_else(|| id.to_string())
}

/// What the file picker was asked for.
enum Want {
    Wallpaper,
    WallpaperFolder,
    Face,
    /// A color profile for a screen.
    Profile(String),
    LauncherIcon,
    RivetIcon,
    /// A certificate or key for the Wi-Fi network being typed in (which of the three).
    NetFile(u8),
    /// A WireGuard or OpenVPN file to import.
    VpnFile,
    /// A file to send to a Bluetooth device (its address).
    BtFile(String),
    /// A folder for the launcher to find files in, or (true) to leave out.
    FindFolder(bool),
    /// A folder for a plugin's setting: the plugin and the key.
    PluginFolder(String, String),
    /// Where to export a profile, and a profile to import.
    ExportProfile,
    ImportProfile,
}

impl SettingsApp {
    /// What the file picker answered.
    fn chosen(&mut self, ctx: &egui::Context, want: Want, paths: Vec<PathBuf>) {
        let Some(p) = paths.into_iter().next() else { return };
        match want {
            Want::Wallpaper => self.set_wall(p.to_string_lossy().into_owned()),
            Want::WallpaperFolder => self.set_wall_dir(&p),
            Want::Face => {
                self.user.said = crate::user::set_face(&p).err().map(|e| t!("settings-that-picture-couldnt-be-used", e = e.to_string()));
                if self.user.said.is_none() {
                    self.share_picture(ctx);
                }
            }
            Want::Profile(screen) => self.chose_profile(&screen, &p),
            Want::LauncherIcon => self.s.launcher_custom = p.to_string_lossy().into_owned(),
            Want::RivetIcon => self.s.appmenu_custom = p.to_string_lossy().into_owned(),
            Want::NetFile(which) => self.net.chose(which, &p),
            Want::VpnFile => self.import_vpn(ctx, p),
            Want::BtFile(mac) => self.conn.send_file(mac, p),
            Want::FindFolder(out) => {
                let (list, dir) = (if out { &mut self.s.find_excluded } else { &mut self.s.find_folders }, p.to_string_lossy().into_owned());
                if !list.contains(&dir) {
                    list.push(dir);
                }
            }
            Want::PluginFolder(id, key) => self.s.set_plugin(&id, &key, &p.to_string_lossy()),
            Want::ExportProfile => self.export_profile(ctx, p),
            Want::ImportProfile => self.import_profile(ctx, p),
        }
    }
}

/// A search box as wide as its hint needs, and never narrower than usual.
fn hint_width(ui: &egui::Ui, hint: &str) -> f32 {
    200f32.max(ui.painter().layout_no_wrap(hint.to_string(), rivet_look::fonts::ui_font(13.5), egui::Color32::WHITE).size().x + 48.0)
}

#[cfg(test)]
mod i18n_words {
    use super::{nav, presets, search};

    /// Settings' words kept in English in tables and `section` calls (search matches the English
    /// too) are shown by an id made from the English; each must be in the catalog.
    #[test]
    fn tables_have_their_words() {
        let mut missing = Vec::new();
        let mut want = |prefix: &str, en: &str| {
            let id = if prefix == "find-words" { format!("find-{}-words", rivet_i18n::slug(en.split('|').next().unwrap_or(""))) } else { format!("{prefix}-{}", rivet_i18n::slug(en)) };
            let en = if prefix == "find-words" { en.split_once('|').map_or("", |x| x.1) } else { en };
            let name = crate::I18N.english(&id).is_none() && crate::i18n_tests::NAMES.contains(&en);
            if !en.is_empty() && !name && crate::I18N.english(&id) != Some(en) {
                missing.push(format!("{id} = {en}"));
            }
        };
        for (group, _) in nav::GROUPS {
            if *group != "Rivetsoft" {
                want("nav", group);
            }
        }
        let lists: &[&[&str]] = &[
            &presets::PANEL_LOOKS,
            &presets::PANEL_COLORS,
            &presets::OUTLINES,
            &presets::WINDOWS,
            &presets::COLOR_STYLES,
            &presets::SURFACES,
            &presets::GLASSES,
            &presets::PANEL_SIZES,
            &presets::LENGTHS,
            &presets::TIMINGS,
            &presets::LOCK_SHOWS,
            &presets::LOCK_WALLS,
            &presets::WALL_SPEEDS,
            &presets::DOCK_SIZES,
            &presets::LAUNCH_SIZES,
            &presets::NOTE_STAYS,
            &presets::ACCENT_SHADES,
            &presets::WINDOW_SHADES,
        ];
        for choice in lists.iter().flat_map(|l| l.iter()) {
            want("preset", choice);
        }
        for p in presets::SOFTCORE {
            want("preset", p.label);
            for (choice, _) in p.choices {
                want("preset", choice);
            }
        }
        for e in search::INDEX {
            want("section", e.section);
            want("find", e.title);
            want("find-words", &format!("{}|{}", e.title, e.words));
        }
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
        let files = std::fs::read_dir(format!("{dir}/settings_app")).unwrap().flatten().map(|f| f.path()).chain([std::path::PathBuf::from(format!("{dir}/settings_app.rs"))]);
        for f in files {
            let text = std::fs::read_to_string(&f).unwrap();
            for part in text.split("section(ui, \"").skip(1) {
                want("section", &part[..part.find('"').unwrap()]);
            }
        }
        assert_eq!(missing, Vec::<String>::new());
    }
}

#[cfg(test)]
mod empty_cards {
    use std::cell::RefCell;

    use super::{Page, SettingsApp, inputs, search, softcore_page};
    use crate::devices::Plugged;
    use eframe::egui;

    thread_local! {
        static EMPTY: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
        static DRAWN: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    /// Note a card drawn, and whether its body took no room worth a row.
    pub(super) fn note(ui: &egui::Ui, title: &str) {
        DRAWN.with_borrow_mut(|d| d.push(title.to_string()));
        if ui.min_rect().height() < 12.0 {
            EMPTY.with_borrow_mut(|e| e.push(title.to_string()));
        }
    }

    /// Every page in Simple and Advanced: with all of Softcore's settings, with those of
    /// Softcore 0.10, and under another compositor, with every kind of device, a touchscreen
    /// alone, a pen tablet alone and none.
    /// Search finds no card that isn't drawn, too. It runs in a process of its own: drawing the
    /// pages turns on the shell's checks-only switches (no saving, sample settings), which the
    /// other tests running beside it mustn't see.
    #[test]
    fn no_page_has_an_empty_card() {
        if std::env::var_os("RIVET_SHELL_EMPTY_CARDS").is_none() {
            let out = std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact", "settings_app::empty_cards::no_page_has_an_empty_card", "--nocapture"]).env("RIVET_SHELL_EMPTY_CARDS", "1").output().unwrap();
            assert!(out.status.success(), "{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
            assert!(String::from_utf8_lossy(&out.stdout).contains("1 passed"), "the test didn't run in its own process");
            return;
        }
        let all = crate::softcore::sample();
        let mut old = all.clone();
        old.settings.retain(|s| ["tap_to_click", "natural_scroll", "gestures", "gesture_up_down", "gesture_speed", "touch_gestures"].contains(&s.key.as_str()) || !inputs::ALL_KEYS.contains(&s.key.as_str()));
        let none = Plugged::default();
        let every = Plugged { touchpad: true, touchscreen: true, tablet: true };
        let touchscreen = Plugged { touchscreen: true, ..none };
        let tablet = Plugged { tablet: true, ..none };
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let mut app = SettingsApp::new(&cc, Some(std::env::temp_dir().join("rivet-shell-empty-cards.png")));
        let mut wrong = Vec::new();
        for (softcore, state) in [("all", Some(&all)), ("0.10", Some(&old)), ("another compositor", None)] {
            for found in [every, touchscreen, tablet, none] {
                softcore_page::pretend(state.cloned());
                inputs::PRETEND_PLUGGED.set(Some(found));
                for simple in [true, false] {
                    app.s.settings_simple = simple;
                    for page in Page::ALL {
                        app.page = page;
                        // Twice: grids and lists settle on the second frame.
                        for _ in 0..2 {
                            EMPTY.with_borrow_mut(Vec::clear);
                            DRAWN.with_borrow_mut(Vec::clear);
                            let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 20000.0))), ..Default::default() };
                            ctx.run_ui(raw, |ui| app.draw_page(ui, ui.visuals().selection.bg_fill)).textures_delta.clear();
                        }
                        let view = if simple { "Simple" } else { "Advanced" };
                        for title in EMPTY.with_borrow(Clone::clone) {
                            wrong.push(format!("{} / {title}: Softcore {softcore}, {view}, {found:?}", page.english()));
                        }
                        // Every Input card search offers is one the page drew.
                        if matches!(page, Page::Mouse | Page::Touchpad | Page::PenTouch) {
                            let drawn = DRAWN.with_borrow(Clone::clone);
                            for en in search::INDEX.iter().filter(|en| en.page == page && !en.section.is_empty()) {
                                let offered = page.shown() && search::find(en.title).iter().any(|hit| hit.page == en.page && hit.section == en.section && hit.title == en.title);
                                if offered && !drawn.iter().any(|d| d == en.section) {
                                    wrong.push(format!("search offers {} / {} but it isn't drawn: Softcore {softcore}, {view}, {found:?}", page.english(), en.section));
                                }
                            }
                        }
                    }
                }
                let listed = |p: Page| p.shown();
                let new = softcore == "all";
                let pen = found.touchscreen || (found.tablet && new);
                assert_eq!((listed(Page::Mouse), listed(Page::Touchpad), listed(Page::PenTouch)), (new, state.is_some() && found.touchpad, state.is_some() && pen), "Softcore {softcore}, {found:?}");
            }
        }
        assert_eq!(wrong, Vec::<String>::new());
    }
}
