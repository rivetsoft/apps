//! The Rivet Terminal window: tabs along the top, each holding one or more panes (terminals)
//! arranged by a layout (Tall, Fat, Grid, Side by Side, Stacked, or one at a time), like kitty's
//! windows and layouts. Built on the Rivet apps' shared look: theme and desktop colours, fonts,
//! icons, in-app windows and the quick panel. The terminal itself is `rivet_term`'s.

mod prefs;
mod quick;

use rivet_i18n::t;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use eframe::egui::{self, Align2, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::glyphs::Glyph;
use rivet_look::icons::{self, IconTheme};
use rivet_look::live::{Choice, LiveLook};
use rivet_look::search::{SearchBox, SearchKey};
use rivet_look::theme::{r_button, r_lg, r_md, r_xs, retro_ink};
use rivet_look::{dialog, fonts, panes, status, toolbar, windows};
use rivet_term::{Notice, Session, Size, Spawn, TermColors, view};

use crate::settings::Settings;

pub const ICON: rivet_look::app_icon::AppIcon = rivet_look::app_icon::AppIcon { program: "rivet-terminal", retro: include_str!("../data/rivet-terminal.svg"), modern: include_str!("../data/rivet-terminal-modern.svg") };

/// What to start with: what a window's tabs and panes run.
#[derive(Clone, Default)]
pub struct Start {
    pub cwd: Option<PathBuf>,
    pub program: Option<(String, Vec<String>)>,
    /// Set for the programs (a window asked for by a later launch gets that launch's).
    pub env: std::collections::HashMap<String, String>,
    /// Checks: the demo project and script (instead of the person's shell).
    pub demo: Option<(PathBuf, PathBuf)>,
}

pub use rivet_look::panes::Layout;

/// One terminal.
pub(crate) struct Pane {
    id: u64,
    pub(crate) session: Session,
}

/// One tab: its panes, which has focus, and how they're arranged.
pub(crate) struct TermTab {
    pub(crate) panes: Vec<Pane>,
    pub(crate) focus: usize,
    pub(crate) layout: Layout,
    /// What its tab says (updated now and then).
    label: String,
}

/// A question the window is asking.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Prompt {
    /// Close this tab (or the window) while something still runs?
    ClosePane {
        tab: usize,
        pane: usize,
        what: String,
    },
    CloseTab {
        tab: usize,
        what: String,
    },
    CloseWindow {
        what: String,
    },
    Quit {
        what: String,
    },
}

/// Searching the focused pane's screen and scrollback.
#[derive(Default)]
pub(crate) struct FindBar {
    query: String,
    last: Option<view::Point>,
    focus: bool,
    missed: bool,
}

/// One window: its tabs, and what's open over them. Every window is drawn by the same code:
/// the one being drawn is `TermApp::w` while it draws.
pub(crate) struct Win {
    /// Its viewport (the first window is the root).
    vp: egui::ViewportId,
    /// How it was opened (kept the same, so egui doesn't reapply it).
    builder: egui::ViewportBuilder,
    /// What its new tabs and panes run.
    start: Start,
    pub(crate) tabs: Vec<TermTab>,
    pub(crate) active: usize,
    pub(crate) quick: Option<(quick::QuickKind, rivet_look::quick::QuickPanel)>,
    pub(crate) prefs_open: bool,
    prefs_win: windows::WinState,
    pub(crate) prefs_page: prefs::Page,
    /// Short notes (the layout changed, something went wrong), floated over the bottom.
    pub(crate) note: status::Lines,
    title: String,
    pub(crate) find: Option<FindBar>,
    pub(crate) prompt: Option<Prompt>,
    allow_close: bool,
    /// Give the focused pane the keyboard next frame.
    pub(crate) refocus: bool,
    labels_at: f64,
    /// Closed, or emptied by moving its last tab away: dropped after this frame.
    gone: bool,
}

impl Win {
    fn new(vp: egui::ViewportId, builder: egui::ViewportBuilder, start: Start) -> Win {
        Win {
            vp,
            builder,
            start,
            tabs: Vec::new(),
            active: 0,
            quick: None,
            prefs_open: false,
            prefs_win: windows::WinState::new(1, Vec2::new(700.0, 520.0)),
            prefs_page: prefs::Page::default(),
            note: status::Lines::new(),
            title: String::new(),
            find: None,
            prompt: None,
            allow_close: false,
            refocus: true,
            labels_at: -10.0,
            gone: false,
        }
    }

    pub(crate) fn panes(&self) -> usize {
        self.tabs.iter().map(|t| t.panes.len()).sum()
    }

    /// Take a pane out (its program keeps running), closing its tab when it was the last.
    fn remove_pane(&mut self, tab: usize, pane: usize) -> Option<Pane> {
        let t = self.tabs.get_mut(tab)?;
        if pane >= t.panes.len() {
            return None;
        }
        let p = t.panes.remove(pane);
        if t.panes.is_empty() {
            self.tabs.remove(tab);
            if self.active >= tab && self.active > 0 {
                self.active -= 1;
            }
        } else if t.focus >= t.panes.len() || t.focus > pane {
            t.focus = t.focus.saturating_sub(1).min(t.panes.len() - 1);
        }
        self.after_removal();
        Some(p)
    }

    /// Take a tab out (its programs keep running).
    fn remove_tab(&mut self, tab: usize) -> Option<TermTab> {
        if tab >= self.tabs.len() {
            return None;
        }
        let t = self.tabs.remove(tab);
        if self.active > tab || self.active >= self.tabs.len() {
            self.active = self.active.saturating_sub(1);
        }
        self.after_removal();
        Some(t)
    }

    /// Take out the panes whose program ended. Returns how many went.
    fn reap(&mut self) -> usize {
        let mut gone = 0;
        for ti in (0..self.tabs.len()).rev() {
            for pi in (0..self.tabs[ti].panes.len()).rev() {
                if self.tabs[ti].panes[pi].session.ended() {
                    drop(self.remove_pane(ti, pi));
                    gone += 1;
                }
            }
        }
        // A question about closing a tab or pane may now point at another one.
        if gone > 0 && matches!(self.prompt, Some(Prompt::ClosePane { .. } | Prompt::CloseTab { .. })) {
            self.prompt = None;
        }
        gone
    }

    fn after_removal(&mut self) {
        self.refocus = true;
        self.labels_at = -10.0;
        if self.tabs.is_empty() {
            self.allow_close = true;
            self.gone = true;
        }
    }

    /// Where pane `id` is: its tab and place.
    fn find_pane(&self, id: u64) -> Option<(usize, usize)> {
        self.tabs.iter().enumerate().find_map(|(ti, t)| t.panes.iter().position(|p| p.id == id).map(|pi| (ti, pi)))
    }

    /// A short name for menus: its open tab.
    fn name(&self) -> String {
        match self.tabs.get(self.active) {
            Some(t) if !t.label.is_empty() => t.label.clone(),
            _ => t!("term-fallback").into(),
        }
    }
}

/// A pane or tab dragged out of its window and let go, waiting to see where it landed.
#[derive(Clone, Copy, Debug)]
struct Flight {
    from: egui::ViewportId,
    /// The pane, or the tab holding it.
    pane: u64,
    whole_tab: bool,
    at: f64,
    /// The window it came from, its size: a new window gets the same.
    size: Vec2,
}

/// Where a pane or tab is moved: a new window, or one that's open.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Dest {
    NewWindow,
    Window(egui::ViewportId),
}

pub struct TermApp {
    pub(crate) s: Settings,
    look: LiveLook,
    icons: IconTheme,
    app_icon: Option<egui::TextureHandle>,
    pub(crate) families: Option<Vec<String>>,
    /// The window being drawn (the root window outside of drawing).
    pub(crate) w: Win,
    /// The other windows.
    others: Vec<Win>,
    /// Windows to open at the start of the next frame.
    pending: Vec<Win>,
    next_id: u64,
    /// Checks: the demo project and script (instead of the person's shell).
    demo: Option<(PathBuf, PathBuf)>,
    pub(crate) scheme_preview: Option<String>,
    pub(crate) shot: Option<rivet_kit::Shot>,
    /// The menus on a panel (Rivet Shell's app menu), when one shows them, and the window
    /// focused last, whose menus they are.
    pub(crate) appmenu: rivet_menu::AppMenu,
    menu_vp: Option<egui::ViewportId>,
    /// Ctrl+Shift+= / - changes, on top of the chosen size.
    pub(crate) zoom: f32,
    /// Checks: search with the find bar's text at this frame (after the demo has drawn).
    find_at: Option<u32>,
    /// Windows asked for by later launches.
    inbox: Option<std::sync::mpsc::Receiver<crate::instance::Asked>>,
    flight: Option<Flight>,
    /// Quit was chosen: every window closes.
    quitting: bool,
    /// Listening for files dropped on Wayland.
    drops_started: bool,
    ctx: egui::Context,
    /// Wakes the thread that takes out panes whose program ended (see [`TermApp::reap`]).
    ended: std::sync::mpsc::Sender<()>,
    /// That thread's end, until [`Windows::new`] starts it (not in checks).
    ended_rx: Option<std::sync::mpsc::Receiver<()>>,
    /// The Burrow Bubble page in Preferences, and settings sync (not in checks).
    pub(crate) cloud: burrow_bubble_client::ui::page::Page,
    pub(crate) sync: Option<burrow_bubble_client::settings::Syncer>,
    /// Whether settings sync's last pass failed, so the note about it is said once.
    sync_failing: bool,
}

