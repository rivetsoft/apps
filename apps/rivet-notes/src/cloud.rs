//! Syncing vaults with Burrow Bubble, for each vault whose switch is on in Preferences. While the
//! window is open, every few seconds and soon after a save, each such vault sends what changed
//! in its folder since the last pass and takes what changed on other devices.
//!
//! What was last synced is the vault's journal, in .rivet/sync.json (a folder Notes and the
//! server leave out): for each file, the server's version and the bytes' fingerprint. A note
//! changed both here and elsewhere is merged by the server whenever nothing would be lost (the
//! rules are `rivet-merge`'s); when the same lines changed two ways both copies are kept: the server's stays as the note and this one's is saved beside
//! it as "Note (conflict, Laptop, 2026-12-01).md". A file removed on another device goes to this
//! computer's Trash. Nothing is ever lost silently. A vault whose switch has never been on has no
//! journal and nothing here touches it.
//!
//! A vault someone shares with this person syncs the same way, through the share. When it's
//! shared to read, nothing here is sent: a note changed here is kept beside the server's as a
//! conflict copy, on this computer only. When the share ends, sync stops and every file stays.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use burrow_bubble_client::Server;
use rivet_i18n::t;
use serde_json::{Value, json};

/// How often an open window looks for changes.
const EVERY: Duration = Duration::from_secs(5);

#[derive(Clone, Debug, Default, PartialEq)]
struct Entry {
    version: i64,
    fp: String,
    mtime: u128,
    size: u64,
}

#[derive(Clone, Debug, Default)]
pub struct Journal {
    pub on: bool,
    pub server: String,
    pub vault: String,
    /// For a vault shared with this person: the share's id, who shared it, and whether it's
    /// shared to read only, as the server last said.
    pub share: Option<String>,
    pub by: String,
    pub read_only: bool,
    /// The share ended: sync stopped, and the notes stay here.
    pub ended: bool,
    version: i64,
    files: BTreeMap<String, Entry>,
    /// For each file the server has: the device that last changed it there and when (seconds),
    /// as the server said, so a conflict can say whose text the note holds.
    pub from: BTreeMap<String, (String, i64)>,
}

fn journal_path(root: &Path) -> PathBuf {
    root.join(".rivet/sync.json")
}

pub fn journal(root: &Path) -> Option<Journal> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(journal_path(root)).ok()?).ok()?;
    let files = v["files"].as_object().into_iter().flatten().filter_map(|(p, e)| Some((p.clone(), Entry { version: e[0].as_i64()?, fp: e[1].as_str()?.into(), mtime: e[2].as_str()?.parse().ok()?, size: e[3].as_u64()? }))).collect();
    Some(Journal {
        on: v["on"].as_bool().unwrap_or(false),
        server: v["server"].as_str()?.into(),
        vault: v["vault"].as_str()?.into(),
        share: v["share"].as_str().map(String::from),
        by: v["by"].as_str().unwrap_or_default().into(),
        read_only: v["read_only"].as_bool().unwrap_or(false),
        ended: v["ended"].as_bool().unwrap_or(false),
        version: v["version"].as_i64().unwrap_or(0),
        files,
        from: v["from"].as_object().into_iter().flatten().filter_map(|(p, e)| Some((p.clone(), (e[0].as_str()?.to_string(), e[1].as_i64()?)))).collect(),
    })
}

fn save_journal(root: &Path, j: &Journal) -> Result<(), String> {
    let files: serde_json::Map<String, Value> = j.files.iter().map(|(p, e)| (p.clone(), json!([e.version, e.fp, e.mtime.to_string(), e.size]))).collect();
    let text = json!({ "on": j.on, "server": j.server, "vault": j.vault, "share": j.share, "by": j.by, "read_only": j.read_only, "ended": j.ended, "version": j.version, "files": files, "from": j.from }).to_string();
    let p = journal_path(root);
    std::fs::create_dir_all(p.parent().expect("a folder")).map_err(|e| e.to_string())?;
    let tmp = p.with_extension("tmp");
    std::fs::write(&tmp, text).and_then(|_| std::fs::rename(&tmp, &p)).map_err(|e| t!("sync-keep-failed", error = e.to_string()))
}

/// Whether this vault syncs.
pub fn is_on(root: &Path) -> bool {
    journal(root).is_some_and(|j| j.on)
}

/// The vaults a pass syncs: each whose own switch is on, while the app's switch is.
fn to_sync(all: bool, vaults: Vec<PathBuf>) -> Vec<PathBuf> {
    if !all {
        return Vec::new();
    }
    vaults.into_iter().filter(|v| is_on(v)).collect()
}

/// Turns sync on for a vault: the server gets a vault of the same name (or this one joins the
/// one already there), and the next pass sends and takes everything.
pub fn turn_on(root: &Path, server: &Server) -> Result<String, String> {
    // Riveting's memory folder would land on the server as an ordinary vault named after it, a
    // copy the Rivets there never read and AI access treats like any vault. The memories reach
    // the server with the Rivets.
    if crate::vault::is_local_rivet_memories(root) {
        return Err(t!("sync-memories-refused").into());
    }
    if let Some(mut j) = journal(root).filter(|j| j.share.is_some() && server.same(&j.server)) {
        j.on = true;
        save_journal(root, &j)?;
        return Ok(t!("sync-on-again", name = j.vault.as_str()));
    }
    let name = root.file_name().map(|n| n.to_string_lossy().into_owned()).filter(|n| !n.starts_with('.')).ok_or(t!("sync-bad-folder"))?;
    server.call("POST", "/api/v1/notes", Some(json!({ "name": name })))?;
    let mut j = journal(root).filter(|j| server.same(&j.server) && j.vault == name).unwrap_or_default();
    (j.on, j.server, j.vault) = (true, server.url.clone(), name.clone());
    save_journal(root, &j)?;
    Ok(t!("sync-on", name = name.as_str()))
}

/// Makes Notes' folder for the Rivet memories on a server and turns its sync on, so the next pass
/// takes every memory. The vault is there on the server while the Rivets run there.
pub fn join_memories(root: &Path, server: &str) -> Result<(), String> {
    std::fs::create_dir_all(root).map_err(|e| t!("sync-folder-failed", name = crate::vault::RIVET_MEMORIES, error = e.to_string()))?;
    let mut j = journal(root).filter(|j| j.server == server && j.vault == crate::vault::RIVET_MEMORIES).unwrap_or_default();
    (j.on, j.server, j.vault) = (true, server.to_string(), crate::vault::RIVET_MEMORIES.to_string());
    save_journal(root, &j)
}

/// Where the person's Rivets run, as a look at the server found it: Some(None) when this computer
/// isn't paired, None when the server couldn't be reached.
type RivetsLook = Option<Option<(bool, String)>>;

/// Whether the person's Rivets run on the server: it lists Rivet memories only then.
fn rivets_there(server: &Server) -> Result<bool, String> {
    let got = server.call("GET", "/api/v1/notes", None)?;
    Ok(got["vaults"].as_array().into_iter().flatten().any(|v| v["memories"].as_bool() == Some(true)))
}

/// A vault shared with this person, as the server lists it.
#[derive(Clone, Debug, PartialEq)]
pub struct SharedVault {
    pub share: String,
    pub name: String,
    pub by: String,
    pub read_only: bool,
}

/// The vaults shared with this person.
pub fn shared(server: &Server) -> Result<Vec<SharedVault>, String> {
    let got = server.call("GET", "/api/v1/notes", None)?;
    Ok(got["shared"].as_array().into_iter().flatten().filter_map(|v| Some(SharedVault { share: v["share"].as_str()?.into(), name: v["name"].as_str()?.into(), by: v["by"].as_str()?.into(), read_only: v["access"].as_str() != Some("edit") })).collect())
}

/// Where a shared vault goes on this computer: a folder named for it in Notes' own data, beside
/// any others of the same name.
pub fn shared_home(v: &SharedVault) -> PathBuf {
    let dir = rivet_xdg::places::data_home().join("rivet-notes/shared");
    let name = v.name.replace(['/', '\\'], "-");
    let mut p = dir.join(&name);
    let mut n = 2;
    while p.exists() && journal(&p).is_none_or(|j| j.share.as_deref() != Some(&v.share)) {
        p = dir.join(format!("{name} ({n})"));
        n += 1;
    }
    p
}

/// Adds a vault shared with this person: a folder for it and its journal, so the next pass
/// takes every note.
pub fn add_shared(root: &Path, v: &SharedVault, server: &Server) -> Result<String, String> {
    std::fs::create_dir_all(root).map_err(|e| t!("sync-folder-failed", name = v.name.as_str(), error = e.to_string()))?;
    let mut j = journal(root).unwrap_or_default();
    (j.on, j.server, j.vault, j.share, j.by, j.read_only, j.ended) = (true, server.url.clone(), v.name.clone(), Some(v.share.clone()), v.by.clone(), v.read_only, false);
    save_journal(root, &j)?;
    Ok(t!("sync-shared-added", name = v.name.as_str(), by = v.by.as_str()))
}

/// Turns sync off. Every file stays here and on the server.
pub fn turn_off(root: &Path) -> Result<(), String> {
    let Some(mut j) = journal(root) else { return Ok(()) };
    j.on = false;
    save_journal(root, &j)
}

/// A fingerprint of a file's bytes, to tell whether it changed since the last sync.
fn fingerprint(bytes: &[u8]) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in bytes {
        h = (h ^ *b as u64).wrapping_mul(0x100000001b3);
    }
    format!("{}:{h:016x}", bytes.len())
}

fn stamp(p: &Path) -> (u128, u64) {
    let m = std::fs::metadata(p).ok();
    let mtime = m.as_ref().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos());
    (mtime, m.map_or(0, |m| m.len()))
}

