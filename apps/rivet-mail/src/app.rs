//! Rivet Mail's window: the accounts and their folders, the conversations in a folder, and the
//! conversation open, with the composer and adding an account in place.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};

use chrono::{Datelike, Local, TimeZone};
use eframe::egui::{self, Color32, Rect, Sense, Vec2};
use rivet_accounts::{Client, Provider};
use rivet_look::a11y::Access;
use rivet_look::chooser::{Ask, Chooser};
use rivet_look::fonts::{Weight, ui_font, ui_font_weight};
use rivet_look::glyphs::Glyph;
use rivet_look::icons::IconTheme;
use rivet_look::keys::Scope;
use rivet_look::live::{Choice, LiveLook};
use rivet_look::palette::mix;
use rivet_look::status::Lines;
use rivet_look::theme::{paint_tex, r_button, r_md, r_sm, retro_line};
use rivet_look::toolbar::Icon;
use rivet_look::widgets::{self, one_line};
use rivet_look::windows::{self, WinState};
use rivet_look::{dialog, ink, reading, sidebar};
use rivet_mailbox::account::{self, Account, Auth, Security, Server};
use rivet_mailbox::autoconfig::Found;
use rivet_mailbox::cache::{Action, Cache, Summary};
use rivet_mailbox::compose::Draft;
use rivet_mailbox::html::{Block, Doc, Kind};
use rivet_mailbox::imap::Role;
use rivet_mailbox::mime::{Addr, Attachment};
use rivet_mailbox::{sync, thread};
use rivet_menu::{AppMenu, Menus};

use crate::settings::{MarkRead, Pictures, Settings, Tool};
use crate::worker::{Opened, Reply, Worker};

mod bulk;
mod composer;
mod editor;
pub(crate) mod folders;
mod prefs;
mod recipients;
mod side;
mod signatures;
mod sorting;
mod status;
mod tabs;

use composer::{Composer, Outgoing, Place, Writing};
use prefs::{Page, Prefs};
use status::{Fix, Level};

pub const ICON: rivet_look::app_icon::AppIcon = rivet_look::app_icon::AppIcon { program: "rivet-mail", retro: include_str!("../data/rivet-mail.svg"), modern: include_str!("../data/rivet-mail-modern.svg") };
/// The search field's width on the toolbar, and the room on each side of it.
const SEARCH_WIDTH: f32 = 250.0;
const SEARCH_PAD: f32 = 8.0;

/// What the file picker was asked for.
#[derive(Clone, Debug, PartialEq)]
enum Want {
    Attach,
    /// An attachment to save: the message's place in the open conversation, and the attachment's.
    Save(usize, usize),
    /// A picture for the signature being edited.
    SignaturePicture,
    /// An HTML file to import as the signature being edited.
    SignatureHtml,
}

/// A conversation in the list: its messages (folder and place in it), newest last.
/// What a search matched in one account: folder places and uids.
type Hits = Vec<(usize, u32)>;

#[derive(Clone, Debug)]
struct Conv {
    key: u64,
    /// The account it's in, which its items' places are in.
    acct: usize,
    items: Vec<(usize, usize)>,
    latest: i64,
    unread: usize,
    flagged: bool,
    attachments: bool,
    subject: String,
    people: String,
    /// Who the conversation shows a picture of: the newest message's sender, not counting mine.
    sender: Addr,
    preview: String,
}