impl TermApp {
    pub fn new(cc: &eframe::CreationContext, mut start: Start, screenshot: Option<PathBuf>, inbox: Option<rivet_xdg::instance::Inbox>) -> TermApp {
        let mut s = Settings::load();
        if screenshot.is_some() {
            rivet_xdg::settings::hold();
            // Checks look the same everywhere.
            s = Settings { look: rivet_look::live::Appearance { style: None, text_size: 0.0, ..s.look }, ..Settings::default() };
            s.builtin_icons = true;
        }
        s.look.for_shot(&std::env::var("RIVET_TERM_THEME").unwrap_or_default());
        // Checks: RIVET_TERM_ACCENT=rrggbb picks the accent (and stops following the desktop).
        if let Some(n) = std::env::var("RIVET_TERM_ACCENT").ok().and_then(|h| u32::from_str_radix(h.trim_start_matches('#'), 16).ok()) {
            s.look.accent = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
            s.look.follow_desktop_colors = false;
        }
        if let Ok(n) = std::env::var("RIVET_TERM_SCHEME") {
            s.scheme = n;
        }
        if std::env::var_os("RIVET_TERM_MENUBAR").is_some() {
            s.show_menubar = true;
        }
        let prefs_page = std::env::var("RIVET_TERM_PREFS").map(|p| prefs::Page::from_name(&p)).unwrap_or_default();
        let demo = start.demo.take();
        let mut root = Win::new(egui::ViewportId::ROOT, egui::ViewportBuilder::default(), start);
        root.prefs_open = std::env::var_os("RIVET_TERM_PREFS").is_some();
        root.prefs_page = prefs_page;
        let inbox = inbox.map(|i| {
            let ctx = cc.egui_ctx.clone();
            crate::instance::serve(i, move || ctx.request_repaint())
        });
        let (ended, ended_rx) = std::sync::mpsc::channel();
        let ended_rx = screenshot.is_none().then_some(ended_rx);
        // Checks: RIVET_TERM_CLOUD=none|off|synced shows the Burrow Bubble page that way.
        let cloud = if screenshot.is_some() { burrow_bubble_client::ui::page::Page::sample(&std::env::var("RIVET_TERM_CLOUD").unwrap_or_default()) } else { burrow_bubble_client::ui::page::Page::new() };
        let sync = screenshot.is_none().then(|| {
            let ctx = cc.egui_ctx.clone();
            burrow_bubble_client::settings::Syncer::start(crate::settings::portable(), move || ctx.request_repaint())
        });
        let mut app = TermApp {
            s,
            look: LiveLook::new(),
            icons: IconTheme::new(&icons::detect_system_theme()),
            app_icon: None,
            families: None,
            w: root,
            others: Vec::new(),
            pending: Vec::new(),
            next_id: 1,
            demo,
            scheme_preview: None,
            // Screenshots: RIVET_APPMENU=1 draws the window as it is with its menus on the panel.
            appmenu: match &screenshot {
                Some(_) if std::env::var("RIVET_APPMENU").as_deref() == Ok("1") => rivet_menu::AppMenu::shown_for_check(),
                Some(_) => rivet_menu::AppMenu::inert(),
                None => rivet_menu::AppMenu::start(),
            },
            menu_vp: None,
            shot: screenshot.map(rivet_kit::Shot::new),
            zoom: 0.0,
            find_at: None,
            inbox,
            flight: None,
            quitting: false,
            drops_started: false,
            ctx: cc.egui_ctx.clone(),
            ended,
            ended_rx,
            sync_failing: false,
            cloud,
            sync,
        };
        // Checks: RIVET_TERM_TABS=n tabs, RIVET_TERM_SPLIT=n panes in the first, RIVET_TERM_LAYOUT.
        let tabs: usize = std::env::var("RIVET_TERM_TABS").ok().and_then(|v| v.parse().ok()).unwrap_or(1).clamp(1, 8);
        for _ in 0..tabs {
            app.new_tab(None);
        }
        app.w.active = 0;
        let split: usize = std::env::var("RIVET_TERM_SPLIT").ok().and_then(|v| v.parse().ok()).unwrap_or(1).clamp(1, 6);
        for _ in 1..split {
            app.split();
        }
        if let Ok(l) = std::env::var("RIVET_TERM_LAYOUT")
            && let Some(t) = app.w.tabs.get_mut(0)
        {
            t.layout = Layout::ALL.into_iter().find(|x| x.name().eq_ignore_ascii_case(&l)).unwrap_or_default();
        }
        if let Some(t) = app.w.tabs.get_mut(0) {
            t.focus = 0;
        }
        if let Ok(q) = std::env::var("RIVET_TERM_FIND") {
            app.w.find = Some(FindBar { query: q, focus: true, ..Default::default() });
            app.find_at = Some(30);
        }
        if let Ok(q) = std::env::var("RIVET_TERM_QUICK") {
            app.open_quick(if q == "themes" { quick::QuickKind::Themes } else { quick::QuickKind::Commands });
        }
        // Checks: RIVET_TERM_WINDOWS=n more windows (drawn inside the first in a screenshot).
        let more: usize = std::env::var("RIVET_TERM_WINDOWS").ok().and_then(|v| v.parse().ok()).unwrap_or(0).min(3);
        for _ in 0..more {
            app.new_window();
        }
        app
    }

    pub(crate) fn choice(&self) -> Choice {
        self.s.look.choice()
    }

    pub(crate) fn accent(&self) -> Color32 {
        self.look.accent(&self.choice())
    }

    pub(crate) fn palette(&self) -> Option<rivet_look::palette::Palette> {
        self.look.palette().cloned()
    }

    pub(crate) fn icon(&mut self, ctx: &egui::Context, names: &[&str], px: f32) -> Option<egui::TextureHandle> {
        self.icons.texture(ctx, names, (px * ctx.pixels_per_point()).round() as u32)
    }

    pub(crate) fn app_icon(&mut self, ctx: &egui::Context) -> Option<egui::TextureHandle> {
        self.app_icon = rivet_look::app_icon::texture(ctx, &ICON, (96.0 * ctx.pixels_per_point()) as u32);
        self.app_icon.clone()
    }

