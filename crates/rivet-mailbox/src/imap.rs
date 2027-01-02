//! An IMAP client (IMAP4rev1, RFC 3501, with the extensions most servers have: IDLE, MOVE,
//! UIDPLUS, SPECIAL-USE, SASL-IR): signing in with a password or a token (XOAUTH2), the folders,
//! a folder's messages by UID, their flags, moving and deleting, adding a message (a sent copy),
//! and waiting for new mail with IDLE.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use rivet_accounts::{Error, ErrorKind};

use crate::account::{Credential, Security, Server};
use crate::codec;
use crate::net::{self, Conn};

/// A value in a response.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Atom(String),
    Str(Vec<u8>),
    List(Vec<Value>),
    Nil,
}

impl Value {
    pub fn text(&self) -> Option<String> {
        match self {
            Value::Atom(a) => Some(a.clone()),
            Value::Str(s) => Some(String::from_utf8_lossy(s).into_owned()),
            _ => None,
        }
    }

    pub fn num(&self) -> Option<u32> {
        match self {
            Value::Atom(a) => a.parse().ok(),
            _ => None,
        }
    }
}

/// The values of a response (after its `* `), literals included.
pub fn parse_values(b: &[u8]) -> Vec<Value> {
    let mut i = 0;
    let mut out = Vec::new();
    while i < b.len() {
        match values_at(b, &mut i) {
            Some(v) => out.push(v),
            None => break,
        }
    }
    out
}

fn values_at(b: &[u8], i: &mut usize) -> Option<Value> {
    while *i < b.len() && (b[*i] == b' ' || b[*i] == b'\r' || b[*i] == b'\n') {
        *i += 1;
    }
    if *i >= b.len() {
        return None;
    }
    match b[*i] {
        b'(' => {
            *i += 1;
            let mut list = Vec::new();
            loop {
                while *i < b.len() && b[*i] == b' ' {
                    *i += 1;
                }
                if *i >= b.len() {
                    break;
                }
                if b[*i] == b')' {
                    *i += 1;
                    break;
                }
                match values_at(b, i) {
                    Some(v) => list.push(v),
                    None => break,
                }
            }
            Some(Value::List(list))
        }
        b')' => {
            *i += 1;
            None
        }
        b'"' => {
            *i += 1;
            let mut s = Vec::new();
            while *i < b.len() && b[*i] != b'"' {
                if b[*i] == b'\\' && *i + 1 < b.len() {
                    *i += 1;
                }
                s.push(b[*i]);
                *i += 1;
            }
            *i += 1;
            Some(Value::Str(s))
        }
        b'{' => {
            let close = b[*i..].iter().position(|&c| c == b'}')? + *i;
            let n: usize = std::str::from_utf8(&b[*i + 1..close]).ok()?.trim_end_matches('+').parse().ok()?;
            let mut start = close + 1;
            if b.get(start) == Some(&b'\r') {
                start += 1;
            }
            if b.get(start) == Some(&b'\n') {
                start += 1;
            }
            let end = (start + n).min(b.len());
            *i = end;
            Some(Value::Str(b[start..end].to_vec()))
        }
        _ => {
            let start = *i;
            let mut depth = 0;
            while *i < b.len() {
                let c = b[*i];
                if c == b'[' {
                    depth += 1;
                } else if c == b']' {
                    depth -= 1;
                } else if depth == 0 && (c == b' ' || c == b'(' || c == b')' || c == b'\r' || c == b'\n') {
                    break;
                }
                *i += 1;
            }
            let a = String::from_utf8_lossy(&b[start..*i]).into_owned();
            Some(if a.eq_ignore_ascii_case("NIL") { Value::Nil } else { Value::Atom(a) })
        }
    }
}

/// A string as IMAP quotes it.
pub fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// UIDs as a set (`1:4,7,9:12`).
pub fn uid_set(uids: &[u32]) -> String {
    let mut v = uids.to_vec();
    v.sort_unstable();
    v.dedup();
    let mut out = Vec::new();
    let mut i = 0;
    while i < v.len() {
        let start = v[i];
        while i + 1 < v.len() && v[i + 1] == v[i] + 1 {
            i += 1;
        }
        out.push(if v[i] == start { start.to_string() } else { format!("{start}:{}", v[i]) });
        i += 1;
    }
    out.join(",")
}

