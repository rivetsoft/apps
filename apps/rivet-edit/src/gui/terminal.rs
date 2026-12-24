//! The terminal panel under the editor: several shells as tabs, started in the workspace folder,
//! drawn by rivet-term in the editor's code font and color theme. Hiding the panel keeps the
//! shells running. While a terminal has the keyboard, plain Ctrl and F-keys are the shell's;
//! `terminal_keeps` lists what stays Edit's.

use eframe::egui::{self, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::glyphs::Glyph;
use rivet_look::keys::{Chord, Code};
use rivet_look::theme::{r_button, retro_ink};
use rivet_look::{builtin_icons, fonts, palette, panes, toolbar};
use rivet_term::{CursorStyle, Notice, Session, Size, Spawn, TermColors, view};

use super::*;
use crate::keys;
use rivet_i18n::t;

/// The least height the panel can be dragged to.
const MIN_HEIGHT: f32 = 100.0;
/// The room always left for the editor above the panel.
const EDITOR_KEEPS: f32 = 140.0;
const SCROLLBACK: usize = 10_000;

/// Whether Edit takes these keys from a terminal that has the keyboard. Everything else goes to
/// the program in it.
pub(crate) fn terminal_keeps(id: &str, chord: &Chord) -> bool {
    if matches!(id, "toggle_terminal" | "new_terminal" | "terminal_copy" | "terminal_paste" | "next_tab" | "previous_tab" | "preferences" | "zoom_in" | "zoom_out" | "zoom_reset") {
        return true;
    }
    // Ctrl+Shift and a key, which a shell can't tell from Ctrl alone anyway.
    chord.ctrl && chord.shift && matches!(chord.code, Code::Key(_))
}

pub(crate) struct TermTab {
    pub id: u64,
    pub session: Session,
    /// The name on its tab: what's running in it.
    label: String,
}

impl TermTab {
    pub(crate) fn widget(&self) -> egui::Id {
        egui::Id::unique(("edit-terminal", self.id))
    }
}

#[derive(Default)]
pub(crate) struct Terminals {
    pub open: bool,
    pub tabs: Vec<TermTab>,
    pub active: usize,
    next: u64,
    /// Give the open terminal the keyboard when it's next drawn.
    focus: bool,
    /// A terminal was the last thing to have the keyboard: it gets it back when a dialog or
    /// list closes, and a menu's command still counts as coming from it.
    pub had_keyboard: bool,
    labels_at: f64,
}

/// What a screenshot shows in place of a shell, so no one's prompt or folders are in it.
const SAMPLE: &str = concat!(
    "\x1b[1;32msample\x1b[0m \x1b[34m~/sample\x1b[0m $ cargo test -q\r\n",
    "running 3 tests\r\n\x1b[32m...\x1b[0m\r\n",
    "test result: \x1b[32mok\x1b[0m. 3 passed; 0 failed; 0 ignored\r\n",
    "\x1b[1;32msample\x1b[0m \x1b[34m~/sample\x1b[0m $ git status --short\r\n",
    " \x1b[31mM\x1b[0m src/main.rs\r\n",
    "\x1b[1;32msample\x1b[0m \x1b[34m~/sample\x1b[0m $ ",
);

impl EditApp {
    /// Whether a terminal has the keyboard, or had it last (a menu or a list is open over it).
    pub(crate) fn terminal_has_keyboard(&self, ctx: &egui::Context) -> bool {
        self.term.open && !self.prefs_open && (self.term.had_keyboard || ctx.memory(|m| self.term.tabs.iter().any(|t| m.has_focus(t.widget()))))
    }

    /// Show the panel, move the keyboard to it, or hide it when it has the keyboard.
    pub(crate) fn toggle_terminal(&mut self, ctx: &egui::Context) {
        let hide = self.terminal_has_keyboard(ctx);
        self.show_terminal(ctx, !hide);
    }

    /// Show the panel with the keyboard in it (a terminal is started when there's none), or hide
    /// it: the View menu's and Quick Actions' check item.
    pub(crate) fn show_terminal(&mut self, ctx: &egui::Context, on: bool) {
        match (on, self.term.tabs.is_empty()) {
            (false, _) => self.hide_terminal(ctx),
            (true, true) => self.new_terminal(ctx, None),
            (true, false) => {
                self.term.open = true;
                self.term.focus = true;
                self.term.had_keyboard = true;
            }
        }
    }

    /// Hide the panel (its shells go on) and give the keyboard back to the editor.
    pub(crate) fn hide_terminal(&mut self, ctx: &egui::Context) {
        for t in &self.term.tabs {
            ctx.memory_mut(|m| m.surrender_focus(t.widget()));
        }
        self.term.open = false;
        self.term.focus = false;
        self.term.had_keyboard = false;
        if let Some(t) = self.tabs.get(self.active) {
            ctx.memory_mut(|m| m.request_focus(egui::Id::unique(("edit-body", t.path.clone()))));
        }
    }

    /// Where a new terminal starts: the workspace, else the open file's folder, else home.
    pub(crate) fn terminal_folder(&self) -> PathBuf {
        self.root.clone().or_else(|| self.tabs.get(self.active).and_then(|t| t.path.as_deref()).and_then(Path::parent).map(Path::to_path_buf)).unwrap_or_else(rivet_xdg::places::home)
    }

    /// A new terminal in `folder` (else [terminal_folder](Self::terminal_folder)), shown and
    /// given the keyboard.
    pub(crate) fn new_terminal(&mut self, ctx: &egui::Context, folder: Option<PathBuf>) {
        let size = Size { cols: 80, lines: 12, cell_w: 8, cell_h: 16 };
        let (session, label) = if self.shot.is_some() {
            let (session, mut feed) = Session::remote(SCROLLBACK, size, Some(ctx.clone()), |_| {});
            feed.feed(SAMPLE.as_bytes());
            (session, "bash".to_string())
        } else {
            let cwd = folder.unwrap_or_else(|| self.terminal_folder());
            let env = HashMap::from([("TERM_PROGRAM".to_string(), "rivet-edit".to_string())]);
            match Session::spawn(&Spawn { program: None, cwd: Some(cwd), env, scrollback: SCROLLBACK }, size, Some(ctx.clone())) {
                Ok(s) => (s, keys::TERMINAL.words().to_string()),
                Err(e) => {
                    self.note = Some((e, true));
                    return;
                }
            }
        };
        self.term.next += 1;
        self.term.tabs.push(TermTab { id: self.term.next, session, label });
        self.term.active = self.term.tabs.len() - 1;
        self.term.open = true;
        self.term.focus = true;
        self.term.had_keyboard = true;
        self.term.labels_at = 0.0;
    }

    /// Close a terminal, asking first while a program is running in it (unless `force`). The
    /// panel goes with the last one.
    pub(crate) fn close_terminal(&mut self, ctx: &egui::Context, id: u64, force: bool) {
        let Some(i) = self.term.tabs.iter().position(|t| t.id == id) else { return };
        if !force && self.term.tabs[i].session.busy() {
            self.prompt = Some(Prompt::CloseTerminal(id));
            return;
        }
        let had = self.terminal_has_keyboard(ctx);
        self.term.tabs.remove(i);
        if self.term.active > i || self.term.active >= self.term.tabs.len() {
            self.term.active = self.term.active.saturating_sub(1);
        }
        if self.term.tabs.is_empty() {
            if had {
                self.hide_terminal(ctx);
            }
            self.term.open = false;
        } else if had {
            self.term.focus = true;
        }
    }

    /// The program running in one of the terminals, when one is (more than a waiting shell).
    pub(crate) fn terminal_running(&self) -> Option<String> {
        let t = self.term.tabs.iter().find(|t| t.session.busy())?;
        Some(t.session.foreground().unwrap_or_else(|| t!("terminal-a-program").to_string()))
    }

    /// Go to the next or previous terminal.
    pub(crate) fn step_terminal(&mut self, back: bool) {
        let n = self.term.tabs.len();
        if n > 0 {
            self.term.active = (self.term.active + if back { n - 1 } else { 1 }) % n;
            self.term.focus = true;
        }
    }

    pub(crate) fn terminal_copy(&mut self, ctx: &egui::Context) {
        if let Some(text) = self.term.tabs.get(self.term.active).and_then(|t| view::selection_text(&t.session))
            && self.shot.is_none()
        {
            ctx.copy_text(text);
        }
    }

    pub(crate) fn terminal_paste(&mut self) {
        let Some(text) = self.clipboard_text().filter(|t| !t.is_empty()) else { return };
        if let Some(t) = self.term.tabs.get(self.term.active) {
            view::paste(&t.session, &text);
        }
    }

    fn terminal_colors(&self, v: &egui::Visuals) -> TermColors {
        match self.scheme() {
            Some(s) => TermColors::from_scheme(s),
            None => {
                let a = self.accent();
                let pal = self.palette().filter(|p| palette::follows(Some(p), self.s.look.follow_desktop_colors));
                let s = pal.as_ref().and_then(|p| p.secondary).unwrap_or_else(|| builtin_icons::derive_secondary(a));
                let third = pal.as_ref().and_then(|p| p.tertiary).unwrap_or_else(|| builtin_icons::derive_tertiary(a));
                TermColors::from_theme_trio(v.extreme_bg_color, v.text_color(), [a, s, third])
            }
        }
    }

    /// Each frame, shown or not: what the programs ask for, ones that ended, the tabs' names,
    /// and who has the keyboard.
    pub(crate) fn terminals_tick(&mut self, ctx: &egui::Context) {
        if self.term.tabs.is_empty() {
            self.term.had_keyboard = false;
            return;
        }
        let colors = self.terminal_colors(&ctx.global_style().visuals);
        let now = ctx.input(|i| i.time);
        let mut ended = Vec::new();
        for t in &mut self.term.tabs {
            for n in t.session.poll(now, &colors) {
                match n {
                    Notice::Exited => ended.push(t.id),
                    Notice::Clipboard(text) => ctx.copy_text(text),
                    Notice::Title(_) | Notice::Bell => {}
                }
            }
        }
        for id in ended {
            self.close_terminal(ctx, id, true);
        }
        if self.shot.is_none() && self.term.open && now - self.term.labels_at >= 1.0 {
            self.term.labels_at = now;
            for t in &mut self.term.tabs {
                t.label = t.session.foreground().unwrap_or_else(|| keys::TERMINAL.words().to_string());
            }
            ctx.request_repaint_after(std::time::Duration::from_secs(1));
        }
        // A dialog, list or Preferences over the window has the keyboard to itself.
        if self.quick.is_some() || self.prompt.is_some() || self.prefs_open {
            for t in &self.term.tabs {
                ctx.memory_mut(|m| m.surrender_focus(t.widget()));
            }
        } else if let Some(focused) = ctx.memory(|m| m.focused()) {
            self.term.had_keyboard = self.term.tabs.iter().any(|t| t.widget() == focused);
        } else if self.term.open && self.term.had_keyboard && !egui::Popup::is_any_open(ctx) {
            self.term.focus = true;
        }
    }

    /// The panel, under the editor and beside the sidebar.
    pub(crate) fn terminal_panel(&mut self, ui: &mut egui::Ui, side: bool) {
        if !self.term.open || self.term.tabs.is_empty() {
            return;
        }
        let ctx = ui.ctx().clone();
        let v = ui.visuals().clone();
        let retro = rivet_look::style::retro(&ctx);
        // Retro leaves room for the card's hard shadow.
        let bottom = match (self.s.show_statusbar, retro) {
            (false, _) => 12,
            (true, true) => 6,
            (true, false) => 0,
        };
        let frame = egui::Frame::new().fill(v.panel_fill).inner_margin(egui::Margin { left: if side { 0 } else { 12 }, right: 12, top: 4, bottom });
        let resize = ui.scope_id().with_salt(egui::IdSalt::new("edit-terminal")).with("__resize");
        let max = (ui.available_height() - EDITOR_KEEPS).max(MIN_HEIGHT);
        let shown = egui::Panel::bottom("edit-terminal").show_separator_line(false).frame(frame).resizable(true).default_size(self.s.terminal_height).size_range(MIN_HEIGHT..=max).show(ui, |ui| self.terminal_body(ui));
        // The height dragged to is kept for next time.
        if let Some(r) = ctx.read_response(resize).filter(|r| r.dragged() || r.drag_stopped()) {
            self.s.terminal_height = shown.response.rect.height().round();
            if r.drag_stopped() {
                self.s.save();
            }
        }
    }

    fn terminal_body(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let v = ui.visuals().clone();
        let accent = self.accent();
        let (mut close, mut new, mut hide) = (None, false, false);
        let tabs: Vec<rivet_look::tabs::Tab> = self.term.tabs.iter().map(|t| rivet_look::tabs::Tab { label: t.label.clone(), ..Default::default() }).collect();
        let new_tip = self.tip(keys::NEW_TERMINAL.words(), &keys::NEW_TERMINAL);
        let hide_tip = self.tip(t!("terminal-hide"), &keys::TERMINAL);
        ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 30.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let out = rivet_look::tabs::TabStrip::new("edit-terminal-tabs", v.selection.bg_fill).widths(110.0, 240.0).reserve(76.0).show(ui, &tabs, self.term.active);
            for e in &out.events {
                match *e {
                    rivet_look::tabs::TabEvent::Swap(a, b) => self.term.tabs.swap(a, b),
                    rivet_look::tabs::TabEvent::Close(i) => close = self.term.tabs.get(i).map(|t| t.id),
                    rivet_look::tabs::TabEvent::Select(_) => {
                        self.term.focus = true;
                        self.term.had_keyboard = true;
                    }
                    rivet_look::tabs::TabEvent::Keep(_) => {}
                }
            }
            self.term.active = out.active(self.term.active);
            new = toolbar::icon_button(ui, Glyph::Add, "+", &new_tip, true, false, true, toolbar::SMALL_BUTTON).clicked();
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                hide = toolbar::icon_button(ui, Glyph::Close, "×", &hide_tip, true, false, true, toolbar::SMALL_BUTTON).clicked();
            });
        });
        ui.add_space(4.0);
        let area = ui.available_rect_before_wrap();
        let card = panes::radius(&ctx);
        let colors = self.terminal_colors(&v);
        let font = egui::FontId::monospace(self.s.code_size * fonts::scale());
        let style = rivet_term::Style { font, colors, cursor: CursorStyle::Block, padding: 8.0, bold_is_bright: true, visual_bell: true, radius: card as f32 };
        let retro = rivet_look::style::retro(&ctx);
        if retro {
            ui.painter().rect_filled(area.translate(Vec2::splat(4.0)), r_button(), retro_ink(&v));
        }
        let mut menu = None;
        let mut url = None;
        let give = std::mem::take(&mut self.term.focus) && self.quick.is_none() && self.prompt.is_none() && !self.prefs_open;
        if let Some(t) = self.term.tabs.get_mut(self.term.active) {
            let id = t.widget();
            if give {
                ctx.memory_mut(|m| m.request_focus(id));
            }
            let out = view::show(ui, id, area, &mut t.session, &style);
            if out.clicked {
                self.term.had_keyboard = true;
            }
            url = out.open_url;
            let focused = ctx.memory(|m| m.has_focus(id));
            panes::edge(ui.painter(), area, &v, accent, retro, focused, focused);
            if let Some(resp) = out.response {
                resp.clone().role(Role::Terminal, keys::TERMINAL.words());
                menu = Some((resp, t.id, view::selection_text(&t.session).is_some()));
            }
        }
        ui.allocate_rect(area, egui::Sense::hover());
        if let Some(url) = url
            && self.shot.is_none()
            && let Err(e) = rivet_xdg::launch::open_url(&url)
        {
            self.note = Some((e.to_string(), true));
        }
        if let Some((resp, id, selected)) = menu {
            self.terminal_menu(&ctx, &resp, id, selected);
        }
        if new {
            self.new_terminal(&ctx, None);
        }
        if hide {
            self.hide_terminal(&ctx);
        }
        if let Some(id) = close {
            self.close_terminal(&ctx, id, false);
        }
    }

    fn terminal_menu(&mut self, ctx: &egui::Context, resp: &egui::Response, id: u64, selected: bool) {
        let mut asked = None;
        let map = &self.s.keys;
        rivet_menu::context(resp, |m| {
            if m.action(map, &keys::TERMINAL_COPY, selected) {
                asked = Some("terminal_copy");
            }
            if m.action(map, &keys::TERMINAL_PASTE, true) {
                asked = Some("terminal_paste");
            }
            if m.item(t!("context-select-all"), "", true) {
                asked = Some("select_all");
            }
            m.separator();
            for a in [&keys::NEW_TERMINAL, &keys::CLOSE_TERMINAL] {
                if m.action(map, a, true) {
                    asked = Some(a.id);
                }
            }
        });
        match asked {
            Some("select_all") => {
                if let Some(t) = self.term.tabs.iter().find(|t| t.id == id) {
                    view::select_all(&t.session);
                }
            }
            Some(a) => self.act(ctx, a),
            None => {}
        }
    }
}
