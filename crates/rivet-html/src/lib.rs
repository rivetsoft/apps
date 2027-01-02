//! Mail's HTML made into formatted text, which a window can draw without a web engine: paragraphs,
//! headings, lists, quotes and preformatted text, with bold, italic and links kept. Scripts,
//! styles and hidden parts are left out. Pictures are kept as a list: remote ones are only
//! fetched when the person asks (`Show Images`), and tracking pixels (pictures too small or
//! hidden to see, or from known trackers) are dropped and counted. A picture that is a link
//! keeps that link on its text, so it stays clickable while the picture is held back. Links
//! lose their `utm_` tracking parameters.
//!
//! Tables of figures (a receipt, an invitation) are kept as rows and columns, and tables that
//! only lay a page out are read cell by cell. Links drawn as buttons are marked, signatures and
//! the quoted history at the end of a reply are found, so a window can dim one and fold the
//! other. `original` makes the HTML safe to open in a browser under the same rules.
//!
//! Plain text goes through the same form (`from_text`), so a window draws every message one way.
//! Mail reads messages with it (`rivet_mailbox::html`), and Calendar an event's notes.

#![forbid(unsafe_code)]

/// A run of text with one look.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Span {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub mono: bool,
    pub link: Option<String>,
    /// A link the sender drew as a button (a colored box or a bordered pill around it).
    pub button: bool,
}

/// A cell of a table of figures or labels, as a receipt or an invitation has.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cell {
    pub spans: Vec<Span>,
    /// A heading cell.
    pub head: bool,
    /// Lined up on the right, as prices are.
    pub right: bool,
    /// How many columns it covers.
    pub cols: u8,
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
    /// A table of figures or labels, kept as rows and columns. Tables that only lay a page out
    /// are read as the blocks in their cells instead.
    Table(Vec<Vec<Cell>>),
}

/// A paragraph or the like, and how many quotes deep it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub kind: Kind,
    pub quote: u8,
    pub spans: Vec<Span>,
    /// A line of a run of lines (a `div` or a table cell), drawn close to the one before when
    /// that is one too; paragraphs, headings and lists get room around them.
    pub tight: bool,
}

impl Block {
    pub fn text(&self) -> String {
        match &self.kind {
            Kind::Table(rows) => rows.iter().map(|r| r.iter().map(|c| c.spans.iter().map(|s| s.text.as_str()).collect::<String>()).collect::<Vec<_>>().join("  ")).collect::<Vec<_>>().join("\n"),
            _ => self.spans.iter().map(|s| s.text.as_str()).collect(),
        }
    }

    /// A gap the sender left (a blank line), drawn as space.
    pub fn is_gap(&self) -> bool {
        self.spans.is_empty() && !matches!(self.kind, Kind::Table(_) | Kind::Rule)
    }

    /// Whether it reads right to left: its first letter is Hebrew, Arabic or another script
    /// written that way, as `dir="auto"` decides.
    /// A short line of a run of lines, as an address, a sign-off or a heading set in a table cell
    /// are: drawn close to the line before when that is one too. Longer text is a paragraph, and
    /// gets room around it even when the sender wrote it in a table cell.
    pub fn is_line(&self) -> bool {
        self.tight && self.kind == Kind::Para && !self.spans.iter().all(|s| s.button) && self.text().lines().all(|l| l.chars().count() <= 60)
    }

