//! The bookmarks and the settings, in plain files a person can edit.
//!
//! The bookmarks are `~/.local/share/rivet-bookmarks/bookmarks`: a `[Group]` line starts a group,
//! and each link starts at its `link=` line, with its address and the rest on `key=value` lines
//! after it. Order in the file is the order shown. Lines it doesn't know are skipped, so a newer
//! file still loads. The settings are `~/.config/rivet-bookmarks/settings`, `key=value` lines.

use std::path::PathBuf;
use std::sync::atomic::Ordering;

use rivet_xdg::places;

pub use rivet_marks::{Book, Group, Link, NO_SAVE, book_path, changed, data_dir, normalize_url, one_line, write_atomic};

/// The start page's port when none is set. Below the range Linux hands out for outgoing
/// connections (32768 and up), so nothing else takes it by chance; listed for no service in
/// /etc/services; and clear of the ports development servers use (3000, Astro's 4321 and up,
/// Vite's 5173, 8000 and 8080).
pub const DEFAULT_PORT: u16 = 7718;

/// Pictures chosen for links, and ones that came in a browser's bookmarks file.
pub fn icons_dir() -> PathBuf {
    data_dir().join("icons")
}

pub fn config_dir() -> PathBuf {
    places::config_home().join("rivet-bookmarks")
}

pub fn settings_path() -> PathBuf {
    config_dir().join("settings")
}

pub fn cache_dir() -> PathBuf {
    places::cache_home().join("rivet-bookmarks")
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// The app's own style (None: the desktop's).
    pub style: Option<rivet_look::style::Style>,
    /// Light, dark or the system's, and the accent, used when the desktop's colors aren't followed.
    pub theme: rivet_look::theme::Mode,
    pub accent: [u8; 3],
    pub follow_desktop_colors: bool,
    /// Text size in points; 0 follows the desktop's.
    pub text_size: f32,
    /// The start page's port, on 127.0.0.1.
    pub port: u16,
    /// The web search for the start page's box, with %s where the words go.
    pub search: String,
    /// The start page's title.
    pub title: String,
    /// A picture behind the start page; empty follows Rivet Shell's wallpaper.
    pub wallpaper: String,
    /// Links on the start page open in a new tab.
    pub new_tab: bool,
    /// The start page shows only favorites until the star is turned off.
    pub favorites_first: bool,
    /// The bookmarks sync with the Burrow Bubble server this computer is paired with.
    pub sync: bool,
    /// The menus in a bar along the top of the window, instead of behind the toolbar's menu button.
    pub show_menubar: bool,
    /// What AI assistants may use, on the AI Tools page (docs/app-tools.md).
    pub ai: rivet_tools::Switches,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            style: None,
            theme: rivet_look::theme::Mode::System,
            accent: [0x35, 0x84, 0xe4],
            follow_desktop_colors: true,
            text_size: 0.0,
            port: DEFAULT_PORT,
            search: "https://duckduckgo.com/?q=%s".into(),
            title: "Start".into(),
            wallpaper: String::new(),
            new_tab: false,
            favorites_first: false,
            sync: false,
            show_menubar: rivet_menu::bar::default_for("rivet-bookmarks"),
            ai: rivet_tools::Switches::default(),
        }
    }
}

impl Settings {
    pub fn parse(text: &str) -> Settings {
        let f = rivet_xdg::settings::Settings::parse(text);
        let d = Settings::default();
        let yes = |k: &str, default: bool| f.get(k).map(|v| matches!(v, "true" | "yes" | "1")).unwrap_or(default);
        let look = rivet_look::live::Appearance::load(&f);
        Settings {
            style: look.style,
            theme: look.mode,
            accent: look.accent,
            follow_desktop_colors: yes("follow_desktop_colors", d.follow_desktop_colors),
            text_size: look.text_size,
            port: f.get("port").and_then(|v| v.parse().ok()).filter(|p| *p >= 1024).unwrap_or(DEFAULT_PORT),
            search: f.get("search").filter(|v| v.contains("%s")).map(str::to_string).unwrap_or(d.search),
            title: f.text_or("title", &d.title),
            wallpaper: f.text_or("wallpaper", &d.wallpaper),
            new_tab: yes("new_tab", d.new_tab),
            favorites_first: yes("favorites_first", d.favorites_first),
            sync: yes("sync", d.sync),
            show_menubar: rivet_menu::bar::shown(f.get(rivet_menu::bar::KEY), "rivet-bookmarks"),
            ai: rivet_tools::Switches::from_file(&f),
        }
    }

