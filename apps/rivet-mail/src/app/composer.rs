//! The composer. A new message is written in place of the conversation; a reply or a forward is
//! written under its conversation, as one more card. Either can pop out to a window of its own.
//! What's written is kept as a draft a moment after each change, so it comes back after Mail
//! closes, and goes up to the account's Drafts folder on the server every few seconds while it
//! changes, so other computers and programs see it. Send waits a few seconds, with Undo in the status bar, before the message goes; a
//! message that couldn't go comes back with the reason.

use chrono::{Local, TimeZone};
use eframe::egui::{self, Color32, Rect, Vec2};
use rivet_look::chooser::Ask;
use rivet_look::fonts::ui_font;
use rivet_look::theme::{r_button, r_md, retro_frame, retro_ink};
use rivet_mailbox::cache::{Action, Cache, DRAFT_ID, OnServer};
use rivet_mailbox::compose::{self, Draft};
use rivet_mailbox::imap::Role;
use rivet_mailbox::mime::{self, Addr, parse_addrs};

use super::status::{Fix, Level, sign_in_problem};
use super::{MailApp, Want, size_text, symbol_button};

/// How long a message waits after Send before it goes, so Undo can take it back, in seconds.
pub(super) const UNDO_FOR: f64 = 5.0;
/// How long after the last change a draft is kept, in seconds.
const KEEP_AFTER: f64 = 2.0;
/// The least time between a draft's copies going up to the server while it's written, in seconds.
const PUT_EVERY: f64 = 10.0;
/// How long to wait before trying again when the server couldn't be reached, in seconds.
pub(super) const PUT_AGAIN: f64 = 60.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Writing {
    New,
    Reply,
    Forward,
}

impl Writing {
    fn of(d: &Draft) -> Writing {
        if !d.in_reply_to.is_empty() {
            Writing::Reply
        } else if !d.forward_of.is_empty() {
            Writing::Forward
        } else {
            Writing::New
        }
    }

    fn title(self) -> &'static str {
        match self {
            Writing::New => "New Message",
            Writing::Reply => "Reply",
            Writing::Forward => "Forward",
        }
    }
}

/// Where the cursor goes when the composer is first drawn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Focus {
    None,
    To,
    Body,
}

/// Where the composer is drawn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Place {
    /// In place of the conversation: a new message.
    Panel,
    /// Under its conversation's messages.
    Inline,
    /// In a window of its own.
    Window,
}

pub(super) struct Composer {
    pub acct: usize,
    pub draft: Draft,
    pub kind: Writing,
    /// The conversation it's written under; none for a new message.
    pub conv: Option<u64>,
    /// In a window of its own.
    pub popped: bool,
    /// Its name as a kept draft.
    pub id: String,
    /// The draft as it opened: Discard asks first only when it has changed since.
    pub opened: Draft,
    /// The draft as last kept, and the account it was kept in.
    pub kept: Draft,
    pub kept_in: Option<usize>,
    /// When it was last kept, as the composer says it.
    pub kept_at: Option<String>,
    /// When it changed after it was last kept, on the window's clock.
    pub changed_at: Option<f64>,
    pub show_cc: bool,
    pub discard_ask: bool,
    /// What went wrong, in a sentence, and the server's own words.
    pub problem: Option<(String, String)>,
    pub focus: Focus,
    /// The signature as it was put in the text, so another account's replaces it.
    pub sig: String,
    /// Said above it when it came back after Mail closed.
    pub restored: Option<String>,
}

/// A message after Send: waiting out Undo, then handed to the worker to go.
pub(super) struct Outgoing {
    pub acct: usize,
    pub id: String,
    pub draft: Draft,
    pub conv: Option<u64>,
    pub to: Vec<String>,
    pub bytes: Vec<u8>,
    pub due: f64,
    pub handed: bool,
}

/// A name for a new draft.
fn new_id() -> String {
    compose::message_id("").split('@').next().unwrap_or("draft").to_string()
}

/// The signature as it goes in a message's text: above a quote, after the delimiter line.
fn sig_block(sig: &str) -> String {
    if sig.trim().is_empty() { String::new() } else { format!("\n\n-- \n{}", sig.trim_end()) }
}

/// Who a message goes to, as a sentence says it: "Sam Lee", or "Sam Lee and 2 others".
fn who_to(d: &Draft) -> String {
    let all: Vec<Addr> = [&d.to, &d.cc, &d.bcc].into_iter().flat_map(|s| parse_addrs(s)).collect();
    let first = all.first().map(|a| a.shown().to_string()).unwrap_or_default();
    match all.len() {
        0 | 1 => first,
        2 => format!("{first} and 1 other"),
        n => format!("{first} and {} others", n - 1),
    }
}

