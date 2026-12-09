//! Writing a message: a draft's people, subject, text and attachments made into MIME (HTML with a
//! plain-text copy, or plain text alone), drafts made for a reply, a reply to everyone, and a
//! forward, and a draft kept as a file while it's written.

use chrono::{DateTime, FixedOffset};

use crate::codec;
use crate::mime::{Addr, Attachment, Message, parse_addrs};

/// A message being written.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Draft {
    pub from: Addr,
    /// As typed: addresses with commas between.
    pub to: String,
    pub cc: String,
    pub bcc: String,
    pub subject: String,
    /// What's written, with `markup`'s marks unless `plain`.
    pub body: String,
    /// The signature, without its `-- ` line, with `markup`'s marks and its picture lines
    /// (`signature`). It goes after the text.
    pub signature: String,
    /// The pictures the signature shows, attached inline with their Content-IDs.
    pub signature_pictures: Vec<Attachment>,
    /// What's answered or forwarded: "On <date>, <name> wrote:" and the quote, or the forwarded
    /// message's block. It goes last, after the signature.
    pub quote: String,
    /// Sent as plain text alone, the text's marks as they are.
    pub plain: bool,
    pub attachments: Vec<Attachment>,
    pub in_reply_to: String,
    pub references: Vec<String>,
    /// The Message-ID of the message it forwards, so a kept draft comes back under its
    /// conversation. Not sent.
    pub forward_of: String,
}

impl Draft {
    /// Everyone it goes to, for the server: To, Cc and Bcc.
    pub fn recipients(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for a in [&self.to, &self.cc, &self.bcc].into_iter().flat_map(|s| parse_addrs(s)) {
            if !out.iter().any(|o| o.eq_ignore_ascii_case(&a.email)) {
                out.push(a.email);
            }
        }
        out
    }

    /// The whole text as plain text: what's written, the signature after its `-- ` line, then
    /// the quote. With `marks`, what's written keeps its marks (for a kept draft).
    pub fn text(&self, marks: bool) -> String {
        let body = if marks || self.plain { self.body.trim_end().to_string() } else { crate::markup::to_plain(self.body.trim_end()) };
        let mut t = body;
        let sig = if marks { self.signature.trim_end().to_string() } else { crate::signature::plain(&self.signature) };
        if !sig.trim().is_empty() {
            t.push_str("\n\n-- \n");
            t.push_str(&sig);
        }
        if !self.quote.trim().is_empty() {
            t.push_str("\n\n");
            t.push_str(self.quote.trim_end());
        }
        t
    }

    /// The whole text as HTML: what's written, the signature and the quote.
    pub fn html(&self) -> String {
        let mut h = String::from("<!DOCTYPE html>\r\n<html><head><meta charset=\"utf-8\"></head><body>\r\n<div style=\"font-family:sans-serif;font-size:14px\">");
        h.push_str(&crate::markup::to_html(self.body.trim_end()));
        if !self.signature.trim().is_empty() {
            h.push_str(&format!("<div class=\"rivet-signature\">-- <br>\r\n{}</div>", crate::signature::to_html(self.signature.trim_end(), &self.signature_pictures)));
        }
        if !self.quote.trim().is_empty() {
            h.push_str(&format!("<br>\r\n<div class=\"rivet-quote\">{}</div>", crate::markup::quoted_html(self.quote.trim_end())));
        }
        h.push_str("</div>\r\n</body></html>");
        h.replace("<br>\n", "<br>").replace("<br>", "<br>\r\n")
    }

    /// Sign it with `sig`, in place of the signature it has: its text and its pictures.
    pub fn sign(&mut self, sig: &crate::signature::Signature) {
        self.signature = sig.text.trim_end().to_string();
        self.signature_pictures = sig.attachments();
    }

    /// From another address: its signature takes the place of `old`'s, unless the signature
    /// was turned off for this message. What's written isn't touched.
    pub fn swap_signature(&mut self, old: &crate::signature::Signature, new: &crate::signature::Signature) {
        if self.signature.trim_end() == old.text.trim_end() {
            self.sign(new);
        }
    }

    /// The signature's pictures its text shows, for the message.
    fn shown_pictures(&self) -> Vec<&Attachment> {
        let names: Vec<&str> = self.signature.lines().filter_map(crate::signature::picture_line).map(|(_, n)| n).collect();
        self.signature_pictures.iter().filter(|p| !p.cid.is_empty() && names.contains(&p.name.as_str())).collect()
    }

    /// Whether it has nothing in it worth keeping.
    pub fn is_empty(&self) -> bool {
        self.to.trim().is_empty() && self.cc.trim().is_empty() && self.subject.trim().is_empty() && self.body.trim().is_empty() && self.attachments.is_empty()
    }
}

/// Random letters, for ids and boundaries.
pub(crate) fn token(n: usize) -> String {
    let mut buf = vec![0u8; n];
    if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
        let _ = std::io::Read::read_exact(&mut f, &mut buf);
    }
    buf.iter().map(|b| b"abcdefghijklmnopqrstuvwxyz0123456789"[(*b as usize) % 36] as char).collect()
}

/// A new Message-ID at the sender's domain.
pub fn message_id(from: &str) -> String {
    let domain = from.rsplit_once('@').map(|(_, d)| d).filter(|d| !d.is_empty()).unwrap_or("rivet-mail.local");
    format!("{}.{}@{domain}", chrono::Utc::now().timestamp_millis(), token(12))
}

/// A header line, folded to stay under the line length.
fn header(name: &str, value: &str) -> String {
    format!("{name}: {value}\r\n")
}