/// The UIDs in a set (`1:4,7`), in its order; `*` and sets past `most` UIDs give nothing.
pub fn expand_set(set: &str, most: usize) -> Vec<u32> {
    let mut out = Vec::new();
    for part in set.split(',') {
        let (a, b) = part.split_once(':').unwrap_or((part, part));
        let (Ok(a), Ok(b)) = (a.trim().parse::<u32>(), b.trim().parse::<u32>()) else { return Vec::new() };
        let (lo, hi) = (a.min(b), a.max(b));
        if out.len() + (hi - lo) as usize >= most {
            return Vec::new();
        }
        if a <= b {
            out.extend(lo..=hi);
        } else {
            out.extend((lo..=hi).rev());
        }
    }
    out
}

/// Where a COPY or MOVE put each message, from UIDPLUS's `[COPYUID 38505 304,319:320 3956:3958]`:
/// pairs of the UID it had and the UID it has in the folder it went to.
pub fn copied(ok: &str) -> Option<Vec<(u32, u32)>> {
    let i = ok.to_ascii_uppercase().find("[COPYUID ")?;
    let mut w = ok[i + 9..].split([' ', ']']);
    let _validity: u32 = w.next()?.parse().ok()?;
    let from = expand_set(w.next()?, 1_000_000);
    let to = expand_set(w.next()?, 1_000_000);
    if from.is_empty() || from.len() != to.len() {
        return None;
    }
    // Some servers name a UID twice (`1,1:250`).
    let mut seen = std::collections::HashSet::new();
    Some(from.into_iter().zip(to).filter(|p| seen.insert(*p)).collect())
}

/// The UIDVALIDITY and UID in an APPEND's `[APPENDUID 38505 3955] APPEND completed`.
pub fn appended(ok: &str) -> Option<(u32, u32)> {
    let i = ok.to_ascii_uppercase().find("[APPENDUID ")?;
    let mut w = ok[i + 11..].split([' ', ']']);
    Some((w.next()?.parse().ok()?, w.next()?.parse().ok()?))
}

/// What a folder is for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Role {
    Inbox,
    Drafts,
    Sent,
    Archive,
    Junk,
    Trash,
    /// Gmail's All Mail: every message, labels or not.
    All,
    /// Gmail's Starred and Important: views of other folders.
    Flagged,
    #[default]
    Other,
}

impl Role {
    pub fn key(self) -> &'static str {
        match self {
            Role::Inbox => "inbox",
            Role::Drafts => "drafts",
            Role::Sent => "sent",
            Role::Archive => "archive",
            Role::Junk => "junk",
            Role::Trash => "trash",
            Role::All => "all",
            Role::Flagged => "flagged",
            Role::Other => "",
        }
    }

    pub fn from_key(k: &str) -> Role {
        match k {
            "inbox" => Role::Inbox,
            "drafts" => Role::Drafts,
            "sent" => Role::Sent,
            "archive" => Role::Archive,
            "junk" => Role::Junk,
            "trash" => Role::Trash,
            "all" => Role::All,
            "flagged" => Role::Flagged,
            _ => Role::Other,
        }
    }
}

/// A folder on the server.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Folder {
    /// As the server names it (modified UTF-7), for commands.
    pub name: String,
    pub delim: Option<char>,
    /// Its attributes, lower case (`\noselect`, `\sent`…).
    pub attrs: Vec<String>,
    pub role: Role,
}

impl Folder {
    /// Its name as a person reads it: the last part, decoded, without spaces at either end.
    pub fn shown(&self) -> String {
        let name = codec::utf7_decode(&self.name);
        if self.role == Role::Inbox {
            return "Inbox".into();
        }
        let last = match self.delim {
            Some(d) => name.rsplit(d).next().unwrap_or(&name),
            None => &name,
        };
        match last.trim() {
            "" => last.to_string(),
            t => t.to_string(),
        }
    }

    /// The server marks it as its role's folder (special-use, RFC 6154), rather than its role
    /// being guessed from the name. The inbox always is.
    pub fn special_use(&self) -> bool {
        self.role == Role::Inbox || (self.role != Role::Other && role_of("", &self.attrs) == self.role)
    }

