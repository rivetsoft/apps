//! Mail's HTML made into formatted text, which a window can draw without a web engine: paragraphs,
//! headings, lists, quotes and preformatted text, with bold, italic and links kept. Scripts,
//! styles and hidden parts are left out. Pictures are kept as a list: remote ones are only
//! fetched when the person asks (`Show Images`), and tracking pixels (pictures too small or
//! hidden to see, or from known trackers) are dropped and counted. A picture that is a link
//! keeps that link on its text, so it stays clickable while the picture is held back. Links
//! lose their `utm_` tracking parameters.
//!
//! Plain text goes through the same form (`from_text`), so a window draws every message one way.

/// A run of text with one look.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Span {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub mono: bool,
    pub link: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Para,
    Heading(u8),
    /// A list item: how deep, and its mark (`•` or `3.`).
    Item(u8, String),
    Pre,
    Rule,
    /// A picture, by its place in `Doc::images`.
    Image(usize),
}

/// A paragraph or the like, and how many quotes deep it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub kind: Kind,
    pub quote: u8,
    pub spans: Vec<Span>,
}

impl Block {
    pub fn text(&self) -> String {
        self.spans.iter().map(|s| s.text.as_str()).collect()
    }
}

/// A picture in the message.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Image {
    /// Its address: `https://…`, or `cid:…` for a picture attached to the message.
    pub src: String,
    pub alt: String,
    /// Fetched from the internet (held back until asked for).
    pub remote: bool,
    pub link: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Doc {
    pub blocks: Vec<Block>,
    pub images: Vec<Image>,
    /// Tracking pixels left out.
    pub trackers: usize,
}

impl Doc {
    /// Whether it has pictures from the internet, held back.
    pub fn has_remote_images(&self) -> bool {
        self.images.iter().any(|i| i.remote)
    }
}

/// Addresses that only serve tracking pixels: parts of the address seen in them.
const TRACKERS: &[&str] =
    &["/track/open", "/open.php", "/open.aspx", "/wf/open", "/e/o/", "/o.gif", "/pixel.gif", "/pixel.png", "/beacon", "list-manage.com/track", "mailtrack.io", "mandrillapp.com/track", "sendgrid.net/wf/open", "hubspotlinks.com", "/trk?", "/tracking/open", "emltrk.com", "mailstat.us"];

fn entity(name: &str) -> Option<String> {
    if let Some(n) = name.strip_prefix('#') {
        let code = match n.strip_prefix(['x', 'X']) {
            Some(h) => u32::from_str_radix(h, 16).ok()?,
            None => n.parse().ok()?,
        };
        return Some(char::from_u32(code).unwrap_or('\u{fffd}').to_string());
    }
    let s = match name {
        "amp" => "&",
        "lt" => "<",
        "gt" => ">",
        "quot" => "\"",
        "apos" => "'",
        "nbsp" => "\u{a0}",
        "ensp" | "emsp" | "thinsp" => " ",
        "copy" => "©",
        "reg" => "®",
        "trade" => "™",
        "hellip" => "…",
        "mdash" => "—",
        "ndash" => "–",
        "lsquo" => "‘",
        "rsquo" => "’",
        "ldquo" => "“",
        "rdquo" => "”",
        "bull" => "•",
        "middot" => "·",
        "laquo" => "«",
        "raquo" => "»",
        "euro" => "€",
        "pound" => "£",
        "yen" => "¥",
        "cent" => "¢",
        "deg" => "°",
        "times" => "×",
        "divide" => "÷",
        "zwnj" | "zwj" | "shy" | "lrm" | "rlm" => "",
        _ => return None,
    };
    Some(s.to_string())
}

