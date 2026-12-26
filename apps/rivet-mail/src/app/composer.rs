//! The composer. A new message is written in place of the conversation; a reply or a forward is
//! written under its conversation, as one more card. Either can pop out to a window of its own.
//! The people are chips (`recipients`), the text is formatted as it's typed (`editor`) and sent as
//! HTML with a plain copy, and the quote waits folded behind a button.
//! What's written is kept as a draft a moment after each change, so it comes back after Mail
//! closes, and goes up to the account's Drafts folder on the server every few seconds while it
//! changes, so other computers and programs see it. Send waits a few seconds, with Undo in the status bar, before the message goes; a
//! message that couldn't go comes back with the reason.

use chrono::{Local, TimeZone};
use eframe::egui::{self, Color32, Rect, Vec2};
use rivet_accounts::Error;
#[cfg(test)]
use rivet_accounts::ErrorKind;
use rivet_look::chooser::Ask;
use rivet_look::fonts::ui_font;
use rivet_look::theme::{r_button, r_md, r_sm};
use rivet_mailbox::cache::{Action, Cache, DRAFT_ID, OnServer};
use rivet_mailbox::compose::{self, Draft, mentions_attachment};
use rivet_mailbox::imap::Role;
use rivet_mailbox::mime::{self, Addr, parse_addrs};

use super::status::{Fix, Level};
use super::{MailApp, Want, editor, recipients, size_text};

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
    /// The text, with the cursor at its end.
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
    pub show_bcc: bool,
    pub discard_ask: bool,
    /// What went wrong, in a sentence, and the server's own words.
    pub problem: Option<(String, String)>,
    /// The problem was a send that failed, so Try Again sends it again.
    pub retry: bool,
    pub focus: Focus,
    /// Said above it when it came back after Mail closed.
    pub restored: Option<String>,
    /// What's typed in To, Cc and Bcc and not yet a chip, and the suggestion the arrows are on.
    pub typing: [String; 3],
    pub pick: usize,
    /// The quote is shown, to read or change.
    pub quote_open: bool,
    /// People to suggest: from contacts, and the people mail came from or went to, newest first.
    pub contacts: Option<rivet_card::Store>,
    pub known: Vec<Addr>,
}

