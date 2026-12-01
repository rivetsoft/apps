//! Keeping the cache in step with the server: changes made here go up first, then each folder's
//! new messages come down, flags are brought up to date and messages gone from the server are
//! dropped. Mail waiting in the outbox is sent. `watch` waits on the inbox for new mail (IDLE).
//!
//! One sync of an account runs at a time, whichever program starts it (the window, `rivet-mail
//! sync`, Rivet Shell's plugin): the others are told [`BUSY`].

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::account::{Account, Credential};
use crate::cache::{Action, Cache, Kept, Summary};
use crate::imap::{Imap, Role};

/// What a sync did.
#[derive(Clone, Debug, Default)]
pub struct Report {
    /// Unread messages that came into the inbox.
    pub new_mail: Vec<Summary>,
    /// Messages sent from the outbox.
    pub sent: usize,
    /// What couldn't be done, said plainly.
    pub problems: Vec<String>,
}

/// Messages fetched in one command.
const BATCH: usize = 25;

/// What `sync` and `push` give when another program is syncing the account.
pub const BUSY: &str = "This account is being brought up to date already.";

/// An account held for one sync: the file `syncing` in its cache folder, holding this process's
/// id, removed when it's dropped. A file left by a process that's gone is taken over.
struct Held(PathBuf);

impl Drop for Held {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn hold(dir: &Path) -> Option<Held> {
    use std::io::Write;
    let _ = std::fs::create_dir_all(dir);
    let p = dir.join("syncing");
    for _ in 0..2 {
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&p) {
            Ok(mut f) => {
                let _ = write!(f, "{}", std::process::id());
                return Some(Held(p));
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                let pid = std::fs::read_to_string(&p).ok().and_then(|s| s.trim().parse::<u32>().ok());
                if pid.is_some_and(|pid| Path::new(&format!("/proc/{pid}")).exists()) {
                    return None;
                }
                let _ = std::fs::remove_file(&p);
            }
            Err(_) => return None,
        }
    }
    None
}

/// The account's password or token; a token the server turned down is asked for again once.
pub fn connect(acct: &Account) -> Result<(Imap, Credential), String> {
    let cred = acct.credential()?;
    match Imap::connect(&acct.imap, &cred) {
        Err(e) if matches!(cred, Credential::Token { .. }) && e.contains("sign-in") => {
            acct.forget_token();
            let cred = acct.credential()?;
            Ok((Imap::connect(&acct.imap, &cred)?, cred))
        }
        r => r.map(|i| (i, cred)),
    }
}

/// Where archived mail goes: Gmail's All Mail, else the Archive folder (made when there's none).
pub fn archive_dest(acct: &Account, cache: &Cache) -> String {
    let role = if acct.is_gmail() { Role::All } else { Role::Archive };
    cache.by_role(role).map(|i| cache.folders[i].folder.name.clone()).unwrap_or_else(|| if acct.is_gmail() { "[Gmail]/All Mail".into() } else { "Archive".into() })
}

/// What deleting messages in `folder` does: moves them to the Trash, or in the Trash (or with
/// no Trash) deletes them for good.
pub fn delete_action(cache: &Cache, folder: &str, uids: Vec<u32>) -> Action {
    match cache.by_role(Role::Trash).map(|i| cache.folders[i].folder.name.clone()) {
        Some(t) if t != folder => Action::Move { folder: folder.to_string(), uids, dest: t },
        _ => Action::Delete { folder: folder.to_string(), uids },
    }
}