    pub fn rtl(&self) -> bool {
        let first = self.spans.iter().flat_map(|s| s.text.chars()).find(|c| c.is_alphabetic());
        first.is_some_and(|c| matches!(c as u32, 0x0590..=0x08FF | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFF | 0x10800..=0x10FFF | 0x1E800..=0x1EFFF))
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
    /// The width the sender gave it, in pixels: a picture is never drawn wider than this.
    pub width: Option<f32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Doc {
    pub blocks: Vec<Block>,
    pub images: Vec<Image>,
    /// Tracking pixels left out.
    pub trackers: usize,
    /// Blocks that are a signature, drawn dimmer.
    pub signature: Vec<std::ops::Range<usize>>,
    /// The earlier messages quoted at the end of a reply, folded away until asked for.
    pub quoted: Option<std::ops::Range<usize>>,
    /// Where a newsletter's footer starts (why it was sent, the unsubscribe link, the mailing
    /// address), drawn smaller and dimmer and left out of a quote.
    pub footer: Option<usize>,
}

impl Doc {
    /// Whether it has pictures from the internet, held back.
    pub fn has_remote_images(&self) -> bool {
        self.images.iter().any(|i| i.remote)
    }
}

/// Addresses that only serve tracking pixels: parts of the address seen in them.
pub(crate) const TRACKERS: &[&str] =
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

/// Whether a link from a message or an event is one to hand to the desktop: a web page, a mail
/// address, a phone number or a place. Anything else (a file on this computer, another app's
/// own kind of address) is left unopened, since the sender chose it.
pub fn opens_outside(url: &str) -> bool {
    let Some((kind, rest)) = url.split_once(':') else { return false };
    !rest.is_empty() && ["http", "https", "mailto", "tel", "sms", "geo"].iter().any(|k| kind.eq_ignore_ascii_case(k))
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
    /// Open links: the address, and whether it's drawn as a button.
    links: Vec<(Option<String>, bool)>,
    lists: Vec<Option<u32>>,
    /// Open table cells: whether each is colored like a button's box.
    cells: Vec<bool>,
    /// Open `div`s: where a signature began, for those that hold one.
    divs: Vec<Option<usize>>,
}

/// Tags that start a line of their own, drawn close to the line before.
const LINES: &[&str] = &["div", "section", "article", "header", "footer", "center", "table", "tr", "td", "th", "main", "nav", "tbody", "thead"];
/// Tags that start a paragraph, with room around it.
const PARAGRAPHS: &[&str] = &["p", "dl", "dt", "dd", "address", "figure", "figcaption"];

impl Builder {
    fn link(&self) -> Option<String> {
        self.links.iter().rev().find_map(|(l, _)| l.clone())
    }

    fn button(&self) -> bool {
        self.links.last().is_some_and(|(_, b)| *b)
    }

    /// End the block being written, keeping it when it has something in it.
    fn end(&mut self) {
        if let Some(mut b) = self.cur.take() {
            if b.kind != Kind::Pre {
                while let Some(last) = b.spans.last_mut() {
                    let t = last.text.trim_end().len();
                    last.text.truncate(t);
                    if !last.text.is_empty() {
                        break;
                    }
                    b.spans.pop();
                }
            }
            b.spans.retain(|s| !s.text.is_empty());
            // Addresses written out as words, not links, become links as in plain text.
            if b.kind != Kind::Pre && b.spans.iter().any(|s| s.link.is_none() && !s.mono && (s.text.contains("://") || s.text.contains("www."))) {
                b.spans = b
                    .spans
                    .into_iter()
                    .flat_map(|s| {
                        if s.link.is_some() || s.mono {
                            return vec![s];
                        }
                        s.text.split('\n').enumerate().flat_map(|(i, line)| (i > 0).then(|| Span { text: "\n".into(), ..s.clone() }).into_iter().chain(linkify(line).into_iter().map(|l| Span { text: l.text, link: l.link, ..s.clone() }))).collect()
                    })
                    .collect();
            }
            if !b.spans.is_empty() && !b.text().trim().is_empty() {
                self.doc.blocks.push(b);
            }
        }
    }

    fn start(&mut self, kind: Kind, tight: bool) {
        self.end();
        self.cur = Some(Block { kind, quote: self.quote, spans: Vec::new(), tight });
    }

    /// Whether the block being written has no words yet.
    fn empty(&self) -> bool {
        self.cur.as_ref().is_none_or(|b| b.spans.iter().all(|s| s.text.trim().is_empty()))
    }

    /// A blank line the sender left, once, and never at the top.
    fn gap(&mut self) {
        self.end();
        if self.doc.blocks.last().is_some_and(|b| !b.is_gap()) {
            self.doc.blocks.push(Block { kind: Kind::Para, quote: self.quote, spans: Vec::new(), tight: true });
        }
    }

    /// A line break: a new line in the block, and a new paragraph for two in a row.
    fn line_break(&mut self) {
        if self.pre > 0 {
            self.push_text("\n");
            return;
        }
        if self.empty() {
            self.gap();
            return;
        }
        let Some(b) = self.cur.as_mut() else { return };
        let ends_in_break = b.spans.iter().rev().find(|s| !s.text.trim_matches(' ').is_empty()).is_some_and(|s| s.text.trim_end_matches(' ').ends_with('\n'));
        if ends_in_break {
            let kind = if matches!(b.kind, Kind::Item(..)) { Kind::Para } else { b.kind.clone() };
            self.start(kind, false);
            return;
        }
        if let Some(last) = b.spans.last_mut() {
            let t = last.text.trim_end_matches(' ').len();
            last.text.truncate(t);
            last.text.push('\n');
        }
    }

    fn push_text(&mut self, text: &str) {
        if self.cur.is_none() {
            self.cur = Some(Block { kind: if self.pre > 0 { Kind::Pre } else { Kind::Para }, quote: self.quote, spans: Vec::new(), tight: true });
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
        let (bold, italic, mono, link, button) = (self.bold > 0, self.italic > 0, self.mono > 0 || pre, self.link(), self.button());
        let Some(b) = self.cur.as_mut() else { return };
        let at_start = b.spans.iter().all(|s| s.text.is_empty()) || b.spans.last().is_some_and(|s| s.text.ends_with(' ') || s.text.ends_with('\n'));
        if !pre && at_start {
            t = t.trim_start().to_string();
        }
        if t.is_empty() {
            return;
        }
        match b.spans.last_mut() {
            Some(s) if s.bold == bold && s.italic == italic && s.mono == mono && s.link == link && s.button == button => s.text.push_str(&t),
            _ => b.spans.push(Span { text: t, bold, italic, mono, link, button }),
        }
    }

    fn image(&mut self, a: &[(String, String)]) {
        let src = attr(a, "src").unwrap_or("").trim().to_string();
        let style = attr(a, "style").unwrap_or("");
        let w = px(attr(a, "width")).or_else(|| px(style_of(style, "width")));
        let h = px(attr(a, "height")).or_else(|| px(style_of(style, "height")));
        if is_tracker(&src, w, h, a) {
            if src.to_ascii_lowercase().starts_with("http") {
                self.doc.trackers += 1;
            }
            return;
        }
        let lower = src.to_ascii_lowercase();
        if src.is_empty() || lower.starts_with("data:") && src.len() > 200_000 {
            return;
        }
        let remote = lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("//");
        let alt = attr(a, "alt").or(attr(a, "title")).unwrap_or("").trim().to_string();
        let link = self.link();
        self.doc.images.push(Image { src, alt, remote, link: link.clone(), width: w });
        let n = self.doc.images.len() - 1;
        let tight = self.cur.as_ref().is_none_or(|c| c.tight);
        self.start(Kind::Image(n), tight);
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

    /// A table of figures or labels, as rows of cells; `None` for a table that lays a page out.
    fn table(&mut self, inner: &str) -> bool {
        let Some(rows) = data_table(inner) else { return false };
        self.end();
        self.doc.blocks.push(Block { kind: Kind::Table(rows), quote: self.quote, spans: Vec::new(), tight: false });
        true
    }
}

/// A picture that is only there to tell the sender the message was opened: too small or hidden
/// to see, or from a known tracker's address.
fn is_tracker(src: &str, w: Option<f32>, h: Option<f32>, a: &[(String, String)]) -> bool {
    let lower = src.to_ascii_lowercase();
    let tiny = w.is_some_and(|w| w <= 2.0) && h.is_none_or(|h| h <= 2.0) || h.is_some_and(|h| h <= 2.0) && w.is_none_or(|w| w <= 2.0);
    tiny || hidden(a) || TRACKERS.iter().any(|t| lower.contains(t))
}

/// Whether a link is drawn as a button: a colored or bordered box with room around the words,
/// on the link or on the table cell it sits alone in.
fn buttonish(a: &[(String, String)]) -> bool {
    let style = attr(a, "style").unwrap_or("").to_ascii_lowercase();
    let class = attr(a, "class").unwrap_or("").to_ascii_lowercase();
    let filled = attr(a, "bgcolor").is_some() || style_of(&style, "background").is_some_and(|v| v.starts_with('#') || v.starts_with("rgb")) || style_of(&style, "background-color").is_some();
    let boxed = style_of(&style, "border-radius").is_some() || style_of(&style, "border").is_some_and(|v| !v.starts_with("none") && !v.starts_with('0'));
    let padded = style_of(&style, "padding").is_some_and(|v| !v.starts_with('0'));
    class.split_whitespace().any(|c| c.contains("button") || c == "btn" || c.starts_with("btn-")) || (filled || boxed) && padded || filled && boxed
}

/// A tag in HTML: where it starts and ends, its name in lower case, whether it closes, and
/// the text of its attributes. Comments and declarations are skipped.
struct Tag<'a> {
    start: usize,
    end: usize,
    name: String,
    closing: bool,
    attrs: &'a str,
}

fn next_tag(html: &str, from: usize) -> Option<Tag<'_>> {
    let mut at = from;
    loop {
        let lt = at + html.get(at..)?.find('<')?;
        let rest = &html[lt..];
        if let Some(r) = rest.strip_prefix("<!--") {
            at = r.find("-->").map(|i| lt + 4 + i + 3)?;
            continue;
        }
        let gt = find_tag_end(rest)?;
        let inner = &rest[1..gt];
        if inner.starts_with('!') || inner.starts_with('?') {
            at = lt + gt + 1;
            continue;
        }
        let closing = inner.starts_with('/');
        let inner = inner.trim_start_matches('/');
        let name_end = inner.find(|c: char| c.is_whitespace() || c == '/').unwrap_or(inner.len());
        return Some(Tag { start: lt, end: lt + gt + 1, name: inner[..name_end].to_ascii_lowercase(), closing, attrs: &inner[name_end..] });
    }
}

/// Where the `</table>` that closes a table opened just before `html` starts, and where it ends.
fn table_end(html: &str) -> Option<(usize, usize)> {
    let mut depth = 1;
    let mut at = 0;
    while let Some(t) = next_tag(html, at) {
        at = t.end;
        if t.name == "table" {
            depth += if t.closing { -1 } else { 1 };
            if depth == 0 {
                return Some((t.start, t.end));
            }
        }
    }
    None
}

/// A table's rows and cells when it holds figures or labels: two rows or more, a row with two
/// cells or more, and only short words in each cell, as receipts and invitations have. A table
/// with tables, paragraphs, lists or pictures inside lays out a page, so it's `None`.
fn data_table(inner: &str) -> Option<Vec<Vec<Cell>>> {
    const BLOCKS: &[&str] = &["table", "p", "div", "h1", "h2", "h3", "h4", "h5", "h6", "ul", "ol", "blockquote", "pre", "img", "hr"];
    let mut rows: Vec<Vec<(usize, usize, Cell)>> = Vec::new();
    let mut open: Option<(usize, Cell)> = None;
    let mut at = 0;
    let close = |rows: &mut Vec<Vec<(usize, usize, Cell)>>, open: &mut Option<(usize, Cell)>, end: usize| {
        if let (Some((start, cell)), Some(row)) = (open.take(), rows.last_mut()) {
            row.push((start, end, cell));
        }
    };
    while let Some(t) = next_tag(inner, at) {
        at = t.end;
        if BLOCKS.contains(&t.name.as_str()) {
            return None;
        }
        match (t.name.as_str(), t.closing) {
            ("tr", false) => {
                close(&mut rows, &mut open, t.start);
                rows.push(Vec::new());
            }
            ("td" | "th", false) => {
                close(&mut rows, &mut open, t.start);
                if rows.is_empty() {
                    rows.push(Vec::new());
                }
                let a = attrs(t.attrs);
                let style = attr(&a, "style").unwrap_or("");
                let right = attr(&a, "align").is_some_and(|v| v.eq_ignore_ascii_case("right")) || style_of(style, "text-align").is_some_and(|v| v.starts_with("right"));
                let cols = attr(&a, "colspan").and_then(|v| v.trim().parse().ok()).unwrap_or(1u8).clamp(1, 20);
                open = Some((t.end, Cell { spans: Vec::new(), head: t.name == "th", right, cols }));
            }
            ("td" | "th" | "tr", true) => close(&mut rows, &mut open, t.start),
            _ => {}
        }
    }
    close(&mut rows, &mut open, inner.len());
    rows.retain(|r| !r.is_empty());
    let widest = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    if rows.len() < 2 || widest < 2 {
        return None;
    }
    let mut out = Vec::new();
    for row in rows {
        let mut cells = Vec::new();
        for (start, end, mut cell) in row {
            let doc = convert(&inner[start..end]);
            for (i, b) in doc.blocks.iter().filter(|b| !b.is_gap()).enumerate() {
                if i > 0 {
                    cell.spans.push(Span { text: "\n".into(), ..Default::default() });
                }
                cell.spans.extend(b.spans.iter().cloned());
            }
            if cell.spans.iter().map(|s| s.text.chars().count()).sum::<usize>() > 200 {
                return None;
            }
            cells.push(cell);
        }
        out.push(cells);
    }
    // Every cell empty but one in each row: words in a frame, not a table.
    if out.iter().all(|r| r.iter().filter(|c| !c.spans.is_empty()).count() < 2) {
        return None;
    }
    Some(out)
}

/// Mail's HTML as formatted text.
pub fn convert(html: &str) -> Doc {
    let mut b = Builder { doc: Doc::default(), cur: None, bold: 0, italic: 0, mono: 0, pre: 0, quote: 0, links: Vec::new(), lists: Vec::new(), cells: Vec::new(), divs: Vec::new() };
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
            ("a", false) => {
                let href = href_of(&a);
                let button = href.is_some() && (buttonish(&a) || b.cells.last() == Some(&true));
                // A button stands on a line of its own.
                if button {
                    let tight = b.cur.as_ref().is_none_or(|c| c.tight);
                    b.start(Kind::Para, tight);
                }
                b.links.push((href, button));
            }
            ("a", true) => {
                if b.links.pop().is_some_and(|(_, button)| button) {
                    b.start(Kind::Para, true);
                }
            }
            // An image map's areas are the links; the picture itself has none.
            ("area", false) => {
                if let Some(href) = href_of(&a) {
                    let alt = attr(&a, "alt").unwrap_or("").trim();
                    let text = if alt.is_empty() { href.clone() } else { alt.to_string() };
                    b.links.push((Some(href), false));
                    b.push_text(&text);
                    b.links.pop();
                    b.push_text(" ");
                }
            }
            ("br", _) => b.line_break(),
            ("table", false) => {
                if let Some((end, after)) = table_end(rest)
                    && b.table(&rest[..end])
                {
                    rest = &rest[after..];
                    continue;
                }
                b.start(Kind::Para, true);
            }
            ("td" | "th", false) => {
                b.cells.push(buttonish(&a));
                b.start(Kind::Para, true);
            }
            ("td" | "th", true) => {
                b.cells.pop();
                b.start(Kind::Para, true);
            }
            ("div", false) => {
                let class = attr(&a, "class").unwrap_or("");
                let sig = class.split_whitespace().any(|c| matches!(c, "gmail_signature" | "moz-signature" | "signature")) || attr(&a, "id").is_some_and(|i| i.eq_ignore_ascii_case("signature")) || attr(&a, "data-smartmail") == Some("gmail_signature");
                b.end();
                b.divs.push(sig.then_some(b.doc.blocks.len()));
                b.start(Kind::Para, true);
            }
            ("div", true) => {
                b.end();
                if let Some(Some(start)) = b.divs.pop()
                    && start < b.doc.blocks.len()
                {
                    b.doc.signature.push(start..b.doc.blocks.len());
                }
                b.start(Kind::Para, true);
            }
            (n, _) if LINES.contains(&n) => b.start(Kind::Para, true),
            (n, _) if PARAGRAPHS.contains(&n) => b.start(Kind::Para, false),
            ("h1" | "h2" | "h3" | "h4" | "h5" | "h6", false) => b.start(Kind::Heading(name.as_bytes()[1] - b'0'), false),
            ("h1" | "h2" | "h3" | "h4" | "h5" | "h6", true) => b.start(Kind::Para, false),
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
                b.start(Kind::Para, false);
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
                b.start(Kind::Item(depth, mark), false);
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
                b.start(Kind::Pre, false);
            }
            ("pre", true) => {
                b.pre = b.pre.saturating_sub(1);
                b.start(Kind::Para, false);
            }
            ("hr", _) => {
                b.end();
                b.doc.blocks.push(Block { kind: Kind::Rule, quote: b.quote, spans: vec![Span { text: "—".into(), ..Default::default() }], tight: false });
            }
            ("img", false) => b.image(&a),
            _ => {}
        }
    }
    b.end();
    while b.doc.blocks.last().is_some_and(Block::is_gap) {
        b.doc.blocks.pop();
    }
    let mut doc = b.doc;
    finish(&mut doc);
    doc
}