/// Text with its character references undone.
pub fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        let end = after.find(|c: char| !(c.is_ascii_alphanumeric() || c == '#')).unwrap_or(after.len());
        match entity(&after[..end]) {
            Some(t) if end > 0 => {
                out.push_str(&t);
                rest = after[end..].strip_prefix(';').unwrap_or(&after[end..]);
            }
            _ => {
                out.push('&');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// A tag's attributes, names lower case and values unescaped.
fn attrs(s: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        while i < b.len() && (b[i].is_ascii_whitespace() || b[i] == b'/') {
            i += 1;
        }
        let start = i;
        while i < b.len() && !b[i].is_ascii_whitespace() && b[i] != b'=' && b[i] != b'/' {
            i += 1;
        }
        if start == i {
            i += 1;
            continue;
        }
        let name = s[start..i].to_ascii_lowercase();
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        let mut value = String::new();
        if i < b.len() && b[i] == b'=' {
            i += 1;
            while i < b.len() && b[i].is_ascii_whitespace() {
                i += 1;
            }
            if i < b.len() && (b[i] == b'"' || b[i] == b'\'') {
                let q = b[i];
                let vs = i + 1;
                i = vs;
                while i < b.len() && b[i] != q {
                    i += 1;
                }
                value = unescape(&s[vs..i.min(b.len())]);
                i += 1;
            } else {
                let vs = i;
                while i < b.len() && !b[i].is_ascii_whitespace() {
                    i += 1;
                }
                value = unescape(&s[vs..i]);
            }
        }
        out.push((name, value));
    }
    out
}

fn attr<'a>(a: &'a [(String, String)], name: &str) -> Option<&'a str> {
    a.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
}

/// A style's value for a property (`display` in `"color:red; display: none"`).
fn style_of<'a>(style: &'a str, prop: &str) -> Option<&'a str> {
    style.split(';').filter_map(|d| d.split_once(':')).find(|(k, _)| k.trim().eq_ignore_ascii_case(prop)).map(|(_, v)| v.trim())
}

fn hidden(a: &[(String, String)]) -> bool {
    let style = attr(a, "style").unwrap_or("");
    attr(a, "hidden").is_some()
        || style_of(style, "display").is_some_and(|v| v.starts_with("none"))
        || style_of(style, "visibility").is_some_and(|v| v.starts_with("hidden"))
        || style_of(style, "max-height").is_some_and(|v| v.starts_with('0')) && style_of(style, "overflow").is_some_and(|v| v.starts_with("hidden"))
}

/// A size in pixels from an attribute or a style (`1`, `1px`).
fn px(v: Option<&str>) -> Option<f32> {
    v?.trim().trim_end_matches("px").trim().parse().ok()
}

/// A link address from an attribute: whitespace folded out (a wrapped line in the HTML),
/// fragments and `javascript:` left out, `utm_` parameters removed.
fn href_of(a: &[(String, String)]) -> Option<String> {
    let h: String = attr(a, "href")?.split_whitespace().collect();
    if h.is_empty() || h.starts_with('#') || h.to_ascii_lowercase().starts_with("javascript:") {
        return None;
    }
    Some(clean_link(&h))
}

/// A link's address without the `utm_` parameters that tell the sender where it was clicked.
pub fn clean_link(url: &str) -> String {
    let Some((base, query)) = url.split_once('?') else { return url.to_string() };
    let (query, frag) = match query.split_once('#') {
        Some((q, f)) => (q, Some(f)),
        None => (query, None),
    };
    let kept: Vec<&str> = query.split('&').filter(|p| !p.to_ascii_lowercase().starts_with("utm_") && !p.is_empty()).collect();
    let mut out = base.to_string();
    if !kept.is_empty() {
        out.push('?');
        out.push_str(&kept.join("&"));
    }
    if let Some(f) = frag {
        out.push('#');
        out.push_str(f);
    }
    out
}

struct Builder {
    doc: Doc,
    cur: Option<Block>,
    bold: u32,
    italic: u32,
    mono: u32,
    pre: u32,
    quote: u8,
    links: Vec<Option<String>>,
    lists: Vec<Option<u32>>,
}

