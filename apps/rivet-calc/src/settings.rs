//! Rivet Calc's settings: `key=value` lines in `~/.config/rivet-calc/settings`, read and written
//! by `rivet_xdg::settings`. The look (`rivet_look::live::Appearance`) is kept under the keys every
//! app uses, and the keys the person changed as `keys.ID=` lines. To add a setting: a field here, a line in `from_file` and a line in `save`.

use rivet_look::live::Appearance;

use crate::calc::decimal::Angle;
use crate::calc::programmer::{Base, Word};

pub const PROGRAM: &str = "rivet-calc";

/// The most decimal places that can be asked for.
pub const MAX_PLACES: u32 = 10;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Standard,
    Scientific,
    Programmer,
}

impl Mode {
    pub const ALL: [Mode; 3] = [Mode::Standard, Mode::Scientific, Mode::Programmer];

    pub fn name(self) -> &'static str {
        match self {
            Mode::Standard => "standard",
            Mode::Scientific => "scientific",
            Mode::Programmer => "programmer",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Mode::Standard => "Standard",
            Mode::Scientific => "Scientific",
            Mode::Programmer => "Programmer",
        }
    }

    /// The window's size in this mode, and the smallest and biggest it goes, in logical pixels.
    pub fn sizes(self) -> [[f32; 2]; 3] {
        match self {
            Mode::Standard => [[340.0, 480.0], [340.0, 440.0], [440.0, 640.0]],
            Mode::Scientific => [[560.0, 480.0], [500.0, 440.0], [720.0, 640.0]],
            Mode::Programmer => [[540.0, 600.0], [500.0, 560.0], [720.0, 760.0]],
        }
    }

    pub fn parse(s: &str) -> Option<Mode> {
        Mode::ALL.into_iter().find(|m| m.name() == s)
    }
}

/// How wide the history is beside the keys.
pub const HISTORY_WIDTH: f32 = 240.0;

/// Room for Preferences, which is drawn inside the window.
const PREFS_SIZE: [f32; 2] = [760.0, 580.0];

/// The window's size, smallest and biggest for what it shows: history widens it, and it grows
/// while Preferences is open.
pub fn window(mode: Mode, history: bool, prefs: bool) -> [[f32; 2]; 3] {
    let [mut size, min, mut max] = mode.sizes();
    if history {
        size[0] += HISTORY_WIDTH;
        max[0] += HISTORY_WIDTH;
    }
    if prefs {
        size = [size[0].max(PREFS_SIZE[0]), size[1].max(PREFS_SIZE[1])];
        max = [max[0].max(PREFS_SIZE[0]), max[1].max(PREFS_SIZE[1])];
    }
    [size, min, max]
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub look: Appearance,
    pub show_history: bool,
    pub mode: Mode,
    pub angle: Angle,
    pub base: Base,
    pub word: Word,
    /// Fixed decimal places; None shows as many as the answer takes.
    pub places: Option<u32>,
    pub separators: bool,
    /// How many calculations the history keeps; 0 keeps none.
    pub history: u32,
    /// What AI assistants may use, on the AI Tools page.
    pub ai: rivet_tools::Switches,
    /// Each action's keys, the person's changes kept as `keys.ID=` lines.
    pub keys: rivet_look::keys::Keymap,
    /// The file as it was read, so keys this version doesn't know are written back unchanged.
    pub(crate) file: rivet_xdg::settings::Settings,
}

impl Default for Settings {
    fn default() -> Self {
        Settings::from_file(rivet_xdg::settings::Settings::default())
    }
}

impl Settings {
    pub fn load() -> Settings {
        Settings::from_file(rivet_xdg::settings::Settings::load(PROGRAM))
    }

    fn from_file(file: rivet_xdg::settings::Settings) -> Settings {
        let text = |key: &str| file.text_or(key, "").to_string();
        Settings {
            look: Appearance::load(&file),
            show_history: file.flag("show_history", false),
            mode: Mode::parse(&text("mode")).unwrap_or_default(),
            angle: Angle::parse(&text("angle")).unwrap_or_default(),
            base: Base::parse(&text("base")).unwrap_or_default(),
            word: Word::parse(&text("word")).unwrap_or_default(),
            places: text("places").parse().ok().filter(|p| *p <= MAX_PLACES),
            separators: file.flag("separators", true),
            history: file.value("history", 200u32).min(10_000),
            ai: rivet_tools::Switches::from_file(&file),
            keys: rivet_look::keys::Keymap::load(crate::keys::ALL, &file),
            file,
        }
    }

    /// Writes the file; nothing is written in screenshot runs.
    pub fn save(&mut self) {
        self.look.store(&mut self.file);
        self.file.set("show_history", self.show_history);
        self.file.set("mode", self.mode.name());
        self.file.set("angle", self.angle.name());
        self.file.set("base", self.base.label());
        self.file.set("word", self.word.bits());
        self.file.set("places", self.places.map_or_else(|| "auto".to_string(), |p| p.to_string()));
        self.file.set("separators", self.separators);
        self.file.set("history", self.history);
        self.ai.store(&mut self.file);
        self.keys.store(&mut self.file);
        if let Err(e) = self.file.save(PROGRAM) {
            eprintln!("{PROGRAM}: couldn't save the settings: {e}");
        }
    }
}
