//! Reading a message (RFC 5322 and MIME, RFC 2045–2049): its headers with their encoded words
//! decoded, its people, its date, its threads (Message-ID, In-Reply-To, References), its text and
//! HTML in any character set, and its attachments.

use chrono::{DateTime, FixedOffset};

use crate::codec;

/// A person in a header: a name (maybe empty) and an address.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Addr {
    pub name: String,
    pub email: String,
}

impl Addr {
    pub fn new(name: &str, email: &str) -> Addr {
        Addr { name: name.trim().to_string(), email: email.trim().to_string() }
    }

    /// What to call them: the name, else the address.
    pub fn shown(&self) -> &str {
        if self.name.is_empty() { &self.email } else { &self.name }
    }

    /// As a header writes it, with a name that needs it quoted or encoded.
    pub fn header(&self) -> String {
        if self.name.is_empty() {
            return self.email.clone();
        }
        let name = if self.name.is_ascii() { if self.name.chars().all(|c| c.is_alphanumeric() || c == ' ' || c == '-' || c == '\'') { self.name.clone() } else { format!("\"{}\"", self.name.replace('\\', "\\\\").replace('"', "\\\"")) } } else { codec::encode_words(&self.name) };
        format!("{name} <{}>", self.email)
    }

    /// As a person types or reads it: `Name <address>`.
    pub fn display(&self) -> String {
        if self.name.is_empty() { self.email.clone() } else { format!("{} <{}>", self.name, self.email) }
    }
}

/// The people in an address header (`To:`, `From:`…) or as typed in a To field: names quoted or
/// not, addresses in angle brackets or bare, groups, comments, commas or semicolons between.
pub fn parse_addrs(s: &str) -> Vec<Addr> {
    let s = codec::decode_words(s);
    let mut out = Vec::new();
    let mut items = Vec::new();
    let (mut cur, mut quoted, mut angle, mut depth) = (String::new(), false, false, 0);
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if quoted => {
                if let Some(n) = chars.next() {
                    cur.push(n);
                }
            }
            '"' if depth == 0 => {
                quoted = !quoted;
                cur.push(c);
            }
            '(' if !quoted && !angle => depth += 1,
            ')' if !quoted && !angle && depth > 0 => depth -= 1,
            _ if depth > 0 => {}
            '<' if !quoted => {
                angle = true;
                cur.push(c);
            }
            '>' if !quoted => {
                angle = false;
                cur.push(c);
            }
            ',' | ';' if !quoted && !angle => items.push(std::mem::take(&mut cur)),
            // A group's name ends at the colon: `Team: a@b, c@d;`.
            ':' if !quoted && !angle => cur.clear(),
            _ => cur.push(c),
        }
    }
    items.push(cur);
    for item in items {
        let item = item.trim();
        if item.is_empty() {
            continue;
        }
        if let (Some(a), Some(b)) = (item.rfind('<'), item.rfind('>'))
            && a < b
        {
            let email = item[a + 1..b].trim();
            let name = item[..a].trim().trim_matches('"').trim();
            if email.contains('@') {
                out.push(Addr::new(name, email));
            }
        } else if item.contains('@') {
            out.push(Addr::new("", item.trim_matches('"')));
        }
    }
    out
}

/// A part of a message that isn't its text: a file, a picture, a message forwarded whole.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Attachment {
    pub name: String,
    /// Its type, lower case (`image/png`).
    pub mime: String,
    pub data: Vec<u8>,
    /// Meant to be shown in the text (a picture the HTML refers to by `cid:`).
    pub inline: bool,
    /// Its Content-ID, without the angle brackets.
    pub cid: String,
}

/// A message read.
#[derive(Clone, Debug, Default)]
pub struct Message {
    /// Every header, its name as written and its value unfolded (encoded words left in).
    pub headers: Vec<(String, String)>,
    pub subject: String,
    pub from: Vec<Addr>,
    pub to: Vec<Addr>,
    pub cc: Vec<Addr>,
    pub reply_to: Vec<Addr>,
    pub date: Option<DateTime<FixedOffset>>,
    /// The ids, without their angle brackets.
    pub message_id: String,
    pub in_reply_to: Vec<String>,
    pub references: Vec<String>,
    pub text: Option<String>,
    pub html: Option<String>,
    pub attachments: Vec<Attachment>,
}

