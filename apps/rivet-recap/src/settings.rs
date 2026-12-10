//! Rivet Recap's settings, `key=value` lines in `~/.config/rivet-recap/settings`. Unknown keys are
//! skipped, and kept when it saves, so a file from a newer version still loads and loses nothing. Checks (screenshot runs) never save.

use std::path::PathBuf;
use std::sync::atomic::Ordering;

use rivet_look::theme::Mode;

use crate::meeting::NO_SAVE;

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub style: Option<rivet_look::style::Style>,
    pub theme: Mode,
    pub accent: [u8; 3],
    pub follow_desktop_colors: bool,
    pub text_size: f32,
    /// The microphone to record, by PipeWire's name; empty follows the system's.
    pub microphone: String,
    /// The output whose sound is the call, by PipeWire's name; empty follows the system's.
    pub output: String,
    /// Start the tray icon when you log in.
    pub tray: bool,
    /// The recording notice was shown and recorded past.
    pub notice_seen: bool,
    /// `whisper`, `openai`, `deepgram`, `assemblyai` or `elevenlabs`.
    pub transcriber: String,
    /// `en`, or `auto`.
    pub language: String,
    /// Names and words to listen for.
    pub prompt: String,
    /// Model for the live transcript, and for the one saved after the meeting.
    pub live_model: String,
    pub final_model: String,
    /// whisper-cli, when it isn't on PATH.
    pub whisper_program: String,
    /// An OpenAI-compatible server, and the model it should use.
    pub openai_base: String,
    pub openai_model: String,
    /// Ask a server for a summary after the transcript is ready.
    pub summaries: bool,
    /// The summary server, such as `http://127.0.0.1:11434/v1`, and its model.
    pub summary_base: String,
    pub summary_model: String,
    /// The Rivet Notes vault the note is written into. Empty asks `rivet-notes vaults --json`.
    pub vault: String,
    /// The folder inside the vault. `Meetings` unless changed.
    pub meetings_folder: String,
    /// Keep the recording after the note is saved. Off, it is deleted.
    pub keep_audio: bool,
    /// Offer to record when another app opens the microphone.
    pub ask_on_microphone: bool,
    /// Stop a minute after that app lets go of the microphone.
    pub stop_when_released: bool,
    /// Apps never asked about, separated by commas.
    pub ignored: String,
    /// What the microphone track is called in the note. Empty stays "You".
    pub your_name: String,
    /// Split the others' track into speakers.
    pub separate_speakers: bool,
    /// Keep a voiceprint after a person is named. Off until turned on.
    pub voices: bool,
    /// The list of meetings beside the page.
    pub show_sidebar: bool,
    /// The menus in a bar along the top of the window, instead of behind the toolbar's menu button.
    pub show_menubar: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            style: None,
            theme: Mode::System,
            accent: [0x35, 0x84, 0xe4],
            follow_desktop_colors: true,
            text_size: 0.0,
            microphone: String::new(),
            output: String::new(),
            tray: true,
            notice_seen: false,
            transcriber: "whisper".into(),
            language: "en".into(),
            prompt: String::new(),
            live_model: "base.en".into(),
            final_model: "small.en".into(),
            whisper_program: String::new(),
            openai_base: "https://api.openai.com/v1".into(),
            openai_model: "whisper-1".into(),
            summaries: false,
            summary_base: String::new(),
            summary_model: String::new(),
            vault: String::new(),
            meetings_folder: "Meetings".into(),
            keep_audio: false,
            ask_on_microphone: true,
            stop_when_released: true,
            ignored: String::new(),
            your_name: String::new(),
            separate_speakers: true,
            voices: false,
            show_sidebar: true,
            show_menubar: rivet_menu::bar::default_for("rivet-recap"),
        }
    }
}

/// The keys Recap reads, in the order it writes them.
const KEYS: [&str; 31] = [
    "style",
    "theme",
    "accent",
    "follow_desktop_colors",
    "text_size",
    "microphone",
    "output",
    "tray",
    "notice_seen",
    "transcriber",
    "language",
    "prompt",
    "live_model",
    "final_model",
    "whisper_program",
    "openai_base",
    "openai_model",
    "summaries",
    "summary_base",
    "summary_model",
    "vault",
    "meetings_folder",
    "keep_audio",
    "ask_on_microphone",
    "stop_when_released",
    "ignored",
    "your_name",
    "separate_speakers",
    "voices",
    "show_sidebar",
    rivet_menu::bar::KEY,
];

pub fn path() -> PathBuf {
    rivet_xdg::places::config_home().join("rivet-recap/settings")
}

