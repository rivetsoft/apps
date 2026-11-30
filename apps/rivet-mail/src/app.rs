//! Rivet Mail's window: the accounts and their folders, the conversations in a folder, and the
//! conversation open, with the composer and adding an account in place.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};

use chrono::{Datelike, Local, TimeZone};
use eframe::egui::{self, Align2, Color32, Rect, Sense, Vec2};
use rivet_accounts::{Client, Provider};
use rivet_look::a11y::Access;
use rivet_look::chooser::{Ask, Chooser};
use rivet_look::fonts::ui_font;
use rivet_look::icons::IconTheme;
use rivet_look::live::{Choice, LiveLook};
use rivet_look::palette::mix;
use rivet_look::theme::{paint_tex, r_button, r_md, r_sm, retro_ink, retro_line};
use rivet_look::windows::{self, WinState};
use rivet_mailbox::account::{self, Account, Auth, Security, Server};
use rivet_mailbox::autoconfig::Found;
use rivet_mailbox::cache::{Action, Cache, Summary};
use rivet_mailbox::compose::{self, Draft};
use rivet_mailbox::html::{Doc, Kind};
use rivet_mailbox::imap::Role;
use rivet_mailbox::mime::{Addr, Attachment};
use rivet_mailbox::{sync, thread};

use crate::settings::{Settings, Tool};
use crate::worker::{Opened, Reply, Worker};

pub const ICON_SVG: &str = include_str!("../data/rivet-mail.svg");

/// What the file picker was asked for.
#[derive(Clone, Debug, PartialEq)]
enum Want {
    Attach,
    /// An attachment to save: the message's place in the open conversation, and the attachment's.
    Save(usize, usize),
}

/// A conversation in the list: its messages (folder and place in it), newest last.
#[derive(Clone, Debug)]
struct Conv {
    key: u64,
    items: Vec<(usize, usize)>,
    latest: i64,
    unread: usize,
    flagged: bool,
    attachments: bool,
    subject: String,
    people: String,
    preview: String,
}

struct OpenConv {
    key: u64,
    loading: bool,
    messages: Vec<Opened>,
    expanded: Vec<bool>,
    show_images: Vec<bool>,
}

struct Composer {
    acct: usize,
    draft: Draft,
    show_cc: bool,
    sending: bool,
    discard_ask: bool,
    problem: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Step {
    Address,
    SignIn(Provider),
    Password,
}

struct Setup {
    step: Step,
    name: String,
    email: String,
    password: String,
    user: String,
    imap: Server,
    smtp: Server,
    imap_port: String,
    smtp_port: String,
    servers: bool,
    guessed: bool,
    own: bool,
    client_id: String,
    client_secret: String,
    busy: bool,
    cancel: Option<Arc<AtomicBool>>,
    problem: Option<String>,
}

impl Setup {
    fn new() -> Setup {
        Setup {
            step: Step::Address,
            name: String::new(),
            email: String::new(),
            password: String::new(),
            user: String::new(),
            imap: Server::default(),
            smtp: Server::default(),
            imap_port: String::new(),
            smtp_port: String::new(),
            servers: false,
            guessed: false,
            own: false,
            client_id: String::new(),
            client_secret: String::new(),
            busy: false,
            cancel: None,
            problem: None,
        }
    }

    fn found(&mut self, f: &Found) {
        self.imap = f.imap.clone();
        self.smtp = f.smtp.clone();
        self.imap_port = f.imap.port.to_string();
        self.smtp_port = f.smtp.port.to_string();
        self.user = if f.local_user { self.email.split('@').next().unwrap_or("").to_string() } else { self.email.trim().to_string() };
        self.guessed = f.guessed;
        self.servers = f.guessed;
    }
}

pub struct MailApp {
    s: Settings,
    look: LiveLook,
    icons: IconTheme,
    shot: Option<rivet_kit::Shot>,
    checking: bool,
    accounts: Vec<Account>,
    caches: Vec<Cache>,
    syncing: Vec<bool>,
    again: Vec<bool>,
    synced_at: Vec<f64>,
    watchers: Vec<Arc<AtomicBool>>,
    acct: usize,
    folder: String,
    convs: Vec<Conv>,
    convs_for: Option<(usize, String, u64, String)>,
    version: u64,
    selected: Option<u64>,
    open: Option<OpenConv>,
    query: String,
    searched: Option<(String, Vec<(usize, u32)>)>,
    asked: String,
    composer: Option<Composer>,
    setup: Option<Setup>,
    remove_ask: Option<usize>,
    /// The Customize Toolbar window, while it's open.
    customize: Option<WinState>,
    note: Option<String>,
    problem: Option<String>,
    pictures: HashMap<String, Option<egui::TextureHandle>>,
    worker: Worker,
    rx: Receiver<Reply>,
    chooser: Chooser<Want>,
    /// What the window was started for, done once the accounts are read.
    start: Option<Start>,
}

/// A number for a conversation that stays the same as it grows: its first message's id.
fn key_of(s: &Summary, folder: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    if s.message_id.is_empty() {
        (folder, s.uid).hash(&mut h)
    } else {
        s.message_id.hash(&mut h)
    }
    h.finish()
}

/// When a message came, as the list says it: the time today, the day this week, else the date.
fn when(t: i64) -> String {
    let Some(d) = Local.timestamp_opt(t, 0).single() else { return String::new() };
    let now = Local::now();
    if d.date_naive() == now.date_naive() {
        d.format("%H:%M").to_string()
    } else if (now.date_naive() - d.date_naive()).num_days() < 7 {
        d.format("%a").to_string()
    } else if d.year() == now.year() {
        d.format("%b %-d").to_string()
    } else {
        d.format("%b %-d, %Y").to_string()
    }
}

fn size_text(n: usize) -> String {
    if n < 1024 {
        format!("{n} B")
    } else if n < 1024 * 1024 {
        format!("{} KB", n / 1024)
    } else {
        format!("{:.1} MB", n as f64 / 1048576.0)
    }
}

/// A person's color, from their address.
fn person_color(email: &str) -> Color32 {
    const C: [[u8; 3]; 8] = [[0x5b, 0x8d, 0xef], [0x3f, 0xa8, 0x7c], [0xd9, 0x77, 0x3c], [0xb0, 0x5c, 0xd6], [0xd6, 0x4f, 0x6f], [0x2f, 0x9f, 0xb8], [0xa0, 0x8a, 0x2e], [0x6c, 0x74, 0xd8]];
    let n = email.bytes().fold(0u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    let [r, g, b] = C[(n % 8) as usize];
    Color32::from_rgb(r, g, b)
}

fn role_icon(role: Role) -> &'static str {
    match role {
        Role::Inbox => "mail-inbox-symbolic",
        Role::Drafts => "mail-drafts-symbolic",
        Role::Sent => "mail-send-symbolic",
        Role::Archive => "mail-archive-symbolic",
        Role::Junk => "mail-mark-junk-symbolic",
        Role::Trash => "user-trash-symbolic",
        _ => "folder-symbolic",
    }
}

/// What the window can be started for, besides showing the inbox.
#[derive(Clone, Debug, PartialEq)]
pub enum Start {
    /// Write to a mailto: address.
    Write(String),
    /// Open the conversation of a message: its account, folder and UID (Rivet Shell's plugin).
    Open(String, String, u32),
    /// Search the mail for these words.
    Search(String),
}

/// A mailto: address as a draft (RFC 6068): who to, and its subject, body and copies.
pub fn mailto_draft(url: &str, from: Addr) -> Draft {
    let rest = url.strip_prefix("mailto:").unwrap_or(url);
    let (to, query) = rest.split_once('?').unwrap_or((rest, ""));
    let mut d = Draft { from, to: rivet_xdg::places::percent_decode(to), ..Default::default() };
    for pair in query.split('&') {
        let Some((k, v)) = pair.split_once('=') else { continue };
        let v = rivet_xdg::places::percent_decode(v);
        match k.to_ascii_lowercase().as_str() {
            "subject" => d.subject = v,
            "body" => d.body = v,
            "cc" => d.cc = v,
            "bcc" => d.bcc = v,
            "to" => d.to = if d.to.is_empty() { v } else { format!("{}, {v}", d.to) },
            "in-reply-to" => d.in_reply_to = v.trim_matches(['<', '>']).to_string(),
            _ => {}
        }
    }
    d
}

impl MailApp {
    pub fn new(cc: &eframe::CreationContext, start: Option<Start>, screenshot: Option<PathBuf>) -> MailApp {
        let checking = screenshot.is_some();
        if checking {
            crate::settings::NO_SAVE.store(true, Ordering::Relaxed);
        }
        let mut s = if checking { Settings::default() } else { Settings::load() };
        // Checks: RIVET_MAIL_THEME=light|dark.
        if checking && std::env::var("RIVET_MAIL_THEME").is_ok_and(|v| v == "light") {
            s.theme = rivet_look::theme::Mode::Light;
        }
        let (tx, rx) = channel();
        let worker = Worker::new(tx, cc.egui_ctx.clone());
        let scene = if checking { std::env::var("RIVET_MAIL_SCENE").unwrap_or_default() } else { String::new() };
        let (accounts, caches) = if !checking {
            (account::list(), Vec::new())
        } else if scene == "empty" {
            (Vec::new(), Vec::new())
        } else {
            (vec![crate::sample::account(), crate::sample::work_account()], crate::sample::caches())
        };
        let n = accounts.len();
        let caches = if checking { caches } else { accounts.iter().map(|a| Cache { dir: rivet_mailbox::cache::account_dir(&a.id), folders: Vec::new() }).collect() };
        let mut look = LiveLook::new();
        look.set_style(s.style);
        let mut app = MailApp {
            look,
            icons: IconTheme::new("hicolor"),
            shot: screenshot.map(rivet_kit::Shot::new),
            checking,
            syncing: vec![false; n],
            again: vec![false; n],
            synced_at: vec![if checking { f64::INFINITY } else { -1e9 }; n],
            watchers: Vec::new(),
            acct: 0,
            folder: "INBOX".into(),
            convs: Vec::new(),
            convs_for: None,
            version: 0,
            selected: None,
            open: None,
            query: String::new(),
            searched: None,
            asked: String::new(),
            composer: None,
            setup: None,
            remove_ask: None,
            customize: None,
            note: None,
            problem: None,
            pictures: HashMap::new(),
            worker,
            rx,
            chooser: Chooser::default(),
            start,
            accounts,
            caches,
            s,
        };
        if let Some((id, folder)) = app.s.last.split_once(':')
            && let Some(i) = app.accounts.iter().position(|a| a.id == id)
        {
            app.acct = i;
            app.folder = folder.to_string();
        }
        if !checking {
            for a in &app.accounts {
                app.worker.load(a.id.clone());
            }
            app.start_watchers();
            if app.accounts.is_empty() {
                app.setup = Some(Setup::new());
            }
        } else {
            app.scene(&scene);
        }
        app
    }

