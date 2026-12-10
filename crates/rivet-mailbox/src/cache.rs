//! The mail kept on this computer, so the window opens at once and reads offline. An account's
//! mail is in `~/.local/share/rivet-mail/ACCOUNT`: `folders` lists its folders; each folder has a
//! folder of its own (its name percent-encoded) holding `state` (its UIDVALIDITY and next UID),
//! `index` (a line per message: its UID, flags, date, people, subject and first words), and the
//! messages themselves as `UID.eml`, with their text as `UID.txt` for search.
//!
//! Changes made here (read, flagged, moved, deleted) are applied to the cache at once and kept in
//! `pending` until the next sync takes them to the server; mail that couldn't be sent waits in
//! `outbox`.

use std::path::{Path, PathBuf};

use crate::compose::{self, Draft};
use crate::filter::Filter;
use crate::imap::{Folder, Role};
use crate::mime::{self, Addr};

/// Messages shown here before the server has them (one just sent, in Sent) have UIDs from this
/// up. A sync drops them, as it brings the server's copies.
pub const LOCAL_UID: u32 = 0xFFF0_0000;

/// Where the mail is kept: `RIVET_MAIL_DATA` when set (checks), else the data folder.
pub fn root() -> PathBuf {
    match std::env::var_os("RIVET_MAIL_DATA") {
        Some(d) => PathBuf::from(d),
        None => rivet_xdg::places::data_home().join("rivet-mail"),
    }
}

pub fn account_dir(id: &str) -> PathBuf {
    root().join(id)
}

/// A folder's name as a file name.
fn file_name(name: &str) -> String {
    let mut out = String::new();
    for b in name.bytes() {
        if b.is_ascii_alphanumeric() || b"-_ ".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\t', "\\t").replace('\n', "\\n").replace('\r', "")
}

fn unesc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('t') => out.push('\t'),
                Some('n') => out.push('\n'),
                Some(o) => out.push(o),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// The start of a message's file, up to the end of its headers.
fn head_of(p: &Path) -> Option<Vec<u8>> {
    use std::io::Read;
    let mut buf = vec![0; 64 * 1024];
    let mut f = std::fs::File::open(p).ok()?;
    let mut n = 0;
    while n < buf.len() {
        match f.read(&mut buf[n..]) {
            Ok(0) => break,
            Ok(k) => n += k,
            Err(_) => return None,
        }
    }
    buf.truncate(n);
    Some(buf)
}

/// What the list of conversations needs of a message, without reading it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Summary {
    pub uid: u32,
    pub flags: Vec<String>,
    /// Seconds since 1970.
    pub date: i64,
    pub size: u32,
    pub message_id: String,
    /// The ids it answers: In-Reply-To and References.
    pub parents: Vec<String>,
    pub from: Vec<Addr>,
    pub to: Vec<Addr>,
    pub cc: Vec<Addr>,
    pub subject: String,
    pub preview: String,
    pub attachments: bool,
    /// What its headers say of where it's from: a list, a mailing service (`sort::signs`).
    pub signs: u16,
}

impl Summary {
    fn has(&self, flag: &str) -> bool {
        self.flags.iter().any(|f| f.eq_ignore_ascii_case(flag))
    }

    pub fn seen(&self) -> bool {
        self.has("\\Seen")
    }

    pub fn flagged(&self) -> bool {
        self.has("\\Flagged")
    }

    pub fn answered(&self) -> bool {
        self.has("\\Answered")
    }

    pub fn set_flag(&mut self, flag: &str, on: bool) {
        self.flags.retain(|f| !f.eq_ignore_ascii_case(flag));
        if on {
            self.flags.push(flag.to_string());
        }
    }

    /// Made from a message's bytes.
    pub fn of(uid: u32, flags: Vec<String>, raw: &[u8]) -> Summary {
        let m = mime::parse(raw);
        Summary {
            uid,
            flags,
            date: m.date.map(|d| d.timestamp()).unwrap_or(0),
            size: raw.len() as u32,
            parents: m.in_reply_to.iter().chain(&m.references).cloned().collect(),
            message_id: m.message_id.clone(),
            from: m.from.clone(),
            to: m.to.clone(),
            cc: m.cc.clone(),
            subject: m.subject.clone(),
            preview: m.preview(180),
            attachments: m.attachments.iter().any(|a| !a.inline),
            signs: crate::sort::signs(&m.headers, m.from.first().map(|a| a.email.as_str()).unwrap_or("")),
        }
    }