    /// The scheme now (the one being previewed, else the chosen one).
    pub(crate) fn scheme(&self) -> Option<&'static rivet_look::schemes::Scheme> {
        let name = self.scheme_preview.as_deref().unwrap_or(&self.s.scheme);
        rivet_look::schemes::Scheme::by_name(name)
    }

    /// The terminal's colours: the scheme's, else the theme's.
    pub(crate) fn term_colors(&self, v: &egui::Visuals) -> TermColors {
        match self.scheme() {
            Some(s) => TermColors::from_scheme(s),
            None => {
                // The desktop palette's own secondary and tertiary when following it (a new
                // wallpaper changes all three), else ones made from the accent.
                let a = self.accent();
                let pal = self.palette().filter(|p| rivet_look::palette::follows(Some(p), self.s.look.follow_desktop_colors));
                let s = pal.as_ref().and_then(|p| p.secondary).unwrap_or_else(|| rivet_look::builtin_icons::derive_secondary(a));
                let t = pal.as_ref().and_then(|p| p.tertiary).unwrap_or_else(|| rivet_look::builtin_icons::derive_tertiary(a));
                TermColors::from_theme_trio(v.extreme_bg_color, v.text_color(), [a, s, t])
            }
        }
    }

    pub(crate) fn font(&self) -> egui::FontId {
        egui::FontId::monospace(((self.s.font_size + self.zoom).clamp(6.0, 48.0)) * fonts::scale())
    }

    pub(crate) fn flash(&mut self, text: impl Into<String>) {
        self.w.note.say(&self.ctx, status::Line::done(text));
    }

    // ---------------------------------------------------------------- tabs and panes

    fn spawn(&mut self, cwd: Option<PathBuf>) -> Option<Pane> {
        let index = self.w.panes() + self.others.iter().map(Win::panes).sum::<usize>() + 1;
        let spec = match &self.demo {
            // Checks: the demo script, a different scene per pane. `-e PROGRAM` runs that program
            // in the demo folder instead, for pictures of a terminal program such as rivetfetch.
            Some((root, script)) => {
                let program = self.w.start.program.clone().unwrap_or_else(|| ("sh".into(), vec![script.display().to_string(), index.min(3).to_string()]));
                Spawn { program: Some(program), cwd: Some(root.clone()), env: Default::default(), scrollback: self.s.scrollback }
            }
            None => {
                let program = self.w.start.program.clone().or_else(|| {
                    let mut words = self.s.shell.split_whitespace().map(String::from);
                    words.next().map(|p| (p, words.collect()))
                });
                let cwd = cwd.or_else(|| self.w.start.cwd.clone()).filter(|d| d.is_dir()).or_else(|| Some(rivet_xdg::places::home()));
                Spawn { program, cwd, env: self.w.start.env.clone(), scrollback: self.s.scrollback }
            }
        };
        let size = Size { cols: 80, lines: 24, cell_w: 8, cell_h: 16 };
        match Session::spawn(&spec, size, Some(self.ctx.clone())) {
            Ok(session) => {
                let ended = self.ended.clone();
                session.on_exit(move || {
                    let _ = ended.send(());
                });
                let id = self.next_id;
                self.next_id += 1;
                Some(Pane { id, session })
            }
            Err(e) => {
                self.w.note.say(&self.ctx, status::Line::problem(e, "", ""));
                None
            }
        }
    }

    /// The focused pane's folder (new tabs and panes start there).
    fn here(&self) -> Option<PathBuf> {
        let t = self.w.tabs.get(self.w.active)?;
        t.panes.get(t.focus)?.session.cwd()
    }

    pub(crate) fn new_tab(&mut self, cwd: Option<PathBuf>) {
        if let Some(p) = self.spawn(cwd) {
            self.w.tabs.push(TermTab { panes: vec![p], focus: 0, layout: Layout::default(), label: String::new() });
            self.w.active = self.w.tabs.len() - 1;
            self.w.labels_at = -10.0;
            self.w.refocus = true;
        }
    }

    /// A new pane in this tab, next to the focused one.
    pub(crate) fn split(&mut self) {
        let here = self.here();
        if self.w.tabs.is_empty() {
            self.new_tab(here);
            return;
        }
        if let Some(p) = self.spawn(here)
            && let Some(t) = self.w.tabs.get_mut(self.w.active)
        {
            let at = (t.focus + 1).min(t.panes.len());
            t.panes.insert(at, p);
            t.focus = at;
            self.w.refocus = true;
        }
    }

    /// Close a pane (asking first when something runs in it).
    pub(crate) fn close_pane(&mut self, tab: usize, pane: usize, force: bool) {
        let Some(t) = self.w.tabs.get(tab) else { return };
        let Some(p) = t.panes.get(pane) else { return };
        if !force && self.s.confirm_close && p.session.busy() {
            let what = p.session.foreground().unwrap_or_else(|| t!("a-program").into());
            self.w.prompt = Some(Prompt::ClosePane { tab, pane, what });
            return;
        }
        drop(self.w.remove_pane(tab, pane));
    }

    pub(crate) fn close_tab(&mut self, tab: usize, force: bool) {
        let Some(t) = self.w.tabs.get(tab) else { return };
        if !force
            && self.s.confirm_close
            && let Some(p) = t.panes.iter().find(|p| p.session.busy())
        {
            let what = p.session.foreground().unwrap_or_else(|| t!("a-program").into());
            self.w.prompt = Some(Prompt::CloseTab { tab, what });
            return;
        }
        drop(self.w.remove_tab(tab));
    }

    pub(crate) fn focus_pane(&mut self, step: i32) {
        if let Some(t) = self.w.tabs.get_mut(self.w.active) {
            t.focus = panes::step(t.focus, t.panes.len(), step);
            self.w.refocus = true;
        }
    }

    pub(crate) fn go_tab(&mut self, step: i32) {
        let n = self.w.tabs.len() as i32;
        if n > 0 {
            self.w.active = ((self.w.active as i32 + step).rem_euclid(n)) as usize;
            self.w.refocus = true;
        }
    }

    /// Swap the focused pane with the next one (`step` 1) or the one before (-1): the keyboard's
    /// way to what dragging a pane by its grip does.
    pub(crate) fn move_pane(&mut self, step: i32) {
        let Some(t) = self.w.tabs.get_mut(self.w.active) else { return };
        if let Some(to) = panes::swap_with(t.focus, t.panes.len(), step) {
            t.panes.swap(t.focus, to);
            t.focus = to;
            self.w.refocus = true;
        }
    }

    pub(crate) fn move_tab(&mut self, step: i32) {
        let n = self.w.tabs.len() as i32;
        let to = self.w.active as i32 + step;
        if n > 1 && (0..n).contains(&to) {
            self.w.tabs.swap(self.w.active, to as usize);
            self.w.active = to as usize;
        }
    }

    pub(crate) fn next_layout(&mut self) {
        if let Some(t) = self.w.tabs.get_mut(self.w.active) {
            t.layout = t.layout.next();
            let name = t.layout.name();
            self.flash(t!("layout-flash", name = name));
        }
    }

    pub(crate) fn set_layout(&mut self, l: Layout) {
        if let Some(t) = self.w.tabs.get_mut(self.w.active) {
            t.layout = l;
        }
    }

    /// One pane at a time, or back to how it was.
    pub(crate) fn toggle_zoom(&mut self) {
        if let Some(t) = self.w.tabs.get_mut(self.w.active) {
            t.layout = if t.layout == Layout::One { Layout::Tall } else { Layout::One };
        }
    }

    pub(crate) fn focused(&self) -> Option<&Session> {
        let t = self.w.tabs.get(self.w.active)?;
        t.panes.get(t.focus).map(|p| &p.session)
    }

    /// A new window, with a tab in this folder.
    pub(crate) fn new_window(&mut self) {
        let start = Start { cwd: self.here(), ..Default::default() };
        let size = self.ctx.input(|i| i.viewport().inner_rect.map(|r| r.size())).unwrap_or(Vec2::new(960.0, 620.0));
        self.open_window(start, Vec::new(), size);
    }

    /// Open a window running `start`, holding `tabs` (a new tab when there are none).
    fn open_window(&mut self, start: Start, tabs: Vec<TermTab>, size: Vec2) {
        let id = self.next_id;
        self.next_id += 1;
        let builder = egui::ViewportBuilder::default().with_title("Rivet Terminal").with_app_id("rivet-terminal").with_inner_size(size).with_min_inner_size([420.0, 260.0]).with_transparent(rivet_look::glass::see_through());
        let mut win = Win::new(egui::ViewportId::from_hash_of(("rivet-term-window", id)), builder, start);
        win.tabs = tabs;
        std::mem::swap(&mut self.w, &mut win);
        if self.w.tabs.is_empty() {
            self.new_tab(None);
        }
        self.w.active = self.w.tabs.len().saturating_sub(1);
        std::mem::swap(&mut self.w, &mut win);
        self.pending.push(win);
        self.ctx.request_repaint_of(egui::ViewportId::ROOT);
    }

    /// What `rivet-terminal mcp` asked (`crate::mcp`): the terminals open, what one shows, or a
    /// command to run in a new tab of the first window. Every answer has `answered`.
    fn answer(&mut self, m: &rivet_xdg::instance::Message) -> rivet_xdg::instance::Message {
        let mut out = rivet_xdg::instance::Message::new();
        out.push("answered", "1");
        match m.get("ask") {
            Some("sessions") => {
                for (wi, w) in std::iter::once(&self.w).chain(self.others.iter().filter(|w| !w.gone)).enumerate() {
                    for (ti, t) in w.tabs.iter().enumerate() {
                        for (pi, p) in t.panes.iter().enumerate() {
                            let info = crate::instance::SessionInfo { id: p.id, window: wi + 1, tab: ti + 1, title: self.pane_label(p), cwd: p.session.cwd(), running: p.session.busy().then(|| p.session.foreground()).flatten(), focused: ti == w.active && pi == t.focus };
                            crate::instance::push_session(&mut out, &info);
                        }
                    }
                }
            }
            Some("output") => {
                let id = m.get("session").and_then(|s| s.parse::<u64>().ok());
                let most = m.get("lines").and_then(|n| n.parse::<usize>().ok()).unwrap_or(200);
                match std::iter::once(&self.w).chain(self.others.iter()).flat_map(|w| w.tabs.iter()).flat_map(|t| t.panes.iter()).find(|p| Some(p.id) == id) {
                    Some(p) => {
                        for line in p.session.last_lines(most) {
                            out.push("line", line);
                        }
                    }
                    None => {
                        out.push("missing", "1");
                    }
                }
            }
            Some("run") => {
                let (command, dir) = (m.get("run").unwrap_or_default().to_string(), m.get("dir").map(PathBuf::from));
                // The person's shell, also in a window that was opened to run one program.
                let program = self.w.start.program.take();
                let before = self.w.tabs.len();
                self.new_tab(dir.or_else(|| Some(rivet_xdg::places::home())));
                self.w.start.program = program;
                match self.w.tabs.get(before).and_then(|t| t.panes.first()) {
                    Some(p) => {
                        p.session.write(format!("{command}\r").into_bytes());
                        out.push("session", p.id.to_string());
                    }
                    None => {
                        out.push("error", "the shell couldn't be started");
                    }
                }
            }
            _ => {}
        }
        out
    }

    /// The other windows, for a menu: each one's viewport and name.
    pub(crate) fn window_names(&self) -> Vec<(egui::ViewportId, String)> {
        self.others.iter().filter(|w| !w.gone).map(|w| (w.vp, w.name())).collect()
    }

    /// Every window, the one being drawn first.
    fn wins_mut(&mut self) -> impl Iterator<Item = &mut Win> {
        std::iter::once(&mut self.w).chain(self.others.iter_mut())
    }

    /// Move pane `id` (from whichever window has it) to `dest`. Its program keeps running.
    fn carry_pane(&mut self, id: u64, dest: Dest, size: Vec2) {
        if let Dest::Window(vp) = dest
            && self.wins_mut().any(|w| w.vp == vp && w.find_pane(id).is_some())
        {
            return; // already there
        }
        let Some(p) = self.wins_mut().find_map(|w| w.find_pane(id).and_then(|(t, i)| w.remove_pane(t, i))) else { return };
        match dest {
            Dest::Window(vp) => {
                let ctx = self.ctx.clone();
                if let Some(w) = self.wins_mut().find(|w| w.vp == vp && !w.gone) {
                    match w.tabs.get_mut(w.active) {
                        Some(t) => {
                            let at = (t.focus + 1).min(t.panes.len());
                            t.panes.insert(at, p);
                            t.focus = at;
                        }
                        None => w.tabs.push(TermTab { panes: vec![p], focus: 0, layout: Layout::default(), label: String::new() }),
                    }
                    w.refocus = true;
                    w.labels_at = -10.0;
                    ctx.request_repaint_of(vp);
                    return;
                }
                // The window went away meanwhile: a new one.
                self.open_window(Start::default(), vec![TermTab { panes: vec![p], focus: 0, layout: Layout::default(), label: String::new() }], size);
            }
            Dest::NewWindow => self.open_window(Start::default(), vec![TermTab { panes: vec![p], focus: 0, layout: Layout::default(), label: String::new() }], size),
        }
    }

    /// Move the tab holding pane `id` to `dest`, with all its panes.
    fn carry_tab(&mut self, id: u64, dest: Dest, size: Vec2) {
        if let Dest::Window(vp) = dest
            && self.wins_mut().any(|w| w.vp == vp && w.find_pane(id).is_some())
        {
            return;
        }
        let Some(t) = self.wins_mut().find_map(|w| w.find_pane(id).and_then(|(t, _)| w.remove_tab(t))) else { return };
        let ctx = self.ctx.clone();
        if let Dest::Window(vp) = dest
            && let Some(w) = self.wins_mut().find(|w| w.vp == vp && !w.gone)
        {
            w.tabs.push(t);
            w.active = w.tabs.len() - 1;
            w.refocus = true;
            w.labels_at = -10.0;
            ctx.request_repaint_of(vp);
            return;
        }
        self.open_window(Start::default(), vec![t], size);
    }

    /// The size of the window being drawn.
    fn win_size(&self) -> Vec2 {
        self.ctx.input(|i| i.viewport().inner_rect.map(|r| r.size())).unwrap_or(Vec2::new(960.0, 620.0))
    }

    /// Move the focused pane to `dest` (Detach Pane, Move Pane To).
    pub(crate) fn send_pane(&mut self, dest: Dest) {
        if let Some(id) = self.w.tabs.get(self.w.active).and_then(|t| t.panes.get(t.focus)).map(|p| p.id) {
            let size = self.win_size();
            self.carry_pane(id, dest, size);
        }
    }

    /// Move tab `tab` of this window to `dest`.
    pub(crate) fn send_tab(&mut self, tab: usize, dest: Dest) {
        if let Some(id) = self.w.tabs.get(tab).and_then(|t| t.panes.first()).map(|p| p.id) {
            let size = self.win_size();
            self.carry_tab(id, dest, size);
        }
    }

    /// Whether the focused pane can go elsewhere: there's something left behind, or a window to
    /// join.
    pub(crate) fn can_send_pane(&self) -> bool {
        self.w.panes() > 1 || !self.others.is_empty()
    }

    /// Quit: close every window (asking first when something runs in one).
    pub(crate) fn quit(&mut self, force: bool) {
        if !force && self.s.confirm_close {
            let busy = std::iter::once(&self.w).chain(self.others.iter()).flat_map(|w| w.tabs.iter()).flat_map(|t| t.panes.iter()).find(|p| p.session.busy());
            if let Some(p) = busy {
                let what = p.session.foreground().unwrap_or_else(|| t!("a-program").into());
                self.w.prompt = Some(Prompt::Quit { what });
                return;
            }
        }
        self.quitting = true;
        self.ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::Close);
        self.ctx.request_repaint_of(egui::ViewportId::ROOT);
    }

    // ---------------------------------------------------------------- clipboard and find

    pub(crate) fn copy(&mut self) {
        let Some(text) = self.focused().and_then(view::selection_text) else {
            self.flash(t!("select-first"));
            return;
        };
        if self.shot.is_none() {
            self.ctx.copy_text(text);
        }
    }

    pub(crate) fn paste(&mut self) {
        if self.shot.is_some() {
            return;
        }
        let text = arboard::Clipboard::new().ok().and_then(|mut c| c.get_text().ok()).unwrap_or_default();
        if let (false, Some(s)) = (text.is_empty(), self.focused()) {
            view::paste(s, &text);
        }
    }

    pub(crate) fn select_all(&mut self) {
        if let Some(s) = self.focused() {
            view::select_all(s);
        }
    }

    pub(crate) fn clear_scrollback(&mut self) {
        if let Some(s) = self.focused() {
            view::clear_scrollback(s);
            // Ask the shell to draw its prompt again at the top.
            s.write(vec![0x0c]);
        }
    }

    pub(crate) fn open_find(&mut self) {
        let mut f = self.w.find.take().unwrap_or_default();
        f.focus = true;
        self.w.find = Some(f);
    }

    fn find_step(&mut self, back: bool) {
        let Some(mut f) = self.w.find.take() else { return };
        if let Some(s) = self.focused() {
            let found = view::find(s, &f.query, back, f.last).or_else(|| view::find(s, &f.query, back, None));
            f.missed = found.is_none() && !f.query.is_empty();
            f.last = found;
        }
        self.w.find = Some(f);
    }

    // ---------------------------------------------------------------- keys

    fn shortcuts(&mut self, ctx: &egui::Context) {
        if self.w.quick.is_some() || self.w.prompt.is_some() {
            return;
        }
        self.key_presses(ctx);
    }

    fn scroll(&mut self, s: view::Scroll) {
        if let Some(x) = self.focused() {
            x.scroll(s);
        }
    }

    // ---------------------------------------------------------------- drawing

    fn tab_label(&self, t: &TermTab) -> String {
        match t.panes.get(t.focus) {
            Some(p) => self.pane_label(p),
            None => t!("term-fallback").into(),
        }
    }

    /// What a pane is showing: its program's title, else its folder and what runs in front.
    fn pane_label(&self, p: &Pane) -> String {
        if let Some(title) = p.session.title.as_ref().filter(|s| !s.trim().is_empty()) {
            return title.clone();
        }
        let home = rivet_xdg::places::home();
        let dir = p.session.cwd().map(|d| if d == home { "~".to_string() } else { d.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "/".into()) });
        // The folder, and the program running in front when it isn't just the shell waiting.
        let running = if self.demo.is_some() { None } else { p.session.busy().then(|| p.session.foreground()).flatten() };
        match (running, dir) {
            (Some(f), Some(d)) => format!("{d} · {f}"),
            (Some(f), None) => f,
            (None, Some(d)) => d,
            _ => t!("term-fallback").into(),
        }
    }

    fn toolbar(&mut self, ui: &mut egui::Ui) {
        let mut select = None;
        let mut close = None;
        let mut new = false;
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            if self.appmenu.placement(self.s.show_menubar) == rivet_menu::Placement::Hamburger {
                let ctx = ui.ctx().clone();
                rivet_menu::hamburger(ui, t!("menu-menu"), |m| self.menus(m, &ctx));
                ui.add_space(6.0);
            }
            // The tabs: the shared strip (Rivet Edit's and Rivet Files' too). Drag one to move it.
            let accent = self.accent();
            let tabs: Vec<rivet_look::tabs::Tab> = self
                .w
                .tabs
                .iter()
                .map(|t| {
                    let label = if t.label.is_empty() { t!("term-fallback").to_string() } else { t.label.clone() };
                    rivet_look::tabs::Tab { tip: Some(label.clone()), label, badge: (t.panes.len() > 1).then(|| t.panes.len().to_string()), ..Default::default() }
                })
                .collect();
            // Room after it for + and, on the right, the pane and layout buttons.
            // A tab pulled down out of the strip and let go outside the window moves to the
            // window under the pointer, or to a new one.
            let out = rivet_look::tabs::TabStrip::new("term-tabs", accent).salt(self.w.vp).tear_off(true).widths(170.0, 300.0).reserve(120.0).show(ui, &tabs, self.w.active);
            for (i, resp) in out.responses.iter().enumerate() {
                self.tab_menu(resp, i);
            }
            if let Some((i, pos)) = out.dropped
                && !ui.ctx().content_rect().contains(pos)
                && let Some(id) = self.w.tabs.get(i).and_then(|t| t.panes.first()).map(|p| p.id)
            {
                self.flight = Some(Flight { from: self.w.vp, pane: id, whole_tab: true, at: ui.input(|i| i.time), size: self.win_size() });
            }
            for e in &out.events {
                match *e {
                    rivet_look::tabs::TabEvent::Swap(a, b) => self.w.tabs.swap(a, b),
                    rivet_look::tabs::TabEvent::Close(i) => close = Some(i),
                    rivet_look::tabs::TabEvent::Select(_) | rivet_look::tabs::TabEvent::Keep(_) => {}
                }
            }
            let now = out.active(self.w.active);
            if now != self.w.active {
                select = Some(now);
            }
            // A new tab.
            if toolbar::icon_button(ui, Glyph::Add, "+", t!("new-tab-tip"), true, false, true, toolbar::SMALL_BUTTON).clicked() {
                new = true;
            }
            // On the right: a new pane, and the layout.
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let layout = self.w.tabs.get(self.w.active).map(|t| t.layout).unwrap_or_default();
                let tip = t!("layout-tip", name = layout.name());
                let resp = toolbar::icon_button(ui, layout.glyph(), "", &tip, true, false, true, toolbar::BUTTON);
                if resp.clicked() {
                    self.next_layout();
                }
                let resp = toolbar::icon_button(ui, Glyph::PaneSplit, "", t!("new-pane-tip"), true, false, true, toolbar::BUTTON);
                if resp.clicked() {
                    self.split();
                }
            });
        });
        if let Some(i) = select {
            self.w.active = i;
            self.w.refocus = true;
        }
        if let Some(i) = close {
            self.close_tab(i, false);
        }
        if new {
            let here = self.here();
            self.new_tab(here);
        }
    }

    /// The menus, written once: drawn as the menu bar, or shown on the panel by Rivet Shell's
    /// app menu (rivet-menu).
    pub(crate) fn menus(&mut self, m: &mut rivet_menu::Menus, ctx: &egui::Context) {
        let has_sel = self.focused().and_then(view::selection_text).is_some();
        m.menu(t!("menu-file"), |m| {
            if m.item(crate::keys::NEW_TAB.words(), &self.s.keys.shown(&crate::keys::NEW_TAB), true) {
                let h = self.here();
                self.new_tab(h);
            }
            if m.item(crate::keys::NEW_PANE.words(), &self.s.keys.shown(&crate::keys::NEW_PANE), true) {
                self.split();
            }
            if m.item(crate::keys::NEW_WINDOW.words(), &self.s.keys.shown(&crate::keys::NEW_WINDOW), true) {
                self.new_window();
            }
            m.separator();
            self.move_menu(m);
            m.separator();
            if m.item(crate::keys::CLOSE_PANE.words(), &self.s.keys.shown(&crate::keys::CLOSE_PANE), true) {
                let f = self.w.tabs.get(self.w.active).map(|t| t.focus).unwrap_or(0);
                self.close_pane(self.w.active, f, false);
            }
            if m.item(crate::keys::CLOSE_TAB.words(), &self.s.keys.shown(&crate::keys::CLOSE_TAB), true) {
                self.close_tab(self.w.active, false);
            }
            if m.item(crate::keys::CLOSE_WINDOW.words(), &self.s.keys.shown(&crate::keys::CLOSE_WINDOW), true) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            m.separator();
            if m.item(crate::keys::QUIT.words(), &self.s.keys.shown(&crate::keys::QUIT), true) {
                self.quit(false);
            }
        });
        m.menu(t!("menu-edit"), |m| {
            if m.item(crate::keys::COPY.words(), &self.s.keys.shown(&crate::keys::COPY), has_sel) {
                self.copy();
            }
            if m.item(crate::keys::PASTE.words(), &self.s.keys.shown(&crate::keys::PASTE), true) {
                self.paste();
            }
            if m.item(crate::keys::SELECT_ALL.words(), &self.s.keys.shown(&crate::keys::SELECT_ALL), true) {
                self.select_all();
            }
            m.separator();
            if m.item(t!("menu-find"), &self.s.keys.shown(&crate::keys::FIND), true) {
                self.open_find();
            }
            if m.item(crate::keys::CLEAR_SCROLLBACK.words(), &self.s.keys.shown(&crate::keys::CLEAR_SCROLLBACK), true) {
                self.clear_scrollback();
            }
            m.separator();
            if m.item(crate::keys::PREFERENCES.words(), &self.s.keys.shown(&crate::keys::PREFERENCES), true) {
                self.w.prefs_open = true;
            }
        });
        m.menu(t!("menu-view"), |m| {
            if m.item(crate::keys::NEXT_LAYOUT.words(), &self.s.keys.shown(&crate::keys::NEXT_LAYOUT), true) {
                self.next_layout();
            }
            m.menu(t!("menu-layout"), |m| {
                for l in Layout::ALL {
                    if m.item(l.name(), "", true) {
                        self.set_layout(l);
                    }
                }
            });
            if m.check(crate::keys::ZOOM_PANE.words(), &self.s.keys.shown(&crate::keys::ZOOM_PANE), self.w.tabs.get(self.w.active).is_some_and(|t| t.layout == Layout::One)) {
                self.toggle_zoom();
            }
            if m.item(crate::keys::NEXT_PANE.words(), &self.s.keys.shown(&crate::keys::NEXT_PANE), true) {
                self.focus_pane(1);
            }
            if m.item(crate::keys::NEXT_TAB.words(), &self.s.keys.shown(&crate::keys::NEXT_TAB), self.w.tabs.len() > 1) {
                self.go_tab(1);
            }
            m.separator();
            if m.item(crate::keys::BIGGER.words(), &self.s.keys.shown(&crate::keys::BIGGER), true) {
                self.zoom += 1.0;
            }
            if m.item(crate::keys::SMALLER.words(), &self.s.keys.shown(&crate::keys::SMALLER), true) {
                self.zoom -= 1.0;
            }
            if m.item(t!("menu-usual-size"), &self.s.keys.shown(&crate::keys::USUAL_SIZE), self.zoom != 0.0) {
                self.zoom = 0.0;
            }
            m.separator();
            if m.item(crate::keys::COLOR_THEME.words(), "", true) {
                self.open_quick(quick::QuickKind::Themes);
            }
            // The menu bar can't be turned back on from the panel, so only the window's own has it.
            if !m.recording() && m.item(if self.s.show_menubar { t!("menu-hide-menu-bar") } else { t!("menu-show-menu-bar") }, &self.s.keys.shown(&crate::keys::MENU_BAR), true) {
                self.s.show_menubar = !self.s.show_menubar;
                self.s.save();
            }
            if m.item(crate::keys::FULL_SCREEN.words(), &self.s.keys.shown(&crate::keys::FULL_SCREEN), true) {
                let full = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!full));
            }
        });
        m.menu(t!("menu-help"), |m| {
            if m.item(crate::keys::ALL_COMMANDS.words(), &self.s.keys.shown(&crate::keys::ALL_COMMANDS), true) {
                self.open_quick(quick::QuickKind::Commands);
            }
            if m.item(crate::keys::KEYBOARD_SHORTCUTS.words(), &self.s.keys.shown(&crate::keys::KEYBOARD_SHORTCUTS), true) {
                self.w.prefs_page = prefs::Page::Keyboard;
                self.w.prefs_open = true;
            }
            if m.item(t!("menu-about"), "", true) {
                self.w.prefs_page = prefs::Page::About;
                self.w.prefs_open = true;
            }
        });
    }

    /// Detach Pane and Move Pane To, for the File menu and a pane's own menu.
    fn move_menu(&mut self, m: &mut rivet_menu::Menus) {
        let others = self.window_names();
        if m.item(t!("menu-detach-pane"), "", self.w.panes() > 1) {
            self.send_pane(Dest::NewWindow);
        }
        if !others.is_empty() {
            m.menu(t!("menu-move-pane-to"), |m| {
                for (vp, name) in others {
                    if m.item(&name, "", true) {
                        self.send_pane(Dest::Window(vp));
                    }
                }
            });
        }
    }

    /// The panes of the open tab, each a rounded card in the terminal's colours.
    fn panes(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let v = ui.visuals().clone();
        let colors = self.term_colors(&v);
        // Retro is hard-edged: panes take the 4 px corner, as buttons do.
        let card = panes::radius(&ctx);
        let style = rivet_term::Style { font: self.font(), colors, cursor: self.s.cursor, padding: self.s.padding, bold_is_bright: self.s.bold_is_bright, visual_bell: self.s.visual_bell, radius: card as f32 };
        let area = ui.max_rect();
        let Some(t) = self.w.tabs.get(self.w.active) else { return };
        let rects = t.layout.rects(area, t.panes.len(), t.focus, panes::GAP);
        let focus = t.focus;
        let many = t.panes.len() > 1;
        // A pane can be dragged by its grip when there's somewhere for it to go.
        let grips = self.can_send_pane();
        let hover = ctx.input(|i| i.pointer.hover_pos());
        let mut held: Option<(usize, egui::Response)> = None;
        let shown: Vec<(usize, Rect)> = rects.iter().enumerate().filter_map(|(i, r)| r.map(|r| (i, r))).collect();
        let accent = self.accent();
        let mut clicked = None;
        let mut open_url = None;
        let mut menu: Option<(egui::Response, usize)> = None;
        let mut copied_on_select = None;
        // The focused pane has the keyboard whenever nothing else wants it (a field, a dialog,
        // Preferences).
        let idle = self.w.quick.is_none() && self.w.prompt.is_none() && ctx.memory(|m| m.focused().is_none());
        let refocus = (std::mem::take(&mut self.w.refocus) || idle) && !self.w.prefs_open;
        // Retro: each pane is a card with an ink outline and a hard shadow, the focused one's
        // outline in the accent, and none dimmed.
        let retro = rivet_look::style::retro(&ctx);
        let t = &mut self.w.tabs[self.w.active];
        for (i, (p, r)) in t.panes.iter_mut().zip(rects).enumerate() {
            let Some(r) = r else { continue };
            let id = egui::Id::unique(("rivet-term-pane", p.id));
            if refocus && i == focus {
                ctx.memory_mut(|m| m.request_focus(id));
            }
            if retro {
                ui.painter().rect_filled(r.translate(Vec2::splat(4.0)), card, retro_ink(&v));
            }
            let out = view::show(ui, id, r, &mut p.session, &style);
            if out.clicked {
                clicked = Some(i);
            }
            if out.open_url.is_some() {
                open_url = out.open_url;
            }
            if let Some(resp) = out.response {
                let name = if many { t!("pane-name", number = i + 1, total = shown.len()) } else { t!("term-fallback").to_string() };
                resp.clone().role(Role::Terminal, name).selected(many && i == focus);
                if resp.drag_stopped() {
                    copied_on_select = view::selection_text(&p.session);
                }
                menu = menu.or(Some((resp, i)).filter(|(r, _)| r.secondary_clicked() || egui::Popup::is_id_open(&ctx, egui::Popup::default_response_id(r))));
            }
            // With several panes, the focused one has a quiet accent edge; the others are dimmed.
            panes::edge(ui.painter(), r, &v, accent, retro, i == focus, many);
            if p.session.exited {
                ui.painter().text(r.center_bottom() - Vec2::new(0.0, 14.0), Align2::CENTER_BOTTOM, t!("program-ended"), fonts::ui_font(12.0), v.weak_text_color());
            }
            // The grip: a small bar at the top middle, shown while the pointer is on the pane.
            if grips {
                let g = Rect::from_center_size(r.center_top() + Vec2::new(0.0, 7.0), Vec2::new(48.0, 14.0));
                // Not a Tab stop: the keyboard moves panes with Ctrl+Alt+Shift+. and , instead.
                let resp = ui.interact(g, egui::Id::unique(("rivet-term-grip", p.id)), Sense::DRAG);
                let dragging = resp.dragged();
                if dragging || hover.is_some_and(|h| r.contains(h)) {
                    let strong = resp.hovered() || dragging;
                    let bar = Rect::from_center_size(g.center(), Vec2::new(if strong { 32.0 } else { 26.0 }, 4.0));
                    ui.painter().rect_filled(
                        bar,
                        r_xs(),
                        if strong {
                            accent
                        } else if retro {
                            v.weak_text_color()
                        } else {
                            v.weak_text_color().gamma_multiply(0.7)
                        },
                    );
                }
                if resp.hovered() && !dragging {
                    ctx.set_cursor_icon(egui::CursorIcon::Grab);
                }
                let resp = resp.role(Role::Button, t!("move-pane")).on_hover_text(t!("move-pane-tip"));
                if resp.dragged() || resp.drag_stopped() {
                    held = Some((i, resp));
                }
            }
        }
        if let Some((i, resp)) = held {
            self.drag_pane(ui, i, &resp, &shown);
        }
        if let Some(i) = clicked
            && let Some(t) = self.w.tabs.get_mut(self.w.active)
        {
            t.focus = i;
        }
        if let Some(url) = open_url
            && self.shot.is_none()
        {
            let _ = rivet_xdg::launch::open_url(&url);
        }
        if let Some(text) = copied_on_select.filter(|_| self.s.copy_on_select && self.shot.is_none()) {
            ctx.copy_text(text);
        }
        if let Some((resp, i)) = menu {
            if let Some(t) = self.w.tabs.get_mut(self.w.active) {
                t.focus = i;
            }
            self.pane_menu(&resp);
        }
    }

    /// A pane dragged by its grip: a card follows the pointer, the pane under it is marked, and
    /// on release the two swap. Let go outside the window, it moves to the window there.
    fn drag_pane(&mut self, ui: &egui::Ui, i: usize, resp: &egui::Response, shown: &[(usize, Rect)]) {
        let ctx = ui.ctx().clone();
        let v = ui.visuals().clone();
        let accent = self.accent();
        let Some(pos) = ctx.input(|inp| inp.pointer.interact_pos().or(inp.pointer.latest_pos())) else { return };
        let inside = ctx.content_rect().contains(pos);
        let under = shown.iter().find(|(j, r)| *j != i && r.contains(pos)).map(|x| x.0);
        if resp.dragged() {
            ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
            let retro = rivet_look::style::retro(&ctx);
            if let Some(j) = under.and_then(|j| shown.iter().find(|x| x.0 == j)) {
                if !retro {
                    ui.painter().rect_filled(j.1, r_lg(), accent.gamma_multiply(0.12));
                }
                ui.painter().rect_stroke(j.1, if retro { r_button() } else { r_lg() }, Stroke::new(2.0, accent), egui::StrokeKind::Inside);
            }
            let label = self.w.tabs.get(self.w.active).and_then(|t| t.panes.get(i)).map(|p| self.pane_label(p)).unwrap_or_else(|| t!("term-fallback").into());
            let card = Rect::from_center_size(pos + Vec2::new(0.0, 34.0), Vec2::new(180.0, 52.0));
            let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::unique(("rivet-term-pane-drag", self.w.vp))));
            if retro {
                // Retro: a solid card outlined in ink, with a hard shadow.
                p.rect_filled(card.translate(Vec2::splat(4.0)), r_button(), retro_ink(&v));
                p.rect(card, r_button(), v.extreme_bg_color, Stroke::new(1.5, rivet_look::theme::retro_frame(&v)), egui::StrokeKind::Inside);
            } else {
                let shadow = egui::epaint::Shadow { offset: [0, 5], blur: 16, spread: 0, color: Color32::from_black_alpha(70) };
                p.add(shadow.as_shape(card, r_md()));
                p.rect_filled(card, r_md(), v.extreme_bg_color);
                p.rect_stroke(card, r_md(), Stroke::new(1.5, accent), egui::StrokeKind::Inside);
            }
            p.text(card.center(), Align2::CENTER_CENTER, label, fonts::ui_font(13.0), v.strong_text_color());
            ctx.request_repaint();
            return;
        }
        // Let go.
        let Some(t) = self.w.tabs.get_mut(self.w.active) else { return };
        let Some(id) = t.panes.get(i).map(|p| p.id) else { return };
        if !inside {
            self.flight = Some(Flight { from: self.w.vp, pane: id, whole_tab: false, at: ctx.input(|inp| inp.time), size: self.win_size() });
            ctx.request_repaint();
        } else if let Some(j) = under {
            t.panes.swap(i, j);
            t.focus = j;
            self.w.refocus = true;
        }
    }

    /// The right-click menu on a pane.
    fn pane_menu(&mut self, resp: &egui::Response) {
        let has_sel = self.focused().and_then(view::selection_text).is_some();
        rivet_menu::context(resp, |m| {
            if m.item(crate::keys::COPY.words(), &self.s.keys.shown(&crate::keys::COPY), has_sel) {
                self.copy();
            }
            if m.item(crate::keys::PASTE.words(), &self.s.keys.shown(&crate::keys::PASTE), true) {
                self.paste();
            }
            if m.item(crate::keys::SELECT_ALL.words(), &self.s.keys.shown(&crate::keys::SELECT_ALL), true) {
                self.select_all();
            }
            m.separator();
            if m.item(t!("menu-find"), &self.s.keys.shown(&crate::keys::FIND), true) {
                self.open_find();
            }
            if m.item(crate::keys::CLEAR_SCROLLBACK.words(), &self.s.keys.shown(&crate::keys::CLEAR_SCROLLBACK), true) {
                self.clear_scrollback();
            }
            m.separator();
            if m.item(crate::keys::NEW_PANE.words(), &self.s.keys.shown(&crate::keys::NEW_PANE), true) {
                self.split();
            }
            if m.item(crate::keys::NEW_TAB.words(), &self.s.keys.shown(&crate::keys::NEW_TAB), true) {
                let h = self.here();
                self.new_tab(h);
            }
            if m.item(crate::keys::NEXT_LAYOUT.words(), &self.s.keys.shown(&crate::keys::NEXT_LAYOUT), true) {
                self.next_layout();
            }
            m.separator();
            self.move_menu(m);
            m.separator();
            if m.item(crate::keys::CLOSE_PANE.words(), &self.s.keys.shown(&crate::keys::CLOSE_PANE), true) {
                let f = self.w.tabs.get(self.w.active).map(|t| t.focus).unwrap_or(0);
                self.close_pane(self.w.active, f, false);
            }
        });
    }

    /// The right-click menu on a tab.
    fn tab_menu(&mut self, resp: &egui::Response, tab: usize) {
        rivet_menu::context(resp, |m| {
            if m.item(t!("menu-detach-tab"), "", self.w.tabs.len() > 1) {
                self.send_tab(tab, Dest::NewWindow);
            }
            let others = self.window_names();
            if !others.is_empty() {
                m.menu(t!("menu-move-tab-to"), |m| {
                    for (vp, name) in others {
                        if m.item(&name, "", true) {
                            self.send_tab(tab, Dest::Window(vp));
                        }
                    }
                });
            }
            m.separator();
            if m.item(crate::keys::CLOSE_TAB.words(), &self.s.keys.shown(&crate::keys::CLOSE_TAB), true) {
                self.close_tab(tab, false);
            }
        });
    }

    /// The find bar, over the top right of the focused pane.
    fn find_bar(&mut self, ctx: &egui::Context, area: Rect) {
        let Some(mut f) = self.w.find.take() else { return };
        let mut close = false;
        let mut step: Option<bool> = None;
        egui::Area::new(egui::Id::unique(("rivet-term-find", self.w.vp))).order(rivet_look::windows::OVER_CONTENT).fixed_pos(Pos2::new(area.right() - 372.0, area.top() + 10.0)).show(ctx, |ui| {
            dialog::frame(ctx).inner_margin(egui::Margin::symmetric(8, 6)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    let shift = ui.input(|i| i.modifiers.shift);
                    let out = SearchBox::new(&mut f.query, ("rivet-term-find-field", self.w.vp), t!("find-hint")).width(240.0).focus(std::mem::take(&mut f.focus)).results(true, false).show(ui);
                    if out.changed {
                        f.last = None;
                        step = Some(true);
                    }
                    match out.key {
                        Some(SearchKey::Enter) => step = Some(!shift),
                        Some(SearchKey::Up) => step = Some(true),
                        Some(SearchKey::Down) => step = Some(false),
                        Some(SearchKey::Close) => close = true,
                        _ => {}
                    }
                    if matches!(out.key, Some(SearchKey::Enter | SearchKey::Up | SearchKey::Down)) {
                        out.response.request_focus();
                    }
                    if f.missed {
                        ui.label(egui::RichText::new(t!("find-none")).small().color(rivet_look::theme::status(ui.ctx()).danger)).announce();
                    }
                    let small = toolbar::SMALL_BUTTON;
                    if toolbar::icon_button(ui, Glyph::Up, "↑", t!("find-older-tip"), true, false, true, small).clicked() {
                        step = Some(true);
                    }
                    if toolbar::icon_button(ui, Glyph::Down, "↓", t!("find-newer-tip"), true, false, true, small).clicked() {
                        step = Some(false);
                    }
                    if toolbar::icon_button(ui, Glyph::Close, "×", t!("find-close-tip"), true, false, true, small).clicked() {
                        close = true;
                    }
                });
            });
        });
        if close {
            if let Some(s) = self.focused() {
                view::clear_selection(s);
            }
            self.w.refocus = true;
            return;
        }
        self.w.find = Some(f);
        if let Some(back) = step {
            self.find_step(back);
        }
    }

    fn prompts(&mut self, ctx: &egui::Context) {
        let Some(p) = self.w.prompt.clone() else { return };
        let (title, sub, yes) = match &p {
            Prompt::ClosePane { what, .. } => (t!("close-pane-title", what = what.as_str()), t!("close-pane-line"), crate::keys::CLOSE_PANE.words()),
            Prompt::CloseTab { what, .. } => (t!("close-tab-title", what = what.as_str()), t!("close-tab-line"), crate::keys::CLOSE_TAB.words()),
            Prompt::CloseWindow { what } => (t!("close-window-title", what = what.as_str()), t!("close-window-line"), crate::keys::CLOSE_WINDOW.words()),
            Prompt::Quit { what } if self.others.is_empty() => (t!("quit-title", what = what.as_str()), t!("quit-line"), crate::keys::QUIT.words()),
            Prompt::Quit { what } => (t!("quit-title", what = what.as_str()), t!("quit-line-all"), crate::keys::QUIT.words()),
        };
        let q = dialog::Question::danger(&title, yes).line(sub).letters();
        let answer = dialog::confirm(ctx, ("rivet-term-prompt", self.w.vp), &q).map(|a| a == dialog::Answer::Yes);
        match answer {
            Some(true) => {
                self.w.prompt = None;
                match p {
                    Prompt::ClosePane { tab, pane, .. } => self.close_pane(tab, pane, true),
                    Prompt::CloseTab { tab, .. } => self.close_tab(tab, true),
                    Prompt::CloseWindow { .. } => {
                        self.w.allow_close = true;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    Prompt::Quit { .. } => self.quit(true),
                }
            }
            Some(false) => {
                self.w.prompt = None;
                self.w.refocus = true;
            }
            None => {}
        }
    }

    /// Draw the window in `self.w`, in the viewport being drawn.
    fn window(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        // The menus on the panel are the window focused last; what's chosen there runs in it.
        if ctx.input(|i| i.viewport().focused == Some(true)) {
            self.menu_vp = Some(self.w.vp);
        }
        if self.menu_vp.is_none_or(|v| v == self.w.vp) {
            let appmenu = self.appmenu.clone();
            appmenu.frame(&ctx, |m| self.menus(m, &ctx));
        }
        let now = ctx.input(|i| i.time);
        // What the programs said: titles, bells, the clipboard, ending.
        let v = ctx.global_style().visuals.clone();
        let colors = self.term_colors(&v);
        let mut ended: Vec<(usize, usize)> = Vec::new();
        let mut clip: Option<String> = None;
        let vp = self.w.vp;
        for (ti, t) in self.w.tabs.iter_mut().enumerate() {
            for (pi, p) in t.panes.iter_mut().enumerate() {
                p.session.show_in(vp);
                for n in p.session.poll(now, &colors) {
                    match n {
                        Notice::Exited => ended.push((ti, pi)),
                        Notice::Clipboard(text) => clip = Some(text),
                        Notice::Title(_) => self.w.labels_at = -10.0,
                        Notice::Bell => {}
                    }
                }
            }
        }
        if let Some(text) = clip.filter(|_| self.shot.is_none()) {
            ctx.copy_text(text);
        }
        // A program that ended takes its pane with it (the window, with the last one).
        for (ti, pi) in ended.into_iter().rev() {
            self.close_pane(ti, pi, true);
        }
        // Closing the window while something runs: ask first. The first window can't close
        // while others are open (that ends the program): it takes over another's tabs instead.
        let root = self.w.vp == egui::ViewportId::ROOT;
        if ctx.input(|i| i.viewport().close_requested()) && !self.quitting {
            let busy = self.w.tabs.iter().flat_map(|t| t.panes.iter()).find(|p| p.session.busy());
            if let (false, true, Some(p)) = (self.w.allow_close, self.s.confirm_close, busy) {
                let what = p.session.foreground().unwrap_or_else(|| t!("a-program").into());
                self.w.prompt = Some(if self.others.is_empty() { Prompt::Quit { what } } else { Prompt::CloseWindow { what } });
                if root {
                    ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                }
            } else {
                self.w.gone = true;
                if root && !self.others.is_empty() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                }
            }
        }
        self.shortcuts(&ctx);
        // Tab labels and the window title, now and then (they ask the system about each shell).
        if now - self.w.labels_at > 1.0 {
            self.w.labels_at = now;
            let labels: Vec<String> = self.w.tabs.iter().map(|t| self.tab_label(t)).collect();
            for (t, l) in self.w.tabs.iter_mut().zip(labels) {
                t.label = l;
            }
            if self.shot.is_none() {
                ctx.request_repaint_after(std::time::Duration::from_secs(1));
            }
        }
        let title = match self.w.tabs.get(self.w.active) {
            Some(t) if !t.label.is_empty() => format!("{} – Rivet Terminal", t.label),
            _ => "Rivet Terminal".into(),
        };
        if title != self.w.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.w.title = title;
        }
        // The window: menu bar (optional), the tab row, the panes.
        // With the menus on the panel (Rivet Shell's app menu), the window leaves its bar out.
        if self.appmenu.placement(self.s.show_menubar) == rivet_menu::Placement::Bar {
            let bar = egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin::symmetric(6, 2));
            egui::Panel::top("term-menubar").show_separator_line(false).frame(bar).show(ui, |ui| {
                egui::MenuBar::new().ui(ui, |ui| self.menus(&mut rivet_menu::Menus::draw(ui), &ctx));
            });
        }
        toolbar::panel("term-tabs", v.panel_fill).show(ui, |ui| self.toolbar(ui));
        let main = egui::Frame::new().fill(v.panel_fill).inner_margin(egui::Margin { left: 12, right: 12, top: 2, bottom: 12 });
        let mut area = Rect::NOTHING;
        egui::CentralPanel::default().frame(main).show(ui, |ui| {
            area = ui.max_rect();
            self.panes(ui);
        });
        // A short note (the layout changed, something went wrong).
        if self.w.note.toast(&ctx, &format!("rivet-term-note-{:?}", self.w.vp)).is_some_and(|l| l.fix == t!("sync-fix")) {
            self.w.prefs_open = true;
            self.w.prefs_page = prefs::Page::Cloud;
        }
        if let (Some(at), Some(shot)) = (self.find_at, &self.shot)
            && shot.frames() >= at
        {
            self.find_at = None;
            self.find_step(true);
        }
        // Files dropped on the window: their paths are typed into the focused pane, quoted.
        let dropped = rivet_kit::wldrop::show(&ctx, area, t!("drop-to-paste"), "");
        if !dropped.is_empty()
            && let Some(s) = self.focused()
        {
            let text: Vec<String> = dropped.iter().map(|p| shell_quote(&p.to_string_lossy())).collect();
            view::paste(s, &(text.join(" ") + " "));
            self.w.refocus = true;
        }
        self.find_bar(&ctx, area);
        self.quick_panel(&ctx);
        self.prompts(&ctx);
        if self.w.prefs_open {
            self.prefs_window(&ctx);
        }
    }

    /// A pane or tab let go outside its window: it goes to the window the pointer is over now,
    /// else to a new window. Windows can't see where the others are, so the one it landed on is
    /// the one that sees the pointer come in; some compositors say so only once the pointer
    /// moves again after the button is up, so this waits a moment for that.
    fn land(&mut self, ctx: &egui::Context) {
        let Some(f) = self.flight else { return };
        let now = ctx.input(|i| i.time);
        let target = std::iter::once(&self.w).chain(self.others.iter()).filter(|w| w.vp != f.from && !w.gone).map(|w| w.vp).find(|vp| ctx.input_for(*vp, |i| i.pointer.hover_pos().is_some()));
        // The window it came from still has the pointer until the compositor looks again.
        let source_has_it = ctx.input_for(f.from, |i| i.pointer.hover_pos().is_some());
        let wait = if source_has_it { 1.5 } else { 0.4 };
        let dest = match target {
            Some(vp) => Dest::Window(vp),
            None if now - f.at < wait => {
                ctx.request_repaint_after(std::time::Duration::from_millis(30));
                return;
            }
            None => Dest::NewWindow,
        };
        self.flight = None;
        // Nowhere else to go, and nothing would be left behind: it stays.
        let from_alone = std::iter::once(&self.w).chain(self.others.iter()).find(|w| w.vp == f.from).is_some_and(|w| if f.whole_tab { w.tabs.len() == 1 } else { w.panes() == 1 });
        if dest == Dest::NewWindow && from_alone {
            return;
        }
        if f.whole_tab {
            self.carry_tab(f.pane, dest, f.size);
        } else {
            self.carry_pane(f.pane, dest, f.size);
        }
    }
}