/// A failed send in plain words: what happened and what to do. The server's own words go after.
pub(super) fn send_problem(e: &str) -> String {
    let after = |w: &str| e.split_once(w).map(|(_, r)| r.split(':').next().unwrap_or("").trim().to_string());
    let code = e.split_once(": ").map(|(_, r)| r.trim_start()).and_then(|r| r.get(..3)).unwrap_or("");
    if e.contains("didn't take the sign-in") || sign_in_problem(e) {
        "The mail server didn't accept the sign-in, so the message wasn't sent. Sign in again in Preferences, Accounts, then send it.".into()
    } else if let Some(who) = after("won't send to ") {
        format!("The mail server won't deliver to {who}. Check the address, then send it again.")
    } else if let Some(who) = after("won't send from ") {
        format!("The mail server won't send from {who}. Choose another address in From, or check the account in Preferences.")
    } else if e.contains("didn't take the message") && (code == "552" || e.contains("5.3.4") || e.to_lowercase().contains("size")) {
        "The message is too big for the mail server. Take off an attachment, then send it again.".into()
    } else if code.starts_with('4') {
        "The mail server is busy and didn't take the message. Send it again in a few minutes.".into()
    } else if e.contains("didn't take the message") {
        "The mail server turned the message down. Its reason is below.".into()
    } else if e.contains("only connects without TLS") {
        "Mail sends only over a secure connection. Choose TLS in the account's server settings.".into()
    } else {
        "Mail couldn't send the message. It's kept here, so send it again when the server answers.".into()
    }
}

impl MailApp {
    /// Open the composer on `draft`. A reply or forward is written under the open conversation,
    /// or in a window of its own when the settings ask for that.
    /// A composer already open is left first, its draft kept.
    pub(super) fn compose(&mut self, mut draft: Draft, kind: Writing) {
        self.leave_composer(true);
        let fresh = kind == Writing::New && draft.body.is_empty();
        let chosen = self.accounts.iter().position(|a| a.id == self.s.from).filter(|_| fresh && draft.to.is_empty());
        let acct = chosen.unwrap_or(self.acct).min(self.accounts.len().saturating_sub(1));
        if chosen.is_some() {
            draft.from = self.me(acct);
        }
        let mut sig = String::new();
        if let Some(a) = self.accounts.get(acct)
            && (fresh || self.s.sign_replies)
        {
            sig = sig_block(&a.signature);
            draft.body = format!("{sig}{}", draft.body);
        }
        let focus = if kind == Writing::Reply || !draft.to.trim().is_empty() { Focus::Body } else { Focus::To };
        let conv = if kind == Writing::New { None } else { self.selected };
        let popped = kind != Writing::New && self.s.reply_window;
        self.composer = Some(Composer { acct, show_cc: !draft.cc.is_empty() || !draft.bcc.is_empty(), kind, conv, popped, id: new_id(), opened: draft.clone(), kept: draft.clone(), kept_in: None, kept_at: None, changed_at: None, discard_ask: false, problem: None, focus, sig, restored: None, draft });
    }

    /// Reply to a message of the open conversation (the newest when `mi` is none).
    pub(super) fn reply_to(&mut self, mi: Option<usize>, all: bool) {
        let Some(m) = self.open.as_ref().and_then(|o| mi.map_or(o.messages.last(), |i| o.messages.get(i))).map(|m| m.msg.clone()) else { return };
        let own: Vec<String> = self.accounts.iter().map(|a| a.email.clone()).collect();
        let mut d = compose::reply(&m, &self.me(self.acct), &own, all);
        if !self.s.quote {
            d.body.clear();
        }
        self.compose(d, Writing::Reply);
    }

    /// Forward a message of the open conversation (the newest when `mi` is none).
    pub(super) fn forward_msg(&mut self, mi: Option<usize>) {
        let Some(m) = self.open.as_ref().and_then(|o| mi.map_or(o.messages.last(), |i| o.messages.get(i))).map(|m| m.msg.clone()) else { return };
        let d = compose::forward(&m, &self.me(self.acct));
        self.compose(d, Writing::Forward);
    }

    /// Where account `i`'s drafts are kept.
    fn drafts_of(&self, i: usize) -> Option<Cache> {
        self.caches.get(i).map(|c| Cache { dir: c.dir.clone(), folders: Vec::new() })
    }

    /// Keep the composer's draft now, in its account, and take it out of another it was kept in.
    fn keep_now(&mut self, on_thread: bool) {
        let Some(c) = self.composer.as_ref() else { return };
        let (acct, id, draft, before) = (c.acct, c.id.clone(), c.draft.clone(), c.kept_in);
        let Some(cache) = self.drafts_of(acct) else { return };
        if let Some(old) = before.filter(|o| *o != acct) {
            self.forget_draft(old, &id);
        }
        let file = compose::draft_file(&draft, Local::now().fixed_offset());
        if on_thread && !self.checking {
            self.worker.keep_draft(cache, id, file);
        } else if let Err(e) = cache.keep_draft(&id, &file) {
            self.say("", Level::Problem, "Mail couldn't keep the draft. Check there's room on the disk.", e.to_string(), Fix::None);
        }
        if let Some(c) = self.composer.as_mut() {
            c.kept = draft;
            c.kept_in = Some(acct);
            c.kept_at = Some(Local::now().format("%H:%M").to_string());
            c.changed_at = None;
        }
        self.drafts_soon(acct, !on_thread);
    }

    /// Have account `acct`'s drafts go up to its Drafts folder: at once, or once `PUT_EVERY` has
    /// passed since they last did.
    pub(super) fn drafts_soon(&mut self, acct: usize, at_once: bool) {
        let Some(id) = self.accounts.get(acct).map(|a| a.id.clone()) else { return };
        let last = self.drafts_put_at.get(&id).copied().unwrap_or(f64::NEG_INFINITY);
        let at = if at_once { self.clock } else { (last + PUT_EVERY).max(self.clock) };
        let due = self.drafts_due.entry(id).or_insert(at);
        *due = due.min(at);
    }

