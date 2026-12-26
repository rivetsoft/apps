//! The window: a sidebar of address books and groups, a list with a letter jump, and the
//! contact. The toolbar and sidebar are the chrome surface, and the list and detail are set
//! into it, as in Rivet Files.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::{Duration, Instant, SystemTime};

use eframe::egui::{self, Align, Color32, Pos2, Rect, Sense, Vec2};
use rivet_card::{Address, Contact, Day, Labeled, Photo, Reason, Store};
use rivet_look::a11y::{Access, Role};
use rivet_look::chooser::{Ask, Chooser, Filter};
use rivet_look::dialog::{self, Answer, Question};
use rivet_look::fonts::ui_font;
use rivet_look::glyphs::Glyph;
use rivet_look::icons::IconTheme;
use rivet_look::keys::Scope;
use rivet_look::list::{self, Lead};
use rivet_look::live::LiveLook;
use rivet_look::status::{self, Line};
use rivet_look::theme::{r_sm, r_xs};
use rivet_look::toolbar::{self, Icon};
use rivet_look::windows::{self, WinState};
use rivet_look::{empty, sidebar, widgets};
use rivet_menu::{AppMenu, Menus, Placement};

use crate::keys;
use crate::prefs::{Page, Prefs};
use crate::settings::Settings;

pub const ICON: rivet_look::app_icon::AppIcon = rivet_look::app_icon::AppIcon { program: "rivet-contacts", retro: include_str!("../data/rivet-contacts.svg"), modern: include_str!("../data/rivet-contacts-modern.svg") };

/// How often address books on a server are synced while the window is open.
const SYNC_EVERY: Duration = Duration::from_secs(5 * 60);

const COLORS: [[u8; 3]; 8] = [[0xe0, 0x57, 0x3f], [0x72, 0x87, 0xfd], [0x40, 0xa0, 0x2b], [0xdf, 0x8e, 0x1d], [0x88, 0x39, 0xef], [0x17, 0x92, 0x99], [0xea, 0x76, 0xcb], [0x7c, 0x7f, 0x93]];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Want {
    Import,
    Export,
    Photo,
}

/// What the sidebar is showing.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Side {
    All,
    Book(String),
    Group(String),
}

struct Row {
    book: String,
    uid: String,
    name: String,
    sub: String,
    letter: char,
    color: [u8; 3],
    photo: Option<Vec<u8>>,
}

struct Draft {
    book: String,
    contact: Contact,
    birthday: String,
    groups: String,
    /// Already in an address book (Delete is offered).
    saved: bool,
    focus: bool,
    problem: String,
}

#[derive(Clone)]
struct BookDraft {
    id: Option<String>,
    name: String,
    color: [u8; 3],
}

#[derive(Clone)]
struct MergeAsk {
    keep_book: String,
    keep_uid: String,
    drop_book: String,
    drop_uid: String,
    keep_name: String,
    drop_name: String,
    reason: Reason,
}

/// What came back from work done off the window's thread.
enum Job {
    Synced(Vec<(PathBuf, String)>),
    Added(Result<Vec<PathBuf>, String>),
}

/// Adding an account, run off the window's thread with a flag that stops it.
type AddWork = Box<dyn FnOnce(&AtomicBool) -> Result<Vec<std::path::PathBuf>, String> + Send>;

/// The Accounts window: the accounts here, and the setup every Rivet app shares for adding one.
struct AccountDraft {
    setup: rivet_accounts::ui::Setup,
    /// An account being added; set to stop waiting for the browser.
    busy: Option<Arc<AtomicBool>>,
    /// An account asked to be removed, waiting for the answer.
    removing: Option<(String, String)>,
}

impl Default for AccountDraft {
    fn default() -> AccountDraft {
        AccountDraft { setup: rivet_accounts::ui::Setup::new(Some(rivet_accounts::Service::Contacts)), busy: None, removing: None }
    }
}

impl AccountDraft {
    /// As a check shows it (`RIVET_CONTACTS_ACCOUNT`): sample accounts, at the list or a provider.
    fn sample(which: &str) -> AccountDraft {
        use rivet_accounts::hosts::{FASTMAIL, GOOGLE, ICLOUD};
        use rivet_accounts::ui::setup::sample_entry;
        use rivet_accounts::{Provider, Service};
        let usable = vec![sample_entry("rivet@gmail.com", GOOGLE, vec![Service::Calendar, Service::Mail], true), sample_entry("rivet@icloud.com", ICLOUD, vec![Service::Mail], false)];
        let s = rivet_accounts::ui::Setup::new(Some(Service::Contacts)).sample(&[Provider::Google], usable);
        let setup = match which {
            "google" => s.at(GOOGLE).sample_route("own").sample_fields("", "1234567890-abc.apps.googleusercontent.com"),
            "icloud" => s.at(ICLOUD).sample_fields("rivet@icloud.com", ""),
            "fastmail" => s.at(FASTMAIL).sample_fields("sam@fastmail.com", ""),
            _ => s,
        };
        AccountDraft { setup, ..Default::default() }
    }
}

/// What a key, a menu row or Quick Actions can ask for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cmd {
    NewContact,
    NewBook,
    NewGroup,
    Import,
    Export,
    Quit,
    FindDuplicates,
    Preferences,
    Accounts,
    SyncNow,
    Sidebar,
    MenuBar,
    Next,
    Previous,
    QuickActions,
    KeyboardShortcuts,
    About,
}

/// Each action and the command it runs.
const BINDINGS: &[(rivet_look::keys::Action, Cmd)] = &[
    (keys::NEW_CONTACT, Cmd::NewContact),
    (keys::NEW_BOOK, Cmd::NewBook),
    (keys::NEW_GROUP, Cmd::NewGroup),
    (keys::IMPORT, Cmd::Import),
    (keys::EXPORT, Cmd::Export),
    (keys::QUIT, Cmd::Quit),
    (keys::FIND_DUPLICATES, Cmd::FindDuplicates),
    (keys::PREFERENCES, Cmd::Preferences),
    (keys::ACCOUNTS, Cmd::Accounts),
    (keys::SYNC_NOW, Cmd::SyncNow),
    (keys::SIDEBAR, Cmd::Sidebar),
    (keys::MENU_BAR, Cmd::MenuBar),
    (keys::NEXT, Cmd::Next),
    (keys::PREVIOUS, Cmd::Previous),
    (keys::QUICK_ACTIONS, Cmd::QuickActions),
    (keys::KEYBOARD_SHORTCUTS, Cmd::KeyboardShortcuts),
    (keys::ABOUT, Cmd::About),
];

fn cmd_of(id: &str) -> Option<Cmd> {
    BINDINGS.iter().find(|(a, _)| a.id == id).map(|(_, c)| *c)
}

pub struct ContactsApp {
    pub look: LiveLook,
    pub s: Settings,
    store: Store,
    pub icons: IconTheme,
    query: String,
    side: Side,
    selected: Option<(String, String)>,
    /// Narrow windows show the contact instead of the list once one is opened.
    opened: bool,
    editor: Option<Draft>,
    editor_win: WinState,
    book_edit: Option<BookDraft>,
    book_win: WinState,
    group_new: Option<String>,
    drop_group: Option<String>,
    merge: Option<MergeAsk>,
    /// A contact asked to be deleted (address book, id, name), waiting for the answer.
    delete_contact: Option<(String, String, String)>,
    /// An address book asked to be deleted (id, name), waiting for the answer.
    delete_book: Option<(String, String)>,
    chooser: Chooser<Want>,
    photos: HashMap<String, egui::TextureHandle>,
    shot: Option<rivet_kit::Shot>,
    pub(crate) checking: bool,
    jump: Option<char>,
    ctx: egui::Context,
    lines: status::Lines,
    pub prefs: Prefs,
    appmenu: AppMenu,
    /// What later launches hand over: a file to import, a contact to open.
    inbox: Option<Receiver<rivet_xdg::instance::Message>>,
    drops: bool,
    stamp: Option<SystemTime>,
    /// The accounts store's change marker last looked at, so one removed in another app goes here too.
    accounts_seen: u64,
    import: Option<PathBuf>,
    job: Option<Receiver<Job>>,
    last_sync: Option<Instant>,
    /// Sync Now was chosen: say when it's done.
    sync_asked: bool,
    account: Option<AccountDraft>,
    account_win: WinState,
    /// Quick Actions (Ctrl+Shift+P), while it's open.
    quick: Option<rivet_look::quick::QuickPanel>,
}

