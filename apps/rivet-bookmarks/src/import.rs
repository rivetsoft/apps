//! Bookmarks in from elsewhere and out again: HomeLink's `links.json` and `config.json`, and
//! the bookmarks file every browser exports and imports (Netscape's HTML format).
//!
//! HomeLink's files are only read. Its icons that point at HomeLink's own pictures are copied
//! into Rivet Bookmarks' icons folder, so they keep showing once HomeLink is stopped.

use std::path::{Path, PathBuf};

use base64::Engine;
use serde_json::{Value, json};

use crate::icons;
use crate::store::{Book, Group, Link, Settings};

/// A HomeLink found on this computer: its folder, and the service that runs it, if any.
#[derive(Clone, Debug, PartialEq)]
pub struct HomeLink {
    pub dir: PathBuf,
    pub service: Option<Service>,
}

/// A systemd service that runs HomeLink.
#[derive(Clone, Debug, PartialEq)]
pub struct Service {
    pub unit: String,
    /// A service of this user's (`systemctl --user`), else the system's.
    pub user: bool,
}

/// HomeLink's links, in its folder.
pub fn links_json(dir: &Path) -> PathBuf {
    dir.join("src/data/links.json")
}

/// The folder a unit file starts its program in.
fn working_dir(unit_text: &str) -> Option<PathBuf> {
    unit_text.lines().filter_map(|l| l.trim().strip_prefix("WorkingDirectory=")).map(|v| PathBuf::from(v.trim().trim_start_matches('-'))).next()
}

/// Look for HomeLink: the folder its service runs in, then the usual places in the home folder.
pub fn find() -> Option<HomeLink> {
    let home = rivet_xdg::places::home();
    let units = [(rivet_xdg::places::config_home().join("systemd/user"), true), (PathBuf::from("/etc/systemd/user"), true), (PathBuf::from("/etc/systemd/system"), false)];
    for (dir, user) in &units {
        let Ok(rd) = std::fs::read_dir(dir) else { continue };
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if !name.to_ascii_lowercase().contains("homelink") || !name.ends_with(".service") {
                continue;
            }
            if let Some(d) = std::fs::read_to_string(e.path()).ok().and_then(|t| working_dir(&t))
                && links_json(&d).is_file()
            {
                return Some(HomeLink { dir: d, service: Some(Service { unit: name, user: *user }) });
            }
        }
    }
    for rel in ["Documents/HomeLink", "HomeLink", "homelink", "Projects/HomeLink", "projects/homelink", "code/HomeLink", "src/HomeLink", "Documents/homelink"] {
        let d = home.join(rel);
        if links_json(&d).is_file() {
            return Some(HomeLink { dir: d, service: None });
        }
    }
    None
}

/// What an import brought.
#[derive(Debug, Default)]
pub struct Imported {
    pub book: Book,
    /// The start page's title, when the import had one.
    pub title: Option<String>,
}

/// Read HomeLink's folder (or its `links.json` itself). `config.json` beside it gives the title;
/// its colors are left behind, because the start page takes the desktop's.
pub fn homelink(path: &Path) -> Result<Imported, String> {
    let (dir, links) = if path.is_dir() {
        let l = links_json(path);
        (path.to_path_buf(), if l.is_file() { l } else { path.join("links.json") })
    } else {
        // .../src/data/links.json: HomeLink's folder is two up.
        (path.parent().and_then(|p| p.parent()).and_then(|p| p.parent()).map(Path::to_path_buf).unwrap_or_default(), path.to_path_buf())
    };
    let text = std::fs::read_to_string(&links).map_err(|_| format!("There's no links.json in {}.", path.display()))?;
    let mut book = homelink_links(&text)?;
    for l in book.groups.iter_mut().flat_map(|g| g.links.iter_mut()) {
        l.icon = homelink_icon(&l.icon, &l.name, &dir);
    }
    let config = links.with_file_name("config.json");
    let title = std::fs::read_to_string(config).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).and_then(|v| v.get("title").and_then(Value::as_str).map(String::from)).filter(|t| !t.trim().is_empty());
    Ok(Imported { book, title })
}