    /// Whether messages can be in it.
    pub fn selectable(&self) -> bool {
        !self.attrs.iter().any(|a| a == "\\noselect" || a == "\\nonexistent")
    }
}

/// A folder's role from its attributes, else its name.
pub fn role_of(name: &str, attrs: &[String]) -> Role {
    for a in attrs {
        match a.as_str() {
            "\\sent" => return Role::Sent,
            "\\drafts" => return Role::Drafts,
            "\\trash" => return Role::Trash,
            "\\junk" => return Role::Junk,
            "\\archive" => return Role::Archive,
            "\\all" => return Role::All,
            "\\flagged" | "\\important" => return Role::Flagged,
            _ => {}
        }
    }
    if name.eq_ignore_ascii_case("INBOX") {
        return Role::Inbox;
    }
    let last = name.rsplit(['/', '.']).next().unwrap_or(name).to_lowercase();
    match last.as_str() {
        "sent" | "sent items" | "sent messages" | "sent mail" => Role::Sent,
        "drafts" | "draft" => Role::Drafts,
        "trash" | "deleted items" | "deleted messages" | "bin" => Role::Trash,
        "junk" | "spam" | "junk e-mail" | "junk email" | "bulk mail" => Role::Junk,
        "archive" | "archives" => Role::Archive,
        _ => Role::Other,
    }
}

/// A folder opened: how many messages, its UIDVALIDITY (its UIDs start again when it changes)
/// and the UID the next message will have.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Selected {
    pub exists: u32,
    pub uidvalidity: u32,
    pub uidnext: u32,
}

/// A message fetched.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fetched {
    pub uid: u32,
    pub flags: Vec<String>,
    pub size: u32,
    pub body: Option<Vec<u8>>,
}

/// The messages in FETCH responses.
pub fn parse_fetch(resp: &[u8]) -> Option<Fetched> {
    let v = parse_values(resp.strip_prefix(b"* ")?);
    if v.get(1).and_then(Value::text).is_none_or(|t| !t.eq_ignore_ascii_case("FETCH")) {
        return None;
    }
    let Some(Value::List(items)) = v.get(2) else { return None };
    let mut f = Fetched::default();
    for pair in items.chunks(2) {
        let (Some(k), Some(val)) = (pair[0].text(), pair.get(1)) else { continue };
        match k.to_ascii_uppercase().as_str() {
            "UID" => f.uid = val.num().unwrap_or(0),
            "RFC822.SIZE" => f.size = val.num().unwrap_or(0),
            "FLAGS" => {
                if let Value::List(fl) = val {
                    f.flags = fl.iter().filter_map(Value::text).collect();
                }
            }
            k if k.starts_with("BODY[") || k == "RFC822" => {
                if let Value::Str(b) = val {
                    f.body = Some(b.clone());
                }
            }
            _ => {}
        }
    }
    (f.uid > 0).then_some(f)
}

pub struct Imap {
    conn: Conn,
    tag: u32,
    pub caps: Vec<String>,
}

/// Whether a server is this computer (where a plain connection is allowed).
pub fn is_local(host: &str) -> bool {
    matches!(host, "localhost" | "127.0.0.1" | "::1") || host.starts_with("127.")
}

impl Imap {
    /// Connect and sign in. A sign-in the server turns down is an error of kind `Refused`.
    pub fn connect(server: &Server, cred: &Credential) -> Result<Imap, Error> {
        if server.security == Security::Plain && !is_local(&server.host) {
            return Err("Rivet Mail only connects without TLS to a server on this computer.".into());
        }
        let conn = Conn::open(&server.host, server.port, server.security == Security::Tls)?;
        let mut imap = Imap { conn, tag: 0, caps: Vec::new() };
        let greeting = imap.read().map_err(|e| format!("{} didn't greet Rivet ({e}).", server.host))?;
        if greeting.starts_with(b"* BYE") {
            return Err(format!("{} turned the connection away: {}", server.host, String::from_utf8_lossy(&greeting[5..]).trim()).into());
        }
        if server.security == Security::StartTls {
            imap.run("STARTTLS").map_err(|e| format!("{} can't make the connection secure: {e}", server.host))?;
            imap.conn = imap.conn.start_tls(&server.host)?;
        }
        imap.capability()?;
        if !greeting.starts_with(b"* PREAUTH") {
            imap.login(cred)?;
            imap.capability()?;
        }
        Ok(imap)
    }

