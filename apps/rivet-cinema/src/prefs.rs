//! Preferences, drawn by `rivet_look::prefs` as in every app: Playback, Audio and subtitles,
//! Appearance and Keyboard, then About apart at the bottom.

use eframe::egui::{self, Vec2};
use rivet_look::prefs::{self, card};
use rivet_look::windows::WinState;

use crate::gui::PlayApp;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Page {
    #[default]
    Playback,
    Tracks,
    Appearance,
    Tools,
    Keyboard,
    About,
}

impl Page {
    pub const ALL: &[Page] = &[Page::Playback, Page::Tracks, Page::Appearance, Page::Tools, Page::Keyboard, Page::About];

    fn label(self) -> &'static str {
        match self {
            Page::Playback => "Playback",
            Page::Tracks => "Audio and subtitles",
            Page::Appearance => "Appearance",
            Page::Tools => "AI Tools",
            Page::Keyboard => "Keyboard",
            Page::About => "About",
        }
    }

    /// Its name in the person's language.
    fn words(self) -> &'static str {
        match self {
            Page::Playback => crate::t!("prefs-playback"),
            Page::Tracks => crate::t!("prefs-tracks"),
            p => prefs::standard_page(p.label()),
        }
    }

    /// What the page is for, under its title.
    fn about(self) -> &'static str {
        match self {
            Page::Playback => crate::t!("prefs-playback-about"),
            Page::Tracks => crate::t!("prefs-tracks-about"),
            Page::Appearance => crate::t!("prefs-appearance-about"),
            Page::Tools => crate::t!("prefs-tools-about"),
            Page::Keyboard => crate::t!("prefs-keyboard-about"),
            Page::About => "",
        }
    }

    fn icons(self) -> &'static [&'static str] {
        match self {
            Page::Playback => &["media-playback-start-symbolic", "applications-multimedia-symbolic"],
            Page::Tracks => &["media-view-subtitles-symbolic", "audio-volume-high-symbolic"],
            Page::Appearance => &["preferences-desktop-appearance-symbolic", "applications-graphics-symbolic"],
            Page::Tools => &["system-run-symbolic", "applications-system-symbolic"],
            Page::Keyboard => &["preferences-desktop-keyboard-shortcuts-symbolic", "input-keyboard-symbolic"],
            Page::About => &["help-about-symbolic", "dialog-information-symbolic"],
        }
    }

    /// The page RIVET_CINEMA_PREFS names in screenshot runs ("tracks" for Audio and subtitles).
    pub fn from_name(n: &str) -> Page {
        if n.eq_ignore_ascii_case("tracks") {
            return Page::Tracks;
        }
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
        Prefs { open: false, page: Page::default(), win: WinState::new(91, Vec2::new(720.0, 540.0)) }
    }
}

impl PlayApp {
    pub fn open_prefs(&mut self, page: Page) {
        self.prefs.open = true;
        self.prefs.page = page;
    }

    pub fn prefs_window(&mut self, ctx: &egui::Context) {
        if !self.prefs.open {
            return;
        }
        let before = self.settings.clone();
        let weak = ctx.global_style().visuals.weak_text_color();
        let icons: Vec<Option<egui::TextureHandle>> = Page::ALL.iter().map(|p| self.icons.symbol(ctx, p.icons(), 16.0)).collect();
        let tabs: Vec<prefs::Tab> = Page::ALL.iter().zip(&icons).map(|(p, icon)| prefs::Tab::new(p.words(), icon.as_ref()).about(p.about()).apart(*p == Page::About)).collect();
        let page = self.prefs.page;
        let app_icon = rivet_look::app_icon::texture(ctx, &crate::gui::ICON, 192);
        let palette = self.look.palette().cloned();
        let mut win = std::mem::replace(&mut self.prefs.win, WinState::new(91, Vec2::ZERO));
        let s = &mut self.settings;
        let hint = |ui: &mut egui::Ui, text: &str| {
            ui.label(egui::RichText::new(text).small().color(weak));
        };
        let mut keys_changed = false;
        let shown = prefs::show(ctx, &mut win, &tabs, Page::ALL.iter().position(|p| *p == page).unwrap_or(0), page != Page::About, |ui| match page {
            Page::Playback => card(ui, crate::t!("prefs-card-playback"), |ui| {
                ui.checkbox(&mut s.resume, crate::t!("prefs-resume"));
                hint(ui, crate::t!("prefs-resume-hint"));
                ui.add_space(8.0);
                ui.checkbox(&mut s.hardware, crate::t!("prefs-hardware"));
                hint(ui, crate::t!("prefs-hardware-hint"));
            }),
            Page::Tracks => {
                card(ui, crate::t!("prefs-languages"), |ui| {
                    let audio_label = ui.label(crate::t!("prefs-audio-langs"));
                    ui.add(egui::TextEdit::singleline(&mut s.audio_lang).hint_text("en, fr").desired_width(200.0)).labelled_by(audio_label.id); // check-app: allow (language codes, not words)
                    ui.add_space(6.0);
                    let sub_label = ui.label(crate::t!("prefs-sub-langs"));
                    ui.add(egui::TextEdit::singleline(&mut s.sub_lang).hint_text("en").desired_width(200.0)).labelled_by(sub_label.id); // check-app: allow (a language code, not a word)
                    hint(ui, crate::t!("prefs-langs-hint"));
                });
                card(ui, crate::t!("prefs-subtitles"), |ui| {
                    ui.horizontal(|ui| {
                        let size_label = ui.label(crate::t!("prefs-sub-size"));
                        let mut pct = s.sub_scale * 100.0;
                        if ui.add(egui::Slider::new(&mut pct, 50.0..=300.0).suffix("%").step_by(5.0)).labelled_by(size_label.id).changed() {
                            s.sub_scale = pct / 100.0;
                        }
                    });
                });
            }
            Page::Appearance => {
                prefs::appearance(ui, palette.as_ref(), &mut s.look);
                card(ui, crate::t!("prefs-window"), |ui| {
                    ui.checkbox(&mut s.show_menubar, crate::t!("prefs-menubar"));
                });
            }
            Page::Tools => {
                prefs::tools(ui, "Rivet Cinema", "cinema", &crate::mcp::tools(), &mut s.ai);
            }
            Page::Keyboard => {
                keys_changed = rivet_look::keys::page(ui, "cinema-keys", &mut s.keys, crate::keys::FIXED);
            }
            Page::About => prefs::about(ui, app_icon.as_ref(), "Rivet Cinema", env!("CARGO_PKG_VERSION"), crate::t!("about-line")),
        });
        self.prefs.win = win;
        if let Some(i) = shown.picked {
            self.prefs.page = Page::ALL[i];
        }
        if self.settings != before
            && let Some(p) = &self.player
        {
            let s = &self.settings;
            p.set_str("hwdec", if s.hardware { "auto-safe" } else { "no" });
            p.set_str("alang", &s.audio_lang);
            p.set_str("slang", &s.sub_lang);
            p.set_double("sub-scale", s.sub_scale);
        }
        if keys_changed && self.live() {
            self.settings.save_soon();
        }
        if !shown.open {
            self.prefs.open = false;
            if self.live() {
                self.settings.save_soon();
            }
        }
    }
}
