//! Drawing the window: menus, toolbar, the workspace tree, tabs, the editor with line numbers,
//! the status bar, the welcome page and the questions.

use eframe::egui::{self, Align2, Color32, Key, Pos2, Rect, Sense, Stroke, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::glyphs::{self, Glyph};
use rivet_look::icon::Icon;
use rivet_look::theme::{paint_tex, r_button, r_lg, r_md, r_xs, retro_ink, retro_line, status};
use rivet_look::{builtin_icons, dialog, fonts, highlight, list, palette, sidebar, toolbar};

use super::*;
use rivet_i18n::t;

const ROW_H: f32 = list::ROW;

/// What the sidebar asked for.
enum Pick {
    File(String),
    /// Open it to keep (not as a preview).
    Keep(String),
    Fold(String),
    /// From the right-click menu.
    Menu(treemenu::TreeAct),
}

impl EditApp {
    pub(super) fn draw(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let v = ctx.global_style().visuals.clone();
        // With the menus on the panel (Rivet Shell's app menu), the window leaves its bar out.
        if self.appmenu.placement(self.s.show_menubar) == rivet_menu::Placement::Bar {
            let bar = egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin::symmetric(6, 2));
            egui::Panel::top("edit-menubar").show_separator_line(false).frame(bar).show(ui, |ui| {
                egui::MenuBar::new().ui(ui, |ui| self.menus(&mut rivet_menu::Menus::draw(ui), ctx));
            });
        }
        toolbar::panel("edit-toolbar", v.panel_fill).show(ui, |ui| self.toolbar(ui));
        if self.s.show_statusbar {
            let st = egui::Frame::new().fill(v.panel_fill).inner_margin(egui::Margin { left: 14, right: 14, top: 4, bottom: 6 });
            egui::Panel::bottom("edit-status").show_separator_line(false).frame(st).show(ui, |ui| self.status_line(ui));
        }
        // What was just done or went wrong, in a line above the status bar.
        if let Some((text, bad)) = self.note.take() {
            self.lines.say(ctx, if bad { rivet_look::status::Line::problem(text, "", "") } else { rivet_look::status::Line::done(text) });
        }
        if !self.lines.is_empty() && !self.vim_center_busy() {
            self.lines.panel(ui, "edit-lines");
        }
        let side = self.s.show_sidebar && self.root.is_some();
        if side {
            let f = egui::Frame::new().fill(v.panel_fill).inner_margin(egui::Margin { left: 10, right: 8, top: 0, bottom: 4 });
            egui::Panel::left("edit-side").show_separator_line(false).frame(f).resizable(true).default_size(sidebar::TREE_WIDTH).size_range(170.0..=480.0).show(ui, |ui| self.sidebar(ui));
        }
        self.terminal_panel(ui, side);
        let main = egui::Frame::new().fill(v.panel_fill).inner_margin(egui::Margin { left: if side { 0 } else { 12 }, right: 12, top: 0, bottom: if self.s.show_statusbar { 0 } else { 12 } });
        // Retro: the card has an ink outline and a hard shadow, with room left under it for the
        // shadow.
        let retro = rivet_look::style::retro(ctx);
        // Retro is hard-edged: the card takes the 4 px corner, as buttons do.
        let card = if retro { r_button() } else { r_lg() };
        let shade = |p: &egui::Painter, r: Rect| {
            if retro {
                p.rect_filled(r.translate(Vec2::splat(4.0)), card, retro_ink(&v));
            }
        };
        let outline = |p: &egui::Painter, r: Rect| {
            if retro {
                p.rect_stroke(r, card, Stroke::new(1.5, rivet_look::theme::retro_frame(&v)), egui::StrokeKind::Inside);
            }
        };
        egui::CentralPanel::default().frame(main).show(ui, |ui| {
            let mut r = ui.max_rect();
            if retro {
                r.max -= Vec2::new(0.0, if self.s.show_statusbar { 6.0 } else { 0.0 });
            }
            if self.tabs.is_empty() {
                shade(ui.painter(), r);
                ui.painter().rect_filled(r, card, v.extreme_bg_color);
                outline(ui.painter(), r);
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r).layout(egui::Layout::top_down(egui::Align::Min)));
                self.welcome(&mut child);
            } else {
                // The tabs sit on the window, like the sidebar (the app's look); the code card
                // below them takes the color scheme's.
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r).layout(egui::Layout::top_down(egui::Align::Min)));
                self.tab_strip(&mut child);
                let rest = Rect::from_min_max(Pos2::new(r.left(), child.cursor().top()), r.max);
                let mut code = ui.new_child(egui::UiBuilder::new().max_rect(rest).layout(egui::Layout::top_down(egui::Align::Min)));
                let fill = match self.scheme().map(|s| s.visuals(&v)) {
                    Some(sv) => {
                        let f = sv.extreme_bg_color;
                        code.style_mut().visuals = sv;
                        f
                    }
                    None => v.extreme_bg_color,
                };
                shade(ui.painter(), rest);
                ui.painter().rect_filled(rest, card, fill);
                // The scroll fades would take the window's color, not the code's.
                code.spacing_mut().scroll.fade.strength = 0.0;
                self.editor(&mut code);
                outline(ui.painter(), rest);
            }
        });
        for p in rivet_kit::wldrop::show(ctx, ctx.content_rect(), t!("drop-to-open"), "") {
            self.open_dropped(p);
        }
        self.quick_panel(ctx);
        self.prompts(ctx);
    }

    // ---------------------------------------------------------------- menus and toolbar

    /// The menus, written once: drawn as the menu bar, or shown on the panel by Rivet Shell's
    /// app menu (rivet-menu).
    pub(super) fn menus(&mut self, m: &mut rivet_menu::Menus, ctx: &egui::Context) {
        let has_tab = !self.tabs.is_empty();
        let map = self.s.keys.clone();
        let mut asked: Vec<&'static str> = Vec::new();
        let mut run = |m: &mut rivet_menu::Menus, a: &rivet_look::keys::Action, on: bool, state: Option<bool>| {
            let picked = match state {
                Some(state) => m.action_check(&map, a, state),
                None => m.action(&map, a, on),
            };
            if picked {
                asked.push(a.id);
            }
        };
        m.menu(t!("menu-file"), |m| {
            run(m, &keys::NEW_FILE, true, None);
            run(m, &keys::NEW_WINDOW, self.shot.is_none(), None);
            run(m, &keys::OPEN_FOLDER, true, None);
            run(m, &keys::OPEN_IN_NEW_WINDOW, true, None);
            run(m, &keys::OPEN_FILE, true, None);
            m.menu(t!("menu-open-recent"), |m| {
                if self.s.recent.is_empty() {
                    m.note(t!("menu-nothing-yet"));
                }
                for p in self.s.recent.clone() {
                    let home = rivet_xdg::places::home();
                    let shown = p.strip_prefix(&home).map(|r| format!("~/{}", r.display())).unwrap_or_else(|_| p.display().to_string());
                    if m.item(&shown, "", true) {
                        if p.is_dir() {
                            self.open_folder(p);
                        } else {
                            self.open_file(&p);
                        }
                    }
                }
            });
            m.separator();
            run(m, &keys::SAVE, has_tab, None);
            run(m, &keys::SAVE_AS, has_tab, None);
            run(m, &keys::SAVE_ALL, has_tab, None);
            m.separator();
            run(m, &keys::CLOSE_TAB, has_tab, None);
            run(m, &keys::REOPEN_TAB, !self.closed.is_empty(), None);
            run(m, &keys::QUIT, true, None);
        });
        m.menu(t!("menu-edit"), |m| {
            run(m, &keys::UNDO, has_tab, None);
            run(m, &keys::REDO, has_tab, None);
            m.separator();
            let tree = self.tabs.get(self.active).is_some_and(|t| t.structure.active());
            run(m, &keys::EXPAND_SELECTION, tree, None);
            run(m, &keys::SHRINK_SELECTION, tree, None);
            m.separator();
            run(m, &keys::FIND_IN_FILE, has_tab, None);
            run(m, &keys::REPLACE, has_tab, None);
            run(m, &keys::SEARCH_FOLDER, self.root.is_some(), None);
            m.separator();
            run(m, &keys::PREFERENCES, true, None);
        });
        m.menu(t!("menu-view"), |m| {
            for (on, a) in [(self.s.show_sidebar, &keys::SIDEBAR), (self.s.word_wrap, &keys::WORD_WRAP), (self.s.line_numbers, &keys::LINE_NUMBERS), (self.s.show_statusbar, &keys::STATUS_BAR)] {
                run(m, a, true, Some(on));
            }
            // The menu bar can't be turned back on from the panel, so only the window's own has it.
            if !m.recording() {
                run(m, &keys::MENU_BAR, true, Some(self.s.show_menubar));
            }
            m.separator();
            run(m, &keys::TERMINAL, true, Some(self.term.open));
            run(m, &keys::NEW_TERMINAL, true, None);
            run(m, &keys::CLOSE_TERMINAL, self.term.open, None);
            m.separator();
            run(m, &keys::BIGGER_CODE, true, None);
            run(m, &keys::SMALLER_CODE, true, None);
            run(m, &keys::USUAL_CODE_SIZE, true, None);
            m.separator();
            let tree = self.tabs.get(self.active).is_some_and(|t| t.structure.active());
            for a in [&keys::FOLD, &keys::UNFOLD, &keys::FOLD_ALL, &keys::UNFOLD_ALL] {
                run(m, a, tree, None);
            }
        });
        m.menu(t!("menu-go"), |m| {
            run(m, &keys::GO_TO_FILE, self.root.is_some() || has_tab, None);
            run(m, &keys::GO_TO_LINE, has_tab, None);
            run(m, &keys::QUICK_ACTIONS, true, None);
            m.separator();
            run(m, &keys::NEXT_TAB, self.tabs.len() > 1, None);
            run(m, &keys::PREVIOUS_TAB, self.tabs.len() > 1, None);
        });
        m.menu(t!("menu-git"), |m| {
            let repo = self.git.repo.is_some();
            let busy = self.git.running.is_some();
            let up = self.git.status.as_ref().is_some_and(|s| s.branch.upstream.is_some());
            run(m, &keys::SHOW_GIT, self.root.is_some(), None);
            m.separator();
            run(m, &keys::COMMIT, repo && !busy, None);
            run(m, &keys::STAGE_FILE, repo && !busy && has_tab, None);
            run(m, &keys::UNSTAGE_FILE, repo && !busy && has_tab, None);
            m.separator();
            run(m, &keys::NEXT_CHANGE, has_tab, None);
            run(m, &keys::PREVIOUS_CHANGE, has_tab, None);
            run(m, &keys::SHOW_CHANGE, has_tab, None);
            m.separator();
            run(m, &keys::SWITCH_BRANCH, repo && !busy, None);
            run(m, &keys::FETCH, repo && !busy, None);
            run(m, &keys::PULL, repo && !busy && up, None);
            run(m, &if up || !repo { keys::PUSH } else { keys::PUBLISH_BRANCH }, repo && !busy, None);
        });
        m.menu(t!("menu-help"), |m| {
            run(m, &keys::KEYBOARD_SHORTCUTS, true, None);
            run(m, &keys::ABOUT, true, None);
        });
        for id in asked {
            match id {
                // The check item shows or hides the panel; its key also moves the keyboard to it.
                "toggle_terminal" => self.show_terminal(ctx, !self.term.open),
                id => self.act(ctx, id),
            }
        }
    }

    fn toolbar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let v = ui.visuals().clone();
        let full = ui.max_rect();
        let mut left_end = full.left();
        let row = ui
            .horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = toolbar::SPACING;
                if self.appmenu.placement(self.s.show_menubar) == rivet_menu::Placement::Hamburger {
                    rivet_menu::hamburger(ui, t!("toolbar-menu"), |m| self.menus(m, &ctx));
                }
                let side_icon = self.icon(&ctx, &["sidebar-show-symbolic", "view-left-pane-symbolic"], 16.0);
                let side: toolbar::Icon = match &side_icon {
                    Some(t) => t.into(),
                    None => Glyph::Sidebar.into(),
                };
                if toolbar::icon_button(ui, side, "", &self.tip(t!("toolbar-sidebar"), &keys::SIDEBAR), self.root.is_some(), false, true, toolbar::BUTTON).clicked() {
                    self.s.show_sidebar = !self.s.show_sidebar;
                    self.s.save();
                }
                left_end = ui.min_rect().right();
            })
            .response
            .rect;
        // "Go to file", centered like the other apps' search, opening the fuzzy file picker.
        let cx = full.center().x;
        let w = ((cx - left_end - 12.0) * 2.0).min(520.0);
        if w < 140.0 {
            return;
        }
        let rect = Rect::from_center_size(Pos2::new(cx, row.center().y), Vec2::new(w, 32.0));
        let resp = ui.interact(rect, egui::Id::unique("edit-goto-box"), Sense::click());
        let fill = palette::mix(v.window_fill, v.text_color(), if resp.hovered() { 0.07 } else { 0.04 });
        if rivet_look::style::retro(&ctx) {
            // Retro: a solid box with an ink outline and a hard shadow.
            ui.painter().rect_filled(rect.translate(Vec2::splat(3.0)), r_button(), retro_ink(&v));
            ui.painter().rect(rect, r_button(), fill, Stroke::new(1.5, retro_line(&v)), egui::StrokeKind::Inside);
        } else if rivet_look::style::glass(&ctx) {
            ui.painter().extend(rivet_look::glass::well_shapes(&v, rect, r_md(), None, resp.hovered(), false));
        } else {
            let shadow = egui::Shadow { offset: [0, 1], blur: 6, spread: 0, color: Color32::from_black_alpha(if v.dark_mode { 90 } else { 40 }) };
            ui.painter().add(shadow.as_shape(rect, r_md()));
            ui.painter().rect_filled(rect, r_md(), fill);
        }
        if let Some(t) = self.icon(&ctx, &["edit-find-symbolic", "system-search-symbolic"], 14.0) {
            paint_tex(ui.painter(), &t, Rect::from_center_size(Pos2::new(rect.left() + 18.0, rect.center().y), Vec2::splat(14.0)), v.weak_text_color());
        }
        let label = match self.workspace_name() {
            Some(w) => t!("goto-file-in", workspace = w),
            None => t!("goto-file").into(),
        };
        let go_keys = self.s.keys.shown(&keys::GO_TO_FILE);
        resp.clone().role(Role::Button, label.as_str()).described(&go_keys);
        ui.painter().text(Pos2::new(rect.left() + 34.0, rect.center().y), Align2::LEFT_CENTER, label, fonts::ui_font(13.5), v.weak_text_color());
        ui.painter().text(Pos2::new(rect.right() - 12.0, rect.center().y), Align2::RIGHT_CENTER, go_keys, fonts::ui_font(12.0), v.weak_text_color().gamma_multiply(0.8));
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            self.open_quick(quick::QuickKind::Files);
        }
    }

    // ---------------------------------------------------------------- the workspace tree

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let v = ui.visuals().clone();
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.set_min_height(26.0);
            ui.spacing_mut().item_spacing.x = 2.0;
            let changes = self.git.status.as_ref().map(|s| s.entries.len()).unwrap_or(0);
            let px = (glyphs::SIZE * ctx.pixels_per_point()).round() as u32;
            let git = if changes > 0 { t!("side-git-changed", count = changes) } else { t!("side-git").to_string() };
            let (search_keys, git_keys) = (self.s.keys.shown(&keys::SEARCH_FOLDER), self.s.keys.shown(&keys::SHOW_GIT));
            for (side, icon, name, keys) in [(editing::Side::Files, Icon::Folder, t!("side-files"), ""), (editing::Side::Search, Icon::Search, t!("side-search"), search_keys.as_str()), (editing::Side::Git, Icon::Branch, git.as_str(), git_keys.as_str())] {
                let on = self.side == side;
                let tex = rivet_look::icon::texture(&ctx, icon, px);
                let tip = if keys.is_empty() { name.to_string() } else { t!("tip-keys", words = name, keys = keys) };
                let resp = toolbar::icon_button(ui, tex.as_ref(), name, &tip, true, on, true, Vec2::new(32.0, 26.0)).role(Role::Tab, name).selected(on);
                let resp = if keys.is_empty() { resp } else { resp.described(keys) };
                if side == editing::Side::Git && changes > 0 {
                    count_badge(ui, &v, resp.rect, changes);
                }
                if resp.clicked() {
                    self.side = side;
                    if side == editing::Side::Search {
                        self.search.focus = true;
                    }
                }
            }
        });
        if self.side == editing::Side::Search {
            ui.add_space(4.0);
            self.search_panel(ui);
            return;
        }
        if self.side == editing::Side::Git {
            self.git_panel(ui);
            return;
        }
        if self.scan_running() && self.files.is_empty() {
            ui.label(egui::RichText::new(t!("side-listing")).small().color(v.weak_text_color()));
        }
        if self.files_cut {
            ui.label(egui::RichText::new(t!("side-files-cut", count = workspace::MAX_FILES)).small().color(v.weak_text_color()));
        }
        let open_rel = self.tabs.get(self.active).and_then(|t| t.path.clone()).and_then(|p| self.root.as_ref().and_then(|r| p.strip_prefix(r).ok().map(|x| x.to_string_lossy().replace('\\', "/"))));
        // Icons for what's showing: folders by name (open or shut), files by name.
        let parent_of = |f: &str| f.rsplit_once('/').map(|(p, _)| p.to_string()).unwrap_or_default();
        let shown = |f: &str, open_dirs: &HashSet<String>| {
            let p = parent_of(f);
            p.is_empty() || open_dirs.contains(&p)
        };
        let vis_folders: Vec<String> = self.folders.iter().filter(|f| shown(f, &self.open_dirs)).cloned().collect();
        let mut folder_icons: HashMap<String, Option<egui::TextureHandle>> = HashMap::new();
        for f in vis_folders {
            let name = f.rsplit('/').next().unwrap_or(&f).to_string();
            let open = self.open_dirs.contains(&f);
            let t = self.folder_icon(&ctx, &name, open, 16.0);
            folder_icons.insert(f, t);
        }
        let names: Vec<String> = self.files.iter().filter(|f| shown(f, &self.open_dirs)).map(|f| f.rsplit('/').next().unwrap_or(f).to_string()).collect();
        let mut icons: HashMap<String, Option<egui::TextureHandle>> = HashMap::new();
        for n in names {
            if let std::collections::hash_map::Entry::Vacant(e) = icons.entry(n) {
                let t = self.file_icon(&ctx, e.key(), 16.0);
                e.insert(t);
            }
        }
        let mut pick = None;
        let search_keys = self.s.keys.shown(&keys::SEARCH_FOLDER);
        egui::ScrollArea::vertical().id_salt("edit-tree").auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let marks = Marks { files: &self.git.marks, dirs: &self.git.marked_dirs };
            tree(ui, "", 0, &self.folders, &self.files, &self.open_dirs, &folder_icons, &icons, open_rel.as_deref(), &marks, &mut pick);
            // The space below the tree: the workspace's own menu.
            let h = (ui.available_height()).max(30.0);
            let (_, below) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::CLICK);
            let below = below.role(Role::GenericContainer, t!("side-space-below"));
            rivet_menu::context(&below, |m| {
                let mut act = None;
                treemenu::tree_menu(m, "", true, &search_keys, &mut act);
                if let Some(a) = act {
                    pick = Some(Pick::Menu(a));
                }
            });
        });
        match pick {
            Some(Pick::File(rel)) => {
                if let Some(r) = self.root.clone() {
                    self.preview_file(&r.join(rel));
                }
            }
            Some(Pick::Keep(rel)) => {
                if let Some(r) = self.root.clone() {
                    self.open_file(&r.join(rel));
                }
            }
            Some(Pick::Fold(d)) => {
                if !self.open_dirs.remove(&d) {
                    self.open_dirs.insert(d);
                }
            }
            Some(Pick::Menu(a)) => self.tree_act(&ctx, a),
            None => {}
        }
    }

    // ---------------------------------------------------------------- tabs and the editor

    fn tab_strip(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let v = ui.visuals().clone();
        let tabs: Vec<rivet_look::tabs::Tab> = (0..self.tabs.len())
            .map(|i| {
                let name = self.tabs[i].name();
                let icon = self.file_icon(&ctx, &name, 14.0);
                let t = &self.tabs[i];
                let mut tip = t.path.as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| t!("tab-not-saved").into());
                if t.preview {
                    tip.push('\n');
                    tip.push_str(t!("tab-preview"));
                }
                rivet_look::tabs::Tab { label: name, tip: Some(tip), icon, italic: t.preview, dirty: t.dirty(), badge: None }
            })
            .collect();
        // The shared strip (Rivet Terminal's and Rivet Files' too), with a clear gap under it so
        // the open tab's rounded corners don't sit on the code card's.
        ui.add_space(2.0);
        let out = rivet_look::tabs::TabStrip::new("edit-tabs", v.selection.bg_fill).widths(0.0, 320.0).show(ui, &tabs, self.active);
        ui.add_space(8.0);
        let mut close = None;
        for e in &out.events {
            match *e {
                rivet_look::tabs::TabEvent::Swap(a, b) => self.tabs.swap(a, b),
                rivet_look::tabs::TabEvent::Keep(i) => {
                    if let Some(t) = self.tabs.get_mut(i) {
                        t.preview = false;
                    }
                }
                rivet_look::tabs::TabEvent::Close(i) => close = Some(i),
                rivet_look::tabs::TabEvent::Select(_) => {}
            }
        }
        self.active = out.active(self.active);
        if let Some(i) = close {
            self.close_tab(i, false);
        }
    }

    fn editor(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let v = ui.visuals().clone();
        let accent = self.accent();
        let code_bg = v.extreme_bg_color;
        let colors = match self.scheme() {
            Some(s) => s.colors(),
            None => highlight::colors(v.text_color(), code_bg, accent, builtin_icons::derive_secondary(accent), builtin_icons::derive_tertiary(accent)),
        };
        let font = egui::FontId::monospace(self.s.code_size * fonts::scale());
        let (wrap, numbers) = (self.s.word_wrap, self.s.line_numbers);
        let line_height = self.s.line_height;
        let goto = self.goto.take();
        let quick_open = self.quick.is_some() || self.prompt.is_some() || self.prefs_open;
        if self.find.is_some() {
            self.find_bar(ui);
        }
        let Some(id) = self.tabs.get(self.active).map(|t| egui::Id::unique(("edit-body", t.path.clone()))) else { return };
        if !quick_open && std::mem::take(&mut self.focus_editor) {
            ctx.memory_mut(|m| m.request_focus(id));
        }
        // The suggestion list's keys come first (Enter, Tab, arrows), then the editor's.
        if quick_open {
            self.complete = None;
        } else {
            self.complete_keys(&ctx, id);
        }
        // A snippet's Tab stops, before Tab indents.
        if !quick_open {
            self.snippet_keys(&ctx, id);
        }
        // Vim keys take what they need before anything else edits.
        if !quick_open {
            self.vim_keys(&ctx, id);
        }
        let vim_visual = matches!(self.vim.mode, crate::vim::Mode::Visual | crate::vim::Mode::VisualLine);
        let vim_head = self.vim.head;
        let vim_block = self.s.vim_keys && self.vim.mode != crate::vim::Mode::Insert && ctx.memory(|m| m.has_focus(id));
        // What was typed this frame (to open or narrow the suggestions).
        let typed: Option<char> = if quick_open { None } else { ctx.input(|i| i.events.iter().rev().find_map(|e| if let egui::Event::Text(t) = e { t.chars().last() } else { None })) };
        // The editor's commands: from their keys (after Vim's, which come first in Normal mode),
        // the menus and the right-click menu.
        let mut asked = std::mem::take(&mut self.text_asked);
        if !quick_open && ctx.memory(|m| m.has_focus(id)) {
            asked.extend(self.s.keys.take(&ctx, |s| s == rivet_look::keys::Scope::Text));
        }
        let mut ctrl_space = false;
        asked.retain(|a| match *a {
            "undo" | "redo" => {
                self.undo_asked.push(*a == "redo");
                false
            }
            "suggestions" => {
                ctrl_space = true;
                false
            }
            a => match folds::TreeCmd::of(a) {
                Some(c) => {
                    self.tree_asked = Some(c);
                    false
                }
                None => true,
            },
        });
        // Undo and redo, before the text box's own.
        self.undo_keys(&ctx, id);
        if !quick_open {
            self.editor_keys(&ctx, id, &asked);
        }
        let diags = self.diag_ranges();
        let mut caret: Option<(usize, Rect)> = None;
        // The character under a resting pointer (for hover), and a Ctrl+click (Go to Definition).
        let mut probe: Option<(usize, Pos2)> = None;
        let mut ctrl_click = false;
        // A right-click on the text: the response (for its menu) and the character clicked.
        let mut right: Option<(egui::Response, Option<usize>, (usize, usize))> = None;
        // A found match or search result: select it and show it.
        let select = self.select_after.take();
        if let Some((a, b)) = select {
            editing::set_primary(&ctx, id, crate::ops::Sel::new(a, b));
            if let Some(t) = self.tabs.get_mut(self.active) {
                t.sels.clear();
            }
        }
        let reveal = std::mem::take(&mut self.reveal) || select.is_some();
        let tree_asked = self.tree_asked.take();
        let tree_script = self.tree_script.take();
        let find_matches: Vec<(usize, usize)> = self.find.as_ref().map(|f| f.matches.clone()).unwrap_or_default();
        let mut layout_out: Option<editing::LastLayout> = None;
        let alt_click = std::mem::take(&mut self.alt_click);
        let mark_color = accent;
        // Git: the changes since staged, and the change whose box is open.
        self.update_gutter(&ctx);
        let open_path = self.tabs.get(self.active).and_then(|t| t.path.clone());
        let peek_k = self.peek.as_ref().filter(|p| open_path.as_ref() == Some(&p.path)).map(|p| p.hunk);
        let mut change_click: Option<usize> = None;
        let mut peek_at: Option<(Rect, f32, f32)> = None;
        let Some(t) = self.tabs.get_mut(self.active) else { return };
        let name = t.name();
        let (pick, ind) = (t.lang, t.indent);
        let multi_sels = t.sels.clone();
        // Tab puts in a tab or spaces, as the file is indented (Shift+Tab is left to move the
        // keyboard).
        if !quick_open && multi_sels.len() < 2 && ctx.memory(|m| m.has_focus(id)) && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Tab)) {
            let mut st = egui::TextEdit::load_state(&ctx, id).unwrap_or_default();
            if let Some(r) = st.cursor.char_range() {
                let (a, b) = (r.primary.index.0.min(r.secondary.index.0), r.primary.index.0.max(r.secondary.index.0));
                let byte = |c: usize| t.text.byte_of(c);
                let (ba, bb) = (byte(a), byte(b));
                let line_start = t.text[..ba].rfind('\n').map(|i| i + 1).unwrap_or(0);
                let col = t.text[line_start..ba].chars().count();
                let put = if ind.tabs { "\t".to_string() } else { " ".repeat(ind.width - col % ind.width.max(1)) };
                let n = put.chars().count();
                t.text.replace_range(ba..bb, &put);
                st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(a + n))));
                st.store(&ctx, id);
            }
        }
        // Enter: a new line indented as the cursor's line is (up to the cursor).
        if !quick_open && !vim_block && multi_sels.len() < 2 && ctx.memory(|m| m.has_focus(id)) && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Enter)) {
            let mut st = egui::TextEdit::load_state(&ctx, id).unwrap_or_default();
            if let Some(r) = st.cursor.char_range() {
                let (a, b) = (r.primary.index.0.min(r.secondary.index.0), r.primary.index.0.max(r.secondary.index.0));
                let byte = |c: usize| t.text.byte_of(c);
                let (ba, bb) = (byte(a), byte(b));
                let line_start = t.text[..ba].rfind('\n').map(|i| i + 1).unwrap_or(0);
                let indent: String = t.text[line_start..ba].chars().take_while(|c| *c == ' ' || *c == '\t').collect();
                let put = format!("\n{indent}");
                let n = put.chars().count();
                t.text.replace_range(ba..bb, &put);
                st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(a + n))));
                st.store(&ctx, id);
            }
        }
        // Go to a line: the cursor there.
        if let Some(n) = goto {
            let c = t.text.line_start(n.clamp(1, t.text.line_count()));
            let mut st = egui::TextEdit::load_state(&ctx, id).unwrap_or_default();
            st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(c))));
            st.store(&ctx, id);
            ctx.memory_mut(|m| m.request_focus(id));
        }
        if let Some(cmd) = tree_asked {
            t.tree_cmd(&ctx, id, cmd);
        }
        if let Some((fold, expand)) = tree_script {
            t.tree_script(&ctx, id, &fold, expand);
        }
        let digits = t.text.line_count().to_string().len().max(3) as f32;
        let char_w = ctx.fonts_mut(|f| f.glyph_width(&font, '0'));
        let folding = t.structure.active();
        let gutter = if numbers { digits * char_w + 28.0 } else { 14.0 } + if folding { folds::MARKER_W } else { 0.0 };
        let Tab { text, cache, line_col, gutter: changes, structure, .. } = t;
        // Folded lines, moved along with whatever the view changes before laying it out.
        let change = text.change_handle();
        let area = ui.available_rect_before_wrap();
        let mut body = ui.new_child(egui::UiBuilder::new().max_rect(area.shrink2(Vec2::new(0.0, 4.0))).layout(egui::Layout::top_down(egui::Align::Min)));
        let scroll = if wrap { egui::ScrollArea::vertical() } else { egui::ScrollArea::both() };
        scroll.id_salt(("edit-scroll", id)).auto_shrink([false, false]).show(&mut body, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                let left = ui.cursor().left();
                ui.add_space(gutter);
                let wrap_w = if wrap { ui.available_width() } else { f32::INFINITY };
                let min_size = Vec2::new(ui.available_width(), 40.0 * cache.row_height());
                // Tab indents, and Esc stays in the text (Vim's Normal mode, closing
                // suggestions) rather than taking the keyboard away.
                let filter = egui::EventFilter { tab: true, horizontal_arrows: true, vertical_arrows: true, escape: true };
                let out = view::show(ui, id, text, cache, min_size, filter, |cache, ui, text, view| {
                    let hidden = structure.hidden_now(change.lock().ok().and_then(|c| *c));
                    cache.update(ui, text, &name, pick, &colors, &font, line_height, wrap_w, &hidden, view, structure.tree());
                });
                out.response.clone().accessible_name(t!("editor-name"));
                // The tree catches up with what the text box changed; the folds move with it.
                structure.sync(text, &name, pick, &ctx);
                // A cursor that moved into folded lines steps over them, unless it was sent there
                // (a line gone to, a match found): then they open.
                if let Some(r) = out.cursor_range {
                    let c = r.primary.index.0;
                    if goto.is_some() || reveal {
                        structure.reveal(c);
                    } else {
                        let from = structure.caret;
                        let column = |to: usize| {
                            let x = cache.rect_of(from).center().x;
                            let y = cache.rect_of(to).center().y;
                            cache.char_at(Vec2::new(x, y))
                        };
                        if let Some(to) = structure.step_over(from, c, text.char_count(), column) {
                            let mut st = egui::TextEdit::load_state(&ctx, id).unwrap_or_default();
                            let range = if r.secondary == r.primary { egui::text::CCursorRange::one(egui::text::CCursor::new(to)) } else { egui::text::CCursorRange::two(r.secondary, egui::text::CCursor::new(to)) };
                            st.cursor.set_char_range(Some(range));
                            st.store(&ctx, id);
                            ctx.request_repaint();
                        }
                    }
                    structure.caret = c;
                }
                // The cursor's line and column, for the status bar and the gutter.
                let cur = if vim_block && vim_visual { Some(vim_head) } else { out.cursor_range.map(|r| r.primary.index.0) };
                if let Some(c) = cur {
                    *line_col = text.line_col(c.min(text.char_count()));
                }
                // Line numbers (once per line, also when it wraps), the cursor's brighter, and
                // the fold markers. Only those on screen are drawn: each is text to lay out, every
                // frame.
                let g = folds::Gutter { left, width: gutter, numbers, folding, cursor_line: cur.map(|_| line_col.0 - 1), font: &font };
                if let Some(header) = folds::paint_gutter(ui, cache, out.pos, text, structure, &g, id) {
                    structure.toggle(text, header);
                }
                // Git's marks between the numbers and the text; a click opens a change's box.
                let marks = EditApp::paint_changes(ui, cache, out.pos, ui.clip_rect(), left + gutter - 9.0, &changes.hunks, peek_k);
                for (k, r) in &marks {
                    let hit = ui.interact(r.expand2(Vec2::new(4.0, 0.0)), id.with(("git-change", *k)), Sense::CLICK).on_hover_cursor(egui::CursorIcon::PointingHand).role(Role::Button, t!("git-changed-lines"));
                    if hit.clicked() {
                        change_click = Some(*k);
                    }
                    if peek_k == Some(*k) {
                        peek_at = Some((*r, out.pos.x, ui.clip_rect().right() - out.pos.x - 24.0));
                    }
                }
                // Vim's Normal and Visual modes: a block cursor on the character.
                if vim_block && let Some(r) = out.cursor_range {
                    let at = if vim_visual { vim_head } else { r.primary.index.0 };
                    let cr = cache.rect_of(at).translate(out.pos.to_vec2());
                    let w = ui.fonts_mut(|f| f.glyph_width(&font, 'M'));
                    let block = Rect::from_min_size(cr.min, Vec2::new(w, cr.height()));
                    ui.painter().rect_filled(block, r_xs(), mark_color.gamma_multiply(0.55));
                }
                // The server's problems, with wavy lines.
                complete::draw_diags(ui, cache, &out, &diags);
                if let Some(r) = out.cursor_range {
                    let cr = cache.rect_of(r.primary.index.0).translate(out.pos.to_vec2());
                    caret = Some((r.primary.index.0, cr));
                }
                let resp = &out.response;
                if let Some(pp) = ui.ctx().pointer_hover_pos().filter(|pp| resp.rect.contains(*pp) && ui.clip_rect().contains(*pp))
                    && !ui.input(|i| i.pointer.any_down())
                {
                    let c = cache.char_at(pp - out.pos);
                    let r = cache.rect_of(c).translate(out.pos.to_vec2());
                    // Only over the text itself, not the empty space after a line.
                    if (pp.x - r.left()).abs() < 400.0 && pp.y >= r.top() - 2.0 && pp.y <= r.bottom() + 2.0 {
                        probe = Some((c, r.left_top()));
                    }
                }
                ctrl_click = resp.clicked() && ui.input(|i| i.modifiers.command);
                {
                    let sel = out.cursor_range.map(|r| (r.secondary.index.0, r.primary.index.0)).unwrap_or_default();
                    let at = if resp.secondary_clicked() { resp.interact_pointer_pos().map(|pp| cache.char_at(pp - out.pos)) } else { None };
                    right = Some((resp.clone(), at, sel));
                }
                // Matches and the other cursors, over the text.
                let main = out.cursor_range.map(|r| crate::ops::Sel::new(r.secondary.index.0, r.primary.index.0)).unwrap_or_default();
                EditApp::draw_marks(ui.painter(), cache, out.pos, ui.clip_rect(), &multi_sels, &find_matches, main, &v, mark_color);
                let _ = alt_click;
                layout_out = Some(editing::LastLayout { pos: out.pos, rect: out.response.rect });
                if goto.is_some() || reveal {
                    let cc = out.cursor_range.map(|r| r.primary.index.0).unwrap_or_default();
                    let r = cache.rect_of(cc).translate(out.pos.to_vec2());
                    ui.scroll_to_rect(r.expand2(Vec2::new(0.0, 120.0)), Some(egui::Align::Center));
                }
            });
        });
        self.last_layout = layout_out;
        if let (Some(k), Some(p)) = (change_click, open_path) {
            self.peek = if peek_k == Some(k) { None } else { Some(super::scm::Peek { path: p, hunk: k, keys: false }) };
        } else if let Some((r, x, w)) = peek_at {
            self.peek_box(&ctx, r, x, w, &font);
        }
        // What this frame changed, for undo.
        if let Some(t) = self.tabs.get_mut(self.active) {
            let now = editing::sels_now(&ctx, id, t);
            t.observe(&now);
        }
        if let (Some((c, _)), Some(p)) = (caret, self.tabs.get(self.active).and_then(|t| t.path.clone())) {
            self.last_cursor.insert(p, c);
        }
        self.snippet_track(caret.map(|c| c.0));
        if ctrl_click {
            self.nav.pending = Some(navigate::NavCmd::Definition);
        }
        // The right-click menu.
        if let Some((resp, at, sel)) = right {
            if let Some(ch) = at {
                self.context_click(&ctx, id, ch, sel);
            }
            // Worked out only while the menu is open: it goes through the whole text.
            let open = at.is_some() || resp.context_menu_opened();
            let (word, has_sel) = match (self.tabs.get(self.active).filter(|_| open), egui::TextEdit::load_state(&ctx, id).and_then(|s| s.cursor.char_range())) {
                (Some(t), Some(r)) => {
                    let (a, b) = (r.primary.index.0.min(r.secondary.index.0), r.primary.index.0.max(r.secondary.index.0));
                    let chars: Vec<char> = t.text.chars().collect();
                    let word = if a != b {
                        let s: String = chars[a.min(chars.len())..b.min(chars.len())].iter().collect();
                        (!s.contains('\n') && !s.trim().is_empty()).then(|| s.trim().to_string())
                    } else {
                        crate::ops::word_at(&chars, a).map(|(x, y)| chars[x..y].iter().collect())
                    };
                    (word, a != b || t.sels.len() >= 2)
                }
                _ => (None, false),
            };
            self.text_menu(&resp, id, word, has_sel);
        }
        if !quick_open {
            // K's box sits above the cursor's line.
            let caret_now = if ctx.memory(|m| m.has_focus(id)) { caret.map(|(c, r)| (c, r.left_top())) } else { None };
            self.hover_tick(&ctx, probe, caret_now, typed.is_some());
            self.hover_box(&ctx, &font, &colors);
        }
        if !quick_open && (ctx.memory(|m| m.has_focus(id)) || std::env::var_os("RIVET_EDIT_COMPLETE").is_some()) {
            self.signature_after(&ctx, caret, typed);
            self.signature_box(&ctx, &font, &colors);
            self.complete_after(caret, typed, ctrl_space);
            self.complete_popup(&ctx, id, &font, &colors);
        }
    }

    fn status_line(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let mut open_quick: Option<quick::QuickKind> = None;
        let mut open_branches = false;
        let v = ui.visuals().clone();
        let weak = v.weak_text_color();
        let ws_icon = self.icon(&ctx, &["folder-symbolic"], 14.0);
        let bar = ui.max_rect();
        let cloud = self.sync_sample.clone().or_else(|| self.sync.as_ref().and_then(|s| s.status()));
        let mut cloud_pressed = None;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            if let Some(w) = self.workspace_name() {
                if let Some(t) = &ws_icon {
                    ui.add(egui::Image::from_texture(t).fit_to_exact_size(Vec2::splat(14.0)).tint(weak));
                }
                ui.label(egui::RichText::new(w).color(weak)).on_hover_text(self.root.as_ref().map(|r| r.display().to_string()).unwrap_or_default());
            }
            // The branch: click to switch.
            if let Some(st) = &self.git.status {
                let b = &st.branch;
                let mut words = b.label();
                if b.ahead > 0 || b.behind > 0 {
                    words.push_str(&format!("  {}{}", if b.behind > 0 { format!("↓{} ", b.behind) } else { String::new() }, if b.ahead > 0 { format!("↑{}", b.ahead) } else { String::new() }));
                }
                if let Some(op) = &self.git.running {
                    words = format!("{words}  ·  {}", op.doing());
                }
                ui.add_space(4.0);
                let g = ui.painter().layout_no_wrap(words.clone(), egui::TextStyle::Body.resolve(ui.style()), weak);
                let (r, resp) = ui.allocate_exact_size(g.size() + Vec2::new(30.0, 4.0), Sense::click());
                let resp = resp.role(Role::Button, t!("status-branch", branch = words.trim()));
                let col = if resp.hovered() {
                    ui.painter().rect_filled(r, r_button(), v.widgets.hovered.weak_bg_fill);
                    v.text_color()
                } else {
                    weak
                };
                super::scm::branch_mark(ui.painter(), Rect::from_center_size(Pos2::new(r.left() + 11.0, r.center().y), Vec2::splat(12.0)), col);
                ui.painter().galley(Pos2::new(r.left() + 22.0, r.center().y - g.size().y / 2.0), g, col);
                if resp.on_hover_text(t!("status-branch-tip")).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    open_branches = true;
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                // Settings sync with Burrow Bubble, while it's on.
                if let Some(s) = &cloud {
                    cloud_pressed = burrow_bubble_client::ui::sync_status::show(ui, s);
                }
                let diags = self.diag_ranges();
                self.plugin_status(ui);
                // Vim: the mode, and keys typed so far.
                self.vim_mode_tag(ui);
                if let Some(t) = self.tabs.get(self.active) {
                    // The language server, and the problems it found.
                    if let Some((words, tip, trouble)) = &self.lsp_status {
                        let col = if *trouble { weak.gamma_multiply(0.7) } else { weak };
                        ui.label(egui::RichText::new(words).color(col)).on_hover_text(tip);
                    }
                    if let Some((sum, errors)) = complete::diag_summary(&diags) {
                        let st = status(&ctx);
                        ui.label(egui::RichText::new(sum).color(if errors { st.danger } else { st.warning })).on_hover_text(t!("status-problems-tip"));
                    }
                    // The language and the indentation: click either to change it.
                    let lang = crate::syntax::shown_name(&t.name(), &t.text, t.lang);
                    let tip = if t.lang == crate::syntax::Pick::Auto { t!("status-lang-detected") } else { t!("status-lang-set") };
                    if status_button(ui, lang).on_hover_text(tip).clicked() {
                        open_quick = Some(quick::QuickKind::Language);
                    }
                    if status_button(ui, &t.indent.label()).on_hover_text(t!("status-indent-tip")).clicked() {
                        open_quick = Some(quick::QuickKind::Indent);
                    }
                    ui.label(egui::RichText::new(t!("status-line-col", line = t.line_col.0.to_string(), col = t.line_col.1.to_string())).color(weak));
                    if t.sels.len() >= 2 {
                        ui.label(egui::RichText::new(t!("status-cursors", count = t.sels.len())).color(weak)).on_hover_text(t!("status-cursors-tip"));
                    }
                }
            });
        });
        // Vim's : line, in the middle.
        self.vim_cmdline(ui, bar);
        if let Some(k) = open_quick {
            self.open_quick(k);
        }
        if open_branches {
            self.open_branches();
        }
        match cloud_pressed {
            Some(burrow_bubble_client::ui::sync_status::Pressed::SyncNow) => {
                if let Some(s) = &self.sync {
                    s.kick();
                }
            }
            Some(burrow_bubble_client::ui::sync_status::Pressed::Preferences) => {
                self.prefs_open = true;
                self.prefs_page = super::prefs::Page::Cloud;
            }
            _ => {}
        }
    }

    // ---------------------------------------------------------------- welcome

    fn welcome(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let v = ui.visuals().clone();
        let weak = v.weak_text_color();
        let icon = self.app_icon(&ctx);
        let named = |app: &mut Self, names: &[&str]| app.icon(&ctx, names, 16.0);
        // What to start with: (icon, label, keys, action).
        #[derive(Clone, Copy)]
        enum Go {
            Files,
            Folder,
            File,
            New,
            Commands,
            Prefs,
        }
        let map = self.s.keys.clone();
        let k = |a: &rivet_look::keys::Action| map.shown(a);
        let mut start: Vec<(Option<egui::TextureHandle>, &str, String, Go)> = Vec::new();
        if self.root.is_some() {
            start.push((named(self, &["edit-find-symbolic"]), t!("start-go-to-file"), k(&keys::GO_TO_FILE), Go::Files));
        }
        start.push((named(self, &["folder-symbolic"]), if self.root.is_some() { t!("start-open-another-folder") } else { t!("start-open-folder") }, k(&keys::OPEN_FOLDER), Go::Folder));
        start.push((named(self, &["document-edit-symbolic"]), t!("start-open-file"), k(&keys::OPEN_FILE), Go::File));
        start.push((named(self, &["document-new-symbolic"]), t!("start-new-file"), k(&keys::NEW_FILE), Go::New));
        start.push((named(self, &["utilities-terminal-symbolic"]), t!("start-run-command"), k(&keys::QUICK_ACTIONS), Go::Commands));
        start.push((named(self, &["preferences-system-symbolic"]), t!("start-preferences"), k(&keys::PREFERENCES), Go::Prefs));
        let home = rivet_xdg::places::home();
        let recent: Vec<(PathBuf, String, String, bool)> = self
            .s
            .recent
            .iter()
            .filter(|p| Some(*p) != self.root.as_ref() && p.exists())
            .take(6)
            .map(|p| {
                let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                // Where it is: within the open folder, from home (~), or the whole path.
                let dir = p.parent().map(|d| match (self.root.as_ref().and_then(|r| d.strip_prefix(r).ok()), d.strip_prefix(&home)) {
                    (Some(rest), _) if rest.as_os_str().is_empty() => self.workspace_name().unwrap_or_default(),
                    (Some(rest), _) => rest.display().to_string(),
                    (None, Ok(rest)) if rest.as_os_str().is_empty() => "~".to_string(),
                    (None, Ok(rest)) => format!("~/{}", rest.display()),
                    (None, Err(_)) => d.display().to_string(),
                });
                (p.clone(), name, dir.unwrap_or_default(), p.is_dir())
            })
            .collect();
        let folder_icon = named(self, &["folder-symbolic"]);
        let recent_icons: Vec<Option<egui::TextureHandle>> = recent.iter().map(|(_, name, _, dir)| if *dir { folder_icon.clone() } else { self.file_icon(&ctx, name, 16.0) }).collect();
        let subtitle = match self.workspace_name() {
            Some(ws) => t!("start-workspace", workspace = ws, count = self.files.len()),
            None => t!("start-line").to_string(),
        };

        let r = ui.max_rect();
        // Each column as wide as its longest row needs (its icon, words and keys), from 280.
        let needed = start.iter().map(|(_, label, keys, _)| {
            let w = |s: &str, size: f32| ui.painter().layout_no_wrap(s.to_string(), fonts::ui_font(size), weak).size().x;
            38.0 + w(label, 13.5) + if keys.is_empty() { 10.0 } else { 16.0 + w(keys, 11.5) + 24.0 }
        });
        let col_w: f32 = needed.fold(280.0_f32, f32::max).min(((r.width() - 72.0) / 2.0).max(280.0));
        let two = r.width() >= col_w * 2.0 + 72.0 && !recent.is_empty();
        let width = if two { col_w * 2.0 + 40.0 } else { col_w.min(r.width() - 32.0) };
        let rows = start.len().max(if two { recent.len() } else { 0 }) + if two { 0 } else { recent.len() + 2 };
        let height = 120.0 + rows as f32 * 34.0 + 40.0;
        let top = (r.center().y - height / 2.0).max(r.top() + 24.0);
        let area = Rect::from_min_size(Pos2::new(r.center().x - width / 2.0, top), Vec2::new(width, r.bottom() - top));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area).layout(egui::Layout::top_down(egui::Align::Min)));
        let ui = &mut child;

        // The app: its icon, name, and the folder open.
        ui.horizontal(|ui| {
            if let Some(t) = &icon {
                ui.add(egui::Image::from_texture(t).fit_to_exact_size(Vec2::splat(52.0)));
            }
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.add_space(4.0);
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(egui::RichText::new("Rivet Edit").size(22.0 * rivet_look::fonts::scale()).strong().color(v.strong_text_color())); // check-app: allow (the app's name)
                ui.label(egui::RichText::new(subtitle).color(weak));
            });
        });
        ui.add_space(26.0);

        let retro = rivet_look::style::retro(&ctx);
        let heading = |ui: &mut egui::Ui, t: &str, i: usize| {
            if retro {
                rivet_look::ink::tag_heading(ui, t, 11.5, rivet_look::style::drawn(ui.ctx()).bold(i), i);
                ui.add_space(4.0);
            } else {
                ui.label(egui::RichText::new(t).font(fonts::ui_font(11.5)).strong().color(weak));
                ui.add_space(2.0);
            }
        };
        // One row: an icon, the label, and a weak note or keys on the right.
        let row = |ui: &mut egui::Ui, tex: &Option<egui::TextureHandle>, tint: bool, label: &str, note: &str, keys: &str| -> bool {
            let (rr, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::click());
            let resp = resp.role(Role::Button, label).described(keys);
            if resp.hovered() {
                ui.painter().rect_filled(rr, corner(retro, r_md()), v.widgets.hovered.weak_bg_fill);
            }
            if let Some(t) = tex {
                paint_tex(ui.painter(), t, Rect::from_center_size(Pos2::new(rr.left() + 18.0, rr.center().y), Vec2::splat(16.0)), if tint { v.text_color() } else { Color32::WHITE });
            }
            let mut right = rr.right() - 10.0;
            if !keys.is_empty() {
                let kg = ui.painter().layout_no_wrap(keys.to_string(), fonts::ui_font(11.5), weak);
                let kr = Rect::from_min_size(Pos2::new(right - kg.size().x - 14.0, rr.center().y - 10.0), Vec2::new(kg.size().x + 14.0, 20.0));
                let key_fill = palette::mix(v.extreme_bg_color, v.text_color(), 0.07);
                if retro {
                    ui.painter().rect(kr, r_button(), key_fill, Stroke::new(1.5, retro_line(&v)), egui::StrokeKind::Inside);
                } else {
                    ui.painter().rect_filled(kr, rivet_look::theme::r_xs(), key_fill);
                }
                ui.painter().galley(Pos2::new(kr.left() + 7.0, kr.center().y - kg.size().y / 2.0), kg, weak);
                right = kr.left() - 8.0;
            }
            let mut job = egui::text::LayoutJob::single_section(label.to_string(), egui::TextFormat { font_id: fonts::ui_font(13.5), color: v.text_color(), ..Default::default() });
            job.wrap = egui::text::TextWrapping::truncate_at_width((right - rr.left() - 38.0).max(0.0));
            let g = ui.painter().layout_job(job);
            let gw = g.size().x;
            ui.painter().galley(Pos2::new(rr.left() + 38.0, rr.center().y - g.size().y / 2.0), g, v.text_color());
            if !note.is_empty() {
                let x = rr.left() + 46.0 + gw;
                let mut job = egui::text::LayoutJob::single_section(note.to_string(), egui::TextFormat { font_id: fonts::ui_font(12.0), color: weak, ..Default::default() });
                job.wrap = egui::text::TextWrapping::truncate_at_width((right - x).max(0.0));
                let ng = ui.painter().layout_job(job);
                ui.painter().galley(Pos2::new(x, rr.center().y - ng.size().y / 2.0), ng, weak);
            }
            resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
        };
        let mut go: Option<Go> = None;
        let mut open: Option<(PathBuf, bool)> = None;
        let mut start_col = |ui: &mut egui::Ui| {
            heading(ui, t!("start-heading"), 0);
            for (tex, label, keys, g) in &start {
                if row(ui, tex, true, label, "", keys) {
                    go = Some(*g);
                }
            }
        };
        let mut recent_col = |ui: &mut egui::Ui| {
            heading(ui, t!("start-recent-heading"), 1);
            for (k, (p, name, dir, is_dir)) in recent.iter().enumerate() {
                if row(ui, &recent_icons[k], *is_dir, name, dir, "") {
                    open = Some((p.clone(), *is_dir));
                }
            }
        };
        if two {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 40.0;
                ui.allocate_ui_with_layout(Vec2::new(col_w, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    start_col(ui)
                });
                ui.allocate_ui_with_layout(Vec2::new(col_w, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    recent_col(ui)
                });
            });
        } else {
            ui.spacing_mut().item_spacing.y = 0.0;
            start_col(ui);
            if !recent.is_empty() {
                ui.add_space(22.0);
                recent_col(ui);
            }
        }
        match go {
            Some(Go::Files) => self.open_quick(quick::QuickKind::Files),
            Some(Go::Folder) => self.ask_open(false, false),
            Some(Go::File) => self.ask_open(true, false),
            Some(Go::New) => self.new_tab(),
            Some(Go::Commands) => self.open_quick(quick::QuickKind::Commands),
            Some(Go::Prefs) => self.prefs_open = true,
            None => {}
        }
        match open {
            Some((p, true)) => self.open_folder(p),
            Some((p, false)) => self.open_file(&p),
            None => {}
        }
    }

    // ---------------------------------------------------------------- questions

    fn prompts(&mut self, ctx: &egui::Context) {
        use dialog::{Answer, Question};
        let Some(prompt) = self.prompt.take() else { return };
        let mut next = None;
        let mut act: Option<Act> = None;
        let names: Vec<String> = self.tabs.iter().map(Tab::name).collect();
        let names_paths: Vec<PathBuf> = self.tabs.iter().filter_map(|t| t.path.clone()).collect();
        let dirty: Vec<String> = self.tabs.iter().filter(|t| t.dirty()).map(Tab::name).collect();
        let ws = self.workspace_name().unwrap_or_default();
        let id = "edit-prompt";
        match prompt {
            Prompt::CloseTab(i) => {
                let name = names.get(i).cloned().unwrap_or_default();
                match three(ctx, &t!("ask-save-title", name = name.as_str()), t!("ask-save-line"), [t!("ask-save"), t!("ask-dont-save"), t!("ask-cancel")]) {
                    Some(0) => {
                        act = Some(Box::new(move |a: &mut EditApp| {
                            if a.save(i) {
                                a.close_tab(i, true);
                            }
                        }))
                    }
                    Some(1) => act = Some(Box::new(move |a: &mut EditApp| a.close_tab(i, true))),
                    Some(_) => {}
                    None => next = Some(Prompt::CloseTab(i)),
                }
            }
            Prompt::Quit => match three(ctx, t!("ask-quit-title"), &dirty.join(", "), [t!("ask-save-all"), t!("ask-quit-anyway"), t!("ask-cancel")]) {
                Some(0) => {
                    act = Some(Box::new(|a: &mut EditApp| {
                        a.save_all();
                        if !a.tabs.iter().any(Tab::dirty) {
                            if a.terminal_running().is_some() {
                                a.prompt = Some(Prompt::QuitRunning);
                            } else {
                                a.allow_close = true;
                                a.quit();
                            }
                        }
                    }))
                }
                Some(1) => {
                    act = Some(Box::new(|a: &mut EditApp| {
                        if a.terminal_running().is_some() {
                            a.prompt = Some(Prompt::QuitRunning);
                        } else {
                            a.allow_close = true;
                            a.quit();
                        }
                    }))
                }
                Some(_) => {}
                None => next = Some(Prompt::Quit),
            },
            Prompt::CloseTerminal(term) => {
                let running = self.term.tabs.iter().find(|t| t.id == term).and_then(|t| t.session.foreground()).unwrap_or_else(|| t!("terminal-a-program").to_string());
                let title = t!("ask-close-terminal-title", what = running.as_str());
                match dialog::confirm(ctx, id, &Question::danger(&title, keys::CLOSE_TERMINAL.words()).line(t!("ask-close-terminal-line")).letters()) {
                    Some(Answer::Yes) => {
                        let ctx = ctx.clone();
                        act = Some(Box::new(move |a: &mut EditApp| a.close_terminal(&ctx, term, true)))
                    }
                    Some(Answer::No) => {}
                    None => next = Some(Prompt::CloseTerminal(term)),
                }
            }
            Prompt::QuitRunning => {
                // The program may have finished while the question was up.
                let running = self.terminal_running().unwrap_or_else(|| t!("terminal-a-program").to_string());
                let title = t!("ask-quit-running-title", what = running.as_str());
                match dialog::confirm(ctx, id, &Question::danger(&title, t!("ask-quit-anyway")).line(t!("ask-quit-running-line")).letters()) {
                    Some(Answer::Yes) => {
                        act = Some(Box::new(|a: &mut EditApp| {
                            a.allow_close = true;
                            a.quit();
                        }))
                    }
                    Some(Answer::No) => {}
                    None => next = Some(Prompt::QuitRunning),
                }
            }
            Prompt::ReplaceInFiles { matches, files } => {
                let title = t!("ask-replace-title", matches = matches, files = files);
                match dialog::confirm(ctx, id, &Question::new(&title, t!("ask-replace")).line(t!("ask-replace-line"))) {
                    Some(Answer::Yes) => act = Some(Box::new(|a: &mut EditApp| a.replace_in_files())),
                    Some(Answer::No) => {}
                    None => next = Some(Prompt::ReplaceInFiles { matches, files }),
                }
            }
            Prompt::NewFile { folder, mut name } => {
                let where_ = if folder.is_empty() { ws.clone() } else { format!("{ws}/{folder}") };
                let line = t!("ask-new-file-line", folder = where_.as_str());
                match dialog::ask(ctx, id, &Question::new(t!("ask-new-file"), t!("ask-create")).line(&line), &mut name, "name.rs") {
                    Some(Answer::Yes) => act = Some(new_file(folder.clone(), name.clone())),
                    Some(Answer::No) => {}
                    None => next = Some(Prompt::NewFile { folder, name }),
                }
            }
            Prompt::NewFolder { folder, mut name } => {
                let where_ = if folder.is_empty() { ws.clone() } else { format!("{ws}/{folder}") };
                let line = t!("ask-new-folder-line", folder = where_.as_str());
                match dialog::ask(ctx, id, &Question::new(t!("ask-new-folder"), t!("ask-create")).line(&line), &mut name, t!("ask-folder-name")) {
                    Some(Answer::Yes) => {
                        let (folder, name) = (folder.clone(), name.clone());
                        act = Some(Box::new(move |a: &mut EditApp| a.make_folder(&folder, &name)));
                    }
                    Some(Answer::No) => {}
                    None => next = Some(Prompt::NewFolder { folder, name }),
                }
            }
            Prompt::Rename { rel, mut name } => {
                let line = t!("ask-rename-line", path = rel.as_str());
                match dialog::ask(ctx, id, &Question::new(t!("ask-rename"), t!("ask-rename")).line(&line), &mut name, t!("ask-new-name")) {
                    Some(Answer::Yes) => {
                        let (rel, name) = (rel.clone(), name.clone());
                        act = Some(Box::new(move |a: &mut EditApp| a.rename_path(&rel, &name)));
                    }
                    Some(Answer::No) => {}
                    None => next = Some(Prompt::Rename { rel, name }),
                }
            }
            Prompt::RenameSymbol { path, ch, old, mut name } => {
                let title = t!("ask-rename-symbol-title", name = old.as_str());
                match dialog::ask(ctx, id, &Question::new(&title, t!("ask-rename")).line(t!("ask-rename-symbol-line")), &mut name, t!("ask-new-name")) {
                    Some(Answer::Yes) => {
                        let (path, old, name) = (path.clone(), old.clone(), name.clone());
                        act = Some(Box::new(move |a: &mut EditApp| a.rename_ask(path, ch, old, name)));
                    }
                    Some(Answer::No) => {}
                    None => next = Some(Prompt::RenameSymbol { path, ch, old, name }),
                }
            }
            Prompt::EditPreview { title: head, edit, utf8, rows, stamp } => {
                let files = edit.iter().filter(|f| !f.edits.is_empty()).count();
                let changes: usize = edit.iter().map(|f| f.edits.len()).sum();
                let closed = edit.iter().filter(|f| !f.edits.is_empty() && !names_paths.contains(&f.path)).count();
                let mut sub = t!("ask-edits", changes = changes, files = files);
                if closed > 0 {
                    sub = format!("{sub} {}", t!("ask-edits-opening", count = closed));
                }
                let retro = rivet_look::style::retro(ctx);
                let answer = dialog::confirm_with(ctx, id, &Question::new(&head, t!("ask-rename")).line(&sub), |ui| {
                    let v = ui.visuals().clone();
                    let mono = egui::FontId::monospace(12.5);
                    let list = egui::Frame::NONE.fill(palette::mix(v.window_fill, v.text_color(), 0.04)).corner_radius(corner(retro, r_md()));
                    let list = if retro { list.stroke(Stroke::new(1.5, retro_line(&v))) } else { list };
                    list.inner_margin(egui::Margin::same(10)).show(ui, |ui| {
                        egui::ScrollArea::vertical().id_salt("edit-preview").max_height(280.0).auto_shrink([false, true]).show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            let mut last = String::new();
                            for (file, line, before, after) in &rows {
                                if *file != last {
                                    if !last.is_empty() {
                                        ui.add_space(6.0);
                                    }
                                    ui.label(egui::RichText::new(file).strong().color(v.strong_text_color()));
                                    last = file.clone();
                                }
                                ui.label(egui::RichText::new(format!("{line:>5}  {before}")).font(mono.clone()).color(v.weak_text_color()).strikethrough());
                                ui.label(egui::RichText::new(format!("{line:>5}  {after}")).font(mono.clone()).color(v.text_color()));
                            }
                        });
                    });
                });
                match answer {
                    Some(Answer::Yes) => act = Some(Box::new(move |a: &mut EditApp| a.apply_edit(edit, utf8, Some(&stamp)))),
                    Some(Answer::No) => {}
                    None => next = Some(Prompt::EditPreview { title: head, edit, utf8, rows, stamp }),
                }
            }
            Prompt::Discard { tracked, untracked } => {
                let all: Vec<&String> = tracked.iter().chain(&untracked).collect();
                let name = |p: &String| p.rsplit('/').next().unwrap_or(p).to_string();
                let (head, sub, yes) = match (tracked.len(), untracked.len()) {
                    (1, 0) => (t!("ask-discard-one-title", name = name(&tracked[0])), t!("ask-discard-one-line").to_string(), t!("ask-discard-changes")),
                    (0, 1) => (t!("ask-delete-untracked-title", name = name(&untracked[0])), t!("ask-delete-untracked-line").to_string(), t!("ask-delete-file")),
                    (t, 0) => (t!("ask-discard-many-title", count = t), t!("ask-discard-many-line").to_string(), t!("ask-discard-changes")),
                    (t, u) => (t!("ask-discard-many-title", count = all.len()), t!("ask-discard-mixed-line", tracked = t, untracked = u), t!("ask-discard-all")),
                };
                match dialog::confirm(ctx, id, &Question::danger(&head, yes).line(&sub)) {
                    Some(Answer::Yes) => {
                        act = Some(Box::new(move |a: &mut EditApp| {
                            a.git.run(crate::vcs::Op::Discard { tracked, untracked });
                        }))
                    }
                    Some(Answer::No) => {}
                    None => next = Some(Prompt::Discard { tracked, untracked }),
                }
            }
            Prompt::Trash { rel, dir } => {
                let name = rel.rsplit('/').next().unwrap_or(&rel).to_string();
                let title = t!("ask-trash-title", name = name.as_str());
                let line = if dir { t!("ask-trash-folder-line") } else { t!("ask-trash-file-line") };
                match dialog::confirm(ctx, id, &Question::danger(&title, t!("ask-trash")).line(line)) {
                    Some(Answer::Yes) => {
                        let r = rel.clone();
                        act = Some(Box::new(move |a: &mut EditApp| a.trash_path(&r)));
                    }
                    Some(Answer::No) => {}
                    None => next = Some(Prompt::Trash { rel, dir }),
                }
            }
        }
        self.prompt = next;
        if let Some(f) = act {
            f(self);
        }
    }

    fn quit(&mut self) {
        // Asked from inside the window: close it (the close request is let through now).
        self.prompt = None;
        QUIT.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

/// A question with three answers: save (the action), lose the changes, or keep going. Esc or a
/// click outside answers the third; Return with nothing focused, the first.
fn three(ctx: &egui::Context, title: &str, line: &str, labels: [&str; 3]) -> Option<usize> {
    let q = dialog::Question::new(title, labels[0]).line(line).no(labels[2]);
    dialog::choose(ctx, "edit-three", &q, labels[1]).map(|c| match c {
        dialog::Choice::Yes => 0,
        dialog::Choice::Lose => 1,
        dialog::Choice::Keep => 2,
    })
}

/// Something a question's answer does to the app.
type Act = Box<dyn FnOnce(&mut EditApp)>;

/// Set when the window should close (read each frame by `main`'s close check).
pub(crate) static QUIT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn new_file(folder: String, name: String) -> Act {
    Box::new(move |a: &mut EditApp| {
        let name = name.trim().trim_start_matches('/');
        let Some(root) = a.root.clone() else { return };
        if name.is_empty() || name.contains("..") {
            return;
        }
        let p = root.join(&folder).join(name);
        if p.exists() {
            a.open_file(&p);
            return;
        }
        if crate::settings::NO_SAVE.load(std::sync::atomic::Ordering::Relaxed) && std::env::var_os("RIVET_EDIT_WRITE").is_none() {
            return;
        }
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        match std::fs::write(&p, "") {
            Ok(()) => {
                a.rescan();
                a.open_file(&p);
            }
            Err(e) => a.note = Some((t!("msg-make-failed", path = p.display().to_string(), error = e.to_string()), true)),
        }
    })
}

/// Git's marks for the tree: changed files (by path in the workspace), and folders with any.
struct Marks<'a> {
    files: &'a HashMap<String, rivet_git::Change>,
    dirs: &'a HashSet<String>,
}

