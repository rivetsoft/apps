//! The start page: the bookmarks as one page, with a search box over the link cards, in Rivet's
//! look. Rivet Bookmarks serves it on this computer, in the desktop's colors and over its
//! wallpaper; Burrow Bubble serves it to any browser at /start, in Rivet's own colors. The page asks
//! its server now and then whether anything changed, and draws itself again when something did.

use crate::{Book, Link};

/// How the page looks: a :root block of CSS colors (--bg, --card, --fg, --weak, --accent,
/// --on-accent, --line, --ink, --edge, --b0 to --b2 and --on-b0 to --on-b2, and color-scheme),
/// Modern or Retro, and the address of a picture behind it.
pub struct Look {
    pub vars: String,
    pub retro: bool,
    pub wallpaper: Option<String>,
}

/// What else the page needs.
pub struct Options<'a> {
    pub title: &'a str,
    /// The web search, with %s where the words go.
    pub search: &'a str,
    pub new_tab: bool,
    pub favorites_first: bool,
    /// Changes whenever the page would; the page reloads when its server says a new one.
    pub stamp: &'a str,
    /// Where the page asks for the stamp.
    pub stamp_url: &'a str,
    pub favicon: &'a str,
    /// A link's icon address, when it has one to show; else its first letter is shown.
    pub icon: &'a dyn Fn(usize, usize, &Link) -> Option<String>,
}

pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

/// The address as a browser reads it: leading and trailing control characters and spaces
/// dropped, and every tab and line break inside taken out. Some(it) only when it's a web or mail
/// address (http, https, mailto), so nothing a page shows can run script or open a local file.
pub fn safe_url(url: &str) -> Option<String> {
    let clean: String = url.trim_matches(|c: char| c <= ' ').chars().filter(|c| !matches!(c, '\t' | '\n' | '\r')).collect();
    let (scheme, _) = clean.split_once(':')?;
    let allowed = ["http", "https", "mailto"].iter().any(|s| scheme.eq_ignore_ascii_case(s));
    (allowed && !clean.chars().any(char::is_control)).then_some(clean)
}

/// An address for an href, escaped; "#" for anything [safe_url] refuses.
pub fn safe_href(url: &str) -> String {
    safe_url(url).map_or_else(|| "#".into(), |u| esc(&u))
}

const PAGE_CSS: &str = include_str!("page.css");
const PAGE_JS: &str = include_str!("page.js");

/// The page script's SHA-256, in base64. The test `the_script_runs_by_its_hash` checks it
/// against page.js, and gives the new one when page.js changes.
macro_rules! page_js_sha256 {
    () => {
        "4R4lWX7c2pEKvp7Oii71gSdt8PV3SRaRo+eorOHHmuE="
    };
}

/// The Content-Security-Policy to serve the page with: its one script allowed by its hash, its
/// style inline, nothing from elsewhere, and no form sent anywhere (the search box navigates).
pub fn policy() -> &'static str {
    concat!("default-src 'none'; img-src 'self' data:; style-src 'unsafe-inline'; script-src 'sha256-", page_js_sha256!(), "'; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'")
}

fn card(gi: usize, li: usize, l: &Link, o: &Options) -> String {
    let icon = match (o.icon)(gi, li, l) {
        Some(src) => format!("<img src=\"{}\" alt=\"\" width=\"28\" height=\"28\">", esc(&src)),
        None => format!("<span class=\"letter\">{}</span>", esc(&l.title().chars().next().map(|c| c.to_uppercase().collect::<String>()).unwrap_or_default())),
    };
    let under = if l.note.is_empty() { l.host() } else { l.note.clone() };
    let tags: String = l.tags.iter().map(|t| format!("<span class=\"chip\">{}</span>", esc(t))).collect();
    let text = format!("{} {} {} {}", l.title(), l.url, l.note, l.tags.join(" ")).to_lowercase();
    format!(
        "<a class=\"card\" href=\"{}\" data-text=\"{}\" data-fav=\"{}\"{} title=\"{}\"><span class=\"icon\">{icon}</span><span class=\"body\"><span class=\"name\">{}</span><span class=\"under\">{}</span>{}</span></a>",
        safe_href(&l.url),
        esc(&text),
        if l.favorite { 1 } else { 0 },
        if o.new_tab { " target=\"_blank\" rel=\"noopener noreferrer\"" } else { " rel=\"noreferrer\"" },
        esc(&l.url),
        esc(&l.title()),
        esc(&under),
        if tags.is_empty() { String::new() } else { format!("<span class=\"chips\">{tags}</span>") }
    )
}