impl Builder {
    fn link(&self) -> Option<String> {
        self.links.iter().rev().flatten().next().cloned()
    }

    /// End the block being written, keeping it when it has something in it.
    fn end(&mut self) {
        if let Some(mut b) = self.cur.take() {
            if b.kind != Kind::Pre
                && let Some(last) = b.spans.last_mut()
            {
                let t = last.text.trim_end().len();
                last.text.truncate(t);
            }
            b.spans.retain(|s| !s.text.is_empty());
            if !b.spans.is_empty() && !b.text().trim().is_empty() {
                self.doc.blocks.push(b);
            }
        }
    }

    fn start(&mut self, kind: Kind) {
        self.end();
        self.cur = Some(Block { kind, quote: self.quote, spans: Vec::new() });
    }

    fn push_text(&mut self, text: &str) {
        if self.cur.is_none() {
            self.cur = Some(Block { kind: if self.pre > 0 { Kind::Pre } else { Kind::Para }, quote: self.quote, spans: Vec::new() });
        }
        let pre = self.pre > 0;
        let mut t = if pre {
            text.to_string()
        } else {
            let mut s = String::with_capacity(text.len());
            let mut space = false;
            for c in text.chars() {
                if c.is_whitespace() && c != '\u{a0}' {
                    space = true;
                } else {
                    if space {
                        s.push(' ');
                    }
                    space = false;
                    s.push(if c == '\u{a0}' { ' ' } else { c });
                }
            }
            if space {
                s.push(' ');
            }
            s
        };
        let (bold, italic, mono, link) = (self.bold > 0, self.italic > 0, self.mono > 0 || pre, self.link());
        let Some(b) = self.cur.as_mut() else { return };
        let at_start = b.spans.iter().all(|s| s.text.is_empty()) || b.spans.last().is_some_and(|s| s.text.ends_with(' ') || s.text.ends_with('\n'));
        if !pre && at_start {
            t = t.trim_start().to_string();
        }
        if t.is_empty() {
            return;
        }
        match b.spans.last_mut() {
            Some(s) if s.bold == bold && s.italic == italic && s.mono == mono && s.link == link => s.text.push_str(&t),
            _ => b.spans.push(Span { text: t, bold, italic, mono, link }),
        }
    }

    fn image(&mut self, a: &[(String, String)]) {
        let src = attr(a, "src").unwrap_or("").trim().to_string();
        let style = attr(a, "style").unwrap_or("");
        let w = px(attr(a, "width")).or_else(|| px(style_of(style, "width")));
        let h = px(attr(a, "height")).or_else(|| px(style_of(style, "height")));
        let lower = src.to_ascii_lowercase();
        let tiny = w.is_some_and(|w| w <= 2.0) && h.is_none_or(|h| h <= 2.0) || h.is_some_and(|h| h <= 2.0) && w.is_none_or(|w| w <= 2.0);
        if tiny || hidden(a) || TRACKERS.iter().any(|t| lower.contains(t)) {
            if lower.starts_with("http") {
                self.doc.trackers += 1;
            }
            return;
        }
        if src.is_empty() || lower.starts_with("data:") && src.len() > 200_000 {
            return;
        }
        let remote = lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("//");
        let alt = attr(a, "alt").or(attr(a, "title")).unwrap_or("").trim().to_string();
        let link = self.link();
        self.doc.images.push(Image { src, alt, remote, link: link.clone() });
        let n = self.doc.images.len() - 1;
        self.start(Kind::Image(n));
        if let Some(b) = self.cur.as_mut() {
            let alt = &self.doc.images[n].alt;
            // The words stay a link, so a button made of a picture is still clickable while the
            // picture is held back. An empty alt falls back to the address.
            let text = if !alt.is_empty() {
                alt.clone()
            } else if let Some(url) = &link {
                url.clone()
            } else {
                "Picture".into()
            };
            b.spans.push(Span { text, link, ..Default::default() });
        }
        let b = self.cur.take();
        if let Some(b) = b {
            self.doc.blocks.push(b);
        }
    }
}