    fn line(&self) -> String {
        let people = |l: &[Addr]| esc(&l.iter().map(Addr::header).collect::<Vec<_>>().join(", "));
        [
            self.uid.to_string(),
            self.flags.join(" "),
            self.date.to_string(),
            self.size.to_string(),
            esc(&self.message_id),
            esc(&self.parents.join(" ")),
            people(&self.from),
            people(&self.to),
            people(&self.cc),
            esc(&self.subject),
            esc(&self.preview),
            if self.attachments { "1" } else { "0" }.into(),
            self.signs.to_string(),
        ]
        .join("\t")
    }

    fn from_line(line: &str) -> Option<Summary> {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 12 {
            return None;
        }
        let people = |s: &str| mime::parse_addrs(&unesc(s));
        Some(Summary {
            uid: f[0].parse().ok()?,
            flags: f[1].split_whitespace().map(String::from).collect(),
            date: f[2].parse().unwrap_or(0),
            size: f[3].parse().unwrap_or(0),
            message_id: unesc(f[4]),
            parents: unesc(f[5]).split_whitespace().map(String::from).collect(),
            from: people(f[6]),
            to: people(f[7]),
            cc: people(f[8]),
            subject: unesc(f[9]),
            preview: unesc(f[10]),
            attachments: f[11] == "1",
            signs: f.get(12).and_then(|s| s.parse().ok()).unwrap_or(0),
        })
    }
}

/// Where a draft written here is kept on the server: the Drafts folder, its UIDVALIDITY, the
/// draft's UID there, and the Message-ID of the version that went up (a draft file with another
/// one has changed since).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OnServer {
    pub folder: String,
    pub uidvalidity: u32,
    pub uid: u32,
    pub message_id: String,
}

/// The header a draft sent up to the server names its draft here in, so its copy in the Drafts
/// folder opens the draft here rather than a second one.
pub const DRAFT_ID: &str = "X-Rivet-Draft";

/// A folder kept here.
#[derive(Clone, Debug, Default)]
pub struct Kept {
    pub folder: Folder,
    pub uidvalidity: u32,
    pub uidnext: u32,
    /// Its messages, oldest first.
    pub messages: Vec<Summary>,
}

impl Kept {
    pub fn unread(&self) -> usize {
        self.messages.iter().filter(|m| !m.seen()).count()
    }
}

/// A change to take to the server.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    /// Add or take away a flag (`\Seen`, `\Flagged`).
    Flag { folder: String, uids: Vec<u32>, flag: String, on: bool },
    /// Move to another folder (made when it isn't there).
    Move { folder: String, uids: Vec<u32>, dest: String },
    /// Delete for good. `uidvalidity` is the folder's when the UIDs were taken (0: unknown): if
    /// the server has numbered the folder afresh since, the UIDs are other messages' and nothing
    /// is deleted.
    Delete { folder: String, uids: Vec<u32>, uidvalidity: u32 },
}

impl Action {
    fn line(&self) -> String {
        let set = |u: &[u32]| u.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
        match self {
            Action::Flag { folder, uids, flag, on } => format!("flag\t{}\t{}\t{flag}\t{}", esc(folder), set(uids), if *on { "+" } else { "-" }),
            Action::Move { folder, uids, dest } => format!("move\t{}\t{}\t{}", esc(folder), set(uids), esc(dest)),
            Action::Delete { folder, uids, uidvalidity } => format!("delete\t{}\t{}\t{uidvalidity}", esc(folder), set(uids)),
        }
    }

    fn from_line(l: &str) -> Option<Action> {
        let f: Vec<&str> = l.split('\t').collect();
        let uids: Vec<u32> = f.get(2)?.split(',').filter_map(|u| u.parse().ok()).collect();
        let folder = unesc(f.get(1)?);
        Some(match *f.first()? {
            "flag" => Action::Flag { folder, uids, flag: f.get(3)?.to_string(), on: *f.get(4)? == "+" },
            "move" => Action::Move { folder, uids, dest: unesc(f.get(3)?) },
            "delete" => Action::Delete { folder, uids, uidvalidity: f.get(3).and_then(|v| v.parse().ok()).unwrap_or(0) },
            _ => return None,
        })
    }
}

