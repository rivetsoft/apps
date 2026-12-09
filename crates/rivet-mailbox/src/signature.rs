//! Signatures: one for each address mail is sent from, kept as plain files people can edit.
//!
//! Each address has a folder, `~/.config/rivet-mail/signatures/ADDRESS/`, holding `signature.md`
//! and the pictures it shows. The text is written with `markup`'s marks (bold, italic, links,
//! lists), and a picture is a line of its own, `![alt](logo.png)`, naming a file in the folder.
//! No folder for an alias means it signs as its account does; an empty `signature.md` means no
//! signature. HTML pasted or imported (`from_html`) keeps what the marks can say and drops the
//! rest: scripts, styles, tracking pixels, and pictures from the internet unless they're fetched.
//! A signature is sent as HTML with its pictures attached inline, and as plain text beside it.

use std::path::{Path, PathBuf};

use crate::html::{self, Kind, Span};
use crate::markup;
use crate::mime::Attachment;

/// The most a signature's picture may weigh, in bytes.
pub const MAX_PICTURE: usize = 256 * 1024;
/// The most pictures one signature may show.
pub const MAX_PICTURES: usize = 4;
/// The widest a picture is shown in a message, in pixels.
pub const MAX_WIDTH: u32 = 300;

/// A picture kept with a signature: its file name in the folder and its bytes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Picture {
    pub name: String,
    pub mime: String,
    pub data: Vec<u8>,
}

/// A signature: its text with `markup`'s marks and its picture lines, and the pictures.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Signature {
    pub text: String,
    pub pictures: Vec<Picture>,
}

impl Signature {
    pub fn plain(text: &str) -> Signature {
        Signature { text: text.trim_end().to_string(), pictures: Vec::new() }
    }

    pub fn is_empty(&self) -> bool {
        self.text.trim().is_empty()
    }

    /// The pictures its text names, attached inline with a Content-ID each, for a message.
    pub fn attachments(&self) -> Vec<Attachment> {
        named(&self.text)
            .into_iter()
            .filter_map(|(_, name)| self.pictures.iter().find(|p| p.name == name))
            .map(|p| Attachment { name: p.name.clone(), mime: p.mime.clone(), data: p.data.clone(), inline: true, cid: format!("{}.{}@rivet-mail", p.name.replace(|c: char| !c.is_ascii_alphanumeric() && c != '.', "-"), crate::compose::token(10)) })
            .collect()
    }
}

/// What an address signs with.
#[derive(Clone, Debug, PartialEq)]
pub enum Choice {
    /// An alias with no signature of its own: its account's.
    Account,
    None,
    Own(Signature),
}

/// A line that is a picture: `![alt](name)`, with its alt text and the file name or address.
pub fn picture_line(line: &str) -> Option<(&str, &str)> {
    let l = line.trim();
    let rest = l.strip_prefix("![")?;
    let (alt, src) = rest.split_once("](")?;
    let src = src.strip_suffix(')')?;
    (!alt.contains(']') && !src.is_empty() && !src.contains(char::is_whitespace)).then_some((alt, src))
}

/// Whether a picture's address is on the internet, not a file kept with the signature.
pub fn is_remote(src: &str) -> bool {
    let l = src.to_ascii_lowercase();
    l.starts_with("https://") || l.starts_with("http://") || l.starts_with("//")
}

/// The pictures kept with the signature that its text shows, in order: (alt, file name).
fn named(text: &str) -> Vec<(&str, &str)> {
    text.lines().filter_map(picture_line).filter(|(_, s)| !is_remote(s)).collect()
}

/// The pictures from the internet its text names, not fetched yet: (alt, address).
pub fn remote(text: &str) -> Vec<(String, String)> {
    text.lines().filter_map(picture_line).filter(|(_, s)| is_remote(s)).map(|(a, s)| (a.to_string(), s.to_string())).collect()
}

