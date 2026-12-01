//! The start page: a small web server on 127.0.0.1 that draws the bookmarks as a page for the
//! browser's home page. A search box over the link cards, in Rivet's look: the desktop's colors
//! (the same files every app follows), Modern or Retro, and the wallpaper behind it. The page
//! asks the server every two seconds whether anything changed (the bookmarks, the colors, the
//! style, the wallpaper, an icon fetched) and draws itself again when something did.
//!
//! The page loads nothing from other sites: site icons are fetched by the server, in the
//! background, and served from here, and its own policy forbids anything else. Only the
//! search box leaves, when it's used, for the search engine chosen in Preferences.
//!
//! It answers only GET and HEAD, only on 127.0.0.1, and only to requests addressed to this
//! computer by name (`127.0.0.1`, `localhost` or a `.local` name a local proxy forwards), so
//! a web page elsewhere can't read the bookmarks by pointing its own name at this address.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

use eframe::egui::Color32;
use rivet_look::palette::{self, mix};
use rivet_look::style::{self, Drawn, Style};

use crate::icons;
use crate::store::{self, Book, Link, Settings};

/// What the page is drawn from, read fresh for each request.
pub struct Site {
    pub book: Book,
    pub s: Settings,
    pub colors: Colors,
    pub retro: bool,
    pub wallpaper: Option<PathBuf>,
}

/// The page's colors, as CSS.
#[derive(Clone, Debug, PartialEq)]
pub struct Colors {
    pub dark: bool,
    pub bg: Color32,
    pub card: Color32,
    pub fg: Color32,
    pub weak: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub line: Color32,
    /// Retro's three bold fills, for the group headings in turn.
    pub bold: [Color32; 3],
}

fn css(c: Color32) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b())
}

/// The page's colors from the desktop's palette, or Rivet's own light or dark ones without one.
pub fn colors(pal: Option<&palette::Palette>) -> Colors {
    let dark = pal.map(|p| p.is_dark()).unwrap_or_else(palette::prefers_dark);
    let (dbg, dfg) = if dark { (Color32::from_rgb(0x1d, 0x1e, 0x23), Color32::from_rgb(0xe6, 0xe5, 0xea)) } else { (Color32::from_rgb(0xf6, 0xf5, 0xf4), Color32::from_rgb(0x24, 0x23, 0x2a)) };
    let bg = pal.and_then(|p| p.window_bg.or(p.view_bg)).unwrap_or(dbg);
    let fg = pal.and_then(|p| p.window_fg.or(p.view_fg)).unwrap_or(dfg);
    let accent = pal.and_then(|p| p.accent).unwrap_or(Color32::from_rgb(0x35, 0x84, 0xe4));
    let on_accent = pal.and_then(|p| p.accent_fg).unwrap_or_else(|| rivet_look::theme::StatusColors::on(accent));
    let card = pal.and_then(|p| p.popover_bg.or(p.headerbar_bg)).filter(|c| *c != bg).unwrap_or_else(|| mix(bg, fg, if dark { 0.07 } else { 0.035 }));
    let drawn = Drawn::new(Style::Retro, accent, pal.and_then(|p| p.secondary), pal.and_then(|p| p.tertiary));
    Colors { dark, bg, card, fg, weak: mix(fg, bg, 0.35), accent, on_accent, line: mix(bg, fg, 0.16), bold: [drawn.bold(0), drawn.bold(1), drawn.bold(2)] }
}

/// The wallpaper behind the page: the one in Preferences, else Rivet Shell's.
pub fn wallpaper(s: &Settings) -> Option<PathBuf> {
    let expand = |v: &str| {
        let v = v.trim();
        match v.strip_prefix("~/") {
            Some(rest) => rivet_xdg::places::home().join(rest),
            None => PathBuf::from(v),
        }
    };
    if !s.wallpaper.trim().is_empty() {
        return Some(expand(&s.wallpaper)).filter(|p| p.is_file());
    }
    let shell = std::fs::read_to_string(rivet_xdg::places::config_home().join("rivet-shell/settings")).ok()?;
    shell.lines().filter_map(|l| l.split_once('=')).find(|(k, _)| k.trim() == "wallpaper").map(|(_, v)| expand(v)).filter(|p| p.is_file())
}