/// The vault's files that sync, by their place in it: everything but what starts with a dot
/// (.rivet, .git, .obsidian) and Notes' own files on their way to being saved. A folder that
/// can't be read is an error, never an empty folder, so its files aren't deleted on the server.
fn files(root: &Path) -> Result<BTreeMap<String, PathBuf>, String> {
    let mut out = BTreeMap::new();
    let mut dirs = vec![root.to_path_buf()];
    while let Some(d) = dirs.pop() {
        let unread = |e: std::io::Error| t!("sync-read-failed", path = d.display().to_string(), error = e.to_string());
        for e in std::fs::read_dir(&d).map_err(unread)? {
            let e = e.map_err(unread)?;
            let name = e.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') || name.ends_with(".rivet-tmp") {
                continue;
            }
            let kind = e.file_type().map_err(unread)?;
            if kind.is_dir() {
                dirs.push(e.path());
            } else if kind.is_file()
                && let Some(rel) = e.path().strip_prefix(root).ok().and_then(|r| r.to_str()).map(|r| r.replace('\\', "/"))
                && rel.len() <= 1024
            {
                out.insert(rel, e.path());
            }
        }
    }
    Ok(out)
}

fn enc(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// Where this device's copy goes when both changed: beside the note, named for the device and
/// the day.
fn conflict_path(rel: &str, device: &str, taken: &dyn Fn(&str) -> bool) -> String {
    rivet_merge::copy::name(rel, device, &chrono::Local::now().format("%Y-%m-%d").to_string(), taken) // check-app: allow (ISO 8601, as the files and their names have it)
}

/// What one pass did.
#[derive(Debug, Default, PartialEq)]
pub struct Pass {
    pub sent: usize,
    pub got: usize,
    /// Notes changed here and on another device that the server merged.
    pub merged: usize,
    /// The conflict copies made, by their place in the vault.
    pub conflicts: Vec<String>,
}

impl Pass {
    pub fn sentence(&self) -> String {
        let mut s = match (self.sent, self.got) {
            (0, 0) => t!("sync-up-to-date").to_string(),
            (s, 0) => t!("sync-sent", count = s),
            (0, g) => t!("sync-got", count = g),
            (s, g) => t!("sync-sent-got", sent = s, got = g),
        };
        if self.merged > 0 {
            s.push(' ');
            s.push_str(&t!("sync-merged", count = self.merged));
        }
        if !self.conflicts.is_empty() {
            s.push(' ');
            s.push_str(&t!("sync-kept-both", count = self.conflicts.len()));
        }
        s
    }
}

/// Keeps a second window off a vault that's syncing; one left by a pass that didn't finish
/// is cleared after five minutes.
struct Busy(PathBuf);

impl Busy {
    fn take(root: &Path) -> Option<Busy> {
        let p = root.join(".rivet/sync.busy");
        if std::fs::metadata(&p).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|a| a.as_secs() > 300) {
            let _ = std::fs::remove_file(&p);
        }
        let _ = std::fs::create_dir_all(root.join(".rivet"));
        std::fs::OpenOptions::new().write(true).create_new(true).open(&p).ok().map(|_| Busy(p))
    }
}