    /// Checks: RIVET_MAIL_SCENE picks what the window shows (see main.rs).
    fn scene(&mut self, scene: &str) {
        self.refresh_convs();
        let pick = |app: &MailApp, subject: &str| app.convs.iter().find(|c| c.subject.contains(subject)).map(|c| c.key);
        match scene {
            "empty" => {}
            "setup" | "setup-password" => {
                let mut st = Setup::new();
                st.name = "Rivet".into();
                st.email = "rivet@example.com".into();
                if scene == "setup-password" {
                    st.step = Step::Password;
                    st.password = "app-password".into();
                    st.found(&Found { imap: Server::new("imap.example.com", 993, Security::Tls), smtp: Server::new("smtp.example.com", 465, Security::Tls), provider: None, local_user: false, guessed: false });
                    st.servers = true;
                }
                self.setup = Some(st);
                self.select(pick(self, "Lunch"));
            }
            "setup-google" => {
                let mut st = Setup::new();
                st.step = Step::SignIn(Provider::Google);
                st.name = "Rivet".into();
                st.email = "rivet@gmail.com".into();
                self.setup = Some(st);
                self.select(pick(self, "Lunch"));
            }
            "compose" => {
                self.select(pick(self, "Lunch"));
                self.reply(false);
                if let Some(c) = self.composer.as_mut() {
                    c.draft.body = format!("Sounds good, see you there.\n\nRivet{}", c.draft.body);
                }
            }
            "newsletter" => self.select(pick(self, "arrivals")),
            "search" => {
                self.query = "report".into();
                self.searched = Some(("report".into(), self.caches[0].search("report")));
                self.refresh_convs();
                self.select(pick(self, "Q4"));
            }
            "attachment" => self.select(pick(self, "Q4")),
            "toolbar" => {
                self.select(pick(self, "Lunch"));
                self.customize = Some(customize_win());
            }
            _ => self.select(pick(self, "Lunch")),
        }
    }

    fn choice(&self) -> Choice {
        Choice { mode: self.s.theme, accent: self.s.accent, follow_desktop_colors: self.s.follow_desktop_colors, text_size: self.s.text_size }
    }

    fn start_watchers(&mut self) {
        for w in self.watchers.drain(..) {
            w.store(true, Ordering::Relaxed);
        }
        for a in &self.accounts {
            let stop = Arc::new(AtomicBool::new(false));
            self.worker.watch(a.clone(), stop.clone());
            self.watchers.push(stop);
        }
    }

    fn sync(&mut self, i: usize) {
        if self.checking || i >= self.accounts.len() {
            return;
        }
        if self.syncing[i] {
            self.again[i] = true;
            return;
        }
        self.syncing[i] = true;
        self.worker.sync(self.accounts[i].clone(), self.s.first_sync, self.s.notify);
    }

    /// Take a change to the server soon: now when nothing else is talking to it.
    fn push(&mut self, i: usize) {
        if self.checking {
            return;
        }
        if self.syncing[i] {
            self.again[i] = true;
            return;
        }
        self.syncing[i] = true;
        self.worker.push(self.accounts[i].clone());
    }

    fn reload_accounts(&mut self) {
        let old: Vec<(String, Cache)> = self.accounts.iter().map(|a| a.id.clone()).zip(std::mem::take(&mut self.caches)).collect();
        self.accounts = account::list();
        let n = self.accounts.len();
        self.caches = self.accounts.iter().map(|a| old.iter().find(|(id, _)| *id == a.id).map(|(_, c)| c.clone()).unwrap_or_else(|| Cache { dir: rivet_mailbox::cache::account_dir(&a.id), folders: Vec::new() })).collect();
        self.syncing = vec![false; n];
        self.again = vec![false; n];
        self.synced_at = vec![-1e9; n];
        self.acct = self.acct.min(n.saturating_sub(1));
        self.start_watchers();
        self.changed();
    }

    fn changed(&mut self) {
        self.version += 1;
    }

    /// The conversations of the open folder (or matching the search), newest first.
    fn refresh_convs(&mut self) {
        let want = (self.acct, self.folder.clone(), self.version, self.searched.as_ref().map(|(q, _)| q.clone()).unwrap_or_default());
        if self.convs_for.as_ref() == Some(&want) {
            return;
        }
        self.convs_for = Some(want);
        self.convs.clear();
        let Some(cache) = self.caches.get(self.acct) else { return };
        let Some(fi) = cache.find(&self.folder) else { return };
        let role = cache.folders[fi].folder.role;
        let hits: Option<HashSet<(usize, u32)>> = self.searched.as_ref().map(|(_, h)| h.iter().copied().collect());
        // Trash and Junk keep to themselves; other folders' conversations take in each other's
        // messages (a reply in Sent beside the message in the inbox).
        let separate = |r: Role| matches!(r, Role::Trash | Role::Junk);
        let mut all: Vec<(usize, usize)> = Vec::new();
        for (i, k) in cache.folders.iter().enumerate() {
            let take = if hits.is_some() {
                true
            } else if separate(role) {
                i == fi
            } else {
                !separate(k.folder.role)
            };
            if take {
                all.extend((0..k.messages.len()).map(|j| (i, j)));
            }
        }
        let msg = |&(i, j): &(usize, usize)| &cache.folders[i].messages[j];
        let keys: Vec<(&str, &[String])> = all.iter().map(|p| (msg(p).message_id.as_str(), msg(p).parents.as_slice())).collect();
        let groups = thread::group(&keys);
        let mut by_group: HashMap<usize, Vec<(usize, usize)>> = HashMap::new();
        for (p, g) in all.iter().zip(groups) {
            by_group.entry(g).or_default().push(*p);
        }
        for (_, mut items) in by_group {
            let shown = match &hits {
                Some(h) => items.iter().any(|&(i, j)| h.contains(&(i, cache.folders[i].messages[j].uid))),
                None => items.iter().any(|&(i, _)| i == fi),
            };
            if !shown {
                continue;
            }
            items.sort_by_key(|p| (msg(p).date, p.0 != fi));
            // One copy of a message in two folders.
            let mut seen_ids: HashSet<String> = HashSet::new();
            items.retain(|p| msg(p).message_id.is_empty() || seen_ids.insert(msg(p).message_id.clone()));
            let first = msg(&items[0]);
            let last = msg(items.last().unwrap_or(&items[0]));
            let mut people: Vec<String> = Vec::new();
            for p in &items {
                let s = msg(p);
                let name = if cache.folders[p.0].folder.role == Role::Sent { "Me".to_string() } else { s.from.first().map(|a| a.shown().split_whitespace().next().unwrap_or("").to_string()).unwrap_or_default() };
                if !name.is_empty() && !people.contains(&name) {
                    people.push(name);
                }
            }
            if people.len() == 1 && people[0] != "Me" {
                people[0] = last.from.first().filter(|_| cache.folders[items.last().map(|p| p.0).unwrap_or(0)].folder.role != Role::Sent).or(first.from.first()).map(|a| a.shown().to_string()).unwrap_or_default();
            }
            self.convs.push(Conv {
                key: key_of(first, &cache.folders[items[0].0].folder.name),
                latest: last.date,
                unread: items.iter().filter(|p| !msg(p).seen()).count(),
                flagged: items.iter().any(|p| msg(p).flagged()),
                attachments: items.iter().any(|p| msg(p).attachments),
                subject: thread::base_subject(&first.subject).to_string(),
                people: people.join(", "),
                preview: last.preview.clone(),
                items,
            });
        }
        self.convs.sort_by_key(|c| std::cmp::Reverse(c.latest));
    }

    /// Open the conversation a message is in, once its account's mail has been read; the
    /// folder it's in is shown.
    fn open_message(&mut self, id: String, folder: String, uid: u32) {
        let Some(i) = self.accounts.iter().position(|a| a.id == id) else { return };
        if self.caches[i].folders.is_empty() {
            self.start = Some(Start::Open(id, folder, uid));
            return;
        }
        let Some(fi) = self.caches[i].find(&folder) else { return };
        self.acct = i;
        self.folder = folder;
        self.query.clear();
        self.asked.clear();
        self.searched = None;
        self.refresh_convs();
        let cache = &self.caches[i];
        let key = self.convs.iter().find(|c| c.items.iter().any(|&(f, j)| f == fi && cache.folders[f].messages[j].uid == uid)).map(|c| c.key);
        self.select(key);
    }

    fn conv(&self, key: u64) -> Option<&Conv> {
        self.convs.iter().find(|c| c.key == key)
    }

    /// Open a conversation: read its messages on a thread, and mark them read.
    fn select(&mut self, key: Option<u64>) {
        self.selected = key;
        self.composer = None;
        let Some(key) = key else {
            self.open = None;
            return;
        };
        let Some(conv) = self.conv(key).cloned() else { return };
        let cache = &self.caches[self.acct];
        let items: Vec<PathBuf> = conv.items.iter().map(|&(i, j)| cache.folder_dir(&cache.folders[i].folder.name).join(format!("{}.eml", cache.folders[i].messages[j].uid))).collect();
        let unread: Vec<bool> = conv.items.iter().map(|&(i, j)| !cache.folders[i].messages[j].seen()).collect();
        let n = items.len();
        // The newest message and the unread ones open; the rest show a line each.
        let expanded: Vec<bool> = (0..n).map(|k| k + 1 == n || unread[k]).collect();
        if self.checking {
            let messages = items.into_iter().filter_map(|p| std::fs::read(p).ok().map(|raw| crate::worker::read(&raw))).collect();
            self.open = Some(OpenConv { key, loading: false, messages, expanded, show_images: vec![false; n] });
            return;
        }
        self.open = Some(OpenConv { key, loading: true, messages: Vec::new(), expanded, show_images: vec![false; n] });
        self.worker.open(key, items);
        self.mark(&conv, "\\Seen", true);
    }

    /// Set a flag on a conversation's messages (those not set already).
    fn mark(&mut self, conv: &Conv, flag: &str, on: bool) {
        let cache = &mut self.caches[self.acct];
        let mut by_folder: HashMap<String, Vec<u32>> = HashMap::new();
        for &(i, j) in &conv.items {
            let m = &cache.folders[i].messages[j];
            let has = m.flags.iter().any(|f| f.eq_ignore_ascii_case(flag));
            if has != on {
                by_folder.entry(cache.folders[i].folder.name.clone()).or_default().push(m.uid);
            }
        }
        if by_folder.is_empty() {
            return;
        }
        for (folder, uids) in by_folder {
            let _ = cache.apply(Action::Flag { folder, uids, flag: flag.to_string(), on });
        }
        self.changed();
        self.push(self.acct);
    }

