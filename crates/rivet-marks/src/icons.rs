//! Finding a site's icon, with no interface: the icons a page names, best first, and the
//! addresses they're at. Rivet Bookmarks fetches them for its window and start page, and Rivet
//! Cloud for the web app's bookmarks; each fetches and keeps them its own way.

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
}
