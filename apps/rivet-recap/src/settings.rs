//! Rivet Recap's settings, `key=value` lines in `~/.config/rivet-recap/settings`. Unknown keys are
//! skipped, so a file from a newer version still loads. Checks (screenshot runs) never save.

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
}

impl Default for Settings {
    fn default() -> Self {
        Settings { style: None, theme: Mode::System, accent: [0x35, 0x84, 0xe4], follow_desktop_colors: true, text_size: 0.0, microphone: String::new(), output: String::new(), tray: true, notice_seen: false }
    }
}

pub fn path() -> PathBuf {
    rivet_xdg::places::config_home().join("rivet-recap/settings")
}

impl Settings {
    pub fn parse(text: &str) -> Settings {
        let mut s = Settings::default();
        for (k, v) in text.lines().filter(|l| !l.trim_start().starts_with('#')).filter_map(|l| l.split_once('=')) {
            let v = v.trim();
            let yes = matches!(v, "true" | "yes" | "1");
            match k.trim() {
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
            "theme={theme}\naccent=#{r:02x}{g:02x}{b:02x}\nfollow_desktop_colors={}\nstyle={}\ntext_size={}\nmicrophone={}\noutput={}\ntray={}\nnotice_seen={}\n",
            self.follow_desktop_colors,
            rivet_look::style::override_name(self.style),
            self.text_size,
            self.microphone,
            self.output,
            self.tray,
            self.notice_seen
        )
    }

    pub fn load() -> Settings {
        Settings::parse(&std::fs::read_to_string(path()).unwrap_or_default())
    }

    pub fn save(&self) {
        if NO_SAVE.load(Ordering::Relaxed) {
            return;
        }
        let p = path();
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let tmp = p.with_extension("tmp");
        if std::fs::write(&tmp, self.text()).is_ok() {
            let _ = std::fs::rename(tmp, p);
        }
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
        let s = Settings { microphone: "alsa_input.usb".into(), tray: false, notice_seen: true, theme: Mode::Dark, ..Default::default() };
        assert_eq!(Settings::parse(&s.text()), s);
        assert_eq!(Settings::parse("unknown=1\ntray=no\n"), Settings { tray: false, ..Default::default() });
    }
}