impl Site {
    pub fn read() -> Site {
        let s = Settings::load();
        let (pal, _) = palette::load();
        Site { book: Book::load(), colors: colors(pal.as_ref()), retro: style::current(s.style) == Style::Retro, wallpaper: wallpaper(&s), s }
    }
}

/// A token that changes whenever something the page is drawn from changes.
pub fn stamp(site: &Site) -> String {
    let (_, watched) = palette::load();
    let mut files: Vec<PathBuf> = vec![store::book_path(), store::settings_path(), style::path(), store::cache_dir().join("icons")];
    files.extend(watched);
    files.extend(site.wallpaper.clone());
    let mut text = format!("{:?}{}", site.wallpaper, site.retro);
    for f in files {
        if let Some(t) = store::changed(&f).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()) {
            text.push_str(&format!("{}:{};", f.display(), t.as_nanos()));
        }
    }
    let mut h: u64 = 0xcbf29ce484222325;
    for b in text.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

/// Only addresses a browser should follow from the page.
fn safe_href(url: &str) -> String {
    let lower = url.trim().to_ascii_lowercase();
    if lower.starts_with("javascript:") || lower.starts_with("data:") || lower.starts_with("vbscript:") { "#".into() } else { esc(url.trim()) }
}

const PAGE_CSS: &str = include_str!("page.css");
const PAGE_JS: &str = include_str!("page.js");

fn card(gi: usize, li: usize, l: &Link, new_tab: bool) -> String {
    let icon = match icons::ready(l) {
        Some(_) => format!("<img src=\"/icon/{gi}/{li}\" alt=\"\" width=\"28\" height=\"28\">"),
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
        if new_tab { " target=\"_blank\" rel=\"noopener noreferrer\"" } else { " rel=\"noreferrer\"" },
        esc(&l.url),
        esc(&l.title()),
        esc(&under),
        if tags.is_empty() { String::new() } else { format!("<span class=\"chips\">{tags}</span>") }
    )
}