/// A folder (and what's in it) in the tree, then its files.
#[allow(clippy::too_many_arguments)]
fn tree(ui: &mut egui::Ui, folder: &str, depth: usize, folders: &[String], files: &[String], open_dirs: &HashSet<String>, folder_icons: &HashMap<String, Option<egui::TextureHandle>>, icons: &HashMap<String, Option<egui::TextureHandle>>, open: Option<&str>, marks: &Marks, pick: &mut Option<Pick>) {
    let parent_of = |f: &str| f.rsplit_once('/').map(|(p, _)| p.to_string()).unwrap_or_default();
    let v = ui.visuals().clone();
    let indent = list::INDENT;
    for sub in folders.iter().filter(|f| parent_of(f) == folder) {
        let name = sub.rsplit('/').next().unwrap_or(sub);
        let is_open = open_dirs.contains(sub);
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW_H), Sense::click());
        let resp = resp.role(Role::TreeItem, name).expanded(is_open);
        list::paint(ui.painter(), rect, &v, v.panel_fill, false, resp.hovered(), None);
        let x = rect.left() + 6.0 + depth as f32 * indent;
        let c = Pos2::new(x + 4.0, rect.center().y);
        list::paint_disclosure(ui.painter(), c, is_open, v.weak_text_color());
        if let Some(Some(t)) = folder_icons.get(sub) {
            paint_tex(ui.painter(), t, Rect::from_center_size(Pos2::new(x + 20.0, rect.center().y), Vec2::splat(16.0)), Color32::WHITE);
        }
        // A folder holding changes: a dot at the right, its name tinted.
        let changed = marks.dirs.contains(sub);
        let fg = if changed { palette::mix(v.text_color(), status(ui.ctx()).warning, 0.45) } else { v.text_color() };
        ui.painter().with_clip_rect(rect.with_max_x(rect.right() - 16.0)).text(Pos2::new(x + 32.0, rect.center().y), Align2::LEFT_CENTER, name, fonts::ui_font(13.0), fg);
        if changed {
            ui.painter().circle_filled(Pos2::new(rect.right() - 10.0, rect.center().y), 2.5, status(ui.ctx()).warning.gamma_multiply(0.8));
        }
        if resp.clicked() {
            *pick = Some(Pick::Fold(sub.clone()));
        }
        rivet_menu::context(&resp, |m| {
            let mut act = None;
            treemenu::tree_menu(m, sub, true, "", &mut act);
            if let Some(a) = act {
                *pick = Some(Pick::Menu(a));
            }
        });
        if is_open {
            let top = rect.bottom();
            let guide = ui.painter().add(egui::Shape::Noop);
            tree(ui, sub, depth + 1, folders, files, open_dirs, folder_icons, icons, open, marks, pick);
            let bottom = ui.min_rect().bottom();
            if bottom > top + 1.0 {
                let col = palette::mix(v.panel_fill, v.text_color(), if v.dark_mode { 0.16 } else { 0.20 });
                ui.painter().set(guide, egui::Shape::line_segment([Pos2::new(c.x, top + 2.0), Pos2::new(c.x, bottom - 4.0)], Stroke::new(1.0, col)));
            }
        }
    }
    for f in files.iter().filter(|f| parent_of(f) == folder) {
        let name = f.rsplit('/').next().unwrap_or(f);
        let on = open == Some(f.as_str());
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW_H), Sense::click());
        let resp = resp.role(Role::TreeItem, name).selected(on);
        let ink = list::paint(ui.painter(), rect, &v, v.panel_fill, on, resp.hovered(), None);
        let x = rect.left() + 6.0 + depth as f32 * indent + 12.0;
        if let Some(Some(t)) = icons.get(name) {
            paint_tex(ui.painter(), t, Rect::from_center_size(Pos2::new(x + 8.0, rect.center().y), Vec2::splat(16.0)), Color32::WHITE);
        }
        // Git: changed files tinted, with their letter at the right (as VS Code shows them).
        let mark = marks.files.get(f.as_str()).copied();
        let base = ink.text;
        let fg = match mark {
            Some(c) => palette::mix(base, super::scm::change_color(ui.ctx(), c), 0.6),
            None => base,
        };
        let right = if mark.is_some() { rect.right() - 22.0 } else { rect.right() };
        ui.painter().with_clip_rect(rect.with_max_x(right)).text(Pos2::new(x + 22.0, rect.center().y), Align2::LEFT_CENTER, name, fonts::ui_font(13.0), fg);
        if let Some(c) = mark {
            ui.painter().text(Pos2::new(rect.right() - 11.0, rect.center().y), Align2::CENTER_CENTER, c.letter(), fonts::ui_font(11.5), super::scm::change_color(ui.ctx(), c));
        }
        let tip = match mark {
            Some(c) => format!("{f} · {}\n{}", c.words(), t!("side-file-tip")),
            None => format!("{f}\n{}", t!("side-file-tip")),
        };
        let resp = resp.described(tip.clone()).on_hover_text(tip);
        rivet_menu::context(&resp, |m| {
            let mut act = None;
            treemenu::tree_menu(m, f, false, "", &mut act);
            if let Some(a) = act {
                *pick = Some(Pick::Menu(a));
            }
        });
        if resp.double_clicked() || (resp.clicked() && ui.input(|i| i.modifiers.command)) {
            *pick = Some(Pick::Keep(f.clone()));
        } else if resp.clicked() {
            *pick = Some(Pick::File(f.clone()));
        }
    }
}