/// The text with the picture lines that name `src` taken out.
pub fn without(text: &str, src: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    for l in text.lines().filter(|l| picture_line(l).is_none_or(|(_, s)| s != src)) {
        if !(l.trim().is_empty() && out.last().is_some_and(|p| p.trim().is_empty())) {
            out.push(l);
        }
    }
    out.join("\n").trim_end().to_string()
}

/// The signature as plain text: the marks gone, links' addresses after their words, and no pictures.
pub fn plain(text: &str) -> String {
    let kept: Vec<&str> = text.lines().filter(|l| picture_line(l).is_none()).collect();
    let mut out = markup::to_plain(&kept.join("\n"));
    while out.contains("\n\n\n") {
        out = out.replace("\n\n\n", "\n\n");
    }
    out.trim_matches('\n').to_string()
}

/// The signature as HTML: its text through `markup`, its pictures as `<img>` naming the
/// attachment with the same file name (`cid:`). Pictures from the internet, and pictures not
/// attached, are left out.
pub fn to_html(text: &str, pictures: &[Attachment]) -> String {
    let mut out = String::new();
    let mut run: Vec<&str> = Vec::new();
    let flush = |run: &mut Vec<&str>, out: &mut String| {
        if !run.is_empty() {
            out.push_str(&markup::to_html(&run.join("\n")).replace("margin:0 0 1em 0", "margin:0 0 0.6em 0"));
            run.clear();
        }
    };
    for line in text.lines() {
        match picture_line(line) {
            Some((alt, src)) => {
                flush(&mut run, &mut out);
                let Some(a) = pictures.iter().find(|a| a.name == src && !a.cid.is_empty()) else { continue };
                // A wide picture is drawn narrower; others at their own size.
                let width = size(&a.data).filter(|(w, _)| *w > MAX_WIDTH).map(|_| format!(" width=\"{MAX_WIDTH}\"")).unwrap_or_default();
                out.push_str(&format!("<p style=\"margin:0 0 0.6em 0\"><img src=\"cid:{}\" alt=\"{}\"{width}></p>", a.cid, markup::esc(alt)));
            }
            None => run.push(line),
        }
    }
    flush(&mut run, &mut out);
    out
}

/// A picture's width and height in pixels, read from a PNG's, GIF's or JPEG's header.
pub fn size(data: &[u8]) -> Option<(u32, u32)> {
    let be = |b: &[u8]| b.iter().fold(0u32, |n, x| n << 8 | *x as u32);
    if data.starts_with(b"\x89PNG\r\n\x1a\n") && data.len() >= 24 {
        return Some((be(&data[16..20]), be(&data[20..24])));
    }
    if data.starts_with(b"GIF8") && data.len() >= 10 {
        return Some((u16::from_le_bytes([data[6], data[7]]) as u32, u16::from_le_bytes([data[8], data[9]]) as u32));
    }
    if data.starts_with(&[0xFF, 0xD8]) {
        let mut i = 2;
        while i + 9 < data.len() {
            if data[i] != 0xFF {
                i += 1;
                continue;
            }
            let marker = data[i + 1];
            let len = be(&data[i + 2..i + 4]) as usize;
            if (0xC0..=0xCF).contains(&marker) && !matches!(marker, 0xC4 | 0xC8 | 0xCC) {
                return Some((be(&data[i + 7..i + 9]), be(&data[i + 5..i + 7])));
            }
            i += 2 + len;
        }
    }
    None
}

/// A picture's type from its first bytes, for the three kinds a signature keeps.
pub fn picture_type(data: &[u8]) -> Option<&'static str> {
    if data.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if data.starts_with(&[0xFF, 0xD8]) {
        Some("image/jpeg")
    } else if data.starts_with(b"GIF8") {
        Some("image/gif")
    } else {
        None
    }
}

