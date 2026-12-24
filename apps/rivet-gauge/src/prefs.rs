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

    fn label(self) -> &'static str {
        match self {
            Page::General => t!("page-general"),
            Page::Appearance => t!("page-appearance"),
            Page::Tools => t!("page-tools"),
            Page::Keyboard => t!("page-keyboard"),
            Page::About => t!("page-about"),
        }
    }

    /// The line under the page's title: one short sentence, sentence case.
    fn about(self) -> &'static str {
        match self {
            Page::General => t!("page-general-about"),
            Page::Appearance => t!("page-appearance-about"),
            Page::Tools => t!("page-tools-about"),
            Page::Keyboard => t!("page-keyboard-about"),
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

    /// The page RIVET_GAUGE_PREFS names in screenshot runs.
    pub fn from_name(n: &str) -> Page {
        match n.to_ascii_lowercase().as_str() {
            "appearance" => Page::Appearance,
            "tools" | "ai tools" => Page::Tools,
            "keyboard" => Page::Keyboard,
            "about" => Page::About,
            _ => Page::General,
        }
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
                card(ui, t!("prefs-readings"), |ui| {
                    prefs::grid(ui, "gauge-general", |ui| {
                        ui.label(t!("prefs-every"));
                        let mut every = self.s.every;
                        let words = |n: u32| t!("prefs-seconds", count = n);
                        egui::ComboBox::from_id_salt("gauge-every").selected_text(words(every)).show_ui(ui, |ui| {
                            for n in crate::settings::EVERY {
                                ui.selectable_value(&mut every, n, words(n));
                            }
                        });
                        self.s.every = every;
                        ui.end_row();
                    });
                    ui.checkbox(&mut self.s.everyone, t!("prefs-everyone"));
                    ui.checkbox(&mut self.s.tree, t!("prefs-tree"));
                    ui.checkbox(&mut self.s.ask_first, t!("prefs-ask-first"));
                });
                ui.add_space(12.0);
                card(ui, t!("prefs-window"), |ui| {
                    ui.checkbox(&mut self.s.show_sidebar, t!("prefs-sidebar"));
                });
            }
            Page::Appearance => {
                prefs::appearance(ui, palette.as_ref(), &mut self.s.look);
            }
            Page::Tools => {
                prefs::tools(ui, "Rivet Gauge", "gauge", &crate::mcp::tools(), &mut self.s.ai);
            }
            Page::Keyboard => {
                rivet_look::keys::page(ui, "gauge-keys", &mut self.s.keys, crate::keys::FIXED);
            }
            Page::About => prefs::about(ui, app_icon.as_ref(), "Rivet Gauge", env!("CARGO_PKG_VERSION"), t!("about-line")),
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