/// `word` as the shell reads it back: in single quotes, unless it's only safe characters.
fn shell_quote(word: &str) -> String {
    if !word.is_empty() && word.chars().all(|c| c.is_ascii_alphanumeric() || "/._-+,:@%=".contains(c)) {
        return word.to_string();
    }
    format!("'{}'", word.replace('\'', "'\\''"))
}

/// The program's windows, for eframe. Each window other than the first is a viewport of its
/// own, drawn in its own frame (so a busy window doesn't redraw the others), and all of them
/// share one [`TermApp`].
pub struct Windows(Arc<Mutex<TermApp>>);

impl Windows {
    pub fn new(mut app: TermApp) -> Windows {
        let ended = app.ended_rx.take();
        let shared = Arc::new(Mutex::new(app));
        if let Some(rx) = ended {
            let app = Arc::downgrade(&shared);
            let _ = std::thread::Builder::new().name("terminal exits".into()).spawn(move || {
                for () in rx {
                    let Some(app) = app.upgrade() else { break };
                    lock(&app).reap();
                }
            });
        }
        Windows(shared)
    }
}

/// Only eframe's thread draws, one window at a time, so the lock is never contended.
fn lock(m: &Mutex<TermApp>) -> std::sync::MutexGuard<'_, TermApp> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl eframe::App for Windows {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        let app = lock(&self.0);
        if let Some(shot) = &app.shot {
            // Pictures show the window as when it's in use (in front, the cursor solid).
            raw.focused = true;
            rivet_kit::scripted_click("RIVET_TERM", shot.frames(), raw);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let shared = self.0.clone();
        let mut app = lock(&self.0);
        // Files dragged in from other apps: the toolkit only reports them on X11, so listen on
        // Wayland too.
        if !app.drops_started && app.shot.is_none() {
            app.drops_started = true;
            rivet_kit::wldrop::start_for(frame, ui.ctx());
        }
        app.root_frame(ui, &shared);
    }
}