fn addr_header(name: &str, typed: &str) -> String {
    let list = parse_addrs(typed);
    if list.is_empty() {
        return String::new();
    }
    header(name, &list.iter().map(Addr::header).collect::<Vec<_>>().join(",\r\n "))
}

/// A file name for a header: plain when it can be, else RFC 2231's encoded form.
fn file_param(name: &str) -> String {
    if name.is_ascii() && !name.contains(['"', '\\']) {
        return format!("filename=\"{name}\"");
    }
    let enc: String = name.bytes().map(|b| if b.is_ascii_alphanumeric() || b".-_".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect();
    format!("filename*=UTF-8''{enc}")
}

/// The draft as a message ready to send, with its Message-ID. `now` is its Date.
pub fn build(d: &Draft, now: DateTime<FixedOffset>) -> (Vec<u8>, String) {
    write(d, now, false)
}

/// The draft as a file to keep while it's written: the message as it would be sent, with its
/// Bcc and what it forwards. `read_draft` reads it back.
pub fn draft_file(d: &Draft, now: DateTime<FixedOffset>) -> Vec<u8> {
    write(d, now, true).0
}

/// A draft kept with `draft_file`, or one another program left in the server's Drafts folder
/// (its HTML made into text when it has no plain text).
pub fn read_draft(raw: &[u8]) -> Draft {
    let m = crate::mime::parse(raw);
    let people = |name: &str| parse_addrs(m.header(name).unwrap_or("")).iter().map(Addr::display).collect::<Vec<_>>().join(", ");
    // A draft kept here says where its text, signature and quote are.
    let parts = m.header(PARTS).map(|v| v.split(';').filter_map(|kv| kv.trim().split_once('=')).map(|(k, v)| (k.trim().to_string(), v.trim().to_string())).collect::<Vec<_>>());
    // The signature's pictures come back with it, not as attachments.
    let pictured = |a: &Attachment| m.header(PARTS).is_some() && !a.cid.is_empty() && m.text.as_deref().unwrap_or("").lines().any(|l| crate::signature::picture_line(l).is_some_and(|(_, n)| n == a.name));
    let (mut body, mut signature, mut quote, mut plain) = (m.quote_text().replace("\r\n", "\n"), String::new(), String::new(), false);
    if let (Some(parts), Some(text)) = (&parts, &m.text) {
        let text = text.replace("\r\n", "\n");
        let len = |k: &str| parts.iter().find(|p| p.0 == k).and_then(|p| p.1.parse::<usize>().ok()).unwrap_or(0);
        let (b, sg) = (len("text"), len("signature"));
        let rest = text.get(b..).unwrap_or("");
        let (sig_part, rest) = if sg > 0 { rest.strip_prefix("\n\n-- \n").and_then(|r| Some((r.get(..sg)?, r.get(sg..)?))).unwrap_or(("", rest)) } else { ("", rest) };
        if let Some(t) = text.get(..b) {
            body = t.to_string();
            signature = sig_part.to_string();
            quote = rest.strip_prefix("\n\n").unwrap_or(rest).trim_end_matches('\n').to_string();
            plain = parts.iter().any(|p| p.0 == "format" && p.1 == "plain");
        }
    } else {
        body = body.strip_suffix('\n').map(str::to_string).unwrap_or(body);
    }
    Draft {
        from: m.from.first().cloned().unwrap_or_default(),
        to: people("To"),
        cc: people("Cc"),
        bcc: people("Bcc"),
        subject: m.subject.clone(),
        body,
        signature_pictures: m.attachments.iter().filter(|a| a.inline && pictured(a)).cloned().collect(),
        signature,
        quote,
        plain,
        attachments: m.attachments.iter().filter(|a| !(a.inline && pictured(a))).cloned().collect(),
        in_reply_to: m.in_reply_to.first().cloned().unwrap_or_default(),
        references: m.references.clone(),
        forward_of: m.header(FORWARD_OF).map(|v| v.trim().trim_matches(['<', '>']).to_string()).unwrap_or_default(),
    }
}

/// The header a kept draft names the message it forwards in.
const FORWARD_OF: &str = "X-Rivet-Forward-Of";
/// The header a kept draft says where its parts are in: the text's length and the signature's,
/// in bytes, and whether it's plain text.
const PARTS: &str = "X-Rivet-Parts";

fn write(d: &Draft, now: DateTime<FixedOffset>, keep: bool) -> (Vec<u8>, String) {
    let id = message_id(&d.from.email);
    let mut out = String::new();
    out.push_str(&header("Date", &now.to_rfc2822()));
    out.push_str(&header("From", &d.from.header()));
    out.push_str(&addr_header("To", &d.to));
    out.push_str(&addr_header("Cc", &d.cc));
    if keep {
        out.push_str(&addr_header("Bcc", &d.bcc));
        if !d.forward_of.is_empty() {
            out.push_str(&header(FORWARD_OF, &format!("<{}>", d.forward_of)));
        }
        let sig = if d.signature.trim().is_empty() { 0 } else { d.signature.trim_end().len() };
        out.push_str(&header(PARTS, &format!("text={}; signature={sig}; format={}", d.body.trim_end().len(), if d.plain { "plain" } else { "rich" })));
    }
    out.push_str(&header("Subject", &codec::encode_words(d.subject.trim())));
    out.push_str(&header("Message-ID", &format!("<{id}>")));
    if !d.in_reply_to.is_empty() {
        out.push_str(&header("In-Reply-To", &format!("<{}>", d.in_reply_to)));
    }
    if !d.references.is_empty() {
        out.push_str(&header("References", &d.references.iter().map(|r| format!("<{r}>")).collect::<Vec<_>>().join("\r\n ")));
    }
    out.push_str("MIME-Version: 1.0\r\n");
    out.push_str(&header("User-Agent", &format!("Rivet Mail {}", env!("CARGO_PKG_VERSION"))));
    let plain_part = format!("Content-Type: text/plain; charset=utf-8\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\n{}\r\n", codec::qp(&d.text(keep)));
    // Formatted text goes as HTML with the plain text beside it, for mail programs that read only that.
    let text_part = if d.plain {
        plain_part
    } else {
        let alt = format!("=_rivet_alt_{}", token(20));
        let html = format!("Content-Type: text/html; charset=utf-8\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\n{}\r\n", codec::qp(&d.html()));
        let alternative = format!("Content-Type: multipart/alternative; boundary=\"{alt}\"\r\n\r\n--{alt}\r\n{plain_part}--{alt}\r\n{html}--{alt}--\r\n");
        // The signature's pictures go beside the HTML that shows them, each by its Content-ID.
        let pictures = d.shown_pictures();
        if pictures.is_empty() {
            alternative
        } else {
            let rel = format!("=_rivet_rel_{}", token(20));
            let mut r = format!("Content-Type: multipart/related; type=\"multipart/alternative\"; boundary=\"{rel}\"\r\n\r\n--{rel}\r\n{alternative}");
            for p in pictures {
                let mime = if p.mime.is_empty() { "application/octet-stream" } else { p.mime.as_str() };
                r.push_str(&format!("--{rel}\r\nContent-Type: {mime}\r\nContent-ID: <{}>\r\nContent-Disposition: inline; {}\r\nContent-Transfer-Encoding: base64\r\n\r\n", p.cid, file_param(&p.name)));
                r.push_str(&codec::b64_lines(&p.data));
            }
            r.push_str(&format!("--{rel}--\r\n"));
            r
        }
    };
    if d.attachments.is_empty() {
        out.push_str(&text_part);
        return (out.into_bytes(), id);
    }
    let boundary = format!("=_rivet_{}", token(20));
    out.push_str(&format!("Content-Type: multipart/mixed; boundary=\"{boundary}\"\r\n\r\nThis is a message in MIME format.\r\n"));
    out.push_str(&format!("--{boundary}\r\n{text_part}"));
    for a in &d.attachments {
        let mime = if a.mime.is_empty() { "application/octet-stream" } else { a.mime.as_str() };
        out.push_str(&format!("--{boundary}\r\nContent-Type: {mime}\r\nContent-Disposition: attachment; {}\r\nContent-Transfer-Encoding: base64\r\n\r\n", file_param(&a.name)));
        out.push_str(&codec::b64_lines(&a.data));
    }
    out.push_str(&format!("--{boundary}--\r\n"));
    (out.into_bytes(), id)
}

/// A subject with its `Re:` or `Fwd:` once: the same prefix already there (in any case, or
/// as another language's `AW:` or `SV:`, or numbered as `Re[2]:`) isn't added again, and a
/// stack of them becomes one. Other prefixes stay, so a forwarded reply reads `Fwd: Re: …`.
pub fn prefixed(prefix: &str, subject: &str) -> String {
    let same: &[&str] = if prefix.eq_ignore_ascii_case("re") { &["re", "aw", "sv", "antw"] } else { &["fwd", "fw", "wg", "tr"] };
    let mut s = subject.trim();
    loop {
        let word: String = s.chars().take_while(|c| c.is_alphabetic()).collect();
        if !same.iter().any(|p| p.eq_ignore_ascii_case(&word)) {
            break;
        }
        let mut rest = s[word.len()..].trim_start();
        if let Some(r) = rest.strip_prefix('[').and_then(|r| r.split_once(']')).filter(|(n, _)| n.chars().all(|c| c.is_ascii_digit())) {
            rest = r.1.trim_start();
        }
        match rest.strip_prefix(':') {
            Some(r) => s = r.trim_start(),
            None => break,
        }
    }
    format!("{prefix}: {s}")
}

/// The date as a reply's first line says it, in this computer's time zone.
fn when(m: &Message) -> String {
    m.date.map(|d| d.with_timezone(&chrono::Local).format("%a, %b %-d, %Y at %-I:%M %p").to_string()).unwrap_or_default()
}

fn threaded(d: &mut Draft, m: &Message) {
    d.in_reply_to = m.message_id.clone();
    d.references = m.references.clone();
    if d.references.is_empty() {
        d.references.extend(m.in_reply_to.iter().cloned());
    }
    if !m.message_id.is_empty() && !d.references.contains(&m.message_id) {
        d.references.push(m.message_id.clone());
    }
}

/// How long a quoted line runs, its `>` marks included, before it wraps.
const QUOTE_WIDTH: usize = 72;

/// `text` quoted: `> ` before each line (`>` before one quoted already), long lines wrapped
/// at word breaks with their marks repeated, and runs of empty lines (marks alone) made one.
fn quote(text: &str) -> String {
    let mut out = String::new();
    let mut blank = false;
    for l in text.trim().lines().map(str::trim_end) {
        let words = l.trim_start_matches(['>', ' ']);
        if words.is_empty() {
            if !blank && !out.is_empty() {
                out.push_str(">\n");
            }
            blank = true;
            continue;
        }
        blank = false;
        let depth = l.len() - l.trim_start_matches(['>', ' ']).len();
        let marks: String = l[..depth].chars().filter(|&c| c == '>').collect();
        let prefix = if marks.is_empty() { "> ".to_string() } else { format!(">{marks} ") };
        let room = QUOTE_WIDTH.saturating_sub(prefix.chars().count()).max(20);
        let mut line = String::new();
        for w in words.split(' ').filter(|w| !w.is_empty()) {
            if !line.is_empty() && line.chars().count() + 1 + w.chars().count() > room {
                out.push_str(&prefix);
                out.push_str(&line);
                out.push('\n');
                line.clear();
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(w);
        }
        out.push_str(&prefix);
        out.push_str(&line);
        out.push('\n');
    }
    out
}

fn list(l: &[Addr]) -> String {
    l.iter().map(Addr::display).collect::<Vec<_>>().join(", ")
}

/// A reply to `m` from `me`: to its Reply-To, else its sender; to the people it went to when
/// `me` sent it. With `all`, everyone else on it goes in Cc. `own` are all of the person's
/// addresses (`me`'s is always one): they're left out, and so is anyone named twice. The text
/// starts empty above the quote, which reads "On <date>, <name> wrote:".
pub fn reply(m: &Message, me: &Addr, own: &[String], all: bool) -> Draft {
    let mine = |a: &Addr| a.email.eq_ignore_ascii_case(&me.email) || own.iter().any(|o| o.eq_ignore_ascii_case(&a.email));
    let sent_by_me = m.from.iter().any(mine);
    let first: &[Addr] = if sent_by_me {
        &m.to
    } else if !m.reply_to.is_empty() {
        &m.reply_to
    } else {
        &m.from
    };
    let mut to: Vec<Addr> = Vec::new();
    let mut cc: Vec<Addr> = Vec::new();
    let named = |l: &[Addr], a: &Addr| l.iter().any(|b| b.email.eq_ignore_ascii_case(&a.email));
    for a in first {
        // A message to myself is answered to myself.
        if (!mine(a) || (sent_by_me && m.to.iter().all(mine))) && !named(&to, a) && !a.email.is_empty() {
            to.push(a.clone());
        }
    }
    if all {
        for a in m.to.iter().chain(&m.cc) {
            if !mine(a) && !named(&to, a) && !named(&cc, a) && !a.email.is_empty() {
                cc.push(a.clone());
            }
        }
    }
    let who = m.from.first().map(|a| a.shown().to_string()).unwrap_or_default();
    let text = m.quote_text();
    let quote = if text.trim().is_empty() { String::new() } else { format!("On {}, {who} wrote:\n{}", when(m), quote(&text).trim_end()) };
    let mut d = Draft { from: me.clone(), to: list(&to), cc: list(&cc), subject: prefixed("Re", &m.subject), quote, ..Default::default() };
    threaded(&mut d, m);
    d
}

/// Which of the person's addresses `m` was sent to, so a reply goes from it: the first in its To,
/// then its Cc, then the address it was delivered to.
pub fn addressed_as<'a>(m: &Message, mine: &'a [Addr]) -> Option<&'a Addr> {
    let delivered = m.header("Delivered-To").or_else(|| m.header("X-Original-To")).map(parse_addrs).unwrap_or_default();
    m.to.iter().chain(&m.cc).chain(&delivered).find_map(|a| mine.iter().find(|o| o.email.eq_ignore_ascii_case(&a.email)))
}