/// The whole page.
pub fn page(site: &Site, stamp: &str) -> String {
    let c = &site.colors;
    let vars = format!(
        ":root{{--bg:{};--card:{};--fg:{};--weak:{};--accent:{};--on-accent:{};--line:{};--ink:{};--edge:{};--b0:{};--b1:{};--b2:{};--on-b0:{};--on-b1:{};--on-b2:{};color-scheme:{}}}",
        css(c.bg),
        css(c.card),
        css(c.fg),
        css(c.weak),
        css(c.accent),
        css(c.on_accent),
        css(c.line),
        if c.dark { "#000000".into() } else { css(rivet_look::ink::INK) },
        if c.dark { css(mix(c.bg, c.fg, 0.32)) } else { css(rivet_look::ink::INK) },
        css(c.bold[0]),
        css(c.bold[1]),
        css(c.bold[2]),
        css(rivet_look::ink::on(c.bold[0])),
        css(rivet_look::ink::on(c.bold[1])),
        css(rivet_look::ink::on(c.bold[2])),
        if c.dark { "dark" } else { "light" }
    );
    let mut groups = String::new();
    for (gi, g) in site.book.groups.iter().enumerate().filter(|(_, g)| !g.links.is_empty()) {
        let label = if g.icon.is_empty() { esc(&g.name) } else { format!("<span class=\"gicon\">{}</span>{}", esc(&g.icon), esc(&g.name)) };
        let cards: String = g.links.iter().enumerate().map(|(li, l)| card(gi, li, l, site.s.new_tab)).collect();
        groups.push_str(&format!("<section class=\"group\"><h2><span class=\"tag t{}\">{label}</span></h2><div class=\"grid\">{cards}</div></section>", gi % 3));
    }
    let has_unfav = site.book.links().any(|(_, _, l)| !l.favorite);
    let fav = if has_unfav {
        format!(
            "<button type=\"button\" class=\"fav\" id=\"fav\" title=\"Favorites only\" aria-pressed=\"false\" data-default=\"{}\"><svg viewBox=\"0 0 24 24\"><path d=\"M12 2l3.09 6.26L22 9.27l-5 4.87 1.18 6.88L12 17.77l-6.18 3.25L7 14.14 2 9.27l6.91-1.01z\"/></svg></button>",
            site.s.favorites_first
        )
    } else {
        String::new()
    };
    let empty = if site.book.link_count() == 0 { "<p class=\"empty\">No bookmarks yet. Add some in Rivet Bookmarks.</p>" } else { "<p class=\"empty\" id=\"none\" hidden>No bookmarks match. Press Enter to search the web.</p>" };
    let wall = if site.wallpaper.is_some() { format!(" class=\"wall\" style=\"background-image:url('/wallpaper?v={stamp}')\"") } else { String::new() };
    let engine = site.s.search.split("://").nth(1).and_then(|r| r.split('/').next()).unwrap_or("the web").trim_start_matches("www.").to_string();
    format!(
        "<!doctype html>\n<html lang=\"en\" data-style=\"{}\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>{}</title><link rel=\"icon\" href=\"/favicon.svg\"><style>{vars}{PAGE_CSS}</style></head><body{wall}><main class=\"page\"><form class=\"search\" id=\"search\" data-search=\"{}\" role=\"search\"><svg class=\"glass\" viewBox=\"0 0 24 24\"><circle cx=\"11\" cy=\"11\" r=\"7\"/><path d=\"m20 20-4-4\"/></svg><input id=\"q\" name=\"q\" placeholder=\"Search {} or your bookmarks\" autocomplete=\"off\" autofocus aria-label=\"Search\"><button type=\"submit\" aria-label=\"Search the web\"><svg viewBox=\"0 0 24 24\"><path d=\"M5 12h14M13 6l6 6-6 6\"/></svg></button></form><div class=\"bar\">{fav}</div><div id=\"groups\">{groups}</div>{empty}</main><script>const STAMP=\"{stamp}\";{PAGE_JS}</script></body></html>\n",
        if site.retro { "retro" } else { "modern" },
        esc(&site.s.title),
        esc(&site.s.search),
        esc(&engine),
    )
}

/// An answer.
#[derive(Debug, PartialEq)]
pub struct Resp {
    pub status: u16,
    pub ctype: &'static str,
    pub body: Vec<u8>,
}

impl Resp {
    fn text(status: u16, body: &str) -> Resp {
        Resp { status, ctype: "text/plain; charset=utf-8", body: body.as_bytes().to_vec() }
    }
}

/// The host a request names is this computer.
pub fn host_allowed(host: &str) -> bool {
    let h = host.trim().to_ascii_lowercase();
    let name = if h.starts_with('[') { h.split(']').next().map(|s| format!("{s}]")).unwrap_or_default() } else { h.split(':').next().unwrap_or("").to_string() };
    name.is_empty() || matches!(name.as_str(), "127.0.0.1" | "localhost" | "[::1]") || name.ends_with(".localhost") || name.ends_with(".local")
}

fn picture_type(p: &Path) -> &'static str {
    match p.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).as_deref() {
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("gif") => "image/gif",
        Some("avif") => "image/avif",
        Some("svg") => "image/svg+xml",
        Some("bmp") => "image/bmp",
        Some("jxl") => "image/jxl",
        _ => "application/octet-stream",
    }
}

