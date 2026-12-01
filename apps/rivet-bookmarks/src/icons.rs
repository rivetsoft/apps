//! Each link's icon. A link with no icon of its own shows its site's: the page is read for the
//! icons it names (the largest wins), else `/favicon.ico` is used. A link whose icon is a web
//! address shows that picture. Both are fetched once, in the background, with curl, and kept
//! in the cache as 64 px PNGs, so the window and the start page never wait on the network and
//! the start page asks nothing of other sites. A picture chosen from the computer is kept in the
//! data folder.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, SystemTime};

use crate::store::{self, Link};

/// The side of a kept icon, in pixels.
pub const PX: u32 = 64;

/// How long a site with no icon to find is left before trying again.
const RETRY: Duration = Duration::from_secs(24 * 3600);

/// A short name for a text that stays the same from one run to the next (FNV-1a).
fn key(s: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

fn cache() -> PathBuf {
    store::cache_dir().join("icons")
}

/// Where a link's picture comes from.
#[derive(Clone, Debug, PartialEq)]
pub enum Source {
    /// The site's own icon.
    Site(String),
    /// A picture on the web.
    Address(String),
    /// A picture on this computer.
    File(PathBuf),
    /// Nothing to show: the first letter stands in.
    None,
}

pub fn source(link: &Link) -> Source {
    let icon = link.icon.trim();
    if icon.starts_with("http://") || icon.starts_with("https://") {
        return Source::Address(icon.to_string());
    }
    if !icon.is_empty() {
        let p = PathBuf::from(icon);
        return Source::File(if p.is_absolute() { p } else { store::data_dir().join(p) });
    }
    if link.url.starts_with("http://") || link.url.starts_with("https://") {
        let host = link.host();
        if !host.is_empty() {
            return Source::Site(link.url.clone());
        }
    }
    Source::None
}

/// The file that holds a link's picture once it's there (it may not be yet).
pub fn path(link: &Link) -> Option<PathBuf> {
    match source(link) {
        Source::Site(url) => Some(cache().join(format!("site-{}.png", key(&origin(&url))))),
        Source::Address(url) => Some(cache().join(format!("pic-{}.png", key(&url)))),
        Source::File(p) => Some(p),
        Source::None => None,
    }
}

/// The picture to show now, if there is one.
pub fn ready(link: &Link) -> Option<PathBuf> {
    path(link).filter(|p| p.is_file())
}

/// A fetch is due: the picture isn't there, and it wasn't found lately.
pub fn wanted(link: &Link) -> bool {
    match source(link) {
        Source::Site(_) | Source::Address(_) => {}
        _ => return false,
    }
    let Some(p) = path(link) else { return false };
    if p.is_file() {
        return false;
    }
    let none = p.with_extension("none");
    !store::changed(&none).is_some_and(|t| SystemTime::now().duration_since(t).unwrap_or_default() < RETRY)
}

/// `https://host:port` of an address.
pub fn origin(url: &str) -> String {
    let Some((scheme, rest)) = url.split_once("://") else { return url.to_string() };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    format!("{}://{}", scheme.to_ascii_lowercase(), host.to_ascii_lowercase())
}

/// An address found on a page, made whole against the page's own.
pub fn resolve(base: &str, href: &str) -> String {
    let href = href.trim();
    if href.contains("://") {
        return href.to_string();
    }
    if let Some(rest) = href.strip_prefix("//") {
        let scheme = base.split_once("://").map(|(s, _)| s).unwrap_or("https");
        return format!("{scheme}://{rest}");
    }
    if href.starts_with('/') {
        return format!("{}{href}", origin(base));
    }
    let dir = match base.split_once("://") {
        Some((_, rest)) if rest.contains('/') => {
            let path_start = base.len() - rest.len() + rest.find('/').unwrap_or(rest.len());
            let path = base[path_start..].split(['?', '#']).next().unwrap_or("/");
            format!("{}{}", &base[..path_start], &path[..path.rfind('/').map(|i| i + 1).unwrap_or(0)])
        }
        _ => format!("{}/", base.trim_end_matches('/')),
    };
    format!("{dir}{href}")
}

/// The value of one attribute in a tag's text (`<link rel="icon" href=...>`).
fn attr(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let mut from = 0;
    while let Some(i) = lower[from..].find(name) {
        let at = from + i;
        from = at + name.len();
        let before = lower[..at].chars().last();
        if !before.is_some_and(|c| c.is_whitespace()) {
            continue;
        }
        let rest = lower[from..].trim_start();
        let Some(rest) = rest.strip_prefix('=') else { continue };
        let skip = tag.len() - rest.len();
        let raw = tag[skip..].trim_start();
        let v = match raw.chars().next() {
            Some(q @ ('"' | '\'')) => raw[1..].split(q).next().unwrap_or(""),
            _ => raw.split(|c: char| c.is_whitespace() || c == '>').next().unwrap_or(""),
        };
        return Some(v.replace("&amp;", "&"));
    }
    None
}

/// The icons a page names, best first: Apple's touch icons (large PNGs), then the rest by size.
pub fn icons_in_page(html: &str, base: &str) -> Vec<String> {
    let lower = html.to_ascii_lowercase();
    let mut found: Vec<(u32, String)> = Vec::new();
    let mut from = 0;
    while let Some(i) = lower[from..].find("<link") {
        let start = from + i;
        let end = lower[start..].find('>').map(|j| start + j).unwrap_or(lower.len());
        from = end;
        let tag = &html[start..end];
        let Some(rel) = attr(tag, "rel") else { continue };
        let rel = rel.to_ascii_lowercase();
        if !rel.split_whitespace().any(|r| r == "icon" || r == "apple-touch-icon" || r == "apple-touch-icon-precomposed") {
            continue;
        }
        let Some(href) = attr(tag, "href").filter(|h| !h.is_empty() && !h.starts_with("data:")) else { continue };
        let size = attr(tag, "sizes").and_then(|s| s.split(['x', 'X']).next().and_then(|n| n.trim().parse().ok())).unwrap_or(if rel.contains("apple") {
            180
        } else if href.ends_with(".svg") {
            256
        } else {
            16
        });
        found.push((size, resolve(base, &href)));
    }
    found.sort_by_key(|a| std::cmp::Reverse(a.0));
    found.into_iter().map(|(_, u)| u).collect()
}

/// A file from the web, up to `max` bytes, with the address it ended at after redirects.
pub fn download(url: &str, max: u64) -> Result<(Vec<u8>, String), String> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("Only web addresses can be fetched.".into());
    }
    let quoted = |s: &str| format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', ""));
    let cfg = format!("url = {}\nsilent\nshow-error\nfail\nlocation\nmax-time = 20\nmax-filesize = {max}\nproto = \"=http,https\"\nuser-agent = \"Mozilla/5.0 (X11; Linux x86_64) RivetBookmarks/{}\"\nwrite-out = \"\\n%{{url_effective}}\"\n", quoted(url), env!("CARGO_PKG_VERSION"));
    let mut child = Command::new("curl").args(["-K", "-"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|_| "Fetching icons needs curl, which isn't installed.".to_string())?;
    child.stdin.take().ok_or("no input")?.write_all(cfg.as_bytes()).map_err(|e| e.to_string())?;
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().trim_start_matches("curl: ").to_string());
    }
    let mut body = out.stdout;
    let cut = body.iter().rposition(|b| *b == b'\n').unwrap_or(0);
    let last = String::from_utf8_lossy(&body[cut..]).trim().to_string();
    body.truncate(cut);
    Ok((body, if last.is_empty() { url.to_string() } else { last }))
}