/// Mail's HTML as formatted text.
pub fn convert(html: &str) -> Doc {
    let mut b = Builder { doc: Doc::default(), cur: None, bold: 0, italic: 0, mono: 0, pre: 0, quote: 0, links: Vec::new(), lists: Vec::new() };
    // Elements whose insides aren't shown, and those hidden by their style: how deep in we are.
    let mut skip: Vec<String> = Vec::new();
    let mut rest = html;
    while !rest.is_empty() {
        let Some(lt) = rest.find('<') else {
            if skip.is_empty() {
                b.push_text(&unescape(rest));
            }
            break;
        };
        if lt > 0 && skip.is_empty() {
            b.push_text(&unescape(&rest[..lt]));
        }
        rest = &rest[lt..];
        if let Some(r) = rest.strip_prefix("<!--") {
            rest = r.find("-->").map(|i| &r[i + 3..]).unwrap_or("");
            continue;
        }
        let Some(gt) = find_tag_end(rest) else {
            if skip.is_empty() {
                b.push_text(&unescape(rest));
            }
            break;
        };
        let inner = &rest[1..gt];
        rest = &rest[gt + 1..];
        if inner.starts_with('!') || inner.starts_with('?') {
            continue;
        }
        let closing = inner.starts_with('/');
        let inner = inner.trim_start_matches('/');
        let name_end = inner.find(|c: char| c.is_whitespace() || c == '/').unwrap_or(inner.len());
        let name = inner[..name_end].to_ascii_lowercase();
        let a = if closing { Vec::new() } else { attrs(&inner[name_end..]) };
        let self_closing = inner.ends_with('/');
        if !skip.is_empty() {
            if closing && skip.last() == Some(&name) {
                skip.pop();
            } else if !closing && !self_closing && skip.last() == Some(&name) {
                skip.push(name);
            }
            continue;
        }
        if !closing && (matches!(name.as_str(), "head" | "style" | "script" | "title" | "noscript" | "template" | "svg" | "object") || (hidden(&a) && !matches!(name.as_str(), "br" | "img" | "hr" | "meta" | "link" | "input"))) {
            if !self_closing {
                skip.push(name);
            }
            continue;
        }
        match (name.as_str(), closing) {
            ("b" | "strong", false) => b.bold += 1,
            ("b" | "strong", true) => b.bold = b.bold.saturating_sub(1),
            ("i" | "em" | "cite", false) => b.italic += 1,
            ("i" | "em" | "cite", true) => b.italic = b.italic.saturating_sub(1),
            ("code" | "tt" | "kbd" | "samp", false) => b.mono += 1,
            ("code" | "tt" | "kbd" | "samp", true) => b.mono = b.mono.saturating_sub(1),
            ("a", false) => b.links.push(href_of(&a)),
            ("a", true) => {
                b.links.pop();
            }
            // An image map's areas are the links; the picture itself has none.
            ("area", false) => {
                if let Some(href) = href_of(&a) {
                    let alt = attr(&a, "alt").unwrap_or("").trim();
                    let text = if alt.is_empty() { href.clone() } else { alt.to_string() };
                    b.links.push(Some(href));
                    b.push_text(&text);
                    b.links.pop();
                    b.push_text(" ");
                }
            }
            ("br", _) => {
                let kind = b.cur.as_ref().map(|c| if matches!(c.kind, Kind::Item(..)) { Kind::Para } else { c.kind.clone() }).unwrap_or(Kind::Para);
                b.start(kind);
            }
            ("p" | "div" | "section" | "article" | "header" | "footer" | "center" | "table" | "tr" | "dl" | "dt" | "dd" | "address" | "figure" | "figcaption" | "main" | "nav", _) => b.start(Kind::Para),
            ("td" | "th", false) => b.push_text(" "),
            ("h1" | "h2" | "h3" | "h4" | "h5" | "h6", false) => b.start(Kind::Heading(name.as_bytes()[1] - b'0')),
            ("h1" | "h2" | "h3" | "h4" | "h5" | "h6", true) => b.start(Kind::Para),
            ("ul" | "menu", false) => {
                b.end();
                b.lists.push(None);
            }
            ("ol", false) => {
                b.end();
                b.lists.push(Some(attr(&a, "start").and_then(|s| s.parse().ok()).unwrap_or(1)));
            }
            ("ul" | "ol" | "menu", true) => {
                b.end();
                b.lists.pop();
            }
            ("li", false) => {
                let depth = b.lists.len().max(1) as u8;
                let mark = match b.lists.last_mut() {
                    Some(Some(n)) => {
                        *n += 1;
                        format!("{}.", *n - 1)
                    }
                    _ => "•".to_string(),
                };
                b.start(Kind::Item(depth, mark));
            }
            ("li", true) => b.end(),
            ("blockquote", false) => {
                b.end();
                b.quote = b.quote.saturating_add(1);
            }
            ("blockquote", true) => {
                b.end();
                b.quote = b.quote.saturating_sub(1);
            }
            ("pre", false) => {
                b.pre += 1;
                b.start(Kind::Pre);
            }
            ("pre", true) => {
                b.pre = b.pre.saturating_sub(1);
                b.start(Kind::Para);
            }
            ("hr", _) => {
                b.end();
                b.doc.blocks.push(Block { kind: Kind::Rule, quote: b.quote, spans: vec![Span { text: "—".into(), ..Default::default() }] });
            }
            ("img", false) => b.image(&a),
            _ => {}
        }
    }
    b.end();
    b.doc
}

