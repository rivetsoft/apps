//! Title bar (when decorations are off), menus, toolbar, tabs, status bar and sidebar.

use eframe::egui::{self, Align2, Color32, Id, Key, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use super::{r_md, accent_color, paint_tex, Action, DragFiles, RivetApp};
use crate::keys;
use rivet_i18n::t;
use crate::model::{self, Location};
use crate::places;
use rivet_look::a11y::{Access, Role};
use crate::settings::{SortKey, ToolItem, ViewMode};

/// Extra side padding for the top-level menu bar items.
const MENU_EXTRA_PAD: f32 = 3.0;
/// Left/right padding of the toolbar, shared by the status bar so the two line up.
pub(super) const TOOLBAR_SIDE_PAD: i8 = rivet_look::toolbar::SIDE_PAD;

impl RivetApp {
    pub(super) fn window_resize_edges(&mut self, ctx: &egui::Context) {
        use egui::{CursorIcon, ResizeDirection as RD};
        if ctx.input(|i| i.viewport().maximized.unwrap_or(false)) {
            return;
        }
        let screen = ctx.content_rect();
        let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else { return };
        let m = 5.0;
        let l = pos.x < screen.left() + m;
        let r = pos.x > screen.right() - m;
        let t = pos.y < screen.top() + m;
        let b = pos.y > screen.bottom() - m;
        let dir = match (l, r, t, b) {
            (true, _, true, _) => Some((RD::NorthWest, CursorIcon::ResizeNorthWest)),
            (_, true, true, _) => Some((RD::NorthEast, CursorIcon::ResizeNorthEast)),
            (true, _, _, true) => Some((RD::SouthWest, CursorIcon::ResizeSouthWest)),
            (_, true, _, true) => Some((RD::SouthEast, CursorIcon::ResizeSouthEast)),
            (true, ..) => Some((RD::West, CursorIcon::ResizeWest)),
            (_, true, ..) => Some((RD::East, CursorIcon::ResizeEast)),
            (_, _, true, _) => Some((RD::North, CursorIcon::ResizeNorth)),
            (_, _, _, true) => Some((RD::South, CursorIcon::ResizeSouth)),
            _ => None,
        };
        if let Some((d, c)) = dir {
            ctx.set_cursor_icon(c);
            if ctx.input(|i| i.pointer.primary_pressed()) {
                ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(d));
            }
        }
    }

    // -------------------------------------------------------------- menu bar / title bar

    /// A menu toggle: an ordinary menu item (so its shortcut lines up with the others)
    /// with a check box drawn in front of the label.
    pub(super) fn menu_toggle(ui: &mut egui::Ui, value: &mut bool, label: &str, shortcut: &str) -> bool {
        let hit = rivet_menu::check_row(ui, *value, label, shortcut);
        if hit {
            *value = !*value;
        }
        hit
    }

    /// A tooltip with the action's key now: "Search (Ctrl+F)", or "Search" with none.
    pub(super) fn tip(&self, words: &str, a: &rivet_look::keys::Action) -> String {
        match self.s.keys.shown(a) {
            k if k.is_empty() => words.to_string(),
            k => format!("{words} ({k})"),
        }
    }

    pub(super) fn header(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let csd = !self.s.decorations;
        // With the menus on the panel (Rivet Shell's app menu), the window leaves its bar out.
        let show_menu = self.s.show_menubar && !self.s.zen && !self.appmenu.shown();
        if !show_menu && !csd {
            return;
        }
        let fill = ctx.global_style().visuals.panel_fill;
        // With its own title bar, the row is as tall as every Rivet title bar, and the buttons
        // go to its edge.
        let decor = rivet_look::decor::current();
        let margin = if csd {
            let y = ((decor.points() - 24.0) / 2.0) as i8;
            let left = decor.side == rivet_look::decor::Side::Left;
            egui::Margin { left: if left { 0 } else { 6 }, right: if left { 6 } else { 0 }, top: y, bottom: y }
        } else {
            egui::Margin::symmetric(6, 2)
        };
        egui::Panel::top("menubar").show_separator_line(false)
            .frame(egui::Frame::NONE.fill(fill).inner_margin(margin))
            .show(ui, |ui| {
                // Under the row, what every Rivet title bar has under its name and buttons: Aged
                // Beige's band, Glass's sheen, Retro's rule.
                let under = csd.then(|| {
                    let inner = ui.max_rect();
                    let r = Rect::from_min_size(inner.min - Vec2::new(margin.left as f32, margin.top as f32), Vec2::new(inner.width() + (margin.left + margin.right) as f32, decor.points()));
                    let active = ctx.input(|i| i.viewport().focused.unwrap_or(true));
                    rivet_look::decor::paint_backdrop(&ctx.layer_painter(ui.layer_id()).with_clip_rect(r), r, &decor, active, fill, false)
                });
                let band_ink = under.and_then(|u| u.1);
                if band_ink.is_some() {
                    ui.visuals_mut().override_text_color = band_ink;
                }
                let under = under.unwrap_or((fill, None));
                ui.horizontal(|ui| {
                    if csd {
                        ui.set_min_height(24.0);
                    }
                    // The window's buttons sit where every Rivet title bar has them (rivet-look's decor).
                    let left = csd && rivet_look::decor::current().side == rivet_look::decor::Side::Left;
                    if left {
                        self.window_buttons(ui, under);
                    }
                    if csd
                        && rivet_look::decor::current().icon
                        && let Some(t) = self.app_icon_texture(ctx) {
                            ui.add(egui::Image::from_texture(&t).fit_to_exact_size(Vec2::splat(18.0)));
                        }
                    if show_menu {
                        if csd {
                            // The menu bar takes all the width it is given, so give it just enough.
                            let font = egui::TextStyle::Button.resolve(ui.style());
                            let pad = (ui.spacing().button_padding.x + MENU_EXTRA_PAD) * 2.0 + ui.spacing().item_spacing.x;
                            let w: f32 = [t!("menu-file"), t!("menu-edit"), t!("menu-view"), t!("menu-go"), t!("menu-bookmarks"), t!("menu-help")]
                                .iter()
                                .map(|l| ui.painter().layout_no_wrap(l.to_string(), font.clone(), Color32::WHITE).size().x + pad)
                                .sum::<f32>()
                                + 8.0;
                            ui.allocate_ui_with_layout(Vec2::new(w, 24.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                ui.set_max_width(w);
                                egui::MenuBar::new().ui(ui, |ui| self.menus(&mut rivet_menu::Menus::draw(ui), ctx));
                            });
                        } else {
                            egui::MenuBar::new().ui(ui, |ui| self.menus(&mut rivet_menu::Menus::draw(ui), ctx));
                        }
                    }
                    if csd {
                        // The remaining space is the drag handle, with the title centred.
                        let btn_w = if left { 0.0 } else { buttons_width() + ui.spacing().item_spacing.x };
                        let avail = ui.available_width() - btn_w;
                        let (rect, resp) = ui.allocate_exact_size(Vec2::new(avail.max(10.0), 24.0), Sense::CLICK | Sense::DRAG);
                        let resp = resp.role(Role::TitleBar, self.last_title.as_str());
                        let full = ui.max_rect();
                        ui.painter().with_clip_rect(rect).text(
                            Pos2::new(full.center().x.max(rect.left() + 80.0), rect.center().y),
                            Align2::CENTER_CENTER,
                            &self.last_title,
                            crate::fonts::ui_font(13.5),
                            band_ink.unwrap_or(ui.visuals().strong_text_color()),
                        );
                        if resp.drag_started_by(egui::PointerButton::Primary) {
                            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                        }
                        if resp.double_clicked() {
                            let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!max));
                        }
                        if !left {
                            self.window_buttons(ui, under);
                        }
                    }
                });
            });
    }

    /// The window's own buttons, drawn and placed as every Rivet title bar's (rivet-look's decor),
    /// on what `paint_backdrop` gave: the color under them, and the band's ink in Aged Beige.
    fn window_buttons(&mut self, ui: &mut egui::Ui, (under, ink): (Color32, Option<Color32>)) {
        use rivet_look::decor::{self, Button};
        let bar = decor::current();
        let (row, _) = ui.allocate_exact_size(Vec2::new(buttons_width(), 24.0), Sense::hover());
        let rect = Rect::from_center_size(row.center(), Vec2::new(row.width(), bar.points()));
        let ctx = ui.ctx().clone();
        let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        let active = ctx.input(|i| i.viewport().focused.unwrap_or(true));
        let places = decor::layout(rect, &bar, Button::Minimize);
        let pointer = ctx.input(|i| i.pointer.hover_pos());
        let hover = pointer.and_then(|p| places.iter().find(|(_, r)| r.expand(2.0).contains(p)).map(|(b, _)| *b));
        let over = pointer.is_some_and(|p| rect.expand(4.0).contains(p));
        let pressed = ctx.input(|i| i.pointer.primary_down());
        let state = decor::State { title: "", active, hover, over_buttons: over, pressed, maximized: max, floating: false, icon: None, minimize_is: Button::Minimize, fill: None, ink };
        decor::paint_buttons(ui.painter(), rect, &bar, &state, under);
        for (b, r) in places {
            let resp = ui.interact(r, ui.scope_id().with(("window-button", b as u8)), Sense::click()).role(Role::Button, decor::button_label(b, max, false));
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                match b {
                    Button::Minimize | Button::Float => ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true)),
                    Button::Maximize => ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!max)),
                    Button::Close => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                }
            }
        }
    }

    /// The menus, written once: drawn as the menu bar, or shown on the panel by Rivet Shell's
    /// app menu (rivet-menu).
    pub(super) fn menus(&mut self, m: &mut rivet_menu::Menus, ctx: &egui::Context) {
        let in_dir = self.current_dir();
        // The selection is gathered inside each menu, only while it's open: with a large folder
        // selected, gathering it every frame would cost more than the whole frame.
        let in_trash = matches!(self.tab().loc, Location::Trash);
        // A slightly wider hover area for File, Edit, View… (their menus set their own spacing).
        if let Some(ui) = m.ui() {
            ui.spacing_mut().button_padding.x += MENU_EXTRA_PAD;
        }
        m.menu(t!("menu-file"), |m| {
            if m.action(&self.s.keys, &keys::NEW_FOLDER, in_dir.is_some()) {
                self.pending.push(Action::NewFolder);
            }
            if m.action(&self.s.keys, &keys::NEW_DOCUMENT, in_dir.is_some()) {
                self.pending.push(Action::NewFile(None));
            }
            m.separator();
            if m.action(&self.s.keys, &keys::NEW_WINDOW, true) {
                self.pending.push(Action::NewWindow);
            }
            if m.action(&self.s.keys, &keys::NEW_TAB, true) {
                self.pending.push(Action::NewTab);
            }
            if !places::in_flatpak()
                && m.action(&self.s.keys, &keys::OPEN_IN_TERMINAL, in_dir.is_some())
                && let Some(d) = in_dir.clone()
            {
                self.pending.push(Action::Terminal(d));
            }
            m.separator();
            if m.action(&self.s.keys, &keys::PROPERTIES, true) {
                let first = self.tab().selected_entries().first().map(|e| e.path.clone());
                self.pending.push(Action::Properties(first));
            }
            if in_trash && m.item(t!("menu-empty-trash"), "", true) {
                self.pending.push(Action::EmptyTrash);
            }
            m.separator();
            if m.action(&self.s.keys, &keys::CLOSE_TAB, true) {
                self.pending.push(Action::CloseTab(self.active));
            }
            if m.action(&self.s.keys, &keys::CLOSE_WINDOW, true) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
        m.menu(t!("menu-edit"), |m| {
            let sel = self.tab().selected_paths();
            let has = !sel.is_empty();
            let undo_label = self.history.next_undo().map(|s| t!("menu-undo-what", what = s.describe())).unwrap_or_else(|| keys::UNDO.words().into());
            let redo_label = self.history.next_redo().map(|s| t!("menu-redo-what", what = s.describe())).unwrap_or_else(|| keys::REDO.words().into());
            if m.item(&undo_label, &self.s.keys.shown(&keys::UNDO), self.history.next_undo().is_some()) {
                self.pending.push(Action::Undo);
            }
            if m.item(&redo_label, &self.s.keys.shown(&keys::REDO), self.history.next_redo().is_some()) {
                self.pending.push(Action::Redo);
            }
            m.separator();
            if m.item(t!("menu-cut"), "Ctrl+X", has && !in_trash) {
                self.pending.push(Action::Cut);
            }
            if m.item(t!("menu-copy"), "Ctrl+C", has && !in_trash) {
                self.pending.push(Action::Copy);
            }
            if m.item(t!("menu-paste"), "Ctrl+V", (self.clipboard.is_some() || crate::wlclip::others_have_files()) && in_dir.is_some()) {
                self.pending.push(Action::Paste(None));
            }
            m.separator();
            if m.action(&self.s.keys, &keys::SELECT_ALL, true) {
                self.pending.push(Action::SelectAll);
            }
            if m.action(&self.s.keys, &keys::COPY_LOCATION, true) {
                self.pending.push(Action::CopyLocation);
            }
            m.separator();
            if sel.len() > 1 && self.s.bulk_rename {
                if m.item(t!("menu-bulk-rename"), &self.s.keys.shown(&keys::RENAME), !in_trash) {
                    self.pending.push(Action::BulkRename(sel.clone()));
                }
            } else if m.action(&self.s.keys, &keys::RENAME, sel.len() == 1 && !in_trash) {
                self.pending.push(Action::Rename(sel[0].clone()));
            }
            if in_trash {
                if m.item(t!("menu-restore"), "", has) {
                    self.pending.push(Action::Restore);
                }
            } else if m.action(&self.s.keys, &keys::TRASH, has) {
                self.pending.push(Action::Trash);
            }
            if m.action(&self.s.keys, &keys::DELETE, has) {
                self.pending.push(Action::Delete);
            }
            m.separator();
            if m.action(&self.s.keys, &keys::PREFERENCES, true) {
                self.open_prefs();
            }
        });
        m.menu(t!("menu-view"), |m| {
            if m.action(&self.s.keys, &keys::RELOAD, true) {
                self.reload_all();
            }
            m.separator();
            for (v, a) in [(ViewMode::Icons, keys::ICONS), (ViewMode::List, keys::LIST), (ViewMode::Compact, keys::COMPACT), (ViewMode::Columns, keys::COLUMNS)] {
                if m.radio(a.words(), &self.s.keys.shown(&a), self.s.view == v) {
                    self.s.view = v;
                    self.dirty_settings = true;
                }
            }
            m.separator();
            if m.action_check(&self.s.keys, &keys::HIDDEN_FILES, self.s.show_hidden) {
                self.s.show_hidden = !self.s.show_hidden;
                self.resort_all();
            }
            // The on / off items, together.
            let mut c = false;
            let shown = |a: &rivet_look::keys::Action| self.s.keys.shown(a);
            let rows = [(t!("menu-thumbnails"), String::new()), (keys::SIDEBAR.words(), shown(&keys::SIDEBAR)), (keys::PEEK.words(), shown(&keys::PEEK)), (keys::STATUS_BAR.words(), shown(&keys::STATUS_BAR))];
            for (on, (label, key)) in [&mut self.s.show_thumbnails, &mut self.s.show_sidebar, &mut self.s.show_peek, &mut self.s.show_statusbar].into_iter().zip(rows) {
                if m.check(label, &key, *on) {
                    *on = !*on;
                    c = true;
                }
            }
            // The menu bar can't be turned back on from a hidden one, so only the window's own has it.
            if !m.recording() && m.action_check(&self.s.keys, &keys::MENU_BAR, self.s.show_menubar) {
                self.s.show_menubar = !self.s.show_menubar;
                c = true;
            }
            if c {
                self.dirty_settings = true;
            }
            if m.action_check(&self.s.keys, &keys::SPLIT_VIEW, self.split.is_some()) {
                self.toggle_split();
            }
            if self.split.is_some() && m.action(&self.s.keys, &keys::OTHER_PANE, true) {
                self.focus_pane(!self.split_right);
            }
            if m.action_check(&self.s.keys, &keys::ZEN, self.s.zen) {
                self.toggle_zen();
            }
            if m.action_check(&self.s.keys, &keys::TERMINAL_MODE, self.s.terminal) {
                self.s.terminal = !self.s.terminal;
                self.dirty_settings = true;
            }
            m.separator();
            if m.action(&self.s.keys, &keys::FILTERS, true) {
                self.toggle_filters();
            }
            if m.action(&self.s.keys, &keys::QUICK_OPEN, true) {
                self.toggle_spotlight();
            }
            if m.action(&self.s.keys, &keys::QUICK_ACTIONS, true) {
                self.toggle_actions();
            }
            m.separator();
            m.menu(t!("menu-sort"), |m| {
                let mut resort = false;
                for (k, l) in [(SortKey::Name, t!("sort-by-name")), (SortKey::Size, t!("sort-by-size")), (SortKey::Type, t!("sort-by-type")), (SortKey::Modified, t!("sort-by-modified"))] {
                    if m.radio(l, "", self.s.sort == k) {
                        self.s.sort = k;
                        resort = true;
                    }
                }
                m.separator();
                if m.check(t!("sort-reversed"), "", self.s.sort_desc) {
                    self.s.sort_desc = !self.s.sort_desc;
                    resort = true;
                }
                if m.check(t!("sort-folders-first"), "", self.s.folders_first) {
                    self.s.folders_first = !self.s.folders_first;
                    resort = true;
                }
                if resort {
                    self.resort_all();
                }
            });
            m.separator();
            if m.action(&self.s.keys, &keys::ZOOM_IN, true) {
                self.zoom(1);
            }
            if m.action(&self.s.keys, &keys::ZOOM_OUT, true) {
                self.zoom(-1);
            }
            if m.action(&self.s.keys, &keys::ZOOM_RESET, true) {
                self.zoom_reset();
            }
        });
        m.menu(t!("menu-go"), |m| {
            if m.action(&self.s.keys, &keys::BACK, !self.tab().back.is_empty()) {
                self.go_back();
            }
            if m.action(&self.s.keys, &keys::FORWARD, !self.tab().forward.is_empty()) {
                self.go_forward();
            }
            if m.action(&self.s.keys, &keys::UP, true) {
                self.go_up();
            }
            m.separator();
            if m.action(&self.s.keys, &keys::HOME, true) {
                self.pending.push(Action::Navigate(Location::Dir(places::home())));
            }
            if m.item(t!("place-file-system"), "", true) {
                self.pending.push(Action::Navigate(Location::Dir("/".into())));
            }
            if m.item(t!("place-recent"), "", true) {
                self.pending.push(Action::Navigate(Location::Recent));
            }
            if m.item(t!("place-trash"), "", true) {
                self.pending.push(Action::Navigate(Location::Trash));
            }
            if !places::in_flatpak() && m.item(t!("place-network"), "", true) {
                self.pending.push(Action::Navigate(Location::Network));
            }
            if !places::in_flatpak() && m.item(t!("menu-connect-to-server"), "", true) {
                self.open_connect_dialog();
            }
            m.separator();
            if m.action(&self.s.keys, &keys::LOCATION, true) {
                self.edit_location();
            }
            if m.action(&self.s.keys, &keys::SEARCH, true) {
                self.search_open = true;
                self.search_focus = true;
            }
        });
        m.menu(t!("menu-bookmarks"), |m| {
            if m.action(&self.s.keys, &keys::ADD_BOOKMARK, in_dir.is_some())
                && let Some(d) = in_dir.clone() {
                    self.pending.push(Action::AddBookmark(d));
                }
            if !self.bookmarks.is_empty() {
                m.separator();
            }
            for b in self.bookmarks.clone() {
                if m.item(&b.label, "", true) {
                    self.pending.push(Action::Navigate(Location::Dir(b.path.clone())));
                }
            }
        });
        m.menu(t!("menu-help"), |m| {
            if m.action(&self.s.keys, &keys::KEYBOARD_SHORTCUTS, true) {
                self.open_keyboard();
            }
            m.separator();
            if m.item(t!("menu-about"), "", true) {
                self.open_about();
            }
        });
    }

    pub(super) fn sort_menu(&mut self, ui: &mut egui::Ui) {
        for (k, l) in [(SortKey::Name, t!("sort-by-name")), (SortKey::Size, t!("sort-by-size")), (SortKey::Type, t!("sort-by-type")), (SortKey::Modified, t!("sort-by-modified"))] {
            if ui.radio(self.s.sort == k, l).clicked() {
                self.s.sort = k;
                self.resort_all();
            }
        }
        ui.separator();
        let a = ui.checkbox(&mut self.s.sort_desc, t!("sort-reversed")).changed();
        let b = ui.checkbox(&mut self.s.folders_first, t!("sort-folders-first")).changed();
        if a || b {
            self.resort_all();
        }
    }

    // -------------------------------------------------------------- toolbar

    #[allow(clippy::too_many_arguments)]
    pub(super) fn tool_button(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, icons: &[&str], fallback: &str, tip: &str, enabled: bool, selected: bool) -> bool {
        self.tool_button_resp(ui, ctx, icons, fallback, tip, enabled, selected).clicked()
    }

    /// [`Self::tool_button`], returning the whole response (to draw on it).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn tool_button_resp(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, icons: &[&str], fallback: &str, tip: &str, enabled: bool, selected: bool) -> egui::Response {
        let tex = self.icon(ctx, icons, 16.0);
        let flat = self.toolbar_drawing || self.flat_buttons;
        let size = if self.toolbar_drawing { rivet_look::toolbar::BUTTON } else { rivet_look::toolbar::SMALL_BUTTON };
        // Without the icon theme's icon: Rivet's painted glyph for it, else the fallback text.
        let icon = match (tex.as_ref(), painted_stand_in(fallback)) {
            (Some(t), _) => rivet_look::toolbar::Icon::Texture(t),
            (None, Some(g)) => rivet_look::toolbar::Icon::Glyph(g),
            (None, None) => rivet_look::toolbar::Icon::None,
        };
        rivet_look::toolbar::icon_button(ui, icon, fallback, tip, enabled, selected, flat, size)
    }

    /// Draw one configurable toolbar item.
    fn toolbar_item(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, item: ToolItem) {
        use ToolItem::*;
        if item == Separator {
            ui.add_space(rivet_look::toolbar::GROUP_GAP);
            return;
        }
        if item == Menu {
            // With the menus on the panel, no hamburger either.
            if (!self.s.show_menubar || self.s.zen) && !self.appmenu.shown() {
                self.hamburger_menu(ui, ctx);
            }
            return;
        }
        let (icons, fb) = item.icons();
        let (enabled, selected, tip): (bool, bool, String) = match item {
            Back => (!self.tab().back.is_empty(), false, t!("tip-back").into()),
            Forward => (!self.tab().forward.is_empty(), false, t!("tip-forward").into()),
            Up => (true, false, t!("tip-up").into()),
            EditLocation => (true, self.path_editing, self.tip(t!("tip-type-location"), &keys::LOCATION)),
            Search => (true, self.search_open, self.tip(t!("tip-search"), &keys::SEARCH)),
            ViewIcons => (true, self.s.view == ViewMode::Icons, t!("tip-icon-view").into()),
            ViewList => (true, self.s.view == ViewMode::List, t!("tip-list-view").into()),
            ViewCompact => (true, self.s.view == ViewMode::Compact, t!("tip-compact-view").into()),
            ViewColumns => (true, self.s.view == ViewMode::Columns, t!("tip-column-view").into()),
            NewFolder | Terminal | Bookmark => (self.current_dir().is_some(), false, item.label().into()),
            ShowHidden => (true, self.s.show_hidden, self.tip(t!("tip-show-hidden"), &keys::HIDDEN_FILES)),
            Sidebar => (true, self.s.show_sidebar, self.tip(t!("tip-sidebar"), &keys::SIDEBAR)),
            Peek => (true, self.s.show_peek, self.tip(t!("tip-peek"), &keys::PEEK)),
            Filters => (true, self.filters_open, self.tip(t!("tip-filters"), &keys::FILTERS)),
            Trash => (true, self.tab().loc == Location::Trash, t!("place-trash").into()),
            _ => (true, false, item.label().into()),
        };
        let resp = self.tool_button_resp(ui, ctx, icons, fb, &tip, enabled, selected);
        let resp = if matches!(item, EditLocation | Search | ViewIcons | ViewList | ViewCompact | ViewColumns | ShowHidden | Sidebar | Peek | Filters) { resp.toggled(selected) } else { resp };
        if item == Filters {
            let fg = ui.visuals().text_color();
            super::filterview::paint_funnel(ui.painter(), resp.rect.center(), 15.0, fg);
        }
        if !resp.clicked() {
            return;
        }
        match item {
            Back => self.go_back(),
            Forward => self.go_forward(),
            Up => self.go_up(),
            Reload => self.reload_all(),
            Home => self.pending.push(Action::Navigate(Location::Dir(places::home()))),
            Computer => self.pending.push(Action::Navigate(Location::Dir("/".into()))),
            EditLocation => {
                self.path_editing = !self.path_editing;
                if self.path_editing {
                    self.path_focus = true;
                    self.path_text = self.current_dir().map(|d| d.display().to_string()).unwrap_or_default();
                }
            }
            Search => {
                self.search_open = !self.search_open;
                self.search_focus = self.search_open;
                if !self.search_open {
                    self.tab_mut().filter.clear();
                    self.tabs[self.active].resort(&self.mime, &self.s);
                }
            }
            ViewIcons | ViewList | ViewCompact | ViewColumns => {
                self.s.view = match item {
                    ViewIcons => ViewMode::Icons,
                    ViewList => ViewMode::List,
                    ViewColumns => ViewMode::Columns,
                    _ => ViewMode::Compact,
                };
                self.dirty_settings = true;
            }
            NewFolder => self.pending.push(Action::NewFolder),
            NewTab => self.pending.push(Action::NewTab),
            Terminal => {
                if let Some(d) = self.current_dir() {
                    self.pending.push(Action::Terminal(d));
                }
            }
            ShowHidden => {
                self.s.show_hidden = !self.s.show_hidden;
                self.resort_all();
            }
            Trash => self.pending.push(Action::Navigate(Location::Trash)),
            Properties => {
                let sel = self.tab().selected_paths();
                self.pending.push(Action::Properties(sel.first().cloned()));
            }
            Bookmark => {
                if let Some(d) = self.current_dir() {
                    self.pending.push(Action::AddBookmark(d));
                }
            }
            Sidebar => {
                self.s.show_sidebar = !self.s.show_sidebar;
                self.dirty_settings = true;
            }
            Peek => {
                self.s.show_peek = !self.s.show_peek;
                self.dirty_settings = true;
            }
            Filters => self.toggle_filters(),
            PathBar | Separator | FlexSpace | Menu => {}
        }
    }

    /// With the menu bar hidden, its menus live behind this hamburger button.
    fn hamburger_menu(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let key = self.s.keys.shown(&keys::MENU_BAR);
        let tip = if key.is_empty() { t!("tip-menu").to_string() } else { t!("tip-menu-key", key = key.as_str()) };
        rivet_menu::hamburger(ui, &tip, |m| {
            if self.s.zen {
                if m.item(t!("menu-leave-zen"), &self.s.keys.shown(&keys::ZEN), true) {
                    self.toggle_zen();
                }
            } else if m.item(t!("menu-show-menu-bar"), &key, true) {
                self.s.show_menubar = true;
                self.dirty_settings = true;
            }
            m.separator();
            self.menus(m, ctx);
        });
    }

    pub(super) fn toolbar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let fill = ctx.global_style().visuals.panel_fill;
        let panel = if self.s.toolbar_bottom { egui::Panel::bottom("toolbar") } else { egui::Panel::top("toolbar") };
        panel.show_separator_line(false)
            .frame(rivet_look::toolbar::frame(fill))
            .show(ui, |ui| self.toolbar_contents(ui, ctx));
    }

    /// The toolbar's buttons and location bar (also drawn by Zen mode's slide-in toolbar).
    pub(super) fn toolbar_contents(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        self.toolbar_drawing = true;
        let mut layout = self.s.toolbar.clone();
        if self.s.zen && !layout.contains(&ToolItem::Menu) {
            layout.insert(0, ToolItem::Menu);
        }
        // The settings are shared with an install outside the Flatpak, so the layout keeps it.
        if places::in_flatpak() {
            layout.retain(|t| *t != ToolItem::Terminal);
        }
        // Right-click on empty toolbar space to customize it.
        let bg = ui.interact(ui.max_rect(), Id::unique("toolbar-bg"), Sense::CLICK).role(Role::Toolbar, t!("a11y-toolbar"));
        rivet_menu::context(&bg, |menu| if let Some(ui) = menu.ui() {
            if ui.button(t!("menu-customize-toolbar")).clicked() {
                self.open_prefs();
            }
            if ui.button(t!("menu-reset-toolbar")).clicked() {
                self.s.toolbar = ToolItem::default_layout();
                self.dirty_settings = true;
            }
        });
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = rivet_look::toolbar::SPACING;
            let menubar = (self.s.show_menubar && !self.s.zen) || self.appmenu.shown();
            let width = |t: ToolItem| if t == ToolItem::Menu && menubar { 0.0 } else { t.width() };
            // The location bar is flexible too: it shares the free width with the flexible spaces.
            let flex = |t: ToolItem| matches!(t, ToolItem::PathBar | ToolItem::FlexSpace);
            rivet_look::toolbar::flex_row(ui, &layout, flex, width, 14.0, |ui, item, w| match item {
                ToolItem::FlexSpace => ui.add_space(w),
                ToolItem::PathBar => self.location_bar(ui, ctx, w),
                _ => self.toolbar_item(ui, ctx, item),
            });
        });
        self.toolbar_drawing = false;
    }

    /// The location bar, `w` wide with the gap before it.
    fn location_bar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, w: f32) {
        ui.add_space(8.0);
        let path_w = (w - 8.0).max(80.0);
        // The location bar sits on its own raised surface; terminal mode makes it a plain box.
        let v = ui.visuals();
        let surface = rivet_look::toolbar::location_frame(v, self.s.terminal.then(|| super::tui_line(v)));
        // Glass draws the bar as a well, so it wears the well's focus ring while the path is typed.
        let ring = self.path_editing && !self.search_open && !self.s.terminal && rivet_look::theme::glass_drawn();
        ui.allocate_ui_with_layout(Vec2::new(path_w, 32.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            let bar = surface.show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.set_min_height(24.0);
                if self.search_open {
                    self.search_bar(ui, ctx);
                } else if self.path_editing {
                    self.location_entry(ui);
                } else {
                    self.breadcrumbs(ui, ctx);
                }
            });
            if ring {
                let v = ui.visuals();
                ui.painter().extend(rivet_look::glass::well_shapes(v, bar.response.rect, super::r_md(), Some(Color32::TRANSPARENT), false, true));
            }
        });
    }

    pub(super) fn start_path_editing(&mut self) {
        self.path_editing = true;
        self.path_focus = true;
        self.path_text = self.current_dir().map(|d| d.display().to_string()).unwrap_or_default();
    }

    fn location_entry(&mut self, ui: &mut egui::Ui) {
        // Folder suggestions for the part after the last "/", fuzzy-matched.
        // Tab (or Enter) takes the highlighted one; Enter also goes there.
        let enter_down = ui.input(|i| i.key_pressed(Key::Enter));
        let mut cache = self.path_suggest.take();
        let edit = egui::TextEdit::singleline(&mut self.path_text)
            .frame(egui::Frame::NONE)
            .align(egui::Align2::LEFT_CENTER)
            .min_size(Vec2::new(0.0, 26.0))
            .desired_width(f32::INFINITY)
            .hint_text(t!("location-hint"));
        let out = egui::CompletionPopup::new(ui.make_persistent_id("location-entry"))
            .word_boundary(|c| c == '/')
            .align(egui::RectAlign::BOTTOM_START)
            .max_height(280.0)
            .show(ui, edit, |q| {
                let prefix: String = q.text.chars().take(q.word_range.start.0).collect();
                folder_suggestions(&prefix, q.word, &mut cache)
            });
        self.path_suggest = cache;
        let resp = out.text_edit.response.response.clone();
        let accepted_with_enter = out.accepted.is_some() && enter_down;
        if std::mem::take(&mut self.path_caret_end) {
            resp.request_focus();
        }
        if out.accepted.is_some() {
            // Put the cursor at the end so the next folder level can be typed straight away.
            if let Some(mut st) = egui::TextEdit::load_state(ui.ctx(), resp.id) {
                let n = self.path_text.chars().count();
                st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(n))));
                st.store(ui.ctx(), resp.id);
            }
        }
        if self.path_focus {
            resp.request_focus();
            // Select the whole path so typing replaces it.
            if let Some(mut st) = egui::TextEdit::load_state(ui.ctx(), resp.id) {
                st.cursor.set_char_range(Some(egui::text::CCursorRange::two(
                    egui::text::CCursor::new(0),
                    egui::text::CCursor::new(self.path_text.chars().count()),
                )));
                st.store(ui.ctx(), resp.id);
            }
            self.path_focus = false;
        }
        let enter = enter_down;
        if resp.lost_focus() && !enter && !out.is_open {
            // Clicked elsewhere or pressed Escape: back to the folder buttons.
            self.path_editing = false;
        }
        if (resp.lost_focus() && enter) || accepted_with_enter {
            let txt = self.path_text.trim().to_string();
            // Network addresses: network:/// shows the Network page, smb://, sftp://… connect.
            if !places::in_flatpak() && txt.starts_with("network:") {
                self.pending.push(Action::Navigate(Location::Network));
                self.path_editing = false;
                return;
            }
            if !places::in_flatpak() && txt.contains("://") && !txt.starts_with("file://") {
                self.path_editing = false;
                let host = crate::network::host_of(&txt);
                let place = crate::network::NetPlace { name: if host.is_empty() { txt.clone() } else { host }, uri: txt };
                self.navigate(Location::Network);
                self.net_open(ui.ctx(), place, None);
                return;
            }
            let p = if let Some(rest) = txt.strip_prefix('~') {
                places::home().join(rest.trim_start_matches('/'))
            } else if let Some(r) = txt.strip_prefix("file://") {
                PathBuf::from(places::percent_decode(r))
            } else {
                PathBuf::from(&txt)
            };
            if p.is_dir() {
                self.pending.push(Action::Navigate(Location::Dir(p)));
                self.path_editing = false;
            } else if p.is_file() {
                self.pending.push(Action::Open(p));
                self.path_editing = false;
            } else {
                self.message(t!("error-location-title"), &t!("error-location", location = txt.as_str()));
            }
        }
    }

    fn search_bar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let in_dir = self.current_dir().is_some() || matches!(self.tab().loc, Location::Search { .. });
        let changed;
        let mut run_deep = false;
        let compact;
        let icon = self.icon(ctx, &["edit-find-symbolic", "system-search-symbolic"], 16.0);
        let deeper = self.icon(ctx, &["folder-saved-search-symbolic", "folder-symbolic", "folder"], 16.0);
        {
            let focus = self.search_focus;
            let t = &mut self.tabs[self.active];
            // Too narrow for the button's words beside a field worth typing in: it becomes an icon.
            let font = egui::TextStyle::Button.resolve(ui.style());
            let words = ui.painter().layout_no_wrap(t!("search-subfolders").to_string(), font, Color32::WHITE).size().x + 2.0 * ui.spacing().button_padding.x;
            compact = ui.available_width() - words - ui.spacing().item_spacing.x < 120.0;
            let button = if compact { 30.0 } else { words.max(142.0) };
            let width = (ui.available_width() - button - ui.spacing().item_spacing.x).max(60.0);
            let out = rivet_look::search::SearchBox::new(&mut t.filter, ("files-filter", self.active), t!("search-hint")).icon(icon.as_ref()).focus(focus).fill(Color32::TRANSPARENT).size(26.0, 13.5).width(width).show(ui);
            let resp = out.response.on_hover_text(t!("search-tip"));
            if focus {
                resp.request_focus();
                if let Some(mut state) = egui::TextEdit::load_state(ctx, resp.id) {
                    let cc = egui::text::CCursor::new(t.filter.chars().count());
                    state.cursor.set_char_range(Some(egui::text::CCursorRange::one(cc)));
                    state.store(ctx, resp.id);
                }
            }
            changed = out.changed;
            if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) && !t.filter.trim().is_empty() {
                run_deep = true;
            }
            if t.searching {
                rivet_look::widgets::spinner(ui);
            }
        }
        self.search_focus = false;
        // Flat like the rest of the raised location bar; a background only on hover.
        let button = match deeper.as_ref().filter(|_| compact) {
            Some(tex) => {
                let button = egui::Button::image(egui::Image::from_texture(tex).fit_to_exact_size(Vec2::splat(16.0)).tint(ui.visuals().text_color()));
                let resp = ui.add_enabled(in_dir, button.frame_when_inactive(false)).on_hover_text(t!("search-subfolders"));
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, in_dir, t!("search-subfolders")));
                resp
            }
            None => ui.add_enabled(in_dir, egui::Button::new(t!("search-subfolders")).frame_when_inactive(false)),
        };
        if button.clicked() {
            run_deep = true;
        }
        if changed && !matches!(self.tab().loc, Location::Search { .. }) {
            self.tabs[self.active].resort(&self.mime, &self.s);
        }
        if run_deep {
            let q = self.tab().filter.trim().to_string();
            let root = match &self.tab().loc {
                Location::Dir(p) => Some(p.clone()),
                Location::Search { root, .. } => Some(root.clone()),
                _ => None,
            };
            if let (Some(root), false) = (root, q.is_empty()) {
                let rx = model::spawn_search(root.clone(), q.clone(), self.s.show_hidden, ctx.clone());
                let loc = Location::Search { root, query: q };
                let t = &mut self.tabs[self.active];
                if !matches!(t.loc, Location::Search { .. }) {
                    let old = std::mem::replace(&mut t.loc, loc);
                    t.back.push(old);
                    t.forward.clear();
                } else {
                    t.loc = loc;
                }
                t.entries.clear();
                t.visible.clear();
                t.selected.clear();
                t.filter.clear();
                t.search_rx = Some(rx);
                t.searching = true;
                self.search_open = false;
            }
        }
    }

    fn breadcrumbs(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let loc = self.tab().loc.clone();
        let mut crumbs: Vec<(String, Option<Location>, &'static str)> = Vec::new();
        match &loc {
            Location::Dir(p) => {
                let home = places::home();
                let (rest, mut acc): (Vec<_>, PathBuf) = if p.starts_with(&home) {
                    let user = home.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| t!("place-home").into());
                    crumbs.push((user, Some(Location::Dir(home.clone())), "user-home"));
                    (p.strip_prefix(&home).unwrap().components().collect(), home.clone())
                } else {
                    crumbs.push((t!("place-file-system").into(), Some(Location::Dir("/".into())), "drive-harddisk"));
                    (p.strip_prefix("/").unwrap_or(p).components().collect(), PathBuf::from("/"))
                };
                for c in rest {
                    acc.push(c);
                    crumbs.push((c.as_os_str().to_string_lossy().to_string(), Some(Location::Dir(acc.clone())), ""));
                }
            }
            Location::Trash => crumbs.push((t!("place-trash").into(), None, "user-trash")),
            Location::Recent => crumbs.push((t!("place-recent").into(), None, "document-open-recent")),
            Location::Network => crumbs.push((t!("place-network").into(), None, "network-workgroup")),
            Location::Search { root, query } => {
                crumbs.push((t!("crumb-search", query = query.as_str(), folder = root.display().to_string()), None, "edit-find"));
            }
        }
        let last = crumbs.len() - 1;
        // Clicking the empty part of the location bar turns it into a text field.
        let area = ui.max_rect();
        // Dragging across it (even starting on a folder button) does too, so the path can
        // be selected and copied like text.
        let bg = ui.interact(area, Id::unique("crumbs-bg"), Sense::CLICK | Sense::DRAG).role(Role::Button, t!("tip-type-location"));
        if bg.hovered() {
            // Lift the bar a touch on hover instead of drawing an outline.
            ui.painter().rect_filled(area.expand(4.0), r_md(), ui.visuals().text_color().gamma_multiply(0.05));
            ui.ctx().set_cursor_icon(egui::CursorIcon::Text);
        }
        if bg.clicked() || bg.drag_started() {
            self.start_path_editing();
        }
        let here = self.current_dir();
        rivet_menu::context(&bg, |menu| if let Some(ui) = menu.ui() {
            if let Some(d) = &here
                && ui.button(keys::COPY_LOCATION.words()).clicked() {
                    ui.ctx().copy_text(d.display().to_string());
                    self.flash(t!("flash-location-copied"));
                }
            if ui.add(egui::Button::new(t!("menu-edit-location")).shortcut_text(self.s.keys.shown(&keys::LOCATION))).clicked() {
                self.start_path_editing();
            }
        });
        egui::ScrollArea::horizontal()
            .id_salt("crumbs")
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .stick_to_right(true)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for (i, (label, target, icon)) in crumbs.into_iter().enumerate() {
                        let tex = if icon.is_empty() { None } else { self.icon(ctx, &[&format!("{icon}-symbolic"), icon], 16.0) };
                        let sel = i == last;
                        let resp = rivet_look::toolbar::crumb(ui, tex.as_ref(), &label, sel);
                        // Folders are links: a pointing hand over them (the bar around them shows a text cursor).
                        if resp.hovered() && target.is_some() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if resp.clicked()
                            && let Some(t) = target.clone() {
                                self.pending.push(Action::Navigate(t));
                            }
                        // Right-click a folder button: copy its location or open it in a tab.
                        let crumb_dir = match &target {
                            Some(Location::Dir(d)) => Some(d.clone()),
                            None if sel => here.clone(),
                            _ => None,
                        };
                        if let Some(d) = crumb_dir {
                            rivet_menu::context(&resp, |menu| if let Some(ui) = menu.ui() {
                                if ui.button(keys::COPY_LOCATION.words()).clicked() {
                                    ui.ctx().copy_text(d.display().to_string());
                                    self.flash(t!("flash-location-copied"));
                                }
                                if ui.button(t!("menu-open-in-new-tab")).clicked() {
                                    self.pending.push(Action::OpenInNewTab(d.clone()));
                                }
                                if ui.add(egui::Button::new(t!("menu-edit-location")).shortcut_text(self.s.keys.shown(&keys::LOCATION))).clicked() {
                                    self.start_path_editing();
                                }
                            });
                        }
                        if let Some(Location::Dir(d)) = &target
                            && let Some(p) = resp.dnd_release_payload::<DragFiles>() {
                                self.pending.push(Action::Transfer(p.0.clone(), d.clone(), ctx.input(|i| i.modifiers.ctrl)));
                            }
                    }
                });
            });
    }

    pub(super) fn tab_bar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let fill = ctx.global_style().visuals.panel_fill;
        egui::Panel::top("tabs").show_separator_line(false).frame(egui::Frame::NONE.fill(fill).inner_margin(egui::Margin::symmetric(6, 2))).show(ui, |ui| {
            ui.horizontal(|ui| {
                // The shared strip (Rivet Edit's and Rivet Terminal's too): drag a tab to move it.
                let tabs: Vec<rivet_look::tabs::Tab> = self.tabs.iter().map(|t| rivet_look::tabs::Tab { label: t.loc.title(), ..Default::default() }).collect();
                let out = rivet_look::tabs::TabStrip::new("files-tabs", accent_color(&self.s)).widths(120.0, 240.0).reserve(40.0).show(ui, &tabs, self.active);
                for e in &out.events {
                    match *e {
                        rivet_look::tabs::TabEvent::Swap(a, b) => self.tabs.swap(a, b),
                        rivet_look::tabs::TabEvent::Close(i) => self.pending.push(Action::CloseTab(i)),
                        rivet_look::tabs::TabEvent::Select(_) | rivet_look::tabs::TabEvent::Keep(_) => {}
                    }
                }
                self.active = out.active(self.active);
                // Files dropped on a tab go to its folder.
                for (i, resp) in out.responses.iter().enumerate() {
                    if let Some(p) = resp.dnd_release_payload::<DragFiles>()
                        && let Some(d) = self.tabs.get(i).and_then(|t| t.loc.dir())
                    {
                        self.pending.push(Action::Transfer(p.0.clone(), d.to_path_buf(), ctx.input(|i| i.modifiers.ctrl)));
                    }
                }
                if ui.button("+").on_hover_text(self.tip(t!("tip-new-tab"), &keys::NEW_TAB)).accessible_name(t!("tip-new-tab")).clicked() {
                    self.pending.push(Action::NewTab);
                }
            });
        });
    }

    // -------------------------------------------------------------- status bar

    pub(super) fn status_bar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let fill = ctx.global_style().visuals.panel_fill;
        // The sidebar buttons sit on the sidebar's side and the zoom on the other;
        // the Peek button sits on the Peek panel's side.
        let sidebar_right = self.s.sidebar_right;
        let peek_left = self.s.peek_left;
        // Same side padding as the toolbar (so their buttons line up when stacked), and a little
        // more room on the side facing the window edge.
        let side = TOOLBAR_SIDE_PAD;
        let (panel, margin) = if self.s.statusbar_top {
            (egui::Panel::top("status"), egui::Margin { left: side, right: side, top: 5, bottom: 4 })
        } else {
            (egui::Panel::bottom("status"), egui::Margin { left: side, right: side, top: 3, bottom: 6 })
        };
        panel.show_separator_line(false)
            .frame(egui::Frame::NONE.fill(fill).inner_margin(margin))
            .show(ui, |ui| {
                self.flat_buttons = true;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    // Left edge, outermost first.
                    if peek_left {
                        self.status_peek_button(ui, ctx);
                        ui.add_space(6.0);
                    }
                    if sidebar_right {
                        self.status_zoom(ui, false);
                    } else {
                        self.status_sidebar_buttons(ui, ctx);
                    }
                    ui.add_space(6.0);
                    // Right edge (right-to-left, so outermost first), then the text in between.
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if !peek_left {
                            self.status_peek_button(ui, ctx);
                            ui.add_space(6.0);
                        }
                        if sidebar_right {
                            self.status_sidebar_buttons(ui, ctx);
                        } else {
                            self.status_zoom(ui, true);
                        }
                        ui.add_space(6.0);
                        let text = self.status_text();
                        let text = match self.vim_status() {
                            Some(v) => format!("{v}     {text}"),
                            None => text,
                        };
                        ui.allocate_ui_with_layout(Vec2::new(ui.available_width().max(50.0), 24.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.set_min_width(ui.available_width());
                            if let Some(op) = self.ops.first().cloned() {
                                let done = op.done_items.load(Ordering::Relaxed) as f32;
                                ui.add(egui::ProgressBar::new(done / op.total_items as f32).desired_width(120.0).desired_height(10.0));
                                let at = (op.done_items.load(Ordering::Relaxed) as usize + 1).min(op.total_items);
                                let name = op.current.lock().unwrap_or_else(|e| e.into_inner()).clone();
                                ui.label(if op.total_items > 1 { t!("status-op-count", verb = op.kind.verb(), name = name, at = at, total = op.total_items) } else { t!("status-op", verb = op.kind.verb(), name = name) });
                                if ui.small_button(rivet_look::dialog::cancel()).clicked() {
                                    op.cancel.store(true, Ordering::Relaxed);
                                }
                            } else if !self.lines.is_empty() {
                                if self.lines.bar(ui).is_some_and(|l| l.fix == rivet_look::status::UNDO) {
                                    self.pending.push(Action::Undo);
                                }
                            } else {
                                ui.centered_and_justified(|ui| {
                                    ui.label(text);
                                });
                            }
                        });
                    });
                });
            });
    }

    /// Places / folder tree / hide sidebar. In a right-to-left layout they come out
    /// mirrored, with "places" at the outer edge either way.
    fn status_sidebar_buttons(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let (sb, tree) = (self.s.show_sidebar, self.s.sidebar_tree);
        if self.tool_button_resp(ui, ctx, &["user-bookmarks-symbolic", "starred-symbolic", "bookmark-new-symbolic"], "★", t!("tip-show-places"), true, sb && !tree).toggled(sb && !tree).clicked() {
            self.s.show_sidebar = true;
            self.s.sidebar_tree = false;
            self.dirty_settings = true;
        }
        if self.tool_button_resp(ui, ctx, &["view-list-tree-symbolic", "folder-symbolic", "view-list-symbolic"], "🌲", t!("tip-show-tree"), true, sb && tree).toggled(sb && tree).clicked() {
            self.s.show_sidebar = true;
            self.s.sidebar_tree = true;
            self.dirty_settings = true;
        }
        let icons: &[&str] = if self.s.sidebar_right {
            &["sidebar-show-right-symbolic", "view-right-pane-symbolic", "view-dual-symbolic"]
        } else {
            &["sidebar-show-symbolic", "view-sidebar-symbolic", "view-dual-symbolic"]
        };
        let tip = if sb { t!("tip-hide-sidebar") } else { t!("tip-show-sidebar") };
        if self.tool_button(ui, ctx, icons, if self.s.sidebar_right { "◨" } else { "◧" }, tip, true, false) {
            self.s.show_sidebar = !self.s.show_sidebar;
            self.dirty_settings = true;
        }
    }

    fn status_peek_button(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let peek = self.s.show_peek;
        let tip = if peek { t!("tip-hide-peek") } else { t!("tip-show-peek") };
        let icons: &[&str] = &["view-reveal-symbolic", "view-visible-symbolic", "document-properties-symbolic"];
        if self.tool_button(ui, ctx, icons, "i", tip, true, false) {
            self.s.show_peek = !peek;
            self.dirty_settings = true;
        }
    }

    /// "− slider +", reading left to right whichever side it is on.
    fn status_zoom(&mut self, ui: &mut egui::Ui, right_to_left: bool) {
        let zoom_out = |app: &mut Self, ui: &mut egui::Ui| {
            if ui.add(egui::Button::new("−").small().frame_when_inactive(false)).on_hover_text(t!("tip-zoom-out")).accessible_name(t!("tip-zoom-out")).clicked() {
                app.zoom(-1);
            }
        };
        let zoom_in = |app: &mut Self, ui: &mut egui::Ui| {
            if ui.add(egui::Button::new("+").small().frame_when_inactive(false)).on_hover_text(t!("tip-zoom-in")).accessible_name(t!("tip-zoom-in")).clicked() {
                app.zoom(1);
            }
        };
        let slider = |app: &mut Self, ui: &mut egui::Ui| {
            let (val, range) = match app.s.view {
                ViewMode::Icons => (&mut app.s.zoom, 32.0..=256.0),
                _ => (&mut app.s.list_zoom, 16.0..=64.0),
            };
            ui.spacing_mut().slider_width = 110.0;
            if ui.add(egui::Slider::new(val, range).show_value(false)).accessible_name(t!("a11y-zoom")).changed() {
                app.dirty_settings = true;
            }
        };
        if right_to_left {
            zoom_in(self, ui);
            slider(self, ui);
            zoom_out(self, ui);
        } else {
            zoom_out(self, ui);
            slider(self, ui);
            zoom_in(self, ui);
        }
    }

    fn status_text(&self) -> String {
        let t = self.tab();
        if t.searching {
            return t!("status-searching", count = t.visible.len());
        }
        // Worked out again only when the selection or the folder changes: a large selection
        // takes longer to sum up than a whole frame.
        let key = t.selection_key();
        if let Some((k, text)) = &*self.status_cache.borrow()
            && *k == key
        {
            return text.clone();
        }
        let text = self.selection_text();
        *self.status_cache.borrow_mut() = Some((key, text.clone()));
        text
    }

    fn selection_text(&self) -> String {
        let t = self.tab();
        let sel = t.selected_entries();
        if sel.is_empty() {
            let n = t.visible.len();
            return t!("status-items", count = n);
        }
        if sel.len() == 1 {
            let e = sel[0];
            if e.is_dir {
                let c = e.child_count.unwrap_or(0);
                return t!("status-folder-selected", name = e.name.as_str(), count = c);
            }
            return t!("status-file-selected", name = e.name.as_str(), size = rivet_i18n::fmt::size(e.size));
        }
        let folders = sel.iter().filter(|e| e.is_dir).count();
        let files: Vec<_> = sel.iter().filter(|e| !e.is_dir).collect();
        let bytes: u64 = files.iter().map(|e| e.size).sum();
        match (folders, files.len()) {
            (_, 0) => t!("status-folders-selected", count = folders),
            (0, n) => t!("status-items-selected", count = n, size = rivet_i18n::fmt::size(bytes)),
            (f, n) => t!("status-folders-and-items-selected", folders = f, count = n, size = rivet_i18n::fmt::size(bytes)),
        }
    }

    // -------------------------------------------------------------- sidebar

    pub(super) fn sidebar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let fill = ctx.global_style().visuals.panel_fill;
        let panel = if self.s.sidebar_right { egui::Panel::right("sidebar") } else { egui::Panel::left("sidebar") };
        let term = self.s.terminal;
        // Terminal mode: the sidebar is a box with its title in the top line.
        let (frame, outer) = if term {
            let o = if self.s.sidebar_right { egui::Margin { left: 3, right: 6, top: 9, bottom: 5 } } else { egui::Margin { left: 6, right: 3, top: 9, bottom: 5 } };
            (egui::Frame::NONE.fill(fill).stroke(super::tui_line(&ctx.global_style().visuals)).inner_margin(egui::Margin { left: 6, right: 6, top: 8, bottom: 6 }).outer_margin(o), o)
        } else {
            (egui::Frame::NONE.fill(fill).inner_margin(egui::Margin { left: 8, right: 8, top: 6, bottom: 10 }), egui::Margin::ZERO)
        };
        let resp = panel.show_separator_line(false)
            .resizable(true)
            .default_size(self.s.sidebar_width)
            .size_range(120.0..=420.0)
            .frame(frame)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    if self.s.sidebar_tree {
                        self.tree_contents(ui, ctx);
                    } else {
                        self.sidebar_contents(ui, ctx);
                    }
                });
            });
        if term {
            super::tui_panel(ui, resp.response.rect, outer, if self.s.sidebar_tree { t!("sidebar-folders") } else { t!("sidebar-places") });
        }
        rivet_look::a11y::name_panel_edge(ui, "sidebar", t!("sidebar-width"));
        let w = resp.response.rect.width();
        if (w - self.s.sidebar_width).abs() > 1.0 && ctx.input(|i| !i.pointer.any_down()) {
            self.s.sidebar_width = w;
            self.dirty_settings = true;
        }
    }

    /// A collapsible section title ("▾ My Computer"). Returns whether the section is open.
    fn section_header(&mut self, ui: &mut egui::Ui, text: &str) -> bool {
        ui.add_space(10.0);
        let open = !self.collapsed.contains(text);
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0 * crate::fonts::scale().max(1.0)), Sense::click());
        let resp = resp.role(Role::Button, text).expanded(open);
        let col = if resp.hovered() { ui.visuals().strong_text_color() } else { ui.visuals().text_color() };
        let c = Pos2::new(rect.left() + 12.0, rect.center().y);
        let pts = if open {
            vec![c + Vec2::new(-4.0, -2.0), c + Vec2::new(4.0, -2.0), c + Vec2::new(0.0, 3.0)]
        } else {
            vec![c + Vec2::new(-2.0, -4.0), c + Vec2::new(-2.0, 4.0), c + Vec2::new(3.0, 0.0)]
        };
        ui.painter().add(egui::Shape::convex_polygon(pts, col, Stroke::NONE));
        ui.painter().text(Pos2::new(rect.left() + 24.0, rect.center().y), Align2::LEFT_CENTER, text, crate::fonts::ui_font(13.5), col);
        if resp.clicked() {
            if open {
                self.collapsed.insert(text.to_string());
            } else {
                self.collapsed.remove(text);
            }
        }
        ui.add_space(1.0);
        open
    }

    /// One sidebar row. Returns the response (for menus) and whether the eject button was clicked.
    #[allow(clippy::too_many_arguments)]
    fn place_row(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, icon: &[&str], label: &str, loc: Option<Location>, usage: Option<f32>, eject: bool) -> (egui::Response, bool) {
        let active = loc.as_ref() == Some(&self.tab().loc);
        // Comfortable rows that grow with the chosen text size.
        let sc = crate::fonts::scale().max(1.0);
        // Icon size from Preferences (0 = no icons); rows grow a little for big icons.
        let isz = self.s.sidebar_icon;
        let grow = (isz - 16.0).max(0.0);
        let h = if usage.is_some() { 38.0 * sc + grow } else { 32.0 * sc + grow };
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::click());
        let resp = resp.role(Role::ListBoxOption, label).selected(active);
        let resp = match usage {
            Some(u) => resp.described(t!("a11y-disk-full", percent = (u * 100.0).round() as i64)),
            None => resp,
        };
        let v = ui.visuals().clone();
        let accent = accent_color(&self.s);
        // The current place: the selected tile used across the apps (a soft fill, an accent edge).
        if active {
            let (fill, stroke) = super::selected_tile(&v, v.panel_fill);
            ui.painter().rect_filled(rect, r_md(), fill);
            ui.painter().rect_stroke(rect, r_md(), stroke, StrokeKind::Inside);
        } else if resp.hovered() {
            ui.painter().rect_filled(rect, r_md(), v.widgets.hovered.weak_bg_fill);
        }
        let droppable = loc.as_ref().is_some_and(|l| l.dir().is_some() || *l == Location::Trash);
        if droppable && resp.dnd_hover_payload::<DragFiles>().is_some() {
            ui.painter().rect_stroke(rect, r_md(), Stroke::new(2.0, accent), StrokeKind::Inside);
        }
        let fg = if active { rivet_look::theme::selected_text(&v, v.strong_text_color()) } else { v.text_color() };
        let row_mid = if usage.is_some() { rect.top() + 15.0 * sc + grow / 2.0 } else { rect.center().y };
        // With icons off the text starts where an icon would have been.
        let icon_rect = if isz > 0.0 {
            Rect::from_center_size(Pos2::new(rect.left() + 12.0 + isz / 2.0, row_mid), Vec2::splat(isz))
        } else {
            Rect::from_center_size(Pos2::new(rect.left() + 2.0, row_mid), Vec2::new(0.0, 16.0))
        };
        // Places are symbols in the text's color, whichever icon theme the file list uses (its
        // full-color folders can't be read at this size). Terminal mode keeps its glyphs.
        let symbol = if self.s.terminal { None } else { icon.iter().find_map(|n| rivet_look::icon::Icon::for_place(n)) };
        if isz > 0.0 {
            if let Some(s) = symbol {
                rivet_look::icon::paint(ui.painter(), icon_rect, s, fg, active);
            } else if let Some(t) = self.icon(ctx, icon, isz) {
                paint_tex(ui.painter(), &t, icon_rect, Color32::WHITE);
            }
        }
        let text_right = rect.right() - if eject { 30.0 } else { 10.0 };
        let mut job = egui::text::LayoutJob::simple_singleline(label.to_string(), crate::fonts::ui_font(13.5), fg);
        job.wrap = egui::text::TextWrapping::truncate_at_width(text_right - icon_rect.right() - 12.0);
        let g = ui.painter().layout_job(job);
        ui.painter().galley(Pos2::new(icon_rect.right() + 12.0, icon_rect.center().y - g.size().y / 2.0), g, fg);
        if let Some(u) = usage {
            let bar = Rect::from_min_max(Pos2::new(icon_rect.right() + 12.0, rect.bottom() - 9.0), Pos2::new(text_right, rect.bottom() - 6.0));
            ui.painter().rect_filled(bar, rivet_look::theme::r_xs(), v.widgets.inactive.bg_fill);
            let mut filled = bar;
            filled.set_right(bar.left() + bar.width() * u.clamp(0.0, 1.0));
            // The theme's tertiary color; red when nearly full.
            let c = if u > 0.9 { super::status(ui.ctx()).danger } else { self.theme_trio().2 };
            ui.painter().rect_filled(filled, rivet_look::theme::r_xs(), c);
        }
        let mut eject_clicked = false;
        if eject {
            let er = Rect::from_center_size(Pos2::new(rect.right() - 17.0, icon_rect.center().y), Vec2::splat(20.0));
            let eresp = ui.interact(er, resp.id.with("eject"), Sense::click()).role(Role::Button, t!("tip-eject")).on_hover_text(t!("tip-eject"));
            if eresp.hovered() {
                ui.painter().circle_filled(er.center(), 10.0, v.widgets.hovered.bg_fill);
            }
            if let Some(t) = self.icon(ctx, &["media-eject-symbolic", "media-eject"], 14.0) {
                paint_tex(ui.painter(), &t, Rect::from_center_size(er.center(), Vec2::splat(14.0)), fg);
            } else {
                ui.painter().text(er.center(), Align2::CENTER_CENTER, "⏏", crate::fonts::ui_font(13.0), fg);
            }
            eject_clicked = eresp.clicked();
        }
        if let Some(l) = &loc {
            if resp.clicked() && !eject_clicked {
                self.pending.push(Action::Navigate(l.clone()));
            }
            if resp.clicked_by(egui::PointerButton::Middle)
                && let Some(d) = l.dir() {
                    self.pending.push(Action::OpenInNewTab(d.to_path_buf()));
                }
            if let Some(p) = resp.dnd_release_payload::<DragFiles>() {
                match l {
                    Location::Dir(d) => self.pending.push(Action::Transfer(p.0.clone(), d.clone(), ctx.input(|i| i.modifiers.ctrl))),
                    Location::Trash => self.pending.push(Action::Transfer(p.0.clone(), places::trash_dir().join("files"), false)),
                    _ => {}
                }
            }
        }
        (resp, eject_clicked)
    }

    pub(super) fn sidebar_contents(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.spacing_mut().item_spacing.y = 3.0;
        if self.section_header(ui, t!("sidebar-my-computer")) {
            self.my_computer(ui, ctx);
        }
        self.other_sections(ui, ctx);
    }

    fn my_computer(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let home = places::home();
        let (resp, _) = self.place_row(ui, ctx, &["user-home"], t!("place-home"), Some(Location::Dir(home.clone())), None, false);
        rivet_menu::context(&resp, |menu| if let Some(ui) = menu.ui() { self.place_menu(ui, &home) });
        let d = self.user_dirs.clone();
        for (p, icon, label) in [
            (&d.desktop, "user-desktop", t!("place-desktop")),
            (&d.documents, "folder-documents", t!("place-documents")),
            (&d.music, "folder-music", t!("place-music")),
            (&d.pictures, "folder-pictures", t!("place-pictures")),
            (&d.videos, "folder-videos", t!("place-videos")),
            (&d.download, "folder-download", t!("place-downloads")),
        ] {
            if let Some(p) = p {
                let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| label.into());
                let (resp, _) = self.place_row(ui, ctx, &[icon, "folder"], &name, Some(Location::Dir(p.clone())), None, false);
                rivet_menu::context(&resp, |menu| if let Some(ui) = menu.ui() { self.place_menu(ui, p) });
            }
        }
        self.place_row(ui, ctx, &["document-open-recent", "folder-recent"], t!("place-recent"), Some(Location::Recent), None, false);
        let root_usage = places::disk_space(Path::new("/")).map(|(t, f)| if t > 0 { 1.0 - f as f32 / t as f32 } else { 0.0 });
        let (resp, _) = self.place_row(ui, ctx, &["drive-harddisk-system", "drive-harddisk"], t!("place-file-system"), Some(Location::Dir("/".into())), root_usage, false);
        rivet_menu::context(&resp, |menu| if let Some(ui) = menu.ui() { self.place_menu(ui, Path::new("/")) });
        // Flatpak's /usr and /etc are the runtime. The computer's copies are under /run/host.
        if places::in_flatpak() {
            let host = PathBuf::from("/run/host");
            if host.join("usr").is_dir() {
                let (resp, _) = self.place_row(ui, ctx, &["drive-harddisk", "folder"], t!("place-host-files"), Some(Location::Dir(host.clone())), None, false);
                let _ = resp.on_hover_text(t!("place-host-files-tip"));
            }
        }
        // A file picker has no use for the Trash.
        if crate::picker::active() {
            return;
        }
        let trash_icon: &[&str] = if self.trash_empty { &["user-trash"] } else { &["user-trash-full", "user-trash"] };
        let (resp, _) = self.place_row(ui, ctx, trash_icon, t!("place-trash"), Some(Location::Trash), None, false);
        rivet_menu::context(&resp, |menu| {
            if let Some(ui) = menu.ui()
                && ui.add_enabled(!self.trash_empty, egui::Button::new(t!("menu-empty-trash"))).clicked()
            {
                self.pending.push(Action::EmptyTrash);
            }
        });
    }

    fn other_sections(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        if !self.bookmarks.is_empty() && self.section_header(ui, t!("sidebar-bookmarks")) {
            for (i, b) in self.bookmarks.clone().into_iter().enumerate() {
                let icon: Vec<&str> = if b.path.is_dir() {
                    match places::special_folder_icon(&b.path, &self.user_dirs) {
                        Some(s) => vec![s, "folder"],
                        None => vec!["folder"],
                    }
                } else {
                    vec!["folder-remote", "folder"]
                };
                let (resp, _) = self.place_row(ui, ctx, &icon, &b.label, Some(Location::Dir(b.path.clone())), None, false);
                rivet_menu::context(&resp, |menu| if let Some(ui) = menu.ui() {
                    self.place_menu(ui, &b.path);
                    ui.separator();
                    if ui.button(t!("menu-rename-bookmark")).clicked() {
                        self.pending.push(Action::RenameBookmark(i));
                    }
                    if ui.button(t!("menu-remove-bookmark")).clicked() {
                        self.pending.push(Action::RemoveBookmark(i));
                    }
                });
            }
        }

        let devices: Vec<_> = self.mounts.iter().filter(|m| !m.network).cloned().collect();
        if !devices.is_empty() && self.section_header(ui, t!("sidebar-devices")) {
            for m in devices {
                let usage = places::disk_space(&m.path).map(|(t, f)| if t > 0 { 1.0 - f as f32 / t as f32 } else { 0.0 });
                let icon: &[&str] = if m.removable { &["drive-removable-media", "media-removable", "drive-harddisk"] } else { &["drive-harddisk"] };
                let (resp, eject) = self.place_row(ui, ctx, icon, &m.label, Some(Location::Dir(m.path.clone())), usage, m.removable);
                if eject {
                    self.pending.push(Action::Unmount(m.clone()));
                }
                rivet_menu::context(&resp, |menu| if let Some(ui) = menu.ui() {
                    self.place_menu(ui, &m.path);
                    ui.separator();
                    if ui.button(t!("menu-unmount")).clicked() {
                        self.pending.push(Action::Unmount(m.clone()));
                    }
                    if Self::rivet_diskjockey().is_some() && m.device.starts_with("/dev/") && ui.button(t!("menu-open-in-diskjockey")).clicked() {
                        self.pending.push(Action::OpenInDiskJockey(m.device.clone()));
                    }
                });
            }
        }

        // In the Flatpak there's no Network page, so shares the desktop has connected are listed here.
        let connected = if places::in_flatpak() { crate::network::connected() } else { Vec::new() };
        let any = !places::in_flatpak() || !connected.is_empty() || self.mounts.iter().any(|m| m.network);
        if any && self.section_header(ui, t!("sidebar-network")) {
            if !places::in_flatpak() {
                let (resp, _) = self.place_row(ui, ctx, &["network-workgroup", "network-server", "folder-remote"], t!("place-network"), Some(Location::Network), None, false);
                resp.on_hover_text(t!("place-network-tip"));
            }
            for (name, folder) in connected {
                let (resp, _) = self.place_row(ui, ctx, &["folder-remote", "network-server"], &name, Some(Location::Dir(folder.clone())), None, false);
                rivet_menu::context(&resp, |menu| if let Some(ui) = menu.ui() { self.place_menu(ui, &folder) });
            }
            for m in self.mounts.clone().into_iter().filter(|m| m.network) {
                let (resp, eject) = self.place_row(ui, ctx, &["folder-remote", "network-server"], &m.label, Some(Location::Dir(m.path.clone())), None, true);
                if eject {
                    self.pending.push(Action::Unmount(m.clone()));
                }
                rivet_menu::context(&resp, |menu| if let Some(ui) = menu.ui() { self.place_menu(ui, &m.path) });
            }
        }
    }

    /// Folder tree sidebar: Home and File System, expandable.
    pub(super) fn tree_contents(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.spacing_mut().item_spacing.y = 3.0;
        let current = self.current_dir();
        let mut rows: Vec<(PathBuf, usize)> = Vec::new();
        let mut stack: Vec<(PathBuf, usize)> = vec![(PathBuf::from("/"), 0), (places::home(), 0)];
        while let Some((p, depth)) = stack.pop() {
            rows.push((p.clone(), depth));
            if self.tree_expanded.contains(&p) {
                if !self.tree_children.contains_key(&p) {
                    let mut kids: Vec<PathBuf> = std::fs::read_dir(&p)
                        .map(|rd| {
                            rd.flatten()
                                .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false) || e.path().is_dir())
                                .map(|e| e.path())
                                .collect()
                        })
                        .unwrap_or_default();
                    kids.sort_by(|a, b| model::natural_cmp(&a.file_name().unwrap_or_default().to_string_lossy(), &b.file_name().unwrap_or_default().to_string_lossy()));
                    self.tree_children.insert(p.clone(), kids);
                }
                let kids = self.tree_children.get(&p).cloned().unwrap_or_default();
                for k in kids.into_iter().rev() {
                    let hidden = k.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.'));
                    if hidden && !self.s.show_hidden {
                        continue;
                    }
                    stack.push((k, depth + 1));
                }
            }
        }
        let accent = accent_color(&self.s);
        for (p, depth) in rows {
            let isz = self.s.sidebar_icon;
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0 * crate::fonts::scale().max(1.0) + (isz - 16.0).max(0.0)), Sense::click());
            let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| p.display().to_string());
            let resp = resp.role(Role::TreeItem, name).selected(current.as_deref() == Some(p.as_path())).expanded(self.tree_expanded.contains(&p));
            resp.ctx.accesskit_node_builder(resp.id, |n| n.set_level(depth + 1));
            let active = current.as_deref() == Some(p.as_path());
            let v = ui.visuals().clone();
            // The current folder: the selected tile used across the apps.
            if active {
                let (fill, stroke) = super::selected_tile(&v, v.panel_fill);
                ui.painter().rect_filled(rect, r_md(), fill);
                ui.painter().rect_stroke(rect, r_md(), stroke, StrokeKind::Inside);
            } else if resp.hovered() {
                ui.painter().rect_filled(rect, r_md(), v.widgets.hovered.weak_bg_fill);
            }
            let fg = if active { rivet_look::theme::selected_text(&v, v.strong_text_color()) } else { v.text_color() };
            let x = rect.left() + 4.0 + depth as f32 * 14.0;
            let expanded = self.tree_expanded.contains(&p);
            let chev = Rect::from_min_size(Pos2::new(x, rect.top()), Vec2::new(14.0, rect.height()));
            let c = chev.center();
            let pts = if expanded {
                vec![c + Vec2::new(-4.0, -2.0), c + Vec2::new(4.0, -2.0), c + Vec2::new(0.0, 3.0)]
            } else {
                vec![c + Vec2::new(-2.0, -4.0), c + Vec2::new(-2.0, 4.0), c + Vec2::new(3.0, 0.0)]
            };
            ui.painter().add(egui::Shape::convex_polygon(pts, fg.gamma_multiply(0.8), Stroke::NONE));
            let icon: Vec<&str> = match places::special_folder_icon(&p, &self.user_dirs) {
                Some(s) => vec![s, "folder"],
                None => vec!["folder"],
            };
            let ir = Rect::from_min_size(Pos2::new(chev.right() + 2.0, rect.center().y - isz / 2.0), Vec2::new(isz, isz.max(1.0)));
            // Icons keep their colors on the tile.
            if isz > 0.0
                && let Some(t) = self.icon(ctx, &icon, isz) {
                    paint_tex(ui.painter(), &t, ir, Color32::WHITE);
                }
            let name = if p == Path::new("/") {
                t!("place-file-system").to_string()
            } else if p == places::home() {
                t!("place-home").to_string()
            } else {
                p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
            };
            let mut job = egui::text::LayoutJob::simple_singleline(name, crate::fonts::ui_font(13.0), fg);
            job.wrap = egui::text::TextWrapping::truncate_at_width((rect.right() - ir.right() - 10.0).max(10.0));
            let g = ui.painter().layout_job(job);
            ui.painter().galley(Pos2::new(ir.right() + 6.0, rect.center().y - g.size().y / 2.0), g, fg);
            let on_chevron = resp.interact_pointer_pos().is_some_and(|pp| pp.x < chev.right());
            if resp.clicked() {
                if on_chevron {
                    if expanded {
                        self.tree_expanded.remove(&p);
                    } else {
                        self.tree_expanded.insert(p.clone());
                        self.tree_children.remove(&p);
                    }
                } else {
                    self.pending.push(Action::Navigate(Location::Dir(p.clone())));
                    self.tree_expanded.insert(p.clone());
                    self.tree_children.remove(&p);
                }
            }
            if resp.double_clicked() && !on_chevron && expanded {
                self.tree_expanded.remove(&p);
            }
            if let Some(pl) = resp.dnd_release_payload::<DragFiles>() {
                self.pending.push(Action::Transfer(pl.0.clone(), p.clone(), ctx.input(|i| i.modifiers.ctrl)));
            }
            if resp.dnd_hover_payload::<DragFiles>().is_some() {
                ui.painter().rect_stroke(rect, r_md(), Stroke::new(2.0, accent), StrokeKind::Inside);
            }
            rivet_menu::context(&resp, |menu| if let Some(ui) = menu.ui() { self.place_menu(ui, &p) });
        }
    }

    fn place_menu(&mut self, ui: &mut egui::Ui, p: &Path) {
        if ui.button(t!("menu-open")).clicked() {
            self.pending.push(Action::Navigate(Location::Dir(p.to_path_buf())));
        }
        if ui.button(t!("menu-open-in-new-tab")).clicked() {
            self.pending.push(Action::OpenInNewTab(p.to_path_buf()));
        }
        if !places::in_flatpak() && ui.button(keys::OPEN_IN_TERMINAL.words()).clicked() {
            self.pending.push(Action::Terminal(p.to_path_buf()));
        }
        if ui.button(keys::PROPERTIES.words()).clicked() {
            self.pending.push(Action::Properties(Some(p.to_path_buf())));
        }
    }
}