impl ContactsApp {
    pub fn new(cc: &eframe::CreationContext, import: Option<PathBuf>, open_uid: Option<String>, shot: Option<rivet_kit::Shot>, inbox: Option<rivet_xdg::instance::Inbox>) -> ContactsApp {
        let checking = shot.is_some();
        let mut s = if checking { Settings::default() } else { Settings::load() };
        if checking && let Ok(v) = std::env::var("RIVET_CONTACTS_THEME") {
            s.look.for_shot(&v);
        }
        if checking && std::env::var_os("RIVET_CONTACTS_SIDEBAR").is_some_and(|v| v == "hidden") {
            s.show_sidebar = false;
        }
        let empty = checking && std::env::var_os("RIVET_CONTACTS_EMPTY").is_some();
        let root = if checking { crate::sample::root(empty) } else { s.root() };
        let store = Store::open(&root);
        let mut app = ContactsApp {
            look: LiveLook::new(),
            s,
            store,
            icons: IconTheme::new(""),
            query: String::new(),
            side: Side::All,
            selected: None,
            opened: false,
            editor: None,
            editor_win: WinState::new(1, Vec2::new(440.0, 560.0)),
            book_edit: None,
            book_win: WinState::new(2, Vec2::new(340.0, 220.0)),
            group_new: None,
            drop_group: None,
            merge: None,
            delete_contact: None,
            delete_book: None,
            chooser: Chooser::default(),
            photos: HashMap::new(),
            shot,
            checking,
            jump: None,
            ctx: cc.egui_ctx.clone(),
            lines: status::Lines::new(),
            prefs: Prefs::new(),
            appmenu: if checking { AppMenu::inert() } else { AppMenu::start() },
            inbox: inbox.map(|i| {
                let ctx = cc.egui_ctx.clone();
                i.serve(move || ctx.request_repaint())
            }),
            drops: false,
            stamp: None,
            accounts_seen: rivet_accounts::store::stamp(),
            import,
            job: None,
            last_sync: None,
            sync_asked: false,
            account: None,
            account_win: WinState::new(6, Vec2::new(420.0, 440.0)),
            quick: None,
        };
        if checking && !empty && std::env::var_os("RIVET_CONTACTS_SELECT").is_some() {
            app.select_named("Ada Okonkwo");
            app.opened = true;
        }
        if checking && std::env::var_os("RIVET_CONTACTS_EDIT").is_some() {
            app.select_named("Ada Okonkwo");
            app.edit_selected();
        }
        if checking && std::env::var_os("RIVET_CONTACTS_DELETE").is_some() {
            app.select_named("Ada Okonkwo");
            app.opened = true;
            app.ask_delete_selected();
        }
        if checking && let Ok(w) = std::env::var("RIVET_CONTACTS_ACCOUNT") {
            app.account = Some(AccountDraft::sample(&w));
        }
        if checking && let Ok(p) = std::env::var("RIVET_CONTACTS_PREFS") {
            app.open_prefs(Page::from_name(&p));
        }
        if !checking && let Some(uid) = open_uid {
            app.select_uid(&uid);
        }
        app
    }

    /// What a launch's arguments ask for, in a later launch's folder `dir`: a vCard file to
    /// import, and a contact to open (`--open UID`).
    fn take_message(&mut self, m: &rivet_xdg::instance::Message) {
        let args: Vec<String> = m.all("arg").map(String::from).collect();
        let (import, open) = wanted(&args, m.dir().as_deref());
        if let Some(path) = import {
            self.import_path(&path);
        }
        if let Some(uid) = open {
            self.select_uid(&uid);
        }
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }

    fn select_uid(&mut self, uid: &str) {
        for b in &self.store.books {
            if b.items.iter().any(|i| i.contact.uid == uid) {
                self.selected = Some((b.id.clone(), uid.to_string()));
                self.opened = true;
                self.side = Side::All;
                return;
            }
        }
    }

    fn select_named(&mut self, name: &str) {
        for b in &self.store.books {
            for item in &b.items {
                if item.contact.display_name() == name {
                    self.selected = Some((b.id.clone(), item.contact.uid.clone()));
                    return;
                }
            }
        }
    }

    fn icon(&mut self, ctx: &egui::Context, name: &str) -> Option<egui::TextureHandle> {
        self.icons.symbolic(ctx, name, 32)
    }

    fn say(&mut self, text: impl Into<String>, bad: bool) {
        let line = if bad { Line::problem(text, "", "") } else { Line::done(text) };
        self.lines.say(&self.ctx, line);
    }

    fn toggle_sidebar(&mut self) {
        self.s.show_sidebar = !self.s.show_sidebar;
        self.s.save();
    }

    fn toggle_menubar(&mut self) {
        self.s.show_menubar = !self.s.show_menubar;
        self.s.save();
    }

    fn ask_import(&mut self) {
        self.chooser.ask(Want::Import, Ask::open("Import Contacts").filter(Filter::new("vCard files").exts(&["vcf", "vcard"])));
    }

    fn new_book(&mut self) {
        self.book_edit = Some(BookDraft { id: None, name: String::new(), color: COLORS[self.store.books.len() % COLORS.len()] });
    }

    /// Ask before deleting the contact that's open.
    fn ask_delete_selected(&mut self) {
        let Some((book, uid)) = self.selected.clone() else { return };
        let name = self.contact(&book, &uid).map(|c| c.display_name()).unwrap_or_default();
        self.delete_contact = Some((book, uid, name));
    }

    /// A question is up over the window: the keys are its own.
    fn asking(&self) -> bool {
        self.delete_contact.is_some() || self.delete_book.is_some() || self.drop_group.is_some() || self.merge.is_some() || self.group_new.is_some() || self.account.as_ref().is_some_and(|a| a.removing.is_some())
    }

    /// The menus, written once: drawn as the menu bar, under the toolbar's menu button, or shown
    /// on Rivet Shell's panel.
    fn menus(&mut self, m: &mut Menus, ctx: &egui::Context) {
        m.menu("File", |m| {
            self.item(m, ctx, &keys::NEW_CONTACT, true);
            self.item(m, ctx, &keys::NEW_BOOK, true);
            self.item(m, ctx, &keys::NEW_GROUP, true);
            m.separator();
            self.item(m, ctx, &keys::IMPORT, true);
            self.item(m, ctx, &keys::EXPORT, !self.store.books.is_empty());
            m.separator();
            self.item(m, ctx, &keys::QUIT, true);
        });
        m.menu("Edit", |m| {
            self.item(m, ctx, &keys::FIND_DUPLICATES, true);
            m.separator();
            self.item(m, ctx, &keys::PREFERENCES, true);
        });
        m.menu("Accounts", |m| {
            self.item(m, ctx, &keys::ACCOUNTS, true);
            self.item(m, ctx, &keys::SYNC_NOW, self.can_sync());
        });
        m.menu("View", |m| {
            if m.action_check(&self.s.keys, &keys::SIDEBAR, self.s.show_sidebar) {
                self.toggle_sidebar();
            }
            if !m.recording() && m.action_check(&self.s.keys, &keys::MENU_BAR, self.s.show_menubar) {
                self.toggle_menubar();
            }
        });
        m.menu("Help", |m| {
            self.item(m, ctx, &keys::QUICK_ACTIONS, true);
            self.item(m, ctx, &keys::KEYBOARD_SHORTCUTS, true);
            self.item(m, ctx, &keys::ABOUT, true);
        });
    }

    /// A tooltip's words, with the action's key after them when it has one.
    fn tip(&self, text: &str, a: &rivet_look::keys::Action) -> String {
        match self.s.keys.shown(a) {
            k if k.is_empty() => text.to_string(),
            k => format!("{text} ({k})"),
        }
    }

    /// Whether Sync Now can start.
    fn can_sync(&self) -> bool {
        self.job.is_none() && rivet_card::sync::any_linked(&self.store.root)
    }

    /// A menu row for an action, with the key it has now.
    fn item(&mut self, m: &mut Menus, ctx: &egui::Context, a: &rivet_look::keys::Action, enabled: bool) {
        let Some(cmd) = cmd_of(a.id) else { return };
        if m.action(&self.s.keys, a, enabled) {
            self.run(ctx, cmd);
        }
    }

    /// Does what a key, a menu row or Quick Actions asked.
    fn run(&mut self, ctx: &egui::Context, cmd: Cmd) {
        match cmd {
            Cmd::NewContact if self.editor.is_none() => self.new_contact(),
            Cmd::NewBook => self.new_book(),
            Cmd::NewGroup => self.group_new = Some(String::new()),
            Cmd::Import => self.ask_import(),
            Cmd::Export if !self.store.books.is_empty() => self.chooser.ask(Want::Export, Ask::save("Export Contacts", "contacts.vcf")),
            Cmd::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Cmd::FindDuplicates => self.find_duplicates(),
            Cmd::Preferences => self.open_prefs(Page::Appearance),
            Cmd::Accounts => self.account = Some(AccountDraft::default()),
            Cmd::SyncNow if self.can_sync() => {
                self.sync_asked = true;
                self.start_sync();
            }
            Cmd::Sidebar => self.toggle_sidebar(),
            Cmd::MenuBar => self.toggle_menubar(),
            Cmd::Next => self.move_selection(true),
            Cmd::Previous => self.move_selection(false),
            Cmd::QuickActions => self.quick = Some(rivet_look::quick::QuickPanel::new()),
            Cmd::KeyboardShortcuts => self.open_prefs(Page::Keyboard),
            Cmd::About => self.open_prefs(Page::About),
            Cmd::NewContact | Cmd::Export | Cmd::SyncNow => {}
        }
    }