/// A file name for a picture that isn't taken yet in `taken`: `picture.png`, `picture-2.png`…
pub fn free_name(stem: &str, mime: &str, taken: &[String]) -> String {
    let ext = match mime {
        "image/jpeg" => "jpg",
        "image/gif" => "gif",
        _ => "png",
    };
    let stem: String = stem.chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '-' }).collect::<String>().trim_matches('-').to_lowercase();
    let stem = if stem.is_empty() { "picture".to_string() } else { stem };
    (1..).map(|n| if n == 1 { format!("{stem}.{ext}") } else { format!("{stem}-{n}.{ext}") }).find(|n| !taken.iter().any(|t| t.eq_ignore_ascii_case(n))).unwrap_or_default()
}

/// HTML pasted or imported as a signature.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Imported {
    /// The text with the marks, and a line for each picture kept.
    pub text: String,
    /// Pictures that came inside the HTML (`data:` addresses), named as their lines say.
    pub pictures: Vec<Picture>,
    /// Tracking pixels left out.
    pub trackers: usize,
    /// Pictures left out: too big, of a kind a signature doesn't keep, or from nowhere this can
    /// reach (`cid:`).
    pub dropped: usize,
}

/// HTML as a signature: what the marks can say is kept (bold, italic, links, lists, line breaks,
/// a table's rows as lines), and scripts, styles, hidden parts and tracking pixels are not.
/// Pictures inside the HTML are kept as files; pictures from the internet stay as lines naming
/// their address, not sent until they're fetched; a name of a file already kept (`logo.png`)
/// stays as it is.
pub fn from_html(src: &str, taken: &[String]) -> Imported {
    let doc = html::convert(src);
    let mut out = Imported { trackers: doc.trackers, ..Default::default() };
    let mut names: Vec<String> = taken.to_vec();
    let mut lines: Vec<String> = Vec::new();
    let mut prev_tight = true;
    let mut prev_item = false;
    for b in &doc.blocks {
        let item = matches!(b.kind, Kind::Item(..));
        if b.is_gap() || b.kind == Kind::Rule {
            lines.push(String::new());
            continue;
        }
        // Paragraphs get a blank line around them; lines of a run (a div's) follow each other.
        // A list's items follow each other too.
        if !(b.tight && prev_tight || item && prev_item) && lines.last().is_some_and(|l| !l.is_empty()) {
            lines.push(String::new());
        }
        prev_tight = b.tight;
        prev_item = item;
        match &b.kind {
            Kind::Image(n) => {
                let img = &doc.images[*n];
                let alt = img.alt.replace([']', '\n'], " ").trim().to_string();
                let lower = img.src.to_ascii_lowercase();
                if lower.starts_with("data:") {
                    match data_url(&img.src) {
                        Some(data) if data.len() <= MAX_PICTURE && out.pictures.len() < MAX_PICTURES => {
                            let mime = picture_type(&data).unwrap_or("image/png");
                            let name = free_name(if alt.is_empty() { "picture" } else { &alt }, mime, &names);
                            names.push(name.clone());
                            lines.push(format!("![{alt}]({name})"));
                            out.pictures.push(Picture { name, mime: mime.into(), data });
                        }
                        _ => out.dropped += 1,
                    }
                } else if img.remote {
                    let url = if lower.starts_with("//") { format!("https:{}", img.src) } else { img.src.clone() };
                    lines.push(format!("![{alt}]({url})"));
                } else if !lower.contains(':') && taken.contains(&img.src) {
                    lines.push(format!("![{alt}]({})", img.src));
                } else {
                    out.dropped += 1;
                }
            }
            Kind::Table(rows) => {
                for r in rows {
                    let cells: Vec<String> = r.iter().map(|c| marks(&c.spans)).map(|t| t.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|t| !t.is_empty()).collect();
                    if !cells.is_empty() {
                        lines.push(cells.join(" · "));
                    }
                }
            }
            Kind::Item(depth, mark) => {
                let lead = "  ".repeat(depth.saturating_sub(1) as usize);
                let mark = if mark.ends_with('.') { format!("{mark} ") } else { "- ".to_string() };
                lines.push(format!("{lead}{mark}{}", marks(&b.spans).replace('\n', " ")));
            }
            Kind::Heading(_) => lines.push(bold_line(&marks(&b.spans))),
            _ => lines.extend(marks(&b.spans).split('\n').map(|l| l.trim_end().to_string())),
        }
    }
    let mut text = String::new();
    for l in lines {
        if l.trim().is_empty() && (text.is_empty() || text.ends_with("\n\n")) {
            continue;
        }
        text.push_str(l.trim_end());
        text.push('\n');
    }
    out.text = text.trim_end().to_string();
    out
}