    pub fn has(&self, cap: &str) -> bool {
        self.caps.iter().any(|c| c.eq_ignore_ascii_case(cap))
    }

    fn capability(&mut self) -> Result<(), String> {
        let (lines, _) = self.run("CAPABILITY")?;
        for l in lines {
            if let Some(rest) = l.strip_prefix(b"* CAPABILITY ") {
                self.caps = String::from_utf8_lossy(rest).split_whitespace().map(String::from).collect();
            }
        }
        Ok(())
    }

    fn login(&mut self, cred: &Credential) -> Result<(), Error> {
        let (mech, answer) = match cred {
            Credential::Password { user, pass } => ("PLAIN", format!("\0{user}\0{pass}")),
            Credential::Token { user, token } => ("XOAUTH2", rivet_accounts::oauth::xoauth2(user, token)),
        };
        let can = self.has(&format!("AUTH={mech}"));
        let result = if can || mech == "XOAUTH2" {
            let b = codec::b64(answer.as_bytes());
            if self.has("SASL-IR") { self.run_with(&format!("AUTHENTICATE {mech} {b}"), vec![]) } else { self.run_with(&format!("AUTHENTICATE {mech}"), vec![format!("{b}\r\n").into_bytes()]) }
        } else if let Credential::Password { user, pass } = cred {
            if self.has("LOGINDISABLED") {
                return Err("The server won't take a password over this connection: choose TLS or STARTTLS.".into());
            }
            self.run(&format!("LOGIN {} {}", quote(user), quote(pass)))
        } else {
            unreachable!()
        };
        result.map(|_| ()).map_err(|e| Error::new(ErrorKind::Refused, format!("The server didn't take the sign-in: {e}")))
    }

    /// One response, with its literals.
    fn read(&mut self) -> Result<Vec<u8>, String> {
        let mut out = self.conn.line().map_err(|e| e.to_string())?;
        loop {
            let t = out.strip_suffix(b"\r\n").or_else(|| out.strip_suffix(b"\n")).unwrap_or(&out);
            if !t.ends_with(b"}") {
                return Ok(out);
            }
            let Some(open) = t.iter().rposition(|&c| c == b'{') else { return Ok(out) };
            let Some(n) = std::str::from_utf8(&t[open + 1..t.len() - 1]).ok().and_then(|s| s.trim_end_matches('+').parse::<usize>().ok()) else { return Ok(out) };
            // One response holds one message's worth at most, however many literals it's in.
            if n.saturating_add(out.len()) > net::MAX_LITERAL {
                return Err("the server announced more than any message holds".into());
            }
            let lit = self.conn.exact(n).map_err(|e| e.to_string())?;
            out.extend_from_slice(&lit);
            let more = self.conn.line().map_err(|e| e.to_string())?;
            out.extend_from_slice(&more);
        }
    }

    fn next_tag(&mut self) -> String {
        self.tag += 1;
        format!("R{}", self.tag)
    }

    /// A command: its untagged responses, and the text of its OK.
    pub fn run(&mut self, cmd: &str) -> Result<(Vec<Vec<u8>>, String), String> {
        self.run_with(cmd, Vec::new())
    }

    /// A command that the server answers with `+` for more (a literal, an authentication):
    /// `more` goes in turn, and an empty line when it runs out.
    fn run_with(&mut self, cmd: &str, more: Vec<Vec<u8>>) -> Result<(Vec<Vec<u8>>, String), String> {
        let tag = self.next_tag();
        self.conn.send(format!("{tag} {cmd}\r\n").as_bytes()).map_err(|e| e.to_string())?;
        let mut more = more.into_iter();
        let mut untagged = Vec::new();
        loop {
            let r = self.read()?;
            if r.starts_with(b"+") {
                let next = more.next().unwrap_or_else(|| b"\r\n".to_vec());
                self.conn.send(&next).map_err(|e| e.to_string())?;
            } else if r.starts_with(tag.as_bytes()) && r.get(tag.len()) == Some(&b' ') {
                let text = String::from_utf8_lossy(&r[tag.len() + 1..]).trim().to_string();
                let (status, rest) = text.split_once(' ').unwrap_or((&text, ""));
                return if status.eq_ignore_ascii_case("OK") { Ok((untagged, rest.to_string())) } else { Err(rest.to_string()) };
            } else {
                untagged.push(r);
            }
        }
    }