impl Drop for Busy {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// A vault's journal kept with this server's old address takes its new one, so a server that
/// moved syncs on with nothing sent again; one kept with another server is refused. The pass
/// saves it.
fn take_move(j: &mut Journal, server: &Server) -> Result<(), String> {
    if !server.same(&j.server) {
        return Err(t!("sync-other-server").into());
    }
    j.server = server.url.clone();
    Ok(())
}

/// One pass over a vault whose switch is on.
pub fn sync_vault(root: &Path, server: &Server, device: &str) -> Result<Pass, String> {
    let mut j = journal(root).filter(|j| j.on).ok_or(t!("sync-off"))?;
    take_move(&mut j, server)?;
    let Some(_busy) = Busy::take(root) else { return Ok(Pass::default()) };
    let mut pass = Pass::default();
    let r = sync_files(root, server, device, &mut j, &mut pass);
    save_journal(root, &j)?;
    r.map(|_| pass)
}

fn sync_files(root: &Path, server: &Server, device: &str, j: &mut Journal, pass: &mut Pass) -> Result<(), String> {
    let base = match &j.share {
        Some(id) => format!("/api/v1/shared-notes/{}", enc(id)),
        None => format!("/api/v1/notes/{}", enc(&j.vault)),
    };
    let here = files(root)?;
    // Each file's fingerprint now, read again only when its time or size moved.
    let mut now: HashMap<String, String> = HashMap::new();
    for (rel, p) in &here {
        let (mtime, size) = stamp(p);
        let fp = match j.files.get(rel) {
            Some(e) if e.mtime == mtime && e.size == size => e.fp.clone(),
            _ => fingerprint(&std::fs::read(p).map_err(|e| e.to_string())?),
        };
        now.insert(rel.clone(), fp);
    }
    let (status, back) = server.send("GET", &format!("{base}/changes?since={}", j.version), None)?;
    if status == 404 && j.share.is_some() {
        (j.on, j.ended) = (false, true);
        return Err(t!("sync-share-ended", name = j.vault.as_str()));
    }
    if status >= 400 {
        return Err(back["error"].as_str().map(String::from).unwrap_or_else(|| t!("sync-server-answered", status = status.to_string())));
    }
    (j.read_only, j.ended) = (back["read_only"].as_bool().unwrap_or(false), false);
    let read_only = j.read_only;
    let remote: HashMap<String, (i64, bool)> = back["files"].as_array().into_iter().flatten().filter_map(|f| Some((f["path"].as_str()?.to_string(), (f["version"].as_i64()?, f["deleted"].as_bool().unwrap_or(false))))).collect();
    for f in back["files"].as_array().into_iter().flatten() {
        let Some(path) = f["path"].as_str() else { continue };
        match (f["deleted"].as_bool().unwrap_or(false), f["device"].as_str(), f["modified"].as_i64()) {
            (false, Some(device), Some(at)) if !device.is_empty() => j.from.insert(path.to_string(), (device.to_string(), at)),
            _ => j.from.remove(path),
        };
    }
    let paths: BTreeSet<String> = here.keys().chain(j.files.keys()).chain(remote.keys()).cloned().collect();
    let file_url = |rel: &str, base_v: i64| format!("{base}/file?path={}&base={base_v}", enc(rel));
    let mut extra: Vec<String> = Vec::new();

    // Keeps the server's copy at rel and this one's as a conflict copy beside it.
    let keep_both = |rel: &str, v: i64, j: &mut Journal, pass: &mut Pass, extra: &mut Vec<String>| -> Result<(), String> {
        let path = root.join(rel);
        let tmp = root.join(".rivet/incoming");
        server.download(&format!("{base}/file?path={}", enc(rel)), &tmp)?;
        let theirs = std::fs::read(&tmp).map_err(|e| e.to_string())?;
        let mine = std::fs::read(&path).unwrap_or_default();
        if fingerprint(&theirs) != fingerprint(&mine) {
            let copy = conflict_path(rel, device, &|p| root.join(p).exists());
            std::fs::write(root.join(&copy), &mine).map_err(|e| e.to_string())?;
            pass.conflicts.push(copy.clone());
            extra.push(copy);
            pass.got += 1;
        }
        std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
        let (mtime, size) = stamp(&path);
        j.files.insert(rel.to_string(), Entry { version: v, fp: fingerprint(&theirs), mtime, size });
        Ok(())
    };
    // Takes the server's copy, unless the file here changed since the pass read it (`expect`, its
    // fingerprint then): that change is sent on the next pass instead of being written over.
    let take = |rel: &str, v: i64, expect: Option<&String>, j: &mut Journal, pass: &mut Pass| -> Result<(), String> {
        let path = root.join(rel);
        let tmp = root.join(".rivet/incoming");
        server.download(&format!("{base}/file?path={}", enc(rel)), &tmp)?;
        if std::fs::read(&path).ok().map(|b| fingerprint(&b)).as_ref() != expect {
            let _ = std::fs::remove_file(&tmp);
            return Ok(());
        }
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
        let (mtime, size) = stamp(&path);
        j.files.insert(rel.to_string(), Entry { version: v, fp: fingerprint(&std::fs::read(&path).map_err(|e| e.to_string())?), mtime, size });
        pass.got += 1;
        Ok(())
    };
    let send = |rel: &str, base_v: i64, j: &mut Journal, pass: &mut Pass, extra: &mut Vec<String>| -> Result<(), String> {
        let path = root.join(rel);
        // The time and size from before the read: a save during the upload reads as a change.
        let (mtime, size) = stamp(&path);
        let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
        let (status, answer) = server.send("PUT", &file_url(rel, base_v), Some(&bytes))?;
        match status {
            // The note changed on another device too, on other lines: the server merged both.
            200 if answer["merged"].as_bool() == Some(true) => {
                let v = answer["version"].as_i64().unwrap_or(0);
                pass.sent += 1;
                pass.merged += 1;
                if std::fs::read(&path).is_ok_and(|now| now == bytes) {
                    server.download(&format!("{base}/file?path={}", enc(rel)), &path)?;
                    let (mtime, size) = stamp(&path);
                    j.files.insert(rel.to_string(), Entry { version: v, fp: fingerprint(&std::fs::read(&path).map_err(|e| e.to_string())?), mtime, size });
                } else {
                    // Changed again during the pass: the next one merges that from the same base.
                    j.files.insert(rel.to_string(), Entry { version: base_v, fp: fingerprint(&bytes), mtime: 0, size: 0 });
                }
                Ok(())
            }
            200 => {
                j.files.insert(rel.to_string(), Entry { version: answer["version"].as_i64().unwrap_or(0), fp: fingerprint(&bytes), mtime, size });
                pass.sent += 1;
                Ok(())
            }
            409 => keep_both(rel, answer["version"].as_i64().unwrap_or(0), j, pass, extra),
            _ => Err(answer["error"].as_str().map(String::from).unwrap_or_else(|| t!("sync-server-answered", status = status.to_string()))),
        }
    };

    // One file the server refuses (too big, timed out) doesn't stop the others; the pass ends
    // with the first error, and the vault's version stays so the next pass tries again.
    let mut failed: Option<String> = None;
    for rel in &paths {
        let one = (|| -> Result<(), String> {
            let was = j.files.get(rel).cloned();
            let fp = now.get(rel);
            let mine = match (&was, fp) {
                (Some(e), Some(f)) => e.fp != *f,
                (None, Some(_)) | (Some(_), None) => true,
                (None, None) => false,
            };
            // A vault shared to read sends nothing: a note changed here is kept beside the server's
            // copy, and a file only here stays only here.
            if read_only && mine {
                match remote.get(rel).copied().or_else(|| was.as_ref().filter(|e| e.version > 0).map(|e| (e.version, false))) {
                    Some((v, false)) => {
                        if let Some(f) = fp {
                            let copy = conflict_path(rel, device, &|p| root.join(p).exists());
                            std::fs::rename(root.join(rel), root.join(&copy)).map_err(|e| e.to_string())?;
                            let (mtime, size) = stamp(&root.join(&copy));
                            j.files.insert(copy.clone(), Entry { version: 0, fp: f.clone(), mtime, size });
                            pass.conflicts.push(copy);
                        }
                        take(rel, v, None, j, pass)?;
                    }
                    Some((_, true)) => {
                        j.files.remove(rel);
                    }
                    None => {}
                }
                return Ok(());
            }
            let theirs = remote.get(rel).copied().filter(|(v, _)| was.as_ref().is_none_or(|e| e.version != *v));
            match (mine, theirs, fp.is_some()) {
                (false, None, _) => {}
                (false, Some((_, true)), here) => {
                    if here {
                        rivet_xdg::trash::trash(&root.join(rel)).map_err(|e| t!("sync-trash-failed", path = rel.as_str(), error = e.to_string()))?;
                        pass.got += 1;
                    }
                    j.files.remove(rel);
                }
                (false, Some((v, false)), _) => take(rel, v, fp, j, pass)?,
                (true, None, true) => send(rel, was.as_ref().map_or(0, |e| e.version), j, pass, &mut extra)?,
                (true, None, false) => {
                    let Some(e) = was else { return Ok(()) };
                    let (status, answer) = server.send("DELETE", &file_url(rel, e.version), None)?;
                    match status {
                        200 | 404 => {
                            j.files.remove(rel);
                            pass.sent += 1;
                        }
                        // Changed on another device since: the edit wins, and comes back.
                        409 => take(rel, answer["version"].as_i64().unwrap_or(0), None, j, pass)?,
                        s => return Err(answer["error"].as_str().map(String::from).unwrap_or_else(|| t!("sync-server-answered", status = s.to_string()))),
                    }
                }
                // Removed elsewhere and changed here: the edit wins.
                (true, Some((_, true)), true) => send(rel, 0, j, pass, &mut extra)?,
                (true, Some((_, true)), false) => {
                    j.files.remove(rel);
                }
                // Removed here and changed elsewhere: the edit wins.
                (true, Some((v, false)), false) => take(rel, v, None, j, pass)?,
                // Changed on both: the server merges them, or both copies are kept.
                (true, Some((_, false)), true) => send(rel, was.as_ref().map_or(0, |e| e.version), j, pass, &mut extra)?,
            }
            Ok(())
        })();
        if let Err(e) = one {
            failed.get_or_insert(e);
        }
    }
    // Conflict copies go to the server too, so every device sees them.
    for rel in extra {
        match send(&rel, 0, j, pass, &mut Vec::new()) {
            Ok(()) => pass.sent -= 1,
            Err(e) => {
                failed.get_or_insert(e);
            }
        }
    }
    if let Some(e) = failed {
        return Err(e);
    }
    j.version = back["version"].as_i64().unwrap_or(j.version);
    Ok(())
}

/// The vaults whose last pass kept both versions of a note, and when that pass was.
pub type Kept = Arc<Mutex<HashMap<PathBuf, SystemTime>>>;

/// What each vault's last pass said, and when.
pub type Last = Arc<Mutex<HashMap<PathBuf, (SystemTime, Result<String, String>)>>>;

/// How many files changed here since the last pass, to be sent on the next. A vault shared to
/// read sends nothing, so nothing waits.
pub fn waiting(root: &Path) -> usize {
    let Some(j) = journal(root).filter(|j| j.on && !j.read_only && !j.ended) else { return 0 };
    let Ok(here) = files(root) else { return 0 };
    let changed = here.iter().filter(|(rel, p)| match j.files.get(*rel) {
        None => true,
        Some(e) if (e.mtime, e.size) == stamp(p) => false,
        Some(e) => std::fs::read(p).map_or(true, |b| fingerprint(&b) != e.fp),
    });
    changed.count() + j.files.keys().filter(|k| !here.contains_key(*k)).count()
}

/// For the status icon, per vault: when the pass under way started, when one last worked,
/// and how many changes wait.
#[derive(Clone, Default)]
pub struct Progress {
    pub since: Option<SystemTime>,
    pub synced: Option<SystemTime>,
    pub waiting: usize,
}

/// Syncs every vault whose switch is on, every few seconds and soon after `kick`, while the
/// window is open.
pub struct Syncer {
    pub last: Last,
    pub kept: Kept,
    pub progress: Arc<Mutex<HashMap<PathBuf, Progress>>>,
    kick: Sender<()>,
}

impl Syncer {
    pub fn start(on_change: impl Fn() + Send + 'static, ai: burrow_bubble_client::ai::Shared) -> Syncer {
        let (kick, rx): (Sender<()>, Receiver<()>) = channel();
        let last: Last = Arc::default();
        let shared = last.clone();
        let kept: Kept = Arc::default();
        let kept_here = kept.clone();
        let progress: Arc<Mutex<HashMap<PathBuf, Progress>>> = Arc::default();
        let pr = progress.clone();
        std::thread::Builder::new()
            .name("notes-sync".into())
            .spawn(move || {
                loop {
                    // The app's switch (Burrow Bubble's, so Rivet Manager can turn it) over each vault's.
                    let all = burrow_bubble_client::apps::claim(burrow_bubble_client::apps::NOTES.id, true);
                    let vaults = to_sync(all, crate::settings::Settings::load().vaults);
                    if !vaults.is_empty() {
                        let mut said: Result<String, String> = Ok(t!("sync-synced-vaults", count = vaults.len()));
                        let server = Server::saved();
                        let device = server.as_ref().map(|s| s.device_name.clone()).filter(|d| !d.is_empty()).unwrap_or_else(|| "this computer".into());
                        for v in vaults {
                            pr.lock().unwrap_or_else(|e| e.into_inner()).entry(v.clone()).or_default().since = Some(SystemTime::now());
                            let pass = match &server {
                                Some(s) => sync_vault(&v, s, &device),
                                None => Err(t!("sync-not-paired").into()),
                            };
                            let changed = pass.as_ref().is_ok_and(|p| *p != Pass::default());
                            let both = pass.as_ref().is_ok_and(|p| !p.conflicts.is_empty());
                            let r = pass.map(|p| p.sentence());
                            let left = waiting(&v);
                            {
                                let mut g = pr.lock().unwrap_or_else(|e| e.into_inner());
                                let p = g.entry(v.clone()).or_default();
                                p.since = None;
                                p.waiting = left;
                                if r.is_ok() {
                                    p.synced = Some(SystemTime::now());
                                }
                            }
                            if let (Err(e), Ok(_)) = (&r, &said) {
                                said = Err(e.clone());
                            }
                            let at = SystemTime::now();
                            if both {
                                kept_here.lock().unwrap_or_else(|e| e.into_inner()).insert(v.clone(), at);
                            }
                            shared.lock().unwrap_or_else(|e| e.into_inner()).insert(v, (at, r));
                            if changed {
                                on_change();
                            }
                        }
                        burrow_bubble_client::apps::note(burrow_bubble_client::apps::NOTES.id, burrow_bubble_client::apps::Part::Data, &said);
                        if let Some(s) = &server {
                            mark_hidden(s, &ai);
                        }
                    }
                    match rx.recv_timeout(EVERY) {
                        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
                        _ => {
                            // A burst of saves is one pass.
                            std::thread::sleep(Duration::from_millis(800));
                            while rx.try_recv().is_ok() {}
                        }
                    }
                }
            })
            .ok();
        Syncer { last, kept, progress, kick }
    }

