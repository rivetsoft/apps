//! Rivet Bookmarks' window: the groups down the page, each a heading and its links as cards.
//! Click a card to choose it, double-click it (or Enter) to open it in the default browser, and
//! drag cards and headings to put them in order or move a link to another group. Typing in the
//! search field narrows the page to the links that match; Ctrl+P is the quick panel over every
//! link. Changes are saved as they're made, and a change to the file from elsewhere (the start
//! page's server, an edit by hand) shows within two seconds.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::time::SystemTime;

use eframe::egui::{self, Align2, Color32, Key, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::fonts::ui_font;
use rivet_look::icons::IconTheme;
use rivet_look::keys::Scope;
use rivet_look::live::LiveLook;
use rivet_look::palette::mix;
use rivet_look::quick::{QuickEvent, QuickPanel, QuickRow, QuickText, fuzzy_score};
use rivet_look::theme::{Mode, r_button, r_md, r_sm, retro_ink, retro_line};
use rivet_look::toolbar;
use rivet_look::windows::{self, WinState};
use rivet_xdg::portal::{Ask, Filter};

use crate::group_icons;
use crate::icons::{self, Fetcher};
use crate::import;
use crate::keys;
use crate::store::{self, Book, Group, Link, Settings};

pub const ICON: rivet_look::app_icon::AppIcon = rivet_look::app_icon::AppIcon { program: "rivet-bookmarks", retro: include_str!("../data/rivet-bookmarks.svg"), modern: include_str!("../data/rivet-bookmarks-modern.svg") };

const CARD_W: f32 = 232.0;
const CARD_H: f32 = 58.0;
const GAP: f32 = 10.0;

/// What a file picker was opened for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pick {
    Import,
    Icon,
    ExportHtml,
    Wallpaper,
}

/// A link being written: a new one (`at` None) or one already kept.
struct Editor {
    at: Option<(usize, usize)>,
    group: usize,
    /// A group shared with this person, by its place in `shared`: `at` and `group` are then in it.
    share: Option<usize>,
    link: Link,
    tags: String,
    focus: bool,
    problem: String,
}

/// A group being named: a new one (`at` None) or one already kept.
struct GroupEditor {
    at: Option<usize>,
    name: String,
    icon: String,
    focus: bool,
    /// The icon set is open under the name, with what's typed in its search field.
    picking: bool,
    query: String,
    /// Put the keyboard in the icons' search field (the frame they open).
    find: bool,
}

impl GroupEditor {
    fn new(at: Option<usize>, name: &str, icon: &str) -> GroupEditor {
        GroupEditor { at, name: name.into(), icon: icon.into(), focus: true, picking: false, query: String::new(), find: false }
    }
}

/// What's being dragged.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Drag {
    Link(usize, usize),
    Group(usize),
}

/// A link or group chosen for removal in a menu on the page. It's removed once the page is
/// drawn: the page goes through the groups and links by place, and taking one out partway would
/// leave the rest of it pointing past the end.
#[derive(Clone, Copy)]
enum Removal {
    Link(usize, usize),
    Group(usize),
}

/// What a key, a menu row or Quick Actions can ask for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cmd {
    AddLink,
    AddGroup,
    EditLink,
    RemoveLink,
    Import,
    Export,
    OpenStartPage,
    Preferences,
    CloseWindow,
    Quit,
    QuickOpen,
    Find,
    MenuBar,
    QuickActions,
    KeyboardShortcuts,
    About,
}

/// Each action and the command it runs.
const BINDINGS: &[(rivet_look::keys::Action, Cmd)] = &[
    (keys::ADD_LINK, Cmd::AddLink),
    (keys::ADD_GROUP, Cmd::AddGroup),
    (keys::EDIT_LINK, Cmd::EditLink),
    (keys::REMOVE_LINK, Cmd::RemoveLink),
    (keys::IMPORT, Cmd::Import),
    (keys::EXPORT, Cmd::Export),
    (keys::OPEN_START_PAGE, Cmd::OpenStartPage),
    (keys::PREFERENCES, Cmd::Preferences),
    (keys::CLOSE_WINDOW, Cmd::CloseWindow),
    (keys::QUIT, Cmd::Quit),
    (keys::QUICK_OPEN, Cmd::QuickOpen),
    (keys::FIND, Cmd::Find),
    (keys::MENU_BAR, Cmd::MenuBar),
    (keys::QUICK_ACTIONS, Cmd::QuickActions),
    (keys::KEYBOARD_SHORTCUTS, Cmd::KeyboardShortcuts),
    (keys::ABOUT, Cmd::About),
];

fn cmd_of(id: &str) -> Option<Cmd> {
    BINDINGS.iter().find(|(a, _)| a.id == id).map(|(_, c)| *c)
}

pub struct BookmarksApp {
    pub(crate) look: LiveLook,
    shot: Option<rivet_kit::Shot>,
    /// The Wayland drop worker is started (it needs the window, so the first frame starts it).
    drops: bool,
    pub(crate) book: Book,
    book_seen: Option<SystemTime>,
    pub(crate) s: Settings,
    /// Each picture shown, by path, with the time of the file it was read from.
    textures: HashMap<PathBuf, (Option<SystemTime>, Option<egui::TextureHandle>)>,
    fetcher: Option<Fetcher>,
    filter: String,
    focus_filter: bool,
    sel: Option<(usize, usize)>,
    quick: Option<QuickPanel>,
    /// Quick Actions (Ctrl+Shift+P), while it's open.
    actions: Option<QuickPanel>,
    editor: Option<Editor>,
    editor_win: WinState,
    group_editor: Option<GroupEditor>,
    /// A group asked about before it's removed.
    confirm_group: Option<usize>,
    pub(crate) prefs_open: bool,
    /// The page Preferences shows.
    pub(crate) prefs_page: crate::prefs::Page,
    /// The app's icon, for Preferences' About page.
    pub(crate) app_icon: Option<egui::TextureHandle>,
    pub(crate) prefs_win: WinState,
    pub(crate) chooser: rivet_look::chooser::Chooser<Pick>,
    /// The lines along the bottom: work under way, what was done (with Undo after a removal) and problems.
    lines: rivet_look::status::Lines,
    /// The window, for the time a line is said at.
    ctx: egui::Context,
    /// The menus on the panel's App Menu.
    appmenu: rivet_menu::AppMenu,
    /// The bookmarks before the last removal, for Undo.
    undo: Option<Book>,
    drag: Option<Drag>,
    /// Where a drop would land now: a link's place (group, before link) or a group's.
    drop_at: Option<Drag>,
    removal: Option<Removal>,
    /// An import reading on its thread.
    importing: Option<Receiver<Result<Book, String>>>,
    pub(crate) ps: crate::prefs::State,
    /// Syncs with Burrow Bubble while Preferences has it on; idle otherwise.
    pub(crate) syncer: Option<crate::cloud::Syncer>,
    /// Checks: the sync status BURROW_BUBBLE_STATUS names, for the status bar's cloud icon.
    sync_sample: Option<burrow_bubble_client::status::Status>,
    /// Rivet's own toolbar icons, the same in every icon theme.
    pub(crate) icons: IconTheme,
    /// The groups other people share with this person, while sync is on and this computer is paired.
    shared: Vec<crate::cloud::Shared>,
    shared_seen: Option<SystemTime>,
    /// Which synced groups AI can read, as Burrow Bubble said.
    pub(crate) ai: burrow_bubble_client::ai::Shared,
    /// A change to a shared group on its way to the server.
    sending: Option<Receiver<Result<(), String>>>,
}

impl BookmarksApp {
    pub fn new(cc: &eframe::CreationContext, screenshot: Option<PathBuf>) -> BookmarksApp {
        let shot = screenshot.map(rivet_kit::Shot::new);
        let live = shot.is_none();
        let book_seen = store::changed(&store::book_path());
        let (book, mut s) = if live { (Book::load(), Settings::load()) } else { (store::sample(), Settings::default()) };
        // Checks pick light or dark with RIVET_BOOKMARKS_THEME.
        if !live {
            match std::env::var("RIVET_BOOKMARKS_THEME").as_deref() {
                Ok("light") => (s.theme, s.follow_desktop_colors) = (Mode::Light, false),
                Ok("dark") => (s.theme, s.follow_desktop_colors) = (Mode::Dark, false),
                _ => {}
            }
        }
        let ctx = cc.egui_ctx.clone();
        let synced = cc.egui_ctx.clone();
        let woken = cc.egui_ctx.clone();
        let ai = if live { burrow_bubble_client::ai::Shared::new(Some(std::sync::Arc::new(move || woken.request_repaint())), None) } else { burrow_bubble_client::ai::Shared::default() };
        let mut app = BookmarksApp {
            look: LiveLook::new(),
            shot,
            drops: false,
            book,
            book_seen,
            s,
            textures: HashMap::new(),
            fetcher: live.then(|| Fetcher::start(move || ctx.request_repaint())),
            filter: String::new(),
            focus_filter: false,
            sel: None,
            quick: None,
            actions: None,
            editor: None,
            editor_win: WinState::new(71, Vec2::new(460.0, 470.0)),
            group_editor: None,
            confirm_group: None,
            prefs_open: false,
            prefs_win: WinState::new(73, Vec2::new(720.0, 540.0)),
            prefs_page: Default::default(),
            app_icon: None,
            chooser: Default::default(),
            lines: rivet_look::status::Lines::new(),
            ctx: cc.egui_ctx.clone(),
            appmenu: match live {
                true => rivet_menu::AppMenu::start(),
                false if std::env::var("RIVET_APPMENU").as_deref() == Ok("1") => rivet_menu::AppMenu::shown_for_check(),
                false => rivet_menu::AppMenu::inert(),
            },
            undo: None,
            drag: None,
            drop_at: None,
            removal: None,
            importing: None,
            ps: if live { Default::default() } else { crate::prefs::State::sample() },
            icons: IconTheme::new("hicolor"),
            syncer: live.then(|| crate::cloud::Syncer::start(move || synced.request_repaint(), Some(ai.clone()))),
            ai,
            sync_sample: if live { None } else { burrow_bubble_client::status::Status::sample("your bookmarks") },
            shared: Vec::new(),
            shared_seen: None,
            sending: None,
        };
        if !live {
            app.scene();
        } else {
            // A start page turned on from a build that's gone, or another copy, runs this
            // computer's installed program again.
            std::thread::spawn(|| crate::service::repair(false));
        }
        app
    }