impl Message {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }

    /// Its text to read and search: the plain text, else its HTML made into text.
    pub fn body_text(&self) -> String {
        match (&self.text, &self.html) {
            (Some(t), _) if !t.trim().is_empty() => t.clone(),
            (_, Some(h)) => crate::html::to_plain(h),
            (Some(t), None) => t.clone(),
            (None, None) => String::new(),
        }
    }

    /// Its text as a reply quotes it: what the window shows, so its HTML made into text when it
    /// has some (the plain version beside it is often a mailer's rough copy, full of picture and
    /// tracking addresses), else its plain text.
    pub fn quote_text(&self) -> String {
        match (&self.text, &self.html) {
            (_, Some(h)) if !h.trim().is_empty() => crate::html::plain_with_links(&crate::html::convert(h)),
            (Some(t), _) => t.clone(),
            (None, _) => String::new(),
        }
    }

    /// The first words of its text, on one line.
    pub fn preview(&self, max: usize) -> String {
        let text = self.body_text();
        let mut out = String::new();
        for line in text.lines().map(str::trim) {
            // Quoted text and a reply's attribution say nothing new.
            if line.is_empty() || line.starts_with('>') || (line.starts_with("On ") && line.ends_with("wrote:")) {
                continue;
            }
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(line);
            if out.chars().count() >= max {
                break;
            }
        }
        out.chars().take(max).collect()
    }
}

/// Header bytes read as text: UTF-8 (RFC 6532), else Windows-1252.
fn text_of(b: &[u8]) -> String {
    match std::str::from_utf8(b) {
        Ok(s) => s.to_string(),
        Err(_) => codec::decode(b, "windows-1252"),
    }
}

/// The headers of a message or a part, unfolded, and where its body starts.
pub fn parse_headers(raw: &[u8]) -> (Vec<(String, String)>, usize) {
    let mut headers: Vec<(String, String)> = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        let end = raw[i..].iter().position(|&b| b == b'\n').map(|p| i + p + 1).unwrap_or(raw.len());
        let line = &raw[i..end];
        let trimmed = line.strip_suffix(b"\n").unwrap_or(line);
        let trimmed = trimmed.strip_suffix(b"\r").unwrap_or(trimmed);
        if trimmed.is_empty() {
            return (headers, end);
        }
        if (trimmed[0] == b' ' || trimmed[0] == b'\t') && !headers.is_empty() {
            if let Some((_, v)) = headers.last_mut() {
                v.push(' ');
                v.push_str(text_of(trimmed).trim());
            }
        } else if let Some(colon) = trimmed.iter().position(|&b| b == b':') {
            headers.push((text_of(&trimmed[..colon]).trim().to_string(), text_of(&trimmed[colon + 1..]).trim().to_string()));
        } else if headers.is_empty() && i == 0 {
            // Not a header at all: a body with none.
            return (headers, 0);
        }
        i = end;
    }
    (headers, raw.len())
}

fn find<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
    headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
}