    pub fn kick(&self) {
        let _ = self.kick.send(());
    }
}

/// This person's vaults that sync, with their names on the server.
fn own_vaults() -> Vec<(PathBuf, String)> {
    crate::settings::Settings::load().vaults.into_iter().filter_map(|v| journal(&v).filter(|j| j.on && j.share.is_none()).map(|j| (v, j.vault))).collect()
}

/// Asks the server which vaults AI can read; `Ui::live`'s `heard` marks the folders.
fn mark_hidden(server: &Server, ai: &burrow_bubble_client::ai::Shared) {
    if !own_vaults().is_empty()
        && let Ok(access) = burrow_bubble_client::ai::get(server)
    {
        ai.put(access);
    }
}

/// Marks the folders of this person's synced vaults that AI can't read, and unmarks the rest
/// the server lists, so a Rivet's computer won't be given a hidden one.
fn mark_vaults(access: &burrow_bubble_client::ai::Access) {
    for (v, name) in own_vaults() {
        if let Some(hidden) = access.hidden("notes", &name) {
            let _ = rivet_xdg::ai::mark(&v, hidden);
        }
    }
}

/// What the window keeps about Burrow Bubble: the syncer, the paired server, and pairing as typed.
#[derive(Default)]
pub struct Ui {
    pub syncer: Option<Syncer>,
    /// Settings sync, for Notes' own settings.
    pub settings: Option<burrow_bubble_client::settings::Syncer>,
    /// The server this computer is paired with: None until looked at.
    pub server: Option<Option<String>>,
    server_rx: Option<Receiver<Option<String>>>,
    /// The Burrow Bubble page of Preferences.
    pub page: burrow_bubble_client::ui::page::Page,
    /// Turning a vault's sync on, on its own thread.
    pub turning: Option<Receiver<Result<String, String>>>,
    /// Which vaults sync, looked at now and then (the journal is a file).
    on: HashMap<PathBuf, bool>,
    /// Which vaults are shared with this person: the journal of each.
    shares: HashMap<PathBuf, Journal>,
    /// The vaults shared with this person on the server: None until looked at.
    pub shared: Option<Vec<SharedVault>>,
    shared_rx: Option<Receiver<Vec<SharedVault>>>,
    looked: Option<std::time::Instant>,
    /// Passes already told about in the window.
    told: BTreeSet<(PathBuf, u128)>,
    /// For screenshots: vaults shown syncing, and what their last pass said.
    sample: Option<(bool, String)>,
    /// For screenshots: the status bar's cloud icon as BURROW_BUBBLE_STATUS names it.
    status_sample: Option<burrow_bubble_client::status::Status>,
    /// Which vaults AI can read, as the server last said.
    pub ai: burrow_bubble_client::ai::Shared,
    /// Each vault's name on the server, from its journal, looked at with `on`.
    names: HashMap<PathBuf, String>,
    /// The pairing as the saved connection says, looked at with `on`.
    paired: Option<(String, String)>,
    /// When `on` and `paired` were last looked at for the status bar.
    glanced: Option<std::time::Instant>,
    /// Whether the person's Rivets run on the paired server, and its address: None while this
    /// computer isn't paired or the server hasn't said.
    rivets: Option<(bool, String)>,
    rivets_rx: Option<Receiver<RivetsLook>>,
    rivets_looked: Option<std::time::Instant>,
}

impl Ui {
    /// For screenshots. RIVET_NOTES_CLOUD=none shows a computer not paired yet, =synced the
    /// vaults syncing, =conflict a pass that kept both copies of a note, =shared vaults
    /// others share with this person, and =ai the vaults syncing with AI on for some, off for
    /// others, and the Rivet memories vault.
    pub fn sample() -> Ui {
        let mode = std::env::var("RIVET_NOTES_CLOUD").unwrap_or_default();
        let day = chrono::Local::now().format("%Y-%m-%d"); // check-app: allow (ISO 8601, as the files and their names have it)
        Ui {
            server: Some((mode != "none").then(|| "https://cloud.example.org".to_string())),
            page: burrow_bubble_client::ui::page::Page::sample(&mode),
            status_sample: burrow_bubble_client::status::Status::sample(t!("sync-this-vault")),
            shared: Some(if mode == "shared" { vec![SharedVault { share: "1".into(), name: "Recipes".into(), by: "Sam".into(), read_only: true }, SharedVault { share: "2".into(), name: "Trip planning".into(), by: "Kim".into(), read_only: false }] } else { Vec::new() }),
            sample: match mode.as_str() {
                "synced" | "shared" | "ai" => Some((true, t!("sync-up-to-date").into())),
                "conflict" => Some((true, Pass { sent: 1, got: 1, conflicts: vec![format!("Plans/Q1 goals (conflict, Latitude, {day}).md")], ..Pass::default() }.sentence())),
                _ => Some((false, String::new())),
            },
            ai: burrow_bubble_client::ai::Shared::sample(burrow_bubble_client::ai::Access::sample("notes", true, &[("Notes", true, false), ("Work", true, false), ("Journal", false, false), ("Rivet memories", false, true)])),
            ..Default::default()
        }
    }

    pub fn live(on_change: impl Fn() + Send + Sync + Clone + 'static) -> Ui {
        let ai = burrow_bubble_client::ai::Shared::new(Some(std::sync::Arc::new(on_change.clone())), Some(std::sync::Arc::new(mark_vaults)));
        Ui { syncer: Some(Syncer::start(on_change.clone(), ai.clone())), settings: Some(burrow_bubble_client::settings::Syncer::start(crate::settings::portable(), on_change)), ai, page: burrow_bubble_client::ui::page::Page::new(), ..Default::default() }
    }

    /// A vault's name on the server: the one its sync was turned on with, else its folder's.
    pub fn vault_id(&self, vault: &Path) -> String {
        if crate::vault::is_rivet_memories(vault) {
            return crate::vault::RIVET_MEMORIES.into();
        }
        self.names.get(vault).cloned().unwrap_or_else(|| vault.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())
    }

    /// Whether AI can't read a vault that syncs: false when the server doesn't list it.
    pub fn hidden(&self, vault: &Path) -> bool {
        self.syncs(vault) && self.share_line(vault).is_none() && self.ai.access().and_then(|a| a.hidden("notes", &self.vault_id(vault))).unwrap_or(false)
    }

    /// Whether a pass changed Notes' settings file, so the window reads it again.
    pub fn settings_changed(&self) -> bool {
        self.settings.as_ref().is_some_and(|s| s.changed())
    }

    /// Look for the paired server (it's in the keyring, so on a thread) and which vaults sync.
    pub fn refresh(&mut self, vaults: &[PathBuf], ctx: &eframe::egui::Context) {
        if let Some(rx) = &self.server_rx
            && let Ok(s) = rx.try_recv()
        {
            self.server = Some(s);
            self.server_rx = None;
        }
        if let Some(rx) = &self.shared_rx
            && let Ok(list) = rx.try_recv()
        {
            self.shared = Some(list);
            self.shared_rx = None;
        }
        if self.sample.is_some() {
            return;
        }
        if self.server.is_none() && self.server_rx.is_none() {
            let (tx, rx) = channel();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let _ = tx.send(Server::saved().map(|s| s.url));
                ctx.request_repaint();
            });
            self.server_rx = Some(rx);
        }
        if self.looked.is_none_or(|t| t.elapsed() > Duration::from_secs(2)) {
            self.looked = Some(std::time::Instant::now());
            self.on = vaults.iter().map(|v| (v.clone(), is_on(v))).collect();
            let journals: Vec<(PathBuf, Journal)> = vaults.iter().filter_map(|v| Some((v.clone(), journal(v)?))).collect();
            self.names = journals.iter().map(|(v, j)| (v.clone(), j.vault.clone())).collect();
            self.shares = journals.into_iter().filter(|(_, j)| j.share.is_some()).collect();
        }
        if self.server.as_ref().is_some_and(Option::is_some) && self.shared.is_none() && self.shared_rx.is_none() {
            let (tx, rx) = channel();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let _ = tx.send(Server::saved().and_then(|s| shared(&s).ok()).unwrap_or_default());
                ctx.request_repaint();
            });
            self.shared_rx = Some(rx);
        }
    }

    /// Where the person's Rivets run, looked at every 30 seconds: on the paired server (true, with
    /// its address), or not there. None while this computer isn't paired or the server can't be
    /// reached and hasn't said before.
    pub fn rivets_on_server(&mut self, ctx: &eframe::egui::Context) -> Option<(bool, String)> {
        if let Some(rx) = &self.rivets_rx
            && let Ok(got) = rx.try_recv()
        {
            self.rivets_rx = None;
            // A server that couldn't be reached leaves what it last said.
            if let Some(now) = got {
                self.rivets = now;
            }
        }
        if self.sample.is_none() && self.rivets_rx.is_none() && self.rivets_looked.is_none_or(|t| t.elapsed() > Duration::from_secs(30)) {
            self.rivets_looked = Some(std::time::Instant::now());
            let (tx, rx) = channel();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let got = match Server::saved() {
                    None => Some(None),
                    Some(s) => rivets_there(&s).ok().map(|on| Some((on, s.url.clone()))),
                };
                let _ = tx.send(got);
                ctx.request_repaint();
            });
            self.rivets_rx = Some(rx);
        }
        self.rivets.clone()
    }

    /// After this computer was paired, its server moved or it was forgotten: looks for the
    /// server again, and what's on it.
    pub fn connection_changed(&mut self) {
        (self.server, self.server_rx, self.rivets, self.rivets_looked, self.glanced) = (None, None, None, None, None);
        self.look_again();
        self.kick();
    }

    pub fn look_again(&mut self) {
        self.looked = None;
        self.shared = None;
    }

    /// The vault on this computer that a share syncs to, if it's been added.
    pub fn added(&self, share: &str) -> Option<&PathBuf> {
        self.shares.iter().find(|(_, j)| j.share.as_deref() == Some(share)).map(|(p, _)| p)
    }

    /// Who shared a vault with this person and what they may do, or that the share ended.
    pub fn share_line(&self, vault: &Path) -> Option<String> {
        let j = self.shares.get(vault)?;
        Some(if j.ended {
            t!("share-ended", name = j.by.as_str())
        } else if j.read_only {
            t!("share-read-only", name = j.by.as_str())
        } else {
            t!("share-by", name = j.by.as_str())
        })
    }

    /// The app's switch for vault sync, over each vault's own (the sample's vaults' switch, in
    /// screenshots).
    pub fn vaults_on(&self) -> bool {
        match &self.sample {
            Some((on, _)) => *on,
            None => burrow_bubble_client::apps::claim(burrow_bubble_client::apps::NOTES.id, true),
        }
    }

    /// Turns vault sync on or off for every vault; each keeps its own switch.
    pub fn turn_vaults(&self, on: bool) -> Result<(), String> {
        if self.sample.is_some() {
            return Ok(());
        }
        burrow_bubble_client::apps::set(burrow_bubble_client::apps::NOTES.id, on)?;
        self.kick();
        Ok(())
    }

    /// Whether a note in this vault can be shared by link: the vault is this person's own and
    /// syncs with the server this computer is paired with.
    pub fn links(&self, vault: &Path) -> bool {
        self.server.as_ref().is_some_and(Option::is_some) && self.syncs(vault) && self.share_line(vault).is_none() && !crate::vault::is_rivet_memories(vault)
    }

    pub fn syncs(&self, vault: &Path) -> bool {
        match &self.sample {
            Some((on, _)) => *on,
            None => self.on.get(vault).copied().unwrap_or(false),
        }
    }

    /// The vault's last pass, in words, and whether it went wrong.
    pub fn status(&self, vault: &Path) -> Option<(String, bool)> {
        if let Some((_, said)) = &self.sample {
            return Some((format!("{} {said}", t!("sync-just-now")), false));
        }
        let last = self.syncer.as_ref()?.last.lock().unwrap_or_else(|e| e.into_inner());
        let (at, r) = last.get(vault)?;
        Some(match r {
            Ok(t) => (format!("{} {t}", ago(*at)), false),
            Err(e) => (e.clone(), true),
        })
    }

    /// A pass that kept both copies of a note, not yet told about in the window.
    pub fn news(&mut self) -> Option<String> {
        let syncer = self.syncer.as_ref()?;
        let last = syncer.last.lock().unwrap_or_else(|e| e.into_inner());
        let kept = syncer.kept.lock().unwrap_or_else(|e| e.into_inner());
        let (vault, at, text) = last.iter().find_map(|(v, (at, r))| {
            let key = (v.clone(), at.duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_nanos()));
            match r {
                Ok(t) if kept.get(v) == Some(at) && !self.told.contains(&key) => Some((key.0, key.1, t.clone())),
                _ => None,
            }
        })?;
        drop(kept);
        drop(last);
        self.told.insert((vault, at));
        Some(text)
    }

    /// This computer's name on the server, to tell its own version of a note from another
    /// device's. Empty while it isn't paired.
    pub fn device(&self) -> String {
        if self.sample.is_some() {
            return "Latitude".into();
        }
        self.paired.as_ref().map(|p| p.1.clone()).unwrap_or_default()
    }

    pub fn kick(&self) {
        if let Some(s) = &self.syncer {
            s.kick();
        }
    }

    /// How the open vault syncs, for the status bar's cloud icon and the Burrow Bubble page: off
    /// while it doesn't. None, so nothing shows, while this computer isn't paired.
    pub fn sync_status(&mut self, vault: &Path, vaults: &[PathBuf], conflicts: Vec<burrow_bubble_client::status::Conflict>, obvious: usize) -> Option<burrow_bubble_client::status::Status> {
        if self.sample.is_some() {
            // The sample vault's own conflict copies, when it has any, in place of the made-up one.
            return self.status_sample.clone().map(|s| if conflicts.is_empty() { s } else { burrow_bubble_client::status::Status { conflicts, obvious, ..s } });
        }
        if self.glanced.is_none_or(|t| t.elapsed() > Duration::from_secs(2)) {
            self.glanced = Some(std::time::Instant::now());
            self.on = vaults.iter().map(|v| (v.clone(), is_on(v))).collect();
            self.paired = burrow_bubble_client::status::Status::paired();
        }
        let (server, device) = self.paired.clone()?;
        let on = self.syncs(vault);
        let s = burrow_bubble_client::status::Status { server, device, on, what: t!("sync-this-vault").into(), conflicts, obvious, ..Default::default() };
        if !on {
            return Some(s);
        }
        let syncer = self.syncer.as_ref()?;
        let p = syncer.progress.lock().unwrap_or_else(|e| e.into_inner()).get(vault).cloned().unwrap_or_default();
        let last = syncer.last.lock().unwrap_or_else(|e| e.into_inner()).get(vault).cloned();
        Some(burrow_bubble_client::status::Status { syncing: p.since, waiting: p.waiting, ..s }.with_pass(last.as_ref(), p.synced))
    }
}

