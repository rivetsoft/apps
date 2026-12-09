//! Changing many messages at once on the server: archiving, deleting, moving and flagging them
//! in batches of UIDs (`UID MOVE`, or `UID COPY` and `EXPUNGE`; `UID STORE`), with what each
//! batch did kept so the whole of it can be undone, and finding every message on the server
//! that matches a search (`UID SEARCH`), the ones not kept here too. Google and Microsoft
//! accounts are read over IMAP as well, so the same code serves them.

use std::sync::atomic::{AtomicBool, Ordering};

use chrono::NaiveDate;

use crate::filter::Filter;
use crate::imap::{Imap, quote, uid_set};

/// Messages found on the server: each folder's UIDs.
pub type Found = Vec<(String, Vec<u32>)>;

/// UIDs changed in one command.
pub const BATCH: usize = 250;

/// What's done to the messages.
#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    /// Move to this folder (made when it isn't there).
    Move(String),
    /// Delete for good. This can't be undone.
    Delete,
    /// Set a flag (true) or take it away.
    Flag(String, bool),
}

/// Messages in one folder, and what's done to them.
#[derive(Clone, Debug, PartialEq)]
pub struct Job {
    pub folder: String,
    pub uids: Vec<u32>,
    pub op: Op,
}

/// What one batch did.
#[derive(Clone, Debug, PartialEq)]
pub struct Done {
    pub folder: String,
    pub op: Op,
    /// The messages changed: for a flag, only those that didn't have it that way already.
    pub uids: Vec<u32>,
    /// For a move, the UIDs they have in the folder they went to, in the same order, when the
    /// server said (UIDPLUS).
    pub moved: Vec<u32>,
    /// For a move the server didn't say that of, their Message-IDs, to find them there again.
    pub ids: Vec<String>,
}

/// What a batch of changes came to.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    pub done: Vec<Done>,
    /// The batches that failed, with the server's words.
    pub failed: Vec<(Job, String)>,
    /// Stopped before the end (for Undo).
    pub stopped: bool,
}

impl Outcome {
    pub fn changed(&self) -> usize {
        self.done.iter().map(|d| d.uids.len()).sum()
    }

    pub fn missed(&self) -> usize {
        self.failed.iter().map(|f| f.0.uids.len()).sum()
    }
}

/// How many messages the jobs change.
pub fn total(jobs: &[Job]) -> usize {
    jobs.iter().map(|j| j.uids.len()).sum()
}

/// Whether the jobs can be undone: none deletes for good.
pub fn undoable(jobs: &[Job]) -> bool {
    !jobs.iter().any(|j| j.op == Op::Delete)
}

/// The jobs as the batches they're done in, each folder's UIDs in order, none empty.
pub fn split(jobs: &[Job]) -> Vec<Job> {
    let mut out = Vec::new();
    for j in jobs {
        let mut uids = j.uids.clone();
        uids.sort_unstable();
        uids.dedup();
        for c in uids.chunks(BATCH) {
            out.push(Job { folder: j.folder.clone(), uids: c.to_vec(), op: j.op.clone() });
        }
    }
    out
}

/// The search for the messages in `set` that a flag change would change.
fn lacking(set: &str, flag: &str, on: bool) -> String {
    let key = match (flag.to_ascii_lowercase().as_str(), on) {
        ("\\seen", true) => "UNSEEN".to_string(),
        ("\\seen", false) => "SEEN".into(),
        ("\\flagged", true) => "UNFLAGGED".into(),
        ("\\flagged", false) => "FLAGGED".into(),
        ("\\answered", true) => "UNANSWERED".into(),
        ("\\answered", false) => "ANSWERED".into(),
        (_, true) => format!("UNKEYWORD {flag}"),
        (_, false) => format!("KEYWORD {flag}"),
    };
    format!("UID {set} {key}")
}

/// Move, trying again once after making the folder when the server says it isn't there.
fn move_making(imap: &mut Imap, uids: &[u32], dest: &str) -> Result<Vec<(u32, u32)>, String> {
    imap.move_mapped(uids, dest).or_else(|e| {
        if e.contains("TRYCREATE") || e.to_ascii_lowercase().contains("exist") {
            imap.create(dest)?;
            imap.move_mapped(uids, dest)
        } else {
            Err(e)
        }
    })
}