pub(super) use rivet_look::quick::fuzzy_score;

/// The painted glyph standing in for a toolbar button's fallback text, where there is one.
/// The room the window's buttons take on the 24-point bar.
fn buttons_width() -> f32 {
    let bar = rivet_look::decor::current();
    rivet_look::decor::buttons_width(Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, bar.points())), &bar)
}

fn painted_stand_in(fallback: &str) -> Option<rivet_look::glyphs::Glyph> {
    use rivet_look::glyphs::Glyph;
    Some(match fallback {
        "◀" => Glyph::Back,
        "▶" => Glyph::Forward,
        "▲" => Glyph::Up,
        "⟳" => Glyph::Refresh,
        "🔍" => Glyph::Find,
        "+" => Glyph::Add,
        "🗑" => Glyph::Trash,
        "i" => Glyph::Info,
        "◧" | "◨" => Glyph::Sidebar,
        "≡" => Glyph::Menu,
        _ => return None,
    })
}

/// Sub-folders of the folder typed so far (`prefix`, up to and including the last "/")
/// that match `word`, best first. The folder listing is cached between keystrokes.
fn folder_suggestions(prefix: &str, word: &str, cache: &mut Option<(PathBuf, Vec<String>)>) -> Vec<egui::Suggestion> {
    folder_matches(prefix, word, cache, 12).into_iter().map(|n| egui::Suggestion::new(format!("{n}/"))).collect()
}