/// A heading's words in bold, unless they already are.
fn bold_line(s: &str) -> String {
    if s.trim().is_empty() || s.starts_with("**") { s.to_string() } else { format!("**{}**", s.trim()) }
}

/// Spans as one line's text with the marks: bold, italic and links. Spaces at a span's ends go
/// outside its marks, as the marks need.
fn marks(spans: &[Span]) -> String {
    let mut out = String::new();
    let mut i = 0;
    while i < spans.len() {
        let s = &spans[i];
        // A link's words can be split over several spans; they're one link.
        if let Some(url) = &s.link {
            let mut j = i + 1;
            while j < spans.len() && spans[j].link.as_ref() == Some(url) {
                j += 1;
            }
            let words: String = spans[i..j].iter().map(|s| s.text.as_str()).collect();
            let (lead, w, trail) = split_spaces(&words);
            out.push_str(lead);
            if w == url {
                out.push_str(w);
            } else if !w.is_empty() {
                out.push_str(&format!("[{}]({})", w.replace(['[', ']'], ""), url.replace(' ', "%20").replace(')', "%29")));
            }
            out.push_str(trail);
            i = j;
            continue;
        }
        let (lead, w, trail) = split_spaces(&s.text);
        out.push_str(lead);
        if !w.is_empty() {
            let mut t = w.to_string();
            if s.italic {
                t = format!("*{t}*");
            }
            if s.bold {
                t = format!("**{t}**");
            }
            out.push_str(&t);
        }
        out.push_str(trail);
        i += 1;
    }
    // Neighboring runs of one look read as one: `**a** **b**` stays, `**a****b**` joins.
    out.replace("****", "").replace("\u{a0}", " ")
}

fn split_spaces(s: &str) -> (&str, &str, &str) {
    let t = s.trim_start();
    let lead = &s[..s.len() - t.len()];
    let w = t.trim_end();
    (lead, w, &t[w.len()..])
}

/// The bytes of a `data:` address, when it's base64 or plain.
fn data_url(src: &str) -> Option<Vec<u8>> {
    let rest = src.get(5..)?;
    let (head, body) = rest.split_once(',')?;
    if head.to_ascii_lowercase().ends_with(";base64") { Some(crate::codec::unb64(body.as_bytes())) } else { Some(crate::html::unescape(body).into_bytes()) }
}

/// The HTML the "Edit HTML" view shows for a signature: what would be sent, with each picture
/// naming its file (`logo.png`) instead of an attachment, so it reads back as it was.
pub fn edit_html(text: &str) -> String {
    let mut out = String::new();
    let mut run: Vec<&str> = Vec::new();
    let flush = |run: &mut Vec<&str>, out: &mut String| {
        if !run.is_empty() {
            out.push_str(&markup::to_html(&run.join("\n")).replace(" style=\"margin:0 0 1em 0\"", "").replace("<p>", "<p>\n").replace("</p>", "\n</p>\n").replace("</ul>", "</ul>\n").replace("</ol>", "</ol>\n").replace("<li>", "\n  <li>").replace("</li></", "</li>\n</"));
            run.clear();
        }
    };
    for line in text.lines() {
        match picture_line(line) {
            Some((alt, src)) => {
                flush(&mut run, &mut out);
                out.push_str(&format!("<p><img src=\"{}\" alt=\"{}\"></p>\n", markup::esc(src), markup::esc(alt)));
            }
            None => run.push(line),
        }
    }
    flush(&mut run, &mut out);
    out.trim_end().to_string()
}