/// A `type/subtype; a=b; c="d"` value: the first part lower case, and the parameters with
/// RFC 2231's continued and encoded ones put together and decoded.
pub fn parse_params(value: &str) -> (String, Vec<(String, String)>) {
    let mut pieces = Vec::new();
    let (mut cur, mut quoted, mut esc) = (String::new(), false, false);
    for c in value.chars() {
        cur.push(c);
        if esc {
            esc = false;
            continue;
        }
        match c {
            '\\' if quoted => esc = true,
            '"' => quoted = !quoted,
            ';' if !quoted => {
                cur.pop();
                pieces.push(std::mem::take(&mut cur));
            }
            _ => {}
        }
    }
    pieces.push(cur);
    let first = pieces.first().map(|s| s.trim().to_lowercase()).unwrap_or_default();
    // name -> [(section, encoded, value)]
    type Sections = Vec<(u32, bool, String)>;
    let mut parts: Vec<(String, Sections)> = Vec::new();
    for p in pieces.iter().skip(1) {
        let Some((k, v)) = p.split_once('=') else { continue };
        let k = k.trim().to_lowercase();
        let v = v.trim();
        let v = match v.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
            Some(inner) => {
                let mut out = String::new();
                let mut it = inner.chars();
                while let Some(c) = it.next() {
                    out.push(if c == '\\' { it.next().unwrap_or(c) } else { c });
                }
                out
            }
            None => v.to_string(),
        };
        let (base, section, encoded) = match k.strip_suffix('*') {
            Some(b) => match b.rsplit_once('*') {
                Some((name, n)) if n.chars().all(|c| c.is_ascii_digit()) => (name.to_string(), n.parse().unwrap_or(0), true),
                _ => (b.to_string(), 0, true),
            },
            None => match k.rsplit_once('*') {
                Some((name, n)) if n.chars().all(|c| c.is_ascii_digit()) && !n.is_empty() => (name.to_string(), n.parse().unwrap_or(0), false),
                _ => (k.clone(), 0, false),
            },
        };
        match parts.iter_mut().find(|(n, _)| *n == base) {
            Some((_, list)) => list.push((section, encoded, v)),
            None => parts.push((base, vec![(section, encoded, v)])),
        }
    }
    let params = parts
        .into_iter()
        .map(|(name, mut list)| {
            list.sort_by_key(|(n, _, _)| *n);
            let value = if list.iter().any(|(_, e, _)| *e) {
                // The first encoded section starts `charset'language'`.
                let charset = list.first().filter(|(_, e, v)| *e && v.matches('\'').count() >= 2).and_then(|(_, _, v)| v.split('\'').next()).filter(|c| !c.is_empty()).unwrap_or("utf-8").to_string();
                codec::decode(&percent_bytes(&list), &charset)
            } else {
                codec::decode_words(&list.iter().map(|(_, _, v)| v.as_str()).collect::<String>())
            };
            (name, value)
        })
        .collect();
    (first, params)
}

/// The bytes of RFC 2231 sections, percent escapes undone byte by byte (a charset other than
/// UTF-8 can't go through text first).
fn percent_bytes(list: &[(u32, bool, String)]) -> Vec<u8> {
    let mut out = Vec::new();
    for (i, (_, encoded, v)) in list.iter().enumerate() {
        let mut v = v.as_str();
        if i == 0
            && *encoded
            && let Some((_, rest)) = v.split_once('\'')
            && let Some((_, rest)) = rest.split_once('\'')
        {
            v = rest;
        }
        let b = v.as_bytes();
        let mut j = 0;
        while j < b.len() {
            if *encoded
                && b[j] == b'%'
                && let (Some(h), Some(l)) = (b.get(j + 1).and_then(|c| (*c as char).to_digit(16)), b.get(j + 2).and_then(|c| (*c as char).to_digit(16)))
            {
                out.push((h * 16 + l) as u8);
                j += 3;
                continue;
            }
            out.push(b[j]);
            j += 1;
        }
    }
    out
}

fn param<'a>(params: &'a [(String, String)], name: &str) -> Option<&'a str> {
    params.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
}

/// The ids in a header (`<a@b> <c@d>`), without their brackets.
pub fn ids(value: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = value;
    while let Some(a) = rest.find('<') {
        let Some(b) = rest[a..].find('>') else { break };
        let id = rest[a + 1..a + b].trim();
        if !id.is_empty() {
            out.push(id.to_string());
        }
        rest = &rest[a + b + 1..];
    }
    if out.is_empty() && !value.trim().is_empty() && !value.contains(' ') {
        out.push(value.trim().to_string());
    }
    out
}

