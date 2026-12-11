//! Many conversations at once. Ctrl-click and Space pick one more, Shift-click and Shift+arrows
//! pick a run, Ctrl+A picks the whole list and Esc lets go; a box on a row's picture picks it
//! too. With more than one picked, the conversation's place shows how many, with the actions.
//! During a search, Select All Matching takes in every match on the server as well. The actions
//! (Archive, Delete, Move To, Mark as Read or Unread, Star, Junk) are made here at once and taken
//! to the server in batches (`rivet_mailbox::bulk`), with one Undo for the whole batch.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use eframe::egui::{self, Rect, Sense, Stroke, Vec2};
use rivet_look::fonts::ui_font;
use rivet_look::palette::mix;
use rivet_look::theme::r_md;
use rivet_mailbox::bulk::{self, Done, Job, Op};
use rivet_mailbox::cache::{Action, LOCAL_UID};
use rivet_mailbox::filter::{self, Filter, Term};
use rivet_mailbox::imap::Role;
use rivet_mailbox::mime::Addr;
use rivet_mailbox::sync;

use super::status::{Fix, Level};
use super::{Conv, MailApp};
use crate::worker::Reply;

/// The conversations picked, in the order of the list, and where a Shift-click's run starts.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Picks {
    pub keys: Vec<u64>,
    pub anchor: Option<u64>,
}

impl Picks {
    pub fn many(&self) -> bool {
        self.keys.len() > 1
    }

    pub fn clear(&mut self) {
        self.keys.clear();
        self.anchor = None;
    }

    /// Ctrl-click, Space: one more, or one fewer. The open conversation is picked first.
    pub fn toggle(&mut self, open: Option<u64>, k: u64) {
        if self.keys.is_empty()
            && let Some(o) = open
            && o != k
        {
            self.keys.push(o);
        }
        match self.keys.iter().position(|x| *x == k) {
            Some(i) => {
                self.keys.remove(i);
            }
            None => self.keys.push(k),
        }
        self.anchor = Some(k);
    }

    /// Shift-click, Shift+arrows: every conversation from where the run started to `k`.
    pub fn range(&mut self, list: &[u64], open: Option<u64>, k: u64) {
        let anchor = self.anchor.or(open).unwrap_or(k);
        let pos = |x: u64| list.iter().position(|y| *y == x);
        match (pos(anchor), pos(k)) {
            (Some(a), Some(b)) => {
                self.keys = list[a.min(b)..=a.max(b)].to_vec();
                self.anchor = Some(anchor);
            }
            _ => {
                self.keys = vec![k];
                self.anchor = Some(k);
            }
        }
    }

    /// Ctrl+A: the whole list.
    pub fn all(&mut self, list: &[u64]) {
        self.keys = list.to_vec();
        self.anchor = list.first().copied();
    }

    /// After the list changed, those no longer in it are let go.
    pub fn keep(&mut self, list: &HashSet<u64>) {
        self.keys.retain(|k| list.contains(k));
        if self.anchor.is_some_and(|a| !list.contains(&a)) {
            self.anchor = self.keys.first().copied();
        }
    }
}

/// What's done to the picked conversations.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Change {
    Archive,
    Delete,
    /// To the folder of this name.
    Move(String),
    /// Read (true) or unread.
    Read(bool),
    Star(bool),
    /// To Junk (true), or out of it to the inbox.
    Junk(bool),
}

impl Change {
    fn removes(&self) -> bool {
        matches!(self, Change::Archive | Change::Delete | Change::Move(_) | Change::Junk(_))
    }

    /// The words for it: under way, done, and in "couldn't be …".
    fn words(&self, shown: &str) -> (String, String, String) {
        let w = |a: &str, b: &str, c: &str| (a.to_string(), b.to_string(), c.to_string());
        match self {
            Change::Archive => w("Archiving", "Archived", "archived"),
            Change::Delete => w("Deleting", "Deleted", "deleted"),
            Change::Move(_) => (format!("Moving to {shown}"), format!("Moved to {shown}"), "moved".into()),
            Change::Read(true) => w("Marking as read", "Marked as read", "marked as read"),
            Change::Read(false) => w("Marking as unread", "Marked as unread", "marked as unread"),
            Change::Star(true) => w("Starring", "Starred", "starred"),
            Change::Star(false) => w("Unstarring", "Unstarred", "unstarred"),
            Change::Junk(true) => w("Moving to Junk", "Moved to Junk", "moved to Junk"),
            Change::Junk(false) => w("Moving to the inbox", "Moved to the inbox", "moved to the inbox"),
        }
    }
}

/// A count of things, with its noun: "1 conversation", "1,240 messages".
pub(super) fn count(n: usize, noun: &str) -> String {
    format!("{} {noun}{}", number(n), if n == 1 { "" } else { "s" })
}

/// A number with its thousands marked: "1,240".
pub(super) fn number(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// Every match of a search on the server, found for Select All Matching.
pub(super) struct Matching {
    pub query: String,
    /// Each folder's matches, once the server has said.
    pub found: Option<Result<bulk::Found, String>>,
    /// They're all picked.
    pub on: bool,
}

impl Matching {
    pub fn total(&self) -> usize {
        match &self.found {
            Some(Ok(f)) => f.iter().map(|(_, u)| u.len()).sum(),
            _ => 0,
        }
    }
}

/// What a change comes to: the batches for the server, the messages hidden here at once and
/// the flags set here at once.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Plan {
    pub jobs: Vec<Job>,
    pub hide: Vec<(String, Vec<u32>)>,
    pub local: Vec<Action>,
}

/// A batch of changes on its way to the server, or done and still to be undone.
pub(super) struct Batch {
    pub id: u64,
    /// The account's id.
    pub acct: String,
    pub change: Change,
    /// "12 conversations", "1,240 messages".
    pub what: String,
    pub doing: String,
    pub done_word: String,
    pub missed_word: String,
    pub plan: Plan,
    pub total: usize,
    pub stop: Arc<AtomicBool>,
    pub running: bool,
    pub done: Vec<Done>,
    pub failed: Vec<Job>,
    /// Started by Mail itself (`start_batch`).
    pub quiet: bool,
    /// Batches started by one change are one group, undone together: a change to conversations
    /// in several accounts makes a batch for each.
    pub group: u64,
}

#[derive(Default)]
pub(super) struct State {
    pub picks: Picks,
    pub matching: Option<Matching>,
    pub batches: Vec<Batch>,
    pub next: u64,
    /// The group the next batches join, while one change starts several.
    pub group: Option<u64>,
    /// Messages hidden while a change takes them away, by account id and folder.
    pub hidden: HashMap<(String, String), HashSet<u32>>,
    /// The Move To window is open.
    pub moving: bool,
    /// The folder picked in the Move To window, by its place in the list.
    pub move_pick: usize,
    /// The suggestion under the search bar the arrows are on.
    pub suggest_pick: usize,
    /// The people mail came from, for `from:` suggestions, and the list version they're for.
    pub known: Option<(u64, Vec<Addr>)>,
    pub contacts: Option<rivet_card::Store>,
    /// Checks: the search bar has the keyboard, so its suggestions show.
    pub focus_search: bool,
}