/// Where the signatures are kept: `~/.config/rivet-mail/signatures`.
pub fn root() -> PathBuf {
    rivet_xdg::places::config_home().join("rivet-mail/signatures")
}

/// The folder an address's signature is kept in.
pub fn folder(root: &Path, email: &str) -> PathBuf {
    let name: String = email.trim().to_lowercase().chars().map(|c| if c == '/' || c == '\\' || c.is_control() { '_' } else { c }).collect();
    root.join(name.trim_start_matches('.'))
}

/// What an address signs with, as kept in `root`.
pub fn read(root: &Path, email: &str) -> Choice {
    let dir = folder(root, email);
    if !dir.is_dir() {
        return Choice::Account;
    }
    let text = std::fs::read_to_string(dir.join("signature.md")).unwrap_or_default().trim_end().to_string();
    if text.trim().is_empty() {
        return Choice::None;
    }
    let pictures = named(&text)
        .into_iter()
        .filter(|(_, n)| !n.contains(['/', '\\']))
        .filter_map(|(_, n)| {
            let data = std::fs::read(dir.join(n)).ok().filter(|d| d.len() <= MAX_PICTURE)?;
            Some(Picture { name: n.to_string(), mime: picture_type(&data)?.into(), data })
        })
        .collect();
    Choice::Own(Signature { text, pictures })
}