/// Whether `s` reads as one email address: a name, an `@`, and a domain with a dot in it.
pub fn is_address(s: &str) -> bool {
    let s = s.trim();
    let Some((user, domain)) = s.rsplit_once('@') else { return false };
    !user.is_empty() && !user.contains(char::is_whitespace) && !domain.contains(['@', ' ', ',', ';', '<', '>']) && domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.')
}

/// What's typed in a To field, split into the people finished (followed by a comma, a semicolon
/// or a line break, or all of it when `all`) and the text still being typed. A comma inside a
/// quoted name doesn't finish it.
pub fn take_addresses(typed: &str, all: bool) -> (Vec<Addr>, String) {
    let (mut quoted, mut angle, mut cut) = (false, false, 0);
    for (i, c) in typed.char_indices() {
        match c {
            '"' => quoted = !quoted,
            '<' if !quoted => angle = true,
            '>' if !quoted => angle = false,
            ',' | ';' | '\n' if !quoted && !angle => cut = i + 1,
            _ => {}
        }
    }
    let (done, rest) = if all { (typed, "") } else { typed.split_at(cut) };
    (parse_addrs(done).into_iter().filter(|a| !a.email.is_empty()).collect(), rest.trim_start().to_string())
}

/// Whether the text says something is attached: "attached", "attachment", "I've attached",
/// "enclosed". Quoted lines and the signature aren't looked at, so only what was just written counts.
pub fn mentions_attachment(text: &str) -> bool {
    text.lines().filter(|l| !l.trim_start().starts_with('>')).any(|l| {
        let low = l.to_lowercase();
        low.split(|c: char| !c.is_alphanumeric()).any(|w| matches!(w, "attached" | "attaching" | "attachment" | "attachments" | "enclosed" | "attach"))
    })
}

