//! Rivet Calendar's settings, in `~/.config/rivet-calendar/settings` as plain `key=value` lines,
//! kept by `rivet_xdg::settings`: keys a newer version wrote are kept when this one saves, and
//! checks (screenshot runs) never save.

use std::path::PathBuf;

use rivet_look::live::Appearance;
use rivet_look::theme::Mode;

/// The accent before one is picked.
const ACCENT: [u8; 3] = [0xe0, 0x57, 0x3f];

/// How the days are shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, rivet_app::Keyed)]
pub enum View {
    Day,
    Week,
    #[default]
    Month,
    Agenda,
}

#[derive(Clone, Debug, rivet_app::Settings)]
#[settings(program = "rivet-calendar", words)]
pub struct Settings {
    /// The style, light or dark, the accent, following the desktop's colors and the text size.
    #[look(with = look)]
    pub look: Appearance,
    /// What AI assistants may use, on the AI Tools page (docs/app-tools.md).
    #[ai]
    pub ai: rivet_tools::Switches,
    #[key("view")]
    pub view: View,
    #[key("show_sidebar", default = true)]
    pub show_sidebar: bool,
    /// Weeks start on Monday (else Sunday).
    #[key("monday_first", default = true)]
    pub monday_first: bool,
    /// Times as 14:00 (else 2 PM).
    #[key("clock_24", default = true)]
    pub clock_24: bool,
    /// The calendars not shown, by folder name.
    #[key("hidden", with = rivet_app::settings::commas)]
    pub hidden: Vec<String>,
    /// Where the calendars are (empty: Rivet's own folder).
    #[key("folder")]
    pub folder: String,
    /// The menus as a bar over the toolbar (else in the toolbar's menu button).
    #[menubar]
    pub show_menubar: bool,
    /// Reminders show as notifications, whether the window is open or not.
    #[key("reminders", default = true)]
    pub reminders: bool,
    /// The keys, with the person's own (`keys.ID=` lines).
    #[keys(crate::keys::ALL)]
    pub keys: rivet_look::keys::Keymap,
    /// The file as it was read, so keys this version doesn't know are written back unchanged.
    #[file]
    file: rivet_app::settings::File,
}

fn look(file: &rivet_app::settings::File) -> Appearance {
    let mut look = Appearance::load(file);
    // Before the Appearance page, the calendar was dark until light was picked.
    if file.get("theme").is_none() {
        look.mode = Mode::Dark;
    }
    look.accent = file.get("accent").and_then(rivet_cal::store::parse_color).unwrap_or(ACCENT);
    look
}

impl PartialEq for Settings {
    fn eq(&self, o: &Settings) -> bool {
        (self.look, self.view, self.show_sidebar, self.monday_first, self.clock_24, &self.hidden, &self.folder, self.show_menubar, self.reminders, &self.keys) == (o.look, o.view, o.show_sidebar, o.monday_first, o.clock_24, &o.hidden, &o.folder, o.show_menubar, o.reminders, &o.keys)
    }
}

impl Settings {
    /// Settings from the file's text.
    #[cfg(test)]
    pub fn parse(text: &str) -> Settings {
        Settings::from_file(rivet_app::settings::File::parse(text))
    }

    #[cfg(test)]
    pub fn text(&self) -> String {
        let mut s = self.clone();
        s.store();
        s.file.text()
    }

    /// The folder the calendars are in.
    pub fn root(&self) -> PathBuf {
        match self.folder.strip_prefix("~/") {
            Some(rest) => rivet_xdg::places::home().join(rest),
            None if !self.folder.is_empty() => PathBuf::from(&self.folder),
            None => rivet_cal::default_root(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_round_trip() {
        let look = Appearance { mode: Mode::Light, accent: [1, 2, 3], follow_desktop_colors: false, text_size: 15.0, ..Settings::default().look };
        let s = Settings { look, view: View::Week, show_sidebar: false, monday_first: false, clock_24: false, hidden: vec!["work".into(), "holidays".into()], folder: "~/Calendars".into(), show_menubar: true, reminders: false, ..Settings::default() };
        assert_eq!(Settings::parse(&s.text()), s);
        assert_eq!(Settings::parse("view=nonsense\nunknown=1\n"), Settings::default());
    }

    #[test]
    fn an_older_file_reads_as_it_did() {
        let s = Settings::parse("theme=light\naccent=#3584e4\nfollow_desktop_colors=false\ntext_size=0\nview=agenda\nshow_sidebar=true\nmonday_first=false\nclock_24=true\nhidden=work\nfolder=\n");
        assert_eq!((s.look.mode, s.look.accent, s.look.follow_desktop_colors), (Mode::Light, [0x35, 0x84, 0xe4], false));
        assert_eq!((s.view, s.monday_first, s.hidden.clone()), (View::Agenda, false, vec!["work".to_string()]));
        assert!(!s.show_menubar);
        let d = Settings::default();
        assert_eq!((d.look.mode, d.look.accent), (Mode::Dark, ACCENT));
    }

    #[test]
    fn keys_it_doesnt_know_are_kept() {
        let s = Settings::parse("future_key=7\nview=day\n");
        assert!(s.text().contains("future_key=7\n"));
    }
}