struct OpenConv {
    key: u64,
    loading: bool,
    messages: Vec<Opened>,
    expanded: Vec<bool>,
    show_images: Vec<bool>,
    /// Messages whose quoted history is shown.
    quoted: Vec<bool>,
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
    /// The account a sign-in renews (Sign In Again in Preferences).
    again: Option<Account>,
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
            again: None,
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
    convs_for: Option<(usize, String, u64, String, sorting::View)>,
    version: u64,
    selected: Option<u64>,
    open: Option<OpenConv>,
    query: String,
    /// The search field takes the keyboard on the next frame (Ctrl+F, Edit ▸ Search).
    find: bool,
    /// The words searched for, and what matched in each account, by folder place and uid.
    searched: Option<(String, Vec<Hits>)>,
    /// The combined view across accounts shown, in place of one account's folder.
    combined: Option<folders::Combined>,
    asked: String,
    composer: Option<Composer>,
    /// Quick Actions (Ctrl+Shift+P) while it's open.
    actions_panel: Option<rivet_look::quick::QuickPanel>,
    /// What's typed in the box at the end of a conversation, which opens a reply with it.
    quick: String,
    /// Messages after Send, waiting out Undo or on their way.
    outgoing: Vec<Outgoing>,
    /// A draft was brought back at the start (it's done once).
    restored: bool,
    /// The new message last left with Draft saved: its account and draft.
    left_draft: Option<(usize, String)>,
    /// When each account's drafts go up to its Drafts folder next, and when they last did, on
    /// the window's clock, by account id.
    drafts_due: HashMap<String, f64>,
    drafts_put_at: HashMap<String, f64>,
    setup: Option<Setup>,
    remove_ask: Option<usize>,
    /// The Preferences window, while it's open.
    prefs: Option<Prefs>,
    /// The conversation to mark as read once it has been open a moment, and when it was opened.
    read_due: Option<(u64, std::time::Instant)>,
    /// The status bar's lines, oldest first.
    lines: Lines,
    /// The window's context, for the status bar's clock.
    ctx: egui::Context,
    /// The menus on Rivet Shell's panel, or not shown there.
    appmenu: AppMenu,
    /// Files dropped on the window are taken through `rivet_kit::wldrop` (started once).
    drops: bool,
    /// What later launches hand over (`rivet-mail mailto:…`), while this is the window open.
    inbox: Option<Receiver<rivet_xdg::instance::Message>>,
    /// The window's clock at the start of this frame.
    clock: f64,
    pictures: HashMap<String, Option<egui::TextureHandle>>,
    /// What each address signs with, by its address in lower case (`signatures`).
    signatures: HashMap<String, rivet_mailbox::signature::Choice>,
    /// How far down the open conversation is read, and where it was when a reply opened under
    /// it, to go back to when the reply closes.
    conv_offset: f32,
    scroll_back: Option<(u64, f32)>,
    worker: Worker,
    rx: Receiver<Reply>,
    chooser: Chooser<Want>,
    /// What the window was started for, done once the accounts are read.
    start: Option<Start>,
    /// Conversations picked together, and changes to many on their way to the server.
    bulk: bulk::State,
    /// What the list shows: the folder, newsletters or promotions, or the Senders list.
    view: sorting::View,
    /// Newsletters and promotions sorted out of the inbox, and unsubscribing.
    sort: sorting::State,
    /// The reading area's tabs and their panes; the focused pane's own state is the fields
    /// above (`selected`, `open`, `composer` and the rest, with `home` and `kept`).
    tabs: Vec<tabs::MailTab>,
    active: usize,
    /// Where each pane of the open tab was drawn last frame.
    pane_rects: Vec<Option<Rect>>,
    /// Where the open conversation was opened from, and its place there once the list moved on:
    /// the window's version it was found at, its key, and the conversation.
    home: Option<tabs::Home>,
    kept: Option<(u64, u64, Option<Conv>)>,
    /// Closed tabs' conversations, newest last, for Ctrl+Shift+T.
    closed: Vec<Vec<(u64, Option<tabs::Home>)>>,
    /// The row clicked last and what the open tab showed before, so a double-click can put it back.
    click_before: Option<(u64, Option<u64>)>,
    /// What the open tab showed before a row was right-clicked, for the row menu's Split.
    menu_before: Option<u64>,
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

/// A sender's picture: their initials on a circle of their color, the same in the list and
/// beside their messages.
fn avatar(p: &egui::Painter, v: &egui::Visuals, center: egui::Pos2, radius: f32, who: &Addr) {
    widgets::paint_avatar(p, v, center, radius, who.shown(), widgets::avatar_color(&who.email));
}

/// A size as the attachments and the Senders list show it.
fn size_text(n: usize) -> String {
    rivet_xdg::text::human_size(n as u64)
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

impl Start {
    /// What a launch's arguments ask for: `--open ACCOUNT FOLDER UID`, `--search WORDS`, or a
    /// mailto: address anywhere among them.
    pub fn from_args(args: &[String]) -> Option<Start> {
        match args.first().map(String::as_str) {
            Some("--open") if args.len() >= 4 => args[3].parse().ok().map(|uid| Start::Open(args[1].clone(), args[2].clone(), uid)),
            Some("--search") => Some(Start::Search(args[1..].join(" "))),
            _ => args.iter().find(|a| a.starts_with("mailto:")).cloned().map(Start::Write),
        }
    }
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
    pub fn new(cc: &eframe::CreationContext, start: Option<Start>, screenshot: Option<PathBuf>, inbox: Option<rivet_xdg::instance::Inbox>) -> MailApp {
        let checking = screenshot.is_some();
        if checking {
            rivet_xdg::settings::hold();
        }
        let mut s = if checking { Settings::default() } else { Settings::load() };
        // Checks: RIVET_MAIL_THEME=light draws it light, in place of the desktop's colors; dark
        // (the default) follows them.
        if checking && std::env::var("RIVET_MAIL_THEME").is_ok_and(|v| v == "light") {
            s.look.for_shot("light");
        }
        // Checks: RIVET_MAIL_LIST=compact and RIVET_MAIL_PICTURES=off set the conversation list.
        if checking && std::env::var("RIVET_MAIL_LIST").is_ok_and(|v| v == "compact") {
            s.compact = true;
        }
        if checking && std::env::var("RIVET_MAIL_PICTURES").is_ok_and(|v| v == "off") {
            s.sender_pictures = false;
        }
        // Checks: RIVET_MAIL_REPLIES=window opens replies and forwards in a window of their own.
        if checking && std::env::var("RIVET_MAIL_REPLIES").is_ok_and(|v| v == "window") {
            s.reply_window = true;
        }
        // Checks: RIVET_MAIL_REMOTE=ask|known|always selects Pictures from the internet.
        if checking && let Ok(v) = std::env::var("RIVET_MAIL_REMOTE") {
            s.pictures = match v.as_str() {
                "always" => Pictures::Always,
                "known" => Pictures::Known,
                _ => Pictures::Ask,
            };
        }
        let (tx, rx) = channel();
        let worker = Worker::new(tx, cc.egui_ctx.clone());
        let scene = if checking { std::env::var("RIVET_MAIL_SCENE").unwrap_or_default() } else { String::new() };
        let (accounts, caches) = if !checking {
            (account::list(), Vec::new())
        } else if scene == "empty" {
            (Vec::new(), Vec::new())
        } else {
            let mut caches = crate::sample::caches(scene.starts_with("sample-"));
            // Checks: RIVET_MAIL_FOLDERS=many gives both accounts many folders.
            if std::env::var("RIVET_MAIL_FOLDERS").is_ok_and(|v| v.starts_with("many")) {
                crate::sample::crowd(&mut caches);
            }
            // =many-open opens the work account's Folders, which start shut with that many.
            if std::env::var("RIVET_MAIL_FOLDERS").is_ok_and(|v| v == "many-open") {
                s.set_open("folders:rivet-work-example", true);
            }
            (vec![crate::sample::account(), crate::sample::work_account()], caches)
        };
        let n = accounts.len();
        let caches = if checking { caches } else { accounts.iter().map(|a| Cache { dir: rivet_mailbox::cache::account_dir(&a.id), folders: Vec::new() }).collect() };
        let mut look = LiveLook::new();
        look.set_style(s.look.style);
        look.set_weights(&[Weight::Medium, Weight::ExtraBold]);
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
            find: false,
            searched: None,
            combined: None,
            asked: String::new(),
            composer: None,
            actions_panel: None,
            quick: String::new(),
            outgoing: Vec::new(),
            restored: false,
            left_draft: None,
            drafts_due: HashMap::new(),
            drafts_put_at: HashMap::new(),
            setup: None,
            remove_ask: None,
            prefs: None,
            read_due: None,
            lines: Lines::new(),
            ctx: cc.egui_ctx.clone(),
            appmenu: if checking { AppMenu::inert() } else { AppMenu::start() },
            drops: false,
            inbox: inbox.map(|i| {
                let ctx = cc.egui_ctx.clone();
                i.serve(move || ctx.request_repaint())
            }),
            clock: 0.0,
            pictures: HashMap::new(),
            signatures: HashMap::new(),
            conv_offset: 0.0,
            scroll_back: None,
            worker,
            rx,
            chooser: Chooser::default(),
            start,
            bulk: bulk::State::default(),
            view: sorting::View::Folder,
            sort: sorting::State { rules: if checking { Default::default() } else { rivet_mailbox::sort::Rules::load() }, ..Default::default() },
            tabs: vec![tabs::MailTab::new(tabs::Reader::default())],
            active: 0,
            pane_rects: Vec::new(),
            home: None,
            kept: None,
            closed: Vec::new(),
            click_before: None,
            menu_before: None,
            accounts,
            caches,
            s,
        };
        app.load_signatures();
        if let Some((id, folder)) = app.s.last.split_once(':')
            && let Some(i) = app.accounts.iter().position(|a| a.id == id)
        {
            app.acct = i;
            app.folder = folder.to_string();
        }
        // With two or more accounts Mail opens on All Inboxes; checks only in their main scene.
        if app.show_combined() && (!checking || matches!(scene.as_str(), "" | "main" | "combined" | "tabs" | "split" | "split-menu")) {
            app.combined = Some(folders::Combined::Inboxes);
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
            app.scene_pictures(&cc.egui_ctx);
            if let Ok(which) = std::env::var("RIVET_MAIL_STATUS") {
                app.sample_status(&which);
            }
        }
        // Checks: RIVET_MAIL_PREFS=accounts|reading|writing|notifications|look|toolbar|about opens
        // Preferences on that page.
        if let Some(page) = std::env::var("RIVET_MAIL_PREFS").ok().filter(|_| checking) {
            app.open_prefs(Page::from_name(&page));
            // RIVET_MAIL_PREFS_ACCOUNT=N shows the Nth account's page.
            if let (Some(p), Some(n)) = (app.prefs.as_mut(), std::env::var("RIVET_MAIL_PREFS_ACCOUNT").ok().and_then(|v| v.parse().ok())) {
                p.acct = n;
            }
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
            // A reply written under its conversation, in its own window, or after a failed send.
            "compose" | "compose-window" | "send-failed" | "compose-quote" | "compose-plain" | "compose-attach" | "compose-forgot" | "sending" => {
                self.select(pick(self, "Lunch"));
                self.reply_to(None, false);
                if let Some(c) = self.composer.as_mut() {
                    c.draft.body = "Sounds good, see you **Friday at noon**. I'll bring:\n\n- the *seating plan*\n- the menu from [last time](https://example.org/menu)\n".into();
                    c.popped |= scene == "compose-window";
                    c.kept_at = Some("17:24".into());
                    c.quote_open = scene == "compose-quote";
                    if scene == "compose-plain" {
                        c.draft.plain = true;
                        c.draft.body = "Sounds good, see you Friday at noon. I'll bring:\n\n- the seating plan\n- the menu from last time\n".into();
                    }
                    if scene == "compose-attach" || scene == "compose-forgot" {
                        c.draft.body = "Sounds good. The seating plan is attached.\n".into();
                    }
                    if scene == "compose-attach" {
                        c.draft.attachments.push(Attachment { name: "Seating plan.pdf".into(), mime: "application/pdf".into(), data: vec![0; 48_300], ..Default::default() });
                        c.draft.attachments.push(Attachment { name: "Pasted picture.png".into(), mime: "image/png".into(), data: vec![0; 212_000], ..Default::default() });
                    }
                }
                if scene == "sending" {
                    self.send();
                    // A second into Undo's wait, as a person sees it.
                    if let Some(o) = self.outgoing.last_mut() {
                        o.due -= 1.0;
                    }
                }
                if scene == "send-failed" {
                    let e = "The mail server won't send to sam@example.org: 550 5.1.1 <sam@example.org>: Recipient address rejected: mailbox unavailable";
                    if let Some(c) = self.composer.as_mut() {
                        c.problem = Some((composer::send_problem(e), e.into()));
                        c.retry = true;
                        c.kept_at = None;
                    }
                    let who = self.accounts[0].email.clone();
                    self.say(&who, Level::Problem, "The message to Sam Lee wasn't sent. It's open again to fix and send.", "", Fix::None);
                }
            }
            "reply-all" => {
                self.select(pick(self, "offsite"));
                self.reply_to(None, true);
                if let Some(c) = self.composer.as_mut() {
                    c.draft.body = format!("Count me in. I can bring the projector.{}", c.draft.body);
                }
            }
            "forward" => {
                self.select(pick(self, "Q4"));
                self.forward_msg(None);
                if let Some(c) = self.composer.as_mut() {
                    c.draft.to = "Lee Chen <lee@example.org>".into();
                    c.draft.body = format!("Lee, here's Kim's draft for Thursday.{}", c.draft.body);
                }
            }
            // A new message, and one with a name half typed in To and its suggestions open.
            "compose-new" | "compose-suggest" | "compose-from-work" => {
                self.select(pick(self, "Lunch"));
                self.compose(Draft { from: self.me(0), ..Default::default() }, Writing::New);
                if let Some(c) = self.composer.as_mut() {
                    c.draft.to = "Lee Chen <lee@example.org>".into();
                    c.draft.subject = "Climbing on Saturday".into();
                    c.draft.body = "Hi Lee,\n\nI'm in for **9:30**. Two things:\n\n1. Can you bring the spare harness?\n2. Lunch after at the *usual place*?\n".into();
                    if scene == "compose-suggest" {
                        c.typing[0] = "sa".into();
                        c.focus = composer::Focus::To;
                    }
                }
                if scene == "compose-from-work" {
                    self.switch_from(1, self.me(1));
                }
            }
            // A reply kept before Mail closed, brought back as at the start.
            "draft-restored" => {
                self.select(pick(self, "Climbing"));
                self.reply_to(None, false);
                if let Some(c) = self.composer.as_mut() {
                    c.draft.body = format!("I'm in. Is 9:30 too late for you?{}", c.draft.body);
                }
                self.leave_composer(false);
                self.select(pick(self, "Lunch"));
                self.restore_draft(0);
            }
            // The Drafts folder, with a new message left there by another program open again, and
            // a reply left there opened under its conversation.
            "drafts" | "draft-resumed" => {
                self.folder = "Drafts".into();
                self.refresh_convs();
                self.select(pick(self, if scene == "drafts" { "gift" } else { "Garden" }));
                if let Some(c) = self.composer.as_mut() {
                    c.kept_at = Some("17:24".into());
                }
            }
            "newsletter" => self.select(pick(self, "arrivals")),
            "search" => {
                self.query = "report".into();
                self.searched = Some(("report".into(), vec![self.caches[0].search("report")]));
                self.refresh_convs();
                self.select(pick(self, "Q4"));
            }
            "attachment" => self.select(pick(self, "Q4")),
            // Two tabs: a conversation, and one double-clicked into a tab of its own.
            "tabs" => {
                let (a, b) = (pick(self, "Lunch"), pick(self, "Q4"));
                self.select(a);
                if let Some(b) = b {
                    self.row_click(b, egui::Modifiers::NONE);
                    self.double_clicked(b, a);
                }
            }
            // Two conversations picked in the list and split side by side; with "split-menu"
            // they stay picked, for RIVET_MAIL_RIGHTCLICK to show the row menu's Split.
            "split" | "split-menu" => {
                let (a, b) = (pick(self, "Lunch"), pick(self, "Q4"));
                if let (Some(a), Some(b)) = (a, b) {
                    self.row_click(a, egui::Modifiers::NONE);
                    self.row_click(b, egui::Modifiers::COMMAND);
                    if scene == "split" {
                        self.split_convs(&[a, b]);
                    }
                }
            }
            s if s.starts_with("bulk") => self.scene_bulk(s),
            "sorted" | "newsletters" | "promotions" | "senders" | "sender-menu" | "unsubscribe" | "unsubscribed" => self.scene_sorting(scene),
            // One of the rendering samples, in the Samples folder.
            s if s.starts_with("sample-") => {
                self.folder = "Samples".into();
                self.refresh_convs();
                let subject = crate::sample::SAMPLES.iter().find(|x| x.name == &s[7..]).map(|x| x.subject).unwrap_or_default();
                // The list shows a subject without its Re: and Fwd:.
                self.select(self.convs.iter().find(|c| !c.subject.is_empty() && subject.ends_with(c.subject.as_str())).map(|c| c.key));
                // Checks: RIVET_MAIL_SHOW=reply opens a reply to the sample, quoting it.
                if std::env::var("RIVET_MAIL_SHOW").is_ok_and(|v| v.split(',').any(|v| v == "reply")) {
                    self.reply_to(None, false);
                }
            }
            _ => self.select(pick(self, "Lunch")),
        }
    }

    /// Checks: the pictures attached to the open messages. RIVET_MAIL_SHOW=pictures shows the
    /// samples' pictures from the internet too, as if Show Images was chosen (nothing is
    /// fetched), and RIVET_MAIL_SHOW=quoted the quoted history; both together with a comma.
    fn scene_pictures(&mut self, ctx: &egui::Context) {
        let Some(o) = self.open.as_mut() else { return };
        let asked = std::env::var("RIVET_MAIL_SHOW").unwrap_or_default();
        let show = asked.split(',').any(|v| v == "pictures");
        if asked.split(',').any(|v| v == "quoted") {
            o.quoted.fill(true);
        }
        for (mi, m) in o.messages.iter().enumerate() {
            for (cid, img) in &m.inline {
                self.pictures.insert(cid.clone(), Some(ctx.load_texture(format!("mail:{cid}"), img.clone(), egui::TextureOptions::LINEAR)));
            }
            if !show {
                continue;
            }
            o.show_images[mi] = true;
            for i in m.doc.images.iter().filter(|i| i.remote) {
                let stem = i.src.rsplit('/').next().and_then(|f| f.split('.').next()).unwrap_or_default();
                let img = crate::sample::REMOTE_PICTURES.iter().find(|(n, _)| *n == stem).and_then(|(_, b)| crate::worker::decode(b));
                self.pictures.insert(i.src.clone(), img.map(|img| ctx.load_texture(format!("mail:{}", i.src), img, egui::TextureOptions::LINEAR)));
            }
        }
    }

    fn choice(&self) -> Choice {
        self.s.look.choice()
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
        let who = self.accounts[i].email.clone();
        self.say(&who, Level::Working, "Checking for mail…", "", Fix::None);
        self.worker.sync(self.accounts[i].clone(), self.s.first_sync, self.s.notify && !self.s.quiet.contains(&self.accounts[i].id));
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
        self.load_signatures();
        self.start_watchers();
        self.changed();
    }

    fn changed(&mut self) {
        self.version += 1;
    }

    /// The conversations of the open folder or combined view (or matching the search), newest
    /// first.
    fn refresh_convs(&mut self) {
        if self.combined.is_some() && !self.show_combined() {
            self.combined = None;
        }
        let query = self.searched.as_ref().map(|(q, _)| q.clone()).unwrap_or_default();
        let want = match self.combined {
            Some(c) => (usize::MAX, c.label().to_string(), self.version, query, c.view()),
            None => (self.acct, self.folder.clone(), self.version, query, self.view),
        };
        if self.convs_for.as_ref() == Some(&want) {
            return;
        }
        self.convs_for = Some(want);
        self.convs = match self.combined {
            Some(c) => {
                let mut lists = Vec::new();
                for ai in 0..self.accounts.len() {
                    let Some(fi) = self.caches.get(ai).and_then(|k| k.by_role(c.role())) else { continue };
                    if c.view() != sorting::View::Folder && !self.sorting(ai) {
                        continue;
                    }
                    let folder = self.caches[ai].folders[fi].folder.name.clone();
                    lists.push(self.convs_in(ai, &folder, c.view(), true));
                }
                folders::newest_first(lists, |c| c.latest)
            }
            None => {
                let folder = self.folder.clone();
                let mut convs = self.convs_in(self.acct, &folder, self.view, false);
                convs.sort_by_key(|c| std::cmp::Reverse(c.latest));
                convs
            }
        };
    }

    /// One account's conversations in a folder or view. A search takes in every folder of the
    /// account, or with `scoped` (a combined view's) only the view's own.
    fn convs_in(&mut self, ai: usize, folder: &str, view: sorting::View, scoped: bool) -> Vec<Conv> {
        let mut out = Vec::new();
        let sorter = self.sorter(ai);
        let sorting = self.sorting(ai);
        let homes = self.homes_for(ai, folder, view);
        let Some(cache) = self.caches.get(ai) else { return out };
        let Some(fi) = cache.find(folder) else { return out };
        let role = cache.folders[fi].folder.role;
        let hits = self.hits_for(ai);
        // Trash, Junk and Drafts keep to themselves; other folders' conversations take in each
        // other's messages (a reply in Sent beside the message in the inbox). A draft opens in the
        // composer, so it isn't shown as a message too.
        let separate = |r: Role| matches!(r, Role::Trash | Role::Junk | Role::Drafts);
        let together = self.s.conversations;
        let mut all: Vec<(usize, usize)> = Vec::new();
        for (i, k) in cache.folders.iter().enumerate() {
            let take = if hits.is_some() && !scoped {
                true
            } else if separate(role) || !together {
                homes.contains(&i)
            } else {
                !separate(k.folder.role)
            };
            if take {
                let hidden = self.hidden_in(ai, &k.folder.name);
                all.extend((0..k.messages.len()).filter(|&j| hidden.is_none_or(|h| !h.contains(&k.messages[j].uid))).map(|j| (i, j)));
            }
        }
        let msg = |&(i, j): &(usize, usize)| &cache.folders[i].messages[j];
        let keys: Vec<(&str, &[String])> = all.iter().map(|p| (msg(p).message_id.as_str(), msg(p).parents.as_slice())).collect();
        let groups = if together { thread::group(&keys) } else { (0..keys.len()).collect() };
        let mut by_group: HashMap<usize, Vec<(usize, usize)>> = HashMap::new();
        for (p, g) in all.iter().zip(groups) {
            by_group.entry(g).or_default().push(*p);
        }
        for (_, mut items) in by_group {
            let shown = match &hits {
                Some(h) => items.iter().any(|&(i, j)| (!scoped || homes.contains(&i)) && h.contains(&(i, cache.folders[i].messages[j].uid))),
                None => items.iter().any(|&(i, _)| homes.contains(&i)),
            };
            if !shown {
                continue;
            }
            items.sort_by_key(|p| (msg(p).date, p.0 != fi));
            // One copy of a message in two folders.
            let mut seen_ids: HashSet<String> = HashSet::new();
            items.retain(|p| msg(p).message_id.is_empty() || seen_ids.insert(msg(p).message_id.clone()));
            // Newsletters and promotions have views of their own, apart from the inbox.
            if hits.is_none() || scoped {
                let kind = sorting::conv_kind(&sorter, cache, &items);
                let keep = match view {
                    sorting::View::Kind(k) => kind == k,
                    _ => !(sorting && role == Role::Inbox && kind.bulk()),
                };
                if !keep {
                    continue;
                }
            }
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
            let sent = |p: &(usize, usize)| cache.folders[p.0].folder.role == Role::Sent;
            let sender = items.iter().rev().find(|p| !sent(p)).map(msg).unwrap_or(first).from.first().cloned().unwrap_or_default();
            if people.len() == 1 && people[0] != "Me" {
                people[0] = last.from.first().filter(|_| cache.folders[items.last().map(|p| p.0).unwrap_or(0)].folder.role != Role::Sent).or(first.from.first()).map(|a| a.shown().to_string()).unwrap_or_default();
            }
            // A draft is listed by who it's to.
            let (people, sender) = match (role, last.to.first()) {
                (Role::Drafts, Some(to)) => (vec![format!("To {}", to.shown())], to.clone()),
                (Role::Drafts, None) => (vec!["No one yet".to_string()], sender),
                _ => (people, sender),
            };
            out.push(Conv {
                key: folders::key_in(key_of(first, &cache.folders[items[0].0].folder.name), ai),
                acct: ai,
                latest: last.date,
                unread: items.iter().filter(|p| !msg(p).seen()).count(),
                flagged: items.iter().any(|p| msg(p).flagged()),
                attachments: items.iter().any(|p| msg(p).attachments),
                subject: thread::base_subject(&first.subject).to_string(),
                people: people.join(", "),
                sender,
                preview: last.preview.clone(),
                items,
            });
        }
        out
    }

    /// What a search matched in an account.
    pub(super) fn hits_for(&self, ai: usize) -> Option<HashSet<(usize, u32)>> {
        self.searched.as_ref().map(|(_, h)| h.get(ai).map(|h| h.iter().copied().collect()).unwrap_or_default())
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
        self.combined = None;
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
        self.convs.iter().find(|c| c.key == key).or_else(|| self.kept.as_ref().filter(|(v, k, _)| *v == self.version && *k == key).and_then(|(_, _, c)| c.as_ref()))
    }

    /// Open a conversation: read its messages on a thread, and mark them read.
    /// A reply being written under the conversation left is kept as a draft and comes back
    /// with it; a composer in a window of its own stays open.
    fn select(&mut self, key: Option<u64>) {
        if let Some(ai) = key.and_then(|k| self.conv(k)).map(|c| c.acct) {
            self.follow(ai);
        }
        if key.is_some_and(|k| self.in_list(k)) {
            self.home = Some((self.acct, self.folder.clone(), self.view));
            self.kept = None;
        }
        if key.is_some_and(|k| self.resume_draft(k)) {
            return;
        }
        let panel = self.composer.as_ref().is_some_and(|c| c.conv.is_none());
        if (self.selected != key || panel) && !self.composer.as_ref().is_some_and(|c| c.popped) {
            self.leave_composer(true);
        }
        self.selected = key;
        let Some(key) = key else {
            self.open = None;
            return;
        };
        self.load_open(key, false);
        if self.composer.is_none()
            && let Some((id, d)) = self.draft_for(key)
        {
            let acct = self.acct;
            self.open_draft(acct, id, d, None);
        }
    }

    /// Read the open conversation's messages again (a message was just sent in it), keeping
    /// what's shown until they're read.
    fn reload_open(&mut self) {
        if let Some(key) = self.selected {
            self.load_open(key, true);
        }
    }

    fn load_open(&mut self, key: u64, again: bool) {
        let Some(conv) = self.conv(key).cloned() else { return };
        let cache = &self.caches[conv.acct];
        let items: Vec<PathBuf> = conv.items.iter().map(|&(i, j)| cache.folder_dir(&cache.folders[i].folder.name).join(format!("{}.eml", cache.folders[i].messages[j].uid))).collect();
        let unread: Vec<bool> = conv.items.iter().map(|&(i, j)| !cache.folders[i].messages[j].seen()).collect();
        let n = items.len();
        // The newest message and the unread ones open; the rest show a line each.
        let expanded: Vec<bool> = (0..n).map(|k| k + 1 == n || unread[k]).collect();
        if self.checking {
            let messages = items.into_iter().filter_map(|p| std::fs::read(p).ok().map(|raw| crate::worker::read(&raw))).collect();
            self.open = Some(OpenConv { key, loading: false, messages, expanded, show_images: vec![false; n], quoted: vec![false; n] });
            return;
        }
        if again && self.open.as_ref().is_some_and(|o| o.key == key) {
            self.worker.open(key, items);
            return;
        }
        self.open = Some(OpenConv { key, loading: true, messages: Vec::new(), expanded, show_images: vec![false; n], quoted: vec![false; n] });
        self.worker.open(key, items);
        self.read_due = None;
        match self.s.mark_read {
            MarkRead::Now => self.mark(&conv, "\\Seen", true),
            MarkRead::Later if conv.unread > 0 => self.read_due = Some((key, std::time::Instant::now())),
            _ => {}
        }
    }

    /// Set a flag on a conversation's messages (those not set already).
    fn mark(&mut self, conv: &Conv, flag: &str, on: bool) {
        let cache = &mut self.caches[conv.acct];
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
        self.push(conv.acct);
    }

    /// The open conversation's messages in the folders the list shows, by folder.
    fn here(&self) -> Vec<(String, Vec<u32>)> {
        let Some(conv) = self.selected.and_then(|k| self.conv(k)) else { return Vec::new() };
        let cache = &self.caches[conv.acct];
        let homes = match &self.home {
            Some((ai, folder, view)) if !self.in_list(conv.key) => self.homes_for(*ai, folder, *view),
            _ => self.homes(),
        };
        let mut by: Vec<(String, Vec<u32>)> = Vec::new();
        for &(i, j) in conv.items.iter().filter(|p| homes.contains(&p.0)) {
            let name = &cache.folders[i].folder.name;
            match by.iter_mut().find(|(f, _)| f == name) {
                Some((_, u)) => u.push(cache.folders[i].messages[j].uid),
                None => by.push((name.clone(), vec![cache.folders[i].messages[j].uid])),
            }
        }
        by
    }

    fn archive(&mut self) {
        let ai = self.open_acct();
        let dest = sync::archive_dest(&self.accounts[ai], &self.caches[ai]);
        let here: Vec<(String, Vec<u32>)> = self.here().into_iter().filter(|(f, _)| *f != dest).collect();
        if here.is_empty() {
            return;
        }
        for (folder, uids) in here {
            let _ = self.caches[ai].apply(Action::Move { folder, uids, dest: dest.clone() });
        }
        self.after_removal("Archived", ai);
    }

    fn delete(&mut self) {
        let ai = self.open_acct();
        let here = self.here();
        if here.is_empty() {
            return;
        }
        let mut word = "Moved to the Trash";
        for (folder, uids) in here {
            let a = sync::delete_action(&self.caches[ai], &folder, uids);
            if matches!(a, Action::Delete { .. }) {
                word = "Deleted";
            }
            let _ = self.caches[ai].apply(a);
        }
        self.after_removal(word, ai);
    }

    /// After the open conversation left its folder: the next one in the list opens, or, in a
    /// tab or pane the list had moved on from, nothing.
    fn after_removal(&mut self, word: &str, ai: usize) {
        let pos = self.selected.and_then(|k| self.convs.iter().position(|c| c.key == k));
        self.changed();
        self.refresh_convs();
        let next = pos.and_then(|pos| self.convs.get(pos).or(self.convs.last()).map(|c| c.key));
        let who = self.accounts.get(ai).map(|a| a.email.clone()).unwrap_or_default();
        self.say(&who, Level::Done, word, "", Fix::None);
        self.select(next);
        self.push(ai);
    }

    fn me(&self, i: usize) -> Addr {
        self.accounts.get(i).map(|a| Addr::new(&a.name, &a.email)).unwrap_or_default()
    }

    fn take_replies(&mut self, ctx: &egui::Context) {
        while let Ok(r) = self.rx.try_recv() {
            match r {
                Reply::Note { who, text } => self.say(&who, Level::Working, text, "", Fix::None),
                Reply::Reloaded { id, cache } => {
                    if let Some(i) = self.accounts.iter().position(|a| a.id == id) {
                        self.caches[i] = cache;
                        self.after_reread(i);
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
                        self.refresh_convs();
                        self.restore_draft(i);
                    }
                }
                Reply::Synced { id, cache, report } => {
                    if let Some(i) = self.accounts.iter().position(|a| a.id == id) {
                        self.caches[i] = cache;
                        self.after_reread(i);
                        self.syncing[i] = false;
                        self.synced_at[i] = ctx.input(|inp| inp.time);
                        let who = self.accounts[i].email.clone();
                        if !report.problems.is_empty() {
                            self.partly_synced(i, &report.problems);
                        } else if report.sent > 0 {
                            let text = if report.sent == 1 { "Sent the message waiting in the Outbox.".to_string() } else { format!("Sent the {} messages waiting in the Outbox.", report.sent) };
                            self.say(&who, Level::Done, text, "", Fix::None);
                        } else {
                            self.clear_unless_done(&who);
                        }
                        if self.caches[i].find(&self.folder).is_none() && i == self.acct {
                            self.folder = "INBOX".into();
                        }
                        self.changed();
                        if std::mem::take(&mut self.again[i]) {
                            self.sync(i);
                        } else {
                            self.file_bulk(i);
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
                            let who = self.accounts[i].email.clone();
                            self.done_working(&who);
                        } else {
                            self.synced_at[i] = ctx.input(|inp| inp.time);
                            self.sync_problem(i, &problem);
                        }
                    }
                }
                Reply::Pushed { id, result } => {
                    if let Some(i) = self.accounts.iter().position(|a| a.id == id) {
                        self.syncing[i] = false;
                        match result {
                            Ok(p) if !p.is_empty() => {
                                let who = self.accounts[i].email.clone();
                                self.say(&who, Level::Problem, "The server turned down some changes, so they were left out.", p.join("; "), Fix::None);
                            }
                            Ok(_) => {}
                            Err(e) => self.account_problem(i, &e, "Mail couldn't reach the server. Your changes go up at the next check.".into()),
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
                    // The pane with it open, in whichever tab.
                    let at = self.all_panes().into_iter().find(|&(t, i)| self.with_pane(t, i, |a| a.open.as_ref().is_some_and(|o| o.key == key)));
                    let Some((t, i)) = at else { continue };
                    self.with_pane(t, i, |a| a.fill_open(ctx, key, messages));
                }
                Reply::Sent { draft, result } => self.sent(&draft, result),
                Reply::DraftsPut { id, result } => {
                    if let Some(i) = self.accounts.iter().position(|a| a.id == id) {
                        match result {
                            // Kept here, and tried again in a minute and at every check for mail.
                            Err(_) => {
                                self.drafts_due.insert(id, self.clock + composer::PUT_AGAIN);
                            }
                            // Left the composer: the Drafts folder is brought down with it.
                            Ok(n) if n > 0 && self.composer.as_ref().is_none_or(|c| c.acct != i) => self.sync(i),
                            Ok(_) => {}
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
                    Ok(a) if self.setup.as_ref().is_some_and(|st| st.again.is_some()) => {
                        self.setup = None;
                        self.reload_accounts();
                        self.say(&a.email, Level::Done, "Signed in again.", "", Fix::None);
                    }
                    Ok(a) => {
                        self.setup = None;
                        self.reload_accounts();
                        if let Some(i) = self.accounts.iter().position(|x| x.id == a.id) {
                            self.acct = i;
                            self.folder = "INBOX".into();
                            self.sync(i);
                        }
                    }
                    Err(e) => {
                        if let Some(email) = self.setup.as_ref().map(|st| st.email.trim().to_string()) {
                            self.done_working(&email);
                        }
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
                Reply::Matched { query, found } if self.sort.waiting.as_ref().is_some_and(|w| w.query == query) => {
                    self.clean_found(&query, found);
                }
                Reply::Unsubscribed { email, result } => self.unsubscribed(&email, result),
                r @ (Reply::BulkProgress { .. } | Reply::BulkDone { .. } | Reply::BulkUndone { .. } | Reply::Matched { .. }) => self.bulk_reply(r),
                Reply::Searched { id, query, hits } => self.found(&id, &query, &hits),
            }
        }
    }

    /// What a search found in one account, for the split that searched for it.
    fn found(&mut self, id: &str, query: &str, hits: &Hits) {
        if query == self.query.trim()
            && let Some(i) = self.accounts.iter().position(|a| a.id == id)
        {
            let n = self.accounts.len();
            let found = self.searched.get_or_insert_with(|| (query.to_string(), vec![Vec::new(); n]));
            if found.0 != query {
                *found = (query.to_string(), vec![Vec::new(); n]);
            }
            found.1.resize(n, Vec::new());
            found.1[i] = hits.clone();
            self.changed();
        }
    }

    /// A conversation's messages, read for the split that has it open.
    fn fill_open(&mut self, ctx: &egui::Context, key: u64, messages: Vec<Opened>) {
        let Some(o) = self.open.as_mut().filter(|o| o.key == key) else { return };
        o.loading = false;
        o.expanded.resize(messages.len(), true);
        o.show_images.resize(messages.len(), false);
        o.quoted.resize(messages.len(), false);
        o.messages = messages;
        for m in &o.messages {
            for (cid, img) in &m.inline {
                let tex = ctx.load_texture(format!("mail:{cid}"), img.clone(), egui::TextureOptions::LINEAR);
                self.pictures.insert(cid.clone(), Some(tex));
            }
        }
    }

    /// Checks for new mail every few minutes (servers with IDLE say so at once too).
    fn tend(&mut self, ctx: &egui::Context) {
        if self.checking {
            return;
        }
        if let Some((key, at)) = self.read_due {
            let left = MarkRead::DELAY - at.elapsed().as_secs_f64();
            if self.selected != Some(key) {
                self.read_due = None;
            } else if left <= 0.0 {
                self.read_due = None;
                if let Some(conv) = self.conv(key).cloned() {
                    self.mark(&conv, "\\Seen", true);
                }
            } else {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
            }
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
        self.tend_composer(ctx);
        match self.start.take() {
            Some(Start::Write(url)) if !self.accounts.is_empty() => {
                let d = mailto_draft(&url, self.me(self.acct));
                self.compose(d, Writing::New);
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
            } else if self.acct < self.caches.len() {
                if self.view == sorting::View::Senders {
                    self.view = sorting::View::Folder;
                }
                // A combined view searches every account; else the open one.
                let which: Vec<usize> = if self.combined.is_some() { (0..self.caches.len()).collect() } else { vec![self.acct] };
                for ai in which {
                    let sorter = self.sorter(ai);
                    self.worker.search(self.accounts[ai].id.clone(), self.caches[ai].clone(), q.clone(), sorter);
                }
            }
        }
    }

    fn keys(&mut self, ctx: &egui::Context) {
        let typing = ctx.memory(|m| m.focused().is_some());
        let shift = ctx.input(|i| i.modifiers.shift);
        let asking = self.prefs.is_some() || self.setup.is_some() || self.remove_ask.is_some();
        let browse = !typing && !asking;
        let hits = self.s.keys.take(ctx, |s| match s {
            Scope::Window => true,
            Scope::Browse => browse,
            Scope::Text => false,
        });
        let writing_here = self.composer.as_ref().is_some_and(|c| c.conv.is_none() && !c.popped);
        for id in hits {
            match id {
                // A reading area has the keyboard: Ctrl+A selects its text.
                "select_all" if reading::has_keys(ctx) => ctx.input_mut(|i| i.events.push(egui::Event::Key { key: egui::Key::A, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::COMMAND })),
                "archive" | "delete" | "move" | "mark_read" | "mark_unread" | "star" | "junk" | "pick" if writing_here || self.bulk.moving => {}
                "select_all" if writing_here => {}
                "next_tab" | "previous_tab" | "close_tab" | "reopen_tab" | "close_pane" | "next_pane" | "previous_pane" if asking => {}
                id if asking && crate::keys::TABS_BY_NUMBER.iter().any(|a| a.id == id) => {}
                id => self.run_action(ctx, id),
            }
        }
        self.pick_keys(ctx, typing);
        if browse && !shift && ctx.input(|i| i.key_pressed(egui::Key::ArrowDown) || i.key_pressed(egui::Key::ArrowUp)) {
            let down = ctx.input(|i| i.key_pressed(egui::Key::ArrowDown));
            self.step_conversation(down);
        }
    }

    /// The next (or previous) conversation in the list, picked on its own.
    fn step_conversation(&mut self, down: bool) {
        let pos = self.selected.and_then(|k| self.convs.iter().position(|c| c.key == k));
        let next = match pos {
            Some(p) if down => (p + 1).min(self.convs.len().saturating_sub(1)),
            Some(p) => p.saturating_sub(1),
            None => 0,
        };
        if let Some(c) = self.convs.get(next) {
            let k = c.key;
            self.clear_picks();
            self.select(Some(k));
        }
    }

    /// Do what an action does: from its keys, a menu or Quick Actions.
    pub(super) fn run_action(&mut self, ctx: &egui::Context, id: &str) {
        let some = !self.accounts.is_empty();
        match id {
            "new_message" if some => {
                let d = Draft { from: self.me(self.acct), ..Default::default() };
                self.compose(d, Writing::New);
            }
            "check_mail" => self.sync_all(),
            "accounts" => self.open_prefs(Page::Accounts),
            "add_account" => self.setup = Some(Setup::new()),
            "remove_account" if some => self.remove_ask = Some(self.acct),
            "quit" => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            "select_all" if !self.convs.is_empty() => self.pick_all(),
            "search" if some => self.find = true,
            "reply" | "reply_all" if self.open.is_some() => self.reply_to(None, id == "reply_all"),
            "forward" if self.open.is_some() => self.forward_msg(None),
            "pick" => {
                if let Some(k) = self.selected {
                    self.pick_toggle(k);
                }
            }
            "move" if self.target_state().is_some() => self.bulk.moving = true,
            "archive" | "delete" | "mark_read" | "mark_unread" | "star" | "junk" => {
                let Some((_, starred)) = self.target_state() else { return };
                let change = match id {
                    "archive" => bulk::Change::Archive,
                    "delete" => bulk::Change::Delete,
                    "mark_read" => bulk::Change::Read(true),
                    "mark_unread" => bulk::Change::Read(false),
                    "star" => bulk::Change::Star(!starred),
                    _ => bulk::Change::Junk(!self.in_junk()),
                };
                self.act(change);
            }
            "next_conversation" | "previous_conversation" => self.step_conversation(id == "next_conversation"),
            "sidebar" => {
                self.s.show_sidebar = !self.s.show_sidebar;
                self.s.save();
            }
            "menu_bar" => self.toggle_menubar(),
            "customize_toolbar" => self.open_prefs(Page::Toolbar),
            "next_tab" => self.go_tab(1),
            "previous_tab" => self.go_tab(-1),
            "close_tab" if self.tabs.len() > 1 => self.close_tab(self.active),
            "close_tab" | "close_pane" => self.close_pane(self.tabs[self.active].focus),
            "reopen_tab" => self.reopen_tab(),
            "split" => {
                if let Some(keys) = self.split_picks() {
                    self.split_convs(&keys);
                }
            }
            "next_pane" => self.step_split(1),
            "previous_pane" => self.step_split(-1),
            "quick_actions" => self.actions_panel = Some(rivet_look::quick::QuickPanel::new()),
            "preferences" => self.open_prefs(Page::Accounts),
            "keyboard_shortcuts" => self.open_prefs(Page::Keyboard),
            "about" => self.open_prefs(Page::About),
            id => {
                if let Some(n) = crate::keys::TABS_BY_NUMBER.iter().position(|a| a.id == id) {
                    self.tab_number(n + 1);
                }
            }
        }
    }

    /// The keys an action has now, as a menu shows them.
    pub(super) fn key_of(&self, a: &rivet_look::keys::Action) -> String {
        self.s.keys.shown(a)
    }

    /// A tooltip's words, with the action's key now after them when it has one.
    pub(super) fn tip(&self, text: &str, a: &rivet_look::keys::Action) -> String {
        match self.s.keys.shown(a) {
            k if k.is_empty() => text.to_string(),
            k => format!("{text} ({k})"),
        }
    }

    /// Quick Actions: every action, with its keys now.
    fn actions_panel(&mut self, ctx: &egui::Context) {
        let Some(mut panel) = self.actions_panel.take() else { return };
        let (sidebar, bar) = (self.s.show_sidebar, self.s.show_menubar);
        let state = |a: &rivet_look::keys::Action| match a.id {
            "sidebar" => Some(sidebar),
            "menu_bar" => Some(bar),
            _ => None,
        };
        let mut leave_out = vec!["quick_actions", "pick", "send", "bold", "italic", "link", "bullets", "numbered", "quote"];
        if self.tabs.len() < 2 {
            leave_out.extend(["next_tab", "previous_tab", "close_tab"]);
            leave_out.extend(crate::keys::TABS_BY_NUMBER.iter().map(|a| a.id));
        }
        if self.splits() < 2 {
            leave_out.extend(["close_pane", "next_pane", "previous_pane"]);
        }
        match rivet_look::keys::quick_actions(ctx, &mut panel, &self.s.keys, &leave_out, state) {
            Some(rivet_look::keys::Quick::Run(id)) => self.run_action(ctx, id),
            Some(rivet_look::keys::Quick::Close) => {}
            None => self.actions_panel = Some(panel),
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
        // Screenshots draw the popped-out composer's window inside the main one.
        ctx.set_embed_viewports(self.checking);
        let c = self.choice();
        self.look.set_fonts(&ctx, "", "", "");
        self.look.frame(&ctx, &c, self.shot.is_none());
        rivet_look::crash::show_unseen(&ctx, &crate::CRASH);
        if !self.checking && !self.drops {
            self.drops = rivet_kit::wldrop::start_for(frame, &ctx);
        }
        let appmenu = self.appmenu.clone();
        appmenu.keys(&ctx);
        appmenu.frame(&ctx, |m| self.menus(m, &ctx));
        self.take_launches(&ctx);
        self.chooser.watch(frame);
        if let Some((want, paths)) = self.chooser.show(&ctx) {
            self.chosen(want, paths);
        }
        self.clock = ctx.input(|i| i.time);
        self.take_replies(&ctx);
        self.tend(&ctx);
        self.split_follow_pointer(&ctx);
        self.refresh_convs();
        self.tend_picks();
        self.keys(&ctx);
        let v = ctx.global_style().visuals.clone();
        let accent = v.selection.bg_fill;
        if self.appmenu.placement(self.s.show_menubar) == rivet_menu::Placement::Bar {
            let bar = egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin::symmetric(6, 2));
            egui::Panel::top("mail-menubar").show_separator_line(false).frame(bar).show(ui, |ui| {
                egui::MenuBar::new().ui(ui, |ui| self.menus(&mut Menus::draw(ui), &ctx));
            });
        }
        rivet_look::toolbar::panel("mail-toolbar", v.panel_fill).show(ui, |ui| self.toolbar(ui, &ctx));
        self.status_bar(ui);
        if !self.accounts.is_empty() {
            let folders_most = folders_most(ui.available_width());
            if self.s.show_sidebar {
                egui::Panel::left("mail-folders").show_separator_line(false).resizable(true).default_size(self.s.sidebar_width).size_range(170.0..=folders_most).frame(sidebar::frame(&v)).show(ui, |ui| self.sidebar(ui));
            }
            if self.view != sorting::View::Senders || self.searched.is_some() {
                let list_most = list_most(ui.available_width());
                egui::Panel::left("mail-list")
                    .show_separator_line(true)
                    .resizable(true)
                    .default_size(self.s.list_width)
                    .size_range(220.0f32.min(list_most)..=list_most)
                    .frame(egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin { left: 0, right: 6, top: 4, bottom: 6 }))
                    .show(ui, |ui| self.list(ui));
                // Added after the list, so the tab strip starts where it ends.
                if self.tabs.len() > 1 {
                    self.tab_bar(ui, &v, accent);
                }
            }
        }
        self.reading_area(ui, &v, accent);
        self.toast_ui(&ctx);
        for (t, i) in self.all_panes() {
            self.with_pane(t, i, |a| a.composer_window(&ctx, accent));
        }
        self.setup_window(&ctx);
        self.prefs_window(&ctx);
        self.remove_window(&ctx);
        self.move_window(&ctx);
        self.actions_panel(&ctx);
        if let Some(shot) = self.shot.as_mut() {
            shot.step(&ctx);
        }
    }

    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        if let Some(shot) = &self.shot {
            rivet_kit::scripted_click("RIVET_MAIL", shot.frames(), raw);
            if shot.frames() >= 30
                && let Some((x, y)) = std::env::var("RIVET_MAIL_HOVER").ok().and_then(|v| v.split_once(',').and_then(|(a, b)| Some((a.trim().parse().ok()?, b.trim().parse().ok()?))))
            {
                raw.events.push(egui::Event::PointerMoved(egui::pos2(x, y)));
            }
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        for w in &self.watchers {
            w.store(true, Ordering::Relaxed);
        }
        if let Some(a) = self.accounts.get(self.acct) {
            self.s.last = format!("{}:{}", a.id, self.folder);
        }
        // What's being written, and messages still waiting out Undo, are kept as drafts.
        if !self.checking {
            self.leave_all_composers();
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
                    composer::attach_file(c, &p);
                }
            }
            Want::SignaturePicture => {
                if let Some(p) = paths.first() {
                    self.signature_picture_chosen(p);
                }
            }
            Want::SignatureHtml => {
                if let Some(p) = paths.first() {
                    self.signature_html_chosen(p);
                }
            }
            Want::Save(m, a) => {
                let (Some(p), Some(open)) = (paths.first(), self.open.as_ref()) else { return };
                if let Some(att) = open.messages.get(m).and_then(|o| o.msg.attachments.get(a)) {
                    let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    match std::fs::write(p, &att.data) {
                        Ok(()) => self.say("", Level::Done, format!("Saved {name}."), "", Fix::None),
                        Err(e) => self.say("", Level::Problem, format!("Couldn't save {name}. Choose another folder and try again."), e.to_string(), Fix::None),
                    }
                }
            }
        }
    }

    /// A toolbar button: its icon from the icon theme, else `glyph`, else `fallback` as text.
    fn tool(&mut self, ui: &mut egui::Ui, icon: &str, glyph: Option<Glyph>, fallback: &str, tip: &str, enabled: bool) -> bool {
        let tex = self.icon(ui.ctx(), icon);
        let shown = match (tex.as_ref(), glyph) {
            (Some(t), _) => Icon::Texture(t),
            (None, Some(g)) => Icon::Glyph(g),
            (None, None) => Icon::None,
        };
        rivet_look::toolbar::icon_button(ui, shown, fallback, tip, enabled, false, true, rivet_look::toolbar::BUTTON).clicked()
    }

    /// Draws the toolbar from the arranged layout, the flexible spaces sharing the free width.
    fn toolbar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let layout = self.s.toolbar.clone();
        let bg = ui.interact(ui.max_rect(), egui::Id::unique("mail-toolbar-bg"), Sense::click()).role(egui::accesskit::Role::Toolbar, "Toolbar");
        rivet_menu::context(&bg, |m| {
            if m.item("Customize Toolbar…", "", true) {
                self.open_prefs(Page::Toolbar);
            }
            if m.item("Reset Toolbar", "", true) {
                self.s.toolbar = Tool::default_layout();
                self.s.save();
            }
        });
        let width = |t: Tool| match t {
            _ if self.hidden(t) => 0.0,
            Tool::Flex => 0.0,
            Tool::Gap => rivet_look::toolbar::GROUP_GAP + 4.0,
            Tool::Search => SEARCH_WIDTH + 2.0 * SEARCH_PAD + 10.0,
            _ => rivet_look::toolbar::BUTTON.x + 2.0,
        };
        let widths: Vec<(Tool, f32)> = layout.iter().map(|t| (*t, width(*t))).collect();
        let (first, last) = (layout.first().copied(), layout.last().copied());
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let mut gap = false;
            let width = |t: Tool| widths.iter().find(|w| w.0 == t).map_or(0.0, |w| w.1);
            rivet_look::toolbar::flex_row(
                ui,
                &layout,
                |t| t == Tool::Flex,
                width,
                14.0,
                |ui, t, w| match t {
                    Tool::Flex => {
                        ui.add_space(w);
                        gap = false;
                    }
                    Tool::Search => {
                        // A little room on each side sets the field apart from the buttons.
                        let pad = |ui: &mut egui::Ui, end: Option<Tool>| {
                            if end != Some(Tool::Search) {
                                ui.add_space(SEARCH_PAD);
                            }
                        };
                        let rtl = ui.layout().prefer_right_to_left();
                        pad(ui, if rtl { last } else { first });
                        self.search_field(ui);
                        pad(ui, if rtl { first } else { last });
                        gap = true;
                    }
                    _ => self.tool_item(ui, t, &mut gap, ctx),
                },
            );
        });
    }

    /// The search field: the search box the apps share, raised as Rivet Files' location bar is.
    fn search_field(&mut self, ui: &mut egui::Ui) {
        let enabled = !self.accounts.is_empty();
        let tex = self.icon(ui.ctx(), "edit-find-symbolic");
        let hits = if enabled { self.search_suggestions() } else { Vec::new() };
        let out = rivet_look::search::SearchBox::new(&mut self.query, "mail-search", "Search mail, or from: is:unread…").width(SEARCH_WIDTH + 8.0).icon(tex.as_ref()).enabled(enabled).results(!hits.is_empty(), false).focus(self.bulk.focus_search || std::mem::take(&mut self.find)).show(ui);
        self.suggest_popup(&out, &hits);
    }

    /// One toolbar item. Buttons for a conversation show only while one is open, and a gap
    /// only after a button, so hidden buttons leave no space behind.
    fn tool_item(&mut self, ui: &mut egui::Ui, t: Tool, gap: &mut bool, ctx: &egui::Context) {
        let some = !self.accounts.is_empty();
        let state = self.target_state();
        let icon = |t: Tool| t.icon().unwrap_or("");
        match t {
            Tool::Search | Tool::Flex => return,
            Tool::Gap => {
                if *gap {
                    ui.add_space(rivet_look::toolbar::GROUP_GAP + 4.0);
                    *gap = false;
                }
                return;
            }
            Tool::Menu => {
                // With the menu bar or the panel's App Menu showing the menus, the button is left out.
                if self.appmenu.placement(self.s.show_menubar) != rivet_menu::Placement::Hamburger {
                    return;
                }
                rivet_menu::hamburger(ui, "Menu", |m| self.menus(m, ctx));
            }
            Tool::Write => {
                if self.tool(ui, icon(t), Some(Glyph::Add), "", &self.tip("Write a Message", &crate::keys::NEW_MESSAGE), some) {
                    let d = Draft { from: self.me(self.acct), ..Default::default() };
                    self.compose(d, Writing::New);
                }
            }
            Tool::Refresh => {
                if self.tool(ui, icon(t), Some(Glyph::Refresh), "", &self.tip("Check for New Mail", &crate::keys::CHECK_MAIL), some) {
                    for i in 0..self.accounts.len() {
                        self.sync(i);
                    }
                }
            }
            _ if self.hidden(t) => return,
            Tool::Delete => {
                if self.tool(ui, icon(t), Some(Glyph::Trash), "", &self.tip("Delete", &crate::keys::DELETE), state.is_some()) {
                    self.act(bulk::Change::Delete);
                }
            }
            Tool::Archive => {
                if self.tool(ui, icon(t), Some(Glyph::Down), "", &self.tip("Archive", &crate::keys::ARCHIVE), state.is_some()) {
                    self.act(bulk::Change::Archive);
                }
            }
            Tool::Move => {
                if self.tool(ui, icon(t), Some(Glyph::Open), "", &self.tip("Move To", &crate::keys::MOVE), state.is_some()) {
                    self.bulk.moving = true;
                }
            }
            Tool::Junk => {
                let junk = self.in_junk();
                if self.tool(ui, icon(t), Some(Glyph::Info), "", &self.tip(if junk { "Not Junk" } else { "Junk" }, &crate::keys::JUNK), state.is_some()) {
                    self.act(bulk::Change::Junk(!junk));
                }
            }
            Tool::Star | Tool::Read => {
                let Some((unread, starred)) = state else { return };
                if t == Tool::Star {
                    if self.tool(ui, icon(t), None, "⚑", &self.tip(if starred { "Unstar" } else { "Star" }, &crate::keys::STAR), true) {
                        self.act(bulk::Change::Star(!starred));
                    }
                } else if self.tool(ui, icon(t), None, "✉", &if unread { self.tip("Mark as Read", &crate::keys::MARK_READ) } else { self.tip("Mark as Unread", &crate::keys::MARK_UNREAD) }, true) {
                    self.act(bulk::Change::Read(unread));
                }
            }
            Tool::Forward => {
                if self.tool(ui, icon(t), Some(Glyph::Forward), "", &self.tip("Forward", &crate::keys::FORWARD), true) {
                    self.forward_msg(None);
                }
            }
            Tool::ReplyAll => {
                if self.tool(ui, icon(t), Some(Glyph::Back), "", &self.tip("Reply to All", &crate::keys::REPLY_ALL), true) {
                    self.reply_to(None, true);
                }
            }
            Tool::Reply => {
                if self.tool(ui, icon(t), Some(Glyph::Back), "", &self.tip("Reply", &crate::keys::REPLY), true) {
                    self.reply_to(None, false);
                }
            }
        }
        *gap = true;
    }

    /// Whether a button is left off the toolbar for now: those for a conversation while none
    /// is open, and Archive in a folder it can't archive from.
    /// Whether a conversation is shown: open, and not covered by a new message being written.
    fn reading(&self) -> bool {
        self.open.is_some() && !self.composer.as_ref().is_some_and(|c| c.conv.is_none() && !c.popped)
    }

    fn hidden(&self, t: Tool) -> bool {
        let reading = self.reading();
        match t {
            Tool::Search | Tool::Flex | Tool::Gap | Tool::Menu | Tool::Write | Tool::Refresh => false,
            Tool::Reply | Tool::ReplyAll | Tool::Forward if self.many() => true,
            _ if !reading && !self.many() => true,
            Tool::Archive => {
                let role = self.caches.get(self.acct).and_then(|c| c.find(&self.folder).map(|i| c.folders[i].folder.role));
                matches!(role, Some(Role::Archive | Role::Trash | Role::Sent | Role::Drafts))
            }
            _ => false,
        }
    }

    /// The menus, written once: drawn by the toolbar's menu button, as the menu bar, or on Rivet
    /// Shell's panel. Buttons and menu items are Title Case, 1 to 3 words.
    fn menus(&mut self, m: &mut Menus, ctx: &egui::Context) {
        use crate::keys;
        let some = !self.accounts.is_empty();
        let reading = self.reading();
        let one = reading && !self.many();
        let state = self.target_state();
        let map = self.s.keys.clone();
        let mut asked: Vec<&'static str> = Vec::new();
        let mut run = |m: &mut Menus, a: &rivet_look::keys::Action, on: bool, check: Option<bool>| {
            let picked = match check {
                Some(c) => m.action_check(&map, a, c),
                None => m.action(&map, a, on),
            };
            if picked {
                asked.push(a.id);
            }
        };
        m.menu("File", |m| {
            run(m, &keys::NEW_MESSAGE, some, None);
            run(m, &keys::CHECK_MAIL, some, None);
            m.separator();
            run(m, &keys::CLOSE_TAB, self.tabs.len() > 1, None);
            run(m, &keys::REOPEN_TAB, !self.closed.is_empty(), None);
            m.separator();
            run(m, &keys::ACCOUNTS, true, None);
            run(m, &keys::ADD_ACCOUNT, true, None);
            run(m, &keys::REMOVE_ACCOUNT, some, None);
            m.separator();
            run(m, &keys::QUIT, true, None);
        });
        m.menu("Edit", |m| {
            run(m, &keys::SELECT_ALL, !self.convs.is_empty(), None);
            run(m, &keys::SEARCH, some, None);
            m.separator();
            run(m, &keys::PREFERENCES, true, None);
        });
        m.menu("View", |m| {
            run(m, &keys::SIDEBAR, true, Some(self.s.show_sidebar));
            // On the panel the window has no bar to show, so the item is left off there.
            if !m.recording() {
                run(m, &keys::MENU_BAR, true, Some(self.s.show_menubar));
            }
            run(m, &keys::CUSTOMIZE_TOOLBAR, true, None);
            m.separator();
            let splits = self.splits() > 1;
            run(m, &keys::SPLIT, self.split_picks().is_some(), None);
            run(m, &keys::CLOSE_PANE, splits, None);
            run(m, &keys::NEXT_PANE, splits, None);
            run(m, &keys::PREVIOUS_PANE, splits, None);
            m.separator();
            let tabs = self.tabs.len() > 1;
            run(m, &keys::NEXT_TAB, tabs, None);
            run(m, &keys::PREVIOUS_TAB, tabs, None);
        });
        m.menu("Message", |m| {
            run(m, &keys::NEW_MESSAGE, some, None);
            run(m, &keys::REPLY, one, None);
            run(m, &keys::REPLY_ALL, one, None);
            run(m, &keys::FORWARD, one, None);
            m.separator();
            let any = state.is_some();
            run(m, &keys::ARCHIVE, any, None);
            run(m, &keys::DELETE, any, None);
            let folders = if any { self.move_folders() } else { Vec::new() };
            if folders.is_empty() {
                m.item("Move To", &map.shown(&keys::MOVE), false);
            } else {
                m.menu("Move To", |m| {
                    for (name, shown) in &folders {
                        if m.item(shown, "", true) {
                            self.act(bulk::Change::Move(name.clone()));
                        }
                    }
                    m.separator();
                    run(m, &keys::MOVE.titled("Choose Folder…"), true, None);
                });
            }
            m.separator();
            let starred = state.is_some_and(|(_, s)| s);
            run(m, &keys::MARK_READ, any, None);
            run(m, &keys::MARK_UNREAD, any, None);
            run(m, &keys::STAR.titled(if starred { "Unstar" } else { "Star" }), any, None);
            run(m, &keys::JUNK.titled(if self.in_junk() { "Not Junk" } else { "Junk" }), any, None);
        });
        m.menu("Help", |m| {
            run(m, &keys::QUICK_ACTIONS, true, None);
            run(m, &keys::KEYBOARD_SHORTCUTS, true, None);
            run(m, &keys::ABOUT, true, None);
        });
        for id in asked {
            self.run_action(ctx, id);
        }
    }

    fn sync_all(&mut self) {
        for i in 0..self.accounts.len() {
            self.sync(i);
        }
    }

    fn toggle_menubar(&mut self) {
        self.s.show_menubar = !self.s.show_menubar;
        self.s.menubar_chosen = true;
        self.s.save();
    }

    /// What a later launch handed over: a mailto: to write to, a message to open or words to
    /// search for; the window comes to the front either way. A tool's change only rereads.
    fn take_launches(&mut self, ctx: &egui::Context) {
        let Some(rx) = self.inbox.as_ref() else { return };
        let mut came = Vec::new();
        while let Ok(m) = rx.try_recv() {
            came.push(m);
        }
        for m in came {
            // An AI assistant's tool changed an account's kept mail: read it again, and take
            // the change and any new draft to the server now.
            if let Some(id) = m.get(crate::mcp::CHANGED) {
                if let Some(i) = self.accounts.iter().position(|a| a.id == id) {
                    self.worker.reload(id.to_string());
                    self.push(i);
                    self.drafts_soon(i, true);
                }
                continue;
            }
            if let Some(start) = Start::from_args(&m.args()) {
                self.start = Some(start);
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
    }

    fn list(&mut self, ui: &mut egui::Ui) {
        let keymap = self.s.keys.clone();
        let v = ui.visuals().clone();
        let fname = match (self.combined, self.view) {
            (Some(c), _) => c.label().to_string(),
            (None, sorting::View::Kind(rivet_mailbox::sort::Kind::Promotion)) => "Promotions".to_string(),
            (None, sorting::View::Kind(_)) => "Newsletters".to_string(),
            _ => self.caches.get(self.acct).and_then(|c| c.find(&self.folder).map(|i| c.folders[i].folder.shown())).unwrap_or_else(|| "Inbox".into()),
        };
        let title = match &self.searched {
            Some((q, _)) => format!("Search: {q}"),
            None => fname.clone(),
        };
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.add_space(12.0);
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
        self.filter_chips(ui);
        self.matching_bar(ui);
        if self.convs.is_empty() {
            ui.add_space(30.0);
            ui.vertical_centered(|ui| {
                let text = match &self.searched {
                    Some((q, _)) => format!("Nothing in your mail matches “{q}”."),
                    None if self.caches.get(self.acct).is_some_and(|c| c.folders.is_empty()) => "Your mail shows here once it's brought down.".into(),
                    None if matches!(self.view, sorting::View::Kind(_)) => format!("{fname} from your inbox show here."),
                    None => format!("No conversations in {fname}."),
                };
                ui.label(egui::RichText::new(text).color(v.weak_text_color()));
            });
            return;
        }
        let retro = rivet_look::style::retro(ui.ctx());
        let selected = self.selected;
        let many = self.many();
        let picked: HashSet<u64> = self.bulk.picks.keys.iter().copied().collect();
        let picking = !picked.is_empty();
        let folders = self.move_folders();
        let in_junk = self.in_junk();
        let mut clicked = None;
        let mut doubled = None;
        let mut in_tab = None;
        let mut boxed = None;
        let mut menu_for = None;
        let mut chosen = None;
        let mut menu_tab = None;
        let mut menu_split = None;
        let split_picks = self.split_picks().is_some();
        let room = self.splits() < tabs::MOST;
        let before = self.menu_before;
        let compact = self.s.compact;
        let pictures = self.s.sender_pictures;
        let row_h = if compact { 54.0 } else { 74.0 };
        let dots: Vec<Option<Color32>> = self.accounts.iter().map(|a| self.combined.map(|_| side::account_color(&a.email))).collect();
        let n = self.convs.len();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show_rows(ui, row_h, n, |ui, range| {
            for k in range {
                let c = &self.convs[k];
                let (full, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), row_h - 2.0), Sense::click());
                let r = full.with_min_x(full.left() + 6.0);
                let p = ui.painter_at(full.expand(4.0));
                let sel = if many { picked.contains(&c.key) } else { selected == Some(c.key) };
                // The box to pick the row with has one hit area, the picture's size, every frame,
                // so hovering it never takes the row's hover away and a click on it never opens.
                let radius = if compact { 15.0 } else { 17.0 };
                let box_at = egui::pos2(r.left() + if pictures { 10.0 + radius } else { 20.0 }, r.top() + if pictures { 27.0 } else { r.height() / 2.0 });
                let b = ui.interact(Rect::from_center_size(box_at, Vec2::splat(2.0 * radius)), ui.scope_id().with(("mail-pick", c.key)), Sense::click());
                let hovered = resp.hovered() || b.hovered();
                let ink = if sel {
                    rivet_look::theme::paint_selected(&p, r, corner(retro, r_md()), &v, v.panel_fill, false)
                } else {
                    if hovered {
                        p.rect_filled(r, corner(retro, r_md()), rivet_look::list::hover_fill(&v, v.panel_fill));
                    }
                    v.text_color()
                };
                let weak = if sel { ink.gamma_multiply(0.75) } else { v.weak_text_color() };
                let mut left = r.left() + 12.0;
                // A box to pick the row with: on its picture, else at its start, while the row is
                // hovered or something is picked.
                let show_box = picking || hovered;
                if !pictures {
                    left += 22.0;
                }
                if b.clicked() {
                    boxed = Some((c.key, ui.input(|i| i.modifiers.shift)));
                }
                if show_box {
                    let tip = b.clone().on_hover_text(if picked.contains(&c.key) { "Deselect" } else { "Select" });
                    bulk::paint_box(&p, box_at, picked.contains(&c.key), tip.hovered(), &v);
                } else if pictures {
                    avatar(&p, &v, box_at, radius, &c.sender);
                }
                if pictures {
                    left += 2.0 * radius + 8.0;
                }
                let date = when(c.latest);
                let dg = p.layout_no_wrap(date.clone(), ui_font(12.0), weak);
                p.galley(egui::pos2(r.right() - 8.0 - dg.size().x, r.top() + 9.0), dg.clone(), weak);
                // In a combined view each conversation shows its account's dot.
                let dot = if let Some(color) = dots.get(c.acct).copied().flatten() {
                    side::paint_dot(&p, egui::pos2(r.right() - 16.0 - dg.size().x, r.top() + 9.0 + dg.size().y / 2.0), color);
                    12.0
                } else {
                    0.0
                };
                let mut people = c.people.clone();
                if c.items.len() > 1 {
                    people = format!("{people}  {}", c.items.len());
                }
                let width = r.right() - left - dg.size().x - 16.0 - dot;
                // Unread: sender and subject in the heaviest face; read: a medium sender, a regular subject.
                let unread = c.unread > 0;
                let strong = if unread { ink } else { ink.gamma_multiply(0.92) };
                let g = one_line(&p, &people, ui_font_weight(14.0, if unread { Weight::ExtraBold } else { Weight::Medium }), strong, width);
                p.galley(egui::pos2(left, r.top() + 8.0), g, strong);
                let mut badges = 0.0;
                for (on, icon) in [(c.flagged, "mail-mark-important-symbolic"), (c.attachments, "mail-attachment-symbolic")] {
                    if on && let Some(tex) = self.icons.symbolic(ui.ctx(), icon, 32) {
                        badges += 18.0;
                        paint_tex(&p, &tex, Rect::from_center_size(egui::pos2(r.right() - badges, r.top() + 37.0), Vec2::splat(14.0)), if icon.contains("important") { rivet_look::theme::status(ui.ctx()).warning } else { weak });
                    }
                }
                let g = one_line(&p, if c.subject.is_empty() { "(No subject)" } else { &c.subject }, if unread { ui_font_weight(13.5, Weight::ExtraBold) } else { ui_font(13.5) }, ink, r.right() - left - 12.0 - badges);
                p.galley(egui::pos2(left, r.top() + 29.0), g, ink);
                if !compact {
                    let g = one_line(&p, &c.preview, ui_font(12.5), weak, r.right() - left - 10.0);
                    p.galley(egui::pos2(left, r.top() + 50.0), g, weak);
                }
                let label = format!("{}{}, {}, {}", if c.unread > 0 { "Unread, " } else { "" }, c.people, c.subject, date);
                let key = c.key;
                let resp = resp.role(egui::accesskit::Role::ListItem, label).selected(sel);
                if resp.double_clicked() {
                    doubled = Some(key);
                } else if resp.clicked() {
                    clicked = Some((key, ui.input(|i| i.modifiers)));
                }
                if resp.middle_clicked() {
                    in_tab = Some(key);
                }
                let for_picks = many && picked.contains(&key);
                for r in [&resp, &b] {
                    if r.secondary_clicked() && !for_picks {
                        menu_for = Some(key);
                    }
                    rivet_menu::context(r, |m| {
                        if m.item("Open in New Tab", "", !for_picks) {
                            menu_tab = Some(key);
                        }
                        let split = if for_picks { split_picks } else { room && before.is_some_and(|b| b != key) };
                        if m.item("Split", "", split) {
                            menu_split = Some((key, for_picks));
                        }
                        m.separator();
                        bulk::row_menu(m, &keymap, &folders, in_junk, &mut chosen)
                    });
                }
            }
        });
        if let Some(k) = menu_for {
            self.menu_before = self.selected.filter(|_| self.open.is_some());
            self.clear_picks();
            self.select(Some(k));
        }
        if let Some(k) = in_tab {
            self.conv_in_tab(k, false);
        }
        if let Some(k) = menu_tab {
            let before = self.menu_before.take();
            self.double_clicked(k, before);
        }
        match menu_split {
            Some((_, true)) => {
                if let Some(keys) = self.split_picks() {
                    self.split_convs(&keys);
                }
            }
            Some((k, false)) => {
                let before = self.menu_before.take();
                self.split_beside(before, k);
            }
            None => {}
        }
        if let Some((k, shift)) = boxed {
            self.pick_box(k, shift);
        } else if let Some(k) = doubled {
            let before = self.click_before.take().filter(|(c, _)| *c == k).and_then(|(_, b)| b);
            self.double_clicked(k, before);
        } else if let Some((k, mods)) = clicked {
            if mods.is_none() {
                self.click_before = Some((k, self.selected.filter(|_| self.open.is_some())));
            }
            self.row_click(k, mods);
        }
        if let Some(c) = chosen {
            self.act(c);
        }
    }

    fn no_accounts(&mut self, ui: &mut egui::Ui) {
        let icon = self.icon(ui.ctx(), "mail-unread-symbolic");
        if rivet_look::empty::page(ui, icon.as_ref(), "No accounts yet", "Add an account to read and send your mail here.", "Add Account") {
            self.setup = Some(Setup::new());
        }
    }

    /// The open conversation; in one of several panes (`head`) its subject is the pane's header.
    fn conversation(&mut self, ui: &mut egui::Ui, accent: Color32, head: bool) {
        let v = ui.visuals().clone();
        let Some(key) = self.selected else {
            ui.add_space(ui.available_height() * 0.4);
            ui.vertical_centered(|ui| ui.label(egui::RichText::new("Choose a conversation to read it.").color(v.weak_text_color())));
            return;
        };
        let subject = self.conv(key).map(|c| c.subject.clone()).unwrap_or_default();
        let ai = self.open_acct();
        let sorter = self.sorter(ai);
        // Taken out while it's drawn, so the composer under it can be drawn too.
        let Some(mut open) = self.open.take() else { return };
        if open.key != key || open.loading {
            if open.loading {
                ui.label(egui::RichText::new("Opening…").color(v.weak_text_color()));
            }
            self.open = Some(open);
            return;
        }
        let ctx = ui.ctx().clone();
        let lines: Vec<Option<sorting::Line>> = open.messages.iter().map(|m| sorting::line_of(&sorter, &m.msg)).collect();
        let menu_open = self.sort.menu_open;
        let mut line_act: Option<sorting::LineAct> = None;
        let tex_reply = self.icon(&ctx, "mail-reply-sender-symbolic");
        let tex_all = self.icon(&ctx, "mail-reply-all-symbolic");
        let mut act: Option<(usize, Act)> = None;
        let keymap = self.s.keys.clone();
        let mut undo: Option<String> = None;
        let inline_here = self.composer.as_ref().is_some_and(|c| c.conv == Some(key));
        let popped_here = self.composer.as_ref().is_some_and(|c| c.conv == Some(key) && c.popped);
        let mut want_pictures: Vec<String> = Vec::new();
        let written = match self.s.pictures {
            Pictures::Known => self.caches.get(ai).map(|c| people_written_to(c, self.accounts.get(ai).map(|a| a.email.as_str()).unwrap_or(""))).unwrap_or_default(),
            _ => HashSet::new(),
        };
        let mut save: Option<(usize, usize)> = None;
        let mut open_file: Option<(usize, usize)> = None;
        let retro = rivet_look::style::retro(ui.ctx());
        let mut original: Option<usize> = None;
        // A reply is written under the message it answers, the newest when it isn't found.
        let writing_inline = inline_here && !popped_here;
        let under = self.composer.as_ref().filter(|_| writing_inline).map(|c| reply_place(&open.messages, &c.draft));
        // Where the conversation was read to when the reply opened, to go back to when it closes.
        let mut scroll = egui::ScrollArea::vertical().id_salt(("conversation", key)).auto_shrink([false, false]);
        if writing_inline {
            if self.scroll_back.is_none_or(|(k, _)| k != key) {
                self.scroll_back = Some((key, self.conv_offset));
            }
        } else if let Some((k, offset)) = self.scroll_back.take()
            && k == key
            && self.composer.is_none()
        {
            scroll = scroll.vertical_scroll_offset(offset);
        }
        let shown = scroll.show(ui, |ui| {
            // Retro's hard shadows fall right and down, so the cards leave room for them.
            ui.set_max_width(ui.available_width().min(860.0) - if retro { 5.0 } else { 0.0 });
            if !head {
                ui.add(egui::Label::new(egui::RichText::new(if subject.is_empty() { "(No subject)" } else { &subject }).font(ui_font(21.0)).color(v.strong_text_color())).wrap());
                ui.add_space(10.0);
            }
            for (mi, m) in open.messages.iter().enumerate() {
                let expanded = open.expanded.get(mi).copied().unwrap_or(true);
                // Retro: a sticker, outlined in ink with a hard shadow.
                let frame = ink::framed(egui::Frame::NONE.fill(v.panel_fill).corner_radius(r_md()).stroke(v.widgets.noninteractive.bg_stroke), &v);
                let card = frame.inner_margin(egui::Margin::symmetric(16, 12)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let from = m.msg.from.first().cloned().unwrap_or_default();
                    let html = m.msg.html.is_some();
                    let mut actions_left = f32::INFINITY;
                    // A narrow column puts the date and the buttons on a line of their own, under
                    // the names, so nothing is drawn over the sender.
                    let narrow = ui.available_width() < 480.0;
                    let date = m.msg.date.map(|d| d.with_timezone(&Local).format("%a %b %-d, %H:%M").to_string()).unwrap_or_default();
                    let actions = |ui: &mut egui::Ui, act: &mut Option<(usize, Act)>| {
                        // Each open message has Reply and Reply to All, and the rest in its menu.
                        if expanded {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            let small = Vec2::new(28.0, 26.0);
                            rivet_look::toolbar::icon_menu_button(ui, Glyph::More, "", "More", true, |ui| message_menu(&mut Menus::popup(ui), &keymap, mi, html, act));
                            if rivet_look::toolbar::icon_button(ui, icon_or(tex_all.as_ref(), Glyph::Back), "", "Reply to All", true, false, true, small).clicked() {
                                *act = Some((mi, Act::ReplyAll));
                            }
                            if rivet_look::toolbar::icon_button(ui, icon_or(tex_reply.as_ref(), Glyph::Back), "", "Reply", true, false, true, small).clicked() {
                                *act = Some((mi, Act::Reply));
                            }
                            ui.add_space(6.0);
                        }
                        ui.add(egui::Label::new(egui::RichText::new(&date).size(12.5).color(v.weak_text_color())).selectable(expanded));
                    };
                    // The header folds and opens the message. It takes clicks under what's drawn on
                    // it, so an open message's names and addresses can be selected and copied.
                    let head = ui.scope_builder(egui::UiBuilder::new().id_salt(("head", mi)).sense(Sense::click()), |ui| {
                        ui.horizontal_top(|ui| {
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
                            avatar(ui.painter(), &v, r.center(), 17.0, &from);
                            let right = if narrow { 0.0 } else { (if expanded { 126.0 } else { 0.0 }) + ui.painter().layout_no_wrap(date.clone(), ui_font(12.5), v.weak_text_color()).size().x + 16.0 };
                            let names = (ui.available_width() - right).max(60.0);
                            ui.allocate_ui_with_layout(Vec2::new(names, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                                ui.set_max_width(names);
                                ui.horizontal(|ui| {
                                    ui.add(egui::Label::new(egui::RichText::new(from.shown()).strong().color(v.strong_text_color())).selectable(expanded).truncate());
                                    if !from.name.is_empty() {
                                        ui.add(egui::Label::new(egui::RichText::new(&from.email).size(12.5).color(v.weak_text_color())).selectable(expanded).truncate());
                                    }
                                });
                                if expanded {
                                    let mut to: Vec<String> = m.msg.to.iter().map(|a| a.shown().to_string()).collect();
                                    to.extend(m.msg.cc.iter().map(|a| a.shown().to_string()));
                                    ui.add(egui::Label::new(egui::RichText::new(format!("To {}", to.join(", "))).size(12.5).color(v.weak_text_color())).truncate());
                                    if let Some(Some(l)) = lines.get(mi) {
                                        ui.add_space(2.0);
                                        sorting::line_ui(ui, l, mi, menu_open, &mut line_act);
                                    }
                                } else {
                                    ui.add(egui::Label::new(egui::RichText::new(m.msg.preview(140)).size(12.5).color(v.weak_text_color())).selectable(false).truncate());
                                }
                            });
                            if !narrow {
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                                    actions(ui, &mut act);
                                    actions_left = ui.min_rect().left();
                                });
                            }
                        })
                    });
                    if narrow {
                        ui.horizontal(|ui| {
                            ui.add_space(42.0);
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| actions(ui, &mut act));
                        });
                    }
                    let head_resp = head.response;
                    rivet_menu::context(&head_resp, |m| message_menu(m, &keymap, mi, html, &mut act));
                    // Not where its buttons are.
                    let toggled = head_resp.clicked() && head_resp.interact_pointer_pos().is_some_and(|p| p.x < actions_left);
                    if !expanded {
                        return toggled;
                    }
                    ui.add_space(8.0);
                    let show = open.show_images.get(mi).copied().unwrap_or(false);
                    // Known senders are people this account has sent mail to, from the Sent folder kept here.
                    let allow = matches!(self.s.pictures, Pictures::Always) || written.contains(&from.email.trim().to_ascii_lowercase());
                    if allow && !show && m.doc.has_remote_images() {
                        want_pictures.push(mi.to_string());
                    }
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
                    let mut quoted = open.quoted.get(mi).copied().unwrap_or(false);
                    reading::area(ui, ("mail-body", key, mi), |ui| draw_doc(ui, &m.doc, &self.pictures, show, accent, &mut quoted));
                    if let Some(q) = open.quoted.get_mut(mi) {
                        *q = quoted;
                    }
                    let files: Vec<(usize, &Attachment)> = m.msg.attachments.iter().enumerate().filter(|(_, a)| !(a.inline && !a.cid.is_empty() && a.mime.starts_with("image/"))).collect();
                    if !files.is_empty() {
                        ui.add_space(10.0);
                        ui.horizontal_wrapped(|ui| {
                            for (ai, a) in files {
                                let b = widgets::symbol_button(ui, &mut self.icons, "mail-attachment-symbolic", &format!("📎 {}  {}", a.name, size_text(a.data.len())), &format!("{}  {}", a.name, size_text(a.data.len()))).on_hover_text("Open it, or right-click to save it");
                                if b.clicked() {
                                    open_file = Some((mi, ai));
                                }
                                rivet_menu::context(&b, |m| {
                                    if m.item("Open", "", true) {
                                        open_file = Some((mi, ai));
                                    }
                                    if m.item("Save As…", "", true) {
                                        save = Some((mi, ai));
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
                // A reply or forward is written here, under the message it answers.
                if under == Some(mi) {
                    self.composer_ui(ui, accent, Place::Inline);
                    ui.add_space(10.0);
                }
            }
            if popped_here {
                ui.label(egui::RichText::new("The reply is open in its own window.").size(12.5).color(v.weak_text_color()));
            } else if !writing_inline && !open.messages.is_empty() {
                let last = open.messages.len() - 1;
                // A reply on its way: Undo while it waits, then a word until it's gone.
                for o in self.outgoing.iter().filter(|o| o.conv == Some(key)) {
                    let frame = egui::Frame::NONE.fill(v.widgets.inactive.weak_bg_fill).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(14, 8));
                    frame.show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let left = (o.due - self.clock).ceil().max(0.0) as u32;
                            let who = composer::who_to(&o.draft);
                            if o.handed || left == 0 {
                                widgets::spinner(ui);
                                ui.label(format!("Sending to {who}…"));
                            } else {
                                ui.label(format!("Sending to {who} in {left} s"));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.button("Undo").on_hover_text("Bring the message back to change it").clicked() {
                                        undo = self.accounts.get(o.acct).map(|a| a.email.clone());
                                    }
                                });
                            }
                        });
                    });
                    ui.add_space(10.0);
                }
                // Typing here starts a reply to the newest message.
                let to = open.messages[last].msg.from.first().map(|a| a.shown().to_string()).unwrap_or_default();
                let tex_all = self.icons.symbolic(ui.ctx(), "mail-reply-all-symbolic", 32);
                let tex_fwd = self.icons.symbolic(ui.ctx(), "mail-forward-symbolic", 32);
                let tex_reply = self.icons.symbolic(ui.ctx(), "mail-reply-sender-symbolic", 32);
                let frame = ink::framed(egui::Frame::NONE.fill(v.panel_fill).corner_radius(r_md()).stroke(v.widgets.noninteractive.bg_stroke).inner_margin(egui::Margin { left: 14, right: 8, top: 6, bottom: 6 }), &v);
                frame.show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let small = Vec2::splat(28.0);
                        let w = ui.available_width() - 3.0 * (small.x + ui.spacing().item_spacing.x);
                        let hint = if to.is_empty() { "Reply".to_string() } else { format!("Reply to {to}") };
                        ui.add(egui::TextEdit::singleline(&mut self.quick).frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(0, 5))).desired_width(w).hint_text(hint)).accessible_name("Reply");
                        if rivet_look::toolbar::icon_button(ui, icon_or(tex_reply.as_ref(), Glyph::Back), "", &self.tip("Reply", &crate::keys::REPLY), true, false, true, small).clicked() {
                            act = Some((last, Act::Reply));
                        }
                        if rivet_look::toolbar::icon_button(ui, icon_or(tex_all.as_ref(), Glyph::Back), "", &self.tip("Reply to All", &crate::keys::REPLY_ALL), true, false, true, small).clicked() {
                            act = Some((last, Act::ReplyAll));
                        }
                        if rivet_look::toolbar::icon_button(ui, icon_or(tex_fwd.as_ref(), Glyph::Forward), "", "Forward (Ctrl+Shift+F)", true, false, true, small).clicked() {
                            act = Some((last, Act::Forward));
                        }
                    });
                });
                if !self.quick.is_empty() && act.is_none() {
                    act = Some((last, Act::Reply));
                }
            }
        });
        if !writing_inline {
            self.conv_offset = shown.state.clamped_offset().y;
        }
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
        // Something drawn above may have opened another conversation.
        if self.open.is_none() {
            self.open = Some(open);
        }
        if let Some(who) = undo {
            self.undo_send(&who);
        }
        if let Some(a) = line_act {
            self.line_act(a, &lines);
        }
        match act {
            Some((mi, Act::Reply)) => self.reply_to(Some(mi), false),
            Some((mi, Act::ReplyAll)) => self.reply_to(Some(mi), true),
            Some((mi, Act::Forward)) => self.forward_msg(Some(mi)),
            Some((mi, Act::Original)) => original = Some(mi),
            None => {}
        }
        // What was typed in the box at the end goes into the reply it opened.
        if !self.quick.is_empty()
            && let Some(c) = self.composer.as_mut()
        {
            c.draft.body = std::mem::take(&mut self.quick);
            c.focus = composer::Focus::Body;
        }
        if let Some(mi) = original {
            self.open_original(mi);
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
                let text = format!("Couldn't open {}. Save it and open it from Files instead.", a.name);
                self.say("", Level::Problem, text, e, Fix::None);
            }
        }
    }

    /// Open a message's HTML in the web browser, from a file of its own that only this person
    /// can read. It keeps the window's rules: pictures from the internet only after Show Images,
    /// no scripts, no trackers (`html::original`). Files from earlier days are cleared out.
    fn open_original(&mut self, mi: usize) {
        let Some(o) = self.open.as_ref() else { return };
        let Some(m) = o.messages.get(mi) else { return };
        let Some(html) = &m.msg.html else { return };
        let inline: Vec<(String, String, Vec<u8>)> = m.msg.attachments.iter().filter(|a| !a.cid.is_empty() && a.mime.starts_with("image/")).map(|a| (a.cid.clone(), a.mime.clone(), a.data.clone())).collect();
        let page = rivet_mailbox::html::original(html, &inline, o.show_images.get(mi).copied().unwrap_or(false));
        let dir = rivet_xdg::places::cache_home().join("rivet-mail/original");
        let path = dir.join(format!("{}-{mi}.html", o.key));
        let done = (|| -> std::io::Result<()> {
            use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
            std::fs::create_dir_all(&dir)?;
            std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))?;
            let day = std::time::Duration::from_secs(24 * 3600);
            for e in std::fs::read_dir(&dir)?.flatten() {
                if e.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|age| age > day)) {
                    let _ = std::fs::remove_file(e.path());
                }
            }
            let mut f = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&path)?;
            std::io::Write::write_all(&mut f, page.as_bytes())
        })()
        .map_err(|e| e.to_string())
        .and_then(|()| rivet_xdg::launch::open_url(&format!("file://{}", path.display())));
        if let Err(e) = done {
            self.say("", Level::Problem, "Couldn't open the message in the browser. Set a default web browser, then try again.", e, Fix::None);
        }
    }

    fn setup_window(&mut self, ctx: &egui::Context) {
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
                if ui.add_enabled_ui(!st.busy && ready, |ui| widgets::primary_button(ui, label)).inner.clicked() {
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
                self.worker.add_with_sign_in(st.name.trim().to_string(), p, own, cancel, st.again.clone());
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

    /// Removing an account asks first: its mail on this computer goes, the server's stays.
    fn remove_window(&mut self, ctx: &egui::Context) {
        let Some(i) = self.remove_ask else { return };
        let Some(a) = self.accounts.get(i).cloned() else {
            self.remove_ask = None;
            return;
        };
        let title = format!("Remove {}?", a.email);
        let q = dialog::Question::danger(&title, "Remove Account").line("Its mail on this computer is deleted. The mail on the server stays.");
        let Some(answer) = dialog::confirm(ctx, ("mail-remove-account", i), &q) else { return };
        self.remove_ask = None;
        if answer == dialog::Answer::Yes && !self.checking {
            if let Err(e) = account::remove(&a.id) {
                self.say("", Level::Problem, format!("Couldn't remove {}.", a.email), e, Fix::None);
            }
            self.select(None);
            self.reload_accounts();
        }
    }
}

/// Addresses this account has sent mail to, from every Sent folder kept here. The account's own
/// address is left out: writing to yourself is not a person you write to.
fn people_written_to(cache: &Cache, own: &str) -> HashSet<String> {
    let own = own.trim().to_ascii_lowercase();
    let mut out = HashSet::new();
    for folder in cache.folders.iter().filter(|k| k.folder.role == Role::Sent) {
        for m in &folder.messages {
            for a in m.to.iter().chain(&m.cc) {
                let email = a.email.trim().to_ascii_lowercase();
                if !email.is_empty() && email != own {
                    out.insert(email);
                }
            }
        }
    }
    out
}

/// Open a link from a message. A protocol-relative address is fetched over https.
fn open_link(url: &str) {
    let url = match url.strip_prefix("//") {
        Some(rest) => format!("https://{rest}"),
        None => url.to_string(),
    };
    let _ = rivet_xdg::launch::open_url(&url);
}

/// The conversation keeps at least this much of a narrow window; the folders and the list give
/// up their width first, so nothing is drawn under them.
const READING: f32 = 360.0;

/// The widest the folders may be in a window this wide.
fn folders_most(window: f32) -> f32 {
    (window - READING - 260.0).clamp(170.0, 360.0)
}

/// The widest the conversation list may be in the room the folders leave.
fn list_most(room: f32) -> f32 {
    (room - READING).clamp(220.0, 620.0)
}

/// Which open message a reply or forward is written under: the one it answers, else the newest.
fn reply_place(messages: &[Opened], draft: &Draft) -> usize {
    let id = if draft.in_reply_to.is_empty() { &draft.forward_of } else { &draft.in_reply_to };
    let id = id.trim().trim_matches(['<', '>']);
    messages.iter().rposition(|m| !id.is_empty() && m.msg.message_id == id).unwrap_or(messages.len().saturating_sub(1))
}

/// How wide a message's lines run at most, so a wide window still reads at a comfortable
/// length (about 80 characters).
const TEXT_WIDTH: f32 = 680.0;
/// Pictures this narrow or less sit side by side, as a row of icons does.
const ICON_WIDTH: f32 = 64.0;

/// A message's text, formatted: spacing between paragraphs and lines as the sender wrote them,
/// tables of figures as columns, buttons as buttons, signatures dimmer and the quoted history
/// folded behind Show Quoted Text. The sender's colors and backgrounds are never used, so mail
/// written for a white page reads in a dark theme too.
fn draw_doc(ui: &mut egui::Ui, doc: &Doc, pictures: &HashMap<String, Option<egui::TextureHandle>>, show: bool, accent: Color32, quoted_open: &mut bool) {
    let v = ui.visuals().clone();
    let retro = rivet_look::style::retro(ui.ctx());
    ui.set_max_width(ui.available_width().min(TEXT_WIDTH));
    let footer = |i: usize| doc.footer.is_some_and(|f| i >= f);
    let dim = |i: usize| footer(i) || doc.signature.iter().any(|r| r.contains(&i));
    let shown = |img: &rivet_mailbox::html::Image| if show || !img.remote { pictures.get(&img.src).cloned().flatten() } else { None };
    let held = |img: &rivet_mailbox::html::Image| img.remote && !show;
    // A picture's width on screen: the sender's width, never wider than the picture or the room.
    let picture_width = |ui: &egui::Ui, img: &rivet_mailbox::html::Image, t: &egui::TextureHandle| {
        let natural = t.size()[0] as f32;
        img.width.map_or(natural, |w| w.min(natural.max(w))).min(ui.available_width())
    };
    let mut prev: Option<&Block> = None;
    let mut gap = false;
    let mut i = 0;
    while i < doc.blocks.len() {
        if let Some(q) = doc.quoted.as_ref().filter(|q| q.start == i) {
            ui.add_space(if prev.is_some() { 10.0 } else { 0.0 });
            let label = if *quoted_open { "Hide Quoted Text" } else { "Show Quoted Text" };
            let b = egui::Button::new(egui::RichText::new(label).size(12.5)).corner_radius(corner(retro, r_sm()));
            if ui.add(b).on_hover_text("Earlier messages quoted in this one").clicked() {
                *quoted_open = !*quoted_open;
            }
            if !*quoted_open {
                i = q.end;
                gap = false;
                continue;
            }
            gap = true;
        }
        let b = &doc.blocks[i];
        if b.is_gap() {
            gap = true;
            i += 1;
            continue;
        }
        // A held-back picture that isn't a link and says nothing about itself leaves no room.
        if let Kind::Image(n) = b.kind
            && held(&doc.images[n])
            && doc.images[n].link.is_none()
            && held_words(&doc.images[n]).is_none()
        {
            i += 1;
            continue;
        }
        let indent = b.quote as f32 * 14.0;
        // A run of blocks drawn as one row: buttons side by side, small pictures side by side.
        let buttons = |k: usize| doc.blocks.get(k).is_some_and(is_button) && doc.blocks[k].quote == b.quote;
        let icon = |k: usize| {
            doc.blocks.get(k).is_some_and(|x| match x.kind {
                Kind::Image(n) => doc.images[n].width.is_some_and(|w| w <= ICON_WIDTH) && x.quote == b.quote,
                _ => false,
            })
        };
        let run_of = |f: &dyn Fn(usize) -> bool| (i..doc.blocks.len()).take_while(|&k| f(k)).count();
        let (buttons_n, icons_n) = (run_of(&buttons), run_of(&icon));
        let space = match prev {
            None => 0.0,
            Some(_) if doc.footer == Some(i) => 22.0,
            Some(_) if matches!(b.kind, Kind::Heading(_)) => 16.0,
            Some(p) if buttons_n > 0 || is_button(p) => 16.0,
            Some(_) if gap => 12.0,
            Some(p) if matches!((&p.kind, &b.kind), (Kind::Item(..), Kind::Item(..))) => 4.0,
            Some(p) if p.is_line() && b.is_line() => 2.0,
            Some(p) if p.tight && b.tight && (matches!(p.kind, Kind::Image(_)) || matches!(b.kind, Kind::Image(_))) => 6.0,
            Some(_) => 10.0,
        };
        gap = false;
        let top = ui.cursor().top();
        ui.add_space(space);
        let r = ui.horizontal(|ui| {
            ui.add_space(indent);
            ui.vertical(|ui| {
                if buttons_n > 0 {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().button_padding = Vec2::new(18.0, 8.0);
                        ui.spacing_mut().item_spacing.x = 10.0;
                        for blk in &doc.blocks[i..i + buttons_n] {
                            let s = &blk.spans;
                            let text: String = s.iter().map(|s| s.text.as_str()).collect();
                            let url = s.iter().find_map(|s| s.link.clone()).unwrap_or_default();
                            let stroke = egui::Stroke::new(if retro { 1.5 } else { 1.0 }, if retro { retro_line(&v) } else { accent });
                            let btn = egui::Button::new(egui::RichText::new(text.trim()).color(accent).strong()).fill(mix(v.panel_fill, accent, 0.10)).stroke(stroke).corner_radius(corner(retro, r_sm())).min_size(Vec2::new(0.0, 36.0));
                            let resp = ui.add(btn).on_hover_text(&url);
                            if resp.clicked() {
                                open_link(&url);
                            }
                        }
                    });
                    return buttons_n;
                }
                if icons_n > 1 {
                    ui.horizontal_wrapped(|ui| {
                        let mut words = false;
                        for k in i..i + icons_n {
                            let Kind::Image(n) = doc.blocks[k].kind else { continue };
                            let img = &doc.images[n];
                            // Held back, a row of icons is a row of their names, set apart by dots.
                            if shown(img).is_none() && img.link.is_some() {
                                if words {
                                    ui.label(egui::RichText::new("·").color(v.weak_text_color()));
                                }
                                words = true;
                            }
                            match shown(img) {
                                Some(t) => {
                                    let w = picture_width(ui, img, &t);
                                    let resp = ui.add(egui::Image::new(&t).fit_to_exact_size(Vec2::new(w, w * t.size()[1] as f32 / t.size()[0].max(1) as f32)).sense(Sense::click()));
                                    if let Some(link) = &img.link
                                        && resp.on_hover_text(link.as_str()).clicked()
                                    {
                                        open_link(link);
                                    }
                                }
                                None if img.link.is_some() => {
                                    draw_spans(ui, &doc.blocks[k].spans, "", 0.0, SpanLook { size: Some(13.0), mono: false, quote: false, dim: false, accent, visuals: &v });
                                }
                                None => {}
                            }
                        }
                    });
                    return icons_n;
                }
                match &b.kind {
                    Kind::Rule => {
                        ui.separator();
                    }
                    Kind::Image(n) => {
                        let img = &doc.images[*n];
                        match shown(img) {
                            Some(t) => {
                                let w = picture_width(ui, img, &t);
                                let h = w * t.size()[1] as f32 / t.size()[0].max(1) as f32;
                                let resp = ui.add(egui::Image::new(&t).fit_to_exact_size(Vec2::new(w, h)).corner_radius(r_sm()).sense(Sense::click()));
                                let resp = if img.alt.is_empty() { resp } else { resp.on_hover_text(&img.alt) };
                                if let Some(link) = &img.link
                                    && resp.on_hover_text(link.as_str()).clicked()
                                {
                                    open_link(link);
                                }
                            }
                            // A picture that is the link (a button made of an image) stays clickable
                            // while the picture is held back.
                            None if held(img) => {
                                if img.link.is_some() {
                                    draw_spans(ui, &b.spans, "", 0.0, SpanLook { size: None, mono: false, quote: b.quote > 0, dim: dim(i), accent, visuals: &v });
                                } else if let Some(words) = held_words(img) {
                                    // Where the picture would be, a quiet note of what it shows.
                                    let stroke = egui::Stroke::new(1.0, mix(v.panel_fill, v.text_color(), 0.18));
                                    egui::Frame::NONE.stroke(stroke).corner_radius(corner(retro, r_sm())).inner_margin(egui::Margin::symmetric(10, 4)).show(ui, |ui| {
                                        ui.add(egui::Label::new(egui::RichText::new(words).size(12.5).italics().color(v.weak_text_color())).wrap());
                                    });
                                }
                            }
                            None => {
                                ui.label(egui::RichText::new(format!("[{}]", b.text())).size(12.5).color(v.weak_text_color()));
                            }
                        }
                    }
                    Kind::Table(rows) => draw_table(ui, rows, SpanLook { size: None, mono: false, quote: b.quote > 0, dim: dim(i), accent, visuals: &v }),
                    Kind::Pre => {
                        let fill = mix(v.panel_fill, v.text_color(), 0.06);
                        egui::Frame::NONE.fill(fill).corner_radius(corner(retro, r_sm())).inner_margin(egui::Margin::symmetric(10, 8)).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            draw_spans(ui, &b.spans, "", 0.0, SpanLook { size: Some(13.0), mono: true, quote: b.quote > 0, dim: dim(i), accent, visuals: &v });
                        });
                    }
                    kind => {
                        let (size, prefix, nest) = match kind {
                            Kind::Heading(1) => (Some(20.0), String::new(), 0.0),
                            Kind::Heading(2) => (Some(17.5), String::new(), 0.0),
                            Kind::Heading(_) => (Some(15.5), String::new(), 0.0),
                            Kind::Item(d, m) => (if footer(i) { Some(12.5) } else { None }, format!("{m}  "), (*d as f32 - 1.0).max(0.0) * 16.0),
                            _ if footer(i) => (Some(12.5), String::new(), 0.0),
                            _ => (None, String::new(), 0.0),
                        };
                        draw_spans(ui, &b.spans, &prefix, nest, SpanLook { size, mono: false, quote: b.quote > 0, dim: dim(i), accent, visuals: &v });
                    }
                }
                1
            })
            .inner
        });
        if b.quote > 0 {
            // The bar runs on through the space above when the block above is quoted too.
            let from = if prev.is_some_and(|p| p.quote >= b.quote) { top } else { top + space };
            for q in 0..b.quote {
                let x = r.response.rect.left() + q as f32 * 14.0 + 3.0;
                ui.painter().vline(x, from..=r.response.rect.bottom(), egui::Stroke::new(2.0, mix(v.panel_fill, accent, 0.45)));
            }
        }
        let n = r.inner.max(1);
        prev = Some(&doc.blocks[i + n - 1]);
        i += n;
    }
}

