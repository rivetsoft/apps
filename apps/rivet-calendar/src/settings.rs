//! Rivet Calendar's settings, in `~/.config/rivet-calendar/settings` as plain `key=value` lines,
//! kept by `rivet_xdg::settings`: keys a newer version wrote are kept when this one saves, and
//! checks (screenshot runs) never save.

use std::path::PathBuf;

use rivet_look::live::Appearance;
use rivet_look::theme::Mode;
use rivet_menu::bar;

/// The program, which names the settings file.
pub const PROGRAM: &str = "rivet-calendar";

/// The accent before one is picked.
const ACCENT: [u8; 3] = [0xe0, 0x57, 0x3f];

/// How the days are shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Day,
    Week,
    Month,
    Agenda,
}

impl View {
    pub fn name(self) -> &'static str {
        match self {
            View::Day => "day",
            View::Week => "week",
            View::Month => "month",
            View::Agenda => "agenda",
        }
    }

    pub fn from(s: &str) -> View {
        match s {
            "day" => View::Day,
            "week" => View::Week,
            "agenda" => View::Agenda,
            _ => View::Month,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Settings {
    /// The style, light or dark, the accent, following the desktop's colors and the text size.
    pub look: Appearance,
    /// What AI assistants may use, on the AI Tools page (docs/app-tools.md).
    pub ai: rivet_tools::Switches,
    pub view: View,
    pub show_sidebar: bool,
    /// Weeks start on Monday (else Sunday).
    pub monday_first: bool,
    /// Times as 14:00 (else 2 PM).
    pub clock_24: bool,
    /// The calendars not shown, by folder name.
    pub hidden: Vec<String>,
    /// Where the calendars are (empty: Rivet's own folder).
    pub folder: String,
    /// The menus as a bar over the toolbar (else in the toolbar's menu button).
    pub show_menubar: bool,
    /// Reminders show as notifications, whether the window is open or not.
    pub reminders: bool,
    /// The keys, with the person's own (`keys.ID=` lines).
    pub keys: rivet_look::keys::Keymap,
    /// The file as it was read, so the keys this version doesn't know are written back.
    file: rivet_xdg::settings::Settings,
}

impl PartialEq for Settings {
    fn eq(&self, o: &Settings) -> bool {
        (self.look, self.view, self.show_sidebar, self.monday_first, self.clock_24, &self.hidden, &self.folder, self.show_menubar, self.reminders, &self.keys) == (o.look, o.view, o.show_sidebar, o.monday_first, o.clock_24, &o.hidden, &o.folder, o.show_menubar, o.reminders, &o.keys)
    }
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

    /// Settings from the file's text.
    #[cfg(test)]
    pub fn parse(text: &str) -> Settings {
        Settings::from_file(rivet_xdg::settings::Settings::parse(text))
    }

    fn from_file(file: rivet_xdg::settings::Settings) -> Settings {
        let mut look = Appearance::load(&file);
        // Before the Appearance page, the calendar was dark until light was picked.
        if file.get("theme").is_none() {
            look.mode = Mode::Dark;
        }
        look.accent = file.get("accent").and_then(rivet_cal::store::parse_color).unwrap_or(ACCENT);
        Settings {
            look,
            ai: rivet_tools::Switches::from_file(&file),
            view: View::from(file.get("view").unwrap_or_default()),
            show_sidebar: file.flag("show_sidebar", true),
            monday_first: file.flag("monday_first", true),
            clock_24: file.flag("clock_24", true),
            hidden: file.get("hidden").unwrap_or_default().split(',').map(str::trim).filter(|x| !x.is_empty()).map(String::from).collect(),
            folder: file.text_or("folder", ""),
            show_menubar: bar::shown(file.get(bar::KEY), PROGRAM),
            reminders: file.flag("reminders", true),
            keys: rivet_look::keys::Keymap::load(crate::keys::ALL, &file),
            file,
        }
    }

    /// The file with these settings in it, and the keys this version doesn't know as they were.
    fn file(&self) -> rivet_xdg::settings::Settings {
        let mut f = self.file.clone();
        self.look.store(&mut f);
        self.ai.store(&mut f);
        f.set("view", self.view.name());
        f.set("show_sidebar", self.show_sidebar);
        f.set("monday_first", self.monday_first);
        f.set("clock_24", self.clock_24);
        f.set("hidden", self.hidden.join(","));
        f.set("folder", &self.folder);
        if f.get(bar::KEY).is_some() || self.show_menubar != bar::default_for(PROGRAM) {
            f.set(bar::KEY, self.show_menubar);
        }
        f.set("reminders", self.reminders);
        self.keys.store(&mut f);
        f
    }

    #[cfg(test)]
    pub fn text(&self) -> String {
        self.file().text()
    }

    pub fn save(&self) {
        let _ = self.file().save(PROGRAM);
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