    /// The open conversation's messages in the open folder.
    fn here(&self) -> Option<(Conv, Vec<u32>)> {
        let conv = self.conv(self.selected?)?.clone();
        let cache = &self.caches[self.acct];
        let fi = cache.find(&self.folder)?;
        let uids = conv.items.iter().filter(|p| p.0 == fi).map(|&(i, j)| cache.folders[i].messages[j].uid).collect();
        Some((conv, uids))
    }

    fn archive(&mut self) {
        let Some((_, uids)) = self.here() else { return };
        if uids.is_empty() {
            return;
        }
        let dest = sync::archive_dest(&self.accounts[self.acct], &self.caches[self.acct]);
        if dest == self.folder {
            return;
        }
        let folder = self.folder.clone();
        let _ = self.caches[self.acct].apply(Action::Move { folder, uids, dest });
        self.after_removal("Archived");
    }

    fn delete(&mut self) {
        let Some((_, uids)) = self.here() else { return };
        if uids.is_empty() {
            return;
        }
        let a = sync::delete_action(&self.caches[self.acct], &self.folder, uids);
        let word = if matches!(a, Action::Delete { .. }) { "Deleted" } else { "Moved to the Trash" };
        let _ = self.caches[self.acct].apply(a);
        self.after_removal(word);
    }

    /// After the open conversation left the folder: the next one opens.
    fn after_removal(&mut self, word: &str) {
        let pos = self.selected.and_then(|k| self.convs.iter().position(|c| c.key == k)).unwrap_or(0);
        self.changed();
        self.refresh_convs();
        let next = self.convs.get(pos).or(self.convs.last()).map(|c| c.key);
        self.note = Some(word.to_string());
        self.select(next);
        self.push(self.acct);
    }

    fn me(&self, i: usize) -> Addr {
        self.accounts.get(i).map(|a| Addr::new(&a.name, &a.email)).unwrap_or_default()
    }

    fn compose(&mut self, mut draft: Draft) {
        let acct = self.acct.min(self.accounts.len().saturating_sub(1));
        if let Some(a) = self.accounts.get(acct)
            && !a.signature.is_empty()
            && draft.in_reply_to.is_empty()
            && draft.body.is_empty()
        {
            draft.body = format!("\n\n-- \n{}", a.signature);
        }
        self.composer = Some(Composer { acct, show_cc: !draft.cc.is_empty() || !draft.bcc.is_empty(), draft, sending: false, discard_ask: false, problem: None });
    }

    fn reply(&mut self, all: bool) {
        let Some(open) = &self.open else { return };
        let Some(last) = open.messages.last() else { return };
        let d = compose::reply(&last.msg, &self.me(self.acct), all);
        self.compose(d);
    }

    fn forward(&mut self) {
        let Some(open) = &self.open else { return };
        let Some(last) = open.messages.last() else { return };
        let d = compose::forward(&last.msg, &self.me(self.acct));
        self.compose(d);
    }

    fn take_replies(&mut self, ctx: &egui::Context) {
        while let Ok(r) = self.rx.try_recv() {
            match r {
                Reply::Note(n) => self.note = Some(n),
                Reply::Reloaded { id, cache } => {
                    if let Some(i) = self.accounts.iter().position(|a| a.id == id) {
                        self.caches[i] = cache;
                        self.changed();
                    }
                }
                Reply::Loaded { id, cache } => {
                    if let Some(i) = self.accounts.iter().position(|a| a.id == id) {
                        // A sync that finished first has newer mail.
                        if self.caches[i].folders.is_empty() {
                            self.caches[i] = cache;
                        }
                        if self.caches[i].find(&self.folder).is_none() && i == self.acct {
                            self.folder = "INBOX".into();
                        }
                        self.changed();
                    }
                }
                Reply::Synced { id, cache, report } => {
                    if let Some(i) = self.accounts.iter().position(|a| a.id == id) {
                        self.caches[i] = cache;
                        self.syncing[i] = false;
                        self.synced_at[i] = ctx.input(|inp| inp.time);
                        self.note = if report.problems.is_empty() { None } else { Some(report.problems.join("; ")) };
                        if report.sent > 0 {
                            self.note = Some(format!("Sent {} from the Outbox", report.sent));
                        }
                        if self.caches[i].find(&self.folder).is_none() && i == self.acct {
                            self.folder = "INBOX".into();
                        }
                        self.changed();
                        if std::mem::take(&mut self.again[i]) {
                            self.sync(i);
                        }
                    }
                }
                Reply::SyncFailed { id, problem } => {
                    if let Some(i) = self.accounts.iter().position(|a| a.id == id) {
                        self.syncing[i] = false;
                        if problem == sync::BUSY {
                            // Another program is syncing it (Rivet Shell's plugin): read what it
                            // brought down and look again in half a minute.
                            self.synced_at[i] = ctx.input(|inp| inp.time) - self.s.check_minutes as f64 * 60.0 + 30.0;
                            self.worker.reload(id);
                        } else {
                            self.synced_at[i] = ctx.input(|inp| inp.time);
                            self.note = Some(format!("{}: {problem}", self.accounts[i].email));
                        }
                    }
                }
                Reply::Pushed { id, result } => {
                    if let Some(i) = self.accounts.iter().position(|a| a.id == id) {
                        self.syncing[i] = false;
                        match result {
                            Ok(p) if !p.is_empty() => self.note = Some(p.join("; ")),
                            Ok(_) => {}
                            Err(e) => self.note = Some(format!("Offline: changes go to the server later ({e})")),
                        }
                        if std::mem::take(&mut self.again[i]) {
                            self.sync(i);
                        }
                    }
                }
                Reply::Changed(id) => {
                    if let Some(i) = self.accounts.iter().position(|a| a.id == id) {
                        self.sync(i);
                    }
                }
                Reply::Opened { key, messages } => {
                    if let Some(o) = self.open.as_mut().filter(|o| o.key == key) {
                        o.loading = false;
                        o.expanded.resize(messages.len(), true);
                        o.show_images.resize(messages.len(), false);
                        o.messages = messages;
                        for m in &o.messages {
                            for (cid, img) in &m.inline {
                                let tex = ctx.load_texture(format!("mail:{cid}"), img.clone(), egui::TextureOptions::LINEAR);
                                self.pictures.insert(cid.clone(), Some(tex));
                            }
                        }
                    }
                }
                Reply::Sent { id, result } => {
                    let i = self.accounts.iter().position(|a| a.id == id);
                    match result {
                        Ok(()) => {
                            self.composer = None;
                            self.note = Some("Sent".into());
                            if let Some(i) = i {
                                self.sync(i);
                            }
                        }
                        Err(e) if e.contains("Outbox") => {
                            self.composer = None;
                            self.note = Some(e);
                        }
                        Err(e) => {
                            if let Some(c) = self.composer.as_mut() {
                                c.sending = false;
                                c.problem = Some(e);
                            }
                        }
                    }
                }
                Reply::Detected { email, found } => {
                    if let Some(st) = self.setup.as_mut().filter(|s| s.email.trim() == email) {
                        st.busy = false;
                        match found {
                            Ok(f) => {
                                st.found(&f);
                                st.step = Step::Password;
                            }
                            Err(e) => st.problem = Some(e),
                        }
                    }
                }
                Reply::Added(result) => match result {
                    Ok(a) => {
                        self.setup = None;
                        self.reload_accounts();
                        if let Some(i) = self.accounts.iter().position(|x| x.id == a.id) {
                            self.acct = i;
                            self.folder = "INBOX".into();
                            self.note = Some(format!("Added {}: bringing your mail down…", a.email));
                            self.sync(i);
                        }
                    }
                    Err(e) => {
                        if let Some(st) = self.setup.as_mut() {
                            st.busy = false;
                            st.cancel = None;
                            st.problem = Some(e);
                        }
                    }
                },
                Reply::Picture { url, image } => {
                    let tex = image.map(|img| ctx.load_texture(format!("mail:{url}"), img, egui::TextureOptions::LINEAR));
                    self.pictures.insert(url, tex);
                }
                Reply::Searched { query, hits } => {
                    if query == self.query.trim() {
                        self.searched = Some((query, hits));
                        self.changed();
                    }
                }
            }
        }
    }

    /// Checks for new mail every few minutes (servers with IDLE say so at once too).
    fn tend(&mut self, ctx: &egui::Context) {
        if self.checking {
            return;
        }
        let now = ctx.input(|i| i.time);
        let every = self.s.check_minutes as f64 * 60.0;
        for i in 0..self.accounts.len() {
            if !self.syncing[i] && now - self.synced_at[i] >= every {
                self.synced_at[i] = now;
                self.sync(i);
            }
        }
        ctx.request_repaint_after(std::time::Duration::from_secs(30));
        match self.start.take() {
            Some(Start::Write(url)) if !self.accounts.is_empty() => {
                let d = mailto_draft(&url, self.me(self.acct));
                self.compose(d);
            }
            Some(Start::Open(id, folder, uid)) => self.open_message(id, folder, uid),
            Some(Start::Search(q)) => self.query = q,
            other => self.start = other,
        }
        // Searching as you type, after a pause.
        let q = self.query.trim().to_string();
        if q != self.asked {
            self.asked = q.clone();
            if q.is_empty() {
                self.searched = None;
                self.changed();
            } else if let Some(c) = self.caches.get(self.acct) {
                self.worker.search(c.clone(), q);
            }
        }
    }