/// HomeLink's `links.json`: categories of links.
pub fn homelink_links(text: &str) -> Result<Book, String> {
    let v: Value = serde_json::from_str(text).map_err(|e| format!("links.json couldn't be read: {e}"))?;
    let cats = v.get("categories").and_then(Value::as_array).ok_or("links.json has no categories.")?;
    let s = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").trim().to_string();
    let groups = cats
        .iter()
        .map(|c| Group {
            name: s(c, "name"),
            icon: s(c, "icon"),
            links: c
                .get("links")
                .and_then(Value::as_array)
                .map(|ls| {
                    ls.iter()
                        .map(|l| Link {
                            name: s(l, "title"),
                            url: s(l, "url"),
                            note: s(l, "description"),
                            tags: l.get("tags").and_then(Value::as_array).map(|t| t.iter().filter_map(Value::as_str).map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect()).unwrap_or_default(),
                            icon: s(l, "icon"),
                            favorite: l.get("favorite").and_then(Value::as_bool).unwrap_or(true),
                        })
                        .filter(|l| !l.url.is_empty())
                        .collect()
                })
                .unwrap_or_default(),
        })
        .collect();
    Ok(Book { groups })
}

/// A HomeLink icon: one of HomeLink's own pictures (`/icons/x.png`, or the same on its own
/// address) is copied in and kept; a picture elsewhere on the web stays its address.
fn homelink_icon(icon: &str, name: &str, dir: &Path) -> String {
    let path = match icon.split_once("://") {
        Some((_, rest)) => {
            let host = rest.split('/').next().unwrap_or("");
            if !(host.starts_with("homelink") || host.starts_with("localhost") || host.starts_with("127.")) {
                return icon.to_string();
            }
            rest[host.len()..].to_string()
        }
        None => icon.to_string(),
    };
    if !path.starts_with('/') {
        return icon.to_string();
    }
    let file = dir.join("public").join(path.trim_start_matches('/'));
    icons::keep_file(&file, name).unwrap_or_else(|_| icon.to_string())
}

/// HomeLink's `links.json` from a book, for going back.
pub fn to_homelink(book: &Book) -> String {
    let cats: Vec<Value> = book
        .groups
        .iter()
        .map(|g| {
            let links: Vec<Value> = g
                .links
                .iter()
                .map(|l| {
                    let mut o = json!({"title": l.name, "url": l.url, "description": l.note, "icon": if l.icon.starts_with("http") { l.icon.as_str() } else { "" }, "tags": l.tags});
                    if !l.favorite {
                        o["favorite"] = json!(false);
                    }
                    o
                })
                .collect();
            json!({"name": g.name, "icon": g.icon, "links": links})
        })
        .collect();
    serde_json::to_string_pretty(&json!({ "categories": cats })).unwrap_or_default() + "\n"
}