/// Take the changes made here to the server. Those the server turns down (the message is gone)
/// are dropped; the rest stay for next time when the connection fails.
fn replay(imap: &mut Imap, cache: &Cache, problems: &mut Vec<String>) -> Result<(), String> {
    let list = cache.pending();
    let mut open = String::new();
    for a in &list {
        let folder = match a {
            Action::Flag { folder, .. } | Action::Move { folder, .. } | Action::Delete { folder, .. } => folder,
        };
        if *folder != open {
            if let Err(e) = imap.select(folder, false) {
                problems.push(format!("{folder}: {e}"));
                cache.done_pending(a).map_err(|e| e.to_string())?;
                continue;
            }
            open = folder.clone();
        }
        let done = match a {
            Action::Flag { uids, flag, on, .. } => imap.store(uids, *on, &[flag]),
            Action::Move { uids, dest, .. } => imap.move_to(uids, dest).or_else(|e| {
                if e.contains("TRYCREATE") || e.to_ascii_lowercase().contains("exist") {
                    imap.create(dest)?;
                    imap.move_to(uids, dest)
                } else {
                    Err(e)
                }
            }),
            Action::Delete { uids, .. } => imap.expunge(uids),
        };
        if let Err(e) = done {
            problems.push(e);
        }
        cache.done_pending(a).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Bring one folder up to date. `first`: how many of its newest messages to fetch the first
/// time. Gives the new messages.
pub fn sync_folder(imap: &mut Imap, cache: &mut Cache, i: usize, first: usize) -> Result<Vec<Summary>, String> {
    let name = cache.folders[i].folder.name.clone();
    let sel = imap.select(&name, true)?;
    if sel.uidvalidity != cache.folders[i].uidvalidity {
        cache.clear_folder(i);
        cache.folders[i].uidvalidity = sel.uidvalidity;
    }
    // Copies shown before the server had them: the server's own come down below.
    let local: Vec<u32> = cache.folders[i].messages.iter().map(|m| m.uid).filter(|u| *u >= crate::cache::LOCAL_UID).collect();
    cache.drop_messages(i, &local);
    let known: Vec<u32> = cache.folders[i].messages.iter().map(|m| m.uid).collect();
    if sel.exists == 0 {
        cache.drop_messages(i, &known);
        cache.folders[i].uidnext = sel.uidnext;
        cache.save_folder(i).map_err(|e| e.to_string())?;
        return Ok(Vec::new());
    }
    // Flags of what's kept, and what's gone.
    if let Some(&low) = known.first() {
        let now = imap.fetch(&format!("{low}:*"), "(UID FLAGS)")?;
        let gone: Vec<u32> = known.iter().copied().filter(|u| !now.iter().any(|f| f.uid == *u)).collect();
        for f in &now {
            if let Some(m) = cache.folders[i].messages.iter_mut().find(|m| m.uid == f.uid) {
                m.flags = f.flags.clone();
            }
        }
        cache.drop_messages(i, &gone);
    }
    let max = known.last().copied().unwrap_or(0);
    let mut new: Vec<u32> = if max == 0 { imap.search("ALL")? } else { imap.search(&format!("UID {}:*", max + 1))?.into_iter().filter(|u| *u > max).collect() };
    if max == 0 && new.len() > first {
        new = new.split_off(new.len() - first);
    }
    let mut got = Vec::new();
    for chunk in new.chunks(BATCH) {
        for f in imap.fetch(&crate::imap::uid_set(chunk), "(UID FLAGS RFC822.SIZE BODY.PEEK[])")? {
            if let Some(body) = &f.body {
                got.push(cache.put(i, f.uid, f.flags.clone(), body).map_err(|e| e.to_string())?);
            }
        }
        cache.save_folder(i).map_err(|e| e.to_string())?;
    }
    cache.folders[i].uidnext = sel.uidnext;
    cache.save_folder(i).map_err(|e| e.to_string())?;
    Ok(got)
}

/// Take the changes made here to the server now, without a whole sync. Gives what the server
/// turned down.
pub fn push(acct: &Account, cache: &Cache) -> Result<Vec<String>, String> {
    if cache.pending().is_empty() {
        return Ok(Vec::new());
    }
    // A sync under way takes the changes up itself.
    let Some(_held) = hold(&cache.dir) else { return Ok(Vec::new()) };
    let (mut imap, _) = connect(acct)?;
    let mut problems = Vec::new();
    replay(&mut imap, cache, &mut problems)?;
    imap.logout();
    Ok(problems)
}

/// Folders worth keeping: not Gmail's views of other folders, and only those that hold mail.
fn kept(role: Role, selectable: bool) -> bool {
    selectable && role != Role::All && role != Role::Flagged
}

/// Sync an account: changes up, the folder list, every folder's new mail down, the outbox sent.
/// `say` is told what's being done.
pub fn sync(acct: &Account, cache: &mut Cache, first: usize, say: &dyn Fn(String)) -> Result<Report, String> {
    let _held = hold(&cache.dir).ok_or(BUSY)?;
    say(format!("Connecting to {}…", acct.imap.host));
    let (imap, cred) = connect(acct)?;
    sync_with(acct, imap, &cred, cache, first, say)
}

/// Sync over a connection made with `cred`.
pub fn sync_with(acct: &Account, mut imap: Imap, cred: &Credential, cache: &mut Cache, first: usize, say: &dyn Fn(String)) -> Result<Report, String> {
    let mut report = Report::default();
    replay(&mut imap, cache, &mut report.problems)?;
    let list = imap.list()?;
    let mut folders: Vec<Kept> = Vec::new();
    for f in list {
        match cache.find(&f.name) {
            Some(i) => {
                let mut k = cache.folders[i].clone();
                k.folder = f;
                folders.push(k);
            }
            None => folders.push(Kept { folder: f, ..Default::default() }),
        }
    }
    // Inbox first, then the special folders, then the rest by name.
    folders.sort_by_key(|k| (k.folder.role, k.folder.name.to_lowercase()));
    for k in &cache.folders {
        if !folders.iter().any(|f| f.folder.name == k.folder.name) {
            let _ = std::fs::remove_dir_all(cache.folder_dir(&k.folder.name));
        }
    }
    cache.folders = folders;
    cache.save_folders().map_err(|e| e.to_string())?;
    for i in 0..cache.folders.len() {
        let f = cache.folders[i].folder.clone();
        if !kept(f.role, f.selectable()) {
            continue;
        }
        say(format!("Checking {}…", f.shown()));
        match sync_folder(&mut imap, cache, i, first) {
            Ok(got) if f.role == Role::Inbox => report.new_mail.extend(got.into_iter().filter(|m| !m.seen())),
            Ok(_) => {}
            Err(e) => report.problems.push(format!("{}: {e}", f.shown())),
        }
    }
    for (path, from, to, body) in cache.outbox() {
        say("Sending…".into());
        match deliver(acct, cred, cache, Some(&mut imap), &from, &to, &body) {
            Ok(()) => {
                Cache::outbox_done(&path);
                report.sent += 1;
            }
            Err(e) => report.problems.push(e),
        }
    }
    imap.logout();
    // Changes made while this ran are shown on the mail just brought down.
    for a in cache.pending() {
        let _ = cache.apply_here(&a);
    }
    Ok(report)
}

/// Send over SMTP, then file a copy in Sent when the server doesn't do that itself.
fn deliver(acct: &Account, cred: &Credential, cache: &Cache, imap: Option<&mut Imap>, from: &str, to: &[String], body: &[u8]) -> Result<(), String> {
    crate::smtp::send(&acct.smtp, cred, from, to, body)?;
    if acct.server_files_sent() {
        return Ok(());
    }
    let Some(sent) = cache.by_role(Role::Sent).map(|i| cache.folders[i].folder.name.clone()) else { return Ok(()) };
    // A copy that couldn't be filed isn't worth failing a message that went.
    match imap {
        Some(i) => {
            let _ = i.append(&sent, &["\\Seen"], body);
        }
        None => {
            if let Ok(mut i) = Imap::connect(&acct.imap, cred) {
                let _ = i.append(&sent, &["\\Seen"], body);
                i.logout();
            }
        }
    }
    Ok(())
}

/// Send a message now. When it can't reach the server, it's kept in the outbox to go with the
/// next sync, and the error says so.
pub fn send(acct: &Account, cache: &Cache, to: &[String], body: &[u8]) -> Result<(), String> {
    send_with(acct, &acct.credential()?, cache, to, body)
}

pub fn send_with(acct: &Account, cred: &Credential, cache: &Cache, to: &[String], body: &[u8]) -> Result<(), String> {
    match deliver(acct, cred, cache, None, &acct.email, to, body) {
        Ok(()) => Ok(()),
        Err(e) if e.starts_with("Couldn't reach") || e.starts_with("Couldn't find") => {
            cache.outbox_put(&acct.email, to, body).map_err(|e| e.to_string())?;
            Err("Rivet Mail couldn't reach the mail server, so the message waits in the Outbox and goes at the next sync.".into())
        }
        Err(e) => Err(e),
    }
}

/// Wait on the inbox for new mail until `stop`, calling `changed` when something arrives. Uses
/// IDLE, renewed every 9 minutes (servers drop it after 29); a server without it is asked every
/// 2 minutes. Gives an error when the connection fails, for the caller to try again later.
pub fn watch(acct: &Account, stop: &AtomicBool, changed: impl FnMut()) -> Result<(), String> {
    watch_with(connect(acct)?.0, stop, changed)
}

pub fn watch_with(mut imap: Imap, stop: &AtomicBool, mut changed: impl FnMut()) -> Result<(), String> {
    let mut last = imap.select("INBOX", true)?;
    while !stop.load(Ordering::Relaxed) {
        if imap.can_idle() {
            if imap.idle(Duration::from_secs(9 * 60), stop)? {
                changed();
            }
        } else {
            for _ in 0..240 {
                if stop.load(Ordering::Relaxed) {
                    return Ok(());
                }
                std::thread::sleep(Duration::from_millis(500));
            }
            let now = imap.select("INBOX", true)?;
            if now != last {
                changed();
            }
            last = now;
        }
    }
    imap.logout();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_sync_of_an_account_at_a_time() {
        let dir = std::env::temp_dir().join(format!("rivet-mail-hold-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let first = hold(&dir).expect("free at first");
        assert!(hold(&dir).is_none(), "held while the first is");
        drop(first);
        assert!(!dir.join("syncing").exists());
        // Left behind by a process that's gone: taken over.
        std::fs::write(dir.join("syncing"), "4194304999").unwrap();
        assert!(hold(&dir).is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
