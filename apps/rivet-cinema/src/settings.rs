//! Rivet Cinema's settings: `key=value` lines in `~/.config/rivet-cinema/settings`, read and
//! written by `rivet_xdg::settings`, which keeps the keys this version doesn't know. The look
//! (`rivet_look::live::Appearance`) is kept under the keys every app uses.

use rivet_look::live::Appearance;

use crate::queue::Repeat;

#[derive(Clone, Debug, PartialEq, rivet_app::Settings)]
#[settings(program = "rivet-cinema", words)]
pub struct Settings {
    /// 0–100.
    #[key("volume", default = 100.0f64, with = volume)]
    pub volume: f64,
    #[key("muted")]
    pub muted: bool,
    /// Start a file where it was left.
    #[key("resume", default = true)]
    pub resume: bool,
    /// Decode with the graphics card where it can.
    #[key("hardware_decoding", default = true)]
    pub hardware: bool,
    /// Languages to choose tracks by, as mpv takes them ("en,eng").
    #[key("audio_language")]
    pub audio_lang: String,
    #[key("subtitle_language")]
    pub sub_lang: String,
    /// How big subtitles are, 1.0 as made.
    #[key("subtitle_scale", default = 1.0f64, range = 0.5..=3.0)]
    pub sub_scale: f64,
    #[key("repeat")]
    pub repeat: Repeat,
    #[key("shuffle")]
    pub shuffle: bool,
    #[look]
    pub look: Appearance,
    /// The in-window menu bar; off by default, so the controls' menu button holds the menus.
    #[menubar]
    pub show_menubar: bool,
    /// The keys, with the person's own (`keys.ID=` lines).
    #[keys(crate::keys::ALL)]
    pub keys: rivet_look::keys::Keymap,
    /// What AI assistants may use, on the AI Tools page (docs/app-tools.md).
    #[ai]
    pub ai: rivet_tools::Switches,
    /// The file as it was read, so keys this version doesn't know are written back unchanged.
    #[file]
    pub(crate) file: rivet_app::settings::File,
}

/// The volume, 0 to 100, kept as a whole number.
mod volume {
    use rivet_app::settings::{File, Value};

    pub fn read(file: &File, key: &str) -> Option<f64> {
        f64::read(file, key).map(|v| v.clamp(0.0, 100.0))
    }

    pub fn write(volume: &f64, file: &mut File, key: &str) {
        file.set(key, volume.round());
    }
}

impl Settings {
    /// [Settings::save] on a thread, so a frame never waits for the disk. As the program ends,
    /// save itself.
    pub fn save_soon(&mut self) {
        self.store();
        let mut settings = self.clone();
        std::thread::spawn(move || settings.save());
    }
}

#[cfg(test)]
impl Settings {
    pub fn parse(text: &str) -> Settings {
        Settings::from_file(rivet_app::settings::File::parse(text))
    }

    /// The file as it is written, keys this version doesn't know included.
    pub fn text(&mut self) -> String {
        self.store();
        self.file.text()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let mut s = Settings { volume: 63.0, muted: true, resume: false, hardware: false, audio_lang: "fr,fre".into(), sub_lang: "en".into(), sub_scale: 1.25, repeat: Repeat::All, shuffle: true, ..Settings::default() };
        s.look.style = Some(rivet_look::style::Style::Retro);
        let back = Settings::parse(&s.text());
        assert_eq!((back.volume, back.muted, back.resume, back.hardware, &back.audio_lang, &back.sub_lang, back.sub_scale, back.repeat, back.shuffle, back.look), (s.volume, s.muted, s.resume, s.hardware, &s.audio_lang, &s.sub_lang, s.sub_scale, s.repeat, s.shuffle, s.look));
        assert_eq!(Settings::parse("volume=400\nnonsense\nnew_key=1\n").volume, 100.0);
        assert!(Settings::parse("new_key=1\n").text().contains("new_key=1"));
        let d = Settings::parse("");
        assert_eq!((d.volume, d.resume, d.hardware, d.sub_scale, d.repeat), (100.0, true, true, 1.0, Repeat::Off));
    }
}
