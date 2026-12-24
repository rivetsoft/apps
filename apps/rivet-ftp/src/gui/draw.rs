//! Drawing: the toolbar, the connection list, the two panes and the transfer queue.

use eframe::egui::accesskit::Role;
use eframe::egui::{self, Align2, Color32, Key, Pos2, Rect, Sense, Stroke, Vec2};
use rivet_connections::Protocol;
use rivet_i18n::{fmt, t};
use rivet_look::a11y::Access;
use rivet_look::fonts;
use rivet_look::glyphs::Glyph;
use rivet_look::theme::{r_button, r_lg, r_md, r_sm, r_xs, retro_ink, retro_line, status};
use rivet_look::{list, sidebar, toolbar};
use rivet_menu::Menus;

use super::logic::{expand, first_line};
use super::*;
use crate::session;

const ROW_H: f32 = list::ROW;

impl FtpApp {
    /// The status bar along the bottom: what just happened or went wrong and, while the
    /// transfer list is hidden, the transfers still to go and the files being edited.
    pub(super) fn status_bar(&mut self, ui: &mut egui::Ui) {
        let waiting = self.queue.iter().filter(|j| j.state == JobState::Waiting).count();
        let edits = self.edits.len();
        let hidden = !self.s.show_queue;
        self.keep_line(t!("status-transfers"), (hidden && waiting > 0).then(|| t!("queue-to-go", count = waiting)));
        self.keep_line(t!("status-editing"), (hidden && edits > 0).then(|| t!("status-editing-files", count = edits)));
        self.lines.panel(ui, "ftp-status");
    }

    /// A line under way about `who` while `text` says something, taken down when it's None.
    fn keep_line(&mut self, who: &str, text: Option<String>) {
        match text {
            Some(t) if !self.lines.lines().any(|l| l.who == who && l.text == t) => self.lines.say(&self.ctx, rivet_look::status::Line::working(t).about(who)),
            Some(_) => {}
            None => self.lines.done_working(who),
        }
    }