    /// Quick Actions, while it's open: every action, run by its name.
    fn quick_actions(&mut self, ctx: &egui::Context) {
        let Some(mut panel) = self.quick.take() else { return };
        let (bar, side) = (self.s.show_menubar, self.s.show_sidebar);
        let state = |a: &rivet_look::keys::Action| match cmd_of(a.id) {
            Some(Cmd::MenuBar) => Some(bar),
            Some(Cmd::Sidebar) => Some(side),
            _ => None,
        };
        match rivet_look::keys::quick_actions(ctx, &mut panel, &self.s.keys, &[keys::QUICK_ACTIONS.id], state) {
            Some(rivet_look::keys::Quick::Run(id)) => {
                if let Some(cmd) = cmd_of(id) {
                    self.run(ctx, cmd);
                }
            }
            Some(rivet_look::keys::Quick::Close) => {}
            None => self.quick = Some(panel),
        }
    }
}

impl eframe::App for ContactsApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.look.set_fonts(&ctx, "", "", "");
        self.look.set_style(self.s.look.style);
        self.look.frame(&ctx, &self.s.look.choice(), self.shot.is_none());
        rivet_look::crash::show_unseen(&ctx, &crate::CRASH);
        let appmenu = self.appmenu.clone();
        appmenu.keys(&ctx);
        appmenu.frame(&ctx, |m| self.menus(m, &ctx));
        self.chooser.watch(frame);
        if let Some((want, paths)) = self.chooser.show(&ctx) {
            self.chosen(want, paths);
        }
        if !self.drops && !self.checking {
            self.drops = true;
            rivet_kit::wldrop::start_for(frame, &ctx);
        }
        for path in rivet_kit::wldrop::show(&ctx, ctx.content_rect(), "Drop to import", "") {
            if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("vcf") || e.eq_ignore_ascii_case("vcard")) {
                self.import_path(&path);
            } else {
                self.say("Only vCard files can be imported.", true);
            }
        }
        let messages: Vec<rivet_xdg::instance::Message> = self.inbox.as_ref().map(|rx| rx.try_iter().collect()).unwrap_or_default();
        for m in &messages {
            self.take_message(m);
        }
        self.tend(&ctx);
        self.keys(&ctx);
        let v = ctx.global_style().visuals.clone();
        let chrome = v.panel_fill;
        let placement = self.appmenu.placement(self.s.show_menubar);
        if placement == Placement::Bar {
            let bar = egui::Frame::NONE.fill(chrome).inner_margin(egui::Margin::symmetric(6, 2));
            egui::Panel::top("contacts-menubar").show_separator_line(false).frame(bar).show(ui, |ui| {
                egui::MenuBar::new().ui(ui, |ui| self.menus(&mut Menus::draw(ui), &ctx));
            });
        }
        toolbar::panel("contacts-toolbar", chrome).show(ui, |ui| self.toolbar(ui, placement == Placement::Hamburger));
        let status = !self.lines.is_empty();
        if status {
            let _ = self.lines.panel(ui, "contacts-status");
        }
        let wide = ui.available_width() >= 860.0;
        let sidebar = self.s.show_sidebar && wide;
        if sidebar {
            egui::Panel::left("contacts-sidebar").show_separator_line(false).resizable(false).exact_size(sidebar::NAV_WIDTH).frame(sidebar::frame(&v)).show(ui, |ui| self.sidebar(ui));
        }
        let narrow = ui.available_width() < 700.0;
        let around = toolbar::Around { left: sidebar, right: false, bottom: status };
        let (outer, inner) = toolbar::inset(&v, around);
        egui::CentralPanel::default().frame(outer).show(ui, |ui| {
            inner.inner_margin(egui::Margin { left: 0, right: 0, top: 0, bottom: 0 }).show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                if self.store.books.is_empty() && self.query.is_empty() {
                    self.empty(ui);
                } else if narrow {
                    if self.opened && self.selected.is_some() {
                        egui::Frame::NONE.inner_margin(egui::Margin { left: 16, right: 16, top: 8, bottom: 12 }).show(ui, |ui| self.detail(ui));
                    } else {
                        self.list(ui);
                    }
                } else {
                    let full = ui.available_rect_before_wrap();
                    ui.allocate_rect(full, Sense::hover());
                    let list_w = 300.0_f32.min(full.width() * 0.42);
                    let list_rect = Rect::from_min_size(full.min, Vec2::new(list_w, full.height()));
                    let detail_rect = Rect::from_min_max(Pos2::new(list_rect.right(), full.top()), full.max);
                    let down = egui::Layout::top_down(egui::Align::Min);
                    ui.scope_builder(egui::UiBuilder::new().max_rect(list_rect).layout(down), |ui| self.list(ui));
                    ui.painter().vline(list_rect.right(), list_rect.y_range(), ui.visuals().widgets.noninteractive.bg_stroke);
                    ui.scope_builder(egui::UiBuilder::new().max_rect(detail_rect).layout(down), |ui| {
                        egui::Frame::NONE.inner_margin(egui::Margin { left: 18, right: 18, top: 12, bottom: 12 }).show(ui, |ui| self.detail(ui));
                    });
                }
            });
        });
        self.editor_window(&ctx);
        self.book_window(&ctx);
        self.account_window(&ctx);
        self.group_window(&ctx);
        self.drop_window(&ctx);
        self.merge_window(&ctx);
        self.delete_windows(&ctx);
        self.prefs_window(&ctx);
        self.quick_actions(&ctx);
        if let Some(shot) = self.shot.as_mut() {
            shot.step(&ctx);
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if !self.checking {
            self.s.save();
        }
        if self.checking {
            let _ = std::fs::remove_dir_all(&self.store.root);
        }
    }
}

impl ContactsApp {
    fn tend(&mut self, ctx: &egui::Context) {
        if let Some(path) = self.import.take() {
            self.import_path(&path);
        }
        if self.checking {
            return;
        }
        ctx.request_repaint_after(Duration::from_secs(2));
        let stamp = std::fs::metadata(&self.store.root).and_then(|m| m.modified()).ok();
        if self.stamp.is_some() && stamp != self.stamp {
            self.store.reload();
        }
        self.stamp = stamp;
        let seen = rivet_accounts::store::stamp();
        if seen != self.accounts_seen && self.job.is_none() {
            self.accounts_seen = seen;
            let gone = rivet_card::sync::let_go_of_removed(&self.store.root);
            if !gone.is_empty() {
                self.store.reload();
                self.say(format!("Removed {}", gone.join(", ")), false);
            }
        }
        self.take_job();
        if self.job.is_none() && self.last_sync.is_none_or(|t| t.elapsed() > SYNC_EVERY) && rivet_card::sync::any_linked(&self.store.root) {
            self.start_sync();
        }
    }