    /// Every folder.
    pub fn list(&mut self) -> Result<Vec<Folder>, String> {
        let cmd = if self.has("SPECIAL-USE") { "LIST \"\" \"*\" RETURN (SPECIAL-USE)" } else { "LIST \"\" \"*\"" };
        let (lines, _) = self.run(cmd)?;
        let mut out = Vec::new();
        for l in lines {
            let Some(rest) = l.strip_prefix(b"* LIST ") else { continue };
            let v = parse_values(rest);
            let attrs: Vec<String> = match v.first() {
                Some(Value::List(a)) => a.iter().filter_map(Value::text).map(|s| s.to_lowercase()).collect(),
                _ => Vec::new(),
            };
            let delim = v.get(1).and_then(Value::text).and_then(|d| d.chars().next());
            let Some(name) = v.get(2).and_then(Value::text) else { continue };
            let role = role_of(&codec::utf7_decode(&name), &attrs);
            out.push(Folder { name, delim, attrs, role });
        }
        Ok(out)
    }

    /// Open a folder (only to read when `read_only`).
    pub fn select(&mut self, name: &str, read_only: bool) -> Result<Selected, String> {
        let (lines, _) = self.run(&format!("{} {}", if read_only { "EXAMINE" } else { "SELECT" }, quote(name)))?;
        let mut s = Selected::default();
        for l in lines {
            let text = String::from_utf8_lossy(&l);
            let words: Vec<&str> = text.split_whitespace().collect();
            if words.get(2).is_some_and(|w| w.eq_ignore_ascii_case("EXISTS")) {
                s.exists = words[1].parse().unwrap_or(0);
            }
            for (key, slot) in [("[UIDVALIDITY ", &mut s.uidvalidity), ("[UIDNEXT ", &mut s.uidnext)] {
                if let Some(i) = text.find(key) {
                    *slot = text[i + key.len()..].split(']').next().and_then(|n| n.trim().parse().ok()).unwrap_or(0);
                }
            }
        }
        Ok(s)
    }

    /// The UIDs of the messages that match (`ALL`, `UID 120:*`, `UNSEEN`…).
    pub fn search(&mut self, criteria: &str) -> Result<Vec<u32>, String> {
        let (lines, _) = self.run(&format!("UID SEARCH {criteria}"))?;
        let mut out = Vec::new();
        for l in lines {
            if let Some(rest) = l.strip_prefix(b"* SEARCH") {
                out.extend(String::from_utf8_lossy(rest).split_whitespace().filter_map(|n| n.parse::<u32>().ok()));
            }
        }
        out.sort_unstable();
        Ok(out)
    }

    /// Fetch messages by UID: `items` such as `(UID FLAGS)` or `(UID FLAGS RFC822.SIZE BODY.PEEK[])`.
    pub fn fetch(&mut self, set: &str, items: &str) -> Result<Vec<Fetched>, String> {
        let (lines, _) = self.run(&format!("UID FETCH {set} {items}"))?;
        Ok(lines.iter().filter_map(|l| parse_fetch(l)).collect())
    }

    /// Add or take away flags (`\Seen`, `\Flagged`, `\Deleted`).
    pub fn store(&mut self, uids: &[u32], add: bool, flags: &[&str]) -> Result<(), String> {
        if uids.is_empty() {
            return Ok(());
        }
        self.run(&format!("UID STORE {} {}FLAGS.SILENT ({})", uid_set(uids), if add { "+" } else { "-" }, flags.join(" "))).map(|_| ())
    }

    /// Move messages to another folder.
    pub fn move_to(&mut self, uids: &[u32], dest: &str) -> Result<(), String> {
        self.move_mapped(uids, dest).map(|_| ())
    }

