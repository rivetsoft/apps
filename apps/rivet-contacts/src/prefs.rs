//! Preferences, drawn by `rivet_look::prefs` as in Rivet Mail and Rivet Calendar: Appearance and
//! Keyboard, then About apart at the bottom.

use eframe::egui::{self, Vec2};
use rivet_look::prefs::{self, card};
use rivet_look::windows::WinState;

use crate::app::ContactsApp;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Page {
    #[default]
    Appearance,
    Keyboard,
    About,
}

impl Page {
    pub const ALL: &[Page] = &[Page::Appearance, Page::Keyboard, Page::About];

    fn label(self) -> &'static str {
        match self {
            Page::Appearance => "Appearance",
            Page::Keyboard => "Keyboard",
            Page::About => "About",
        }
    }

    fn about(self) -> &'static str {
        match self {
            Page::Appearance => "Colors, style and text size",
            Page::Keyboard => "Keys and what they do",
            Page::About => "",
        }
    }

    fn icons(self) -> &'static [&'static str] {
        match self {
            Page::Appearance => &["preferences-desktop-appearance-symbolic", "applications-graphics-symbolic"],
            Page::Keyboard => &["preferences-desktop-keyboard-shortcuts-symbolic", "input-keyboard-symbolic"],
            Page::About => &["help-about-symbolic", "dialog-information-symbolic"],
        }
    }

    /// The page RIVET_CONTACTS_PREFS names in screenshot runs: appearance, keyboard or about.
    pub fn from_name(n: &str) -> Page {
        Page::ALL.iter().copied().find(|p| p.label().eq_ignore_ascii_case(n)).unwrap_or_default()
    }
}

/// The keys, for the Keyboard page. Keep it in step with `ContactsApp::keys` and the menus.
const KEYS: &[(&str, &str)] = &[("New contact", "Ctrl+N"), ("Next contact", "Down or J"), ("Previous contact", "Up or K"), ("Clear the search, or go back to the list", "Esc"), ("Show or hide the menu bar", "Ctrl+M"), ("Preferences", "Ctrl+,"), ("Quit", "Ctrl+Q")];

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
        Prefs { open: false, page: Page::default(), win: WinState::new(48, Vec2::new(720.0, 540.0)), icon: None }
    }
}

impl ContactsApp {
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
        let app_icon = self.prefs.icon.get_or_insert_with(|| rivet_look::icons::svg_texture(ctx, "rivet-contacts-icon", crate::app::ICON_SVG, 192)).clone();
        let palette = self.look.palette().cloned();
        let before = self.s.clone();
        let mut win = std::mem::replace(&mut self.prefs.win, WinState::new(48, Vec2::ZERO));
        let shown = prefs::show(ctx, &mut win, &tabs, Page::ALL.iter().position(|p| *p == page).unwrap_or(0), page != Page::About, |ui| match page {
            Page::Appearance => {
                prefs::appearance(ui, palette.as_ref(), &mut self.s.look);
            }
            Page::Keyboard => card(ui, "Keys", |ui| prefs::keys(ui, "contacts-keys", KEYS)),
            Page::About => prefs::about(ui, app_icon.as_ref(), "Rivet Contacts", env!("CARGO_PKG_VERSION"), "People you write to and meet, in address books on this computer"),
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