    pub(super) fn sidebar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            sidebar::heading(ui, t!("side-connections"));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if toolbar::icon_button(ui, Glyph::Add, "+", &self.tip(t!("tip-new-connection"), super::menus::Cmd::NewConnection), true, false, true, toolbar::SMALL_BUTTON).clicked() {
                    self.form = Some(Form::blank());
                }
            });
        });
        ui.add_space(2.0);
        if self.store.items.is_empty() {
            sidebar::empty(ui, t!("side-empty"), t!("side-empty-line"));
            return;
        }
        let server_icon = self.named_icon(&ctx, &["network-server-symbolic", "network-workgroup-symbolic", "folder-remote-symbolic"]);
        let items = self.store.items.clone();
        let cats = self.store.categories();
        // Connections without a category first, then each category under a header that folds.
        let mut groups: Vec<(Option<String>, Vec<rivet_connections::Connection>)> = vec![(None, items.iter().filter(|c| c.category.is_none()).cloned().collect())];
        for k in &cats {
            groups.push((Some(k.clone()), items.iter().filter(|c| c.category.as_deref().is_some_and(|x| x.eq_ignore_ascii_case(k))).cloned().collect()));
        }
        let mut move_to: Option<(String, Option<String>)> = None;
        let mut ask_new: Option<String> = None;
        let mut rename: Option<String> = None;
        let mut new_in: Option<String> = None;
        let mut fold: Option<String> = None;
        egui::ScrollArea::vertical().auto_shrink([false, true]).show(ui, |ui| {
            for (cat, conns) in &groups {
                if let Some(k) = cat {
                    let open = !self.s.collapsed.iter().any(|x| x.eq_ignore_ascii_case(k));
                    let here = self.conn.as_ref().is_some_and(|c| conns.iter().any(|x| x.name == c.name));
                    let resp = category_header(ui, k, conns.len(), open, here);
                    if resp.clicked() {
                        fold = Some(k.clone());
                    }
                    rivet_menu::context(&resp, |m| {
                        if m.item(if open { t!("cat-collapse") } else { t!("cat-expand") }, "", true) {
                            fold = Some(k.clone());
                        }
                        m.separator();
                        if m.item(t!("cat-new-here"), "", true) {
                            new_in = Some(k.clone());
                        }
                        if m.item(t!("cat-rename"), "", true) {
                            rename = Some(k.clone());
                        }
                    });
                    if !open {
                        continue;
                    }
                }
                for c in conns {
                    let current = self.conn.as_ref().is_some_and(|k| k.name == c.name);
                    // One line: the name, or user@server for a connection that wasn't given one.
                    // Everything else is in the tooltip, so the sidebar can stay narrow.
                    let resp = sidebar::row(ui, server_icon.as_ref(), &c.title(), "", current);
                    let rect = resp.rect;
                    let resp = resp.described(c.url()).on_hover_ui(|ui| connection_tooltip(ui, c));
                    // Open in another tab: a dot, like the tab's own.
                    if !current && self.tab_with(&c.name).is_some() {
                        ui.painter().circle_filled(Pos2::new(rect.right() - 10.0, rect.center().y), 3.5, status(&ctx).success);
                    }
                    if resp.clicked() && !current {
                        self.open_connection(c.clone(), &ctx, false);
                    }
                    let in_tab = self.tab_with(&c.name).is_some();
                    let mut todo: Option<u8> = None;
                    rivet_menu::context(&resp, |m| {
                        if m.item(t!("conn-connect"), "", true) {
                            todo = Some(0);
                        }
                        if !in_tab && m.item(t!("conn-connect-tab"), "", true) {
                            todo = Some(1);
                        }
                        if m.item(t!("conn-edit"), "", true) {
                            todo = Some(2);
                        }
                        if c.protocol == Protocol::Sftp && m.item(t!("conn-copy-ssh"), "", true) {
                            todo = Some(3);
                        }
                        m.menu(t!("conn-move"), |m| {
                            if m.radio(t!("conn-category-none"), "", c.category.is_none()) {
                                move_to = Some((c.name.clone(), None));
                            }
                            if !cats.is_empty() {
                                m.separator();
                            }
                            for k in &cats {
                                let on = c.category.as_deref().is_some_and(|x| x.eq_ignore_ascii_case(k));
                                if m.radio(k, "", on) {
                                    move_to = Some((c.name.clone(), Some(k.clone())));
                                }
                            }
                            m.separator();
                            if m.item(t!("conn-new-category"), "", true) {
                                ask_new = Some(c.name.clone());
                            }
                        });
                        m.separator();
                        if m.item(t!("conn-remove"), "", true) {
                            todo = Some(4);
                        }
                    });
                    match todo {
                        Some(0) => self.open_connection(c.clone(), &ctx, false),
                        Some(1) => self.open_connection(c.clone(), &ctx, true),
                        Some(2) => self.form = Some(Form::from(c)),
                        Some(3) => {
                            let cmd = format!("rivet-ftp ssh {}", c.alias());
                            ctx.copy_text(cmd.clone());
                            self.say(t!("said-copied-command", command = cmd.as_str()), false);
                        }
                        Some(4) => {
                            if let Some(gone) = self.store.remove(&c.name) {
                                match self.store.save() {
                                    Ok(()) => self.say(t!("said-removed", name = gone.name.as_str()), false),
                                    Err(e) => self.say(t!("said-cant-save", error = e.to_string()), true),
                                }
                            }
                        }
                        _ => {}
                    }
                    ui.add_space(2.0);
                }
            }
        });
        if let Some(k) = fold {
            if let Some(i) = self.s.collapsed.iter().position(|x| x.eq_ignore_ascii_case(&k)) {
                self.s.collapsed.remove(i);
            } else {
                self.s.collapsed.push(k);
            }
            self.s.save();
        }
        if let Some((conn, cat)) = move_to {
            self.set_category(&conn, cat);
        }
        if let Some(conn) = ask_new {
            self.prompt = Some(Prompt::NewCategory(conn, String::new()));
        }
        if let Some(k) = rename {
            self.prompt = Some(Prompt::RenameCategory(k.clone(), k));
        }
        if let Some(k) = new_in {
            let mut f = Form::blank();
            f.category = k;
            self.form = Some(f);
        }
    }

    pub(super) fn draw_pane(&mut self, ui: &mut egui::Ui, side: Side, rect: Rect) {
        let ctx = ui.ctx().clone();
        let v = ui.visuals().clone();
        let retro = rivet_look::style::retro(&ctx);
        let rect = card(ui.painter(), rect, &v, retro);
        if self.focus == side {
            // Retro: the pane with the keyboard is outlined in the accent instead of ink.
            let line = if retro { Stroke::new(2.0, v.selection.bg_fill) } else { Stroke::new(1.0, v.selection.bg_fill.gamma_multiply(0.55)) };
            ui.painter().rect_stroke(rect, corner(retro, r_lg()), line, egui::StrokeKind::Inside);
        }
        let inner = rect.shrink2(Vec2::new(10.0, 8.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::top_down(egui::Align::Min)));
        let ui = &mut child;

        // Header: which side, the filter, up, refresh, and the folder.
        let title = match side {
            Side::Local => t!("pane-local").to_string(),
            Side::Remote => self.conn.as_ref().map(|c| c.title()).unwrap_or_else(|| t!("pane-server").into()),
        };
        let live = side == Side::Local || (self.browse.is_some() && !self.connecting);
        ui.horizontal(|ui| {
            ui.set_min_height(toolbar::SMALL_BUTTON.y);
            // The server's state, as a dot before its name: green connected, amber
            // connecting, grey not connected.
            if side == Side::Remote {
                let (dot, state) = match (&self.conn, self.connecting) {
                    (Some(_), true) => (status(&ctx).warning, t!("state-connecting")),
                    (Some(_), false) => (status(&ctx).success, t!("state-connected")),
                    (None, _) => (v.weak_text_color(), t!("state-not-connected")),
                };
                let (r, resp) = ui.allocate_exact_size(Vec2::new(12.0, 18.0), Sense::hover());
                ui.painter().circle_filled(r.center(), 4.0, dot);
                let tip = match &self.conn {
                    Some(c) => t!("state-at", state = state, address = c.url()),
                    None => state.to_string(),
                };
                let title_resp = ui.label(egui::RichText::new(title).strong());
                resp.union(title_resp).on_hover_text(tip);
            } else {
                ui.label(egui::RichText::new(title).strong());
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if live {
                    if toolbar::icon_button(ui, Glyph::Refresh, t!("tip-refresh"), &self.tip(t!("tip-refresh"), super::menus::Cmd::Refresh), true, false, true, toolbar::SMALL_BUTTON).clicked() {
                        self.reload(side);
                    }
                    if toolbar::icon_button(ui, Glyph::Up, t!("toolbar-up"), &t!("tip-with-keys", tip = t!("tip-up"), keys = "Backspace"), true, false, true, toolbar::SMALL_BUTTON).clicked() {
                        self.go_up(side);
                    }
                    let find = self.named_icon(&ctx, &["edit-find-symbolic", "system-search-symbolic"]);
                    let w = (ui.available_width() - 8.0).clamp(0.0, 200.0);
                    if w >= 90.0 {
                        let hint = if side == Side::Local { t!("filter-local") } else { t!("filter-server") };
                        let pane = self.pane(side);
                        let out = rivet_look::search::SearchBox::new(&mut pane.filter, ("ftp-filter", side as u8), hint).width(w).size(toolbar::SMALL_BUTTON.y, 13.0).icon(find.as_ref()).show(ui);
                        if out.changed {
                            pane.refilter();
                        }
                    }
                }
            });
        });
        ui.add_space(2.0);
        if live {
            self.path_bar(ui, side);
        }
        ui.add_space(6.0);

        // Column headings.
        let row_w = ui.available_width();
        let cols = (row_w - 190.0, 80.0);
        let weak = v.weak_text_color();
        if live {
            use crate::listing::{Sort, SortCol};
            let now = self.pane_ref(side).sort;
            let mut sort = list::Sort { key: now.col, descending: now.desc };
            let columns = [
                list::Column { title: t!("column-name"), width: cols.0 + 6.0, sort: Some(SortCol::Name) },
                list::Column { title: t!("column-size"), width: cols.1, sort: Some(SortCol::Size) },
                list::Column { title: t!("column-modified"), width: (row_w - cols.0 - cols.1 - 6.0).max(0.0), sort: Some(SortCol::Modified) },
            ];
            if list::header(ui, &columns, &mut sort) {
                self.pane(side).resort(Sort { col: sort.key, desc: sort.descending });
            }
        } else {
            ui.allocate_space(Vec2::new(row_w, list::HEADER));
        }
        ui.add_space(2.0);

        let footer_h = 32.0;
        let list_rect = Rect::from_min_max(Pos2::new(inner.left(), ui.cursor().top()), Pos2::new(inner.right(), inner.bottom() - footer_h));

        // Empty states: (title, line), or a spinner while a slow folder is read.
        let pane = self.pane_ref(side);
        let mut spin = false;
        let message: Option<(String, String)> = if side == Side::Remote && self.browse.is_none() {
            Some((t!("state-not-connected").into(), t!("pane-not-connected-line").into()))
        } else if pane.loading && pane.entries.is_empty() {
            // A quick local read shows nothing rather than flashing a spinner.
            if pane.loading_since.is_some_and(|t| t.elapsed().as_secs_f32() < 0.25) {
                ctx.request_repaint_after(std::time::Duration::from_millis(250));
            } else {
                spin = true;
            }
            Some((String::new(), String::new()))
        } else if let Some(e) = &pane.error {
            Some((t!("pane-cant-open").into(), first_line(e).to_string()))
        } else if pane.entries.is_empty() && !pane.filter.trim().is_empty() {
            Some((t!("pane-no-match").into(), String::new()))
        } else if pane.entries.is_empty() {
            Some((t!("pane-empty").into(), String::new()))
        } else {
            None
        };
        // The list area: click to focus (and clear the selection), right-click for the menu.
        let bg = ui.interact(list_rect, egui::Id::unique(("pane-bg", side as u8)), Sense::click()).role(Role::ListBox, if side == Side::Local { t!("pane-local-name") } else { t!("pane-server-name") });
        rivet_look::a11y::ring_inside(&ctx, bg.id);
        ui.memory_mut(|m| m.set_focus_lock_filter(bg.id, egui::EventFilter { tab: false, horizontal_arrows: true, vertical_arrows: true, escape: false }));
        if bg.gained_focus() {
            self.focus = side;
        }
        if bg.clicked() {
            self.focus = side;
            self.pane(side).selected.clear();
        }
        if bg.secondary_clicked() {
            self.focus = side;
            self.pane(side).selected.clear();
        }
        rivet_menu::context(&bg, |m| self.pane_menu(m, side));
        if let Some((title, line)) = message {
            if spin {
                rivet_look::widgets::paint_spinner(ui, list_rect.center(), true);
            } else if !title.is_empty() {
                let mut eui = ui.new_child(egui::UiBuilder::new().max_rect(list_rect.shrink(12.0)).layout(egui::Layout::top_down(egui::Align::Center)));
                sidebar::empty(&mut eui, &title, &line);
            }
        } else {
            self.rows(ui, side, list_rect, cols);
        }

        // Dropped here from the other pane: send it across.
        if let Some(p) = egui::DragAndDrop::payload::<DragItems>(&ctx)
            && p.from != side
            && ctx.pointer_hover_pos().is_some_and(|pos| list_rect.contains(pos))
        {
            rivet_kit::wldrop::highlight(&ctx, list_rect, if side == Side::Remote { t!("drop-upload") } else { t!("drop-download") }, "");
            if ctx.input(|i| i.pointer.any_released()) {
                egui::DragAndDrop::clear_payload(&ctx);
                self.transfer_items(p.from, p.items.clone());
            }
        }

        // Footer: counts and the send button.
        let foot = Rect::from_min_max(Pos2::new(inner.left(), inner.bottom() - footer_h + 4.0), inner.max);
        let pane = self.pane_ref(side);
        let sel = pane.selected.len();
        let count = match (sel, pane.entries.len()) {
            (0, n) => t!("pane-items", count = n),
            (s, n) => t!("pane-selected", selected = s, count = n),
        };
        if self.browse.is_some() || side == Side::Local {
            ui.painter().text(Pos2::new(foot.left() + 2.0, foot.center().y), Align2::LEFT_CENTER, count, fonts::ui_font(12.0), weak);
        }
        let (label, arrow): (&str, &[&str]) = match side {
            Side::Local => (t!("send-upload"), &["go-next-symbolic", "go-next"]),
            Side::Remote => (t!("send-download"), &["go-previous-symbolic", "go-previous"]),
        };
        let arrow_tex = self.icon_named(&ctx, arrow);
        let can = sel > 0 && self.transfer.is_some();
        let text_w = ui.painter().layout_no_wrap(label.to_string(), egui::TextStyle::Button.resolve(ui.style()), Color32::WHITE).size().x;
        let bw = (text_w + 14.0 + ui.spacing().icon_spacing + ui.spacing().button_padding.x * 2.0 + 8.0).max(116.0);
        let br = Rect::from_min_size(Pos2::new(foot.right() - bw, foot.top()), Vec2::new(bw, foot.height() - 2.0));
        let mut bui = ui.new_child(egui::UiBuilder::new().max_rect(br));
        let (fill, text_c) = if can { (v.selection.bg_fill, v.selection.stroke.color) } else { (v.widgets.inactive.weak_bg_fill, weak) };
        let tip = if self.transfer.is_none() { t!("tip-connect-first") } else { t!("tip-select-first") };
        let text = egui::RichText::new(label).color(text_c);
        let button = match &arrow_tex {
            Some(t) => {
                let img = egui::Image::from_texture(t).fit_to_exact_size(Vec2::splat(14.0)).tint(text_c);
                if side == Side::Local { egui::Button::new(text).right_text(egui::Atom::from(img)) } else { egui::Button::image_and_text(img, text) }
            }
            None => egui::Button::new(text),
        };
        let b = bui.add_enabled(can, button.fill(fill).corner_radius(r_button()).min_size(br.size()));
        if b.on_disabled_hover_text(tip).clicked() {
            let items = self.pane_ref(side).selected_entries();
            self.transfer_items(side, items);
        }
    }

    fn path_bar(&mut self, ui: &mut egui::Ui, side: Side) {
        let v = ui.visuals().clone();
        let ctx = ui.ctx().clone();
        let mut go: Option<String> = None;
        let retro = rivet_look::style::retro(&ctx);
        let line = if retro { Stroke::new(1.5, retro_line(&v)) } else { Stroke::NONE };
        egui::Frame::new().fill(v.text_edit_bg_color()).corner_radius(corner(retro, r_md())).stroke(line).inner_margin(egui::Margin::symmetric(8, 3)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let pane = self.pane(side);
            if let Some(text) = pane.editing.as_mut() {
                let r = ui.add(egui::TextEdit::singleline(text).frame(egui::Frame::NONE).desired_width(f32::INFINITY)).accessible_name(t!("path-name"));
                if r.lost_focus() {
                    if ui.input(|i| i.key_pressed(Key::Enter)) {
                        go = Some(text.clone());
                    }
                    pane.editing = None;
                } else if !r.has_focus() {
                    r.request_focus();
                }
            } else {
                // The folder as steps, like Rivet's path bar: click one to go there; the current
                // folder is an accent pill; the empty end switches to typing a path.
                let path = pane.path.clone();
                let home = rivet_xdg::places::home().to_string_lossy().into_owned();
                let mut crumbs: Vec<(String, String, &str)> = Vec::new();
                let rest = if side == Side::Local && (path == home || path.starts_with(&format!("{home}/"))) {
                    crumbs.push((t!("crumb-home").into(), home.clone(), "user-home"));
                    path[home.len()..].to_string()
                } else {
                    crumbs.push((if side == Side::Local { t!("crumb-file-system").into() } else { "/".into() }, "/".into(), if side == Side::Local { "drive-harddisk" } else { "network-server" }));
                    path.clone()
                };
                let mut acc = crumbs[0].1.trim_end_matches('/').to_string();
                for part in rest.split('/').filter(|s| !s.is_empty()) {
                    acc.push('/');
                    acc.push_str(part);
                    crumbs.push((part.to_string(), acc.clone(), ""));
                }
                let last = crumbs.len() - 1;
                let icons: Vec<Option<egui::TextureHandle>> = crumbs.iter().map(|(_, _, i)| if i.is_empty() { None } else { self.named_icon(&ctx, &[&format!("{i}-symbolic"), i]) }).collect();
                let pane = self.pane(side);
                egui::ScrollArea::horizontal().id_salt(("crumbs", side as u8)).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).stick_to_right(true).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        for (i, (label, target, _)) in crumbs.iter().enumerate() {
                            let resp = toolbar::crumb(ui, icons[i].as_ref(), label, i == last);
                            if resp.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if resp.clicked() {
                                go = Some(target.clone());
                            }
                        }
                        let rest = ui.allocate_response(Vec2::new(ui.available_width().max(24.0), 22.0), Sense::click()).role(Role::Button, t!("path-type")).on_hover_cursor(egui::CursorIcon::Text);
                        if rest.clicked() {
                            pane.editing = Some(path.clone());
                        }
                    });
                });
            }
        });
        if let Some(p) = go {
            self.focus = side;
            match side {
                Side::Local => {
                    let p = expand(p.trim());
                    if p.is_dir() {
                        self.open_local(p.to_string_lossy().into_owned());
                    } else {
                        self.say(t!("said-no-folder", path = p.display().to_string()), true);
                    }
                }
                Side::Remote => {
                    let p = p.trim().to_string();
                    let p = if p.starts_with('/') { p } else { session::join(&self.remote.path, &p) };
                    self.open_remote(p);
                }
            }
        }
    }

    fn rows(&mut self, ui: &mut egui::Ui, side: Side, list_rect: Rect, cols: (f32, f32)) {
        let ctx = ui.ctx().clone();
        let v = ui.visuals().clone();
        let (name_w, size_w) = cols;
        let entries = std::sync::Arc::clone(&self.pane_ref(side).entries);
        let scroll_to = {
            let p = self.pane(side);
            let s = if p.scroll_to_cursor { p.cursor } else { None };
            p.scroll_to_cursor = false;
            s
        };
        let mut lui = ui.new_child(egui::UiBuilder::new().max_rect(list_rect));
        let mut clicked: Option<(usize, egui::Modifiers)> = None;
        let mut activated: Option<usize> = None;
        let mut drag_start: Option<usize> = None;
        egui::ScrollArea::vertical().id_salt(("rows", side as u8)).auto_shrink([false, false]).show_rows(&mut lui, ROW_H, entries.len(), |ui, range| {
            // Only rows in view are laid out, so one further away is scrolled to by where it
            // would be (the selected folder after going up, say).
            if let Some(i) = scroll_to.filter(|i| !range.contains(i)) {
                let stride = ROW_H + ui.spacing().item_spacing.y;
                let top = ui.max_rect().top() + (i as f32 - range.start as f32) * stride;
                ui.scroll_to_rect(Rect::from_min_size(Pos2::new(ui.max_rect().left(), top), Vec2::new(1.0, ROW_H)), None);
            }
            for i in range {
                let e = &entries[i];
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW_H), Sense::CLICK | Sense::DRAG);
                if scroll_to == Some(i) {
                    ui.scroll_to_rect(rect, None);
                }
                let selected = self.pane_ref(side).selected.contains(&e.name);
                let resp = resp.role(Role::ListBoxOption, e.name.as_str()).selected(selected);
                let resp = if e.is_dir { resp.described(t!("kind-folder")) } else { resp };
                if self.pane_ref(side).cursor == Some(i) {
                    ctx.accesskit_node_builder(egui::Id::unique(("pane-bg", side as u8)), |n| n.set_active_descendant(resp.id.accesskit_id()));
                    rivet_look::a11y::menu_at(&ctx, egui::Id::unique(("pane-bg", side as u8)), resp.rect.center());
                }
                // The one selected look (a tint with an accent edge), on the pane's surface.
                let ink = list::paint(ui.painter(), rect, &v, v.extreme_bg_color, selected, resp.hovered(), None);
                let (fg, weak) = (ink.text, ink.weak);
                if let Some(t) = self.icon(&ctx, e) {
                    let r = Rect::from_center_size(Pos2::new(rect.left() + 16.0, rect.center().y), Vec2::splat(16.0));
                    ui.painter().image(t.id(), r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                }
                let name_rect = Rect::from_min_max(Pos2::new(rect.left() + 32.0, rect.top()), Pos2::new(rect.left() + name_w - 8.0, rect.bottom()));
                let galley = ui.painter().layout_no_wrap(e.name.clone(), fonts::ui_font(13.0), fg);
                ui.painter().with_clip_rect(name_rect).galley(Pos2::new(name_rect.left(), rect.center().y - galley.size().y / 2.0), galley, fg);
                if !e.is_dir {
                    ui.painter().text(Pos2::new(rect.left() + name_w + size_w, rect.center().y), Align2::RIGHT_CENTER, fmt::size(e.size), fonts::ui_font(12.0), weak);
                }
                ui.painter().text(Pos2::new(rect.left() + name_w + size_w + 16.0, rect.center().y), Align2::LEFT_CENTER, crate::listing::shown_date(e), fonts::ui_font(12.0), weak);
                if resp.double_clicked() {
                    activated = Some(i);
                } else if resp.clicked() {
                    clicked = Some((i, ui.input(|inp| inp.modifiers)));
                } else if resp.secondary_clicked() {
                    // Right-click acts on the selection; a row outside it becomes the selection
                    // first (right away, so the menu below already names it).
                    self.focus = side;
                    if !selected {
                        let p = self.pane(side);
                        p.selected = [e.name.clone()].into();
                        p.anchor = Some(i);
                        p.cursor = Some(i);
                    }
                }
                if resp.drag_started() {
                    drag_start = Some(i);
                }
                rivet_menu::context(&resp, |m| self.pane_menu(m, side));
            }
        });
        if let Some((i, m)) = clicked {
            self.focus = side;
            let p = self.pane(side);
            let name = entries[i].name.clone();
            if m.command {
                if !p.selected.remove(&name) {
                    p.selected.insert(name);
                }
                p.anchor = Some(i);
            } else if m.shift {
                let a = p.anchor.unwrap_or(i);
                p.selected = (a.min(i)..=a.max(i)).map(|k| entries[k].name.clone()).collect();
            } else {
                p.selected = [name].into();
                p.anchor = Some(i);
            }
            p.cursor = Some(i);
        }
        if let Some(i) = activated {
            self.focus = side;
            let e = &entries[i];
            if e.is_dir || (e.is_link && side == Side::Remote) || self.s.double_click_sends {
                self.activate(side, e);
            }
        }
        if let Some(i) = drag_start {
            let p = self.pane(side);
            if !p.selected.contains(&entries[i].name) {
                p.selected = [entries[i].name.clone()].into();
            }
            let items = p.selected_entries();
            egui::DragAndDrop::set_payload(&ctx, DragItems { from: side, items });
        }
        // While dragging: what's being carried, under the pointer.
        if let Some(p) = egui::DragAndDrop::payload::<DragItems>(&ctx)
            && p.from == side
            && let Some(pos) = ctx.pointer_hover_pos()
        {
            let text = if p.items.len() == 1 { p.items[0].name.clone() } else { t!("items", count = p.items.len()) };
            let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::unique("drag-label")));
            let g = painter.layout_no_wrap(text, fonts::ui_font(12.5), v.selection.stroke.color);
            let r = Rect::from_min_size(pos + Vec2::new(14.0, 10.0), g.size() + Vec2::new(16.0, 8.0));
            if rivet_look::style::retro(&ctx) {
                painter.rect_filled(r.translate(Vec2::splat(3.0)), r_button(), retro_ink(&v));
                painter.rect_filled(r, r_button(), v.selection.bg_fill);
                painter.rect_stroke(r, r_button(), Stroke::new(1.5, retro_line(&v)), egui::StrokeKind::Inside);
            } else {
                painter.rect_filled(r, r_sm(), v.selection.bg_fill);
            }
            painter.galley(r.min + Vec2::new(8.0, 4.0), g, v.selection.stroke.color);
        }
    }

    /// The right-click menu: on the selection when there is one, else on the folder.
    pub(super) fn pane_menu(&mut self, m: &mut Menus, side: Side) {
        use super::menus::Cmd;
        let ctx = self.ctx.clone();
        let sel = self.pane_ref(side).selected_entries();
        let connected = self.transfer.is_some();
        let one_file = sel.len() == 1 && !sel[0].is_dir;
        let can = side == Side::Local || connected;
        if !sel.is_empty() {
            // ---- look at it
            if sel.iter().any(|e| !e.is_dir) && can && m.item(t!("action-preview"), "Space", true) {
                self.open_preview(side);
            }
            // ---- open
            if sel.len() == 1 && sel[0].is_dir && m.item(t!("item-open"), "", true) {
                self.activate(side, &sel[0]);
            }
            if side == Side::Local && one_file && m.item(t!("item-open"), "", true) {
                let path = std::path::Path::new(&self.local.path).join(&sel[0].name);
                let mime = self.mime.guess_by_name(&path).unwrap_or_else(|| "application/octet-stream".into());
                let apps = self.apps().to_vec();
                if let Err(e) = rivet_xdg::launch::open_default(&apps, &mime, &path) {
                    self.say(t!("said-cant-open-it", error = e.to_string()), true);
                }
            }
            if side == Side::Remote && one_file && connected {
                if m.item(t!("action-open_in_editor"), &self.shortcut_for(Cmd::EditRemote), true) {
                    self.edit_remote(&sel[0], None);
                }
                let apps = self.editors_for(&sel[0].name);
                m.menu(t!("item-open-with"), |m| {
                    if apps.is_empty() {
                        m.note(t!("item-no-apps"));
                    }
                    for a in apps {
                        if m.item(&a.name, "", true) {
                            self.edit_remote(&sel[0], Some(a.clone()));
                        }
                    }
                });
            }
            m.separator();
            // ---- send across
            let label = match (side, sel.len()) {
                (Side::Local, 1) => t!("item-upload-one", name = sel[0].name.as_str()),
                (Side::Local, n) => t!("item-upload-many", count = n),
                (Side::Remote, 1) => t!("item-download-one", name = sel[0].name.as_str()),
                (Side::Remote, n) => t!("item-download-many", count = n),
            };
            let sc = self.shortcut_for(if side == Side::Local { Cmd::Upload } else { Cmd::Download });
            if m.item(&label, &sc, connected) {
                self.transfer_items(side, sel.clone());
            }
            m.separator();
            // ---- about it
            if m.item(t!("action-copy_location"), "", true) {
                self.run(Cmd::CopyLocation, &ctx);
            }
            if m.item(t!("item-properties"), &self.shortcut_for(Cmd::Properties), true) {
                self.show_info(side);
            }
            m.separator();
            // ---- change it
            if m.item(t!("action-rename"), &self.shortcut_for(Cmd::Rename), sel.len() == 1 && can) {
                self.run(Cmd::Rename, &ctx);
            }
            if side == Side::Remote && m.item(t!("action-delete"), &self.shortcut_for(Cmd::Delete), connected) {
                self.run(Cmd::Delete, &ctx);
            }
            m.separator();
        }
        // ---- the folder
        if m.item(t!("item-new-folder"), &self.shortcut_for(Cmd::NewFolder), can) {
            self.prompt = Some(Prompt::NewFolder(side, String::new()));
        }
        if m.item(t!("item-reload"), &self.shortcut_for(Cmd::Refresh), can) {
            self.reload(side);
        }
        if sel.is_empty() && m.item(t!("item-select-all"), &self.shortcut_for(Cmd::SelectAll), can) {
            self.focus = side;
            self.run(Cmd::SelectAll, &ctx);
        }
        m.separator();
        if m.check(t!("action-hidden_files"), &self.shortcut_for(Cmd::ToggleHidden), self.s.show_hidden) {
            self.toggle_hidden();
        }
    }

    /// The transfer list under the panes: a card like theirs, with a heading that says how far
    /// the batch has got, then the transfers, the ones still to go first.
    pub(super) fn queue_panel(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let v = ui.visuals().clone();
        let st = status(&ctx);
        let weak = v.weak_text_color();
        let accent = v.selection.bg_fill;
        let retro = rivet_look::style::retro(&ctx);
        let full = ui.max_rect();
        let card = card(ui.painter(), full, &v, retro);
        // The card fills the panel, so the panel keeps its height whatever is in it.
        ui.advance_cursor_after_rect(full);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(card.shrink2(Vec2::new(10.0, 8.0))).layout(egui::Layout::top_down(egui::Align::Min)));
        let ui = &mut child;

        let n = self.queue.len();
        let waiting = self.queue.iter().filter(|j| j.state == JobState::Waiting).count();
        let failed = self.queue.iter().filter(|j| matches!(j.state, JobState::Failed(_))).count();
        let retryable = self.queue.iter().filter(|j| matches!(j.state, JobState::Failed(_)) && self.retry_here(j) == Some(true)).count();
        let done = n - waiting - failed;
        let running = self.queue.iter().find(|j| j.state == JobState::Waiting).map(|j| j.id);

        // The running one: note when it started, and how much has arrived with its speed over
        // the last few seconds (downloads only: sftp doesn't say how far an upload got).
        let mut current: Option<(u64, f64)> = None;
        if let Some(j) = self.queue.iter_mut().find(|j| Some(j.id) == running) {
            let now = std::time::Instant::now();
            j.started.get_or_insert(now);
            if let Some(got) = j.local_target.as_ref().and_then(|p| std::fs::metadata(p).ok()).map(|m| m.len()) {
                if j.samples.back().is_none_or(|(t, _)| now.duration_since(*t).as_millis() >= 250) {
                    j.samples.push_back((now, got));
                }
                while j.samples.len() > 2 && j.samples.front().is_some_and(|(t, _)| now.duration_since(*t).as_secs_f64() > 4.0) {
                    j.samples.pop_front();
                }
                let speed = match (j.samples.front(), j.samples.back()) {
                    (Some((t0, b0)), Some((t1, b1))) if t1 > t0 => (b1.saturating_sub(*b0)) as f64 / t1.duration_since(*t0).as_secs_f64(),
                    _ => 0.0,
                };
                current = Some((got, speed));
            }
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
        let current_frac = self.queue.iter().find(|j| Some(j.id) == running).and_then(|j| current.filter(|_| j.size > 0).map(|(got, _)| (got as f32 / j.size as f32).clamp(0.0, 1.0)));

        // Heading: what's left or how it went, the last message, and what can be done.
        let mut retry_failed = false;
        ui.horizontal(|ui| {
            ui.set_height(24.0);
            ui.label(egui::RichText::new(t!("queue-title")).strong());
            ui.spacing_mut().item_spacing.x = 6.0;
            if waiting > 0 {
                ui.label(egui::RichText::new(t!("queue-to-go", count = waiting)).color(weak));
            } else if done > 0 {
                ui.label(egui::RichText::new(t!("queue-done", count = done)).color(weak));
            }
            if failed > 0 {
                if waiting > 0 || done > 0 {
                    ui.label(egui::RichText::new("·").color(weak));
                }
                ui.label(egui::RichText::new(t!("queue-failed", count = failed)).color(st.danger));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let flat = |label: &str| egui::Button::new(label).frame_when_inactive(false).corner_radius(r_button());
                if waiting < n && ui.add(flat(t!("queue-clear"))).clicked() {
                    self.queue.retain(|j| j.state == JobState::Waiting);
                }
                if retryable > 0 && ui.add(flat(t!("queue-retry-failed"))).clicked() {
                    retry_failed = true;
                }
            });
        });
        // Clear Finished may just have shortened the list.
        let n = self.queue.len();
        // A line under the heading, which fills as the batch goes.
        if waiting > 0 {
            ui.add_space(2.0);
            let frac = ((n - waiting) as f32 + current_frac.unwrap_or(0.0)) / n as f32;
            rivet_look::widgets::progress_bar(ui, frac, 3.0, t!("queue-title"));
            ui.add_space(2.0);
        } else {
            ui.separator();
        }
        ui.add_space(2.0);
        self.edits_panel(ui);

        if n == 0 {
            sidebar::empty(ui, t!("queue-empty"), t!("queue-empty-line"));
            return;
        }

        // Still to go first, in the order they'll be sent, then finished ones, newest first.
        let order: Vec<usize> = (0..n).filter(|&i| self.queue[i].state == JobState::Waiting).chain((0..n).rev().filter(|&i| self.queue[i].state != JobState::Waiting)).collect();
        let icon = |me: &mut Self, names: &[&str]| me.icon_named(&ctx, names);
        let up = icon(self, &["go-up-symbolic", "go-up"]);
        let down = icon(self, &["go-down-symbolic", "go-down"]);
        let ok = icon(self, &["object-select-symbolic", "emblem-ok-symbolic"]);
        let bad = icon(self, &["dialog-error-symbolic", "dialog-warning-symbolic"]);
        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        let mut retry: Option<usize> = None;
        let mut remove: Option<usize> = None;
        // Only the rows in view are laid out, so thousands of transfers cost no more than a few.
        let row_h = 30.0;
        ui.spacing_mut().item_spacing.y = 0.0;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show_rows(ui, row_h, order.len(), |ui, range| {
            for &idx in &order[range] {
                let (name, is_dir) = (self.queue[idx].name.clone(), self.queue[idx].is_dir);
                let file_icon = self.icon(&ctx, &Entry { name, is_dir, ..Default::default() });
                let j = &self.queue[idx];
                let is_running = Some(j.id) == running;
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), row_h), Sense::click());
                list::paint(ui.painter(), rect, &v, v.extreme_bg_color, false, resp.hovered(), None);
                let p = ui.painter();
                let cy = rect.center().y;
                // Which way it goes, then what it is.
                let arrow_col = if is_running { accent } else { weak };
                match if j.dir == Dir::Up { &up } else { &down } {
                    Some(t) => {
                        p.image(t.id(), Rect::from_center_size(Pos2::new(rect.left() + 11.0, cy), Vec2::splat(13.0)), uv, arrow_col);
                    }
                    None => {
                        p.text(Pos2::new(rect.left() + 11.0, cy), Align2::CENTER_CENTER, if j.dir == Dir::Up { "↑" } else { "↓" }, fonts::ui_font(13.0), arrow_col);
                    }
                }
                if let Some(t) = &file_icon {
                    p.image(t.id(), Rect::from_center_size(Pos2::new(rect.left() + 32.0, cy), Vec2::splat(16.0)), uv, Color32::WHITE);
                }

                // The right side: how it's going, and a mark for done, failed or running.
                let mark = Pos2::new(rect.right() - 14.0, cy);
                let status_w = (rect.width() * 0.42).clamp(150.0, 320.0);
                let mut text_right = rect.right() - 30.0;
                let (text, col) = match &j.state {
                    JobState::Done => {
                        mark_icon(p, &ok, mark, st.success);
                        let what = if j.is_dir { t!("job-done").to_string() } else { fmt::size(j.size) };
                        let mut text = match j.took {
                            Some(took) => t!("job-took", what = what, time = fmt_secs(took.as_secs_f64())),
                            None => what,
                        };
                        if let Some(took) = j.took
                            && !j.is_dir
                            && took.as_secs_f64() > 0.2
                        {
                            text.push_str(&format!(" · {}", t!("job-speed", speed = fmt::size((j.size as f64 / took.as_secs_f64()) as u64))));
                        }
                        (text, weak)
                    }
                    JobState::Failed(e) => {
                        mark_icon(p, &bad, mark, st.danger);
                        if let Some(here) = self.retry_here(j) {
                            let b = Rect::from_min_max(Pos2::new(text_right - 76.0, rect.top() + 3.0), Pos2::new(text_right, rect.bottom() - 3.0));
                            // In a child of its own, so the button doesn't move the next row. Wide enough that Retry stays one word.
                            let button = ui.new_child(egui::UiBuilder::new().max_rect(b)).add_enabled(here, egui::Button::new(t!("job-retry")).wrap_mode(egui::TextWrapMode::Extend).corner_radius(r_button()));
                            let server = j.server.as_ref().map(|s| s.target()).unwrap_or_default();
                            if button.on_disabled_hover_text(t!("job-retry-elsewhere", server = server)).clicked() {
                                retry = Some(idx);
                            }
                            text_right = b.left() - 8.0;
                        }
                        (e.clone(), st.danger)
                    }
                    JobState::Waiting if is_running => {
                        rivet_look::widgets::paint_spinner(ui, mark, false);
                        let text = match (current, current_frac) {
                            // Downloads: how much has arrived, the speed and the time left.
                            (Some((got, speed)), Some(frac)) => {
                                let bar = Rect::from_min_max(Pos2::new(rect.left() + 4.0, rect.bottom() - 3.0), Pos2::new(rect.right() - 4.0, rect.bottom() - 1.0));
                                ui.painter().rect_filled(bar, r_xs(), v.widgets.noninteractive.bg_stroke.color);
                                ui.painter().rect_filled(Rect::from_min_size(bar.min, Vec2::new(bar.width() * frac, bar.height())), r_xs(), accent);
                                let mut text = t!("job-of", got = fmt::size(got.min(j.size)), total = fmt::size(j.size));
                                if speed > 0.0 {
                                    text.push_str(&format!(" · {} · {}", t!("job-speed", speed = fmt::size(speed as u64)), t!("job-left", time = fmt_secs(j.size.saturating_sub(got) as f64 / speed))));
                                }
                                text
                            }
                            // Uploads and folders: the time so far.
                            _ => {
                                let elapsed = fmt_secs(j.started.map(|t| t.elapsed().as_secs_f64()).unwrap_or(0.0));
                                if j.dir == Dir::Up { t!("job-uploading", time = elapsed) } else { t!("job-downloading", time = elapsed) }
                            }
                        };
                        (text, v.text_color())
                    }
                    JobState::Waiting => (t!("job-waiting").to_string(), weak),
                };
                let status_rect = Rect::from_min_max(Pos2::new(rect.right() - status_w, rect.top()), Pos2::new(text_right, rect.bottom()));
                let status_text = text.clone();
                let mut job = egui::text::LayoutJob::single_section(text, egui::TextFormat::simple(fonts::ui_font(12.0), col));
                job.wrap = egui::text::TextWrapping::truncate_at_width(status_rect.width().max(0.0));
                let g = ui.fonts_mut(|f| f.layout_job(job));
                ui.painter().galley(Pos2::new(status_rect.right() - g.size().x, cy - g.size().y / 2.0), g, col);

                // What and where: "report.pdf to /var/www", cut short before the status.
                let what_rect = Rect::from_min_max(Pos2::new(rect.left() + 48.0, rect.top()), Pos2::new(status_rect.left() - 12.0, rect.bottom()));
                let dest = if j.dir == Dir::Up { j.to_dir.clone() } else { rivet_xdg::text::tidy_path(std::path::Path::new(&j.to_dir)) };
                let mut job = egui::text::LayoutJob::default();
                job.append(&j.name, 0.0, egui::TextFormat::simple(fonts::ui_font(13.0), v.text_color()));
                job.append(&t!("job-to", folder = dest), 8.0, egui::TextFormat::simple(fonts::ui_font(12.0), weak));
                job.wrap = egui::text::TextWrapping::truncate_at_width(what_rect.width().max(0.0));
                let g = ui.fonts_mut(|f| f.layout_job(job));
                ui.painter().galley(Pos2::new(what_rect.left(), cy - g.size().y / 2.0), g, v.text_color());

                let tip = match &j.state {
                    JobState::Failed(e) => format!("{}\n\n{e}", t!("job-from-to", from = j.from.as_str(), to = j.to.as_str())),
                    _ => t!("job-from-to", from = j.from.as_str(), to = j.to.as_str()),
                };
                let resp = resp.role(Role::ListBoxOption, if j.dir == Dir::Up { t!("job-upload-name", name = j.name.as_str(), status = status_text) } else { t!("job-download-name", name = j.name.as_str(), status = status_text) });
                let finished = j.state != JobState::Waiting;
                let can_retry = matches!(j.state, JobState::Failed(_)) && self.retry_here(j) == Some(true);
                let resp = resp.on_hover_text(tip);
                if finished {
                    rivet_menu::context(&resp, |m| {
                        if can_retry && m.item(t!("job-retry"), "", true) {
                            retry = Some(idx);
                        }
                        if m.item(t!("job-remove"), "", true) {
                            remove = Some(idx);
                        }
                    });
                }
            }
        });
        if retry_failed {
            // Only those for the server connected now (retry_job checks).
            for i in 0..self.queue.len() {
                if matches!(self.queue[i].state, JobState::Failed(_)) {
                    self.retry_job(i);
                }
            }
        } else if let Some(i) = retry {
            self.retry_job(i);
        } else if let Some(i) = remove {
            self.queue.remove(i);
        }
    }
}

