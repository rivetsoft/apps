//! Rivet Mail's settings, in `~/.config/rivet-mail/settings` as plain `key=value` lines. Unknown
//! keys are skipped, so a newer file still loads. Checks (screenshot runs) never save.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use rivet_look::style::Style;
use rivet_look::theme::Mode;

pub static NO_SAVE: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub theme: Mode,
    pub accent: [u8; 3],
    pub follow_desktop_colors: bool,
    pub text_size: f32,
    /// The app's own style; None follows the desktop's.
    pub style: Option<Style>,
    /// A notification for new mail in an inbox.
    pub notify: bool,
    /// How often to check for new mail when the server can't say (minutes).
    pub check_minutes: u32,
    /// How many of a folder's newest messages to keep the first time.
    pub first_sync: usize,
    /// The folder open when the window last closed: the account and the folder.
    pub last: String,
    /// The width of the folder list and of the conversation list.
    pub sidebar_width: f32,
    pub list_width: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { theme: Mode::Dark, accent: [0x3f, 0x8f, 0xe0], follow_desktop_colors: true, text_size: 0.0, style: None, notify: true, check_minutes: 10, first_sync: 500, last: String::new(), sidebar_width: 220.0, list_width: 360.0 }
    }
}

fn path() -> PathBuf {
    rivet_xdg::places::config_home().join("rivet-mail/settings")
}

fn color(v: &str) -> Option<[u8; 3]> {
    let h = v.trim().trim_start_matches('#');
    if h.len() != 6 {
        return None;
    }
    let n = u32::from_str_radix(h, 16).ok()?;
    Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}

impl Settings {
    pub fn load() -> Settings {
        std::fs::read_to_string(path()).map(|t| Settings::parse(&t)).unwrap_or_default()
    }

    pub fn parse(text: &str) -> Settings {
        let mut s = Settings::default();
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim());
            match k {
                "theme" => s.theme = if v == "light" { Mode::Light } else { Mode::Dark },
                "accent" => s.accent = color(v).unwrap_or(s.accent),
                "follow_desktop_colors" => s.follow_desktop_colors = v == "true",
                "text_size" => s.text_size = v.parse().unwrap_or(0.0),
                "style" => s.style = rivet_look::style::parse_override(v),
                "notify" => s.notify = v == "true",
                "check_minutes" => s.check_minutes = v.parse().unwrap_or(10).clamp(1, 240),
                "first_sync" => s.first_sync = v.parse().unwrap_or(500).clamp(50, 100_000),
                "last" => s.last = v.to_string(),
                "sidebar_width" => s.sidebar_width = v.parse().unwrap_or(220.0),
                "list_width" => s.list_width = v.parse().unwrap_or(360.0),
                _ => {}
            }
        }
        s
    }

    pub fn text(&self) -> String {
        let [r, g, b] = self.accent;
        format!(
            "theme={}\naccent=#{r:02x}{g:02x}{b:02x}\nfollow_desktop_colors={}\ntext_size={}\nstyle={}\nnotify={}\ncheck_minutes={}\nfirst_sync={}\nlast={}\nsidebar_width={}\nlist_width={}\n",
            if self.theme == Mode::Light { "light" } else { "dark" },
            self.follow_desktop_colors,
            self.text_size,
            rivet_look::style::override_name(self.style),
            self.notify,
            self.check_minutes,
            self.first_sync,
            self.last,
            self.sidebar_width,
            self.list_width
        )
    }

    pub fn save(&self) {
        if NO_SAVE.load(Ordering::Relaxed) {
            return;
        }
        let p = path();
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(p, self.text());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_round_trip() {
        let s = Settings { theme: Mode::Light, accent: [1, 2, 3], follow_desktop_colors: false, text_size: 15.0, style: Some(Style::Retro), notify: false, check_minutes: 5, first_sync: 200, last: "rivet\tINBOX".replace('\t', ":"), sidebar_width: 200.0, list_width: 300.0 };
        assert_eq!(Settings::parse(&s.text()), s);
        assert_eq!(Settings::parse("unknown=1\ncheck_minutes=nonsense\n"), Settings::default());
    }
}