    /// Sync every address book that's on a server, off the window's thread.
    fn start_sync(&mut self) {
        let root = self.store.root.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(Job::Synced(rivet_card::sync::sync_all(&root).1));
        });
        self.job = Some(rx);
        self.last_sync = Some(Instant::now());
    }

    fn take_job(&mut self) {
        let Some(rx) = &self.job else { return };
        let job = match rx.try_recv() {
            Ok(job) => job,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => {
                self.job = None;
                return;
            }
        };
        self.job = None;
        match job {
            Job::Synced(failed) => {
                self.store.reload();
                if let Some((dir, why)) = failed.first() {
                    let name = self.store.books.iter().find(|b| &b.dir == dir).map(|b| b.name.clone()).unwrap_or_default();
                    self.say(format!("Couldn't sync {name}. {why}"), true);
                } else if self.sync_asked {
                    self.say("Contacts are up to date.", false);
                }
                self.sync_asked = false;
            }
            Job::Added(Ok(_)) => {
                self.account = None;
                self.store.reload();
                self.say("Account added. Its contacts are syncing.", false);
                self.start_sync();
            }
            Job::Added(Err(why)) => {
                if let Some(a) = self.account.as_mut() {
                    a.busy = None;
                    a.setup.busy = false;
                    a.setup.waiting = false;
                    a.setup.problem = Some(why).filter(|w| w != "Signing in was stopped.");
                }
            }
        }
    }

    /// Add an account off the window's thread: one already added on this computer, a sign-in
    /// in the browser, or an app password kept once for every app.
    fn start_add(&mut self, picked: rivet_accounts::ui::Picked) {
        use rivet_accounts::ui::Picked;
        use rivet_accounts::{Service, passwords, signins, verify};
        let Some(a) = self.account.as_mut() else { return };
        let root = self.store.root.clone();
        let stop = Arc::new(AtomicBool::new(false));
        a.setup.problem = None;
        let work: AddWork = match picked {
            Picked::Existing(e) => {
                a.setup.waiting = matches!(e.kind, rivet_accounts::store::Kind::SignIn(ref s) if !s.covers(Service::Contacts));
                Box::new(move |stop| rivet_card::sync::add_existing(&root, &e, stop))
            }
            Picked::SignIn { provider, client, own, .. } => {
                a.setup.waiting = true;
                Box::new(move |stop| {
                    let tokens = rivet_accounts::oauth::sign_in(provider, &client, Service::Contacts, stop)?;
                    if tokens.email.is_empty() {
                        return Err(format!("{} didn't say which account was signed in to.", provider.name()));
                    }
                    let s = signins::keep(provider, &tokens.email, &client, own, Service::Contacts, &tokens)?;
                    rivet_card::sync::add_signed_in(&root, &s, stop)
                })
            }
            Picked::Password { account, password } => {
                a.setup.busy = true;
                Box::new(move |_| {
                    verify::check(&account, &password, Some(Service::Contacts))?;
                    let kept = passwords::keep(&account, &password, Some(Service::Contacts))?;
                    rivet_card::sync::add_shared(&root, &kept, "").inspect_err(|_| passwords::release(&kept.id, Service::Contacts))
                })
            }
            Picked::Cancel | Picked::Lookup(_) | Picked::Extra(_) => return,
        };
        a.busy = Some(stop.clone());
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(Job::Added(work(&stop)));
        });
        self.job = Some(rx);
    }

    /// The keys, while no question, Preferences or Quick Actions is up; Next and Previous only
    /// while no text field has the keyboard.
    fn keys(&mut self, ctx: &egui::Context) {
        if self.asking() || self.prefs.open || self.quick.is_some() {
            return;
        }
        let typing = ctx.memory(|m| m.focused().is_some());
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if self.editor.is_some() {
                self.editor = None;
            } else if !self.query.is_empty() {
                self.query.clear();
            } else {
                self.opened = false;
            }
        }
        let hits = self.s.keys.take(ctx, |s| match s {
            Scope::Window => true,
            Scope::Browse => !typing,
            Scope::Text => false,
        });
        for cmd in hits.into_iter().filter_map(cmd_of) {
            self.run(ctx, cmd);
        }
    }

    fn move_selection(&mut self, down: bool) {
        let rows = self.rows();
        if rows.is_empty() {
            return;
        }
        let pos = self.selected.as_ref().and_then(|(b, u)| rows.iter().position(|r| &r.book == b && &r.uid == u));
        let next = match pos {
            Some(p) if down => (p + 1).min(rows.len() - 1),
            Some(p) => p.saturating_sub(1),
            None => 0,
        };
        self.selected = Some((rows[next].book.clone(), rows[next].uid.clone()));
        self.opened = true;
    }

    fn toolbar(&mut self, ui: &mut egui::Ui, hamburger: bool) {
        use rivet_look::toolbar::{BUTTON, GROUP_GAP, SPACING};
        let ctx = ui.ctx().clone();
        let narrow = ui.available_width() < 780.0;
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = SPACING;
            let on = self.s.show_sidebar;
            let t = self.icon(&ctx, "sidebar-show-symbolic");
            if toolbar::icon_button(ui, icon_or(t.as_ref(), Glyph::Sidebar), "", if on { "Hide the sidebar" } else { "Show the sidebar" }, true, false, true, BUTTON).clicked() {
                self.toggle_sidebar();
            }
            if self.opened && narrow {
                let t = self.icon(&ctx, "go-previous-symbolic");
                if toolbar::icon_button(ui, icon_or(t.as_ref(), Glyph::Back), "", "Back to the list", true, false, true, BUTTON).clicked() {
                    self.opened = false;
                }
            }
            ui.add_space(GROUP_GAP - SPACING);
            let t = self.icon(&ctx, "list-add-symbolic");
            if toolbar::icon_button(ui, icon_or(t.as_ref(), Glyph::Add), "", &self.tip("New contact", &keys::NEW_CONTACT), true, false, true, BUTTON).clicked() {
                self.new_contact();
            }
            ui.add_space(8.0);
            let menu = if hamburger { BUTTON.x + SPACING + GROUP_GAP } else { 0.0 };
            let w = (ui.available_width() - menu).max(80.0);
            let v = ui.visuals().clone();
            let find = self.icon(&ctx, "edit-find-symbolic");
            toolbar::location_frame(&v, None).show(ui, |ui| {
                rivet_look::search::SearchBox::new(&mut self.query, "contacts-search", "Search").width(w - 8.0).icon(find.as_ref()).show(ui);
            });
            if hamburger {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    rivet_menu::hamburger(ui, "Menu", |m| self.menus(m, &ctx));
                });
            }
        });
    }

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        let ctx = ui.ctx().clone();
        egui::ScrollArea::vertical().id_salt("contacts-sidebar").auto_shrink([false, false]).show(ui, |ui| {
            let all = self.icons.symbol(&ctx, &["system-users-symbolic", "avatar-default-symbolic"], 16.0);
            let count = self.store.books.iter().map(|b| b.items.len()).sum::<usize>().to_string();
            if sidebar::row(ui, all.as_ref(), "All Contacts", &count, matches!(self.side, Side::All)).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                self.pick_side(Side::All);
            }
            ui.add_space(12.0);
            sidebar::heading(ui, "Address Books");
            if self.store.books.is_empty() {
                ui.label(egui::RichText::new("No address books yet.").size(12.5 * rivet_look::fonts::scale()).color(v.weak_text_color()));
            }
            let books: Vec<(String, String, Option<[u8; 3]>, usize)> = self.store.books.iter().map(|b| (b.id.clone(), b.name.clone(), b.color, b.items.len())).collect();
            for (id, name, color, n) in books {
                let selected = matches!(&self.side, Side::Book(b) if b == &id);
                let n = n.to_string();
                let resp = list::Row::new(&name).lead(Lead::Swatch(rgb(color.unwrap_or(COLORS[0])))).detail(&n).selected(selected).on(v.panel_fill).show(ui).on_hover_cursor(egui::CursorIcon::PointingHand);
                if resp.clicked() {
                    self.pick_side(Side::Book(id.clone()));
                }
                rivet_menu::context(&resp, |m| {
                    if m.item("Rename…", "", true) {
                        self.book_edit = Some(BookDraft { id: Some(id.clone()), name: name.clone(), color: color.unwrap_or(COLORS[0]) });
                    }
                    if m.item("Delete Address Book…", "", true) {
                        self.delete_book = Some((id.clone(), name.clone()));
                    }
                });
            }
            ui.add_space(12.0);
            sidebar::heading(ui, "Groups");
            let mut groups = self.store.groups();
            for g in &self.s.groups {
                if !groups.iter().any(|h| h.eq_ignore_ascii_case(g)) {
                    groups.push(g.clone());
                }
            }
            groups.sort_by_key(|g| g.to_lowercase());
            if groups.is_empty() {
                ui.label(egui::RichText::new("No groups yet.").size(12.5 * rivet_look::fonts::scale()).color(v.weak_text_color()));
            }
            let tag = self.icons.symbol(&ctx, &["tag-symbolic", "folder-symbolic"], 16.0);
            for g in groups {
                let selected = matches!(&self.side, Side::Group(n) if n.eq_ignore_ascii_case(&g));
                let resp = sidebar::row(ui, tag.as_ref(), &g, "", selected).on_hover_cursor(egui::CursorIcon::PointingHand);
                if resp.clicked() {
                    self.pick_side(Side::Group(g.clone()));
                }
                rivet_menu::context(&resp, |m| {
                    if m.item("Remove Group…", "", true) {
                        self.drop_group = Some(g.clone());
                    }
                });
            }
        });
    }

    fn pick_side(&mut self, side: Side) {
        self.side = side;
        self.selected = None;
        self.opened = false;
    }

    fn list(&mut self, ui: &mut egui::Ui) {
        let rows = self.rows();
        let letters = letters_of(&rows);
        let jump = self.jump;
        let full = ui.available_rect_before_wrap();
        ui.allocate_rect(full, Sense::hover());
        let rail = 28.0;
        let list_rect = Rect::from_min_max(full.min, Pos2::new((full.right() - rail).max(full.left()), full.bottom()));
        let rail_rect = Rect::from_min_max(Pos2::new(list_rect.right(), full.top()), full.max);
        let down = egui::Layout::top_down(egui::Align::Min);
        ui.scope_builder(egui::UiBuilder::new().max_rect(list_rect).layout(down), |ui| {
            egui::ScrollArea::vertical().id_salt("contacts-list").auto_shrink([false, false]).show(ui, |ui| {
                if rows.is_empty() {
                    if self.query.is_empty() {
                        sidebar::empty(ui, "No one here yet", "");
                    } else {
                        sidebar::empty(ui, "No contacts match", "");
                    }
                    return;
                }
                let mut last = '#';
                for (i, row) in rows.iter().enumerate() {
                    let first = row.letter != last;
                    last = row.letter;
                    let selected = self.selected.as_ref().is_some_and(|(b, u)| b == &row.book && u == &row.uid);
                    let resp = self.row(ui, row, selected);
                    if resp.clicked() {
                        self.selected = Some((row.book.clone(), row.uid.clone()));
                        self.opened = true;
                    }
                    if jump == Some(row.letter) && (first || i == 0) {
                        resp.scroll_to_me(Some(Align::TOP));
                        self.jump = None;
                    }
                }
            });
        });
        self.letter_rail(ui, &letters, rail_rect);
    }

    fn row(&mut self, ui: &mut egui::Ui, row: &Row, selected: bool) -> egui::Response {
        let v = ui.visuals().clone();
        let sub = if row.sub.is_empty() { " " } else { row.sub.as_str() };
        let resp = list::Row::new(&row.name).second(sub).lead(Lead::Avatar { name: &row.name, color: rgb(row.color) }).selected(selected).on(v.extreme_bg_color).show(ui);
        if let Some(bytes) = row.photo.as_deref() {
            let r = resp.rect;
            let avatar = Rect::from_center_size(Pos2::new(r.left() + 24.0, r.center().y), Vec2::splat(32.0));
            self.paint_photo(&ui.painter_at(r), avatar, row.color, bytes, &row.uid);
        }
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    }

    fn letter_rail(&mut self, ui: &mut egui::Ui, letters: &[char], r: Rect) {
        let v = ui.visuals().clone();
        if letters.is_empty() {
            return;
        }
        let h = 26.0;
        let top = r.top() + 6.0;
        for (i, ch) in letters.iter().enumerate() {
            let rect = Rect::from_min_size(Pos2::new(r.left(), top + i as f32 * h), Vec2::new(16.0, h));
            let resp = ui.interact(rect, egui::Id::unique(("letter", *ch)), Sense::click()).role(Role::Button, format!("Jump to {ch}"));
            if resp.hovered() {
                ui.painter().rect_filled(rect, r_xs(), list::hover_fill(&v, v.extreme_bg_color));
            }
            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, ch.to_string(), ui_font(10.0), v.weak_text_color());
            if resp.clicked() {
                self.jump = Some(*ch);
            }
        }
    }

    fn detail(&mut self, ui: &mut egui::Ui) {
        let Some((book, uid)) = self.selected.clone() else {
            sidebar::empty(ui, "No contact selected", "Choose someone in the list.");
            return;
        };
        let Some(contact) = self.contact(&book, &uid).cloned() else {
            ui.label("That contact is no longer here.");
            return;
        };
        let color = self.book_color(&book);
        let v = ui.visuals().clone();
        egui::ScrollArea::vertical().id_salt("contacts-detail").auto_shrink([false, false]).show(ui, |ui| {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(72.0), Sense::hover());
                self.paint_avatar(&ui.painter_at(r), r, &contact.display_name(), color, contact.photo.as_ref().map(|p| p.bytes.as_slice()), &contact.uid);
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new(contact.display_name()).font(ui_font(22.0)).color(v.strong_text_color()));
                    let org = [contact.org.as_str(), contact.title.as_str()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
                    if !org.is_empty() {
                        ui.label(egui::RichText::new(org).color(v.weak_text_color()));
                    }
                });
            });
            ui.add_space(16.0);
            for e in &contact.emails {
                let value = e.value.clone();
                if self.field_row(ui, "mail-unread-symbolic", &value, &kind_label(&e.kinds)) {
                    self.open_mail(&value);
                }
            }
            for p in &contact.phones {
                let value = p.value.clone();
                if self.field_row(ui, "call-start-symbolic", &value, &kind_label(&p.kinds)) {
                    self.open_phone(&value);
                }
            }
            for a in &contact.addresses {
                let line = a.line();
                if line.is_empty() {
                    continue;
                }
                if self.field_row(ui, "mark-location-symbolic", &line, &kind_label(&a.kinds)) {
                    self.open_place(&line);
                }
            }
            if let Some(day) = contact.birthday {
                self.field_row(ui, "x-office-calendar-symbolic", &day_text(day), "Birthday");
            }
            if !contact.notes.is_empty() {
                ui.add_space(8.0);
                ui.label(egui::RichText::new(&contact.notes).size(13.5 * rivet_look::fonts::scale()));
            }
            if !contact.categories.is_empty() {
                ui.add_space(8.0);
                ui.label(egui::RichText::new(contact.categories.join(", ")).size(12.5 * rivet_look::fonts::scale()).color(v.weak_text_color()));
            }
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                if ui.button("Edit").clicked() {
                    self.edit_selected();
                }
                if ui.button("Delete…").clicked() {
                    self.ask_delete_selected();
                }
            });
        });
    }

    fn field_row(&mut self, ui: &mut egui::Ui, icon: &str, value: &str, kind: &str) -> bool {
        let v = ui.visuals().clone();
        let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.0), Sense::click());
        if resp.hovered() {
            ui.painter().rect_filled(r, r_sm(), list::hover_fill(&v, v.extreme_bg_color));
        }
        let tex = self.icon(ui.ctx(), icon);
        if let Some(t) = &tex {
            ui.painter().image(t.id(), Rect::from_center_size(Pos2::new(r.left() + 12.0, r.center().y), Vec2::splat(16.0)), Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), v.weak_text_color());
        }
        let kind_w = if kind.is_empty() { 0.0 } else { 72.0 };
        let galley = ui.painter().layout(value.to_string(), ui_font(13.5), v.text_color(), (r.width() - 36.0 - kind_w).max(40.0));
        ui.painter().galley(Pos2::new(r.left() + 28.0, r.center().y - galley.size().y / 2.0), galley, v.text_color());
        if !kind.is_empty() {
            ui.painter().text(Pos2::new(r.right() - 8.0, r.center().y), egui::Align2::RIGHT_CENTER, kind, ui_font(12.0), v.weak_text_color());
        }
        let name = if kind.is_empty() { value.to_string() } else { format!("{value}, {kind}") };
        resp.role(Role::Button, name).on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
    }

    fn empty(&mut self, ui: &mut egui::Ui) {
        let icon = self.icons.symbol(ui.ctx(), &["x-office-address-book-symbolic", "avatar-default-symbolic"], 48.0);
        if empty::page(ui, icon.as_ref(), "No contacts yet", "Add someone, or import a vCard file.", "New Contact") {
            self.new_contact();
        }
        ui.vertical_centered(|ui| {
            ui.add_space(4.0);
            if ui.button("Import Contacts…").clicked() {
                self.ask_import();
            }
        });
    }

    /// A person's picture: their photo, or their initials on their address book's color. Photos
    /// are Contacts' own, since \`widgets::paint_avatar\` draws initials only.
    fn paint_avatar(&mut self, p: &egui::Painter, r: Rect, name: &str, color: [u8; 3], photo: Option<&[u8]>, uid: &str) {
        if let Some(bytes) = photo
            && self.paint_photo(p, r, color, bytes, uid)
        {
            return;
        }
        widgets::paint_avatar(p, &p.ctx().global_style().visuals, r.center(), r.width() / 2.0, name, rgb(color));
    }

    /// Paint a contact's photo in the circle \`r\`, ringed in \`color\`. False when it can't be read.
    fn paint_photo(&mut self, p: &egui::Painter, r: Rect, color: [u8; 3], bytes: &[u8], uid: &str) -> bool {
        let ctx = p.ctx().clone();
        let Some(tex) = self.photo_tex(&ctx, uid, bytes) else { return false };
        p.image(tex.id(), r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        p.circle_stroke(r.center(), r.width() / 2.0 - 0.5, egui::Stroke::new(1.0, rgb(color)));
        true
    }

    fn photo_tex(&mut self, ctx: &egui::Context, uid: &str, bytes: &[u8]) -> Option<egui::TextureHandle> {
        let key = format!("{uid}:{}:{}", bytes.len(), bytes.first().copied().unwrap_or(0));
        if let Some(t) = self.photos.get(&key) {
            return Some(t.clone());
        }
        let img = circle_crop(image::load_from_memory(bytes).ok()?.into_rgba8());
        let size = [img.width() as usize, img.height() as usize];
        let color = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
        let tex = ctx.load_texture(key.clone(), color, egui::TextureOptions::LINEAR);
        self.photos.insert(key, tex.clone());
        Some(tex)
    }

    fn rows(&self) -> Vec<Row> {
        let q = self.query.trim();
        let (book, group) = match &self.side {
            Side::All => (None, None),
            Side::Book(id) => (Some(id.as_str()), None),
            Side::Group(g) => (None, Some(g.as_str())),
        };
        let mut rows = Vec::new();
        for (bi, ii) in self.store.people(book, group) {
            let b = &self.store.books[bi];
            let c = &b.items[ii].contact;
            if !q.is_empty() && c.rank(q).is_none() {
                continue;
            }
            let sub = c.emails.first().map(|e| e.value.clone()).or_else(|| (!c.org.is_empty()).then(|| c.org.clone())).unwrap_or_default();
            rows.push(Row { book: b.id.clone(), uid: c.uid.clone(), name: c.display_name(), sub, letter: c.letter(), color: b.color.unwrap_or(COLORS[bi % COLORS.len()]), photo: c.photo.as_ref().map(|p| p.bytes.clone()) });
        }
        if !q.is_empty() {
            rows.sort_by(|a, b| {
                let sa = self.rank_of(&a.book, &a.uid);
                let sb = self.rank_of(&b.book, &b.uid);
                sb.cmp(&sa).then(a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            });
        }
        rows
    }

    fn rank_of(&self, book: &str, uid: &str) -> i32 {
        self.contact(book, uid).and_then(|c| c.rank(&self.query)).unwrap_or(0)
    }

    fn contact(&self, book: &str, uid: &str) -> Option<&Contact> {
        self.store.book(book)?.items.iter().find(|i| i.contact.uid == uid).map(|i| &i.contact)
    }

    fn book_color(&self, id: &str) -> [u8; 3] {
        self.store.book(id).and_then(|b| b.color).unwrap_or(COLORS[0])
    }

    fn writable_book(&mut self) -> String {
        if let Side::Book(id) = &self.side
            && self.store.book(id).is_some_and(|b| !b.read_only)
        {
            return id.clone();
        }
        if let Some(b) = self.store.books.iter().find(|b| !b.read_only) {
            return b.id.clone();
        }
        self.store.create_book("Personal", Some(COLORS[1])).unwrap_or_else(|_| "personal".into())
    }

    fn new_contact(&mut self) {
        let book = self.writable_book();
        let mut contact = Contact::new();
        if let Side::Group(g) = &self.side {
            contact.categories.push(g.clone());
        }
        let groups = contact.categories.join(", ");
        self.editor = Some(Draft { book, contact, birthday: String::new(), groups, saved: false, focus: true, problem: String::new() });
    }

    fn edit_selected(&mut self) {
        let Some((book, uid)) = self.selected.clone() else {
            self.new_contact();
            return;
        };
        let Some(contact) = self.contact(&book, &uid).cloned() else { return };
        let birthday = contact.birthday.map(day_edit).unwrap_or_default();
        let groups = contact.categories.join(", ");
        self.editor = Some(Draft { book, contact, birthday, groups, saved: true, focus: false, problem: String::new() });
    }

    fn chosen(&mut self, want: Want, paths: Vec<PathBuf>) {
        let Some(path) = paths.into_iter().next() else { return };
        match want {
            Want::Import => self.import_path(&path),
            Want::Export => self.export_to(&path),
            Want::Photo => self.set_photo(&path),
        }
    }

    fn import_path(&mut self, path: &Path) {
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(_) => {
                self.say("Couldn't read that file. Choose a vCard file and try again.", true);
                return;
            }
        };
        let book = self.writable_book();
        match self.store.import_text(&book, &text) {
            Ok(0) => self.say("That file has no contacts.", true),
            Ok(1) => self.say("Imported 1 contact.", false),
            Ok(n) => self.say(format!("Imported {n} contacts."), false),
            Err(_) => self.say("Couldn't save the contacts. Check that the address book can be written, then try again.", true),
        }
    }

    fn export_to(&mut self, path: &Path) {
        let text = match &self.side {
            Side::Book(id) => self.store.export_book(id).unwrap_or_default(),
            _ => self.store.books.iter().filter_map(|b| self.store.export_book(&b.id)).collect(),
        };
        match std::fs::write(path, text) {
            Ok(()) => {
                let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "the file".into());
                self.say(format!("Saved {name}."), false);
            }
            Err(_) => self.say("Couldn't save the file. Choose another folder and try again.", true),
        }
    }

    fn set_photo(&mut self, path: &Path) {
        let Some(draft) = self.editor.as_mut() else { return };
        match photo_from(path) {
            Ok(photo) => {
                draft.contact.photo = Some(photo);
                draft.contact.photo_clear = false;
            }
            Err(()) => draft.problem = "Couldn't use that picture. Choose a JPEG or PNG and try again.".into(),
        }
    }

    fn open_mail(&mut self, addr: &str) {
        let url = format!("mailto:{addr}");
        let result = if let Some(bin) = rivet_xdg::launch::rivet_program("rivet-mail") { rivet_xdg::launch::spawn(&bin, &[url]) } else { rivet_xdg::launch::open_url(&url) };
        if result.is_err() {
            self.say("Couldn't open a mail app. Install Rivet Mail, or set one, then try again.", true);
        }
    }

    fn open_phone(&mut self, number: &str) {
        let digits: String = number.chars().filter(|c| c.is_ascii_digit() || *c == '+').collect();
        if rivet_xdg::launch::open_url(&format!("tel:{digits}")).is_err() {
            self.say("Couldn't open that number. Set an app for it, then try again.", true);
        }
    }

    fn open_place(&mut self, line: &str) {
        if rivet_xdg::launch::open_url(&format!("geo:0,0?q={}", encode(line))).is_err() {
            self.say("Couldn't open that place. Set an app for it, then try again.", true);
        }
    }

    fn find_duplicates(&mut self) {
        let Some(d) = self.store.duplicates().into_iter().next() else {
            self.say("No duplicates.", false);
            return;
        };
        let keep = &self.store.books[d.a.0].items[d.a.1];
        let drop = &self.store.books[d.b.0].items[d.b.1];
        self.merge =
            Some(MergeAsk { keep_book: self.store.books[d.a.0].id.clone(), keep_uid: keep.contact.uid.clone(), drop_book: self.store.books[d.b.0].id.clone(), drop_uid: drop.contact.uid.clone(), keep_name: keep.contact.display_name(), drop_name: drop.contact.display_name(), reason: d.reason });
    }

    fn editor_window(&mut self, ctx: &egui::Context) {
        if self.editor.is_none() {
            return;
        }
        let title = if self.editor.as_ref().is_some_and(|d| d.saved) { "Contact" } else { "New Contact" };
        let chrome = windows::Chrome { title: title.into(), icon: None, close: None, flush: false };
        let area = ctx.content_rect().shrink(16.0);
        let mut act: Option<&'static str> = None;
        let mut pick_photo = false;
        let mut win = std::mem::replace(&mut self.editor_win, WinState::new(1, Vec2::ZERO));
        let books: Vec<(String, String)> = self.store.books.iter().filter(|b| !b.read_only).map(|b| (b.id.clone(), b.name.clone())).collect();
        let Some(draft) = self.editor.as_mut() else { return };
        let shown = windows::show(ctx, &mut win, &chrome, area, Vec2::new(380.0, 420.0), |ui| {
            egui::ScrollArea::vertical().id_salt("contact-editor").max_height((area.height() - 120.0).max(200.0)).show(ui, |ui| {
                let name = ui.add(egui::TextEdit::singleline(&mut draft.contact.formatted).hint_text("Name").font(ui_font(16.0)).desired_width(f32::INFINITY)).accessible_name("Name");
                if draft.focus {
                    draft.focus = false;
                    name.request_focus();
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut draft.contact.name.given).hint_text("Given name").desired_width(ui.available_width() / 2.0 - 6.0)).accessible_name("Given name");
                    ui.add(egui::TextEdit::singleline(&mut draft.contact.name.family).hint_text("Family name").desired_width(f32::INFINITY)).accessible_name("Family name");
                });
                ui.add_space(8.0);
                labeled_list(ui, "Email", &mut draft.contact.emails, &["home", "work", "other"]);
                if ui.button("Add Email").clicked() {
                    draft.contact.emails.push(Labeled { kinds: vec!["home".into()], ..Labeled::default() });
                }
                ui.add_space(6.0);
                labeled_list(ui, "Phone", &mut draft.contact.phones, &["mobile", "home", "work", "other"]);
                if ui.button("Add Phone").clicked() {
                    draft.contact.phones.push(Labeled { kinds: vec!["mobile".into()], ..Labeled::default() });
                }
                ui.add_space(6.0);
                address_list(ui, &mut draft.contact.addresses);
                if ui.button("Add Address").clicked() {
                    draft.contact.addresses.push(Address { kinds: vec!["home".into()], ..Address::default() });
                }
                ui.add_space(8.0);
                egui::Grid::new("contact-fields").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
                    ui.label("Birthday");
                    ui.add(egui::TextEdit::singleline(&mut draft.birthday).hint_text("1990-05-12").desired_width(140.0)).accessible_name("Birthday");
                    ui.end_row();
                    ui.label("Organization");
                    ui.add(egui::TextEdit::singleline(&mut draft.contact.org).desired_width(f32::INFINITY)).accessible_name("Organization");
                    ui.end_row();
                    ui.label("Job title");
                    ui.add(egui::TextEdit::singleline(&mut draft.contact.title).desired_width(f32::INFINITY)).accessible_name("Job title");
                    ui.end_row();
                    ui.label("Groups");
                    ui.add(egui::TextEdit::singleline(&mut draft.groups).hint_text("Friends, Work").desired_width(f32::INFINITY)).accessible_name("Groups");
                    ui.end_row();
                    if books.len() > 1 {
                        ui.label("Address book");
                        let name = books.iter().find(|(id, _)| id == &draft.book).map(|(_, n)| n.clone()).unwrap_or_else(|| "Personal".into());
                        egui::ComboBox::from_id_salt("contact-book").selected_text(name).width(180.0).show_ui(ui, |ui| {
                            for (id, n) in &books {
                                ui.selectable_value(&mut draft.book, id.clone(), n);
                            }
                        });
                        ui.end_row();
                    }
                });
                ui.add_space(4.0);
                ui.add(egui::TextEdit::multiline(&mut draft.contact.notes).desired_rows(3).desired_width(f32::INFINITY).hint_text("Notes")).accessible_name("Notes");
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button("Choose Photo").clicked() {
                        pick_photo = true;
                    }
                    if draft.contact.photo.is_some() && ui.button("Remove Photo").clicked() {
                        draft.contact.photo = None;
                        draft.contact.photo_clear = true;
                    }
                });
            });
            if !draft.problem.is_empty() {
                ui.add_space(4.0);
                ui.label(egui::RichText::new(&draft.problem).color(rivet_look::theme::status(ui.ctx()).danger).size(12.5 * rivet_look::fonts::scale()));
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if draft.saved && ui.button("Delete…").clicked() {
                    act = Some("delete");
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::primary_button(ui, "Save").clicked() {
                        act = Some("save");
                    }
                    if ui.button("Cancel").clicked() {
                        act = Some("cancel");
                    }
                });
            });
        });
        self.editor_win = win;
        if pick_photo {
            self.chooser.ask(Want::Photo, Ask::open("Choose Photo").filter(Filter::pictures()));
        }
        if !shown.open {
            self.editor = None;
            return;
        }
        match act {
            Some("save") => self.save_editor(),
            Some("delete") => {
                if let Some(d) = self.editor.as_ref() {
                    self.delete_contact = Some((d.book.clone(), d.contact.uid.clone(), d.contact.display_name()));
                }
            }
            Some("cancel") => self.editor = None,
            _ => {}
        }
    }

    fn save_editor(&mut self) {
        let Some(draft) = self.editor.as_mut() else { return };
        if !draft.birthday.trim().is_empty() {
            match Day::parse(&draft.birthday) {
                Some(day) => draft.contact.birthday = Some(day),
                None => {
                    draft.problem = "Use a date like 1990-05-12.".into();
                    return;
                }
            }
        } else {
            draft.contact.birthday = None;
        }
        draft.contact.categories = draft.groups.split(',').map(|g| g.trim().to_string()).filter(|g| !g.is_empty()).collect();
        if draft.contact.formatted.trim().is_empty() {
            draft.contact.formatted = format!("{} {}", draft.contact.name.given.trim(), draft.contact.name.family.trim()).trim().to_string();
        }
        if draft.contact.display_name().is_empty() && draft.contact.emails.is_empty() && draft.contact.phones.is_empty() {
            draft.problem = "Add a name.".into();
            return;
        }
        let book = draft.book.clone();
        let contact = draft.contact.clone();
        if self.store.book(&book).is_none() {
            let _ = self.store.create_book("Personal", Some(COLORS[1]));
        }
        let book = if self.store.book(&book).is_some() { book } else { self.store.books.first().map(|b| b.id.clone()).unwrap_or_default() };
        match self.store.save(&book, &contact) {
            Ok(()) => {
                self.selected = Some((book, contact.uid));
                self.opened = true;
                self.editor = None;
            }
            Err(_) => {
                if let Some(d) = self.editor.as_mut() {
                    d.problem = "Couldn't save the contact. Check that the address book can be written, then try again.".into();
                }
            }
        }
    }

    fn delete_now(&mut self, book: &str, uid: &str) {
        if self.store.remove(book, uid).is_err() {
            self.say("Couldn't delete the contact. Check that the address book can be written, then try again.", true);
            return;
        }
        if self.editor.as_ref().is_some_and(|d| d.contact.uid == uid) {
            self.editor = None;
        }
        if self.selected.as_ref().is_some_and(|(_, u)| u == uid) {
            self.selected = None;
            self.opened = false;
        }
    }

    /// The questions before deleting a contact or an address book.
    fn delete_windows(&mut self, ctx: &egui::Context) {
        if let Some((book, uid, name)) = self.delete_contact.clone() {
            let title = if name.is_empty() { "Delete this contact?".to_string() } else { format!("Delete {name}?") };
            let q = Question::danger(&title, "Delete Contact").line("It's removed from the address book. This can't be undone.");
            if let Some(a) = dialog::confirm(ctx, "contacts-delete", &q) {
                self.delete_contact = None;
                if a == Answer::Yes {
                    self.delete_now(&book, &uid);
                }
            }
        }
        if let Some((id, name)) = self.delete_book.clone() {
            let title = format!("Delete {name}?");
            let q = Question::danger(&title, "Delete Address Book").line("Its contacts are removed. This can't be undone.");
            if let Some(a) = dialog::confirm(ctx, "contacts-delete-book", &q) {
                self.delete_book = None;
                if a == Answer::Yes {
                    if self.store.delete_book(&id).is_err() {
                        self.say("Couldn't delete the address book. Check that it can be written, then try again.", true);
                    }
                    if matches!(&self.side, Side::Book(b) if b == &id) {
                        self.side = Side::All;
                    }
                    if self.book_edit.as_ref().is_some_and(|d| d.id.as_deref() == Some(id.as_str())) {
                        self.book_edit = None;
                    }
                }
            }
        }
    }

    fn book_window(&mut self, ctx: &egui::Context) {
        if self.book_edit.is_none() {
            return;
        }
        let title = if self.book_edit.as_ref().is_some_and(|b| b.id.is_some()) { "Address Book" } else { "New Address Book" };
        let chrome = windows::Chrome { title: title.into(), icon: None, close: None, flush: false };
        let area = ctx.content_rect().shrink(16.0);
        let mut act = None;
        let mut win = std::mem::replace(&mut self.book_win, WinState::new(2, Vec2::ZERO));
        let Some(draft) = self.book_edit.as_mut() else { return };
        let shown = windows::show(ctx, &mut win, &chrome, area, Vec2::new(300.0, 180.0), |ui| {
            ui.add(egui::TextEdit::singleline(&mut draft.name).hint_text("Name").desired_width(f32::INFINITY)).accessible_name("Name");
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                for (n, c) in COLORS.into_iter().enumerate() {
                    let (r, resp) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
                    let resp = resp.role(Role::RadioButton, format!("Color {}", n + 1)).selected(draft.color == c);
                    ui.painter().circle_filled(r.center(), 9.0, rgb(c));
                    if draft.color == c {
                        ui.painter().circle_stroke(r.center(), 11.0, egui::Stroke::new(2.0, ui.visuals().text_color()));
                    }
                    if resp.clicked() {
                        draft.color = c;
                    }
                }
            });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if draft.id.is_some() && ui.button("Delete…").clicked() {
                    act = Some("delete");
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::primary_button(ui, "Save").clicked() {
                        act = Some("save");
                    }
                    if ui.button("Cancel").clicked() {
                        act = Some("cancel");
                    }
                });
            });
        });
        self.book_win = win;
        if !shown.open {
            self.book_edit = None;
            return;
        }
        match act {
            Some("save") => {
                let Some(draft) = self.book_edit.clone() else { return };
                if draft.name.trim().is_empty() {
                    return;
                }
                let result = if let Some(id) = &draft.id { self.store.rename_book(id, &draft.name).and_then(|()| self.store.set_color(id, draft.color)) } else { self.store.create_book(&draft.name, Some(draft.color)).map(|_| ()) };
                if result.is_ok() {
                    self.book_edit = None;
                }
            }
            Some("delete") => {
                if let Some(d) = self.book_edit.as_ref()
                    && let Some(id) = d.id.clone()
                {
                    self.delete_book = Some((id, d.name.clone()));
                }
            }
            Some("cancel") => self.book_edit = None,
            _ => {}
        }
    }

    fn account_window(&mut self, ctx: &egui::Context) {
        if self.account.is_none() {
            return;
        }
        let chrome = windows::Chrome { title: "Accounts".into(), icon: None, close: None, flush: false };
        let area = ctx.content_rect().shrink(16.0);
        let accounts = if self.shot.is_some() { Vec::new() } else { rivet_card::accounts::accounts() };
        let mut picked = None;
        let mut win = std::mem::replace(&mut self.account_win, WinState::new(6, Vec2::ZERO));
        let Some(draft) = self.account.as_mut() else { return };
        let tall = draft.setup.height() + 44.0 * accounts.len() as f32;
        let shown = windows::show(ctx, &mut win, &chrome, area, Vec2::new(440.0, tall), |ui| {
            for a in &accounts {
                ui.horizontal(|ui| {
                    let kind = match a.provider {
                        Some(p) => p.name(),
                        None => "CardDAV",
                    };
                    ui.label(format!("{} ({kind})", a.name));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add_enabled(draft.busy.is_none(), rivet_look::widgets::with_role(ui, egui::Button::new("Remove…"), rivet_look::glow::Role::Danger)).clicked() {
                            draft.removing = Some((a.id.clone(), a.name.clone()));
                        }
                    });
                });
            }
            if !accounts.is_empty() {
                ui.separator();
            }
            picked = draft.setup.show(ui);
        });
        self.account_win = win;
        if let Some((id, name)) = self.account.as_ref().and_then(|a| a.removing.clone()) {
            let title = format!("Remove {name}?");
            let q = Question::danger(&title, "Remove Account").line("Its address books here go to the Trash. On the server they stay as they are.");
            match dialog::confirm(ctx, "contacts-remove-account", &q) {
                Some(Answer::Yes) => {
                    match rivet_card::sync::remove_account(&self.store.root, &id) {
                        Ok(()) => self.say("Account removed.", false),
                        Err(e) => self.say(format!("Couldn't remove the account. {e}"), true),
                    }
                    self.store.reload();
                    if let Some(a) = self.account.as_mut() {
                        a.removing = None;
                    }
                }
                Some(Answer::No) => {
                    if let Some(a) = self.account.as_mut() {
                        a.removing = None;
                    }
                }
                None => {}
            }
        }
        if !shown.open {
            picked = Some(rivet_accounts::ui::Picked::Cancel);
        }
        match picked {
            Some(rivet_accounts::ui::Picked::Cancel) => {
                let busy = self.account.as_mut().and_then(|a| a.busy.take());
                match busy {
                    // Stop waiting for the browser, and stay for another try.
                    Some(stop) if shown.open => {
                        stop.store(true, Ordering::Relaxed);
                    }
                    Some(stop) => {
                        stop.store(true, Ordering::Relaxed);
                        self.account = None;
                    }
                    None => self.account = None,
                }
            }
            Some(p) if self.shot.is_none() => self.start_add(p),
            _ => {}
        }
    }

    fn group_window(&mut self, ctx: &egui::Context) {
        let Some(name) = self.group_new.as_mut() else { return };
        let Some(a) = dialog::ask(ctx, "contacts-new-group", &Question::new("New Group", "Create Group"), name, "Name") else { return };
        let name = self.group_new.take().unwrap_or_default();
        let name = name.trim().to_string();
        if a == Answer::Yes && !name.is_empty() && !self.s.groups.iter().any(|g| g.eq_ignore_ascii_case(&name)) {
            self.s.groups.push(name.clone());
            self.s.save();
            self.side = Side::Group(name);
        }
    }

    fn drop_window(&mut self, ctx: &egui::Context) {
        let Some(name) = self.drop_group.clone() else { return };
        let title = format!("Remove the {name} group?");
        let q = Question::danger(&title, "Remove Group").line("It's taken off every contact. The contacts stay.");
        let Some(a) = dialog::confirm(ctx, "contacts-remove-group", &q) else { return };
        self.drop_group = None;
        if a == Answer::Yes {
            self.remove_group(&name);
        }
    }

    fn remove_group(&mut self, name: &str) {
        self.s.groups.retain(|g| !g.eq_ignore_ascii_case(name));
        self.s.save();
        let hits: Vec<(String, Contact)> = self.store.books.iter().flat_map(|b| b.items.iter().filter(|i| i.contact.categories.iter().any(|c| c.eq_ignore_ascii_case(name))).map(|i| (b.id.clone(), i.contact.clone()))).collect();
        for (book, mut contact) in hits {
            contact.categories.retain(|c| !c.eq_ignore_ascii_case(name));
            let _ = self.store.save(&book, &contact);
        }
        if matches!(&self.side, Side::Group(g) if g.eq_ignore_ascii_case(name)) {
            self.side = Side::All;
        }
    }

    fn merge_window(&mut self, ctx: &egui::Context) {
        let Some(ask) = self.merge.clone() else { return };
        let title = format!("Merge {} into {}?", ask.drop_name, ask.keep_name);
        let q = Question::new(&title, "Merge Contacts").no("Keep Both").line(reason_text(ask.reason));
        let a = dialog::confirm_with(ctx, "contacts-merge", &q, |ui| {
            ui.label(egui::RichText::new("Emails, phones and notes from both are kept on one contact.").color(ui.visuals().weak_text_color()).size(12.5 * rivet_look::fonts::scale()));
        });
        match a {
            Some(Answer::Yes) => self.apply_merge(),
            Some(Answer::No) => self.merge = None,
            None => {}
        }
    }

    fn apply_merge(&mut self) {
        let Some(ask) = self.merge.clone() else { return };
        let Some(keep) = self.contact(&ask.keep_book, &ask.keep_uid).cloned() else {
            self.merge = None;
            return;
        };
        let Some(drop) = self.contact(&ask.drop_book, &ask.drop_uid).cloned() else {
            self.merge = None;
            return;
        };
        let merged = rivet_card::merge(&keep, &drop);
        if self.store.save(&ask.keep_book, &merged).is_ok() {
            let _ = self.store.remove(&ask.drop_book, &ask.drop_uid);
            self.selected = Some((ask.keep_book, merged.uid));
            self.say("Merged the two contacts.", false);
        } else {
            self.say("Couldn't merge the contacts. Check that the address book can be written, then try again.", true);
        }
        self.merge = None;
    }
}

