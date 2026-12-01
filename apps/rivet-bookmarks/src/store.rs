//! The bookmarks and the settings, in plain files a person can edit.
//!
//! The bookmarks are `~/.local/share/rivet-bookmarks/bookmarks`: a `[Group]` line starts a group,
//! and each link starts at its `link=` line, with its address and the rest on `key=value` lines
//! after it. Order in the file is the order shown. Lines it doesn't know are skipped, so a newer
//! file still loads. The settings are `~/.config/rivet-bookmarks/settings`, `key=value` lines.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::SystemTime;

use rivet_xdg::places;

/// Checks and screenshots save nothing.
pub static NO_SAVE: AtomicBool = AtomicBool::new(false);

/// The start page's port when none is set. Below the range Linux hands out for outgoing
/// connections (32768 and up), so nothing else takes it by chance; listed for no service in
/// /etc/services; and clear of the ports development servers use (3000, Astro's 4321 and up,
/// Vite's 5173, 8000 and 8080).
pub const DEFAULT_PORT: u16 = 7718;

#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub name: String,
    pub url: String,
    /// A line under the name.
    pub note: String,
    pub tags: Vec<String>,
    /// Empty: the site's own icon, fetched. A web address: that picture, fetched once. Else a
    /// picture's path, relative to the data folder or absolute.
    pub icon: String,
    pub favorite: bool,
}

impl Default for Link {
    fn default() -> Self {
        Link { name: String::new(), url: String::new(), note: String::new(), tags: Vec::new(), icon: String::new(), favorite: true }
    }
}

impl Link {
    #[cfg(test)]
    pub fn new(name: &str, url: &str) -> Link {
        Link { name: name.into(), url: url.into(), ..Default::default() }
    }

    /// The site's host name, for the line under a link and its icon.
    pub fn host(&self) -> String {
        host_of(&self.url)
    }

    /// What's shown: its name, else its host.
    pub fn title(&self) -> String {
        if self.name.trim().is_empty() { self.host() } else { self.name.clone() }
    }
}

/// The host of a web address, without `www.`.
pub fn host_of(url: &str) -> String {
    let rest = url.split_once("://").map(|(_, r)| r).unwrap_or(url);
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = host.rsplit_once('@').map(|(_, h)| h).unwrap_or(host);
    let host = if host.starts_with('[') { host } else { host.split(':').next().unwrap_or(host) };
    host.trim_start_matches("www.").to_ascii_lowercase()
}

