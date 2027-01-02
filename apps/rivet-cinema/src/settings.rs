//! Rivet Cinema's settings: `key=value` lines in `~/.config/rivet-cinema/settings`, read and
//! written by `rivet_xdg::settings`, which keeps the keys this version doesn't know. The look
//! (`rivet_look::live::Appearance`) is kept under the keys every app uses.

use rivet_look::live::Appearance;

use crate::queue::Repeat;

pub const PROGRAM: &str = "rivet-cinema";

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// 0–100.
    pub volume: f64,
    pub muted: bool,
    /// Start a file where it was left.
    pub resume: bool,
    /// Decode with the graphics card where it can.
    pub hardware: bool,
    /// Languages to choose tracks by, as mpv takes them ("en,eng").
    pub audio_lang: String,
    pub sub_lang: String,
    /// How big subtitles are, 1.0 as made.
    pub sub_scale: f64,
    pub repeat: Repeat,
    pub shuffle: bool,
    pub look: Appearance,
    /// The in-window menu bar; off by default, so the controls' menu button holds the menus.
    pub show_menubar: bool,
    /// The keys, with the person's own (`keys.ID=` lines).
    pub keys: rivet_look::keys::Keymap,
    /// What AI assistants may do with the app's tools: the AI Tools page.
    pub ai: rivet_tools::Switches,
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

    #[cfg(test)]
    pub fn parse(text: &str) -> Settings {
        Settings::from_file(rivet_xdg::settings::Settings::parse(text))
    }

    fn from_file(file: rivet_xdg::settings::Settings) -> Settings {
        Settings {
            volume: file.value("volume", 100.0f64).clamp(0.0, 100.0),
            muted: file.flag("muted", false),
            resume: file.flag("resume", true),
            hardware: file.flag("hardware_decoding", true),
            audio_lang: file.text_or("audio_language", ""),
            sub_lang: file.text_or("subtitle_language", ""),
            sub_scale: file.value("subtitle_scale", 1.0f64).clamp(0.5, 3.0),
            repeat: Repeat::from_key(file.get("repeat").unwrap_or_default()),
            shuffle: file.flag("shuffle", false),
            look: Appearance::load(&file),
            show_menubar: rivet_menu::bar::shown(file.get(rivet_menu::bar::KEY), PROGRAM),
            keys: rivet_look::keys::Keymap::load(crate::keys::ALL, &file),
            ai: rivet_tools::Switches::from_file(&file),
            file,
        }
    }

    fn store(&mut self) {
        self.file.set("volume", self.volume.round());
        self.file.set("muted", self.muted);
        self.file.set("resume", self.resume);
        self.file.set("hardware_decoding", self.hardware);
        self.file.set("audio_language", &self.audio_lang);
        self.file.set("subtitle_language", &self.sub_lang);
        self.file.set("subtitle_scale", self.sub_scale);
        self.file.set("repeat", self.repeat.key());
        self.file.set("shuffle", self.shuffle);
        self.look.store(&mut self.file);
        self.file.set(rivet_menu::bar::KEY, self.show_menubar);
        self.keys.store(&mut self.file);
        self.ai.store(&mut self.file);
    }

    /// The file as it is written, keys this version doesn't know included.
    #[cfg(test)]
    pub fn text(&mut self) -> String {
        self.store();
        self.file.text()
    }

    /// Write the file now (the program is about to end).
    pub fn save_now(&mut self) {
        self.store();
        if let Err(e) = self.file.save(PROGRAM) {
            eprintln!("{PROGRAM}: {}", crate::t!("error-settings", error = e.to_string()));
        }
    }

    /// Write the file on a thread.
    pub fn save(&mut self) {
        self.store();
        let file = self.file.clone();
        std::thread::spawn(move || {
            if let Err(e) = file.save(PROGRAM) {
                eprintln!("{PROGRAM}: {}", crate::t!("error-settings", error = e.to_string()));
            }
        });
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