/// When a pass was, in words.
fn ago(at: SystemTime) -> String {
    t!("sync-ago", ago = burrow_bubble_client::status::ago(at, SystemTime::now()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_app_switch_is_over_each_vaults_own() {
        use burrow_bubble_client::apps::{NOTES, claim_in, set_in};
        let tmp = std::env::temp_dir().join(format!("rivet-notes-switch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let (work, home, base) = (tmp.join("Work"), tmp.join("Home"), tmp.join("burrow-bubble"));
        for (v, on) in [(&work, true), (&home, false)] {
            std::fs::create_dir_all(v).unwrap();
            save_journal(v, &Journal { on, server: "http://notes.example.org".into(), ..Journal::default() }).unwrap();
        }
        let vaults = || vec![work.clone(), home.clone()];

        assert_eq!(to_sync(claim_in(&base, NOTES.id, true, false), vaults()), std::slice::from_ref(&work), "not paired: as before, and nothing written");
        assert!(!base.exists());
        assert_eq!(to_sync(claim_in(&base, NOTES.id, true, true), vaults()), std::slice::from_ref(&work), "paired: the switch starts on");
        set_in(&base, NOTES.id, false).unwrap();
        assert!(to_sync(claim_in(&base, NOTES.id, true, true), vaults()).is_empty(), "turned off in Rivet Manager: no vault syncs");
        assert!(is_on(&work), "and each vault keeps its own switch");
        set_in(&base, NOTES.id, true).unwrap();
        assert_eq!(to_sync(claim_in(&base, NOTES.id, true, true), vaults()), std::slice::from_ref(&work), "back on: the vaults that were on");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn the_ai_marker_never_syncs() {
        let root = std::env::temp_dir().join(format!("rivet-notes-ai-marker-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("Plans.md"), "# Plans\n").unwrap();
        rivet_xdg::ai::mark(&root, true).unwrap();
        assert_eq!(files(&root).unwrap().keys().collect::<Vec<_>>(), ["Plans.md"]);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_vault_follows_its_server_to_a_new_address() {
        let root = std::env::temp_dir().join(format!("rivet-notes-moved-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let mut j = Journal { on: true, server: "http://notes.example.org".into(), vault: "Work".into(), version: 12, ..Journal::default() };
        j.files.insert("Plans.md".into(), Entry { version: 3, fp: "f".into(), mtime: 1, size: 2 });
        save_journal(&root, &j).unwrap();
        let mut server = Server::with_token("https://notes.example.org", "t").unwrap();
        server.was = vec!["http://notes.example.org".into()];
        let mut back = journal(&root).unwrap();
        take_move(&mut back, &server).unwrap();
        save_journal(&root, &back).unwrap();
        let after = journal(&root).unwrap();
        assert_eq!((after.server.as_str(), after.vault.as_str(), after.version), ("https://notes.example.org", "Work", 12));
        assert_eq!(after.files.get("Plans.md").map(|e| e.version), Some(3), "what was synced stays, so nothing is sent again");
        let other = Server::with_token("https://elsewhere.example.org", "t").unwrap();
        assert!(take_move(&mut journal(&root).unwrap(), &other).is_err(), "another server is refused");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn conflict_copies_are_named_for_the_device_and_day() {
        let day = chrono::Local::now().format("%Y-%m-%d").to_string();
        assert_eq!(conflict_path("Plans/Q1 goals.md", "Laptop", &|_| false), format!("Plans/Q1 goals (conflict, Laptop, {day}).md"));
        let first = format!("Ideas (conflict, Work/PC, {day}).md").replace("Work/PC", "Work-PC");
        assert_eq!(conflict_path("Ideas.md", "Work/PC", &|p| p == first), format!("Ideas (conflict, Work-PC, {day} 2).md"));
        assert_eq!(conflict_path("README", "Laptop", &|_| false), format!("README (conflict, Laptop, {day})"));
    }

    #[test]
    fn only_a_vaults_own_files_sync() {
        let root = std::env::temp_dir().join(format!("rivet-notes-files-{}", std::process::id()));
        for f in ["a.md", "Folder/b.md", "Attachments/p.png", ".rivet/sync.json", ".git/HEAD", "Folder/.hidden.md", "c.md.rivet-tmp"] {
            std::fs::create_dir_all(root.join(f).parent().unwrap()).unwrap();
            std::fs::write(root.join(f), "x").unwrap();
        }
        assert_eq!(files(&root).unwrap().into_keys().collect::<Vec<_>>(), vec!["Attachments/p.png", "Folder/b.md", "a.md"]);
        assert!(journal(&root).is_none_or(|j| !j.on));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_vault_never_turned_on_has_no_journal() {
        let root = std::env::temp_dir().join(format!("rivet-notes-off-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        assert!(!is_on(&root));
        turn_off(&root).unwrap();
        assert!(!root.join(".rivet").exists(), "turning off a vault that never synced writes nothing");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Against a running server: BURROW_BUBBLE_E2E_URL, and BURROW_BUBBLE_E2E_TOKEN for a computer
    /// already paired (the owner's). It pairs a second computer, as Preferences does, and syncs
    /// one vault on both through the server.
    #[test]
    #[ignore]
    fn two_computers_sync_a_vault_through_a_live_server() {
        let (Ok(url), Ok(token)) = (std::env::var("BURROW_BUBBLE_E2E_URL"), std::env::var("BURROW_BUBBLE_E2E_TOKEN")) else { return };
        let tmp = std::env::temp_dir().join(format!("rivet-notes-e2e-{}", std::process::id()));
        // The Trash and the connection in a folder of the test's own.
        let _env = crate::env_lock();
        unsafe {
            std::env::set_var("XDG_DATA_HOME", tmp.join("data"));
            std::env::set_var("XDG_CONFIG_HOME", tmp.join("config"));
        }
        let desk = Server::with_token(&url, &token).unwrap();
        let code = desk.call("POST", "/api/v1/pairings", Some(json!({ "kind": "computer" }))).unwrap()["code"].as_str().unwrap().to_string();
        let laptop = Server::pair(&url, &code, "Laptop").unwrap();
        let (a, b) = (tmp.join("laptop/Work"), tmp.join("desk/Work"));
        let put = |root: &Path, rel: &str, text: &[u8]| {
            std::fs::create_dir_all(root.join(rel).parent().unwrap()).unwrap();
            std::fs::write(root.join(rel), text).unwrap();
            // Two writes within the same tick still count as a change.
            std::thread::sleep(Duration::from_millis(20));
        };
        let read = |root: &Path, rel: &str| std::fs::read_to_string(root.join(rel)).unwrap_or_default();
        put(&a, "Inbox.md", b"# Inbox\n- [ ] Call the bank\n");
        put(&a, "Plans/Q1 goals.md", b"# Q1\nShip notes sync\n");
        put(&a, "Attachments/chart.png", &[0x89, b'P', b'N', b'G', 0, 1, 2, 3]);
        put(&a, ".obsidian/app.json", b"{}");
        std::fs::create_dir_all(&b).unwrap();

        // The laptop's vault goes up; the desk joins it and gets every file but the hidden one.
        turn_on(&a, &laptop).unwrap();
        assert_eq!(sync_vault(&a, &laptop, "Laptop").unwrap().sentence(), "Sent 3 changes.");
        turn_on(&b, &desk).unwrap();
        assert_eq!(sync_vault(&b, &desk, "Desk").unwrap().sentence(), "Got 3 changes.");
        assert_eq!(read(&b, "Plans/Q1 goals.md"), "# Q1\nShip notes sync\n");
        assert_eq!(std::fs::read(b.join("Attachments/chart.png")).unwrap(), std::fs::read(a.join("Attachments/chart.png")).unwrap());
        assert!(!b.join(".obsidian").exists());

        // An edit on one reaches the other.
        put(&a, "Inbox.md", b"# Inbox\n- [x] Call the bank\n");
        sync_vault(&a, &laptop, "Laptop").unwrap();
        assert_eq!(sync_vault(&b, &desk, "Desk").unwrap().got, 1);
        assert_eq!(read(&b, "Inbox.md"), "# Inbox\n- [x] Call the bank\n");

        // Both change one note: the first to sync keeps the note, the other's goes beside it.
        put(&a, "Plans/Q1 goals.md", b"# Q1\nShip notes sync soon\n");
        put(&b, "Plans/Q1 goals.md", b"# Q1\nShip notes sync by Friday\n");
        sync_vault(&a, &laptop, "Laptop").unwrap();
        let pass = sync_vault(&b, &desk, "Desk").unwrap();
        assert_eq!(pass.conflicts.len(), 1, "{pass:?}");
        assert!(pass.sentence().contains("Kept both versions of 1 note"), "{}", pass.sentence());
        let copy = &pass.conflicts[0];
        assert!(copy.starts_with("Plans/Q1 goals (conflict, Desk, ") && copy.ends_with(").md"), "{copy}");
        assert_eq!(read(&b, "Plans/Q1 goals.md"), "# Q1\nShip notes sync soon\n");
        assert_eq!(read(&b, copy), "# Q1\nShip notes sync by Friday\n");
        sync_vault(&a, &laptop, "Laptop").unwrap();
        assert_eq!(read(&a, copy), "# Q1\nShip notes sync by Friday\n", "the copy reaches every device");

        // Both change one note on different lines: the server merges them, with no copy.
        put(&a, "Plans/Q1 goals.md", b"# Q1 goals\nShip notes sync soon\n");
        put(&b, "Plans/Q1 goals.md", b"# Q1\nShip notes sync soon\nThen settings\n");
        sync_vault(&a, &laptop, "Laptop").unwrap();
        let pass = sync_vault(&b, &desk, "Desk").unwrap();
        assert_eq!((pass.merged, pass.conflicts.len()), (1, 0), "{pass:?}");
        assert_eq!(pass.sentence(), "Sent 1 change. Merged changes from another device into 1 note.");
        let both = "# Q1 goals\nShip notes sync soon\nThen settings\n";
        assert_eq!(read(&b, "Plans/Q1 goals.md"), both);
        assert_eq!(sync_vault(&a, &laptop, "Laptop").unwrap().got, 1);
        assert_eq!(read(&a, "Plans/Q1 goals.md"), both);
        assert_eq!(sync_vault(&b, &desk, "Desk").unwrap().sentence(), "Up to date.");

        // The same change on both is no conflict at all.
        put(&a, "Inbox.md", b"same\n");
        put(&b, "Inbox.md", b"same\n");
        sync_vault(&a, &laptop, "Laptop").unwrap();
        assert!(sync_vault(&b, &desk, "Desk").unwrap().conflicts.is_empty());

        // A note removed on the desk goes to the laptop's Trash.
        std::fs::remove_file(b.join("Inbox.md")).unwrap();
        sync_vault(&b, &desk, "Desk").unwrap();
        sync_vault(&a, &laptop, "Laptop").unwrap();
        assert!(!a.join("Inbox.md").exists());
        assert!(tmp.join("data/Trash/files/Inbox.md").exists(), "removed, not lost");

        // Removed on one while changed on the other: the change wins and comes back.
        put(&a, "Attachments/chart.png", b"a new chart");
        sync_vault(&a, &laptop, "Laptop").unwrap();
        std::fs::remove_file(b.join("Attachments/chart.png")).unwrap();
        sync_vault(&b, &desk, "Desk").unwrap();
        assert_eq!(read(&b, "Attachments/chart.png"), "a new chart");

        assert_eq!(sync_vault(&a, &laptop, "Laptop").unwrap().sentence(), "Up to date.");
        assert_eq!(sync_vault(&b, &desk, "Desk").unwrap().sentence(), "Up to date.");
        let mut left: Vec<String> = files(&a).unwrap().into_keys().collect();
        left.sort();
        assert_eq!(left, files(&b).unwrap().into_keys().collect::<Vec<_>>());

        // Turning sync off leaves every file where it is.
        turn_off(&a).unwrap();
        assert!(sync_vault(&a, &laptop, "Laptop").is_err());
        assert_eq!(files(&a).unwrap().len(), 3);
        laptop.forget().unwrap();
        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// Two computers that were apart and come back, through a live server (BURROW_BUBBLE_E2E_URL and
    /// BURROW_BUBBLE_E2E_TOKEN, as above): what each changed is merged whenever nothing would be
    /// lost, a vault whose journal is gone joins again without a copy of every note that differs,
    /// and only the same line changed two ways leaves a conflict copy.
    #[test]
    #[ignore]
    fn computers_that_were_apart_come_back_without_needless_copies() {
        let (Ok(url), Ok(token)) = (std::env::var("BURROW_BUBBLE_E2E_URL"), std::env::var("BURROW_BUBBLE_E2E_TOKEN")) else { return };
        let tmp = std::env::temp_dir().join(format!("rivet-notes-e2e-apart-{}", std::process::id()));
        let _env = crate::env_lock();
        unsafe {
            std::env::set_var("XDG_DATA_HOME", tmp.join("data"));
            std::env::set_var("XDG_CONFIG_HOME", tmp.join("config"));
        }
        let desk = Server::with_token(&url, &token).unwrap();
        let code = desk.call("POST", "/api/v1/pairings", Some(json!({ "kind": "computer" }))).unwrap()["code"].as_str().unwrap().to_string();
        let laptop = Server::pair(&url, &code, "Laptop").unwrap();
        let vault = format!("Apart {}", std::process::id());
        let (a, b) = (tmp.join("laptop").join(&vault), tmp.join("desk").join(&vault));
        let put = |root: &Path, rel: &str, text: &str| {
            std::fs::create_dir_all(root.join(rel).parent().unwrap()).unwrap();
            std::fs::write(root.join(rel), text).unwrap();
            std::thread::sleep(Duration::from_millis(20));
        };
        let read = |root: &Path, rel: &str| std::fs::read_to_string(root.join(rel)).unwrap_or_default();
        let both = |pass: &Pass| (pass.merged, pass.conflicts.len());
        put(&a, "2026-08-17.md", "# Monday\n- [ ] Call the bank\n");
        put(&a, "2026-08-28.md", "# Friday\nQuiet day\n");
        put(&a, "test.md", "one\ntwo\n");
        std::fs::create_dir_all(&b).unwrap();
        turn_on(&a, &laptop).unwrap();
        sync_vault(&a, &laptop, "Laptop").unwrap();
        turn_on(&b, &desk).unwrap();
        assert_eq!(sync_vault(&b, &desk, "Desk").unwrap().got, 3);

        // Apart, each adds to the end of one note and changes neighboring lines of another.
        put(&a, "2026-08-17.md", "# Monday\n- [ ] Call the bank\n- [ ] Buy stamps\n");
        put(&b, "2026-08-17.md", "# Monday\n- [ ] Call the bank\n- [ ] Water the plants\n");
        put(&a, "test.md", "ONE\ntwo\n");
        put(&b, "test.md", "one\nTWO\n");
        sync_vault(&a, &laptop, "Laptop").unwrap();
        let pass = sync_vault(&b, &desk, "Desk").unwrap();
        assert_eq!(both(&pass), (2, 0), "{pass:?}");
        assert_eq!(read(&b, "2026-08-17.md"), "# Monday\n- [ ] Call the bank\n- [ ] Buy stamps\n- [ ] Water the plants\n");
        assert_eq!(read(&b, "test.md"), "ONE\nTWO\n");
        sync_vault(&a, &laptop, "Laptop").unwrap();
        assert_eq!(read(&a, "test.md"), "ONE\nTWO\n");

        // The desk loses its journal (sync set up again) while it is behind on one note, differs
        // from another only in line endings, and has added to a third.
        put(&a, "2026-08-17.md", "# Monday\n- [x] Call the bank\n- [ ] Buy stamps\n- [ ] Water the plants\n");
        sync_vault(&a, &laptop, "Laptop").unwrap();
        put(&b, "2026-08-28.md", "# Friday\r\nQuiet day\r\n");
        put(&b, "test.md", "ONE\nTWO\nthree\n");
        std::fs::remove_file(b.join(".rivet/sync.json")).unwrap();
        turn_on(&b, &desk).unwrap();
        let pass = sync_vault(&b, &desk, "Desk").unwrap();
        assert!(pass.conflicts.is_empty(), "{pass:?}");
        assert_eq!(read(&b, "2026-08-17.md"), "# Monday\n- [x] Call the bank\n- [ ] Buy stamps\n- [ ] Water the plants\n", "the desk was behind, and caught up");
        assert_eq!(read(&b, "2026-08-28.md"), "# Friday\nQuiet day\n");
        assert_eq!(read(&b, "test.md"), "ONE\nTWO\nthree\n");
        sync_vault(&a, &laptop, "Laptop").unwrap();
        assert_eq!(read(&a, "test.md"), "ONE\nTWO\nthree\n", "what the desk added reached the laptop");
        assert_eq!(files(&b).unwrap().len(), 3, "no copies");
        assert_eq!(journal(&a).unwrap().from.get("test.md").map(|f| f.0.as_str()), Some("Desk"), "the laptop knows which device the note's text is from");

        // The same line changed two ways is still kept as two copies.
        put(&a, "test.md", "ONE\nTWO\nthree, said the laptop\n");
        put(&b, "test.md", "ONE\nTWO\nthree, said the desk\n");
        sync_vault(&a, &laptop, "Laptop").unwrap();
        let pass = sync_vault(&b, &desk, "Desk").unwrap();
        assert_eq!(both(&pass), (0, 1), "{pass:?}");
        let copy = pass.conflicts[0].clone();
        assert_eq!(rivet_merge::copy::parse(&copy).map(|c| (c.note, c.device)), Some(("test.md".to_string(), "Desk".to_string())));
        sync_vault(&a, &laptop, "Laptop").unwrap();
        assert!(a.join(&copy).exists(), "the copy reached the laptop");

        // The desk resolves it by keeping its own version: the copy goes from both computers,
        // and the laptop's note takes the desk's text, its own going to the Trash there.
        let found = crate::conflicts::find(&b, files(&b).unwrap().into_keys(), &[]);
        assert_eq!(found.len(), 1);
        let (undo, _) = crate::conflicts::resolve(&found[0], &crate::conflicts::Keep::Copy).unwrap();
        sync_vault(&b, &desk, "Desk").unwrap();
        sync_vault(&a, &laptop, "Laptop").unwrap();
        assert_eq!(read(&a, "test.md"), "ONE\nTWO\nthree, said the desk\n");
        assert!(!a.join(&copy).exists() && files(&a).unwrap().len() == 3, "the copy is gone from the laptop too");
        // Undo on the desk puts both versions back, on both computers.
        undo.undo().unwrap();
        sync_vault(&b, &desk, "Desk").unwrap();
        sync_vault(&a, &laptop, "Laptop").unwrap();
        assert_eq!((read(&a, "test.md").as_str(), read(&a, &copy).as_str()), ("ONE\nTWO\nthree, said the laptop\n", "ONE\nTWO\nthree, said the desk\n"));
        // The laptop resolves it the other way, and the desk follows.
        let found = crate::conflicts::find(&a, files(&a).unwrap().into_keys(), &[]);
        crate::conflicts::resolve(&found[0], &crate::conflicts::Keep::Note).unwrap();
        sync_vault(&a, &laptop, "Laptop").unwrap();
        sync_vault(&b, &desk, "Desk").unwrap();
        assert_eq!(read(&b, "test.md"), "ONE\nTWO\nthree, said the laptop\n");
        assert!(!b.join(&copy).exists());
        assert_eq!(sync_vault(&a, &laptop, "Laptop").unwrap().sentence(), "Up to date.");
        laptop.forget().unwrap();
        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// A vault shared through a live server, to read and then to change, and the share ending:
    /// BURROW_BUBBLE_E2E_URL and BURROW_BUBBLE_E2E_TOKEN (a computer of someone with an instance).
    #[test]
    #[ignore]
    fn a_vault_shared_to_read_takes_changes_and_sends_none() {
        let (Ok(url), Ok(token)) = (std::env::var("BURROW_BUBBLE_E2E_URL"), std::env::var("BURROW_BUBBLE_E2E_TOKEN")) else { return };
        let tmp = std::env::temp_dir().join(format!("rivet-notes-e2e-shared-{}", std::process::id()));
        let _env = crate::env_lock();
        unsafe {
            std::env::set_var("XDG_DATA_HOME", tmp.join("data"));
            std::env::set_var("XDG_CONFIG_HOME", tmp.join("config"));
        }
        let owner = Server::with_token(&url, &token).unwrap();
        let vault = format!("Recipes {}", std::process::id());
        let a = tmp.join("owner").join(&vault);
        let put = |root: &Path, rel: &str, text: &[u8]| {
            std::fs::create_dir_all(root.join(rel).parent().unwrap()).unwrap();
            std::fs::write(root.join(rel), text).unwrap();
            std::thread::sleep(Duration::from_millis(20));
        };
        let read = |root: &Path, rel: &str| std::fs::read_to_string(root.join(rel)).unwrap_or_default();
        put(&a, "Soup.md", b"# Soup\n");
        turn_on(&a, &owner).unwrap();
        sync_vault(&a, &owner, "Desk").unwrap();

        // Sam joins with an invite to the vault, to read, and adds it to Notes.
        let inv = owner.call("POST", "/api/v1/shares", Some(json!({ "kind": "vault", "thing": vault, "access": "read", "name": "Sam" }))).unwrap();
        let joined = owner.call("POST", "/api/v1/join", Some(json!({ "code": inv["code"], "name": format!("Sam {}", std::process::id()), "device": "Sam's laptop" }))).unwrap();
        let sam = Server::with_token(&url, joined["token"].as_str().unwrap()).unwrap();
        let list = shared(&sam).unwrap();
        assert_eq!((list.len(), list[0].name.as_str(), list[0].read_only), (1, vault.as_str(), true));
        let b = shared_home(&list[0]);
        assert!(b.starts_with(tmp.join("data/rivet-notes/shared")), "{}", b.display());
        add_shared(&b, &list[0], &sam).unwrap();
        assert_eq!(sync_vault(&b, &sam, "Laptop").unwrap().sentence(), "Got 1 change.");
        assert_eq!(read(&b, "Soup.md"), "# Soup\n");

        // Changes on Sam's side stay there: a changed note is kept beside the server's, and
        // nothing reaches the owner.
        put(&b, "Soup.md", b"# Soup\nMore salt\n");
        put(&b, "Mine.md", b"only here\n");
        let pass = sync_vault(&b, &sam, "Laptop").unwrap();
        assert_eq!((pass.sent, pass.conflicts.len()), (0, 1), "{pass:?}");
        assert_eq!(read(&b, "Soup.md"), "# Soup\n");
        assert_eq!(read(&b, &pass.conflicts[0]), "# Soup\nMore salt\n");
        assert_eq!(read(&b, "Mine.md"), "only here\n");
        assert_eq!(sync_vault(&b, &sam, "Laptop").unwrap().sentence(), "Up to date.");
        sync_vault(&a, &owner, "Desk").unwrap();
        assert_eq!(files(&a).unwrap().len(), 1, "nothing of Sam's reached the owner");

        // The owner's changes reach Sam; once Sam may change it, Sam's reach the owner.
        put(&a, "Soup.md", b"# Soup\nOnions\n");
        sync_vault(&a, &owner, "Desk").unwrap();
        sync_vault(&b, &sam, "Laptop").unwrap();
        assert_eq!(read(&b, "Soup.md"), "# Soup\nOnions\n");
        let mine = owner.call("GET", "/api/v1/shares", None).unwrap();
        let id = mine["mine"].as_array().unwrap().iter().find(|s| s["thing"] == vault.as_str()).unwrap()["id"].as_str().unwrap().to_string();
        owner.call("PATCH", &format!("/api/v1/shares/{id}"), Some(json!({ "access": "edit" }))).unwrap();
        put(&b, "Soup.md", b"# Soup\nOnions\nGarlic\n");
        assert!(sync_vault(&b, &sam, "Laptop").unwrap().sent >= 1);
        sync_vault(&a, &owner, "Desk").unwrap();
        assert_eq!(read(&a, "Soup.md"), "# Soup\nOnions\nGarlic\n");

        // When the owner stops sharing, sync stops and Sam's copy stays.
        owner.call("DELETE", &format!("/api/v1/shares/{id}"), None).unwrap();
        let err = sync_vault(&b, &sam, "Laptop").unwrap_err();
        assert!(err.contains("is no longer shared with you"), "{err}");
        let j = journal(&b).unwrap();
        assert!(!j.on && j.ended);
        assert_eq!(read(&b, "Soup.md"), "# Soup\nOnions\nGarlic\n");
        sam.forget().unwrap();
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn rivet_memories_on_a_server_sync_into_notes_own_folder() {
        let root = std::env::temp_dir().join(format!("rivet-notes-memories-{}", std::process::id())).join(crate::vault::RIVET_MEMORIES);
        join_memories(&root, "https://cloud.example.com").unwrap();
        let j = journal(&root).unwrap();
        assert!(j.on && j.server == "https://cloud.example.com" && j.vault == crate::vault::RIVET_MEMORIES && j.share.is_none(), "{j:?}");
        join_memories(&root, "https://cloud.example.com").unwrap();
        assert!(journal(&root).unwrap().on, "joining again keeps it on");
        let _ = std::fs::remove_dir_all(root.parent().unwrap());
    }

    #[test]
    fn rivet_memories_dont_sync_as_a_vault_of_their_own() {
        let _env = crate::env_lock();
        let server = Server::with_token("https://cloud.example.com", "").unwrap();
        let err = turn_on(&crate::vault::rivet_memories(), &server).unwrap_err();
        assert!(err.contains("Move My Rivets"), "{err}");
        assert!(journal(&crate::vault::rivet_memories()).is_none_or(|j| !j.on), "nothing is turned on");
    }

    /// An AI agent's edit through the server's MCP endpoint reaches a vault on a computer like
    /// another device's: BURROW_BUBBLE_E2E_URL, BURROW_BUBBLE_E2E_TOKEN (a computer's) and
    /// BURROW_BUBBLE_E2E_AGENT (an agent token with notes:read and notes:change).
    #[test]
    #[ignore]
    fn an_agents_edit_reaches_the_vault() {
        let (Ok(url), Ok(token), Ok(agent)) = (std::env::var("BURROW_BUBBLE_E2E_URL"), std::env::var("BURROW_BUBBLE_E2E_TOKEN"), std::env::var("BURROW_BUBBLE_E2E_AGENT")) else { return };
        let tmp = std::env::temp_dir().join(format!("rivet-notes-agent-{}", std::process::id()));
        let _env = crate::env_lock();
        unsafe {
            std::env::set_var("XDG_DATA_HOME", tmp.join("data"));
        }
        let desk = Server::with_token(&url, &token).unwrap();
        let claude = Server::with_token(&url, &agent).unwrap();
        let root = tmp.join("Agents");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("Trip.md"), "# Trip\n\n## Packing\n- [ ] Charger\n").unwrap();
        turn_on(&root, &desk).unwrap();
        sync_vault(&root, &desk, "Desk").unwrap();
        let tool = |name: &str, args: Value| claude.call("POST", "/mcp", Some(json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": name, "arguments": args } }))).unwrap();
        let read = tool("notes_read", json!({ "vault": "Agents", "path": "Trip.md" }));
        assert_eq!(read["result"]["content"][0]["text"], "# Trip\n\n## Packing\n- [ ] Charger\n");
        let edit = tool("notes_add_task", json!({ "vault": "Agents", "path": "Trip.md", "text": "Passport" }));
        assert_eq!(edit["result"]["isError"], json!(null), "{edit}");
        tool("notes_create", json!({ "vault": "Agents", "path": "Ideas/From Claude.md", "text": "Written by an agent.\n" }));
        assert_eq!(sync_vault(&root, &desk, "Desk").unwrap().got, 2);
        assert_eq!(std::fs::read_to_string(root.join("Trip.md")).unwrap(), "# Trip\n\n## Packing\n- [ ] Charger\n- [ ] Passport\n");
        assert_eq!(std::fs::read_to_string(root.join("Ideas/From Claude.md")).unwrap(), "Written by an agent.\n");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// A server on this computer that answers each request (method, path, body) with `answer`.
    fn fake_server(answer: impl Fn(&str, &str, &[u8]) -> (u16, String) + Send + 'static) -> Server {
        use std::io::{BufRead, Read, Write};
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", l.local_addr().unwrap());
        std::thread::spawn(move || {
            for s in l.incoming() {
                let Ok(mut s) = s else { continue };
                let mut r = std::io::BufReader::new(s.try_clone().unwrap());
                let mut line = String::new();
                r.read_line(&mut line).unwrap();
                let mut words = line.split(' ');
                let (method, path) = (words.next().unwrap_or("").to_string(), words.next().unwrap_or("").to_string());
                let mut len = 0;
                loop {
                    let mut h = String::new();
                    r.read_line(&mut h).unwrap();
                    if h.trim().is_empty() {
                        break;
                    }
                    if let Some((k, v)) = h.split_once(':')
                        && k.eq_ignore_ascii_case("content-length")
                    {
                        len = v.trim().parse().unwrap();
                    }
                }
                let mut body = vec![0; len];
                r.read_exact(&mut body).unwrap();
                let (status, text) = answer(&method, &path, &body);
                let _ = write!(s, "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}", text.len());
            }
        });
        Server::with_token(&url, "token").unwrap()
    }

    fn synced_vault(name: &str, server: &Server, files: &[(&str, &str)]) -> PathBuf {
        let root = std::env::temp_dir().join(format!("rivet-notes-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for (rel, text) in files {
            std::fs::create_dir_all(root.join(rel).parent().unwrap()).unwrap();
            std::fs::write(root.join(rel), text).unwrap();
        }
        save_journal(&root, &Journal { on: true, server: server.url.clone(), vault: "Work".into(), ..Journal::default() }).unwrap();
        root
    }

    #[test]
    fn a_save_during_an_upload_is_sent_on_the_next_pass() {
        let puts: Arc<Mutex<Vec<String>>> = Arc::default();
        let saved_to: Arc<Mutex<PathBuf>> = Arc::default();
        let (p, to) = (puts.clone(), saved_to.clone());
        let server = fake_server(move |method, _, body| match method {
            "PUT" => {
                let mut p = p.lock().unwrap();
                p.push(String::from_utf8_lossy(body).into_owned());
                // The note is saved again while the first upload is on its way.
                if p.len() == 1 {
                    std::fs::write(&*to.lock().unwrap(), "one, and two\n").unwrap();
                }
                (200, json!({ "version": p.len() }).to_string())
            }
            _ => (200, json!({ "version": 0, "files": [] }).to_string()),
        });
        let root = synced_vault("upload-race", &server, &[("a.md", "one\n")]);
        *saved_to.lock().unwrap() = root.join("a.md");
        sync_vault(&root, &server, "Desk").unwrap();
        sync_vault(&root, &server, "Desk").unwrap();
        assert_eq!(*puts.lock().unwrap(), ["one\n", "one, and two\n"]);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_change_made_during_a_download_is_kept() {
        let phase: Arc<Mutex<u8>> = Arc::default();
        let puts: Arc<Mutex<Vec<String>>> = Arc::default();
        let note: Arc<Mutex<PathBuf>> = Arc::default();
        let (ph, p, n) = (phase.clone(), puts.clone(), note.clone());
        let server = fake_server(move |method, path, body| match (method, *ph.lock().unwrap()) {
            ("PUT", _) => {
                p.lock().unwrap().push(String::from_utf8_lossy(body).into_owned());
                (200, json!({ "version": 3 }).to_string())
            }
            ("GET", 1) if path.contains("/changes") => (200, json!({ "version": 2, "files": [{ "path": "a.md", "version": 2 }] }).to_string()),
            ("GET", 1) => {
                // Typed here while the other device's version downloads.
                std::fs::write(&*n.lock().unwrap(), "mine, typed meanwhile\n").unwrap();
                (200, "theirs\n".into())
            }
            _ => (200, json!({ "version": 1, "files": [] }).to_string()),
        });
        let root = synced_vault("download-race", &server, &[("a.md", "first\n")]);
        *note.lock().unwrap() = root.join("a.md");
        sync_vault(&root, &server, "Desk").unwrap();
        *phase.lock().unwrap() = 1;
        sync_vault(&root, &server, "Desk").unwrap();
        assert_eq!(std::fs::read_to_string(root.join("a.md")).unwrap(), "mine, typed meanwhile\n");
        *phase.lock().unwrap() = 2;
        sync_vault(&root, &server, "Desk").unwrap();
        assert_eq!(puts.lock().unwrap().last().map(String::as_str), Some("mine, typed meanwhile\n"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn one_refused_file_doesnt_stop_the_others() {
        let puts: Arc<Mutex<Vec<String>>> = Arc::default();
        let p = puts.clone();
        let server = fake_server(move |method, path, _| match method {
            "PUT" => {
                p.lock().unwrap().push(path.to_string());
                if path.contains("big.bin") { (413, json!({ "error": "That file is too big." }).to_string()) } else { (200, json!({ "version": 1 }).to_string()) }
            }
            _ => (200, json!({ "version": 0, "files": [] }).to_string()),
        });
        let root = synced_vault("refused", &server, &[("Attachments/big.bin", "big"), ("a.md", "text\n")]);
        assert_eq!(sync_vault(&root, &server, "Desk"), Err("That file is too big.".to_string()));
        assert!(puts.lock().unwrap().iter().any(|p| p.contains("a.md")), "a.md was still sent");
        assert!(journal(&root).unwrap().files.contains_key("a.md"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_folder_that_cant_be_read_isnt_taken_as_emptied() {
        use std::os::unix::fs::PermissionsExt;
        let root = std::env::temp_dir().join(format!("rivet-notes-unreadable-{}", std::process::id()));
        std::fs::create_dir_all(root.join("Locked")).unwrap();
        std::fs::write(root.join("Locked/a.md"), "x").unwrap();
        std::fs::set_permissions(root.join("Locked"), std::fs::Permissions::from_mode(0o000)).unwrap();
        // Root reads every folder anyway.
        if std::fs::read_dir(root.join("Locked")).is_err() {
            assert!(files(&root).is_err());
        }
        std::fs::set_permissions(root.join("Locked"), std::fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(files(&root).unwrap().into_keys().collect::<Vec<_>>(), ["Locked/a.md"]);
        let _ = std::fs::remove_dir_all(&root);
    }
}
