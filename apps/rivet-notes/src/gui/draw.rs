//! Drawing: the toolbar, the sidebar (folders or tags), the note (properties and text), the
//! welcome screen, the small questions and Preferences.

use rivet_i18n::t;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use eframe::egui::{self, Align2, Color32, Key, Pos2, Rect, Sense, Stroke, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::dialog::{self, Answer, Question};
use rivet_look::glyphs::{self, Glyph};
use rivet_look::icon::Icon;
use rivet_look::search::{self, SearchBox};
use rivet_look::theme::{paint_tex, r_lg, r_md, r_sm, selected_text, selected_tile, selected_weak, status};
use rivet_look::{builtin_icons, fonts, highlight, list, palette, sidebar, toolbar};

use crate::keys;

use super::*;

const ROW_H: f32 = list::ROW;

/// What a sidebar row (or its right-click menu) asks for.
enum Pick {
    Note(PathBuf),
    Fold(String),
    Folder(String),
    NewNote(String),
    NewFolder(String),
    Rename(PathBuf),
    Duplicate(PathBuf),
    Trash(PathBuf),
    CopyPath(PathBuf),
    ShowInFiles(PathBuf),
    /// Share a note by link, through Burrow Bubble.
    Share(PathBuf),
    /// Show only notes with this tag (in the search field).
    OnlyTag(String),
    /// Fold (true) or open everything in a panel.
    FoldAll(bool, Browse),
    Reload,
    /// Move a note or folder into a folder (vault-relative; empty: the top of the vault).
    MoveTo(PathBuf, String),
    /// A whole layout (from a menu).
    Preset(crate::layout::Layout),
    /// Show this tab.
    ShowTab(Browse),
    /// A panel dropped on a slot.
    MovePanel(Browse, usize, crate::layout::Zone),
    /// Fold or open a pane (its key).
    FoldSlot(String),
}

/// The panel being dragged by its title.
#[derive(Clone, Copy)]
struct PanelDrag(Browse);

/// The vault-relative folder a note or folder is in (for "here").
fn rel_folder(root: &Path, p: &Path, is_dir: bool) -> String {
    let dir = if is_dir { p } else { p.parent().unwrap_or(root) };
    dir.strip_prefix(root).map(|r| r.to_string_lossy().replace('\\', "/")).unwrap_or_default()
}

/// Where the sidebar says whether the open vault's notes can be shared by link.
const CAN_LINK: &str = "notes-can-link";

/// Where the sidebar finds the keys of the actions its menus show (set each frame).
const KEYMAP: &str = "notes-sidebar-keys";

/// The key an action has now, for the sidebar.
fn side_key(ctx: &egui::Context, a: &rivet_look::keys::Action) -> String {
    ctx.data(|d| d.get_temp::<rivet_look::keys::Keymap>(egui::Id::unique(KEYMAP))).map(|k| k.shown(a)).unwrap_or_default()
}

/// [side_key] for a menu's row.
fn menu_key(m: &mut rivet_menu::Menus, a: &rivet_look::keys::Action) -> String {
    m.ui().map(|ui| side_key(ui.ctx(), a)).unwrap_or_default()
}

/// Right-click on a note.
fn note_menu(m: &mut rivet_menu::Menus, root: &Path, n: &Note, pick: &mut Option<Pick>) {
    if m.item(t!("side-open"), "", true) {
        *pick = Some(Pick::Note(n.path.clone()));
    }
    m.separator();
    let here = rel_folder(root, &n.path, false);
    let key = menu_key(m, &keys::NEW_NOTE);
    if m.item(t!("side-new-note"), &key, true) {
        *pick = Some(Pick::NewNote(here.clone()));
    }
    let key = menu_key(m, &keys::NEW_FOLDER);
    if m.item(t!("side-new-folder"), &key, true) {
        *pick = Some(Pick::NewFolder(here));
    }
    m.separator();
    let key = menu_key(m, &keys::RENAME);
    if m.item(t!("side-rename"), &key, true) {
        *pick = Some(Pick::Rename(n.path.clone()));
    }
    if m.item(t!("side-duplicate"), "", true) {
        *pick = Some(Pick::Duplicate(n.path.clone()));
    }
    let key = menu_key(m, &keys::TRASH);
    if m.item(t!("side-trash"), &key, true) {
        *pick = Some(Pick::Trash(n.path.clone()));
    }
    m.separator();
    // Only for a vault that syncs with Burrow Bubble (set by the sidebar each frame).
    let can_link = m.ui().is_some_and(|ui| ui.ctx().data(|d| d.get_temp::<bool>(egui::Id::unique(CAN_LINK))).unwrap_or(false));
    if can_link && m.item(t!("side-share"), "", true) {
        *pick = Some(Pick::Share(n.path.clone()));
    }
    if m.item(t!("side-copy-location"), "", true) {
        *pick = Some(Pick::CopyPath(n.path.clone()));
    }
    if m.item(t!("side-show-in-folder"), "", true) {
        *pick = Some(Pick::ShowInFiles(n.path.clone()));
    }
}

/// Right-click on a folder.
fn folder_menu(m: &mut rivet_menu::Menus, root: &Path, rel: &str, open: bool, pick: &mut Option<Pick>) {
    let path = root.join(rel);
    if m.item(if open { t!("side-collapse") } else { t!("side-expand") }, "", true) {
        *pick = Some(Pick::Fold(rel.to_string()));
    }
    m.separator();
    let key = menu_key(m, &keys::NEW_NOTE);
    if m.item(t!("side-new-note"), &key, true) {
        *pick = Some(Pick::NewNote(rel.to_string()));
    }
    let key = menu_key(m, &keys::NEW_FOLDER);
    if m.item(t!("side-new-folder"), &key, true) {
        *pick = Some(Pick::NewFolder(rel.to_string()));
    }
    m.separator();
    if m.item(t!("side-rename"), "", true) {
        *pick = Some(Pick::Rename(path.clone()));
    }
    if m.item(t!("side-trash"), "", true) {
        *pick = Some(Pick::Trash(path.clone()));
    }
    m.separator();
    if m.item(t!("side-copy-location"), "", true) {
        *pick = Some(Pick::CopyPath(path.clone()));
    }
    if m.item(t!("side-open-in-files"), "", true) {
        *pick = Some(Pick::ShowInFiles(path));
    }
}

impl NotesApp {
    pub(super) fn draw(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let v = ctx.global_style().visuals.clone();
        // Zen mode: only the note (the bar at the top edge is drawn over it).
        let zen = self.zen.is_some();
        // With the menus on the panel (Rivet Shell's app menu), the window leaves its bar out.
        if !zen && self.appmenu.placement(self.s.show_menubar) == rivet_menu::Placement::Bar {
            let bar = egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin::symmetric(6, 2));
            egui::Panel::top("menubar").show_separator_line(false).frame(bar).show(ui, |ui| {
                egui::MenuBar::new().ui(ui, |ui| self.menus(&mut rivet_menu::Menus::draw(ui), ctx));
            });
        }
        if !zen {
            toolbar::panel("toolbar", v.panel_fill).show(ui, |ui| self.toolbar(ui));
        }
        let st = egui::Frame::new().fill(v.panel_fill).inner_margin(egui::Margin { left: 14, right: 14, top: 4, bottom: 6 });
        let statusbar = self.s.show_statusbar && !zen;
        if statusbar {
            egui::Panel::bottom("status").show_separator_line(false).frame(st).show(ui, |ui| self.status_line(ui));
        }
        let sidebar = self.s.show_sidebar && self.vault.is_some() && !zen;
        if sidebar {
            let side = egui::Frame::new().fill(v.panel_fill).inner_margin(egui::Margin { left: 10, right: 8, top: 0, bottom: 4 });
            egui::Panel::left("notes-side").show_separator_line(false).frame(side).resizable(true).default_size(sidebar::TREE_WIDTH).size_range(190.0..=460.0).show(ui, |ui| self.sidebar(ui));
        }
        let peek = self.s.show_peek && self.vault.is_some() && !zen;
        if peek {
            let side = egui::Frame::new().fill(v.panel_fill).inner_margin(egui::Margin { left: 2, right: 12, top: 0, bottom: 4 });
            egui::Panel::right("notes-peek").show_separator_line(false).frame(side).resizable(true).default_size(if std::env::var("RIVET_NOTES_PEEK").as_deref() == Ok("narrow") { 220.0 } else { sidebar::TREE_WIDTH }).size_range(220.0..=420.0).show(ui, |ui| self.peek(ui));
        }
        let main = if zen {
            egui::Frame::new().fill(v.extreme_bg_color)
        } else {
            let left = if sidebar { 0 } else { 12 };
            let right = if peek { 6 } else { 12 };
            let bottom = if statusbar { 0 } else { 12 };
            egui::Frame::new().fill(v.panel_fill).inner_margin(egui::Margin { left, right, top: 0, bottom })
        };
        egui::CentralPanel::default().frame(main).show(ui, |ui| {
            let r = ui.max_rect();
            ui.painter().rect_filled(r, r_lg(), v.extreme_bg_color);
            // The note's page; centered text keeps to a column in the middle of it.
            // The breadcrumbs sit near the page's top edge.
            // In Zen mode the text starts clear of the bar that comes down from the top edge.
            let top = if zen {
                super::zen::BAR_H + 14.0
            } else if self.s.show_breadcrumbs && self.doc.is_some() {
                10.0
            } else {
                18.0
            };
            let page = Rect::from_min_max(r.min + Vec2::new(28.0, top), r.max - Vec2::new(28.0, 18.0));
            self.page_rect = page;
            // The Todos page has its own width; a note its own or the default.
            let todos_shown = self.todo_page && self.s.super_todos;
            let centered = zen || if todos_shown { self.s.todo_centered } else { self.comparing.is_none() && self.doc.as_ref().is_some_and(|d| self.s.centered_for(&d.path)) };
            let col = if centered {
                let w = page.width().min(super::peek::CENTERED_WIDTH * fonts::scale().max(1.0));
                Rect::from_min_max(Pos2::new(page.center().x - w / 2.0, page.top()), Pos2::new(page.center().x + w / 2.0, page.bottom()))
            } else {
                page
            };
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(col).layout(egui::Layout::top_down(egui::Align::Min)));
            if self.vault.is_none() {
                self.welcome(&mut child);
            } else if self.graph_open && !zen {
                self.graph_page(&mut ui.new_child(egui::UiBuilder::new().max_rect(r).layout(egui::Layout::top_down(egui::Align::Min))));
            } else if self.todo_page && self.s.super_todos {
                self.todos_page(&mut child);
            } else if self.comparing.is_some() {
                self.resolve_view(&mut child);
            } else if self.doc.is_some() {
                self.conflict_banner(&mut child);
                self.editor(&mut child);
            } else {
                if self.notes.iter().all(|n| self.is_template(n)) {
                    if rivet_look::empty::page(&mut child, None, t!("empty-title"), t!("empty-line"), t!("empty-new")) {
                        self.prompt = Some(Prompt::NewNote { folder: self.current_folder.clone(), title: String::new() });
                    }
                } else {
                    let c = r.center();
                    let weak = v.weak_text_color();
                    let pick = if sidebar { t!("empty-pick-left") } else { t!("empty-pick-quick") };
                    child.painter().text(c - Vec2::new(0.0, 10.0), Align2::CENTER_CENTER, pick, fonts::ui_font(15.0), v.text_color());
                    child.painter().text(c + Vec2::new(0.0, 14.0), Align2::CENTER_CENTER, t!("empty-or-new"), fonts::ui_font(12.5), weak);
                }
            }
        });
        // Without the status bar, a problem shows over the bottom of the window (click to hide).
        if !statusbar && let Some((m, true)) = self.note_msg.clone() {
            let r = egui::Area::new(egui::Id::unique("notes-problem")).order(rivet_look::windows::OVER_CONTENT).anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -18.0)).show(ctx, |ui| {
                egui::Frame::popup(ui.style()).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(14, 8)).show(ui, |ui| {
                    ui.label(egui::RichText::new(m).color(status(ctx).danger)).announce();
                });
            });
            if r.response.interact(Sense::CLICK).role(Role::Button, t!("msg-hide")).on_hover_text(t!("msg-hide-tip")).clicked() {
                self.note_msg = None;
            }
        }
        self.resolved_notice(ctx);
        self.zen_bar(ctx);
        self.reading_view(ctx);
        self.link_question(ctx);
        self.quick_panel(ctx);
        self.prompts(ctx);
        if let Some(p) = self.share.as_mut()
            && !p.show(ctx)
        {
            self.share = None;
        }
        if self.prefs_open {
            self.prefs_window(ctx);
        }
    }

    // ---------------------------------------------------------------- toolbar

    fn toolbar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let full = ui.max_rect();
        let mut left_end = full.left();
        let mut right_start = full.right();
        let row = ui
            .horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = toolbar::SPACING;
                if self.appmenu.placement(self.s.show_menubar) == rivet_menu::Placement::Hamburger {
                    let ctx = ui.ctx().clone();
                    rivet_menu::hamburger(ui, t!("toolbar-menu"), |m| self.menus(m, &ctx));
                }
                let has_vault = self.vault.is_some();
                // The left sidebar, right after the menu (Peek's button mirrors it at the far right).
                let side_icon = self.icon(&ctx, &["sidebar-show-symbolic", "view-left-pane-symbolic"], 16.0);
                if toolbar::icon_button(ui, icon_or(&side_icon, Glyph::Sidebar), "", &self.tip(t!("toolbar-sidebar"), &keys::SIDEBAR), has_vault, false, true, toolbar::BUTTON).clicked() {
                    self.s.show_sidebar = !self.s.show_sidebar;
                    self.s.save();
                }
                // New note: a plus, after the sidebar button.
                let add_icon = self.icon(&ctx, &["list-add-symbolic", "tab-new-symbolic"], 16.0);
                let r = if self.s.daily_notes && has_vault {
                    // With daily notes on, the plus offers both.
                    let (new_key, daily_key) = (self.s.keys.shown(&keys::NEW_NOTE), self.s.keys.shown(&keys::DAILY_NOTE));
                    let tip = match (new_key.is_empty(), daily_key.is_empty()) {
                        (false, false) => t!("toolbar-new-or-daily-keys", new = new_key.as_str(), daily = daily_key.as_str()),
                        _ => t!("toolbar-new-or-daily").to_string(),
                    };
                    toolbar::icon_menu_button(ui, icon_or(&add_icon, Glyph::Add), "", &tip, true, |ui| {
                        let m = &mut rivet_menu::Menus::popup(ui);
                        if m.item(t!("toolbar-new-note"), &new_key, true) {
                            self.prompt = Some(Prompt::NewNote { folder: self.current_folder.clone(), title: String::new() });
                        }
                        if m.item(t!("toolbar-daily-note"), &daily_key, true) {
                            self.daily_note();
                        }
                    })
                } else {
                    let r = toolbar::icon_button(ui, icon_or(&add_icon, Glyph::Add), "", &self.tip(t!("toolbar-new-note-tip"), &keys::NEW_NOTE), has_vault, false, true, toolbar::BUTTON);
                    if r.clicked() {
                        self.prompt = Some(Prompt::NewNote { folder: self.current_folder.clone(), title: String::new() });
                    }
                    r
                };
                left_end = r.rect.right();
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // Peek, at the far right.
                    let peek_icon = self.icon(&ctx, &["sidebar-show-right-symbolic", "view-right-pane-symbolic", "dialog-information-symbolic"], 16.0);
                    if toolbar::icon_button(ui, icon_or(&peek_icon, Glyph::Info), "", &self.tip(t!("toolbar-peek"), &keys::PEEK), has_vault, false, true, toolbar::BUTTON).clicked() {
                        self.s.show_peek = !self.s.show_peek;
                        self.s.save();
                    }
                    // The vault's graph, beside Peek.
                    let graph_icon = self.icon(&ctx, &["rivet-graph-symbolic", "network-workgroup-symbolic"], 16.0);
                    let graph: toolbar::Icon = graph_icon.as_ref().into();
                    if toolbar::icon_button(ui, graph, t!("toolbar-graph"), &self.tip(t!("toolbar-graph"), &keys::GRAPH), has_vault, false, true, toolbar::BUTTON).clicked() {
                        self.toggle_graph(false);
                    }
                    // The Todos page (with super todos on).
                    if self.s.super_todos {
                        let todo_icon = self.icon(&ctx, &["checkbox-checked-symbolic", "object-select-symbolic", "emblem-ok-symbolic"], 16.0);
                        if toolbar::icon_button(ui, icon_or(&todo_icon, Glyph::Check), "", t!("toolbar-todos"), has_vault, self.todo_page, true, toolbar::BUTTON).clicked() {
                            self.save_now();
                            self.todo_page = !self.todo_page;
                        }
                    }
                    right_start = ui.min_rect().left();
                });
            })
            .response
            .rect;
        // Search, centred on the window (and kept clear of the buttons either side).
        let cx = full.center().x;
        let room = ((cx - left_end).min(right_start - cx) - 12.0) * 2.0;
        let w = room.min(560.0);
        if w < 120.0 {
            return;
        }
        let rect = Rect::from_center_size(Pos2::new(cx, row.center().y), Vec2::new(w, search::HEIGHT));
        let find = self.icon(&ctx, &["edit-find-symbolic", "system-search-symbolic"], 14.0);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
        SearchBox::new(&mut self.search, "notes-search", t!("toolbar-search")).width(w).icon(find.as_ref()).enabled(self.vault.is_some()).show(&mut child);
    }

    fn status_line(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let v = ui.visuals().clone();
        let vault_icon = self.icon(&ctx, &["vault-symbolic", "folder-symbolic"], 14.0);
        ui.horizontal(|ui| {
            if let Some(path) = self.vault.clone() {
                ui.spacing_mut().item_spacing.x = 6.0;
                if let Some(t) = &vault_icon {
                    ui.add(egui::Image::from_texture(t).fit_to_exact_size(Vec2::splat(14.0)).tint(v.weak_text_color()));
                }
                ui.label(egui::RichText::new(self.vault_name()).color(v.weak_text_color())).on_hover_text(t!("status-vault-tip", path = path.display().to_string()));
            }
            // Only problems show here (no activity); they stay until the next one.
            if let Some((m, true)) = &self.note_msg {
                ui.add_space(10.0);
                ui.label(egui::RichText::new(m).color(status(&ctx).danger));
            }
            let todos_shown = self.todo_page && self.s.super_todos;
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // The open vault's sync with Burrow Bubble.
                if let Some(vault) = self.vault.clone() {
                    let (conflicts, obvious) = self.conflict_rows();
                    if let Some(s) = self.cloud.sync_status(&vault, &self.s.vaults, conflicts, obvious) {
                        match burrow_bubble_client::ui::sync_status::show(ui, &s) {
                            Some(burrow_bubble_client::ui::sync_status::Pressed::SyncNow) => self.cloud.kick(),
                            Some(burrow_bubble_client::ui::sync_status::Pressed::Preferences) => {
                                self.prefs_open = true;
                                self.prefs_page = super::prefs::Page::Cloud;
                            }
                            Some(burrow_bubble_client::ui::sync_status::Pressed::Resolve(i)) => {
                                if let Some(p) = s.conflicts.get(i).and_then(|c| c.path.clone()) {
                                    self.start_resolve(&p);
                                }
                            }
                            Some(burrow_bubble_client::ui::sync_status::Pressed::ResolveAll) => self.resolve_all(ui.input(|i| i.time)),
                            None => {}
                        }
                    }
                }
                if let Some(d) = self.doc.as_ref().filter(|_| !todos_shown) {
                    let words = d.body.split_whitespace().count();
                    ui.label(egui::RichText::new(t!("status-words", count = words)).color(v.weak_text_color()));
                }
                self.plugin_status(ui);
            });
        });
    }

    // ---------------------------------------------------------------- sidebar

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let folder_icon = self.icon(&ctx, &["folder", "inode-directory"], 16.0);
        let note_icon = self.icon(&ctx, &["text-markdown", "text-x-markdown", "text-x-generic"], 16.0);
        let tag_icon = self.icon(&ctx, &["tag-symbolic", "bookmark-new-symbolic", "starred-symbolic"], 14.0);
        let template_icon = self.icon(&ctx, &["folder-templates", "folder"], 16.0);
        let open = self.doc.as_ref().map(|d| d.path.clone());
        let mut pick: Option<Pick> = None;
        let root = self.vault.clone().unwrap_or_default();
        let can_link = self.cloud.links(&root);
        ctx.data_mut(|d| d.insert_temp(egui::Id::unique(CAN_LINK), can_link));
        ctx.data_mut(|d| d.insert_temp(egui::Id::unique(KEYMAP), self.s.keys.clone()));
        let notes: Vec<Note> = self.notes.iter().filter(|n| self.matches(n)).cloned().collect();
        let searching = !self.search.trim().is_empty();
        let collapsed: BTreeSet<String> = self.s.collapsed.iter().cloned().collect();
        let data = SideData { notes, folders: self.folders.clone(), tags: self.tag_counts(), collapsed, open, root: root.clone(), current: self.current_folder.clone(), folder_icon, note_icon, tag_icon, templates: self.s.templates_folder.trim_matches('/').to_string(), template_icon };
        let layout = self.s.layout.clone();
        ui.add_space(2.0);
        if searching {
            plain_header(ui, &t!("side-found", count = data.notes.len()));
            egui::ScrollArea::vertical().id_salt("side-search").auto_shrink([false, false]).show(ui, |ui| {
                for n in &data.notes {
                    note_row(ui, n, 0, data.open.as_ref() == Some(&n.path), &data.note_icon, true, &mut pick, &data.root);
                }
            });
        } else {
            // The slots, top to bottom. Each has a title bar (tabs when it holds several panels),
            // then its panel; a line between two slots drags to share the room.
            let n = layout.slots.len();
            let total = ui.available_height();
            let header_h = 30.0;
            let handle_h = 8.0;
            let folded: Vec<bool> = layout.slots.iter().enumerate().map(|(i, s)| i > 0 && data.collapsed.contains(&crate::layout::fold_key(s))).collect();
            let last_h = if n > 1 && !folded[n - 1] { (total * layout.split).clamp(90.0, (total - 150.0).max(90.0)) } else { 0.0 };
            let mut rects: Vec<(Rect, Rect)> = Vec::new();
            for (i, slot) in layout.slots.iter().enumerate() {
                if i > 0 {
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), handle_h), Sense::DRAG);
                    let resp = resp.role(Role::Splitter, t!("side-splitter"));
                    let v = ui.visuals();
                    let col = if resp.hovered() || resp.dragged() { v.selection.bg_fill } else { v.widgets.noninteractive.bg_stroke.color };
                    ui.painter().line_segment([Pos2::new(r.left() + 6.0, r.center().y), Pos2::new(r.right() - 6.0, r.center().y)], Stroke::new(if resp.dragged() { 2.0 } else { 1.0 }, col));
                    if n == 2 && !folded[1] {
                        let resp = resp.on_hover_cursor(egui::CursorIcon::ResizeVertical).on_hover_text(t!("side-splitter-tip"));
                        if resp.dragged() && total > 0.0 {
                            self.s.layout.split = (self.s.layout.split - resp.drag_delta().y / total).clamp(0.15, 0.85);
                        }
                        if resp.drag_stopped() {
                            self.s.save();
                        }
                    }
                }
                let fold = if i > 0 { Some(!folded[i]) } else { None };
                let hdr = slot_header(ui, i, slot, fold, n > 1, &mut pick);
                if folded[i] {
                    rects.push((hdr, hdr));
                    continue;
                }
                let kind = slot.shown();
                let mut sa = egui::ScrollArea::vertical().id_salt(("side-slot", crate::layout::id(kind))).auto_shrink([false, false]);
                if i + 1 < n {
                    // This slot gets what the last one leaves.
                    let h = (total - header_h * n as f32 - handle_h * (n - 1) as f32 - last_h).max(60.0);
                    sa = sa.max_height(h).min_scrolled_height(h);
                }
                let out = sa.show(ui, |ui| panel(ui, kind, &data, &mut pick));
                rects.push((hdr, out.inner_rect));
            }
            // A panel being dragged by its title: where it would land, and the drop.
            if let Some(drag) = egui::DragAndDrop::payload::<PanelDrag>(&ctx)
                && let Some(pos) = ctx.pointer_hover_pos()
            {
                use crate::layout::Zone;
                let v = ui.visuals().clone();
                let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::unique("panel-drop")));
                let target = rects.iter().enumerate().find(|(_, (h, b))| h.union(*b).contains(pos)).map(|(i, (h, b))| {
                    let zone = if h.contains(pos) || h == b {
                        Zone::Join
                    } else if pos.y < b.top() + b.height() * 0.3 {
                        Zone::Above
                    } else if pos.y > b.bottom() - b.height() * 0.3 {
                        Zone::Below
                    } else {
                        Zone::Join
                    };
                    (i, *h, *b, zone)
                });
                if let Some((i, h, b, zone)) = target {
                    let mut test = layout.clone();
                    test.move_panel(drag.0, i, zone);
                    if test != layout {
                        let accent = v.selection.bg_fill;
                        match zone {
                            Zone::Join => {
                                let r = h.union(b).shrink(2.0);
                                painter.rect_filled(r, r_md(), accent.gamma_multiply(0.15));
                                painter.rect_stroke(r, r_md(), Stroke::new(2.0, accent), egui::StrokeKind::Inside);
                            }
                            Zone::Above => {
                                painter.line_segment([Pos2::new(h.left(), h.top() + 1.0), Pos2::new(h.right(), h.top() + 1.0)], Stroke::new(3.0, accent));
                            }
                            Zone::Below => {
                                painter.line_segment([Pos2::new(b.left(), b.bottom() - 1.0), Pos2::new(b.right(), b.bottom() - 1.0)], Stroke::new(3.0, accent));
                            }
                        }
                        if ctx.input(|i| i.pointer.any_released()) {
                            pick = Some(Pick::MovePanel(drag.0, i, zone));
                        }
                    }
                }
                // What's being carried, under the pointer.
                let text = match target.map(|t| t.3) {
                    Some(Zone::Join) => t!("side-drop-tab", panel = crate::layout::title(drag.0)),
                    Some(Zone::Above) => t!("side-drop-above", panel = crate::layout::title(drag.0)),
                    Some(Zone::Below) => t!("side-drop-below", panel = crate::layout::title(drag.0)),
                    None => crate::layout::title(drag.0).to_string(),
                };
                let g = painter.layout_no_wrap(text, fonts::ui_font(12.5), v.selection.stroke.color);
                let r = Rect::from_min_size(pos + Vec2::new(14.0, 10.0), g.size() + Vec2::new(16.0, 8.0));
                painter.rect_filled(r, r_sm(), v.selection.bg_fill);
                painter.galley(r.min + Vec2::new(8.0, 4.0), g, v.selection.stroke.color);
                if ctx.input(|i| i.pointer.any_released()) {
                    egui::DragAndDrop::clear_payload(&ctx);
                }
            }
        }
        drag_label(&ctx);
        match pick {
            Some(Pick::Note(p)) => self.open_note(&p),
            Some(Pick::Fold(k)) => {
                if let Some(i) = self.s.collapsed.iter().position(|x| *x == k) {
                    self.s.collapsed.remove(i);
                } else {
                    self.s.collapsed.push(k);
                }
                self.s.save();
            }
            Some(Pick::Folder(f)) => self.current_folder = f,
            Some(Pick::NewNote(f)) => self.prompt = Some(Prompt::NewNote { folder: f, title: String::new() }),
            Some(Pick::NewFolder(f)) => self.prompt = Some(Prompt::NewFolder { parent: f, name: String::new() }),
            Some(Pick::Rename(p)) => {
                let name = if p.is_dir() { p.file_name() } else { p.file_stem() }.map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                self.prompt = Some(Prompt::Rename { path: p, name });
            }
            Some(Pick::Duplicate(p)) => self.duplicate(&p),
            Some(Pick::Trash(p)) => self.prompt = Some(Prompt::Delete(p)),
            Some(Pick::Share(p)) => self.open_share(&p, &ctx),
            Some(Pick::CopyPath(p)) => {
                ctx.copy_text(p.display().to_string());
                self.note_msg = Some((t!("msg-location-copied").into(), false));
            }
            Some(Pick::ShowInFiles(p)) => {
                let dir = if p.is_dir() { p } else { p.parent().map(Path::to_path_buf).unwrap_or(p) };
                if let Err(e) = rivet_xdg::launch::open_url(&dir.to_string_lossy()) {
                    self.note_msg = Some((t!("msg-open-folder-failed", error = e.to_string()), true));
                }
            }
            Some(Pick::OnlyTag(t)) => self.search = format!("#{t}"),
            Some(Pick::FoldAll(fold, kind)) => {
                // Only that panel's groups: folders have plain names, tags start with #.
                let is_tag = |k: &String| k.starts_with('#');
                self.s.collapsed.retain(|k| k.starts_with("pane:") || if kind == Browse::Tags { !is_tag(k) } else { is_tag(k) });
                if fold {
                    match kind {
                        Browse::Folders => self.s.collapsed.extend(self.folders.clone()),
                        Browse::Tags => self.s.collapsed.extend(self.tag_counts().into_iter().map(|(t, _)| format!("#{}", t.to_lowercase())).chain(["#".to_string()])),
                    }
                }
                self.s.save();
            }
            Some(Pick::Preset(l)) => {
                let split = self.s.layout.split;
                self.s.layout = crate::layout::Layout { split, ..l };
                self.s.save();
            }
            Some(Pick::ShowTab(p)) => {
                self.s.layout.show(p);
                self.s.save();
            }
            Some(Pick::MovePanel(p, slot, zone)) => {
                self.s.layout.move_panel(p, slot, zone);
                self.s.save();
            }
            Some(Pick::FoldSlot(k)) => {
                if let Some(i) = self.s.collapsed.iter().position(|x| *x == k) {
                    self.s.collapsed.remove(i);
                } else {
                    self.s.collapsed.push(k);
                }
                self.s.save();
            }
            Some(Pick::Reload) => self.rescan(),
            Some(Pick::MoveTo(src, folder)) => self.move_into(&src, &folder),
            None => {}
        }
    }

    // ---------------------------------------------------------------- the note

    fn editor(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let v = ui.visuals().clone();
        let weak = v.weak_text_color();
        let vault = self.vault.clone().unwrap_or_default();
        let (accent_p, accent_s, accent_t) = {
            let a = self.look.accent(&self.choice());
            (a, builtin_icons::derive_secondary(a), builtin_icons::derive_tertiary(a))
        };
        let colors = highlight::colors(v.text_color(), v.extreme_bg_color, accent_p, accent_s, accent_t);
        let headings = self.heading_colors(&v);
        // Zen mode hides the properties, unless one is being added, renamed or typed in.
        let zen = self.zen.is_some();
        if let (Some(z), Some(d)) = (self.zen.as_mut(), self.doc.as_ref()) {
            let elsewhere = ctx.memory(|m| m.focused().is_some_and(|f| f != egui::Id::unique("note-body") && f != egui::Id::unique("note-title")));
            z.props_kept = d.new_prop.is_some() || d.renaming.is_some() || (z.props_kept && elsewhere);
        }
        let show_props = self.s.show_properties && self.zen.as_ref().is_none_or(|z| z.props_kept);
        // Zen mode can dim all but the paragraph being written.
        let dim_from = if zen && self.s.zen_dim { self.doc.as_ref().and_then(|d| super::zen::caret_byte(&ctx, &d.body)) } else { None };
        let editor_size = self.s.editor_size;
        let line_spacing = self.s.line_spacing;
        let now = ctx.input(|i| i.time);
        let mut edit: Option<EditCmd> = None;
        let mut fmt_pick: Option<rivet_md::format::Fmt> = None;
        let mut sel_rect: Option<(Rect, Rect, Rect)> = None;
        let page = self.page_rect;
        let todos_on = self.s.super_todos;
        let todo_tags = self.todo_tags();
        let live_on = self.s.live_mode;
        let journal_on = self.s.journal_blocks;
        let mut title_commit: Option<String> = None;
        let mut follow: Option<(String, Option<String>, bool)> = None;
        let mut bullet_act: Option<BulletAct> = None;
        let mut node_act: Option<NodeAct> = None;
        // An in-app window over the note (Preferences, About, Reading view): nothing the note
        // floats over the page (format bar, suggestions, a todo's popover) is drawn.
        let covered = self.prefs_open || self.reading.is_some();
        // The selected node's menu, asked for from the keyboard: where its dot is.
        let mut node_menu_key: Option<Pos2> = None;
        // The selected node moved with Up or Down: scrolled to.
        let mut node_moved = false;
        // A link picked from the list gave a block in another note an ID.
        let mut wrote_other = false;
        let daily_on = self.s.daily_notes;
        let show_crumbs = self.s.show_breadcrumbs && !zen;
        let memories = vault::is_rivet_memories(&vault);
        let vault_name = self.vault_name();
        let vault_icon = self.icon(&ctx, &["vault-symbolic", "folder-symbolic"], 13.0);
        // Pictures the note shows on lines of their own (live mode), fitted to the page.
        let images = if self.s.live_mode { self.note_pictures(&ctx, ui.available_width()) } else { Default::default() };
        // Code blocks plugins draw (API 3), laid out to the page.
        let (views, view_langs) = if self.s.live_mode { (self.live_views(&ctx, ui.available_width() - 8.0), self.view_langs()) } else { Default::default() };
        // Files dropped on the window go into the attachments folder, linked at the cursor.
        self.take_drops(&ctx);
        // Other notes' links to the open note's bullets, counted beside them.
        let linked = if live_on { self.bullet_links() } else { Default::default() };
        let cards = if live_on { self.link_cards() } else { Default::default() };
        let journal_key = std::mem::take(&mut self.journal_pending);
        let block_link_key = std::mem::take(&mut self.block_link_pending);
        let km = self.s.keys.clone();
        let reading_tip = self.tip(t!("note-reading-view"), &keys::READING_VIEW);
        let close_icon = self.icon(&ctx, &["window-close-symbolic"], 12.0);
        let read_icon = self.icon(&ctx, &["view-reveal-symbolic", "document-open-symbolic", "x-office-document-symbolic"], 14.0);
        let mut read_now = false;
        // The editing mode, for every note: a bolt in live mode, brackets in source mode.
        let (mode_names, mode_fallback, mode_tip): (&[&str], &str, &str) =
            if self.s.live_mode { (&["rivet-live-symbolic", "weather-storm-symbolic"], t!("note-mode-live"), t!("note-mode-live-tip")) } else { (&["rivet-source-symbolic", "text-x-script-symbolic", "code-context-symbolic"], "</>", t!("note-mode-source-tip")) };
        let mode_icon = self.icon(&ctx, mode_names, 14.0);
        let mut mode_now = false;
        // Reading view, at the right end of the note's header (not in Zen mode).
        // With the editing mode's button left of it: (mode clicked, reading view clicked).
        let header_buttons = |ui: &mut egui::Ui| {
            let size = Vec2::new(44.0 + 4.0, 22.0);
            ui.allocate_ui_with_layout(size, egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let mode = toolbar::icon_button(ui, mode_icon.as_ref(), mode_fallback, mode_tip, true, false, true, Vec2::splat(22.0)).clicked();
                let read = toolbar::icon_button(ui, read_icon.as_ref(), t!("note-read"), &reading_tip, true, false, true, Vec2::splat(22.0)).clicked();
                (mode, read)
            })
            .inner
        };
        let mut zoom_act: Option<ZoomAct> = None;
        let Some(d) = self.doc.as_mut() else { return };
        // ---- zoomed into a bullet: where it is, or out of it when it's gone
        let zoom = d.zoom.as_deref().and_then(|k| super::zoom::line_of(&d.body, k));
        if d.zoom.is_some() && zoom.is_none() {
            d.zoom = None;
            self.note_msg = Some((t!("msg-bullet-gone").into(), true));
        }
        let zoom = zoom.filter(|_| live_on && journal_on);
        if !journal_on {
            d.zoom = None;
            d.node = None;
        }
        let zoom_before = d.zoom.as_ref().map(|_| d.body.clone());
        // ---- a heading renamed in place: when the caret leaves it, links to it follow
        let mut heading_renamed: Option<(usize, String, String)> = None;
        {
            let body_id = egui::Id::unique("note-body");
            let heading_words = |body: &str, n: usize| body.split('\n').nth(n).filter(|l| crate::live::heading_level(l) > 0).map(|l| l.trim().trim_start_matches('#').trim().trim_end_matches('#').trim().to_string());
            let on = if ctx.memory(|m| m.has_focus(body_id)) { egui::TextEdit::load_state(&ctx, body_id).and_then(|s| s.cursor.char_range()).map(|r| d.body[..super::journal::byte_of(&d.body, r.primary.index.0)].matches('\n').count()) } else { None };
            if let Some((n, old)) = d.heading_edit.clone()
                && on != Some(n)
            {
                d.heading_edit = None;
                if let Some(new) = heading_words(&d.body, n).filter(|w| !w.is_empty() && !old.is_empty() && *w != old) {
                    heading_renamed = Some((n, old, new));
                }
            }
            if d.heading_edit.is_none()
                && let Some(n) = on
                && let Some(w) = heading_words(&d.body, n)
            {
                d.heading_edit = Some((n, w));
            }
        }
        // ---- heading: the title, where it is
        let (title, _) = vault::note_title(d.fm.as_ref(), &d.path);
        // ---- zoomed: the note, the bullets it's inside and this one, each a way back out
        if let Some(z) = zoom {
            let lines: Vec<&str> = d.body.split('\n').collect();
            let all = crate::outline::bullets(&d.body);
            let words = |line: usize| {
                let w = crate::outline::at_line(&all, line).map(|b| crate::outline::words(lines[line], b)).unwrap_or("");
                let w = super::journal::plain_words(w);
                if w.chars().count() > 24 {
                    format!("{}…", w.chars().take(23).collect::<String>().trim_end())
                } else if w.trim().is_empty() {
                    t!("untitled").to_string()
                } else {
                    w
                }
            };
            let ups = crate::outline::ancestors(&all, z);
            // In Zen mode it's smaller and faint.
            let font = fonts::ui_font(if zen { 11.5 } else { 12.5 });
            let row = ui.horizontal(|ui| {
                if zen {
                    ui.multiply_opacity(0.6);
                }
                ui.set_min_height(20.0);
                ui.spacing_mut().item_spacing.x = 6.0;
                let part = |ui: &mut egui::Ui, text: &str, strong: bool, tip: &str| {
                    let rt = egui::RichText::new(text).font(font.clone()).color(if strong { v.text_color() } else { weak });
                    let r = ui.add(egui::Label::new(rt).sense(if strong { Sense::hover() } else { Sense::click() }).truncate());
                    if strong {
                        return false;
                    }
                    let r = r.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip);
                    r.clicked()
                };
                let sep = |ui: &mut egui::Ui| ui.label(egui::RichText::new("›").font(font.clone()).color(weak.gamma_multiply(0.7)));
                if part(ui, &title, false, t!("crumb-whole-note")) {
                    zoom_act = Some(ZoomAct::To(None));
                }
                // A bullet: its node, drawn as the note draws it, then its words.
                let node_part = |ui: &mut egui::Ui, text: &str, strong: bool, tip: &str| {
                    let col = if strong { v.text_color() } else { weak };
                    let g = ui.painter().layout_no_wrap(text.to_string(), font.clone(), col);
                    let mark = 10.0;
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(mark + 5.0 + g.size().x, g.size().y.max(mark)), if strong { Sense::hover() } else { Sense::click() });
                    crumb_node(ui.painter(), Pos2::new(r.left() + mark / 2.0, r.center().y), if strong { accent_p } else { weak });
                    ui.painter().galley(Pos2::new(r.left() + mark + 5.0, r.center().y - g.size().y / 2.0), g, col);
                    if strong {
                        return false;
                    }
                    resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip).clicked()
                };
                // Many bullets up: the first and the last two, with the rest under "…".
                let shown: Vec<Option<usize>> = if ups.len() > 3 { vec![Some(ups[0]), None, Some(ups[ups.len() - 2]), Some(ups[ups.len() - 1])] } else { ups.iter().map(|u| Some(*u)).collect() };
                for u in shown {
                    sep(ui);
                    match u {
                        Some(u) => {
                            if node_part(ui, &words(u), false, t!("crumb-bullet")) {
                                zoom_act = Some(ZoomAct::To(Some(u)));
                            }
                        }
                        None => {
                            let r = ui.add(egui::Label::new(egui::RichText::new("…").font(font.clone()).color(weak)).sense(Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand);
                            egui::Popup::menu(&r).show(|ui| {
                                for &m in &ups[1..ups.len() - 2] {
                                    if ui.button(words(m)).clicked() {
                                        zoom_act = Some(ZoomAct::To(Some(m)));
                                    }
                                }
                            });
                        }
                    }
                }
                sep(ui);
                node_part(ui, &words(z), true, "");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let b = match &close_icon {
                        Some(t) => egui::Button::image(egui::Image::from_texture(t).fit_to_exact_size(Vec2::splat(12.0)).tint(weak)),
                        None => egui::Button::new(egui::RichText::new("×").font(fonts::ui_font(14.0)).color(weak)),
                    };
                    // Retro keeps its frame: an ink sticker, as its buttons are.
                    if ui.add(b.frame_when_inactive(rivet_look::theme::retro()).min_size(Vec2::splat(20.0)).corner_radius(r_sm())).role(Role::Button, t!("crumb-zoom-out")).on_hover_text(t!("crumb-zoom-out-tip")).clicked() {
                        zoom_act = Some(ZoomAct::Out);
                    }
                    if !zen {
                        let (m, r) = header_buttons(ui);
                        mode_now |= m;
                        read_now |= r;
                    }
                });
            });
            row.response.on_hover_text(d.path.display().to_string());
            if zen {
                ui.add_space(18.0);
            } else {
                let y = ui.cursor().top() + 4.0;
                let r = ui.max_rect();
                ui.painter().line_segment([Pos2::new(r.left(), y), Pos2::new(r.right(), y)], Stroke::new(1.0, palette::mix(v.extreme_bg_color, v.text_color(), 0.08)));
                ui.add_space(26.0);
            }
        } else if show_crumbs {
            let rel = d.path.strip_prefix(&vault).map(|r| r.to_string_lossy().replace('\\', "/")).unwrap_or_default();
            let parts: Vec<&str> = rel.split('/').filter(|p| !p.is_empty()).collect();
            let font = fonts::ui_font(12.5);
            let row = ui.horizontal(|ui| {
                ui.set_min_height(20.0);
                ui.spacing_mut().item_spacing.x = 6.0;
                if let Some(t) = &vault_icon {
                    ui.add(egui::Image::from_texture(t).fit_to_exact_size(Vec2::splat(13.0)).tint(weak));
                }
                ui.label(egui::RichText::new(&vault_name).font(font.clone()).color(weak));
                for (k, p) in parts.iter().enumerate() {
                    ui.label(egui::RichText::new("›").font(font.clone()).color(weak.gamma_multiply(0.7)));
                    let col = if k + 1 == parts.len() { v.text_color() } else { weak };
                    ui.label(egui::RichText::new(*p).font(font.clone()).color(col));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (m, r) = header_buttons(ui);
                    mode_now |= m;
                    read_now |= r;
                });
            });
            row.response.on_hover_text(d.path.display().to_string());
            // A hairline under the bar sets it apart from the note.
            let y = ui.cursor().top() + 4.0;
            let r = ui.max_rect();
            ui.painter().line_segment([Pos2::new(r.left(), y), Pos2::new(r.right(), y)], Stroke::new(1.0, palette::mix(v.extreme_bg_color, v.text_color(), 0.08)));
            ui.add_space(26.0);
        } else {
            ui.add_space(8.0);
        }
        // The title can be edited in place: Enter (or clicking away) keeps it, Esc puts it back.
        // Zoomed in, the bullet's words are the title, in the text.
        let title_id = egui::Id::unique("note-title");
        if zoom.is_none() {
            let mut buf = d.title_buf.clone().unwrap_or_else(|| title.clone());
            // With no breadcrumbs, the mode and Reading view buttons sit at the title's right end.
            let beside = !show_crumbs && !zen;
            let tr = ui
                .horizontal(|ui| {
                    let w = ui.available_width() - if beside { 48.0 + ui.spacing().item_spacing.x } else { 0.0 };
                    let tr = ui.add(
                        egui::TextEdit::singleline(&mut buf)
                            .id(title_id)
                            .frame(egui::Frame::NONE)
                            .font(egui::FontId::new(25.0 * fonts::scale(), rivet_look::live::editor_bold_family())) // check-app: allow (the note font the person picked; ui_font is the interface font)
                            .text_color(v.strong_text_color())
                            .hint_text(t!("untitled"))
                            .desired_width(w),
                    );
                    if beside {
                        let (m, r) = header_buttons(ui);
                        mode_now |= m;
                        read_now |= r;
                    }
                    tr
                })
                .inner;
            let tr = tr.accessible_name(t!("note-title"));
            let tr = if tr.has_focus() { tr } else { tr.on_hover_text(t!("note-title-tip")) };
            if tr.changed() {
                d.title_buf = Some(buf.clone());
            }
            if tr.lost_focus() {
                if ui.input(|i| i.key_pressed(Key::Escape)) {
                    d.title_buf = None;
                } else if let Some(t) = d.title_buf.take() {
                    title_commit = Some(t);
                    if ui.input(|i| i.key_pressed(Key::Enter)) {
                        ctx.memory_mut(|m| m.request_focus(egui::Id::unique("note-body")));
                    }
                }
            }
            ui.add_space(18.0);
        }
        // ---- in Rivet memories, a note no Rivet reads, or one too long for its Rivet to add to
        if memories {
            use rivet_team::memory::{FILE_MAX, Memories, Unfit};
            let rel = d.path.strip_prefix(&vault).map(|r| r.to_string_lossy().replace('\\', "/")).unwrap_or_default();
            let hint = match Memories::check(&rel, vault::join(d.fm.as_ref(), &d.body).as_bytes()) {
                Err(Unfit::NotAMemory) => Some(t!("memories-not-read").to_string()),
                Err(Unfit::TooLong) => Some(t!("memories-too-long", kb = FILE_MAX / 1024)),
                _ => None,
            };
            if let Some(hint) = hint {
                ui.add(egui::Label::new(egui::RichText::new(hint).font(fonts::ui_font(13.0)).color(weak)).wrap());
                ui.add_space(14.0);
            }
        }
        let mut changed = false;
        // ---- properties (the frontmatter)
        if show_props && zoom.is_none() && super::props::block(ui, d) {
            changed = true;
        }
        // ---- the text, colored like Markdown
        // The editor's own font; code (fenced blocks and `inline`) in the monospace one.
        let font = egui::FontId::new(editor_size * fonts::scale(), rivet_look::live::editor_family()); // check-app: allow (the note font the person picked; ui_font is the interface font)
        let mono = egui::FontId::monospace(editor_size * 0.92 * fonts::scale());
        // Another note's text (or this one's, read again): undo starts over, so it can't bring
        // the text that was here before.
        if std::mem::take(&mut d.fresh)
            && let Some(mut st) = egui::TextEdit::load_state(&ctx, egui::Id::unique("note-body"))
        {
            st.clear_undoer();
            st.store(&ctx, egui::Id::unique("note-body"));
        }
        // ---- journal blocks: start one (Shift+Ctrl+J), and the outliner's keys on a bullet
        {
            let body_id = egui::Id::unique("note-body");
            let focused = ctx.memory(|m| m.has_focus(body_id));
            let start = journal_on && journal_key;
            // Copy Block Link: a link to the block at the caret.
            if focused && block_link_key {
                let c = egui::TextEdit::load_state(&ctx, body_id).and_then(|s| s.cursor.char_range()).map(|r| r.primary.index.0).unwrap_or(0);
                let line = d.body[..super::journal::byte_of(&d.body, c)].matches('\n').count();
                match crate::outline::block_at(&d.body, line) {
                    Some(b) => bullet_act = Some(BulletAct::Link(if b.kind == crate::outline::Kind::Item { line } else { b.first }, false)),
                    None => self.note_msg = Some((t!("msg-no-block").into(), false)),
                }
            }
            if start {
                let mut state = egui::TextEdit::load_state(&ctx, body_id).unwrap_or_default();
                let len = d.body.chars().count();
                let c = state.cursor.char_range().map(|r| r.primary.index.0).unwrap_or(len);
                if let Some(e) = crate::outline::start_block(&d.body, super::journal::byte_of(&d.body, c)) {
                    d.body = e.text;
                    let c = super::journal::char_of(&d.body, e.sel.0);
                    state.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(c))));
                    state.store(&ctx, body_id);
                    changed = true;
                }
                ctx.memory_mut(|m| m.request_focus(body_id));
            }
            // Not while a list of suggestions under the caret has Enter and Tab.
            let caret = if focused { egui::TextEdit::load_state(&ctx, body_id).and_then(|s| s.cursor.char_range()).map(|r| super::journal::byte_of(&d.body, r.primary.index.0)) } else { None };
            let suggesting = caret.is_some_and(|c| {
                crate::slash::typing(&d.body, c).is_some_and(|(at, q)| self.slash_hide != Some(at) && !crate::slash::matches_in(&q, todos_on, journal_on, crate::slash::bullet_at(&d.body, at).is_some()).is_empty())
                    || suggest(&self.notes, &d.path, &d.body, c, super::asks::plugin_sugg(&self.plugins.asks, &d.path, d.edited_at, c)).is_some_and(|(at, s)| self.link_hide != Some(at) && !s.is_empty())
            });
            if focused && !suggesting && self.task_pop.is_none() && super::journal::keys(&ctx, body_id, &mut d.body, &mut self.folds, &d.path, live_on, journal_on, zoom) {
                changed = true;
            }
            // A selected node: Up and Down select the node above or below, Esc lets go (the caret
            // comes back where it was), Shift+F10 or the menu key opens its menu, and Ctrl+Z
            // undoes what its menu did.
            if live_on && journal_on && d.node.is_some() && !egui::Popup::is_any_open(&ctx) && !ctx.text_edit_focused() {
                let mut shown: Vec<(usize, Rect)> = d.live_boxes.iter().filter_map(|(r, h)| if let super::live_edit::Hit::Node(n) = h { Some((*n, *r)) } else { None }).collect();
                shown.sort_by_key(|x| x.0);
                let none = egui::Modifiers::NONE;
                let (up, down, esc, menu, undo) =
                    ctx.input_mut(|i| (i.consume_key(none, Key::ArrowUp), i.consume_key(none, Key::ArrowDown), i.consume_key(none, Key::Escape), i.consume_key(egui::Modifiers::SHIFT, Key::F10) || i.consume_key(none, Key::Menu), i.consume_key(egui::Modifiers::COMMAND, Key::Z)));
                let at = shown.iter().position(|x| Some(x.0) == d.node);
                if (up || down) && !shown.is_empty() {
                    let j = match at {
                        Some(i) if up => i.saturating_sub(1),
                        Some(i) => (i + 1).min(shown.len() - 1),
                        None => 0,
                    };
                    d.node = Some(shown[j].0);
                    node_moved = true;
                }
                if menu && let Some(i) = at {
                    node_menu_key = Some(shown[i].1.center());
                }
                if esc || undo {
                    d.node = None;
                    if egui::TextEdit::load_state(&ctx, body_id).and_then(|s| s.cursor.char_range()).is_some() {
                        ctx.memory_mut(|m| m.request_focus(body_id));
                    }
                }
                if undo {
                    edit = Some(EditCmd::Undo);
                }
            }
            // Zoom: Alt+Right into the caret's bullet, Alt+Left and Esc out a level.
            let free = !suggesting && self.task_pop.is_none() && !egui::Popup::is_any_open(&ctx) && (focused || ctx.memory(|m| m.focused().is_none()));
            if live_on && journal_on && free {
                let alt = egui::Modifiers::ALT;
                let (zin, zout, esc) = ctx.input_mut(|i| (focused && i.consume_key(alt, Key::ArrowRight), zoom.is_some() && i.consume_key(alt, Key::ArrowLeft), zoom.is_some() && i.consume_shortcut(&egui::KeyboardShortcut::new(egui::Modifiers::NONE, Key::Escape))));
                if zin && let Some(c) = caret {
                    let line = d.body[..c].matches('\n').count();
                    let all = crate::outline::bullets(&d.body);
                    if let Some(b) = all.iter().filter(|b| b.line <= line && b.end >= line).max_by_key(|b| b.line)
                        && Some(b.line) != zoom
                    {
                        zoom_act = Some(ZoomAct::To(Some(b.line)));
                    }
                }
                if zout || esc {
                    zoom_act = Some(ZoomAct::Out);
                }
            }
        }
        // Live mode: rendered except on the line being edited.
        let live_raw = if live_on { super::live_edit::raw_range(&ctx, egui::Id::unique("note-body"), &d.body) } else { None };
        // The line being edited keeps the look it had when the cursor came to it.
        match live_raw {
            Some((a, _)) => {
                let line = d.body[..a].matches('\n').count();
                if d.live_held.map(|h| h.0) != Some(line) {
                    let start = d.body[..a].rfind('\n').map(|i| i + 1).unwrap_or(0);
                    d.live_held = Some((line, crate::live::heading_level(d.body[start..].lines().next().unwrap_or(""))));
                }
            }
            None => d.live_held = None,
        }
        let live_held = d.live_held;
        // The branch to draw guides for: the selected node's, else the caret's bullet's.
        let branch = if live_on && journal_on {
            let caret_line = live_raw.map(|(a, _)| d.body[..a].matches('\n').count());
            d.node.or_else(|| caret_line.and_then(|n| crate::outline::bullets(&d.body).into_iter().filter(|b| b.line <= n && b.end >= n).max_by_key(|b| b.line).map(|b| b.line)))
        } else {
            None
        };
        // The text as it was before this frame's typing (to keep the edited line steady).
        let live_before = if live_on { d.body.clone() } else { String::new() };
        let live_look = super::live_edit::LiveLook {
            size: editor_size * fonts::scale(),
            line_spacing,
            text: v.text_color(),
            strong: v.strong_text_color(),
            weak,
            link: v.hyperlink_color,
            tag: accent_p,
            accent: accent_p,
            code_bg: palette::mix(v.extreme_bg_color, v.text_color(), 0.06),
            code: colors.string,
            todo_tags: if todos_on { todo_tags.clone() } else { Vec::new() },
            images,
            folds: self.folds.of(&d.path),
            journal: journal_on,
            linked,
            zoom,
            cards,
            active: d.node,
            branch,
            headings,
            views,
            view_langs,
            wanted: Default::default(),
        };
        let mut layouter = |ui: &egui::Ui, buf: &dyn egui::TextBuffer, wrap: f32| {
            if live_on {
                let raw = super::live_edit::shift_raw(&live_before, buf.as_str(), live_raw);
                return ui.fonts_mut(|f| {
                    let mut job = super::live_edit::job(f, buf.as_str(), raw, live_held, &live_look, &colors);
                    if let Some(at) = dim_from {
                        super::zen::dim(&mut job, super::zen::paragraph(buf.as_str(), at));
                    }
                    job.wrap.max_width = wrap;
                    f.layout_job(job)
                });
            }
            let mut job = highlight::layout(buf.as_str(), "note.md", &colors, font.clone());
            mono_code(&mut job, buf.as_str(), &mono);
            super::live_edit::color_blocks(&mut job, buf.as_str(), &colors, mono.size);
            // Roomier lines than the interface's (Preferences → Editor → Line spacing).
            for sec in &mut job.sections {
                sec.format.line_height = Some(sec.format.font_id.size * line_spacing);
            }
            if let Some(at) = dim_from {
                super::zen::dim(&mut job, super::zen::paragraph(buf.as_str(), at));
            }
            job.wrap.max_width = wrap;
            ui.fonts_mut(|f| f.layout_job(job))
        };
        // Spelling: the checker follows Preferences (on or off, and its language).
        self.spelling.follow_settings(&ctx, self.s.spell_check, &self.s.spell_lang);
        // Formatting: keys while the text has the keyboard, or a menu's choice.
        let body_id = egui::Id::unique("note-body");
        // Checks: a selection made by RIVET_NOTES_SELECT keeps the keyboard in the text.
        if self.shot.is_some() && std::env::var_os("RIVET_NOTES_SELECT").is_some() && self.reading.is_none() {
            ctx.memory_mut(|m| m.request_focus(body_id));
        }
        let fmt = self.pending_fmt.take();
        if let Some(f) = fmt {
            let mut state = egui::TextEdit::load_state(&ctx, body_id).unwrap_or_default();
            let len = d.body.chars().count();
            let (a, b) = state.cursor.char_range().map(|r| (r.primary.index.0, r.secondary.index.0)).unwrap_or((len, len));
            let (text, (na, nb)) = rivet_md::format::apply(&d.body, (a, b), f);
            if text != d.body {
                d.body = text;
                changed = true;
            }
            state.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(na), egui::text::CCursor::new(nb))));
            state.store(&ctx, body_id);
            ctx.memory_mut(|m| m.request_focus(body_id));
        }
        let col = ui.available_rect_before_wrap();
        let outer = if page.is_positive() && page.width() > col.width() + 1.0 { Rect::from_min_max(Pos2::new(page.left(), col.top()), Pos2::new(page.right(), col.bottom())) } else { col };
        let pad = col.left() - outer.left();
        let mut scroll_ui = ui.new_child(egui::UiBuilder::new().max_rect(outer).layout(egui::Layout::top_down(egui::Align::Min)));
        let mut scroll = egui::ScrollArea::vertical().id_salt("note-text").auto_shrink([false, false]);
        if let Some((y, _)) = d.restore_scroll {
            scroll = scroll.vertical_scroll_offset(y);
        }
        let shown = scroll.show(&mut scroll_ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.add_space(pad);
                ui.vertical(|ui| {
                    ui.set_width(col.width());
                    // Live mode: a press on a check box ticks it, and leaves the cursor (and the
                    // keyboard) where they were, so the line stays rendered.
                    let body_id = egui::Id::unique("note-body");
                    // A right-click on a node's dot selects it too (and opens its menu).
                    // Not through a window over the note.
                    let press = ctx.input(|i| if i.pointer.primary_pressed() || i.pointer.secondary_pressed() { i.pointer.interact_pos().map(|p| (p, i.pointer.secondary_pressed())) } else { None }).filter(|(p, _)| super::live_edit::on_note(&ctx, ui.layer_id(), *p));
                    // A node under a check box: a plain click ticks the box, a right-click or
                    // Ctrl+click is the node's.
                    let tick = press.and_then(|(p, right)| {
                        let node = d.live_boxes.iter().find(|(r, h)| r.contains(p) && matches!(h, super::live_edit::Hit::Node(_)));
                        let any = || d.live_boxes.iter().find(|(r, _)| r.contains(p));
                        if right {
                            node
                        } else if ctx.input(|i| i.modifiers.command) {
                            node.or_else(any)
                        } else {
                            any()
                        }
                        .map(|(_, b)| b.clone())
                    });
                    // A press anywhere else in the note (not on an open menu) lets go of the node.
                    if let Some((p, _)) = press
                        && !matches!(tick, Some(super::live_edit::Hit::Node(_)))
                        && (!egui::Popup::is_any_open(&ctx) || ctx.layer_id_at(p).is_none_or(|l| l.order != egui::Order::Foreground))
                    {
                        d.node = None;
                    }
                    // Note suggestions after `[[`: keys first (before the text sees them), and a clicked
                    // suggestion from last frame goes in now.
                    let focused_now = ctx.memory(|m| m.has_focus(body_id));
                    let caret = if focused_now { egui::TextEdit::load_state(&ctx, body_id).and_then(|s| s.cursor.char_range()).map(|r| d.body.char_indices().nth(r.primary.index.0).map(|(b, _)| b).unwrap_or(d.body.len())) } else { None };
                    let mut accept: Option<(usize, usize, Sugg)> = self.link_pending.take();
                    if accept.is_none()
                        && let Some(c) = caret
                        && let Some((start, sugg)) = suggest(&self.notes, &d.path, &d.body, c, super::asks::plugin_sugg(&self.plugins.asks, &d.path, d.edited_at, c))
                        && self.link_hide != Some(start)
                        && !sugg.is_empty()
                    {
                        let n = sugg.len();
                        let (up, down, enter, esc) = ctx.input_mut(|i| {
                            (i.consume_key(egui::Modifiers::NONE, Key::ArrowUp), i.consume_key(egui::Modifiers::NONE, Key::ArrowDown), i.consume_key(egui::Modifiers::NONE, Key::Enter) || i.consume_key(egui::Modifiers::NONE, Key::Tab), i.consume_key(egui::Modifiers::NONE, Key::Escape))
                        });
                        if down {
                            self.link_sel = (self.link_sel + 1) % n;
                        }
                        if up {
                            self.link_sel = (self.link_sel + n - 1) % n;
                        }
                        if esc {
                            self.link_hide = Some(start);
                        }
                        if enter {
                            accept = Some((start, c, sugg[self.link_sel.min(n - 1)].clone()));
                        }
                    }
                    // The slash menu: keys first too, and a clicked item from last frame goes in now.
                    let mut slash_apply = self.slash_pending.take();
                    if slash_apply.is_none()
                        && accept.is_none()
                        && let Some(c) = caret
                        && let Some((start, q)) = crate::slash::typing(&d.body, c)
                        && self.slash_hide != Some(start)
                    {
                        let items = crate::slash::matches_in(&q, todos_on, journal_on, crate::slash::bullet_at(&d.body, start).is_some());
                        if !items.is_empty() {
                            let n = items.len();
                            let (up, down, enter, esc) = ctx.input_mut(|i| {
                                (i.consume_key(egui::Modifiers::NONE, Key::ArrowUp), i.consume_key(egui::Modifiers::NONE, Key::ArrowDown), i.consume_key(egui::Modifiers::NONE, Key::Enter) || i.consume_key(egui::Modifiers::NONE, Key::Tab), i.consume_key(egui::Modifiers::NONE, Key::Escape))
                            });
                            if down {
                                self.slash_sel = (self.slash_sel + 1) % n;
                            }
                            if up {
                                self.slash_sel = (self.slash_sel + n - 1) % n;
                            }
                            if esc {
                                self.slash_hide = Some(start);
                            }
                            if enter {
                                slash_apply = Some((start, c, items[self.slash_sel.min(n - 1)].kind));
                            }
                        }
                    }
                    if let Some((start, end, kind)) = slash_apply
                        && start < end
                        && end <= d.body.len()
                        && d.body.is_char_boundary(start)
                        && d.body.is_char_boundary(end)
                    {
                        let tag = todo_tags.first().cloned().unwrap_or_else(|| "task".into());
                        let today = chrono::Local::now().format("%Y-%m-%d").to_string(); // check-app: allow (ISO 8601, as the files and their names have it)
                        let (text, cur) = crate::slash::apply(&d.body, start, end, kind, &tag, &today);
                        d.body = text;
                        let mut st = egui::TextEdit::load_state(&ctx, body_id).unwrap_or_default();
                        st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(cur))));
                        st.store(&ctx, body_id);
                        ctx.memory_mut(|m| m.request_focus(body_id));
                        self.slash_sel = 0;
                        changed = true;
                    }
                    // A plugin's suggestion: its text in place of what it names.
                    let accept = match accept {
                        Some((_, _, Sugg { to: SuggTo::Plugin { start, end, text }, .. })) => {
                            if start <= end && end <= d.body.len() && d.body.is_char_boundary(start) && d.body.is_char_boundary(end) {
                                d.body.replace_range(start..end, &text);
                                let after = d.body[..start].chars().count() + text.chars().count();
                                let mut st = egui::TextEdit::load_state(&ctx, body_id).unwrap_or_default();
                                st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(after))));
                                st.store(&ctx, body_id);
                                ctx.memory_mut(|m| m.request_focus(body_id));
                                self.link_sel = 0;
                                changed = true;
                            }
                            None
                        }
                        other => other,
                    };
                    if let Some((mut start, mut end, pick)) = accept
                        && start <= end
                        && end <= d.body.len()
                        && d.body.is_char_boundary(start)
                        && d.body.is_char_boundary(end)
                    {
                        // A heading or block: what goes after `#`. A block with no ID gets one
                        // in its note first (in this note, before the link goes in).
                        let name = match pick.to {
                            SuggTo::Note(name) => name,
                            SuggTo::Plugin { text, .. } => text,
                            SuggTo::Target { section: Some(s), .. } => s,
                            SuggTo::Target { note, line, section: None } => {
                                let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|t| t.as_nanos() as u64).unwrap_or(7) ^ line as u64;
                                if note == d.path {
                                    match crate::outline::ensure_block_id(&d.body, line, seed) {
                                        Some((t, id)) => {
                                            let at = d.body.bytes().zip(t.bytes()).position(|(a, b)| a != b).unwrap_or(d.body.len());
                                            if at <= start {
                                                let k = t.len() - d.body.len();
                                                (start, end) = (start + k, end + k);
                                            }
                                            let moves = crate::outline::follow_folds(&d.body, &t, &self.folds.folded_keys(&d.path));
                                            self.folds.rekey(&d.path, &moves);
                                            d.body = t;
                                            format!("^{id}")
                                        }
                                        None => String::new(),
                                    }
                                } else {
                                    let written = std::fs::read_to_string(&note).ok().and_then(|text| crate::targets::with_id(&text, line, seed)).and_then(|(t, sec)| {
                                        let tmp = note.with_extension("md.rivet-tmp");
                                        std::fs::write(&tmp, &t).and_then(|_| std::fs::rename(&tmp, &note)).ok().map(|_| sec)
                                    });
                                    wrote_other = true;
                                    match written {
                                        Some(sec) => sec,
                                        None => {
                                            self.note_msg = Some((t!("msg-block-id-failed").into(), true));
                                            String::new()
                                        }
                                    }
                                }
                            }
                        };
                        // The name, then `]]` (unless it's already there).
                        let closed = d.body[end..].starts_with("]]");
                        d.body.replace_range(start..end, &if closed { name.clone() } else { format!("{name}]]") });
                        let after = d.body[..start].chars().count() + name.chars().count() + 2;
                        let mut st = egui::TextEdit::load_state(&ctx, body_id).unwrap_or_default();
                        st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(after))));
                        st.store(&ctx, body_id);
                        ctx.memory_mut(|m| m.request_focus(body_id));
                        self.link_sel = 0;
                        changed = true;
                    }
                    let keep = tick.as_ref().map(|_| (egui::TextEdit::load_state(&ctx, body_id), ctx.memory(|m| m.has_focus(body_id))));
                    // Code block panels go under the text.
                    let panels_under = ui.painter().add(egui::Shape::Noop);
                    let glow_under = ui.painter().add(egui::Shape::Noop);
                    let flash_under = ui.painter().add(egui::Shape::Noop);
                    let out = egui::TextEdit::multiline(&mut d.body)
                        .id(egui::Id::unique("note-body"))
                        .frame(egui::Frame::NONE)
                        .desired_width(f32::INFINITY)
                        .desired_rows(24)
                        .lock_focus(true)
                        .hint_text(egui::RichText::new(t!("note-placeholder")).size(editor_size * 1.06 * fonts::scale()).italics().color(weak))
                        .layouter(&mut layouter)
                        .show(ui);
                    (*out.response).clone().accessible_name(t!("note-text"));
                    if out.response.has_focus() {
                        rivet_look::a11y::takes_tab(&ctx, out.response.id);
                    }
                    // A caret that went into folded bullets comes back out.
                    if live_on && journal_on && ctx.memory(|m| m.has_focus(body_id)) {
                        super::journal::keep_caret_out(&ctx, body_id, &d.body, &self.folds.of(&d.path), self.caret_state.map(|c| c.1), zoom);
                    }
                    // A line a link led to: scrolled to, and lit up for a moment.
                    let line_rect = |n: usize| {
                        let start: usize = d.body.split_inclusive('\n').take(n).map(str::len).sum();
                        let line = d.body.split('\n').nth(n).unwrap_or("");
                        let a = out.galley.pos_from_cursor(egui::text::CCursor::new(d.body[..start.min(d.body.len())].chars().count())).translate(out.galley_pos.to_vec2());
                        let b = out.galley.pos_from_cursor(egui::text::CCursor::new(d.body[..(start + line.len()).min(d.body.len())].chars().count())).translate(out.galley_pos.to_vec2());
                        Rect::from_min_max(Pos2::new(out.galley_pos.x - 8.0, a.top() - 2.0), Pos2::new(out.response.response.rect.right(), b.bottom() + 2.0))
                    };
                    if let Some(n) = d.scroll_to.take() {
                        ui.scroll_to_rect(line_rect(n), Some(egui::Align::Center));
                    }
                    if node_moved && let Some(n) = d.node {
                        ui.scroll_to_rect(line_rect(n), None);
                    }
                    if let Some((n, t0)) = d.flash {
                        let t0 = if t0 < 0.0 { now } else { t0 };
                        d.flash = Some((n, t0));
                        let age = (now - t0) as f32;
                        if age > 2.6 && self.shot.is_none() {
                            d.flash = None;
                        } else {
                            let fade = if self.shot.is_some() { 1.0 } else { (1.0 - (age - 1.2).max(0.0) / 1.4).clamp(0.0, 1.0) };
                            let r = line_rect(n);
                            ui.painter().set(flash_under, egui::Shape::Vec(vec![egui::Shape::rect_filled(r, r_sm(), accent_p.gamma_multiply(0.16 * fade)), egui::Shape::rect_stroke(r, r_sm(), Stroke::new(1.0, accent_p.gamma_multiply(0.5 * fade)), egui::StrokeKind::Inside)]));
                            ctx.request_repaint();
                        }
                    }
                    // Live mode: bullets, check boxes, quote bars and rules; a check box click ticks it.
                    if let Some(k) = keep.clone() {
                        // Selecting a node takes the keyboard from the text and keeps its caret.
                        let select = matches!(tick, Some(super::live_edit::Hit::Node(_))) && !ctx.input(|i| i.modifiers.command);
                        d.live_hold = Some(if select { (k.0, false) } else { k });
                    }
                    // Until the button comes up, the caret and the keyboard stay where they were
                    // before the press.
                    if let Some((state, focused)) = d.live_hold.clone() {
                        match state {
                            Some(s) => s.store(&ctx, body_id),
                            None => egui::TextEdit::store_state(&ctx, body_id, egui::text_edit::TextEditState::default()),
                        }
                        if focused {
                            ctx.memory_mut(|m| m.request_focus(body_id));
                        } else {
                            ctx.memory_mut(|m| m.surrender_focus(body_id));
                        }
                        if tick.is_none() && !ctx.input(|i| i.pointer.any_down() || i.pointer.any_released()) {
                            d.live_hold = None;
                        }
                    }
                    if let (Some(hit), Some(_)) = (tick.clone(), keep) {
                        match hit {
                            super::live_edit::Hit::Check(b) => {
                                if let Some(c) = d.body.as_bytes().get(b).copied()
                                    && matches!(c, b' ' | b'x' | b'X' | b'/')
                                {
                                    d.body.replace_range(b..b + 1, if matches!(c, b'x' | b'X') { " " } else { "x" });
                                    changed = true;
                                }
                            }
                            super::live_edit::Hit::Link(t, s) => follow = Some((t, s, ctx.input(|i| i.modifiers.command))),
                            super::live_edit::Hit::Node(line) => {
                                if ctx.input(|i| i.modifiers.command) && !press.is_some_and(|p| p.1) {
                                    zoom_act = Some(ZoomAct::To(Some(line)));
                                } else {
                                    d.node = Some(line);
                                }
                            }
                            super::live_edit::Hit::Fold(line) => {
                                super::journal::set_fold(&mut self.folds, &d.path, &d.body, line, None);
                                ctx.request_repaint();
                            }
                            super::live_edit::Hit::Task(n, at) => {
                                self.task_pop = Some(super::todos::TaskPop { line: n, at, fresh: true, tag_input: String::new() });
                            }
                            super::live_edit::Hit::Copy(t) => {
                                ctx.copy_text(t);
                                self.note_msg = None;
                            }
                        }
                    }
                    // The blocks plugins draw that the note shows, for their views next frame.
                    let mut seen = live_look.wanted.take();
                    seen.sort();
                    seen.dedup();
                    if live_on {
                        self.plugins.asks.seen = seen;
                    }
                    // A link or tag under the pointer, for the plugins that hover (API 3).
                    if let Some(p) = super::live_edit::pointer_on_note(ui).filter(|p| out.response.response.rect.contains(*p))
                        && self.plugins.host.hovers()
                    {
                        let cc = out.galley.cursor_from_pos(p - out.galley_pos);
                        let byte = d.body.char_indices().nth(cc.index.0).map(|(b, _)| b).unwrap_or(d.body.len());
                        let range = crate::links::link_at(&d.body, byte).map(|l| l.range).or_else(|| super::asks::tag_at(&d.body, byte));
                        if let Some(range) = range {
                            let at = out.galley.pos_from_cursor(egui::text::CCursor::new(d.body[..range.start].chars().count())).translate(out.galley_pos.to_vec2()).left_top();
                            self.plugins.asks.probe = Some((range, cc.index.0, at));
                        }
                    }
                    // Ctrl+click on a link (in either mode) follows it; Ctrl over one shows a hand.
                    let ctrl = ctx.input(|i| i.modifiers.command);
                    if ctrl
                        && let Some(p) = super::live_edit::pointer_on_note(ui)
                        && out.response.response.rect.contains(p)
                    {
                        let cc = out.galley.cursor_from_pos(p - out.galley_pos);
                        let byte = d.body.char_indices().nth(cc.index.0).map(|(b, _)| b).unwrap_or(d.body.len());
                        if let Some(l) = crate::links::link_at(&d.body, byte) {
                            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                            if out.response.response.clicked() {
                                follow = Some((l.target, l.section, true));
                            }
                        }
                    }
                    // The suggestion list, under the cursor.
                    let caret_after = out.cursor_range.filter(|_| !covered && ctx.memory(|m| m.has_focus(body_id))).map(|r| r.primary);
                    if let Some(cc) = caret_after {
                        let c = d.body.char_indices().nth(cc.index.0).map(|(b, _)| b).unwrap_or(d.body.len());
                        match suggest(&self.notes, &d.path, &d.body, c, super::asks::plugin_sugg(&self.plugins.asks, &d.path, d.edited_at, c)) {
                            Some((start, sugg)) if self.link_hide != Some(start) => {
                                if !sugg.is_empty() {
                                    let at = out.galley.pos_from_cursor(cc).translate(out.galley_pos.to_vec2());
                                    if let Some(pick) = link_popup(&ctx, at, self.page_rect, &sugg, &mut self.link_sel) {
                                        self.link_pending = Some((start, c, pick));
                                        ctx.request_repaint();
                                    }
                                }
                            }
                            Some(_) => {}
                            None => {
                                self.link_hide = None;
                                self.link_sel = 0;
                            }
                        }
                    }
                    // The slash menu, under the cursor.
                    if let Some(cc) = caret_after {
                        let c = d.body.char_indices().nth(cc.index.0).map(|(b, _)| b).unwrap_or(d.body.len());
                        match crate::slash::typing(&d.body, c) {
                            Some((start, q)) if self.slash_hide != Some(start) => {
                                let items = crate::slash::matches_in(&q, todos_on, journal_on, crate::slash::bullet_at(&d.body, start).is_some());
                                if !items.is_empty() {
                                    let at = out.galley.pos_from_cursor(cc).translate(out.galley_pos.to_vec2());
                                    if let Some(k) = slash_popup(&ctx, at, self.page_rect, &items, &mut self.slash_sel) {
                                        self.slash_pending = Some((start, c, k));
                                        ctx.request_repaint();
                                    }
                                }
                            }
                            Some(_) => {}
                            None => {
                                self.slash_hide = None;
                                self.slash_sel = 0;
                            }
                        }
                    }
                    d.live_boxes = super::live_edit::code_panels(ui, &d.body, &out, &live_look, panels_under);
                    #[cfg(test)]
                    {
                        d.laid = Some((out.galley.clone(), out.galley_pos));
                    }
                    // ---- line handles: drag a line (with what's nested under it) somewhere else
                    if !d.body.is_empty() {
                        let gx = out.galley_pos.x;
                        let clip = out.text_clip_rect;
                        let right = out.response.response.rect.right();
                        let starts: Vec<usize> = {
                            let mut v = vec![0usize];
                            let mut c = 0;
                            for l in d.body.split_inclusive('\n') {
                                c += l.chars().count();
                                v.push(c);
                            }
                            v
                        };
                        let n_lines = d.body.split('\n').count();
                        let row_of = |n: usize| out.galley.pos_from_cursor(egui::text::CCursor::new(starts[n.min(starts.len() - 1)])).translate(out.galley_pos.to_vec2());
                        let line_at = |y: f32| {
                            let cc = out.galley.cursor_from_pos(Vec2::new(0.0, y - out.galley_pos.y));
                            starts.iter().rposition(|&s| s <= cc.index.0).unwrap_or(0).min(n_lines - 1)
                        };
                        let mut started = None;
                        // The handle under the pointer; while it's pressed, the same one stays.
                        let down = ctx.input(|i| i.pointer.primary_down());
                        let origin = ctx.input(|i| i.pointer.press_origin());
                        let held = d.grip.filter(|(_, _, r)| down && origin.is_some_and(|o| r.contains(o)));
                        let target = if d.line_drag.is_some() || self.task_pop.is_some() {
                            None
                        } else if held.is_some() {
                            held
                        } else if !down
                            && let Some(p) = super::live_edit::pointer_on_note(ui)
                            && p.y >= clip.top()
                            && p.y <= clip.bottom()
                            && p.x >= gx - 34.0
                            && p.x <= right
                        {
                            let n = line_at(p.y);
                            let (a, b) = crate::blocks::block_at(&d.body, n);
                            let first = d.body.split('\n').nth(a).unwrap_or("");
                            let row = row_of(a);
                            let grip = Rect::from_center_size(Pos2::new(gx - 22.0, row.center().y), Vec2::new(12.0, 22.0));
                            // Without the Journal blocks module, bullets get no handle.
                            let in_list = !journal_on && crate::outline::bullets(&d.body).iter().any(|x| x.line <= n && x.end >= n);
                            (!first.trim().is_empty() && !in_list && grip.top() >= clip.top() - 4.0 && grip.bottom() <= clip.bottom() + 4.0).then_some((a, b, grip))
                        } else {
                            None
                        };
                        d.grip = target;
                        // A press on the handle that moves a few points starts the drag.
                        if let Some((a, b, _)) = held
                            && let (Some(o), Some(p)) = (origin, ctx.input(|i| i.pointer.latest_pos()))
                            && (p - o).length() > 4.0
                        {
                            started = Some((a, b));
                        }
                        if let Some((a, b, grip)) = target {
                            {
                                egui::Area::new(egui::Id::unique("line-grip")).order(egui::Order::Foreground).fixed_pos(grip.min).show(&ctx, |ui| {
                                    let (r, resp) = ui.allocate_exact_size(grip.size(), Sense::DRAG);
                                    let resp = resp.role(Role::Button, if b > a { t!("grip-lines") } else { t!("grip-line") });
                                    let hot = resp.hovered();
                                    if hot {
                                        ui.painter().rect_filled(r, r_sm(), v.widgets.hovered.weak_bg_fill);
                                        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
                                    }
                                    let col = if hot { v.text_color() } else { weak.gamma_multiply(0.7) };
                                    for dy in [-5.0f32, 0.0, 5.0] {
                                        for dx in [-2.5f32, 2.5] {
                                            ui.painter().circle_filled(r.center() + Vec2::new(dx, dy), 1.4, col);
                                        }
                                    }
                                    resp.on_hover_text(if b > a { t!("grip-lines-tip") } else { t!("grip-line-tip") });
                                });
                            }
                        }
                        if let Some(s) = started {
                            d.line_drag = Some(s);
                        }
                        if let Some((a, b)) = d.line_drag {
                            ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
                            let released = !ctx.input(|i| i.pointer.primary_down());
                            let p = ctx.input(|i| i.pointer.latest_pos());
                            // Where it would go: before or after the line under the pointer.
                            let gap = p.map(|p| {
                                let y = p.y.clamp(clip.top(), clip.bottom());
                                let n = line_at(y);
                                let row = row_of(n);
                                if y < row.center().y { n } else { crate::blocks::block_at(&d.body, n).1 + 1 }
                            });
                            if let Some(g) = gap {
                                let y = if g < n_lines { row_of(g).top() - 1.0 } else { row_of(n_lines - 1).bottom() + 1.0 };
                                let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("line-drop")));
                                let ok = !(g >= a && g <= b + 1);
                                if ok {
                                    let acc = v.selection.bg_fill;
                                    painter.line_segment([Pos2::new(gx - 4.0, y), Pos2::new(right, y)], Stroke::new(2.0, acc));
                                    painter.circle_stroke(Pos2::new(gx - 8.0, y), 3.5, Stroke::new(2.0, acc));
                                }
                                // What's moving, beside the pointer.
                                if let Some(p) = p {
                                    let first = d.body.split('\n').nth(a).unwrap_or("").trim().to_string();
                                    let label = if b > a { format!("{first}  +{}", b - a) } else { first };
                                    let g = painter.layout_no_wrap(label.chars().take(60).collect(), fonts::ui_font(12.5), v.text_color());
                                    let r = Rect::from_min_size(p + Vec2::new(14.0, 8.0), g.size() + Vec2::new(18.0, 10.0));
                                    painter.add(egui::epaint::Shadow { offset: [0, 3], blur: 10, spread: 0, color: Color32::from_black_alpha(70) }.as_shape(r, r_sm()));
                                    painter.rect_filled(r, r_sm(), v.window_fill);
                                    painter.rect_stroke(r, r_sm(), Stroke::new(1.0, v.selection.bg_fill), egui::StrokeKind::Inside);
                                    painter.galley(r.min + Vec2::new(9.0, 5.0), g, v.text_color());
                                }
                            }
                            if released {
                                if let Some(g) = gap
                                    && let Some(new) = crate::blocks::move_block(&d.body, a, b, g)
                                {
                                    d.body = new;
                                    changed = true;
                                }
                                d.line_drag = None;
                            }
                            ctx.request_repaint();
                        }
                    }
                    // Super todos: a button beside the one at the cursor (or under the pointer).
                    let caret_char = out.cursor_range.filter(|_| ctx.memory(|m| m.has_focus(body_id))).map(|r| r.primary.index.0);
                    self.caret_state = caret_char.map(|c| (body_id, c));
                    if todos_on {
                        let caret_b = caret_char.map(|c| d.body.char_indices().nth(c).map(|(b, _)| b).unwrap_or(d.body.len()));
                        d.live_boxes.extend(NotesApp::task_buttons(ui, &d.body, &out, &todo_tags, caret_b, weak));
                        // A popover asked for by Shift+Ctrl+T opens under its line.
                        if let Some(n) = self.task_pop_line.take() {
                            let start: usize = d.body.split_inclusive('\n').take(n).map(str::len).sum();
                            let row = out.galley.pos_from_cursor(egui::text::CCursor::new(d.body[..start.min(d.body.len())].chars().count())).translate(out.galley_pos.to_vec2());
                            let right = out.response.response.rect.right();
                            self.task_pop = Some(super::todos::TaskPop { line: n, at: Pos2::new(right - 240.0, row.bottom() + 6.0), fresh: true, tag_input: String::new() });
                        }
                    }
                    if live_on {
                        let raw = if tick.is_some() || d.live_hold.is_some() { live_raw } else { super::live_edit::shift_raw(&live_before, &d.body, live_raw) };
                        let (more, _nodes) = super::live_edit::decorate(ui, &d.body, raw, live_held, &out, &live_look, glow_under);
                        d.live_boxes.extend(more);
                        #[cfg(test)]
                        {
                            d.nodes = _nodes;
                        }
                    }
                    // Where a selection sits on screen, for the format bar.
                    if let Some(range) = out.cursor_range
                        && !range.is_empty()
                        && ui.ctx().memory(|m| m.has_focus(egui::Id::unique("note-body")))
                    {
                        let (lo, hi) = if range.primary.index.0 <= range.secondary.index.0 { (range.primary, range.secondary) } else { (range.secondary, range.primary) };
                        let top = out.galley.pos_from_cursor(lo).translate(out.galley_pos.to_vec2());
                        let bottom = out.galley.pos_from_cursor(hi).translate(out.galley_pos.to_vec2());
                        sel_rect = Some((top, bottom, out.text_clip_rect));
                    }
                    // Spelling: the note's text goes to the checker, and the misspelled words on
                    // screen are underlined. A right-click on one gives the menu its suggestions.
                    self.spelling.follow(&d.path, &d.body);
                    let spell_caret = out.cursor_range.filter(|_| ctx.memory(|m| m.has_focus(body_id))).map(|r| r.primary.index.0);
                    self.spelling.draw(ui, &d.body, &out, spell_caret, editor_size * fonts::scale());
                    if out.response.response.secondary_clicked()
                        && let Some(p) = out.response.response.interact_pointer_pos()
                    {
                        let cc = out.galley.cursor_from_pos(p - out.galley_pos);
                        let byte = d.body.char_indices().nth(cc.index.0).map(|(b, _)| b).unwrap_or(d.body.len());
                        self.spelling.right_click(&d.body, byte);
                    }
                    let spell_word = self.spelling.menu_word(&d.body);
                    let mut spell_act = None;
                    let r = out.response.response;
                    if r.changed() {
                        changed = true;
                    }
                    // The standard editing menu. The command runs next frame, with the keyboard back
                    // in the text (so the selection is kept).
                    // A click on the menu takes the keyboard from the text, which drops its selection
                    // before the item is drawn: the menu works on the selection it was opened on.
                    let menu_sel = egui::Id::unique("note-menu-selection");
                    let opened_on = ui.ctx().data_mut(|m| m.remove_temp::<egui::text_edit::TextEditState>(menu_sel));
                    let has_sel = opened_on.as_ref().or(egui::TextEdit::load_state(ui.ctx(), r.id).as_ref()).and_then(|s| s.cursor.char_range()).is_some_and(|c| !c.is_empty());
                    // The journal bullet the menu was opened on.
                    let menu_bullet = opened_on.clone().or_else(|| egui::TextEdit::load_state(ui.ctx(), r.id)).and_then(|s| s.cursor.char_range()).and_then(|c| {
                        let b = super::journal::byte_of(&d.body, c.primary.index.0);
                        let line = d.body[..b].matches('\n').count();
                        crate::outline::bullets(&d.body).into_iter().find(|x| journal_on && x.line == line)
                    });
                    // Any other block: a link to it.
                    let menu_block = if menu_bullet.is_some() {
                        None
                    } else {
                        opened_on.clone().or_else(|| egui::TextEdit::load_state(ui.ctx(), r.id)).and_then(|s| s.cursor.char_range()).and_then(|c| crate::outline::block_at(&d.body, d.body[..super::journal::byte_of(&d.body, c.primary.index.0)].matches('\n').count()))
                    };
                    // A right-click on a node's dot (or Shift+F10 on the selected one): its own menu,
                    // at the dot, instead of the text's.
                    let node_menu_id = egui::Id::unique("node-menu");
                    let right_dot = r.interact_pointer_pos().filter(|_| r.secondary_clicked()).and_then(|p| d.live_boxes.iter().find(|(rc, h)| matches!(h, super::live_edit::Hit::Node(_)) && rc.contains(p)).map(|(rc, _)| rc.center()));
                    let node_at = egui::Id::unique("node-menu-at");
                    let open_at = right_dot.or(node_menu_key);
                    if let Some(p) = open_at {
                        ctx.data_mut(|m| m.insert_temp(node_at, p));
                    }
                    let node_bullet = d.node.and_then(|n| crate::outline::bullets(&d.body).into_iter().find(|b| b.line == n));
                    if let (Some(b), Some(at)) = (&node_bullet, ctx.data(|m| m.get_temp::<Pos2>(node_at))) {
                        let folded = {
                            let all = crate::outline::bullets(&d.body);
                            let keys = crate::outline::keys(&d.body, &all);
                            all.iter().position(|x| x.line == b.line).is_some_and(|i| self.folds.folded(&d.path, &keys[i], b.collapsed))
                        };
                        rivet_menu::context_at(&ctx, node_menu_id, at + Vec2::new(4.0, 6.0), r.layer_id, open_at.is_some(), |m| {
                            if m.item(t!("bullet-zoom-in"), "Ctrl+Click", Some(b.line) != zoom) {
                                zoom_act = Some(ZoomAct::To(Some(b.line)));
                            }
                            if m.item(if folded { t!("bullet-unfold") } else { t!("bullet-fold") }, "", b.children) {
                                node_act = Some(NodeAct::Fold(b.line));
                            }
                            m.separator();
                            if m.item(t!("bullet-copy-link"), "", true) {
                                bullet_act = Some(BulletAct::Link(b.line, false));
                            }
                            if m.item(t!("bullet-copy-file-link"), "", true) {
                                bullet_act = Some(BulletAct::Link(b.line, true));
                            }
                            m.separator();
                            if m.item(t!("bullet-move-up"), "", true) {
                                node_act = Some(NodeAct::Move(b.line, true));
                            }
                            if m.item(t!("bullet-move-down"), "", true) {
                                node_act = Some(NodeAct::Move(b.line, false));
                            }
                            if m.item(t!("bullet-indent"), "", true) {
                                node_act = Some(NodeAct::Indent(b.line, true));
                            }
                            if m.item(t!("bullet-outdent"), "", b.depth > 0) {
                                node_act = Some(NodeAct::Indent(b.line, false));
                            }
                            m.separator();
                            m.menu(t!("bullet-signifier"), |m| {
                                for (label, mark) in SIGNIFIERS {
                                    let on = b.mark == mark || (mark.is_none() && b.mark == Some('n')) || (mark == Some('x') && b.mark == Some('X'));
                                    if m.radio(signifier_words(label), "", on) && !on {
                                        bullet_act = Some(BulletAct::Mark(b.line, mark));
                                    }
                                }
                            });
                            if daily_on && matches!(b.mark, Some(' ' | '/')) && m.item(t!("bullet-migrate"), "", true) {
                                bullet_act = Some(BulletAct::Migrate(b.line));
                            }
                            m.separator();
                            if m.item(t!("bullet-delete"), "", Some(b.line) != zoom) {
                                node_act = Some(NodeAct::Delete(b.line));
                            }
                        });
                    }
                    if right_dot.is_none() && !egui::Popup::is_id_open(&ctx, node_menu_id) {
                        let open = rivet_menu::context(&r, |m| {
                            if let Some(ui) = m.ui() {
                                let kept = if ui.memory(|m| m.has_focus(r.id)) { egui::TextEdit::load_state(ui.ctx(), r.id) } else { opened_on.clone() };
                                if let Some(s) = kept {
                                    ui.ctx().data_mut(|m| m.insert_temp(menu_sel, s));
                                }
                            }
                            // On a misspelled word: what may be meant, Add to Dictionary and Ignore.
                            if let Some(w) = &spell_word {
                                spell_act = super::spelling::Spelling::menu_rows(m, w);
                            }
                            for (label, sc, c, on) in [(t!("text-undo"), "Ctrl+Z", EditCmd::Undo, true), (t!("text-redo"), "Ctrl+Shift+Z", EditCmd::Redo, true)] {
                                if m.item(label, sc, on) {
                                    edit = Some(c);
                                }
                            }
                            m.separator();
                            for (label, sc, c, on) in [(t!("text-cut"), "Ctrl+X", EditCmd::Cut, has_sel), (t!("text-copy"), "Ctrl+C", EditCmd::Copy, has_sel), (t!("text-paste"), "Ctrl+V", EditCmd::Paste, true), (t!("text-delete"), "", EditCmd::Delete, has_sel)] {
                                if m.item(label, sc, on) {
                                    edit = Some(c);
                                }
                            }
                            m.separator();
                            if m.item(t!("text-select-all"), "Ctrl+A", true) {
                                edit = Some(EditCmd::SelectAll);
                            }
                            m.separator();
                            m.menu(t!("menu-format"), |m| {
                                for (k, (a, f)) in keys::FORMATS.iter().enumerate() {
                                    if [4, 5, 9, 14].contains(&k) {
                                        m.separator();
                                    }
                                    if m.action(&km, a, true) {
                                        fmt_pick = Some(*f);
                                    }
                                }
                                if journal_on {
                                    m.separator();
                                    if m.action(&km, &keys::JOURNAL_BLOCK, menu_bullet.is_none()) {
                                        bullet_act = Some(BulletAct::Start);
                                    }
                                }
                            });
                            if let Some(k) = menu_block {
                                m.separator();
                                let heading = k.kind == crate::outline::Kind::Heading;
                                if m.item(if heading { t!("text-copy-heading-link") } else { t!("text-copy-block-link") }, &km.shown(&keys::COPY_BLOCK_LINK), true) {
                                    bullet_act = Some(BulletAct::Link(k.first, false));
                                }
                                if m.item(t!("bullet-copy-file-link"), "", true) {
                                    bullet_act = Some(BulletAct::Link(k.first, true));
                                }
                            }
                            if let Some(b) = &menu_bullet {
                                m.separator();
                                if m.item(t!("bullet-zoom-in"), "Alt+Right", Some(b.line) != zoom) {
                                    zoom_act = Some(ZoomAct::To(Some(b.line)));
                                }
                                if m.item(t!("bullet-copy-link"), &km.shown(&keys::COPY_BLOCK_LINK), true) {
                                    bullet_act = Some(BulletAct::Link(b.line, false));
                                }
                                if m.item(t!("bullet-copy-file-link"), "", true) {
                                    bullet_act = Some(BulletAct::Link(b.line, true));
                                }
                                m.menu(t!("bullet-signifier"), |m| {
                                    for (label, mark) in SIGNIFIERS {
                                        let on = b.mark == mark || (mark.is_none() && b.mark == Some('n')) || (mark == Some('x') && b.mark == Some('X'));
                                        if m.radio(signifier_words(label), "", on) && !on {
                                            bullet_act = Some(BulletAct::Mark(b.line, mark));
                                        }
                                    }
                                });
                                if daily_on && matches!(b.mark, Some(' ' | '/')) && m.item(t!("bullet-migrate"), "", true) {
                                    bullet_act = Some(BulletAct::Migrate(b.line));
                                }
                            }
                        });
                        if !open {
                            self.spelling.menu_closed();
                        }
                    } else {
                        self.spelling.menu_closed();
                    }
                    if let Some(a) = spell_act
                        && self.spelling.apply(a, &mut d.body)
                    {
                        changed = true;
                    }
                });
            });
        });
        d.scroll = shown.state.clamped_offset().y;
        // A note just opened isn't laid out yet, and its caret asks to be scrolled to: until the
        // place is reached (a few frames at most), that ask is dropped and the place set again.
        d.restore_scroll = d.restore_scroll.filter(|(y, left)| *left > 0 && (d.scroll - y).abs() > 0.5).map(|(y, left)| (y, left - 1));
        if d.restore_scroll.is_some() {
            egui::scroll_area::State::default().store(&ctx, shown.id);
            ctx.request_repaint();
        }
        if changed {
            d.dirty = true;
            d.edited_at = now;
            // Typing lets go of the selected node.
            d.node = None;
        }
        // A zoomed bullet whose own words changed is kept under its new key.
        if let (Some(old), Some(k)) = (zoom_before, d.zoom.clone())
            && old != d.body
            && let Some((_, new)) = crate::outline::follow_folds(&old, &d.body, std::slice::from_ref(&k)).into_iter().next()
        {
            d.zoom = Some(new);
        }
        // The format bar: over a selection while the text has the keyboard, and kept up while
        // the pointer is on it (a click there takes the keyboard from the text first).
        let keep = self.fmt_bar.is_some_and(|r| ctx.pointer_hover_pos().is_some_and(|p| r.expand(6.0).contains(p)));
        // Not while the right-click menu is open: it would sit over the menu, and a press on the
        // menu would close it before its Copy or Cut could run.
        let sel_rect = sel_rect.filter(|_| !covered && !egui::Popup::is_any_open(&ctx));
        let keep = keep && !covered && !egui::Popup::is_any_open(&ctx);
        match (sel_rect, keep) {
            (Some((top, bottom, clip)), _) => {
                if let Some(f) = self.format_bar(&ctx, top, bottom, clip) {
                    fmt_pick = Some(f);
                }
            }
            (None, true) => {
                if let Some(r) = self.fmt_bar {
                    let (top, bottom) = (Rect::from_min_size(r.left_bottom() + Vec2::new(0.0, 8.0), Vec2::ZERO), Rect::from_min_size(r.left_bottom(), Vec2::ZERO));
                    if let Some(f) = self.format_bar(&ctx, top, bottom, ctx.content_rect()) {
                        fmt_pick = Some(f);
                    }
                }
            }
            (None, false) => self.fmt_bar = None,
        }
        if fmt_pick.is_some() {
            self.pending_fmt = fmt_pick;
            ctx.request_repaint();
        }
        if let Some(t) = title_commit {
            self.retitle(&t);
        }
        if wrote_other {
            self.rescan();
        }
        if todos_on && !covered {
            self.task_popover(&ctx);
        }
        if let Some((t, s, whole)) = follow {
            self.follow_link(&t, s.as_deref(), whole);
        }
        if let Some((n, old, new)) = heading_renamed {
            self.rename_heading(n, &old, &new);
        }
        if let Some(a) = node_act {
            self.node_act(&ctx, a, now);
        }
        if read_now {
            self.toggle_reading(&ctx);
        }
        if mode_now {
            self.s.live_mode = !self.s.live_mode;
            self.s.save();
        }
        match zoom_act {
            Some(ZoomAct::To(line)) => self.zoom_to(&ctx, line),
            Some(ZoomAct::Out) => self.zoom_out(&ctx, false),
            None => {}
        }
        match bullet_act {
            Some(BulletAct::Start) => {
                self.journal_pending = true;
                ctx.memory_mut(|m| m.request_focus(egui::Id::unique("note-body")));
                ctx.request_repaint();
            }
            Some(BulletAct::Link(line, file)) => self.copy_bullet_link(&ctx, line, file),
            Some(BulletAct::Mark(line, mark)) => {
                if let Some(d) = self.doc.as_mut()
                    && let Some(t) = crate::outline::set_mark(&d.body, line, mark)
                {
                    d.body = t;
                    d.dirty = true;
                    d.edited_at = now;
                }
            }
            Some(BulletAct::Migrate(line)) => self.migrate_to_today(line),
            None => {}
        }
        if let Some(c) = edit {
            self.edit_cmd = Some(c);
            let body_id = egui::Id::unique("note-body");
            if let Some(s) = ctx.data_mut(|m| m.remove_temp::<egui::text_edit::TextEditState>(egui::Id::unique("note-menu-selection"))) {
                s.store(&ctx, body_id);
            }
            ctx.memory_mut(|m| m.request_focus(body_id));
            ctx.request_repaint();
        }
    }

    /// A small bar over the selected text: bold, italic, strikethrough, code, link, headings,
    /// list and quote. Returns the format clicked.
    fn format_bar(&mut self, ctx: &egui::Context, top: Rect, bottom: Rect, clip: Rect) -> Option<rivet_md::format::Fmt> {
        use rivet_md::format::Fmt;
        let v = ctx.global_style().visuals.clone();
        let list_icon = self.icon(ctx, &["view-list-symbolic"], 14.0);
        let quote_icon = self.icon(ctx, &["format-text-blockquote-symbolic", "mail-reply-sender-symbolic"], 14.0);
        let link_icon = self.icon(ctx, &["insert-link-symbolic"], 14.0);
        let size = Vec2::new(372.0, 34.0);
        // Above the selection's first line, or below its last when there's no room above.
        let mut pos = Pos2::new(top.left().clamp(clip.left(), (clip.right() - size.x).max(clip.left())), top.top() - size.y - 6.0);
        if pos.y < clip.top() {
            pos.y = bottom.bottom() + 6.0;
        }
        let pick = std::cell::Cell::new(None);
        let tip = |words: &str, a: &rivet_look::keys::Action| self.tip(words, a);
        let resp = egui::Area::new(egui::Id::unique("fmt-bar")).order(egui::Order::Foreground).fixed_pos(pos).show(ctx, |ui| {
            egui::Frame::popup(ui.style()).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(4, 3)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 1.0;
                    ui.spacing_mut().button_padding = Vec2::new(7.0, 4.0);
                    let fg = v.text_color();
                    let b = |ui: &mut egui::Ui, text: egui::RichText, tip: &str, f: Fmt| {
                        if ui.add(egui::Button::new(text).frame_when_inactive(false).min_size(Vec2::new(28.0, 26.0)).corner_radius(r_sm())).role(Role::Button, tip).on_hover_text(tip).clicked() {
                            pick.set(Some(f));
                        }
                    };
                    let font = fonts::ui_font(14.0);
                    b(ui, egui::RichText::new("B").font(egui::FontId::new(font.size, rivet_look::live::editor_bold_family())).color(fg), &tip(keys::BOLD.words(), &keys::BOLD), Fmt::Bold); // check-app: allow (the note font the person picked; ui_font is the interface font)
                    b(ui, egui::RichText::new("I").font(font.clone()).italics().color(fg), &tip(keys::ITALIC.words(), &keys::ITALIC), Fmt::Italic);
                    b(ui, egui::RichText::new("S").font(font.clone()).strikethrough().color(fg), &tip(keys::STRIKETHROUGH.words(), &keys::STRIKETHROUGH), Fmt::Strike);
                    b(ui, egui::RichText::new("</>").font(egui::FontId::monospace(12.5)).color(fg), &tip(t!("fmt-code"), &keys::INLINE_CODE), Fmt::Code);
                    let ib = |ui: &mut egui::Ui, icon: &Option<egui::TextureHandle>, fallback: &str, tip: &str, f: Fmt| {
                        let btn = match icon {
                            Some(t) => egui::Button::image(egui::Image::from_texture(t).fit_to_exact_size(Vec2::splat(14.0)).tint(fg)),
                            None => egui::Button::new(egui::RichText::new(fallback).font(fonts::ui_font(12.5)).color(fg)),
                        };
                        if ui.add(btn.frame_when_inactive(false).min_size(Vec2::new(28.0, 26.0)).corner_radius(r_sm())).role(Role::Button, tip).on_hover_text(tip).clicked() {
                            pick.set(Some(f));
                        }
                    };
                    ib(ui, &link_icon, keys::LINK.words(), &tip(keys::LINK.words(), &keys::LINK), Fmt::Link);
                    ui.add_space(3.0);
                    let sep = ui.allocate_exact_size(Vec2::new(1.0, 18.0), Sense::hover()).0;
                    ui.painter().line_segment([sep.center_top(), sep.center_bottom()], Stroke::new(1.0, v.weak_text_color().gamma_multiply(0.5)));
                    ui.add_space(3.0);
                    for (n, f, a) in [("H1", Fmt::Heading(1), keys::HEADING_1), ("H2", Fmt::Heading(2), keys::HEADING_2), ("H3", Fmt::Heading(3), keys::HEADING_3)] {
                        b(ui, egui::RichText::new(n).font(fonts::ui_font(12.5)).strong().color(fg), &tip(a.words(), &a), f);
                    }
                    ui.add_space(3.0);
                    let sep = ui.allocate_exact_size(Vec2::new(1.0, 18.0), Sense::hover()).0;
                    ui.painter().line_segment([sep.center_top(), sep.center_bottom()], Stroke::new(1.0, v.weak_text_color().gamma_multiply(0.5)));
                    ui.add_space(3.0);
                    ib(ui, &list_icon, t!("fmt-list"), &tip(t!("fmt-bulleted-list"), &keys::BULLETED_LIST), Fmt::Bullet);
                    ib(ui, &None, "1.", &tip(t!("fmt-numbered-list"), &keys::NUMBERED_LIST), Fmt::Numbered);
                    ib(ui, &quote_icon, keys::QUOTE.words(), &tip(keys::QUOTE.words(), &keys::QUOTE), Fmt::Quote);
                });
            });
        });
        self.fmt_bar = Some(resp.response.rect);
        pick.get()
    }

    // ---------------------------------------------------------------- welcome

    fn welcome(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let v = ui.visuals().clone();
        let icon = self.app_icon(&ctx);
        ui.vertical_centered(|ui| {
            ui.add_space((ui.available_height() * 0.16).max(20.0));
            if let Some(t) = &icon {
                ui.add(egui::Image::from_texture(t).fit_to_exact_size(Vec2::splat(88.0)));
            }
            ui.add_space(8.0);
            ui.label(egui::RichText::new("Rivet Notes").size(24.0 * rivet_look::fonts::scale()).strong()); // check-app: allow (the app's name)
            ui.label(egui::RichText::new(t!("welcome-line")).color(v.weak_text_color()));
            ui.add_space(18.0);
            if ui.add(rivet_look::widgets::primary(ui, egui::Button::new(egui::RichText::new(t!("menu-open-vault")).color(v.selection.stroke.color))).corner_radius(r_md()).min_size(Vec2::new(220.0, 36.0))).clicked() {
                self.ask_vault();
            }
            let recent: Vec<PathBuf> = self.s.vaults.iter().filter(|p| p.is_dir()).cloned().collect();
            if !recent.is_empty() {
                ui.add_space(18.0);
                ui.label(egui::RichText::new(t!("welcome-recent")).small().color(v.weak_text_color()));
                for p in recent {
                    let name = crate::vault::vault_name(&p);
                    if ui.link(name).on_hover_text(p.display().to_string()).clicked() {
                        self.open_vault(p);
                    }
                }
            }
        });
    }

    // ---------------------------------------------------------------- questions

    fn prompts(&mut self, ctx: &egui::Context) {
        let Some(prompt) = self.prompt.take() else { return };
        let place = |f: &str| if f.is_empty() { t!("prompt-at-top").to_string() } else { t!("prompt-in", folder = f) };
        match prompt {
            Prompt::NewNote { folder, mut title } => {
                let line = place(&folder);
                match dialog::ask(ctx, "notes-new-note", &Question::new(t!("prompt-new-note"), t!("prompt-create")).line(&line), &mut title, t!("prompt-title")) {
                    Some(Answer::Yes) if !title.trim().is_empty() => self.new_note(&folder, &title),
                    Some(_) => {}
                    None => self.prompt = Some(Prompt::NewNote { folder, title }),
                }
            }
            Prompt::NewFolder { parent, mut name } => {
                let line = place(&parent);
                match dialog::ask(ctx, "notes-new-folder", &Question::new(t!("prompt-new-folder"), t!("prompt-create")).line(&line), &mut name, t!("prompt-folder-name")) {
                    Some(Answer::Yes) if !name.trim().is_empty() && !name.contains('/') => {
                        if let Some(vlt) = &self.vault {
                            let p = vlt.join(&parent).join(name.trim());
                            if let Err(e) = std::fs::create_dir_all(&p) {
                                self.note_msg = Some((t!("msg-folder-failed", error = e.to_string()), true));
                            }
                            self.current_folder = p.strip_prefix(vlt).map(|r| r.to_string_lossy().replace('\\', "/")).unwrap_or_default();
                        }
                        self.rescan();
                    }
                    Some(Answer::Yes) => self.prompt = Some(Prompt::NewFolder { parent, name }),
                    Some(Answer::No) => {}
                    None => self.prompt = Some(Prompt::NewFolder { parent, name }),
                }
            }
            Prompt::Rename { path, mut name } => match dialog::ask(ctx, "notes-rename", &Question::new(t!("prompt-rename"), t!("prompt-rename")), &mut name, t!("prompt-new-name")) {
                Some(Answer::Yes) => self.rename(&path, &name),
                Some(Answer::No) => {}
                None => self.prompt = Some(Prompt::Rename { path, name }),
            },
            Prompt::Delete(path) => {
                let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let title = t!("prompt-trash-title", name = name);
                let line = if path.is_dir() { t!("prompt-trash-folder") } else { t!("prompt-trash-note") };
                match dialog::confirm(ctx, "notes-delete", &Question::danger(&title, t!("prompt-trash")).line(line)) {
                    Some(Answer::Yes) => self.trash(&path),
                    Some(Answer::No) => {}
                    None => self.prompt = Some(Prompt::Delete(path)),
                }
            }
            Prompt::Conflict => {
                let q = Question::danger(t!("prompt-changed-title"), t!("prompt-changed-load")).line(t!("prompt-changed-line")).no(t!("prompt-changed-keep"));
                match dialog::confirm(ctx, "notes-conflict", &q) {
                    Some(Answer::Yes) => {
                        if let Some(p) = self.doc.take().map(|d| d.path) {
                            self.open_note(&p);
                        }
                    }
                    // Theirs is written over: the change on disk is taken as seen.
                    Some(Answer::No) => {
                        if let Some(d) = self.doc.as_mut() {
                            d.disk = super::mtime(&d.path);
                        }
                        self.save_now();
                    }
                    None => self.prompt = Some(Prompt::Conflict),
                }
            }
        }
    }
}

