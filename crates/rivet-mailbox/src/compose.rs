//! Writing a message: a draft's people, subject, text and attachments made into MIME, and drafts
//! made for a reply, a reply to everyone, and a forward.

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
    pub body: String,
    pub attachments: Vec<Attachment>,
    pub in_reply_to: String,
    pub references: Vec<String>,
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

    /// Whether it has nothing in it worth keeping.
    pub fn is_empty(&self) -> bool {
        self.to.trim().is_empty() && self.cc.trim().is_empty() && self.subject.trim().is_empty() && self.body.trim().is_empty() && self.attachments.is_empty()
    }
}

/// Random letters, for ids and boundaries.
fn token(n: usize) -> String {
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
    let id = message_id(&d.from.email);
    let mut out = String::new();
    out.push_str(&header("Date", &now.to_rfc2822()));
    out.push_str(&header("From", &d.from.header()));
    out.push_str(&addr_header("To", &d.to));
    out.push_str(&addr_header("Cc", &d.cc));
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
    let text_part = format!("Content-Type: text/plain; charset=utf-8\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\n{}\r\n", codec::qp(&d.body));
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

/// A subject with its `Re:` or `Fwd:`, not doubled.
fn prefixed(prefix: &str, subject: &str) -> String {
    let s = subject.trim();
    let lower = s.to_lowercase();
    let p = prefix.to_lowercase();
    if lower.starts_with(&format!("{p}:")) || (p == "re" && (lower.starts_with("aw:") || lower.starts_with("sv:"))) || (p == "fwd" && lower.starts_with("fw:")) { s.to_string() } else { format!("{prefix}: {s}") }
}

/// The date as a reply's first line says it.
fn when(m: &Message) -> String {
    m.date.map(|d| d.format("%a, %b %-d, %Y at %-I:%M %p").to_string()).unwrap_or_default()
}

fn threaded(d: &mut Draft, m: &Message) {
    d.in_reply_to = m.message_id.clone();
    d.references = m.references.clone();
    if d.references.is_empty() {
        d.references.extend(m.in_reply_to.iter().cloned());
    }
    if !m.message_id.is_empty() {
        d.references.push(m.message_id.clone());
    }
}

/// A reply to `m` from `me`: to its sender (or its Reply-To), or with `all` to everyone on it
/// but `me`, with its text quoted.
pub fn reply(m: &Message, me: &Addr, all: bool) -> Draft {
    let mine = |a: &Addr| a.email.eq_ignore_ascii_case(&me.email);
    let sent_by_me = m.from.iter().any(mine);
    let mut to: Vec<Addr> = if sent_by_me {
        m.to.clone()
    } else if !m.reply_to.is_empty() {
        m.reply_to.clone()
    } else {
        m.from.clone()
    };
    let mut cc: Vec<Addr> = Vec::new();
    if all {
        for a in m.to.iter().chain(&m.cc) {
            if !mine(a) && !to.iter().chain(&cc).any(|b| b.email.eq_ignore_ascii_case(&a.email)) {
                cc.push(a.clone());
            }
        }
    }
    to.retain(|a| !mine(a) || sent_by_me);
    let who = m.from.first().map(|a| a.display()).unwrap_or_default();
    let quoted: String = m.body_text().trim_end().lines().map(|l| if l.starts_with('>') { format!(">{l}\n") } else { format!("> {l}\n") }).collect();
    let mut d = Draft { from: me.clone(), to: to.iter().map(Addr::display).collect::<Vec<_>>().join(", "), cc: cc.iter().map(Addr::display).collect::<Vec<_>>().join(", "), subject: prefixed("Re", &m.subject), body: format!("\n\nOn {}, {who} wrote:\n{quoted}", when(m)), ..Default::default() };
    threaded(&mut d, m);
    d
}

/// `m` forwarded from `me`, its text and attachments included.
pub fn forward(m: &Message, me: &Addr) -> Draft {
    let people = |l: &[Addr]| l.iter().map(Addr::display).collect::<Vec<_>>().join(", ");
    let mut head = format!("\n\n---------- Forwarded message ----------\nFrom: {}\nDate: {}\nSubject: {}\nTo: {}\n", people(&m.from), when(m), m.subject, people(&m.to));
    if !m.cc.is_empty() {
        head.push_str(&format!("Cc: {}\n", people(&m.cc)));
    }
    Draft { from: me.clone(), subject: prefixed("Fwd", &m.subject), body: format!("{head}\n{}", m.body_text().trim_end()), attachments: m.attachments.iter().filter(|a| !a.inline).cloned().collect(), ..Default::default() }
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
            body: "See you at noon.\n-- \nRivet".into(),
            attachments: vec![Attachment { name: "menü.pdf".into(), mime: "application/pdf".into(), data: b"%PDF-1.4 data".to_vec(), ..Default::default() }],
            in_reply_to: "a@x".into(),
            references: vec!["r@x".into(), "a@x".into()],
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
        assert_eq!(m.text.as_deref().map(str::trim_end), Some("See you at noon.\n-- \nRivet"));
        assert_eq!(m.attachments[0].name, "menü.pdf");
        assert_eq!(m.attachments[0].data, b"%PDF-1.4 data");
        assert_eq!(m.date.unwrap(), now);
        assert_eq!(d.recipients(), ["sam@example.org", "jo@example.org", "kim@example.org", "hidden@example.org"]);
    }

    #[test]
    fn replies_and_forwards() {
        let raw = b"From: Sam <sam@example.org>\r\nTo: Rivet <rivet@example.org>, Kim <kim@example.org>\r\nCc: Lee <lee@example.org>\r\nSubject: Re: Lunch\r\nDate: Mon, 30 Nov 2026 09:15:00 +0000\r\nMessage-ID: <m2@example.org>\r\nReferences: <m1@example.org>\r\n\r\nNoon works.\r\n> earlier\r\n";
        let m = crate::mime::parse(raw);
        let r = reply(&m, &me(), false);
        assert_eq!((r.to.as_str(), r.cc.as_str(), r.subject.as_str()), ("Sam <sam@example.org>", "", "Re: Lunch"));
        assert_eq!(r.references, ["m1@example.org", "m2@example.org"]);
        assert_eq!(r.in_reply_to, "m2@example.org");
        assert!(r.body.contains("Sam <sam@example.org> wrote:\n> Noon works.\n>> earlier"));
        let all = reply(&m, &me(), true);
        assert_eq!(all.cc, "Kim <kim@example.org>, Lee <lee@example.org>");
        let f = forward(&m, &me());
        assert_eq!(f.subject, "Fwd: Re: Lunch");
        assert!(f.body.contains("---------- Forwarded message ----------\nFrom: Sam <sam@example.org>"));
        assert!(f.to.is_empty() && f.in_reply_to.is_empty());
    }
}