    pub fn text(&self) -> String {
        // sync= is written only once it's on, so a file from before stays as it was. The switch
        // Burrow Bubble keeps wins over it; the line stays for a computer not paired now, and for
        // an older version of the app.
        let sync = if self.sync { "sync=true\n" } else { "" };
        let theme = match self.theme {
            rivet_look::theme::Mode::Light => "light",
            rivet_look::theme::Mode::Dark => "dark",
            _ => "system",
        };
        let [r, g, b] = self.accent;
        format!(
            "style={}\ntheme={theme}\naccent=#{r:02x}{g:02x}{b:02x}\nfollow_desktop_colors={}\ntext_size={}\nport={}\nsearch={}\ntitle={}\nwallpaper={}\nnew_tab={}\nfavorites_first={}\nshow_menubar={}\n{sync}",
            rivet_look::style::override_name(self.style),
            self.follow_desktop_colors,
            self.text_size,
            self.port,
            one_line(&self.search),
            one_line(&self.title),
            one_line(&self.wallpaper),
            self.new_tab,
            self.favorites_first,
            self.show_menubar
        )
    }

    /// The settings file, with the sync switch Burrow Bubble keeps (`burrow_bubble_client::apps`), so
    /// Rivet Manager turns the same one. The file's `sync=` line carries over the first time
    /// this computer is paired.
    pub fn load() -> Settings {
        let text = std::fs::read_to_string(settings_path()).unwrap_or_default();
        Settings::with_switch(&text, |was| burrow_bubble_client::apps::claim(burrow_bubble_client::apps::BOOKMARKS.id, was))
    }

    /// The settings in a file's text, with the sync switch `claim` gives for the file's line.
    fn with_switch(text: &str, claim: impl FnOnce(bool) -> bool) -> Settings {
        let mut s = Settings::parse(text);
        s.sync = claim(s.sync);
        s
    }

    /// Write the settings over the file's own lines, so keys a newer version wrote stay. `sync=`
    /// leaves the file when it's turned off, as it was before it was ever on.
    pub fn save(&self) {
        if NO_SAVE.load(Ordering::Relaxed) {
            return;
        }
        let mut f = rivet_xdg::settings::Settings::read(&settings_path());
        f.update(&self.text());
        self.ai.store(&mut f);
        if !self.sync {
            f.remove("sync");
        }
        let _ = f.write(&settings_path());
    }

    /// The window's look, from these settings.
    pub fn choice(&self) -> rivet_look::live::Choice {
        rivet_look::live::Choice { mode: self.theme, accent: self.accent, follow_desktop_colors: self.follow_desktop_colors, text_size: self.text_size }
    }

    /// The start page's address.
    pub fn address(&self) -> String {
        format!("http://127.0.0.1:{}/", self.port)
    }
}

