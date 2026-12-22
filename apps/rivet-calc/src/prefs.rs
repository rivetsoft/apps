//! Preferences, drawn by `rivet_look::prefs` as in every app: General (this app's own settings),
//! Appearance, AI Tools and Keyboard, then About apart at the bottom. To add a page: a `Page` variant, and
//! its line in `ALL`, `label`, `about`, `icons` and the `match page` in `App::prefs_window`.

use eframe::egui::{self, Vec2};
use rivet_look::prefs::{self, card};
use rivet_look::windows::WinState;

use crate::app::App;
use crate::calc::decimal::Angle;
use crate::settings::{MAX_PLACES, Mode, Settings};

fn general(ui: &mut egui::Ui, s: &mut Settings) {
    card(ui, "Calculator", |ui| {
        prefs::grid(ui, "calc-general", |ui| {
            ui.label("Mode");
            rivet_look::widgets::segmented(ui, &mut s.mode, &Mode::ALL.map(|m| (m, m.label())));
            ui.end_row();
            ui.label("Angles");
            rivet_look::widgets::segmented(ui, &mut s.angle, &[(Angle::Degrees, "Degrees"), (Angle::Radians, "Radians")]);
            ui.end_row();
        });
    });
    card(ui, "Answers", |ui| {
        prefs::grid(ui, "calc-answers", |ui| {
            ui.label("Decimal places");
            let places = |p: Option<u32>| p.map_or_else(|| "Automatic".to_string(), |p| p.to_string());
            rivet_look::widgets::choice(ui, "calc-places", places(s.places), 130.0, 28.0, |ui| {
                for p in std::iter::once(None).chain((0..=MAX_PLACES).map(Some)) {
                    ui.selectable_value(&mut s.places, p, places(p));
                }
            });
            ui.end_row();
        });
        ui.checkbox(&mut s.separators, "Separate thousands with commas");
    });
    card(ui, "History", |ui| {
        prefs::grid(ui, "calc-history", |ui| {
            ui.label("Calculations kept");
            let kept = |n: u32| if n == 0 { "None".to_string() } else { n.to_string() };
            rivet_look::widgets::choice(ui, "calc-kept", kept(s.history), 130.0, 28.0, |ui| {
                for n in [0, 50, 200, 1000] {
                    ui.selectable_value(&mut s.history, n, kept(n));
                }
            });
            ui.end_row();
        });
    });
    card(ui, "Window", |ui| {
        ui.checkbox(&mut s.show_sidebar, "Show the sidebar");
    });
}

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

    /// The line under the page's title: one short sentence, sentence case.
    fn about(self) -> &'static str {
        match self {
            Page::General => "How Rivet Calc behaves",
            Page::Appearance => "Colors, style and text size",
            Page::Tools => "What AI assistants can use, and when they ask",
            Page::Keyboard => "Keys and what they do",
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

    /// The page RIVET_CALC_PREFS names in screenshot runs.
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
            Page::General => general(ui, &mut self.s),
            Page::Appearance => {
                prefs::appearance(ui, palette.as_ref(), &mut self.s.look);
            }
            Page::Tools => {
                prefs::tools(ui, "Rivet Calc", "calc", &crate::mcp::tools(), &mut self.s.ai);
            }
            Page::Keyboard => {
                rivet_look::keys::page(ui, "calc-keys", &mut self.s.keys, crate::keys::FIXED);
            }
            Page::About => prefs::about(ui, app_icon.as_ref(), "Rivet Calc", env!("CARGO_PKG_VERSION"), "A calculator with standard, scientific and programmer modes, and a history of your calculations."),
        });
        self.prefs.win = win;
        if let Some(i) = shown.picked {
            self.prefs.page = Page::ALL[i];
        }
        if !shown.open {
            self.prefs.open = false;
        }
        if self.s != before {
            if self.s.mode != before.mode {
                self.mode_changed(before.mode);
            }
            if self.s.history != before.history {
                self.keep_history();
            }
            self.s.save();
        }
    }
}