    /// Whether a synced group is hidden from AI on Burrow Bubble. Before the server's answer is in,
    /// the group's own switch says.
    fn hidden_from_ai(&self, g: &Group) -> bool {
        if !self.s.sync || g.id.is_empty() {
            return false;
        }
        self.ai.access().and_then(|a| a.hidden("bookmarks", &g.id)).unwrap_or(g.ai == "no")
    }

    /// Checks show made-up bookmarks. RIVET_BOOKMARKS_SCENE picks a state: `empty`, `edit` (a
    /// link's editor), `quick` (the quick panel), `search` (the page narrowed), `prefs`
    /// (Preferences), `sync` (Preferences' Burrow Bubble page with sync on), `drag` (a card on its way to another place)
    /// or `shared` (groups other people share, one to read and one to edit), or `ai` (groups synced,
    /// some hidden from AI), or `group` (Work's Edit Group with its icons open).
    fn scene(&mut self) {
        let one = Link { icon: String::new(), ..self.book.groups[1].links[0].clone() };
        match std::env::var("RIVET_BOOKMARKS_SCENE").unwrap_or_default().as_str() {
            "empty" => self.book = Book::default(),
            "edit" => self.editor = Some(Editor { at: Some((1, 0)), group: 1, share: None, tags: one.tags.join(", "), link: one, focus: false, problem: String::new() }),
            "group" => {
                let mut ge = GroupEditor::new(Some(1), &self.book.groups[1].name, &self.book.groups[1].icon);
                (ge.picking, ge.focus) = (true, false);
                self.group_editor = Some(ge);
            }
            "quick" => self.quick = Some(QuickPanel { query: "do".into(), sel: 0, focus: false }),
            "search" => self.filter = "staging".into(),
            "prefs" => self.prefs_open = true,
            "sync" => {
                self.prefs_open = true;
                self.prefs_page = crate::prefs::Page::Cloud;
                self.s.sync = true;
            }
            // `ai`: the groups synced, AI on for Daily and Work and off for the rest.
            "ai" => {
                self.s.sync = true;
                for (i, g) in self.book.groups.iter_mut().enumerate() {
                    g.id = format!("g{}", i + 1);
                }
                let items: Vec<(String, bool)> = self.book.groups.iter().map(|g| (g.id.clone(), g.name == "Daily" || g.name == "Work")).collect();
                let items: Vec<(&str, bool, bool)> = items.iter().map(|(id, on)| (id.as_str(), *on, false)).collect();
                self.ai = burrow_bubble_client::ai::Shared::sample(burrow_bubble_client::ai::Access::sample("bookmarks", false, &items));
            }
            "drag" => {
                self.drag = Some(Drag::Link(1, 0));
                self.drop_at = Some(Drag::Link(2, 1));
            }
            "shared" => {
                self.book.groups.truncate(2);
                let l = |name: &str, url: &str, note: &str| Link { name: name.into(), url: url.into(), note: note.into(), ..Default::default() };
                let design = Group { name: "Design".into(), icon: "🎨".into(), links: vec![l("Style guide", "https://design.example.com/guide", "Colors and type"), l("Icons", "https://icons.example.com", ""), l("Mockups", "https://mockups.example.com", "")], ..Default::default() };
                let trip = Group { name: "Team trip".into(), icon: "🧳".into(), links: vec![l("Flights", "https://flights.example.net", ""), l("Hotel", "https://hotel.example.net", "Near the station"), l("Packing list", "https://notes.example.net/packing", "")], ..Default::default() };
                self.shared = vec![crate::cloud::Shared::sample("Sam", false, design), crate::cloud::Shared::sample("Alex", true, trip)];
            }
            _ => self.sel = Some((1, 1)),
        }
        // RIVET_BOOKMARKS_PREFS opens Preferences on a page: appearance, start, browsers, cloud,
        // keyboard or about.
        if let Ok(page) = std::env::var("RIVET_BOOKMARKS_PREFS") {
            self.prefs_open = true;
            self.prefs_page = crate::prefs::Page::from_name(&page);
        }
    }

    pub(crate) fn live(&self) -> bool {
        self.shot.is_none()
    }

    pub(crate) fn say(&mut self, text: impl Into<String>, trouble: bool) {
        let line = if trouble { rivet_look::status::Line::problem(text, "", "") } else { rivet_look::status::Line::done(text) };
        self.lines.say(&self.ctx, line);
    }

    fn working(&mut self, text: &str) {
        self.lines.say(&self.ctx, rivet_look::status::Line::working(text));
    }

    /// Keep the bookmarks, and note the file's time so it isn't read back as a change.
    pub(crate) fn save(&mut self) {
        if !self.live() {
            return;
        }
        match self.book.save() {
            Ok(()) => {
                self.book_seen = store::changed(&store::book_path());
                if self.s.sync
                    && let Some(s) = &self.syncer
                {
                    s.kick();
                }
            }
            Err(e) => self.say(format!("Couldn't save the bookmarks: {e}"), true),
        }
    }

    pub(crate) fn save_settings(&mut self) {
        if self.live() {
            self.s.save();
        }
    }

    fn open(&mut self, url: &str) {
        if let Err(e) = crate::open_link(url) {
            self.say(e, true);
        }
    }

    /// The links shown: all of them, or those matching the search.
    fn shown(&self, l: &Link, g: &Group) -> bool {
        let q = self.filter.trim().to_lowercase();
        if q.is_empty() {
            return true;
        }
        q.split_whitespace().all(|w| l.name.to_lowercase().contains(w) || l.url.to_lowercase().contains(w) || l.note.to_lowercase().contains(w) || g.name.to_lowercase().contains(w) || l.tags.iter().any(|t| t.to_lowercase().contains(w)))
    }

    fn texture(&mut self, ctx: &egui::Context, p: &Path) -> Option<egui::TextureHandle> {
        let t = store::changed(p);
        if let Some((seen, tex)) = self.textures.get(p)
            && *seen == t
        {
            return tex.clone();
        }
        let tex = rivet_look::icons::load_image_file(p, icons::PX).map(|img| ctx.load_texture(format!("bm:{}", p.display()), img, egui::TextureOptions::LINEAR));
        self.textures.insert(p.to_path_buf(), (t, tex.clone()));
        tex
    }

    fn icon_for(&mut self, ctx: &egui::Context, link: &Link) -> Option<egui::TextureHandle> {
        match icons::ready(link) {
            Some(p) => self.texture(ctx, &p),
            None => {
                if let Some(f) = self.fetcher.as_mut()
                    && icons::wanted(link)
                {
                    f.want(link, false);
                }
                None
            }
        }
    }

    fn remove_link(&mut self, at: (usize, usize)) {
        let Some(name) = self.book.groups.get(at.0).and_then(|g| g.links.get(at.1)).map(Link::title) else { return };
        self.undo = Some(self.book.clone());
        self.book.groups[at.0].links.remove(at.1);
        self.sel = None;
        self.save();
        self.lines.say(&self.ctx, rivet_look::status::Line::undo(format!("Removed “{name}”")));
    }

    fn remove_group(&mut self, gi: usize) {
        let Some(name) = self.book.groups.get(gi).map(|g| g.name.clone()) else { return };
        self.undo = Some(self.book.clone());
        self.book.groups.remove(gi);
        self.sel = None;
        self.save();
        self.lines.say(&self.ctx, rivet_look::status::Line::undo(format!("Removed the group “{name}”")));
    }

    fn new_link(&mut self, group: usize) {
        if self.book.groups.is_empty() {
            self.book.groups.push(Group { name: "Bookmarks".into(), ..Default::default() });
        }
        let group = group.min(self.book.groups.len() - 1);
        self.editor = Some(Editor { at: None, group, share: None, link: Link::default(), tags: String::new(), focus: true, problem: String::new() });
    }