/// A toolbar icon from the icon theme, or the shared glyph when the theme has none.
/// Something the text's menu does to a journal bullet, after the menu closes.
/// A zoom asked for while the note is drawn, done once it's drawn.
enum ZoomAct {
    /// Into the bullet on this line, or all the way out.
    To(Option<usize>),
    /// Out one level.
    Out,
}

/// A bullet's node in the zoom's breadcrumb: the note's dot in a faint ring, as a node looks
/// under the pointer.
fn crumb_node(p: &egui::Painter, c: Pos2, col: Color32) {
    p.circle_stroke(c, 4.5, Stroke::new(1.0, col.gamma_multiply(0.5)));
    p.circle_filled(c, 2.0, col);
}

/// Something the selected node's menu does to it, after the menu closes.
pub(super) enum NodeAct {
    /// Fold or unfold the bullet on this line.
    Fold(usize),
    /// Move it, with what's under it, past the bullet before (true) or after it.
    Move(usize, bool),
    /// Indent it (true) or outdent it, with what's under it.
    Indent(usize, bool),
    /// Delete it with what's under it (Ctrl+Z puts it back).
    Delete(usize),
}

enum BulletAct {
    /// Start a journal block at the caret.
    Start,
    /// Copy a link to the bullet on this line (a file address with `true`).
    Link(usize, bool),
    /// Give it this signifier (None: a plain bullet, a note).
    Mark(usize, Option<char>),
    Migrate(usize),
}