    /// Move messages to another folder, giving where each went (the UID it had and the UID it
    /// has there) when the server says (UIDPLUS); else an empty list.
    pub fn move_mapped(&mut self, uids: &[u32], dest: &str) -> Result<Vec<(u32, u32)>, String> {
        if uids.is_empty() {
            return Ok(Vec::new());
        }
        let said = |lines: &[Vec<u8>], ok: &str| lines.iter().find_map(|l| copied(&String::from_utf8_lossy(l))).or_else(|| copied(ok)).unwrap_or_default();
        if self.has("MOVE") {
            let (lines, ok) = self.run(&format!("UID MOVE {} {}", uid_set(uids), quote(dest)))?;
            return Ok(said(&lines, &ok));
        }
        let (lines, ok) = self.run(&format!("UID COPY {} {}", uid_set(uids), quote(dest)))?;
        self.expunge(uids)?;
        Ok(said(&lines, &ok))
    }

    /// Delete messages for good.
    pub fn expunge(&mut self, uids: &[u32]) -> Result<(), String> {
        self.store(uids, true, &["\\Deleted"])?;
        if self.has("UIDPLUS") { self.run(&format!("UID EXPUNGE {}", uid_set(uids))).map(|_| ()) } else { self.run("EXPUNGE").map(|_| ()) }
    }

    /// Add a message to a folder (a copy of one sent, a draft). Gives the folder's UIDVALIDITY and
    /// the message's UID when the server says them (UIDPLUS's APPENDUID).
    pub fn append(&mut self, folder: &str, flags: &[&str], message: &[u8]) -> Result<Option<(u32, u32)>, String> {
        self.append_at(folder, flags, None, message)
    }

    /// Append with the date the server is to say it got the message (`09-Oct-2026 12:00:00 +0000`).
    pub fn append_at(&mut self, folder: &str, flags: &[&str], date: Option<&str>, message: &[u8]) -> Result<Option<(u32, u32)>, String> {
        let mut lit = message.to_vec();
        lit.extend_from_slice(b"\r\n");
        let date = date.map(|d| format!(" {}", quote(d))).unwrap_or_default();
        let (_, text) = self.run_with(&format!("APPEND {} ({}){date} {{{}}}", quote(folder), flags.join(" "), message.len()), vec![lit])?;
        Ok(appended(&text))
    }

    pub fn create(&mut self, folder: &str) -> Result<(), String> {
        self.run(&format!("CREATE {}", quote(folder))).map(|_| ())
    }

    pub fn noop(&mut self) -> Result<(), String> {
        self.run("NOOP").map(|_| ())
    }

    /// Whether the server can tell Rivet about new mail as it comes (IDLE).
    pub fn can_idle(&self) -> bool {
        self.has("IDLE")
    }

    /// Wait in the open folder for the server to say something changed, for up to `max` or until
    /// `stop` is set. Gives whether something changed.
    pub fn idle(&mut self, max: Duration, stop: &AtomicBool) -> Result<bool, String> {
        let tag = self.next_tag();
        self.conn.send(format!("{tag} IDLE\r\n").as_bytes()).map_err(|e| e.to_string())?;
        let first = self.read()?;
        if !first.starts_with(b"+") {
            return Err("The server won't wait for new mail.".into());
        }
        let until = Instant::now() + max;
        self.conn.set_timeout(Duration::from_millis(500));
        let mut changed = false;
        while Instant::now() < until && !stop.load(Ordering::Relaxed) {
            match self.conn.line() {
                Ok(l) => {
                    let t = String::from_utf8_lossy(&l).to_ascii_uppercase();
                    if t.contains("EXISTS") || t.contains("EXPUNGE") || t.contains("FETCH") {
                        changed = true;
                        break;
                    }
                }
                Err(e) if net::timed_out(&e) => {}
                Err(e) => return Err(e.to_string()),
            }
        }
        self.conn.set_timeout(Duration::from_secs(60));
        self.conn.send(b"DONE\r\n").map_err(|e| e.to_string())?;
        loop {
            let r = self.read()?;
            if r.starts_with(tag.as_bytes()) {
                break;
            }
            let t = String::from_utf8_lossy(&r).to_ascii_uppercase();
            changed |= t.contains("EXISTS") || t.contains("EXPUNGE");
        }
        Ok(changed)
    }