    /// A link dragged in from a browser: the new bookmark's editor, with its address filled in.
    fn dropped_link(&mut self, url: String) {
        self.new_link(self.sel.map(|s| s.0).unwrap_or(0));
        if let Some(e) = self.editor.as_mut() {
            e.link.url = url;
        }
    }

    fn edit_link(&mut self, at: (usize, usize)) {
        let Some(l) = self.book.groups.get(at.0).and_then(|g| g.links.get(at.1)).cloned() else { return };
        self.editor = Some(Editor { at: Some(at), group: at.0, share: None, tags: l.tags.join(", "), link: l, focus: true, problem: String::new() });
    }

    /// The groups shared with this person read again, when sync is on and this computer is paired.
    fn reload_shared(&mut self) {
        let path = crate::cloud::shared_path();
        let now = store::changed(&path);
        if now == self.shared_seen && !self.shared.is_empty() == self.shows_shared() {
            return;
        }
        self.shared_seen = now;
        self.shared = if self.shows_shared() { crate::cloud::shared() } else { Vec::new() };
    }

    fn shows_shared(&self) -> bool {
        self.s.sync && burrow_bubble_client::status::Status::paired().is_some()
    }

    /// Saves a shared group's links as `group` has them, on a thread: the server takes the change
    /// through the share, and the group is read again once it has.
    fn send_shared(&mut self, si: usize, group: Group, ctx: &egui::Context) {
        let Some(share) = self.shared.get(si).map(|s| s.share.clone()) else { return };
        let (tx, rx) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(crate::cloud::change_shared(&share, &group));
            ctx.request_repaint();
        });
        self.sending = Some(rx);
        self.working("Saving…");
    }

    fn take_sent(&mut self) {
        let Some(rx) = &self.sending else { return };
        let Ok(r) = rx.try_recv() else { return };
        self.sending = None;
        match r {
            Ok(()) => self.lines.done_working(""),
            Err(e) => self.say(e, true),
        }
        self.shared_seen = None;
        self.reload_shared();
    }

    /// Read an import on a thread; it's taken in once it's read.
    pub(crate) fn start_import(&mut self, path: PathBuf, ctx: &egui::Context) {
        let (tx, rx) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(import::read(&path));
            ctx.request_repaint();
        });
        self.importing = Some(rx);
        self.working("Importing…");
    }

    fn take_import(&mut self) {
        let Some(rx) = &self.importing else { return };
        let Ok(r) = rx.try_recv() else { return };
        self.importing = None;
        match r {
            Ok(imported) => {
                let groups = imported.groups.len();
                let added = self.book.merge(imported);
                self.save();
                let what = if added == 1 { "1 link".to_string() } else { format!("{added} links") };
                self.say(if added == 0 { "Nothing new to add: every link is here already.".to_string() } else { format!("Added {what} in {groups} groups.") }, false);
            }
            Err(e) => self.say(e, true),
        }
    }

    fn export(&mut self, path: &Path) {
        match std::fs::write(path, import::to_browser_html(&self.book)) {
            Ok(()) => self.say(format!("Exported {} links to {}", self.book.link_count(), path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()), false),
            Err(e) => self.say(format!("Couldn't export: {e}"), true),
        }
    }

    /// The file changed elsewhere: read it again.
    fn reload_if_changed(&mut self) {
        if !self.live() {
            return;
        }
        // The sync switch is Burrow Bubble's, so Rivet Manager can turn it too.
        if let Some(on) = burrow_bubble_client::apps::switch(burrow_bubble_client::apps::BOOKMARKS.id) {
            self.s.sync = on;
        }
        let now = store::changed(&store::book_path());
        if now != self.book_seen {
            self.book_seen = now;
            self.book = Book::load();
            self.sel = self.sel.filter(|(g, l)| self.book.groups.get(*g).is_some_and(|gr| *l < gr.links.len()));
        }
    }

    /// The keys, while no editor, question or quick panel is up; Edit Link, Remove Link and the
    /// arrows only while no text field has the keyboard.
    fn keys(&mut self, ctx: &egui::Context) {
        if self.editor.is_some() || self.group_editor.is_some() || self.quick.is_some() || self.actions.is_some() || self.confirm_group.is_some() {
            return;
        }
        let typing = ctx.memory(|m| m.focused().is_some());
        let hits = self.s.keys.take(ctx, |s| match s {
            Scope::Window => true,
            Scope::Browse => !typing,
            Scope::Text => false,
        });
        for cmd in hits.into_iter().filter_map(cmd_of) {
            self.run(cmd);
        }
        let (enter, esc) = ctx.input(|i| (i.key_pressed(Key::Enter), i.key_pressed(Key::Escape)));
        if esc && !self.filter.is_empty() {
            self.filter.clear();
        }
        let shown: Vec<(usize, usize)> = self.book.links().filter(|(g, _, l)| self.shown(l, &self.book.groups[*g])).map(|(g, l, _)| (g, l)).collect();
        if enter && (!typing || !self.filter.is_empty()) {
            let at = self.sel.filter(|s| shown.contains(s)).or_else(|| (!self.filter.is_empty()).then(|| shown.first().copied()).flatten());
            if let Some((g, l)) = at {
                let url = self.book.groups[g].links[l].url.clone();
                self.open(&url);
            }
        }
        if typing {
            return;
        }
        let (left, right, up, down) = ctx.input(|i| (i.key_pressed(Key::ArrowLeft), i.key_pressed(Key::ArrowRight), i.key_pressed(Key::ArrowUp), i.key_pressed(Key::ArrowDown)));
        if shown.is_empty() || !(left || right || up || down) {
            return;
        }
        let cols = ((ctx.content_rect().width() - 40.0 + GAP) / (CARD_W + GAP)).floor().max(1.0) as usize;
        let Some(i) = self.sel.and_then(|s| shown.iter().position(|x| *x == s)) else {
            self.sel = Some(shown[0]);
            return;
        };
        let (g, l) = shown[i];
        let j = if left {
            i.saturating_sub(1)
        } else if right {
            (i + 1).min(shown.len() - 1)
        } else {
            // Up and down: the same column in the row above or below, in this group or the next.
            let in_group: Vec<usize> = shown.iter().filter(|x| x.0 == g).map(|x| x.1).collect();
            let pos = in_group.iter().position(|x| *x == l).unwrap_or(0);
            let col = pos % cols;
            let target = if down { pos + cols } else { pos.wrapping_sub(cols) };
            if target < in_group.len() {
                shown.iter().position(|x| *x == (g, in_group[target])).unwrap_or(i)
            } else if down {
                let next = shown.iter().position(|x| x.0 > g);
                next.map(|n| {
                    let ng = shown[n].0;
                    let count = shown.iter().filter(|x| x.0 == ng).count();
                    n + col.min(count - 1)
                })
                .unwrap_or(i)
            } else {
                let prev_g = shown[..i].iter().rev().find(|x| x.0 < g).map(|x| x.0);
                prev_g
                    .map(|pg| {
                        let first = shown.iter().position(|x| x.0 == pg).unwrap_or(0);
                        let count = shown.iter().filter(|x| x.0 == pg).count();
                        let last_row = (count - 1) / cols * cols;
                        first + (last_row + col).min(count - 1)
                    })
                    .unwrap_or(i)
            }
        };
        self.sel = Some(shown[j]);
    }

    /// The toolbar: the search box the apps share, Add Link and Add Group as icon buttons, and
    /// the menu at the right.
    fn toolbar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let px = (32.0 * ctx.pixels_per_point()).round() as u32;
        let (find, add_link, add_group) = (self.icons.symbolic(&ctx, "edit-find-symbolic", px), self.icons.symbolic(&ctx, "rivet-link-add-symbolic", px), self.icons.symbolic(&ctx, "folder-new-symbolic", px));
        ui.scope_builder(rivet_look::a11y::area(Role::Toolbar, "Toolbar"), |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = toolbar::SPACING;
                // Room for the two buttons, the gap before them and the menu, so the search box
                // gives way on a narrow window.
                let others = 3.0 * (toolbar::BUTTON.x + toolbar::SPACING) + toolbar::GROUP_GAP + 16.0;
                let width = (ui.available_width() - others).clamp(120.0, 420.0);
                rivet_look::search::SearchBox::new(&mut self.filter, "bookmarks-search", "Search bookmarks").width(width).icon(find.as_ref()).focus(std::mem::take(&mut self.focus_filter)).show(ui);
                ui.add_space(toolbar::GROUP_GAP);
                if toolbar::icon_button(ui, add_link.as_ref(), "Add Link", &self.tip("Add Link", &keys::ADD_LINK), true, false, true, toolbar::BUTTON).clicked() {
                    self.new_link(self.sel.map(|s| s.0).unwrap_or(0));
                }
                if toolbar::icon_button(ui, add_group.as_ref(), "Add Group", "Add Group", true, false, true, toolbar::BUTTON).clicked() {
                    self.group_editor = Some(GroupEditor::new(None, "", ""));
                }
                if self.placement() == rivet_menu::Placement::Hamburger {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        rivet_menu::hamburger(ui, "Menu", |m| self.menus(m));
                    });
                }
            });
        });
    }

    /// The menus, written once: the hamburger, the menu bar and the panel's App Menu draw them.
    pub(crate) fn menus(&mut self, m: &mut rivet_menu::Menus) {
        m.menu("Bookmarks", |m| {
            self.item(m, &keys::ADD_LINK, true);
            self.item(m, &keys::ADD_GROUP, true);
            m.separator();
            self.item(m, &keys::IMPORT, true);
            self.item(m, &keys::EXPORT, true);
            m.separator();
            self.item(m, &keys::OPEN_START_PAGE, true);
            m.separator();
            self.item(m, &keys::PREFERENCES, true);
            m.separator();
            self.item(m, &keys::CLOSE_WINDOW, true);
            self.item(m, &keys::QUIT, true);
        });
        m.menu("View", |m| {
            self.item(m, &keys::QUICK_OPEN, true);
            self.item(m, &keys::FIND, true);
            m.separator();
            if m.action_check(&self.s.keys, &keys::MENU_BAR, self.s.show_menubar) {
                self.toggle_menubar();
            }
        });
        m.menu("Help", |m| {
            self.item(m, &keys::QUICK_ACTIONS, true);
            self.item(m, &keys::KEYBOARD_SHORTCUTS, true);
            self.item(m, &keys::ABOUT, true);
        });
    }

    /// A menu row for an action, with the key it has now.
    fn item(&mut self, m: &mut rivet_menu::Menus, a: &rivet_look::keys::Action, enabled: bool) {
        let Some(cmd) = cmd_of(a.id) else { return };
        if m.action(&self.s.keys, a, enabled) {
            self.run(cmd);
        }
    }

    /// Does what a key, a menu row or Quick Actions asked.
    fn run(&mut self, cmd: Cmd) {
        match cmd {
            Cmd::AddLink => self.new_link(self.sel.map(|s| s.0).unwrap_or(0)),
            Cmd::AddGroup => self.group_editor = Some(GroupEditor::new(None, "", "")),
            Cmd::EditLink => {
                if let Some(at) = self.sel {
                    self.edit_link(at);
                }
            }
            Cmd::RemoveLink => {
                if let Some(at) = self.sel {
                    self.remove_link(at);
                }
            }
            Cmd::Import => self.chooser.ask(Pick::Import, Ask::open("Import Bookmarks").filter(Filter::new("Bookmarks").exts(&["html", "htm"]))),
            Cmd::Export => self.chooser.ask(Pick::ExportHtml, Ask::save("Export Bookmarks", "bookmarks.html")),
            Cmd::OpenStartPage => self.open_start_page(),
            Cmd::Preferences => self.prefs_open = true,
            Cmd::CloseWindow | Cmd::Quit => self.ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Cmd::QuickOpen => self.quick = Some(QuickPanel::new()),
            Cmd::Find => self.focus_filter = true,
            Cmd::MenuBar => self.toggle_menubar(),
            Cmd::QuickActions => self.actions = Some(QuickPanel::new()),
            Cmd::KeyboardShortcuts => {
                self.prefs_open = true;
                self.prefs_page = crate::prefs::Page::Keyboard;
            }
            Cmd::About => {
                self.prefs_open = true;
                self.prefs_page = crate::prefs::Page::About;
            }
        }
    }

    /// Quick Actions, while it's open: every action, run by its name.
    fn quick_actions(&mut self, ctx: &egui::Context) {
        let Some(mut panel) = self.actions.take() else { return };
        let bar = self.s.show_menubar;
        match rivet_look::keys::quick_actions(ctx, &mut panel, &self.s.keys, &[keys::QUICK_ACTIONS.id], |a| (a.id == keys::MENU_BAR.id).then_some(bar)) {
            Some(rivet_look::keys::Quick::Run(id)) => {
                if let Some(cmd) = cmd_of(id) {
                    self.run(cmd);
                }
            }
            Some(rivet_look::keys::Quick::Close) => {}
            None => self.actions = Some(panel),
        }
    }

    /// A tooltip's words, with the action's key after them when it has one.
    fn tip(&self, text: &str, a: &rivet_look::keys::Action) -> String {
        match self.s.keys.shown(a) {
            k if k.is_empty() => text.to_string(),
            k => format!("{text} ({k})"),
        }
    }

    fn toggle_menubar(&mut self) {
        self.s.show_menubar = !self.s.show_menubar;
        self.save_settings();
    }

    fn placement(&self) -> rivet_menu::Placement {
        self.appmenu.placement(self.s.show_menubar)
    }

    fn empty(&mut self, ui: &mut egui::Ui) {
        if rivet_look::empty::page(ui, None, "No bookmarks yet", "Add a link, or import the bookmarks a browser exports.", "Add Link") {
            self.new_link(0);
        }
    }

    /// One card: its icon, name and the line under it.
    /// `key` tells the card apart from the others; `lifted` is a card being dragged.
    #[allow(clippy::too_many_arguments)]
    fn card(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, link: &Link, key: impl std::hash::Hash + std::fmt::Debug, selected: bool, lifted: bool, r: Rect, i: usize) -> egui::Response {
        let resp = ui.interact(r, ui.scope_id().with(("card", key)), Sense::click_and_drag()).role(Role::Button, link.title().as_str());
        let v = ui.visuals().clone();
        let retro = rivet_look::style::retro(ctx);
        let accent = v.selection.bg_fill;
        let p = ui.painter();
        let base = mix(v.panel_fill, v.text_color(), if v.dark_mode { 0.06 } else { 0.035 });
        let fill = if resp.hovered() { mix(base, v.text_color(), 0.04) } else { base };
        let fill = if lifted { fill.gamma_multiply(0.4) } else { fill };
        if selected && !lifted {
            rivet_look::theme::paint_selected(p, r, if retro { r_button() } else { r_md() }, &v, base, false);
        } else if retro {
            p.rect_filled(r.translate(Vec2::splat(3.0)), r_button(), retro_ink(&v));
            p.rect(r, r_button(), fill, Stroke::new(1.5, retro_line(&v)), StrokeKind::Inside);
        } else {
            p.rect(r, r_md(), fill, Stroke::new(1.0, if resp.hovered() { mix(base, accent, 0.6) } else { mix(base, v.text_color(), 0.06) }), StrokeKind::Inside);
        }
        let ir = Rect::from_center_size(Pos2::new(r.left() + 28.0, r.center().y), Vec2::splat(28.0));
        match self.icon_for(ctx, link) {
            Some(t) => {
                let p = ui.painter();
                p.image(t.id(), ir, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
            }
            None => {
                let c = if retro { rivet_look::style::drawn(ctx).bold(i) } else { accent };
                let p = ui.painter();
                p.rect_filled(ir, r_sm(), c);
                let letter: String = link.title().chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default();
                p.text(ir.center(), Align2::CENTER_CENTER, letter, ui_font(15.0), rivet_look::theme::on(c));
            }
        }
        let p = ui.painter();
        let x = ir.right() + 12.0;
        let room = r.right() - 10.0 - x;
        let title = link.title();
        let under = if link.note.is_empty() { link.host() } else { link.note.clone() };
        let on_tile = selected && !lifted;
        let g1 = p.layout(title, ui_font(14.0), if on_tile { rivet_look::theme::selected_text(&v, v.strong_text_color()) } else { v.strong_text_color() }, f32::INFINITY);
        let g2 = p.layout(under, ui_font(12.0), if on_tile { rivet_look::theme::selected_weak(&v, v.weak_text_color()) } else { v.weak_text_color() }, f32::INFINITY);
        let clip = p.with_clip_rect(Rect::from_min_max(Pos2::new(x, r.top()), Pos2::new(x + room, r.bottom())));
        clip.galley(Pos2::new(x, r.center().y - g1.size().y + 1.0), g1, v.strong_text_color());
        clip.galley(Pos2::new(x, r.center().y + 2.0), g2, v.weak_text_color());
        resp
    }

    fn group_heading(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, gi: usize) -> egui::Response {
        let g = &self.book.groups[gi];
        let label = if g.icon.is_empty() { g.name.clone() } else { format!("{}  {}", g.icon, g.name) };
        let count = g.links.len();
        let hidden = self.hidden_from_ai(g);
        let synced = self.s.sync && !g.id.is_empty();
        let v = ui.visuals().clone();
        let retro = rivet_look::style::retro(ctx);
        let mut mark = None;
        let mut plus = None;
        let resp = ui
            .horizontal(|ui| {
                if retro {
                    let fill = rivet_look::style::drawn(ctx).bold(gi);
                    rivet_look::ink::tag_heading(ui, &label, 13.0, fill, gi);
                } else {
                    ui.label(egui::RichText::new(label.to_uppercase()).font(ui_font(12.5)).color(v.weak_text_color()).strong());
                }
                ui.label(egui::RichText::new(count.to_string()).font(ui_font(12.0)).color(mix(v.weak_text_color(), v.panel_fill, 0.3)));
                if hidden {
                    mark = Some(ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover()).0);
                }
                plus = Some(ui.small_button("+").role(Role::Button, format!("Add a link to {}", self.book.groups[gi].name)).on_hover_text("Add a link to this group"));
            })
            .response;
        // The heading's own area (drag it, right-click it) stops short of the + button: added
        // after it, an area over the whole row would take its clicks.
        let mut head = resp.rect;
        if let Some(p) = &plus {
            head.max.x = p.rect.left() - ui.spacing().item_spacing.x / 2.0;
        }
        let resp = ui.interact(head, ui.scope_id().with(("group", gi)), Sense::click_and_drag()).role(Role::Heading, self.book.groups[gi].name.as_str());
        if plus.is_some_and(|p| p.clicked()) {
            self.new_link(gi);
        }
        if let Some(r) = mark {
            burrow_bubble_client::ui::ai::hidden_icon(ui, r, ui.scope_id().with(("ai-off", gi)));
        }
        rivet_menu::context(&resp, |m| {
            if m.item("Add Link", "", true) {
                self.new_link(gi);
            }
            if m.item("Edit Group…", "", true) {
                let g = &self.book.groups[gi];
                self.group_editor = Some(GroupEditor::new(Some(gi), &g.name, &g.icon));
            }
            if m.item("Move Up", "", gi > 0) {
                self.book.move_group(gi, gi - 1);
                self.save();
            }
            if m.item("Move Down", "", gi + 1 < self.book.groups.len()) {
                self.book.move_group(gi, gi + 2);
                self.save();
            }
            if synced && let Some(ui) = m.ui() {
                ui.separator();
                let id = self.book.groups[gi].id.clone();
                burrow_bubble_client::ui::ai::item_switch(ui, &self.ai, "bookmarks", &id);
                burrow_bubble_client::ui::ai::error(ui, &self.ai);
            }
            m.separator();
            if m.item("Remove Group…", "", true) {
                if self.book.groups[gi].links.is_empty() {
                    self.removal = Some(Removal::Group(gi));
                } else {
                    self.confirm_group = Some(gi);
                }
            }
        });
        resp
    }

    fn page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        if self.book.groups.is_empty() && self.shared.is_empty() {
            self.empty(ui);
            return;
        }
        let pointer = ctx.pointer_latest_pos();
        let released = ctx.input(|i| i.pointer.any_released());
        let mut link_slots: Vec<((usize, usize), Rect)> = Vec::new();
        let mut group_slots: Vec<(usize, Rect)> = Vec::new();
        let mut open: Option<String> = None;
        let mut any_shown = false;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let width = ui.available_width();
            let cols = ((width + GAP) / (CARD_W + GAP)).floor().max(1.0) as usize;
            let card_w = ((width - GAP * (cols as f32 - 1.0)) / cols as f32).min(CARD_W * 1.5);
            for gi in 0..self.book.groups.len() {
                let shown: Vec<usize> = (0..self.book.groups[gi].links.len()).filter(|li| self.shown(&self.book.groups[gi].links[*li], &self.book.groups[gi])).collect();
                if shown.is_empty() && !self.filter.trim().is_empty() {
                    continue;
                }
                any_shown = true;
                let top = ui.cursor().top();
                ui.add_space(6.0);
                let head = self.group_heading(ui, ctx, gi);
                if head.drag_started() {
                    self.drag = Some(Drag::Group(gi));
                }
                ui.add_space(6.0);
                let rows = shown.len().div_ceil(cols).max(1);
                let (area, _) = ui.allocate_exact_size(Vec2::new(width, rows as f32 * (CARD_H + GAP) - GAP), Sense::hover());
                if shown.is_empty() {
                    let v = ui.visuals().clone();
                    ui.painter().rect_stroke(area.shrink(1.0), r_md(), Stroke::new(1.0, mix(v.panel_fill, v.text_color(), 0.15)), StrokeKind::Inside);
                    ui.painter().text(area.center(), Align2::CENTER_CENTER, "Drag links here, or add one with +", ui_font(12.5), v.weak_text_color());
                    link_slots.push(((gi, 0), area));
                }
                for (k, li) in shown.iter().enumerate() {
                    let (row, col) = (k / cols, k % cols);
                    let r = Rect::from_min_size(Pos2::new(area.left() + col as f32 * (card_w + GAP), area.top() + row as f32 * (CARD_H + GAP)), Vec2::new(card_w, CARD_H));
                    let link = self.book.groups[gi].links[*li].clone();
                    let resp = self.card(ui, ctx, &link, (gi, *li), self.sel == Some((gi, *li)), self.drag == Some(Drag::Link(gi, *li)), r, gi);
                    if resp.clicked() {
                        self.sel = Some((gi, *li));
                    }
                    if resp.double_clicked() {
                        open = Some(self.book.groups[gi].links[*li].url.clone());
                    }
                    if resp.drag_started() {
                        self.drag = Some(Drag::Link(gi, *li));
                        self.sel = Some((gi, *li));
                    }
                    let resp = resp.on_hover_text(&link.url);
                    rivet_menu::context(&resp, |m| {
                        self.sel = Some((gi, *li));
                        if m.item("Open", "", true) {
                            open = Some(link.url.clone());
                        }
                        if m.item("Edit…", "", true) {
                            self.edit_link((gi, *li));
                        }
                        if m.item("Copy Address", "", true) {
                            resp.ctx.copy_text(link.url.clone());
                        }
                        if matches!(icons::source(&link), icons::Source::Site(_) | icons::Source::Address(_)) && m.item("Fetch the Icon Again", "", true) {
                            icons::forget(&link);
                            if let Some(f) = self.fetcher.as_mut() {
                                f.want(&link, true);
                            }
                        }
                        m.separator();
                        if m.item("Remove", "", true) {
                            self.removal = Some(Removal::Link(gi, *li));
                        }
                    });
                    link_slots.push(((gi, *li), r));
                }
                ui.add_space(14.0);
                group_slots.push((gi, Rect::from_min_max(Pos2::new(area.left(), top), Pos2::new(area.right(), ui.cursor().top()))));
            }
            any_shown |= self.shared_groups(ui, ctx, cols, card_w, &mut open);
            if !any_shown {
                ui.add_space(40.0);
                ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new(format!("No links match “{}”", self.filter.trim())).color(ui.visuals().weak_text_color()));
                });
            }
            self.drop_marker(ui, pointer, &link_slots, &group_slots);
        });
        match self.removal.take() {
            Some(Removal::Link(g, l)) => self.remove_link((g, l)),
            Some(Removal::Group(g)) => self.remove_group(g),
            None => {}
        }
        if let Some(url) = open {
            self.open(&url);
        }
        if released && self.live() {
            if let (Some(d), Some(to)) = (self.drag, self.drop_at) {
                match (d, to) {
                    (Drag::Link(g, l), Drag::Link(tg, tl)) => self.book.move_link((g, l), (tg, tl)),
                    (Drag::Group(g), Drag::Group(t)) => self.book.move_group(g, t),
                    _ => {}
                }
                self.sel = None;
                self.save();
            }
            self.drag = None;
            self.drop_at = None;
        }
    }

    /// The groups other people share with this person, after this person's own: named with who
    /// shared them, and changed only on a share to edit. Says whether any link was shown.
    fn shared_groups(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, cols: usize, card_w: f32, open: &mut Option<String>) -> bool {
        let width = ui.available_width();
        let mut any = false;
        let mut edit: Option<(usize, Option<usize>)> = None;
        let mut remove: Option<(usize, usize)> = None;
        for si in 0..self.shared.len() {
            let (by, can_edit) = (self.shared[si].by.clone(), self.shared[si].edit);
            let g = self.shared[si].group();
            let shown: Vec<usize> = (0..g.links.len()).filter(|li| self.shown(&g.links[*li], &g)).collect();
            if shown.is_empty() && !self.filter.trim().is_empty() {
                continue;
            }
            any = true;
            let n = self.book.groups.len() + si;
            let label = format!("{} ({by})", if g.icon.is_empty() { g.name.clone() } else { format!("{}  {}", g.icon, g.name) });
            let v = ui.visuals().clone();
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if rivet_look::style::retro(ctx) {
                    rivet_look::ink::tag_heading(ui, &label, 13.0, rivet_look::style::drawn(ctx).bold(n), n);
                } else {
                    ui.label(egui::RichText::new(label.to_uppercase()).font(ui_font(12.5)).color(v.weak_text_color()).strong());
                }
                ui.label(egui::RichText::new(g.links.len().to_string()).font(ui_font(12.0)).color(mix(v.weak_text_color(), v.panel_fill, 0.3)));
                if can_edit {
                    if ui.small_button("+").on_hover_text("Add a link to this group").clicked() {
                        edit = Some((si, None));
                    }
                } else {
                    ui.label(egui::RichText::new("Read only").font(ui_font(12.0)).color(v.weak_text_color())).on_hover_text(format!("{by} shared this group with you to read only."));
                }
            });
            ui.add_space(6.0);
            let rows = shown.len().div_ceil(cols).max(1);
            let (area, _) = ui.allocate_exact_size(Vec2::new(width, rows as f32 * (CARD_H + GAP) - GAP), Sense::hover());
            if shown.is_empty() {
                ui.painter().text(area.center(), Align2::CENTER_CENTER, if can_edit { "No links yet: add one with +" } else { "No links yet" }, ui_font(12.5), v.weak_text_color());
            }
            for (k, li) in shown.iter().enumerate() {
                let (row, col) = (k / cols, k % cols);
                let r = Rect::from_min_size(Pos2::new(area.left() + col as f32 * (card_w + GAP), area.top() + row as f32 * (CARD_H + GAP)), Vec2::new(card_w, CARD_H));
                let link = g.links[*li].clone();
                let resp = self.card(ui, ctx, &link, ("shared", si, *li), false, false, r, n);
                if resp.double_clicked() {
                    *open = Some(link.url.clone());
                }
                let resp = resp.on_hover_text(&link.url);
                rivet_menu::context(&resp, |m| {
                    if m.item("Open", "", true) {
                        *open = Some(link.url.clone());
                    }
                    if can_edit && m.item("Edit…", "", true) {
                        edit = Some((si, Some(*li)));
                    }
                    if m.item("Copy Address", "", true) {
                        resp.ctx.copy_text(link.url.clone());
                    }
                    if can_edit {
                        m.separator();
                        if m.item("Remove", "", true) {
                            remove = Some((si, *li));
                        }
                    }
                });
            }
            ui.add_space(14.0);
        }
        if let Some((si, at)) = edit {
            let link = at.and_then(|li| self.shared[si].group().links.get(li).cloned()).unwrap_or_default();
            self.editor = Some(Editor { at: at.map(|li| (0, li)), group: 0, share: Some(si), tags: link.tags.join(", "), link, focus: true, problem: String::new() });
        }
        if let Some((si, li)) = remove {
            let mut g = self.shared[si].group();
            if li < g.links.len() {
                g.links.remove(li);
                self.send_shared(si, g, ctx);
            }
        }
        any
    }

    /// Where a drag would land, worked out from the pointer, with a line drawn there.
    fn drop_marker(&mut self, ui: &mut egui::Ui, pointer: Option<Pos2>, links: &[((usize, usize), Rect)], groups: &[(usize, Rect)]) {
        let Some(d) = self.drag else { return };
        if self.live() {
            self.drop_at = None;
        }
        let accent = ui.visuals().selection.bg_fill;
        match d {
            Drag::Link(..) => {
                if self.live()
                    && let Some(p) = pointer
                {
                    // The nearest card, before or after it by which half the pointer is over.
                    let near = links.iter().min_by(|a, b| a.1.distance_sq_to_pos(p).total_cmp(&b.1.distance_sq_to_pos(p)));
                    if let Some(((g, l), r)) = near {
                        let empty = self.book.groups[*g].links.is_empty();
                        let after = !empty && p.x > r.center().x;
                        self.drop_at = Some(Drag::Link(*g, if after { l + 1 } else { *l }));
                    }
                }
                let Some(Drag::Link(g, l)) = self.drop_at else { return };
                let before = links.iter().find(|(at, _)| *at == (g, l)).map(|(_, r)| (r.left() - GAP / 2.0, *r));
                let after = links.iter().rfind(|(at, _)| at.0 == g && at.1 + 1 == l).map(|(_, r)| (r.right() + GAP / 2.0, *r));
                if let Some((x, r)) = before.or(after) {
                    ui.painter().line_segment([Pos2::new(x, r.top()), Pos2::new(x, r.bottom())], Stroke::new(3.0, accent));
                }
                if let (Some(p), Drag::Link(fg, fl)) = (pointer, d)
                    && let Some(link) = self.book.groups.get(fg).and_then(|gr| gr.links.get(fl))
                {
                    let r = Rect::from_min_size(p + Vec2::new(8.0, 8.0), Vec2::new(180.0, 30.0));
                    let fg_layer = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::unique("bm-drag")));
                    let v = ui.visuals();
                    fg_layer.rect(r, r_sm(), v.window_fill, Stroke::new(1.0, accent), StrokeKind::Inside);
                    fg_layer.text(r.left_center() + Vec2::new(10.0, 0.0), Align2::LEFT_CENTER, link.title(), ui_font(13.0), v.strong_text_color());
                }
            }
            Drag::Group(_) => {
                if self.live()
                    && let Some(p) = pointer
                {
                    let near = groups.iter().min_by(|a, b| a.1.distance_sq_to_pos(p).total_cmp(&b.1.distance_sq_to_pos(p)));
                    if let Some((g, r)) = near {
                        self.drop_at = Some(Drag::Group(if p.y > r.center().y { g + 1 } else { *g }));
                    }
                }
                let Some(Drag::Group(t)) = self.drop_at else { return };
                let y = groups.iter().find(|(g, _)| *g == t).map(|(_, r)| r.top()).or_else(|| groups.last().map(|(_, r)| r.bottom()));
                if let (Some(y), Some((_, r))) = (y, groups.first()) {
                    ui.painter().line_segment([Pos2::new(r.left(), y), Pos2::new(r.right(), y)], Stroke::new(3.0, accent));
                }
            }
        }
    }

    fn editor_window(&mut self, ctx: &egui::Context) {
        let Some(mut ed) = self.editor.take() else { return };
        let chrome = windows::Chrome { title: if ed.at.is_some() { "Edit Link".into() } else { "Add Link".into() }, icon: None, close: None, flush: false };
        let mut act: Option<&'static str> = None;
        let mut win = std::mem::replace(&mut self.editor_win, WinState::new(71, Vec2::ZERO));
        let groups: Vec<String> = self.book.groups.iter().map(|g| g.name.clone()).collect();
        let preview = self.icon_for(ctx, &ed.link);
        let shown = windows::show(ctx, &mut win, &chrome, ctx.content_rect().shrink(16.0), Vec2::new(380.0, 420.0), |ui| {
            let v = ui.visuals().clone();
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
            let field = |ui: &mut egui::Ui, label: &str, text: &mut String, hint: &str| {
                ui.label(egui::RichText::new(label).color(v.weak_text_color()));
                ui.add(egui::TextEdit::singleline(text).hint_text(hint).desired_width(f32::INFINITY)).accessible_name(label)
            };
            let addr = field(ui, "Address", &mut ed.link.url, "example.org");
            if ed.focus {
                ed.focus = false;
                addr.request_focus();
            }
            field(ui, "Name", &mut ed.link.name, "The site's name when left empty");
            field(ui, "Note", &mut ed.link.note, "A line under the name");
            field(ui, "Tags", &mut ed.tags, "work, daily");
            // A shared group's links stay in it.
            if ed.share.is_none() {
                ui.label(egui::RichText::new("Group").color(v.weak_text_color()));
                egui::ComboBox::from_id_salt("link-group").width(ui.available_width()).selected_text(groups.get(ed.group).cloned().unwrap_or_default()).show_ui(ui, |ui| {
                    for (i, g) in groups.iter().enumerate() {
                        ui.selectable_value(&mut ed.group, i, g);
                    }
                });
            }
            ui.checkbox(&mut ed.link.favorite, "Favorite").on_hover_text("Favorites stay on the start page when it shows favorites only");
            ui.label(egui::RichText::new("Icon").color(v.weak_text_color()));
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
                match &preview {
                    Some(t) => {
                        ui.painter().image(t.id(), r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                    }
                    None => {
                        ui.painter().rect_stroke(r, r_sm(), Stroke::new(1.0, v.weak_text_color()), StrokeKind::Inside);
                    }
                }
                if ui.add_enabled(!ed.link.icon.is_empty(), egui::Button::new("Use the Site's Icon")).clicked() {
                    ed.link.icon.clear();
                }
                if ui.button("Choose a Picture…").clicked() {
                    act = Some("icon");
                }
            });
            if !ed.problem.is_empty() {
                ui.label(egui::RichText::new(&ed.problem).color(rivet_look::theme::status(ui.ctx()).danger));
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.button("Save").clicked() || ui.input(|i| i.key_pressed(Key::Enter)) {
                    act = Some("save");
                }
                if ui.button("Cancel").clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                    act = Some("cancel");
                }
                if let Some(at) = ed.at {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if rivet_look::widgets::danger_button(ui, "Remove").clicked() {
                            act = Some("remove");
                            ed.at = Some(at);
                        }
                    });
                }
            });
        });
        self.editor_win = win;
        match act {
            _ if !shown.open => {}
            Some("cancel") => {}
            Some("remove") => match (ed.share, ed.at) {
                (Some(si), Some((_, li))) => {
                    let mut g = self.shared[si].group();
                    if li < g.links.len() {
                        g.links.remove(li);
                        self.send_shared(si, g, ctx);
                    }
                }
                (None, Some(at)) => self.remove_link(at),
                _ => {}
            },
            Some("icon") => {
                self.chooser.ask(Pick::Icon, Ask::open("Choose an Icon").filter(Filter::pictures()));
                self.editor = Some(ed);
            }
            Some("save") => {
                ed.link.url = store::normalize_url(&ed.link.url);
                if ed.link.url.is_empty() {
                    ed.problem = "Type the link's address.".into();
                    self.editor = Some(ed);
                    return;
                }
                ed.link.name = ed.link.name.trim().to_string();
                ed.link.tags = ed.tags.split(',').map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect();
                if let Some(si) = ed.share {
                    let mut g = self.shared[si].group();
                    match ed.at {
                        Some((_, li)) if li < g.links.len() => g.links[li] = ed.link,
                        _ => g.links.push(ed.link),
                    }
                    self.send_shared(si, g, ctx);
                    return;
                }
                let group = ed.group.min(self.book.groups.len().saturating_sub(1));
                match ed.at {
                    Some((g, l)) if g == group => self.book.groups[g].links[l] = ed.link,
                    Some((g, l)) => {
                        self.book.groups[g].links.remove(l);
                        self.book.groups[group].links.push(ed.link);
                    }
                    None => self.book.groups[group].links.push(ed.link),
                }
                self.save();
            }
            _ => self.editor = Some(ed),
        }
    }

    fn group_window(&mut self, ctx: &egui::Context) {
        let Some(mut ge) = self.group_editor.take() else { return };
        // Esc while the icons are open closes them, not the dialog (in their search field, it
        // clears what's typed first).
        if ge.picking && !ctx.memory(|m| m.has_focus(group_icons::search_id())) && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)) {
            ge.picking = false;
            ge.focus = true;
        }
        let ready = !ge.name.trim().is_empty();
        let q = if ge.at.is_some() { rivet_look::dialog::Question::new("Edit Group", "Save") } else { rivet_look::dialog::Question::new("Add Group", "Add Group") };
        let answer = rivet_look::dialog::form(ctx, "bookmarks-group", &q, ready, |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
            let mut enter = false;
            ui.horizontal(|ui| {
                if group_icons::button(ui, &ge.icon, ge.picking).clicked() {
                    ge.picking = !ge.picking;
                    ge.query.clear();
                    (ge.focus, ge.find) = (!ge.picking, ge.picking);
                }
                let name = ui.add(egui::TextEdit::singleline(&mut ge.name).hint_text("Name").desired_width(f32::INFINITY)).accessible_name("Name");
                if ge.focus {
                    ge.focus = false;
                    name.request_focus();
                }
                enter = name.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) && ready;
            });
            if ge.picking && group_icons::grid(ui, &mut ge.query, &mut ge.icon, std::mem::take(&mut ge.find)) != group_icons::Out::Nothing {
                ge.picking = false;
                ge.focus = true;
            }
            enter
        });
        match answer {
            Some(rivet_look::dialog::Answer::Yes) if ready => {
                let (name, icon) = (ge.name.trim().to_string(), ge.icon.trim().to_string());
                match ge.at {
                    Some(i) if i < self.book.groups.len() => {
                        self.book.groups[i].name = name;
                        self.book.groups[i].icon = icon;
                    }
                    _ => self.book.groups.push(Group { name, icon, ..Default::default() }),
                }
                self.save();
            }
            Some(rivet_look::dialog::Answer::No) => {}
            _ => self.group_editor = Some(ge),
        }
    }

    fn confirm_window(&mut self, ctx: &egui::Context) {
        let Some(gi) = self.confirm_group else { return };
        let Some(g) = self.book.groups.get(gi) else {
            self.confirm_group = None;
            return;
        };
        let (title, line) = (format!("Remove “{}”?", g.name), if g.links.len() == 1 { "Its link goes with it. Undo brings it back.".to_string() } else { format!("Its {} links go with it. Undo brings them back.", g.links.len()) });
        match rivet_look::dialog::confirm(ctx, "bookmarks-remove-group", &rivet_look::dialog::Question::danger(&title, "Remove Group").line(&line)) {
            Some(rivet_look::dialog::Answer::Yes) => {
                self.confirm_group = None;
                self.remove_group(gi);
            }
            Some(rivet_look::dialog::Answer::No) => self.confirm_group = None,
            None => {}
        }
    }

    fn quick_panel(&mut self, ctx: &egui::Context) {
        let Some(mut q) = self.quick.take() else { return };
        let mut ranked: Vec<(i32, usize, usize)> = self
            .book
            .links()
            .filter_map(|(g, l, link)| {
                let text = format!("{} {} {}", link.title(), link.host(), self.book.groups[g].name);
                (q.query.trim().is_empty()).then_some(0).or_else(|| fuzzy_score(&text, q.query.trim())).map(|s| (s, g, l))
            })
            .collect();
        ranked.sort_by_key(|a| std::cmp::Reverse(a.0));
        ranked.truncate(60);
        let rows: Vec<QuickRow> = ranked
            .iter()
            .map(|(_, g, l)| {
                let link = self.book.groups[*g].links[*l].clone();
                QuickRow::Item { icon: self.icon_for(ctx, &link), name: link.title(), sub: format!("{} · {}", self.book.groups[*g].name, link.host()) }
            })
            .collect();
        match q.show(ctx, "bookmarks-quick", &rows, &QuickText { hint: "Open a bookmark", empty: "No bookmarks match", legend: "Enter opens it in your browser", none: "" }, None) {
            Some(QuickEvent::Pick(i)) => {
                if let Some((_, g, l)) = ranked.get(i) {
                    let url = self.book.groups[*g].links[*l].url.clone();
                    self.open(&url);
                }
            }
            Some(QuickEvent::Close) => {}
            None => self.quick = Some(q),
        }
    }

    pub(crate) fn hint(ui: &mut egui::Ui, text: &str) {
        let weak = ui.visuals().weak_text_color();
        ui.add(egui::Label::new(egui::RichText::new(text).small().color(weak)).wrap());
    }

    fn status(&mut self, ui: &mut egui::Ui) {
        if self.lines.is_empty() {
            let v = ui.ctx().global_style().visuals.clone();
            let count = format!("{} links in {} groups", self.book.link_count(), self.book.groups.len());
            let cloud = self.sync_sample.clone().or_else(|| self.syncer.as_ref().and_then(|s| s.status(self.s.sync)));
            let mut pressed = None;
            egui::Panel::bottom("bookmarks-count").show_separator_line(true).frame(egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin { left: 16, right: 12, top: 5, bottom: 6 })).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(count).font(ui_font(12.5)).color(v.weak_text_color()));
                    if let Some(s) = &cloud {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| pressed = burrow_bubble_client::ui::sync_status::show(ui, s));
                    }
                });
            });
            match pressed {
                Some(burrow_bubble_client::ui::sync_status::Pressed::SyncNow) => {
                    if let Some(s) = &self.syncer {
                        s.kick();
                    }
                }
                Some(burrow_bubble_client::ui::sync_status::Pressed::Preferences) => {
                    self.prefs_open = true;
                    self.prefs_page = crate::prefs::Page::Cloud;
                }
                _ => {}
            }
            return;
        };
        if self.lines.panel(ui, "bookmarks-status").is_some_and(|l| l.fix == rivet_look::status::UNDO)
            && let Some(b) = self.undo.take()
        {
            self.book = b;
            self.save();
        }
    }

    fn picked(&mut self, ctx: &egui::Context) {
        self.chooser.show(ctx).into_iter().for_each(|(pick, paths)| {
            let Some(p) = paths.into_iter().next() else { return };
            match pick {
                Pick::Import => self.start_import(p, ctx),
                Pick::Icon => {
                    if let Some(ed) = self.editor.as_mut() {
                        match icons::keep_file(&p, &ed.link.title()) {
                            Ok(v) => ed.link.icon = v,
                            Err(e) => ed.problem = e,
                        }
                    }
                }
                Pick::ExportHtml => self.export(&p),
                Pick::Wallpaper => {
                    self.s.wallpaper = p.display().to_string();
                    self.save_settings();
                }
            }
        });
    }
}