/// The names behind [`folder_suggestions`] (at most `limit`), also used by Quick Open.
pub(super) fn folder_matches(prefix: &str, word: &str, cache: &mut Option<(PathBuf, Vec<String>)>, limit: usize) -> Vec<String> {
    if prefix.is_empty() || !(prefix.starts_with('/') || prefix.starts_with('~')) {
        return Vec::new();
    }
    let dir = if let Some(rest) = prefix.strip_prefix('~') {
        places::home().join(rest.trim_start_matches('/'))
    } else {
        PathBuf::from(prefix)
    };
    if cache.as_ref().map(|(d, _)| d) != Some(&dir) {
        let mut names: Vec<String> = std::fs::read_dir(&dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().is_dir())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        names.sort_by_key(|n| n.to_lowercase());
        *cache = Some((dir, names));
    }
    let names = &cache.as_ref().unwrap().1;
    let show_hidden = word.starts_with('.');
    let mut scored: Vec<(i32, &String)> = names
        .iter()
        .filter(|n| show_hidden || !n.starts_with('.'))
        .filter_map(|n| fuzzy_score(n, word).map(|s| (s, n)))
        .collect();
    // Nothing to suggest once the word is exactly a folder and nothing else matches.
    if scored.len() == 1 && scored[0].1 == word {
        return Vec::new();
    }
    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.to_lowercase().cmp(&b.1.to_lowercase())));
    scored.into_iter().take(limit).map(|(_, n)| n.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::fuzzy_score;

    #[test]
    fn fuzzy_order() {
        let s = |n| fuzzy_score(n, "doc");
        assert!(s("Documents") > s("my-docs"));
        assert!(s("my-docs") > s("Downloads-cache"));
        assert!(fuzzy_score("Downloads", "dwn").is_some());
        assert!(fuzzy_score("Music", "xyz").is_none());
        assert!(fuzzy_score("Pictures", "").is_some());
    }
}