/// Text in HTML, with the five entities every browser writes made plain again.
fn unescape(s: &str) -> String {
    s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'").replace("&#x27;", "'").replace("&amp;", "&").trim().to_string()
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// An attribute of a tag, read case-blind.
fn attr(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let at = lower.find(&format!(" {name}=\""))? + name.len() + 3;
    let end = tag[at..].find('"')?;
    Some(unescape(&tag[at..at + end]))
}

/// A browser's exported bookmarks. Each folder becomes a group named for it (`Parent / Child`
/// for one inside another), keeping its links in order; links outside any folder go in Imported.
/// Icons that come inside the file are kept when `keep_icons`.
pub fn browser_html(html: &str, keep_icons: bool) -> Book {
    let mut book = Book::default();
    let mut folders: Vec<String> = Vec::new();
    // A folder's name comes before the list it opens.
    let mut pending: Option<String> = None;
    let lower = html.to_ascii_lowercase();
    let mut i = 0;
    while let Some(off) = lower[i..].find('<') {
        let start = i + off;
        let end = lower[start..].find('>').map(|j| start + j + 1).unwrap_or(lower.len());
        let tag = &lower[start..end];
        i = end;
        if tag.starts_with("<h3") {
            let close = lower[end..].find("</h3>").map(|j| end + j).unwrap_or(end);
            pending = Some(unescape(&html[end..close]));
            i = close;
        } else if tag.starts_with("<dl") {
            folders.push(pending.take().unwrap_or_default());
        } else if tag.starts_with("</dl") {
            folders.pop();
        } else if tag.starts_with("<a ") {
            let close = lower[end..].find("</a>").map(|j| end + j).unwrap_or(end);
            let raw_tag = &html[start..end];
            let Some(url) = attr(raw_tag, "href").filter(|u| !u.is_empty() && !u.starts_with("place:") && !u.starts_with("javascript:")) else {
                i = close;
                continue;
            };
            let name = unescape(&html[end..close]);
            let path: Vec<&str> = folders.iter().map(String::as_str).filter(|f| !f.is_empty()).collect();
            let group = if path.is_empty() { "Imported".to_string() } else { path.join(" / ") };
            let tags = attr(raw_tag, "tags").map(|t| t.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()).unwrap_or_default();
            let mut link = Link { name, url, tags, ..Default::default() };
            if keep_icons
                && let Some(data) = attr(raw_tag, "icon").and_then(|d| d.split_once("base64,").map(|(_, b)| b.to_string()))
                && let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(data.trim())
                && let Ok(v) = icons::keep(&bytes, &link.title())
            {
                link.icon = v;
            }
            match book.groups.iter_mut().find(|g| g.name == group) {
                Some(g) => g.links.push(link),
                None => book.groups.push(Group { name: group, icon: String::new(), links: vec![link] }),
            }
            i = close;
        }
    }
    book
}

/// The bookmarks as a file any browser imports: a folder per group.
pub fn to_browser_html(book: &Book) -> String {
    let mut out = String::from("<!DOCTYPE NETSCAPE-Bookmark-file-1>\n<!-- Exported by Rivet Bookmarks. -->\n<META HTTP-EQUIV=\"Content-Type\" CONTENT=\"text/html; charset=UTF-8\">\n<TITLE>Bookmarks</TITLE>\n<H1>Bookmarks</H1>\n<DL><p>\n");
    for g in &book.groups {
        out.push_str(&format!("    <DT><H3>{}</H3>\n    <DL><p>\n", escape(&g.name)));
        for l in &g.links {
            let tags = if l.tags.is_empty() { String::new() } else { format!(" TAGS=\"{}\"", escape(&l.tags.join(","))) };
            out.push_str(&format!("        <DT><A HREF=\"{}\"{tags}>{}</A>\n", escape(&l.url), escape(&l.title())));
            if !l.note.is_empty() {
                out.push_str(&format!("        <DD>{}\n", escape(&l.note)));
            }
        }
        out.push_str("    </DL><p>\n");
    }
    out.push_str("</DL><p>\n");
    out
}

/// Read a file of bookmarks, whichever kind it is: HomeLink's folder or links.json, or a
/// browser's exported HTML.
pub fn read(path: &Path) -> Result<Imported, String> {
    if path.is_dir() || path.extension().is_some_and(|e| e.eq_ignore_ascii_case("json")) {
        return homelink(path);
    }
    let text = std::fs::read_to_string(path).map_err(|e| format!("Couldn't read {}: {e}", path.display()))?;
    let book = browser_html(&text, true);
    if book.groups.is_empty() {
        return Err("That file has no bookmarks in it. Choose a browser's exported bookmarks or HomeLink's links.json.".into());
    }
    Ok(Imported { book, title: None })
}

/// Bring an import into the bookmarks and settings. Returns the links added.
pub fn apply(book: &mut Book, settings: &mut Settings, imported: Imported) -> usize {
    if let Some(t) = imported.title
        && settings.title == Settings::default().title
    {
        settings.title = t;
    }
    book.merge(imported.book)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shape of HomeLink's file, with made-up links.
    const LINKS: &str = r#"{"categories":[{"name":"Work","icon":"🔧","links":[{"title":"Tickets","url":"https://tickets.example.com/mailbox/1","description":"Ticket Support System","icon":"","tags":["internal"]},{"title":"Mail","url":"https://mail.example.com","description":"","icon":"https://cdn.example.com/mail.png","tags":["google","personal"],"favorite":false},{"title":"Wrestling","url":"https://wrestling.example.com/","description":"","icon":"http://homelink.local/icons/wrestling.png","tags":[]}]},{"name":"Empty","icon":"📎","links":[]}]}"#;

    #[test]
    fn reads_homelink() {
        let b = homelink_links(LINKS).unwrap();
        assert_eq!(b.groups.len(), 2);
        assert_eq!((b.groups[0].name.as_str(), b.groups[0].icon.as_str()), ("Work", "🔧"));
        let l = &b.groups[0].links;
        assert_eq!((l[0].name.as_str(), l[0].note.as_str(), l[0].tags.clone(), l[0].favorite), ("Tickets", "Ticket Support System", vec!["internal".to_string()], true));
        assert!(!l[1].favorite);
        assert_eq!(l[1].icon, "https://cdn.example.com/mail.png");
        assert!(homelink_links("{}").is_err());
        assert!(homelink_links("nope").is_err());
    }

    #[test]
    fn homelink_folder_is_read_and_left_alone() {
        let dir = std::env::temp_dir().join(format!("rivet-bookmarks-hl-{}", std::process::id()));
        let data = dir.join("src/data");
        std::fs::create_dir_all(&data).unwrap();
        std::fs::create_dir_all(dir.join("public/icons")).unwrap();
        std::fs::write(data.join("links.json"), LINKS).unwrap();
        std::fs::write(data.join("config.json"), r##"{"title":"My Start","theme":{"accentColor":"#7c83fd"}}"##).unwrap();
        let snapshot = |d: &Path| {
            let mut all = Vec::new();
            for f in ["src/data/links.json", "src/data/config.json"] {
                all.push((f, std::fs::read(d.join(f)).unwrap(), std::fs::metadata(d.join(f)).unwrap().modified().unwrap()));
            }
            all
        };
        let before = snapshot(&dir);
        let got = homelink(&dir).unwrap();
        assert_eq!(got.title.as_deref(), Some("My Start"));
        assert_eq!(got.book.link_count(), 3);
        // Its picture isn't there, so the address stays.
        assert_eq!(got.book.groups[0].links[2].icon, "http://homelink.local/icons/wrestling.png");
        assert_eq!(snapshot(&dir), before, "HomeLink's files are unchanged");
        assert_eq!(homelink(&data.join("links.json")).unwrap().book, got.book);
        let mut book = Book::default();
        let mut s = Settings::default();
        assert_eq!(apply(&mut book, &mut s, got), 3);
        assert_eq!(s.title, "My Start");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn homelink_round_trip() {
        let b = homelink_links(LINKS).unwrap();
        let again = homelink_links(&to_homelink(&b)).unwrap();
        assert_eq!(again, b);
    }

    #[test]
    fn finds_the_service_folder() {
        assert_eq!(working_dir("[Service]\nWorkingDirectory=/home/a/HomeLink\nExecStart=node x"), Some(PathBuf::from("/home/a/HomeLink")));
        assert_eq!(working_dir("[Service]\nExecStart=node x"), None);
    }

    #[test]
    fn browser_files() {
        let html = r#"<!DOCTYPE NETSCAPE-Bookmark-file-1>
<DL><p>
    <DT><H3 ADD_DATE="1" PERSONAL_TOOLBAR_FOLDER="true">Bookmarks Toolbar</H3>
    <DL><p>
        <DT><A HREF="https://a.example/" ADD_DATE="1" TAGS="x,y">A &amp; B</A>
        <DT><H3>Tools</H3>
        <DL><p>
            <DT><A HREF="https://t.example/">Tool</A>
            <DT><A HREF="place:sort=8">Recent</A>
        </DL><p>
        <DT><A HREF="https://c.example/">C</A>
    </DL><p>
    <DT><A HREF="https://loose.example/">Loose</A>
</DL><p>"#;
        let b = browser_html(html, false);
        let names: Vec<&str> = b.groups.iter().map(|g| g.name.as_str()).collect();
        assert_eq!(names, ["Bookmarks Toolbar", "Bookmarks Toolbar / Tools", "Imported"]);
        assert_eq!(b.groups[0].links.iter().map(|l| l.name.as_str()).collect::<Vec<_>>(), ["A & B", "C"]);
        assert_eq!(b.groups[0].links[0].tags, vec!["x".to_string(), "y".to_string()]);
        assert_eq!(b.groups[1].links.len(), 1, "place: queries are left out");
        let again = browser_html(&to_browser_html(&b), false);
        assert_eq!(again.groups.iter().map(|g| (g.name.clone(), g.links.clone())).collect::<Vec<_>>(), b.groups.iter().map(|g| (g.name.clone(), g.links.clone())).collect::<Vec<_>>());
    }
}