/// A picture's words, when they say what it shows rather than give its file name.
fn held_words(img: &rivet_mailbox::html::Image) -> Option<&str> {
    let alt = img.alt.trim();
    let lower = alt.to_ascii_lowercase();
    (!alt.is_empty() && alt != img.src && ![".png", ".jpg", ".jpeg", ".gif", ".webp"].iter().any(|e| lower.ends_with(e))).then_some(alt)
}

/// A link the sender drew as a button, short enough to draw as one.
fn is_button(b: &Block) -> bool {
    matches!(b.kind, Kind::Para) && !b.spans.is_empty() && b.spans.iter().all(|s| s.button && s.link.is_some()) && b.text().trim().chars().count() <= 40
}

/// A table of figures or labels: columns as wide as their words, the first given what's left
/// when the table is wider than the room, prices lined up on the right, a line under the
/// headings.
fn draw_table(ui: &mut egui::Ui, rows: &[Vec<rivet_mailbox::html::Cell>], look: SpanLook<'_>) {
    const GAP: f32 = 18.0;
    let room = ui.available_width();
    let ncols = rows.iter().map(|r| r.iter().map(|c| c.cols as usize).sum::<usize>()).max().unwrap_or(1).max(1);
    // Each column as wide as its widest single-column cell, unwrapped.
    let mut widths = vec![0.0f32; ncols];
    for r in rows {
        let mut col = 0;
        for c in r {
            if c.cols == 1 && col < ncols {
                let (g, _) = layout_spans(ui, &c.spans, f32::INFINITY, c.head, look);
                widths[col] = widths[col].max(g.size().x.ceil());
            }
            col += c.cols as usize;
        }
    }
    let total = |w: &[f32]| w.iter().sum::<f32>() + GAP * (w.len() as f32 - 1.0);
    // Too wide: the widest column wraps to fit.
    if total(&widths) > room
        && let Some(widest) = widths.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).map(|(i, _)| i)
    {
        let others: f32 = total(&widths) - widths[widest];
        widths[widest] = (room - others).max(60.0);
    }
    let width = total(&widths).min(room);
    let top = ui.cursor().top();
    let mut y = top;
    let left = ui.cursor().left();
    // Each cell's words as drawn: where, the laid-out text and its links.
    let mut cells: Vec<(Rect, Arc<egui::Galley>, Vec<reading::Link>)> = Vec::new();
    let mut lines = Vec::new();
    for (ri, r) in rows.iter().enumerate() {
        let mut col = 0;
        let mut x = left;
        let mut row_h = 0.0f32;
        let mut placed = Vec::new();
        for c in r {
            let span = c.cols as usize;
            let w = widths[col.min(ncols - 1)..(col + span).min(ncols)].iter().sum::<f32>() + GAP * (span as f32 - 1.0);
            let (g, links) = layout_spans(ui, &c.spans, w.max(1.0), c.head, look);
            let at = egui::pos2(if c.right { x + w - g.size().x } else { x }, y);
            row_h = row_h.max(g.size().y);
            placed.push((at, g, links));
            x += w + GAP;
            col += span;
        }
        let row_rect = Rect::from_min_size(egui::pos2(left, y), Vec2::new(width, row_h));
        for (at, g, links) in placed {
            cells.push((Rect::from_min_size(at, g.size()), g, links));
        }
        y += row_h + 6.0;
        if r.iter().all(|c| c.head) && ri + 1 < rows.len() {
            lines.push((row_rect.x_range(), y - 3.0));
            y += 3.0;
        }
    }
    let (_, resp) = ui.allocate_exact_size(Vec2::new(width, (y - top - 6.0).max(0.0)), Sense::hover());
    for (x, y) in lines {
        ui.painter().hline(x, y, egui::Stroke::new(1.0, look.visuals.widgets.noninteractive.bg_stroke.color));
    }
    // Each cell is selectable text of its own, so a selection runs across a row and down the table.
    for (n, (rect, g, links)) in cells.into_iter().enumerate() {
        if let Some(url) = reading::placed(ui, resp.id.with(("cell", n)), rect, rect.min, g, &links) {
            open_link(&url);
        }
    }
}