/// The signifiers the text's menu offers, with the mark each writes in the box.
const SIGNIFIERS: [(&str, Option<char>); 7] = [("Todo", Some(' ')), ("Done", Some('x')), ("Event", Some('o')), ("Note", None), ("Migrated", Some('>')), ("Scheduled", Some('<')), ("Cancelled", Some('-'))]; // check-app: allow (their words are signifier-* in locales)

/// A signifier's words in the person's language.
fn signifier_words(label: &str) -> &'static str {
    match label {
        "Todo" => t!("signifier-todo"),
        "Done" => t!("signifier-done"),
        "Event" => t!("signifier-event"),
        "Note" => t!("signifier-note"),
        "Migrated" => t!("signifier-migrated"),
        "Scheduled" => t!("signifier-scheduled"),
        _ => t!("signifier-cancelled"),
    }
}

fn icon_or(icon: &Option<egui::TextureHandle>, glyph: Glyph) -> toolbar::Icon<'_> {
    match icon {
        Some(t) => t.into(),
        None => glyph.into(),
    }
}

/// A font family picker: the default entry, then the installed families, found by typing.
pub(super) fn font_pick(ui: &mut egui::Ui, id: &str, value: &mut String, default_label: &str, families: &[String]) {
    let key = egui::Id::unique(("notes-font-filter", id));
    let mut filter: String = ui.data_mut(|d| d.get_temp(key)).unwrap_or_default();
    rivet_look::widgets::font_picker(ui, id, value, families, &mut filter, default_label);
    ui.data_mut(|d| d.insert_temp(key, filter));
}