impl eframe::App for BookmarksApp {
    /// Checks: RIVET_BOOKMARKS_CLICK, _RIGHTCLICK and _DRAG as in every app (a drag that ends where
    /// it starts holds a button pressed), and RIVET_BOOKMARKS_HOVER=X,Y only moves the pointer
    /// there, to show a button's hover and tooltip.
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        let Some(shot) = &self.shot else { return };
        rivet_kit::scripted_click("RIVET_BOOKMARKS", shot.frames(), raw);
        if shot.frames() == 30
            && let Some((x, y)) = std::env::var("RIVET_BOOKMARKS_HOVER").ok().and_then(|v| {
                let (a, b) = v.split_once(',')?;
                Some((a.trim().parse::<f32>().ok()?, b.trim().parse::<f32>().ok()?))
            })
        {
            raw.events.push(egui::Event::PointerMoved(Pos2::new(x, y)));
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.look.set_fonts(&ctx, "", "", "");
        self.look.set_style(self.s.style);
        self.look.frame(&ctx, &self.s.choice(), self.live());
        self.chooser.watch(frame);
        if self.live() && !self.drops {
            self.drops = true;
            rivet_kit::wldrop::start_for(frame, &ctx);
        }
        self.picked(&ctx);
        self.reload_if_changed();
        if self.live() {
            self.reload_shared();
        }
        self.take_sent();
        self.take_import();
        if let Some(f) = &self.fetcher {
            while f.done.try_recv().is_ok() {}
        }
        if self.live() {
            ctx.request_repaint_after(std::time::Duration::from_secs(2));
        }
        self.keys(&ctx);
        let appmenu = self.appmenu.clone();
        appmenu.keys(&ctx);
        appmenu.frame(&ctx, |m| self.menus(m));
        let v = ctx.global_style().visuals.clone();
        if self.placement() == rivet_menu::Placement::Bar {
            egui::Panel::top("bookmarks-menubar").show_separator_line(false).frame(egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin::symmetric(8, 2))).show(ui, |ui| {
                egui::MenuBar::new().ui(ui, |ui| self.menus(&mut rivet_menu::Menus::draw(ui)));
            });
        }
        // The toolbar is a band of its own, as in Mail and Files: the panel's fill over the page's
        // deeper one, with a line under it (the ink line in Retro).
        let line = ui.visuals().widgets.noninteractive.bg_stroke;
        if rivet_look::style::retro(&ctx) {
            ui.visuals_mut().widgets.noninteractive.bg_stroke = Stroke::new(1.5, retro_line(&v));
        }
        egui::Panel::top("bookmarks-toolbar").show_separator_line(true).frame(toolbar::frame(v.panel_fill)).show(ui, |ui| self.toolbar(ui));
        ui.visuals_mut().widgets.noninteractive.bg_stroke = line;
        self.status(ui);
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(v.extreme_bg_color).inner_margin(egui::Margin { left: 16, right: 12, top: 10, bottom: 8 })).show(ui, |ui| self.page(ui, &ctx));
        if let Some(url) = rivet_kit::wldrop::show_links(&ctx, ctx.content_rect(), "Drop to add a bookmark", "").links.into_iter().next() {
            self.dropped_link(url);
        }
        self.editor_window(&ctx);
        self.group_window(&ctx);
        self.confirm_window(&ctx);
        self.prefs_window(&ctx);
        self.quick_panel(&ctx);
        self.quick_actions(&ctx);
        rivet_look::crash::show_unseen(&ctx, &crate::CRASH);
        if let Some(shot) = self.shot.as_mut() {
            shot.step(&ctx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::accesskit::{Role as AkRole, TreeUpdate};

    /// The sample bookmarks in a window drawn in memory, worked with the pointer.
    struct Rig {
        ctx: egui::Context,
        app: BookmarksApp,
        frame: eframe::Frame,
        tree: Option<TreeUpdate>,
    }

    impl Rig {
        fn new() -> Rig {
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            let cc = eframe::CreationContext::_new_kittest(ctx.clone());
            let app = BookmarksApp::new(&cc, Some(std::env::temp_dir().join("rivet-bookmarks-test.png")));
            let mut rig = Rig { ctx, app, frame: eframe::Frame::_new_kittest(), tree: None };
            rig.run(Vec::new());
            rig.run(Vec::new());
            rig
        }

        fn run(&mut self, events: Vec<egui::Event>) {
            let raw = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1100.0, 700.0))), events, ..Default::default() };
            let (app, frame) = (&mut self.app, &mut self.frame);
            let mut out = self.ctx.run_ui(raw, |ui| eframe::App::ui(app, ui, frame));
            out.textures_delta.clear();
            self.tree = out.platform_output.accesskit_update;
        }

        /// The middle of the control with this role and name.
        fn find(&self, role: AkRole, name: &str) -> Pos2 {
            let tree = self.tree.as_ref().expect("AccessKit is on");
            let b = tree.nodes.iter().find(|(_, n)| n.role() == role && n.label() == Some(name)).and_then(|(_, n)| n.bounds()).unwrap_or_else(|| panic!("no {role:?} {name:?}"));
            Pos2::new(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32)
        }

        fn click(&mut self, at: Pos2, button: egui::PointerButton) {
            self.run(vec![egui::Event::PointerMoved(at)]);
            self.run(vec![egui::Event::PointerButton { pos: at, button, pressed: true, modifiers: Default::default() }]);
            self.run(vec![egui::Event::PointerButton { pos: at, button, pressed: false, modifiers: Default::default() }]);
            self.run(Vec::new());
            self.run(Vec::new());
        }

        fn remove_from_menu(&mut self, link: &str) {
            let card = self.find(AkRole::Button, link);
            self.click(card, egui::PointerButton::Secondary);
            let remove = self.find(AkRole::MenuItem, "Remove");
            self.click(remove, egui::PointerButton::Primary);
        }

        fn names(&self, group: usize) -> Vec<String> {
            self.app.book.groups[group].links.iter().map(Link::title).collect()
        }
    }

    #[test]
    fn removing_a_link_from_its_menu() {
        for link in ["Tickets", "Staging", "Analytics"] {
            let mut rig = Rig::new();
            rig.remove_from_menu(link);
            let names = rig.names(1);
            assert_eq!(names.len(), 4, "{link} is removed");
            assert!(!names.iter().any(|n| n == link));
        }
    }

    #[test]
    fn removing_a_link_from_its_menu_while_searching() {
        let mut rig = Rig::new();
        rig.app.filter = "example.com".into();
        rig.run(Vec::new());
        rig.remove_from_menu("Tickets");
        assert_eq!(rig.names(1), ["Docs", "Staging", "Local site", "Analytics"]);
    }

    #[test]
    fn removing_an_empty_group_from_its_menu() {
        let mut rig = Rig::new();
        rig.app.book.groups.insert(0, Group { name: "Later".into(), ..Default::default() });
        rig.run(Vec::new());
        rig.run(Vec::new());
        let heading = rig.find(AkRole::Heading, "Later");
        rig.click(heading, egui::PointerButton::Secondary);
        let remove = rig.find(AkRole::MenuItem, "Remove Group…");
        rig.click(remove, egui::PointerButton::Primary);
        assert_eq!(rig.app.book.groups.iter().map(|g| g.name.as_str()).collect::<Vec<_>>(), ["Daily", "Work", "Projects", "Watch and listen"]);
    }

    fn key(key: Key) -> egui::Event {
        egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }
    }

    #[test]
    fn the_plus_by_a_group_adds_a_link_to_it() {
        let mut rig = Rig::new();
        let plus = rig.find(AkRole::Button, "Add a link to Projects");
        rig.click(plus, egui::PointerButton::Primary);
        let ed = rig.app.editor.as_ref().expect("Add Link is open");
        assert_eq!((ed.at, ed.group), (None, 2));
    }

    #[test]
    fn adding_a_group_with_an_icon_from_the_set() {
        let mut rig = Rig::new();
        rig.app.group_editor = Some(GroupEditor::new(None, "", ""));
        rig.run(Vec::new());
        rig.run(Vec::new());
        let icon = rig.find(AkRole::Button, "Group Icon");
        rig.click(icon, egui::PointerButton::Primary);
        assert!(rig.app.group_editor.as_ref().is_some_and(|g| g.picking), "the icons open");
        // The dialog grows with the icons, and is centered again the frame after.
        rig.run(Vec::new());
        let home = rig.find(AkRole::Button, "Home");
        rig.click(home, egui::PointerButton::Primary);
        let ge = rig.app.group_editor.as_ref().expect("still adding");
        assert_eq!((ge.icon.as_str(), ge.picking), ("🏠", false));
        rig.run(vec![egui::Event::Text("Breaks".into())]);
        rig.run(vec![key(Key::Enter)]);
        rig.run(Vec::new());
        assert!(rig.app.group_editor.is_none());
        let g = rig.app.book.groups.last().unwrap();
        assert_eq!((g.name.as_str(), g.icon.as_str()), ("Breaks", "🏠"));
    }

    #[test]
    fn changing_a_groups_icon_by_searching() {
        let mut rig = Rig::new();
        let heading = rig.find(AkRole::Heading, "Work");
        rig.click(heading, egui::PointerButton::Secondary);
        let edit = rig.find(AkRole::MenuItem, "Edit Group…");
        rig.click(edit, egui::PointerButton::Primary);
        let icon = rig.find(AkRole::Button, "Group Icon");
        rig.click(icon, egui::PointerButton::Primary);
        rig.run(vec![egui::Event::Text("rock".into())]);
        rig.run(vec![key(Key::Enter)]);
        rig.run(Vec::new());
        assert_eq!(rig.app.group_editor.as_ref().map(|g| g.icon.as_str()), Some("🚀"));
        let save = rig.find(AkRole::Button, "Save");
        rig.click(save, egui::PointerButton::Primary);
        assert!(rig.app.group_editor.is_none());
        assert_eq!((rig.app.book.groups[1].name.as_str(), rig.app.book.groups[1].icon.as_str()), ("Work", "🚀"));
    }

    #[test]
    fn esc_closes_the_icons_before_the_dialog() {
        let mut rig = Rig::new();
        let mut ge = GroupEditor::new(Some(0), "Daily", "☀");
        ge.picking = true;
        rig.app.group_editor = Some(ge);
        rig.run(Vec::new());
        rig.run(vec![key(Key::Escape)]);
        rig.run(Vec::new());
        assert!(rig.app.group_editor.as_ref().is_some_and(|g| !g.picking));
        rig.run(vec![key(Key::Escape)]);
        rig.run(Vec::new());
        assert!(rig.app.group_editor.is_none());
        assert_eq!(rig.app.book.groups[0].icon, "☀");
    }

    #[test]
    fn removing_a_link_with_the_delete_key() {
        let mut rig = Rig::new();
        rig.app.sel = Some((1, 4));
        rig.run(vec![egui::Event::Key { key: Key::Delete, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }]);
        rig.run(Vec::new());
        assert_eq!(rig.names(1).len(), 4);
        assert_eq!(rig.app.sel, None);
    }
}