/// An address as typed, made one a browser opens: `example.org` gets `https://`.
pub fn normalize_url(typed: &str) -> String {
    let t = typed.trim();
    if t.is_empty() || t.contains("://") || t.starts_with("mailto:") || t.starts_with("about:") || t.starts_with("file:") {
        return t.to_string();
    }
    let local = t.starts_with("localhost") || t.starts_with("127.") || t.split(['/', ':']).next().is_some_and(|h| h.ends_with(".local") || h.ends_with(".lan"));
    format!("{}://{t}", if local { "http" } else { "https" })
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Group {
    pub name: String,
    /// A character or two shown before the name (HomeLink's groups have an emoji).
    pub icon: String,
    pub links: Vec<Link>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Book {
    pub groups: Vec<Group>,
}

const HEADER: &str = "# Rivet Bookmarks. A [Group] line starts a group; each link starts at its link= line,\n# with url=, note=, tags= (comma-separated), icon= and favorite=no on the lines after it.\n";

/// One line of a value: a line break would end it.
fn one_line(s: &str) -> String {
    s.replace(['\n', '\r'], " ").trim().to_string()
}

impl Book {
    pub fn parse(text: &str) -> Book {
        let mut book = Book::default();
        // Keys before the first link describe the group; after it, the link.
        let mut in_link = false;
        for line in text.lines() {
            let l = line.trim();
            if l.is_empty() || l.starts_with('#') {
                continue;
            }
            if l.starts_with('[') && l.ends_with(']') && l.len() >= 2 {
                book.groups.push(Group { name: l[1..l.len() - 1].trim().to_string(), ..Default::default() });
                in_link = false;
                continue;
            }
            let Some((k, v)) = l.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim());
            if k == "link" {
                if book.groups.is_empty() {
                    book.groups.push(Group { name: "Bookmarks".into(), ..Default::default() });
                }
                book.groups.last_mut().unwrap().links.push(Link { name: v.to_string(), ..Default::default() });
                in_link = true;
                continue;
            }
            let Some(g) = book.groups.last_mut() else { continue };
            if !in_link {
                if k == "icon" {
                    g.icon = v.to_string();
                }
                continue;
            }
            let Some(link) = g.links.last_mut() else { continue };
            match k {
                "url" => link.url = v.to_string(),
                "note" => link.note = v.to_string(),
                "tags" => link.tags = v.split(',').map(str::trim).filter(|t| !t.is_empty()).map(String::from).collect(),
                "icon" => link.icon = v.to_string(),
                "favorite" => link.favorite = !matches!(v, "no" | "false" | "0"),
                _ => {}
            }
        }
        book
    }

    pub fn text(&self) -> String {
        let mut out = String::from(HEADER);
        for g in &self.groups {
            out.push_str(&format!("\n[{}]\n", one_line(&g.name).replace(['[', ']'], "")));
            if !g.icon.is_empty() {
                out.push_str(&format!("icon={}\n", one_line(&g.icon)));
            }
            for l in &g.links {
                out.push_str(&format!("\nlink={}\nurl={}\n", one_line(&l.name), one_line(&l.url)));
                if !l.note.is_empty() {
                    out.push_str(&format!("note={}\n", one_line(&l.note)));
                }
                if !l.tags.is_empty() {
                    out.push_str(&format!("tags={}\n", l.tags.iter().map(|t| one_line(t).replace(',', " ")).collect::<Vec<_>>().join(", ")));
                }
                if !l.icon.is_empty() {
                    out.push_str(&format!("icon={}\n", one_line(&l.icon)));
                }
                if !l.favorite {
                    out.push_str("favorite=no\n");
                }
            }
        }
        out
    }

    pub fn load() -> Book {
        std::fs::read_to_string(book_path()).map(|t| Book::parse(&t)).unwrap_or_default()
    }

    pub fn save(&self) -> std::io::Result<()> {
        if NO_SAVE.load(Ordering::Relaxed) {
            return Ok(());
        }
        write_atomic(&book_path(), &self.text())
    }

    pub fn links(&self) -> impl Iterator<Item = (usize, usize, &Link)> {
        self.groups.iter().enumerate().flat_map(|(gi, g)| g.links.iter().enumerate().map(move |(li, l)| (gi, li, l)))
    }

    pub fn link_count(&self) -> usize {
        self.groups.iter().map(|g| g.links.len()).sum()
    }

    /// Add another book's groups: a group with the same name takes the new links into it, and a
    /// link whose address is already in that group is left out. Returns the links added.
    pub fn merge(&mut self, other: Book) -> usize {
        let mut added = 0;
        for g in other.groups {
            let i = match self.groups.iter().position(|x| x.name.eq_ignore_ascii_case(&g.name)) {
                Some(i) => i,
                None => {
                    self.groups.push(Group { name: g.name.clone(), icon: g.icon.clone(), links: Vec::new() });
                    self.groups.len() - 1
                }
            };
            let mine = &mut self.groups[i];
            if mine.icon.is_empty() {
                mine.icon = g.icon;
            }
            for l in g.links {
                if !mine.links.iter().any(|m| m.url == l.url) {
                    mine.links.push(l);
                    added += 1;
                }
            }
        }
        added
    }

    /// Move a link to another place: to group `to.0`, before the link now at `to.1` (its length:
    /// at the end).
    pub fn move_link(&mut self, from: (usize, usize), to: (usize, usize)) {
        let (Some(fg), Some(tg)) = (self.groups.get(from.0), self.groups.get(to.0)) else { return };
        if from.1 >= fg.links.len() || to.1 > tg.links.len() {
            return;
        }
        let link = self.groups[from.0].links.remove(from.1);
        let mut at = to.1;
        if from.0 == to.0 && from.1 < at {
            at -= 1;
        }
        self.groups[to.0].links.insert(at, link);
    }

    /// Move a group before the one now at `to` (the count: to the end).
    pub fn move_group(&mut self, from: usize, to: usize) {
        if from >= self.groups.len() || to > self.groups.len() {
            return;
        }
        let g = self.groups.remove(from);
        self.groups.insert(if from < to { to - 1 } else { to }, g);
    }
}

pub fn data_dir() -> PathBuf {
    places::data_home().join("rivet-bookmarks")
}

pub fn book_path() -> PathBuf {
    data_dir().join("bookmarks")
}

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

/// When a file was last written (None: it isn't there).
pub fn changed(p: &Path) -> Option<SystemTime> {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
}

/// Write a whole file at once: a reader never sees half of it.
pub fn write_atomic(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, path)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// The app's own style (None: the desktop's).
    pub style: Option<rivet_look::style::Style>,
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
}