/// The byte ranges of code in Markdown: fenced blocks (with their fence lines) and `inline`
/// spans outside them.
fn code_ranges(text: &str) -> Vec<std::ops::Range<usize>> {
    let mut out = Vec::new();
    let mut pos = 0;
    let mut fence: Option<usize> = None;
    for line in text.split_inclusive('\n') {
        let t = line.trim_start();
        let is_fence = t.starts_with("```") || t.starts_with("~~~");
        match (fence, is_fence) {
            (None, true) => fence = Some(pos),
            (Some(start), true) => {
                out.push(start..pos + line.len());
                fence = None;
            }
            (Some(_), false) => {}
            (None, false) => {
                let b = line.as_bytes();
                let mut i = 0;
                while i < b.len() {
                    if b[i] == b'`'
                        && let Some(j) = line[i + 1..].find('`')
                    {
                        out.push(pos + i..pos + i + 1 + j + 1);
                        i += j + 2;
                        continue;
                    }
                    i += 1;
                }
            }
        }
        pos += line.len();
    }
    if let Some(start) = fence {
        out.push(start..text.len());
    }
    out
}

/// Put the code parts of a laid-out note in the monospace font (colors kept).
fn mono_code(job: &mut egui::text::LayoutJob, text: &str, mono: &egui::FontId) {
    let ranges = code_ranges(text);
    if ranges.is_empty() {
        return;
    }
    let mut out = Vec::with_capacity(job.sections.len() + ranges.len() * 2);
    for sec in std::mem::take(&mut job.sections) {
        // Cut the section where code starts or ends inside it.
        let (start, end): (usize, usize) = (sec.byte_range.start.into(), sec.byte_range.end.into());
        let mut cuts = vec![start, end];
        for r in &ranges {
            for c in [r.start, r.end] {
                if c > start && c < end && text.is_char_boundary(c) {
                    cuts.push(c);
                }
            }
        }
        cuts.sort_unstable();
        cuts.dedup();
        for (k, w) in cuts.windows(2).enumerate() {
            let mut part = sec.clone();
            part.byte_range = egui::text::ByteIndex::from(w[0])..egui::text::ByteIndex::from(w[1]);
            if k > 0 {
                part.leading_space = 0.0;
            }
            if ranges.iter().any(|r| r.start <= w[0] && w[1] <= r.end) {
                part.format.font_id = mono.clone();
            }
            out.push(part);
        }
    }
    job.sections = out;
}

/// A note or folder being dragged in the sidebar.
#[derive(Clone)]
struct ItemDrag {
    path: PathBuf,
    name: String,
}

/// Start dragging a row; while something is dragged over it, `target`'s drop is shown on `rect`.
/// Returns true when it was dropped here.
fn drag_and_drop(ui: &egui::Ui, resp: &egui::Response, rect: Rect, me: &Path, name: &str, target: &Path) -> bool {
    if resp.drag_started() {
        egui::DragAndDrop::set_payload(ui.ctx(), ItemDrag { path: me.to_path_buf(), name: name.to_string() });
    }
    let Some(drag) = egui::DragAndDrop::payload::<ItemDrag>(ui.ctx()) else { return false };
    // A folder can't go into itself; a note dropped where it already is does nothing.
    let pointer = ui.ctx().pointer_hover_pos();
    let over = pointer.is_some_and(|p| rect.contains(p));
    let fits = !target.starts_with(&drag.path) && drag.path.parent() != Some(target);
    if over && fits {
        let v = ui.visuals();
        ui.painter().rect_filled(rect, r_sm(), v.selection.bg_fill.gamma_multiply(0.25));
        ui.painter().rect_stroke(rect, r_sm(), Stroke::new(1.5, v.selection.bg_fill), egui::StrokeKind::Inside);
        if ui.input(|i| i.pointer.any_released()) {
            return true;
        }
    }
    false
}

/// A row of the list under the caret while a link is typed.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Sugg {
    pub label: String,
    /// What it is (a heading, bullet, paragraph…), beside it; empty for a note. A plugin's
    /// suggestion has its own few words here.
    pub kind: String,
    pub to: SuggTo,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum SuggTo {
    /// A note, by the name links use.
    Note(String),
    /// A heading or block of `note`, on body line `line`; `section` is what goes after `#`,
    /// None for a block with no ID yet.
    Target { note: PathBuf, line: usize, section: Option<String> },
    /// A plugin's suggestion (API 3): `text` in place of the bytes `start..end`.
    Plugin { start: usize, end: usize, text: String },
}