/// A Date header read, forgiving what mail programs get wrong (no weekday, a zone's name, a
/// comment after the zone, a single-digit day or time).
pub fn parse_date(s: &str) -> Option<DateTime<FixedOffset>> {
    let mut clean = String::new();
    let mut depth = 0;
    for c in s.chars() {
        match c {
            '(' => depth += 1,
            ')' if depth > 0 => depth -= 1,
            _ if depth > 0 => {}
            _ => clean.push(c),
        }
    }
    let clean = clean.split_whitespace().collect::<Vec<_>>().join(" ");
    if let Ok(d) = DateTime::parse_from_rfc2822(&clean) {
        return Some(d);
    }
    // Without the weekday, which may be wrong or in another language.
    let no_day = clean.split_once(", ").map(|(_, r)| r).unwrap_or(&clean);
    for fmt in ["%d %b %Y %H:%M:%S %z", "%d %b %Y %H:%M %z", "%d %b %y %H:%M:%S %z"] {
        if let Ok(d) = DateTime::parse_from_str(no_day, fmt) {
            return Some(d);
        }
    }
    let utc = no_day.trim_end_matches(" UTC").trim_end_matches(" GMT").trim_end_matches(" UT").trim_end_matches(" Z");
    chrono::NaiveDateTime::parse_from_str(utc, "%d %b %Y %H:%M:%S").ok().map(|n| n.and_utc().fixed_offset())
}

/// A body undone from its transfer encoding.
fn transfer_decode(body: &[u8], cte: &str) -> Vec<u8> {
    match cte.trim().to_ascii_lowercase().as_str() {
        "base64" => codec::unb64(body),
        "quoted-printable" => codec::unqp(body, false),
        _ => body.to_vec(),
    }
}

/// The parts of a multipart body, between its boundary lines.
fn split_multipart<'a>(body: &'a [u8], boundary: &str) -> Vec<&'a [u8]> {
    let delim = format!("--{boundary}");
    let mut parts = Vec::new();
    let mut start: Option<usize> = None;
    let mut i = 0;
    while i < body.len() {
        let end = body[i..].iter().position(|&b| b == b'\n').map(|p| i + p + 1).unwrap_or(body.len());
        let line = &body[i..end];
        let t = line.strip_suffix(b"\n").unwrap_or(line);
        let t = t.strip_suffix(b"\r").unwrap_or(t);
        let t = t.trim_ascii_end();
        if t.starts_with(delim.as_bytes()) {
            let rest = &t[delim.len()..];
            if rest.is_empty() || rest == b"--" {
                if let Some(s) = start {
                    // The line break before the boundary belongs to it.
                    let mut e = i;
                    if e > s && body[e - 1] == b'\n' {
                        e -= 1;
                    }
                    if e > s && body[e - 1] == b'\r' {
                        e -= 1;
                    }
                    parts.push(&body[s..e.max(s)]);
                }
                if rest == b"--" {
                    return parts;
                }
                start = Some(end);
            }
        }
        i = end;
    }
    if let Some(s) = start
        && s < body.len()
    {
        parts.push(&body[s..]);
    }
    parts
}

/// Read a whole message.
pub fn parse(raw: &[u8]) -> Message {
    let (headers, off) = parse_headers(raw);
    let get = |n: &str| find(&headers, n).unwrap_or("");
    let mut m = Message {
        subject: codec::decode_words(get("Subject")).split_whitespace().collect::<Vec<_>>().join(" "),
        from: parse_addrs(get("From")),
        to: parse_addrs(get("To")),
        cc: parse_addrs(get("Cc")),
        reply_to: parse_addrs(get("Reply-To")),
        date: parse_date(get("Date")),
        message_id: ids(get("Message-ID")).into_iter().next().unwrap_or_default(),
        in_reply_to: ids(get("In-Reply-To")),
        references: ids(get("References")),
        ..Default::default()
    };
    walk(&headers, &raw[off.min(raw.len())..], &mut m, 0, "text/plain");
    m.headers = headers;
    m
}