/// Where a tag that starts `s` ends, past `>` inside quoted attribute values.
fn find_tag_end(s: &str) -> Option<usize> {
    let mut q: Option<u8> = None;
    for (i, &c) in s.as_bytes().iter().enumerate().skip(1) {
        match (q, c) {
            (None, b'"' | b'\'') => q = Some(c),
            (Some(x), _) if x == c => q = None,
            (None, b'>') => return Some(i),
            _ => {}
        }
    }
    None
}

/// The addresses in a line of plain text made into links.
fn linkify(line: &str) -> Vec<Span> {
    let mut out = Vec::new();
    let mut plain = String::new();
    for word in line.split_inclusive(' ') {
        let w = word.trim_end();
        let core = w.trim_start_matches(['(', '<', '[']).trim_end_matches(['.', ',', ')', '>', ']', ';', '!', '?']);
        let url = if core.starts_with("http://") || core.starts_with("https://") {
            Some(core.to_string())
        } else if core.starts_with("www.") && core.len() > 5 {
            Some(format!("https://{core}"))
        } else {
            None
        };
        match url {
            Some(u) => {
                let lead = &w[..w.find(core).unwrap_or(0)];
                plain.push_str(lead);
                if !plain.is_empty() {
                    out.push(Span { text: std::mem::take(&mut plain), ..Default::default() });
                }
                out.push(Span { text: core.to_string(), link: Some(clean_link(&u)), ..Default::default() });
                plain.push_str(&word[lead.len() + core.len()..]);
            }
            None => plain.push_str(word),
        }
    }
    if !plain.is_empty() {
        out.push(Span { text: plain, ..Default::default() });
    }
    out
}

/// Plain text in the same form: a block per line, quoted lines (`> `) as quotes, addresses as
/// links. A signature's `-- ` line and what follows are kept, in their own blocks.
pub fn from_text(text: &str) -> Doc {
    let mut doc = Doc::default();
    let mut blank = false;
    for line in text.lines() {
        let mut quote = 0u8;
        let mut l = line;
        while let Some(r) = l.strip_prefix('>') {
            quote = quote.saturating_add(1);
            l = r.strip_prefix(' ').unwrap_or(r);
        }
        if l.trim().is_empty() {
            blank = true;
            continue;
        }
        if blank && !doc.blocks.is_empty() {
            doc.blocks.push(Block { kind: Kind::Para, quote, spans: Vec::new() });
        }
        blank = false;
        doc.blocks.push(Block { kind: Kind::Para, quote, spans: linkify(l.trim_end()) });
    }
    doc
}