thread_local! {
    /// The last note read for its headings and blocks, with when it changed on disk.
    static READ: std::cell::RefCell<Option<(PathBuf, Option<std::time::SystemTime>, String)>> = const { std::cell::RefCell::new(None) };
}

/// A note's body (after its properties) as it is on disk, read once while it doesn't change.
fn note_body(path: &Path) -> Option<String> {
    let modified = std::fs::metadata(path).and_then(|m| m.modified()).ok();
    READ.with(|r| {
        if let Some((p, m, t)) = r.borrow().as_ref()
            && p == path
            && *m == modified
        {
            return Some(t.clone());
        }
        let text = std::fs::read_to_string(path).ok()?;
        let body = crate::vault::split(&text).1.to_string();
        *r.borrow_mut() = Some((path.to_path_buf(), modified, body.clone()));
        Some(body)
    })
}

/// What to offer at the caret while a link is typed: notes after `[[`, and a note's headings
/// and blocks after `[[Note#`. Where what's typed starts, and the rows.
fn link_suggest(notes: &[Note], open: &Path, body: &str, caret: usize) -> Option<(usize, Vec<Sugg>)> {
    if let Some((start, typed)) = crate::links::typing_link(body, caret) {
        return Some((start, link_suggestions(notes, open, &typed).into_iter().map(|n| Sugg { label: n.clone(), kind: String::new(), to: SuggTo::Note(n) }).collect()));
    }
    let (start, name, typed) = crate::targets::typing(body, caret)?;
    let note = crate::vault::resolve(notes, open, &name)?.path.clone();
    let text = if note == open { body.to_string() } else { note_body(&note)? };
    let rows = crate::targets::find(&text, &typed).into_iter().map(|t| Sugg { label: t.label, kind: t.kind.to_string(), to: SuggTo::Target { note: note.clone(), line: t.line, section: t.section } }).collect();
    Some((start, rows))
}

/// [link_suggest], with the plugins' suggestions for the caret after Notes' own (API 3). Where
/// what's typed starts (a plugin's own start when Notes has nothing here), and the rows.
fn suggest(notes: &[Note], open: &Path, body: &str, caret: usize, plugin: Vec<Sugg>) -> Option<(usize, Vec<Sugg>)> {
    let starts = plugin.iter().filter_map(|s| if let SuggTo::Plugin { start, .. } = s.to { Some(start) } else { None }).min();
    match link_suggest(notes, open, body, caret) {
        Some((start, mut rows)) => {
            rows.extend(plugin);
            Some((start, rows))
        }
        None => starts.map(|start| (start, plugin)),
    }
}

/// Notes to offer after `[[`, best first (the open note left out): their names as links use them.
fn link_suggestions(notes: &[Note], open: &Path, typed: &str) -> Vec<String> {
    let typed = typed.trim();
    let mut scored: Vec<(i32, &Note)> = notes.iter().filter(|n| n.path != open).filter_map(|n| rivet_look::quick::fuzzy_score(&n.title, typed).max(rivet_look::quick::fuzzy_score(&n.rel, typed).map(|s| s - 200)).map(|s| (s, n))).collect();
    if typed.is_empty() {
        scored.sort_by_key(|s| std::cmp::Reverse(s.1.modified));
    } else {
        scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.title.to_lowercase().cmp(&b.1.title.to_lowercase())));
    }
    scored.into_iter().take(8).map(|(_, n)| n.title.clone()).collect()
}

/// Where a popup `size` big goes for the caret at `at`, inside `bounds` (the note's page): under
/// the line when it fits, over it otherwise, and when neither fits, on the roomier side with its
/// height cut to that room (its list scrolls). Returns its top left and the height it gets.
fn popup_place(at: Rect, size: Vec2, bounds: Rect) -> (Pos2, f32) {
    const GAP: f32 = 4.0;
    let below = bounds.bottom() - (at.bottom() + GAP);
    let above = (at.top() - GAP) - bounds.top();
    let x = at.left().min(bounds.right() - size.x).max(bounds.left());
    if size.y <= below {
        (Pos2::new(x, at.bottom() + GAP), size.y)
    } else if size.y <= above {
        (Pos2::new(x, at.top() - GAP - size.y), size.y)
    } else if below >= above {
        (Pos2::new(x, at.bottom() + GAP), below.max(0.0))
    } else {
        (Pos2::new(x, bounds.top()), above.max(0.0))
    }
}

/// The slash menu for the caret at `at`, kept inside `bounds`. Returns the item clicked.
fn slash_popup(ctx: &egui::Context, at: Rect, bounds: Rect, items: &[&crate::slash::Item], sel: &mut usize) -> Option<crate::slash::Kind> {
    *sel = (*sel).min(items.len().saturating_sub(1));
    let mut picked = None;
    let row_h = 40.0;
    // The heading, the key hint and the frame's margins around the rows.
    let chrome = 54.0;
    let shown = items.len().min(8);
    let legend = rivet_look::quick::legend(&[("Up/Down", t!("legend-choose")), ("Enter", t!("legend-add")), ("Esc", t!("legend-close"))]);
    // As wide as its longest words need, so a longer language's hints and legend stay whole.
    let width = |text: &str, font: egui::FontId| ctx.fonts_mut(|f| f.layout_no_wrap(text.to_string(), font, egui::Color32::WHITE).size().x);
    let needed = items.iter().map(|it| 56.0 + width(it.shown().0, fonts::ui_font(13.0)).max(width(it.shown().1, fonts::ui_font(11.0)))).fold(width(&legend, fonts::ui_font(11.0)) + 4.0, f32::max);
    let w = needed.clamp(280.0, (bounds.width() - 12.0).max(280.0));
    let (pos, h) = popup_place(at, Vec2::new(w + 12.0, shown as f32 * row_h + chrome), bounds);
    let rows_h = (h - chrome).max(row_h * 2.0);
    egui::Area::new(egui::Id::unique("slash-menu")).order(egui::Order::Foreground).fixed_pos(pos).show(ctx, |ui| {
        egui::Frame::popup(ui.style()).corner_radius(r_md()).inner_margin(egui::Margin::same(6)).show(ui, |ui| {
            ui.set_width(w);
            let v = ui.visuals().clone();
            ui.label(egui::RichText::new(t!("slash-blocks").to_uppercase()).font(fonts::ui_font(10.5)).color(v.weak_text_color()));
            ui.add_space(2.0);
            egui::ScrollArea::vertical().max_height(rows_h).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for (i, it) in items.iter().enumerate() {
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(w, row_h), Sense::click());
                    let resp = resp.role(Role::ListBoxOption, it.shown().0).selected(i == *sel).described(it.shown().1);
                    if resp.hovered() && ui.input(|i| i.pointer.delta() != Vec2::ZERO) {
                        *sel = i;
                    }
                    if i == *sel {
                        let (fill, stroke) = selected_tile(&v, v.window_fill);
                        ui.painter().rect_filled(r, r_sm(), fill);
                        ui.painter().rect_stroke(r, r_sm(), stroke, egui::StrokeKind::Inside);
                        ui.scroll_to_rect(r, None);
                    }
                    // A tile with the block's mark, then its name and a hint.
                    let tile = Rect::from_center_size(Pos2::new(r.left() + 22.0, r.center().y), Vec2::splat(28.0));
                    ui.painter().rect_filled(tile, r_sm(), palette::mix(v.window_fill, v.text_color(), 0.08));
                    ui.painter().text(tile.center(), Align2::CENTER_CENTER, it.mark, egui::FontId::monospace(12.0), v.text_color());
                    let (fg, weak) = if i == *sel { (selected_text(&v, v.strong_text_color()), selected_weak(&v, v.weak_text_color())) } else { (v.strong_text_color(), v.weak_text_color()) };
                    ui.painter().text(Pos2::new(r.left() + 46.0, r.top() + 13.0), Align2::LEFT_CENTER, it.shown().0, fonts::ui_font(13.0), fg);
                    ui.painter().text(Pos2::new(r.left() + 46.0, r.bottom() - 11.0), Align2::LEFT_CENTER, it.shown().1, fonts::ui_font(11.0), weak);
                    if resp.clicked() {
                        picked = Some(it.kind);
                    }
                }
            });
            ui.add_space(2.0);
            ui.label(egui::RichText::new(legend).size(11.0 * rivet_look::fonts::scale()).color(v.weak_text_color()));
        });
    });
    picked
}

/// The list of suggestions for the caret at `at`, kept inside `bounds`: notes, or a note's
/// headings and blocks. Returns the one clicked.
fn link_popup(ctx: &egui::Context, at: Rect, bounds: Rect, sugg: &[Sugg], sel: &mut usize) -> Option<Sugg> {
    *sel = (*sel).min(sugg.len().saturating_sub(1));
    let mut picked = None;
    let wide = sugg.iter().any(|s| !s.kind.is_empty());
    let w = if wide { 340.0 } else { 300.0 };
    let chrome = 34.0;
    let (pos, h) = popup_place(at, Vec2::new(w + 8.0, sugg.len().min(10) as f32 * 26.0 + chrome), bounds);
    let rows_h = (h - chrome).max(26.0 * 2.0);
    egui::Area::new(egui::Id::unique("link-suggestions")).order(egui::Order::Foreground).fixed_pos(pos).show(ctx, |ui| {
        egui::Frame::popup(ui.style()).corner_radius(r_md()).inner_margin(egui::Margin::same(4)).show(ui, |ui| {
            ui.set_width(w);
            let v = ui.visuals().clone();
            egui::ScrollArea::vertical().max_height(rows_h).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for (i, s) in sugg.iter().enumerate() {
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(w, 26.0), Sense::click());
                    let name = if s.kind.is_empty() { s.label.clone() } else { format!("{}, {}", s.label, s.kind) };
                    let resp = resp.role(Role::ListBoxOption, name).selected(i == *sel);
                    if resp.hovered() && ui.input(|i| i.pointer.delta() != Vec2::ZERO) {
                        *sel = i;
                    }
                    if i == *sel {
                        let (fill, stroke) = selected_tile(&v, v.window_fill);
                        ui.painter().rect_filled(r, r_sm(), fill);
                        ui.painter().rect_stroke(r, r_sm(), stroke, egui::StrokeKind::Inside);
                        ui.scroll_to_rect(r, None);
                    }
                    // What it is at the right, faintly; its words fill the rest.
                    let kind_w = if s.kind.is_empty() { 0.0 } else { (ui.fonts_mut(|f| f.layout_no_wrap(s.kind.clone(), fonts::ui_font(11.5), v.weak_text_color()).size().x) + 20.0).max(76.0) };
                    let chosen = i == *sel;
                    if !s.kind.is_empty() {
                        let weak = if chosen { selected_weak(&v, v.weak_text_color()) } else { v.weak_text_color() };
                        ui.painter().text(r.right_center() - Vec2::new(10.0, 0.0), Align2::RIGHT_CENTER, &s.kind, fonts::ui_font(11.5), weak);
                    }
                    let words = Rect::from_min_max(r.min, Pos2::new(r.right() - kind_w, r.bottom())).shrink(4.0);
                    let strong = s.kind == t!("target-heading");
                    ui.painter().with_clip_rect(words).text(
                        r.left_center() + Vec2::new(10.0, 0.0),
                        Align2::LEFT_CENTER,
                        &s.label,
                        fonts::ui_font(13.0),
                        if chosen {
                            selected_text(&v, v.strong_text_color())
                        } else if strong {
                            v.strong_text_color()
                        } else {
                            v.text_color()
                        },
                    );
                    if resp.clicked() {
                        picked = Some(s.clone());
                    }
                }
            });
            ui.add_space(2.0);
            ui.label(egui::RichText::new(rivet_look::quick::legend(&[("Up/Down", t!("legend-choose")), (t!("legend-enter-or-tab"), t!("legend-link")), ("Esc", t!("legend-close"))])).size(11.0 * rivet_look::fonts::scale()).color(v.weak_text_color()));
        });
    });
    picked
}

/// What's being dragged, under the pointer.
fn drag_label(ctx: &egui::Context) {
    let Some(drag) = egui::DragAndDrop::payload::<ItemDrag>(ctx) else { return };
    let Some(pos) = ctx.pointer_hover_pos() else { return };
    let v = ctx.global_style().visuals.clone();
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::unique("note-drag")));
    let g = painter.layout_no_wrap(drag.name.clone(), fonts::ui_font(12.5), v.selection.stroke.color);
    let r = Rect::from_min_size(pos + Vec2::new(14.0, 10.0), g.size() + Vec2::new(16.0, 8.0));
    painter.rect_filled(r, r_sm(), v.selection.bg_fill);
    painter.galley(r.min + Vec2::new(8.0, 4.0), g, v.selection.stroke.color);
    ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
}

/// What the sidebar's panels draw from.
struct SideData {
    notes: Vec<Note>,
    folders: Vec<String>,
    tags: Vec<(String, usize)>,
    collapsed: BTreeSet<String>,
    open: Option<PathBuf>,
    root: PathBuf,
    current: String,
    folder_icon: Option<egui::TextureHandle>,
    note_icon: Option<egui::TextureHandle>,
    tag_icon: Option<egui::TextureHandle>,
    /// The templates folder, shown with its own icon and left out of the tags.
    templates: String,
    template_icon: Option<egui::TextureHandle>,
}

/// One panel's contents: the folder tree, or the tags with their notes.
fn panel(ui: &mut egui::Ui, kind: Browse, data: &SideData, pick: &mut Option<Pick>) {
    // Right-click empty space: this panel's menu.
    let bg = ui.interact(ui.max_rect(), egui::Id::unique(("notes-side-bg", kind == Browse::Tags)), Sense::CLICK).role(Role::GenericContainer, crate::layout::title(kind));
    let root = &data.root;
    rivet_menu::context(&bg, |m| {
        let key = menu_key(m, &keys::NEW_NOTE);
        if m.item(t!("side-new-note"), &key, true) {
            *pick = Some(Pick::NewNote(String::new()));
        }
        let key = menu_key(m, &keys::NEW_FOLDER);
        if m.item(t!("side-new-folder"), &key, true) {
            *pick = Some(Pick::NewFolder(String::new()));
        }
        m.separator();
        if m.item(t!("side-collapse-all"), "", true) {
            *pick = Some(Pick::FoldAll(true, kind));
        }
        if m.item(t!("side-expand-all"), "", true) {
            *pick = Some(Pick::FoldAll(false, kind));
        }
        m.separator();
        let key = menu_key(m, &keys::RELOAD);
        if m.item(keys::RELOAD.words(), &key, true) {
            *pick = Some(Pick::Reload);
        }
        if m.item(t!("side-open-in-files"), "", true) {
            *pick = Some(Pick::ShowInFiles(root.clone()));
        }
    });
    let open = data.open.as_ref();
    match kind {
        Browse::Folders => {
            folder_tree(ui, "", 0, &data.folders, &data.notes, &data.collapsed, open, (&data.folder_icon, &data.templates, &data.template_icon), &data.note_icon, pick, &data.current, root);
            // Space below the tree: drop here to move out to the top of the vault.
            let rest = ui.available_rect_before_wrap();
            let rest = Rect::from_min_max(rest.min, Pos2::new(rest.max.x, rest.max.y.max(rest.min.y + 40.0)));
            if let Some(drag) = egui::DragAndDrop::payload::<ItemDrag>(ui.ctx())
                && pick.is_none()
                && drag.path.parent() != Some(root.as_path())
                && ui.ctx().pointer_hover_pos().is_some_and(|p| rest.contains(p))
            {
                let v = ui.visuals();
                let r = rest.shrink2(Vec2::new(0.0, 2.0));
                ui.painter().rect_stroke(r, r_sm(), Stroke::new(1.5, v.selection.bg_fill), egui::StrokeKind::Inside);
                ui.painter().text(r.center_top() + Vec2::new(0.0, 20.0), Align2::CENTER_CENTER, t!("side-drop-top"), fonts::ui_font(12.5), v.selection.bg_fill);
                if ui.input(|i| i.pointer.any_released()) {
                    *pick = Some(Pick::MoveTo(drag.path.clone(), String::new()));
                }
            }
            ui.allocate_space(Vec2::new(ui.available_width(), 40.0));
        }
        Browse::Tags => {
            if data.tags.is_empty() {
                ui.add_space(6.0);
                ui.label(egui::RichText::new(t!("side-no-tags")).small().weak());
            }
            let key = |t: &str| format!("#{}", t.to_lowercase());
            for (t, count) in &data.tags {
                let folded = data.collapsed.contains(&key(t));
                let h = group_header(ui, &format!("#{t}"), *count, !folded, &data.tag_icon);
                if h.clicked() {
                    *pick = Some(Pick::Fold(key(t)));
                }
                rivet_menu::context(&h, |m| {
                    if m.item(if folded { t!("side-expand") } else { t!("side-collapse") }, "", true) {
                        *pick = Some(Pick::Fold(key(t)));
                    }
                    if m.item(&t!("side-only-tag", tag = t.as_str()), "", true) {
                        *pick = Some(Pick::OnlyTag(t.clone()));
                    }
                    m.separator();
                    if m.item(t!("side-collapse-all"), "", true) {
                        *pick = Some(Pick::FoldAll(true, kind));
                    }
                    if m.item(t!("side-expand-all"), "", true) {
                        *pick = Some(Pick::FoldAll(false, kind));
                    }
                });
                if !folded {
                    for n in data.notes.iter().filter(|n| n.tags.iter().any(|x| x.eq_ignore_ascii_case(t)) && !crate::templates::is_template(&n.rel, &data.templates)) {
                        note_row(ui, n, 1, open == Some(&n.path), &data.note_icon, false, pick, root);
                    }
                }
            }
            let untagged: Vec<&Note> = data.notes.iter().filter(|n| n.tags.is_empty() && !crate::templates::is_template(&n.rel, &data.templates)).collect();
            if !untagged.is_empty() {
                let folded = data.collapsed.contains("#");
                if group_header(ui, t!("side-untagged"), untagged.len(), !folded, &None).clicked() {
                    *pick = Some(Pick::Fold("#".into()));
                }
                if !folded {
                    for n in untagged {
                        note_row(ui, n, 1, open == Some(&n.path), &data.note_icon, false, pick, root);
                    }
                }
            }
        }
    }
}

/// A plain title bar (search results).
fn plain_header(ui: &mut egui::Ui, title: &str) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::hover());
    ui.painter().text(Pos2::new(rect.left() + 4.0, rect.center().y), Align2::LEFT_CENTER, title.to_uppercase(), fonts::ui_font(11.5), ui.visuals().weak_text_color());
}

/// A slot's title bar: its panel's icon, or an icon tab for each of its panels. Icons drag (to
/// move the panel); a triangle folds the slot when `open` is given; ⋯ holds the layout choices.
/// Returns the bar's rectangle (a drop target).
fn slot_header(ui: &mut egui::Ui, index: usize, slot: &crate::layout::Slot, open: Option<bool>, stacked: bool, pick: &mut Option<Pick>) -> Rect {
    use crate::layout::{Layout, fold_key, title};
    let (rect, bar) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), if open.is_some() { Sense::click() } else { Sense::CLICK });
    let bar = match open {
        Some(o) => bar.role(Role::Button, t!("side-fold-panel")).expanded(o),
        None => bar.role(Role::GenericContainer, t!("side-panel-bar")),
    };
    let v = ui.visuals().clone();
    let weak = v.weak_text_color();
    let mut x = rect.left() + 4.0;
    if let Some(o) = open {
        let c = Pos2::new(x + 6.0, rect.center().y);
        list::paint_disclosure(ui.painter(), c, o, if bar.hovered() { v.strong_text_color() } else { weak });
        if bar.clicked() {
            *pick = Some(Pick::FoldSlot(fold_key(slot)));
        }
        x += 16.0;
    }
    let tabs = slot.panels.len() > 1;
    let px = (glyphs::SIZE * ui.ctx().pixels_per_point()).round() as u32;
    for (k, p) in slot.panels.iter().enumerate() {
        let on = k == slot.active;
        let name = title(*p);
        let icon = match p {
            Browse::Folders => Icon::Folder,
            Browse::Tags => Icon::Label,
        };
        let tex = rivet_look::icon::texture(ui.ctx(), icon, px);
        let key = side_key(ui.ctx(), &keys::SWITCH_PANELS);
        let tip = if tabs && !key.is_empty() { t!("tip-keys", words = name, keys = key.as_str()) } else { name.to_string() };
        let r = Rect::from_min_size(Pos2::new(x, rect.center().y - 13.0), Vec2::new(32.0, 26.0));
        let mut child = ui.new_child(egui::UiBuilder::new().id_salt(("panel-title", index, k)).max_rect(r));
        let resp = toolbar::icon_button(&mut child, tex.as_ref(), name, &tip, true, tabs && on, true, r.size()).interact(Sense::DRAG);
        let resp = if tabs { resp.role(Role::Tab, name).selected(on).described(key.clone()) } else { resp.role(Role::Button, t!("side-move-panel", panel = name)) };
        let resp = resp.on_hover_cursor(egui::CursorIcon::Grab);
        if resp.clicked() && tabs {
            *pick = Some(Pick::ShowTab(*p));
        }
        if resp.drag_started() {
            egui::DragAndDrop::set_payload(ui.ctx(), PanelDrag(*p));
        }
        if resp.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        }
        x = r.right() + 2.0;
    }
    // The ⋯ menu (drawn dots), also on right-click.
    let shown = slot.shown();
    let dots = Rect::from_center_size(Pos2::new(rect.right() - 14.0, rect.center().y), Vec2::new(24.0, 22.0));
    let mut menu = |m: &mut rivet_menu::Menus| {
        if m.radio(t!("side-tabs"), "", !stacked) {
            *pick = Some(Pick::Preset(Layout::tabs(shown)));
        }
        if m.radio(t!("side-stacked"), "", stacked) {
            *pick = Some(Pick::Preset(Layout::stacked()));
        }
        m.separator();
        if m.item(t!("side-collapse-all"), "", true) {
            *pick = Some(Pick::FoldAll(true, shown));
        }
        if m.item(t!("side-expand-all"), "", true) {
            *pick = Some(Pick::FoldAll(false, shown));
        }
    };
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(dots));
    let btn = egui::Button::new("").frame_when_inactive(false).min_size(dots.size()).corner_radius(r_sm());
    let (r, _) = egui::containers::menu::MenuButton::from_button(btn).ui(&mut child, |ui| menu(&mut rivet_menu::Menus::popup(ui)));
    glyphs::paint(ui.painter(), Rect::from_center_size(r.rect.center(), Vec2::splat(14.0)), Glyph::More, weak);
    r.role(Role::Button, t!("side-panel-options")).on_hover_text(t!("side-panel-options-tip"));
    rivet_menu::context(&bar, menu);
    rect
}

/// A folder (and what's in it) in the tree, then its sub-folders. `icons`: the folders' icon,
/// and the templates folder with its own.
#[allow(clippy::too_many_arguments)]
fn folder_tree(
    ui: &mut egui::Ui,
    folder: &str,
    depth: usize,
    folders: &[String],
    notes: &[Note],
    collapsed: &BTreeSet<String>,
    open: Option<&PathBuf>,
    icons: (&Option<egui::TextureHandle>, &str, &Option<egui::TextureHandle>),
    note_icon: &Option<egui::TextureHandle>,
    pick: &mut Option<Pick>,
    current: &str,
    root: &Path,
) {
    let parent_of = |f: &str| f.rsplit_once('/').map(|(p, _)| p.to_string()).unwrap_or_default();
    for sub in folders.iter().filter(|f| parent_of(f) == folder) {
        let name = sub.rsplit('/').next().unwrap_or(sub);
        let count = notes.iter().filter(|n| n.folder() == sub || n.folder().starts_with(&format!("{sub}/"))).count();
        let open_f = !collapsed.contains(sub);
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW_H), Sense::click_and_drag());
        let resp = resp.role(Role::TreeItem, name).expanded(open_f).selected(*current == **sub);
        let here = root.join(sub);
        if drag_and_drop(ui, &resp, rect, &here, name, &here)
            && let Some(drag) = egui::DragAndDrop::payload::<ItemDrag>(ui.ctx())
        {
            *pick = Some(Pick::MoveTo(drag.path.clone(), sub.clone()));
        }
        let v = ui.visuals();
        let ink = list::paint(ui.painter(), rect, v, v.panel_fill, *current == **sub, resp.hovered(), None);
        let x = rect.left() + 6.0 + depth as f32 * list::INDENT;
        let c = Pos2::new(x + 4.0, rect.center().y);
        let col = ink.text;
        // An empty folder has nothing to fold, so no triangle.
        if count > 0 || folders.iter().any(|f| parent_of(f) == **sub) {
            list::paint_disclosure(ui.painter(), c, open_f, ink.weak);
        }
        if let Some(t) = if sub == icons.1 { icons.2 } else { icons.0 } {
            paint_tex(ui.painter(), t, Rect::from_center_size(Pos2::new(x + 20.0, rect.center().y), Vec2::splat(16.0)), Color32::WHITE);
        }
        let right = ui.painter().text(Pos2::new(rect.right() - 8.0, rect.center().y), Align2::RIGHT_CENTER, count.to_string(), fonts::ui_font(11.5), v.weak_text_color());
        let text_rect = Rect::from_min_max(Pos2::new(x + 32.0, rect.top()), Pos2::new(right.left() - 6.0, rect.bottom()));
        ui.painter().with_clip_rect(text_rect).text(Pos2::new(text_rect.left(), rect.center().y), Align2::LEFT_CENTER, name, fonts::ui_font(13.5), col);
        // Clicking a folder makes it where new notes go; clicking it again (or its
        // triangle) folds or opens it.
        let on_triangle = ui.ctx().pointer_interact_pos().is_some_and(|p| p.x < x + 12.0);
        if resp.clicked() {
            *pick = Some(if *current == **sub || on_triangle { Pick::Fold(sub.clone()) } else { Pick::Folder(sub.clone()) });
        }
        rivet_menu::context(&resp, |m| folder_menu(m, root, sub, open_f, pick));
        if open_f {
            // A faint guide down the left of the folder's contents, under their rows (so a
            // selected or hovered row covers it).
            let guide = ui.painter().add(egui::Shape::Noop);
            let top = rect.bottom();
            folder_tree(ui, sub, depth + 1, folders, notes, collapsed, open, icons, note_icon, pick, current, root);
            let bottom = ui.min_rect().bottom();
            if bottom > top + 1.0 {
                let v = ui.visuals();
                let col = palette::mix(v.panel_fill, v.text_color(), if v.dark_mode { 0.16 } else { 0.20 });
                ui.painter().set(guide, egui::Shape::line_segment([Pos2::new(c.x, top + 2.0), Pos2::new(c.x, bottom - 4.0)], Stroke::new(1.0, col)));
            }
        }
    }
    for n in notes.iter().filter(|n| n.folder() == folder) {
        note_row(ui, n, depth, open == Some(&n.path), note_icon, false, pick, root);
    }
}

#[allow(clippy::too_many_arguments)]
fn note_row(ui: &mut egui::Ui, n: &Note, depth: usize, open: bool, icon: &Option<egui::TextureHandle>, show_folder: bool, pick: &mut Option<Pick>, root: &Path) {
    let h = if show_folder { 40.0 } else { ROW_H };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::click_and_drag());
    let resp = resp.role(Role::TreeItem, n.title.as_str()).selected(open);
    let dir = n.path.parent().unwrap_or(root).to_path_buf();
    if drag_and_drop(ui, &resp, rect, &n.path, &n.title, &dir)
        && let Some(drag) = egui::DragAndDrop::payload::<ItemDrag>(ui.ctx())
    {
        *pick = Some(Pick::MoveTo(drag.path.clone(), n.folder().to_string()));
    }
    let v = ui.visuals();
    let ink = list::paint(ui.painter(), rect, v, v.panel_fill, open, resp.hovered(), None);
    let fg = ink.text;
    let x = rect.left() + 6.0 + depth as f32 * list::INDENT + 12.0;
    if let Some(t) = icon {
        paint_tex(ui.painter(), t, Rect::from_center_size(Pos2::new(x + 8.0, rect.center().y), Vec2::splat(16.0)), Color32::WHITE);
    }
    let text_rect = Rect::from_min_max(Pos2::new(x + 22.0, rect.top()), Pos2::new(rect.right() - 6.0, rect.bottom()));
    let mut job = egui::text::LayoutJob::simple_singleline(n.title.clone(), fonts::ui_font(13.5), fg);
    job.wrap = egui::text::TextWrapping::truncate_at_width(text_rect.width());
    let g = ui.painter().layout_job(job);
    let y = if show_folder { rect.top() + 12.0 } else { rect.center().y };
    ui.painter().galley(Pos2::new(text_rect.left(), y - g.size().y / 2.0), g, fg);
    if show_folder {
        let weak = ink.weak;
        let f = if n.folder().is_empty() { t!("top-of-vault").to_string() } else { n.folder().to_string() };
        ui.painter().with_clip_rect(text_rect).text(Pos2::new(text_rect.left(), rect.top() + 29.0), Align2::LEFT_CENTER, f, fonts::ui_font(11.5), weak);
    }
    let resp = resp.on_hover_ui(|ui| {
        ui.label(egui::RichText::new(&n.title).strong());
        ui.label(egui::RichText::new(&n.rel).small().weak());
        if !n.tags.is_empty() {
            ui.label(n.tags.iter().map(|t| format!("#{t}")).collect::<Vec<_>>().join("  "));
        }
        if !n.snippet.is_empty() {
            ui.label(egui::RichText::new(&n.snippet).weak());
        }
        if let Some(t) = n.modified {
            let t: chrono::DateTime<chrono::Local> = t.into();
            ui.label(egui::RichText::new(t!("side-edited", date = crate::when::date_time(&t))).small().weak());
        }
    });
    if resp.clicked() {
        *pick = Some(Pick::Note(n.path.clone()));
    }
    rivet_menu::context(&resp, |m| note_menu(m, root, n, pick));
}