/// The answer to a request.
pub fn route(method: &str, path: &str, host: &str, site: &Site) -> Resp {
    if !host_allowed(host) {
        return Resp::text(403, "This page answers only on this computer.");
    }
    if method != "GET" && method != "HEAD" {
        return Resp::text(405, "Only GET.");
    }
    let path = path.split(['?', '#']).next().unwrap_or("/");
    match path {
        "/" | "/index.html" => Resp { status: 200, ctype: "text/html; charset=utf-8", body: page(site, &stamp(site)).into_bytes() },
        "/stamp" => Resp::text(200, &stamp(site)),
        "/favicon.svg" | "/favicon.ico" => Resp { status: 200, ctype: "image/svg+xml", body: crate::gui::ICON_SVG.as_bytes().to_vec() },
        "/wallpaper" => match site.wallpaper.as_ref().and_then(|p| std::fs::read(p).ok().map(|b| (p, b))) {
            Some((p, b)) => Resp { status: 200, ctype: picture_type(p), body: b },
            None => Resp::text(404, "No wallpaper."),
        },
        "/bookmarks.json" => Resp { status: 200, ctype: "application/json", body: crate::import::to_homelink(&site.book).into_bytes() },
        _ => {
            if let Some(rest) = path.strip_prefix("/icon/") {
                let mut it = rest.split('/').map(|n| n.parse::<usize>().ok());
                if let (Some(Some(g)), Some(Some(l))) = (it.next(), it.next())
                    && let Some(link) = site.book.groups.get(g).and_then(|gr| gr.links.get(l))
                    && let Some(p) = icons::ready(link)
                    && let Ok(b) = std::fs::read(&p)
                {
                    return Resp { status: 200, ctype: picture_type(&p), body: b };
                }
            }
            Resp::text(404, "Not here.")
        }
    }
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "Error",
    }
}

/// The page may load from here only, and run its own script. Forms may go anywhere: the search
/// box sends the person to their search engine.
const POLICY: &str = "default-src 'none'; img-src 'self' data:; style-src 'unsafe-inline'; script-src 'unsafe-inline'; connect-src 'self'; base-uri 'none'; form-action *; frame-ancestors 'none'";

fn answer(stream: TcpStream) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut reader = BufReader::new(&stream);
    let mut first = String::new();
    if reader.read_line(&mut first).is_err() {
        return;
    }
    let mut host = String::new();
    loop {
        let mut line = String::new();
        match reader.read_line(&mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) if line.trim().is_empty() => break,
            Ok(_) => {
                if let Some((k, v)) = line.split_once(':')
                    && k.trim().eq_ignore_ascii_case("host")
                {
                    host = v.trim().to_string();
                }
            }
        }
    }
    let mut parts = first.split_whitespace();
    let (method, path) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    let resp = if path.starts_with('/') { route(method, path, &host, &Site::read()) } else { Resp::text(400, "Bad request.") };
    let head =
        format!("HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nContent-Security-Policy: {POLICY}\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\n\r\n", resp.status, reason(resp.status), resp.ctype, resp.body.len());
    let mut w = &stream;
    let _ = w.write_all(head.as_bytes());
    if method != "HEAD" {
        let _ = w.write_all(&resp.body);
    }
    let _ = w.flush();
}

/// Fetch the icons the page is missing, now and then, so a link added anywhere gets its icon.
fn fetch_icons() {
    std::thread::Builder::new()
        .name("icons".into())
        .spawn(|| {
            loop {
                for (_, _, l) in Book::load().links() {
                    if icons::wanted(l) {
                        let _ = icons::fetch(l);
                    }
                }
                std::thread::sleep(Duration::from_secs(20));
            }
        })
        .ok();
}

/// Serve the page on 127.0.0.1 until stopped.
pub fn run(port: u16) -> Result<(), String> {
    let listener = TcpListener::bind(("127.0.0.1", port)).map_err(|e| format!("couldn't use port {port}: {e} (is the start page running already?)"))?;
    eprintln!("rivet-bookmarks: the start page is at http://127.0.0.1:{port}/");
    serve(listener);
    Ok(())
}

