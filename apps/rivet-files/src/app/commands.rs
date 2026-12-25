//! Quick Actions (Ctrl+Shift+P): every menu command and view option in one searchable list.

use rivet_look::a11y::{Access, Role};
use rivet_i18n::t;
use eframe::egui::{self, Align2, Color32, Id, Key, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};

use super::chrome::fuzzy_score;
use super::{Action, RivetApp, r_lg, r_sm};
use crate::model::Location;
use crate::keys;
use crate::places;
use crate::settings::{SortKey, ThemeChoice, ViewMode};

#[derive(Clone, Copy, PartialEq)]
enum Cmd {
    NewFolder,
    NewDocument,
    NewTab,
    NewWindow,
    CloseTab,
    Terminal,
    Properties,
    CloseWindow,
    Undo,
    Redo,
    SelectAll,
    CopyLocation,
    Rename,
    Trash,
    EmptyTrash,
    Preferences,
    Reload,
    Icons,
    List,
    Compact,
    Columns,
    Hidden,
    Thumbnails,
    Sidebar,
    FolderTree,
    Peek,
    Statusbar,
    Menubar,
    Zen,
    Split,
    OtherPane,
    TerminalMode,
    Filters,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    Sort(SortKey),
    Reversed,
    FoldersFirst,
    SidebarRight,
    PeekLeft,
    ToolbarBottom,
    StatusTop,
    AppTitleBar,
    Theme(ThemeChoice),
    Back,
    Forward,
    Parent,
    Home,
    FileSystem,
    Recent,
    TrashFolder,
    Network,
    Connect,
    Location,
    Search,
    QuickOpen,
    Bookmark,
    Shortcuts,
    About,
}

/// One row: where it lives, its name, its keys, and (for on / off options) its state.
#[derive(Clone)]
struct Row {
    cmd: Cmd,
    group: &'static str,
    label: String,
    keys: String,
    state: Option<bool>,
}

pub(super) struct QuickActions {
    query: String,
    sel: usize,
    focus: bool,
}

impl RivetApp {
    pub(super) fn toggle_actions(&mut self) {
        self.spotlight = None;
        self.actions = if self.actions.is_some() { None } else { Some(QuickActions { query: String::new(), sel: 0, focus: true }) };
    }