    pub fn logout(mut self) {
        let _ = self.run("LOGOUT");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn responses_with_lists_strings_and_literals() {
        let v = parse_values(b"(\\HasNoChildren \\Sent) \"/\" \"Sent Items\"");
        assert_eq!(v[0], Value::List(vec![Value::Atom("\\HasNoChildren".into()), Value::Atom("\\Sent".into())]));
        assert_eq!(v[2].text().as_deref(), Some("Sent Items"));
        let f = parse_fetch(b"* 12 FETCH (UID 345 FLAGS (\\Seen \\Flagged) RFC822.SIZE 11 BODY[] {11}\r\nhello world)\r\n").unwrap();
        assert_eq!((f.uid, f.size), (345, 11));
        assert_eq!(f.flags, ["\\Seen", "\\Flagged"]);
        assert_eq!(f.body.as_deref(), Some(&b"hello world"[..]));
        assert!(parse_fetch(b"* 3 EXISTS\r\n").is_none());
        assert_eq!(parse_values(b"NIL \"a\\\"b\"")[..], [Value::Nil, Value::Str(b"a\"b".to_vec())]);
        let v = parse_values(b"BODY[HEADER.FIELDS (FROM TO)] {3}\r\nabc");
        assert_eq!(v[0], Value::Atom("BODY[HEADER.FIELDS (FROM TO)]".into()));
        assert_eq!(v[1], Value::Str(b"abc".to_vec()));
    }

    #[test]
    fn a_server_announcing_a_huge_literal_is_turned_away() {
        use std::io::Write;
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let _ = s.write_all(b"* OK {4000000000}\r\n");
            std::thread::sleep(std::time::Duration::from_secs(2));
        });
        let cred = Credential::Password { user: "ada".into(), pass: "pw".into() };
        let Err(err) = Imap::connect(&Server::new("127.0.0.1", port, Security::Plain), &cred) else { panic!("connected") };
        assert!(err.to_string().contains("more than any message"), "{err}");
    }

    #[test]
    fn sets_quotes_and_roles() {
        assert_eq!(uid_set(&[7, 1, 2, 3, 9, 10, 4]), "1:4,7,9:10");
        assert_eq!(quote("a \"b\" \\c"), "\"a \\\"b\\\" \\\\c\"");
        assert_eq!(appended("[APPENDUID 38505 3955] APPEND completed"), Some((38505, 3955)));
        assert_eq!(appended("APPEND completed"), None);
        assert_eq!(expand_set("304,319:320", 100), vec![304, 319, 320]);
        assert_eq!(expand_set("5:3", 100), vec![5, 4, 3]);
        assert!(expand_set("1:*", 100).is_empty() && expand_set("1:500", 100).is_empty());
        assert_eq!(copied("OK [COPYUID 38505 304,319:320 3956:3958] Done"), Some(vec![(304, 3956), (319, 3957), (320, 3958)]));
        assert_eq!(copied("* OK [COPYUID 1 7 9]"), Some(vec![(7, 9)]));
        assert_eq!(copied("OK [COPYUID 1 7:8 9] Done"), None);
        assert_eq!(copied("OK [COPYUID 1 1,1:3 1,1:3] Done"), Some(vec![(1, 1), (2, 2), (3, 3)]));
        assert_eq!(copied("OK Done"), None);
        assert_eq!(role_of("INBOX", &[]), Role::Inbox);
        assert_eq!(role_of("[Gmail]/Sent Mail", &["\\hasnochildren".into(), "\\sent".into()]), Role::Sent);
        let f = |name: &str, attrs: &[&str]| {
            let attrs: Vec<String> = attrs.iter().map(|a| a.to_string()).collect();
            Folder { name: name.into(), delim: Some('/'), role: role_of(name, &attrs), attrs }
        };
        assert!(f("[Gmail]/Sent Mail", &["\\sent"]).special_use());
        assert!(!f("Sent", &[]).special_use());
        assert!(!f("Projects", &[]).special_use());
        assert_eq!(f(" Outcast", &[]).shown(), "Outcast");
        assert_eq!(f("Clients/ Harbor Labs ", &[]).shown(), "Harbor Labs");
        assert_eq!(role_of("Deleted Items", &[]), Role::Trash);
        assert_eq!(role_of("INBOX.Junk", &[]), Role::Junk);
        let f = Folder { name: "Work/Entw&APw-rfe".into(), delim: Some('/'), attrs: vec![], role: Role::Other };
        assert_eq!(f.shown(), "Entwürfe");
    }
}