fn labeled_list(ui: &mut egui::Ui, what: &str, items: &mut Vec<Labeled>, kinds: &[&str]) {
    let mut drop = None;
    for (i, item) in items.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut item.value).hint_text(what).desired_width(ui.available_width() - 110.0)).accessible_name(what);
            let current = item.kinds.first().cloned().unwrap_or_else(|| kinds[0].to_string());
            egui::ComboBox::from_id_salt((what, i)).selected_text(kind_word(&current)).width(78.0).show_ui(ui, |ui| {
                for k in kinds {
                    ui.selectable_value(&mut item.kinds, vec![(*k).to_string()], kind_word(k));
                }
            });
            if rivet_look::widgets::trash_button(ui).clicked() {
                drop = Some(i);
            }
        });
    }
    if let Some(i) = drop {
        items.remove(i);
    }
}

fn address_list(ui: &mut egui::Ui, items: &mut [Address]) {
    for a in items.iter_mut() {
        ui.add_space(4.0);
        ui.add(egui::TextEdit::singleline(&mut a.street).hint_text("Street").desired_width(f32::INFINITY)).accessible_name("Street");
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut a.locality).hint_text("City").desired_width(ui.available_width() / 2.0 - 4.0)).accessible_name("City");
            ui.add(egui::TextEdit::singleline(&mut a.region).hint_text("Region").desired_width(f32::INFINITY)).accessible_name("Region");
        });
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut a.code).hint_text("Postal code").desired_width(110.0)).accessible_name("Postal code");
            ui.add(egui::TextEdit::singleline(&mut a.country).hint_text("Country").desired_width(f32::INFINITY)).accessible_name("Country");
        });
    }
}