    /// Forget a draft that was sent or discarded, here at once and in the server's Drafts folder
    /// soon.
    pub(super) fn forget_draft(&mut self, acct: usize, id: &str) {
        let Some(cache) = self.caches.get_mut(acct) else { return };
        if let Some(a) = cache.drop_draft(id) {
            let _ = cache.apply_here(&a);
            self.changed();
            self.push(acct);
        }
    }

    /// In the Drafts folder, choosing a draft opens it in the composer: under its conversation
    /// when it's a reply or forward, else in place of one. A draft another program or computer
    /// left there is taken as one written here, so changes replace it on the server.
    pub(super) fn resume_draft(&mut self, key: u64) -> bool {
        let acct = self.acct;
        let Some(cache) = self.caches.get(acct) else { return false };
        let Some(fi) = cache.find(&self.folder).filter(|&fi| cache.folders[fi].folder.role == Role::Drafts) else { return false };
        let Some(&(_, j)) = self.conv(key).and_then(|c| c.items.iter().rev().find(|p| p.0 == fi)) else { return false };
        let (k, m) = (&cache.folders[fi], &cache.folders[fi].messages[j]);
        let Some(raw) = cache.raw(&k.folder.name, m.uid) else { return false };
        let named = mime::parse(&raw).header(DRAFT_ID).map(|v| v.trim().to_string()).filter(|id| cache.draft_raw(id).is_some());
        let taken = || cache.drafts().into_iter().map(|d| d.0).find(|id| cache.draft_on_server(id).is_some_and(|o| o.folder == k.folder.name && o.uid == m.uid));
        let id = match named.or_else(taken) {
            Some(id) => id,
            None => {
                let id = new_id();
                let on = OnServer { folder: k.folder.name.clone(), uidvalidity: k.uidvalidity, uid: m.uid, message_id: m.message_id.clone() };
                if let Err(e) = cache.adopt_draft(&id, &raw, &on) {
                    self.say("", Level::Problem, "Mail couldn't open the draft. Check there's room on the disk.", e.to_string(), Fix::None);
                    return true;
                }
                id
            }
        };
        let Some(draft) = cache.draft_raw(&id).map(|r| compose::read_draft(&r)) else { return false };
        self.selected = Some(key);
        self.open = None;
        self.open_draft(acct, id, draft, None);
        true
    }

    /// Close the composer, keeping its draft when something was written in it. A new message
    /// kept this way is offered back in the status bar when `say` is set.
    pub(super) fn leave_composer(&mut self, say: bool) {
        let Some(c) = self.composer.as_ref() else { return };
        // A draft brought back is kept as it is, even unchanged; one never kept only when written in.
        let worth = !c.draft.is_empty() && (c.draft != c.opened || c.kept_in.is_some());
        if worth && (c.draft != c.kept || c.kept_in != Some(c.acct)) {
            self.keep_now(false);
        }
        let Some(c) = self.composer.take() else { return };
        if !worth {
            if let Some(i) = c.kept_in {
                self.forget_draft(i, &c.id);
            }
            return;
        }
        self.drafts_soon(c.acct, true);
        if say && c.conv.is_none() {
            let who = self.accounts.get(c.acct).map(|a| a.email.clone()).unwrap_or_default();
            self.left_draft = Some((c.acct, c.id.clone()));
            self.say(&who, Level::Done, "Draft saved.", "", Fix::OpenDraft);
        }
    }

    /// The draft kept for a conversation: a reply to one of its messages or a forward of one.
    pub(super) fn draft_for(&self, key: u64) -> Option<(String, Draft)> {
        let conv = self.conv(key)?;
        let cache = self.caches.get(self.acct)?;
        let ids: Vec<&str> = conv.items.iter().map(|&(i, j)| cache.folders[i].messages[j].message_id.as_str()).filter(|s| !s.is_empty()).collect();
        let sending: Vec<&str> = self.outgoing.iter().map(|o| o.id.as_str()).collect();
        cache.drafts().into_iter().filter(|(id, _, _)| !sending.contains(&id.as_str())).find(|(_, d, _)| ids.contains(&d.in_reply_to.as_str()) || ids.contains(&d.forward_of.as_str())).map(|(id, d, _)| (id, d))
    }

    /// The conversation a message of account `acct` is in, with the folder shown; the open
    /// folder when it's there, else the folder the message is in.
    fn conv_of(&mut self, acct: usize, message_id: &str) -> Option<u64> {
        let fi = self.caches.get(acct)?.folders.iter().position(|k| k.messages.iter().any(|m| m.message_id == message_id))?;
        let find = |app: &MailApp| app.convs.iter().find(|c| c.items.iter().any(|&(i, j)| app.caches[acct].folders[i].messages[j].message_id == message_id)).map(|c| c.key);
        if self.acct != acct || self.caches[acct].find(&self.folder).is_none() {
            self.acct = acct;
            self.folder = self.caches[acct].folders[fi].folder.name.clone();
        }
        self.refresh_convs();
        if let Some(k) = find(self) {
            return Some(k);
        }
        self.folder = self.caches[acct].folders[fi].folder.name.clone();
        self.refresh_convs();
        find(self)
    }