/// An account's mail kept here.
#[derive(Clone, Debug, Default)]
pub struct Cache {
    pub dir: PathBuf,
    pub folders: Vec<Kept>,
}

impl Cache {
    pub fn open(id: &str) -> Cache {
        Cache::open_at(&account_dir(id))
    }

    /// Read what's kept in `dir`: the folders and their indexes (the messages stay on disk).
    pub fn open_at(dir: &Path) -> Cache {
        let mut c = Cache { dir: dir.to_path_buf(), folders: Vec::new() };
        let list = std::fs::read_to_string(dir.join("folders")).unwrap_or_default();
        for line in list.lines() {
            let f: Vec<&str> = line.split('\t').collect();
            let Some(name) = f.first().map(|n| unesc(n)) else { continue };
            let folder = Folder { name: name.clone(), role: Role::from_key(f.get(1).copied().unwrap_or("")), delim: f.get(2).and_then(|d| d.chars().next()), attrs: f.get(3).map(|a| a.split_whitespace().map(String::from).collect()).unwrap_or_default() };
            let fd = dir.join(file_name(&name));
            let state = std::fs::read_to_string(fd.join("state")).unwrap_or_default();
            let num = |k: &str| state.lines().find_map(|l| l.strip_prefix(k)).and_then(|v| v.trim().parse().ok()).unwrap_or(0);
            let mut messages: Vec<Summary> = std::fs::read_to_string(fd.join("index")).unwrap_or_default().lines().filter_map(Summary::from_line).collect();
            // An index from before signs were kept: read them from each message's headers once.
            let mut read = false;
            for m in messages.iter_mut().filter(|m| m.signs & crate::sort::READ == 0) {
                if let Some(head) = head_of(&fd.join(format!("{}.eml", m.uid))) {
                    m.signs = crate::sort::signs_of(&head);
                    read = true;
                }
            }
            c.folders.push(Kept { folder, uidvalidity: num("uidvalidity="), uidnext: num("uidnext="), messages });
            if read {
                let _ = c.save_folder(c.folders.len() - 1);
            }
        }
        c
    }

    pub fn folder_dir(&self, name: &str) -> PathBuf {
        self.dir.join(file_name(name))
    }

    pub fn find(&self, name: &str) -> Option<usize> {
        self.folders.iter().position(|k| k.folder.name == name)
    }

    /// The folder for a role: the one the server marks for it (special-use) before one whose
    /// role is only guessed from its name, such as a plain Sent beside Gmail's Sent Mail.
    pub fn by_role(&self, role: Role) -> Option<usize> {
        let of_role = || self.folders.iter().enumerate().filter(|(_, k)| k.folder.role == role);
        of_role().find(|(_, k)| k.folder.special_use()).or_else(|| of_role().next()).map(|(i, _)| i)
    }

    pub fn save_folders(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        let text: String = self.folders.iter().map(|k| format!("{}\t{}\t{}\t{}\n", esc(&k.folder.name), k.folder.role.key(), k.folder.delim.map(String::from).unwrap_or_default(), k.folder.attrs.join(" "))).collect();
        write_atomic(&self.dir.join("folders"), text.as_bytes())
    }

    /// The draft files kept while messages are written. A dot keeps the name apart from a
    /// folder's, whose dots are encoded.
    pub fn drafts_dir(&self) -> PathBuf {
        self.dir.join(".drafts")
    }

