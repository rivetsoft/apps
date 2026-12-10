//! Preferences, drawn by `rivet_look::prefs` as in every app: General, Appearance and Keyboard,
//! then About apart at the bottom.

use eframe::egui::{self, Vec2};
use rivet_look::prefs::{self, card};
use rivet_look::widgets;
use rivet_look::windows::WinState;

use crate::gui::DocsApp;
use crate::settings::DarkPages;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Page {
    #[default]
    General,
    Appearance,
    Keyboard,
    About,
}

impl Page {
    pub const ALL: &[Page] = &[Page::General, Page::Appearance, Page::Keyboard, Page::About];

    fn label(self) -> &'static str {
        match self {
            Page::General => "General",
            Page::Appearance => "Appearance",
            Page::Keyboard => "Keyboard",
            Page::About => "About",
        }
    }

    fn about(self) -> &'static str {
        match self {
            Page::General => "How Rivet Reader shows documents",
            Page::Appearance => "Colors, style and text size",
            Page::Keyboard => "Keys and what they do",
            Page::About => "",
        }
    }

    fn icons(self) -> &'static [&'static str] {
        match self {
            Page::General => &["preferences-system-symbolic", "emblem-system-symbolic"],
            Page::Appearance => &["preferences-desktop-appearance-symbolic", "applications-graphics-symbolic"],
            Page::Keyboard => &["preferences-desktop-keyboard-shortcuts-symbolic", "input-keyboard-symbolic"],
            Page::About => &["help-about-symbolic", "dialog-information-symbolic"],
        }
    }

    /// The page RIVET_READER_PREFS names in screenshot runs.
    pub fn from_name(n: &str) -> Page {
        Page::ALL.iter().copied().find(|p| p.label().eq_ignore_ascii_case(n)).unwrap_or_default()
    }
}

/// The keys, for the Keyboard page. Keep it in step with `DocsApp::shortcuts` and the menus.
const KEYS: &[(&str, &str)] = &[
    ("Open a document", "Ctrl+O"),
    ("Print", "Ctrl+P"),
    ("Properties", "Alt+Enter"),
    ("Find in the document", "Ctrl+F"),
    ("Next and previous match", "Enter, Shift+Enter"),
    ("Copy the selected text", "Ctrl+C"),
    ("Select the page's text", "Ctrl+A"),
    ("First and last page", "Home, End"),
    ("Next and previous page", "Right, Left"),
    ("Scroll a screen", "Page Down, Page Up"),
    ("Back", "Alt+Left"),
    ("Zoom in and out", "Ctrl+Plus, Ctrl+Minus"),
    ("Fit width", "Ctrl+0"),
    ("Actual size", "Ctrl+1"),
    ("Fit page", "Ctrl+2"),
    ("Rotate right and left", "Ctrl+R, Ctrl+Shift+R"),
    ("Show or hide the sidebar", "F9"),
    ("Quick Actions", "Ctrl+Shift+P"),
    ("Show or hide the menu bar", "Ctrl+M"),
    ("Preferences", "Ctrl+,"),
    ("Quit", "Ctrl+Q"),
];

/// Whether Preferences is open, on which page, and its window.
pub struct Prefs {
    pub open: bool,
    pub page: Page,
    win: WinState,
    /// The app's icon for the About page, made the first time it's shown.
    icon: Option<Option<egui::TextureHandle>>,
}

impl Prefs {
    pub fn new() -> Prefs {
        Prefs { open: false, page: Page::default(), win: WinState::new(52, Vec2::new(720.0, 540.0)), icon: None }
    }
}

impl DocsApp {
    pub fn open_prefs(&mut self, page: Page) {
        self.prefs.open = true;
        self.prefs.page = page;
    }

    pub fn prefs_window(&mut self, ctx: &egui::Context) {
        if !self.prefs.open {
            return;
        }
        let icons: Vec<Option<egui::TextureHandle>> = Page::ALL.iter().map(|p| self.icons.symbol(ctx, p.icons(), 16.0)).collect();
        let tabs: Vec<prefs::Tab> = Page::ALL.iter().zip(&icons).map(|(p, icon)| prefs::Tab::new(p.label(), icon.as_ref()).about(p.about()).apart(*p == Page::About)).collect();
        let page = self.prefs.page;
        let app_icon = self.prefs.icon.get_or_insert_with(|| rivet_look::icons::svg_texture(ctx, "rivet-reader-icon", crate::gui::ICON_SVG, 192)).clone();
        let palette = self.look.palette().cloned();
        let before = self.settings.clone();
        let mut win = std::mem::replace(&mut self.prefs.win, WinState::new(52, Vec2::ZERO));
        let s = &mut self.settings;
        let shown = prefs::show(ctx, &mut win, &tabs, Page::ALL.iter().position(|p| *p == page).unwrap_or(0), page != Page::About, |ui| match page {
            Page::General => {
                card(ui, "Pages", |ui| {
                    ui.label("Dark pages");
                    widgets::segmented(ui, &mut s.dark_pages, &[(DarkPages::Auto, "With the Desktop"), (DarkPages::On, "Always"), (DarkPages::Off, "Never")]);
                    ui.add_space(6.0);
                    let mut single = !s.continuous;
                    if ui.checkbox(&mut single, "Show one page at a time").changed() {
                        s.continuous = !single;
                    }
                });
                card(ui, "Window", |ui| {
                    ui.checkbox(&mut s.show_menubar, "Show the menu bar");
                    ui.checkbox(&mut s.show_statusbar, "Show the status bar");
                });
            }
            Page::Appearance => {
                prefs::appearance(ui, palette.as_ref(), &mut s.look);
            }
            Page::Keyboard => card(ui, "Keys", |ui| prefs::keys(ui, "reader-keys", KEYS)),
            Page::About => prefs::about(ui, app_icon.as_ref(), "Rivet Reader", env!("CARGO_PKG_VERSION"), "Read PDFs and comics."),
        });
        self.prefs.win = win;
        if let Some(i) = shown.picked {
            self.prefs.page = Page::ALL[i];
        }
        if !shown.open {
            self.prefs.open = false;
        }
        if self.settings != before {
            if self.settings.continuous != before.continuous {
                self.set_continuous(self.settings.continuous);
            }
            self.save_settings();
        }
    }
}