/// A line that says who wrote the quote under it: "On Tue, Dec 1, 2026, Sam wrote:".
fn is_attribution(b: &Block) -> bool {
    let t = b.text();
    let t = t.trim();
    t.chars().count() < 300 && ["wrote:", "writes:", "a écrit :", "a écrit:", "schrieb:", "escribió:", "scritto:"].iter().any(|w| t.ends_with(w))
}

/// The header an Outlook reply puts over the message it answers, with no quote marks:
/// From, then Sent or Date, then Subject.
fn is_reply_header(b: &Block) -> bool {
    let t = b.text();
    if t.trim_start().starts_with("-----Original Message-----") {
        return true;
    }
    let lines: Vec<&str> = t.lines().map(str::trim).collect();
    lines.first().is_some_and(|l| l.starts_with("From:")) && lines.iter().any(|l| l.starts_with("Sent:") || l.starts_with("Date:")) && lines.iter().any(|l| l.starts_with("Subject:"))
}

fn is_forward(b: &Block) -> bool {
    let t = b.text();
    t.contains("Forwarded message") || t.contains("Begin forwarded message") || t.contains("Forwarded Message")
}

/// The signature's `-- ` line (or the dash a notification sets over its footer).
fn is_signature_mark(b: &Block) -> bool {
    let first = b.text();
    let first = first.lines().next().unwrap_or("").trim();
    matches!(first, "--" | "—" | "__")
}