impl Composer {
    /// What's typed in To, Cc and Bcc made into people, before the message is kept or sent.
    fn finish_typing(&mut self) {
        for (k, list) in [&mut self.draft.to, &mut self.draft.cc, &mut self.draft.bcc].into_iter().enumerate() {
            let t = std::mem::take(&mut self.typing[k]);
            if t.trim().is_empty() {
                continue;
            }
            let mut people = parse_addrs(list);
            people.extend(compose::take_addresses(&t, true).0);
            *list = recipients::join(&people);
        }
    }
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

/// Who a message goes to, as a sentence says it: "Sam Lee", or "Sam Lee and 2 others".
pub(super) fn who_to(d: &Draft) -> String {
    let all: Vec<Addr> = [&d.to, &d.cc, &d.bcc].into_iter().flat_map(|s| parse_addrs(s)).collect();
    let first = all.first().map(|a| a.shown().to_string()).unwrap_or_default();
    match all.len() {
        0 | 1 => first,
        2 => format!("{first} and 1 other"),
        n => format!("{first} and {} others", n - 1),
    }
}

/// A failed send in plain words: what happened and what to do. The server's own words go after.
pub(super) fn send_problem(e: &Error) -> String {
    let sign_in = e.kind.about_sign_in();
    let e = e.message.as_str();
    let after = |w: &str| e.split_once(w).map(|(_, r)| r.split(':').next().unwrap_or("").trim().to_string());
    let code = e.split_once(": ").map(|(_, r)| r.trim_start()).and_then(|r| r.get(..3)).unwrap_or("");
    if sign_in {
        "The mail server didn't accept the sign-in. Sign in again in Preferences.".into()
    } else if let Some(who) = after("won't send to ") {
        format!("The mail server won't deliver to {who}. Check the address.")
    } else if let Some(who) = after("won't send from ") {
        format!("The mail server won't send from {who}. Choose another From address.")
    } else if e.contains("didn't take the message") && (code == "552" || e.contains("5.3.4") || e.to_lowercase().contains("size")) {
        "The message is too big for the mail server. Remove an attachment.".into()
    } else if code.starts_with('4') {
        "The mail server is busy. Try again in a few minutes.".into()
    } else if e.contains("didn't take the message") {
        "The mail server turned the message down.".into()
    } else if e.contains("only connects without TLS") {
        "Mail sends only over a secure connection. Choose TLS in Preferences.".into()
    } else {
        "Mail couldn't reach the mail server. The message is kept here.".into()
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
        let open = if kind == Writing::New { self.acct } else { self.open_acct() };
        let acct = chosen.unwrap_or(open).min(self.accounts.len().saturating_sub(1));
        if chosen.is_some() {
            draft.from = self.me(acct);
        }
        if let Some(a) = self.accounts.get(acct) {
            let from = if draft.from.email.is_empty() { a.email.clone() } else { draft.from.email.clone() };
            // The account the message is from signs it, whichever account is open.
            let signer = self.accounts.iter().position(|a| a.addresses().iter().any(|x| x.email.eq_ignore_ascii_case(&from))).unwrap_or(acct);
            draft.sign(&self.signature_on(signer, &from, kind == Writing::New));
        }
        let focus = if kind == Writing::Reply || !draft.to.trim().is_empty() { Focus::Body } else { Focus::To };
        let conv = if kind == Writing::New { None } else { self.selected };
        let popped = kind != Writing::New && self.s.reply_window;
        self.composer = Some(self.composer_for(acct, draft, kind, conv, popped, new_id(), None, focus, None));
    }

    /// Write the open message from another address: its signature takes the place of the old
    /// one's, unless it was turned off; what's written stays as it is.
    pub(super) fn switch_from(&mut self, acct: usize, from: Addr) {
        let Some(c) = self.composer.as_ref() else { return };
        let new = c.kind == Writing::New;
        let old = self.signature_on(c.acct, &c.draft.from.email, new);
        let next = self.signature_on(acct, &from.email, new);
        if let Some(c) = self.composer.as_mut() {
            c.draft.swap_signature(&old, &next);
            c.acct = acct;
            c.draft.from = from;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn composer_for(&self, acct: usize, draft: Draft, kind: Writing, conv: Option<u64>, popped: bool, id: String, kept_in: Option<usize>, focus: Focus, restored: Option<String>) -> Composer {
        // Checks never read the person's own contacts.
        let contacts = if self.checking { None } else { Some(rivet_card::Store::open(&rivet_card::default_root())) };
        Composer {
            acct,
            show_cc: !draft.cc.is_empty(),
            show_bcc: !draft.bcc.is_empty(),
            kind,
            conv,
            popped,
            id,
            opened: draft.clone(),
            kept: draft.clone(),
            kept_in,
            kept_at: None,
            changed_at: None,
            discard_ask: false,
            problem: None,
            retry: false,
            focus,
            restored,
            typing: Default::default(),
            pick: 0,
            quote_open: false,
            contacts,
            known: self.people_known(),
            draft,
        }
    }

    /// Everyone mail came from or went to, newest first, each address once, without the
    /// person's own; with a few sample contacts in checks.
    fn people_known(&self) -> Vec<Addr> {
        let own: Vec<String> = self.accounts.iter().flat_map(|a| a.addresses()).map(|a| a.email.to_lowercase()).collect();
        let mut seen: Vec<(i64, &Addr)> = Vec::new();
        for c in &self.caches {
            for k in &c.folders {
                for m in &k.messages {
                    let people: Box<dyn Iterator<Item = &Addr>> = if k.folder.role == Role::Sent { Box::new(m.to.iter().chain(&m.cc)) } else { Box::new(m.from.iter()) };
                    seen.extend(people.map(|a| (m.date, a)));
                }
            }
        }
        seen.sort_by_key(|s| std::cmp::Reverse(s.0));
        let mut out: Vec<Addr> = Vec::new();
        for (_, a) in seen {
            let e = a.email.to_lowercase();
            if !e.is_empty() && !own.contains(&e) && !e.contains("noreply") && !e.contains("no-reply") && !out.iter().any(|o| o.email.eq_ignore_ascii_case(&a.email)) {
                out.push(a.clone());
            }
            if out.len() >= 2000 {
                break;
            }
        }
        if self.checking {
            out.extend([Addr::new("Samira Khan", "samira@example.org"), Addr::new("Sam Ortiz", "sam.ortiz@studio.example")]);
        }
        out
    }

    /// Reply to a message of the open conversation (the newest when `mi` is none).
    pub(super) fn reply_to(&mut self, mi: Option<usize>, all: bool) {
        let Some(m) = self.open.as_ref().and_then(|o| mi.map_or(o.messages.last(), |i| o.messages.get(i))).map(|m| m.msg.clone()) else { return };
        let mine: Vec<Addr> = self.accounts.iter().flat_map(|a| a.addresses()).collect();
        let own: Vec<String> = mine.iter().map(|a| a.email.clone()).collect();
        // From the address it came to, when that's one of this account's.
        let ai = self.open_acct();
        let me = compose::addressed_as(&m, &self.accounts.get(ai).map(|a| a.addresses()).unwrap_or_default()).cloned().unwrap_or_else(|| self.me(ai));
        let mut d = compose::reply(&m, &me, &own, all);
        if !self.s.quote {
            d.quote.clear();
        }
        self.compose(d, Writing::Reply);
    }

    /// Forward a message of the open conversation (the newest when `mi` is none).
    pub(super) fn forward_msg(&mut self, mi: Option<usize>) {
        let Some(m) = self.open.as_ref().and_then(|o| mi.map_or(o.messages.last(), |i| o.messages.get(i))).map(|m| m.msg.clone()) else { return };
        let d = compose::forward(&m, &self.me(self.open_acct()));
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
        let find = |app: &MailApp| app.convs.iter().find(|c| c.acct == acct && c.items.iter().any(|&(i, j)| app.caches[acct].folders[i].messages[j].message_id == message_id)).map(|c| c.key);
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
        let popped = kind != Writing::New && self.s.reply_window;
        self.composer = Some(self.composer_for(acct, draft, kind, conv, popped, id, Some(acct), Focus::Body, restored));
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
        c.finish_typing();
        c.retry = false;
        let to = c.draft.recipients();
        if to.is_empty() {
            c.problem = Some(("Add someone to send it to.".into(), String::new()));
            c.focus = Focus::To;
            return;
        }
        if let Some(bad) = to.iter().find(|a| !compose::is_address(a)) {
            c.problem = Some((format!("\u{201c}{bad}\u{201d} isn't an email address."), String::new()));
            return;
        }
        if c.draft.subject.trim().is_empty() && c.draft.body.trim().is_empty() && c.draft.quote.trim().is_empty() && c.draft.attachments.is_empty() {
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
                if self.lines.lines().any(|n| n.who == who && n.slot == super::status::SENDING) {
                    self.say(&who, Level::Working, text, "", Fix::Undo);
                }
                ctx.request_repaint_after(std::time::Duration::from_secs_f64((left - left.floor()).max(0.05)));
                continue;
            }
            self.lines.clear_slot(&who, super::status::SENDING);
            let o = &mut self.outgoing[k];
            o.handed = true;
            let (acct, id, to, bytes) = (o.acct, o.id.clone(), o.to.clone(), o.bytes.clone());
            if let (Some(a), Some(c)) = (self.accounts.get(acct).cloned(), self.caches.get(acct).cloned()) {
                self.worker.send(a, c, to, bytes, id);
            }
        }
    }

    /// A message handed to the worker went, waits in the Outbox, or failed.
    pub(super) fn sent(&mut self, id: &str, result: Result<(), Error>) {
        let Some(k) = self.outgoing.iter().position(|o| o.id == id) else { return };
        let o = self.outgoing.remove(k);
        let i = o.acct;
        let Some(who) = self.accounts.get(i).map(|a| a.email.clone()) else { return };
        match result {
            Err(e) if !e.message.contains("Outbox") => {
                self.done_working(&who);
                let plain = send_problem(&e);
                let e = e.message;
                let free = self.composer.as_ref().is_none_or(|c| c.draft.is_empty() || c.draft == c.opened);
                if free {
                    self.open_draft(i, o.id, o.draft.clone(), None);
                    if let Some(c) = self.composer.as_mut() {
                        c.problem = Some((plain, e));
                        c.retry = true;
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
        // One window for each draft, so splits each with a draft popped out keep theirs apart.
        let id = egui::ViewportId::from_hash_of(("rivet-mail-composer", &c.id));
        let builder = egui::ViewportBuilder::default().with_title(title).with_app_id("rivet-mail").with_inner_size([720.0, 620.0]).with_min_inner_size([420.0, 360.0]).with_transparent(rivet_look::glass::see_through());
        let mut close = false;
        ctx.show_viewport_immediate(id, builder, |ui, _| {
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
        let froms: Vec<(usize, Addr)> = self.accounts.iter().enumerate().flat_map(|(i, a)| a.addresses().into_iter().map(move |x| (i, x))).collect();
        // Each address's signature: the one a message gets (`on`) and its own, for the menu.
        let new = self.composer.as_ref().is_some_and(|c| c.kind == Writing::New);
        let sigs: Vec<(rivet_mailbox::signature::Signature, rivet_mailbox::signature::Signature)> = froms.iter().map(|(i, a)| (self.signature_on(*i, &a.email, new), self.signature_for(*i, &a.email))).collect();
        if let Some(c) = self.composer.as_ref() {
            let shown = rivet_mailbox::signature::Signature { text: c.draft.signature.clone(), pictures: c.draft.signature_pictures.iter().map(|p| rivet_mailbox::signature::Picture { name: p.name.clone(), mime: p.mime.clone(), data: p.data.clone() }).collect() };
            super::signatures::load(ui.ctx(), &shown, &mut self.pictures);
        }
        let pictures = &self.pictures;
        let retro = rivet_look::style::retro(ui.ctx());
        let ctx = ui.ctx().clone();
        let mut icon = |name: &str| self.icons.symbolic(&ctx, name, 32);
        let pop_out = icon("rivet-pop-out-symbolic");
        let pop_in = icon("rivet-pop-in-symbolic");
        let clip = icon("mail-attachment-symbolic");
        let send_icon = icon("mail-send-symbolic");
        let link_icon = icon("insert-link-symbolic");
        let bullets = icon("format-list-bulleted-symbolic");
        let numbers = icon("format-list-numbered-symbolic");
        let quote_icon = icon("format-text-blockquote-symbolic");
        let trash = icon("user-trash-symbolic");
        let more = icon("open-menu-symbolic");
        let look = editor::Look::of(ui, accent);
        let danger = rivet_look::theme::status(ui.ctx()).danger;
        let warning = rivet_look::theme::status(ui.ctx()).warning;
        let fmt_tips: Vec<String> = crate::keys::FORMATS.iter().map(|(a, _)| self.tip(a.label, a)).collect();
        let send_keys = self.key_of(&crate::keys::SEND);
        let hits = if self.prefs.is_none() { self.s.keys.take(&ctx, |s| s == rivet_look::keys::Scope::Text) } else { Vec::new() };
        let Some(c) = self.composer.as_mut() else { return };
        let mut send = false;
        let mut close = false;
        let mut attach = false;
        let mut pop: Option<bool> = None;
        let inline = place == Place::Inline;
        // Pictures or files pasted are attached; files dropped on the window too, further down.
        take_pasted(ui.ctx(), c);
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
        let frame = rivet_look::ink::framed(egui::Frame::NONE.fill(v.panel_fill).corner_radius(r_md()).stroke(v.widgets.noninteractive.bg_stroke).inner_margin(egui::Margin::symmetric(16, 12)), &v);
        // The visible height of the conversation the reply is written in, or of its window.
        let view = ui.clip_rect().height();
        let mut place_view = false;
        let sep = |ui: &mut egui::Ui| {
            let r = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), egui::Sense::hover()).0;
            ui.painter().hline(r.x_range(), r.center().y, egui::Stroke::new(1.0, v.widgets.noninteractive.bg_stroke.color.gamma_multiply(0.7)));
        };
        let card = frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 4.0;
            if inline {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(c.kind.title()).strong().color(v.strong_text_color()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if rivet_look::toolbar::icon_button(ui, pop_out.as_ref(), "⇱", "Pop out", true, false, true, Vec2::splat(24.0)).clicked() {
                            pop = Some(true);
                        }
                        if let Some(at) = &c.kept_at {
                            ui.add(egui::Label::new(egui::RichText::new(format!("Saved {at}")).size(12.0 * rivet_look::fonts::scale()).color(v.weak_text_color())).truncate());
                        }
                    });
                });
            }
            if let Some(note) = &c.restored {
                ui.label(egui::RichText::new(note).size(12.5 * rivet_look::fonts::scale()).color(v.weak_text_color()));
            }
            // From, when there's more than one address to send from.
            if froms.len() > 1 {
                ui.horizontal(|ui| {
                    recipients::row_label(ui, "From");
                    let shown = c.draft.from.display();
                    egui::ComboBox::from_id_salt(("compose-from", place as u8)).selected_text(shown).width((ui.available_width() - 40.0).clamp(120.0, 360.0)).truncate().show_ui(ui, |ui| {
                        let now = froms.iter().position(|(i, a)| *i == c.acct && a.email.eq_ignore_ascii_case(&c.draft.from.email));
                        for (k, (i, a)) in froms.iter().enumerate() {
                            let on = now == Some(k);
                            if ui.selectable_label(on, a.display()).clicked() && !on {
                                // The new address's signature takes the old one's place; what's
                                // written stays as it is.
                                if let (Some(old), Some(new)) = (now.and_then(|n| sigs.get(n)), sigs.get(k)) {
                                    c.draft.swap_signature(&old.0, &new.0);
                                }
                                c.acct = *i;
                                c.draft.from = a.clone();
                            }
                        }
                    });
                });
                sep(ui);
            }
            // To, Cc and Bcc. Cc and Bcc wait behind their buttons on To's line.
            let contacts = c.contacts.as_ref();
            let known = &c.known;
            let find = |typed: &str, taken: &[Addr]| -> Vec<Addr> {
                let book: Vec<Addr> = contacts.map(|s| s.suggest(typed, 8).into_iter().map(|h| Addr::new(&h.name, &h.email)).collect()).unwrap_or_default();
                recipients::suggest(typed, &book, known, taken, 6)
            };
            let focus_to = c.focus == Focus::To;
            let buttons = !c.show_cc || !c.show_bcc;
            let right = if buttons { 70.0 } else { 0.0 };
            let top = ui.cursor().min;
            let fields: [(&str, bool); 3] = [("To", true), ("Cc", c.show_cc), ("Bcc", c.show_bcc)];
            let mut changed = false;
            for (k, (label, shown)) in fields.into_iter().enumerate() {
                if !shown {
                    continue;
                }
                let list = match k {
                    0 => &mut c.draft.to,
                    1 => &mut c.draft.cc,
                    _ => &mut c.draft.bcc,
                };
                let id = egui::Id::unique(("compose-people", place as u8, k));
                let hint = if k == 0 { "Name or email" } else { "" };
                let f = recipients::field(ui, label, id, list, &mut c.typing[k], &mut c.pick, &find, focus_to && k == 0, hint, if k == 0 { right } else { 0.0 });
                changed |= f.changed;
                sep(ui);
            }
            let _ = changed;
            if buttons {
                let w = ui.max_rect().right();
                let mut x = w;
                for (label, which) in [("Bcc", 2), ("Cc", 1)] {
                    let hidden = if which == 1 { !c.show_cc } else { !c.show_bcc };
                    if !hidden {
                        continue;
                    }
                    let tw = text_button_width(ui, label);
                    x -= tw;
                    let r = Rect::from_min_size(egui::pos2(x, top.y + 1.0), Vec2::new(tw, 24.0));
                    // Drawn over To's line without taking room in the column.
                    let mut over = ui.new_child(egui::UiBuilder::new().max_rect(r));
                    if over.add(egui::Button::new(egui::RichText::new(label).color(v.weak_text_color())).frame_when_inactive(false)).on_hover_text(if which == 1 { "Add Cc" } else { "Add Bcc" }).clicked() {
                        if which == 1 {
                            c.show_cc = true;
                        } else {
                            c.show_bcc = true;
                        }
                    }
                    x -= 2.0;
                }
            }
            // A reply keeps its subject out of the way; a new message and a forward show it.
            if !(inline && c.kind == Writing::Reply) {
                ui.horizontal(|ui| {
                    recipients::row_label(ui, "Subject");
                    ui.add(egui::TextEdit::singleline(&mut c.draft.subject).frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(4, 4))).desired_width(ui.available_width()).id_salt(("compose-subject", place as u8))).accessible_name("Subject");
                });
                sep(ui);
            }
            ui.add_space(4.0);
            // The text. Under a conversation it starts at six lines and grows with what's written,
            // up to about half the view, then scrolls; in a window or in place of the
            // conversation it fills the room.
            let (rows, most) = if inline { (6, body_most(view)) } else { (((ui.available_height() - 150.0) / 21.0).max(6.0) as usize, f32::INFINITY) };
            let body_id = egui::Id::unique(("compose-body", place as u8));
            if ui.memory(|m| m.has_focus(body_id))
                && !c.draft.plain
                && let Some(f) = editor::keys(&hits)
            {
                editor::apply(ui.ctx(), body_id, &mut c.draft.body, f);
            }
            let raw = if ui.memory(|m| m.has_focus(body_id)) { egui::TextEdit::load_state(ui.ctx(), body_id).and_then(|s| s.cursor.char_range()).map(|r| editor::line_of(&c.draft.body, r.primary.index.0)) } else { None };
            let plain = c.draft.plain;
            let tall_id = egui::Id::unique(("compose-body-height", place as u8));
            let tall: f32 = ui.data(|d| d.get_temp(tall_id)).unwrap_or(0.0);
            let hint = if c.kind == Writing::Reply { "Write your reply" } else { "Write your message" };
            let scroller = egui::ScrollArea::vertical().id_salt(("compose-body-scroll", place as u8)).max_height(most).min_scrolled_height(tall.min(most)).auto_shrink([false, true]).show(ui, |ui| {
                let mut layouter = |ui: &egui::Ui, buf: &dyn egui::TextBuffer, wrap: f32| {
                    let mut job = editor::job(buf.as_str(), plain, raw, &look);
                    job.wrap.max_width = wrap;
                    ui.fonts_mut(|f| f.layout_job(job))
                };
                let out = egui::TextEdit::multiline(&mut c.draft.body)
                    .id(body_id)
                    .frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(0, 2)))
                    .desired_rows(rows)
                    .desired_width(f32::INFINITY)
                    .lock_focus(true)
                    .hint_text(egui::RichText::new(hint).font(ui_font(look.size)).color(v.weak_text_color()))
                    .layouter(&mut layouter)
                    .show(ui);
                editor::decorate(ui, &c.draft.body, plain, raw, &out, &look);
                if out.response.has_focus() {
                    rivet_look::a11y::takes_tab(ui.ctx(), out.response.id);
                }
                out
            });
            ui.data_mut(|d| d.insert_temp(tall_id, scroller.content_size.y));
            let body = scroller.inner;
            let body_resp = (*body.response).clone().accessible_name("Message");
            // The cursor starts at the end of what's written, or in To when it's empty.
            match std::mem::replace(&mut c.focus, Focus::None) {
                Focus::Body => {
                    body_resp.request_focus();
                    let mut st = body.state;
                    let end = c.draft.body.chars().count();
                    st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(end))));
                    st.store(ui.ctx(), body_resp.id);
                    place_view = inline;
                }
                Focus::To => place_view = inline,
                Focus::None => {}
            }
            // The signature, after its line, as it goes in the message.
            if !c.draft.signature.trim().is_empty() {
                let shown = rivet_mailbox::signature::Signature { text: c.draft.signature.clone(), pictures: c.draft.signature_pictures.iter().map(|p| rivet_mailbox::signature::Picture { name: p.name.clone(), mime: p.mime.clone(), data: p.data.clone() }).collect() };
                ui.add_space(2.0);
                ui.label(egui::RichText::new("-- ").size(13.0 * rivet_look::fonts::scale()).color(v.weak_text_color()));
                let mut open = false;
                // Drawn dimmer than what's written: it's the account's, not this message's.
                let mut doc = super::signatures::doc(&shown);
                doc.signature = std::iter::once(0..doc.blocks.len()).collect();
                super::draw_doc(ui, &doc, pictures, false, accent, &mut open);
            }
            // The quote waits folded behind a button, as it goes after the signature.
            if !c.draft.quote.trim().is_empty() {
                ui.add_space(2.0);
                let tip = if c.quote_open { "Hide the quoted message" } else { "Show the quoted message" };
                let dots = egui::Button::new(egui::RichText::new("•••").size(10.0 * rivet_look::fonts::scale()).color(v.text_color())).fill(v.widgets.inactive.weak_bg_fill).corner_radius(r_sm().max(6)).min_size(Vec2::new(34.0, 16.0));
                if ui.add(dots).on_hover_text(tip).accessible_name(tip).clicked() {
                    c.quote_open = !c.quote_open;
                }
                if c.quote_open {
                    let r = egui::Frame::NONE.inner_margin(egui::Margin { left: 10, right: 0, top: 2, bottom: 2 }).show(ui, |ui| {
                        ui.add(egui::TextEdit::multiline(&mut c.draft.quote).frame(egui::Frame::NONE).desired_width(f32::INFINITY).desired_rows(2).text_color(v.weak_text_color()).font(ui_font(13.5)).id_salt(("compose-quote", place as u8))).accessible_name("Quoted message");
                    });
                    let rr = r.response.rect;
                    ui.painter().vline(rr.left() + 2.0, rr.y_range(), egui::Stroke::new(2.0, v.weak_text_color().gamma_multiply(0.5)));
                }
            }
            if !c.draft.attachments.is_empty() {
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    let mut remove = None;
                    for (i, a) in c.draft.attachments.iter().enumerate() {
                        egui::Frame::NONE.fill(v.widgets.inactive.weak_bg_fill).corner_radius(r_sm().max(6)).inner_margin(egui::Margin { left: 8, right: 3, top: 3, bottom: 3 }).show(ui, |ui| {
                            ui.spacing_mut().item_spacing.x = 5.0;
                            match &clip {
                                Some(t) => {
                                    ui.add(egui::Image::from_texture(t).fit_to_exact_size(Vec2::splat(14.0)).tint(v.text_color()));
                                }
                                None => {
                                    ui.label("📎");
                                }
                            }
                            ui.add(egui::Label::new(egui::RichText::new(&a.name).size(13.0 * rivet_look::fonts::scale())).truncate());
                            ui.label(egui::RichText::new(size_text(a.data.len())).size(12.0 * rivet_look::fonts::scale()).color(v.weak_text_color()));
                            if ui.add(egui::Button::new(egui::RichText::new("✕").size(10.0 * rivet_look::fonts::scale()).color(v.weak_text_color())).frame(false).min_size(Vec2::splat(18.0))).on_hover_text("Remove").clicked() {
                                remove = Some(i);
                            }
                        });
                    }
                    if let Some(i) = remove {
                        c.draft.attachments.remove(i);
                    }
                });
            }
            // Said "attached" with nothing attached.
            if c.draft.attachments.is_empty() && mentions_attachment(&c.draft.body) {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("You mention an attachment, but nothing is attached.").size(12.5 * rivet_look::fonts::scale()).color(warning));
                    if ui.small_button("Attach Files…").clicked() {
                        attach = true;
                    }
                });
            }
            // What went wrong, on one line; the server's own words when pointed at.
            if let Some((p, detail)) = &c.problem {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let l = ui.add(egui::Label::new(egui::RichText::new(p).color(danger).size(12.5 * rivet_look::fonts::scale())).truncate());
                    if !detail.is_empty() {
                        l.on_hover_text(detail);
                    }
                    if c.retry && ui.small_button("Try Again").clicked() {
                        send = true;
                    }
                });
            }
            ui.add_space(6.0);
            // Send, the formatting, Attach; Discard and the menu on the right.
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let on = ui.visuals().selection.stroke.color;
                let b = match &send_icon {
                    Some(t) => egui::Button::image_and_text(egui::Image::from_texture(t).fit_to_exact_size(Vec2::splat(14.0)).tint(on), egui::RichText::new("Send").color(on)),
                    None => egui::Button::new(egui::RichText::new("Send").color(on)),
                };
                if ui.add(rivet_look::widgets::primary(ui, b).min_size(Vec2::new(76.0, 28.0)).corner_radius(r_button())).on_hover_text(send_keys.as_str()).clicked() || hits.contains(&crate::keys::SEND.id) {
                    send = true;
                }
                ui.add_space(8.0);
                let mut fmt = None;
                if !c.draft.plain {
                    let fg = v.text_color();
                    if editor::fmt_button(ui, None, egui::RichText::new("B").size(15.0 * rivet_look::fonts::scale()).family(rivet_look::live::editor_bold_family()).color(fg), &fmt_tips[0]) {
                        fmt = Some(editor::Fmt::Bold);
                    }
                    if editor::fmt_button(ui, None, egui::RichText::new("I").size(15.0 * rivet_look::fonts::scale()).italics().color(fg), &fmt_tips[1]) {
                        fmt = Some(editor::Fmt::Italic);
                    }
                    if editor::fmt_button(ui, link_icon.as_ref(), egui::RichText::new("Link"), &fmt_tips[2]) {
                        fmt = Some(editor::Fmt::Link);
                    }
                    if editor::fmt_button(ui, bullets.as_ref(), egui::RichText::new("•"), &fmt_tips[3]) {
                        fmt = Some(editor::Fmt::Bullet);
                    }
                    if editor::fmt_button(ui, numbers.as_ref(), egui::RichText::new("1."), &fmt_tips[4]) {
                        fmt = Some(editor::Fmt::Numbered);
                    }
                    if editor::fmt_button(ui, quote_icon.as_ref(), egui::RichText::new("❝"), &fmt_tips[5]) {
                        fmt = Some(editor::Fmt::Quote);
                    }
                    ui.add_space(4.0);
                }
                if let Some(f) = fmt {
                    editor::apply(ui.ctx(), body_id, &mut c.draft.body, f);
                }
                if editor::fmt_button(ui, clip.as_ref(), egui::RichText::new("Attach"), "Attach Files") {
                    attach = true;
                }
                let pop_size = Vec2::new(28.0, 26.0);
                if place == Place::Panel && rivet_look::toolbar::icon_button(ui, pop_out.as_ref(), "⇱", "Pop out", true, false, true, pop_size).clicked() {
                    pop = Some(true);
                }
                if place == Place::Window && c.conv.is_some() && rivet_look::toolbar::icon_button(ui, pop_in.as_ref(), "⇲", "Pop in", true, false, true, pop_size).clicked() {
                    pop = Some(false);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    if c.discard_ask {
                        if ui.button("Keep Writing").clicked() {
                            c.discard_ask = false;
                        }
                        if rivet_look::widgets::danger_button(ui, "Discard").clicked() {
                            close = true;
                        }
                        ui.add(egui::Label::new(egui::RichText::new("Discard this draft?").size(12.5 * rivet_look::fonts::scale())).truncate());
                        return;
                    }
                    if rivet_look::toolbar::icon_button(ui, trash.as_ref(), "Discard", "Discard", true, false, true, Vec2::new(28.0, 26.0)).clicked() {
                        if asks_first(c) { c.discard_ask = true } else { close = true }
                    }
                    let menu = match &more {
                        Some(t) => egui::Button::image(egui::Image::from_texture(t).fit_to_exact_size(Vec2::splat(15.0)).tint(v.text_color())),
                        None => egui::Button::new("…"),
                    };
                    egui::containers::menu::MenuButton::from_button(menu.frame_when_inactive(false).min_size(Vec2::new(28.0, 26.0)))
                        .ui(ui, |ui| {
                            let mut plain = c.draft.plain;
                            if ui.checkbox(&mut plain, "Plain Text").clicked() {
                                // Plain text drops the formatting's marks rather than sending them.
                                if plain {
                                    c.draft.body = rivet_mailbox::markup::to_plain(&c.draft.body);
                                }
                                c.draft.plain = plain;
                            }
                            let now = froms.iter().position(|(i, a)| *i == c.acct && a.email.eq_ignore_ascii_case(&c.draft.from.email));
                            let own = now.and_then(|n| sigs.get(n)).map(|s| s.1.clone()).unwrap_or_default();
                            if !own.is_empty() {
                                let mut signed = !c.draft.signature.trim().is_empty();
                                if ui.checkbox(&mut signed, "Signature").clicked() {
                                    c.draft.sign(&if signed { own } else { Default::default() });
                                }
                            }
                            ui.separator();
                            if ui.add_enabled(!c.show_cc, egui::Button::new("Add Cc")).clicked() {
                                c.show_cc = true;
                                ui.close();
                            }
                            if ui.add_enabled(!c.show_bcc, egui::Button::new("Add Bcc")).clicked() {
                                c.show_bcc = true;
                                ui.close();
                            }
                        })
                        .0
                        .on_hover_text("More");
                    if let Some(at) = c.kept_at.as_ref().filter(|_| !inline) {
                        ui.label(egui::RichText::new(format!("Saved {at}")).size(12.0 * rivet_look::fonts::scale()).color(v.weak_text_color()));
                    }
                });
            });
        });
        // Files dropped on the window are attached; while they're held over it, the card says so.
        for p in rivet_kit::wldrop::show(ui.ctx(), card.response.rect, "Drop to attach to this message", "") {
            attach_file(c, &p);
        }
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