fn kind_word(k: &str) -> &'static str {
    match k {
        "home" => "Home",
        "work" => "Work",
        "mobile" => "Mobile",
        _ => "Other",
    }
}

fn kind_label(kinds: &[String]) -> String {
    kinds.first().map(|k| kind_word(k).to_string()).unwrap_or_default()
}

fn day_text(day: Day) -> String {
    const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
    let month = MONTHS.get(day.month.saturating_sub(1) as usize).copied().unwrap_or("");
    match day.year {
        Some(y) => format!("{month} {}, {y}", day.day),
        None => format!("{month} {}", day.day),
    }
}

fn day_edit(day: Day) -> String {
    match day.year {
        Some(y) => format!("{y:04}-{:02}-{:02}", day.month, day.day),
        None => format!("--{:02}-{:02}", day.month, day.day),
    }
}

fn letters_of(rows: &[Row]) -> Vec<char> {
    let mut out = Vec::new();
    for row in rows {
        if !out.contains(&row.letter) {
            out.push(row.letter);
        }
    }
    out
}

fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn circle_crop(img: image::RgbaImage) -> image::RgbaImage {
    let (w, h) = img.dimensions();
    let (cx, cy, r) = (w as f32 / 2.0, h as f32 / 2.0, (w.min(h) as f32) / 2.0);
    let mut out = image::RgbaImage::new(w, h);
    for (x, y, p) in img.enumerate_pixels() {
        let (dx, dy) = (x as f32 - cx + 0.5, y as f32 - cy + 0.5);
        if dx * dx + dy * dy <= r * r {
            out.put_pixel(x, y, *p);
        }
    }
    out
}

