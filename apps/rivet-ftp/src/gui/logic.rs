//! Connecting, browsing, transfers and file actions.

use std::collections::{BTreeSet, HashMap};
use std::path::Path;

use eframe::egui::{self, Key};
use rivet_connections::{Connection, Store};
use rivet_look::icons::{self, IconTheme};
use rivet_xdg::mime::MimeDb;

use super::*;
use crate::settings::OnExists;
use crate::listing::{self, Entry};
use crate::session::{self, Reply, Request, Session};

impl FtpApp {
    pub fn new(cc: &eframe::CreationContext, open: Option<String>, screenshot: Option<std::path::PathBuf>) -> FtpApp {
        let home = rivet_xdg::places::home();
        let mut app = FtpApp {
            ctx: cc.egui_ctx.clone(),
            store: Store::load(),
            mime: MimeDb::load(),
            icons: IconTheme::new(&icons::detect_system_theme()),
            files: IconTheme::for_set(&icons::IconSet::default()),
            look: LiveLook::new(),
            local: Pane { path: home.to_string_lossy().into_owned(), ..Default::default() },
            remote: Pane::default(),
            focus: Side::Local,
            s: if screenshot.is_some() { Settings::default() } else { Settings::load() },
            remote_home: None,
            focus_quick: false,
            prefs_open: false,
            prefs_page: super::prefs::Page::Appearance,
            prefs_win: rivet_look::windows::WinState::new(10, eframe::egui::Vec2::new(840.0, 620.0)),
            app_icon: None,
            conn: None,
            browse: None,
            transfer: None,
            connecting: false,
            pending: HashMap::new(),
            list_req: None,
            queue: Vec::new(),
            quick: String::new(),
            lines: rivet_look::status::Lines::new(),
            drops: false,
            form: None,
            prompt: None,
            // Screenshots: RIVET_APPMENU=1 draws the window as it is with its menus on the panel.
            appmenu: match &screenshot {
                Some(_) if std::env::var("RIVET_APPMENU").as_deref() == Ok("1") => rivet_menu::AppMenu::shown_for_check(),
                Some(_) => rivet_menu::AppMenu::inert(),
                None => rivet_menu::AppMenu::start(),
            },
            shot: screenshot.map(rivet_kit::Shot::new),
            hook_send: std::env::var("RIVET_FTP_SEND").ok(),
            hook_queue: std::env::var_os("RIVET_FTP_QUEUE").is_some(),
            keys: Vec::new(),
            keys_rx: None,
            keys_asked: false,
            new_key: None,
            edits: Vec::new(),
            tabs: vec![Default::default()],
            active: 0,
            in_background: false,
            hook_tabs: std::env::var("RIVET_FTP_TABS").ok(),
            preview: None,
            hook_preview: std::env::var("RIVET_FTP_PREVIEW").ok(),
            apps: None,
            apps_rx: {
                let (tx, rx) = std::sync::mpsc::channel();
                std::thread::spawn(move || {
                    let _ = tx.send(rivet_xdg::launch::all_apps());
                });
                Some(rx)
            },
            hook_edit: std::env::var("RIVET_FTP_EDIT").ok(),
            hook_info: std::env::var("RIVET_FTP_INFO").ok(),
            secret: None,
            remember: Vec::new(),
            shot_wait: 0,
            frame_times: Vec::new(),
            first_frame_ms: None,
        };
        if screenshot_mode(&app) {
            crate::settings::hold();
        }
        if app.s.remember_local && std::path::Path::new(&app.s.last_local).is_dir() {
            app.local.path = app.s.last_local.clone();
        }
        // Test hooks for checks: start in this local folder; a style; a Preferences page.
        if let Ok(p) = std::env::var("RIVET_FTP_LOCAL") {
            app.local.path = p;
        }
        if let Ok(t) = std::env::var("RIVET_FTP_THEME") {
            app.s.look.for_shot(&t);
        }
        if let Ok(p) = std::env::var("RIVET_FTP_PREFS") {
            app.prefs_open = true;
            app.prefs_page = match p.as_str() {
                "transfers" => super::prefs::Page::Transfers,
                "connections" => super::prefs::Page::Connections,
                "keys" => super::prefs::Page::Keys,
                "toolbar" => super::prefs::Page::Toolbar,
                "about" => super::prefs::Page::About,
                "keyboard" => super::prefs::Page::Keyboard,
                _ => super::prefs::Page::Appearance,
            };
        }
        // The Keyboard page (it was a window of its own).
        if std::env::var_os("RIVET_FTP_KEYS").is_some() {
            app.prefs_open = true;
            app.prefs_page = super::prefs::Page::Keyboard;
        }
        if std::env::var_os("RIVET_FTP_NEWKEY").is_some() {
            app.new_key = Some(NewKey::new(false));
        }
        if std::env::var_os("RIVET_FTP_NO_MENUBAR").is_some() {
            app.s.show_menubar = false;
        }
        // Test hook: RIVET_FTP_TOOLBAR=menu,quick-connect,… sets the toolbar.
        if let Ok(t) = std::env::var("RIVET_FTP_TOOLBAR") {
            app.s.toolbar = crate::settings::parse_toolbar(&t);
        }
        app.reload_local();
        if let Some(name) = open {
            match app.store.find(&name).cloned() {
                Some(c) => app.connect(c, &cc.egui_ctx),
                None => app.say(t!("said-no-connection", name = name.as_str()), true),
            }
        }
        // Test hook for checks: open the connection editor (RIVET_FTP_FORM=ftps or ftp picks that type).
        if let Ok(kind) = std::env::var("RIVET_FTP_FORM") {
            let mut form = Form::blank();
            form.protocol = rivet_connections::Protocol::parse(&kind).unwrap_or(rivet_connections::Protocol::Sftp);
            app.form = Some(form);
        }
        // Test hook: RIVET_FTP_CERT=new or changed asks about a certificate, with sample fingerprints.
        if let Ok(kind) = std::env::var("RIVET_FTP_CERT")
            && let Ok(conn) = Connection::from_url("Public mirror", "ftps://files.example.org")
        {
            let previous = (kind == "changed").then(|| "3c9e".repeat(16));
            app.prompt = Some(Prompt::Certificate(CertAsk { conn, fingerprint: "a1f0".repeat(16), previous, secret: None }));
        }
        app
    }