/// Made-up bookmarks for checks and screenshots: nothing of anyone's own.
pub fn sample() -> Book {
    let l = |name: &str, url: &str, note: &str, tags: &[&str]| Link { name: name.into(), url: url.into(), note: note.into(), tags: tags.iter().map(|t| t.to_string()).collect(), ..Default::default() };
    Book {
        groups: vec![
            Group {
                id: String::new(),
                ai: String::new(),
                name: "Daily".into(),
                icon: "☀".into(),
                links: vec![l("Mail", "https://mail.example.org", "", &["personal"]), l("Calendar", "https://calendar.example.org", "", &["personal"]), l("News", "https://news.example.org", "Morning headlines", &[]), l("Weather", "https://weather.example.org", "", &[])],
            },
            Group {
                id: String::new(),
                ai: String::new(),
                name: "Work".into(),
                icon: "🔧".into(),
                links: vec![
                    l("Tickets", "https://tickets.example.com", "Support queue", &["internal"]),
                    l("Docs", "https://docs.example.com", "", &["internal"]),
                    l("Staging", "https://staging.example.com", "", &["staging"]),
                    l("Local site", "http://localhost:3300/", "", &["dev"]),
                    l("Analytics", "https://analytics.example.com", "", &[]),
                ],
            },
            Group {
                id: String::new(),
                ai: String::new(),
                name: "Projects".into(),
                icon: "💻".into(),
                links: vec![l("Rivet Apps", "https://github.com/rivetsoft/apps", "The apps and shared crates", &["code"]), l("Rivet website", "https://rivetsoft.github.io", "", &["code"]), l("Crates", "https://crates.io", "", &[])],
            },
            Group {
                id: String::new(),
                ai: String::new(),
                name: "Watch and listen".into(),
                icon: "🎬".into(),
                links: vec![l("Music", "https://music.example.net", "", &["music"]), l("Films", "https://films.example.net", "", &["media"]), l("Podcasts", "https://podcasts.example.net", "", &["media"])],
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_marks::host_of;

    #[test]
    fn settings_round_trip_and_old_files_keep_their_defaults() {
        let s = Settings { theme: rivet_look::theme::Mode::Dark, accent: [0x2e, 0xc2, 0x7e], follow_desktop_colors: false, text_size: 15.0, title: "Home".into(), new_tab: true, ..Settings::default() };
        let back = Settings::parse(&s.text());
        assert_eq!((back.theme, back.accent, back.follow_desktop_colors, back.text_size, back.title.as_str(), back.new_tab), (rivet_look::theme::Mode::Dark, [0x2e, 0xc2, 0x7e], false, 15.0, "Home", true));
        let old = Settings::parse("style=retro\nport=7718\n");
        assert!(old.follow_desktop_colors && old.theme == rivet_look::theme::Mode::System && old.text_size == 0.0);
    }

    #[test]
    fn round_trip() {
        let mut b = sample();
        b.groups[0].links[0].favorite = false;
        b.groups[1].links[1].icon = "icons/docs.png".into();
        let text = b.text();
        assert_eq!(Book::parse(&text), b);
        assert_eq!(Book::parse(&text).text(), text);
    }

    #[test]
    fn reads_by_hand_and_skips_what_it_does_not_know() {
        let b = Book::parse("link=Loose\nurl=https://a.example\n\n[ Work ]\nicon=🔧\nfuture=1\nlink=Docs\nurl = https://docs.example \ntags= a, ,b \nfavorite=no\ncolor=red\n");
        assert_eq!(b.groups.len(), 2);
        assert_eq!(b.groups[0].name, "Bookmarks");
        assert_eq!(b.groups[1].name, "Work");
        assert_eq!(b.groups[1].icon, "🔧");
        let d = &b.groups[1].links[0];
        assert_eq!((d.url.as_str(), d.tags.clone(), d.favorite), ("https://docs.example", vec!["a".to_string(), "b".to_string()], false));
    }

    #[test]
    fn values_stay_on_their_line() {
        let b = Book { groups: vec![Group { id: String::new(), ai: String::new(), name: "A [b]\nc".into(), icon: String::new(), links: vec![Link { name: "x\ny".into(), url: "https://e.x".into(), tags: vec!["a,b".into()], ..Default::default() }] }] };
        let p = Book::parse(&b.text());
        assert_eq!(p.groups[0].name, "A b c");
        assert_eq!(p.groups[0].links[0].name, "x y");
        assert_eq!(p.groups[0].links[0].tags, vec!["a b".to_string()]);
    }

    #[test]
    fn moves_and_merges() {
        let mut b = sample();
        let first = b.groups[1].links[0].name.clone();
        b.move_link((1, 0), (1, 3));
        assert_eq!(b.groups[1].links[2].name, first);
        b.move_link((1, 2), (0, 0));
        assert_eq!(b.groups[0].links[0].name, first);
        b.move_group(3, 0);
        assert_eq!(b.groups[0].name, "Watch and listen");
        let n = b.link_count();
        let added = b.merge(sample());
        assert_eq!(b.link_count(), n + added);
        assert_eq!(added, 1, "only the moved link is new to its old group");
    }

    #[test]
    fn hosts_and_addresses() {
        assert_eq!(host_of("https://www.Example.org:8443/a?b"), "example.org");
        assert_eq!(host_of("http://user@nas.lan/"), "nas.lan");
        assert_eq!(normalize_url("example.org"), "https://example.org");
        assert_eq!(normalize_url("start.local/x"), "http://start.local/x");
        assert_eq!(normalize_url("localhost:3000"), "http://localhost:3000");
        assert_eq!(normalize_url("https://a.b"), "https://a.b");
    }

    #[test]
    fn settings_round_trip() {
        let s = Settings { style: Some(rivet_look::style::Style::Retro), port: 9000, new_tab: true, ..Default::default() };
        assert_eq!(Settings::parse(&s.text()), s);
        assert_eq!(Settings::parse("port=80\nsearch=nothing\n").port, DEFAULT_PORT);
        assert_eq!(Settings::parse("search=nothing\n").search, Settings::default().search);
    }

    #[test]
    fn the_sync_switch_carries_over_to_burrow_bubble_and_wins_after() {
        use burrow_bubble_client::apps::{BOOKMARKS, claim_in, set_in};
        let base = std::env::temp_dir().join(format!("rivet-bookmarks-switch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let file = Settings { sync: true, port: 9000, ..Default::default() }.text();
        assert!(Settings::with_switch(&file, |was| claim_in(&base, BOOKMARKS.id, was, false)).sync, "not paired: the file's line, and nothing written");
        assert!(!base.exists());
        assert!(Settings::with_switch(&file, |was| claim_in(&base, BOOKMARKS.id, was, true)).sync, "paired: the line carries over");
        set_in(&base, BOOKMARKS.id, false).unwrap();
        let s = Settings::with_switch(&file, |was| claim_in(&base, BOOKMARKS.id, was, true));
        assert!(!s.sync, "turned off elsewhere, such as in Rivet Manager");
        assert_eq!(s.port, 9000, "the rest of the file reads as before");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn sync_stays_out_of_the_files_until_it_is_turned_on() {
        let off = Settings::default().text();
        assert!(!off.contains("sync"), "{off}");
        let on = Settings { sync: true, ..Default::default() };
        assert_eq!(Settings::parse(&on.text()), on);
        let text = sample().text();
        assert!(!text.contains("id="), "{text}");
        assert_eq!(Book::parse(&text).text(), text);
    }
}