/// The whole page.
pub fn page(book: &Book, look: &Look, o: &Options) -> String {
    let mut groups = String::new();
    for (gi, g) in book.groups.iter().enumerate().filter(|(_, g)| !g.links.is_empty()) {
        let label = if g.icon.is_empty() { esc(&g.name) } else { format!("<span class=\"gicon\">{}</span>{}", esc(&g.icon), esc(&g.name)) };
        let cards: String = g.links.iter().enumerate().map(|(li, l)| card(gi, li, l, o)).collect();
        groups.push_str(&format!("<section class=\"group\"><h2><span class=\"tag t{}\">{label}</span></h2><div class=\"grid\">{cards}</div></section>", gi % 3));
    }
    let has_unfav = book.links().any(|(_, _, l)| !l.favorite);
    let fav = if has_unfav {
        format!("<button type=\"button\" class=\"fav\" id=\"fav\" title=\"Favorites only\" aria-pressed=\"false\" data-default=\"{}\"><svg viewBox=\"0 0 24 24\"><path d=\"M12 2l3.09 6.26L22 9.27l-5 4.87 1.18 6.88L12 17.77l-6.18 3.25L7 14.14 2 9.27l6.91-1.01z\"/></svg></button>", o.favorites_first)
    } else {
        String::new()
    };
    let empty = if book.link_count() == 0 { "<p class=\"empty\">No bookmarks yet. Add some in Rivet Bookmarks.</p>" } else { "<p class=\"empty\" id=\"none\" hidden>No bookmarks match. Press Enter to search the web.</p>" };
    let wall = match &look.wallpaper {
        Some(url) => format!(" class=\"wall\" style=\"background-image:url('{}')\"", esc(url)),
        None => String::new(),
    };
    let engine = o.search.split("://").nth(1).and_then(|r| r.split('/').next()).unwrap_or("the web").trim_start_matches("www.").to_string();
    format!(
        "<!doctype html>\n<html lang=\"en\" data-style=\"{}\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><meta name=\"referrer\" content=\"no-referrer\"><title>{}</title><link rel=\"icon\" href=\"{}\"><style>{}{PAGE_CSS}</style></head><body{wall}><main class=\"page\" id=\"page\" data-stamp=\"{}\" data-stamp-url=\"{}\"><form class=\"search\" id=\"search\" data-search=\"{}\" role=\"search\"><svg class=\"glass\" viewBox=\"0 0 24 24\"><circle cx=\"11\" cy=\"11\" r=\"7\"/><path d=\"m20 20-4-4\"/></svg><input id=\"q\" name=\"q\" placeholder=\"Search {} or your bookmarks\" autocomplete=\"off\" autofocus aria-label=\"Search\"><button type=\"submit\" aria-label=\"Search the web\"><svg viewBox=\"0 0 24 24\"><path d=\"M5 12h14M13 6l6 6-6 6\"/></svg></button></form><div class=\"bar\">{fav}</div><div id=\"groups\">{groups}</div>{empty}</main><script>{PAGE_JS}</script></body></html>\n",
        if look.retro { "retro" } else { "modern" },
        esc(o.title),
        esc(o.favicon),
        look.vars,
        esc(o.stamp),
        esc(o.stamp_url),
        esc(o.search),
        esc(&engine),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_web_and_mail_addresses_are_followed() {
        for bad in ["javascript:alert(1)", "java\tscript:alert(1)", "java\nscript:alert(1)", "\u{1}javascript:alert(1)", " \x00JavaScript:alert(1)", "data:text/html,<script>", "vbscript:x", "file:///etc/passwd", "/api/v1/pairings", "//evil.example", "https://a.example/\u{7f}", ""] {
            assert_eq!(safe_href(bad), "#", "{bad:?}");
        }
        assert_eq!(safe_href(" https://a.example/?q=1&b=\"2\" "), "https://a.example/?q=1&amp;b=&quot;2&quot;");
        assert_eq!(safe_href("ht\ttps://a.example/"), "https://a.example/");
        assert_eq!(safe_href("HTTP://a.example"), "HTTP://a.example");
        assert_eq!(safe_href("mailto:sam@example.org"), "mailto:sam@example.org");
    }

    #[test]
    fn the_script_runs_by_its_hash() {
        // The hash as sha256sum gives it, in base64.
        let out = std::process::Command::new("sha256sum").arg(concat!(env!("CARGO_MANIFEST_DIR"), "/src/page.js")).output().expect("sha256sum");
        let hex = String::from_utf8_lossy(&out.stdout);
        let bytes: Vec<u8> = (0..32).map(|i| u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).unwrap()).collect();
        const B64: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut b64 = String::new();
        for c in bytes.chunks(3) {
            let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
            for k in 0..4 {
                b64.push(if k <= c.len() { B64[(n >> (18 - 6 * k) & 63) as usize] as char } else { '=' });
            }
        }
        assert_eq!(page_js_sha256!(), b64, "page.js changed: put its new hash in page_js_sha256");
        let p = policy();
        assert!(p.contains("script-src 'sha256-") && !p.contains("unsafe-inline'; connect") && !p.contains("script-src 'unsafe-inline'"), "{p}");
        assert!(p.contains("form-action 'none'"));
        let book = Book::default();
        let look = Look { vars: String::new(), retro: false, wallpaper: None };
        let none = |_: usize, _: usize, _: &Link| None;
        let o = Options { title: "Start", search: "https://duckduckgo.com/?q=%s", new_tab: false, favorites_first: false, stamp: "4\"", stamp_url: "/start/stamp", favicon: "/i.svg", icon: &none };
        let html = page(&book, &look, &o);
        assert!(html.contains(&format!("<script>{PAGE_JS}</script>")), "the script is exactly what the hash covers");
        assert!(html.contains("data-stamp=\"4&quot;\" data-stamp-url=\"/start/stamp\""));
    }
}
