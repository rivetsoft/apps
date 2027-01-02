//! Rivet Recap's settings, `key=value` lines in `~/.config/rivet-recap/settings`. Unknown keys are
//! skipped, and kept when it saves, so a file from a newer version still loads and loses nothing. Checks (screenshot runs) never save.

use std::path::PathBuf;
use std::sync::atomic::Ordering;

use rivet_app::settings::File;
use rivet_look::live::Appearance;

use crate::meeting::NO_SAVE;

#[derive(Clone, Debug, rivet_app::Settings)]
#[settings(program = "rivet-recap", reload, hold = NO_SAVE)]
pub struct Settings {
    /// The style, light or dark, the accent, following the desktop's colors and the text size.
    #[look]
    pub look: Appearance,
    /// The microphone to record, by PipeWire's name; empty follows the system's.
    #[key("microphone")]
    pub microphone: String,
    /// The output whose sound is the call, by PipeWire's name; empty follows the system's.
    #[key("output")]
    pub output: String,
    /// Start the tray icon when you log in.
    #[key("tray", default = true)]
    pub tray: bool,
    /// The recording notice was shown and recorded past.
    #[key("notice_seen")]
    pub notice_seen: bool,
    /// `whisper`, `openai`, `deepgram`, `assemblyai` or `elevenlabs`.
    #[key("transcriber", default = "whisper".into(), with = transcriber)]
    pub transcriber: String,
    /// `en`, or `auto`.
    #[key("language", default = "en".into(), with = filled)]
    pub language: String,
    /// Names and words to listen for.
    #[key("prompt")]
    pub prompt: String,
    /// Model for the live transcript, and for the one saved after the meeting.
    #[key("live_model", default = "base.en".into(), with = filled)]
    pub live_model: String,
    #[key("final_model", default = "small.en".into(), with = filled)]
    pub final_model: String,
    /// whisper-cli, when it isn't on PATH.
    #[key("whisper_program")]
    pub whisper_program: String,
    /// An OpenAI-compatible server, and the model it should use.
    #[key("openai_base", default = "https://api.openai.com/v1".into(), with = address)]
    pub openai_base: String,
    #[key("openai_model", default = "whisper-1".into(), with = filled)]
    pub openai_model: String,
    /// Ask a server for a summary after the transcript is ready.
    #[key("summaries")]
    pub summaries: bool,
    /// The summary server, such as `http://127.0.0.1:11434/v1`, and its model.
    #[key("summary_base", with = address)]
    pub summary_base: String,
    #[key("summary_model")]
    pub summary_model: String,
    /// The Rivet Notes vault the note is written into. Empty asks `rivet-notes vaults --json`.
    #[key("vault")]
    pub vault: String,
    /// The folder inside the vault. `Meetings` unless changed.
    #[key("meetings_folder", default = "Meetings".into(), with = filled)]
    pub meetings_folder: String,
    /// Keep the recording after the note is saved. Off, it is deleted.
    #[key("keep_audio")]
    pub keep_audio: bool,
    /// Offer to record when another app opens the microphone.
    #[key("ask_on_microphone", default = true)]
    pub ask_on_microphone: bool,
    /// Stop a minute after that app lets go of the microphone.
    #[key("stop_when_released", default = true)]
    pub stop_when_released: bool,
    /// Apps never asked about, separated by commas.
    #[key("ignored")]
    pub ignored: String,
    /// What the microphone track is called in the note. Empty stays "You".
    #[key("your_name")]
    pub your_name: String,
    /// Split the others' track into speakers.
    #[key("separate_speakers", default = true)]
    pub separate_speakers: bool,
    /// Keep a voiceprint after a person is named. Off until turned on.
    #[key("voices")]
    pub voices: bool,
    /// The list of meetings beside the page.
    #[key("show_sidebar", default = true)]
    pub show_sidebar: bool,
    /// The menus in a bar along the top of the window, instead of behind the toolbar's menu button.
    #[menubar]
    pub show_menubar: bool,
    /// The keys, with the person's own (`keys.ID=` lines).
    #[keys(crate::keys::ALL)]
    pub keys: rivet_look::keys::Keymap,
    /// The file as it was read, so keys this version doesn't know are written back unchanged.
    #[file]
    pub(crate) file: File,
}

/// Two settings are the same when they would be written the same, whatever else their files hold.
impl PartialEq for Settings {
    fn eq(&self, other: &Settings) -> bool {
        let written = |s: &Settings| {
            let mut s = s.clone();
            s.file = File::default();
            s.store();
            s.file.text()
        };
        self.keys == other.keys && written(self) == written(other)
    }
}

/// Text that is never empty: an empty line reads as missing.
mod filled {
    use rivet_app::settings::File;

    pub fn read(file: &File, key: &str) -> Option<String> {
        file.get(key).filter(|v| !v.is_empty()).map(String::from)
    }

    pub fn write(text: &str, file: &mut File, key: &str) {
        file.set(key, text);
    }
}

/// A server's web address; anything else reads as missing.
mod address {
    pub use super::filled::write;
    use rivet_app::settings::File;

    pub fn read(file: &File, key: &str) -> Option<String> {
        file.get(key).filter(|v| v.starts_with("http")).map(String::from)
    }
}

/// One of the services Recap knows.
mod transcriber {
    pub use super::filled::write;
    use rivet_app::settings::File;

    pub fn read(file: &File, key: &str) -> Option<String> {
        file.get(key).filter(|v| matches!(*v, "whisper" | "openai" | "deepgram" | "assemblyai" | "elevenlabs")).map(String::from)
    }
}

#[cfg(test)]
impl Settings {
    fn parse(text: &str) -> Settings {
        Settings::from_file(File::parse(text))
    }

    fn text(&self) -> String {
        let mut s = self.clone();
        s.store();
        s.file.text()
    }
}

/// The entry that starts the tray when you log in.
pub fn autostart_path() -> PathBuf {
    rivet_xdg::places::config_home().join("autostart/rivet-recap-tray.desktop")
}

/// Start the tray when you log in, or don't.
pub fn set_autostart(on: bool) -> Result<(), String> {
    if NO_SAVE.load(Ordering::Relaxed) {
        return Ok(());
    }
    rivet_xdg::install::refuse_dev("a sign-in entry")?;
    let p = autostart_path();
    if !on {
        return match std::fs::remove_file(&p) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("couldn't remove {}: {e}", p.display())),
            _ => Ok(()),
        };
    }
    let exe = std::env::current_exe().map_err(|e| format!("couldn't find this program: {e}"))?;
    let text = include_str!("../data/rivet-recap-tray.desktop").replace("Exec=rivet-recap", &format!("Exec=\"{}\"", exe.display()));
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    std::fs::write(&p, text).map_err(|e| format!("couldn't write {}: {e}", p.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let s = Settings { microphone: "alsa_input.usb".into(), tray: false, notice_seen: true, look: Appearance { mode: rivet_look::theme::Mode::Dark, ..Default::default() }, show_sidebar: false, ..Default::default() };
        assert_eq!(Settings::parse(&s.text()), s);
        assert_eq!(Settings::parse("unknown=1\ntray=no\n"), Settings { tray: false, ..Default::default() });
        assert_eq!(Settings::parse("transcriber=deepgram\n").transcriber, "deepgram");
        assert_eq!(Settings::parse("transcriber=nope\n").transcriber, "whisper");
    }
}