/// Signatures after a `-- ` line, and the quoted history at the end of a reply.
fn finish(doc: &mut Doc) {
    let n = doc.blocks.len();
    let mut i = 0;
    while i < n {
        if !is_signature_mark(&doc.blocks[i]) {
            i += 1;
            continue;
        }
        let q = doc.blocks[i].quote;
        let mut j = i + 1;
        while j < n && doc.blocks[j].quote == q && !is_attribution(&doc.blocks[j]) && !is_reply_header(&doc.blocks[j]) {
            j += 1;
        }
        while j > i + 1 && doc.blocks[j - 1].is_gap() {
            j -= 1;
        }
        if !doc.signature.iter().any(|r| r.contains(&i)) {
            doc.signature.push(i..j);
        }
        i = j;
    }
    let blocks = &doc.blocks;
    let in_sig = |k: usize| doc.signature.iter().any(|r| r.contains(&k));
    let mut found = None;
    for s in 0..n {
        let b = &blocks[s];
        if b.is_gap() {
            continue;
        }
        if is_forward(b) {
            break;
        }
        let prev = (0..s).rev().find(|&k| !blocks[k].is_gap()).map(|k| blocks[k].quote);
        let (deeper_than, bump) = if is_attribution(b) && (s + 1..n).find(|&k| !blocks[k].is_gap()).is_some_and(|k| blocks[k].quote > b.quote) {
            (b.quote, false)
        } else if b.quote == 0 && is_reply_header(b) {
            (0, true)
        } else if b.quote > 0 && prev.is_some_and(|q| q < b.quote) {
            (b.quote - 1, false)
        } else {
            continue;
        };
        // Something of this message has to come first, or the quote is all there is.
        if !(0..s).any(|k| !blocks[k].is_gap() && blocks[k].quote <= deeper_than && !in_sig(k)) {
            continue;
        }
        let end = if bump {
            n
        } else {
            let mut e = s + 1;
            for (k, b) in blocks.iter().enumerate().skip(s + 1) {
                if b.is_gap() {
                    continue;
                }
                if b.quote <= deeper_than {
                    break;
                }
                e = k + 1;
            }
            e
        };
        // What follows has to be a signature at most; quotes answered in between aren't history.
        if (end..n).any(|k| !blocks[k].is_gap() && !in_sig(k)) {
            continue;
        }
        found = Some((s..end, bump));
        break;
    }
    if let Some((range, bump)) = found {
        if bump {
            for b in &mut doc.blocks[range.clone()] {
                b.quote += 1;
            }
        }
        doc.quoted = Some(range);
    }
    doc.footer = footer_start(doc);
}

/// Words a newsletter's footer says about why it was sent.
const FOOTER_WORDS: &[&str] =
    &["this email was sent to", "this message was sent to", "this email was sent by", "you are receiving this", "you're receiving this", "you received this email", "opted in to receive", "update your preferences", "manage your preferences", "email preferences", "manage your subscription"];

/// Where a newsletter's footer starts: its first line among the last few blocks that says why the
/// mail was sent or links to unsubscribe, with the row of icons, rule or gap right above it. A
/// footer always has an unsubscribe link, and something of the message has to come first.
fn footer_start(doc: &Doc) -> Option<usize> {
    let n = doc.blocks.len();
    let unsubscribe = |b: &Block| b.spans.iter().any(|s| s.link.as_ref().is_some_and(|l| l.to_ascii_lowercase().contains("unsubscribe")) || s.link.is_some() && s.text.to_lowercase().contains("unsubscribe"));
    let says = |b: &Block| {
        let t = b.text().to_lowercase();
        FOOTER_WORDS.iter().any(|w| t.contains(w)) || unsubscribe(b)
    };
    let in_quote = |k: usize| doc.quoted.as_ref().is_some_and(|q| q.contains(&k));
    let mut start = (n.saturating_sub(12)..n).find(|&k| doc.blocks[k].quote == 0 && !in_quote(k) && says(&doc.blocks[k]))?;
    if !doc.blocks[start..].iter().any(unsubscribe) {
        return None;
    }
    while start > 0 {
        let above = &doc.blocks[start - 1];
        let icon = matches!(above.kind, Kind::Image(i) if doc.images[i].link.is_some() && doc.images[i].width.is_some_and(|w| w <= 64.0));
        if !(above.is_gap() || above.kind == Kind::Rule || icon) {
            break;
        }
        start -= 1;
    }
    (0..start).any(|k| !doc.blocks[k].is_gap()).then_some(start)
}

