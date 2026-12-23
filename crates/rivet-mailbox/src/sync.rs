//! Keeping the cache in step with the server: changes made here go up first, then each folder's
//! new messages come down, flags are brought up to date and messages gone from the server are
//! dropped. Mail waiting in the outbox is sent. `watch` waits on the inbox for new mail (IDLE).
//!
//! One sync of an account runs at a time, whichever program starts it (the window, `rivet-mail
//! sync`, Rivet Shell's plugin): the others are told [`BUSY`].

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use rivet_accounts::{Error, ErrorKind};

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
pub fn connect(acct: &Account) -> Result<(Imap, Credential), Error> {
    let cred = acct.credential()?;
    match Imap::connect(&acct.imap, &cred) {
        Err(e) if matches!(cred, Credential::Token { .. }) && e.kind == ErrorKind::Refused => {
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
        _ => Action::Delete { folder: folder.to_string(), uids, uidvalidity: cache.find(folder).map(|i| cache.folders[i].uidvalidity).unwrap_or(0) },
    }
}

/// Take the changes made here to the server. Those the server turns down (the message is gone)
/// are dropped; the rest stay for next time when the connection fails.
fn replay(imap: &mut Imap, cache: &Cache, problems: &mut Vec<String>) -> Result<(), String> {
    let list = cache.pending();
    let (mut open, mut validity) = (String::new(), 0);
    for a in &list {
        let folder = match a {
            Action::Flag { folder, .. } | Action::Move { folder, .. } | Action::Delete { folder, .. } => folder,
        };
        if *folder != open {
            match imap.select(folder, false) {
                Ok(sel) => validity = sel.uidvalidity,
                Err(e) => {
                    problems.push(format!("{folder}: {e}"));
                    cache.done_pending(a).map_err(|e| e.to_string())?;
                    continue;
                }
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
            Action::Delete { uids, uidvalidity, .. } if *uidvalidity == 0 || *uidvalidity == validity => imap.expunge(uids),
            Action::Delete { .. } => Ok(()),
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

/// Drafts go up one program thread at a time, and the drafts gone from the server are looked
/// for only between uploads, so a draft is never taken for gone while its new copy goes up.
static DRAFTS: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn drafts_held() -> std::sync::MutexGuard<'static, ()> {
    DRAFTS.lock().unwrap_or_else(|e| e.into_inner())
}

/// The account's Drafts folder: the one the server marks \Drafts (SPECIAL-USE), else the one
/// named Drafts, else a Drafts folder made for it.
pub fn drafts_folder(imap: &mut Imap, cache: &Cache) -> Result<String, String> {
    if let Some(i) = cache.by_role(Role::Drafts) {
        return Ok(cache.folders[i].folder.name.clone());
    }
    if let Some(f) = imap.list()?.into_iter().find(|f| f.role == Role::Drafts && f.selectable()) {
        return Ok(f.name);
    }
    imap.create("Drafts")?;
    Ok("Drafts".into())
}

/// Put the drafts written here that the server hasn't had into its Drafts folder: each new
/// version is added, then the one before it deleted, so the folder has one copy of each.
/// Gives how many went up.
pub fn put_drafts(acct: &Account, cache: &Cache) -> Result<usize, Error> {
    if cache.drafts_to_put().is_empty() {
        return Ok(0);
    }
    let (mut imap, _) = connect(acct)?;
    let n = put_drafts_with(&mut imap, cache)?;
    imap.logout();
    Ok(n)
}

pub fn put_drafts_with(imap: &mut Imap, cache: &Cache) -> Result<usize, String> {
    let _held = drafts_held();
    let ids = cache.drafts_to_put();
    if ids.is_empty() {
        return Ok(0);
    }
    let folder = drafts_folder(imap, cache)?;
    for id in &ids {
        put_draft(imap, cache, &folder, id)?;
    }
    Ok(ids.len())
}

fn put_draft(imap: &mut Imap, cache: &Cache, folder: &str, id: &str) -> Result<(), String> {
    let Some(raw) = cache.draft_raw(id) else { return Ok(()) };
    let message_id = crate::mime::parse(&raw).message_id;
    let before = cache.draft_on_server(id);
    let mut bytes = format!("{}: {id}\r\n", crate::cache::DRAFT_ID).into_bytes();
    bytes.extend_from_slice(&raw);
    let appended = imap.append(folder, &["\\Draft", "\\Seen"], &bytes)?;
    let sel = imap.select(folder, false)?;
    let uid = match appended {
        Some((_, uid)) => uid,
        None => imap.search(&format!("HEADER Message-ID {}", crate::imap::quote(&message_id)))?.last().copied().ok_or("The server didn't keep the draft.")?,
    };
    let on = crate::cache::OnServer { folder: folder.to_string(), uidvalidity: sel.uidvalidity, uid, message_id };
    if let Some(old) = before.filter(|o| o.folder == on.folder && o.uidvalidity == on.uidvalidity && o.uid != on.uid) {
        imap.expunge(&[old.uid])?;
    }
    cache.set_draft_on_server(id, &on).map_err(|e| e.to_string())?;
    // Sent or discarded while it went up: its new copy goes too.
    if cache.draft_raw(id).is_none() {
        cache.forget_on_server(id);
        imap.expunge(&[on.uid])?;
    }
    Ok(())
}

/// After a sync of the Drafts folder: drafts here whose copy there is gone, and that haven't
/// changed since it went up, were sent or deleted elsewhere (another computer, the provider's
/// web mail), so they're forgotten here too. A draft changed here since goes up again instead.
/// When the folder holds more than the `first` messages a sync keeps, only those kept count.
fn forget_gone_drafts(cache: &Cache, first: usize) {
    let _held = drafts_held();
    let Some(k) = cache.by_role(Role::Drafts).map(|i| &cache.folders[i]) else { return };
    let oldest = if k.messages.len() < first { 0 } else { k.messages.first().map_or(0, |m| m.uid) };
    for (id, _, _) in cache.drafts() {
        let Some(on) = cache.draft_on_server(&id) else { continue };
        let Some(raw) = cache.draft_raw(&id) else { continue };
        let gone = on.folder == k.folder.name && on.uidvalidity == k.uidvalidity && on.uid < k.uidnext && on.uid >= oldest && !k.messages.iter().any(|m| m.uid == on.uid);
        if gone && crate::mime::parse(&raw).message_id == on.message_id {
            cache.forget_on_server(&id);
            let _ = cache.drop_draft(&id);
        } else if gone {
            cache.forget_on_server(&id);
        }
    }
}

/// Take the changes made here to the server now, without a whole sync. Gives what the server
/// turned down.
pub fn push(acct: &Account, cache: &Cache) -> Result<Vec<String>, Error> {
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
pub fn sync(acct: &Account, cache: &mut Cache, first: usize, say: &dyn Fn(String)) -> Result<Report, Error> {
    let _held = hold(&cache.dir).ok_or(BUSY)?;
    say(format!("Connecting to {}…", acct.imap.host));
    let (imap, cred) = connect(acct)?;
    Ok(sync_with(acct, imap, &cred, cache, first, say)?)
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
    // Drafts written while the server couldn't be reached go up first, so the Drafts folder
    // comes down with them.
    if let Err(e) = put_drafts_with(&mut imap, cache) {
        report.problems.push(format!("Drafts: {e}"));
    }
    let mut drafts_synced = false;
    for i in 0..cache.folders.len() {
        let f = cache.folders[i].folder.clone();
        if !kept(f.role, f.selectable()) {
            continue;
        }
        say(format!("Checking {}…", f.shown()));
        match sync_folder(&mut imap, cache, i, first) {
            Ok(got) if f.role == Role::Inbox => report.new_mail.extend(got.into_iter().filter(|m| !m.seen())),
            Ok(_) => drafts_synced |= f.role == Role::Drafts,
            Err(e) => report.problems.push(format!("{}: {e}", f.shown())),
        }
    }
    if drafts_synced {
        forget_gone_drafts(cache, first);
    }
    for (path, from, to, body) in cache.outbox() {
        say("Sending…".into());
        match deliver(acct, cred, cache, Some(&mut imap), &from, &to, &body) {
            Ok(()) => {
                Cache::outbox_done(&path);
                report.sent += 1;
            }
            Err(e) => report.problems.push(e.message),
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
fn deliver(acct: &Account, cred: &Credential, cache: &Cache, imap: Option<&mut Imap>, from: &str, to: &[String], body: &[u8]) -> Result<(), Error> {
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
pub fn send(acct: &Account, cache: &Cache, to: &[String], body: &[u8]) -> Result<(), Error> {
    send_with(acct, &acct.credential()?, cache, to, body)
}

pub fn send_with(acct: &Account, cred: &Credential, cache: &Cache, to: &[String], body: &[u8]) -> Result<(), Error> {
    match deliver(acct, cred, cache, None, &acct.email, to, body) {
        Ok(()) => Ok(()),
        Err(e) if e.message.starts_with("Couldn't reach") || e.message.starts_with("Couldn't find") => {
            cache.outbox_put(&acct.email, to, body).map_err(|e| e.to_string())?;
            Err("Rivet Mail couldn't reach the mail server, so the message waits in the Outbox and goes at the next sync.".into())
        }
        Err(e) => Err(e),
    }
}

/// Wait on the inbox for new mail until `stop`, calling `changed` when something arrives. Uses
/// IDLE, renewed every 9 minutes (servers drop it after 29); a server without it is asked every
/// 2 minutes. Gives an error when the connection fails, for the caller to try again later.
pub fn watch(acct: &Account, stop: &AtomicBool, changed: impl FnMut()) -> Result<(), Error> {
    Ok(watch_with(connect(acct)?.0, stop, changed)?)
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