impl TermApp {
    /// A frame of the first window. It also keeps the other windows open: a window whose
    /// viewport isn't shown here closes.
    fn root_frame(&mut self, ui: &mut egui::Ui, shared: &Arc<Mutex<TermApp>>) {
        let ctx = ui.ctx().clone();
        // Settings changed on another computer: read them again.
        if self.sync.as_ref().is_some_and(|s| s.changed()) {
            self.s = Settings::load();
        }
        // Settings sync failed: a note says so once, and goes when a pass works again. A server
        // out of reach is left to the Burrow Bubble page in Preferences.
        let error = self.sync.as_ref().and_then(|s| s.status()).and_then(|s| s.error).filter(|e| !burrow_bubble_client::status::unreachable(e));
        if error.is_some() != self.sync_failing {
            self.sync_failing = error.is_some();
            match error {
                Some(e) => self.w.note.say(&ctx, status::Line::problem(t!("sync-failed"), e, t!("sync-fix")).about("Burrow Bubble").slot("sync")), // check-app: allow
                None => self.w.note.clear("Burrow Bubble"),
            }
        }
        let c = self.choice();
        // The terminal font is the monospace family; the interface follows the desktop.
        self.look.set_fonts(&ctx, "", "", &self.s.font);
        self.look.set_style(self.s.look.style);
        self.look.frame(&ctx, &c, self.shot.is_none());
        let kit = self.s.builtin_icons.then(|| {
            let v = ctx.global_style().visuals.clone();
            rivet_look::builtin_icons::BuiltinColors { accent: self.look.accent(&c), bg: v.extreme_bg_color, fg: v.text_color(), dark: v.dark_mode }
        });
        self.icons.set_builtin(kit);
        // Windows asked for by later launches of the program.
        // Windows asked for by later launches of the program, and what its tools ask.
        let asked: Vec<crate::instance::Asked> = self.inbox.as_ref().map(|rx| rx.try_iter().collect()).unwrap_or_default();
        for a in asked {
            if a.msg.get("ask").is_some() {
                let _ = a.reply.send(self.answer(&a.msg));
            } else {
                self.open_window(crate::instance::decode(&a.msg), Vec::new(), Vec2::new(960.0, 620.0));
            }
        }
        self.others.append(&mut self.pending);
        rivet_look::crash::show_unseen(ui.ctx(), &crate::CRASH);
        self.window(ui);
        // Screenshots draw every window inside the first, right away.
        let embed = ctx.embed_viewports();
        for k in 0..self.others.len() {
            let (vp, builder) = (self.others[k].vp, self.others[k].builder.clone());
            if embed {
                std::mem::swap(&mut self.w, &mut self.others[k]);
                ctx.show_viewport_immediate(vp, builder, |ui, _| self.window(ui));
                std::mem::swap(&mut self.w, &mut self.others[k]);
            } else {
                let shared = shared.clone();
                ctx.show_viewport_deferred(vp, builder, move |ui, _| lock(&shared).child_frame(ui, vp));
            }
        }
        self.settle(&ctx);
        if let Some(shot) = self.shot.as_mut() {
            shot.step(&ctx);
        }
    }