/// Any picture (PNG, ICO, JPEG, GIF, WebP, BMP or SVG) as a square PNG of `PX` pixels, the
/// picture centered in it.
pub fn to_png(bytes: &[u8]) -> Option<Vec<u8>> {
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(512)]).to_ascii_lowercase();
    let img = if head.contains("<svg") || head.starts_with("<?xml") {
        let c = rivet_look::icons::render_svg(bytes, PX)?;
        let raw: Vec<u8> = c.pixels.iter().flat_map(|p| p.to_srgba_unmultiplied()).collect();
        image::DynamicImage::ImageRgba8(image::RgbaImage::from_raw(c.size[0] as u32, c.size[1] as u32, raw)?)
    } else {
        image::load_from_memory(bytes).ok()?
    };
    if img.width() == 0 || img.height() == 0 {
        return None;
    }
    let fit = img.resize(PX, PX, image::imageops::FilterType::Lanczos3).to_rgba8();
    let mut square = image::RgbaImage::new(PX, PX);
    image::imageops::overlay(&mut square, &fit, ((PX - fit.width()) / 2) as i64, ((PX - fit.height()) / 2) as i64);
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(square).write_to(&mut out, image::ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

/// Find and keep a link's picture now (this waits on the network: call it off the window's
/// thread). A site with none is noted, and left for a day.
pub fn fetch(link: &Link) -> Result<PathBuf, String> {
    let Some(dest) = path(link) else { return Err("This link has no site to ask.".into()) };
    let tries: Vec<String> = match source(link) {
        Source::Address(url) => vec![url],
        Source::Site(url) => {
            let mut t = match download(&url, 1 << 20) {
                Ok((page, at)) => icons_in_page(&String::from_utf8_lossy(&page), &at),
                Err(_) => Vec::new(),
            };
            t.push(format!("{}/favicon.ico", origin(&url)));
            t
        }
        _ => return Err("This link's picture is on this computer.".into()),
    };
    for url in tries {
        if let Ok((bytes, _)) = download(&url, 2 << 20)
            && let Some(png) = to_png(&bytes)
        {
            std::fs::create_dir_all(cache()).map_err(|e| e.to_string())?;
            std::fs::write(&dest, png).map_err(|e| e.to_string())?;
            let _ = std::fs::remove_file(dest.with_extension("none"));
            return Ok(dest);
        }
    }
    let _ = std::fs::create_dir_all(cache());
    let _ = std::fs::write(dest.with_extension("none"), "");
    Err(format!("{} has no icon to fetch.", link.host()))
}

/// Forget a link's fetched picture, so it's fetched again.
pub fn forget(link: &Link) {
    if let (Some(p), Source::Site(_) | Source::Address(_)) = (path(link), source(link)) {
        let _ = std::fs::remove_file(&p);
        let _ = std::fs::remove_file(p.with_extension("none"));
    }
}

/// Keep a picture as a link's own: made a PNG in the data folder. Returns the `icon=` value.
pub fn keep(bytes: &[u8], name: &str) -> Result<String, String> {
    let png = to_png(bytes).ok_or("That file isn't a picture Rivet Bookmarks can read.")?;
    let stem: String = name.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c.to_ascii_lowercase() } else { '-' }).collect();
    let stem = stem.trim_matches('-');
    let file = format!("{}-{}.png", if stem.is_empty() { "icon" } else { stem }, &key(&String::from_utf8_lossy(&png[png.len().saturating_sub(64)..]))[..6]);
    let dir = store::icons_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    std::fs::write(dir.join(&file), png).map_err(|e| e.to_string())?;
    Ok(format!("icons/{file}"))
}