    // ---------------------------------------------------------------- the status bar

    /// Put a line in the status bar: what just happened, or (`bad`) what went wrong.
    pub(super) fn say(&mut self, text: impl Into<String>, bad: bool) {
        let line = if bad { rivet_look::status::Line::problem(text, "", "") } else { rivet_look::status::Line::done(text) };
        self.lines.say(&self.ctx, line);
    }

    /// Work under way in the status bar, until the next line replaces it.
    pub(super) fn say_working(&mut self, text: impl Into<String>) {
        self.lines.say(&self.ctx, rivet_look::status::Line::working(text));
    }

    pub(super) fn icon(&mut self, ctx: &egui::Context, e: &Entry) -> Option<egui::TextureHandle> {
        let px = (16.0 * ctx.pixels_per_point()).round() as u32;
        if e.is_dir {
            return self.files.texture(ctx, &["folder", "inode-directory"], px);
        }
        let mime = self.mime.guess_by_name(Path::new(&e.name)).unwrap_or_else(|| "application/octet-stream".into());
        let names = self.mime.icon_names(&mime);
        let mut refs: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
        refs.push("text-x-generic");
        self.files.texture(ctx, &refs, px)
    }

    pub(super) fn named_icon(&mut self, ctx: &egui::Context, names: &[&str]) -> Option<egui::TextureHandle> {
        let px = (16.0 * ctx.pixels_per_point()).round() as u32;
        self.icons.texture(ctx, names, px)
    }

    // ---------------------------------------------------------------- connecting

    pub(super) fn connect(&mut self, c: Connection, ctx: &egui::Context) {
        self.disconnect();
        if let Some(l) = &c.local {
            let p = expand(l);
            if p.is_dir() {
                self.local.path = p.to_string_lossy().into_owned();
                self.reload_local();
            }
        }
        // A remembered password or passphrase (never read during checks).
        let secret = if crate::settings::held() {
            None
        } else {
            use rivet_connections::secrets::{Kind, lookup};
            let s = crate::session::Secret { password: lookup(&c.name, Kind::Password), passphrase: lookup(&c.name, Kind::Passphrase) };
            (s.password.is_some() || s.passphrase.is_some()).then_some(s)
        };
        self.open_session(c, secret, ctx);
    }

    /// Log in with this password/passphrase (or none).
    pub(super) fn open_session(&mut self, c: Connection, secret: Option<crate::session::Secret>, ctx: &egui::Context) {
        self.browse = Some(Session::open(&c, ctx.clone(), secret.clone(), self.s.speed_limit_kbit));
        self.secret = secret;
        self.connecting = true;
        self.remote = Pane { loading: true, sort: self.remote.sort, ..Default::default() };
        self.say_working(t!("said-connecting", target = c.target()));
        self.conn = Some(c);
    }

    pub(super) fn disconnect(&mut self) {
        self.browse = None;
        self.transfer = None;
        self.conn = None;
        self.connecting = false;
        self.pending.clear();
        self.list_req = None;
        self.remote = Pane { sort: self.remote.sort, ..Default::default() };
        self.remote_home = None;
        for j in &mut self.queue {
            if j.state == JobState::Waiting {
                j.state = JobState::Failed(t!("job-disconnected").into());
            }
        }
        self.previews_lost();
    }