    fn keys(&mut self, ctx: &egui::Context) {
        if ctx.memory(|m| m.focused().is_some()) && self.composer.is_some() {
            return;
        }
        let typing = ctx.memory(|m| m.focused().is_some());
        let (cmd, shift) = ctx.input(|i| (i.modifiers.command, i.modifiers.shift));
        let pressed = |k: egui::Key| ctx.input(|i| i.key_pressed(k));
        if cmd && pressed(egui::Key::N) && !self.accounts.is_empty() {
            self.compose(Draft { from: self.me(self.acct), ..Default::default() });
        }
        if self.open.is_some() && !typing {
            if cmd && pressed(egui::Key::R) {
                self.reply(shift);
            }
            if cmd && pressed(egui::Key::L) {
                self.forward();
            }
            if pressed(egui::Key::Delete) {
                self.delete();
            }
            if !cmd && pressed(egui::Key::A) {
                self.archive();
            }
            if !cmd
                && pressed(egui::Key::S)
                && let Some((conv, _)) = self.here()
            {
                self.mark(&conv, "\\Flagged", !conv.flagged);
            }
        }
        if !typing && (pressed(egui::Key::ArrowDown) || pressed(egui::Key::J) || pressed(egui::Key::ArrowUp) || pressed(egui::Key::K)) {
            let pos = self.selected.and_then(|k| self.convs.iter().position(|c| c.key == k));
            let down = pressed(egui::Key::ArrowDown) || pressed(egui::Key::J);
            let next = match pos {
                Some(p) if down => (p + 1).min(self.convs.len().saturating_sub(1)),
                Some(p) => p.saturating_sub(1),
                None => 0,
            };
            if let Some(c) = self.convs.get(next) {
                self.select(Some(c.key));
            }
        }
    }

    fn icon(&mut self, ctx: &egui::Context, name: &str) -> Option<egui::TextureHandle> {
        self.icons.symbolic(ctx, name, 32)
    }
}

// ------------------------------------------------------------------ drawing

impl eframe::App for MailApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let c = self.choice();
        self.look.set_fonts(&ctx, "", "", "");
        self.look.frame(&ctx, &c, self.shot.is_none());
        self.chooser.watch(frame);
        if let Some((want, paths)) = self.chooser.show(&ctx) {
            self.chosen(want, paths);
        }
        self.take_replies(&ctx);
        self.tend(&ctx);
        self.refresh_convs();
        self.keys(&ctx);
        let v = ctx.global_style().visuals.clone();
        let accent = v.selection.bg_fill;
        let side_fill = mix(v.window_fill, v.panel_fill, 0.6);
        egui::Panel::top("mail-toolbar").show_separator_line(false).frame(egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin { left: 12, right: 12, top: 10, bottom: 8 })).show(ui, |ui| self.toolbar(ui));
        if !self.accounts.is_empty() {
            egui::Panel::left("mail-folders")
                .show_separator_line(false)
                .resizable(true)
                .default_size(self.s.sidebar_width)
                .size_range(170.0..=360.0)
                .frame(egui::Frame::NONE.fill(side_fill).inner_margin(egui::Margin { left: 10, right: 10, top: 10, bottom: 10 }))
                .show(ui, |ui| self.sidebar(ui, accent));
            egui::Panel::left("mail-list").show_separator_line(true).resizable(true).default_size(self.s.list_width).size_range(260.0..=620.0).frame(egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin { left: 6, right: 6, top: 4, bottom: 6 })).show(ui, |ui| self.list(ui, accent));
        }
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(v.extreme_bg_color).inner_margin(egui::Margin { left: 18, right: 18, top: 12, bottom: 12 })).show(ui, |ui| {
            if let Some(p) = self.problem.clone() {
                let r = egui::Frame::NONE.fill(rivet_look::theme::status(ui.ctx()).warning.gamma_multiply(0.18)).corner_radius(r_sm()).inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(p);
                        ui.button("Dismiss").clicked()
                    })
                    .inner
                });
                if r.inner {
                    self.problem = None;
                }
            }
            if self.accounts.is_empty() {
                self.no_accounts(ui, accent);
            } else if self.composer.is_some() {
                self.composer_ui(ui, accent);
            } else {
                self.conversation(ui, accent);
            }
        });
        self.setup_window(&ctx, accent);
        self.customize_window(&ctx);
        self.remove_window(&ctx);
        if let Some(shot) = self.shot.as_mut() {
            shot.step(&ctx);
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        for w in &self.watchers {
            w.store(true, Ordering::Relaxed);
        }
        if let Some(a) = self.accounts.get(self.acct) {
            self.s.last = format!("{}:{}", a.id, self.folder);
        }
        self.s.save();
        if self.checking {
            let _ = std::fs::remove_dir_all(crate::sample::root());
        }
    }
}