/// A quiet status bar word that can be clicked (a light box under the pointer).
fn status_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    let v = ui.visuals().clone();
    let g = ui.painter().layout_no_wrap(text.to_string(), egui::TextStyle::Body.resolve(ui.style()), v.weak_text_color());
    let (r, resp) = ui.allocate_exact_size(g.size() + Vec2::new(12.0, 4.0), Sense::click());
    let fg = if resp.hovered() {
        ui.painter().rect_filled(r, r_button(), v.widgets.hovered.weak_bg_fill);
        v.text_color()
    } else {
        v.weak_text_color()
    };
    ui.painter().galley(r.center() - g.size() / 2.0, g, fg);
    resp.role(Role::Button, text).on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// The number of changed files on the Git tab, in a small accent pill over its corner.
fn count_badge(ui: &egui::Ui, v: &egui::Visuals, tab: Rect, n: usize) {
    let text = if n > 99 { "99+".to_string() } else { n.to_string() };
    let g = ui.painter().layout_no_wrap(text, fonts::ui_font(9.5), v.selection.stroke.color);
    let size = Vec2::new((g.size().x + 6.0).max(14.0), 14.0);
    let r = Rect::from_center_size(Pos2::new(tab.right() - 3.0, tab.top() + 3.0), size);
    let r = Rect::from_min_size(Pos2::new(r.min.x.round(), r.min.y.round()), size);
    let stroke = if rivet_look::style::retro(ui.ctx()) { Stroke::new(1.0, retro_ink(v)) } else { Stroke::NONE };
    ui.painter().rect(r, r.height() / 2.0, v.selection.bg_fill, stroke, egui::StrokeKind::Inside);
    ui.painter().galley(r.center() - g.size() / 2.0, g, v.selection.stroke.color);
}