    pub(super) fn poll(&mut self, ctx: &egui::Context) {
        let mut replies = Vec::new();
        if let Some(s) = &self.browse {
            while let Ok(r) = s.rx.try_recv() {
                replies.push(r);
            }
        }
        for r in replies {
            match r {
                Reply::Connected(home) => {
                    self.connecting = false;
                    self.remote_home = Some(home.clone());
                    let start = self.conn.as_ref().and_then(|c| c.remote.clone()).unwrap_or(home);
                    if let Some(c) = self.conn.clone() {
                        self.say(t!("said-connected", target = c.target()), false);
                        // Transfers get their own session, so browsing never waits behind them.
                        self.transfer = Some(Session::open(&c, ctx.clone(), self.secret.clone(), self.s.speed_limit_kbit));
                        // It worked: keep what was asked to be remembered.
                        for (name, kind, secret) in std::mem::take(&mut self.remember) {
                            if let Err(e) = rivet_connections::secrets::store(&name, kind, &secret) {
                                self.say(t!("said-connected-no-keyring", error = e.to_string()), true);
                            }
                        }
                    }
                    self.open_remote(start);
                }
                Reply::Listing(path, entries) => {
                    if path == self.remote.path {
                        let hidden = self.s.show_hidden;
                        let mut entries: Vec<Entry> = entries.into_iter().filter(|e| hidden || !e.name.starts_with('.')).collect();
                        listing::sort_by(&mut entries, self.remote.sort);
                        self.remote.set_entries(entries);
                        let names: BTreeSet<String> = self.remote.entries.iter().map(|e| e.name.clone()).collect();
                        self.remote.selected.retain(|n| names.contains(n));
                        self.remote.loading = false;
                        self.remote.error = None;
                        // Test hook: in the tab (folder) that has the named files.
                        if let Some(spec) = self.hook_send.take()
                            && !self.run_send_hook(&spec)
                        {
                            self.hook_send = Some(spec);
                        }
                        if let Some(name) = self.hook_preview.clone().and_then(|h| h.strip_prefix("remote:").map(str::to_string)) {
                            self.hook_preview = None;
                            self.select_only(Side::Remote, &name);
                            self.open_preview(Side::Remote);
                        }
                        if let Some(name) = self.hook_info.take() {
                            self.select_only(Side::Remote, &name);
                            self.show_info(Side::Remote);
                        }
                        if let Some(name) = self.hook_edit.take()
                            && let Some(e) = self.remote.entries.iter().find(|e| e.name == name).cloned()
                        {
                            // Test hook: RIVET_FTP_EDITOR_CMD is the "editor" (an Exec line).
                            let app = std::env::var("RIVET_FTP_EDITOR_CMD").ok().map(|exec| rivet_xdg::launch::DesktopApp { id: "test-editor".into(), name: "Test editor".into(), exec, icon: String::new(), mimes: Vec::new(), categories: Vec::new(), terminal: false });
                            self.edit_remote(&e, app);
                        }
                    }
                }
                Reply::Done(id, err) => {
                    let what = self.pending.remove(&id);
                    if Some(id) == self.list_req {
                        self.list_req = None;
                        self.remote.loading = false;
                        if let Some(e) = err {
                            self.remote.error = Some(e);
                            self.remote.set_entries(Vec::new());
                        }
                        continue;
                    }
                    match err {
                        Some(e) => {
                            let error = first_line(&e);
                            let text = match what.map(|w| w.1) {
                                Some(Op::Mkdir) => t!("said-cant-make-folder", error = error),
                                Some(Op::Rename) => t!("said-cant-rename", error = error),
                                Some(Op::Delete(name)) => t!("said-cant-delete", name = name, error = error),
                                Some(Op::Chmod) => t!("said-cant-permissions", error = error),
                                None => t!("said-that-failed", error = error),
                            };
                            self.say(text, true);
                        }
                        None => {
                            if let Some((w, _)) = what {
                                self.say(w, false);
                            }
                        }
                    }
                    self.reload_remote();
                }
                // Browsing never asks for one file's details, or copies.
                Reply::Stat(..) | Reply::Started(..) => {}
                Reply::AuthFailed(why) => {
                    use rivet_connections::secrets::Kind;
                    let Some(c) = self.conn.clone() else { continue };
                    let tried = self.secret.clone();
                    self.disconnect();
                    self.remember.clear();
                    // A key with a passphrase, not tried yet: ask for that; otherwise the password.
                    let key_locked = c.key.as_deref().map(expand).and_then(|p| std::fs::read_to_string(p).ok()).and_then(|t| rivet_connections::keys::has_passphrase(&t)).unwrap_or(false);
                    let kind = match &tried {
                        None if key_locked => Kind::Passphrase,
                        None => Kind::Password,
                        Some(s) if s.passphrase.is_some() && s.password.is_none() && key_locked => Kind::Passphrase,
                        Some(_) => Kind::Password,
                    };
                    self.say(format!("{}: {}", c.name, why), tried.is_some());
                    let remember = rivet_connections::secrets::available() && !crate::settings::held();
                    self.prompt = Some(Prompt::Secret(SecretAsk { conn: c, kind, text: String::new(), remember, wrong: tried.is_some(), focused_once: false }));
                }
                Reply::Certificate(fingerprint, previous) => {
                    let Some(conn) = self.conn.clone() else { continue };
                    let secret = self.secret.clone();
                    self.disconnect();
                    self.prompt = Some(Prompt::Certificate(CertAsk { conn, fingerprint, previous, secret }));
                }
                Reply::Closed(why) => {
                    let name = self.conn.as_ref().map(|c| c.name.clone()).unwrap_or_default();
                    self.disconnect();
                    self.say(if name.is_empty() { why } else { format!("{name}: {why}") }, true);
                }
            }
        }
        // The transfer session.
        let mut done = Vec::new();
        let mut stats = Vec::new();
        let mut closed = None;
        if let Some(s) = &self.transfer {
            while let Ok(r) = s.rx.try_recv() {
                match r {
                    Reply::Done(id, err) => done.push((id, err)),
                    Reply::Stat(id, e) => stats.push((id, e)),
                    Reply::Started(id, there) => {
                        if let Some(j) = self.queue.iter_mut().find(|j| j.id == id) {
                            j.resumable = true;
                            j.there = there;
                        }
                    }
                    Reply::Closed(why) => closed = Some(why),
                    _ => {}
                }
            }
        }
        // Answers for files open in editors are theirs.
        let done = self.edit_replies(done, stats);
        let done = self.preview_replies(done);
        let (mut local, mut remote) = (false, false);
        for (id, err) in done {
            if let Some(j) = self.queue.iter_mut().find(|j| j.id == id) {
                j.took = j.started.map(|t| t.elapsed());
                j.state = match err {
                    None => JobState::Done,
                    Some(e) => JobState::Failed(first_line(&e).to_string()),
                };
                match j.dir {
                    Dir::Up => remote |= j.to_dir == self.remote.path,
                    Dir::Down => local |= j.to_dir == self.local.path,
                }
            }
        }
        if self.s.clear_finished {
            self.queue.retain(|j| j.state != JobState::Done);
        }
        if let Some(why) = closed {
            self.transfer = None;
            for j in &mut self.queue {
                if j.state == JobState::Waiting {
                    j.state = JobState::Failed(why.clone());
                }
            }
        }
        if local {
            self.reload_local();
        }
        if remote {
            self.reload_remote();
        }
        if self.queue.iter().any(|j| j.state == JobState::Waiting) {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
    }

    // ---------------------------------------------------------------- navigation

    /// Read the local folder again, on a thread; `poll_local` takes the answer.
    pub(super) fn reload_local(&mut self) {
        let (tx, rx) = std::sync::mpsc::channel();
        let (path, hidden, order, ctx) = (self.local.path.clone(), self.s.show_hidden, self.local.sort, self.ctx.clone());
        std::thread::spawn(move || {
            let read = listing::read_local(Path::new(&path), hidden, order);
            let _ = tx.send((path, order, read));
            ctx.request_repaint();
        });
        self.local.listing_rx = Some(rx);
        self.local.loading = true;
        self.local.loading_since.get_or_insert_with(std::time::Instant::now);
    }

    /// The local folder's listing, once its thread has read it.
    pub(super) fn poll_local(&mut self) {
        let Some(rx) = &self.local.listing_rx else { return };
        let (path, order, read) = match rx.try_recv() {
            Ok(r) => r,
            Err(std::sync::mpsc::TryRecvError::Empty) => return,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => (self.local.path.clone(), self.local.sort, Err(t!("said-cant-read").into())),
        };
        self.local.listing_rx = None;
        self.local.loading = false;
        self.local.loading_since = None;
        match read {
            Ok(mut v) => {
                // The order was changed while it was being read.
                if order != self.local.sort {
                    listing::sort_by(&mut v, self.local.sort);
                }
                self.local.set_entries(v);
                self.local.error = None;
                if self.s.remember_local && self.s.last_local != path {
                    self.s.last_local = path;
                    self.s.save();
                }
            }
            Err(e) => {
                self.local.set_entries(Vec::new());
                self.local.error = Some(e);
            }
        }
        let names: BTreeSet<&str> = self.local.entries.iter().map(|e| e.name.as_str()).collect();
        self.local.selected.retain(|n| names.contains(n.as_str()));
        if self.local.cursor.is_some_and(|c| c >= self.local.entries.len()) {
            self.local.cursor = None;
        }
        if let Some(name) = self.local.reselect.take() {
            self.select_only(Side::Local, &name);
        }
        // Test hook: RIVET_FTP_PREVIEW=local:NAME.
        if let Some(name) = self.hook_preview.clone().and_then(|h| h.strip_prefix("local:").map(str::to_string)) {
            self.hook_preview = None;
            self.select_only(Side::Local, &name);
            self.open_preview(Side::Local);
        }
    }

    pub(super) fn reload_remote(&mut self) {
        if self.remote.path.is_empty() {
            return;
        }
        let p = self.remote.path.clone();
        if let Some(s) = self.browse.as_mut() {
            self.list_req = Some(s.send(Request::List(p)));
            self.remote.loading = true;
        }
    }

    pub(super) fn reload(&mut self, side: Side) {
        match side {
            Side::Local => self.reload_local(),
            Side::Remote => self.reload_remote(),
        }
    }

    pub(super) fn open_local(&mut self, path: String) {
        let old = std::mem::replace(&mut self.local.path, path);
        self.local.selected.clear();
        self.local.filter.clear();
        self.local.cursor = None;
        // The old folder's items would act on the new folder until it's read.
        self.local.set_entries(Vec::new());
        self.local.error = None;
        self.reload_local();
        // Coming up out of a folder: select it.
        let oldp = Path::new(&old);
        if oldp.parent().is_some_and(|p| p.to_string_lossy() == self.local.path.as_str())
            && let Some(name) = oldp.file_name().map(|n| n.to_string_lossy().into_owned())
        {
            self.select_only(Side::Local, &name);
        }
    }

    pub(super) fn open_remote(&mut self, path: String) {
        if self.browse.is_none() {
            return;
        }
        self.remote.path = path;
        self.remote.selected.clear();
        self.remote.filter.clear();
        self.remote.cursor = None;
        self.remote.set_entries(Vec::new());
        self.remote.error = None;
        self.reload_remote();
    }

    pub(super) fn go_up(&mut self, side: Side) {
        match side {
            Side::Local => {
                if let Some(p) = Path::new(&self.local.path).parent() {
                    self.open_local(p.to_string_lossy().into_owned());
                }
            }
            Side::Remote => {
                if !self.remote.path.is_empty() && self.remote.path != "/" {
                    let p = session::parent(&self.remote.path);
                    self.open_remote(p);
                }
            }
        }
    }

    pub(super) fn pane(&mut self, side: Side) -> &mut Pane {
        match side {
            Side::Local => &mut self.local,
            Side::Remote => &mut self.remote,
        }
    }

    pub(super) fn pane_ref(&self, side: Side) -> &Pane {
        match side {
            Side::Local => &self.local,
            Side::Remote => &self.remote,
        }
    }

    /// Open a folder, or send a file to the other side.
    pub(super) fn activate(&mut self, side: Side, e: &Entry) {
        if e.is_dir || (e.is_link && side == Side::Remote) {
            match side {
                Side::Local => {
                    let p = Path::new(&self.local.path).join(&e.name);
                    self.open_local(p.to_string_lossy().into_owned());
                }
                Side::Remote => {
                    let p = session::join(&self.remote.path, &e.name);
                    self.open_remote(p);
                }
            }
        } else {
            self.transfer_items(side, vec![e.clone()]);
        }
    }

    pub(super) fn select_only(&mut self, side: Side, name: &str) {
        let p = self.pane(side);
        if p.listing_rx.is_some() {
            p.reselect = Some(name.to_string());
        }
        p.selected.clear();
        p.selected.insert(name.to_string());
        p.cursor = p.entries.iter().position(|e| e.name == name);
        p.anchor = p.cursor;
        p.scroll_to_cursor = true;
    }

    // ---------------------------------------------------------------- transfers

    /// Send items from `from` to the folder shown on the other side, asking first if any
    /// names are already there.
    pub(super) fn transfer_items(&mut self, from: Side, items: Vec<Entry>) {
        let from_dir = self.pane_ref(from).path.clone();
        self.transfer_from(from, from_dir, items);
    }

    /// Files dropped on the window from elsewhere: uploaded to the server's folder, a batch for
    /// each folder they came from.
    pub(super) fn upload_dropped(&mut self, paths: Vec<std::path::PathBuf>) {
        let mut by_dir: Vec<(String, Vec<Entry>)> = Vec::new();
        for p in paths {
            let (Some(dir), Some(e)) = (p.parent(), listing::local_entry(&p)) else { continue };
            let dir = dir.to_string_lossy().into_owned();
            match by_dir.iter_mut().find(|(d, _)| *d == dir) {
                Some((_, v)) => v.push(e),
                None => by_dir.push((dir, vec![e])),
            }
        }
        for (dir, items) in by_dir {
            self.transfer_from(Side::Local, dir, items);
        }
    }

    /// Send `items` from the folder `from_dir` on side `from` to the folder shown on the other
    /// side, asking first if any names are already there.
    fn transfer_from(&mut self, from: Side, from_dir: String, items: Vec<Entry>) {
        if items.is_empty() {
            return;
        }
        if self.transfer.is_none() {
            self.say(t!("said-connect-first"), true);
            return;
        }
        let to_pane = self.pane_ref(from.other());
        let clashes: Vec<String> = items.iter().filter(|i| to_pane.entries.iter().any(|e| e.name == i.name)).map(|i| i.name.clone()).collect();
        let pending = Pending {
            dir: if from == Side::Local { Dir::Up } else { Dir::Down },
            items,
            from_dir,
            to_dir: to_pane.path.clone(),
            existing: to_pane.entries.iter().filter(|e| clashes.contains(&e.name)).cloned().collect(),
            clashes,
        };
        match (pending.clashes.is_empty(), self.s.on_exists) {
            (true, _) | (false, OnExists::Replace) => self.enqueue(pending, true),
            (false, OnExists::Skip) => {
                let n = pending.clashes.len();
                self.say(t!("said-skipped", count = n), false);
                self.enqueue(pending, false);
            }
            (false, OnExists::Ask) => self.prompt = Some(Prompt::Replace(pending)),
        }
    }

    pub(super) fn enqueue(&mut self, p: Pending, replace: bool) {
        let server = self.conn.clone();
        let Some(t) = self.transfer.as_mut() else { return };
        for e in p.items {
            if !replace && p.clashes.contains(&e.name) {
                continue;
            }
            let (req, to, local_target) = match p.dir {
                Dir::Up => {
                    let src = Path::new(&p.from_dir).join(&e.name);
                    let dst = session::join(&p.to_dir, &e.name);
                    (Request::Put(src, dst.clone(), e.is_dir, false), dst, None)
                }
                Dir::Down => {
                    let src = session::join(&p.from_dir, &e.name);
                    let dst = Path::new(&p.to_dir).join(&e.name);
                    (Request::Get(src, dst.clone(), e.is_dir, false), dst.to_string_lossy().into_owned(), (!e.is_dir).then_some(dst))
                }
            };
            let id = t.send(req);
            let from = match p.dir {
                Dir::Up => Path::new(&p.from_dir).join(&e.name).to_string_lossy().into_owned(),
                Dir::Down => session::join(&p.from_dir, &e.name),
            };
            self.queue.push(Job { id, dir: p.dir, name: e.name.clone(), to, to_dir: p.to_dir.clone(), from, is_dir: e.is_dir, size: e.size, local_target, state: JobState::Waiting, started: None, took: None, samples: Default::default(), resumable: false, there: 0, server: server.clone() });
        }
    }

    // ---------------------------------------------------------------- file actions

    pub(super) fn new_folder(&mut self, side: Side, name: &str) {
        let name = name.trim();
        if name.is_empty() || name.contains('/') {
            self.say(t!("said-bad-folder-name"), true);
            return;
        }
        match side {
            Side::Local => match std::fs::create_dir(Path::new(&self.local.path).join(name)) {
                Ok(()) => {
                    self.reload_local();
                    self.select_only(Side::Local, name);
                }
                Err(e) => self.say(t!("said-cant-make-folder", error = e.to_string()), true),
            },
            Side::Remote => {
                let p = session::join(&self.remote.path, name);
                if let Some(s) = self.browse.as_mut() {
                    let id = s.send(Request::Mkdir(p));
                    self.pending.insert(id, (t!("said-made-folder", name = name), Op::Mkdir));
                }
            }
        }
    }

    pub(super) fn rename(&mut self, side: Side, old: &str, new: &str) {
        let new = new.trim();
        if new.is_empty() || new.contains('/') || new == old {
            return;
        }
        if self.pane_ref(side).entries.iter().any(|e| e.name == new) {
            self.say(t!("said-exists", name = new), true);
            return;
        }
        match side {
            Side::Local => {
                let dir = Path::new(&self.local.path);
                match std::fs::rename(dir.join(old), dir.join(new)) {
                    Ok(()) => {
                        self.reload_local();
                        self.select_only(Side::Local, new);
                    }
                    Err(e) => self.say(t!("said-cant-rename", error = e.to_string()), true),
                }
            }
            Side::Remote => {
                let (a, b) = (session::join(&self.remote.path, old), session::join(&self.remote.path, new));
                if let Some(s) = self.browse.as_mut() {
                    let id = s.send(Request::Rename(a, b));
                    self.pending.insert(id, (t!("said-renamed", name = new), Op::Rename));
                }
            }
        }
    }

    pub(super) fn delete_remote(&mut self, items: Vec<Entry>) {
        let n = items.len();
        let dir = self.remote.path.clone();
        let Some(s) = self.browse.as_mut() else { return };
        for (i, e) in items.iter().enumerate() {
            let id = s.send(Request::Remove(session::join(&dir, &e.name), e.is_dir && !e.is_link));
            let what = match (i + 1 == n, n) {
                (true, 1) => t!("said-deleted-one", name = e.name.as_str()),
                (true, _) => t!("said-deleted-many", count = n),
                _ => t!("said-deleting", name = e.name.as_str()),
            };
            self.pending.insert(id, (what, Op::Delete(e.name.clone())));
        }
    }

    /// Returns false when none of the named files are here (so another tab can try).
    fn run_send_hook(&mut self, spec: &str) -> bool {
        let mut found = false;
        for part in spec.split(';') {
            let Some((dir, names)) = part.split_once(':') else { continue };
            let side = if dir.trim() == "up" { Side::Local } else { Side::Remote };
            let wanted: Vec<&str> = names.split(',').map(str::trim).collect();
            let items: Vec<Entry> = self.pane_ref(side).entries.iter().filter(|e| wanted.contains(&e.name.as_str())).cloned().collect();
            found |= !items.is_empty();
            self.transfer_items(side, items);
        }
        found
    }

    /// Read the SSH keys in the background, once (until `reload_keys`).
    pub(super) fn want_keys(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.keys_rx
            && let Ok(keys) = rx.try_recv()
        {
            self.keys = keys;
            self.keys_rx = None;
        }
        if self.keys_asked {
            return;
        }
        self.keys_asked = true;
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(rivet_connections::keys::list());
            ctx.request_repaint();
        });
        self.keys_rx = Some(rx);
    }

    pub(super) fn reload_keys(&mut self, ctx: &egui::Context) {
        self.keys_asked = false;
        self.want_keys(ctx);
    }

    /// The saved connections that log in with this key.
    pub(super) fn key_users(&self, key: &rivet_connections::keys::SshKey) -> Vec<String> {
        let p = key.path.to_string_lossy();
        self.store.items.iter().filter(|c| c.key.as_deref().is_some_and(|k| expand(k).to_string_lossy() == p)).map(|c| c.name.clone()).collect()
    }

    /// Send a failed transfer again.
    /// Screenshots of the transfer list: one of each kind, with ids no reply will match.
    pub(super) fn sample_queue(&mut self) {
        let remote = self.remote.path.clone();
        let local = self.local.path.clone();
        let server = self.conn.clone();
        let mut id = u64::MAX;
        let mut add = |dir: Dir, name: &str, is_dir: bool, size: u64, state: JobState, took: Option<f64>| {
            id -= 1;
            let (from_dir, to_dir) = if dir == Dir::Up { (&local, &remote) } else { (&remote, &local) };
            let job = Job {
                id,
                dir,
                name: name.into(),
                to: format!("{to_dir}/{name}"),
                to_dir: to_dir.clone(),
                from: format!("{from_dir}/{name}"),
                is_dir,
                size,
                local_target: None,
                state,
                started: Some(std::time::Instant::now() - std::time::Duration::from_secs(4)),
                took: took.map(std::time::Duration::from_secs_f64),
                samples: Default::default(),
                resumable: false,
                there: 0,
                server: server.clone(),
            };
            self.queue.push(job);
        };
        add(Dir::Up, "contact.html", false, 56, JobState::Done, Some(0.1));
        add(Dir::Down, "backup-2026-11.tar.gz", false, 84_000_000, JobState::Done, Some(12.4));
        add(Dir::Up, "cgi-bin", true, 0, JobState::Failed("Permission denied: /var/www/example.com/cgi-bin".into()), None);
        add(Dir::Down, "hero.jpg", false, 48_000, JobState::Waiting, None);
        add(Dir::Up, "style.css", false, 1_200, JobState::Waiting, None);
        add(Dir::Up, "blog", true, 0, JobState::Waiting, None);
    }

    /// Can a failed transfer be sent again now: None when not connected, false when connected
    /// to another server than the one it was for.
    pub(super) fn retry_here(&self, j: &Job) -> Option<bool> {
        let now = self.conn.as_ref().filter(|_| self.transfer.is_some())?;
        Some(j.server.as_ref().is_some_and(|s| same_server(s, now)))
    }

    pub(super) fn retry_job(&mut self, i: usize) {
        if self.retry_here(&self.queue[i]) != Some(true) {
            return;
        }
        let Some(t) = self.transfer.as_mut() else { return };
        let j = &mut self.queue[i];
        let req = match j.dir {
            Dir::Up => Request::Put(std::path::PathBuf::from(&j.from), j.to.clone(), j.is_dir, j.resumable),
            Dir::Down => Request::Get(j.from.clone(), std::path::PathBuf::from(&j.to), j.is_dir, j.resumable),
        };
        j.id = t.send(req);
        j.state = JobState::Waiting;
        (j.started, j.took) = (None, None);
        j.there = 0;
        j.samples.clear();
    }

    /// Open the Properties window for the selection's first item.
    pub(super) fn show_info(&mut self, side: Side) {
        let Some(e) = self.pane_ref(side).selected_entries().into_iter().next() else { return };
        let location = match side {
            Side::Local => Path::new(&self.local.path).join(&e.name).display().to_string(),
            Side::Remote => match &self.conn {
                Some(c) => {
                    let mut c = c.clone();
                    c.remote = Some(session::join(&self.remote.path, &e.name));
                    c.url()
                }
                None => return,
            },
        };
        self.prompt = Some(Prompt::Info(InfoState { side, mode: e.mode & 0o777, entry: e, location, recursive: false }));
    }

    /// Apply new permissions from the Properties window.
    pub(super) fn apply_mode(&mut self, side: Side, e: &Entry, mode: u32, recursive: bool) {
        match side {
            Side::Local => {
                use std::os::unix::fs::PermissionsExt;
                let p = Path::new(&self.local.path).join(&e.name);
                let r = if recursive && e.is_dir { set_mode_tree(&p, mode) } else { std::fs::set_permissions(&p, std::fs::Permissions::from_mode(mode)).map_err(|x| x.to_string()) };
                match r {
                    Ok(()) => self.say(t!("said-permissions", name = e.name.as_str()), false),
                    Err(err) => self.say(t!("said-cant-permissions", error = err.to_string()), true),
                }
                self.reload_local();
            }
            Side::Remote => {
                let path = session::join(&self.remote.path, &e.name);
                if let Some(s) = self.browse.as_mut() {
                    let id = s.send(Request::Chmod(path, mode, recursive && e.is_dir));
                    self.pending.insert(id, (t!("said-permissions", name = e.name.as_str()), Op::Chmod));
                }
            }
        }
    }

    /// Trust a server's certificate from now on, and log in again.
    pub(super) fn trust_certificate(&mut self, ask: CertAsk) {
        if !crate::settings::held() {
            let mut known = rivet_connections::certs::KnownCerts::load();
            known.set(&ask.conn.host, ask.conn.port(), &ask.fingerprint);
            if let Err(e) = known.save() {
                self.say(t!("said-cant-save", error = e.to_string()), true);
                return;
            }
        }
        let ctx = self.ctx.clone();
        self.open_session(ask.conn, ask.secret, &ctx);
    }

    /// Put a saved connection in a category (None: in none).
    pub(super) fn set_category(&mut self, conn: &str, cat: Option<String>) {
        let Some(c) = self.store.items.iter_mut().find(|c| c.name == conn) else { return };
        c.category = cat.clone();
        if let Some(k) = &cat {
            // Show where it went.
            self.s.collapsed.retain(|x| !x.eq_ignore_ascii_case(k));
        }
        self.save_store();
    }

    pub(super) fn rename_category(&mut self, old: &str, new: &str) {
        self.store.rename_category(old, new);
        let new = new.trim();
        for x in &mut self.s.collapsed {
            if x.eq_ignore_ascii_case(old) {
                *x = new.to_string();
            }
        }
        self.s.collapsed.retain(|x| !x.is_empty());
        self.s.save();
        self.save_store();
    }

    pub(super) fn save_store(&mut self) {
        if let Err(e) = self.store.save() {
            self.say(t!("said-cant-save", error = e.to_string()), true);
        }
    }

    pub(super) fn toggle_hidden(&mut self) {
        self.s.show_hidden = !self.s.show_hidden;
        self.s.save();
        self.reload_local();
        self.reload_remote();
    }

    // ---------------------------------------------------------------- keys

    pub(super) fn keys(&mut self, ctx: &egui::Context) {
        if self.preview.is_some() || self.form.is_some() || self.prompt.is_some() || self.new_key.is_some() || ctx.memory(|m| m.focused().is_some_and(|f| f != egui::Id::unique(("pane-bg", 0u8)) && f != egui::Id::unique(("pane-bg", 1u8)))) {
            return;
        }
        let side = self.focus;
        let (pressed, mods) = ctx.input(|i| {
            let keys: Vec<Key> = [Key::ArrowUp, Key::ArrowDown, Key::Enter, Key::Home, Key::End]
                .into_iter()
                .filter(|k| i.key_pressed(*k))
                .collect();
            (keys, i.modifiers)
        });
        for k in pressed {
            let n = self.pane_ref(side).entries.len();
            match k {
                Key::ArrowDown | Key::ArrowUp | Key::Home | Key::End if n > 0 && !mods.alt => {
                    let p = self.pane(side);
                    let cur = p.cursor.unwrap_or(0);
                    let next = match k {
                        Key::ArrowDown if p.cursor.is_some() => (cur + 1).min(n - 1),
                        Key::ArrowUp => cur.saturating_sub(1),
                        Key::End => n - 1,
                        _ => 0,
                    };
                    if mods.shift {
                        let a = p.anchor.unwrap_or(cur);
                        p.selected = (a.min(next)..=a.max(next)).map(|i| p.entries[i].name.clone()).collect();
                    } else {
                        p.selected = [p.entries[next].name.clone()].into();
                        p.anchor = Some(next);
                    }
                    p.cursor = Some(next);
                    p.scroll_to_cursor = true;
                }
                Key::Enter => {
                    let sel = self.pane_ref(side).selected_entries();
                    if sel.len() == 1 {
                        self.activate(side, &sel[0]);
                    } else if !sel.is_empty() {
                        self.transfer_items(side, sel);
                    }
                }
                _ => {}
            }
        }
    }
}