impl FtpApp {
    /// A symbolic icon from the icon theme, for tinting.
    pub(super) fn icon_named(&mut self, ctx: &egui::Context, names: &[&str]) -> Option<egui::TextureHandle> {
        self.named_icon(ctx, names)
    }
}

/// The corners of rows and boxes: Retro's, or `modern` in the Modern style.
pub(super) fn corner(retro: bool, modern: u8) -> u8 {
    if retro { r_button() } else { modern }
}

/// A pane's or the transfer list's card filling `rect`; gives the card's rect. In Retro it is a
/// sticker, outlined in ink, with a hard shadow inside `rect`.
fn card(p: &egui::Painter, rect: Rect, v: &egui::Visuals, retro: bool) -> Rect {
    if !retro {
        p.rect_filled(rect, r_lg(), v.extreme_bg_color);
        return rect;
    }
    let r = Rect::from_min_max(rect.min, rect.max - Vec2::splat(4.0));
    p.rect_filled(r.translate(Vec2::splat(4.0)), r_button(), retro_ink(v));
    p.rect_filled(r, r_button(), v.extreme_bg_color);
    p.rect_stroke(r, r_button(), Stroke::new(1.5, retro_line(v)), egui::StrokeKind::Inside);
    r
}

/// A category's header in the sidebar, like Rivet's section headers: a triangle that points
/// down when open, the name, and how many connections are in it (a dot when one is connected).
fn category_header(ui: &mut egui::Ui, name: &str, count: usize, open: bool, connected: bool) -> egui::Response {
    ui.add_space(8.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::click());
    let v = ui.visuals();
    let col = if resp.hovered() { v.strong_text_color() } else { v.text_color() };
    list::paint_disclosure(ui.painter(), Pos2::new(rect.left() + 10.0, rect.center().y), open, col);
    let right = rect.right() - 8.0;
    let n = ui.painter().text(Pos2::new(right, rect.center().y), Align2::RIGHT_CENTER, count.to_string(), fonts::ui_font(12.0), v.weak_text_color());
    if connected && !open {
        ui.painter().circle_filled(Pos2::new(n.left() - 10.0, rect.center().y), 3.5, status(ui.ctx()).success);
    }
    let text_rect = Rect::from_min_max(Pos2::new(rect.left() + 22.0, rect.top()), Pos2::new(n.left() - 18.0, rect.bottom()));
    ui.painter().with_clip_rect(text_rect).text(Pos2::new(text_rect.left(), rect.center().y), Align2::LEFT_CENTER, name, fonts::ui_font(13.5), col);
    ui.add_space(1.0);
    resp.role(Role::Button, t!("cat-name", name = name, count = count)).expanded(open).on_hover_text(if open { t!("cat-tip-open") } else { t!("cat-tip-closed") })
}

