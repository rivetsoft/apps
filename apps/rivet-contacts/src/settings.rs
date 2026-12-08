//! Rivet Contacts' settings, in `~/.config/rivet-contacts/settings` as plain `key=value` lines.
//! Unknown keys are skipped, so a newer file still loads. Checks (screenshot runs) never save.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use rivet_look::theme::Mode;

pub static NO_SAVE: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub theme: Mode,
    pub accent: [u8; 3],
    pub follow_desktop_colors: bool,
    pub text_size: f32,
    pub show_sidebar: bool,
    /// Group names with no one in them yet, so a new group stays until someone is added.
    pub groups: Vec<String>,
    /// Where the address books are (empty: Rivet's own folder).
    pub folder: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { theme: Mode::Dark, accent: [0xe0, 0x57, 0x3f], follow_desktop_colors: true, text_size: 0.0, show_sidebar: true, groups: Vec::new(), folder: String::new() }
    }
}

fn path() -> PathBuf {
    rivet_xdg::places::config_home().join("rivet-contacts/settings")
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
                "accent" => {
                    if let Some(c) = parse_color(v) {
                        s.accent = c;
                    }
                }
                "follow_desktop_colors" => s.follow_desktop_colors = v == "true",
                "text_size" => s.text_size = v.parse().unwrap_or(0.0),
                "show_sidebar" => s.show_sidebar = v != "false",
                "groups" => s.groups = v.split(',').map(|g| g.trim().to_string()).filter(|g| !g.is_empty()).collect(),
                "folder" => s.folder = v.to_string(),
                _ => {}
            }
        }
        s
    }

    pub fn save(&self) {
        if NO_SAVE.load(Ordering::Relaxed) {
            return;
        }
        let p = path();
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let theme = if self.theme == Mode::Light { "light" } else { "dark" };
        let text = format!("theme={theme}\naccent={:02x}{:02x}{:02x}\nfollow_desktop_colors={}\ntext_size={}\nshow_sidebar={}\ngroups={}\nfolder={}\n", self.accent[0], self.accent[1], self.accent[2], self.follow_desktop_colors, self.text_size, self.show_sidebar, self.groups.join(","), self.folder,);
        let tmp = p.with_extension("new");
        if std::fs::write(&tmp, text).is_ok() {
            let _ = std::fs::rename(&tmp, p);
        }
    }

    pub fn root(&self) -> PathBuf {
        if self.folder.is_empty() { rivet_card::default_root() } else { PathBuf::from(&self.folder) }
    }
}

fn parse_color(s: &str) -> Option<[u8; 3]> {
    let h = s.trim().trim_start_matches('#');
    if h.len() < 6 {
        return None;
    }
    let n = |i: usize| u8::from_str_radix(h.get(i..i + 2)?, 16).ok();
    Some([n(0)?, n(2)?, n(4)?])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_round_trip() {
        let s = Settings { theme: Mode::Light, accent: [1, 2, 3], follow_desktop_colors: false, text_size: 15.0, show_sidebar: false, groups: vec!["Friends".into(), "Work".into()], folder: "/tmp/books".into() };
        let text = format!("theme=light\naccent={:02x}{:02x}{:02x}\nfollow_desktop_colors=false\ntext_size=15\nshow_sidebar=false\ngroups=Friends,Work\nfolder=/tmp/books\n", 1, 2, 3);
        assert_eq!(Settings::parse(&text).theme, s.theme);
        assert_eq!(Settings::parse(&text).groups, s.groups);
        assert_eq!(Settings::parse(&text).folder, s.folder);
        assert!(!Settings::parse(&text).show_sidebar);
        assert_eq!(Settings::parse("future=1\n").theme, Mode::Dark);
    }
}