pub(super) fn first_line(s: &str) -> &str {
    s.lines().find(|l| !l.trim().is_empty()).unwrap_or(s)
}

pub(super) fn expand(p: &str) -> std::path::PathBuf {
    rivet_xdg::text::expand_home(p)
}


/// The same server, logged into as the same person, whatever the connection is called.
fn same_server(a: &Connection, b: &Connection) -> bool {
    (a.protocol, a.host.as_str(), a.port(), &a.user) == (b.protocol, b.host.as_str(), b.port(), &b.user)
}

fn screenshot_mode(app: &FtpApp) -> bool {
    app.shot.is_some()
}

/// Permissions for a local folder and everything in it (folders also get x where readable).
fn set_mode_tree(p: &Path, mode: u32) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let dir_mode = mode | ((mode & 0o444) >> 2);
    std::fs::set_permissions(p, std::fs::Permissions::from_mode(dir_mode)).map_err(|e| e.to_string())?;
    for d in std::fs::read_dir(p).map_err(|e| e.to_string())?.flatten() {
        let t = d.file_type().map_err(|e| e.to_string())?;
        if t.is_symlink() {
            continue;
        }
        if t.is_dir() {
            set_mode_tree(&d.path(), mode)?;
        } else {
            std::fs::set_permissions(d.path(), std::fs::Permissions::from_mode(mode)).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}