    /// What can be done right now (commands that don't apply here are left out).
    fn action_rows(&self) -> Vec<Row> {
        let s = &self.s;
        let in_dir = self.current_dir().is_some();
        let sel = self.tab().selected_paths();
        let in_trash = matches!(self.tab().loc, Location::Trash);
        let mut v: Vec<Row> = Vec::new();
        let key = |a: &rivet_look::keys::Action| s.keys.shown(a);
        let mut add = |cmd: Cmd, group: &'static str, label: &str, keys: String, state: Option<bool>, when: bool| {
            if when {
                v.push(Row { cmd, group, label: label.into(), keys, state });
            }
        };
        // View options first: they're what this list is mostly for.
        // Options for a hidden panel are left out, and pick-one choices (view, sort key, theme) list only the ones you can switch to.
        add(Cmd::Icons, t!("qa-group-view"), t!("qa-icon-view"), key(&keys::ICONS), None, s.view != ViewMode::Icons);
        add(Cmd::List, t!("qa-group-view"), t!("qa-list-view"), key(&keys::LIST), None, s.view != ViewMode::List);
        add(Cmd::Compact, t!("qa-group-view"), t!("qa-compact-view"), key(&keys::COMPACT), None, s.view != ViewMode::Compact);
        add(Cmd::Columns, t!("qa-group-view"), t!("qa-column-view"), key(&keys::COLUMNS), None, s.view != ViewMode::Columns);
        add(Cmd::Hidden, t!("qa-group-view"), t!("qa-show-hidden-files"), key(&keys::HIDDEN_FILES), Some(s.show_hidden), true);
        add(Cmd::Thumbnails, t!("qa-group-view"), t!("qa-picture-thumbnails"), String::new(), Some(s.show_thumbnails), true);
        add(Cmd::Sidebar, t!("qa-group-view"), t!("qa-sidebar"), key(&keys::SIDEBAR), Some(s.show_sidebar), true);
        add(Cmd::FolderTree, t!("qa-group-view"), t!("qa-folder-tree-in-the-sidebar"), String::new(), Some(s.sidebar_tree), s.show_sidebar);
        add(Cmd::Peek, t!("qa-group-view"), t!("qa-peek"), key(&keys::PEEK), Some(s.show_peek), true);
        add(Cmd::Statusbar, t!("qa-group-view"), t!("qa-status-bar"), key(&keys::STATUS_BAR), Some(s.show_statusbar), true);
        add(Cmd::Menubar, t!("qa-group-view"), t!("qa-menu-bar"), key(&keys::MENU_BAR), Some(s.show_menubar), true);
        add(Cmd::Split, t!("qa-group-view"), t!("qa-split-view"), key(&keys::SPLIT_VIEW), Some(self.split.is_some()), true);
        add(Cmd::OtherPane, t!("qa-group-view"), t!("qa-other-pane"), key(&keys::OTHER_PANE), None, self.split.is_some());
        add(Cmd::Zen, t!("qa-group-view"), t!("qa-zen-mode"), key(&keys::ZEN), Some(s.zen), true);
        add(Cmd::TerminalMode, t!("qa-group-view"), t!("qa-terminal-mode"), key(&keys::TERMINAL_MODE), Some(s.terminal), true);
        add(Cmd::Filters, t!("qa-group-view"), t!("qa-filters"), key(&keys::FILTERS), None, true);
        add(Cmd::Reload, t!("qa-group-view"), t!("qa-reload"), key(&keys::RELOAD), None, true);
        add(Cmd::ZoomIn, t!("qa-group-view"), t!("qa-zoom-in"), key(&keys::ZOOM_IN), None, true);
        add(Cmd::ZoomOut, t!("qa-group-view"), t!("qa-zoom-out"), key(&keys::ZOOM_OUT), None, true);
        add(Cmd::ZoomReset, t!("qa-group-view"), t!("qa-usual-size"), key(&keys::ZOOM_RESET), None, true);
        for (k, l) in [(SortKey::Name, t!("qa-sort-by-name")), (SortKey::Size, t!("qa-sort-by-size")), (SortKey::Type, t!("qa-sort-by-type")), (SortKey::Modified, t!("qa-sort-by-modification-date"))] {
            add(Cmd::Sort(k), t!("qa-group-sort"), l, String::new(), None, s.sort != k);
        }
        add(Cmd::Reversed, t!("qa-group-sort"), t!("qa-reversed-order"), String::new(), Some(s.sort_desc), true);
        add(Cmd::FoldersFirst, t!("qa-group-sort"), t!("qa-folders-first"), String::new(), Some(s.folders_first), true);
        add(Cmd::SidebarRight, t!("qa-group-layout"), t!("qa-sidebar-on-the-right"), String::new(), Some(s.sidebar_right), s.show_sidebar);
        add(Cmd::PeekLeft, t!("qa-group-layout"), t!("qa-peek-on-the-left"), String::new(), Some(s.peek_left), s.show_peek);
        add(Cmd::ToolbarBottom, t!("qa-group-layout"), t!("qa-toolbar-at-the-bottom"), String::new(), Some(s.toolbar_bottom), true);
        add(Cmd::StatusTop, t!("qa-group-layout"), t!("qa-status-bar-at-the-top"), String::new(), Some(s.statusbar_top), s.show_statusbar);
        add(Cmd::AppTitleBar, t!("qa-group-layout"), t!("qa-app-title-bar"), String::new(), Some(!s.decorations), true);
        add(Cmd::Theme(ThemeChoice::System), t!("qa-group-theme"), t!("qa-follow-system"), String::new(), None, s.theme != ThemeChoice::System);
        add(Cmd::Theme(ThemeChoice::Light), t!("qa-group-theme"), t!("qa-light"), String::new(), None, s.theme != ThemeChoice::Light);
        add(Cmd::Theme(ThemeChoice::Dark), t!("qa-group-theme"), t!("qa-dark"), String::new(), None, s.theme != ThemeChoice::Dark);
        add(Cmd::Preferences, t!("qa-group-rivet"), t!("qa-preferences"), key(&keys::PREFERENCES), None, true);
        add(Cmd::QuickOpen, t!("qa-group-go"), t!("qa-quick-open"), key(&keys::QUICK_OPEN), None, true);
        add(Cmd::Back, t!("qa-group-go"), t!("qa-back"), key(&keys::BACK), None, !self.tab().back.is_empty());
        add(Cmd::Forward, t!("qa-group-go"), t!("qa-forward"), key(&keys::FORWARD), None, !self.tab().forward.is_empty());
        add(Cmd::Parent, t!("qa-group-go"), t!("qa-open-parent"), key(&keys::UP), None, true);
        add(Cmd::Home, t!("qa-group-go"), t!("qa-home"), key(&keys::HOME), None, true);
        add(Cmd::FileSystem, t!("qa-group-go"), t!("qa-file-system"), String::new(), None, true);
        add(Cmd::Recent, t!("qa-group-go"), t!("qa-recent"), String::new(), None, true);
        add(Cmd::TrashFolder, t!("qa-group-go"), t!("qa-trash"), String::new(), None, true);
        if !crate::places::in_flatpak() {
            add(Cmd::Network, t!("qa-group-go"), t!("qa-network"), String::new(), None, true);
        }
        if !crate::places::in_flatpak() {
            add(Cmd::Connect, t!("qa-group-go"), t!("qa-connect-to-server"), String::new(), None, true);
        }
        add(Cmd::Location, t!("qa-group-go"), t!("qa-type-a-location"), key(&keys::LOCATION), None, true);
        add(Cmd::Search, t!("qa-group-go"), t!("qa-search-for-files"), key(&keys::SEARCH), None, true);
        add(Cmd::NewFolder, t!("qa-group-file"), t!("qa-create-new-folder"), key(&keys::NEW_FOLDER), None, in_dir);
        add(Cmd::NewDocument, t!("qa-group-file"), t!("qa-create-new-document"), key(&keys::NEW_DOCUMENT), None, in_dir);
        add(Cmd::NewWindow, t!("qa-group-file"), t!("qa-new-window"), key(&keys::NEW_WINDOW), None, true);
        add(Cmd::NewTab, t!("qa-group-file"), t!("qa-new-tab"), key(&keys::NEW_TAB), None, true);
        add(Cmd::CloseTab, t!("qa-group-file"), t!("qa-close-tab"), key(&keys::CLOSE_TAB), None, self.tabs.len() > 1);
        if !crate::places::in_flatpak() {
            add(Cmd::Terminal, t!("qa-group-file"), t!("qa-open-in-terminal"), key(&keys::OPEN_IN_TERMINAL), None, in_dir);
        }
        add(Cmd::Properties, t!("qa-group-file"), t!("qa-properties"), key(&keys::PROPERTIES), None, true);
        add(Cmd::Bookmark, t!("qa-group-file"), t!("qa-add-to-bookmarks"), key(&keys::ADD_BOOKMARK), None, in_dir);
        add(Cmd::Undo, t!("qa-group-edit"), t!("qa-undo"), key(&keys::UNDO), None, self.history.next_undo().is_some());
        add(Cmd::Redo, t!("qa-group-edit"), t!("qa-redo"), key(&keys::REDO), None, self.history.next_redo().is_some());
        add(Cmd::SelectAll, t!("qa-group-edit"), t!("qa-select-all"), key(&keys::SELECT_ALL), None, true);
        add(Cmd::CopyLocation, t!("qa-group-edit"), t!("qa-copy-location"), key(&keys::COPY_LOCATION), None, true);
        let bulk = sel.len() > 1 && s.bulk_rename;
        add(Cmd::Rename, t!("qa-group-edit"), if bulk { t!("qa-bulk-rename") } else { t!("qa-rename") }, key(&keys::RENAME), None, !in_trash && (sel.len() == 1 || bulk));
        add(Cmd::Trash, t!("qa-group-edit"), t!("qa-move-to-trash"), key(&keys::TRASH), None, !sel.is_empty() && !in_trash);
        add(Cmd::EmptyTrash, t!("qa-group-edit"), t!("qa-empty-trash"), String::new(), None, !self.trash_empty);
        add(Cmd::Shortcuts, t!("qa-group-help"), t!("qa-keyboard-shortcuts"), key(&keys::KEYBOARD_SHORTCUTS), None, true);
        add(Cmd::About, t!("qa-group-help"), t!("qa-about-rivet-files"), String::new(), None, true);
        add(Cmd::CloseWindow, t!("qa-group-file"), t!("qa-close-window"), key(&keys::CLOSE_WINDOW), None, true);
        v
    }

    fn run_action(&mut self, ctx: &egui::Context, cmd: Cmd) {
        let sel = self.tab().selected_paths();
        let dir = self.current_dir();
        let mut dirty = true;
        match cmd {
            Cmd::NewFolder => self.pending.push(Action::NewFolder),
            Cmd::NewDocument => self.pending.push(Action::NewFile(None)),
            Cmd::NewTab => self.pending.push(Action::NewTab),
            Cmd::NewWindow => self.pending.push(Action::NewWindow),
            Cmd::CloseTab => self.pending.push(Action::CloseTab(self.active)),
            Cmd::Terminal => {
                if let Some(d) = dir {
                    self.pending.push(Action::Terminal(d));
                }
            }
            Cmd::Properties => self.pending.push(Action::Properties(sel.first().cloned())),
            Cmd::CloseWindow => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Cmd::Undo => self.pending.push(Action::Undo),
            Cmd::Redo => self.pending.push(Action::Redo),
            Cmd::SelectAll => self.pending.push(Action::SelectAll),
            Cmd::CopyLocation => self.pending.push(Action::CopyLocation),
            Cmd::Rename => {
                if sel.len() > 1 {
                    self.pending.push(Action::BulkRename(sel));
                } else if let Some(p) = sel.into_iter().next() {
                    self.pending.push(Action::Rename(p));
                }
            }
            Cmd::Trash => self.pending.push(Action::Trash),
            Cmd::EmptyTrash => self.pending.push(Action::EmptyTrash),
            Cmd::Preferences => self.open_prefs(),
            Cmd::Reload => self.reload_all(),
            Cmd::Icons => self.s.view = ViewMode::Icons,
            Cmd::List => self.s.view = ViewMode::List,
            Cmd::Compact => self.s.view = ViewMode::Compact,
            Cmd::Columns => self.s.view = ViewMode::Columns,
            Cmd::Hidden => {
                self.s.show_hidden = !self.s.show_hidden;
                self.resort_all();
            }
            Cmd::Thumbnails => self.s.show_thumbnails = !self.s.show_thumbnails,
            Cmd::Sidebar => self.s.show_sidebar = !self.s.show_sidebar,
            Cmd::FolderTree => self.s.sidebar_tree = !self.s.sidebar_tree,
            Cmd::Peek => self.s.show_peek = !self.s.show_peek,
            Cmd::Statusbar => self.s.show_statusbar = !self.s.show_statusbar,
            Cmd::Menubar => self.s.show_menubar = !self.s.show_menubar,
            Cmd::OtherPane => {
                self.focus_pane(!self.split_right);
                dirty = false;
            }
            Cmd::Split => {
                self.toggle_split();
                dirty = false;
            }
            Cmd::Zen => {
                self.toggle_zen();
                dirty = false;
            }
            Cmd::TerminalMode => self.s.terminal = !self.s.terminal,
            Cmd::Filters => self.toggle_filters(),
            Cmd::ZoomIn => self.zoom(1),
            Cmd::ZoomOut => self.zoom(-1),
            Cmd::ZoomReset => self.zoom_reset(),
            Cmd::Sort(k) => {
                self.s.sort = k;
                self.resort_all();
            }
            Cmd::Reversed => {
                self.s.sort_desc = !self.s.sort_desc;
                self.resort_all();
            }
            Cmd::FoldersFirst => {
                self.s.folders_first = !self.s.folders_first;
                self.resort_all();
            }
            Cmd::SidebarRight => self.s.sidebar_right = !self.s.sidebar_right,
            Cmd::PeekLeft => self.s.peek_left = !self.s.peek_left,
            Cmd::ToolbarBottom => self.s.toolbar_bottom = !self.s.toolbar_bottom,
            Cmd::StatusTop => self.s.statusbar_top = !self.s.statusbar_top,
            Cmd::AppTitleBar => self.s.decorations = !self.s.decorations,
            Cmd::Theme(t) => self.s.theme = t,
            Cmd::Back => self.go_back(),
            Cmd::Forward => self.go_forward(),
            Cmd::Parent => self.go_up(),
            Cmd::Home => self.pending.push(Action::Navigate(Location::Dir(places::home()))),
            Cmd::FileSystem => self.pending.push(Action::Navigate(Location::Dir("/".into()))),
            Cmd::Recent => self.pending.push(Action::Navigate(Location::Recent)),
            Cmd::TrashFolder => self.pending.push(Action::Navigate(Location::Trash)),
            Cmd::Network => self.pending.push(Action::Navigate(Location::Network)),
            Cmd::Connect => self.open_connect_dialog(),
            Cmd::Location => self.start_path_editing(),
            Cmd::Search => {
                self.search_open = true;
                self.search_focus = true;
            }
            Cmd::QuickOpen => self.toggle_spotlight(),
            Cmd::Bookmark => {
                if let Some(d) = dir {
                    self.pending.push(Action::AddBookmark(d));
                }
            }
            Cmd::Shortcuts => self.open_keyboard(),
            Cmd::About => self.open_about(),
        }
        if dirty {
            self.dirty_settings = true;
        }
    }

    pub(super) fn quick_actions(&mut self, ctx: &egui::Context) {
        if self.actions.is_none() {
            // Test hook: RIVET_ACTIONS=1 (or a query) opens it on the first frame.
            if self.screenshot.is_some() && self.frames == 1
                && let Ok(q) = std::env::var("RIVET_ACTIONS") {
                    self.toggle_actions();
                    if let Some(a) = &mut self.actions {
                        a.query = if q == "1" { String::new() } else { q };
                    }
                }
            if self.actions.is_none() {
                return;
            }
        }
        let (up, down, enter, esc) = ctx.input_mut(|i| {
            (
                i.consume_key(egui::Modifiers::NONE, Key::ArrowUp),
                i.consume_key(egui::Modifiers::NONE, Key::ArrowDown),
                i.consume_key(egui::Modifiers::NONE, Key::Enter),
                i.consume_key(egui::Modifiers::NONE, Key::Escape),
            )
        });
        let mut qa = self.actions.take().unwrap();
        let q = qa.query.trim().to_string();
        let rows: Vec<Row> = if q.is_empty() {
            self.action_rows()
        } else {
            let mut scored: Vec<(i32, Row)> = self
                .action_rows()
                .into_iter()
                .filter_map(|r| {
                    let by_label = fuzzy_score(&r.label, &q);
                    // "view list", "theme dark": the group's name counts too.
                    let by_both = fuzzy_score(&format!("{} {}", r.group, r.label), &q).map(|v| v - 200);
                    by_label.max(by_both).map(|v| (v, r))
                })
                .collect();
            scored.sort_by_key(|s| std::cmp::Reverse(s.0));
            scored.into_iter().map(|(_, r)| r).collect()
        };
        let n = rows.len();
        if qa.sel >= n {
            qa.sel = 0;
        }
        if n > 0 {
            if down {
                qa.sel = (qa.sel + 1) % n;
            }
            if up {
                qa.sel = (qa.sel + n - 1) % n;
            }
        }
        let mut run: Option<Cmd> = enter.then(|| rows.get(qa.sel).map(|r| r.cmd)).flatten();
        let mut close = esc;

        let screen = ctx.content_rect();
        let w = 600f32.min(screen.width() - 40.0);
        let top = (screen.height() * 0.16).max(30.0);
        let id = Id::unique("quick-actions");
        let frame = egui::Frame::popup(&ctx.global_style()).inner_margin(egui::Margin::same(8)).corner_radius(r_lg());
        let area = egui::Modal::default_area(id).anchor(Align2::CENTER_TOP, Vec2::new(0.0, top));
        let backdrop = Color32::from_black_alpha(if ctx.global_style().visuals.dark_mode { 90 } else { 50 });
        let before = qa.query.clone();
        let r = egui::Modal::new(id).area(area).frame(frame).backdrop_color(backdrop).show(ctx, |ui| { // check-app: allow (a quick panel at the top of the window, not a dialog)
            ui.set_width(w);
            let v = ui.visuals().clone();
            self.palette_field(ui, ctx, &mut qa.query, &mut qa.focus, t!("qa-hint"));
            if !rows.is_empty() {
                ui.add_space(4.0);
                let (sep, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
                ui.painter().hline(sep.x_range(), sep.center().y, Stroke::new(1.0, v.widgets.noninteractive.bg_stroke.color));
                ui.add_space(4.0);
            }
            let row_h = 34.0;
            egui::ScrollArea::vertical().max_height(row_h * 11.0).auto_shrink([false, true]).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                for (i, row) in rows.iter().enumerate() {
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), row_h), Sense::click());
                    let resp = resp.role(Role::ListBoxOption, format!("{}: {}", row.group, row.label)).selected(i == qa.sel);
                    let resp = if row.keys.is_empty() { resp } else { resp.described(row.keys.to_string()) };
                    let resp = match row.state {
                        Some(on) => resp.toggled(on),
                        None => resp,
                    };
                    if resp.hovered() && ui.input(|i| i.pointer.delta() != Vec2::ZERO) {
                        qa.sel = i;
                    }
                    if i == qa.sel {
                        let (fill, stroke) = super::selected_tile(&v, v.window_fill);
                        ui.painter().rect_filled(rect, r_sm(), fill);
                        ui.painter().rect_stroke(rect, r_sm(), stroke, StrokeKind::Inside);
                        if up || down {
                            ui.scroll_to_rect(rect, None);
                        }
                    }
                    let cy = rect.center().y;
                    let chosen = i == qa.sel;
                    let (fg, weak) = if chosen { (rivet_look::theme::selected_text(&v, v.strong_text_color()), rivet_look::theme::selected_weak(&v, v.weak_text_color())) } else { (v.strong_text_color(), v.weak_text_color()) };
                    // On / off options show a check box like the menus do.
                    if let Some(on) = row.state {
                        let b = Rect::from_center_size(Pos2::new(rect.left() + 18.0, cy), Vec2::splat(14.0));
                        if on {
                            // On Aged Beige's chosen row (the accent itself) the box turns over.
                            let (fill, tick) = if chosen && rivet_look::theme::beige_drawn() { (fg, v.selection.bg_fill) } else { (v.selection.bg_fill, v.selection.stroke.color) };
                            ui.painter().rect_filled(b, rivet_look::theme::r_xs(), fill);
                            let c = b.center();
                            let s = Stroke::new(1.6, tick);
                            ui.painter().line_segment([c + Vec2::new(-3.5, 0.0), c + Vec2::new(-1.0, 2.8)], s);
                            ui.painter().line_segment([c + Vec2::new(-1.0, 2.8), c + Vec2::new(3.8, -2.8)], s);
                        } else {
                            ui.painter().rect_stroke(b, rivet_look::theme::r_xs(), Stroke::new(1.2, weak), StrokeKind::Inside);
                        }
                    }
                    let x = rect.left() + 36.0;
                    let g = ui.painter().layout_no_wrap(format!("{}  ", row.group), crate::fonts::ui_font(12.5), weak);
                    let gw = g.size().x;
                    ui.painter().galley(Pos2::new(x, cy - g.size().y / 2.0), g, weak);
                    let g = ui.painter().layout_no_wrap(row.label.clone(), crate::fonts::ui_font(14.0), fg);
                    ui.painter().galley(Pos2::new(x + gw.max(52.0), cy - g.size().y / 2.0), g, fg);
                    if !row.keys.is_empty() {
                        let g = ui.painter().layout_no_wrap(row.keys.to_string(), crate::fonts::ui_font(12.0), weak);
                        let kr = Rect::from_min_size(Pos2::new(rect.right() - 12.0 - g.size().x - 12.0, cy - 10.0), Vec2::new(g.size().x + 12.0, 20.0));
                        ui.painter().rect_stroke(kr, rivet_look::theme::r_sm(), Stroke::new(1.0, v.widgets.noninteractive.bg_stroke.color), StrokeKind::Inside);
                        ui.painter().galley(Pos2::new(kr.left() + 6.0, cy - g.size().y / 2.0), g, weak);
                    }
                    if resp.clicked() {
                        run = Some(row.cmd);
                    }
                }
            });
            if rows.is_empty() {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new(t!("qa-none")).color(v.weak_text_color()));
                });
                ui.add_space(4.0);
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add_space(6.0);
                ui.label(egui::RichText::new(t!("qa-footer")).size(11.5 * rivet_look::fonts::scale()).color(v.weak_text_color()));
            });
        });
        if qa.query != before {
            qa.sel = 0;
        }
        if r.backdrop_response.clicked() {
            close = true;
        }
        if let Some(cmd) = run {
            // On / off options keep the list open so several can be flipped in a row;
            // everything else closes it.
            let keep = rows.iter().find(|r| r.cmd == cmd).is_some_and(|r| r.state.is_some() && !matches!(cmd, Cmd::Zen));
            if !keep {
                close = true;
            }
            if !close {
                self.actions = Some(qa);
            }
            self.run_action(ctx, cmd);
            return;
        }
        if !close {
            self.actions = Some(qa);
        }
    }
}