/// Attach the file at \`p\`, or say in the composer why it couldn't be.
pub(super) fn attach_file(c: &mut Composer, p: &std::path::Path) {
    match std::fs::read(p) {
        Ok(data) => {
            let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "attachment".into());
            let mime = rivet_xdg::mime::MimeDb::load().guess_by_name(p).unwrap_or_else(|| "application/octet-stream".into());
            c.draft.attachments.push(rivet_mailbox::mime::Attachment { name, mime, data, ..Default::default() });
        }
        Err(e) => {
            c.problem = Some((format!("Couldn't attach {}. Check you can open it.", p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()), e.to_string()));
            c.retry = false;
        }
    }
}

/// Files copied in a file manager and pasted: their paths, one per line, when every line is a file.
fn pasted_files(text: &str) -> Option<Vec<std::path::PathBuf>> {
    let paths: Vec<std::path::PathBuf> = text.lines().map(str::trim).filter(|l| !l.is_empty()).map(|l| std::path::PathBuf::from(rivet_xdg::places::percent_decode(l.strip_prefix("file://").unwrap_or(l)))).collect();
    (!paths.is_empty() && paths.iter().all(|p| p.is_absolute() && p.is_file())).then_some(paths)
}

/// A picture pasted into the composer is attached as a PNG, and files pasted from a file manager
/// are attached, instead of their paths being typed in.
fn take_pasted(ctx: &egui::Context, c: &mut Composer) {
    let mut files = Vec::new();
    let mut pictures = Vec::new();
    ctx.input_mut(|i| {
        i.events.retain(|e| match e {
            egui::Event::PasteImage(img) => {
                pictures.push(img.clone());
                false
            }
            egui::Event::Paste(text) => match pasted_files(text) {
                Some(found) => {
                    files.extend(found);
                    false
                }
                None => true,
            },
            _ => true,
        })
    });
    for f in files {
        attach_file(c, &f);
    }
    for img in pictures {
        if let Some(data) = png(&img) {
            let n = c.draft.attachments.iter().filter(|a| a.name.starts_with("Pasted picture")).count();
            let name = if n == 0 { "Pasted picture.png".to_string() } else { format!("Pasted picture {}.png", n + 1) };
            c.draft.attachments.push(rivet_mailbox::mime::Attachment { name, mime: "image/png".into(), data, ..Default::default() });
        }
    }
}