/// A tag's header: triangle, name, count (like Rivet's sidebar sections).
fn group_header(ui: &mut egui::Ui, name: &str, count: usize, open: bool, icon: &Option<egui::TextureHandle>) -> egui::Response {
    ui.add_space(4.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::click());
    let resp = resp.role(Role::Button, format!("{name}, {count}")).expanded(open);
    let v = ui.visuals();
    let col = if resp.hovered() { v.strong_text_color() } else { v.text_color() };
    let c = Pos2::new(rect.left() + 10.0, rect.center().y);
    list::paint_disclosure(ui.painter(), c, open, col);
    let mut x = rect.left() + 22.0;
    if let Some(t) = icon {
        paint_tex(ui.painter(), t, Rect::from_center_size(Pos2::new(x + 7.0, rect.center().y), Vec2::splat(14.0)), v.selection.bg_fill);
        x += 20.0;
    }
    let n = ui.painter().text(Pos2::new(rect.right() - 8.0, rect.center().y), Align2::RIGHT_CENTER, count.to_string(), fonts::ui_font(11.5), v.weak_text_color());
    let tr = Rect::from_min_max(Pos2::new(x, rect.top()), Pos2::new(n.left() - 6.0, rect.bottom()));
    ui.painter().with_clip_rect(tr).text(Pos2::new(tr.left(), rect.center().y), Align2::LEFT_CENTER, name, fonts::ui_font(13.5), col);
    resp
}

#[cfg(test)]
mod tests {
    use super::code_ranges;
    use eframe::egui::{self, Pos2, Rect};

    #[test]
    fn finds_code() {
        let t = "Text with `a` and `b c`.\n```rust\nfn x() {}\n```\nAfter ` lone\n";
        let r = code_ranges(t);
        let parts: Vec<&str> = r.iter().map(|r| &t[r.clone()]).collect();
        assert_eq!(parts, ["`a`", "`b c`", "```rust\nfn x() {}\n```\n"]);
        // An unclosed fence runs to the end.
        assert_eq!(code_ranges("a\n```\nb").first(), Some(&(2..7)));
    }

    /// The note's editor in memory, driven a pass at a time as a window would be.
    struct Editor {
        app: crate::gui::NotesApp,
        ctx: egui::Context,
        frame: eframe::Frame,
        time: f64,
        copied: Vec<String>,
        paste_asked: bool,
        screen: egui::Vec2,
        /// The keys held down (Ctrl for a Ctrl+click).
        mods: egui::Modifiers,
        /// The last full screen the window asked the compositor for.
        fullscreen: Option<bool>,
        /// The pointer's shape after the last pass.
        cursor: egui::CursorIcon,
        /// The window asked to close.
        closed: bool,
    }

    impl Editor {
        fn new(name: &str, text: &str) -> Editor {
            let dir = std::env::temp_dir().join(format!("rivet-notes-menu-{name}-{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("note.md"), text).unwrap();
            let ctx = egui::Context::default();
            let cc = eframe::CreationContext::_new_kittest(ctx.clone());
            let mut app = crate::gui::NotesApp::new(&cc, Some(dir.clone()), Some(dir.join("shot.png")));
            app.open_note(&dir.join("note.md"));
            let mut e = Editor { app, ctx, frame: eframe::Frame::_new_kittest(), time: 0.0, copied: Vec::new(), paste_asked: false, screen: egui::vec2(1100.0, 700.0), mods: egui::Modifiers::NONE, fullscreen: None, cursor: egui::CursorIcon::Default, closed: false };
            e.settle();
            e
        }

        fn pass(&mut self, events: Vec<egui::Event>) {
            use eframe::App;
            self.time += 0.1;
            let events = std::iter::once(egui::Event::ModifiersChanged(self.mods)).chain(events).collect();
            let mut raw = egui::RawInput { time: Some(self.time), screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.screen)), events, ..Default::default() };
            self.app.raw_input_hook(&self.ctx, &mut raw);
            let (app, frame) = (&mut self.app, &mut self.frame);
            let mut out = self.ctx.run_ui(raw, |ui| {
                let ctx = ui.ctx().clone();
                app.logic(&ctx, frame);
                app.ui(ui, frame);
            });
            out.textures_delta.clear();
            self.cursor = out.platform_output.cursor_icon;
            for c in &out.platform_output.commands {
                if let egui::OutputCommand::CopyText(t) = c {
                    self.copied.push(t.clone());
                }
            }
            let asked = out.viewport_output.values().flat_map(|v| &v.commands).any(|c| matches!(c, egui::ViewportCommand::RequestPaste));
            self.paste_asked |= asked;
            for c in out.viewport_output.values().flat_map(|v| &v.commands) {
                if let egui::ViewportCommand::Fullscreen(f) = c {
                    self.fullscreen = Some(*f);
                }
                self.closed |= matches!(c, egui::ViewportCommand::Close);
            }
        }

        fn settle(&mut self) {
            for _ in 0..4 {
                self.pass(vec![]);
            }
        }

        fn body(&self) -> Rect {
            self.ctx.read_response(egui::Id::unique("note-body")).unwrap().rect
        }