pub fn serve(listener: TcpListener) {
    fetch_icons();
    for stream in listener.incoming().flatten() {
        std::thread::spawn(move || answer(stream));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn site() -> Site {
        let mut book = store::sample();
        book.groups[0].links[1].favorite = false;
        book.groups[0].links[0].url = "javascript:alert(1)".into();
        book.groups[1].links[0].name = "<b>Tickets</b>".into();
        Site { book, s: Settings::default(), colors: colors(None), retro: true, wallpaper: None }
    }

    #[test]
    fn routes() {
        let s = site();
        let page = route("GET", "/?x=1", "127.0.0.1:7718", &s);
        assert_eq!((page.status, page.ctype), (200, "text/html; charset=utf-8"));
        let html = String::from_utf8(page.body).unwrap();
        assert!(html.contains("data-style=\"retro\""));
        assert!(html.contains("&lt;b&gt;Tickets&lt;/b&gt;") && !html.contains("<b>Tickets"));
        assert!(html.contains("href=\"#\""), "a javascript: address isn't followed");
        assert!(html.contains("href=\"https://docs.example.com\""));
        assert!(html.contains("id=\"fav\""), "some links aren't favorites, so the star shows");
        assert!(html.contains("Search duckduckgo.com"));
        assert!(!html.contains("src=\"http"), "nothing loads from other sites");
        assert_eq!(route("GET", "/stamp", "localhost:7718", &s).status, 200);
        assert_eq!(route("HEAD", "/favicon.svg", "", &s).ctype, "image/svg+xml");
        assert_eq!(route("GET", "/icon/0/99", "localhost", &s).status, 404);
        assert_eq!(route("GET", "/icon/x/y", "localhost", &s).status, 404);
        assert_eq!(route("GET", "/wallpaper", "localhost", &s).status, 404);
        assert_eq!(route("GET", "/../../etc/passwd", "localhost", &s).status, 404);
        assert_eq!(route("POST", "/", "localhost", &s).status, 405);
        assert_eq!(route("GET", "/", "evil.example.com", &s).status, 403);
        assert_eq!(route("GET", "/", "homelink.local", &s).status, 200);
        let json: serde_json::Value = serde_json::from_slice(&route("GET", "/bookmarks.json", "localhost", &s).body).unwrap();
        assert_eq!(json["categories"].as_array().unwrap().len(), 4);
    }

    #[test]
    fn hosts() {
        for ok in ["127.0.0.1", "127.0.0.1:7718", "localhost:1", "[::1]:7718", "home.local", "start.localhost", ""] {
            assert!(host_allowed(ok), "{ok}");
        }
        for no in ["example.com", "127.0.0.1.example.com", "localhost.example.com:7718", "192.168.1.5"] {
            assert!(!host_allowed(no), "{no}");
        }
    }

    #[test]
    fn modern_and_empty() {
        let mut s = site();
        s.retro = false;
        s.book = Book::default();
        let html = page(&s, "x");
        assert!(html.contains("data-style=\"modern\"") && html.contains("No bookmarks yet"));
        assert!(!html.contains("id=\"fav\""));
    }

    #[test]
    fn colors_follow_the_palette() {
        let pal = palette::from_css("@define-color accent_color #ff0000; @define-color window_bg_color #ffffff; @define-color window_fg_color #000000;").unwrap();
        let c = colors(Some(&pal));
        assert!(!c.dark);
        assert_eq!((css(c.accent), css(c.bg), css(c.fg)), ("#ff0000".into(), "#ffffff".into(), "#000000".into()));
    }

    /// The server itself, on a port of its own, over a real connection.
    #[test]
    fn answers_over_tcp() {
        use std::io::Read;
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for s in listener.incoming().flatten() {
                answer(s);
            }
        });
        let get = |req: &str| {
            let mut c = TcpStream::connect(("127.0.0.1", port)).unwrap();
            c.write_all(req.as_bytes()).unwrap();
            let mut out = String::new();
            c.read_to_string(&mut out).unwrap();
            out
        };
        let ok = get(&format!("GET /stamp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n"));
        assert!(ok.starts_with("HTTP/1.1 200 OK\r\n"), "{ok}");
        assert!(ok.contains("Content-Security-Policy: default-src 'none'"));
        let head = get("HEAD / HTTP/1.1\r\nHost: localhost\r\n\r\n");
        assert!(head.starts_with("HTTP/1.1 200") && head.ends_with("\r\n\r\n"), "HEAD has no body");
        assert!(get("GET / HTTP/1.1\r\nHost: attacker.example\r\n\r\n").starts_with("HTTP/1.1 403"));
        assert!(get("garbage\r\n\r\n").starts_with("HTTP/1.1 400"));
    }
}