    /// The drafts kept here: each one's id, the draft, and when it was last saved (seconds since
    /// 1970), newest first.
    pub fn drafts(&self) -> Vec<(String, Draft, i64)> {
        let mut out: Vec<(String, Draft, i64)> = std::fs::read_dir(self.drafts_dir())
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let p = e.path();
                let id = p.file_stem()?.to_str()?.to_string();
                (p.extension()? == "eml").then_some(())?;
                let at = e.metadata().ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs() as i64;
                Some((id, compose::read_draft(&std::fs::read(&p).ok()?), at))
            })
            .collect();
        out.sort_by_key(|d| std::cmp::Reverse(d.2));
        out
    }

    /// Keep a draft (`compose::draft_file`) under its id, in place of the last one.
    pub fn keep_draft(&self, id: &str, file: &[u8]) -> std::io::Result<()> {
        std::fs::create_dir_all(self.drafts_dir())?;
        write_atomic(&self.drafts_dir().join(format!("{id}.eml")), file)
    }

    /// Forget a draft: it was sent or discarded. Its copy in the server's Drafts folder is
    /// deleted at the next sync or push; the change is given so the caller can show it at once.
    pub fn drop_draft(&self, id: &str) -> Option<Action> {
        let _ = std::fs::remove_file(self.drafts_dir().join(format!("{id}.eml")));
        let on = self.draft_on_server(id)?;
        let _ = std::fs::remove_file(self.drafts_dir().join(format!("{id}.server")));
        let a = Action::Delete { folder: on.folder, uids: vec![on.uid], uidvalidity: on.uidvalidity };
        let mut list = self.pending();
        list.push(a.clone());
        self.set_pending(&list).ok()?;
        Some(a)
    }

    /// A draft's file as kept here.
    pub fn draft_raw(&self, id: &str) -> Option<Vec<u8>> {
        std::fs::read(self.drafts_dir().join(format!("{id}.eml"))).ok()
    }

    /// Where a draft's latest copy on the server is, once one went up.
    pub fn draft_on_server(&self, id: &str) -> Option<OnServer> {
        let text = std::fs::read_to_string(self.drafts_dir().join(format!("{id}.server"))).ok()?;
        let get = |k: &str| text.lines().find_map(|l| l.strip_prefix(k)).map(unesc);
        Some(OnServer { folder: get("folder=")?, uidvalidity: get("uidvalidity=")?.parse().ok()?, uid: get("uid=")?.parse().ok()?, message_id: get("message_id=").unwrap_or_default() })
    }

    /// Say where a draft's copy on the server is now.
    pub fn set_draft_on_server(&self, id: &str, on: &OnServer) -> std::io::Result<()> {
        std::fs::create_dir_all(self.drafts_dir())?;
        let tmp = self.drafts_dir().join(format!("{id}.server.new"));
        std::fs::write(&tmp, format!("folder={}\nuidvalidity={}\nuid={}\nmessage_id={}\n", esc(&on.folder), on.uidvalidity, on.uid, esc(&on.message_id)))?;
        std::fs::rename(&tmp, self.drafts_dir().join(format!("{id}.server")))
    }

    /// Forget a draft's copy on the server without deleting it there (it's gone already).
    pub fn forget_on_server(&self, id: &str) {
        let _ = std::fs::remove_file(self.drafts_dir().join(format!("{id}.server")));
    }

    /// The drafts whose latest version the server hasn't had: never sent up, or changed since.
    pub fn drafts_to_put(&self) -> Vec<String> {
        self.drafts().into_iter().map(|d| d.0).filter(|id| self.draft_raw(id).is_some_and(|raw| self.draft_on_server(id).is_none_or(|on| on.message_id != mime::parse(&raw).message_id))).collect()
    }

    /// Take a draft from the server's Drafts folder (written in another program, or on another
    /// computer) as one written here, so it opens in the composer and changes replace it there.
    pub fn adopt_draft(&self, id: &str, raw: &[u8], on: &OnServer) -> std::io::Result<()> {
        self.keep_draft(id, raw)?;
        self.set_draft_on_server(id, on)
    }

    /// Show a message just sent in Sent at once, until the next sync brings the server's copy.
    /// It gets a UID from `LOCAL_UID` up and is never saved in the index.
    pub fn put_sent(&mut self, raw: &[u8]) -> Option<Summary> {
        let i = self.by_role(Role::Sent)?;
        let uid = self.folders[i].messages.iter().map(|m| m.uid).filter(|u| *u >= LOCAL_UID).max().map_or(LOCAL_UID, |u| u + 1);
        self.put(i, uid, vec!["\\Seen".into()], raw).ok()
    }

    pub fn save_folder(&self, i: usize) -> std::io::Result<()> {
        let k = &self.folders[i];
        let fd = self.folder_dir(&k.folder.name);
        std::fs::create_dir_all(&fd)?;
        write_atomic(&fd.join("state"), format!("uidvalidity={}\nuidnext={}\n", k.uidvalidity, k.uidnext).as_bytes())?;
        let mut index = String::with_capacity(k.messages.len() * 200);
        for m in k.messages.iter().filter(|m| m.uid < LOCAL_UID) {
            index.push_str(&m.line());
            index.push('\n');
        }
        write_atomic(&fd.join("index"), index.as_bytes())
    }

    /// A message's bytes.
    pub fn raw(&self, folder: &str, uid: u32) -> Option<Vec<u8>> {
        std::fs::read(self.folder_dir(folder).join(format!("{uid}.eml"))).ok()
    }

    /// Keep a message (its bytes and its text) and add it to the folder's index; the index is
    /// saved by the caller.
    pub fn put(&mut self, i: usize, uid: u32, flags: Vec<String>, raw: &[u8]) -> std::io::Result<Summary> {
        let fd = self.folder_dir(&self.folders[i].folder.name);
        std::fs::create_dir_all(&fd)?;
        std::fs::write(fd.join(format!("{uid}.eml")), raw)?;
        let s = Summary::of(uid, flags, raw);
        std::fs::write(fd.join(format!("{uid}.txt")), mime::parse(raw).body_text())?;
        let k = &mut self.folders[i];
        k.messages.retain(|m| m.uid != uid);
        let at = k.messages.partition_point(|m| m.uid < uid);
        k.messages.insert(at, s.clone());
        Ok(s)
    }

    /// Forget messages no longer on the server (or moved away).
    pub fn drop_messages(&mut self, i: usize, uids: &[u32]) {
        let fd = self.folder_dir(&self.folders[i].folder.name);
        for u in uids {
            let _ = std::fs::remove_file(fd.join(format!("{u}.eml")));
            let _ = std::fs::remove_file(fd.join(format!("{u}.txt")));
        }
        self.folders[i].messages.retain(|m| !uids.contains(&m.uid));
    }

    /// Forget a folder's messages (its UIDs started again).
    pub fn clear_folder(&mut self, i: usize) {
        let _ = std::fs::remove_dir_all(self.folder_dir(&self.folders[i].folder.name));
        self.folders[i].messages.clear();
    }

    /// The changes waiting to go to the server.
    pub fn pending(&self) -> Vec<Action> {
        std::fs::read_to_string(self.dir.join("pending")).unwrap_or_default().lines().filter_map(Action::from_line).collect()
    }

    pub fn set_pending(&self, list: &[Action]) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        let text: String = list.iter().map(|a| a.line() + "\n").collect();
        write_atomic(&self.dir.join("pending"), text.as_bytes())
    }

    /// Make a change here at once, and keep it for the server.
    pub fn apply(&mut self, a: Action) -> std::io::Result<()> {
        self.apply_here(&a)?;
        let mut list = self.pending();
        list.push(a);
        self.set_pending(&list)
    }

    /// Make a change to what's kept here only (a change still waiting, made again on mail
    /// just synced).
    pub fn apply_here(&mut self, a: &Action) -> std::io::Result<()> {
        match a {
            Action::Flag { folder, uids, flag, on } => {
                if let Some(i) = self.find(folder) {
                    for m in self.folders[i].messages.iter_mut().filter(|m| uids.contains(&m.uid)) {
                        m.set_flag(flag, *on);
                    }
                    self.save_folder(i)?;
                }
            }
            Action::Move { folder, uids, .. } | Action::Delete { folder, uids, .. } => {
                if let Some(i) = self.find(folder) {
                    self.drop_messages(i, uids);
                    self.save_folder(i)?;
                }
            }
        }
        Ok(())
    }

    /// Take a change that went to the server off the list (the app may have added more since).
    pub fn done_pending(&self, a: &Action) -> std::io::Result<()> {
        let mut list = self.pending();
        if let Some(i) = list.iter().position(|x| x == a) {
            list.remove(i);
        }
        self.set_pending(&list)
    }

    /// Messages that match what's typed in the search bar: every plain word (any case) in their
    /// people, subject or text, and every filter (`from:`, `is:unread`, `in:`…, see `filter`).
    /// Their folder and UID, newest first.
    pub fn search(&self, query: &str) -> Vec<(usize, u32)> {
        self.search_filter(&Filter::parse(query), crate::filter::today())
    }

    pub fn search_filter(&self, f: &Filter, today: chrono::NaiveDate) -> Vec<(usize, u32)> {
        self.search_sorted(f, today, &crate::sort::Sorter::default())
    }

    /// A search with `is:newsletter` and `is:promotion` sorted as `sorter` sorts.
    pub fn search_sorted(&self, f: &Filter, today: chrono::NaiveDate, sorter: &crate::sort::Sorter) -> Vec<(usize, u32)> {
        if f.is_empty() {
            return Vec::new();
        }
        let mut hits = Vec::new();
        for i in f.scope(&self.folders) {
            let k = &self.folders[i];
            let fd = self.folder_dir(&k.folder.name);
            for m in &k.messages {
                if f.matches_with(m, &mut || std::fs::read_to_string(fd.join(format!("{}.txt", m.uid))).unwrap_or_default(), today, &|m| sorter.kind(m)) {
                    hits.push((m.date, i, m.uid));
                }
            }
        }
        hits.sort_by_key(|h| std::cmp::Reverse(h.0));
        hits.into_iter().map(|(_, i, u)| (i, u)).collect()
    }

    /// A message waiting to be sent, kept with who it's from and to.
    pub fn outbox_put(&self, from: &str, rcpts: &[String], message: &[u8]) -> std::io::Result<PathBuf> {
        let d = self.dir.join("outbox");
        std::fs::create_dir_all(&d)?;
        let stem = format!("{}", chrono::Utc::now().timestamp_millis());
        std::fs::write(d.join(format!("{stem}.to")), format!("{from}\n{}\n", rcpts.join("\n")))?;
        let p = d.join(format!("{stem}.eml"));
        std::fs::write(&p, message)?;
        Ok(p)
    }

    /// The messages waiting to be sent: the file, who from, who to, the bytes.
    pub fn outbox(&self) -> Vec<(PathBuf, String, Vec<String>, Vec<u8>)> {
        let mut out = Vec::new();
        let mut files: Vec<PathBuf> = std::fs::read_dir(self.dir.join("outbox")).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "eml")).collect();
        files.sort();
        for p in files {
            let Ok(body) = std::fs::read(&p) else { continue };
            let to = std::fs::read_to_string(p.with_extension("to")).unwrap_or_default();
            let mut lines = to.lines().map(String::from);
            let from = lines.next().unwrap_or_default();
            out.push((p, from, lines.filter(|l| !l.is_empty()).collect(), body));
        }
        out
    }

    pub fn outbox_done(p: &Path) {
        let _ = std::fs::remove_file(p);
        let _ = std::fs::remove_file(p.with_extension("to"));
    }
}