    /// Open a kept draft: under its conversation when that's here, else in place of one.
    pub(super) fn open_draft(&mut self, acct: usize, id: String, draft: Draft, restored: Option<String>) {
        let mut kind = Writing::of(&draft);
        let want = if kind == Writing::Reply { draft.in_reply_to.clone() } else { draft.forward_of.clone() };
        let conv = if kind == Writing::New { None } else { self.conv_of(acct, &want) };
        if conv.is_none() {
            kind = Writing::New;
        }
        if self.composer.as_ref().is_some_and(|c| c.id == id) {
            if let Some(c) = self.composer.as_mut() {
                c.restored = restored;
            }
            return;
        }
        self.leave_composer(true);
        if conv.is_some() && self.selected != conv {
            self.select(conv);
            // Selecting it brings this draft back already.
            if self.composer.as_ref().is_some_and(|c| c.id == id) {
                if let Some(c) = self.composer.as_mut() {
                    c.restored = restored;
                }
                return;
            }
            self.leave_composer(true);
        }
        let sig = self.accounts.get(acct).map(|a| sig_block(&a.signature)).filter(|s| !s.is_empty() && draft.body.contains(s.as_str())).unwrap_or_default();
        let popped = kind != Writing::New && self.s.reply_window;
        self.composer =
            Some(Composer { acct, show_cc: !draft.cc.is_empty() || !draft.bcc.is_empty(), kind, conv, popped, id, opened: draft.clone(), kept: draft.clone(), kept_in: Some(acct), kept_at: None, changed_at: None, discard_ask: false, problem: None, focus: Focus::Body, sig, restored, draft });
    }

    /// At the start, bring back the newest draft of an account just read, once.
    pub(super) fn restore_draft(&mut self, acct: usize) {
        if self.restored || self.composer.is_some() || self.start.is_some() {
            return;
        }
        let Some((id, d, at)) = self.caches.get(acct).and_then(|c| c.drafts().into_iter().next()) else { return };
        self.restored = true;
        let when = Local.timestamp_opt(at, 0).single().map(|t| t.format("%H:%M").to_string()).unwrap_or_default();
        let note = if when.is_empty() { "Your draft is back as it was when Mail closed.".to_string() } else { format!("Your draft is back as it was at {when}, when Mail closed.") };
        self.open_draft(acct, id, d, Some(note));
    }

    /// Open the new message last left with Draft saved.
    pub(super) fn open_left_draft(&mut self) {
        let Some((acct, id)) = self.left_draft.take() else { return };
        if let Some(d) = self.caches.get(acct).and_then(|c| c.drafts().into_iter().find(|x| x.0 == id)) {
            self.open_draft(acct, id, d.1, None);
        }
    }

    /// The composer's message checked, kept, and sent once Undo's wait is over.
    pub(super) fn send(&mut self) {
        let Some(c) = self.composer.as_mut() else { return };
        let to = c.draft.recipients();
        if to.is_empty() {
            c.problem = Some(("Add someone to send it to.".into(), String::new()));
            c.focus = Focus::To;
            return;
        }
        if let Some(bad) = to.iter().find(|a| !a.contains('@') || a.contains(char::is_whitespace)) {
            c.problem = Some((format!("\u{201c}{bad}\u{201d} isn't an email address. Check it, then send again."), String::new()));
            return;
        }
        if c.draft.subject.trim().is_empty() && c.draft.body.trim().is_empty() && c.draft.attachments.is_empty() {
            c.problem = Some(("Write something to send.".into(), String::new()));
            return;
        }
        self.keep_now(false);
        let Some(c) = self.composer.take() else { return };
        let (bytes, _) = compose::build(&c.draft, Local::now().fixed_offset());
        let who = self.accounts.get(c.acct).map(|a| a.email.clone()).unwrap_or_default();
        let text = format!("Sending to {} in {} seconds.", who_to(&c.draft), UNDO_FOR as u32);
        self.outgoing.push(Outgoing { acct: c.acct, id: c.id, draft: c.draft, conv: c.conv, to, bytes, due: self.clock + UNDO_FOR, handed: false });
        self.say(&who, Level::Working, text, "", Fix::Undo);
    }

    /// Undo: the newest message from an account still waiting comes back to the composer.
    pub(super) fn undo_send(&mut self, who: &str) {
        let Some(k) = self.outgoing.iter().rposition(|o| !o.handed && self.accounts.get(o.acct).is_some_and(|a| a.email == who)) else { return };
        let o = self.outgoing.remove(k);
        self.open_draft(o.acct, o.id, o.draft, None);
    }