/// Whether a link's address is worth writing out in a quote: short enough to read, and not a
/// tracker's redirect that only says who clicked.
fn readable_link(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    (lower.starts_with("http://") || lower.starts_with("https://")) && url.chars().count() <= 80 && !TRACKERS.iter().chain(&["/track", "/click", "/trk", "/redirect", "/ls/", "unsubscribe"]).any(|t| lower.contains(t))
}

/// A message's HTML to open in a web browser, kept to the rules the window keeps: scripts,
/// frames, forms' targets and other pages' styles are taken out, tracking pixels are dropped,
/// links lose their `utm_` parameters and pictures attached to the message are put inside it.
/// Pictures from the internet stay blocked unless `pictures` (Show Images) says otherwise; a
/// Content-Security-Policy at the top makes the browser keep to that too, for any address the
/// rewriting missed (CSS backgrounds, `srcset`).
pub fn original(html: &str, inline: &[(String, String, Vec<u8>)], pictures: bool) -> String {
    const DROP: &[&str] = &["script", "iframe", "frame", "frameset", "object", "embed", "applet", "noscript", "template", "form"];
    const VOID: &[&str] = &["link", "base", "meta", "input", "button", "source", "track", "img", "audio", "video"];
    let img_src = if pictures { "data: https: http:" } else { "data:" };
    let mut out = format!("<!DOCTYPE html>\n<meta charset=\"utf-8\">\n<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src {img_src}; style-src 'unsafe-inline'; font-src data:; form-action 'none'; base-uri 'none'\">\n<meta name=\"referrer\" content=\"no-referrer\">\n");
    let mut at = 0;
    let mut skip: Option<String> = None;
    while let Some(t) = next_tag(html, at) {
        if skip.is_none() {
            out.push_str(&html[at..t.start]);
        }
        at = t.end;
        if let Some(s) = &skip {
            if t.closing && &t.name == s {
                skip = None;
            }
            continue;
        }
        if DROP.contains(&t.name.as_str()) {
            if !t.closing && !t.attrs.trim_end().ends_with('/') {
                skip = Some(t.name);
            }
            continue;
        }
        let tag = &html[t.start..t.end];
        if t.closing {
            out.push_str(tag);
            continue;
        }
        let a = attrs(t.attrs);
        match t.name.as_str() {
            // A page's own stylesheet from elsewhere, a refresh to another address, a base for links.
            "link" | "base" | "audio" | "video" | "source" | "track" => continue,
            "meta" if attr(&a, "http-equiv").is_some_and(|v| v.eq_ignore_ascii_case("refresh") || v.eq_ignore_ascii_case("content-security-policy")) => continue,
            "img" => {
                let src = attr(&a, "src").unwrap_or("").trim();
                let style = attr(&a, "style").unwrap_or("");
                let w = px(attr(&a, "width")).or_else(|| px(style_of(style, "width")));
                let h = px(attr(&a, "height")).or_else(|| px(style_of(style, "height")));
                if is_tracker(src, w, h, &a) {
                    continue;
                }
                let src = match src.get(..4).filter(|p| p.eq_ignore_ascii_case("cid:")) {
                    Some(_) => match inline.iter().find(|(cid, _, _)| cid.eq_ignore_ascii_case(&src[4..])) {
                        Some((_, mime, data)) => format!("data:{mime};base64,{}", b64(data)),
                        None => String::new(),
                    },
                    None => src.to_string(),
                };
                out.push_str(&rebuild("img", &a, |k, v| match k {
                    "src" => Some(src.clone()),
                    "srcset" if !pictures => None,
                    _ => Some(v.to_string()),
                }));
            }
            "a" | "area" => out.push_str(&rebuild(&t.name, &a, |k, v| match k {
                "href" => href_of(&a),
                "target" | "ping" => None,
                _ => Some(v.to_string()),
            })),
            n if !VOID.contains(&n) || a.iter().any(|(k, _)| k.starts_with("on")) => out.push_str(&rebuild(n, &a, |k, v| (!k.starts_with("on")).then(|| v.to_string()))),
            _ => out.push_str(tag),
        }
    }
    if skip.is_none() {
        out.push_str(&html[at..]);
    }
    out
}

/// A tag written again from its attributes, each kept, changed or left out by `keep`.
fn rebuild(name: &str, a: &[(String, String)], keep: impl Fn(&str, &str) -> Option<String>) -> String {
    let mut out = format!("<{name}");
    for (k, v) in a {
        if let Some(v) = keep(k, v) {
            out.push_str(&format!(" {k}=\"{}\"", v.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;")));
        }
    }
    out.push('>');
    out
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
            doc.blocks.push(Block { kind: Kind::Para, quote, spans: Vec::new(), tight: true });
        }
        blank = false;
        doc.blocks.push(Block { kind: Kind::Para, quote, spans: linkify(l.trim_end()), tight: true });
    }
    finish(&mut doc);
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
/// A converted document as a reply quotes it: the text as it reads, each link's address after its
/// words when the address is short and real (`the list <https://…>`, once), and no pictures,
/// trackers' links or newsletter footer.
pub fn plain_with_links(doc: &Doc) -> String {
    plain(doc, true)
}

fn plain(doc: &Doc, quoting: bool) -> String {
    let mut out = String::new();
    let mut written: Vec<String> = Vec::new();
    let mut words = |spans: &'_ [Span]| -> String {
        let mut s = String::new();
        let mut i = 0;
        while i < spans.len() {
            // A link's words can be split over several spans (a bold word in it).
            let link = spans[i].link.as_deref();
            let mut j = i + 1;
            while link.is_some() && j < spans.len() && spans[j].link.as_deref() == link {
                j += 1;
            }
            let text: String = spans[i..j].iter().map(|s| s.text.as_str()).collect();
            s.push_str(&text);
            if let Some(l) = link
                && quoting
                && !text.trim().is_empty()
                && text.trim() != l
                && readable_link(l)
                && !written.iter().any(|w| w == l)
            {
                written.push(l.to_string());
                s.push_str(&format!(" <{l}>"));
            }
            i = j;
        }
        s
    };
    let shown = |(k, b): &(usize, &Block)| !quoting || !(matches!(b.kind, Kind::Image(_)) || doc.footer.is_some_and(|f| *k >= f));
    let blocks: Vec<(usize, &Block)> = doc.blocks.iter().enumerate().filter(shown).collect();
    // A blank line is owed before the next block, quoted as deep as the shallower of the two.
    let mut owed: Option<u8> = None;
    let mut prev: Option<&Block> = None;
    for (_, b) in blocks {
        if b.is_gap() {
            owed = Some(owed.map_or(b.quote, |q| q.min(b.quote)));
            continue;
        }
        let text = match &b.kind {
            Kind::Table(rows) => rows.iter().map(|r| r.iter().map(|c| words(&c.spans).replace('\n', ", ")).filter(|t| !t.is_empty()).collect::<Vec<_>>().join("  ")).collect::<Vec<_>>().join("\n"),
            _ => words(&b.spans),
        };
        let text = match &b.kind {
            Kind::Item(d, m) => format!("{}{m} {text}", "  ".repeat(d.saturating_sub(1) as usize)),
            Kind::Image(i) => format!("[{}]", if text.is_empty() { doc.images.get(*i).map(|im| im.alt.clone()).unwrap_or_default() } else { text }),
            _ => text,
        };
        if text.trim().is_empty() {
            continue;
        }
        if let Some(p) = prev {
            let close = p.is_line() && b.is_line() || matches!((&p.kind, &b.kind), (Kind::Item(..), Kind::Item(..))) || p.tight && b.tight && matches!(b.kind, Kind::Image(_));
            if owed.is_some() || !close {
                let q = owed.unwrap_or(p.quote).min(p.quote).min(b.quote);
                out.push_str("> ".repeat(q as usize).trim_end());
                out.push('\n');
            }
        }
        owed = None;
        let q = "> ".repeat(b.quote as usize);
        for l in text.lines() {
            out.push_str(&q);
            out.push_str(l);
            out.push('\n');
        }
        prev = Some(b);
    }
    out.trim_end().to_string() + "\n"
}