/// How one block of a message is drawn.
#[derive(Clone, Copy)]
struct SpanLook<'a> {
    /// A heading's size; body text when none.
    size: Option<f32>,
    mono: bool,
    quote: bool,
    /// A signature: dimmer than the text.
    dim: bool,
    accent: Color32,
    visuals: &'a egui::Visuals,
}

/// Spans laid out to a width, with where each link's words are. A block that reads right to
/// left is lined up on the right.
fn layout_spans(ui: &egui::Ui, spans: &[rivet_mailbox::html::Span], width: f32, strong: bool, look: SpanLook<'_>) -> (Arc<egui::Galley>, Vec<(std::ops::Range<usize>, String)>) {
    layout_job(ui, spans, "", 0.0, width, strong, &look)
}

fn layout_job(ui: &egui::Ui, spans: &[rivet_mailbox::html::Span], prefix: &str, nest: f32, width: f32, strong: bool, look: &SpanLook<'_>) -> (Arc<egui::Galley>, Vec<(std::ops::Range<usize>, String)>) {
    let SpanLook { size, mono: mono_block, quote, dim, accent, visuals: v } = *look;
    let body = ui.style().text_styles.get(&egui::TextStyle::Body).cloned().unwrap_or_else(|| ui_font(14.0));
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = width;
    let rtl = spans.iter().flat_map(|s| s.text.chars()).find(|c| c.is_alphabetic()).is_some_and(|c| matches!(c as u32, 0x0590..=0x08FF | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFF));
    if rtl && width.is_finite() {
        job.halign = egui::Align::RIGHT;
    }
    let mut links: Vec<(std::ops::Range<usize>, String)> = Vec::new();
    let format_of = |text_size: f32, bold: bool, italic: bool, mono: bool, link: bool| {
        let color = if link {
            accent
        } else if dim {
            v.weak_text_color()
        } else if quote {
            v.text_color().gamma_multiply(0.8)
        } else if bold || size.is_some() {
            v.strong_text_color()
        } else {
            v.text_color()
        };
        let font_id = if mono || mono_block {
            egui::FontId::monospace(if mono_block { text_size } else { text_size - 1.0 })
        } else {
            let mut f = body.clone();
            f.size = text_size;
            f
        };
        let background = if mono && !mono_block { mix(v.panel_fill, v.text_color(), 0.08) } else { Color32::TRANSPARENT };
        egui::TextFormat { font_id, color, background, italics: italic, underline: if link { egui::Stroke::new(1.0, accent) } else { egui::Stroke::NONE }, ..Default::default() }
    };
    let base = size.unwrap_or(body.size);
    let base = if dim { base - 0.5 } else { base };
    if !prefix.is_empty() {
        job.append(prefix, nest, format_of(base, false, false, false, false));
    } else if nest > 0.0 {
        job.append(" ", nest, format_of(base, false, false, false, false));
    }
    for s in spans {
        if s.text.is_empty() {
            continue;
        }
        let start = job.text.chars().count();
        job.append(&s.text, 0.0, format_of(base, s.bold || strong || size.is_some(), s.italic, s.mono, s.link.is_some()));
        if let Some(url) = &s.link {
            links.push((start..job.text.chars().count(), url.clone()));
        }
    }
    (ui.painter().layout_job(job), links)
}