    /// A frame of another window.
    fn child_frame(&mut self, ui: &mut egui::Ui, vp: egui::ViewportId) {
        let Some(k) = self.others.iter().position(|w| w.vp == vp) else { return };
        std::mem::swap(&mut self.w, &mut self.others[k]);
        self.window(ui);
        std::mem::swap(&mut self.w, &mut self.others[k]);
        self.settle(&ui.ctx().clone());
    }

    /// Take out the panes whose program ended, from a thread of its own. A window that's covered
    /// or on another workspace gets no frames, so waiting for its next one kept the program's
    /// screen and scrollback (and the window) until it was shown again. A window left empty is
    /// let go of by the first window's next frame; when none is left, the program ends here.
    fn reap(&mut self) {
        let mut gone = self.w.reap();
        for w in &mut self.others {
            gone += w.reap();
        }
        if gone == 0 {
            return;
        }
        if self.w.gone && self.others.iter().all(|w| w.gone) {
            std::process::exit(0);
        }
        self.others.retain(|w| !w.gone);
        for vp in std::iter::once(&self.w).chain(self.others.iter()).map(|w| w.vp) {
            self.ctx.request_repaint_of(vp);
        }
    }

    /// After any window's frame: land what was dragged out, drop windows that closed, and when
    /// the first window closed while others are open, it takes over one of theirs.
    fn settle(&mut self, ctx: &egui::Context) {
        self.land(ctx);
        let before = self.others.len();
        self.others.retain(|w| !w.gone);
        if self.quitting {
            self.others.clear();
        }
        if self.others.len() != before {
            // The first window's frame stops showing them, which closes them.
            ctx.request_repaint_of(egui::ViewportId::ROOT);
        }
        if self.w.gone && !self.quitting {
            if self.others.is_empty() {
                self.w.allow_close = true;
                ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::Close);
            } else {
                let next = self.others.remove(0);
                let size = ctx.input_for(next.vp, |i| i.viewport().inner_rect.map(|r| r.size()));
                self.w = Win { vp: egui::ViewportId::ROOT, builder: self.w.builder.clone(), title: String::new(), refocus: true, ..next };
                if let Some(size) = size {
                    ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::InnerSize(size));
                }
            }
            ctx.request_repaint_of(egui::ViewportId::ROOT);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pane(id: u64) -> Pane {
        let spawn = Spawn { program: Some(("sleep".into(), vec!["5".into()])), ..Default::default() };
        Pane { id, session: Session::spawn(&spawn, Size { cols: 80, lines: 24, cell_w: 8, cell_h: 16 }, None).unwrap() }
    }