/// Base64 (RFC 4648), padded: a picture put in the HTML `original` makes.
fn b64(data: &[u8]) -> String {
    const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |n, (i, b)| n | (*b as u32) << (16 - 8 * i));
        for i in 0..4 {
            out.push(if i <= chunk.len() { B64[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Links a sender chose open only as web pages, mail, phone numbers and places: never a
    /// file on this computer, a script or another app's own kind of address.
    #[test]
    fn only_plain_links_open_outside() {
        for yes in ["https://example.org/a?b=1", "HTTP://example.org", "mailto:sam@example.org", "tel:+15550100", "geo:0,0?q=Main%20St"] {
            assert!(opens_outside(yes), "{yes}");
        }
        for no in ["file:///home/sam/.bashrc", "/home/sam/.cache/rivet-mail/open/1-0-0/run.desktop", "javascript:alert(1)", "steam://run/1", "vscode://x/y", "smb://host/share", "--help", "https:", "", "example.org"] {
            assert!(!opens_outside(no), "{no}");
        }
    }

    #[test]
    fn formatting_links_and_lists_are_kept() {
        let d = convert(
            "<html><head><style>p{color:red}</style><title>x</title></head><body><h1>Hello</h1><p>Read <b>this</b> &amp; <a href=\"https://example.org/a?utm_source=mail&id=4\">that</a>.</p><ul><li>one</li><li>two</li></ul><ol><li>first</li></ol><blockquote>quoted<br>more</blockquote><script>alert(1)</script></body></html>",
        );
        let texts: Vec<String> = d.blocks.iter().map(Block::text).collect();
        assert_eq!(texts, ["Hello", "Read this & that.", "one", "two", "first", "quoted\nmore"]);
        assert_eq!(d.blocks[0].kind, Kind::Heading(1));
        assert!(d.blocks[1].spans.iter().any(|s| s.bold && s.text == "this"));
        assert_eq!(d.blocks[1].spans.iter().find(|s| s.text == "that").and_then(|s| s.link.clone()).as_deref(), Some("https://example.org/a?id=4"));
        assert_eq!(d.blocks[2].kind, Kind::Item(1, "•".into()));
        assert_eq!(d.blocks[4].kind, Kind::Item(1, "1.".into()));
        assert_eq!(d.blocks[5].quote, 1);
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
        assert_eq!(texts, ["Cell one", "Cell two", "a  b ☺ ☃ &bogus;"]);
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

    fn corpus(name: &str) -> Doc {
        let text = match name {
            "newsletter" => include_str!("../../rivet-mailbox/tests/corpus/newsletter.html"),
            "receipt" => include_str!("../../rivet-mailbox/tests/corpus/receipt.html"),
            "github" => include_str!("../../rivet-mailbox/tests/corpus/github.html"),
            "invite" => include_str!("../../rivet-mailbox/tests/corpus/invite.html"),
            "forward" => include_str!("../../rivet-mailbox/tests/corpus/forward.html"),
            "pictures" => include_str!("../../rivet-mailbox/tests/corpus/pictures.html"),
            "long-urls" => include_str!("../../rivet-mailbox/tests/corpus/long-urls.html"),
            "code" => include_str!("../../rivet-mailbox/tests/corpus/code.html"),
            "rtl" => include_str!("../../rivet-mailbox/tests/corpus/rtl.html"),
            "promo" => include_str!("../../rivet-mailbox/tests/corpus/promo.html"),
            "dark-hostile" => include_str!("../../rivet-mailbox/tests/corpus/dark-hostile.html"),
            "reply-html" => include_str!("../../rivet-mailbox/tests/corpus/reply-html.html"),
            "outlook-reply" => include_str!("../../rivet-mailbox/tests/corpus/outlook-reply.html"),
            "reply-chain" => return from_text(include_str!("../../rivet-mailbox/tests/corpus/reply-chain.txt")),
            _ => unreachable!(),
        };
        convert(text)
    }

    fn find<'a>(d: &'a Doc, words: &str) -> (usize, &'a Block) {
        d.blocks.iter().enumerate().find(|(_, b)| b.text().contains(words)).unwrap_or_else(|| panic!("no block with {words:?}"))
    }

    #[test]
    fn a_receipt_keeps_its_columns() {
        let d = corpus("receipt");
        let tables: Vec<&Vec<Vec<Cell>>> = d.blocks.iter().filter_map(|b| if let Kind::Table(r) = &b.kind { Some(r) } else { None }).collect();
        assert_eq!(tables.len(), 1, "the items are a table, the addresses beside each other are not");
        let rows = tables[0];
        assert_eq!(rows.len(), 8);
        assert!(rows[0].iter().all(|c| c.head));
        let text = |c: &Cell| c.spans.iter().map(|s| s.text.as_str()).collect::<String>();
        assert_eq!(rows[1].iter().map(text).collect::<Vec<_>>(), ["Harbor Blend, whole bean, 340 g", "2", "$32.00"]);
        assert!(rows[1][2].right, "prices line up on the right");
        assert_eq!((text(&rows[7][0]).as_str(), rows[7][0].cols, rows[7][0].spans[0].bold), ("Total", 2, true));
        // The layout table beside it becomes one block per column, lines kept.
        assert_eq!(find(&d, "Shipping to").1.text(), "Shipping to\nRivet\n12 Lighthouse Lane\nPort Ellis, ME 04011");
        assert_eq!(find(&d, "Paid with").1.text(), "Paid with\nVisa ending in 4242\nDecember 1, 2026");
        assert!(find(&d, "Track your order").1.spans.iter().all(|s| s.button));
        assert!(to_plain(include_str!("../../rivet-mailbox/tests/corpus/receipt.html")).contains("Harbor Blend, whole bean, 340 g  2  $32.00"));
    }

    #[test]
    fn a_newsletter_reads_as_a_column_with_its_buttons() {
        let d = corpus("newsletter");
        assert!(d.blocks.iter().all(|b| !matches!(b.kind, Kind::Table(_))), "a layout table is read as its cells");
        assert_eq!(d.trackers, 1);
        assert!(!d.blocks.iter().any(|b| b.text().contains("Warm layers")), "the hidden preheader stays hidden");
        let buttons: Vec<(String, Option<String>)> = d.blocks.iter().filter(|b| b.spans.iter().any(|s| s.button)).map(|b| (b.text(), b.spans[0].link.clone())).collect();
        assert_eq!(
            buttons,
            [("Shop the guide".to_string(), Some("https://tidewater.example/winter?ref=hero".to_string())), ("See the parka".to_string(), Some("https://tidewater.example/p/ridgeline-parka".to_string())), ("See the boots".to_string(), Some("https://tidewater.example/p/switchback-boot".to_string())),]
        );
        // The two columns come one after the other: picture, heading, words, price, button.
        let (parka, p) = find(&d, "Ridgeline parka in rust");
        let heading = d.blocks.iter().position(|b| b.kind == Kind::Heading(3) && b.text() == "Ridgeline parka").expect("heading");
        let (boots, _) = find(&d, "Switchback boots on");
        assert_eq!(p.kind, Kind::Image(2));
        assert!(parka + 1 == heading && heading < boots, "the picture, then its heading, then the second column");
        assert_eq!(d.images.iter().map(|i| i.width).collect::<Vec<_>>(), [Some(180.0), Some(600.0), Some(252.0), Some(252.0), Some(24.0), Some(24.0), Some(24.0)]);
    }

    #[test]
    fn an_invitation_lists_when_and_where() {
        let d = corpus("invite");
        let Some(Kind::Table(rows)) = d.blocks.iter().map(|b| &b.kind).find(|k| matches!(k, Kind::Table(_))) else { panic!("no table") };
        let labels: Vec<String> = rows.iter().map(|r| r[0].spans.iter().map(|s| s.text.as_str()).collect()).collect();
        assert_eq!(labels, ["When", "Where", "Join", "Guests"]);
        assert_eq!(rows[3][1].spans[0].text, "Ada Moreno – organizer\nKim Park\nRivet\nSam Lee");
        let answers: Vec<String> = d.blocks.iter().filter(|b| b.spans.iter().all(|s| s.button) && !b.spans.is_empty()).map(Block::text).collect();
        assert_eq!(answers, ["Yes", "Maybe", "No"]);
        assert!(!find(&d, "More options").1.spans[0].button, "a plain link stays a link");
    }

    #[test]
    fn a_notification_keeps_code_and_dims_its_footer() {
        let d = corpus("github");
        let (_, pre) = find(&d, "00:41  LW  0.3 m");
        assert_eq!(pre.kind, Kind::Pre);
        assert!(pre.text().contains("\n06:58  HW  3.9 m\n"), "spacing and lines are kept");
        assert!(find(&d, "parse_row applies").1.spans.iter().any(|s| s.mono && s.text == "parse_row"));
        let (footer, _) = find(&d, "Reply to this email directly");
        assert!(d.signature.iter().any(|r| r.contains(&footer)));
        assert_eq!(d.trackers, 1);
        assert!(!d.blocks.iter().any(|b| b.text().contains("Message ID") || b.text().contains("schema.org")));
        assert_eq!(d.quoted, None);
    }

    #[test]
    fn quoted_history_folds_away() {
        // Plain text, quoted four deep, with the sender's signature under the quote.
        let d = corpus("reply-chain");
        let q = d.quoted.clone().expect("history");
        assert!(d.blocks[q.start].text().starts_with("On Mon, Nov 30, 2026 at 9:12 PM Lee Chen"));
        assert_eq!(d.blocks[q.clone()].iter().map(|b| b.quote).max(), Some(4));
        assert!(d.blocks[..q.start].iter().any(|b| b.text().starts_with("Works for me")));
        let (sig, _) = find(&d, "gear officer");
        assert!(q.end <= sig && d.signature.iter().any(|r| r.contains(&sig)), "the signature after the quote stays out");
        // Gmail: the attribution line and its blockquote; the signature above stays shown.
        let d = corpus("reply-html");
        let q = d.quoted.clone().expect("history");
        assert!(d.blocks[q.start].text().starts_with("On Tue, Dec 1, 2026 at 11:20 AM Rivet"));
        assert_eq!(q.end, d.blocks.len());
        let (name, _) = find(&d, "Design lead, Harbor Labs");
        assert!(name < q.start && d.signature.iter().any(|r| r.contains(&name)));
        // Outlook: no quote marks, a From, Sent and Subject header; it's drawn as quoted.
        let d = corpus("outlook-reply");
        let q = d.quoted.clone().expect("history");
        assert!(d.blocks[q.start].text().starts_with("From: Rivet"));
        assert!(d.blocks[q.clone()].iter().all(|b| b.quote == 1));
        assert!(d.signature.iter().any(|r| r.contains(&find(&d, "Marcus Bell\nAccounts").0)));
        // A forward's message is what was sent, so it isn't folded.
        let d = corpus("forward");
        assert_eq!(d.quoted, None);
        assert_eq!(find(&d, "Room 2B is yours").1.quote, 0);
        // Answers between quotes aren't history either.
        let d = from_text("Hi,\n\n> first question\nfirst answer\n> second question\nsecond answer\n");
        assert_eq!(d.quoted, None);
        // A message that is only a quote shows it.
        assert_eq!(from_text("> all of it\n> quoted\n").quoted, None);
    }

    #[test]
    fn lines_paragraphs_and_gaps() {
        let d = corpus("forward");
        let texts: Vec<(String, bool)> = d.blocks.iter().take(5).map(|b| (b.text(), b.is_gap())).collect();
        assert_eq!(texts, [("Kim, this is the venue note Ada mentioned. Can you check the room fits twelve?".into(), false), (String::new(), true), ("Thanks,".into(), false), ("Rivet".into(), false), (String::new(), true)]);
        assert!(d.blocks[2].tight && d.blocks[3].tight, "lines in divs sit close together");
        assert!(!find(&d, "Hello Rivet").1.tight, "paragraphs get room around them");
        assert_eq!(find(&d, "Best,").1.text(), "Best,\nJonah at the front desk");
        // Two line breaks start a paragraph.
        let d = convert("<div>one<br><br>two</div>");
        assert_eq!(d.blocks.iter().map(Block::text).collect::<Vec<_>>(), ["one", "two"]);
    }

    #[test]
    fn pictures_stay_in_place_at_their_size() {
        let d = corpus("pictures");
        let order: Vec<String> = d.blocks.iter().filter(|b| !b.is_gap()).map(|b| if let Kind::Image(i) = b.kind { format!("[{}]", d.images[i].src) } else { b.text() }).collect();
        assert_eq!(
            order,
            [
                "Hi Rivet,",
                "Here are the two pictures from the harbor walk. The first is the old lighthouse from the breakwater:",
                "[cid:lighthouse@example.org]",
                "And this one is the chart of how far we walked, about 6 km in total:",
                "[cid:walk-chart@example.org]",
                "The club posted a bigger one online too:",
                "[https://photos.example.org/harbor-walk/boats.png]",
                "Sam"
            ]
        );
        assert_eq!(d.images.iter().map(|i| (i.remote, i.width)).collect::<Vec<_>>(), [(false, Some(420.0)), (false, Some(320.0)), (true, Some(480.0))]);
        assert_eq!(d.images[2].link.as_deref(), Some("https://photos.example.org/harbor-walk"));
    }

    #[test]
    fn long_addresses_right_to_left_and_colors() {
        let d = corpus("long-urls");
        let links: Vec<String> = d.blocks.iter().flat_map(|b| &b.spans).filter_map(|s| s.link.clone()).collect();
        assert!(links[0].starts_with("https://permits.port-ellis.example/applications/new?type=temporary-event&district=harbor-front"));
        assert!(links.iter().any(|l| l.starts_with("https://maps.example/place/Harbor+Front")), "an address in the words is a link: {links:?}");
        assert!(links.iter().any(|l| l == "https://drive.example/document/d/1Q2w3E4r5T6y7U8i9O0pAaSsDdFfGgHhJjKkLlZzXxCcVvBbNnMm/edit?usp=sharing"));
        let d = corpus("rtl");
        assert_eq!(d.blocks.iter().map(Block::rtl).collect::<Vec<_>>(), [true, true, true, true, false]);
        // The sender's colors are never kept: every word is there, in the reader's own colors.
        let d = corpus("dark-hostile");
        assert_eq!(d.blocks.len(), 6);
        assert!(find(&d, "Light grey on white").1.spans.iter().all(|s| !s.bold && s.link.is_none()));
        assert!(find(&d, "membership card").1.spans[0].bold);
    }

    #[test]
    fn the_original_keeps_the_privacy_rules() {
        let html = include_str!("../../rivet-mailbox/tests/corpus/newsletter.html");
        let page = original(html, &[], false);
        assert!(page.starts_with("<!DOCTYPE html>\n<meta charset=\"utf-8\">\n<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src data:;"));
        assert!(!page.contains("wf/open"), "the tracking pixel is taken out");
        assert!(!page.contains("utm_"), "links lose their utm_ parameters");
        assert!(page.contains("https://tidewater.example/winter?ref=hero"));
        assert!(page.contains("Ridgeline parka") && page.contains("<table"), "the layout is kept");
        assert!(original(html, &[], true).contains("img-src data: https: http:"), "pictures load once Show Images was chosen");
        let page = original(
            "<p onclick=\"go()\">Hi</p><script>steal()</script><iframe src=\"https://x.example\"></iframe><link rel=\"stylesheet\" href=\"https://x.example/a.css\"><meta http-equiv=\"refresh\" content=\"0;url=https://x.example\"><img src=\"cid:logo@x\" alt=\"Logo\"><form action=\"https://x.example\"><input name=\"q\"></form>",
            &[("logo@x".into(), "image/png".into(), vec![1, 2, 3])],
            false,
        );
        for gone in ["onclick", "steal", "iframe", "a.css", "refresh", "<form", "<input"] {
            assert!(!page.contains(gone), "{gone} in {page}");
        }
        assert!(page.contains("<img src=\"data:image/png;base64,AQID\" alt=\"Logo\">"), "{page}");
    }

    #[test]
    fn a_newsletter_reads_as_lines_paragraphs_and_a_footer() {
        let d = corpus("promo");
        assert_eq!(d.trackers, 1);
        assert!(d.blocks.iter().all(|b| !b.text().contains("By then")), "the hidden preview line stays out");
        let cyber = d.blocks.iter().position(|b| b.text() == "Cyber Monday").expect("Cyber Monday");
        assert!(d.blocks[cyber].is_line() && d.blocks[cyber + 1].is_line() && d.blocks[cyber + 1].text() == "The deal ends in");
        assert!(!find(&d, "If you're ready").1.is_line());
        let (deal, b) = find(&d, "Claim My Cyber Monday Deal");
        assert!(b.spans.iter().all(|s| s.button) && !b.is_line());
        let footer = d.footer.expect("footer");
        assert!(matches!(d.blocks[footer].kind, Kind::Image(_)), "the row of icons above it is the footer's");
        assert!(deal < footer && find(&d, "Team Lumen Docs").0 < footer);
        assert!(find(&d, "This email was sent to").0 > footer && find(&d, "Copyright").0 > footer);
        // A personal message that mentions unsubscribing has no footer.
        assert_eq!(convert("<p>Hi Sam,</p><p>Can you unsubscribe me from the club's list? This email was sent too early, sorry.</p>").footer, None);
        assert_eq!(convert("<p>Hi Sam,</p><p>You have opted in to the trip.</p>").footer, None);
    }

    #[test]
    fn a_quote_leaves_out_pictures_and_trackers_links() {
        let d = convert(
            "<p><img src=\"https://cdn.example/hero.png\" alt=\"Hero\" width=\"600\"></p><p>Read <a href=\"https://example.org/post\">the post</a> or <a href=\"https://example.org/post\">here</a>.</p><p><a href=\"https://mail.example/track/click/0a1b2c3d4e5f\">Claim it</a> and <a href=\"https://example.org/very/long/path/0a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4e5f60718293\">see</a>.</p>",
        );
        assert_eq!(plain_with_links(&d), "Read the post <https://example.org/post> or here.\n\nClaim it and see.\n");
        assert!(to_plain("<p><img src=\"cid:a\" alt=\"Hero\"></p>").contains("[Hero]"), "search and previews still have the picture's words");
    }

    #[test]
    fn a_quote_keeps_link_addresses() {
        let d = convert("<p>See <a href=\"https://example.org/list\">the list</a> or <a href=\"https://example.org/x\">https://example.org/x</a>.</p><ul><li>one</li></ul>");
        assert_eq!(plain_with_links(&d), "See the list <https://example.org/list> or https://example.org/x.\n\n• one\n");
    }
}