/// A picture as PNG bytes.
pub(super) fn png(img: &egui::ColorImage) -> Option<Vec<u8>> {
    let [w, h] = img.size;
    let rgba: Vec<u8> = img.pixels.iter().flat_map(|p| p.to_srgba_unmultiplied()).collect();
    let buf = image::RgbaImage::from_raw(w as u32, h as u32, rgba)?;
    let mut out = std::io::Cursor::new(Vec::new());
    buf.write_to(&mut out, image::ImageFormat::Png).ok()?;
    Some(out.into_inner())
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
pub(super) fn text_button_width(ui: &egui::Ui, text: &str) -> f32 {
    ui.painter().layout_no_wrap(text.to_string(), egui::TextStyle::Button.resolve(ui.style()), Color32::WHITE).size().x + ui.spacing().button_padding.x * 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_sends_are_said_plainly() {
        assert_eq!(send_problem(&"The mail server won't send to sam@example.org: 550 5.1.1 User unknown".into()), "The mail server won't deliver to sam@example.org. Check the address.");
        assert!(send_problem(&"The mail server didn't take the message: 552 5.3.4 Message size exceeds fixed limit".into()).starts_with("The message is too big"));
        assert!(send_problem(&"The mail server didn't take the message: 451 4.3.0 Try again later".into()).starts_with("The mail server is busy"));
        assert!(send_problem(&Error::new(ErrorKind::Refused, "The mail server didn't take the sign-in: 535 5.7.8 Bad credentials")).starts_with("The mail server didn't accept the sign-in"));
        assert!(send_problem(&"The mail server stopped answering (connection reset).".into()).starts_with("Mail couldn't reach the mail server."));
    }

    #[test]
    fn who_a_message_goes_to() {
        let d = Draft { to: "Sam Lee <sam@example.org>, kim@example.org".into(), cc: "lee@example.org".into(), ..Default::default() };
        assert_eq!(who_to(&d), "Sam Lee and 2 others");
    }
}