/// `m` forwarded from `me`: a block saying who it was from and to, when, and its subject, then
/// its text, with its attachments and the pictures in its text attached.
pub fn forward(m: &Message, me: &Addr) -> Draft {
    let mut head = format!("---------- Forwarded message ----------\nFrom: {}\nDate: {}\nSubject: {}\nTo: {}\n", list(&m.from), when(m), m.subject, list(&m.to));
    if !m.cc.is_empty() {
        head.push_str(&format!("Cc: {}\n", list(&m.cc)));
    }
    // The text goes as plain text, so pictures shown in it go as attachments.
    let attachments = m.attachments.iter().map(|a| Attachment { inline: false, cid: String::new(), name: if a.name.is_empty() { format!("picture.{}", a.mime.rsplit('/').next().unwrap_or("bin")) } else { a.name.clone() }, ..a.clone() }).collect();
    Draft { from: me.clone(), subject: prefixed("Fwd", &m.subject), quote: format!("{head}\n{}", m.quote_text().trim_end()), attachments, forward_of: m.message_id.clone(), ..Default::default() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn me() -> Addr {
        Addr::new("Rivet", "rivet@example.org")
    }

    #[test]
    fn a_built_message_reads_back() {
        let d = Draft {
            from: me(),
            to: "Sam <sam@example.org>, \"Doe, Jo\" <jo@example.org>".into(),
            cc: "kim@example.org".into(),
            bcc: "hidden@example.org".into(),
            subject: "Café plans".into(),
            body: "See you at **noon**.".into(),
            signature: "Rivet".into(),
            signature_pictures: Vec::new(),
            quote: "On Monday, Sam wrote:\n> Noon?".into(),
            plain: false,
            attachments: vec![Attachment { name: "menü.pdf".into(), mime: "application/pdf".into(), data: b"%PDF-1.4 data".to_vec(), ..Default::default() }],
            in_reply_to: "a@x".into(),
            references: vec!["r@x".into(), "a@x".into()],
            forward_of: String::new(),
        };
        let now = DateTime::parse_from_rfc3339("2026-11-30T09:15:00-05:00").unwrap();
        let (bytes, id) = build(&d, now);
        let text = String::from_utf8(bytes.clone()).unwrap();
        assert!(!text.contains("hidden@example.org"), "Bcc must not be in the message");
        let m = crate::mime::parse(&bytes);
        assert_eq!(m.subject, "Café plans");
        assert_eq!(m.message_id, id);
        assert_eq!(m.to.len(), 2);
        assert_eq!(m.to[1].name, "Doe, Jo");
        assert_eq!(m.cc[0].email, "kim@example.org");
        assert_eq!(m.in_reply_to, ["a@x"]);
        assert_eq!(m.references, ["r@x", "a@x"]);
        assert_eq!(m.text.as_deref().map(|t| t.replace("\r\n", "\n")).as_deref().map(str::trim_end), Some("See you at noon.\n\n-- \nRivet\n\nOn Monday, Sam wrote:\n> Noon?"));
        let html = m.html.as_deref().expect("an HTML part");
        assert!(html.contains("See you at <b>noon</b>."), "{html}");
        assert!(html.contains("<blockquote type=\"cite\""), "{html}");
        assert!(html.contains("-- <br>"), "{html}");
        // multipart/mixed holding multipart/alternative (plain, then HTML), then the attachment.
        let mixed = text.find("multipart/mixed").unwrap();
        let alt = text.find("multipart/alternative").unwrap();
        let (plain, html_at, pdf) = (text.find("text/plain").unwrap(), text.find("text/html").unwrap(), text.find("application/pdf").unwrap());
        assert!(mixed < alt && alt < plain && plain < html_at && html_at < pdf);
        assert!(!text.contains("X-Rivet-Parts"), "a sent message says nothing about how it was kept");
        assert_eq!(m.attachments[0].name, "menü.pdf");
        assert_eq!(m.attachments[0].data, b"%PDF-1.4 data");
        assert_eq!(m.date.unwrap(), now);
        assert_eq!(d.recipients(), ["sam@example.org", "jo@example.org", "kim@example.org", "hidden@example.org"]);
    }

    #[test]
    fn a_kept_draft_reads_back() {
        let d = Draft {
            from: me(),
            to: "Sam <sam@example.org>".into(),
            cc: String::new(),
            bcc: "Hidden <hidden@example.org>".into(),
            subject: "Fwd: Café plans".into(),
            body: "Top **line**\n\n- one\n- two".into(),
            signature: "Rivet\nexample.org".into(),
            signature_pictures: Vec::new(),
            quote: "---------- Forwarded message ----------\nFrom: Kim\n\nThe plan.\n-- \nKim".into(),
            plain: false,
            attachments: vec![Attachment { name: "a.txt".into(), mime: "text/plain".into(), data: b"hi".to_vec(), ..Default::default() }],
            in_reply_to: "a@x".into(),
            references: vec!["a@x".into()],
            forward_of: "f@x".into(),
        };
        let back = read_draft(&draft_file(&d, DateTime::parse_from_rfc3339("2026-11-30T09:15:00-05:00").unwrap()));
        assert_eq!(back, d);
        let plain = Draft { plain: true, signature: String::new(), quote: String::new(), ..d.clone() };
        assert_eq!(read_draft(&draft_file(&plain, DateTime::parse_from_rfc3339("2026-11-30T09:15:00-05:00").unwrap())), plain);
    }

    /// A 2×1 PNG.
    const PNG: &[u8] = &[
        0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x7b, 0x40, 0xe8, 0xdd, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xf8, 0xcf, 0xc0, 0xf0,
        0x1f, 0x00, 0x05, 0x00, 0x01, 0xff, 0x56, 0xc7, 0x2f, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
    ];

    fn logo_signature() -> crate::signature::Signature {
        crate::signature::Signature { text: "**Rivet** · [example.org](https://example.org)\n![Logo](logo.png)".into(), pictures: vec![crate::signature::Picture { name: "logo.png".into(), mime: "image/png".into(), data: PNG.to_vec() }] }
    }

    #[test]
    fn a_signature_picture_goes_inline_by_its_cid() {
        let mut d = Draft { from: me(), to: "sam@example.org".into(), subject: "Hi".into(), body: "Hello".into(), attachments: vec![Attachment { name: "a.txt".into(), mime: "text/plain".into(), data: b"hi".to_vec(), ..Default::default() }], ..Default::default() };
        d.sign(&logo_signature());
        let (raw, _) = build(&d, DateTime::parse_from_rfc3339("2026-11-30T09:15:00-05:00").unwrap());
        let text = String::from_utf8_lossy(&raw).to_string();
        // mixed holding related (alternative, then the picture), then the attachment.
        let (mixed, rel, alt, png, txt) = (text.find("multipart/mixed").unwrap(), text.find("multipart/related").unwrap(), text.find("multipart/alternative").unwrap(), text.find("Content-Type: image/png").unwrap(), text.find("Content-Type: text/plain\r\nContent-Disposition: attachment").unwrap());
        assert!(mixed < rel && rel < alt && alt < png && png < txt, "{text}");
        let cid = &d.signature_pictures[0].cid;
        assert!(text.contains(&format!("Content-ID: <{cid}>\r\nContent-Disposition: inline; filename=\"logo.png\"")), "{text}");
        let m = crate::mime::parse(&raw);
        let html = m.html.as_deref().unwrap();
        assert!(html.contains(&format!("src=\"cid:{cid}\"")) && html.contains("<b>Rivet</b>"), "{html}");
        let plain = m.text.as_deref().unwrap().replace("\r\n", "\n");
        assert!(plain.trim_end().ends_with("-- \nRivet · example.org <https://example.org>"), "{plain}");
        let pic = m.attachments.iter().find(|a| a.inline).unwrap();
        assert_eq!((pic.cid.as_str(), &pic.data[..]), (cid.as_str(), PNG));
        assert_eq!(m.attachments.iter().filter(|a| !a.inline).count(), 1);
        // Kept as a draft, the picture comes back with the signature, not as an attachment.
        let back = read_draft(&draft_file(&d, DateTime::parse_from_rfc3339("2026-11-30T09:15:00-05:00").unwrap()));
        assert_eq!(back.signature, d.signature);
        assert_eq!(back.signature_pictures.len(), 1);
        assert_eq!(back.attachments.len(), 1);
        // Plain text sends no picture.
        let p = Draft { plain: true, ..d.clone() };
        assert!(!String::from_utf8_lossy(&build(&p, DateTime::parse_from_rfc3339("2026-11-30T09:15:00-05:00").unwrap()).0).contains("image/png"));
    }

    #[test]
    fn changing_from_swaps_the_signature_and_keeps_the_text() {
        let work = crate::signature::Signature::plain("Rivet\nWork Example");
        let mut d = Draft { body: "Written **already**".into(), quote: "On Monday, Sam wrote:\n> Hi".into(), ..Default::default() };
        d.sign(&logo_signature());
        d.swap_signature(&logo_signature(), &work);
        assert_eq!((d.body.as_str(), d.signature.as_str(), d.signature_pictures.len()), ("Written **already**", "Rivet\nWork Example", 0));
        assert_eq!(d.quote, "On Monday, Sam wrote:\n> Hi");
        // To an address with none, and back.
        d.swap_signature(&work, &crate::signature::Signature::default());
        assert!(d.signature.is_empty());
        d.swap_signature(&crate::signature::Signature::default(), &logo_signature());
        assert_eq!((d.signature.as_str(), d.signature_pictures.len()), (logo_signature().text.as_str(), 1));
        // Turned off for this message, it stays off.
        d.sign(&crate::signature::Signature::default());
        d.swap_signature(&logo_signature(), &work);
        assert!(d.signature.is_empty());
    }

    #[test]
    fn a_draft_from_another_program_reads_as_a_reply() {
        let raw = b"From: Rivet <rivet@example.org>\r\nTo: Sam Lee <sam@example.org>\r\nSubject: Re: Lunch\r\nMessage-ID: <d1@mail.example>\r\nIn-Reply-To: <lunch@example.org>\r\nReferences: <plan@example.org> <lunch@example.org>\r\nX-Mozilla-Draft-Info: internal/draft; vcard=0\r\nMIME-Version: 1.0\r\nContent-Type: text/html; charset=utf-8\r\n\r\n<p>Noon <b>works</b>.</p>\r\n";
        let d = read_draft(raw);
        assert_eq!(d.to, "Sam Lee <sam@example.org>");
        assert_eq!(d.subject, "Re: Lunch");
        assert_eq!(d.in_reply_to, "lunch@example.org");
        assert_eq!(d.references, ["plan@example.org", "lunch@example.org"]);
        assert_eq!(d.body.trim(), "Noon works.");
    }

    #[test]
    fn subjects_get_one_prefix() {
        assert_eq!(prefixed("Re", "Lunch"), "Re: Lunch");
        assert_eq!(prefixed("Re", "Re: Re: Lunch"), "Re: Lunch");
        assert_eq!(prefixed("Re", "RE: AW: Re[2]: Lunch"), "Re: Lunch");
        assert_eq!(prefixed("Re", "Fwd: Lunch"), "Re: Fwd: Lunch");
        assert_eq!(prefixed("Re", "Rebooking"), "Re: Rebooking");
        assert_eq!(prefixed("Fwd", "Fwd: FW: Lunch"), "Fwd: Lunch");
        assert_eq!(prefixed("Fwd", "Re: Lunch"), "Fwd: Re: Lunch");
        assert_eq!(prefixed("Re", "  "), "Re: ");
    }

    fn lunch() -> Message {
        let raw = b"From: Sam <sam@example.org>\r\nTo: Rivet <rivet@example.org>, Kim <kim@example.org>, kim@example.org\r\nCc: Lee <lee@example.org>, Rivet at work <rivet@work.example>\r\nSubject: Re: Lunch\r\nDate: Mon, 30 Nov 2026 12:00:00 +0000\r\nMessage-ID: <m2@example.org>\r\nReferences: <m1@example.org>\r\n\r\nNoon works.\r\n> earlier\r\n";
        crate::mime::parse(raw)
    }

    #[test]
    fn replies_and_forwards() {
        let m = lunch();
        let own = ["rivet@work.example".to_string()];
        let r = reply(&m, &me(), &own, false);
        assert_eq!((r.to.as_str(), r.cc.as_str(), r.subject.as_str()), ("Sam <sam@example.org>", "", "Re: Lunch"));
        assert_eq!(r.references, ["m1@example.org", "m2@example.org"]);
        assert_eq!(r.in_reply_to, "m2@example.org");
        assert!(r.body.is_empty());
        assert!(r.quote.starts_with("On Mon, Nov 30, 2026 at ") || r.quote.starts_with("On Tue, Dec 1, 2026 at ") || r.quote.starts_with("On Sun, Nov 29, 2026 at "), "{}", r.quote);
        assert!(r.quote.ends_with(" Sam wrote:\n> Noon works.\n>> earlier"), "{}", r.quote);
        // Everyone else once, without any of my addresses.
        let all = reply(&m, &me(), &own, true);
        assert_eq!(all.to, "Sam <sam@example.org>");
        assert_eq!(all.cc, "Kim <kim@example.org>, Lee <lee@example.org>");
        let f = forward(&m, &me());
        assert_eq!(f.subject, "Fwd: Re: Lunch");
        assert!(f.quote.starts_with("---------- Forwarded message ----------\nFrom: Sam <sam@example.org>"));
        assert!(f.to.is_empty() && f.in_reply_to.is_empty());
        assert_eq!(f.forward_of, "m2@example.org");
    }

    #[test]
    fn reply_to_is_honored_and_my_own_messages_answered_to_their_people() {
        let raw = b"From: Sam <sam@example.org>\r\nReply-To: Lunch club <club@lists.example>\r\nTo: club@lists.example, Rivet <rivet@example.org>\r\nSubject: Lunch\r\nMessage-ID: <c1@x>\r\n\r\nWho's in?\r\n";
        let m = crate::mime::parse(raw);
        let r = reply(&m, &me(), &[], false);
        assert_eq!(r.to, "Lunch club <club@lists.example>");
        let all = reply(&m, &me(), &[], true);
        assert_eq!((all.to.as_str(), all.cc.as_str()), ("Lunch club <club@lists.example>", ""));
        let mine = crate::mime::parse(b"From: Rivet <rivet@example.org>\r\nTo: Sam <sam@example.org>\r\nCc: Kim <kim@example.org>\r\nSubject: Re: Lunch\r\nMessage-ID: <s1@x>\r\n\r\nNoon?\r\n");
        let r = reply(&mine, &me(), &[], true);
        assert_eq!((r.to.as_str(), r.cc.as_str()), ("Sam <sam@example.org>", "Kim <kim@example.org>"));
        let note = crate::mime::parse(b"From: Rivet <rivet@example.org>\r\nTo: rivet@example.org\r\nSubject: Note\r\n\r\nMilk\r\n");
        assert_eq!(reply(&note, &me(), &[], false).to, "rivet@example.org");
    }

    #[test]
    fn html_mail_is_quoted_as_text_and_forwards_carry_its_pictures() {
        let raw = b"From: Kim <kim@example.org>\r\nTo: rivet@example.org\r\nSubject: Plans\r\nMessage-ID: <h1@x>\r\nContent-Type: multipart/related; boundary=\"b\"\r\n\r\n--b\r\nContent-Type: text/html\r\n\r\n<p>See <a href=\"https://example.org/plan\">the plan</a>.</p><p><img src=\"cid:pic@x\" alt=\"Plan\"></p>\r\n--b\r\nContent-Type: image/png\r\nContent-ID: <pic@x>\r\nContent-Transfer-Encoding: base64\r\n\r\niVBORw0K\r\n--b--\r\n";
        let m = crate::mime::parse(raw);
        let r = reply(&m, &me(), &[], false);
        assert!(r.quote.ends_with("> See the plan <https://example.org/plan>."), "{}", r.quote);
        let f = forward(&m, &me());
        assert_eq!(f.attachments.len(), 1);
        assert!(!f.attachments[0].inline && f.attachments[0].name.ends_with(".png"));
        let (bytes, _) = build(&f, DateTime::parse_from_rfc3339("2026-11-30T09:15:00-05:00").unwrap());
        assert_eq!(crate::mime::parse(&bytes).attachments.len(), 1);
    }

    #[test]
    fn a_newsletter_is_quoted_as_it_reads() {
        // A mailer's newsletter: the HTML, and beside it the rough plain copy the mailer wrote.
        let html = include_str!("../tests/corpus/promo.html");
        let text = include_str!("../tests/corpus/promo.txt");
        let raw = format!(
            "From: Lumen Docs <hello@lumen.example>\r\nTo: rivet@example.org\r\nSubject: Don't open this after 48 hours\r\nMessage-ID: <promo@lumen.example>\r\nContent-Type: multipart/alternative; boundary=\"alt\"\r\n\r\n--alt\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n{text}\r\n--alt\r\nContent-Type: text/html; charset=utf-8\r\n\r\n{html}\r\n--alt--\r\n"
        );
        let body = reply(&crate::mime::parse(raw.as_bytes()), &me(), &[], false).quote;
        let quoted = &body[body.find("wrote:\n").expect("attribution") + 7..];
        assert_eq!(
            quoted,
            "> Hi there,\n>\n> This is it. Our Cyber Monday deal ends in 48 hours.\n>\n> Up to 40% off Lumen Docs Pro. After Saturday 6pm, the price goes back\n> up and this deal is gone for the year.\n>\n> Every day without a help center means another day of answering the\n> same questions by hand. Fix it now, at the lowest price of the year.\n>\n> It's now or never.\n>\n> Cyber Monday\n> The deal ends in\n>\n> ➩ Claim My Cyber Monday Deal\n>\n> If you're ready to reduce your support load and keep your users more\n> informed, we're ready to help.\n>\n> Best regards,\n> Team Lumen Docs"
        );
        for gone in ["http", "[", "countdown", "Facebook", "unsubscribe", "Copyright", "By then"] {
            assert!(!quoted.contains(gone), "{gone} in the quote:\n{quoted}");
        }
        assert!(quoted.lines().all(|l| l.chars().count() <= 72));
    }

    #[test]
    fn quotes_wrap_and_keep_one_blank_line() {
        let long = "https://example.org/a/very/long/address/that/cannot/be/broken/anywhere/at/all/even/here";
        assert_eq!(
            quote(&format!("one\n\n>\n> \n\ntwo {long} three\n> a quoted line that runs on for long enough that it has to wrap somewhere else entirely")),
            format!("> one\n>\n> two\n> {long}\n> three\n>> a quoted line that runs on for long enough that it has to wrap\n>> somewhere else entirely\n")
        );
    }

    #[test]
    fn a_reply_threads_and_reads_back_through_the_parser() {
        let m = lunch();
        let mut r = reply(&m, &me(), &[], true);
        r.body = "Noon is *perfect*. Agenda: https://example.org/a".into();
        r.signature = "Rivet".into();
        let (bytes, id) = build(&r, DateTime::parse_from_rfc3339("2026-11-30T13:00:00+00:00").unwrap());
        let back = crate::mime::parse(&bytes);
        assert_eq!(back.message_id, id);
        assert_eq!(back.subject, "Re: Lunch");
        assert_eq!(back.in_reply_to, ["m2@example.org"]);
        assert_eq!(back.references, ["m1@example.org", "m2@example.org"]);
        let text = back.text.clone().unwrap().replace("\r\n", "\n");
        assert!(text.starts_with("Noon is perfect. Agenda: https://example.org/a\n\n-- \nRivet\n\nOn "), "{text}");
        assert!(text.contains("Sam wrote:\n> Noon works.\n>> earlier"), "{text}");
        let html = back.html.clone().unwrap();
        assert!(html.contains("Noon is <i>perfect</i>. Agenda: <a href=\"https://example.org/a\">https://example.org/a</a>"), "{html}");
        // The reading view finds the quote in what was sent, so it folds it away.
        assert!(back.quote_text().contains("Noon works."));
        // A reply to that reply gets one Re: and carries the whole thread.
        let again = reply(&back, &Addr::new("Sam", "sam@example.org"), &[], false);
        assert_eq!(again.subject, "Re: Lunch");
        assert_eq!(again.references, ["m1@example.org", "m2@example.org", id.as_str()]);
        // Plain text alone: one part, the marks as written.
        let p = Draft { plain: true, ..r.clone() };
        let raw = String::from_utf8(build(&p, DateTime::parse_from_rfc3339("2026-11-30T13:00:00+00:00").unwrap()).0).unwrap();
        assert!(!raw.contains("multipart") && !raw.contains("text/html"));
        assert!(crate::mime::parse(raw.as_bytes()).text.unwrap().starts_with("Noon is *perfect*."));
    }

    #[test]
    fn typed_people_are_split_into_finished_ones() {
        let (done, rest) = take_addresses("Sam Lee <sam@example.org>, \"Doe, Jo\" <jo@example.org>; kim@exa", false);
        assert_eq!(done, [Addr::new("Sam Lee", "sam@example.org"), Addr::new("Doe, Jo", "jo@example.org")]);
        assert_eq!(rest, "kim@exa");
        let (done, rest) = take_addresses("\"Doe, Jo", false);
        assert!(done.is_empty() && rest == "\"Doe, Jo");
        let (done, rest) = take_addresses("kim@example.org", true);
        assert_eq!((done.len(), rest.as_str()), (1, ""));
        assert!(is_address("kim@example.org") && is_address(" a.b+c@mail.example.co.uk "));
        for bad in ["kim", "kim@", "@example.org", "kim@example", "kim lee@example.org", "kim@example.org."] {
            assert!(!is_address(bad), "{bad}");
        }
    }

    #[test]
    fn saying_attached_is_noticed() {
        assert!(mentions_attachment("Here's the report, attached."));
        assert!(mentions_attachment("See the Attachment"));
        assert!(mentions_attachment("I've enclosed the menu"));
        assert!(mentions_attachment("I'm attaching the photos"));
        assert!(!mentions_attachment("Lunch at noon?"));
        assert!(!mentions_attachment("Sure.\n> see the attached file"));
    }

    #[test]
    fn a_reply_goes_from_the_address_it_came_to() {
        let mine = [Addr::new("Rivet", "rivet@example.org"), Addr::new("Rivet", "hello@example.org")];
        let m = crate::mime::parse(b"From: Sam <sam@example.org>\r\nTo: Team <team@lists.example>\r\nCc: HELLO@example.org\r\nSubject: Hi\r\n\r\nHi\r\n");
        assert_eq!(addressed_as(&m, &mine).map(|a| a.email.as_str()), Some("hello@example.org"));
        let m = crate::mime::parse(b"From: Sam <sam@example.org>\r\nTo: Team <team@lists.example>\r\nSubject: Hi\r\n\r\nHi\r\n");
        assert_eq!(addressed_as(&m, &mine), None);
    }
}