/// Everything about a saved connection, for its tooltip.
fn connection_tooltip(ui: &mut egui::Ui, c: &rivet_connections::Connection) {
    let weak = ui.visuals().weak_text_color();
    ui.label(egui::RichText::new(c.title()).strong());
    ui.add_space(2.0);
    egui::Grid::new(("conn-tip", c.name.as_str())).num_columns(2).spacing([12.0, 2.0]).show(ui, |ui| {
        let mut row = |k: &str, v: String| {
            ui.label(egui::RichText::new(k).color(weak));
            ui.label(v);
            ui.end_row();
        };
        row(t!("conn-tip-server"), c.target());
        row(t!("conn-tip-type"), t!("conn-tip-type-port", kind = c.protocol.scheme().to_uppercase(), port = c.port().to_string()));
        if let Some(k) = &c.key {
            row(t!("conn-tip-key"), std::path::Path::new(k).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| k.clone()));
        }
        if let Some(r) = &c.remote {
            row(t!("conn-tip-remote"), r.clone());
        }
        if let Some(l) = &c.local {
            row(t!("conn-tip-local"), l.clone());
        }
    });
    ui.add_space(2.0);
    ui.label(egui::RichText::new(c.url()).small().color(weak));
}

/// A transfer's state mark: a tinted symbolic icon, or a dot without one.
fn mark_icon(p: &egui::Painter, t: &Option<egui::TextureHandle>, at: Pos2, col: Color32) {
    match t {
        Some(t) => {
            p.image(t.id(), Rect::from_center_size(at, Vec2::splat(14.0)), Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), col);
        }
        None => {
            p.circle_filled(at, 3.5, col);
        }
    }
}

/// 75 → "1 min 15 s", 4 → "4 s", 0.3 → "under a second".
fn fmt_secs(s: f64) -> String {
    if !s.is_finite() || s < 1.0 {
        return t!("time-under-second").into();
    }
    let s = s.round() as u64;
    match s {
        0..=59 => t!("time-s", s = s),
        60..=3599 => t!("time-min-s", min = s / 60, s = s % 60),
        _ => t!("time-h-min", h = s / 3600, min = (s % 3600) / 60),
    }
}