    /// Each frame: keep a draft a moment after its last change, and send what has waited out Undo.
    pub(super) fn tend_composer(&mut self, ctx: &egui::Context) {
        let now = self.clock;
        if let Some(c) = self.composer.as_mut() {
            if c.draft == c.kept {
                c.changed_at = None;
            } else {
                let at = *c.changed_at.get_or_insert(now);
                if now - at >= KEEP_AFTER {
                    self.keep_now(true);
                } else {
                    ctx.request_repaint_after(std::time::Duration::from_secs_f64(KEEP_AFTER - (now - at) + 0.05));
                }
            }
        }
        let due: Vec<String> = self.drafts_due.iter().filter(|(_, at)| **at <= now).map(|(id, _)| id.clone()).collect();
        for id in due {
            self.drafts_due.remove(&id);
            self.drafts_put_at.insert(id.clone(), now);
            if let Some(i) = self.accounts.iter().position(|a| a.id == id).filter(|_| !self.checking) {
                let drafts = self.caches[i].by_role(Role::Drafts).map(|f| self.caches[i].folders[f].clone()).map(|mut k| {
                    k.messages.clear();
                    k
                });
                self.worker.put_drafts(self.accounts[i].clone(), Cache { dir: self.caches[i].dir.clone(), folders: drafts.into_iter().collect() });
            }
        }
        if let Some(next) = self.drafts_due.values().copied().reduce(f64::min) {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64((next - now).max(0.05)));
        }
        for k in 0..self.outgoing.len() {
            let o = &self.outgoing[k];
            if o.handed {
                continue;
            }
            let who = self.accounts.get(o.acct).map(|a| a.email.clone()).unwrap_or_default();
            let left = o.due - now;
            if left > 0.0 {
                let secs = left.ceil() as u32;
                let text = format!("Sending to {} in {secs} second{}.", who_to(&o.draft), if secs == 1 { "" } else { "s" });
                if let Some(n) = self.notices.iter_mut().find(|n| n.who == who && n.fix == Fix::Undo) {
                    n.text = text;
                }
                ctx.request_repaint_after(std::time::Duration::from_secs_f64((left - left.floor()).max(0.05)));
                continue;
            }
            self.notices.retain(|n| n.who != who || n.fix != Fix::Undo);
            let o = &mut self.outgoing[k];
            o.handed = true;
            let (acct, id, to, bytes) = (o.acct, o.id.clone(), o.to.clone(), o.bytes.clone());
            if let (Some(a), Some(c)) = (self.accounts.get(acct).cloned(), self.caches.get(acct).cloned()) {
                self.worker.send(a, c, to, bytes, id);
            }
        }
    }

    /// A message handed to the worker went, waits in the Outbox, or failed.
    pub(super) fn sent(&mut self, id: &str, result: Result<(), String>) {
        let Some(k) = self.outgoing.iter().position(|o| o.id == id) else { return };
        let o = self.outgoing.remove(k);
        let i = o.acct;
        let Some(who) = self.accounts.get(i).map(|a| a.email.clone()) else { return };
        match result {
            Err(e) if !e.contains("Outbox") => {
                self.done_working(&who);
                let plain = send_problem(&e);
                let free = self.composer.as_ref().is_none_or(|c| c.draft.is_empty() || c.draft == c.opened);
                if free {
                    self.open_draft(i, o.id, o.draft.clone(), None);
                    if let Some(c) = self.composer.as_mut() {
                        c.problem = Some((plain, e));
                    }
                    self.say(&who, Level::Problem, format!("The message to {} wasn't sent. It's open again to fix and send.", who_to(&o.draft)), "", Fix::None);
                } else {
                    self.left_draft = Some((i, o.id));
                    self.say(&who, Level::Problem, plain, e, Fix::OpenDraft);
                }
            }
            other => {
                self.forget_draft(i, &o.id);
                self.caches[i].put_sent(&o.bytes);
                // The message replied to is marked as answered, here and on the server.
                if !o.draft.in_reply_to.is_empty() {
                    let found = self.caches[i].folders.iter().filter(|k| k.folder.role != Role::Sent).find_map(|k| k.messages.iter().find(|m| m.message_id == o.draft.in_reply_to).map(|m| (k.folder.name.clone(), m.uid)));
                    if let Some((folder, uid)) = found {
                        let _ = self.caches[i].apply(Action::Flag { folder, uids: vec![uid], flag: "\\Answered".into(), on: true });
                    }
                }
                self.changed();
                self.refresh_convs();
                if self.selected.is_some() && self.selected == o.conv {
                    self.reload_open();
                }
                match other {
                    Ok(()) => {
                        self.say(&who, Level::Done, "Message sent.", "", Fix::None);
                        self.sync(i);
                    }
                    Err(e) => self.say(&who, Level::Done, e, "", Fix::None),
                }
            }
        }
    }

    /// The popped-out composer, in a window of its own. Closing the window keeps the draft.
    pub(super) fn composer_window(&mut self, ctx: &egui::Context, accent: Color32) {
        let Some(c) = self.composer.as_ref().filter(|c| c.popped) else { return };
        let subject = c.draft.subject.trim();
        let title = if subject.is_empty() { c.kind.title().to_string() } else { format!("{}: {subject}", c.kind.title()) };
        let builder = egui::ViewportBuilder::default().with_title(title).with_app_id("rivet-mail").with_inner_size([720.0, 620.0]).with_min_inner_size([420.0, 360.0]);
        let mut close = false;
        ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("rivet-mail-composer"), builder, |ui, _| {
            let fill = ui.visuals().panel_fill;
            egui::CentralPanel::default().frame(egui::Frame::NONE.fill(fill).inner_margin(egui::Margin::same(16))).show(ui, |ui| self.composer_ui(ui, accent, Place::Window));
            if ui.input(|i| i.viewport().close_requested()) {
                close = true;
            }
        });
        if close {
            self.leave_composer(true);
        }
    }

    pub(super) fn composer_ui(&mut self, ui: &mut egui::Ui, accent: Color32, place: Place) {
        let v = ui.visuals().clone();
        let accounts: Vec<(Addr, String)> = self.accounts.iter().map(|a| (Addr::new(&a.name, &a.email), a.signature.clone())).collect();
        let retro = rivet_look::style::retro(ui.ctx());
        let pop_out = self.icons.symbolic(ui.ctx(), "rivet-pop-out-symbolic", 32);
        let pop_in = self.icons.symbolic(ui.ctx(), "rivet-pop-in-symbolic", 32);
        let Some(c) = self.composer.as_mut() else { return };
        let mut send = false;
        let mut close = false;
        let mut attach = false;
        let mut pop: Option<bool> = None;
        let inline = place == Place::Inline;
        if !inline {
            ui.set_max_width(ui.available_width().min(860.0));
            let title = c.kind.title();
            if retro {
                rivet_look::ink::tag_heading(ui, title, 17.0, rivet_look::style::drawn(ui.ctx()).bold(1), 1);
            } else {
                ui.label(egui::RichText::new(title).font(ui_font(21.0)).color(v.strong_text_color()));
            }
            ui.add_space(8.0);
        }
        let frame = if !inline {
            egui::Frame::NONE
        } else if retro {
            egui::Frame::NONE.fill(v.panel_fill).corner_radius(r_button()).stroke(egui::Stroke::new(1.5, retro_frame(&v))).shadow(egui::Shadow { offset: [4, 4], blur: 0, spread: 0, color: retro_ink(&v) }).inner_margin(egui::Margin::symmetric(16, 12))
        } else {
            egui::Frame::NONE.fill(v.panel_fill).corner_radius(r_md()).stroke(v.widgets.noninteractive.bg_stroke).inner_margin(egui::Margin::symmetric(16, 12))
        };
        // The visible height of the conversation the reply is written in, or of its window.
        let view = ui.clip_rect().height();
        let mut place_view = false;
        let card = frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            if inline {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(c.kind.title()).strong().color(v.strong_text_color()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if rivet_look::toolbar::icon_button(ui, pop_out.as_ref(), "⇱", "Pop out", true, false, true, Vec2::splat(24.0)).clicked() {
                            pop = Some(true);
                        }
                        if let Some(at) = &c.kept_at {
                            ui.add(egui::Label::new(egui::RichText::new(format!("Draft saved at {at}")).size(12.0).color(v.weak_text_color())).truncate());
                        }
                    });
                });
                ui.add_space(6.0);
            }
            if let Some(note) = &c.restored {
                ui.label(egui::RichText::new(note).size(12.5).color(v.weak_text_color()));
                ui.add_space(6.0);
            }
            // The fields take the room the labels leave, so none runs past the card.
            let label_w = ["From", "To", "Cc", "Bcc", "Subject"].iter().map(|l| ui.painter().layout_no_wrap(l.to_string(), egui::TextStyle::Body.resolve(ui.style()), v.text_color()).size().x).fold(0.0, f32::max);
            let w = (ui.available_width() - label_w - 12.0 - if retro { 5.0 } else { 0.0 }).max(80.0);
            let cc_w = if c.show_cc { 0.0 } else { text_button_width(ui, "Cc, Bcc") + ui.spacing().item_spacing.x };
            let mut to_resp = None;
            egui::Grid::new(("compose-fields", place as u8)).num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
                if accounts.len() > 1 {
                    ui.label("From");
                    let combo_w = w - ui.spacing().icon_width - ui.spacing().button_padding.x * 2.0 - ui.spacing().item_spacing.x;
                    egui::ComboBox::from_id_salt(("compose-from", place as u8)).selected_text(c.draft.from.display()).width(combo_w.max(40.0)).truncate().show_ui(ui, |ui| {
                        for (i, (a, sig)) in accounts.iter().enumerate() {
                            if ui.selectable_label(c.acct == i, a.display()).clicked() && c.acct != i {
                                // The new account's signature takes the old one's place.
                                let new = sig_block(sig);
                                if !c.sig.is_empty() && c.draft.body.contains(&c.sig) {
                                    c.draft.body = c.draft.body.replacen(&c.sig, &new, 1);
                                    c.sig = new;
                                }
                                c.acct = i;
                                c.draft.from = a.clone();
                            }
                        }
                    });
                    ui.end_row();
                }
                ui.label("To");
                ui.horizontal(|ui| {
                    to_resp = Some(ui.add_sized([(w - cc_w).max(60.0), 24.0], egui::TextEdit::singleline(&mut c.draft.to).hint_text("name@example.com")).accessible_name("To"));
                    if !c.show_cc && ui.small_button("Cc, Bcc").clicked() {
                        c.show_cc = true;
                    }
                });
                ui.end_row();
                if c.show_cc {
                    ui.label("Cc");
                    ui.add_sized([w, 24.0], egui::TextEdit::singleline(&mut c.draft.cc)).accessible_name("Cc");
                    ui.end_row();
                    ui.label("Bcc");
                    ui.add_sized([w, 24.0], egui::TextEdit::singleline(&mut c.draft.bcc)).accessible_name("Bcc");
                    ui.end_row();
                }
                ui.label("Subject");
                ui.add_sized([w, 24.0], egui::TextEdit::singleline(&mut c.draft.subject)).accessible_name("Subject");
                ui.end_row();
            });
            if let Some(resp) = &to_resp {
                let token = rivet_card::token(&c.draft.to);
                let hits = if resp.has_focus() && !token.is_empty() { rivet_card::Store::open(&rivet_card::default_root()).suggest(token, 6) } else { Vec::new() };
                let mut picked = None;
                egui::Popup::from_response(resp).open(!hits.is_empty()).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                    for hit in &hits {
                        let label = if hit.name.is_empty() || hit.name.eq_ignore_ascii_case(&hit.email) { hit.email.clone() } else { format!("{}  ·  {}", hit.name, hit.email) };
                        if ui.button(label).clicked() {
                            picked = Some(rivet_card::insert(&c.draft.to, &hit.name, &hit.email));
                        }
                    }
                });
                if let Some(next) = picked {
                    c.draft.to = next;
                }
            }
            ui.add_space(8.0);
            // Under a conversation the text starts at six lines and grows with what's written, up
            // to about half the view, then scrolls; in a window or in place of the conversation it
            // fills the room.
            let (rows, most) = if inline { (6, body_most(view)) } else { (((ui.available_height() - 120.0) / 19.0).max(6.0) as usize, f32::INFINITY) };
            // Retro: the message is a box, so it gets a hard shadow, with room left for it.
            let behind = ui.painter().add(egui::Shape::Noop);
            let width = if retro { ui.available_width() - 5.0 } else { ui.available_width() };
            // A scroll area inside the conversation is only as tall as the view leaves it, so it's
            // given the height its text had last time, up to the most.
            let tall_id = egui::Id::unique(("compose-body-height", place as u8));
            let tall: f32 = ui.data(|d| d.get_temp(tall_id)).unwrap_or(0.0);
            let scroller = egui::ScrollArea::vertical().id_salt(("compose-body-scroll", place as u8)).max_height(most).min_scrolled_height(tall.min(most)).auto_shrink([false, true]).show(ui, |ui| {
                ui.set_width(width);
                egui::TextEdit::multiline(&mut c.draft.body).id_salt(("compose-body", place as u8)).desired_rows(rows).desired_width(f32::INFINITY).font(egui::TextStyle::Body).show(ui)
            });
            ui.data_mut(|d| d.insert_temp(tall_id, scroller.content_size.y));
            let body = scroller.inner;
            let body_resp = (*body.response).clone().accessible_name("Message");
            if retro {
                ui.painter().set(behind, egui::Shape::rect_filled(scroller.inner_rect.translate(Vec2::splat(4.0)), r_button(), retro_ink(&v)));
            }
            // The cursor starts above the quote and the signature, or in To when it's empty.
            match std::mem::replace(&mut c.focus, Focus::None) {
                Focus::Body => {
                    body_resp.request_focus();
                    let mut st = body.state;
                    st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(0))));
                    st.store(ui.ctx(), body_resp.id);
                    place_view = inline;
                }
                Focus::To => {
                    if let Some(r) = &to_resp {
                        r.request_focus();
                        place_view = inline;
                    }
                }
                Focus::None => {}
            }
            if !c.draft.attachments.is_empty() {
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    let mut remove = None;
                    for (i, a) in c.draft.attachments.iter().enumerate() {
                        if symbol_button(ui, &mut self.icons, retro, "mail-attachment-symbolic", &format!("📎 {}  {}  ✕", a.name, size_text(a.data.len())), &format!("{}  {}  ✕", a.name, size_text(a.data.len()))).on_hover_text("Take it off").clicked() {
                            remove = Some(i);
                        }
                    }
                    if let Some(i) = remove {
                        c.draft.attachments.remove(i);
                    }
                });
            }
            if let Some((p, detail)) = &c.problem {
                ui.add_space(6.0);
                ui.add(egui::Label::new(egui::RichText::new(p).color(rivet_look::theme::status(ui.ctx()).danger).size(12.5)).wrap());
                if !detail.is_empty() {
                    ui.add(egui::Label::new(egui::RichText::new(detail).color(v.weak_text_color()).size(11.5)).wrap());
                }
            }
            ui.add_space(8.0);
            // Send and the rest on the left, Discard on the right; on a narrow card Discard (and
            // its question) goes to a line of its own rather than over the buttons.
            let gap = ui.spacing().item_spacing.x;
            let mut left = text_button_width(ui, "Send") + text_button_width(ui, "Attach Files…") + gap * 2.0;
            if place == Place::Panel || place == Place::Window && c.conv.is_some() {
                left += POP_WIDTH + gap;
            }
            let right = if c.discard_ask {
                text_button_width(ui, "Keep Writing") + text_button_width(ui, "Discard") + ui.painter().layout_no_wrap("Discard what you wrote?".into(), egui::FontId::proportional(12.5), v.text_color()).size().x + gap * 3.0
            } else {
                text_button_width(ui, "Discard") + if inline { 0.0 } else { c.kept_at.as_ref().map_or(0.0, |_| 140.0) }
            };
            let wrap = left + right > ui.available_width();
            ui.horizontal(|ui| {
                let b = egui::Button::new(egui::RichText::new("Send").color(rivet_look::theme::StatusColors::on(accent))).fill(accent);
                if ui.add(b).on_hover_text("Ctrl+Enter").clicked() || ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Enter)) {
                    send = true;
                }
                if ui.button("Attach Files…").clicked() {
                    attach = true;
                }
                let pop_size = Vec2::new(POP_WIDTH, ui.spacing().interact_size.y);
                if place == Place::Panel && rivet_look::toolbar::icon_button(ui, pop_out.as_ref(), "⇱", "Pop out", true, false, false, pop_size).clicked() {
                    pop = Some(true);
                }
                if place == Place::Window && c.conv.is_some() && rivet_look::toolbar::icon_button(ui, pop_in.as_ref(), "⇲", "Pop in", true, false, false, pop_size).clicked() {
                    pop = Some(false);
                }
                if wrap {
                    return;
                }
                discard_row(ui, c, inline, &v, &mut close);
            });
            if wrap {
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| discard_row(ui, c, inline, &v, &mut close));
            }
        });
        // A reply that just opened is scrolled so all of it shows with the end of the message it
        // answers above it (up to a third of the view). It's done for a few frames, as the text
        // box takes its height only once its text is laid out.
        let place_id = egui::Id::unique(("compose-place", place as u8));
        if place_view {
            ui.data_mut(|d| d.insert_temp(place_id, 3u8));
        }
        let frames: u8 = ui.data(|d| d.get_temp(place_id)).unwrap_or(0);
        if frames > 0 {
            ui.data_mut(|d| d.insert_temp(place_id, frames - 1));
            let r = card.response.rect;
            let above = context_above(view, r.height());
            // At once, not animated, so the cards never slide while the reply finds its height.
            ui.scroll_to_rect_animation(Rect::from_min_max(egui::pos2(r.left(), r.top() - above), egui::pos2(r.right(), r.top() + 1.0)), Some(egui::Align::TOP), egui::style::ScrollAnimation::none());
        }
        if attach {
            self.chooser.ask(Want::Attach, Ask::open_many("Attach Files"));
        }
        if let Some(out) = pop {
            let back_to = self.composer.as_ref().and_then(|c| c.conv).filter(|k| !out && self.selected != Some(*k));
            if let Some(c) = self.composer.as_mut() {
                c.popped = out;
                c.focus = Focus::Body;
            }
            // Popped in while another conversation is open: its conversation opens again.
            if back_to.is_some() {
                self.keep_now(false);
                let c = self.composer.take();
                self.select(back_to);
                if self.composer.is_none() {
                    self.composer = c;
                }
            }
        }
        if close {
            if let Some(c) = self.composer.take()
                && let Some(i) = c.kept_in
            {
                self.forget_draft(i, &c.id);
            }
            return;
        }
        if send {
            self.send();
        }
    }
}