/// A suggestion under the search bar: what goes in, and its two lines.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Suggestion {
    pub start: usize,
    pub insert: String,
    pub title: String,
    pub detail: String,
}

/// The suggestions for what's typed at the end of `q`: a filter's key, or a person for `from:`
/// and `to:`.
pub(super) fn suggestions(q: &str, people: &mut dyn FnMut(&str) -> Vec<Addr>) -> Vec<Suggestion> {
    if let Some((start, typed)) = filter::typing_person(q) {
        let key = &q[q[..start].rfind(char::is_whitespace).map_or(0, |i| i + 1)..start];
        return people(typed).into_iter().map(|a| Suggestion { start, insert: a.email.clone(), title: if a.name.is_empty() { a.email.clone() } else { a.name.clone() }, detail: if a.name.is_empty() { key.to_string() } else { a.email } }).collect();
    }
    let Some((start, typed)) = filter::typing_key(q) else { return Vec::new() };
    filter::keys_for(typed).into_iter().map(|(k, d)| Suggestion { start, insert: k.to_string(), title: k.to_string(), detail: d.to_string() }).collect()
}

/// The query with a suggestion put in place of what's typed of it.
pub(super) fn complete(q: &str, s: &Suggestion) -> String {
    let mut out = q[..s.start.min(q.len())].to_string();
    out.push_str(&s.insert);
    if !s.insert.ends_with(':') {
        out.push(' ');
    }
    out
}

/// A row's box: empty, or filled with the accent and a tick; lit under the pointer.
pub(super) fn paint_box(p: &egui::Painter, center: egui::Pos2, on: bool, hover: bool, v: &egui::Visuals) {
    let r = Rect::from_center_size(center, Vec2::splat(18.0));
    if !on {
        p.rect_filled(r, rivet_look::theme::r_xs(), if hover { rivet_look::list::hover_fill(v, v.panel_fill) } else { v.extreme_bg_color });
    }
    rivet_look::widgets::paint_check(p, v, r, on, None);
}

/// What a row's menu offers: the actions, with Move To's folders and Junk the right way round.
pub(super) fn row_menu(m: &mut rivet_menu::Menus, folders: &[(String, String)], in_junk: bool, chosen: &mut Option<Change>) {
    fn item(m: &mut rivet_menu::Menus, label: &str, keys: &str, c: Change, chosen: &mut Option<Change>) {
        if m.item(label, keys, true) {
            *chosen = Some(c);
        }
    }
    item(m, "Archive", "E", Change::Archive, chosen);
    item(m, "Delete", "#", Change::Delete, chosen);
    m.menu("Move To", |m| {
        for (name, shown) in folders {
            item(m, shown, "", Change::Move(name.clone()), chosen);
        }
    });
    m.separator();
    item(m, "Mark as Read", "Shift+I", Change::Read(true), chosen);
    item(m, "Mark as Unread", "Shift+U", Change::Read(false), chosen);
    item(m, "Star", "S", Change::Star(true), chosen);
    item(m, "Unstar", "S", Change::Star(false), chosen);
    m.separator();
    if in_junk {
        item(m, "Not Junk", "!", Change::Junk(false), chosen);
    } else {
        item(m, "Junk", "!", Change::Junk(true), chosen);
    }
}

impl MailApp {
    /// More than one conversation is picked, or every match of the search.
    pub(super) fn many(&self) -> bool {
        self.bulk.picks.many() || self.bulk.matching.as_ref().is_some_and(|m| m.on)
    }

    /// What the actions work on: the picked conversations, else the open one.
    pub(super) fn targets(&self) -> Vec<&Conv> {
        if self.many() {
            let picked: HashSet<u64> = self.bulk.picks.keys.iter().copied().collect();
            self.convs.iter().filter(|c| picked.contains(&c.key)).collect()
        } else if self.reading() {
            self.selected.and_then(|k| self.conv(k)).into_iter().collect()
        } else {
            Vec::new()
        }
    }

    /// Whether any target is unread, and whether every one is starred; None with no targets.
    pub(super) fn target_state(&self) -> Option<(bool, bool)> {
        let t = self.targets();
        (!t.is_empty()).then(|| (t.iter().any(|c| c.unread > 0), t.iter().all(|c| c.flagged)))
    }

    /// The open folder is the Junk folder.
    pub(super) fn in_junk(&self) -> bool {
        if let Some(c) = self.combined {
            return c == super::folders::Combined::Spam;
        }
        self.caches.get(self.acct).and_then(|c| c.find(&self.folder).map(|i| c.folders[i].folder.role)) == Some(Role::Junk)
    }

    /// The folders a message can be moved to, by name and as shown.
    /// In a combined view, the account the targets are in; none when they're in several.
    pub(super) fn move_folders(&self) -> Vec<(String, String)> {
        let mut accts = self.targets().into_iter().map(|c| c.acct);
        let ai = match (self.combined, accts.next()) {
            (Some(_), Some(first)) if accts.all(|a| a == first) => first,
            (Some(_), _) => return Vec::new(),
            (None, _) => self.acct,
        };
        let Some(c) = self.caches.get(ai) else { return Vec::new() };
        c.folders.iter().filter(|k| k.folder.selectable() && !matches!(k.folder.role, Role::All | Role::Flagged | Role::Drafts)).map(|k| (k.folder.name.clone(), k.folder.shown())).collect()
    }

    pub(super) fn clear_picks(&mut self) {
        self.bulk.picks.clear();
        if let Some(m) = self.bulk.matching.as_mut() {
            m.on = false;
        }
    }

    /// After the picks changed: more than one leaves the conversation's place to them, one
    /// opens it.
    fn after_pick(&mut self, cursor: Option<u64>) {
        if self.bulk.picks.many() {
            if self.open.is_some() {
                self.select(None);
            }
            self.selected = cursor;
            self.read_due = None;
        } else {
            let one = self.bulk.picks.keys.first().copied();
            self.bulk.picks.clear();
            if one.is_some() {
                self.select(one);
            }
        }
    }

    fn list_keys(&self) -> Vec<u64> {
        self.convs.iter().map(|c| c.key).collect()
    }

    pub(super) fn pick_toggle(&mut self, k: u64) {
        if let Some(m) = self.bulk.matching.as_mut() {
            m.on = false;
        }
        let open = if self.open.is_some() { self.selected } else { None };
        self.bulk.picks.toggle(open, k);
        self.after_pick(Some(k));
    }

    pub(super) fn pick_range(&mut self, k: u64) {
        let list = self.list_keys();
        self.bulk.picks.range(&list, self.selected, k);
        self.after_pick(Some(k));
    }

    pub(super) fn pick_all(&mut self) {
        let list = self.list_keys();
        let cursor = self.selected.or(list.first().copied());
        self.bulk.picks.all(&list);
        self.after_pick(cursor);
    }

    /// A click on a row's box: picks or lets go of it, and with Shift picks every row from
    /// the last one picked.
    pub(super) fn pick_box(&mut self, k: u64, shift: bool) {
        if shift && !self.bulk.picks.keys.is_empty() {
            self.pick_range(k);
        } else {
            self.pick_toggle(k);
        }
    }