fn photo_from(path: &Path) -> Result<Photo, ()> {
    let img = image::open(path).map_err(|_| ())?;
    let img = img.resize(512, 512, image::imageops::FilterType::Triangle);
    let mut bytes = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut bytes), image::ImageFormat::Jpeg).map_err(|_| ())?;
    Photo::from_bytes(bytes).ok_or(())
}

fn reason_text(reason: Reason) -> &'static str {
    match reason {
        Reason::Email => "They share an email.",
        Reason::Phone => "They share a phone number.",
        Reason::Name => "They have the same name.",
    }
}

/// A toolbar button's icon: the icon theme's, or Rivet's own glyph when the theme has none.
fn icon_or(t: Option<&egui::TextureHandle>, g: Glyph) -> Icon<'_> {
    t.map_or(Icon::Glyph(g), Icon::Texture)
}

/// What a launch's arguments ask for: a vCard file to import (relative to `dir`, the folder it
/// was started in) and a contact to open (`--open UID`).
pub fn wanted(args: &[String], dir: Option<&Path>) -> (Option<PathBuf>, Option<String>) {
    let open = args.iter().position(|a| a == "--open").and_then(|i| args.get(i + 1).cloned());
    let import = args.iter().find(|a| !a.starts_with('-') && Some(*a) != open.as_ref()).map(|a| {
        let p = PathBuf::from(a.strip_prefix("file://").unwrap_or(a));
        match dir {
            Some(d) if p.is_relative() => d.join(p),
            _ => p,
        }
    });
    (import, open)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_later_launch_names_a_file_or_a_contact() {
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(wanted(&args(&["people.vcf"]), Some(Path::new("/home/a"))), (Some(PathBuf::from("/home/a/people.vcf")), None));
        assert_eq!(wanted(&args(&["/tmp/b.vcf"]), Some(Path::new("/home/a"))), (Some(PathBuf::from("/tmp/b.vcf")), None));
        assert_eq!(wanted(&args(&["--open", "uid-1"]), None), (None, Some("uid-1".into())));
        assert_eq!(wanted(&[], None), (None, None));
    }
}