/// One block of formatted text, wrapped to the width it is given.
fn draw_spans(ui: &mut egui::Ui, spans: &[rivet_mailbox::html::Span], prefix: &str, nest: f32, look: SpanLook<'_>) {
    let width = ui.available_width();
    let width = if width.is_finite() { (width - nest).max(1.0) } else { 640.0 };
    if spans.iter().all(|s| s.text.is_empty()) && prefix.is_empty() {
        return;
    }
    let (galley, links) = layout_job(ui, spans, prefix, nest, width, false, &look);
    // Right-to-left text is lined up on the right of the room, so it takes all of it.
    let size = if galley.job.halign == egui::Align::RIGHT { Vec2::new(width, galley.size().y) } else { galley.size() };
    if let Some(url) = reading::text(ui, galley, size, &links) {
        open_link(&url);
    }
}

/// The corners of rows, cards and banners: Retro's, or `modern` in the Modern style.
/// What a message's buttons and menu do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Act {
    Reply,
    ReplyAll,
    Forward,
    /// Open the message as the sender wrote it, in the web browser.
    Original,
}

/// A message's menu: on its … button and on a right-click of its header. An HTML message can
/// also open in the browser, for a layout the window can't draw.
fn message_menu(m: &mut Menus, keys: &rivet_look::keys::Keymap, mi: usize, html: bool, act: &mut Option<(usize, Act)>) {
    for (action, a) in [(crate::keys::REPLY, Act::Reply), (crate::keys::REPLY_ALL, Act::ReplyAll), (crate::keys::FORWARD, Act::Forward)] {
        if m.item(action.label, &keys.shown(&action), true) {
            *act = Some((mi, a));
        }
    }
    if html {
        m.separator();
        if m.item_tip("Open in Browser", "", true, "Shows the message as the sender laid it out, with the same pictures held back") {
            *act = Some((mi, Act::Original));
        }
    }
}