/// The Message-IDs of messages in the open folder, by UID.
fn message_ids(imap: &mut Imap, uids: &[u32]) -> Result<Vec<(u32, String)>, String> {
    let got = imap.fetch(&uid_set(uids), "(UID BODY.PEEK[HEADER.FIELDS (MESSAGE-ID)])")?;
    Ok(got.into_iter().filter_map(|f| Some((f.uid, crate::mime::parse(f.body.as_deref()?).message_id)).filter(|(_, id)| !id.is_empty())).collect())
}

fn one(imap: &mut Imap, b: &Job) -> Result<Done, String> {
    let mut d = Done { folder: b.folder.clone(), op: b.op.clone(), uids: b.uids.clone(), moved: Vec::new(), ids: Vec::new() };
    match &b.op {
        Op::Move(dest) => {
            let ids = if imap.has("UIDPLUS") { Vec::new() } else { message_ids(imap, &b.uids)? };
            let map = move_making(imap, &b.uids, dest)?;
            if map.is_empty() {
                d.ids = ids.into_iter().map(|(_, id)| id).collect();
            } else {
                (d.uids, d.moved) = map.into_iter().unzip();
            }
        }
        Op::Delete => imap.expunge(&b.uids)?,
        Op::Flag(flag, on) => {
            d.uids = imap.search(&lacking(&uid_set(&b.uids), flag, *on))?;
            imap.store(&d.uids, *on, &[flag])?;
        }
    }
    Ok(d)
}

/// Do the jobs in batches. `progress` is told how many messages are done after each batch;
/// `stop` ends it between batches.
pub fn apply(imap: &mut Imap, jobs: &[Job], stop: &AtomicBool, progress: &mut dyn FnMut(usize)) -> Outcome {
    let mut out = Outcome::default();
    let mut open = String::new();
    let mut count = 0;
    for b in split(jobs) {
        if stop.load(Ordering::Relaxed) {
            out.stopped = true;
            break;
        }
        if b.folder != open {
            if let Err(e) = imap.select(&b.folder, false) {
                out.failed.push((b, e));
                open.clear();
                continue;
            }
            open = b.folder.clone();
        }
        count += b.uids.len();
        match one(imap, &b) {
            Ok(d) => out.done.push(d),
            Err(e) => out.failed.push((b, e)),
        }
        progress(count);
    }
    out
}

/// A move to take back whose messages have to be found by Message-ID first: where they are,
/// their ids, and where they go back to.
#[derive(Clone, Debug, PartialEq)]
pub struct Lookup {
    pub folder: String,
    pub ids: Vec<String>,
    pub back: String,
}

/// What takes back what was done: moves back, and flags set the other way. Deleting for good
/// can't be taken back and is left out.
pub fn reverse(done: &[Done]) -> (Vec<Job>, Vec<Lookup>) {
    let (mut jobs, mut lookups) = (Vec::new(), Vec::new());
    for d in done {
        match &d.op {
            Op::Move(dest) if !d.moved.is_empty() => jobs.push(Job { folder: dest.clone(), uids: d.moved.clone(), op: Op::Move(d.folder.clone()) }),
            Op::Move(dest) if !d.ids.is_empty() => lookups.push(Lookup { folder: dest.clone(), ids: d.ids.clone(), back: d.folder.clone() }),
            Op::Flag(f, on) if !d.uids.is_empty() => jobs.push(Job { folder: d.folder.clone(), uids: d.uids.clone(), op: Op::Flag(f.clone(), !on) }),
            _ => {}
        }
    }
    // One job per folder and change, so the batches are as full as they can be.
    let mut merged: Vec<Job> = Vec::new();
    for j in jobs {
        match merged.iter_mut().find(|m| m.folder == j.folder && m.op == j.op) {
            Some(m) => m.uids.extend(j.uids),
            None => merged.push(j),
        }
    }
    (merged, lookups)
}

/// The search for any of these Message-IDs.
pub fn ids_criteria(ids: &[String]) -> String {
    let one = |id: &String| format!("HEADER Message-ID {}", quote(id));
    let mut it = ids.iter().rev();
    let Some(last) = it.next() else { return "ALL".into() };
    it.fold(one(last), |acc, id| format!("OR {} {acc}", one(id)))
}

/// Take back what `done` did.
pub fn undo(imap: &mut Imap, done: &[Done], progress: &mut dyn FnMut(usize)) -> Outcome {
    let (mut jobs, lookups) = reverse(done);
    let mut failed = Vec::new();
    for l in lookups {
        let mut uids = Vec::new();
        let found = imap.select(&l.folder, true).and_then(|_| {
            for c in l.ids.chunks(20) {
                uids.extend(imap.search(&ids_criteria(c))?);
            }
            Ok(())
        });
        let job = Job { folder: l.folder, uids, op: Op::Move(l.back) };
        match found {
            Ok(()) => jobs.push(job),
            Err(e) => failed.push((job, e)),
        }
    }
    let mut out = apply(imap, &jobs, &AtomicBool::new(false), progress);
    out.failed.extend(failed);
    out
}