impl MailApp {
    fn chosen(&mut self, want: Want, paths: Vec<PathBuf>) {
        match want {
            Want::Attach => {
                let Some(c) = self.composer.as_mut() else { return };
                for p in paths {
                    match std::fs::read(&p) {
                        Ok(data) => {
                            let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "attachment".into());
                            let mime = rivet_xdg::mime::MimeDb::load().guess_by_name(&p).unwrap_or_else(|| "application/octet-stream".into());
                            c.draft.attachments.push(Attachment { name, mime, data, ..Default::default() });
                        }
                        Err(e) => c.problem = Some(format!("Couldn't read {}: {e}", p.display())),
                    }
                }
            }
            Want::Save(m, a) => {
                let (Some(p), Some(open)) = (paths.first(), self.open.as_ref()) else { return };
                if let Some(att) = open.messages.get(m).and_then(|o| o.msg.attachments.get(a)) {
                    self.note = Some(match std::fs::write(p, &att.data) {
                        Ok(()) => format!("Saved {}", p.display()),
                        Err(e) => format!("Couldn't save {}: {e}", p.display()),
                    });
                }
            }
        }
    }

    fn tool(&mut self, ui: &mut egui::Ui, icon: &str, fallback: &str, tip: &str, enabled: bool) -> bool {
        let tex = self.icon(ui.ctx(), icon);
        rivet_look::toolbar::icon_button(ui, tex.as_ref(), fallback, tip, enabled, false, true, rivet_look::toolbar::BUTTON).clicked()
    }

    /// Draws the toolbar from the arranged layout: the buttons before the search field on the
    /// left, the ones after it on the right, and what Mail is doing in the space between.
    fn toolbar(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        let layout = self.s.toolbar.clone();
        let split = layout.iter().position(|t| *t == Tool::Search).unwrap_or(layout.len());
        let (left, right) = (&layout[..split], &layout[(split + 1).min(layout.len())..]);
        let bg = ui.interact(ui.max_rect(), egui::Id::unique("mail-toolbar-bg"), Sense::click()).role(egui::accesskit::Role::Toolbar, "Toolbar");
        bg.context_menu(|ui| {
            if ui.button("Customize Toolbar…").clicked() {
                self.customize = Some(customize_win());
                ui.close();
            }
            if ui.button("Reset Toolbar").clicked() {
                self.s.toolbar = Tool::default_layout();
                self.s.save();
                ui.close();
            }
        });
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let mut gap = false;
            for t in left {
                self.tool_item(ui, *t, &mut gap);
            }
            ui.add_space(8.0);
            self.search_field(ui);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let mut gap = false;
                // Right to left: drawn in reverse so the saved order reads left to right.
                for t in right.iter().rev() {
                    self.tool_item(ui, *t, &mut gap);
                }
                let status = self.note.clone().or_else(|| self.syncing.iter().any(|s| *s).then(|| "Checking for mail…".to_string()));
                if let Some(t) = status {
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.add_space(8.0);
                        let short: String = t.chars().take(90).collect();
                        if ui.add(egui::Label::new(egui::RichText::new(&short).size(12.5).color(v.weak_text_color())).sense(Sense::click()).truncate()).on_hover_text(t.as_str()).clicked() {
                            self.note = None;
                        }
                    });
                }
            });
        });
    }

    /// The search field, on the raised surface Rivet Files' location bar and search have.
    fn search_field(&mut self, ui: &mut egui::Ui) {
        let enabled = !self.accounts.is_empty();
        let tex = self.icon(ui.ctx(), "edit-find-symbolic");
        let v = ui.visuals().clone();
        rivet_look::toolbar::location_frame(&v, None).show(ui, |ui| {
            ui.set_width(250.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let (r, _) = ui.allocate_exact_size(Vec2::new(20.0, 24.0), Sense::hover());
                if let Some(t) = tex {
                    paint_tex(ui.painter(), &t, Rect::from_center_size(r.center(), Vec2::splat(15.0)), v.weak_text_color());
                }
                let clear = !self.query.is_empty();
                let w = ui.available_width() - if clear { 26.0 } else { 4.0 };
                let edit = egui::TextEdit::singleline(&mut self.query).frame(egui::Frame::NONE).hint_text("Search mail").align(Align2::LEFT_CENTER).min_size(Vec2::new(0.0, 24.0)).desired_width(w);
                ui.add_enabled(enabled, edit).accessible_name("Search mail");
                if clear && ui.add(egui::Button::new("✕").frame_when_inactive(false).min_size(Vec2::splat(22.0))).on_hover_text("Clear the search").clicked() {
                    self.query.clear();
                }
            });
        });
    }

    /// One toolbar item. Buttons for a conversation show only while one is open, and a gap
    /// only after a button, so hidden buttons leave no space behind.
    fn tool_item(&mut self, ui: &mut egui::Ui, t: Tool, gap: &mut bool) {
        let some = !self.accounts.is_empty();
        let reading = self.open.is_some() && self.composer.is_none();
        let here = if reading { self.here() } else { None };
        let icon = |t: Tool| t.icon().unwrap_or("");
        match t {
            Tool::Search => return,
            Tool::Gap => {
                if *gap {
                    ui.add_space(rivet_look::toolbar::GROUP_GAP + 4.0);
                    *gap = false;
                }
                return;
            }
            Tool::Menu => self.menu(ui),
            Tool::Write => {
                if self.tool(ui, icon(t), "✎", "Write a Message (Ctrl+N)", some) {
                    let d = Draft { from: self.me(self.acct), ..Default::default() };
                    self.compose(d);
                }
            }
            Tool::Refresh => {
                if self.tool(ui, icon(t), "⟳", "Check for New Mail", some) {
                    for i in 0..self.accounts.len() {
                        self.sync(i);
                    }
                }
            }
            _ if !reading => return,
            Tool::Delete => {
                if self.tool(ui, icon(t), "🗑", "Delete (Delete)", here.is_some()) {
                    self.delete();
                }
            }
            Tool::Archive => {
                let role = self.caches.get(self.acct).and_then(|c| c.find(&self.folder).map(|i| c.folders[i].folder.role));
                if matches!(role, Some(Role::Archive | Role::Trash | Role::Sent | Role::Drafts)) {
                    return;
                }
                if self.tool(ui, icon(t), "⬇", "Archive (A)", here.is_some()) {
                    self.archive();
                }
            }
            Tool::Star | Tool::Read => {
                let Some((conv, _)) = here else { return };
                if t == Tool::Star {
                    if self.tool(ui, icon(t), "⚑", if conv.flagged { "Unstar (S)" } else { "Star (S)" }, true) {
                        self.mark(&conv, "\\Flagged", !conv.flagged);
                    }
                } else if self.tool(ui, icon(t), "✉", if conv.unread > 0 { "Mark as Read" } else { "Mark as Unread" }, true) {
                    self.mark(&conv, "\\Seen", conv.unread > 0);
                }
            }
            Tool::Forward => {
                if self.tool(ui, icon(t), "→", "Forward (Ctrl+L)", true) {
                    self.forward();
                }
            }
            Tool::ReplyAll => {
                if self.tool(ui, icon(t), "«", "Reply to All (Ctrl+Shift+R)", true) {
                    self.reply(true);
                }
            }
            Tool::Reply => {
                if self.tool(ui, icon(t), "←", "Reply (Ctrl+R)", true) {
                    self.reply(false);
                }
            }
        }
        *gap = true;
    }

    fn menu(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        rivet_look::toolbar::menu_button(ui, "Menu", |ui| {
            if ui.button("Add Account…").clicked() {
                self.setup = Some(Setup::new());
                ui.close();
            }
            if ui.add_enabled(!self.accounts.is_empty(), egui::Button::new("Remove This Account…")).clicked() {
                self.remove_ask = Some(self.acct);
                ui.close();
            }
            ui.separator();
            if ui.checkbox(&mut self.s.notify, "Notify about new mail").changed() {
                self.s.save();
            }
            if ui.button("Customize Toolbar…").clicked() {
                self.customize = Some(customize_win());
                ui.close();
            }
            ui.label(egui::RichText::new("Style").color(v.weak_text_color()).size(12.0));
            if rivet_look::style::choice(ui, &mut self.s.style) {
                self.look.set_style(self.s.style);
                self.s.save();
            }
        });
    }

    /// The Customize Toolbar window: Rivet Files' toolbar editor, saved on every change.
    fn customize_window(&mut self, ctx: &egui::Context) {
        let Some(mut win) = self.customize.take() else { return };
        let chrome = windows::Chrome { title: "Customize Toolbar".into(), icon: None, close: None, flush: false };
        let mut changed = false;
        let icons = &mut self.icons;
        let toolbar = &mut self.s.toolbar;
        let shown = windows::show(ctx, &mut win, &chrome, ctx.content_rect().shrink(16.0), Vec2::new(360.0, 300.0), |ui| {
            // The list scrolls when the window is short; the buttons under it stay in view.
            let list_h = (ui.available_height() - 40.0).max(60.0);
            egui::ScrollArea::vertical().max_height(list_h).auto_shrink([false, true]).show(ui, |ui| {
                changed = rivet_look::toolbar::editor_rows(ui, toolbar, |ui, r, t| {
                    let fg = ui.visuals().text_color();
                    let p = ui.painter();
                    match t.icon().and_then(|name| icons.symbolic(ui.ctx(), name, 32)) {
                        Some(tex) => paint_tex(p, &tex, r.shrink(1.0), fg),
                        None if t == Tool::Menu => {
                            let c = r.center();
                            for dy in [-4.0f32, 0.0, 4.0] {
                                p.line_segment([c + Vec2::new(-6.0, dy), c + Vec2::new(6.0, dy)], egui::Stroke::new(1.6, fg));
                            }
                        }
                        None => {
                            let c = r.center();
                            p.line_segment([c - Vec2::new(0.0, 7.0), c + Vec2::new(0.0, 7.0)], egui::Stroke::new(1.5, ui.visuals().weak_text_color()));
                        }
                    }
                });
            });
            ui.add_space(6.0);
            changed |= rivet_look::toolbar::editor_buttons(ui, toolbar, &Tool::ALL, &Tool::default_layout());
        });
        if changed {
            self.s.save();
        }
        if shown.open {
            self.customize = Some(win);
        }
    }

    fn sidebar(&mut self, ui: &mut egui::Ui, accent: Color32) {
        let v = ui.visuals().clone();
        let retro = rivet_look::style::retro(ui.ctx());
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            for ai in 0..self.accounts.len() {
                let a = self.accounts[ai].clone();
                let head = ui.add(egui::Label::new(egui::RichText::new(a.email.clone()).size(12.0).color(v.weak_text_color()).strong()).truncate().sense(Sense::click()));
                head.context_menu(|ui| {
                    if ui.button("Check for New Mail").clicked() {
                        self.sync(ai);
                        ui.close();
                    }
                    if ui.button("Remove Account…").clicked() {
                        self.remove_ask = Some(ai);
                        ui.close();
                    }
                });
                ui.add_space(2.0);
                let folders: Vec<(String, String, Role, usize)> = self.caches[ai]
                    .folders
                    .iter()
                    .filter(|k| k.folder.selectable() && !matches!(k.folder.role, Role::All | Role::Flagged))
                    .map(|k| (k.folder.name.clone(), k.folder.shown(), k.folder.role, if matches!(k.folder.role, Role::Sent | Role::Trash | Role::Drafts) { 0 } else { k.unread() }))
                    .collect();
                if folders.is_empty() {
                    let word = if self.syncing.get(ai).copied().unwrap_or(false) { "Bringing your folders down…" } else { "No folders yet." };
                    ui.label(egui::RichText::new(word).size(12.5).color(v.weak_text_color()));
                }
                for (name, shown, role, unread) in folders {
                    let selected = ai == self.acct && name == self.folder;
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::click());
                    let p = ui.painter_at(r.expand(4.0));
                    let ink = if selected {
                        rivet_look::theme::paint_selected(&p, r, corner(retro, r_md()), &v, v.panel_fill, false)
                    } else {
                        if resp.hovered() {
                            p.rect_filled(r, corner(retro, r_md()), v.widgets.hovered.weak_bg_fill);
                        }
                        v.text_color()
                    };
                    if let Some(tex) = self.icon(ui.ctx(), role_icon(role)) {
                        paint_tex(&p, &tex, Rect::from_center_size(egui::pos2(r.left() + 16.0, r.center().y), Vec2::splat(16.0)), if selected { ink } else { v.text_color().gamma_multiply(0.8) });
                    }
                    let font = ui_font(14.0);
                    p.text(egui::pos2(r.left() + 34.0, r.center().y), Align2::LEFT_CENTER, &shown, font.clone(), ink);
                    if unread > 0 {
                        let t = unread.to_string();
                        let g = p.layout_no_wrap(t.clone(), ui_font(11.5), rivet_look::theme::StatusColors::on(accent));
                        let pill = Rect::from_center_size(egui::pos2(r.right() - 8.0 - (g.size().x + 10.0) / 2.0, r.center().y), Vec2::new(g.size().x + 10.0, 17.0));
                        if retro {
                            p.rect(pill, r_button(), accent, egui::Stroke::new(1.5, retro_line(&v)), egui::StrokeKind::Inside);
                        } else {
                            p.rect_filled(pill, 9.0, accent);
                        }
                        p.galley(pill.center() - g.size() / 2.0, g, Color32::WHITE);
                    }
                    let resp = resp.role(egui::accesskit::Role::TreeItem, if unread > 0 { format!("{shown}, {unread} unread") } else { shown.clone() }).selected(selected);
                    if resp.clicked() {
                        self.acct = ai;
                        self.folder = name.clone();
                        self.query.clear();
                        self.searched = None;
                        self.select(None);
                    }
                }
                ui.add_space(12.0);
            }
        });
    }

    fn list(&mut self, ui: &mut egui::Ui, accent: Color32) {
        let v = ui.visuals().clone();
        let fname = self.caches.get(self.acct).and_then(|c| c.find(&self.folder).map(|i| c.folders[i].folder.shown())).unwrap_or_else(|| "Inbox".into());
        let title = match &self.searched {
            Some((q, _)) => format!("Search: {q}"),
            None => fname.clone(),
        };
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            if rivet_look::style::retro(ui.ctx()) {
                rivet_look::ink::tag_heading(ui, &title, 15.0, rivet_look::style::drawn(ui.ctx()).bold(0), 0);
            } else {
                ui.label(egui::RichText::new(&title).font(ui_font(17.0)).color(v.strong_text_color()));
            }
            let unread: usize = self.convs.iter().filter(|c| c.unread > 0).count();
            if unread > 0 && self.searched.is_none() {
                ui.label(egui::RichText::new(format!("{unread} unread")).size(12.5).color(v.weak_text_color()));
            }
        });
        ui.add_space(6.0);
        if self.convs.is_empty() {
            ui.add_space(30.0);
            ui.vertical_centered(|ui| {
                let text = match &self.searched {
                    Some((q, _)) => format!("Nothing in your mail matches “{q}”."),
                    None if self.caches.get(self.acct).is_some_and(|c| c.folders.is_empty()) => "Your mail shows here once it's brought down.".into(),
                    None => format!("No conversations in {fname}."),
                };
                ui.label(egui::RichText::new(text).color(v.weak_text_color()));
            });
            return;
        }
        let retro = rivet_look::style::retro(ui.ctx());
        let selected = self.selected;
        let mut clicked = None;
        let row_h = 74.0;
        let n = self.convs.len();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show_rows(ui, row_h, n, |ui, range| {
            for k in range {
                let c = &self.convs[k];
                let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), row_h - 2.0), Sense::click());
                let p = ui.painter_at(r.expand(4.0));
                let sel = selected == Some(c.key);
                let ink = if sel {
                    rivet_look::theme::paint_selected(&p, r, corner(retro, r_md()), &v, v.panel_fill, false)
                } else {
                    if resp.hovered() {
                        p.rect_filled(r, corner(retro, r_md()), v.widgets.hovered.weak_bg_fill);
                    }
                    v.text_color()
                };
                // Unread: a thin accent border, a little heavier on the selected row so it shows over the selection's own edge.
                if c.unread > 0 {
                    p.rect_stroke(r, corner(retro, r_md()), egui::Stroke::new(if sel { 2.0 } else { 1.5 }, accent), egui::StrokeKind::Inside);
                }
                let weak = if sel { ink.gamma_multiply(0.75) } else { v.weak_text_color() };
                let left = r.left() + 12.0;
                let date = when(c.latest);
                let dg = p.layout_no_wrap(date.clone(), ui_font(12.0), weak);
                p.galley(egui::pos2(r.right() - 8.0 - dg.size().x, r.top() + 9.0), dg.clone(), weak);
                let mut people = c.people.clone();
                if c.items.len() > 1 {
                    people = format!("{people}  {}", c.items.len());
                }
                let width = r.right() - left - dg.size().x - 16.0;
                let strong = if c.unread > 0 { ink } else { ink.gamma_multiply(0.92) };
                let g = one_line(&p, &people, ui_font(14.0), strong, width);
                p.galley(egui::pos2(left, r.top() + 8.0), g, strong);
                let mut badges = 0.0;
                for (on, icon) in [(c.flagged, "mail-mark-important-symbolic"), (c.attachments, "mail-attachment-symbolic")] {
                    if on && let Some(tex) = self.icons.symbolic(ui.ctx(), icon, 32) {
                        badges += 18.0;
                        paint_tex(&p, &tex, Rect::from_center_size(egui::pos2(r.right() - badges, r.top() + 37.0), Vec2::splat(14.0)), if icon.contains("important") { rivet_look::theme::status(ui.ctx()).warning } else { weak });
                    }
                }
                let g = one_line(&p, if c.subject.is_empty() { "(No subject)" } else { &c.subject }, ui_font(13.5), ink, r.right() - left - 12.0 - badges);
                p.galley(egui::pos2(left, r.top() + 29.0), g, ink);
                let g = one_line(&p, &c.preview, ui_font(12.5), weak, r.right() - left - 10.0);
                p.galley(egui::pos2(left, r.top() + 50.0), g, weak);
                let label = format!("{}{}, {}, {}", if c.unread > 0 { "Unread, " } else { "" }, c.people, c.subject, date);
                let resp = resp.role(egui::accesskit::Role::ListItem, label).selected(sel);
                if resp.clicked() {
                    clicked = Some(c.key);
                }
            }
        });
        if let Some(k) = clicked {
            self.select(Some(k));
        }
    }

    fn no_accounts(&mut self, ui: &mut egui::Ui, accent: Color32) {
        let v = ui.visuals().clone();
        ui.add_space(ui.available_height() * 0.3);
        ui.vertical_centered(|ui| {
            ui.label(egui::RichText::new("No accounts yet").font(ui_font(20.0)).color(v.strong_text_color()));
            ui.add_space(6.0);
            ui.label(egui::RichText::new("Add an account to read and send your mail here.").color(v.weak_text_color()));
            ui.add_space(12.0);
            let b = egui::Button::new(egui::RichText::new("Add Account").color(rivet_look::theme::StatusColors::on(accent))).fill(accent);
            if ui.add(b).clicked() {
                self.setup = Some(Setup::new());
            }
        });
    }

    fn conversation(&mut self, ui: &mut egui::Ui, accent: Color32) {
        let v = ui.visuals().clone();
        let Some(key) = self.selected else {
            ui.add_space(ui.available_height() * 0.4);
            ui.vertical_centered(|ui| ui.label(egui::RichText::new("Choose a conversation to read it.").color(v.weak_text_color())));
            return;
        };
        let subject = self.conv(key).map(|c| c.subject.clone()).unwrap_or_default();
        let Some(open) = self.open.as_mut().filter(|o| o.key == key) else { return };
        if open.loading {
            ui.label(egui::RichText::new("Opening…").color(v.weak_text_color()));
            return;
        }
        let mut want_pictures: Vec<String> = Vec::new();
        let mut save: Option<(usize, usize)> = None;
        let mut open_file: Option<(usize, usize)> = None;
        let retro = rivet_look::style::retro(ui.ctx());
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            // Retro's hard shadows fall right and down, so the cards leave room for them.
            ui.set_max_width(ui.available_width().min(860.0) - if retro { 5.0 } else { 0.0 });
            ui.label(egui::RichText::new(if subject.is_empty() { "(No subject)" } else { &subject }).font(ui_font(21.0)).color(v.strong_text_color()));
            ui.add_space(10.0);
            for (mi, m) in open.messages.iter().enumerate() {
                let expanded = open.expanded.get(mi).copied().unwrap_or(true);
                let frame = egui::Frame::NONE.fill(v.panel_fill).corner_radius(r_md()).stroke(v.widgets.noninteractive.bg_stroke);
                // Retro: a sticker, outlined in ink with a hard shadow.
                let frame = if retro { frame.corner_radius(r_button()).stroke(egui::Stroke::new(1.5, retro_line(&v))).shadow(egui::Shadow { offset: [4, 4], blur: 0, spread: 0, color: retro_ink(&v) }) } else { frame };
                let card = frame.inner_margin(egui::Margin::symmetric(16, 12)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let from = m.msg.from.first().cloned().unwrap_or_default();
                    let head = ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
                        let col = person_color(&from.email);
                        ui.painter().circle_filled(r.center(), 17.0, col);
                        if retro {
                            ui.painter().circle_stroke(r.center(), 16.25, egui::Stroke::new(1.5, retro_line(&v)));
                        }
                        let initial = from.shown().chars().find(|c| c.is_alphanumeric()).map(|c| c.to_uppercase().to_string()).unwrap_or_default();
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, initial, ui_font(15.0), rivet_look::theme::StatusColors::on(col));
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(from.shown()).strong().color(v.strong_text_color()));
                                if !from.name.is_empty() {
                                    ui.label(egui::RichText::new(&from.email).size(12.5).color(v.weak_text_color()));
                                }
                            });
                            if expanded {
                                let mut to: Vec<String> = m.msg.to.iter().map(|a| a.shown().to_string()).collect();
                                to.extend(m.msg.cc.iter().map(|a| a.shown().to_string()));
                                ui.label(egui::RichText::new(format!("To {}", to.join(", "))).size(12.5).color(v.weak_text_color()));
                            } else {
                                ui.add(egui::Label::new(egui::RichText::new(m.msg.preview(140)).size(12.5).color(v.weak_text_color())).truncate());
                            }
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                            let d = m.msg.date.map(|d| d.with_timezone(&Local).format("%a %b %-d, %H:%M").to_string()).unwrap_or_default();
                            ui.label(egui::RichText::new(d).size(12.5).color(v.weak_text_color()));
                        });
                    });
                    let toggled = ui.interact(head.response.rect, ui.scope_id().with(("head", mi)), Sense::click()).clicked();
                    if !expanded {
                        return toggled;
                    }
                    ui.add_space(8.0);
                    let show = open.show_images.get(mi).copied().unwrap_or(false);
                    if m.doc.has_remote_images() && !show {
                        let banner = egui::Frame::NONE.fill(mix(v.panel_fill, accent, 0.10)).corner_radius(corner(retro, r_sm())).stroke(if retro { egui::Stroke::new(1.5, retro_line(&v)) } else { egui::Stroke::NONE }).inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            let mut text = "Pictures from the internet are hidden, so the sender can't tell you opened this.".to_string();
                            if m.doc.trackers > 0 {
                                text.push_str(&format!(" {} tracker{} removed.", m.doc.trackers, if m.doc.trackers == 1 { "" } else { "s" }));
                            }
                            ui.add(egui::Label::new(egui::RichText::new(text).size(12.5)).wrap());
                            ui.button("Show Images").clicked()
                        });
                        if banner.inner {
                            want_pictures.push(mi.to_string());
                        }
                        ui.add_space(8.0);
                    } else if m.doc.trackers > 0 {
                        ui.label(egui::RichText::new(format!("{} tracker{} removed.", m.doc.trackers, if m.doc.trackers == 1 { "" } else { "s" })).size(12.0).color(v.weak_text_color()));
                    }
                    draw_doc(ui, &m.doc, &self.pictures, show, accent);
                    let files: Vec<(usize, &Attachment)> = m.msg.attachments.iter().enumerate().filter(|(_, a)| !(a.inline && !a.cid.is_empty() && a.mime.starts_with("image/"))).collect();
                    if !files.is_empty() {
                        ui.add_space(10.0);
                        ui.horizontal_wrapped(|ui| {
                            for (ai, a) in files {
                                let b = symbol_button(ui, &mut self.icons, retro, "mail-attachment-symbolic", &format!("📎 {}  {}", a.name, size_text(a.data.len())), &format!("{}  {}", a.name, size_text(a.data.len()))).on_hover_text("Open it, or right-click to save it");
                                if b.clicked() {
                                    open_file = Some((mi, ai));
                                }
                                b.context_menu(|ui| {
                                    if ui.button("Open").clicked() {
                                        open_file = Some((mi, ai));
                                        ui.close();
                                    }
                                    if ui.button("Save As…").clicked() {
                                        save = Some((mi, ai));
                                        ui.close();
                                    }
                                });
                            }
                        });
                    }
                    toggled
                });
                if card.inner
                    && let Some(e) = open.expanded.get_mut(mi)
                {
                    *e = !*e;
                }
                ui.add_space(10.0);
            }
        });
        for w in want_pictures {
            let Ok(mi) = w.parse::<usize>() else { continue };
            if let Some(s) = open.show_images.get_mut(mi) {
                *s = true;
            }
            let urls: Vec<String> = open.messages[mi].doc.images.iter().filter(|i| i.remote && !self.pictures.contains_key(&i.src)).map(|i| i.src.clone()).collect();
            for u in &urls {
                self.pictures.insert(u.clone(), None);
            }
            self.worker.pictures(urls);
        }
        if let Some((mi, ai)) = save
            && let Some(a) = self.open.as_ref().and_then(|o| o.messages.get(mi)).and_then(|m| m.msg.attachments.get(ai))
        {
            self.chooser.ask(Want::Save(mi, ai), Ask::save("Save Attachment", &a.name));
        }
        if let Some((mi, ai)) = open_file
            && let Some(a) = self.open.as_ref().and_then(|o| o.messages.get(mi)).and_then(|m| m.msg.attachments.get(ai))
        {
            // Opened from a folder of its own in the cache, by the app the desktop picks.
            let dir = rivet_xdg::places::cache_home().join("rivet-mail/open").join(format!("{}-{mi}-{ai}", self.selected.unwrap_or(0)));
            let path = dir.join(a.name.replace('/', "-"));
            let done = std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&path, &a.data)).map_err(|e| e.to_string()).and_then(|()| rivet_xdg::launch::open_url(&format!("file://{}", path.display())));
            if let Err(e) = done {
                self.note = Some(format!("Couldn't open {}: {e}", a.name));
            }
        }
    }

    fn composer_ui(&mut self, ui: &mut egui::Ui, accent: Color32) {
        let v = ui.visuals().clone();
        let accounts: Vec<(String, Addr)> = self.accounts.iter().map(|a| (a.email.clone(), Addr::new(&a.name, &a.email))).collect();
        let Some(c) = self.composer.as_mut() else { return };
        let mut send = false;
        let mut close = false;
        let mut attach = false;
        ui.set_max_width(ui.available_width().min(860.0));
        let title = if c.draft.in_reply_to.is_empty() { if c.draft.subject.starts_with("Fwd:") { "Forward" } else { "New Message" } } else { "Reply" };
        let retro = rivet_look::style::retro(ui.ctx());
        if retro {
            rivet_look::ink::tag_heading(ui, title, 17.0, rivet_look::style::drawn(ui.ctx()).bold(1), 1);
        } else {
            ui.label(egui::RichText::new(title).font(ui_font(21.0)).color(v.strong_text_color()));
        }
        ui.add_space(8.0);
        let w = (ui.available_width() - 80.0).max(200.0);
        ui.add_enabled_ui(!c.sending, |ui| {
            egui::Grid::new("compose-fields").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
                if accounts.len() > 1 {
                    ui.label("From");
                    egui::ComboBox::from_id_salt("compose-from").selected_text(c.draft.from.display()).width(w).show_ui(ui, |ui| {
                        for (i, (_, a)) in accounts.iter().enumerate() {
                            if ui.selectable_label(c.acct == i, a.display()).clicked() {
                                c.acct = i;
                                c.draft.from = a.clone();
                            }
                        }
                    });
                    ui.end_row();
                }
                ui.label("To");
                ui.horizontal(|ui| {
                    ui.add_sized([w - 76.0, 24.0], egui::TextEdit::singleline(&mut c.draft.to).hint_text("name@example.com")).accessible_name("To");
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
            ui.add_space(8.0);
            let rows = ((ui.available_height() - 110.0) / 19.0).max(6.0) as usize;
            // Retro: the message is a box, so it gets a hard shadow, with room left for it.
            let behind = ui.painter().add(egui::Shape::Noop);
            let body = ui.add(egui::TextEdit::multiline(&mut c.draft.body).desired_rows(rows).desired_width(if retro { ui.available_width() - 5.0 } else { f32::INFINITY }).font(egui::TextStyle::Body)).accessible_name("Message");
            if retro {
                ui.painter().set(behind, egui::Shape::rect_filled(body.rect.translate(Vec2::splat(4.0)), r_button(), retro_ink(&v)));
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
        });
        if let Some(p) = &c.problem {
            ui.add_space(4.0);
            ui.label(egui::RichText::new(p).color(rivet_look::theme::status(ui.ctx()).danger).size(12.5));
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let label = if c.sending { "Sending…" } else { "Send" };
            let b = egui::Button::new(egui::RichText::new(label).color(rivet_look::theme::StatusColors::on(accent))).fill(accent);
            if ui.add_enabled(!c.sending, b).on_hover_text("Ctrl+Enter").clicked() || (ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Enter)) && !c.sending) {
                send = true;
            }
            if ui.add_enabled(!c.sending, egui::Button::new("Attach Files…")).clicked() {
                attach = true;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if c.discard_ask {
                    if ui.button("Keep Writing").clicked() {
                        c.discard_ask = false;
                    }
                    if rivet_look::widgets::danger_button(ui, "Discard Message").clicked() {
                        close = true;
                    }
                } else if ui.add_enabled(!c.sending, egui::Button::new("Discard")).clicked() {
                    if c.draft.body.trim().is_empty() || c.draft.is_empty() { close = true } else { c.discard_ask = true }
                }
            });
        });
        if attach {
            self.chooser.ask(Want::Attach, Ask::open_many("Attach Files"));
        }
        if close {
            self.composer = None;
            return;
        }
        if send {
            let Some(c) = self.composer.as_mut() else { return };
            let to = c.draft.recipients();
            if to.is_empty() {
                c.problem = Some("Add someone to send it to.".into());
                return;
            }
            if c.draft.subject.trim().is_empty() && c.draft.body.trim().is_empty() && c.draft.attachments.is_empty() {
                c.problem = Some("Write something to send.".into());
                return;
            }
            let (bytes, _) = compose::build(&c.draft, Local::now().fixed_offset());
            c.sending = true;
            c.problem = None;
            let i = c.acct;
            if self.checking {
                return;
            }
            self.worker.send(self.accounts[i].clone(), self.caches[i].clone(), to, bytes);
        }
    }

    fn setup_window(&mut self, ctx: &egui::Context, accent: Color32) {
        let Some(st) = self.setup.as_mut() else { return };
        let title = match st.step {
            Step::Address => "Add an Account".to_string(),
            Step::SignIn(p) => format!("Sign In to {}", p.name()),
            Step::Password => "Add an Account".to_string(),
        };
        let chrome = windows::Chrome { title, icon: None, close: None, flush: false };
        let tall = match st.step {
            Step::Address => 300.0,
            Step::SignIn(_) => {
                if st.own {
                    300.0
                } else {
                    230.0
                }
            }
            Step::Password => {
                if st.servers {
                    325.0
                } else {
                    270.0
                }
            }
        };
        let mut win = WinState::new(71, Vec2::new(500.0, tall));
        let mut act: Option<&'static str> = None;
        let shown = windows::show(ctx, &mut win, &chrome, ctx.content_rect().shrink(16.0), Vec2::new(440.0, tall), |ui| {
            let v = ui.visuals().clone();
            let weak = |ui: &mut egui::Ui, text: &str| {
                ui.add(egui::Label::new(egui::RichText::new(text).color(v.weak_text_color()).size(12.5)).wrap());
            };
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 10.0);
            ui.add_enabled_ui(!st.busy, |ui| match st.step {
                Step::Address => {
                    ui.horizontal(|ui| {
                        for p in [Provider::Google, Provider::Microsoft] {
                            if ui.button(format!("Sign In with {}", p.name())).clicked() {
                                st.step = Step::SignIn(p);
                            }
                        }
                    });
                    weak(ui, "Or add any account by its address:");
                    egui::Grid::new("setup-address").num_columns(2).spacing([12.0, 10.0]).show(ui, |ui| {
                        ui.label("Your name");
                        ui.add(egui::TextEdit::singleline(&mut st.name).hint_text("As people see it").desired_width(300.0)).accessible_name("Your name");
                        ui.end_row();
                        ui.label("Address");
                        let r = ui.add(egui::TextEdit::singleline(&mut st.email).hint_text("name@example.com").desired_width(300.0)).accessible_name("Address");
                        if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            act = Some("continue");
                        }
                        ui.end_row();
                    });
                }
                Step::SignIn(p) => {
                    let builtin = p.builtin().is_some();
                    egui::Grid::new("setup-signin").num_columns(2).spacing([12.0, 10.0]).show(ui, |ui| {
                        ui.label("Your name");
                        ui.add(egui::TextEdit::singleline(&mut st.name).hint_text("As people see it").desired_width(290.0)).accessible_name("Your name");
                        ui.end_row();
                        if builtin {
                            ui.label("");
                            ui.checkbox(&mut st.own, "Sign in with my own client ID");
                            ui.end_row();
                        } else {
                            st.own = true;
                        }
                        if st.own {
                            ui.label("Client ID");
                            ui.add(egui::TextEdit::singleline(&mut st.client_id).desired_width(290.0)).accessible_name("Client ID");
                            ui.end_row();
                            if p.wants_secret() {
                                ui.label("Client secret");
                                ui.add(egui::TextEdit::singleline(&mut st.client_secret).password(true).desired_width(290.0)).accessible_name("Client secret");
                                ui.end_row();
                            }
                        }
                    });
                    if st.cancel.is_some() {
                        weak(ui, "Finish signing in in your browser. Rivet Mail is waiting for it.");
                    } else if !builtin {
                        weak(ui, &format!("This copy of Rivet Mail has no {} client ID of its own, so it signs in with one you registered.", p.name()));
                    } else {
                        weak(ui, &format!("Your browser opens to sign in to {}. Rivet Calendar can use the same sign-in.", p.name()));
                    }
                }
                Step::Password => {
                    egui::Grid::new("setup-password").num_columns(2).spacing([12.0, 10.0]).show(ui, |ui| {
                        ui.label("Address");
                        ui.label(st.email.trim());
                        ui.end_row();
                        ui.label("Password");
                        ui.add(egui::TextEdit::singleline(&mut st.password).password(true).desired_width(300.0)).accessible_name("Password");
                        ui.end_row();
                    });
                    let host = st.imap.host.to_ascii_lowercase();
                    if ["gmail", "icloud", "me.com", "yahoo", "fastmail", "aol"].iter().any(|h| host.contains(h)) {
                        weak(ui, "This provider wants an app password, made in your account's security settings on its website.");
                    }
                    if st.guessed {
                        weak(ui, "These servers are a guess from your address: check them with your provider.");
                    }
                    ui.checkbox(&mut st.servers, "Server settings");
                    if st.servers {
                        egui::Grid::new("setup-servers").num_columns(4).spacing([8.0, 8.0]).show(ui, |ui| {
                            for (label, srv, port) in [("Incoming (IMAP)", &mut st.imap, &mut st.imap_port), ("Outgoing (SMTP)", &mut st.smtp, &mut st.smtp_port)] {
                                ui.label(label);
                                ui.add_sized([180.0, 24.0], egui::TextEdit::singleline(&mut srv.host)).accessible_name(label);
                                ui.add_sized([52.0, 24.0], egui::TextEdit::singleline(port)).accessible_name("Port");
                                egui::ComboBox::from_id_salt(label).selected_text(srv.security.label()).width(96.0).show_ui(ui, |ui| {
                                    for s in [Security::Tls, Security::StartTls, Security::Plain] {
                                        ui.selectable_value(&mut srv.security, s, s.label());
                                    }
                                });
                                ui.end_row();
                            }
                            ui.label("User name");
                            ui.add_sized([180.0, 24.0], egui::TextEdit::singleline(&mut st.user)).accessible_name("User name");
                            ui.end_row();
                        });
                        weak(ui, "The password is kept in your keyring.");
                    }
                }
            });
            if let Some(p) = &st.problem {
                ui.label(egui::RichText::new(p).color(rivet_look::theme::status(ui.ctx()).danger).size(12.5));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let (label, what, ready) = match st.step {
                    Step::Address => ("Continue", "continue", st.email.contains('@') && st.email.trim().len() > 3),
                    Step::SignIn(p) => (if st.cancel.is_some() { "Signing In…" } else { "Sign In" }, "sign-in", !st.own || (!st.client_id.trim().is_empty() && (!p.wants_secret() || !st.client_secret.trim().is_empty()))),
                    Step::Password => (if st.busy { "Adding…" } else { "Add Account" }, "add", !st.password.is_empty() && !st.imap.host.trim().is_empty() && !st.smtp.host.trim().is_empty()),
                };
                let ok = egui::Button::new(egui::RichText::new(label).color(rivet_look::theme::StatusColors::on(accent))).fill(accent);
                if ui.add_enabled(!st.busy && ready, ok).clicked() {
                    act = Some(what);
                }
                if ui.button(if st.cancel.is_some() { "Stop" } else { "Cancel" }).clicked() {
                    act = Some("cancel");
                }
                if st.step != Step::Address && st.cancel.is_none() && ui.button("Back").clicked() {
                    act = Some("back");
                }
            });
        });
        let Some(st) = self.setup.as_mut() else { return };
        if !shown.open || act == Some("cancel") {
            if let Some(c) = st.cancel.take() {
                c.store(true, Ordering::Relaxed);
                st.busy = false;
                return;
            }
            self.setup = None;
            return;
        }
        match act {
            Some("back") => {
                st.step = Step::Address;
                st.problem = None;
            }
            Some("continue") => {
                st.problem = None;
                let email = st.email.trim().to_string();
                if let Some(f) = rivet_mailbox::autoconfig::known(&email) {
                    st.found(&f);
                    st.step = match f.provider {
                        Some(p) => Step::SignIn(p),
                        None => Step::Password,
                    };
                } else if !self.checking {
                    st.busy = true;
                    self.worker.detect(email);
                }
            }
            Some("sign-in") if !self.checking => {
                let Step::SignIn(p) = st.step else { return };
                let own = st.own.then(|| Client { id: st.client_id.trim().to_string(), secret: st.client_secret.trim().to_string() });
                let cancel = Arc::new(AtomicBool::new(false));
                st.cancel = Some(cancel.clone());
                st.busy = true;
                st.problem = None;
                self.worker.add_with_sign_in(st.name.trim().to_string(), p, own, cancel);
            }
            Some("add") if !self.checking => {
                st.imap.port = st.imap_port.trim().parse().unwrap_or(st.imap.port);
                st.smtp.port = st.smtp_port.trim().parse().unwrap_or(st.smtp.port);
                let user = if st.user.trim().is_empty() { st.email.trim().to_string() } else { st.user.trim().to_string() };
                let acct = Account { email: st.email.trim().to_string(), name: st.name.trim().to_string(), auth: Auth::Password(user), imap: st.imap.clone(), smtp: st.smtp.clone(), ..Default::default() };
                st.busy = true;
                st.problem = None;
                self.worker.add_with_password(acct, st.password.clone());
            }
            _ => {}
        }
    }

    fn remove_window(&mut self, ctx: &egui::Context) {
        let Some(i) = self.remove_ask else { return };
        let Some(a) = self.accounts.get(i).cloned() else {
            self.remove_ask = None;
            return;
        };
        let chrome = windows::Chrome { title: format!("Remove {}?", a.email), icon: None, close: None, flush: false };
        let mut win = WinState::new(72, Vec2::new(420.0, 160.0));
        let mut act = None;
        let shown = windows::show(ctx, &mut win, &chrome, ctx.content_rect().shrink(16.0), Vec2::new(380.0, 150.0), |ui| {
            ui.add(egui::Label::new("Its mail on this computer is deleted. The mail on the server stays as it is.").wrap());
            ui.add_space(8.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if rivet_look::widgets::danger_button(ui, "Remove Account").clicked() {
                    act = Some(true);
                }
                if ui.button("Keep It").clicked() {
                    act = Some(false);
                }
            });
        });
        if !shown.open || act == Some(false) {
            self.remove_ask = None;
        }
        if act == Some(true) {
            self.remove_ask = None;
            if !self.checking {
                if let Err(e) = account::remove(&a.id) {
                    self.problem = Some(e);
                }
                self.select(None);
                self.reload_accounts();
            }
        }
    }
}