    /// A click on a row, with the keys held.
    pub(super) fn row_click(&mut self, k: u64, mods: egui::Modifiers) {
        if mods.command {
            self.pick_toggle(k);
        } else if mods.shift {
            self.pick_range(k);
        } else {
            self.clear_picks();
            self.select(Some(k));
        }
    }

    /// Each frame: picks of conversations gone from the list are let go, and every match is
    /// forgotten when the search changes.
    pub(super) fn tend_picks(&mut self) {
        if !self.bulk.picks.keys.is_empty() {
            let list: HashSet<u64> = self.convs.iter().map(|c| c.key).collect();
            self.bulk.picks.keep(&list);
        }
        if self.bulk.matching.as_ref().is_some_and(|m| self.searched.as_ref().is_none_or(|(q, _)| *q != m.query)) {
            self.bulk.matching = None;
        }
    }

    /// Picking and the actions from the keyboard, when no field has it.
    pub(super) fn pick_keys(&mut self, ctx: &egui::Context, typing: bool) {
        if typing || self.composer.as_ref().is_some_and(|c| c.conv.is_none() && !c.popped) {
            return;
        }
        let (cmd, shift) = ctx.input(|i| (i.modifiers.command, i.modifiers.shift));
        let pressed = |k: egui::Key| ctx.input(|i| i.key_pressed(k));
        let typed = |s: &str| ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Text(t) if t == s)));
        if cmd && pressed(egui::Key::A) && !self.convs.is_empty() && !rivet_look::reading::has_keys(ctx) {
            self.pick_all();
            return;
        }
        if self.bulk.moving {
            return;
        }
        if pressed(egui::Key::Escape) && (!self.bulk.picks.keys.is_empty() || self.bulk.matching.as_ref().is_some_and(|m| m.on)) {
            self.clear_picks();
            let cursor = self.selected;
            self.select(cursor);
        }
        if (pressed(egui::Key::Space) || (!cmd && pressed(egui::Key::X)))
            && let Some(k) = self.selected
        {
            self.pick_toggle(k);
        }
        if shift && !cmd && (pressed(egui::Key::ArrowDown) || pressed(egui::Key::ArrowUp)) {
            let list = self.list_keys();
            let pos = self.selected.and_then(|k| list.iter().position(|x| *x == k));
            let next = match pos {
                Some(p) if pressed(egui::Key::ArrowDown) => (p + 1).min(list.len().saturating_sub(1)),
                Some(p) => p.saturating_sub(1),
                None => 0,
            };
            if let Some(&k) = list.get(next) {
                if self.bulk.picks.keys.is_empty() {
                    self.bulk.picks.anchor = self.selected.or(Some(k));
                }
                self.pick_range(k);
            }
        }
        let Some((_, starred)) = self.target_state() else { return };
        if cmd {
            return;
        }
        if pressed(egui::Key::E) || (!shift && pressed(egui::Key::A)) {
            self.act(Change::Archive);
        } else if pressed(egui::Key::Delete) || typed("#") {
            self.act(Change::Delete);
        } else if shift && pressed(egui::Key::I) {
            self.act(Change::Read(true));
        } else if shift && pressed(egui::Key::U) {
            self.act(Change::Read(false));
        } else if !shift && pressed(egui::Key::S) {
            self.act(Change::Star(!starred));
        } else if typed("!") {
            let j = self.in_junk();
            self.act(Change::Junk(!j));
        } else if !shift && pressed(egui::Key::V) {
            self.bulk.moving = true;
        }
    }

    /// Do a change to the targets: the open conversation on its own as before, many in a batch.
    pub(super) fn act(&mut self, change: Change) {
        if !self.many() {
            let Some(conv) = self.targets().first().map(|c| (*c).clone()) else { return };
            match change {
                Change::Archive => return self.archive(),
                Change::Delete => return self.delete(),
                Change::Read(on) => return self.mark(&conv, "\\Seen", on),
                Change::Star(on) => return self.mark(&conv, "\\Flagged", on),
                _ => {}
            }
        }
        // A tab or pane the list moved on from: its conversation is changed where it was opened.
        let away = self.selected.filter(|k| !self.many() && !self.in_list(*k)).and(self.home.clone());
        if let Some((ai, folder, view)) = away {
            let list = (self.acct, std::mem::replace(&mut self.folder, folder), self.view, self.combined.take(), self.searched.take());
            (self.acct, self.view) = (ai, view);
            self.act_on(change);
            (self.acct, self.folder, self.view, self.combined, self.searched) = list;
            return;
        }
        self.act_on(change);
    }

    fn act_on(&mut self, change: Change) {
        let convs: Vec<Conv> = self.targets().into_iter().cloned().collect();
        // In a combined view each account's conversations are changed in that account.
        let mut accts: Vec<usize> = convs.iter().map(|c| c.acct).collect();
        accts.dedup();
        accts.sort_unstable();
        accts.dedup();
        if accts.len() > 1 {
            self.bulk.group = Some(self.bulk.next);
        }
        let open = (self.acct, self.folder.clone(), self.view);
        for ai in accts {
            self.follow(ai);
            let mine: Vec<Conv> = convs.iter().filter(|c| c.acct == ai).cloned().collect();
            let plan = self.plan(&change, &mine);
            let what = match self.bulk.matching.as_ref().filter(|m| m.on) {
                Some(_) => count(bulk::total(&plan.jobs), "message"),
                None => count(convs.len(), "conversation"),
            };
            self.run_plan(change.clone(), plan, what);
        }
        if self.bulk.group.take().is_some() {
            (self.acct, self.folder, self.view) = open;
        }
    }

    /// The batches a change to these conversations makes, with what's done here at once.
    pub(super) fn plan(&self, change: &Change, convs: &[Conv]) -> Plan {
        let Some(cache) = self.caches.get(self.acct) else { return Plan::default() };
        let homes = self.homes();
        let hits = self.hits_for(self.acct);
        let flag = matches!(change, Change::Read(_) | Change::Star(_));
        let mut by: BTreeMap<String, BTreeSet<u32>> = BTreeMap::new();
        for c in convs {
            for &(i, j) in &c.items {
                let k = &cache.folders[i];
                let m = &k.messages[j];
                let take = flag
                    || match &hits {
                        Some(h) => h.contains(&(i, m.uid)),
                        None => homes.contains(&i),
                    };
                if take && m.uid < LOCAL_UID {
                    by.entry(k.folder.name.clone()).or_default().insert(m.uid);
                }
            }
        }
        if let Some(Matching { found: Some(Ok(found)), on: true, .. }) = &self.bulk.matching {
            for (f, uids) in found {
                by.entry(f.clone()).or_default().extend(uids);
            }
        }
        let jobs = by
            .into_iter()
            .filter_map(|(folder, uids)| {
                let op = self.op_for(change, &folder)?;
                Some(Job { folder, uids: uids.into_iter().collect(), op })
            })
            .collect();
        self.plan_jobs(jobs)
    }

    /// What a change does to messages in `folder`, or None when it leaves them as they are.
    pub(super) fn op_for(&self, change: &Change, folder: &str) -> Option<Op> {
        let cache = self.caches.get(self.acct)?;
        let role_name = |r: Role, or: &str| cache.by_role(r).map(|i| cache.folders[i].folder.name.clone()).unwrap_or_else(|| or.to_string());
        let to = |dest: String| (dest != folder).then_some(Op::Move(dest));
        match change {
            Change::Archive => to(sync::archive_dest(self.accounts.get(self.acct)?, cache)),
            Change::Delete => match sync::delete_action(cache, folder, Vec::new()) {
                Action::Move { dest, .. } => Some(Op::Move(dest)),
                _ => Some(Op::Delete),
            },
            Change::Move(d) => to(d.clone()),
            Change::Junk(true) => to(role_name(Role::Junk, "Junk")),
            Change::Junk(false) => to(role_name(Role::Inbox, "INBOX")),
            Change::Read(on) => Some(Op::Flag("\\Seen".into(), *on)),
            Change::Star(on) => Some(Op::Flag("\\Flagged".into(), *on)),
        }
    }

    /// The jobs, with the messages kept here they hide and the flags they set here.
    pub(super) fn plan_jobs(&self, jobs: Vec<Job>) -> Plan {
        let mut plan = Plan { jobs, ..Default::default() };
        let Some(cache) = self.caches.get(self.acct) else { return plan };
        for j in &plan.jobs {
            let Some(i) = cache.find(&j.folder) else { continue };
            let wanted: HashSet<u32> = j.uids.iter().copied().collect();
            let here = cache.folders[i].messages.iter().filter(|m| wanted.contains(&m.uid));
            match &j.op {
                Op::Move(_) | Op::Delete => plan.hide.push((j.folder.clone(), here.map(|m| m.uid).collect())),
                Op::Flag(flag, on) => {
                    let uids: Vec<u32> = here.filter(|m| m.flags.iter().any(|f| f.eq_ignore_ascii_case(flag)) != *on).map(|m| m.uid).collect();
                    if !uids.is_empty() {
                        plan.local.push(Action::Flag { folder: j.folder.clone(), uids, flag: flag.clone(), on: *on });
                    }
                }
            }
        }
        plan
    }

    /// Start a batch: made here at once, then on the server.
    pub(super) fn run_plan(&mut self, change: Change, plan: Plan, what: String) {
        self.start_batch(self.acct, change, plan, what, false);
    }

    /// Start a batch for an account. A quiet one (newsletters moved to their folder) leaves
    /// what's picked and open as it is, has no Undo, and checks for mail when it's done.
    pub(super) fn start_batch(&mut self, i: usize, change: Change, plan: Plan, what: String, quiet: bool) {
        if plan.jobs.is_empty() || self.accounts.get(i).is_none() {
            return;
        }
        let acct = self.accounts[i].clone();
        let shown = match &change {
            Change::Move(d) => self.caches[i].find(d).map(|f| self.caches[i].folders[f].folder.shown()).unwrap_or_else(|| d.clone()),
            _ => String::new(),
        };
        let (doing, done_word, missed_word) = change.words(&shown);
        let id = self.bulk.next;
        self.bulk.next += 1;
        self.hide(&acct.id, &plan.hide, true);
        for a in &plan.local {
            let _ = self.caches[i].apply_here(a);
        }
        let stop = Arc::new(AtomicBool::new(false));
        let total = bulk::total(&plan.jobs);
        let fix = if bulk::undoable(&plan.jobs) && !quiet { Fix::UndoBatch } else { Fix::None };
        self.say("", Level::Working, format!("{doing} {what}…"), "", fix);
        if !self.checking {
            self.worker.bulk(acct.clone(), id, plan.jobs.clone(), stop.clone());
        }
        let removes = change.removes();
        // A quiet batch leaves the person's last change there to undo.
        self.bulk.batches.retain(|b| b.running || (quiet && !b.quiet));
        let group = self.bulk.group.unwrap_or(id);
        self.bulk.batches.push(Batch { id, acct: acct.id, change, what, doing, done_word, missed_word, plan, total, stop, running: true, done: Vec::new(), failed: Vec::new(), quiet, group });
        if removes && !quiet {
            self.clear_picks();
            self.bulk.matching = None;
            if self.open.is_some() || self.selected.is_some() {
                self.select(None);
            }
        }
        self.changed();
    }

    /// Hide messages here (or show them again).
    fn hide(&mut self, acct: &str, list: &[(String, Vec<u32>)], on: bool) {
        for (folder, uids) in list {
            let set = self.bulk.hidden.entry((acct.to_string(), folder.clone())).or_default();
            if on {
                set.extend(uids);
            } else {
                for u in uids {
                    set.remove(u);
                }
            }
        }
        self.bulk.hidden.retain(|_, s| !s.is_empty());
        self.changed();
    }

    /// Whether a message is hidden while a change takes it away.
    pub(super) fn hidden_in(&self, acct: usize, folder: &str) -> Option<&HashSet<u32>> {
        let id = self.accounts.get(acct)?.id.clone();
        self.bulk.hidden.get(&(id, folder.to_string()))
    }

    /// Put flags set here back as they were.
    fn unflag(&mut self, i: usize, local: &[Action]) {
        for a in local {
            if let Action::Flag { folder, uids, flag, on } = a {
                let _ = self.caches[i].apply_here(&Action::Flag { folder: folder.clone(), uids: uids.clone(), flag: flag.clone(), on: !on });
            }
        }
    }

    /// After an account's mail was read again: messages the server no longer has stop being
    /// hidden, and changes still on their way are made again on what was read.
    pub(super) fn after_reread(&mut self, i: usize) {
        let Some(id) = self.accounts.get(i).map(|a| a.id.clone()) else { return };
        let cache = &self.caches[i];
        for ((a, folder), set) in self.bulk.hidden.iter_mut() {
            if *a == id {
                let have: HashSet<u32> = cache.find(folder).map(|fi| cache.folders[fi].messages.iter().map(|m| m.uid).collect()).unwrap_or_default();
                set.retain(|u| have.contains(u));
            }
        }
        self.bulk.hidden.retain(|_, s| !s.is_empty());
        let local: Vec<Action> = self.bulk.batches.iter().filter(|b| b.running && b.acct == id).flat_map(|b| b.plan.local.clone()).collect();
        for a in &local {
            let _ = self.caches[i].apply_here(a);
        }
    }

    pub(super) fn bulk_reply(&mut self, r: Reply) {
        match r {
            Reply::BulkProgress { batch, done } => {
                let Some(b) = self.bulk.batches.iter().find(|b| b.id == batch) else { return };
                if b.total <= bulk::BATCH || !b.running || b.stop.load(Ordering::Relaxed) {
                    return;
                }
                let text = format!("{} {} of {}…", b.doing, number(done), count(b.total, "message"));
                if self.lines.lines().any(|n| n.who.is_empty() && n.mark == rivet_look::status::Mark::Working && Fix::of(n) == Fix::UndoBatch) {
                    self.say("", Level::Working, text, "", Fix::UndoBatch);
                }
            }
            Reply::BulkDone { batch, outcome, undone } => {
                let Some(bi) = self.bulk.batches.iter().position(|b| b.id == batch) else { return };
                self.bulk.batches[bi].running = false;
                let i = self.accounts.iter().position(|a| a.id == self.bulk.batches[bi].acct);
                if let Some(u) = undone {
                    self.say_undone(u.missed(), u.failed.first().map(|f| f.1.clone()).unwrap_or_default());
                    if let Some(i) = i {
                        self.sync(i);
                    }
                    return;
                }
                let b = &mut self.bulk.batches[bi];
                let (failed, problem): (Vec<Job>, String) = match outcome {
                    Ok(out) => {
                        b.done = out.done;
                        let problem = out.failed.iter().map(|f| f.1.clone()).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>().join("; ");
                        (out.failed.into_iter().map(|f| f.0).collect(), problem)
                    }
                    Err(e) => (b.plan.jobs.clone(), e),
                };
                b.failed = failed.clone();
                let (acct, what, done_word, missed_word, undoable, quiet) = (b.acct.clone(), b.what.clone(), b.done_word.clone(), b.missed_word.clone(), bulk::undoable(&b.plan.jobs), b.quiet);
                if failed.is_empty() {
                    let changed: usize = b.done.iter().map(|d| d.uids.len()).sum();
                    let fix = if undoable && changed > 0 && !quiet { Fix::UndoBatch } else { Fix::None };
                    self.say("", Level::Done, format!("{done_word} {what}."), "", fix);
                    if quiet && let Some(i) = i {
                        self.sync(i);
                    }
                    return;
                }
                // What failed shows again, as it is on the server.
                let back = self.plan_jobs(failed.clone());
                self.hide(&acct, &back.hide, false);
                if let Some(i) = i {
                    let undo: Vec<Action> = self.bulk.batches[bi].plan.local.iter().filter(|a| back.local.iter().all(|l| l != *a)).cloned().collect();
                    let missed: HashMap<String, HashSet<u32>> = failed.iter().map(|j| (j.folder.clone(), j.uids.iter().copied().collect())).collect();
                    let undo: Vec<Action> = undo
                        .into_iter()
                        .filter_map(|a| match a {
                            Action::Flag { folder, uids, flag, on } => {
                                let uids: Vec<u32> = uids.into_iter().filter(|u| missed.get(&folder).is_some_and(|m| m.contains(u))).collect();
                                (!uids.is_empty()).then_some(Action::Flag { folder, uids, flag, on })
                            }
                            other => Some(other),
                        })
                        .collect();
                    self.unflag(i, &undo);
                    self.changed();
                }
                let n = bulk::total(&failed);
                self.say("", Level::Problem, format!("{} couldn't be {missed_word}.", count(n, "message")), problem, Fix::TryAgain);
            }
            Reply::BulkUndone { batch, outcome } => {
                let acct = self.bulk.batches.iter().find(|b| b.id == batch).map(|b| b.acct.clone());
                self.bulk.batches.retain(|b| b.id != batch);
                match outcome {
                    Ok(u) => self.say_undone(u.missed(), u.failed.first().map(|f| f.1.clone()).unwrap_or_default()),
                    Err(e) => self.say("", Level::Problem, "Couldn't undo. Check the connection and try the change again.", e, Fix::None),
                }
                if let Some(i) = acct.and_then(|id| self.accounts.iter().position(|a| a.id == id)) {
                    self.sync(i);
                }
            }
            Reply::Matched { query, found } => {
                if let Some(m) = self.bulk.matching.as_mut().filter(|m| m.query == query) {
                    m.found = Some(found);
                }
            }
            _ => {}
        }
    }

    fn say_undone(&mut self, missed: usize, problem: String) {
        if missed == 0 {
            self.say("", Level::Done, "Undone.", "", Fix::None);
        } else {
            self.say("", Level::Problem, format!("{} couldn't be put back.", count(missed, "message")), problem, Fix::None);
        }
    }

    /// Undo the newest change: its batches shown as they were here at once, then taken back on
    /// the server.
    pub(super) fn undo_batch(&mut self) {
        let Some(newest) = self.bulk.batches.iter().rfind(|b| !b.quiet) else { return };
        let group = newest.group;
        let ids: Vec<u64> = self.bulk.batches.iter().filter(|b| !b.quiet && b.group == group).map(|b| b.id).collect();
        for id in ids {
            self.undo_one(id);
        }
    }

    fn undo_one(&mut self, batch: u64) {
        let Some(bi) = self.bulk.batches.iter().position(|b| b.id == batch) else { return };
        let (acct, hide, local, running, id, done) = {
            let b = &self.bulk.batches[bi];
            (b.acct.clone(), b.plan.hide.clone(), b.plan.local.clone(), b.running, b.id, b.done.clone())
        };
        self.hide(&acct, &hide, false);
        if let Some(i) = self.accounts.iter().position(|a| a.id == acct) {
            self.unflag(i, &local);
            self.bulk.batches[bi].plan.local.clear();
            if running {
                self.bulk.batches[bi].stop.store(true, Ordering::Relaxed);
            } else if !self.checking {
                self.worker.bulk_undo(self.accounts[i].clone(), id, done);
            }
        }
        self.say("", Level::Working, "Undoing…", "", Fix::None);
        self.changed();
    }

    /// Try the part of the newest batch that failed again.
    pub(super) fn try_again(&mut self) {
        let Some(b) = self.bulk.batches.last() else { return };
        let (failed, change, acct) = (b.failed.clone(), b.change.clone(), b.acct.clone());
        if let Some(i) = self.accounts.iter().position(|a| a.id == acct) {
            self.acct = i;
        }
        let what = count(bulk::total(&failed), "message");
        let plan = self.plan_jobs(failed);
        self.run_plan(change, plan, what);
    }

    /// Every match on the server, looked for once the whole list of a search is picked.
    fn look_for_matching(&mut self) {
        let Some((q, _)) = self.searched.clone() else { return };
        if self.bulk.matching.as_ref().is_some_and(|m| m.query == q) {
            return;
        }
        let Some(cache) = self.caches.get(self.acct) else { return };
        let f = Filter::parse(&q);
        let folders: Vec<String> = f.scope(&cache.folders).into_iter().map(|i| cache.folders[i].folder.name.clone()).collect();
        self.bulk.matching = Some(Matching { query: q.clone(), found: None, on: false });
        if !self.checking
            && let Some(a) = self.accounts.get(self.acct).cloned()
        {
            self.worker.find_all(a, q, folders);
        }
    }

    /// The bar over a search's list with all of it picked: Select All Matching takes in every
    /// match on the server too.
    pub(super) fn matching_bar(&mut self, ui: &mut egui::Ui) {
        let Some((_, hits)) = self.searched.as_ref() else { return };
        // Every match on the server is looked for in one account, never across a combined view.
        if self.combined.is_some() {
            return;
        }
        let all_here = !self.convs.is_empty() && self.bulk.picks.keys.len() == self.convs.len();
        if !all_here {
            return;
        }
        let here = hits.iter().map(Vec::len).sum::<usize>();
        self.look_for_matching();
        let Some(m) = self.bulk.matching.as_ref() else { return };
        let (total, on) = (m.total(), m.on);
        if !on && total <= here {
            return;
        }
        let v = ui.visuals().clone();
        let mut click = None;
        egui::Frame::new().fill(mix(v.panel_fill, v.selection.bg_fill, 0.12)).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(10, 7)).outer_margin(egui::Margin { left: 12, right: 6, top: 0, bottom: 6 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                if on {
                    ui.label(egui::RichText::new(format!("All {} selected.", count(total, "matching message"))).size(13.0).color(v.text_color()));
                    if ui.link("Clear Selection").clicked() {
                        click = Some(false);
                    }
                } else {
                    ui.label(egui::RichText::new(format!("{} selected.", count(self.convs.len(), "conversation"))).size(13.0).color(v.text_color()));
                    if ui.link(format!("Select All {} Matching", number(total))).clicked() {
                        click = Some(true);
                    }
                }
            });
        });
        match click {
            Some(true) => {
                if let Some(m) = self.bulk.matching.as_mut() {
                    m.on = true;
                }
                self.selected = self.selected.or(self.convs.first().map(|c| c.key));
                if self.open.is_some() {
                    let cursor = self.selected;
                    self.select(None);
                    self.selected = cursor;
                }
            }
            Some(false) => self.clear_picks(),
            None => {}
        }
    }

    /// The filters in a search, as chips under the list's title; ✕ takes one away.
    pub(super) fn filter_chips(&mut self, ui: &mut egui::Ui) {
        if self.searched.is_none() {
            return;
        }
        let parts = filter::split(&self.query);
        if !parts.iter().any(|p| !matches!(p.1, Term::Word(_))) {
            return;
        }
        let v = ui.visuals().clone();
        let mut drop = None;
        ui.horizontal_wrapped(|ui| {
            ui.add_space(12.0);
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
            for (k, (_, t)) in parts.iter().enumerate() {
                if matches!(t, Term::Word(_)) {
                    continue;
                }
                egui::Frame::new().fill(mix(v.panel_fill, v.selection.bg_fill, 0.16)).corner_radius(r_md()).inner_margin(egui::Margin { left: 9, right: 4, top: 3, bottom: 3 }).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(t.label()).size(12.5).color(v.text_color()));
                        let (r, resp) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::click());
                        let col = if resp.hovered() { v.strong_text_color() } else { v.weak_text_color() };
                        let (c, d) = (r.center(), 3.5);
                        for (a, b) in [(Vec2::new(-d, -d), Vec2::new(d, d)), (Vec2::new(-d, d), Vec2::new(d, -d))] {
                            ui.painter().line_segment([c + a, c + b], Stroke::new(1.4, col));
                        }
                        if resp.on_hover_text("Remove this filter").clicked() {
                            drop = Some(k);
                        }
                    });
                });
            }
        });
        ui.add_space(4.0);
        if let Some(k) = drop {
            let rest: Vec<String> = parts.iter().enumerate().filter(|(i, _)| *i != k).map(|(_, p)| p.0.clone()).collect();
            self.query = filter::join(&rest);
        }
    }

    /// The people to suggest for `from:` and `to:`: contacts, then those mail came from.
    fn people_for(&mut self, typed: &str) -> Vec<Addr> {
        if self.bulk.known.as_ref().is_none_or(|k| k.0 != self.version) {
            let mut seen = HashSet::new();
            let mut known = Vec::new();
            if let Some(c) = self.caches.get(self.acct) {
                for k in &c.folders {
                    for m in k.messages.iter().rev() {
                        for a in &m.from {
                            if seen.insert(a.email.to_lowercase()) {
                                known.push(a.clone());
                            }
                        }
                    }
                }
            }
            self.bulk.known = Some((self.version, known));
        }
        if self.bulk.contacts.is_none() && !self.checking {
            self.bulk.contacts = Some(rivet_card::Store::open(&rivet_card::default_root()));
        }
        let book: Vec<Addr> = self.bulk.contacts.as_ref().map(|s| s.suggest(typed, 6).into_iter().map(|h| Addr::new(&h.name, &h.email)).collect()).unwrap_or_default();
        super::recipients::suggest(typed, &book, &self.bulk.known.as_ref().map(|k| k.1.clone()).unwrap_or_default(), &[], 6)
    }

    /// The search bar's suggestions for what's being typed.
    pub(super) fn search_suggestions(&mut self) -> Vec<Suggestion> {
        let q = self.query.clone();
        suggestions(&q, &mut |t| self.people_for(t))
    }

    /// The suggestions under the search bar, picked with the arrows and Enter or a click.
    pub(super) fn suggest_popup(&mut self, out: &rivet_look::search::SearchOutput, hits: &[Suggestion]) {
        use rivet_look::search::SearchKey;
        let open = (out.response.has_focus() || self.bulk.focus_search) && !hits.is_empty();
        if !open {
            self.bulk.suggest_pick = 0;
            return;
        }
        let n = hits.len();
        let pick = &mut self.bulk.suggest_pick;
        *pick = (*pick).min(n - 1);
        let mut chosen = None;
        match out.key {
            Some(SearchKey::Down) => *pick = (*pick + 1) % n,
            Some(SearchKey::Up) => *pick = (*pick + n - 1) % n,
            Some(SearchKey::Enter) => chosen = Some(*pick),
            _ => {}
        }
        let on = *pick;
        let v = out.response.ctx.global_style().visuals.clone();
        egui::Popup::from_response(&out.response).id(egui::Id::unique("mail-search-suggest")).open(true).close_behavior(egui::PopupCloseBehavior::IgnoreClicks).width(out.response.rect.width().max(280.0)).show(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for (k, h) in hits.iter().enumerate() {
                let (rect, r) = ui.allocate_exact_size(Vec2::new(ui.available_width().max(260.0), 40.0), Sense::click());
                if k == on || r.hovered() {
                    ui.painter().rect_filled(rect, rivet_look::theme::r_sm(), if k == on { v.selection.bg_fill.gamma_multiply(0.6) } else { v.widgets.hovered.weak_bg_fill });
                }
                ui.painter().text(rect.left_top() + Vec2::new(10.0, 12.0), egui::Align2::LEFT_CENTER, &h.title, ui_font(13.5), v.strong_text_color());
                ui.painter().text(rect.left_top() + Vec2::new(10.0, 29.0), egui::Align2::LEFT_CENTER, &h.detail, ui_font(12.0), v.weak_text_color());
                if r.clicked() {
                    chosen = Some(k);
                }
            }
        });
        if let Some(k) = chosen {
            self.query = complete(&self.query, &hits[k]);
            self.bulk.suggest_pick = 0;
            let id = out.response.id;
            out.response.request_focus();
            let ctx = out.response.ctx.clone();
            if let Some(mut st) = egui::text_edit::TextEditState::load(&ctx, id) {
                let end = egui::text::CCursor::new(self.query.chars().count());
                st.cursor.set_char_range(Some(egui::text::CCursorRange::one(end)));
                st.store(&ctx, id);
            }
        }
    }

    /// With more than one conversation picked: how many, and what can be done to them.
    pub(super) fn selection_pane(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        let matching = self.bulk.matching.as_ref().filter(|m| m.on).map(|m| m.total());
        let title = match matching {
            Some(n) => format!("{} selected", count(n, "message")),
            None => format!("{} selected", count(self.bulk.picks.keys.len(), "conversation")),
        };
        let (unread, starred) = self.target_state().unwrap_or((false, false));
        let junk = self.in_junk();
        let mut chosen = None;
        let mut moving = false;
        let mut clear = false;
        let split = self.split_picks();
        let mut splitting = None;
        ui.add_space(ui.available_height() * 0.28);
        ui.vertical_centered(|ui| {
            ui.label(egui::RichText::new(title).font(ui_font(20.0)).color(v.strong_text_color()));
            ui.add_space(18.0);
            let w = 220.0;
            let button = |ui: &mut egui::Ui, label: &str, keys: &str| ui.add_sized([w, 32.0], egui::Button::new(label).shortcut_text(egui::RichText::new(keys).color(v.weak_text_color()))).clicked();
            if button(ui, "Archive", "E") {
                chosen = Some(Change::Archive);
            }
            if button(ui, "Delete", "#") {
                chosen = Some(Change::Delete);
            }
            if button(ui, "Move To…", "V") {
                moving = true;
            }
            if button(ui, if unread { "Mark as Read" } else { "Mark as Unread" }, if unread { "Shift+I" } else { "Shift+U" }) {
                chosen = Some(Change::Read(unread));
            }
            if button(ui, if starred { "Unstar" } else { "Star" }, "S") {
                chosen = Some(Change::Star(!starred));
            }
            if button(ui, if junk { "Not Junk" } else { "Junk" }, "!") {
                chosen = Some(Change::Junk(!junk));
            }
            if let Some(keys) = split.as_ref()
                && button(ui, "Split", "")
            {
                splitting = Some(keys.clone());
            }
            ui.add_space(10.0);
            if ui.link("Clear Selection").clicked() {
                clear = true;
            }
        });
        if moving {
            self.bulk.moving = true;
        }
        if clear {
            self.clear_picks();
        }
        if let Some(keys) = splitting {
            self.split_convs(&keys);
        }
        if let Some(c) = chosen {
            self.act(c);
        }
    }

    /// The Move To window: the folders, the open one left out.
    pub(super) fn move_window(&mut self, ctx: &egui::Context) {
        if !self.bulk.moving {
            return;
        }
        if self.target_state().is_none() {
            self.bulk.moving = false;
            return;
        }
        let folders: Vec<(String, String)> = self.move_folders().into_iter().filter(|(n, _)| *n != self.folder).collect();
        let mut pick = self.bulk.move_pick.min(folders.len().saturating_sub(1));
        let mut now = false;
        let q = rivet_look::dialog::Question::new("Move to a folder", "Move");
        let answer = rivet_look::dialog::confirm_with(ctx, "mail-move-to", &q, |ui| {
            egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                for (i, (_, shown)) in folders.iter().enumerate() {
                    let r = rivet_look::list::row(ui, None, shown, "", i == pick);
                    if r.clicked() {
                        pick = i;
                    }
                    now |= r.double_clicked();
                }
            });
        });
        self.bulk.move_pick = pick;
        if answer == Some(rivet_look::dialog::Answer::Yes) || now {
            self.bulk.moving = false;
            if let Some((name, _)) = folders.get(pick) {
                self.act(Change::Move(name.clone()));
            }
        } else if answer.is_some() {
            self.bulk.moving = false;
        }
    }

    /// Checks: a picked list, a search with every match picked, a batch under way or done.
    pub(super) fn scene_bulk(&mut self, scene: &str) {
        match scene {
            "bulk" => {
                let keys: Vec<u64> = self.convs.iter().take(4).map(|c| c.key).collect();
                for k in keys {
                    self.pick_toggle(k);
                }
            }
            "bulk-filter" | "bulk-matching" | "bulk-suggest" | "bulk-people" => {
                let q = match scene {
                    "bulk-suggest" => "from:example has:attachment is:",
                    "bulk-people" => "from:sa",
                    _ => "from:example older_than:1d",
                };
                self.query = q.into();
                self.asked = q.trim().into();
                self.bulk.focus_search = matches!(scene, "bulk-suggest" | "bulk-people");
                let hits = self.caches[0].search(q);
                self.searched = Some((q.trim().into(), vec![hits.clone()]));
                self.changed();
                self.refresh_convs();
                if scene == "bulk-matching" {
                    self.pick_all();
                    let mut found: BTreeMap<String, Vec<u32>> = BTreeMap::new();
                    for (i, u) in hits {
                        found.entry(self.caches[0].folders[i].folder.name.clone()).or_default().push(u);
                    }
                    // As if the server had 1,240 more.
                    found.entry("Archive".into()).or_default().extend(100_000..101_240);
                    self.bulk.matching = Some(Matching { query: q.trim().into(), found: Some(Ok(found.into_iter().collect())), on: false });
                }
            }
            "bulk-progress" | "bulk-undo" | "bulk-failed" => {
                let keys: Vec<u64> = self.convs.iter().take(4).map(|c| c.key).collect();
                for k in keys {
                    self.pick_toggle(k);
                }
                let convs: Vec<Conv> = self.targets().into_iter().cloned().collect();
                let mut plan = self.plan(&Change::Archive, &convs);
                let more = 500 - bulk::total(&plan.jobs) as u32;
                if let Some(j) = plan.jobs.first_mut() {
                    j.uids.extend(200_000..200_000 + more);
                }
                self.run_plan(Change::Archive, plan, count(500, "message"));
                let id = self.bulk.next - 1;
                let jobs = self.bulk.batches.last().map(|b| b.plan.jobs.clone()).unwrap_or_default();
                match scene {
                    "bulk-progress" => self.bulk_reply(Reply::BulkProgress { batch: id, done: 250 }),
                    "bulk-undo" => {
                        let done = jobs.iter().map(|j| Done { folder: j.folder.clone(), op: j.op.clone(), uids: j.uids.clone(), moved: j.uids.clone(), ids: Vec::new() }).collect();
                        self.bulk_reply(Reply::BulkDone { batch: id, outcome: Ok(bulk::Outcome { done, failed: Vec::new(), stopped: false }), undone: None });
                    }
                    _ => {
                        let mut j = jobs.first().cloned().unwrap_or(Job { folder: "INBOX".into(), uids: Vec::new(), op: Op::Delete });
                        let failed = Job { uids: j.uids.split_off(j.uids.len().saturating_sub(3)), ..j.clone() };
                        let done = vec![Done { folder: j.folder.clone(), op: j.op.clone(), uids: j.uids.clone(), moved: j.uids.clone(), ids: Vec::new() }];
                        self.bulk_reply(Reply::BulkDone { batch: id, outcome: Ok(bulk::Outcome { done, failed: vec![(failed, "Archive: the server took too long to answer".into())], stopped: false }), undone: None });
                    }
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ctrl_click_shift_click_and_select_all() {
        let list = [10, 11, 12, 13, 14];
        let mut p = Picks::default();
        // Ctrl-click with a conversation open picks both.
        p.toggle(Some(10), 12);
        assert_eq!(p.keys, [10, 12]);
        p.toggle(None, 12);
        assert_eq!(p.keys, [10]);
        // Shift-click runs from the last one picked.
        p.toggle(None, 11);
        p.range(&list, None, 14);
        assert_eq!(p.keys, [11, 12, 13, 14]);
        // And back up, from the same place.
        p.range(&list, None, 10);
        assert_eq!(p.keys, [10, 11]);
        p.all(&list);
        assert!(p.many() && p.keys.contains(&13));
        p.keep(&[10, 13].into_iter().collect());
        assert_eq!(p.keys, [10, 13]);
        p.clear();
        assert!(p.keys.is_empty() && p.anchor.is_none());
        // Shift-click with nothing picked runs from the open conversation.
        p.range(&list, Some(13), 11);
        assert_eq!(p.keys, [11, 12, 13]);
        p.clear();
        p.range(&list, None, 99);
        assert_eq!(p.keys, [99]);
    }

    #[test]
    fn counts_read_as_words() {
        assert_eq!(count(1, "conversation"), "1 conversation");
        assert_eq!(count(12, "conversation"), "12 conversations");
        assert_eq!(count(1240, "message"), "1,240 messages");
        assert_eq!(count(1_000_000, "message"), "1,000,000 messages");
    }

    #[test]
    fn suggestions_for_keys_and_people() {
        let mut people = |t: &str| if "sam".starts_with(t) { vec![Addr::new("Sam Lee", "sam@example.org")] } else { vec![] };
        let people = &mut people;
        let s = suggestions("report is:", people);
        assert_eq!(s.iter().map(|s| s.title.as_str()).collect::<Vec<_>>(), ["is:unread", "is:read", "is:starred", "is:newsletter", "is:promotion", "is:bulk"]);
        assert_eq!(complete("report is:", &s[0]), "report is:unread ");
        let s = suggestions("report o", people);
        assert_eq!(complete("report o", &s[0]), "report older_than:");
        let s = suggestions("from:sa", people);
        assert_eq!((s[0].title.as_str(), s[0].detail.as_str()), ("Sam Lee", "sam@example.org"));
        assert_eq!(complete("from:sa", &s[0]), "from:sam@example.org ");
        assert!(suggestions("report ", people).is_empty());
    }

    fn app() -> MailApp {
        let mut app = crate::app::tests::sample_app();
        app.refresh_convs();
        app
    }

    #[test]
    fn many_picked_make_batches_for_the_server() {
        let mut app = app();
        let n = app.convs.len();
        assert!(n >= 3);
        app.pick_all();
        assert!(app.many() && app.open.is_none());
        assert_eq!(app.targets().len(), n);
        let convs: Vec<Conv> = app.targets().into_iter().cloned().collect();
        let plan = app.plan(&Change::Archive, &convs);
        let inbox: usize = convs.iter().map(|c| c.items.iter().filter(|p| app.caches[0].folders[p.0].folder.name == "INBOX").count()).sum();
        assert_eq!(plan.jobs.len(), 1);
        assert_eq!(plan.jobs[0].folder, "INBOX");
        assert_eq!(plan.jobs[0].uids.len(), inbox);
        assert!(matches!(&plan.jobs[0].op, Op::Move(d) if d != "INBOX"));
        assert_eq!(plan.hide[0].1.len(), inbox);
        // Marking read takes in the conversations' messages in every folder, and only those unread change here.
        let plan = app.plan(&Change::Read(true), &convs);
        let unread: usize = convs.iter().map(|c| c.unread).sum();
        assert!(plan.jobs.iter().all(|j| j.op == Op::Flag("\\Seen".into(), true)));
        assert_eq!(plan.local.iter().map(|a| if let Action::Flag { uids, .. } = a { uids.len() } else { 0 }).sum::<usize>(), unread);
    }

    #[test]
    fn a_batch_hides_at_once_and_undo_brings_it_back() {
        let mut app = app();
        let n = app.convs.len();
        app.pick_all();
        app.act(Change::Archive);
        app.refresh_convs();
        assert!(app.convs.len() < n);
        assert!(app.bulk.picks.keys.is_empty());
        assert!(app.lines.lines().any(|x| Fix::of(x) == Fix::UndoBatch && x.text.starts_with("Archiving")));
        let id = app.bulk.next - 1;
        app.bulk_reply(Reply::BulkProgress { batch: id, done: 1 });
        app.bulk_reply(Reply::BulkDone { batch: id, outcome: Ok(bulk::Outcome::default()), undone: None });
        assert!(app.lines.lines().any(|x| x.text.starts_with("Archived")));
        app.undo_batch();
        app.refresh_convs();
        assert_eq!(app.convs.len(), n);
        assert!(app.lines.lines().any(|x| x.text == "Undoing…"));
    }

    #[test]
    fn marking_many_read_flips_here_and_undo_flips_back() {
        let mut app = app();
        // Every message in the list: newsletters and promotions stay in the inbox.
        app.accounts[0].no_sort = true;
        app.changed();
        app.refresh_convs();
        let unread = |app: &MailApp| app.caches[0].folders.iter().flat_map(|k| &k.messages).filter(|m| !m.seen()).count();
        let before = unread(&app);
        assert!(before > 0);
        app.pick_all();
        app.act(Change::Read(true));
        assert_eq!(unread(&app), 0);
        app.undo_batch();
        assert_eq!(unread(&app), before);
    }

    #[test]
    fn a_partial_failure_shows_one_line_and_tries_again() {
        let mut app = app();
        let n = app.convs.len();
        app.pick_all();
        app.act(Change::Archive);
        let id = app.bulk.next - 1;
        let job = app.bulk.batches.last().unwrap().plan.jobs[0].clone();
        let failed = Job { uids: job.uids[..1].to_vec(), ..job.clone() };
        let done = Done { folder: job.folder.clone(), op: job.op.clone(), uids: job.uids[1..].to_vec(), moved: vec![], ids: vec![] };
        app.bulk_reply(Reply::BulkDone { batch: id, outcome: Ok(bulk::Outcome { done: vec![done], failed: vec![(failed, "NO busy".into())], stopped: false }), undone: None });
        let line = app.lines.lines().find(|x| Fix::of(x) == Fix::TryAgain).expect("one line");
        assert_eq!(line.text, "1 message couldn't be archived.");
        assert_eq!(app.lines.lines().filter(|x| x.who.is_empty()).count(), 1);
        // The one that failed shows again.
        app.refresh_convs();
        assert!(!app.convs.is_empty() && app.convs.len() < n);
        app.try_again();
        assert_eq!(app.bulk.batches.last().unwrap().plan.jobs[0].uids, job.uids[..1].to_vec());
    }
}
