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

    pub fn parse(s: &str) -> Option<Mode> {
        Mode::ALL.into_iter().find(|m| m.name() == s)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub look: Appearance,
    pub show_sidebar: bool,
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
            show_sidebar: file.flag("show_sidebar", true),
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
        self.file.set("show_sidebar", self.show_sidebar);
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