/// Write a file whole or not at all.
pub fn write_atomic(p: &Path, data: &[u8]) -> std::io::Result<()> {
    let tmp = p.with_extension("new");
    std::fs::write(&tmp, data)?;
    std::fs::rename(&tmp, p)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rivet-mailbox-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn drafts_and_sent_copies_are_kept_apart_from_the_index() {
        let dir = temp("drafts");
        let mut c = Cache { dir: dir.clone(), folders: vec![Kept { folder: Folder { name: "Sent".into(), delim: Some('/'), attrs: Vec::new(), role: Role::Sent }, ..Default::default() }] };
        let d = Draft { from: Addr::new("Rivet", "rivet@example.org"), to: "sam@example.org".into(), subject: "Lunch".into(), body: "Noon?".into(), ..Default::default() };
        let now = chrono::DateTime::parse_from_rfc3339("2026-11-30T09:15:00-05:00").unwrap();
        c.keep_draft("d1", &compose::draft_file(&d, now)).unwrap();
        let kept = c.drafts();
        assert_eq!(kept.len(), 1);
        assert_eq!((kept[0].0.as_str(), &kept[0].1), ("d1", &d));
        c.drop_draft("d1");
        assert!(c.drafts().is_empty());
        let (raw, _) = compose::build(&d, now);
        let s = c.put_sent(&raw).expect("a Sent folder");
        assert_eq!(s.uid, LOCAL_UID);
        assert_eq!(c.put_sent(&raw).map(|s| s.uid), Some(LOCAL_UID + 1));
        c.save_folder(0).unwrap();
        assert!(Cache::open_at(&dir).folders.is_empty() || std::fs::read_to_string(c.folder_dir("Sent").join("index")).unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_roles_flagged_folder_comes_before_one_named_for_it() {
        let kept = |name: &str, attrs: &[&str]| {
            let attrs: Vec<String> = attrs.iter().map(|a| a.to_string()).collect();
            Kept { folder: Folder { name: name.into(), delim: Some('/'), role: crate::imap::role_of(name, &attrs), attrs }, ..Default::default() }
        };
        let c = Cache { dir: PathBuf::new(), folders: vec![kept("INBOX", &[]), kept("Sent", &[]), kept("Drafts", &[]), kept("[Gmail]/Sent Mail", &["\\sent"]), kept("[Gmail]/Drafts", &["\\drafts"])] };
        assert_eq!(c.by_role(Role::Sent), Some(3));
        assert_eq!(c.by_role(Role::Drafts), Some(4));
        assert_eq!(c.by_role(Role::Inbox), Some(0));
        assert_eq!(c.by_role(Role::Trash), None);
        let plain = Cache { dir: PathBuf::new(), folders: vec![kept("Sent", &[]), kept("Sent Items", &[])] };
        assert_eq!(plain.by_role(Role::Sent), Some(0));
    }

    #[test]
    fn index_lines_round_trip() {
        let s = Summary {
            uid: 9,
            flags: vec!["\\Seen".into()],
            date: 1_800_000_000,
            size: 100,
            message_id: "a@b".into(),
            parents: vec!["p@b".into()],
            from: vec![Addr::new("Doe, Jo", "jo@example.org")],
            to: vec![Addr::new("", "rivet@example.org")],
            cc: vec![],
            subject: "Tabs\tand\nlines".into(),
            preview: "back\\slash".into(),
            attachments: true,
            signs: crate::sort::READ | crate::sort::LIST,
        };
        assert_eq!(Summary::from_line(&s.line()), Some(s.clone()));
        let old = s.line().rsplit_once('\t').unwrap().0.to_string();
        assert_eq!(Summary::from_line(&old).map(|m| m.signs), Some(0), "a line from before signs");
        for a in [
            Action::Flag { folder: "INBOX".into(), uids: vec![1, 2], flag: "\\Seen".into(), on: true },
            Action::Move { folder: "Work\tX".into(), uids: vec![3], dest: "Archive".into() },
            Action::Delete { folder: "Trash".into(), uids: vec![4], uidvalidity: 9 },
            Action::Delete { folder: "Trash".into(), uids: vec![5], uidvalidity: 0 },
        ] {
            assert_eq!(Action::from_line(&a.line()), Some(a));
        }
        assert_eq!(Action::from_line("delete\tTrash\t4"), Some(Action::Delete { folder: "Trash".into(), uids: vec![4], uidvalidity: 0 }), "a deletion kept before UIDVALIDITY was");
    }

    #[test]
    fn kept_mail_reads_back_and_searches() {
        let dir = temp("cache");
        let mut c = Cache { dir: dir.clone(), folders: vec![Kept { folder: Folder { name: "INBOX".into(), role: Role::Inbox, ..Default::default() }, uidvalidity: 7, uidnext: 3, messages: vec![] }] };
        c.put(0, 2, vec![], b"From: Sam <sam@example.org>\r\nSubject: Lunch\r\nDate: Mon, 30 Nov 2026 09:15:00 +0000\r\n\r\nThe blue cafe at noon.\r\n").unwrap();
        c.put(0, 1, vec!["\\Seen".into()], b"From: Kim <kim@example.org>\r\nSubject: Report\r\nDate: Sun, 29 Nov 2026 09:15:00 +0000\r\n\r\nNumbers attached.\r\n").unwrap();
        c.save_folders().unwrap();
        c.save_folder(0).unwrap();
        let back = Cache::open_at(&dir);
        assert_eq!(back.folders[0].uidvalidity, 7);
        assert_eq!(back.folders[0].messages.iter().map(|m| m.uid).collect::<Vec<_>>(), [1, 2]);
        assert_eq!(back.folders[0].unread(), 1);
        assert_eq!(back.search("BLUE noon"), [(0, 2)]);
        assert_eq!(back.search("kim"), [(0, 1)]);
        assert!(back.search("purple").is_empty());
        assert_eq!(back.search("from:sam is:unread"), [(0, 2)]);
        assert_eq!(back.search("is:read before:2026-11-30 in:inbox"), [(0, 1)]);
        assert_eq!(back.search("in:inbox"), [(0, 2), (0, 1)]);
        assert!(back.search("in:archive").is_empty());
        let mut back = back;
        back.apply(Action::Flag { folder: "INBOX".into(), uids: vec![2], flag: "\\Seen".into(), on: true }).unwrap();
        back.apply(Action::Move { folder: "INBOX".into(), uids: vec![1], dest: "Archive".into() }).unwrap();
        let again = Cache::open_at(&dir);
        assert_eq!(again.folders[0].messages.len(), 1);
        assert!(again.folders[0].messages[0].seen());
        assert_eq!(again.pending().len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