impl Default for Settings {
    fn default() -> Self {
        Settings { style: None, port: DEFAULT_PORT, search: "https://duckduckgo.com/?q=%s".into(), title: "Start".into(), wallpaper: String::new(), new_tab: false, favorites_first: false }
    }
}

impl Settings {
    pub fn parse(text: &str) -> Settings {
        let mut s = Settings::default();
        for (k, v) in text.lines().filter(|l| !l.trim_start().starts_with('#')).filter_map(|l| l.split_once('=')) {
            let v = v.trim();
            let yes = matches!(v, "true" | "yes" | "1");
            match k.trim() {
                "style" => s.style = rivet_look::style::parse_override(v),
                "port" => s.port = v.parse().ok().filter(|p| *p >= 1024).unwrap_or(DEFAULT_PORT),
                "search" if v.contains("%s") => s.search = v.to_string(),
                "title" => s.title = v.to_string(),
                "wallpaper" => s.wallpaper = v.to_string(),
                "new_tab" => s.new_tab = yes,
                "favorites_first" => s.favorites_first = yes,
                _ => {}
            }
        }
        s
    }

    pub fn text(&self) -> String {
        format!("style={}\nport={}\nsearch={}\ntitle={}\nwallpaper={}\nnew_tab={}\nfavorites_first={}\n", rivet_look::style::override_name(self.style), self.port, one_line(&self.search), one_line(&self.title), one_line(&self.wallpaper), self.new_tab, self.favorites_first)
    }

    pub fn load() -> Settings {
        std::fs::read_to_string(settings_path()).map(|t| Settings::parse(&t)).unwrap_or_default()
    }

    pub fn save(&self) {
        if NO_SAVE.load(Ordering::Relaxed) {
            return;
        }
        let _ = write_atomic(&settings_path(), &self.text());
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
                name: "Daily".into(),
                icon: "☀".into(),
                links: vec![l("Mail", "https://mail.example.org", "", &["personal"]), l("Calendar", "https://calendar.example.org", "", &["personal"]), l("News", "https://news.example.org", "Morning headlines", &[]), l("Weather", "https://weather.example.org", "", &[])],
            },
            Group {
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
            Group { name: "Projects".into(), icon: "💻".into(), links: vec![l("Rivet Apps", "https://github.com/rivetsoft/apps", "The apps and shared crates", &["code"]), l("Rivet website", "https://rivetsoft.github.io", "", &["code"]), l("Crates", "https://crates.io", "", &[])] },
            Group { name: "Watch and listen".into(), icon: "🎬".into(), links: vec![l("Music", "https://music.example.net", "", &["music"]), l("Films", "https://films.example.net", "", &["media"]), l("Podcasts", "https://podcasts.example.net", "", &["media"])] },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let b = Book { groups: vec![Group { name: "A [b]\nc".into(), icon: String::new(), links: vec![Link { name: "x\ny".into(), url: "https://e.x".into(), tags: vec!["a,b".into()], ..Default::default() }] }] };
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
        assert_eq!(normalize_url("homelink.local/x"), "http://homelink.local/x");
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
}