impl Settings {
    pub fn parse(text: &str) -> Settings {
        let mut s = Settings::default();
        let file = rivet_xdg::settings::Settings::parse(text);
        for (k, v) in KEYS.iter().filter_map(|k| Some((*k, file.get(k)?))) {
            let yes = matches!(v, "true" | "yes" | "1");
            match k {
                "style" => s.style = rivet_look::style::parse_override(v),
                "theme" => {
                    s.theme = match v {
                        "light" => Mode::Light,
                        "dark" => Mode::Dark,
                        _ => Mode::System,
                    }
                }
                "accent" => {
                    if let Some(h) = v.strip_prefix('#').filter(|h| h.len() == 6)
                        && let Ok(n) = u32::from_str_radix(h, 16)
                    {
                        s.accent = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
                    }
                }
                "follow_desktop_colors" => s.follow_desktop_colors = yes,
                "text_size" => s.text_size = v.parse::<f32>().unwrap_or(0.0).clamp(0.0, 24.0),
                "microphone" => s.microphone = v.to_string(),
                "output" => s.output = v.to_string(),
                "tray" => s.tray = yes,
                "notice_seen" => s.notice_seen = yes,
                "transcriber" if matches!(v, "whisper" | "openai" | "deepgram" | "assemblyai" | "elevenlabs") => s.transcriber = v.to_string(),
                "language" if !v.is_empty() => s.language = v.to_string(),
                "prompt" => s.prompt = v.to_string(),
                "live_model" if !v.is_empty() => s.live_model = v.to_string(),
                "final_model" if !v.is_empty() => s.final_model = v.to_string(),
                "whisper_program" => s.whisper_program = v.to_string(),
                "openai_base" if v.starts_with("http") => s.openai_base = v.to_string(),
                "openai_model" if !v.is_empty() => s.openai_model = v.to_string(),
                "summaries" => s.summaries = yes,
                "summary_base" if v.starts_with("http") => s.summary_base = v.to_string(),
                "summary_model" => s.summary_model = v.to_string(),
                "vault" => s.vault = v.to_string(),
                "meetings_folder" if !v.is_empty() => s.meetings_folder = v.to_string(),
                "keep_audio" => s.keep_audio = yes,
                "ask_on_microphone" => s.ask_on_microphone = yes,
                "stop_when_released" => s.stop_when_released = yes,
                "ignored" => s.ignored = v.to_string(),
                "your_name" => s.your_name = v.to_string(),
                "separate_speakers" => s.separate_speakers = yes,
                "voices" => s.voices = yes,
                "show_sidebar" => s.show_sidebar = yes,
                rivet_menu::bar::KEY => s.show_menubar = rivet_menu::bar::shown(Some(v), "rivet-recap"),
                _ => {}
            }
        }
        s
    }

    pub fn text(&self) -> String {
        let theme = match self.theme {
            Mode::Light => "light",
            Mode::Dark => "dark",
            _ => "system",
        };
        let [r, g, b] = self.accent;
        format!(
            "theme={theme}\naccent=#{r:02x}{g:02x}{b:02x}\nfollow_desktop_colors={}\nstyle={}\ntext_size={}\nmicrophone={}\noutput={}\ntray={}\nnotice_seen={}\ntranscriber={}\nlanguage={}\nprompt={}\nlive_model={}\nfinal_model={}\nwhisper_program={}\nopenai_base={}\nopenai_model={}\nsummaries={}\nsummary_base={}\nsummary_model={}\nvault={}\nmeetings_folder={}\nkeep_audio={}\nask_on_microphone={}\nstop_when_released={}\nignored={}\nyour_name={}\nseparate_speakers={}\nvoices={}\nshow_sidebar={}\nshow_menubar={}\n",
            self.follow_desktop_colors,
            rivet_look::style::override_name(self.style),
            self.text_size,
            self.microphone,
            self.output,
            self.tray,
            self.notice_seen,
            self.transcriber,
            self.language,
            self.prompt.replace('\n', " "),
            self.live_model,
            self.final_model,
            self.whisper_program,
            self.openai_base,
            self.openai_model,
            self.summaries,
            self.summary_base,
            self.summary_model,
            self.vault,
            self.meetings_folder,
            self.keep_audio,
            self.ask_on_microphone,
            self.stop_when_released,
            self.ignored,
            self.your_name,
            self.separate_speakers,
            self.voices,
            self.show_sidebar,
            self.show_menubar
        )
    }

    pub fn load() -> Settings {
        Settings::parse(&std::fs::read_to_string(path()).unwrap_or_default())
    }

    /// Write the settings over the file's own lines, so keys a newer version wrote stay.
    pub fn save(&self) {
        if NO_SAVE.load(Ordering::Relaxed) {
            return;
        }
        let mut file = rivet_xdg::settings::Settings::read(&path());
        file.update(&self.text());
        let _ = file.write(&path());
    }

    pub fn choice(&self) -> rivet_look::live::Choice {
        rivet_look::live::Choice { mode: self.theme, accent: self.accent, follow_desktop_colors: self.follow_desktop_colors, text_size: self.text_size }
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
        let s = Settings { microphone: "alsa_input.usb".into(), tray: false, notice_seen: true, theme: Mode::Dark, show_sidebar: false, ..Default::default() };
        assert_eq!(Settings::parse(&s.text()), s);
        assert_eq!(Settings::parse("unknown=1\ntray=no\n"), Settings { tray: false, ..Default::default() });
        assert_eq!(Settings::parse("transcriber=deepgram\n").transcriber, "deepgram");
        assert_eq!(Settings::parse("transcriber=nope\n").transcriber, "whisper");
    }
}