/// Text on one line, cut with an ellipsis to fit `max`.
fn one_line(p: &egui::Painter, text: &str, font: egui::FontId, color: Color32, max: f32) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.replace('\n', " "), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(max.max(10.0));
    p.layout_job(job)
}

/// A message's text, formatted.
fn draw_doc(ui: &mut egui::Ui, doc: &Doc, pictures: &HashMap<String, Option<egui::TextureHandle>>, show: bool, accent: Color32) {
    let v = ui.visuals().clone();
    let mut gap = false;
    for b in &doc.blocks {
        if b.spans.is_empty() {
            gap = true;
            continue;
        }
        if gap {
            ui.add_space(6.0);
            gap = false;
        }
        let indent = b.quote as f32 * 14.0;
        let r = ui.horizontal(|ui| {
            ui.add_space(indent);
            ui.vertical(|ui| match &b.kind {
                Kind::Rule => {
                    ui.separator();
                }
                Kind::Image(i) => {
                    let img = &doc.images[*i];
                    let tex = (show || !img.remote).then(|| pictures.get(&img.src).cloned().flatten()).flatten();
                    match tex {
                        Some(t) => {
                            let w = (t.size()[0] as f32).min(ui.available_width());
                            let resp = ui.add(egui::Image::new(&t).max_width(w).sense(Sense::click()));
                            if let Some(link) = &img.link
                                && resp.on_hover_text(link.as_str()).clicked()
                            {
                                let _ = rivet_xdg::launch::open_url(link);
                            }
                        }
                        None if img.remote && !show => {}
                        None => {
                            ui.label(egui::RichText::new(format!("[{}]", b.text())).size(12.5).color(v.weak_text_color()));
                        }
                    }
                }
                kind => {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        let size = match kind {
                            Kind::Heading(1) => Some(20.0),
                            Kind::Heading(2) => Some(17.5),
                            Kind::Heading(_) => Some(15.5),
                            _ => None,
                        };
                        if let Kind::Item(d, m) = kind {
                            ui.add_space((*d as f32 - 1.0) * 16.0);
                            ui.label(format!("{m}  "));
                        }
                        for s in &b.spans {
                            let mut rt = egui::RichText::new(&s.text);
                            if let Some(px) = size {
                                rt = rt.size(px).strong();
                            }
                            if s.bold {
                                rt = rt.strong();
                            }
                            if s.italic {
                                rt = rt.italics();
                            }
                            if s.mono || matches!(kind, Kind::Pre) {
                                rt = rt.monospace();
                            }
                            if b.quote > 0 {
                                rt = rt.color(v.text_color().gamma_multiply(0.8));
                            }
                            match &s.link {
                                Some(url) => {
                                    if ui.add(egui::Link::new(rt.color(accent))).on_hover_text(url.as_str()).clicked() {
                                        let _ = rivet_xdg::launch::open_url(url);
                                    }
                                }
                                None => {
                                    ui.label(rt);
                                }
                            }
                        }
                    });
                }
            });
        });
        if b.quote > 0 {
            for q in 0..b.quote {
                let x = r.response.rect.left() + q as f32 * 14.0 + 3.0;
                ui.painter().vline(x, r.response.rect.y_range(), egui::Stroke::new(2.0, mix(v.panel_fill, accent, 0.45)));
            }
        }
    }
}

