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
    Tools,
    Keyboard,
    About,
}

impl Page {
    pub const ALL: &[Page] = &[Page::General, Page::Appearance, Page::Tools, Page::Keyboard, Page::About];

    fn label(self) -> &'static str {
        match self {
            Page::General => "General",
            Page::Appearance => "Appearance",
            Page::Tools => "AI Tools",
            Page::Keyboard => "Keyboard",
            Page::About => "About",
        }
    }

    /// Its name in the person's language.
    fn words(self) -> &'static str {
        prefs::standard_page(self.label())
    }

    fn about(self) -> &'static str {
        match self {
            Page::General => crate::t!("prefs-general-about"),
            Page::Appearance => crate::t!("prefs-appearance-about"),
            Page::Tools => crate::t!("prefs-tools-about"),
            Page::Keyboard => crate::t!("prefs-keyboard-about"),
            Page::About => "",
        }
    }

    fn icons(self) -> &'static [&'static str] {
        match self {
            Page::General => &["preferences-system-symbolic", "emblem-system-symbolic"],
            Page::Appearance => &["preferences-desktop-appearance-symbolic", "applications-graphics-symbolic"],
            Page::Tools => &["system-run-symbolic", "applications-system-symbolic"],
            Page::Keyboard => &["preferences-desktop-keyboard-shortcuts-symbolic", "input-keyboard-symbolic"],
            Page::About => &["help-about-symbolic", "dialog-information-symbolic"],
        }
    }

    /// The page RIVET_READER_PREFS names in screenshot runs.
    pub fn from_name(n: &str) -> Page {
        Page::ALL.iter().copied().find(|p| p.label().eq_ignore_ascii_case(n)).unwrap_or_default()
    }
}

/// Whether Preferences is open, on which page, and its window.
pub struct Prefs {
    pub open: bool,
    pub page: Page,
    win: WinState,
}

impl Prefs {
    pub fn new() -> Prefs {
        Prefs { open: false, page: Page::default(), win: WinState::new(52, Vec2::new(720.0, 540.0)) }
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
        let tabs: Vec<prefs::Tab> = Page::ALL.iter().zip(&icons).map(|(p, icon)| prefs::Tab::new(p.words(), icon.as_ref()).about(p.about()).apart(*p == Page::About)).collect();
        let page = self.prefs.page;
        let app_icon = rivet_look::app_icon::texture(ctx, &crate::gui::ICON, 192);
        let palette = self.look.palette().cloned();
        let before = self.settings.clone();
        let mut win = std::mem::replace(&mut self.prefs.win, WinState::new(52, Vec2::ZERO));
        let s = &mut self.settings;
        let shown = prefs::show(ctx, &mut win, &tabs, Page::ALL.iter().position(|p| *p == page).unwrap_or(0), page != Page::About, |ui| match page {
            Page::General => {
                card(ui, crate::t!("prefs-pages"), |ui| {
                    ui.label(crate::t!("prefs-dark-pages"));
                    widgets::segmented(ui, &mut s.dark_pages, &[(DarkPages::Auto, crate::t!("dark-with-desktop")), (DarkPages::On, crate::t!("dark-always")), (DarkPages::Off, crate::t!("dark-never"))]);
                    ui.add_space(6.0);
                    let mut single = !s.continuous;
                    if ui.checkbox(&mut single, crate::t!("prefs-single")).changed() {
                        s.continuous = !single;
                    }
                });
                card(ui, crate::t!("prefs-window"), |ui| {
                    ui.checkbox(&mut s.show_menubar, crate::t!("prefs-menubar"));
                    ui.checkbox(&mut s.show_statusbar, crate::t!("prefs-statusbar"));
                });
            }
            Page::Appearance => {
                prefs::appearance(ui, palette.as_ref(), &mut s.look);
            }
            Page::Tools => {
                prefs::tools(ui, "Rivet Reader", "reader", &crate::mcp::tools(), &mut s.ai);
            }
            Page::Keyboard => {
                rivet_look::keys::page(ui, "reader-keys", &mut s.keys, crate::keys::FIXED);
            }
            Page::About => prefs::about(ui, app_icon.as_ref(), "Rivet Reader", env!("CARGO_PKG_VERSION"), crate::t!("about-line")),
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