/// HTML as plain text, for search, previews and a quoted reply.
pub fn to_plain(html: &str) -> String {
    plain_of(&convert(html))
}

/// A converted document as plain text.
pub fn plain_of(doc: &Doc) -> String {
    plain(doc, false)
}

/// A converted document as plain text with each link's address after its words, as a reply
/// quotes it: `the list <https://…>`.
pub fn plain_with_links(doc: &Doc) -> String {
    plain(doc, true)
}

fn plain(doc: &Doc, links: bool) -> String {
    let mut out = String::new();
    for b in &doc.blocks {
        let q = "> ".repeat(b.quote as usize);
        let text = if links {
            b.spans
                .iter()
                .map(|s| match &s.link {
                    Some(l) if !s.text.trim().is_empty() && s.text.trim() != l && !l.starts_with("mailto:") => format!("{} <{l}>", s.text),
                    _ => s.text.clone(),
                })
                .collect()
        } else {
            b.text()
        };
        let text = match &b.kind {
            Kind::Item(d, m) => format!("{}{m} {text}", "  ".repeat(d.saturating_sub(1) as usize)),
            Kind::Image(i) => format!("[{}]", if text.is_empty() { doc.images.get(*i).map(|im| im.alt.clone()).unwrap_or_default() } else { text }),
            _ => text,
        };
        for l in text.lines() {
            out.push_str(&q);
            out.push_str(l);
            out.push('\n');
        }
        if matches!(b.kind, Kind::Para | Kind::Heading(_)) && !text.is_empty() {
            out.push('\n');
        }
    }
    out.trim_end().to_string() + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formatting_links_and_lists_are_kept() {
        let d = convert(
            "<html><head><style>p{color:red}</style><title>x</title></head><body><h1>Hello</h1><p>Read <b>this</b> &amp; <a href=\"https://example.org/a?utm_source=mail&id=4\">that</a>.</p><ul><li>one</li><li>two</li></ul><ol><li>first</li></ol><blockquote>quoted<br>more</blockquote><script>alert(1)</script></body></html>",
        );
        let texts: Vec<String> = d.blocks.iter().map(Block::text).collect();
        assert_eq!(texts, ["Hello", "Read this & that.", "one", "two", "first", "quoted", "more"]);
        assert_eq!(d.blocks[0].kind, Kind::Heading(1));
        assert!(d.blocks[1].spans.iter().any(|s| s.bold && s.text == "this"));
        assert_eq!(d.blocks[1].spans.iter().find(|s| s.text == "that").and_then(|s| s.link.clone()).as_deref(), Some("https://example.org/a?id=4"));
        assert_eq!(d.blocks[2].kind, Kind::Item(1, "•".into()));
        assert_eq!(d.blocks[4].kind, Kind::Item(1, "1.".into()));
        assert_eq!((d.blocks[5].quote, d.blocks[6].quote), (1, 1));
    }

    #[test]
    fn tracking_pixels_are_dropped_and_pictures_held_back() {
        let d = convert("<p>Hi</p><img src=\"https://t.example/o.gif\" width=\"1\" height=\"1\"><img src=\"https://example.org/x.png\" style=\"display:none\"><img src=\"https://news.example/track/open?u=1\"><img src=\"https://example.org/photo.jpg\" alt=\"A photo\"><img src=\"cid:logo@x\">");
        assert_eq!(d.trackers, 3);
        assert_eq!(d.images.len(), 2);
        assert!(d.images[0].remote && !d.images[1].remote);
        assert!(d.has_remote_images());
        assert_eq!(d.blocks.iter().filter(|b| matches!(b.kind, Kind::Image(_))).count(), 2);
    }

    #[test]
    fn hidden_preheaders_and_whitespace() {
        let d = convert("<div style=\"display:none;max-height:0\">Preview text <b>hidden</b></div><table><tr><td>  Cell\n one </td><td>Cell two</td></tr></table><p>a&nbsp;&nbsp;b &#x263A; &#9731; &bogus;</p>");
        let texts: Vec<String> = d.blocks.iter().map(Block::text).collect();
        assert_eq!(texts, ["Cell one Cell two", "a  b ☺ ☃ &bogus;"]);
    }

    #[test]
    fn a_newsletter_keeps_its_links() {
        // A table layout, an image button, a wrapped href, an image map, and an Outlook
        // conditional comment. The hidden preheader's link stays hidden.
        let d = convert(
            r#"<html><head><style>a{color:blue}</style></head><body>
            <div style="display:none;max-height:0;overflow:hidden">Preview <a href="https://hidden.example/x">hidden</a></div>
            <!--[if mso]><v:roundrect href="https://news.example/mso-only" style="height:40px;"><center>Read</center></v:roundrect><![endif]-->
            <table><tr><td><a href="https://news.example/logo"><img src="https://cdn.example/logo.png" alt="Harbor Weekly" width="120"></a></td></tr>
            <tr><td><a href="https://news.example/story?utm_source=nl&amp;utm_medium=email&id=9">Read the story</a></td>
            <td><a href="https://news.example/join?utm_campaign=nov">Join Thursday</a></td></tr>
            <tr><td><a href="https://news.example/arrivals/
this-week">https://news.example/arrivals/this-week</a></td></tr></table>
            <map><area href="https://news.example/map?utm_source=nl" alt="The shelf"></map>
            </body></html>"#,
        );
        let links: Vec<String> = d.blocks.iter().flat_map(|b| b.spans.iter()).filter_map(|s| s.link.clone()).collect();
        assert!(links.iter().any(|u| u == "https://news.example/logo"), "{links:?}");
        assert!(links.iter().any(|u| u == "https://news.example/story?id=9"), "{links:?}");
        assert!(links.iter().any(|u| u == "https://news.example/join"), "{links:?}");
        assert!(links.iter().any(|u| u == "https://news.example/arrivals/this-week"), "{links:?}");
        assert!(links.iter().any(|u| u == "https://news.example/map"), "{links:?}");
        assert!(links.iter().all(|u| !u.contains("hidden.example") && !u.contains("mso-only")), "{links:?}");
        let logo = d.images.iter().find(|i| i.alt == "Harbor Weekly").expect("logo");
        assert_eq!(logo.link.as_deref(), Some("https://news.example/logo"));
    }

    #[test]
    fn plain_text_quotes_and_links() {
        let d = from_text("Hi Sam,\n\nSee https://example.org/x?utm_medium=a.\n> earlier\n>> older\n");
        assert_eq!(d.blocks[0].text(), "Hi Sam,");
        let link = d.blocks.iter().flat_map(|b| &b.spans).find_map(|s| s.link.clone());
        assert_eq!(link.as_deref(), Some("https://example.org/x"));
        assert_eq!(d.blocks.iter().map(|b| b.quote).max(), Some(2));
        assert_eq!(to_plain("<p>One</p><p>Two</p>"), "One\n\nTwo\n");
    }

    #[test]
    fn a_quote_keeps_link_addresses() {
        let d = convert("<p>See <a href=\"https://example.org/list\">the list</a> or <a href=\"https://example.org/x\">https://example.org/x</a>.</p><ul><li>one</li></ul>");
        assert_eq!(plain_with_links(&d), "See the list <https://example.org/list> or https://example.org/x.\n\n• one\n");
    }
}
