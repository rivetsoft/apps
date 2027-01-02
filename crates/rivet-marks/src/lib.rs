//! Bookmarks with no interface: the file Rivet Bookmarks keeps, the start page drawn from it, and
//! what syncing it with Burrow Bubble needs. Rivet Bookmarks' window, its start page server and Rivet
//! Cloud all read and write the one format through this crate.
//!
//! The bookmarks are ~/.local/share/rivet-bookmarks/bookmarks: a [Group] line starts a group,
//! and each link starts at its link= line, with its address and the rest on key=value lines
//! after it. Order in the file is the order shown. Lines it doesn't know are skipped, so a newer
//! file still loads. A group or link that has been synced also has an id= line, which stays with
//! it through every change; a file that was never synced has none.

#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::SystemTime;

pub mod icons;
pub mod page;
pub mod sync;

/// Checks and screenshots save nothing.
pub static NO_SAVE: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    /// Its id for syncing; empty until it's first synced.
    pub id: String,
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
        Link { id: String::new(), name: String::new(), url: String::new(), note: String::new(), tags: Vec::new(), icon: String::new(), favorite: true }
    }
}

impl Link {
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
    /// Its id for syncing; empty until it's first synced.
    pub id: String,
    pub name: String,
    /// A character or two shown before the name (such as an emoji).
    pub icon: String,
    /// Whether AI may read the group on Burrow Bubble: "yes", "no", or empty to follow the
    /// Bookmarks switch there. Only the server changes it; a computer keeps what it was told.
    pub ai: String,
    pub links: Vec<Link>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Book {
    pub groups: Vec<Group>,
}

const HEADER: &str = "# Rivet Bookmarks. A [Group] line starts a group; each link starts at its link= line,\n# with url=, note=, tags= (comma-separated), icon= and favorite=no on the lines after it.\n";

/// One line of a value: a line break would end it.
pub fn one_line(s: &str) -> String {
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
                match k {
                    "icon" => g.icon = v.to_string(),
                    "id" => g.id = v.to_string(),
                    "ai" => g.ai = v.to_string(),
                    _ => {}
                }
                continue;
            }
            let Some(link) = g.links.last_mut() else { continue };
            match k {
                "id" => link.id = v.to_string(),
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
            if !g.id.is_empty() {
                out.push_str(&format!("id={}\n", one_line(&g.id)));
            }
            if !g.icon.is_empty() {
                out.push_str(&format!("icon={}\n", one_line(&g.icon)));
            }
            if !g.ai.is_empty() {
                out.push_str(&format!("ai={}\n", one_line(&g.ai)));
            }
            for l in &g.links {
                out.push_str(&format!("\nlink={}\n", one_line(&l.name)));
                if !l.id.is_empty() {
                    out.push_str(&format!("id={}\n", one_line(&l.id)));
                }
                out.push_str(&format!("url={}\n", one_line(&l.url)));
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
                    self.groups.push(Group { name: g.name.clone(), icon: g.icon.clone(), ..Default::default() });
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
    rivet_xdg::places::data_home().join("rivet-bookmarks")
}

pub fn book_path() -> PathBuf {
    data_dir().join("bookmarks")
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
