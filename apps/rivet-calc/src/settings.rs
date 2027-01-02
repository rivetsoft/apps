//! Rivet Calc's settings: `key=value` lines in `~/.config/rivet-calc/settings`, read and written
//! by `rivet_xdg::settings`. The look (`rivet_look::live::Appearance`) is kept under the keys every
//! app uses, and the keys the person changed as `keys.ID=` lines. To add a setting: a field here
//! with its key (`rivet_app::Settings`).

use rivet_look::live::Appearance;

use crate::calc::decimal::Angle;
use crate::calc::programmer::{Base, Word};

/// The most decimal places that can be asked for.
pub const MAX_PLACES: u32 = 10;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, rivet_app::Keyed)]
pub enum Mode {
    #[default]
    Standard,
    Scientific,
    Programmer,
}

impl Mode {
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

#[derive(Clone, Debug, PartialEq, rivet_app::Settings)]
#[settings(program = "rivet-calc")]
pub struct Settings {
    #[look]
    pub look: Appearance,
    #[key("show_history")]
    pub show_history: bool,
    #[key("mode")]
    pub mode: Mode,
    #[key("angle")]
    pub angle: Angle,
    #[key("base")]
    pub base: Base,
    #[key("word")]
    pub word: Word,
    /// Fixed decimal places; None shows as many as the answer takes.
    #[key("places", with = places)]
    pub places: Option<u32>,
    #[key("separators", default = true)]
    pub separators: bool,
    /// How many calculations the history keeps; 0 keeps none.
    #[key("history", default = 200, range = 0..=10_000)]
    pub history: u32,
    /// What AI assistants may use, on the AI Tools page.
    #[ai]
    pub ai: rivet_tools::Switches,
    /// Each action's keys, the person's changes kept as `keys.ID=` lines.
    #[keys(crate::keys::ALL)]
    pub keys: rivet_look::keys::Keymap,
    /// The file as it was read, so keys this version doesn't know are written back unchanged.
    #[file]
    pub(crate) file: rivet_app::settings::File,
}

/// Fixed decimal places, written "auto" for as many as the answer takes.
mod places {
    use rivet_app::settings::File;

    pub fn read(file: &File, key: &str) -> Option<Option<u32>> {
        Some(file.get(key)?.parse().ok().filter(|p| *p <= super::MAX_PLACES))
    }

    pub fn write(places: &Option<u32>, file: &mut File, key: &str) {
        file.set(key, places.map_or_else(|| "auto".to_string(), |p| p.to_string()));
    }
}

/// The base is written as its label ("HEX"), and read in any case.
impl rivet_app::settings::Text for Base {
    fn from_text(text: &str) -> Option<Base> {
        Base::parse(text)
    }
    fn to_text(&self) -> String {
        self.label().to_string()
    }
}

/// The word is written as its bits ("64").
impl rivet_app::settings::Text for Word {
    fn from_text(text: &str) -> Option<Word> {
        Word::parse(text)
    }
    fn to_text(&self) -> String {
        self.bits().to_string()
    }
}
