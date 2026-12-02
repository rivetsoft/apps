//! Bookmarks in from a browser and out again: the bookmarks file every browser exports and
//! imports (Netscape's HTML format).

use std::path::Path;

use base64::Engine;

use crate::icons;
use crate::store::{Book, Group, Link};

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
                None => book.groups.push(Group { name: group, links: vec![link], ..Default::default() }),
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

/// Read a browser's exported bookmarks file.
pub fn read(path: &Path) -> Result<Book, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("Couldn't read {}: {e}", path.display()))?;
    let book = browser_html(&text, true);
    if book.groups.is_empty() {
        return Err("That file has no bookmarks in it. Choose the bookmarks file a browser exports.".into());
    }
    Ok(book)
}

#[cfg(test)]
mod tests {
    use super::*;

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