/// A new Customize Toolbar window.
fn customize_win() -> WinState {
    WinState::new(72, Vec2::new(440.0, 560.0))
}

/// The corners of rows, cards and banners: Retro's, or `modern` in the Modern style.
fn corner(retro: bool, modern: u8) -> u8 {
    if retro { r_button() } else { modern }
}

/// A button with a symbol: in Retro, Rivet's own icon beside `label`, as Settings draws its
/// symbols; otherwise `plain`, with the symbol written in the text.
fn symbol_button(ui: &mut egui::Ui, icons: &mut IconTheme, retro: bool, icon: &str, plain: &str, label: &str) -> egui::Response {
    let tex = if retro { icons.symbolic(ui.ctx(), icon, 32) } else { None };
    match tex {
        Some(t) => {
            let img = egui::Image::new(egui::load::SizedTexture::from_handle(&t)).fit_to_exact_size(Vec2::splat(14.0)).tint(ui.visuals().text_color());
            ui.add(egui::Button::image_and_text(img, label))
        }
        None => ui.button(plain),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mailto_links_become_drafts() {
        let d = mailto_draft("mailto:sam@example.org,kim@example.org?subject=Lunch%20plans&body=Noon%3F&cc=lee@example.org", Addr::new("Rivet", "rivet@example.com"));
        assert_eq!(d.to, "sam@example.org,kim@example.org");
        assert_eq!((d.subject.as_str(), d.body.as_str(), d.cc.as_str()), ("Lunch plans", "Noon?", "lee@example.org"));
        assert_eq!(d.recipients().len(), 3);
    }

    #[test]
    fn dates_in_the_list() {
        let now = Local::now();
        assert_eq!(when(now.timestamp()), now.format("%H:%M").to_string());
        assert!(when(now.timestamp() - 400 * 86400).contains(','));
    }

    #[test]
    fn conversations_join_across_folders_and_keep_trash_apart() {
        let _one = crate::sample::ONE_AT_A_TIME.lock();
        let caches = crate::sample::caches();
        let (tx, rx) = channel();
        let ctx = egui::Context::default();
        let mut app = MailApp {
            s: Settings::default(),
            look: LiveLook::new(),
            icons: IconTheme::new("hicolor"),
            shot: None,
            checking: true,
            accounts: vec![crate::sample::account(), crate::sample::work_account()],
            caches,
            syncing: vec![false; 2],
            again: vec![false; 2],
            synced_at: vec![0.0; 2],
            watchers: Vec::new(),
            acct: 0,
            folder: "INBOX".into(),
            convs: Vec::new(),
            convs_for: None,
            version: 0,
            selected: None,
            open: None,
            query: String::new(),
            searched: None,
            asked: String::new(),
            composer: None,
            setup: None,
            remove_ask: None,
            customize: None,
            note: None,
            problem: None,
            pictures: HashMap::new(),
            worker: Worker::new(tx, ctx),
            rx,
            chooser: Chooser::default(),
            start: None,
        };
        app.refresh_convs();
        let lunch = app.convs.iter().find(|c| c.subject == "Lunch on Friday?").expect("lunch");
        // Two in the inbox and the reply in Sent.
        assert_eq!(lunch.items.len(), 3);
        assert_eq!(lunch.unread, 1);
        assert!(lunch.people.contains("Me"));
        assert_eq!(app.convs[0].subject, "Lunch on Friday?");
        let key = lunch.key;
        app.select(Some(key));
        assert_eq!(app.open.as_ref().map(|o| o.messages.len()), Some(3));
        // Opened from Rivet Shell's plugin, by account, folder and UID.
        app.open_message("rivet-example-com".into(), "INBOX".into(), 16);
        assert_eq!(app.selected.and_then(|k| app.conv(k)).map(|c| c.subject.as_str()), Some("Climbing on Saturday"));
        app.select(Some(key));
        app.archive();
        assert!(app.convs.iter().all(|c| c.key != key));
        assert_eq!(app.caches[0].pending().len(), 1);
        let _ = std::fs::remove_dir_all(crate::sample::root());
    }
}