/// Discard on the right of the composer's last line, the question it asks once something was
/// written, and when the draft was saved (in the title line instead, under a conversation).
fn discard_row(ui: &mut egui::Ui, c: &mut Composer, inline: bool, v: &egui::Visuals, close: &mut bool) {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        if c.discard_ask {
            if ui.button("Keep Writing").clicked() {
                c.discard_ask = false;
            }
            if rivet_look::widgets::danger_button(ui, "Discard").clicked() {
                *close = true;
            }
            ui.add(egui::Label::new(egui::RichText::new("Discard what you wrote?").size(12.5)).wrap());
        } else {
            if ui.button("Discard").clicked() {
                if asks_first(c) { c.discard_ask = true } else { *close = true }
            }
            if let Some(at) = c.kept_at.as_ref().filter(|_| !inline) {
                ui.label(egui::RichText::new(format!("Draft saved at {at}")).size(12.0).color(v.weak_text_color()));
            }
        }
    });
}

/// Whether Discard asks first: once something was written, and for a draft brought back, since
/// discarding it deletes it from the Drafts folder too.
pub(super) fn asks_first(c: &Composer) -> bool {
    !c.draft.is_empty() && (c.draft != c.opened || c.kept_in.is_some())
}

/// The tallest the text of a reply under its conversation grows before it scrolls, in a view
/// this tall: about half of it.
pub(super) fn body_most(view: f32) -> f32 {
    (view * 0.45).clamp(150.0, 460.0)
}

