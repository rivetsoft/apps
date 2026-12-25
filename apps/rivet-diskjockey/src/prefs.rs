//! Preferences, drawn by `rivet_look::prefs` as in every app: General (this app's own settings),
//! Appearance, AI Tools and Keyboard, then About apart at the bottom. To add a page: a `Page` variant, and
//! its line in `ALL`, `label`, `about`, `icons` and the `match page` in `App::prefs_window`.

use eframe::egui::{self, Vec2};
use rivet_i18n::t;
use rivet_look::prefs::{self, card};
use rivet_look::windows::WinState;

use crate::app::App;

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

    /// The page's name in English, which the screenshot variable uses.
    fn english(self) -> &'static str {
        match self {
            Page::General => "General",
            Page::Appearance => "Appearance",
            Page::Tools => "AI Tools",
            Page::Keyboard => "Keyboard",
            Page::About => "About",
        }
    }

    fn label(self) -> &'static str {
        prefs::standard_page(self.english())
    }

    /// The line under the page's title: one short sentence, sentence case.
    fn about(self) -> &'static str {
        match self {
            Page::General => t!("prefs-general-about"),
            Page::Appearance => t!("prefs-appearance-about"),
            Page::Tools => t!("prefs-tools-about"),
            Page::Keyboard => t!("prefs-keyboard-about"),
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

    /// The page RIVET_DISKJOCKEY_PREFS names in screenshot runs.
    pub fn from_name(n: &str) -> Page {
        Page::ALL.iter().copied().find(|p| p.english().eq_ignore_ascii_case(n)).unwrap_or_default()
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
        Prefs { open: false, page: Page::default(), win: WinState::new(48, Vec2::new(720.0, 540.0)) }
    }
}

impl App {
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
        let app_icon = rivet_look::app_icon::texture(ctx, &crate::ICON, 192);
        let palette = self.look.palette().cloned();
        let before = self.s.clone();
        let mut win = std::mem::replace(&mut self.prefs.win, WinState::new(48, Vec2::ZERO));
        let shown = prefs::show(ctx, &mut win, &tabs, Page::ALL.iter().position(|p| *p == page).unwrap_or(0), page != Page::About, |ui| match page {
            Page::General => {
                card(ui, t!("prefs-writing"), |ui| {
                    ui.checkbox(&mut self.s.verify, t!("write-verify"));
                });
                card(ui, t!("prefs-window"), |ui| {
                    ui.checkbox(&mut self.s.show_sidebar, t!("prefs-sidebar"));
                });
            }
            Page::Appearance => {
                prefs::appearance(ui, palette.as_ref(), &mut self.s.look);
            }
            Page::Tools => {
                prefs::tools(ui, "Rivet Disk Jockey", "diskjockey", &crate::mcp::tools(), &mut self.s.ai);
            }
            Page::Keyboard => {
                rivet_look::keys::page(ui, "diskjockey-keys", &mut self.s.keys, crate::keys::FIXED);
            }
            Page::About => prefs::about(ui, app_icon.as_ref(), "Rivet Disk Jockey", env!("CARGO_PKG_VERSION"), t!("about-line")),
        });
        self.prefs.win = win;
        if let Some(i) = shown.picked {
            self.prefs.page = Page::ALL[i];
        }
        if !shown.open {
            self.prefs.open = false;
        }
        if self.s != before {
            self.s.save();
        }
    }
}