/// Keep what an address signs with in `root`. `Choice::Account` takes its folder away; the
/// pictures its text no longer names are deleted.
pub fn write(root: &Path, email: &str, choice: &Choice) -> Result<(), String> {
    let dir = folder(root, email);
    let err = |e: std::io::Error| format!("Couldn't save the signature: {e}");
    let sig = match choice {
        Choice::Account => {
            return if dir.is_dir() { std::fs::remove_dir_all(&dir).map_err(err) } else { Ok(()) };
        }
        Choice::None => Signature::default(),
        Choice::Own(s) => s.clone(),
    };
    std::fs::create_dir_all(&dir).map_err(err)?;
    let names: Vec<&str> = named(&sig.text).into_iter().map(|(_, n)| n).collect();
    for p in sig.pictures.iter().filter(|p| names.contains(&p.name.as_str()) && !p.name.contains(['/', '\\'])) {
        let path = dir.join(&p.name);
        if std::fs::read(&path).ok().as_deref() != Some(&p.data[..]) {
            std::fs::write(&path, &p.data).map_err(err)?;
        }
    }
    if let Ok(list) = std::fs::read_dir(&dir) {
        for e in list.flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            let picture = [".png", ".jpg", ".jpeg", ".gif"].iter().any(|x| n.to_lowercase().ends_with(x));
            if picture && !names.contains(&n.as_str()) {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    let tmp = dir.join("signature.md.new");
    let text = if sig.text.trim().is_empty() { String::new() } else { format!("{}\n", sig.text.trim_end()) };
    std::fs::write(&tmp, text).and_then(|()| std::fs::rename(&tmp, dir.join("signature.md"))).map_err(err)
}

/// The signature mail from `email` gets, sent with `acct`: the address's own, or its account's
/// when it's an alias without one. Empty for none.
pub fn resolve(root: &Path, acct: &crate::Account, email: &str) -> Signature {
    match read(root, email) {
        Choice::Own(s) => s,
        Choice::None => Signature::default(),
        Choice::Account if !email.eq_ignore_ascii_case(&acct.email) => match read(root, &acct.email) {
            Choice::Own(s) => s,
            _ => Signature::default(),
        },
        Choice::Account => Signature::default(),
    }
}

/// Signatures kept in the accounts file before they had files of their own (`signature=`)
/// moved to their folders. Returns whether an account changed, so the file is saved again.
pub fn migrate(root: &Path, accounts: &mut [crate::Account]) -> Result<bool, String> {
    let mut changed = false;
    for a in accounts.iter_mut().filter(|a| !a.signature.trim().is_empty()) {
        if !folder(root, &a.email).is_dir() {
            write(root, &a.email, &Choice::Own(Signature::plain(&a.signature)))?;
        }
        a.signature.clear();
        changed = true;
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 2×1 PNG.
    const PNG: &[u8] = &[
        0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x7b, 0x40, 0xe8, 0xdd, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xf8, 0xcf, 0xc0, 0xf0,
        0x1f, 0x00, 0x05, 0x00, 0x01, 0xff, 0x56, 0xc7, 0x2f, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
    ];

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rivet-signature-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn html_is_cleaned_into_marks() {
        let html = r#"<div onclick="steal()" style="font-family:Comic Sans;color:#c00"><b>Sam Lee</b><br><i>Designer</i>, <a href="https://example.org/?utm_source=sig&amp;x=1" onmouseover="x()">Example</a></div>
            <script>alert(1)</script><style>p{color:red}</style>
            <img src="https://tracker.example/open.php?id=9" width="1" height="1">
            <img src="https://list-manage.com/track/open?u=1">
            <ul><li>one</li><li>two</li></ul>
            <table><tr><th>Phone</th><td>555 0100</td></tr><tr><td>Fax</td><td>555 0101</td></tr></table>
            <a href="javascript:alert(1)">bad</a>"#;
        let got = from_html(html, &[]);
        assert!(!got.text.contains("alert") && !got.text.contains("steal") && !got.text.contains("onclick") && !got.text.contains("color") && !got.text.contains("javascript"), "{}", got.text);
        assert_eq!(got.trackers, 2);
        assert!(got.text.starts_with("**Sam Lee**\n*Designer*, [Example](https://example.org/?x=1)"), "{}", got.text);
        assert!(got.text.contains("- one\n- two"), "{}", got.text);
        assert!(got.text.contains("Phone · 555 0100\nFax · 555 0101"), "{}", got.text);
        assert_eq!(plain(&got.text).lines().next(), Some("Sam Lee"));
        assert_eq!(plain(&got.text).lines().nth(1), Some("Designer, Example <https://example.org/?x=1>"));
    }

    #[test]
    fn pictures_inside_are_kept_and_remote_ones_wait() {
        let data = format!("data:image/png;base64,{}", crate::codec::b64(PNG));
        let html = format!(r#"<p>Rivet</p><p><img src="{data}" alt="Logo"></p><p><img src="https://example.org/badge.png" alt="Badge"></p><p><img src="cid:abc"></p><p><img src="logo.png"></p>"#);
        let got = from_html(&html, &["logo.png".into()]);
        assert_eq!(got.pictures.len(), 1);
        assert_eq!(got.pictures[0].name, "logo-2.png");
        assert_eq!(got.pictures[0].data, PNG);
        assert_eq!(got.dropped, 1, "the cid: picture can't be reached");
        assert_eq!(got.text, "Rivet\n\n![Logo](logo-2.png)\n\n![Badge](https://example.org/badge.png)\n\n![](logo.png)");
        assert_eq!(remote(&got.text), [("Badge".to_string(), "https://example.org/badge.png".to_string())]);
        // A picture from the internet is never sent; one kept with the signature goes by its cid.
        let sig = Signature { text: got.text.clone(), pictures: got.pictures.clone() };
        let att = sig.attachments();
        assert_eq!(att.len(), 1);
        let h = to_html(&sig.text, &att);
        assert!(h.contains(&format!("<img src=\"cid:{}\" alt=\"Logo\">", att[0].cid)), "{h}");
        assert!(!h.contains("example.org/badge") && !h.contains("logo.png\""), "{h}");
        assert_eq!(plain(&sig.text), "Rivet");
        assert_eq!(without(&sig.text, "https://example.org/badge.png"), "Rivet\n\n![Logo](logo-2.png)\n\n![](logo.png)");
    }

    #[test]
    fn edit_html_reads_back_the_same() {
        let text = "**Rivet** · *Mail*\n[example.org](https://example.org)\n\n- one\n- two\n![Logo](logo.png)";
        let h = edit_html(text);
        assert!(h.contains("<img src=\"logo.png\" alt=\"Logo\">"), "{h}");
        assert_eq!(from_html(&h, &["logo.png".into()]).text, "**Rivet** · *Mail*\n[example.org](https://example.org)\n\n- one\n- two\n\n![Logo](logo.png)");
    }

    #[test]
    fn sizes_of_pictures() {
        assert_eq!(size(PNG), Some((2, 1)));
        assert_eq!(size(b"GIF89a\x03\x00\x04\x00"), Some((3, 4)));
        let jpeg = [0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x04, 0, 0, 0xFF, 0xC0, 0x00, 0x11, 0x08, 0x00, 0x20, 0x00, 0x40, 0, 0, 0];
        assert_eq!(size(&jpeg), Some((64, 32)));
        assert_eq!(free_name("Our Logo!", "image/jpeg", &["our-logo.jpg".into()]), "our-logo-2.jpg");
    }

    #[test]
    fn kept_per_address_with_aliases_and_none() {
        let root = scratch("kept");
        let acct = crate::Account { email: "rivet@example.org".into(), aliases: vec![crate::Addr::new("", "help@example.org"), crate::Addr::new("", "me@example.org")], ..Default::default() };
        assert_eq!(read(&root, "rivet@example.org"), Choice::Account);
        let own = Signature { text: "**Rivet**\n![Logo](logo.png)".into(), pictures: vec![Picture { name: "logo.png".into(), mime: "image/png".into(), data: PNG.to_vec() }, Picture { name: "old.png".into(), mime: "image/png".into(), data: PNG.to_vec() }] };
        write(&root, "Rivet@Example.org", &Choice::Own(own.clone())).unwrap();
        write(&root, "help@example.org", &Choice::None).unwrap();
        let dir = folder(&root, "rivet@example.org");
        assert_eq!(std::fs::read_to_string(dir.join("signature.md")).unwrap(), "**Rivet**\n![Logo](logo.png)\n");
        assert!(dir.join("logo.png").is_file() && !dir.join("old.png").exists(), "only the pictures its text names are kept");
        let back = resolve(&root, &acct, "rivet@example.org");
        assert_eq!(back.text, own.text);
        assert_eq!(back.pictures, own.pictures[..1]);
        assert!(resolve(&root, &acct, "help@example.org").is_empty(), "an alias set to None signs with nothing");
        assert_eq!(resolve(&root, &acct, "me@example.org").text, own.text, "an alias of its own signs as its account");
        write(&root, "help@example.org", &Choice::Account).unwrap();
        assert_eq!(read(&root, "help@example.org"), Choice::Account);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn old_signatures_move_to_their_files() {
        let root = scratch("migrate");
        let mut list = vec![
            crate::Account { email: "rivet@example.org".into(), signature: "Rivet\nexample.org".into(), ..Default::default() },
            crate::Account { email: "kim@example.org".into(), ..Default::default() },
            crate::Account { email: "sam@example.org".into(), signature: "Old one".into(), ..Default::default() },
        ];
        write(&root, "sam@example.org", &Choice::Own(Signature::plain("Newer one"))).unwrap();
        assert!(migrate(&root, &mut list).unwrap());
        assert!(list.iter().all(|a| a.signature.is_empty()));
        assert_eq!(read(&root, "rivet@example.org"), Choice::Own(Signature::plain("Rivet\nexample.org")));
        assert_eq!(read(&root, "kim@example.org"), Choice::Account);
        assert_eq!(read(&root, "sam@example.org"), Choice::Own(Signature::plain("Newer one")), "a file kept already wins");
        assert!(!migrate(&root, &mut list).unwrap(), "done once");
        // The accounts file no longer carries it once it's moved.
        assert!(!crate::account::text(&list).contains("signature="));
        let _ = std::fs::remove_dir_all(&root);
    }
}
