//! The Rivet FTP window: saved connections on the left, this computer and the server side by
//! side, and the transfer queue underneath. It uses Rivet's look (theme, desktop colors, icons
//! and fonts) from the shared crates.

mod dialogs;
mod draw;
mod edit;
mod logic;
mod menus;
mod prefs;
mod preview;
mod tabs;
mod toolbar;

pub use prefs::ICON;

use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;

use eframe::egui::{self, Pos2, Rect, Vec2};
use rivet_connections::{Connection, Protocol, Store};
use rivet_look::icons::IconTheme;
use rivet_look::live::LiveLook;
use rivet_look::windows;
use rivet_xdg::mime::MimeDb;

use crate::listing::Entry;
use crate::session::Session;
use crate::settings::Settings;
use rivet_i18n::t;

/// A request to the server that reports back when it's done.
#[derive(Clone, Debug)]
enum Op {
    Mkdir,
    Rename,
    Delete(String),
    Chmod,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Side {
    Local,
    Remote,
}

impl Side {
    fn other(self) -> Side {
        match self {
            Side::Local => Side::Remote,
            Side::Remote => Side::Local,
        }
    }
}

#[derive(Default)]
struct Pane {
    path: String,
    /// What the list shows: everything read, through the filter. Shared, so drawing a frame
    /// can hold the list without copying it.
    entries: std::sync::Arc<Vec<Entry>>,
    /// Everything read from the folder, before the filter.
    all: std::sync::Arc<Vec<Entry>>,
    /// The listing's filter (empty: everything).
    filter: String,
    selected: BTreeSet<String>,
    anchor: Option<usize>,
    cursor: Option<usize>,
    loading: bool,
    error: Option<String>,
    /// The path being typed (the path bar in edit mode).
    editing: Option<String>,
    scroll_to_cursor: bool,
    sort: crate::listing::Sort,
    /// A local folder being read on a thread: (folder, order, what was read). A newer reload
    /// replaces it, so an older answer is never shown.
    listing_rx: Option<std::sync::mpsc::Receiver<LocalListing>>,
    /// When that read began: "Loading…" only shows once it takes long enough to notice.
    loading_since: Option<std::time::Instant>,
    /// Select this name once the listing being read arrives (a new folder, a renamed file).
    reselect: Option<String>,
}

type LocalListing = (String, crate::listing::Sort, Result<Vec<Entry>, String>);

impl Pane {
    /// A new listing, shown through the filter.
    fn set_entries(&mut self, v: Vec<Entry>) {
        self.all = std::sync::Arc::new(v);
        self.refilter();
    }

    /// Show what the filter lets through, keeping the selection to what's shown.
    fn refilter(&mut self) {
        let q = self.filter.trim().to_lowercase();
        self.entries = if q.is_empty() { self.all.clone() } else { std::sync::Arc::new(self.all.iter().filter(|e| e.name.to_lowercase().contains(&q)).cloned().collect()) };
        let shown: BTreeSet<&str> = self.entries.iter().map(|e| e.name.as_str()).collect();
        self.selected.retain(|n| shown.contains(n.as_str()));
        if self.cursor.is_some_and(|c| c >= self.entries.len()) {
            self.cursor = None;
        }
    }

    /// Sort the listing in `order`.
    fn resort(&mut self, order: crate::listing::Sort) {
        self.sort = order;
        crate::listing::sort_by(std::sync::Arc::make_mut(&mut self.all).as_mut_slice(), order);
        self.refilter();
        self.cursor = None;
    }