    #[test]
    fn taking_panes_and_tabs_out_of_a_window() {
        let mut w = Win::new(egui::ViewportId::ROOT, egui::ViewportBuilder::default(), Start::default());
        w.tabs.push(TermTab { panes: vec![pane(1), pane(2), pane(3)], focus: 2, layout: Layout::Tall, label: String::new() });
        w.tabs.push(TermTab { panes: vec![pane(4)], focus: 0, layout: Layout::Tall, label: String::new() });
        w.active = 1;
        assert_eq!(w.find_pane(3), Some((0, 2)));
        // The focused pane goes: focus steps back to a pane that's there.
        assert_eq!(w.remove_pane(0, 2).map(|p| p.id), Some(3));
        assert_eq!(w.tabs[0].focus, 1);
        // A tab's last pane goes: the tab goes, and the open tab is still the same one.
        assert_eq!(w.remove_pane(1, 0).map(|p| p.id), Some(4));
        assert_eq!((w.tabs.len(), w.active, w.gone), (1, 0, false));
        assert_eq!(w.panes(), 2);
        // The last tab goes: the window is done.
        assert_eq!(w.remove_tab(0).map(|t| t.panes.len()), Some(2));
        assert!(w.gone && w.allow_close);
    }

    use egui::{Key, Modifiers};