        fn select(&mut self, a: usize, b: usize) {
            let id = egui::Id::unique("note-body");
            let mut st = egui::TextEdit::load_state(&self.ctx, id).unwrap_or_default();
            st.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(a), egui::text::CCursor::new(b))));
            st.store(&self.ctx, id);
            self.ctx.memory_mut(|m| m.request_focus(id));
            self.settle();
        }

        /// A press and a release in passes of their own, as a person clicks.
        fn click(&mut self, at: Pos2, button: egui::PointerButton) {
            let mods = self.mods;
            let press = |pressed| egui::Event::PointerButton { pos: at, button, pressed, modifiers: mods };
            self.pass(vec![egui::Event::PointerMoved(at)]);
            self.pass(vec![press(true)]);
            self.pass(vec![press(false)]);
            self.settle();
        }

        /// A click with Ctrl held.
        fn ctrl_click(&mut self, at: Pos2) {
            self.mods = egui::Modifiers::COMMAND;
            self.click(at, egui::PointerButton::Primary);
            self.mods = egui::Modifiers::NONE;
            self.settle();
        }

        /// The rows of the open menu, top to bottom.
        fn menu_rows(&self) -> Vec<Rect> {
            let mut rows: Vec<Rect> =
                self.ctx.viewport(|v| v.prev_pass.widgets.layers().filter(|(l, _)| l.order == egui::Order::Foreground).flat_map(|(_, w)| w.iter().filter(|w| w.sense.senses_click() && w.rect.width() > 100.0 && w.rect.height() < 40.0).map(|w| w.rect).collect::<Vec<_>>()).collect());
            rows.sort_by(|a, b| a.top().total_cmp(&b.top()));
            rows
        }

        /// Right-click the text and choose the menu's line: Undo, Redo, Cut, Copy, Paste and
        /// Delete are its first six lines (the drag handle and the menu's own frame are left out).
        fn choose(&mut self, line: usize) {
            let at = self.body().left_top() + egui::vec2(8.0, 8.0);
            self.click(at, egui::PointerButton::Secondary);
            let mut buttons: Vec<Rect> =
                self.ctx.viewport(|v| v.prev_pass.widgets.layers().filter(|(l, _)| l.order == egui::Order::Foreground).flat_map(|(_, w)| w.iter().filter(|w| w.sense.senses_click() && w.rect.width() > 100.0 && w.rect.height() < 40.0).map(|w| w.rect).collect::<Vec<_>>()).collect());
            buttons.sort_by(|a, b| a.top().total_cmp(&b.top()));
            assert!(buttons.len() >= 6, "the menu didn't open: {buttons:?}");
            self.click(buttons[line].center(), egui::PointerButton::Primary);
        }

        fn text(&self) -> String {
            self.app.doc.as_ref().unwrap().body.clone()
        }
    }

    fn key(e: &mut Editor, key: egui::Key, modifiers: egui::Modifiers) {
        e.pass(vec![egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }]);
        e.settle();
    }

    #[test]
    fn quick_actions_keep_the_selection() {
        for live in [false, true] {
            let mut e = Editor::new("qa-selection", "Plant tomatoes.\n");
            e.app.s.live_mode = live;
            e.select(0, 5);
            let sel = |e: &Editor| e.app.plugin_context(&e.ctx).selection;
            assert_eq!(sel(&e), Some((0, 5)), "before, live {live}");
            key(&mut e, egui::Key::P, egui::Modifiers::COMMAND | egui::Modifiers::SHIFT);
            assert!(e.app.quick.is_some());
            assert_eq!(sel(&e), Some((0, 5)), "with Quick Actions open, live {live}");
            type_text(&mut e, "bread");
            key(&mut e, egui::Key::Enter, egui::Modifiers::NONE);
            assert_eq!(sel(&e), Some((0, 5)), "after choosing, live {live}");
        }
    }

    #[test]
    fn ctrl_q_closes_the_window() {
        let mut e = Editor::new("quit", "Some words\n");
        // The screenshot closes the window once it's taken.
        e.app.shot = None;
        e.select(2, 2);
        e.closed = false;
        key(&mut e, egui::Key::Q, egui::Modifiers::COMMAND | egui::Modifiers::SHIFT);
        assert!(!e.closed, "Ctrl+Shift+Q in the note is the quote key");
        assert_eq!(e.text(), "> Some words\n");
        key(&mut e, egui::Key::Q, egui::Modifiers::COMMAND);
        assert!(e.closed);
    }

    #[test]
    fn ctrl_shift_t_is_never_ctrl_t() {
        let mut e = Editor::new("todo-key", "Some words\n");
        e.app.s.super_todos = false;
        let before = (e.app.s.layout.clone(), e.app.s.collapsed.clone());
        key(&mut e, egui::Key::T, egui::Modifiers::COMMAND | egui::Modifiers::SHIFT);
        assert_eq!((e.app.s.layout.clone(), e.app.s.collapsed.clone()), before, "with super todos off, Ctrl+Shift+T does nothing");
        key(&mut e, egui::Key::F9, egui::Modifiers::SHIFT);
        assert_ne!((e.app.s.layout.clone(), e.app.s.collapsed.clone()), before, "Shift+F9 switches");
    }

    fn type_text(e: &mut Editor, t: &str) {
        e.pass(vec![egui::Event::Text(t.into())]);
        e.settle();
    }

    fn caret(e: &Editor) -> usize {
        egui::TextEdit::load_state(&e.ctx, egui::Id::unique("note-body")).and_then(|s| s.cursor.char_range()).map(|r| r.primary.index.0).unwrap()
    }

    #[test]
    fn journal_blocks_sit_between_paragraphs() {
        let none = egui::Modifiers::NONE;
        let mut e = Editor::new("journal", "Prose first.\n\n- [ ] call\n");
        e.app.s.journal_blocks = true;
        e.app.s.live_mode = true;
        // Enter after a task: another task; Tab puts it under the first.
        e.select(24, 24);
        key(&mut e, egui::Key::Enter, none);
        type_text(&mut e, "find the number");
        key(&mut e, egui::Key::Tab, none);
        assert_eq!(e.text(), "Prose first.\n\n- [ ] call\n  - [ ] find the number\n");
        // Enter on an empty bullet comes out a level, then out of the list into a paragraph.
        key(&mut e, egui::Key::Enter, none);
        key(&mut e, egui::Key::Enter, none);
        key(&mut e, egui::Key::Enter, none);
        type_text(&mut e, "More prose.");
        assert_eq!(e.text(), "Prose first.\n\n- [ ] call\n  - [ ] find the number\n\nMore prose.\n");
        // A second block under it, from the key.
        key(&mut e, egui::Key::J, egui::Modifiers { shift: true, ..egui::Modifiers::COMMAND });
        type_text(&mut e, "[o] lunch");
        assert_eq!(e.text(), "Prose first.\n\n- [ ] call\n  - [ ] find the number\n\nMore prose.\n\n- [o] lunch\n");
        let blocks = rivet_md::parse(&e.text());
        assert!(matches!(&blocks[..], [rivet_md::Block::Para(_), rivet_md::Block::List(_), rivet_md::Block::Para(_), rivet_md::Block::List(_)]), "{blocks:?}");
        // Alt+Up has nothing to trade with across a paragraph; Shift+Tab on the top level does nothing.
        key(&mut e, egui::Key::ArrowUp, egui::Modifiers::ALT);
        key(&mut e, egui::Key::Tab, egui::Modifiers::SHIFT);
        assert!(e.text().ends_with("More prose.\n\n- [o] lunch\n"));
    }

    #[test]
    fn backspace_takes_a_bullet_apart() {
        let none = egui::Modifiers::NONE;
        let mut e = Editor::new("backspace", "- call\n\t- [ ] find\n");
        e.app.s.live_mode = true;
        // At the start of a nested bullet's words: out a level.
        e.select(14, 14);
        key(&mut e, egui::Key::Backspace, none);
        assert_eq!(e.text(), "- call\n- [ ] find\n");
        // At the top level: the mark goes and the words stay.
        let at = caret(&e);
        assert_eq!(at, 13);
        key(&mut e, egui::Key::Backspace, none);
        assert_eq!(e.text(), "- call\nfind\n");
        assert_eq!(caret(&e), 7);
        // Anywhere else Backspace is the text's own.
        key(&mut e, egui::Key::Backspace, none);
        assert_eq!(e.text(), "- callfind\n");
    }

    #[test]
    fn folding_leaves_the_file_alone() {
        let text = "# Day\n\n- [ ] call\n\t- [x] find the number\n\t- [>] ask about fees\n- [o] lunch\n";
        let mut e = Editor::new("fold", text);
        e.app.s.journal_blocks = true;
        e.app.s.live_mode = true;
        e.select(14, 14);
        key(&mut e, egui::Key::ArrowUp, egui::Modifiers::COMMAND);
        let path = e.app.doc.as_ref().unwrap().path.clone();
        assert_eq!(e.app.folds.folded_keys(&path).len(), 1);
        assert_eq!(e.text(), text);
        // Down from the folded bullet skips what's folded.
        key(&mut e, egui::Key::ArrowDown, egui::Modifiers::NONE);
        assert!(caret(&e) >= text.find("- [o]").unwrap(), "caret at {}", caret(&e));
        // A link to the bullet gives it an ID at the end of its line, and nothing else changes.
        e.app.copy_bullet_link(&e.ctx.clone(), 2, false);
        let id = crate::outline::bullets(&e.text())[0].id.clone().unwrap();
        assert_eq!(e.text(), text.replace("- [ ] call\n", &format!("- [ ] call ^{id}\n")));
        // The fold followed the bullet to its new key.
        assert!(e.app.folds.folded(&path, &format!("^{id}"), false));
        // Opened again with Ctrl+Down.
        e.select(14, 14);
        key(&mut e, egui::Key::ArrowDown, egui::Modifiers::COMMAND);
        assert!(e.app.folds.folded_keys(&path).is_empty());
    }

    #[test]
    fn shift_ctrl_arrows_move_a_bullet_with_whats_under_it() {
        let shift_cmd = egui::Modifiers { shift: true, ..egui::Modifiers::COMMAND };
        let text = "Prose.\n\n- call\n\t- find the number\n\t- ask about fees\n- lunch\n- walk\n";
        let mut e = Editor::new("move", text);
        e.app.s.journal_blocks = true;
        e.app.s.live_mode = true;
        e.select(12, 12);
        key(&mut e, egui::Key::ArrowUp, egui::Modifiers::COMMAND);
        let path = e.app.doc.as_ref().unwrap().path.clone();
        assert_eq!(e.app.folds.folded_keys(&path).len(), 1);
        e.time += 2.0;
        e.settle();
        // Down past its sibling, folded children and all; the caret stays in its words.
        key(&mut e, egui::Key::ArrowDown, shift_cmd);
        let moved = "Prose.\n\n- lunch\n- call\n\t- find the number\n\t- ask about fees\n- walk\n";
        assert_eq!(e.text(), moved);
        assert_eq!(caret(&e), moved.find("call").unwrap() + 2);
        assert_eq!(e.app.folds.folded_keys(&path).len(), 1);
        e.time += 2.0;
        e.settle();
        // Never out of its level or out of the block.
        key(&mut e, egui::Key::ArrowDown, shift_cmd);
        key(&mut e, egui::Key::ArrowDown, shift_cmd);
        assert_eq!(e.text(), "Prose.\n\n- lunch\n- walk\n- call\n\t- find the number\n\t- ask about fees\n");
        e.time += 2.0;
        e.settle();
        // One undo step per move.
        e.pass(vec![egui::Event::Key { key: egui::Key::Z, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::COMMAND }]);
        e.settle();
        assert_eq!(e.text(), moved);
        // Up again, and in prose the keys are the text's own.
        key(&mut e, egui::Key::ArrowUp, shift_cmd);
        assert_eq!(e.text(), text);
        e.select(2, 2);
        key(&mut e, egui::Key::ArrowDown, shift_cmd);
        assert_eq!(e.text(), text);
    }

    /// The dot of the bullet on `line`: its node.
    fn bullet_dot(e: &Editor, line: usize) -> Rect {
        use super::super::live_edit::Hit;
        e.app.doc.as_ref().unwrap().live_boxes.iter().find(|(_, h)| *h == Hit::Node(line)).map(|(r, _)| *r).expect("no bullet dot")
    }

    /// The fold arrow of the bullet on `line`, after the pointer comes to its line.
    fn fold_arrow(e: &mut Editor, line: usize) -> Rect {
        use super::super::live_edit::Hit;
        let boxes = |e: &Editor| -> Vec<Rect> { e.app.doc.as_ref().unwrap().live_boxes.iter().filter(|(_, h)| *h == Hit::Fold(line)).map(|(r, _)| *r).collect() };
        let bullet = bullet_dot(e, line);
        e.pass(vec![egui::Event::PointerMoved(bullet.center() + egui::vec2(60.0, 0.0))]);
        e.settle();
        let shown = boxes(e);
        assert_eq!(shown.len(), 1, "the arrow didn't show: {shown:?}");
        // Showing it moved nothing, and it's left of the bullet.
        assert_eq!(bullet_dot(e, line), bullet);
        assert!(shown[0].center().x < bullet.center().x);
        shown[0]
    }

    #[test]
    fn the_fold_arrow_only_folds() {
        let text = "Day one\n\n- call the printer\n\t- find the number\n\t\t- it's on the receipt\n- lunch\n";
        let mut e = Editor::new("fold-arrow", text);
        e.app.s.journal_blocks = true;
        e.app.s.live_mode = true;
        let path = e.app.doc.as_ref().unwrap().path.clone();
        let body = egui::Id::unique("note-body");
        for line in [2, 3] {
            for focused in [true, false] {
                if focused {
                    e.select(3, 3);
                } else {
                    e.ctx.memory_mut(|m| m.surrender_focus(body));
                    e.settle();
                }
                for fold in [true, false] {
                    let a = fold_arrow(&mut e, line);
                    e.click(a.center(), egui::PointerButton::Primary);
                    assert_eq!(e.app.folds.folded_keys(&path).len(), fold as usize, "line {line}: the click didn't {}", if fold { "fold" } else { "open" });
                    assert_eq!(e.ctx.memory(|m| m.has_focus(body)), focused, "line {line}: the keyboard moved");
                    if focused {
                        assert_eq!(caret(&e), 3, "line {line}: the caret moved");
                    }
                    assert_eq!(e.text(), text);
                }
            }
        }
    }

    const DAY: &str = "Notes first.\n\n- Standup\n\t- Ship the fold fix\n\t\t- Check the gutter\n\t- Pair with Sam\n- Lunch\n\nAfter.\n";

    /// The line of the bullet the open note is zoomed into.
    fn zoomed(e: &Editor) -> Option<usize> {
        e.app.zoom_line()
    }

    /// The note header's small buttons, left to right.
    fn header_buttons(e: &Editor) -> Vec<Rect> {
        let top = e.body().top();
        let mut r: Vec<Rect> = e.ctx.viewport(|v| v.prev_pass.widgets.layers().flat_map(|(_, w)| w.iter().map(|w| w.rect).collect::<Vec<_>>()).collect());
        // Buttons, not bars: their height follows the font's, which differs between computers.
        r.retain(|w| (w.width() - 22.0).abs() < 0.5 && w.height() < 2.0 * w.width() && w.top() > 70.0 && w.bottom() < top);
        r.sort_by(|a, b| a.left().total_cmp(&b.left()));
        r.dedup_by(|a, b| a == b);
        r
    }

    #[test]
    fn the_editing_mode_sits_beside_the_reading_view_in_the_note_header() {
        let mut e = Editor::new("mode-header", "Some words.\n");
        e.app.s.live_mode = true;
        e.settle();
        for crumbs in [true, false] {
            e.app.s.show_breadcrumbs = crumbs;
            e.settle();
            let b = header_buttons(&e);
            assert_eq!(b.len(), 2, "breadcrumbs {crumbs}: {b:?}");
            assert!(b[0].right() <= b[1].left() && (b[0].center().y - b[1].center().y).abs() < 1.0);
            // The left one switches every note between live and source; the right one reads.
            e.click(b[0].center(), egui::PointerButton::Primary);
            e.settle();
            assert!(!e.app.s.live_mode && e.app.reading.is_none());
            e.click(header_buttons(&e)[0].center(), egui::PointerButton::Primary);
            e.settle();
            assert!(e.app.s.live_mode);
        }
        // Nothing of it is left in the toolbar.
        let bar: Vec<Rect> = e.ctx.viewport(|v| v.prev_pass.widgets.layers().flat_map(|(_, w)| w.iter().map(|w| w.rect).collect::<Vec<_>>()).collect());
        let right = bar.iter().filter(|w| w.bottom() < 70.0 && w.left() > e.screen.x - 200.0 && w.width() < 40.0 && w.width() > 20.0).count();
        assert_eq!(right, 2, "the toolbar's right end should hold Graph and Peek only");
    }

    #[test]
    fn journal_blocks_are_an_alpha_module_off_by_default() {
        use super::super::live_edit::Hit;
        assert!(!crate::settings::Settings::default().journal_blocks);
        let mut e = Editor::new("journal-off", DAY);
        assert!(!e.app.s.journal_blocks);
        e.app.s.live_mode = true;
        e.settle();
        // A plain list: no nodes to click, no fold arrows, no guides.
        let boxes = |e: &Editor| e.app.doc.as_ref().unwrap().live_boxes.iter().filter(|(_, h)| matches!(h, Hit::Node(_) | Hit::Fold(_))).count();
        assert_eq!(boxes(&e), 0);
        // Where the dot is with the module on: a click there neither selects nor zooms.
        e.app.s.journal_blocks = true;
        e.settle();
        let dot = bullet_dot(&e, 3);
        e.app.s.journal_blocks = false;
        e.settle();
        e.pass(vec![egui::Event::PointerMoved(dot.center())]);
        e.settle();
        let d = e.app.doc.as_ref().unwrap();
        assert_eq!((boxes(&e), d.nodes.hover), (0, None), "a node shows with the module off");
        assert!(d.grip.is_none(), "a bullet has a handle with the module off");
        e.click(dot.center(), egui::PointerButton::Primary);
        e.settle();
        assert_eq!(node(&e), None);
        e.ctrl_click(dot.center());
        e.settle();
        assert_eq!((node(&e), zoomed(&e)), (None, None));
        // The journal keys do nothing; a list's own keys still work.
        let at = DAY.find("Pair").unwrap();
        e.select(at, at);
        assert!(e.app.doc.as_ref().unwrap().nodes.guides.is_empty(), "guides with the module off");
        key(&mut e, egui::Key::ArrowUp, egui::Modifiers::ALT);
        key(&mut e, egui::Key::ArrowRight, egui::Modifiers::ALT);
        assert_eq!((e.text(), zoomed(&e)), (DAY.to_string(), None));
        let end = DAY.find("Lunch").unwrap() + 5;
        e.select(end, end);
        key(&mut e, egui::Key::Enter, egui::Modifiers::NONE);
        assert!(e.text().contains("- Lunch\n- \n"), "Enter didn't continue the list: {:?}", e.text());
        // Nothing zooms in, a link to a bullet or history included.
        e.app.zoom_to(&e.ctx.clone(), Some(2));
        e.settle();
        assert_eq!(zoomed(&e), None);
        // Turned on, the same file is journal blocks again, unchanged on disk.
        e.app.s.journal_blocks = true;
        e.settle();
        assert!(boxes(&e) > 0);
        e.ctrl_click(bullet_dot(&e, 2).center());
        e.settle();
        assert_eq!(zoomed(&e), Some(2));
    }

    #[test]
    fn ctrl_clicking_a_bullet_zooms_in_and_esc_comes_back_out() {
        let mut e = Editor::new("zoom-click", DAY);
        e.app.s.journal_blocks = true;
        e.app.s.live_mode = true;
        e.settle();
        let dot = bullet_dot(&e, 3);
        e.ctrl_click(dot.center());
        assert_eq!(zoomed(&e), Some(3));
        assert_eq!(e.app.doc.as_ref().unwrap().node, None, "zooming in leaves no node selected");
        // Only the bullet and what's under it show; the rest of the note takes no room.
        assert!(e.app.doc.as_ref().unwrap().live_boxes.iter().all(|(_, h)| !matches!(h, super::super::live_edit::Hit::Node(n) if *n != 4)), "other bullets still show");
        // A bullet with nothing under it zooms in too.
        let leaf = bullet_dot(&e, 4);
        e.ctrl_click(leaf.center());
        assert_eq!(zoomed(&e), Some(4));
        // Esc: out one level at a time, then nothing more to do.
        key(&mut e, egui::Key::Escape, egui::Modifiers::NONE);
        assert_eq!(zoomed(&e), Some(3));
        key(&mut e, egui::Key::Escape, egui::Modifiers::NONE);
        assert_eq!(zoomed(&e), Some(2));
        key(&mut e, egui::Key::Escape, egui::Modifiers::NONE);
        assert_eq!(zoomed(&e), None);
        // Nothing was written.
        assert_eq!(e.text(), DAY);
        assert!(!e.app.doc.as_ref().unwrap().dirty);
    }

    #[test]
    fn zoom_keys_go_in_out_and_all_the_way_out() {
        let mut e = Editor::new("zoom-keys", DAY);
        e.app.s.journal_blocks = true;
        e.app.s.live_mode = true;
        // Alt+Right on "Check the gutter": zoomed into it.
        let at = DAY.find("Check").unwrap() + 2;
        e.select(at, at);
        key(&mut e, egui::Key::ArrowRight, egui::Modifiers::ALT);
        assert_eq!(zoomed(&e), Some(4));
        key(&mut e, egui::Key::ArrowLeft, egui::Modifiers::ALT);
        assert_eq!(zoomed(&e), Some(3));
        // Ctrl+Esc, or Shift+Esc, all the way out.
        key(&mut e, egui::Key::Escape, egui::Modifiers::COMMAND);
        assert_eq!(zoomed(&e), None);
        e.app.zoom_to(&e.ctx.clone(), Some(4));
        key(&mut e, egui::Key::Escape, egui::Modifiers::SHIFT);
        assert_eq!(zoomed(&e), None);
        assert_eq!(e.text(), DAY);
    }

    /// The selected node.
    fn node(e: &Editor) -> Option<usize> {
        e.app.doc.as_ref().unwrap().node
    }

    #[test]
    fn hovering_a_node_rings_it_and_moves_nothing() {
        let mut e = Editor::new("node-hover", DAY);
        e.app.s.journal_blocks = true;
        e.app.s.live_mode = true;
        e.settle();
        let dot = bullet_dot(&e, 3);
        let laid = e.app.doc.as_ref().unwrap().laid.clone().map(|l| (l.0.rows.len(), l.1));
        e.pass(vec![egui::Event::PointerMoved(dot.center())]);
        e.settle();
        assert_eq!(e.app.doc.as_ref().unwrap().nodes.hover, Some(3));
        assert_eq!(bullet_dot(&e, 3), dot, "the ring moved the dot");
        assert_eq!(e.app.doc.as_ref().unwrap().laid.clone().map(|l| (l.0.rows.len(), l.1)), laid, "the ring moved the text");
        // Off the dot, on the bullet's words: no ring.
        e.pass(vec![egui::Event::PointerMoved(dot.center() + egui::vec2(80.0, 0.0))]);
        e.settle();
        assert_eq!(e.app.doc.as_ref().unwrap().nodes.hover, None);
        assert_eq!(node(&e), None, "hovering selects nothing");
    }

    #[test]
    fn clicking_a_node_selects_it_and_up_down_and_esc_move_and_let_go() {
        let mut e = Editor::new("node-select", DAY);
        e.app.s.journal_blocks = true;
        e.app.s.live_mode = true;
        let body = egui::Id::unique("note-body");
        e.select(3, 3);
        let dot = bullet_dot(&e, 3);
        e.click(dot.center(), egui::PointerButton::Primary);
        assert_eq!(node(&e), Some(3));
        assert_eq!(zoomed(&e), None, "a plain click doesn't zoom");
        assert_eq!(caret(&e), 3, "the caret moved");
        assert!(!e.ctx.memory(|m| m.has_focus(body)), "the text kept the keyboard");
        // Only one node at a time.
        let other = bullet_dot(&e, 6);
        e.click(other.center(), egui::PointerButton::Primary);
        assert_eq!(node(&e), Some(6));
        assert_eq!(caret(&e), 3);
        // Up and Down go through the nodes shown, and stop at the ends.
        key(&mut e, egui::Key::ArrowUp, egui::Modifiers::NONE);
        assert_eq!(node(&e), Some(5));
        for _ in 0..5 {
            key(&mut e, egui::Key::ArrowUp, egui::Modifiers::NONE);
        }
        assert_eq!(node(&e), Some(2));
        key(&mut e, egui::Key::ArrowDown, egui::Modifiers::NONE);
        assert_eq!(node(&e), Some(3));
        assert_eq!(e.text(), DAY);
        // Esc lets go, and the caret is back where it was, with the keyboard.
        key(&mut e, egui::Key::Escape, egui::Modifiers::NONE);
        assert_eq!(node(&e), None);
        assert!(e.ctx.memory(|m| m.has_focus(body)));
        assert_eq!(caret(&e), 3);
        // A click in the words lets go too.
        e.click(bullet_dot(&e, 6).center(), egui::PointerButton::Primary);
        assert_eq!(node(&e), Some(6));
        e.click(e.body().left_top() + egui::vec2(20.0, 8.0), egui::PointerButton::Primary);
        assert_eq!(node(&e), None);
        assert_eq!(e.text(), DAY);
    }

    #[test]
    fn right_clicking_a_node_opens_its_menu() {
        let mut e = Editor::new("node-menu", DAY);
        e.app.s.journal_blocks = true;
        e.app.s.live_mode = true;
        e.select(3, 3);
        let menu = egui::Id::unique("node-menu");
        e.click(bullet_dot(&e, 3).center(), egui::PointerButton::Secondary);
        assert_eq!(node(&e), Some(3), "right-clicking the dot selects its node");
        assert!(egui::Popup::is_id_open(&e.ctx, menu), "the node's menu didn't open");
        assert_eq!(caret(&e), 3, "the caret moved");
        // Zoom In, Fold, Copy Bullet Link, Copy File Link, Move Up, Move Down, Indent, Outdent,
        // Signifier, Delete.
        let rows = e.menu_rows();
        assert_eq!(rows.len(), 10, "{rows:?}");
        e.click(rows[5].center(), egui::PointerButton::Primary);
        let moved = "Notes first.\n\n- Standup\n\t- Pair with Sam\n\t- Ship the fold fix\n\t\t- Check the gutter\n- Lunch\n\nAfter.\n";
        assert_eq!(e.text(), moved);
        assert_eq!(node(&e), Some(4), "the node stays selected where it went");
        // Shift+F10 opens the menu for the selected node; Delete takes it with what's under it.
        key(&mut e, egui::Key::F10, egui::Modifiers::SHIFT);
        assert!(egui::Popup::is_id_open(&e.ctx, menu), "Shift+F10 didn't open the menu");
        let rows = e.menu_rows();
        e.click(rows[rows.len() - 1].center(), egui::PointerButton::Primary);
        assert_eq!(e.text(), "Notes first.\n\n- Standup\n\t- Pair with Sam\n- Lunch\n\nAfter.\n");
        // Ctrl+Z puts it back.
        key(&mut e, egui::Key::Z, egui::Modifiers::COMMAND);
        e.settle();
        assert_eq!(e.text(), moved);
        // A right-click in the words is the text's menu, not the node's.
        e.choose(0);
        assert!(!egui::Popup::is_id_open(&e.ctx, menu));
    }

    #[test]
    fn lone_blocks_click_like_parent_blocks() {
        // Parents and lone blocks, plain, deeper, tasks and signifiers.
        let text = "Day\n\n- Standup\n\t- Ship it\n- Lunch\n- [ ] Call the bank\n\t- find the number\n- [ ] Pay rent\n- [o] Dentist\n";
        let mut e = Editor::new("lone-blocks", text);
        e.app.s.journal_blocks = true;
        e.app.s.live_mode = true;
        e.settle();
        let body = egui::Id::unique("note-body");
        let menu = egui::Id::unique("node-menu");
        let start = |n: usize| text.split_inclusive('\n').take(n).map(str::len).sum::<usize>();
        let line_of = |c: usize| text[..c].matches('\n').count();
        for (line, parent, check) in [(2, true, false), (3, false, false), (4, false, false), (5, true, true), (7, false, true), (8, false, false)] {
            for edited in [false, true] {
                let what = format!("line {line} ({}{})", if parent { "parent" } else { "lone" }, if edited { ", being edited" } else { "" });
                let words = start(line) + text[start(line)..].find(|c: char| c.is_alphabetic()).unwrap() + 1;
                let ready = |e: &mut Editor| {
                    e.ctx.memory_mut(|m| m.surrender_focus(body));
                    e.app.doc.as_mut().unwrap().node = None;
                    if edited {
                        e.select(words, words);
                    } else {
                        e.settle();
                    }
                };
                // A right-click on its node: selected, with its menu.
                ready(&mut e);
                let dot = bullet_dot(&e, line);
                e.click(dot.center(), egui::PointerButton::Secondary);
                assert_eq!(node(&e), Some(line), "{what}: a right-click didn't select it");
                assert!(egui::Popup::is_id_open(&e.ctx, menu), "{what}: no block menu");
                assert_eq!(e.menu_rows().len(), 10, "{what}: the block menu isn't whole");
                key(&mut e, egui::Key::Escape, egui::Modifiers::NONE);
                // A click: selects it (a check box ticks instead, and again unticks).
                ready(&mut e);
                let dot = bullet_dot(&e, line);
                e.click(dot.center(), egui::PointerButton::Primary);
                if check && !edited {
                    assert_ne!(e.text(), text, "{what}: the box didn't tick");
                    e.click(dot.center(), egui::PointerButton::Primary);
                    assert_eq!(e.text(), text, "{what}: the box didn't untick");
                } else {
                    assert_eq!(node(&e), Some(line), "{what}: a click didn't select it");
                }
                // Ctrl+click: zoomed into it.
                ready(&mut e);
                e.ctrl_click(bullet_dot(&e, line).center());
                assert_eq!(zoomed(&e), Some(line), "{what}: Ctrl+click didn't zoom in");
                e.app.zoom_to(&e.ctx.clone(), None);
                e.settle();
                // A click in its words: the caret goes there, with the keyboard.
                ready(&mut e);
                let dot = bullet_dot(&e, line);
                e.click(dot.center() + egui::vec2(60.0, 0.0), egui::PointerButton::Primary);
                assert!(e.ctx.memory(|m| m.has_focus(body)), "{what}: the text didn't take the keyboard");
                assert_eq!(line_of(caret(&e)), line, "{what}: the caret went elsewhere");
                assert_eq!(node(&e), None);
                assert_eq!(e.text(), text, "{what}: the text changed");
            }
        }
    }

    #[test]
    fn the_tree_shows_only_in_the_current_branch() {
        let mut e = Editor::new("node-tree", DAY);
        e.app.s.journal_blocks = true;
        e.app.s.live_mode = true;
        let guides = |e: &Editor| e.app.doc.as_ref().unwrap().nodes.guides.clone();
        // Prose: nothing.
        e.select(3, 3);
        assert!(guides(&e).is_empty());
        // Deep in a branch: a guide from each bullet above the caret that has bullets under it.
        let at = DAY.find("Check").unwrap() + 2;
        e.select(at, at);
        assert_eq!(guides(&e), vec![2, 3]);
        // A sibling branch: only its own.
        let at = DAY.find("Pair").unwrap() + 2;
        e.select(at, at);
        assert_eq!(guides(&e), vec![2]);
        // A bullet with nothing under it, at the top: nothing.
        let at = DAY.find("Lunch").unwrap() + 2;
        e.select(at, at);
        assert!(guides(&e).is_empty());
        // The selected node's branch, with the keyboard out of the text.
        e.click(bullet_dot(&e, 4).center(), egui::PointerButton::Primary);
        assert_eq!(node(&e), Some(4));
        assert_eq!(guides(&e), vec![2, 3]);
        // Out of the block: nothing.
        key(&mut e, egui::Key::Escape, egui::Modifiers::NONE);
        e.select(DAY.len() - 2, DAY.len() - 2);
        assert!(guides(&e).is_empty());
    }

    #[test]
    fn nothing_in_the_note_pokes_through_a_window_over_it() {
        use super::super::live_edit::Hit;
        let mut e = Editor::new("covered", DAY);
        e.app.s.journal_blocks = true;
        e.app.s.live_mode = true;
        e.settle();
        let dot = bullet_dot(&e, 3);
        // Uncovered, the pointer on a bullet's dot: its ring, the line's handle and fold arrow, a hand.
        e.pass(vec![egui::Event::PointerMoved(dot.center())]);
        e.settle();
        let d = e.app.doc.as_ref().unwrap();
        assert_eq!(d.nodes.hover, Some(3));
        assert!(d.grip.is_some());
        assert!(d.live_boxes.iter().any(|(_, h)| *h == Hit::Fold(3)));
        assert_eq!(e.cursor, egui::CursorIcon::PointingHand);
        // Preferences open over that spot: none of it.
        e.app.prefs_open = true;
        e.pass(vec![egui::Event::PointerMoved(dot.center() + egui::vec2(1.0, 0.0))]);
        e.settle();
        assert_ne!(e.ctx.layer_id_at(dot.center()), Some(egui::LayerId::background()), "Preferences doesn't cover the bullet");
        let d = e.app.doc.as_ref().unwrap();
        assert_eq!(d.nodes.hover, None, "the node's ring shows through Preferences");
        assert!(d.grip.is_none(), "the line's handle shows through Preferences");
        assert!(!d.live_boxes.iter().any(|(_, h)| *h == Hit::Fold(3)), "the fold arrow shows through Preferences");
        let grip_widgets: Vec<Rect> = e.ctx.viewport(|v| v.prev_pass.widgets.layers().filter(|(l, _)| l.id == egui::Id::unique("line-grip")).flat_map(|(_, w)| w.iter().map(|w| w.rect).collect::<Vec<_>>()).collect());
        assert!(grip_widgets.is_empty(), "the handle's area was drawn: {grip_widgets:?}");
        // (Preferences' own rows may show a hand there; the handle's grab never shows.)
        assert_ne!(e.cursor, egui::CursorIcon::Grab);
        // A click there is Preferences', not the note's.
        e.click(dot.center(), egui::PointerButton::Primary);
        assert_eq!(e.app.doc.as_ref().unwrap().node, None);
        assert_eq!(zoomed(&e), None);
        assert_eq!(e.text(), DAY);
    }

    #[test]
    fn history_goes_back_and_forward_through_zooms() {
        let mut e = Editor::new("zoom-history", DAY);
        e.app.s.journal_blocks = true;
        e.app.s.live_mode = true;
        e.settle();
        let ctx = e.ctx.clone();
        e.app.zoom_to(&ctx, Some(2));
        e.app.zoom_to(&ctx, Some(3));
        let back = egui::Modifiers::COMMAND;
        key(&mut e, egui::Key::OpenBracket, back);
        assert_eq!(zoomed(&e), Some(2));
        key(&mut e, egui::Key::OpenBracket, back);
        assert_eq!(zoomed(&e), None);
        key(&mut e, egui::Key::OpenBracket, back);
        assert_eq!(zoomed(&e), None);
        key(&mut e, egui::Key::CloseBracket, back);
        assert_eq!(zoomed(&e), Some(2));
        key(&mut e, egui::Key::CloseBracket, back);
        assert_eq!(zoomed(&e), Some(3));
        // A new place drops what was ahead.
        key(&mut e, egui::Key::OpenBracket, back);
        e.app.zoom_to(&ctx, Some(6));
        key(&mut e, egui::Key::CloseBracket, back);
        assert_eq!(zoomed(&e), Some(6));
    }

    #[test]
    fn editing_inside_a_zoom_stays_inside_it() {
        let mut e = Editor::new("zoom-edit", DAY);
        e.app.s.journal_blocks = true;
        e.app.s.live_mode = true;
        e.settle();
        let ctx = e.ctx.clone();
        e.app.zoom_to(&ctx, Some(3));
        e.ctx.memory_mut(|m| m.request_focus(egui::Id::unique("note-body")));
        e.settle();
        // The caret starts at the end of the title's words, and can't leave the zoom.
        let title_end = DAY.find("fix").unwrap() + 3;
        assert_eq!(caret(&e), title_end);
        key(&mut e, egui::Key::Home, egui::Modifiers::COMMAND);
        assert_eq!(caret(&e), DAY.find("Ship").unwrap());
        // Backspace there doesn't join the title to the line above; Tab doesn't move it.
        key(&mut e, egui::Key::Backspace, egui::Modifiers::NONE);
        key(&mut e, egui::Key::Tab, egui::Modifiers::NONE);
        key(&mut e, egui::Key::Tab, egui::Modifiers::SHIFT);
        assert_eq!(e.text(), DAY);
        // Enter at the end of the title starts the first bullet under it.
        e.select(title_end, title_end);
        key(&mut e, egui::Key::Enter, egui::Modifiers::NONE);
        type_text(&mut e, "Write the notes");
        assert!(e.text().contains("\t- Ship the fold fix\n\t\t- Write the notes\n\t\t- Check the gutter\n"), "{}", e.text());
        // Shift+Tab on a bullet at the zoom's top level keeps it there.
        key(&mut e, egui::Key::Tab, egui::Modifiers::SHIFT);
        assert!(e.text().contains("\t\t- Write the notes\n"), "{}", e.text());
        // Typing in the title keeps the zoom on it.
        e.select(title_end, title_end);
        type_text(&mut e, " today");
        assert!(e.text().contains("\t- Ship the fold fix today\n"));
        assert_eq!(zoomed(&e), Some(3));
    }

    #[test]
    fn a_zoom_whose_bullet_is_gone_comes_out() {
        let mut e = Editor::new("zoom-gone", DAY);
        e.app.s.journal_blocks = true;
        e.app.s.live_mode = true;
        e.settle();
        let ctx = e.ctx.clone();
        e.app.zoom_to(&ctx, Some(5));
        e.app.doc.as_mut().unwrap().body = DAY.replace("\t- Pair with Sam\n", "");
        e.settle();
        assert_eq!(zoomed(&e), None);
        assert_eq!(e.app.note_msg.as_ref().map(|m| m.0.as_str()), Some("That bullet isn't in this note anymore."));
    }

    #[test]
    fn without_the_journal_module_a_link_to_a_bullet_scrolls_to_it() {
        let mut e = Editor::new("link-off", "See [[Day#^k3x9qa]] today.\n");
        let day = e.app.doc.as_ref().unwrap().path.with_file_name("Day.md");
        let text = "- Standup\n\t- the fix ^k3x9qa\n\t\t- the gutter\n";
        std::fs::write(&day, text).unwrap();
        e.app.s.live_mode = true;
        e.app.rescan();
        e.settle();
        e.app.follow_link("Day", Some("^k3x9qa"), false);
        e.settle();
        assert_eq!(e.app.doc.as_ref().unwrap().path, day);
        assert_eq!(zoomed(&e), None);
        assert_eq!(e.app.doc.as_ref().unwrap().flash.map(|f| f.0), Some(1));
        assert_eq!(std::fs::read_to_string(&day).unwrap(), text);
    }

    #[test]
    fn a_link_to_a_bullet_opens_zoomed_and_ctrl_click_opens_the_whole_note() {
        let mut e = Editor::new("zoom-link", "See [[Day#^k3x9qa]] today.\n");
        e.app.s.journal_blocks = true;
        let here = e.app.doc.as_ref().unwrap().path.clone();
        let day = here.with_file_name("Day.md");
        std::fs::write(&day, "- Standup\n\t- the fix ^k3x9qa\n\t\t- the gutter\n").unwrap();
        e.app.s.live_mode = true;
        e.app.rescan();
        e.settle();
        e.app.follow_link("Day", Some("^k3x9qa"), false);
        e.settle();
        assert_eq!(e.app.doc.as_ref().unwrap().path, day);
        assert_eq!(zoomed(&e), Some(1));
        // Back: the note the link was in.
        key(&mut e, egui::Key::OpenBracket, egui::Modifiers::COMMAND);
        assert_eq!(e.app.doc.as_ref().unwrap().path, here);
        e.app.follow_link("Day", Some("^k3x9qa"), true);
        e.settle();
        assert_eq!(zoomed(&e), None);
        assert_eq!(e.app.doc.as_ref().unwrap().flash.map(|f| f.0), Some(1));
    }

    #[test]
    fn a_hidden_link_target_leaves_no_gap() {
        use super::super::live_edit::Hit;
        let mut e = Editor::new("alias-gap", "Finish [[Day#^k3x9qa|the fix]] today.\n");
        let day = e.app.doc.as_ref().unwrap().path.with_file_name("Day.md");
        std::fs::write(&day, "- the fix ^k3x9qa\n").unwrap();
        e.app.s.live_mode = true;
        e.app.rescan();
        e.settle();
        let link = e.app.doc.as_ref().unwrap().live_boxes.iter().find(|(_, h)| matches!(h, Hit::Link(..))).map(|(r, _)| *r).expect("no link");
        // The hidden `[[Day#^k3x9qa|` and `]]` take (next to) no room around the words.
        let alias_w = e.ctx.fonts_mut(|f| f.layout_no_wrap("the fix".into(), egui::FontId::proportional(15.0 * rivet_look::fonts::scale()), egui::Color32::WHITE).size().x);
        assert!(link.width() < alias_w + 2.0, "link {} wide, words {alias_w}", link.width());
    }

    #[test]
    fn a_pasted_copy_leaves_a_taken_id_behind_and_a_moved_block_keeps_it() {
        let text = "- Ship the fix ^k3x9qa\n- Lunch\n";
        let mut e = Editor::new("paste-ids", text);
        e.app.s.live_mode = true;
        e.settle();
        // Copy: the ID is still in the note, so the pasted copy goes without it.
        let end = text.len();
        e.select(end, end);
        e.pass(vec![egui::Event::Paste("- Ship the fix ^k3x9qa\n".into())]);
        e.settle();
        assert_eq!(e.text(), "- Ship the fix ^k3x9qa\n- Lunch\n- Ship the fix\n");
        // Cut and paste: the ID isn't anywhere else, so it moves with its block.
        let mut e = Editor::new("paste-ids-cut", "- Lunch\n");
        e.app.s.live_mode = true;
        e.settle();
        e.select(8, 8);
        e.pass(vec![egui::Event::Paste("- Ship the fix ^k3x9qa\n".into())]);
        e.settle();
        assert_eq!(e.text(), "- Lunch\n- Ship the fix ^k3x9qa\n");
    }

    /// Where character `c` of the note was laid out last pass: its row's rect.
    fn glyph(e: &Editor, c: usize) -> Rect {
        let (g, at) = e.app.doc.as_ref().unwrap().laid.clone().expect("not laid out");
        g.pos_from_cursor(egui::text::CCursor::new(c)).translate(at.to_vec2())
    }

    const RICH: &str = "Intro.\n\n- ## Plan ^plan01\n\t- [ ] call the bank\n- > said so\n- ![shot](shot.png)\n- words\n  more words\n\n  A second paragraph.\n\n  ```rust\n  fn x() {}\n  ```\n\n  | A | B |\n  | - | - |\n  | 1 | 2 |\n- last\n";

    fn rich(name: &str) -> Editor {
        let mut e = Editor::new(name, RICH);
        e.app.s.journal_blocks = true;
        let dir = e.app.doc.as_ref().unwrap().path.parent().unwrap().to_path_buf();
        rivet_kit::save_png(&dir.join("shot.png"), &egui::ColorImage::filled([80, 40], egui::Color32::from_rgb(200, 80, 40))).unwrap();
        e.app.s.live_mode = true;
        e.app.rescan();
        e.settle();
        e
    }

    #[test]
    fn blocks_inside_bullets_open_and_save_byte_for_byte() {
        let mut e = rich("rich-trip");
        assert_eq!(file_bytes(&e), RICH);
        // The caret on every line, and off it again, writes nothing.
        let mut at = 0;
        for l in RICH.split_inclusive('\n') {
            e.select(at, at);
            e.select(at + l.trim_end().len(), at + l.trim_end().len());
            at += l.chars().count();
        }
        e.select(0, 0);
        assert_eq!(file_bytes(&e), RICH);
        // So does folding and opening a bullet with blocks under it, and zooming into it.
        let words = RICH.find("words").unwrap();
        e.select(words, words);
        key(&mut e, egui::Key::ArrowUp, egui::Modifiers::COMMAND);
        key(&mut e, egui::Key::ArrowDown, egui::Modifiers::COMMAND);
        e.select(0, 0);
        e.ctrl_click(bullet_dot(&e, 6).center());
        assert_eq!(zoomed(&e), Some(6));
        key(&mut e, egui::Key::Escape, egui::Modifiers::NONE);
        assert_eq!(file_bytes(&e), RICH);
        // And Source mode shows the same bytes.
        e.app.s.live_mode = false;
        e.settle();
        assert_eq!(file_bytes(&e), RICH);
        // rivet-md reads it as one list whose items hold the blocks.
        let blocks = rivet_md::parse(RICH);
        let rivet_md::Block::List(items) = &blocks[1] else { panic!("{blocks:?}") };
        assert_eq!((items[0].heading, items[2].quote, items[4].more.len(), blocks.len()), (2, true, 3, 2));
    }

    #[test]
    fn blocks_inside_bullets_draw_in_line_with_their_words() {
        let mut e = rich("rich-draw");
        let ch = |b: usize| RICH[..b].chars().count();
        let x = |e: &Editor, s: &str| glyph(e, ch(RICH.find(s).unwrap())).left();
        // Words, more words, the second paragraph, the code and the table start in one column.
        let col = x(&e, "words");
        for s in ["more words", "A second", "fn x", "| A"] {
            assert!((x(&e, s) - col).abs() < 1.5, "{s:?} at {} against {col}", x(&e, s));
        }
        // A nested todo's words are a level further in; the heading's words in the first column.
        assert!(x(&e, "call") > col + 15.0);
        assert!((x(&e, "Plan") - col).abs() < 3.0, "Plan at {} against {col}", x(&e, "Plan"));
        // The heading is drawn at a heading's size.
        let plan = glyph(&e, ch(RICH.find("Plan").unwrap()));
        let call = glyph(&e, ch(RICH.find("call").unwrap()));
        assert!(plan.height() > call.height() * 1.2, "{plan:?} {call:?}");
        // The quote's bar stands in the words' column, its words just after it, as a quote does.
        assert!((x(&e, "> said") - col).abs() < 1.5);
        assert!(x(&e, "said") > col && x(&e, "said") < col + 20.0);
        // Each bullet's dot sits beside its first line.
        for (line, s) in [(2, "Plan"), (4, "said"), (6, "words")] {
            let dot = bullet_dot(&e, line);
            let row = glyph(&e, ch(RICH.find(s).unwrap()));
            assert!(dot.center().y > row.top() && dot.center().y < row.bottom(), "line {line}: {dot:?} {row:?}");
            assert!(dot.center().x < col);
        }
        // The picture bullet: a row as tall as the picture, its dot at the picture's top.
        let pic = glyph(&e, ch(RICH.find("![shot]").unwrap()));
        assert!(pic.height() > 40.0, "{pic:?}");
        assert!(bullet_dot(&e, 5).center().y < pic.top() + 30.0);
        // Folded, what's under the bullet takes no room; its first paragraph stays.
        let words = RICH.find("words").unwrap();
        e.select(words, words);
        key(&mut e, egui::Key::ArrowUp, egui::Modifiers::COMMAND);
        e.select(0, 0);
        assert!(glyph(&e, ch(RICH.find("more words").unwrap())).height() > 5.0);
        assert!(glyph(&e, ch(RICH.find("A second").unwrap())).height() < 1.0);
        assert!(glyph(&e, ch(RICH.find("fn x").unwrap())).height() < 1.0);
        e.select(words, words);
        key(&mut e, egui::Key::ArrowDown, egui::Modifiers::COMMAND);
        e.select(0, 0);
        // Zoomed in: what's under it moves out to the page's edge.
        e.ctrl_click(bullet_dot(&e, 6).center());
        let left = e.app.doc.as_ref().unwrap().laid.as_ref().unwrap().1.x;
        assert!(x(&e, "A second") - left < 3.0, "{} against {left}", x(&e, "A second"));
        assert!(x(&e, "fn x") - left < 3.0);
    }

    #[test]
    fn keys_and_links_work_on_bullets_holding_blocks() {
        let mut e = rich("rich-keys");
        let ctx = e.ctx.clone();
        // A link to the code under a bullet: its ID goes under the code, still the bullet's.
        e.app.copy_bullet_link(&ctx, 11, false);
        e.settle();
        let id = e.text().split("  ^").nth(1).and_then(|r| r.split('\n').next()).expect("no ID").to_string();
        assert!(e.text().contains(&format!("  ```\n\n  ^{id}\n\n  | A")), "{}", e.text());
        assert_eq!(crate::outline::find(&e.text(), &format!("^{id}")), Some(11));
        // A heading bullet's link is to the bullet, by its ID.
        e.app.copy_bullet_link(&ctx, 2, false);
        e.settle();
        assert_eq!(e.copied.last().map(String::as_str), Some("[[note#^plan01]]"));
        let with_id = e.text();
        // Alt+Up moves the bullet, blocks and all; Alt+Down puts it back.
        let words = with_id.find("words").unwrap();
        e.select(words, words);
        key(&mut e, egui::Key::ArrowUp, egui::Modifiers::ALT);
        assert!(e.text().starts_with("Intro.\n\n- ## Plan ^plan01\n\t- [ ] call the bank\n- > said so\n- words\n  more words\n"), "{}", e.text());
        e.time += 2.0;
        e.settle();
        key(&mut e, egui::Key::ArrowDown, egui::Modifiers::ALT);
        assert_eq!(e.text(), with_id);
        // Tab and Shift+Tab: in and out with everything under it.
        e.time += 2.0;
        e.settle();
        let at = e.text().find("words").unwrap();
        e.select(at, at);
        key(&mut e, egui::Key::Tab, egui::Modifiers::NONE);
        assert!(e.text().contains("\t- words\n\t  more words\n\n\t  A second paragraph.\n\n\t  ```rust\n\t  fn x() {}\n"), "{}", e.text());
        key(&mut e, egui::Key::Tab, egui::Modifiers::SHIFT);
        assert_eq!(e.text(), with_id);
        // Enter on a line under a bullet keeps its column; on an empty one, it leaves.
        let more = with_id.find("more words").unwrap() + 10;
        e.select(more, more);
        type_text(&mut e, "");
        key(&mut e, egui::Key::Enter, egui::Modifiers::NONE);
        type_text(&mut e, "and more");
        assert!(e.text().contains("  more words\n  and more\n"), "{}", e.text());
        // The slash menu on a bullet's words: Heading 2 makes it a heading.
        let last = e.text().find("- last").unwrap() + 6;
        e.select(last, last);
        type_text(&mut e, " /h2");
        key(&mut e, egui::Key::Enter, egui::Modifiers::NONE);
        assert!(e.text().ends_with("- ## last\n"), "{}", e.text());
    }

    #[test]
    fn typing_a_link_lists_a_notes_headings_and_blocks_and_picking_one_links_it() {
        let mut e = Editor::new("complete", "See \n");
        let day = e.app.doc.as_ref().unwrap().path.with_file_name("Day.md");
        let day_text = "---\ntags: [daily]\n---\n# Day\n\n## Standup\n\n- Ship the fold fix ^k3x9qa\n- Call the bank\n\nLunch ran long.\n";
        std::fs::write(&day, day_text).unwrap();
        e.app.s.live_mode = true;
        e.app.rescan();
        e.settle();
        let rows = |e: &Editor| {
            let d = e.app.doc.as_ref().unwrap();
            let c = super::super::journal::byte_of(&d.body, caret(e));
            super::link_suggest(&e.app.notes, &d.path, &d.body, c).map(|(_, v)| v.into_iter().map(|s| (s.label, s.kind)).collect::<Vec<_>>()).unwrap_or_default()
        };
        // `[[Day#`: its headings.
        e.select(4, 4);
        type_text(&mut e, "[[Day#");
        assert_eq!(rows(&e), [("Day".to_string(), "Heading".to_string()), ("Standup".into(), "Heading".into())]);
        // `^`: its blocks and bullets; words narrow them through the quick matcher.
        type_text(&mut e, "^");
        assert_eq!(rows(&e).len(), 3);
        type_text(&mut e, "clbnk");
        assert_eq!(rows(&e)[0], ("Call the bank".to_string(), "Bullet".to_string()));
        // Enter picks it: the bullet gets an ID in Day.md (only now), the link goes in here.
        key(&mut e, egui::Key::Enter, egui::Modifiers::NONE);
        let written = std::fs::read_to_string(&day).unwrap();
        let id = written.split("- Call the bank ^").nth(1).and_then(|r| r.split('\n').next()).expect("no ID in Day.md").to_string();
        assert_eq!(written, day_text.replace("- Call the bank\n", &format!("- Call the bank ^{id}\n")));
        assert_eq!(e.text(), format!("See [[Day#^{id}]]\n"));
        assert_eq!(caret(&e), e.text().find("]]").unwrap() + 2);
        // A block with an ID already: nothing is written, the link uses its ID.
        type_text(&mut e, " [[Day#fold");
        assert_eq!(rows(&e)[0], ("Ship the fold fix".to_string(), "Bullet".to_string()));
        key(&mut e, egui::Key::Enter, egui::Modifiers::NONE);
        assert!(e.text().ends_with("[[Day#^k3x9qa]]\n"), "{}", e.text());
        assert_eq!(std::fs::read_to_string(&day).unwrap(), written);
        // A heading links by its words.
        type_text(&mut e, " [[Day#stand");
        key(&mut e, egui::Key::Enter, egui::Modifiers::NONE);
        assert!(e.text().ends_with("[[Day#Standup]]\n"), "{}", e.text());
    }

    #[test]
    fn a_link_to_a_block_in_the_same_note_lands_in_the_right_place() {
        let mut e = Editor::new("complete-self", "- Call the bank\n\nSee \n");
        e.app.s.live_mode = true;
        e.settle();
        let at = e.text().len() - 1;
        e.select(at, at);
        type_text(&mut e, "[[note#^bank");
        key(&mut e, egui::Key::Enter, egui::Modifiers::NONE);
        let t = e.text();
        let id = t.split("bank ^").nth(1).and_then(|r| r.split('\n').next()).expect("no ID").to_string();
        assert_eq!(t, format!("- Call the bank ^{id}\n\nSee [[note#^{id}]]\n"));
    }

    #[test]
    fn shift_ctrl_l_copies_a_link_to_the_block_at_the_caret() {
        let mut e = Editor::new("copy-key", "# Goals\n\nShip it soon.\n\n- Call the bank\n");
        let shift_cmd = egui::Modifiers { shift: true, ..egui::Modifiers::COMMAND };
        e.select(26, 26);
        key(&mut e, egui::Key::L, shift_cmd);
        let id = e.text().split("bank ^").nth(1).and_then(|r| r.split('\n').next()).expect("no ID").to_string();
        assert_eq!(e.copied.last().map(String::as_str), Some(format!("[[note#^{id}]]").as_str()));
        e.select(3, 3);
        key(&mut e, egui::Key::L, shift_cmd);
        assert_eq!(e.copied.last().map(String::as_str), Some("[[note#Goals]]"));
        // On a blank line there's nothing to link to, and nothing is written.
        let before = e.text();
        e.select(8, 8);
        key(&mut e, egui::Key::L, shift_cmd);
        assert_eq!(e.text(), before);
        assert_eq!(e.copied.len(), 2);
    }

    #[test]
    fn any_block_gets_a_link() {
        let text = "# Goals\n\nShip it soon,\nthen rest.\n\n```\ncode\n```\n";
        let mut e = Editor::new("block-link", text);
        let ctx = e.ctx.clone();
        // A paragraph: an ID at the end of its last line.
        e.app.copy_bullet_link(&ctx, 2, false);
        e.settle();
        let body = e.text();
        let id = body.split("then rest. ^").nth(1).and_then(|r| r.split('\n').next()).expect("no ID").to_string();
        assert_eq!(e.copied.last().map(String::as_str), Some(format!("[[note#^{id}]]").as_str()));
        // A code block: on a line of its own after it.
        e.app.copy_bullet_link(&ctx, 6, false);
        e.settle();
        assert!(e.text().contains("```\ncode\n```\n\n^"), "{}", e.text());
        // A heading: by its words, and nothing written.
        let before = e.text();
        e.app.copy_bullet_link(&ctx, 0, false);
        e.settle();
        assert_eq!(e.copied.last().map(String::as_str), Some("[[note#Goals]]"));
        assert_eq!(e.text(), before);
    }

    #[test]
    fn links_to_blocks_show_a_card_or_that_the_block_is_gone() {
        let mut e = Editor::new("block-card", "See [[Plan#^p1]] and [[Plan#^gone]] and [[Plan#Goals]].\n");
        let plan = e.app.doc.as_ref().unwrap().path.with_file_name("Plan.md");
        std::fs::write(&plan, "# Goals\n\n- Launch\n\t- Write it down ^p1\n\t\t- the outline\n").unwrap();
        e.app.s.live_mode = true;
        e.app.rescan();
        e.settle();
        let cards = e.app.link_cards();
        let card = cards.get(&("plan".into(), "^p1".into())).cloned().flatten().expect("no card");
        assert_eq!(card.path, ["Plan", "Launch"]);
        assert_eq!(card.lines, ["Write it down", "• the outline"]);
        assert_eq!(cards.get(&("plan".into(), "^gone".into())), Some(&None));
        assert!(cards.get(&("plan".into(), "Goals".into())).is_some_and(Option::is_some));
    }

    #[test]
    fn renaming_a_heading_takes_its_links_along_and_undo_puts_them_back() {
        let text = "# Goals\n\nWords.\n\nSee [[#Goals]].\n";
        let mut e = Editor::new("heading-rename", text);
        let other = e.app.doc.as_ref().unwrap().path.with_file_name("Other.md");
        let linking = "Read [[note#Goals]] and [[note#goals|the goals]], not [[Else#Goals]].\n";
        std::fs::write(&other, linking).unwrap();
        e.app.rescan();
        // Into the heading, rename it, and out again.
        e.select(7, 7);
        key(&mut e, egui::Key::Backspace, egui::Modifiers::NONE);
        key(&mut e, egui::Key::Backspace, egui::Modifiers::NONE);
        key(&mut e, egui::Key::Backspace, egui::Modifiers::NONE);
        key(&mut e, egui::Key::Backspace, egui::Modifiers::NONE);
        key(&mut e, egui::Key::Backspace, egui::Modifiers::NONE);
        type_text(&mut e, "Aims");
        e.select(12, 12);
        e.settle();
        assert_eq!(std::fs::read_to_string(&other).unwrap(), "Read [[note#Aims]] and [[note#Aims|the goals]], not [[Else#Goals]].\n");
        assert_eq!(e.app.resolved.as_ref().map(|n| n.text.as_str()), Some("Updated 2 links to this heading."));
        // One Undo puts the other note back.
        let u = e.app.resolved.take().and_then(|n| n.undo).unwrap();
        u.undo().unwrap();
        assert_eq!(std::fs::read_to_string(&other).unwrap(), linking);
    }

    #[test]
    fn a_block_moved_to_another_note_is_still_found() {
        let mut e = Editor::new("block-moved", "See [[Plan#^mv1]].\n");
        let here = e.app.doc.as_ref().unwrap().path.clone();
        std::fs::write(here.with_file_name("Plan.md"), "Nothing left.\n").unwrap();
        let archive = here.with_file_name("Archive.md");
        std::fs::write(&archive, "Shipped it. ^mv1\n").unwrap();
        e.app.s.live_mode = true;
        e.app.rescan();
        e.settle();
        let card = e.app.link_cards().get(&("plan".into(), "^mv1".into())).cloned().flatten().expect("no card");
        assert_eq!(card.path, ["Archive"]);
        e.app.follow_link("Plan", Some("^mv1"), false);
        e.settle();
        assert_eq!(e.app.doc.as_ref().unwrap().path, archive);
        assert_eq!(e.app.note_msg.as_ref().map(|m| m.0.as_str()), Some("That block moved to Archive."));
        assert_eq!(e.app.bullet_links().get("mv1").map(Vec::len), Some(1));
        // Two notes with the same ID: it can't be told which one moved, so it isn't guessed.
        std::fs::write(here.with_file_name("Copy.md"), "Shipped it. ^mv1\n").unwrap();
        e.app.rescan();
        let notes = e.app.notes.clone();
        assert_eq!(crate::vault::link_home(&notes, &here, "Plan", Some("^mv1")).map(|n| n.title.as_str()), Some("Plan"));
    }

    #[test]
    fn peek_groups_block_links_under_their_blocks() {
        let mut e = Editor::new("peek-blocks", "# Goals\n\nShip it soon. ^p1\n\n```\ncode\n```\n\n^c1\n");
        let here = e.app.doc.as_ref().unwrap().path.clone();
        std::fs::write(here.with_file_name("A.md"), "[[note]] and [[note#^c1]] and [[note#Goals]]\n").unwrap();
        std::fs::write(here.with_file_name("B.md"), "[[note#^p1]] [[note#goals]] [[note#^gone]]\n").unwrap();
        e.app.rescan();
        e.settle();
        let back = e.app.backlinks_now();
        assert_eq!(back.count, 2);
        let names = |from: &[super::super::Backlink]| from.iter().map(|x| x.1.clone()).collect::<Vec<_>>();
        // B's link to a block that's gone counts as a link to the note.
        assert_eq!(names(&back.notes), ["A", "B"]);
        let blocks: Vec<_> = back.blocks.iter().map(|b| (b.label.as_str(), names(&b.from))).collect();
        assert_eq!(blocks, [("Goals", vec!["A".to_string(), "B".to_string()]), ("Ship it soon.", vec!["B".to_string()]), ("code", vec!["A".to_string()])]);
    }

    #[test]
    fn history_keeps_how_far_a_note_was_scrolled() {
        let text = format!("{}- Deep bullet\n\t- under it\n{}", "Words.\n\n".repeat(80), "More.\n\n".repeat(80));
        let mut e = Editor::new("scroll-history", &text);
        e.app.s.journal_blocks = true;
        e.app.s.live_mode = true;
        e.settle();
        let line = text.split('\n').position(|l| l == "- Deep bullet").unwrap();
        e.app.doc.as_mut().unwrap().restore_scroll = Some((600.0, 3));
        e.settle();
        let at = e.app.doc.as_ref().unwrap().scroll;
        assert!(at > 500.0, "not scrolled: {at}");
        let ctx = e.ctx.clone();
        e.app.zoom_to(&ctx, Some(line));
        assert_eq!(zoomed(&e), Some(line));
        e.settle();
        key(&mut e, egui::Key::OpenBracket, egui::Modifiers::COMMAND);
        e.settle();
        assert_eq!(zoomed(&e), None);
        assert_eq!(e.app.doc.as_ref().unwrap().scroll, at);
    }

    #[test]
    fn back_to_another_note_puts_it_back_where_it_was_scrolled() {
        let text = format!("{}See [[Other]].\n", "Words.\n\n".repeat(120));
        let mut e = Editor::new("scroll-notes", &text);
        let other = e.app.doc.as_ref().unwrap().path.with_file_name("Other.md");
        std::fs::write(&other, "Short.\n").unwrap();
        e.app.rescan();
        e.settle();
        e.app.doc.as_mut().unwrap().restore_scroll = Some((900.0, 3));
        e.settle();
        let at = e.app.doc.as_ref().unwrap().scroll;
        assert!(at > 800.0, "not scrolled: {at}");
        e.app.follow_link("Other", None, false);
        e.settle();
        assert_eq!(e.app.doc.as_ref().unwrap().path, other);
        key(&mut e, egui::Key::OpenBracket, egui::Modifiers::COMMAND);
        e.settle();
        assert_ne!(e.app.doc.as_ref().unwrap().path, other);
        assert_eq!(e.app.doc.as_ref().unwrap().scroll, at);
    }

    #[test]
    fn code_and_tables_show_their_link_counts_without_journal_blocks() {
        let mut e = Editor::new("code-count", "```\ncode\n```\n\n^c1\n\n| a | b |\n| - | - |\n| 1 | 2 |\n\n^t1\n");
        let here = e.app.doc.as_ref().unwrap().path.clone();
        std::fs::write(here.with_file_name("A.md"), "[[note#^c1]] [[note#^t1]]\n").unwrap();
        std::fs::write(here.with_file_name("B.md"), "[[note#^c1]]\n").unwrap();
        e.app.s.journal_blocks = false;
        e.app.s.live_mode = true;
        e.app.rescan();
        e.settle();
        let shown = |e: &Editor, id: &str| e.ctx.read_response(egui::Id::unique(("bullet-links", id))).is_some();
        assert!(shown(&e, "c1"), "no count on the code block");
        assert!(shown(&e, "t1"), "no count on the table");
        assert_eq!(e.app.bullet_links().get("c1").map(Vec::len), Some(2));
    }

    #[test]
    fn ctrl_a_on_a_zoom_title_takes_the_title_then_the_zoom() {
        let mut e = Editor::new("zoom-select", DAY);
        e.app.s.journal_blocks = true;
        e.app.s.live_mode = true;
        e.settle();
        let ctx = e.ctx.clone();
        e.app.zoom_to(&ctx, Some(3));
        assert_eq!(zoomed(&e), Some(3));
        e.ctx.memory_mut(|m| m.request_focus(egui::Id::unique("note-body")));
        e.settle();
        let selected = |e: &Editor| {
            let r = egui::TextEdit::load_state(&e.ctx, egui::Id::unique("note-body")).unwrap().cursor.char_range().unwrap();
            let (a, b) = (r.primary.index.0.min(r.secondary.index.0), r.primary.index.0.max(r.secondary.index.0));
            DAY[a..b].to_string()
        };
        key(&mut e, egui::Key::A, egui::Modifiers::COMMAND);
        assert_eq!(selected(&e), "Ship the fold fix");
        key(&mut e, egui::Key::A, egui::Modifiers::COMMAND);
        assert_eq!(selected(&e), "Ship the fold fix\n\t\t- Check the gutter");
        assert_eq!(e.text(), DAY);
    }

    #[test]
    fn menu_copy_copies_the_selection() {
        let mut e = Editor::new("copy", "hello world line\n");
        e.select(0, 5);
        e.choose(3);
        assert_eq!(e.copied, ["hello"]);
        assert_eq!(e.text(), "hello world line\n");
    }

    #[test]
    fn menu_cut_and_paste_replace_the_selection() {
        let mut e = Editor::new("cut", "hello world line\n");
        e.select(0, 5);
        e.choose(2);
        assert_eq!(e.copied, ["hello"]);
        assert_eq!(e.text(), " world line\n");
        e.select(1, 6);
        e.choose(4);
        assert!(e.paste_asked);
        e.pass(vec![egui::Event::Paste("there".into())]);
        e.settle();
        assert_eq!(e.text(), " there line\n");
    }

    /// The note's file as it would be written now.
    fn file_bytes(e: &Editor) -> String {
        let d = e.app.doc.as_ref().unwrap();
        crate::vault::rejoin(&d.read, d.fm.as_ref(), &d.body)
    }

    /// Clickable widgets right of `from_x` that are w by h points (any width when w is 0), top first.
    fn widgets(e: &Editor, from_x: f32, w: f32, h: f32, drag: bool) -> Vec<Rect> {
        let body = egui::Id::unique("note-body");
        let mut v: Vec<Rect> = e.ctx.viewport(|v| {
            v.prev_pass
                .widgets
                .layers()
                .flat_map(|(_, ws)| ws.iter().filter(|x| x.id != body && x.sense.senses_click() && x.sense.senses_drag() == drag && x.rect.left() > from_x && (w <= 0.0 || (x.rect.width() - w).abs() < 1.0) && (h <= 0.0 || (x.rect.height() - h).abs() < 1.0)).map(|x| x.rect).collect::<Vec<_>>())
                .collect()
        });
        v.sort_by(|a, b| a.top().total_cmp(&b.top()));
        v
    }

    /// Add a tag to the tags property right of from_x: point at its row so its quiet +
    /// shows, click the +, type the tag and press Enter.
    fn add_tag(e: &mut Editor, from_x: f32, tag: &str) {
        // Chips' x buttons (14 points square) mark the row; the + follows the last chip.
        let x = *widgets(e, from_x, 14.0, 14.0, false).last().expect("no tag chips");
        e.pass(vec![egui::Event::PointerMoved(x.center())]);
        e.settle();
        let mut row: Vec<Rect> = widgets(e, x.right(), 0.0, 0.0, false).into_iter().filter(|r| (r.center().y - x.center().y).abs() < 20.0 && r.width() > 16.0 && r.width() < 30.0).collect();
        row.sort_by(|a, b| a.left().total_cmp(&b.left()));
        let plus = *row.first().expect("no + to add a tag");
        e.click(plus.center(), egui::PointerButton::Primary);
        type_text(e, tag);
        key(e, egui::Key::Enter, egui::Modifiers::NONE);
    }

    #[test]
    fn peeks_properties_edit_as_the_notes_own_do() {
        let text = "---\ntitle: \"Launch plan\"\ntags: [work, rivet]\nstatus: draft   # for now\ndue: 2026-12-01\n---\n# Launch\n\nBody text.\n";
        // In the note's own Properties block.
        let mut body = Editor::new("props-body", text);
        body.app.s.show_peek = false;
        body.app.s.show_properties = true;
        body.settle();
        add_tag(&mut body, 0.0, "ship");
        // In Peek's Properties card, with the note's own block hidden.
        let mut panel = Editor::new("props-panel", text);
        panel.app.s.show_peek = true;
        panel.app.s.show_properties = false;
        // Tall enough that Peek's last card shows.
        panel.screen = egui::vec2(1100.0, 1300.0);
        panel.settle();
        add_tag(&mut panel, 800.0, "ship");
        let (a, b) = (file_bytes(&body), file_bytes(&panel));
        assert!(a.contains("tags: [work, rivet, ship]"), "{a}");
        assert_eq!(a, b);
        assert!(panel.app.doc.as_ref().unwrap().dirty);
        // Untouched lines are written as they were.
        assert!(b.contains("title: \"Launch plan\"\n") && b.contains("status: draft   # for now\n"), "{b}");
    }

    #[test]
    fn a_value_too_long_for_its_row_is_cut_short_and_still_edits() {
        let long = "https://example.org/a/very/long/path/that/never/fits/in/a/narrow/window/at/all";
        let text = format!("---\nrepo: {long}\n---\nBody text.\n");
        let mut e = Editor::new("props-long", &text);
        e.app.s.show_properties = true;
        e.screen = egui::vec2(520.0, 700.0);
        e.settle();
        // Cut short: a clickable stand-in one line of the value tall, not a text box, narrower than
        // the whole value and right of its key. Measured with the fonts in use, as they differ
        // between computers.
        let whole = e.ctx.fonts_mut(|f| f.layout_no_wrap(long.into(), rivet_look::fonts::ui_font(13.0), egui::Color32::WHITE).size());
        let cut = widgets(&e, 0.0, 0.0, 0.0, false).into_iter().filter(|r| r.width() > 60.0 && r.width() < whole.x && (r.height() - (whole.y + 6.0)).abs() < 0.5).max_by(|a, b| a.left().total_cmp(&b.left())).expect("no cut-short value");
        e.click(cut.center(), egui::PointerButton::Primary);
        e.settle();
        key(&mut e, egui::Key::End, egui::Modifiers::NONE);
        type_text(&mut e, "/x");
        assert!(file_bytes(&e).contains(&format!("repo: {long}/x\n")), "{}", file_bytes(&e));
    }

    #[test]
    fn a_property_is_plain_text_until_clicked_and_esc_puts_it_back() {
        let text = "---\nstatus: draft\n---\nBody text.\n";
        let mut e = Editor::new("props-esc", text);
        e.app.s.show_properties = true;
        e.settle();
        // The value's box: the one wide text box in the block, one line of the value tall (as tall
        // as the fonts in use make it, which differs between computers).
        let tall = (e.ctx.fonts_mut(|f| f.row_height(&rivet_look::fonts::ui_font(13.0))) + 6.0).max(e.ctx.global_style().spacing.interact_size.y);
        let status = widgets(&e, 0.0, 0.0, tall, true).into_iter().find(|r| r.width() > 300.0).expect("no value box");
        e.click(status.center(), egui::PointerButton::Primary);
        key(&mut e, egui::Key::End, egui::Modifiers::NONE);
        type_text(&mut e, "ed");
        assert!(file_bytes(&e).contains("status: drafted\n"), "{}", file_bytes(&e));
        key(&mut e, egui::Key::Escape, egui::Modifiers::NONE);
        assert_eq!(file_bytes(&e), text);
        // Enter keeps what was typed.
        e.click(status.center(), egui::PointerButton::Primary);
        key(&mut e, egui::Key::End, egui::Modifiers::NONE);
        type_text(&mut e, "!");
        key(&mut e, egui::Key::Enter, egui::Modifiers::NONE);
        assert!(file_bytes(&e).contains("status: draft!\n"), "{}", file_bytes(&e));
    }

    #[test]
    fn an_aliased_link_shows_and_opens_as_its_alias() {
        use super::super::live_edit::Hit;
        let mut e = Editor::new("alias", "Prose first.\n\nFinish [[Day#^k3x9qa|the fix]] today.\n");
        let day = e.app.doc.as_ref().unwrap().path.with_file_name("Day.md");
        std::fs::write(&day, "- Standup\n\t- the fix ^k3x9qa\n").unwrap();
        e.app.s.live_mode = true;
        e.app.rescan();
        e.settle();
        let link = e.app.doc.as_ref().unwrap().live_boxes.iter().find(|(_, h)| *h == Hit::Link("Day".into(), Some("^k3x9qa".into()))).map(|(r, _)| *r).expect("no link to click");
        // Only "the fix" takes room: the note it names is folded away.
        let alias_w = e.ctx.fonts_mut(|f| f.layout_no_wrap("the fix".into(), egui::FontId::proportional(15.0 * rivet_look::fonts::scale()), egui::Color32::WHITE).size().x);
        assert!(link.width() < alias_w + 12.0, "link {} wide, alias {alias_w}", link.width());
        e.click(link.center(), egui::PointerButton::Primary);
        assert_eq!(e.app.doc.as_ref().unwrap().path, day);
    }

    #[test]
    fn undo_never_brings_another_notes_text() {
        let mut e = Editor::new("undo", "Groceries\n");
        let typed = |e: &mut Editor, t: &str| {
            e.pass(vec![egui::Event::Text(t.into())]);
            // A pause, so the typing is a step undo can go back to.
            e.time += 2.0;
            e.settle();
        };
        e.select(9, 9);
        typed(&mut e, " and milk");
        assert_eq!(e.text(), "Groceries and milk\n");
        let other = std::env::temp_dir().join(format!("rivet-notes-menu-undo-{}", std::process::id())).join("other.md");
        std::fs::write(&other, "Plans\n").unwrap();
        e.app.open_note(&other);
        e.settle();
        e.select(5, 5);
        typed(&mut e, " for May");
        for _ in 0..3 {
            e.pass(vec![egui::Event::Key { key: egui::Key::Z, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::COMMAND }]);
            e.settle();
        }
        assert_eq!(e.text(), "Plans\n");
    }

    fn drawn(e: &Editor, id: &str) -> bool {
        e.ctx.read_response(egui::Id::unique(id)).is_some()
    }

    #[test]
    fn zen_mode_hides_the_chrome_and_keeps_editing() {
        let mut e = Editor::new("zen-chrome", "---\ntags: [plan]\n---\nFirst paragraph.\n\nSecond one.\n");
        e.app.s.show_peek = true;
        e.app.s.show_properties = true;
        e.settle();
        assert!(drawn(&e, "notes-search"), "the toolbar's search shows outside Zen mode");
        let before = e.body();
        key(&mut e, egui::Key::F12, egui::Modifiers::NONE);
        assert!(e.app.zen.is_some());
        assert_eq!(e.fullscreen, Some(true), "Zen mode asks for full screen");
        assert!(!drawn(&e, "notes-search"), "the toolbar is gone");
        let body = e.body();
        // Centered at a reading width, with the sidebar and Peek gone.
        assert!((body.center().x - e.screen.x / 2.0).abs() < 4.0, "{body:?}");
        assert!(body.width() <= super::super::peek::CENTERED_WIDTH * rivet_look::fonts::scale().max(1.0) + 1.0 && body.width() > before.width(), "{body:?} {before:?}");
        // The properties are hidden: hiding them by hand moves nothing.
        let top = body.top();
        e.app.s.show_properties = false;
        e.settle();
        assert_eq!(e.body().top(), top, "the properties still show in Zen mode");
        // …until one is being added.
        e.app.s.show_properties = true;
        e.app.doc.as_mut().unwrap().new_prop = Some(String::new());
        e.settle();
        assert!(e.body().top() > top + 20.0, "a property being added stays in sight");
        e.app.doc.as_mut().unwrap().new_prop = None;
        e.ctx.memory_mut(|m| m.surrender_focus(m.focused().unwrap_or(egui::Id::NULL)));
        e.settle();
        // Typing works.
        let at = e.text().find("First paragraph.").unwrap() + "First paragraph.".len();
        let c = e.text()[..at].chars().count();
        e.select(c, c);
        type_text(&mut e, " More.");
        assert!(e.text().starts_with("First paragraph. More."), "{}", e.text());
        // Ctrl+F looks through Quick Open, with no search field to go to.
        key(&mut e, egui::Key::F, egui::Modifiers::COMMAND);
        assert!(e.app.quick.is_some());
        // F12 again leaves, giving the window back as it was.
        key(&mut e, egui::Key::Escape, egui::Modifiers::NONE);
        assert!(e.app.quick.is_none() && e.app.zen.is_some(), "Esc closes Quick Open first");
        key(&mut e, egui::Key::F12, egui::Modifiers::NONE);
        assert!(e.app.zen.is_none());
        assert_eq!(e.fullscreen, Some(false));
        assert!(drawn(&e, "notes-search"));
    }

    #[test]
    fn esc_zooms_out_first_then_leaves_zen_mode() {
        let mut e = Editor::new("zen-esc", DAY);
        e.app.s.journal_blocks = true;
        e.app.s.live_mode = true;
        e.settle();
        key(&mut e, egui::Key::F12, egui::Modifiers::NONE);
        let dot = bullet_dot(&e, 3);
        e.ctrl_click(dot.center());
        assert_eq!(zoomed(&e), Some(3));
        key(&mut e, egui::Key::Escape, egui::Modifiers::NONE);
        assert_eq!(zoomed(&e), Some(2));
        key(&mut e, egui::Key::Escape, egui::Modifiers::NONE);
        assert_eq!(zoomed(&e), None);
        assert!(e.app.zen.is_some(), "zooming out took those");
        // Quick Actions and Preferences have Esc while they're up.
        key(&mut e, egui::Key::P, egui::Modifiers { shift: true, ..egui::Modifiers::COMMAND });
        assert!(e.app.quick.is_some());
        key(&mut e, egui::Key::Escape, egui::Modifiers::NONE);
        assert!(e.app.quick.is_none() && e.app.zen.is_some());
        key(&mut e, egui::Key::Escape, egui::Modifiers::NONE);
        assert!(e.app.zen.is_none(), "nothing else wanted Esc");
        assert_eq!(e.text(), DAY);
    }

    #[test]
    fn the_top_edge_brings_down_a_bar_that_leaves_zen_mode() {
        let mut e = Editor::new("zen-bar", "Words.\n");
        key(&mut e, egui::Key::F12, egui::Modifiers::NONE);
        assert!(e.app.zen_bar_rect().is_some(), "the bar shows on the way in");
        let mid = Pos2::new(550.0, 400.0);
        e.pass(vec![egui::Event::PointerMoved(mid)]);
        e.time += 2.0;
        e.settle();
        assert!(e.app.zen_bar_rect().is_none(), "nothing shows at rest");
        e.pass(vec![egui::Event::PointerMoved(Pos2::new(550.0, 2.0))]);
        e.settle();
        let bar = e.app.zen_bar_rect().expect("the top edge brings the bar down");
        assert!(bar.top() >= -0.5 && bar.height() < 50.0, "{bar:?}");
        // Off the bar, it goes again.
        e.pass(vec![egui::Event::PointerMoved(mid)]);
        e.settle();
        e.settle();
        assert!(e.app.zen_bar_rect().is_none());
        // Its button leaves Zen mode.
        e.pass(vec![egui::Event::PointerMoved(Pos2::new(550.0, 2.0))]);
        e.settle();
        let bar = e.app.zen_bar_rect().unwrap();
        let button = e
            .ctx
            .viewport(|v| v.prev_pass.widgets.layers().filter(|(l, _)| l.order == egui::Order::Foreground).flat_map(|(_, w)| w.iter().filter(|w| w.sense.senses_click() && w.rect.width() < 300.0 && bar.contains(w.rect.center())).map(|w| w.rect).collect::<Vec<_>>()).next())
            .expect("Leave Zen Mode");
        e.click(button.center(), egui::PointerButton::Primary);
        assert!(e.app.zen.is_none(), "{bar:?} {button:?} {:?}", e.app.zen_bar_rect());
        assert_eq!(e.fullscreen, Some(false));
    }
}
