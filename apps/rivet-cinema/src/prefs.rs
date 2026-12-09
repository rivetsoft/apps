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
    Keyboard,
    About,
}

impl Page {
    pub const ALL: &[Page] = &[Page::Playback, Page::Tracks, Page::Appearance, Page::Keyboard, Page::About];

    fn label(self) -> &'static str {
        match self {
            Page::Playback => "Playback",
            Page::Tracks => "Audio and subtitles",
            Page::Appearance => "Appearance",
            Page::Keyboard => "Keyboard",
            Page::About => "About",
        }
    }

    /// What the page is for, under its title.
    fn about(self) -> &'static str {
        match self {
            Page::Playback => "Where files start, and how video is decoded",
            Page::Tracks => "Which tracks play, and the subtitles' size",
            Page::Appearance => "Colors, style and text size",
            Page::Keyboard => "Keys and what they do",
            Page::About => "",
        }
    }

    fn icons(self) -> &'static [&'static str] {
        match self {
            Page::Playback => &["media-playback-start-symbolic", "applications-multimedia-symbolic"],
            Page::Tracks => &["media-view-subtitles-symbolic", "audio-volume-high-symbolic"],
            Page::Appearance => &["preferences-desktop-appearance-symbolic", "applications-graphics-symbolic"],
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

/// The keys, for the Keyboard page. Keep it in step with `PlayApp::shortcuts` and the menus.
const KEYS: &[(&str, &str)] = &[
    ("Play or pause", "Space, K"),
    ("Back and forward 5 seconds", "Left, Right"),
    ("Back and forward 10 seconds", "J, L"),
    ("Back and forward 1 second", "Shift+Left, Shift+Right"),
    ("Back and forward 30 seconds", "Ctrl+Left, Ctrl+Right"),
    ("Go to a tenth of the way", "0 to 9"),
    ("Start over", "Home"),
    ("A frame back and forward", "Comma, Period"),
    ("Previous and next file", "P, N"),
    ("Slower and faster", "[, ]"),
    ("Normal speed", "Backspace"),
    ("Volume up and down", "Up, Down"),
    ("Mute", "M"),
    ("Next audio track", "A"),
    ("Next subtitles", "S"),
    ("Subtitles earlier and later", "Z, X"),
    ("Fullscreen", "F"),
    ("Keep on top in a small window", "T"),
    ("Queue", "Q"),
    ("Details", "I"),
    ("Open a file", "Ctrl+O"),
    ("Open a folder", "Ctrl+Shift+O"),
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
        Prefs { open: false, page: Page::default(), win: WinState::new(91, Vec2::new(720.0, 540.0)), icon: None }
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
        let tabs: Vec<prefs::Tab> = Page::ALL.iter().zip(&icons).map(|(p, icon)| prefs::Tab::new(p.label(), icon.as_ref()).about(p.about()).apart(*p == Page::About)).collect();
        let page = self.prefs.page;
        let app_icon = self.prefs.icon.get_or_insert_with(|| rivet_look::icons::svg_texture(ctx, "rivet-cinema-icon", crate::gui::ICON_SVG, 192)).clone();
        let palette = self.look.palette().cloned();
        let mut win = std::mem::replace(&mut self.prefs.win, WinState::new(91, Vec2::ZERO));
        let s = &mut self.settings;
        let hint = |ui: &mut egui::Ui, text: &str| {
            ui.label(egui::RichText::new(text).small().color(weak));
        };
        let shown = prefs::show(ctx, &mut win, &tabs, Page::ALL.iter().position(|p| *p == page).unwrap_or(0), page != Page::About, |ui| match page {
            Page::Playback => card(ui, "Playback", |ui| {
                ui.checkbox(&mut s.resume, "Start where you left off");
                hint(ui, "For files over a minute long.");
                ui.add_space(8.0);
                ui.checkbox(&mut s.hardware, "Decode video with the graphics card");
                hint(ui, "Turn this off if video shows blocks, green frames or nothing at all.");
            }),
            Page::Tracks => {
                card(ui, "Languages", |ui| {
                    let audio_label = ui.label("Audio languages");
                    ui.add(egui::TextEdit::singleline(&mut s.audio_lang).hint_text("en, fr").desired_width(200.0)).labelled_by(audio_label.id);
                    ui.add_space(6.0);
                    let sub_label = ui.label("Subtitle languages");
                    ui.add(egui::TextEdit::singleline(&mut s.sub_lang).hint_text("en").desired_width(200.0)).labelled_by(sub_label.id);
                    hint(ui, "Language codes, first choice first.");
                });
                card(ui, "Subtitles", |ui| {
                    ui.horizontal(|ui| {
                        let size_label = ui.label("Subtitle size");
                        let mut pct = s.sub_scale * 100.0;
                        if ui.add(egui::Slider::new(&mut pct, 50.0..=300.0).suffix("%").step_by(5.0)).labelled_by(size_label.id).changed() {
                            s.sub_scale = pct / 100.0;
                        }
                    });
                });
            }
            Page::Appearance => {
                prefs::appearance(ui, palette.as_ref(), &mut s.look);
                card(ui, "Window", |ui| {
                    ui.checkbox(&mut s.show_menubar, "Show the menu bar");
                });
            }
            Page::Keyboard => card(ui, "Keys", |ui| prefs::keys(ui, "cinema-keys", KEYS)),
            Page::About => prefs::about(ui, app_icon.as_ref(), "Rivet Cinema", env!("CARGO_PKG_VERSION"), "Play videos and music."),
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
        if !shown.open {
            self.prefs.open = false;
            if self.live() {
                self.settings.save();
            }
        }
    }
}