    fn key_event(key: Key, physical: Option<Key>) -> egui::Event {
        egui::Event::Key { key, physical_key: physical, pressed: true, repeat: false, modifiers: Modifiers::CTRL | Modifiers::SHIFT }
    }

    fn pressed(events: &mut Vec<egui::Event>) -> Vec<&'static str> {
        rivet_look::keys::Keymap::new(crate::keys::ALL).take_from(events, Modifiers::NONE, |_| true)
    }

    #[test]
    fn typed_letter_wins_over_key_place() {
        // AZERTY: A sits where Q is on QWERTY. Ctrl+Shift+A is Select All,
        // not Close Window (Q), which matches by place.
        let mut events = vec![key_event(Key::A, Some(Key::Q))];
        assert_eq!(pressed(&mut events), vec!["select_all"]);
        assert!(events.is_empty());
    }

    #[test]
    fn key_place_is_the_fallback_for_non_latin_layouts() {
        // A layout whose typed key matches no shortcut (egui reports the
        // position's letter only as physical_key there) still gets the
        // shortcut by place.
        let mut events = vec![key_event(Key::Num0, Some(Key::T))];
        assert_eq!(pressed(&mut events), vec!["new_tab"]);
        assert!(events.is_empty());
    }

    #[test]
    fn latin_letter_that_is_no_shortcut_does_not_fall_back_to_place() {
        // QWERTZ: Y sits where Z is on QWERTY. Ctrl+Shift+Y is no
        // shortcut, so it must not zoom the pane (Ctrl+Shift+Z) by place.
        let mut events = vec![key_event(Key::Y, Some(Key::Z))];
        assert!(pressed(&mut events).is_empty());
        assert_eq!(events.len(), 1);
    }

    #[test]
    fn panes_whose_program_ended_are_taken_out_without_a_frame() {
        let ends = |id| {
            let spawn = Spawn { program: Some(("true".into(), Vec::new())), ..Default::default() };
            Pane { id, session: Session::spawn(&spawn, Size { cols: 80, lines: 24, cell_w: 8, cell_h: 16 }, None).unwrap() }
        };
        let mut w = Win::new(egui::ViewportId::ROOT, egui::ViewportBuilder::default(), Start::default());
        w.tabs.push(TermTab { panes: vec![pane(1), ends(2)], focus: 1, layout: Layout::Tall, label: String::new() });
        w.tabs.push(TermTab { panes: vec![ends(3)], focus: 0, layout: Layout::Tall, label: String::new() });
        w.active = 1;
        w.prompt = Some(Prompt::ClosePane { tab: 0, pane: 0, what: "sleep".into() });
        let (tx, rx) = std::sync::mpsc::channel();
        for p in w.tabs.iter().flat_map(|t| &t.panes) {
            let tx = tx.clone();
            p.session.on_exit(move || {
                let _ = tx.send(());
            });
        }
        // Nothing draws the window: the two ends arrive on the readers' threads.
        for _ in 0..2 {
            rx.recv_timeout(std::time::Duration::from_secs(10)).unwrap();
        }
        assert_eq!(w.reap(), 2);
        assert_eq!((w.tabs.len(), w.active, w.tabs[0].focus, w.gone), (1, 0, 0, false));
        assert_eq!(w.tabs[0].panes[0].id, 1);
        assert_eq!(w.prompt, None);
        assert_eq!(w.reap(), 0);
        // The last pane's program ends: the window is done.
        let mut w = Win::new(egui::ViewportId::ROOT, egui::ViewportBuilder::default(), Start::default());
        w.tabs.push(TermTab { panes: vec![ends(4)], focus: 0, layout: Layout::Tall, label: String::new() });
        let (tx, rx) = std::sync::mpsc::channel();
        w.tabs[0].panes[0].session.on_exit(move || {
            let _ = tx.send(());
        });
        rx.recv_timeout(std::time::Duration::from_secs(10)).unwrap();
        assert_eq!(w.reap(), 1);
        assert!(w.gone && w.allow_close);
    }

    /// Tab and Shift+Tab in a terminal that has the keyboard go to the program (fish's
    /// completion), and no focus ring or frame is drawn around the terminal.
    #[test]
    fn tab_in_the_terminal_is_typed_and_draws_no_frame_around_it() {
        let ctx = egui::Context::default();
        rivet_look::a11y::setup(&ctx, false);
        let typed = Arc::new(Mutex::new(Vec::<u8>::new()));
        let sink = typed.clone();
        let (mut session, _feed) = Session::remote(1000, Size { cols: 80, lines: 24, cell_w: 8, cell_h: 16 }, None, move |out| {
            if let rivet_term::Out::Input(b) = out {
                sink.lock().unwrap().extend(b);
            }
        });
        let style =
            rivet_term::Style { font: egui::FontId::monospace(13.0), colors: rivet_term::TermColors::from_theme(egui::Color32::BLACK, egui::Color32::WHITE, egui::Color32::LIGHT_BLUE), cursor: rivet_term::CursorStyle::Block, padding: 8.0, bold_is_bright: false, visual_bell: false, radius: 14.0 };
        let area = egui::Rect::from_min_max(egui::pos2(12.0, 48.0), egui::pos2(1088.0, 688.0));
        let at = area.center();
        let press = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
        let tab = |shift| egui::Event::Key { key: egui::Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: if shift { egui::Modifiers::SHIFT } else { egui::Modifiers::NONE } };
        let frames = [vec![], vec![egui::Event::PointerMoved(at)], vec![press(true)], vec![press(false)], vec![], vec![tab(false)], vec![], vec![], vec![tab(true)], vec![], vec![], vec![tab(false)], vec![], vec![]];
        for (n, events) in frames.into_iter().enumerate() {
            let raw = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1100.0, 700.0))), focused: true, events, ..Default::default() };
            let mut out = ctx.run_ui(raw, |ui| {
                rivet_term::view::show(ui, egui::Id::unique("term-tab-test"), area, &mut session, &style);
            });
            out.textures_delta.clear();
            assert_eq!(rivet_kit::access::frames_around(&out.shapes, area), Vec::<egui::Rect>::new(), "a frame around the terminal in frame {n}");
        }
        assert!(ctx.memory(|m| m.has_focus(egui::Id::unique("term-tab-test"))), "the terminal kept the keyboard");
        let typed = typed.lock().unwrap().clone();
        assert_eq!(typed.iter().filter(|b| **b == b'\t').count(), 2, "Tab went to the program: {typed:?}");
        assert!(typed.windows(3).any(|w| w == b"\x1b[Z"), "Shift+Tab went to the program: {typed:?}");
    }

    /// Preferences over a pane that has the keyboard: the pane keeps Esc for its program, so
    /// Preferences takes the keyboard while it's open, and Esc closes it and gives it back.
    #[test]
    fn esc_closes_preferences_while_a_pane_has_the_keyboard() {
        // A crash report not shown yet would open over the pane and take the keyboard.
        rivet_xdg::crash::NO_WRITE.store(true, std::sync::atomic::Ordering::Relaxed);
        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let dir = std::env::temp_dir().join(format!("rivet-term-prefs-{}", std::process::id()));
        let mut app = Windows::new(TermApp::new(&cc, Start::default(), Some(dir.join("unused.png")), None));
        let mut frame = eframe::Frame::_new_kittest();
        let mut step = |app: &mut Windows, events: Vec<egui::Event>| {
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1100.0, 700.0));
            let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), focused: true, events, ..Default::default() }, |ui| eframe::App::ui(app, ui, &mut frame));
            out.textures_delta.clear();
        };
        let esc = egui::Event::Key { key: Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE };
        for _ in 0..3 {
            step(&mut app, vec![]);
        }
        let pane = {
            let a = lock(&app.0);
            let t = &a.w.tabs[a.w.active];
            egui::Id::unique(("rivet-term-pane", t.panes[t.focus].id))
        };
        assert_eq!(ctx.memory(|m| m.focused()), Some(pane), "the pane has the keyboard");
        lock(&app.0).w.prefs_open = true;
        for _ in 0..3 {
            step(&mut app, vec![]);
        }
        assert_ne!(ctx.memory(|m| m.focused()), Some(pane), "Preferences has the keyboard while it's open");
        step(&mut app, vec![esc]);
        assert!(!lock(&app.0).w.prefs_open, "Esc closed Preferences");
        step(&mut app, vec![]);
        assert_eq!(ctx.memory(|m| m.focused()), Some(pane), "the pane has the keyboard again");
    }
}