/// How much of the message above a reply that just opened stays in view: what the reply leaves,
/// up to a third of the view, and never less than a line or two.
pub(super) fn context_above(view: f32, reply: f32) -> f32 {
    (view - reply - 12.0).clamp(40.0, (view * 0.3).max(40.0))
}

/// How wide a button with these words is drawn.
/// How wide the Pop out and Pop in buttons are.
const POP_WIDTH: f32 = 30.0;

pub(super) fn text_button_width(ui: &egui::Ui, text: &str) -> f32 {
    ui.painter().layout_no_wrap(text.to_string(), egui::TextStyle::Button.resolve(ui.style()), Color32::WHITE).size().x + ui.spacing().button_padding.x * 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_sends_are_said_plainly() {
        assert_eq!(send_problem("The mail server won't send to sam@example.org: 550 5.1.1 User unknown"), "The mail server won't deliver to sam@example.org. Check the address, then send it again.");
        assert!(send_problem("The mail server didn't take the message: 552 5.3.4 Message size exceeds fixed limit").starts_with("The message is too big"));
        assert!(send_problem("The mail server didn't take the message: 451 4.3.0 Try again later").starts_with("The mail server is busy"));
        assert!(send_problem("The mail server didn't take the sign-in: 535 5.7.8 Bad credentials").starts_with("The mail server didn't accept the sign-in"));
        assert!(send_problem("The mail server stopped answering (connection reset).").starts_with("Mail couldn't send the message."));
    }

    #[test]
    fn who_a_message_goes_to() {
        let d = Draft { to: "Sam Lee <sam@example.org>, kim@example.org".into(), cc: "lee@example.org".into(), ..Default::default() };
        assert_eq!(who_to(&d), "Sam Lee and 2 others");
        assert_eq!(sig_block("Rivet\n"), "\n\n-- \nRivet");
        assert_eq!(sig_block(" "), "");
    }
}