/// One part: its text taken as the message's when it's the first of its kind, the rest kept as
/// attachments; a multipart's parts in turn.
fn walk(headers: &[(String, String)], body: &[u8], m: &mut Message, depth: usize, default_type: &str) {
    let (ctype, params) = match find(headers, "Content-Type") {
        Some(v) if v.contains('/') => parse_params(v),
        _ => (default_type.to_string(), Vec::new()),
    };
    let (disp, dparams) = find(headers, "Content-Disposition").map(parse_params).unwrap_or_default();
    let cte = find(headers, "Content-Transfer-Encoding").unwrap_or("7bit");
    if ctype.starts_with("multipart/") && depth < 20 {
        let Some(boundary) = param(&params, "boundary") else { return };
        let child_default = if ctype == "multipart/digest" { "message/rfc822" } else { "text/plain" };
        let parts = split_multipart(body, boundary);
        // Of the choices in an alternative, the last plain one and the last HTML one are the best.
        if ctype == "multipart/alternative" {
            let (mut text, mut html) = (m.text.is_some(), m.html.is_some());
            for p in parts.iter().rev() {
                let (h, off) = parse_headers(p);
                let (ct, _) = find(&h, "Content-Type").map(parse_params).unwrap_or(("text/plain".into(), Vec::new()));
                if (ct == "text/plain" && text) || (ct == "text/html" && html) {
                    continue;
                }
                text |= ct == "text/plain";
                html |= ct == "text/html";
                walk(&h, &p[off.min(p.len())..], m, depth + 1, child_default);
            }
            return;
        }
        for p in parts {
            let (h, off) = parse_headers(p);
            walk(&h, &p[off.min(p.len())..], m, depth + 1, child_default);
        }
        return;
    }
    let data = transfer_decode(body, cte);
    let name = param(&dparams, "filename").or_else(|| param(&params, "name")).map(|n| n.rsplit(['/', '\\']).next().unwrap_or(n).to_string());
    let attached = disp == "attachment" || name.is_some();
    let charset = param(&params, "charset").unwrap_or("utf-8");
    if !attached && ctype == "text/plain" && m.text.is_none() {
        m.text = Some(codec::decode(&data, charset).replace("\r\n", "\n"));
        return;
    }
    if !attached && ctype == "text/html" && m.html.is_none() {
        m.html = Some(codec::decode(&data, charset));
        return;
    }
    if !attached && ctype.starts_with("text/") && ctype != "text/calendar" && m.text.is_some() && disp != "attachment" {
        // More text after the first (a list's footer in its own part): added to it.
        if let Some(t) = m.text.as_mut() {
            t.push_str("\n\n");
            t.push_str(&codec::decode(&data, charset).replace("\r\n", "\n"));
        }
        return;
    }
    let cid = find(headers, "Content-ID").map(|v| v.trim().trim_start_matches('<').trim_end_matches('>').to_string()).unwrap_or_default();
    let name = name.unwrap_or_else(|| {
        if ctype == "message/rfc822" {
            let (h, _) = parse_headers(&data);
            let s = codec::decode_words(find(&h, "Subject").unwrap_or("Message"));
            format!("{}.eml", s.trim().replace('/', "-"))
        } else if ctype == "text/calendar" {
            "invite.ics".into()
        } else {
            let ext = ctype.split('/').nth(1).unwrap_or("bin");
            format!("attachment.{ext}")
        }
    });
    m.attachments.push(Attachment { name, mime: ctype.clone(), data, inline: disp == "inline" || (disp.is_empty() && !cid.is_empty()), cid });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_in_every_form() {
        let a = parse_addrs("\"Doe, Jane\" <jane@example.org>, bob@example.org; Sam Smith <sam@example.org> (work), Team: x@example.org, y@example.org;");
        let emails: Vec<&str> = a.iter().map(|a| a.email.as_str()).collect();
        assert_eq!(emails, ["jane@example.org", "bob@example.org", "sam@example.org", "x@example.org", "y@example.org"]);
        assert_eq!(a[0].name, "Doe, Jane");
        assert_eq!(a[2].name, "Sam Smith");
        assert_eq!(parse_addrs("=?utf-8?Q?Andr=C3=A9?= <andre@example.org>")[0].name, "André");
        assert_eq!(Addr::new("Doe, Jane", "j@e.org").header(), "\"Doe, Jane\" <j@e.org>");
        assert_eq!(Addr::new("Rivet", "r@e.org").header(), "Rivet <r@e.org>");
        assert!(Addr::new("André", "a@e.org").header().starts_with("=?UTF-8?B?"));
    }

    #[test]
    fn dates_as_mail_programs_write_them() {
        let d = parse_date("Mon, 30 Nov 2026 09:15:00 -0500 (EST)").unwrap();
        assert_eq!(d.to_rfc3339(), "2026-11-30T09:15:00-05:00");
        assert!(parse_date("30 Nov 2026 14:15:00 +0000").is_some());
        assert!(parse_date("Thu, 3 Dec 2026 7:05:00 GMT").is_some());
        assert!(parse_date("Sun, 30 Nov 2026 14:15:00 UTC").is_some());
        assert!(parse_date("whenever").is_none());
    }

    #[test]
    fn parameters_quoted_continued_and_encoded() {
        let (t, p) = parse_params("text/plain; charset=\"ISO-8859-1\"; format=flowed");
        assert_eq!(t, "text/plain");
        assert_eq!(param(&p, "charset"), Some("ISO-8859-1"));
        let (_, p) = parse_params("attachment; filename*=UTF-8''na%C3%AFve%20file.txt");
        assert_eq!(param(&p, "filename"), Some("naïve file.txt"));
        let (_, p) = parse_params("attachment; filename*0=\"long name \"; filename*1=\"part two.pdf\"");
        assert_eq!(param(&p, "filename"), Some("long name part two.pdf"));
        let (_, p) = parse_params("attachment; filename*0*=iso-8859-1''caf%E9; filename*1=\".txt\"");
        assert_eq!(param(&p, "filename"), Some("café.txt"));
        let (_, p) = parse_params("image/png; name=\"=?utf-8?B?w6kucG5n?=\"");
        assert_eq!(param(&p, "name"), Some("é.png"));
    }

    const SAMPLE: &str = "From: Rivet <rivet@example.org>\r\nTo: Sam <sam@example.org>\r\nSubject: =?utf-8?Q?Caf=C3=A9?=\r\n  plans\r\nDate: Mon, 30 Nov 2026 09:15:00 +0000\r\nMessage-ID: <one@example.org>\r\nIn-Reply-To: <zero@example.org>\r\nReferences: <root@example.org>\r\n <zero@example.org>\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=\"outer\"\r\n\r\npreamble\r\n--outer\r\nContent-Type: multipart/alternative; boundary=inner\r\n\r\n--inner\r\nContent-Type: text/plain; charset=iso-8859-1\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\nCaf=E9 at noon?\r\n--inner\r\nContent-Type: text/html; charset=utf-8\r\n\r\n<p>Café at <b>noon</b>?</p>\r\n--inner--\r\n--outer\r\nContent-Type: application/pdf; name=menu.pdf\r\nContent-Disposition: attachment; filename=\"menu.pdf\"\r\nContent-Transfer-Encoding: base64\r\n\r\nJVBERi0x\r\n--outer\r\nContent-Type: image/png\r\nContent-ID: <logo@x>\r\nContent-Transfer-Encoding: base64\r\n\r\niVBORw==\r\n--outer--\r\nepilogue\r\n";

    #[test]
    fn a_whole_message() {
        let m = parse(SAMPLE.as_bytes());
        assert_eq!(m.subject, "Café plans");
        assert_eq!(m.from[0].email, "rivet@example.org");
        assert_eq!(m.message_id, "one@example.org");
        assert_eq!(m.in_reply_to, ["zero@example.org"]);
        assert_eq!(m.references, ["root@example.org", "zero@example.org"]);
        assert_eq!(m.text.as_deref(), Some("Café at noon?"));
        assert_eq!(m.html.as_deref(), Some("<p>Café at <b>noon</b>?</p>"));
        assert_eq!(m.attachments.len(), 2);
        assert_eq!((m.attachments[0].name.as_str(), m.attachments[0].data.as_slice()), ("menu.pdf", &b"%PDF-1"[..]));
        assert!(m.attachments[1].inline);
        assert_eq!(m.attachments[1].cid, "logo@x");
        assert_eq!(m.preview(100), "Café at noon?");
        assert_eq!(m.date.unwrap().to_rfc3339(), "2026-11-30T09:15:00+00:00");
    }

    #[test]
    fn a_message_with_no_mime_and_bare_line_ends() {
        let m = parse(b"Subject: hi\nFrom: a@b.c\n\nLine one\nLine two\n");
        assert_eq!(m.subject, "hi");
        assert_eq!(m.text.as_deref(), Some("Line one\nLine two\n"));
        assert!(m.attachments.is_empty());
    }
}