/// Every message on the server that matches `filter` in these folders: each folder's UIDs.
pub fn search(imap: &mut Imap, folders: &[String], filter: &Filter, today: NaiveDate) -> Result<Found, String> {
    let criteria = filter.criteria(today);
    let mut out = Vec::new();
    for f in folders {
        imap.select(f, true)?;
        let uids = imap.search(&criteria)?;
        if !uids.is_empty() {
            out.push((f.clone(), uids));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job(folder: &str, uids: std::ops::RangeInclusive<u32>, op: Op) -> Job {
        Job { folder: folder.into(), uids: uids.collect(), op }
    }

    #[test]
    fn batches_of_uids() {
        let archive = Op::Move("Archive".into());
        let mut inbox = job("INBOX", 1..=600, archive.clone());
        inbox.uids.extend([5, 3]);
        let jobs = vec![inbox, job("Work", 1..=10, archive.clone())];
        let b = split(&jobs);
        assert_eq!(b.iter().map(|b| (b.folder.as_str(), b.uids.len())).collect::<Vec<_>>(), vec![("INBOX", 250), ("INBOX", 250), ("INBOX", 100), ("Work", 10)]);
        assert_eq!(b[1].uids[0], 251);
        assert_eq!(total(&jobs), 612);
        assert!(undoable(&jobs) && !undoable(&[job("Trash", 1..=2, Op::Delete)]));
        assert!(split(&[Job { folder: "INBOX".into(), uids: vec![], op: archive }]).is_empty());
    }

    #[test]
    fn the_search_for_messages_a_flag_would_change() {
        assert_eq!(lacking("1:5", "\\Seen", true), "UID 1:5 UNSEEN");
        assert_eq!(lacking("1:5", "\\Seen", false), "UID 1:5 SEEN");
        assert_eq!(lacking("7", "\\Flagged", true), "UID 7 UNFLAGGED");
        assert_eq!(lacking("7", "$Junk", false), "UID 7 KEYWORD $Junk");
    }

    #[test]
    fn undo_moves_back_and_flips_flags() {
        let done = vec![
            Done { folder: "INBOX".into(), op: Op::Move("Archive".into()), uids: vec![1, 2], moved: vec![40, 41], ids: vec![] },
            Done { folder: "INBOX".into(), op: Op::Move("Archive".into()), uids: vec![3], moved: vec![42], ids: vec![] },
            Done { folder: "Work".into(), op: Op::Move("Archive".into()), uids: vec![9], moved: vec![], ids: vec!["<a@x>".into()] },
            Done { folder: "INBOX".into(), op: Op::Flag("\\Seen".into(), true), uids: vec![5], moved: vec![], ids: vec![] },
            Done { folder: "INBOX".into(), op: Op::Flag("\\Seen".into(), true), uids: vec![], moved: vec![], ids: vec![] },
            Done { folder: "Trash".into(), op: Op::Delete, uids: vec![7], moved: vec![], ids: vec![] },
        ];
        let (jobs, lookups) = reverse(&done);
        assert_eq!(jobs, vec![job("Archive", 40..=42, Op::Move("INBOX".into())), job("INBOX", 5..=5, Op::Flag("\\Seen".into(), false))]);
        assert_eq!(lookups, vec![Lookup { folder: "Archive".into(), ids: vec!["<a@x>".into()], back: "Work".into() }]);
    }

    #[test]
    fn finding_messages_by_id() {
        assert_eq!(ids_criteria(&["<a@x>".into()]), "HEADER Message-ID \"<a@x>\"");
        assert_eq!(ids_criteria(&["<a@x>".into(), "<b@x>".into(), "<c@x>".into()]), "OR HEADER Message-ID \"<a@x>\" OR HEADER Message-ID \"<b@x>\" HEADER Message-ID \"<c@x>\"");
    }

    #[test]
    fn outcomes_count_messages() {
        let o = Outcome { done: vec![Done { folder: "INBOX".into(), op: Op::Delete, uids: vec![1, 2, 3], moved: vec![], ids: vec![] }], failed: vec![(job("Work", 1..=2, Op::Delete), "NO".into())], stopped: false };
        assert_eq!((o.changed(), o.missed()), (3, 2));
    }
}
