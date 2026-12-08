//! The window: a sidebar of address books and groups, a list with a letter jump, and the
//! contact. The toolbar and sidebar are the chrome surface, and the list and detail are set
//! into it, as in Rivet Files.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::{Duration, Instant, SystemTime};

use eframe::egui::{self, Align, Color32, CornerRadius, Pos2, Rect, Sense, Vec2};
use rivet_card::{Address, Contact, Day, Labeled, Photo, Reason, Store};
use rivet_look::a11y::{Access, Role};
use rivet_look::chooser::{Ask, Chooser, Filter};
use rivet_look::fonts::ui_font;
use rivet_look::icons::IconTheme;
use rivet_look::live::{Choice, LiveLook};
use rivet_look::theme::{paint_selected, r_md, r_sm};
use rivet_look::windows::{self, WinState};

use crate::settings::{self, Settings};

pub const ICON_SVG: &str = include_str!("../data/rivet-contacts.svg");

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
    confirm: bool,
}

#[derive(Clone)]
struct BookDraft {
    id: Option<String>,
    name: String,
    color: [u8; 3],
    confirm: bool,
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

/// The Add Account window.
#[derive(Default)]
struct AccountDraft {
    url: String,
    user: String,
    pass: String,
    name: String,
    problem: String,
    /// An account being added; set to stop waiting for the browser.
    busy: Option<Arc<AtomicBool>>,
    /// An account asked to be removed, waiting for the answer.
    removing: Option<(String, String)>,
}

pub struct ContactsApp {
    look: LiveLook,
    s: Settings,
    store: Store,
    icons: IconTheme,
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
    group_win: WinState,
    drop_group: Option<String>,
    drop_win: WinState,
    merge: Option<MergeAsk>,
    merge_win: WinState,
    chooser: Chooser<Want>,
    photos: HashMap<String, egui::TextureHandle>,
    shot: Option<rivet_kit::Shot>,
    checking: bool,
    jump: Option<char>,
    notice: String,
    notice_bad: bool,
    stamp: Option<SystemTime>,
    import: Option<PathBuf>,
    job: Option<Receiver<Job>>,
    last_sync: Option<Instant>,
    /// Sync Now was chosen: say when it's done.
    sync_asked: bool,
    account: Option<AccountDraft>,
    account_win: WinState,
}

impl ContactsApp {
    pub fn new(_cc: &eframe::CreationContext, import: Option<PathBuf>, open_uid: Option<String>, screenshot: Option<PathBuf>) -> ContactsApp {
        let checking = screenshot.is_some();
        if checking {
            settings::NO_SAVE.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        let mut s = if checking { Settings::default() } else { Settings::load() };
        if checking && let Ok(v) = std::env::var("RIVET_CONTACTS_THEME") {
            s.theme = if v == "light" { rivet_look::theme::Mode::Light } else { rivet_look::theme::Mode::Dark };
            s.follow_desktop_colors = false;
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
            group_win: WinState::new(3, Vec2::new(320.0, 160.0)),
            drop_group: None,
            drop_win: WinState::new(4, Vec2::new(360.0, 180.0)),
            merge: None,
            merge_win: WinState::new(5, Vec2::new(400.0, 220.0)),
            chooser: Chooser::default(),
            photos: HashMap::new(),
            shot: screenshot.map(rivet_kit::Shot::new),
            checking,
            jump: None,
            notice: String::new(),
            notice_bad: false,
            stamp: None,
            import,
            job: None,
            last_sync: None,
            sync_asked: false,
            account: None,
            account_win: WinState::new(6, Vec2::new(420.0, 440.0)),
        };
        if checking && !empty && std::env::var_os("RIVET_CONTACTS_SELECT").is_some() {
            app.select_named("Ada Okonkwo");
            app.opened = true;
        }
        if checking && std::env::var_os("RIVET_CONTACTS_EDIT").is_some() {
            app.select_named("Ada Okonkwo");
            app.edit_selected();
        }
        if let Some(uid) = open_uid {
            app.select_uid(&uid);
        }
        app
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

    fn choice(&self) -> Choice {
        Choice { mode: self.s.theme, accent: self.s.accent, follow_desktop_colors: self.s.follow_desktop_colors, text_size: self.s.text_size }
    }

    fn icon(&mut self, ctx: &egui::Context, name: &str) -> Option<egui::TextureHandle> {
        self.icons.symbolic(ctx, name, 32)
    }

    fn say(&mut self, text: impl Into<String>, bad: bool) {
        self.notice = text.into();
        self.notice_bad = bad;
    }
}

impl eframe::App for ContactsApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.look.set_fonts(&ctx, "", "", "");
        self.look.frame(&ctx, &self.choice(), self.shot.is_none());
        self.chooser.watch(frame);
        if let Some((want, paths)) = self.chooser.show(&ctx) {
            self.chosen(want, paths);
        }
        self.tend(&ctx);
        self.keys(&ctx);
        let v = ctx.global_style().visuals.clone();
        let chrome = v.panel_fill;
        egui::Panel::top("contacts-toolbar").show_separator_line(false).frame(rivet_look::toolbar::frame(chrome)).show(ui, |ui| self.toolbar(ui));
        if !self.notice.is_empty() {
            self.status_bar(ui);
        }
        let wide = ui.available_width() >= 860.0;
        let sidebar = self.s.show_sidebar && wide;
        if sidebar {
            egui::Panel::left("contacts-sidebar").show_separator_line(false).resizable(false).exact_size(232.0).frame(egui::Frame::NONE.fill(chrome).inner_margin(egui::Margin { left: 12, right: 12, top: 6, bottom: 8 })).show(ui, |ui| self.sidebar(ui));
        }
        let narrow = ui.available_width() < 700.0;
        let around = rivet_look::toolbar::Around { left: sidebar, right: false, bottom: !self.notice.is_empty() };
        let (outer, inner) = rivet_look::toolbar::inset(&v, around);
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
        self.group_window(&ctx);
        self.drop_window(&ctx);
        self.merge_window(&ctx);
        self.account_window(&ctx);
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
                    a.problem = why;
                }
            }
        }
    }

    /// Add an account off the window's thread: a CardDAV server, or a sign-in already kept.
    fn start_add(&mut self, sign_in: Option<rivet_card::sync::SignIn>) {
        let Some(a) = self.account.as_mut() else { return };
        let root = self.store.root.clone();
        let stop = Arc::new(AtomicBool::new(false));
        a.busy = Some(stop.clone());
        a.problem.clear();
        let (url, user, pass, name) = (a.url.clone(), a.user.clone(), a.pass.clone(), a.name.clone());
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let r = match sign_in {
                Some(s) => rivet_card::sync::add_signed_in(&root, &s, &stop),
                None => rivet_card::sync::add_carddav(&root, &url, &user, &pass, &name),
            };
            let _ = tx.send(Job::Added(r));
        });
        self.job = Some(rx);
    }

    fn keys(&mut self, ctx: &egui::Context) {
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
        if typing {
            return;
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::N)) {
            self.new_contact();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::ArrowDown) || i.key_pressed(egui::Key::J) || i.key_pressed(egui::Key::ArrowUp) || i.key_pressed(egui::Key::K)) {
            let down = ctx.input(|i| i.key_pressed(egui::Key::ArrowDown) || i.key_pressed(egui::Key::J));
            self.move_selection(down);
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

    fn toolbar(&mut self, ui: &mut egui::Ui) {
        use rivet_look::toolbar::{self as tb, BUTTON, GROUP_GAP, SPACING};
        let ctx = ui.ctx().clone();
        let narrow = ui.available_width() < 780.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = SPACING;
            tb::menu_button(ui, "Menu", |ui| self.menu(ui));
            let on = self.s.show_sidebar;
            let t = self.icon(&ctx, "sidebar-show-symbolic");
            if tb::icon_button(ui, t.as_ref(), "◧", if on { "Hide the sidebar" } else { "Show the sidebar" }, true, false, true, BUTTON).clicked() {
                self.s.show_sidebar = !on;
                self.s.save();
            }
            if self.opened && narrow {
                let t = self.icon(&ctx, "go-previous-symbolic");
                if tb::icon_button(ui, t.as_ref(), "‹", "Back to the list", true, false, true, BUTTON).clicked() {
                    self.opened = false;
                }
            }
            ui.add_space(GROUP_GAP - SPACING);
            let t = self.icon(&ctx, "list-add-symbolic");
            if tb::icon_button(ui, t.as_ref(), "+", "New Contact (Ctrl+N)", true, false, true, BUTTON).clicked() {
                self.new_contact();
            }
            ui.add_space(8.0);
            let w = ui.available_width().max(80.0);
            let v = ui.visuals().clone();
            let find = self.icon(&ctx, "edit-find-symbolic");
            tb::location_frame(&v, None).show(ui, |ui| {
                rivet_look::search::SearchBox::new(&mut self.query, "contacts-search", "Search").width(w - 8.0).icon(find.as_ref()).show(ui);
            });
        });
    }

    fn menu(&mut self, ui: &mut egui::Ui) {
        if ui.button("New Contact").clicked() {
            self.new_contact();
            ui.close();
        }
        if ui.button("New Address Book").clicked() {
            self.book_edit = Some(BookDraft { id: None, name: String::new(), color: COLORS[self.store.books.len() % COLORS.len()], confirm: false });
            ui.close();
        }
        if ui.button("New Group").clicked() {
            self.group_new = Some(String::new());
            ui.close();
        }
        ui.separator();
        if ui.button("Import Contacts…").clicked() {
            self.chooser.ask(Want::Import, Ask::open("Import Contacts").filter(Filter::new("vCard files").exts(&["vcf", "vcard"])));
            ui.close();
        }
        if ui.add_enabled(!self.store.books.is_empty(), egui::Button::new("Export Contacts…")).clicked() {
            self.chooser.ask(Want::Export, Ask::save("Export Contacts", "contacts.vcf"));
            ui.close();
        }
        ui.separator();
        if ui.button("Find Duplicates").clicked() {
            self.find_duplicates();
            ui.close();
        }
        ui.separator();
        if ui.button("Accounts…").clicked() {
            self.account = Some(AccountDraft::default());
            ui.close();
        }
        if ui.add_enabled(self.job.is_none() && rivet_card::sync::any_linked(&self.store.root), egui::Button::new("Sync Now")).clicked() {
            self.sync_asked = true;
            self.start_sync();
            ui.close();
        }
    }

    fn status_bar(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        let bad = self.notice_bad;
        egui::Panel::bottom("contacts-status").show_separator_line(false).frame(egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin { left: 12, right: 12, top: 4, bottom: 4 })).show(ui, |ui| {
            let color = if bad { rivet_look::theme::status(ui.ctx()).danger } else { v.weak_text_color() };
            ui.label(egui::RichText::new(&self.notice).color(color).size(12.5));
        });
    }

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        let retro = rivet_look::style::retro(ui.ctx());
        egui::ScrollArea::vertical().id_salt("contacts-sidebar").auto_shrink([false, false]).show(ui, |ui| {
            self.side_row(ui, "All Contacts", None, matches!(self.side, Side::All), || Side::All);
            ui.add_space(12.0);
            self.heading(ui, "Address Books", retro);
            if self.store.books.is_empty() {
                ui.label(egui::RichText::new("No address books yet.").size(12.5).color(v.weak_text_color()));
            }
            let books: Vec<(String, String, Option<[u8; 3]>)> = self.store.books.iter().map(|b| (b.id.clone(), b.name.clone(), b.color)).collect();
            for (id, name, color) in books {
                let selected = matches!(&self.side, Side::Book(b) if b == &id);
                let resp = self.side_row(ui, &name, color.or(Some(COLORS[0])), selected, || Side::Book(id.clone()));
                resp.context_menu(|ui| {
                    if ui.button("Rename").clicked() {
                        self.book_edit = Some(BookDraft { id: Some(id.clone()), name: name.clone(), color: color.unwrap_or(COLORS[0]), confirm: false });
                        ui.close();
                    }
                    if ui.button("Delete Address Book…").clicked() {
                        self.book_edit = Some(BookDraft { id: Some(id.clone()), name: name.clone(), color: color.unwrap_or(COLORS[0]), confirm: true });
                        ui.close();
                    }
                });
            }
            ui.add_space(12.0);
            self.heading(ui, "Groups", retro);
            let mut groups = self.store.groups();
            for g in &self.s.groups {
                if !groups.iter().any(|h| h.eq_ignore_ascii_case(g)) {
                    groups.push(g.clone());
                }
            }
            groups.sort_by_key(|g| g.to_lowercase());
            if groups.is_empty() {
                ui.label(egui::RichText::new("No groups yet.").size(12.5).color(v.weak_text_color()));
            }
            for g in groups {
                let selected = matches!(&self.side, Side::Group(n) if n.eq_ignore_ascii_case(&g));
                let resp = self.side_row(ui, &g, None, selected, || Side::Group(g.clone()));
                resp.context_menu(|ui| {
                    if ui.button("Remove Group…").clicked() {
                        self.drop_group = Some(g.clone());
                        ui.close();
                    }
                });
            }
        });
    }

    fn heading(&self, ui: &mut egui::Ui, text: &str, retro: bool) {
        if retro {
            rivet_look::ink::tag_heading(ui, text, 12.0, rivet_look::style::drawn(ui.ctx()).bold(0), 0);
        } else {
            ui.label(egui::RichText::new(text.to_uppercase()).font(ui_font(10.5)).color(ui.visuals().weak_text_color().gamma_multiply(0.85)));
        }
        ui.add_space(4.0);
    }

    fn side_row(&mut self, ui: &mut egui::Ui, label: &str, color: Option<[u8; 3]>, selected: bool, pick: impl FnOnce() -> Side) -> egui::Response {
        let v = ui.visuals().clone();
        let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::click());
        let p = ui.painter_at(r.expand(4.0));
        let ink = if selected {
            paint_selected(&p, r, r_md(), &v, v.panel_fill, false)
        } else {
            if resp.hovered() {
                p.rect_filled(r, r_md(), v.widgets.hovered.weak_bg_fill);
            }
            v.text_color()
        };
        let mut x = r.left() + 8.0;
        if let Some(c) = color {
            p.circle_filled(Pos2::new(x + 5.0, r.center().y), 5.0, rgb(c));
            x += 16.0;
        }
        p.text(Pos2::new(x, r.center().y), egui::Align2::LEFT_CENTER, label, ui_font(13.5), ink);
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        if resp.clicked() {
            self.side = pick();
            self.selected = None;
            self.opened = false;
        }
        resp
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
                    let word = if self.query.is_empty() { "No one in this group." } else { "No contacts match." };
                    ui.add_space(24.0);
                    ui.label(egui::RichText::new(word).color(ui.visuals().weak_text_color()));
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
        let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 52.0), Sense::click());
        let p = ui.painter_at(r);
        let ink = if selected {
            paint_selected(&p, r, r_sm(), &v, v.extreme_bg_color, false)
        } else {
            if resp.hovered() {
                p.rect_filled(r, r_sm(), v.widgets.hovered.weak_bg_fill);
            }
            v.text_color()
        };
        let avatar = Rect::from_center_size(Pos2::new(r.left() + 28.0, r.center().y), Vec2::splat(34.0));
        self.paint_avatar(&p, avatar, &row.name, row.color, row.photo.as_deref(), &row.uid);
        let text_x = avatar.right() + 10.0;
        let text_w = (r.right() - text_x - 14.0).max(20.0);
        let name = p.layout(row.name.clone(), ui_font(14.0), ink, text_w);
        p.galley(Pos2::new(text_x, r.center().y - 16.0), name, ink);
        if !row.sub.is_empty() {
            let sub = p.layout(row.sub.clone(), ui_font(12.0), v.weak_text_color(), text_w);
            p.galley(Pos2::new(text_x, r.center().y + 2.0), sub, v.weak_text_color());
        }
        resp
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
                ui.painter().rect_filled(rect, 4.0, v.widgets.hovered.weak_bg_fill);
            }
            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, ch.to_string(), ui_font(10.0), v.weak_text_color());
            if resp.clicked() {
                self.jump = Some(*ch);
            }
        }
    }

    fn detail(&mut self, ui: &mut egui::Ui) {
        let Some((book, uid)) = self.selected.clone() else {
            ui.add_space(28.0);
            ui.label(egui::RichText::new("Select a contact.").color(ui.visuals().weak_text_color()));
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
                ui.label(egui::RichText::new(&contact.notes).size(13.5));
            }
            if !contact.categories.is_empty() {
                ui.add_space(8.0);
                ui.label(egui::RichText::new(contact.categories.join(", ")).size(12.5).color(v.weak_text_color()));
            }
            ui.add_space(16.0);
            if self.editor.as_ref().is_some_and(|d| d.confirm) {
                return;
            }
            ui.horizontal(|ui| {
                if ui.button("Edit").clicked() {
                    self.edit_selected();
                }
                if ui.button("Delete…").clicked() {
                    self.edit_selected();
                    if let Some(d) = self.editor.as_mut() {
                        d.confirm = true;
                    }
                }
            });
        });
    }

    fn field_row(&mut self, ui: &mut egui::Ui, icon: &str, value: &str, kind: &str) -> bool {
        let v = ui.visuals().clone();
        let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.0), Sense::click());
        if resp.hovered() {
            ui.painter().rect_filled(r, r_sm(), v.widgets.hovered.weak_bg_fill);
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
        resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
    }

    fn empty(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(80.0);
            ui.label(egui::RichText::new("No contacts yet.").font(ui_font(18.0)));
            ui.add_space(4.0);
            ui.label(egui::RichText::new("Add one, or import a file.").color(ui.visuals().weak_text_color()));
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                let spare = (ui.available_width() - 220.0).max(0.0) / 2.0;
                ui.add_space(spare);
                if ui.button("New Contact").clicked() {
                    self.new_contact();
                }
                if ui.button("Import").clicked() {
                    self.chooser.ask(Want::Import, Ask::open("Import Contacts").filter(Filter::new("vCard files").exts(&["vcf", "vcard"])));
                }
            });
        });
    }

    fn paint_avatar(&mut self, p: &egui::Painter, r: Rect, name: &str, color: [u8; 3], photo: Option<&[u8]>, uid: &str) {
        let ctx = p.ctx().clone();
        if let Some(bytes) = photo
            && let Some(tex) = self.photo_tex(&ctx, uid, bytes)
        {
            let radius = CornerRadius::same((r.width() / 2.0) as u8);
            p.image(tex.id(), r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
            p.rect_stroke(r, radius, egui::Stroke::new(1.0, rgb(color)), egui::StrokeKind::Inside);
            return;
        }
        p.circle_filled(r.center(), r.width() / 2.0, rgb(color));
        let initials = initials(name);
        p.text(r.center(), egui::Align2::CENTER_CENTER, initials, ui_font(r.width() * 0.36), Color32::WHITE);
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
        self.editor = Some(Draft { book, contact, birthday: String::new(), groups, saved: false, focus: true, problem: String::new(), confirm: false });
    }

    fn edit_selected(&mut self) {
        let Some((book, uid)) = self.selected.clone() else {
            self.new_contact();
            return;
        };
        let Some(contact) = self.contact(&book, &uid).cloned() else { return };
        let birthday = contact.birthday.map(day_edit).unwrap_or_default();
        let groups = contact.categories.join(", ");
        self.editor = Some(Draft { book, contact, birthday, groups, saved: true, focus: false, problem: String::new(), confirm: false });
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
            if draft.confirm {
                ui.label(egui::RichText::new("Delete this contact?").font(ui_font(15.0)));
                ui.label(egui::RichText::new("It's removed from the address book. This can't be undone.").color(ui.visuals().weak_text_color()).size(12.5));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if rivet_look::widgets::danger_button(ui, "Delete Contact").clicked() {
                        act = Some("delete");
                    }
                    if ui.button("Keep It").clicked() {
                        draft.confirm = false;
                    }
                });
                return;
            }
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
                ui.label(egui::RichText::new(&draft.problem).color(rivet_look::theme::status(ui.ctx()).danger).size(12.5));
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if draft.saved && ui.button("Delete…").clicked() {
                    draft.confirm = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let accent = ui.visuals().selection.bg_fill;
                    let save = egui::Button::new(egui::RichText::new("Save").color(rivet_look::theme::StatusColors::on(accent))).fill(accent);
                    if ui.add(save).clicked() {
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
            Some("delete") => self.delete_editor(),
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

    fn delete_editor(&mut self) {
        let Some(draft) = self.editor.as_ref() else { return };
        let (book, uid, saved) = (draft.book.clone(), draft.contact.uid.clone(), draft.saved);
        if saved && self.store.remove(&book, &uid).is_err() {
            self.say("Couldn't delete the contact. Check that the address book can be written, then try again.", true);
            if let Some(d) = self.editor.as_mut() {
                d.confirm = false;
            }
            return;
        }
        self.editor = None;
        self.selected = None;
        self.opened = false;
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
            if draft.confirm {
                ui.label(egui::RichText::new(format!("Delete {}?", draft.name)).font(ui_font(15.0)));
                ui.label(egui::RichText::new("Its contacts are removed. This can't be undone.").color(ui.visuals().weak_text_color()).size(12.5));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if rivet_look::widgets::danger_button(ui, "Delete Address Book").clicked() {
                        act = Some("delete");
                    }
                    if ui.button("Keep It").clicked() {
                        draft.confirm = false;
                    }
                });
                return;
            }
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
                    draft.confirm = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Save").clicked() {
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
                if let Some(id) = self.book_edit.as_ref().and_then(|d| d.id.clone()) {
                    let _ = self.store.delete_book(&id);
                    if matches!(&self.side, Side::Book(b) if b == &id) {
                        self.side = Side::All;
                    }
                }
                self.book_edit = None;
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
        let accounts = rivet_card::accounts::accounts();
        let added: Vec<(Option<rivet_card::accounts::Provider>, String)> = accounts.iter().map(|a| (a.provider, a.user.to_lowercase())).collect();
        let sign_ins: Vec<rivet_card::sync::SignIn> = rivet_card::sync::sign_ins().into_iter().filter(|s| !added.contains(&(s.provider, s.user.to_lowercase()))).collect();
        let mut act: Option<&str> = None;
        let mut use_sign_in = None;
        let mut remove = None;
        let mut win = std::mem::replace(&mut self.account_win, WinState::new(6, Vec2::ZERO));
        let Some(draft) = self.account.as_mut() else { return };
        let shown = windows::show(ctx, &mut win, &chrome, area, Vec2::new(360.0, 300.0), |ui| {
            let weak = ui.visuals().weak_text_color();
            if let Some((id, name)) = draft.removing.clone() {
                ui.label(egui::RichText::new(format!("Remove {name}?")).font(ui_font(15.0)));
                ui.label(egui::RichText::new("Its address books here go to the Trash. On the server they stay as they are.").color(weak).size(12.5));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if rivet_look::widgets::danger_button(ui, "Remove Account").clicked() {
                        remove = Some(id);
                    }
                    if ui.button("Keep It").clicked() {
                        draft.removing = None;
                    }
                });
                return;
            }
            if let Some(stop) = &draft.busy {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Adding the account…");
                });
                ui.label(egui::RichText::new("If a browser opens, allow Rivet to see your contacts there.").color(weak).size(12.5));
                ui.add_space(8.0);
                if ui.button("Cancel").clicked() {
                    stop.store(true, Ordering::Relaxed);
                }
                return;
            }
            for a in &accounts {
                ui.horizontal(|ui| {
                    let kind = match a.provider {
                        Some(p) => p.name(),
                        None => "CardDAV",
                    };
                    ui.label(format!("{} ({kind})", a.name));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Remove…").clicked() {
                            draft.removing = Some((a.id.clone(), a.name.clone()));
                        }
                    });
                });
            }
            if !accounts.is_empty() {
                ui.separator();
            }
            if !sign_ins.is_empty() {
                ui.label(egui::RichText::new("Signed in with Rivet Calendar or Rivet Mail").color(weak).size(12.5));
                for (i, s) in sign_ins.iter().enumerate() {
                    let p = s.provider.map(|p| p.name()).unwrap_or_default();
                    if ui.button(format!("Add {} ({p})", s.user)).clicked() {
                        use_sign_in = Some(i);
                    }
                }
                ui.separator();
            }
            ui.label(egui::RichText::new("CardDAV server").color(weak).size(12.5));
            egui::Grid::new("contacts-account").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                ui.label("Server");
                ui.add(egui::TextEdit::singleline(&mut draft.url).hint_text("dav.example.com").desired_width(240.0)).accessible_name("Server");
                ui.end_row();
                ui.label("User name");
                ui.add(egui::TextEdit::singleline(&mut draft.user).desired_width(240.0)).accessible_name("User name");
                ui.end_row();
                ui.label("Password");
                ui.add(egui::TextEdit::singleline(&mut draft.pass).password(true).desired_width(240.0)).accessible_name("Password");
                ui.end_row();
                ui.label("Name");
                ui.add(egui::TextEdit::singleline(&mut draft.name).hint_text("Optional").desired_width(240.0)).accessible_name("Name");
                ui.end_row();
            });
            if !draft.problem.is_empty() {
                ui.label(egui::RichText::new(&draft.problem).color(rivet_look::theme::status(ui.ctx()).danger).size(12.5));
            }
            ui.add_space(8.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let ready = !draft.url.trim().is_empty() && !draft.user.trim().is_empty();
                if ui.add_enabled(ready, egui::Button::new("Add")).clicked() {
                    act = Some("add");
                }
                if ui.button("Close").clicked() {
                    act = Some("close");
                }
            });
        });
        self.account_win = win;
        if !shown.open || act == Some("close") {
            if let Some(stop) = self.account.as_ref().and_then(|a| a.busy.clone()) {
                stop.store(true, Ordering::Relaxed);
            }
            self.account = None;
            return;
        }
        if let Some(id) = remove {
            match rivet_card::sync::remove_account(&self.store.root, &id) {
                Ok(()) => self.say("Account removed.", false),
                Err(e) => self.say(format!("Couldn't remove the account. {e}"), true),
            }
            self.store.reload();
            if let Some(a) = self.account.as_mut() {
                a.removing = None;
            }
            return;
        }
        if let Some(i) = use_sign_in {
            self.start_add(sign_ins.into_iter().nth(i));
        } else if act == Some("add") {
            self.start_add(None);
        }
    }

    fn group_window(&mut self, ctx: &egui::Context) {
        if self.group_new.is_none() {
            return;
        }
        let chrome = windows::Chrome { title: "New Group".into(), icon: None, close: None, flush: false };
        let area = ctx.content_rect().shrink(16.0);
        let mut act = None;
        let mut win = std::mem::replace(&mut self.group_win, WinState::new(3, Vec2::ZERO));
        let Some(name) = self.group_new.as_mut() else { return };
        let shown = windows::show(ctx, &mut win, &chrome, area, Vec2::new(280.0, 140.0), |ui| {
            ui.add(egui::TextEdit::singleline(name).hint_text("Name").desired_width(f32::INFINITY)).accessible_name("Name");
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Save").clicked() {
                        act = Some("save");
                    }
                    if ui.button("Cancel").clicked() {
                        act = Some("cancel");
                    }
                });
            });
        });
        self.group_win = win;
        if !shown.open || act == Some("cancel") {
            self.group_new = None;
            return;
        }
        if act == Some("save") {
            let name = self.group_new.take().unwrap_or_default();
            let name = name.trim().to_string();
            if !name.is_empty() && !self.s.groups.iter().any(|g| g.eq_ignore_ascii_case(&name)) {
                self.s.groups.push(name.clone());
                self.s.save();
                self.side = Side::Group(name);
            }
        }
    }

    fn drop_window(&mut self, ctx: &egui::Context) {
        let Some(name) = self.drop_group.clone() else { return };
        let chrome = windows::Chrome { title: "Remove Group".into(), icon: None, close: None, flush: false };
        let area = ctx.content_rect().shrink(16.0);
        let mut act = None;
        let mut win = std::mem::replace(&mut self.drop_win, WinState::new(4, Vec2::ZERO));
        let shown = windows::show(ctx, &mut win, &chrome, area, Vec2::new(320.0, 150.0), |ui| {
            ui.label(egui::RichText::new(format!("Remove the {name} group?")).font(ui_font(15.0)));
            ui.label(egui::RichText::new("It's taken off every contact. The contacts stay.").color(ui.visuals().weak_text_color()).size(12.5));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if rivet_look::widgets::danger_button(ui, "Remove Group").clicked() {
                    act = Some("remove");
                }
                if ui.button("Keep It").clicked() {
                    act = Some("keep");
                }
            });
        });
        self.drop_win = win;
        if !shown.open || act == Some("keep") {
            self.drop_group = None;
            return;
        }
        if act == Some("remove") {
            self.remove_group(&name);
            self.drop_group = None;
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
        if self.merge.is_none() {
            return;
        }
        let chrome = windows::Chrome { title: "Merge Contacts".into(), icon: None, close: None, flush: false };
        let area = ctx.content_rect().shrink(16.0);
        let mut act = None;
        let mut win = std::mem::replace(&mut self.merge_win, WinState::new(5, Vec2::ZERO));
        let Some(ask) = self.merge.clone() else { return };
        let (keep, drop_name, why) = (ask.keep_name.clone(), ask.drop_name.clone(), reason_text(ask.reason));
        let shown = windows::show(ctx, &mut win, &chrome, area, Vec2::new(340.0, 180.0), |ui| {
            ui.label(egui::RichText::new(format!("Merge {drop_name} into {keep}?")).font(ui_font(15.0)));
            ui.label(egui::RichText::new(why).color(ui.visuals().weak_text_color()).size(12.5));
            ui.label(egui::RichText::new("Emails, phones and notes from both are kept on one contact. The other is removed.").color(ui.visuals().weak_text_color()).size(12.5));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("Merge Contacts").clicked() {
                    act = Some("merge");
                }
                if ui.button("Keep Both").clicked() {
                    act = Some("keep");
                }
            });
        });
        self.merge_win = win;
        if !shown.open || act == Some("keep") {
            self.merge = None;
            return;
        }
        if act == Some("merge") {
            self.apply_merge();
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

fn initials(name: &str) -> String {
    let parts: Vec<&str> = name.split_whitespace().filter(|s| !s.is_empty()).collect();
    match parts.as_slice() {
        [] => "?".into(),
        [one] => one.chars().next().unwrap_or('?').to_ascii_uppercase().to_string(),
        [first, .., last] => {
            let a = first.chars().next().unwrap_or('?');
            let b = last.chars().next().unwrap_or('?');
            format!("{}{}", a.to_ascii_uppercase(), b.to_ascii_uppercase())
        }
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