    fn selected_entries(&self) -> Vec<Entry> {
        self.entries.iter().filter(|e| self.selected.contains(&e.name)).cloned().collect()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Dir {
    Up,
    Down,
}

#[derive(Clone, PartialEq)]
enum JobState {
    Waiting,
    Done,
    Failed(String),
}

struct Job {
    id: u64,
    dir: Dir,
    name: String,
    /// Where it lands, shown in the queue.
    to: String,
    /// Folder it lands in (to refresh that pane when it's showing it).
    to_dir: String,
    /// Where it comes from (to send it again).
    from: String,
    is_dir: bool,
    size: u64,
    /// For downloads: the local file, so progress can be read from its size.
    local_target: Option<PathBuf>,
    state: JobState,
    /// When it started moving, and how long it took once done.
    started: Option<std::time::Instant>,
    took: Option<std::time::Duration>,
    /// Recent (time, bytes so far) readings, for the speed.
    samples: std::collections::VecDeque<(std::time::Instant, u64)>,
    /// Part of it got there, so sending it again carries on.
    resumable: bool,
    /// Bytes that were already there when this go started, so weren't sent.
    there: u64,
    /// The server it goes to or comes from: it's only sent again there.
    server: Option<Connection>,
}

impl Job {
    /// Bytes a second over a finished transfer, counting only what was sent.
    fn average_speed(&self, took: std::time::Duration) -> u64 {
        (self.size.saturating_sub(self.there) as f64 / took.as_secs_f64()) as u64
    }
}

/// Items waiting for "replace?" before they're sent.
struct Pending {
    dir: Dir,
    items: Vec<Entry>,
    from_dir: String,
    to_dir: String,
    clashes: Vec<String>,
    /// What's already there under those names (to compare).
    existing: Vec<Entry>,
}

/// The connection editor.
struct Form {
    /// The name being edited (None: a new connection).
    original: Option<String>,
    name: String,
    protocol: Protocol,
    host: String,
    port: String,
    user: String,
    key: String,
    remote: String,
    local: String,
    category: String,
    /// FTPS with TLS from the start.
    implicit: bool,
    /// FTP and FTPS: active mode.
    active: bool,
    error: Option<String>,
    /// The name field gets the keyboard once, when the editor opens.
    focused_once: bool,
    /// The key is a file typed by hand (not one from ~/.ssh).
    key_other: bool,
    /// A new password to keep in the keyring (empty: leave it as it is).
    password: String,
    /// A password is in the keyring for this connection.
    has_saved: bool,
    /// Forget the saved password and passphrase.
    forget: bool,
    /// The height of the editor around its fields, measured as it's drawn.
    chrome: f32,
}

impl Form {
    fn blank() -> Form {
        Form {
            original: None,
            name: String::new(),
            protocol: Protocol::Sftp,
            host: String::new(),
            port: String::new(),
            user: String::new(),
            key: String::new(),
            remote: String::new(),
            local: String::new(),
            category: String::new(),
            implicit: false,
            active: false,
            error: None,
            focused_once: false,
            key_other: false,
            password: String::new(),
            has_saved: false,
            forget: false,
            chrome: 0.0,
        }
    }
    fn from(c: &Connection) -> Form {
        Form {
            original: Some(c.name.clone()),
            name: c.name.clone(),
            protocol: c.protocol,
            host: c.host.clone(),
            port: c.port.map(|p| p.to_string()).unwrap_or_default(),
            user: c.user.clone().unwrap_or_default(),
            key: c.key.clone().unwrap_or_default(),
            remote: c.remote.clone().unwrap_or_default(),
            local: c.local.clone().unwrap_or_default(),
            category: c.category.clone().unwrap_or_default(),
            implicit: c.implicit,
            active: c.active,
            error: None,
            focused_once: false,
            key_other: false,
            password: String::new(),
            has_saved: false,
            forget: false,
            chrome: 0.0,
        }
    }
    fn build(&self) -> Result<Connection, String> {
        let opt = |s: &str| Some(s.trim().to_string()).filter(|s| !s.is_empty());
        if self.name.trim().is_empty() {
            return Err(t!("form-no-name").into());
        }
        if self.host.trim().is_empty() {
            return Err(t!("form-no-address").into());
        }
        let port = match self.port.trim() {
            "" => None,
            p => Some(p.parse::<u16>().map_err(|_| t!("form-bad-port", port = p))?),
        };
        Ok(Connection {
            name: self.name.trim().to_string(),
            protocol: self.protocol,
            host: self.host.trim().to_string(),
            port,
            user: opt(&self.user),
            key: if self.protocol == Protocol::Sftp { opt(&self.key) } else { None },
            remote: opt(&self.remote),
            local: opt(&self.local),
            note: None,
            category: opt(&self.category),
            implicit: self.protocol == Protocol::Ftps && self.implicit,
            active: self.protocol != Protocol::Sftp && self.active,
        })
    }
}

/// The New SSH Key dialog.
struct NewKey {
    name: String,
    kind: rivet_connections::keys::KeyType,
    comment: String,
    pass: String,
    pass2: String,
    error: Option<String>,
    /// Opened from the connection editor: use the new key there.
    for_form: bool,
    focused_once: bool,
}

impl NewKey {
    fn new(for_form: bool) -> NewKey {
        use rivet_connections::keys;
        let kind = keys::KeyType::Ed25519;
        NewKey { name: keys::suggest_name(&keys::ssh_dir(), kind), kind, comment: keys::default_comment(), pass: String::new(), pass2: String::new(), error: None, for_form, focused_once: false }
    }
}

enum Prompt {
    NewFolder(Side, String),
    Rename(Side, String, String),
    Delete(Vec<Entry>),
    Replace(Pending),
    /// An edited file changed on the server since it was opened (index into `edits`).
    EditConflict(usize),
    /// The server wants a password or the key's passphrase.
    Secret(SecretAsk),
    /// Details and permissions of a file or folder.
    Info(InfoState),
    /// The server's certificate needs trusting, or changed since it was trusted.
    Certificate(CertAsk),
    /// Put a connection in a new category: (connection, name being typed).
    NewCategory(String, String),
    /// Rename a category: (old name, new name being typed).
    RenameCategory(String, String),
}

pub(super) struct SecretAsk {
    conn: Connection,
    kind: rivet_connections::secrets::Kind,
    text: String,
    remember: bool,
    /// The last one given was refused.
    wrong: bool,
    focused_once: bool,
}

pub(super) struct CertAsk {
    conn: Connection,
    /// Its fingerprint, and the one trusted before when it changed.
    fingerprint: String,
    previous: Option<String>,
    /// What the login was going to use, to try again with.
    secret: Option<crate::session::Secret>,
}

pub(super) struct InfoState {
    side: Side,
    entry: Entry,
    /// Where it is: a path, or the server address.
    location: String,
    mode: u32,
    recursive: bool,
}

/// What's being dragged between the panes.
#[derive(Clone)]
struct DragItems {
    from: Side,
    items: Vec<Entry>,
}

pub struct FtpApp {
    /// For work on other threads to wake the window when it's done.
    ctx: egui::Context,
    store: Store,
    mime: MimeDb,
    /// The desktop's icon theme, for the window's own symbols.
    icons: IconTheme,
    /// What files and folders in the panes are drawn with: Rivet's own icons unless changed.
    files: IconTheme,
    /// The theme, fonts and the desktop's colors, followed live.
    look: LiveLook,

    local: Pane,
    remote: Pane,
    focus: Side,
    s: Settings,
    /// The server's starting folder (Go → Server Home).
    remote_home: Option<String>,
    /// Put the keyboard in the quick-connect field next frame.
    focus_quick: bool,

    prefs_open: bool,
    prefs_page: prefs::Page,
    prefs_win: windows::WinState,
    app_icon: Option<egui::TextureHandle>,

    conn: Option<Connection>,
    browse: Option<Session>,
    transfer: Option<Session>,
    connecting: bool,
    /// Browse requests in flight: id → what to say when it's done, and what it does (to report errors and refresh).
    pending: HashMap<u64, (String, Op)>,
    list_req: Option<u64>,

    queue: Vec<Job>,
    quick: String,
    /// The status bar's lines: what just happened, or what went wrong.
    lines: rivet_look::status::Lines,
    /// Files dropped on the window are listened for (on Wayland).
    drops: bool,
    form: Option<Form>,
    prompt: Option<Prompt>,
    shot: Option<rivet_kit::Shot>,
    /// The menus on a panel (Rivet Shell's app menu), when one shows them.
    appmenu: rivet_menu::AppMenu,
    /// Test hook RIVET_FTP_SEND="up:a,b;down:c": transfers to start once the server folder is listed.
    hook_send: Option<String>,
    /// Test hook RIVET_FTP_QUEUE=1: sample transfers in every state, added before the picture.
    hook_queue: bool,

    /// SSH keys in ~/.ssh (read in the background when first needed).
    keys: Vec<rivet_connections::keys::SshKey>,
    keys_rx: Option<std::sync::mpsc::Receiver<Vec<rivet_connections::keys::SshKey>>>,
    keys_asked: bool,
    new_key: Option<NewKey>,

    /// Server files open in editors.
    edits: Vec<edit::EditSession>,
    /// Every tab; the open one's state is in the fields above (its slot holds a blank).
    tabs: Vec<tabs::ConnTab>,
    active: usize,
    /// A background tab is swapped in (for its replies only).
    in_background: bool,
    /// Test hook RIVET_FTP_TABS=NAME,NAME: open these, each in a tab.
    hook_tabs: Option<String>,
    /// The light box, when open.
    preview: Option<preview::PreviewState>,
    /// Test hook RIVET_FTP_PREVIEW=local:NAME or remote:NAME.
    hook_preview: Option<String>,
    apps: Option<Vec<rivet_xdg::launch::DesktopApp>>,
    /// The installed apps, being read on a thread since startup.
    apps_rx: Option<std::sync::mpsc::Receiver<Vec<rivet_xdg::launch::DesktopApp>>>,
    /// Test hook RIVET_FTP_EDIT=NAME: edit this server file once the folder is listed.
    hook_edit: Option<String>,
    /// Test hook RIVET_FTP_INFO=NAME: open Info for this server file once listed.
    hook_info: Option<String>,

    /// The password or passphrase the current connection logged in with.
    secret: Option<crate::session::Secret>,
    /// Keep these in the keyring once the login works: (connection, kind, secret).
    remember: Vec<(String, rivet_connections::secrets::Kind, String)>,
    shot_wait: u32,
    /// Time spent building each frame, and when the first was ready (for RIVET_FRAME_STATS).
    frame_times: Vec<f64>,
    first_frame_ms: Option<f64>,
}

impl eframe::App for FtpApp {
    /// Test hook for checks: RIVET_FTP_RIGHTCLICK=X,Y right-clicks there once the window has
    /// settled (screenshot runs only).
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        let Some(shot) = &self.shot else { return };
        // RIVET_FTP_CLICK=X,Y does the same with the left button.
        let (var, button) = if std::env::var_os("RIVET_FTP_CLICK").is_some() { ("RIVET_FTP_CLICK", egui::PointerButton::Primary) } else { ("RIVET_FTP_RIGHTCLICK", egui::PointerButton::Secondary) };
        let Some((x, y)) = std::env::var(var).ok().and_then(|v| {
            let (a, b) = v.split_once(',')?;
            Some((a.trim().parse::<f32>().ok()?, b.trim().parse::<f32>().ok()?))
        }) else {
            return;
        };
        let pos = Pos2::new(x, y);
        // RIVET_FTP_HOVER: only move the pointer there (to show a tooltip).
        if std::env::var_os("RIVET_FTP_HOVER").is_some() {
            if shot.frames() == 30 {
                raw.events.push(egui::Event::PointerMoved(pos));
            }
            return;
        }
        match shot.frames() {
            30 => raw.events.push(egui::Event::PointerMoved(pos)),
            31 => raw.events.push(egui::Event::PointerButton { pos, button, pressed: true, modifiers: Default::default() }),
            32 => raw.events.push(egui::Event::PointerButton { pos, button, pressed: false, modifiers: Default::default() }),
            _ => {}
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let frame_start = std::time::Instant::now();
        if !self.drops && self.shot.is_none() {
            self.drops = true;
            rivet_kit::wldrop::start_for(frame, &ctx);
        }
        self.look.set_fonts(&ctx, "", "", "");
        self.look.set_style(self.s.look.style);
        self.look.frame(&ctx, &self.s.look.choice(), self.shot.is_none());
        let colors = rivet_look::builtin_icons::BuiltinColors::new(self.look.accent(&self.s.look.choice()), &ctx.global_style().visuals);
        self.files.use_set(&rivet_look::icons::IconSet::default(), colors);
        rivet_look::crash::show_unseen(&ctx, &crate::CRASH);
        self.poll(&ctx);
        self.poll_local();
        self.poll_background(&ctx);
        if let Some(list) = self.hook_tabs.take() {
            for name in list.split(',') {
                if let Some(c) = self.store.find(name.trim()).cloned() {
                    self.open_connection(c, &ctx, false);
                }
            }
        }
        // The menus on the panel: what was chosen there runs here, and F10 opens them there.
        let appmenu = self.appmenu.clone();
        appmenu.keys(&ctx);
        appmenu.frame(&ctx, |m| self.menus(m, &ctx));
        self.shortcuts(&ctx);
        self.keys(&ctx);
        let v = ctx.global_style().visuals.clone();
        // The bar, the toolbar's menu button, or neither while the panel's App Menu shows them.
        let placement = self.appmenu.placement(self.s.show_menubar);
        if placement == rivet_menu::Placement::Bar {
            let bar = egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin::symmetric(6, 2));
            egui::Panel::top("menubar").show_separator_line(false).frame(bar).show(ui, |ui| {
                egui::MenuBar::new().ui(ui, |ui| self.menus(&mut rivet_menu::Menus::draw(ui), &ctx));
            });
        }
        rivet_look::toolbar::panel("toolbar", v.panel_fill).show(ui, |ui| self.toolbar(ui, placement));
        self.status_bar(ui);
        let side = egui::Frame::new().fill(v.panel_fill).inner_margin(egui::Margin { left: 10, right: 8, top: 0, bottom: 8 });
        if self.s.show_sidebar {
            egui::Panel::left("sites").show_separator_line(false).frame(side).resizable(true).default_size(rivet_look::sidebar::NAV_WIDTH).size_range(170.0..=360.0).show(ui, |ui| self.sidebar(ui));
        }
        if self.s.show_queue {
            // A card lined up under the panes, the same gap below them as between them.
            let left = if self.s.show_sidebar { 0 } else { 12 };
            let q = egui::Frame::new().fill(v.panel_fill).inner_margin(egui::Margin { left, right: 12, top: 10, bottom: 8 });
            egui::Panel::bottom("queue").show_separator_line(false).frame(q).resizable(true).default_size(230.0).size_range(110.0..=440.0).show(ui, |ui| self.queue_panel(ui));
        }
        let left_pad = if self.s.show_sidebar { 0 } else { 12 };
        // The tabs sit above the panes (beside the sidebar, not over it).
        if self.tab_count() > 1 {
            let bar = egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin { left: left_pad, right: 12, top: 0, bottom: 6 });
            egui::Panel::top("tabs").show_separator_line(false).frame(bar).show(ui, |ui| self.tab_bar(ui));
        }
        let main = egui::Frame::new().fill(v.panel_fill).inner_margin(egui::Margin { left: left_pad, right: 12, top: 0, bottom: if self.s.show_queue { 0 } else { 8 } });
        egui::CentralPanel::default().frame(main).show(ui, |ui| {
            let r = ui.max_rect();
            let gap = 10.0;
            let w = (r.width() - gap) / 2.0;
            let left = Rect::from_min_size(r.min, Vec2::new(w, r.height()));
            let right = Rect::from_min_size(Pos2::new(left.right() + gap, r.top()), Vec2::new(w, r.height()));
            self.draw_pane(ui, Side::Local, left);
            self.draw_pane(ui, Side::Remote, right);
        });
        // Files dropped on the window are sent to the server's folder.
        let hint = if self.transfer.is_some() { self.remote.path.clone() } else { t!("tip-connect-first").to_string() };
        let dropped = rivet_kit::wldrop::show(&ctx, ctx.content_rect(), t!("drop-upload"), &hint);
        if !dropped.is_empty() {
            self.upload_dropped(dropped);
        }
        self.watch_edits(&ctx);
        self.windows(&ctx);
        self.dialogs(&ctx);
        self.preview_window(&ctx);
        // RIVET_FTP_QUEUE: once connected and the real transfers are done, add the samples and
        // take the picture straight away (they never finish).
        if self.hook_queue && self.shot.is_some() && !self.connecting && !self.remote.loading && self.hook_send.is_none() && !self.queue.iter().any(|j| j.state == JobState::Waiting) {
            self.hook_queue = false;
            self.sample_queue();
            self.shot_wait = 800;
            ctx.request_repaint();
        }
        if let Some(shot) = self.shot.as_mut() {
            // Checks: wait for logging in and listing to finish first (up to about 10 s).
            let editing = self.hook_edit.is_some() || self.edits.iter().any(|e| e.saved_at.is_none() && !matches!(e.state, edit::EditState::Failed(_)));
            let previewing = self.preview.as_ref().is_some_and(|p| !p.lb.current().ready) || self.hook_preview.is_some();
            let busy = previewing || self.connecting || self.local.loading || self.remote.loading || !self.pending.is_empty() || self.hook_send.is_some() || self.queue.iter().any(|j| j.state == JobState::Waiting) || editing;
            if busy && self.shot_wait < 800 {
                self.shot_wait += 1;
                ctx.request_repaint();
            } else {
                shot.step(&ctx);
            }
            if std::env::var_os("RIVET_FRAME_STATS").is_some() {
                self.frame_times.push(frame_start.elapsed().as_secs_f64() * 1000.0);
                self.first_frame_ms.get_or_insert_with(|| crate::STARTED.get().map(|t| t.elapsed().as_secs_f64() * 1000.0).unwrap_or(0.0));
                if shot.frames() == shot.after {
                    print_frame_stats(&self.frame_times, self.first_frame_ms);
                }
            }
        }
    }
}

/// Checks: how long frames took in a screenshot run. The first ten are left out of the median,
/// since fonts, icons and the folders load then.
fn print_frame_stats(times: &[f64], first: Option<f64>) {
    if let Some(f) = first {
        println!("first frame ready {f:.0} ms after start");
    }
    if times.len() <= 10 {
        return;
    }
    let mut t = times[10..].to_vec();
    t.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let head: f64 = times[..10].iter().sum();
    println!("first 10 frames: {head:.1} ms total; afterwards median {:.2} ms, 95th percentile {:.2} ms per frame", t[t.len() / 2], t[t.len() * 95 / 100]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::listing::Entry;
    use eframe::egui::accesskit::Role;
    use rivet_connections::Protocol;

    /// The window as a screenshot run has it, so nothing of the person's is changed.
    fn app(ctx: &egui::Context) -> FtpApp {
        FtpApp::new(&eframe::CreationContext::_new_kittest(ctx.clone()), None, Some("unused.png".into()))
    }

    /// A session to a port nothing listens on: it takes requests and never answers them.
    fn session(ctx: &egui::Context) -> Session {
        let conn = Connection { protocol: Protocol::Ftp, port: Some(1), ..Connection::from_url("test", "ftp://127.0.0.1").unwrap() };
        Session::open(&conn, ctx.clone(), None, 0)
    }

    fn send_one(app: &mut FtpApp, name: &str) {
        let items = vec![Entry { name: name.into(), ..Default::default() }];
        app.enqueue(Pending { dir: Dir::Up, items, from_dir: "/from".into(), to_dir: "/to".into(), clashes: Vec::new(), existing: Vec::new() }, true);
    }

    #[test]
    fn a_new_sessions_jobs_do_not_reuse_the_last_ones_numbers() {
        let ctx = egui::Context::default();
        let mut app = app(&ctx);
        app.transfer = Some(session(&ctx));
        send_one(&mut app, "first");
        app.disconnect();
        assert!(matches!(app.queue[0].state, JobState::Failed(_)), "unfinished transfers are marked as cut off");
        app.transfer = Some(session(&ctx));
        send_one(&mut app, "second");
        assert_ne!(app.queue[0].id, app.queue[1].id);
    }

    #[test]
    fn a_failed_transfer_is_only_sent_again_to_its_own_server() {
        let ctx = egui::Context::default();
        let mut app = app(&ctx);
        let first = Connection::from_url("first", "ftp://me@127.0.0.1:1").unwrap();
        app.conn = Some(first.clone());
        app.transfer = Some(session(&ctx));
        send_one(&mut app, "file");
        app.disconnect();
        app.conn = Some(Connection { host: "localhost".into(), ..first.clone() });
        app.transfer = Some(session(&ctx));
        assert_eq!(app.retry_here(&app.queue[0]), Some(false));
        let id = app.queue[0].id;
        app.retry_job(0);
        assert!(matches!(app.queue[0].state, JobState::Failed(_)) && app.queue[0].id == id, "not sent to another server");
        // The same server under another name is the same server.
        app.conn = Some(Connection { name: "renamed".into(), ..first });
        app.retry_job(0);
        assert!(app.queue[0].state == JobState::Waiting && app.queue[0].id != id);
    }

    #[test]
    fn a_resumed_transfers_speed_counts_only_what_was_sent() {
        let ctx = egui::Context::default();
        let mut app = app(&ctx);
        app.sample_queue();
        let job = &mut app.queue[0];
        (job.size, job.there) = (10_000, 8_000);
        assert_eq!(job.average_speed(std::time::Duration::from_secs(2)), 1_000);
    }

    #[test]
    fn clear_finished_leaves_the_list_drawable() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut app = app(&ctx);
        app.sample_queue();
        let waiting = app.queue.iter().filter(|j| j.state == JobState::Waiting).count();
        assert!(waiting < app.queue.len());
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(900.0, 400.0));
        let frame = |app: &mut FtpApp, events| {
            let input = egui::RawInput { screen_rect: Some(screen), events, focused: true, ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| app.queue_panel(ui));
            out.textures_delta.clear();
            out.platform_output.accesskit_update
        };
        frame(&mut app, vec![]);
        let tree = frame(&mut app, vec![]).expect("AccessKit is on");
        let button = tree.nodes.iter().find(|(_, n)| n.role() == Role::Button && n.label() == Some(t!("queue-clear"))).expect("the Clear Finished button").1.bounds().unwrap();
        let pos = Pos2::new((button.x0 + button.x1) as f32 / 2.0, (button.y0 + button.y1) as f32 / 2.0);
        let press = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        frame(&mut app, vec![egui::Event::PointerMoved(pos)]);
        frame(&mut app, vec![press(true)]);
        frame(&mut app, vec![press(false)]);
        frame(&mut app, vec![]);
        assert_eq!(app.queue.len(), waiting);
    }
}