/// Keep a picture file chosen on this computer as a link's own.
pub fn keep_file(p: &Path, name: &str) -> Result<String, String> {
    let bytes = std::fs::read(p).map_err(|e| format!("Couldn't read {}: {e}", p.display()))?;
    keep(&bytes, name)
}

/// Fetches pictures on a thread of its own, one at a time, and says which link's is ready.
pub struct Fetcher {
    tx: Sender<Link>,
    pub done: Receiver<(String, Result<PathBuf, String>)>,
    asked: std::collections::HashSet<String>,
}

impl Fetcher {
    /// `wake` runs after each fetch (the window asks for a frame).
    pub fn start(wake: impl Fn() + Send + 'static) -> Fetcher {
        let (tx, rx) = channel::<Link>();
        let (dtx, done) = channel();
        std::thread::Builder::new()
            .name("icon fetcher".into())
            .spawn(move || {
                for link in rx {
                    if !wanted(&link) {
                        continue;
                    }
                    let r = fetch(&link);
                    if dtx.send((link.url.clone(), r)).is_err() {
                        return;
                    }
                    wake();
                }
            })
            .ok();
        Fetcher { tx, done, asked: Default::default() }
    }

    /// Fetch a link's picture, once per run unless `again`.
    pub fn want(&mut self, link: &Link, again: bool) {
        let k = path(link).map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
        if k.is_empty() || (!again && !self.asked.insert(k)) {
            return;
        }
        let _ = self.tx.send(link.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_icons_in_a_page() {
        let html = r#"<head><LINK rel="shortcut icon" href="/favicon.ico"><link href='/img/touch.png' rel="apple-touch-icon"><link rel=icon sizes="32x32" href="i/32.png?v=2&amp;x=1"><link rel="stylesheet" href="a.css"><link rel="icon" href="data:image/png;base64,AAAA"></head>"#;
        let found = icons_in_page(html, "https://www.example.org/app/index.html");
        assert_eq!(found, vec!["https://www.example.org/img/touch.png", "https://www.example.org/app/i/32.png?v=2&x=1", "https://www.example.org/favicon.ico"]);
    }

    #[test]
    fn resolves_addresses() {
        assert_eq!(resolve("https://a.example/x/y?q", "z.png"), "https://a.example/x/z.png");
        assert_eq!(resolve("https://a.example", "z.png"), "https://a.example/z.png");
        assert_eq!(resolve("http://a.example/x/", "//cdn.example/i.png"), "http://cdn.example/i.png");
        assert_eq!(origin("HTTPS://A.example:8443/x"), "https://a.example:8443");
    }

    #[test]
    fn sources() {
        let mut l = Link::new("A", "https://a.example/page");
        assert_eq!(source(&l), Source::Site("https://a.example/page".into()));
        assert_eq!(path(&l), path(&Link::new("B", "https://a.example/other")), "one icon per site");
        l.icon = "https://cdn.example/a.svg".into();
        assert_eq!(source(&l), Source::Address("https://cdn.example/a.svg".into()));
        l.icon = "icons/a.png".into();
        assert_eq!(source(&l), Source::File(store::data_dir().join("icons/a.png")));
        assert_eq!(source(&Link::new("Mail", "mailto:a@b.c")), Source::None);
    }

    #[test]
    fn pictures_become_square_pngs() {
        let mut out = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(32, 16, image::Rgba([200, 10, 10, 255]))).write_to(&mut out, image::ImageFormat::Png).unwrap();
        let png = to_png(&out.into_inner()).unwrap();
        let back = image::load_from_memory(&png).unwrap();
        assert_eq!((back.width(), back.height()), (PX, PX));
        assert_eq!(back.to_rgba8().get_pixel(0, 0)[3], 0, "the strip above a wide picture is clear");
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 8 8"><rect width="8" height="8" fill="#08f"/></svg>"##;
        assert!(to_png(svg).is_some());
        assert!(to_png(b"not a picture").is_none());
    }
}