/// A button's icon from the icon theme, or `g` when the theme has none.
fn icon_or(tex: Option<&egui::TextureHandle>, g: Glyph) -> Icon<'_> {
    tex.map_or(Icon::Glyph(g), Icon::Texture)
}

fn corner(retro: bool, modern: u8) -> u8 {
    if retro { r_button() } else { modern }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn people_written_to_uses_sent_to_and_cc() {
        use rivet_mailbox::cache::Kept;
        use rivet_mailbox::imap::Folder;
        let sent = Summary { to: vec![Addr::new("Sam", "Sam@Example.org")], cc: vec![Addr::new("Kim", "kim@example.org"), Addr::new("Rivet", "rivet@example.com")], ..Default::default() };
        let inbox = Summary { to: vec![Addr::new("Other", "other@example.org")], ..Default::default() };
        let cache = Cache {
            dir: PathBuf::new(),
            folders: vec![
                Kept { folder: Folder { name: "INBOX".into(), delim: None, attrs: Vec::new(), role: Role::Inbox }, messages: vec![inbox], ..Default::default() },
                Kept { folder: Folder { name: "Sent".into(), delim: None, attrs: Vec::new(), role: Role::Sent }, messages: vec![sent], ..Default::default() },
            ],
        };
        let known = people_written_to(&cache, "rivet@example.com");
        assert!(known.contains("sam@example.org"));
        assert!(known.contains("kim@example.org"));
        assert!(!known.contains("rivet@example.com"));
        assert!(!known.contains("other@example.org"));
    }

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

    /// The window on the sample mail, as a screenshot run has it.
    pub(super) fn sample_app() -> MailApp {
        let caches = crate::sample::caches(false);
        let (tx, rx) = channel();
        let ctx = egui::Context::default();
        MailApp {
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
            find: false,
            searched: None,
            combined: None,
            asked: String::new(),
            composer: None,
            actions_panel: None,
            quick: String::new(),
            outgoing: Vec::new(),
            restored: false,
            left_draft: None,
            drafts_due: HashMap::new(),
            drafts_put_at: HashMap::new(),
            setup: None,
            remove_ask: None,
            prefs: None,
            read_due: None,
            lines: Lines::new(),
            ctx: ctx.clone(),
            appmenu: AppMenu::inert(),
            drops: false,
            inbox: None,
            clock: 0.0,
            pictures: HashMap::new(),
            signatures: signatures::sample(),
            conv_offset: 0.0,
            scroll_back: None,
            worker: Worker::new(tx, ctx),
            rx,
            chooser: Chooser::default(),
            start: None,
            bulk: bulk::State::default(),
            view: sorting::View::Folder,
            sort: sorting::State::default(),
            tabs: vec![tabs::MailTab::new(tabs::Reader::default())],
            active: 0,
            pane_rects: Vec::new(),
            home: None,
            kept: None,
            closed: Vec::new(),
            click_before: None,
            menu_before: None,
        }
    }

    #[test]
    fn all_inboxes_merges_the_accounts_and_acts_in_each_ones_own() {
        let mut app = sample_app();
        crate::sample::crowd(&mut app.caches);
        assert!(app.show_combined());
        app.show_combined_view(folders::Combined::Inboxes);
        app.refresh_convs();
        let dates: Vec<i64> = app.convs.iter().map(|c| c.latest).collect();
        assert!(dates.windows(2).all(|w| w[0] >= w[1]), "newest first");
        assert!(app.convs.iter().any(|c| c.acct == 0) && app.convs.iter().any(|c| c.acct == 1));
        // Opening a work conversation makes the work account the one replies and actions use.
        let standup = app.convs.iter().find(|c| c.subject == "Standup moved to 9:30").map(|c| c.key);
        app.select(standup);
        assert_eq!((app.acct, app.folder.as_str()), (1, "INBOX"));
        assert_eq!(app.me(app.acct).email, "rivet@work.example");
        app.act(bulk::Change::Archive);
        let work = &app.caches[1];
        let inbox = work.by_role(Role::Inbox).unwrap();
        assert!(work.folders[inbox].messages.iter().all(|m| m.subject != "Standup moved to 9:30"));
        assert!(app.caches[0].folders.iter().flat_map(|k| &k.messages).all(|m| m.subject != "Standup moved to 9:30"));
        assert!(app.caches[0].folders[0].messages.iter().any(|m| m.subject == "Re: Lunch on Friday?"), "the other account's inbox is left as it was");
        assert_eq!(app.combined, Some(folders::Combined::Inboxes), "the view stays combined");
        // A search there looks in every account, within the inboxes.
        app.searched = Some(("budget".into(), vec![Vec::new(), app.caches[1].search("budget")]));
        app.changed();
        app.refresh_convs();
        assert_eq!(app.convs.iter().map(|c| c.subject.as_str()).collect::<Vec<_>>(), vec!["Lighthouse budget, second pass"]);
        // With one account the section and the view go.
        app.accounts.truncate(1);
        app.caches.truncate(1);
        app.refresh_convs();
        assert_eq!(app.combined, None);
    }

    #[test]
    fn narrow_windows_leave_the_conversation_room() {
        for w in (760..=2560).step_by(10) {
            let w = w as f32;
            let folders = folders_most(w);
            let list = list_most(w - folders);
            assert!(folders + list + READING <= w + 0.5, "{w}: {folders} + {list}");
        }
        assert_eq!((folders_most(1600.0), list_most(1600.0 - 360.0)), (360.0, 620.0), "wide windows keep the usual limits");
        // The reply's text grows to about half the view, then scrolls; the message above it
        // keeps at least a line or two, and never more than a third of the view.
        assert_eq!((composer::body_most(300.0), composer::body_most(700.0), composer::body_most(1400.0)), (150.0, 315.0, 460.0));
        assert_eq!(composer::context_above(1000.0, 400.0), 300.0);
        assert_eq!(composer::context_above(700.0, 600.0), 88.0);
        assert_eq!(composer::context_above(500.0, 900.0), 40.0);
    }

    #[test]
    fn the_signature_follows_from_and_each_accounts_choice() {
        use rivet_mailbox::signature::Choice;
        let mut app = sample_app();
        app.compose(Draft { from: app.me(0), ..Default::default() }, composer::Writing::New);
        app.composer.as_mut().unwrap().draft.body = "Hi **Lee**".into();
        let draft = |app: &MailApp| app.composer.as_ref().unwrap().draft.clone();
        assert!(draft(&app).signature.starts_with("**Rivet**") && draft(&app).signature_pictures.len() == 1);
        // Another account: its signature, and what's written stays.
        app.switch_from(1, app.me(1));
        assert_eq!((draft(&app).body.as_str(), draft(&app).signature.as_str(), draft(&app).signature_pictures.len()), ("Hi **Lee**", "Rivet\n*Design team*, Work Example\n+1 555 0100", 0));
        // An alias without its own signs as its account.
        app.switch_from(0, Addr::new("Rivet", "hello@example.com"));
        assert!(draft(&app).signature.starts_with("**Rivet**"));
        // Turned off for this message, it stays off.
        app.composer.as_mut().unwrap().draft.sign(&Default::default());
        app.switch_from(1, app.me(1));
        assert!(draft(&app).signature.is_empty());
        // An alias set to None signs with nothing; one of its own with its own.
        app.signatures.insert("hello@example.com".into(), Choice::None);
        assert!(app.signature_for(0, "hello@example.com").is_empty());
        app.signatures.insert("hello@example.com".into(), Choice::Own(rivet_mailbox::signature::Signature::plain("Rivet, for help")));
        assert_eq!(app.signature_for(0, "HELLO@example.com").text, "Rivet, for help");
        // Replies: an account that signs them, and one that doesn't.
        app.accounts[0].sign_replies = Some(true);
        let reply = |app: &mut MailApp, i: usize| {
            app.compose(Draft { from: app.me(i), in_reply_to: "m@example.org".into(), ..Default::default() }, composer::Writing::Reply);
            app.composer.as_ref().unwrap().draft.signature.clone()
        };
        assert!(reply(&mut app, 0).starts_with("**Rivet**"));
        assert!(reply(&mut app, 1).is_empty());
    }

    /// The reading pane on a conversation, run a pass at a time, to select and copy from.
    struct Reading {
        app: MailApp,
        ctx: egui::Context,
        time: f64,
        out: Option<egui::FullOutput>,
    }

    impl Reading {
        fn new(subject: &str) -> Reading {
            let mut app = sample_app();
            app.refresh_convs();
            let key = app.convs.iter().find(|c| c.subject == subject).map(|c| c.key).expect(subject);
            app.select(Some(key));
            let ctx = egui::Context::default();
            rivet_look::a11y::setup(&ctx, false);
            let mut r = Reading { app, ctx, time: 0.0, out: None };
            r.pass(vec![]);
            r.pass(vec![]);
            r
        }

        fn pass(&mut self, events: Vec<egui::Event>) -> Option<String> {
            self.time += 0.05;
            let input = egui::RawInput { time: Some(self.time), screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(760.0, 900.0))), events, ..Default::default() };
            let app = &mut self.app;
            let mut out = self.ctx.run_ui(input, |ui| app.conversation(ui, Color32::LIGHT_BLUE, false));
            out.textures_delta.clear();
            let copied = out.platform_output.commands.iter().find_map(|c| match c {
                egui::OutputCommand::CopyText(t) => Some(t.clone()),
                _ => None,
            });
            self.out = Some(out);
            copied
        }

        /// Where the drawn text `words` starts (or, with `end`, ends), halfway down its line.
        fn at(&self, words: &str, end: bool) -> egui::Pos2 {
            self.nth(words, 0, end)
        }

        /// The same for the `n`th place `words` is drawn, in the order drawn.
        fn nth(&self, words: &str, n: usize, end: bool) -> egui::Pos2 {
            fn walk(s: &egui::Shape, f: &mut dyn FnMut(&egui::epaint::TextShape)) {
                match s {
                    egui::Shape::Text(t) => f(t),
                    egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, f)),
                    _ => {}
                }
            }
            let mut found = Vec::new();
            for c in &self.out.as_ref().expect("drawn").shapes {
                walk(&c.shape, &mut |t| {
                    let text = t.galley.text();
                    if let Some(b) = text.find(words) {
                        let i = text[..if end { b + words.len() } else { b }].chars().count();
                        let r = t.galley.pos_from_cursor(egui::text::CCursor::new(i));
                        found.push(t.pos + Vec2::new(r.left() + if end { -0.5 } else { 0.5 }, r.center().y));
                    }
                });
            }
            *found.get(n).unwrap_or_else(|| panic!("{words:?} isn't drawn {} times", n + 1))
        }

        fn press(&mut self, at: egui::Pos2, pressed: bool) {
            self.pass(vec![egui::Event::PointerMoved(at), egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE }]);
        }

        fn drag(&mut self, from: egui::Pos2, to: egui::Pos2) {
            self.pass(vec![egui::Event::PointerMoved(from)]);
            self.press(from, true);
            for n in 1..=6 {
                self.pass(vec![egui::Event::PointerMoved(from + (to - from) * n as f32 / 6.0)]);
            }
            self.press(to, false);
            self.pass(vec![]);
        }

        fn copy(&mut self) -> Option<String> {
            self.pass(vec![egui::Event::Copy])
        }
    }

    #[test]
    fn a_message_is_selected_across_its_blocks_and_copied_as_plain_text() {
        let mut r = Reading::new("Ten new arrivals this week");
        // The subject is drawn first, then the message's heading.
        let (from, to) = (r.nth("Ten new arrivals this week", 1, false), r.at("10% off all week", true));
        r.drag(from, to);
        let copied = r.copy().expect("copied");
        assert!(copied.starts_with("Ten new arrivals this week\n\nWinter is here, and so is a shelf of new arrivals:"), "{copied}");
        assert!(copied.ends_with("•  Reading night: Thursday at 7\n•  Members get 10% off all week"), "{copied}");
        // Links are words like the rest.
        let (from, to) = (r.at("See the whole list", false), r.at("See the whole list", true));
        r.drag(from, to);
        assert_eq!(r.copy().as_deref(), Some("See the whole list"));
    }

    #[test]
    fn ctrl_a_selects_the_message_clicked_in_and_the_names_are_selectable() {
        let mut r = Reading::new("Ten new arrivals this week");
        let inside = r.at("Winter is here", false);
        r.press(inside, true);
        r.press(inside, false);
        assert!(rivet_look::reading::has_keys(&r.ctx));
        r.pass(vec![egui::Event::Key { key: egui::Key::A, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::COMMAND }]);
        r.pass(vec![]);
        let all = r.copy().expect("copied");
        assert!(all.starts_with("Ten new arrivals this week\n\nWinter is here"), "{all}");
        assert!(all.ends_with("field-guide-to-clouds-and-the-harbor-cookbook"), "{all}");
        // The sender's name and address, from the header that folds the message.
        let (from, to) = (r.at("Harbor Books", false), r.at("news@books.example", true));
        r.drag(from, to);
        assert_eq!(r.copy().as_deref(), Some("Harbor Books news@books.example"));
        assert!(r.app.open.as_ref().is_some_and(|o| o.expanded.iter().all(|e| *e)), "a drag on the header doesn't fold it");
        // The subject over the conversation.
        let (from, to) = (r.at("Ten new arrivals this week", false), r.at("Ten new arrivals this week", true));
        r.drag(from, to);
        assert_eq!(r.copy().as_deref(), Some("Ten new arrivals this week"));
    }

    #[test]
    fn a_reply_sits_under_its_message_and_closing_it_goes_back() {
        let mut app = sample_app();
        app.refresh_convs();
        let key = app.convs.iter().find(|c| c.subject.contains("Lunch")).map(|c| c.key).expect("lunch");
        app.select(Some(key));
        let ctx = egui::Context::default();
        let frame = |app: &mut MailApp, n: usize| {
            for _ in 0..n {
                let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(420.0, 300.0))), ..Default::default() };
                ctx.run_ui(input, |ui| app.conversation(ui, Color32::LIGHT_BLUE, false)).textures_delta.clear();
            }
        };
        // Read part of the way down.
        app.scroll_back = Some((key, 60.0));
        frame(&mut app, 3);
        assert_eq!(app.conv_offset, 60.0);
        // A reply to the first message is written under it, not at the end.
        let first = app.open.as_ref().map(|o| o.messages[0].msg.message_id.clone()).expect("open");
        app.reply_to(Some(0), false);
        let o = app.open.as_ref().expect("open");
        assert_eq!(reply_place(&o.messages, &app.composer.as_ref().expect("composer").draft), 0, "{first}");
        frame(&mut app, 4);
        assert_eq!(app.scroll_back, Some((key, 60.0)), "where it was is kept while the reply is open");
        // Closing it goes back there.
        app.composer = None;
        frame(&mut app, 3);
        assert_eq!(app.scroll_back, None);
        assert_eq!(app.conv_offset, 60.0);
    }

    #[test]
    fn conversations_join_across_folders_and_keep_trash_apart() {
        let mut app = sample_app();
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

    #[test]
    fn a_reply_is_kept_undone_failed_and_sent() {
        let mut app = sample_app();
        app.refresh_convs();
        let find = |app: &MailApp, s: &str| app.convs.iter().find(|c| c.subject == s).map(|c| c.key);
        let lunch = find(&app, "Lunch on Friday?");
        app.select(lunch);
        app.reply_to(None, false);
        let c = app.composer.as_mut().expect("a reply under the conversation");
        assert_eq!(c.conv, lunch);
        c.draft.body = format!("Sounds good.{}", c.draft.body);
        // Leaving the conversation keeps the draft, and coming back brings it back.
        app.select(find(&app, "Q4 report draft"));
        assert!(app.composer.is_none());
        assert_eq!(app.caches[0].drafts().len(), 1);
        app.select(lunch);
        let id = app.composer.as_ref().map(|c| c.id.clone()).expect("the draft is back");
        // What was written, the signature and the quote come back apart.
        assert!(app.composer.as_ref().is_some_and(|c| c.draft.body == "Sounds good." && c.draft.quote.starts_with("On ") && c.draft.signature.is_empty()));
        // What's half typed in To is made a person before the message goes.
        if let Some(c) = app.composer.as_mut() {
            c.typing[1] = "kim@example.org".into();
        }
        // Undo brings it back to the composer.
        app.send();
        assert!(app.composer.is_none());
        assert_eq!(app.outgoing.len(), 1);
        assert!(app.lines.lines().any(|n| Fix::of(n) == Fix::Undo && n.text.starts_with("Sending to Sam Lee and 1 other in 5 seconds")));
        assert_eq!(app.outgoing[0].draft.cc, "kim@example.org");
        app.undo_send("rivet@example.com");
        assert_eq!(app.composer.as_ref().map(|c| c.id.as_str()), Some(id.as_str()));
        // A failed send comes back with the reason in plain words, and the draft stays.
        app.send();
        app.sent(&id, Err("The mail server won't send to sam@example.org: 550 5.1.1 User unknown".into()));
        assert!(app.composer.as_ref().and_then(|c| c.problem.as_ref()).is_some_and(|p| p.0.contains("won't deliver to sam@example.org")));
        assert_eq!(app.caches[0].drafts().len(), 1);
        // Sent: in the conversation at once, the draft gone, the message marked as answered.
        app.send();
        app.sent(&id, Ok(()));
        assert!(app.caches[0].drafts().is_empty());
        assert_eq!(app.conv(lunch.unwrap()).map(|c| c.items.len()), Some(4));
        assert_eq!(app.open.as_ref().map(|o| o.messages.len()), Some(4));
        assert!(app.caches[0].pending().iter().any(|a| matches!(a, Action::Flag { flag, .. } if flag == "\\Answered")));
        let _ = std::fs::remove_dir_all(crate::sample::root());
    }

    #[test]
    fn reply_all_leaves_out_every_address_of_mine() {
        let mut app = sample_app();
        app.refresh_convs();
        let offsite = app.convs.iter().find(|c| c.subject.contains("offsite")).map(|c| c.key);
        app.select(offsite);
        app.reply_to(None, true);
        let c = app.composer.as_ref().expect("a reply to everyone");
        let people = format!("{}, {}", c.draft.to, c.draft.cc);
        assert!(!people.is_empty() && !people.contains("rivet@example.com") && !people.contains("hello@example.com") && !people.contains("rivet@work.example"), "{people}");
        assert!(c.draft.subject.starts_with("Re: ") && !c.draft.subject.starts_with("Re: Re:"));
        let _ = std::fs::remove_dir_all(crate::sample::root());
    }

    #[test]
    fn drafts_in_the_drafts_folder_open_in_the_composer() {
        let mut app = sample_app();
        app.folder = "Drafts".into();
        app.refresh_convs();
        let garden = app.convs.iter().find(|c| c.subject == "Garden plans").expect("a reply left in Drafts");
        assert_eq!(garden.people, "To Priya Nair");
        assert_eq!(garden.items.len(), 1, "drafts keep to themselves");
        // A reply opens under its conversation, keeping who it answers.
        app.select(Some(garden.key));
        assert_eq!(app.folder, "INBOX");
        let c = app.composer.as_ref().expect("the draft in the composer");
        assert_eq!(c.kind, Writing::Reply);
        assert!(c.conv.is_some());
        assert_eq!(c.draft.in_reply_to, "garden@example.com");
        assert_eq!(c.draft.references, ["garden@example.com"]);
        assert!(c.draft.body.starts_with("Tomatoes along the fence works."));
        let id = c.id.clone();
        let on = app.caches[0].draft_on_server(&id).expect("taken with its copy on the server");
        assert_eq!((on.folder.as_str(), on.uid), ("Drafts", 10));
        assert!(app.caches[0].drafts_to_put().is_empty(), "unchanged, so nothing goes up");
        // Leaving it unchanged keeps it as it is; opening it again from Drafts finds the same one.
        app.select(app.convs.iter().find(|c| c.subject == "Q4 report draft").map(|c| c.key));
        assert!(app.composer.is_none());
        assert_eq!(app.caches[0].drafts().len(), 1);
        assert!(app.caches[0].drafts_to_put().is_empty());
        app.folder = "Drafts".into();
        app.refresh_convs();
        let garden = app.convs.iter().find(|c| c.subject == "Garden plans").map(|c| c.key);
        app.select(garden);
        assert_eq!(app.composer.as_ref().map(|c| c.id.as_str()), Some(id.as_str()));
        assert_eq!(app.caches[0].drafts().len(), 1);
        // Discard asks first, then deletes it here and from the Drafts folder.
        assert!(app.composer.as_ref().is_some_and(composer::asks_first), "asked first");
        let c = app.composer.take().unwrap();
        app.forget_draft(c.acct, &c.id);
        assert!(app.caches[0].drafts().is_empty());
        assert_eq!(app.caches[0].pending(), [Action::Delete { folder: "Drafts".into(), uids: vec![10], uidvalidity: 1 }]);
        app.folder = "Drafts".into();
        app.refresh_convs();
        assert!(app.convs.iter().all(|c| c.subject != "Garden plans"), "gone from the list at once");
        // A new message left there opens in place of the conversation.
        let gift = app.convs.iter().find(|c| c.subject == "A gift for Lee").map(|c| c.key);
        app.select(gift);
        let c = app.composer.as_ref().expect("the new message");
        assert_eq!((c.kind, c.conv), (Writing::New, None));
        assert_eq!(c.draft.to, "Sam Lee <sam@example.org>");
        assert_eq!(app.folder, "Drafts");
        let _ = std::fs::remove_dir_all(crate::sample::root());
    }

    #[test]
    fn the_setting_decides_where_replies_and_forwards_open() {
        let mut app = sample_app();
        app.refresh_convs();
        let lunch = app.convs.iter().find(|c| c.subject == "Lunch on Friday?").map(|c| c.key);
        app.select(lunch);
        let opened = |app: &mut MailApp, how: &str| {
            app.composer = None;
            match how {
                "reply" => app.reply_to(None, false),
                "reply-all" => app.reply_to(None, true),
                "forward" => app.forward_msg(None),
                _ => app.compose(Draft::default(), Writing::New),
            }
            app.composer.as_ref().map(|c| (c.conv.is_some(), c.popped)).expect(how)
        };
        for window in [false, true] {
            app.s.reply_window = window;
            for how in ["reply", "reply-all", "forward"] {
                assert_eq!(opened(&mut app, how), (true, window), "{how} with the window setting {window}");
            }
            // New messages open in place of the conversation either way.
            assert_eq!(opened(&mut app, "new"), (false, false));
        }
        let _ = std::fs::remove_dir_all(crate::sample::root());
    }
}
