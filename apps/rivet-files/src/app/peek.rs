//! The Peek panel: an optional side panel showing a large preview and the details
//! of the selected item (or the current folder). Pictures show big, videos play
//! inline (muted), music shows its cover, text files show their first lines.

use rivet_look::a11y::{Access, Role};
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver};
use std::time::SystemTime;

use super::{group_name, user_name, Action, RivetApp, r_md, r_sm};
use crate::fsops;
use rivet_i18n::{fmt, t};
use crate::model::Entry;
use crate::preview::{self, Kind, Player, Preview};

enum Loaded {
    File(Preview),
    /// (bytes, items, complete)
    Folder(u64, u64, bool, usize, usize),
}

#[derive(Default)]
pub(super) struct PeekState {
    /// What is shown: the path and its modification time (a change reloads it).
    key: Option<(PathBuf, Option<SystemTime>)>,
    rx: Option<Receiver<(PathBuf, Loaded)>>,
    preview: Option<Preview>,
    folder: Option<(u64, u64, bool)>,
    tex: Option<egui::TextureHandle>,
    player: Option<Player>,
    video_pos: f64,
    autoplay: bool,
    /// Direct children of a selected folder: (folders, files).
    counts: Option<(usize, usize)>,
    highlighted: Option<(u64, egui::text::LayoutJob)>,
    /// The open folder's own entry, for when nothing is selected: (its path, the folder's
    /// modification time when read, the entry). Reading it counts the folder's items, too
    /// costly for every frame in a large folder.
    here: Option<(PathBuf, Option<SystemTime>, Entry)>,
    /// A selection of several items summed up, and the selection it's for (see `selection_key`).
    many: Option<((u64, u64), Option<Many>)>,
    /// The details that need a system call, the item they are for (path, modification time,
    /// whether it is the open folder) and when they were read. They are read on a thread, so a
    /// slow disk or user database can't hold up drawing, and read again when they are more
    /// than a couple of seconds old on a frame that is drawn anyway, so what changes without
    /// touching the modification time (group, last opened, free space) catches up.
    facts: Option<(FactsKey, std::time::Instant, Facts)>,
    facts_rx: Option<Receiver<(FactsKey, Facts)>>,
}

type FactsKey = (PathBuf, Option<SystemTime>, bool);

struct Facts {
    created: Option<SystemTime>,
    accessed: Option<SystemTime>,
    owner: String,
    group: Option<String>,
    link: Option<String>,
    /// (total, free) bytes, for the open folder only.
    disk: Option<(u64, u64)>,
}

impl Facts {
    fn read(e: &Entry, here: bool) -> Facts {
        use std::os::unix::fs::MetadataExt;
        let meta = std::fs::metadata(&e.path).ok();
        Facts {
            created: meta.as_ref().and_then(|m| m.created().ok()),
            accessed: meta.as_ref().and_then(|m| m.accessed().ok()),
            owner: user_name(e.uid),
            group: meta.as_ref().map(|m| group_name(m.gid())),
            link: e.is_link.then(|| std::fs::read_link(&e.path).map(|p| p.display().to_string()).unwrap_or_default()),
            disk: if here { crate::places::disk_space(&e.path) } else { None },
        }
    }
}

/// Several selected items, summed up for Peek without copying them.
#[derive(Clone)]
struct Many {
    count: usize,
    /// The first three, drawn as a little stack.
    first: Vec<Entry>,
    folders: usize,
    files: usize,
    bytes: u64,
    /// The most common kinds, most first.
    kinds: Vec<(String, usize)>,
    newest: Option<SystemTime>,
    oldest: Option<SystemTime>,
}

impl PeekState {
    fn reset(&mut self) {
        *self = PeekState::default();
    }

    /// Stop video playback (when the panel closes or the window is busy elsewhere).
    pub(super) fn stop(&mut self) {
        if let Some(p) = self.player.take() {
            self.video_pos = p.position();
        }
    }
}

/// "Today, 2:32 PM", "Yesterday, 9:10 AM" or "Wed Nov 12, 2026, 11:45 PM" (24 hours and day first outside the US).
fn fmt_full(t: Option<SystemTime>) -> String {
    let Some(t) = t else { return "—".into() };
    let dt: chrono::DateTime<chrono::Local> = t.into();
    let today = chrono::Local::now().date_naive();
    let d = dt.date_naive();
    if d == today {
        t!("peek-today", time = fmt::time(&dt))
    } else if today.pred_opt() == Some(d) {
        t!("peek-yesterday", time = fmt::time(&dt))
    } else {
        // weekday_time is "{weekday} {time}" in every language Rivet has.
        let wt = fmt::weekday_time(&dt);
        let weekday = wt.strip_suffix(fmt::time(&dt).as_str()).unwrap_or(&wt).trim_end().to_string();
        t!("peek-date-time", weekday = weekday, date = fmt::date(&dt), time = fmt::time(&dt))
    }
}

/// "rwxr-xr-x"
fn mode_string(mode: u32) -> String {
    let mut s = String::new();
    for shift in [6, 3, 0] {
        for (bit, c) in [(4, 'r'), (2, 'w'), (1, 'x')] {
            s.push(if mode >> shift & bit != 0 { c } else { '-' });
        }
    }
    s
}

impl RivetApp {
    pub(super) fn peek_panel(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let fill = ctx.global_style().visuals.panel_fill;
        let margin = egui::Margin { left: 10, right: 12, top: 8, bottom: 10 };
        let panel = if self.s.peek_left { egui::Panel::left("peek") } else { egui::Panel::right("peek") };
        // Terminal mode: Peek is a box with its title in the top line.
        let term = self.s.terminal;
        let outer = if !term {
            egui::Margin::ZERO
        } else if self.s.peek_left {
            egui::Margin { left: 6, right: 3, top: 9, bottom: 5 }
        } else {
            egui::Margin { left: 3, right: 6, top: 9, bottom: 5 }
        };
        let mut frame = egui::Frame::NONE.fill(fill).inner_margin(margin).outer_margin(outer);
        if term {
            frame = frame.stroke(super::tui_line(&ctx.global_style().visuals)).inner_margin(egui::Margin { left: 8, right: 8, top: 10, bottom: 6 });
        }
        let resp = panel
            .show_separator_line(false)
            .resizable(true)
            .default_size(self.s.peek_width)
            .size_range(220.0..=640.0)
            .frame(frame)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| self.peek_contents(ui, ctx));
            });
        if term {
            super::tui_panel(ui, resp.response.rect, outer, t!("peek-title"));
        }
        rivet_look::a11y::name_panel_edge(ui, "peek", t!("peek-width"));
        let w = resp.response.rect.width();
        if (w - self.s.peek_width).abs() > 1.0 && ctx.input(|i| !i.pointer.any_down()) {
            self.s.peek_width = w;
            self.dirty_settings = true;
        }
    }

    fn peek_load(&mut self, ctx: &egui::Context, e: &Entry) {
        let key = (e.path.clone(), e.modified);
        if self.peek.key.as_ref() == Some(&key) {
            return;
        }
        self.peek.reset();
        self.peek.key = Some(key);
        let (tx, rx) = channel();
        let (path, mime, size, is_dir) = (e.path.clone(), e.mime.clone(), e.size, e.is_dir);
        let c = ctx.clone();
        std::thread::spawn(move || {
            let loaded = if is_dir {
                let (mut dirs, mut files) = (0, 0);
                for d in std::fs::read_dir(&path).into_iter().flatten().flatten() {
                    if d.file_type().is_ok_and(|t| t.is_dir()) { dirs += 1 } else { files += 1 }
                }
                let (bytes, items, done) = fsops::dir_size(&path, std::time::Instant::now() + std::time::Duration::from_millis(1500));
                Loaded::Folder(bytes, items, done, dirs, files)
            } else {
                Loaded::File(preview::load(&path, &mime, size))
            };
            let _ = tx.send((path, loaded));
            c.request_repaint();
        });
        self.peek.rx = Some(rx);
    }

    fn peek_poll(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.peek.rx else { return };
        let Ok((path, loaded)) = rx.try_recv() else { return };
        self.peek.rx = None;
        if self.peek.key.as_ref().map(|k| &k.0) != Some(&path) {
            return;
        }
        match loaded {
            Loaded::Folder(b, n, done, dirs, files) => {
                self.peek.folder = Some((b, n, done));
                self.peek.counts = Some((dirs, files));
            }
            Loaded::File(mut p) => {
                if let Some(img) = p.image.take() {
                    self.peek.tex = Some(ctx.load_texture(format!("peek:{}", path.display()), img, egui::TextureOptions::LINEAR));
                }
                self.peek.preview = Some(p);
                // Test hook for checks: start a video as soon as its frame is ready.
                if std::env::var_os("RIVET_PEEK_PLAY").is_some() && self.peek.tex.is_some() {
                    self.peek.autoplay = true;
                }
            }
        }
    }

    pub(super) fn peek_contents(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        self.peek_poll(ctx);
        let v = ui.visuals().clone();
        let weak = v.weak_text_color();
        let width = ui.available_width();
        ui.spacing_mut().item_spacing.y = 6.0;
        let card_fill = crate::palette::mix(v.panel_fill, v.extreme_bg_color, 0.55);

        let key = self.tab().selection_key();
        if self.tab().selected.len() > 1 && self.peek.many.as_ref().map(|m| m.0) != Some(key) {
            self.peek.many = Some((key, self.peek_summarise()));
        }
        if self.tab().selected.len() > 1
            && let Some((_, Some(many))) = self.peek.many.clone()
        {
            self.peek.stop();
            self.peek_many(ui, ctx, many, card_fill);
            return;
        }
        let one = self.tab().selected_entries().first().map(|e| (*e).clone());
        // One item, or the folder you're in when nothing is selected.
        let here = one.is_none();
        let entry = match one {
            Some(e) => Some(e),
            None => self.peek_here(),
        };
        let Some(e) = entry else {
            self.peek.stop();
            ui.add_space(30.0);
            ui.vertical_centered(|ui| ui.label(egui::RichText::new(t!("peek-nothing")).color(weak)));
            return;
        };
        if here {
            // The open folder: no folder-size walk (it may be your whole home).
            if self.peek.key.as_ref().map(|k| &k.0) != Some(&e.path) {
                self.peek.reset();
                self.peek.key = Some((e.path.clone(), e.modified));
            }
        } else {
            self.peek_load(ctx, &e);
        }
        let kind = if e.is_dir { Kind::Other } else { preview::kind_of(&e.mime) };

        // ---- the preview card (its height can be dragged with the grip under it)
        let tex = self.peek.tex.clone();
        let text = self.peek.preview.as_ref().and_then(|p| p.text.clone());
        let max_h = self.s.peek_preview_h;
        if let Some(t) = &tex {
            let [tw, th] = t.size();
            let aspect = tw as f32 / th.max(1) as f32;
            let h = (width / aspect).min(max_h).max(60.0);
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, h), if kind == Kind::Video { Sense::click() } else { Sense::hover() });
            let resp = if kind == Kind::Video { resp.role(Role::Button, t!("peek-play-video")) } else { resp };
            ui.painter().rect_filled(rect, r_md(), card_fill);
            let img_w = (h * aspect).min(width);
            let img_rect = Rect::from_center_size(rect.center(), Vec2::new(img_w, img_w / aspect));
            egui::Image::from_texture(t).corner_radius(r_md()).paint_at(ui, img_rect);
            if kind == Kind::Video {
                self.peek_video_controls(ui, ctx, &e, rect, resp);
            }
            self.peek_grip(ui, width);
        } else if let Some(text) = &text {
            let job = self.peek_highlighted(ui, &e, text);
            egui::Frame::NONE.fill(card_fill).corner_radius(r_md()).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
                ui.set_width(width - 20.0);
                egui::ScrollArea::vertical().id_salt("peek-text").max_height(max_h).auto_shrink([false, true]).show(ui, |ui| {
                    ui.add(egui::Label::new(job).wrap());
                });
            });
            self.peek_grip(ui, width);
        } else {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 150.0), Sense::hover());
            ui.painter().rect_filled(rect, r_md(), card_fill);
            if let Some(t) = self.entry_icon(ctx, &e, 96.0, false) {
                super::paint_tex(ui.painter(), &t, Rect::from_center_size(rect.center(), Vec2::splat(96.0)), Color32::WHITE);
            }
            if self.peek.rx.is_some() && kind != Kind::Other {
                rivet_look::widgets::paint_spinner(ui, rect.right_bottom() - Vec2::splat(17.0), false);
            }
            ui.add_space(4.0);
        }
        if let Some(note) = self.peek.preview.as_ref().and_then(|p| p.note.clone()) {
            ui.label(egui::RichText::new(note).small().color(weak));
        }

        // ---- name and a one-line summary
        ui.add_space(4.0);
        ui.add(egui::Label::new(egui::RichText::new(&e.name).size(16.0 * rivet_look::fonts::scale()).strong()).wrap());
        let desc = if e.is_dir { t!("peek-folder").to_string() } else { self.mime.describe(&e.mime) };
        let summary = if e.is_dir {
            match (here, self.peek.folder) {
                (true, _) => t!("peek-summary-items", kind = desc.as_str(), count = self.tab().visible.len()),
                (false, Some((bytes, ..))) => t!("peek-summary-size", kind = desc.as_str(), size = fmt::size(bytes)),
                _ => desc.clone(),
            }
        } else {
            t!("peek-summary-size", kind = desc.as_str(), size = fmt::size(e.size))
        };
        ui.label(egui::RichText::new(summary).color(weak));
        ui.add_space(6.0);

        // ---- actions: the main "Open with …" button, then small icon buttons
        self.peek_actions(ui, ctx, &e, here, width);

        // ---- details, grouped
        let facts_key = (e.path.clone(), e.modified, here);
        if let Some(rx) = &self.peek.facts_rx
            && let Ok((k, f)) = rx.try_recv()
        {
            self.peek.facts = Some((k, std::time::Instant::now(), f));
            self.peek.facts_rx = None;
        }
        let stale = self.peek.facts.as_ref().is_none_or(|(k, read, _)| *k != facts_key || read.elapsed() > std::time::Duration::from_secs(2));
        if stale && self.peek.facts_rx.is_none() {
            let (tx, rx) = channel();
            let (item, key, c) = (e.clone(), facts_key.clone(), ctx.clone());
            std::thread::spawn(move || {
                let facts = Facts::read(&item, key.2);
                let _ = tx.send((key, facts));
                c.request_repaint();
            });
            self.peek.facts_rx = Some(rx);
        }
        // The same item read before it last changed stands in until the new read arrives.
        let facts = self.peek.facts.as_ref().filter(|(k, ..)| k.0 == facts_key.0 && k.2 == facts_key.2).map(|(_, _, f)| f);
        // While a new item's details are read, their rows show a placeholder so the cards
        // keep their size.
        let loading = facts.is_none();
        let (link, created, accessed, owner, group, disk) = match facts {
            Some(f) => (f.link.clone(), f.created, f.accessed, f.owner.clone(), f.group.clone(), f.disk),
            None => (e.is_link.then(|| "…".to_string()), None, None, "…".to_string(), Some("…".to_string()), None),
        };
        let mut general: Vec<(String, String)> = Vec::new();
        general.push((t!("props-type").into(), if e.is_dir { t!("peek-folder").into() } else { format!("{desc}\n{}", e.mime) }));
        if e.is_dir {
            if here {
                let n = self.tab().visible.len();
                general.push((t!("props-contents-label").into(), t!("status-items", count = n)));
            } else {
                general.push((t!("props-contents-label").into(), match (self.peek.folder, &self.peek.counts) {
                    (Some((bytes, items, done)), Some((dirs, files))) => {
                        let inside = if done { t!("peek-inside", count = items, size = fmt::size(bytes)) } else { t!("peek-inside-more", count = items, size = fmt::size(bytes)) };
                        t!("peek-contents", folders = *dirs, files = *files, inside = inside)
                    }
                    _ => match e.child_count {
                        Some(c) => t!("peek-counting-items", count = c),
                        None => t!("props-counting").into(),
                    },
                }));
            }
        } else {
            general.push((t!("props-size").into(), if e.size >= 1000 { format!("{}\n{}", fmt::size(e.size), t!("props-bytes", count = e.size)) } else { fmt::size(e.size) }));
            if let Some(app) = crate::launch::default_app(&self.apps, &e.mime) {
                general.push((t!("peek-opens-with").into(), app.name.clone()));
            }
        }
        if let Some(target) = link {
            general.push((t!("props-link-to").into(), target));
        }
        let loc = if here { e.path.clone() } else { e.path.parent().map(|p| p.to_path_buf()).unwrap_or_default() };
        let home = crate::places::home();
        let loc_text = match loc.strip_prefix(&home) {
            Ok(r) if r.as_os_str().is_empty() => t!("place-home").to_string(),
            Ok(r) => format!("~/{}", r.display()),
            Err(_) => loc.display().to_string(),
        };
        general.push((t!("props-location").into(), loc_text));
        if let Some((origin, when)) = &e.trash_origin {
            general.push((t!("peek-deleted-from").into(), origin.parent().map(|p| p.display().to_string()).unwrap_or_default()));
            general.push((t!("column-deleted").into(), when.replace('T', " ")));
        }
        self.peek_section(ui, t!("props-general"), general, card_fill, width);

        if let Some(p) = &self.peek.preview
            && !p.facts.is_empty() {
                let title = match kind {
                    Kind::Image => t!("peek-picture"),
                    Kind::Video => t!("peek-video"),
                    Kind::Audio => t!("peek-audio"),
                    Kind::Text => t!("peek-text"),
                    Kind::Document => t!("peek-document"),
                    Kind::Other => t!("peek-details"),
                };
                let facts = p.facts.clone();
                self.peek_section(ui, title, facts, card_fill, width);
            }

        let mut dates = vec![(t!("props-modified").to_string(), fmt_full(e.modified))];
        if loading {
            dates.push((t!("props-created").into(), "…".into()));
            dates.push((t!("props-last-opened").into(), "…".into()));
        }
        if let Some(c) = created {
            dates.push((t!("props-created").into(), fmt_full(Some(c))));
        }
        if let Some(a) = accessed {
            dates.push((t!("props-last-opened").into(), fmt_full(Some(a))));
        }
        self.peek_section(ui, t!("props-dates"), dates, card_fill, width);

        let mut access = vec![(t!("props-owner").to_string(), owner)];
        if let Some(g) = group {
            access.push((t!("props-group").into(), g));
        }
        let can = |bits: u32| -> String {
            match (bits & 4 != 0, bits & 2 != 0) {
                (true, true) => t!("peek-read-write"),
                (true, false) => t!("peek-read-only"),
                (false, true) => t!("peek-write-only"),
                (false, false) => t!("peek-no-access"),
            }
            .to_string()
        };
        access.push((t!("peek-owner-can").into(), can(e.mode >> 6 & 7)));
        access.push((t!("peek-others-can").into(), can(e.mode & 7)));
        let mode = format!("{} ({:04o})", mode_string(e.mode), e.mode & 0o7777);
        let mode = if !e.is_dir && e.mode & 0o111 != 0 { t!("peek-mode-runs", mode = mode) } else { mode };
        access.push((t!("peek-mode").into(), mode));
        self.peek_section(ui, t!("props-access"), access, card_fill, width);

        if disk.is_some() || (loading && here) {
                ui.add_space(8.0);
                ui.label(egui::RichText::new(t!("peek-disk").to_uppercase()).size(10.5 * rivet_look::fonts::scale()).strong().color(weak));
                egui::Frame::NONE.fill(card_fill).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(10, 9)).show(ui, |ui| {
                    ui.set_width(width - 20.0);
                    let (total, free) = disk.unwrap_or((0, 0));
                    let used = total.saturating_sub(free);
                    let frac = if total > 0 { used as f32 / total as f32 } else { 0.0 };
                    rivet_look::widgets::progress_bar(ui, frac, 6.0, t!("peek-space-used"));
                    ui.add_space(2.0);
                    ui.label(if disk.is_some() { t!("peek-free-of", free = fmt::size(free), total = fmt::size(total)) } else { "…".to_string() });
                });
            }
        ui.add_space(8.0);
    }

    /// The text preview, colored from the theme (cached until the file or colors change).
    fn peek_highlighted(&mut self, ui: &egui::Ui, e: &Entry, text: &str) -> egui::text::LayoutJob {
        use std::hash::{Hash, Hasher};
        let v = ui.visuals();
        let (p, s, t) = self.theme_trio();
        let colors = crate::highlight::colors(v.text_color(), crate::palette::mix(v.panel_fill, v.extreme_bg_color, 0.55), p, s, t);
        let mut h = std::collections::hash_map::DefaultHasher::new();
        e.path.hash(&mut h);
        text.len().hash(&mut h);
        colors.hash(&mut h);
        let key = h.finish();
        if let Some((k, job)) = &self.peek.highlighted
            && *k == key {
                return job.clone();
            }
        let job = crate::highlight::layout(text, &e.name, &colors, egui::FontId::monospace(11.0));
        self.peek.highlighted = Some((key, job.clone()));
        job
    }

    /// A small grip under the preview: drag it to make the preview taller or shorter
    /// (double-click resets it).
    fn peek_grip(&mut self, ui: &mut egui::Ui, width: f32) {
        let (r, resp) = ui.allocate_exact_size(Vec2::new(width, 12.0), Sense::CLICK | Sense::DRAG);
        let resp = resp.role(Role::Splitter, t!("peek-resize"));
        let resp = resp.on_hover_cursor(egui::CursorIcon::ResizeVertical).on_hover_text(t!("peek-resize-tip"));
        let v = ui.visuals();
        let col = if resp.hovered() || resp.dragged() { v.selection.bg_fill } else { v.weak_text_color().gamma_multiply(0.45) };
        ui.painter().rect_filled(Rect::from_center_size(r.center(), Vec2::new(36.0, 4.0)), 2.0, col);
        if resp.dragged() {
            let dy = resp.drag_delta().y;
            if dy != 0.0 {
                self.s.peek_preview_h = (self.s.peek_preview_h + dy).clamp(100.0, 1200.0);
                self.dirty_settings = true;
            }
        }
        if resp.double_clicked() {
            self.s.peek_preview_h = crate::settings::PEEK_PREVIEW_H;
            self.dirty_settings = true;
        }
    }

    /// "Open with <app>" as the main button, then Copy location, Rename, Properties and Trash.
    fn peek_actions(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, e: &Entry, here: bool, width: f32) {
        let v = ui.visuals().clone();
        let in_trash = e.trash_origin.is_some();
        let app = if e.is_dir { None } else { crate::launch::default_app(&self.apps, &e.mime).map(|a| (a.name.clone(), a.icon.clone())) };
        let label = match (&app, e.is_dir, here) {
            (_, true, true) => crate::keys::OPEN_IN_TERMINAL.words().to_string(),
            (_, true, false) => t!("peek-open-folder").to_string(),
            (Some((name, _)), _, _) => t!("peek-open-with", app = name.as_str()),
            (None, _, _) => t!("menu-open").to_string(),
        };
        let app_icon = match &app {
            Some((_, icon)) if icon.starts_with('/') => self.icons.texture_from_path(ctx, std::path::Path::new(icon), (18.0 * ctx.pixels_per_point()) as u32),
            Some((_, icon)) => self.icons.app_texture(ctx, &[icon.as_str(), "application-x-executable"], super::icon_px(18.0 * ctx.pixels_per_point())),
            _ if e.is_dir && here => self.icon(ctx, &["utilities-terminal", "utilities-terminal-symbolic"], 18.0),
            _ => None,
        };
        let gap = 4.0;
        // The small buttons first, on the left …
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            let flat = std::mem::replace(&mut self.flat_buttons, true);
            if !in_trash {
                if self.tool_button(ui, ctx, &["edit-copy-symbolic", "edit-copy"], "⧉", "Copy location", true, false) {
                    ctx.copy_text(e.path.display().to_string());
                    self.flash(t!("flash-location-copied"));
                }
                if !here {
                    if self.tool_button(ui, ctx, &["document-edit-symbolic", "edit-rename-symbolic", "text-editor-symbolic"], "✎", "Rename (F2)", true, false) {
                        self.pending.push(Action::Rename(e.path.clone()));
                    }
                    if self.tool_button(ui, ctx, &["user-trash-symbolic", "user-trash"], "🗑", "Move to Trash", true, false) {
                        self.pending.push(Action::Trash);
                    }
                }
            }
            if self.tool_button(ui, ctx, &["dialog-information-symbolic", "help-about-symbolic", "document-properties-symbolic"], "i", "Properties", true, false) {
                self.pending.push(Action::Properties(Some(e.path.clone())));
            }
            self.flat_buttons = flat;
        });
        // … then the main button (files and trashed items), full width below them.
        if e.is_dir && !in_trash {
            return;
        }
        let main_w = width;
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if !in_trash {
                // A split button: the left part opens with the default app, the chevron on
                // the right brings up the Open With window to pick another one.
                let split = !e.is_dir && !crate::places::in_flatpak();
                let (r, _) = ui.allocate_exact_size(Vec2::new(main_w, 30.0), Sense::hover());
                let chevron_w = if split { 30.0 } else { 0.0 };
                let main_r = Rect::from_min_max(r.min, Pos2::new(r.right() - chevron_w, r.bottom()));
                let chev_r = Rect::from_min_max(Pos2::new(main_r.right(), r.top()), r.max);
                let resp = ui.interact(main_r, ui.scope_id().with("peek-open"), Sense::click()).role(Role::Button, label.as_str());
                // The "glassy" selected-tile look (accent tint + soft accent border), like the
                // active toolbar buttons; app icons stay readable on it.
                let under = ui.visuals().panel_fill;
                let (base, border) = super::selected_tile(&v, under);
                let fg = rivet_look::theme::selected_text(&v, v.text_color());
                let hover = if rivet_look::theme::beige_drawn() { crate::palette::mix(base, fg, 0.12) } else { crate::palette::mix(under, v.selection.bg_fill, 0.42) };
                ui.painter().rect_filled(r, r_md(), base);
                let rad = r_md();
                if resp.hovered() {
                    let cr = if split { egui::CornerRadius { nw: rad, sw: rad, ne: 0, se: 0 } } else { egui::CornerRadius::same(rad) };
                    ui.painter().rect_filled(main_r, cr, hover);
                }
                if split {
                    let cresp = ui.interact(chev_r, ui.scope_id().with("peek-open-with"), Sense::click()).role(Role::Button, t!("peek-other-app"));
                    if cresp.hovered() {
                        ui.painter().rect_filled(chev_r, egui::CornerRadius { nw: 0, sw: 0, ne: rad, se: rad }, hover);
                    }
                    // divider: the full height, meeting the outline top and bottom
                    ui.painter().line_segment(
                        [Pos2::new(chev_r.left(), r.top() + border.width), Pos2::new(chev_r.left(), r.bottom() - border.width)],
                        border,
                    );
                    // An "apps" grid: this opens the app chooser rather than a drop-down list.
                    let c = chev_r.center();
                    for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                        let sq = Rect::from_center_size(c + Vec2::new(dx * 3.4, dy * 3.4), Vec2::splat(5.0));
                        ui.painter().rect_filled(sq, rivet_look::theme::r_xs(), fg);
                    }
                    if cresp.on_hover_text(t!("peek-other-app-tip")).clicked() {
                        self.pending.push(Action::OpenWithDialog(vec![e.path.clone()]));
                    }
                }
                let r = main_r;
                let mut x = r.left() + 10.0;
                if let Some(t) = &app_icon {
                    super::paint_tex(ui.painter(), t, Rect::from_center_size(Pos2::new(x + 9.0, r.center().y), Vec2::splat(18.0)), Color32::WHITE);
                    x += 26.0;
                }
                // "Open with Image Viewer" when it fits, otherwise just "Open" (the app shows on hover).
                let font = crate::fonts::ui_font(13.5);
                let fits = ui.painter().layout_no_wrap(label.clone(), font.clone(), fg).size().x <= r.right() - x - 10.0;
                let shown = if fits || e.is_dir { label.clone() } else { t!("menu-open").to_string() };
                let mut job = egui::text::LayoutJob::simple_singleline(shown, font, fg);
                job.wrap = egui::text::TextWrapping::truncate_at_width(r.right() - x - 8.0);
                let g = ui.painter().layout_job(job);
                ui.painter().galley(Pos2::new(x, r.center().y - g.size().y / 2.0), g, fg);
                ui.painter().rect_stroke(Rect::from_min_max(r.min, Pos2::new(r.right() + chevron_w, r.bottom())), r_md(), border, egui::StrokeKind::Inside);
                if resp.on_hover_text(&label).clicked() {
                    if e.is_dir && here {
                        self.pending.push(Action::Terminal(e.path.clone()));
                    } else {
                        self.pending.push(Action::Open(e.path.clone()));
                    }
                }
            } else {
                let restore = rivet_look::widgets::primary(ui, egui::Button::new(egui::RichText::new(t!("menu-restore")).color(v.selection.stroke.color))).min_size(Vec2::new(main_w, 30.0));
                if ui.add(restore).clicked() {
                    self.pending.push(Action::Restore);
                }
            }
        });
    }

    /// A titled card of label / value rows.
    fn peek_section(&mut self, ui: &mut egui::Ui, title: &str, rows: Vec<(String, String)>, card_fill: Color32, width: f32) {
        let weak = ui.visuals().weak_text_color();
        ui.add_space(8.0);
        ui.label(egui::RichText::new(title.to_uppercase()).size(10.5 * rivet_look::fonts::scale()).strong().color(weak));
        egui::Frame::NONE.fill(card_fill).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(10, 8)).show(ui, |ui| {
            ui.set_width(width - 20.0);
            let key_w = 84.0;
            egui::Grid::new(("peek", title)).num_columns(2).spacing([10.0, 6.0]).min_col_width(key_w).max_col_width((width - 20.0 - key_w - 10.0).max(60.0)).show(ui, |ui| {
                for (k, val) in rows {
                    ui.label(egui::RichText::new(k).color(weak));
                    // A second line (e.g. exact bytes, mime type) is shown smaller and dimmer.
                    match val.split_once('\n') {
                        Some((a, b)) => {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 1.0;
                                ui.add(egui::Label::new(a).wrap());
                                ui.add(egui::Label::new(egui::RichText::new(b).small().color(weak)).wrap());
                            });
                        }
                        None => {
                            ui.add(egui::Label::new(val).wrap());
                        }
                    }
                    ui.end_row();
                }
            });
        });
    }

    /// Play / pause, a seek bar and the time, over and under the video's preview card.
    fn peek_video_controls(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, e: &Entry, card: Rect, card_resp: egui::Response) {
        let duration = self.peek.preview.as_ref().and_then(|p| p.duration).unwrap_or(0.0);
        // Pick up decoded frames.
        if let Some(player) = &mut self.peek.player {
            if let Some(frame) = player.frame()
                && let Some(t) = &mut self.peek.tex {
                    t.set(frame, egui::TextureOptions::LINEAR);
                }
            self.peek.video_pos = player.position().min(duration.max(0.0));
            if player.ended {
                self.peek.player = None;
                self.peek.video_pos = 0.0;
            } else {
                ctx.request_repaint_after(Player::next_frame_in());
            }
        }
        let playing = self.peek.player.is_some();
        let mut toggle = card_resp.clicked() || std::mem::take(&mut self.peek.autoplay);
        // A round play button in the middle while paused.
        if !playing {
            let c = card.center();
            let hover = card_resp.hovered();
            ui.painter().circle_filled(c, 24.0, Color32::from_black_alpha(if hover { 190 } else { 140 }));
            let tri = vec![c + Vec2::new(-7.0, -11.0), c + Vec2::new(12.0, 0.0), c + Vec2::new(-7.0, 11.0)];
            ui.painter().add(egui::Shape::convex_polygon(tri, Color32::WHITE, Stroke::NONE));
        }
        // Under the card: play/pause, a seek bar, the time.
        let v = ui.visuals().clone();
        let mut seek: Option<f64> = None;
        ui.horizontal(|ui| {
            let (br, bresp) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
            let bresp = bresp.role(Role::Button, if playing { t!("peek-pause") } else { t!("peek-play") });
            if bresp.hovered() {
                ui.painter().rect_filled(br, r_sm(), v.widgets.hovered.weak_bg_fill);
            }
            let c = br.center();
            let col = v.text_color();
            if playing {
                for dx in [-3.0, 3.0] {
                    ui.painter().rect_filled(Rect::from_center_size(c + Vec2::new(dx, 0.0), Vec2::new(3.0, 11.0)), 1.0, col);
                }
            } else {
                let tri = vec![c + Vec2::new(-4.0, -6.0), c + Vec2::new(6.0, 0.0), c + Vec2::new(-4.0, 6.0)];
                ui.painter().add(egui::Shape::convex_polygon(tri, col, Stroke::NONE));
            }
            toggle |= bresp.on_hover_text(if playing { t!("peek-pause") } else { t!("peek-play-muted") }).clicked();
            let time = format!("{} / {}", preview::duration_text(self.peek.video_pos), preview::duration_text(duration));
            let tw = ui.painter().layout_no_wrap(time.clone(), crate::fonts::ui_font(11.5), col).size().x;
            let bar_w = (ui.available_width() - tw - 12.0).max(30.0);
            let (bar, bar_resp) = ui.allocate_exact_size(Vec2::new(bar_w, 22.0), Sense::click_and_drag());
            let bar_resp = bar_resp.role(Role::Slider, t!("peek-position"));
            bar_resp.ctx.accesskit_node_builder(bar_resp.id, |n| {
                n.set_numeric_value(self.peek.video_pos);
                n.set_min_numeric_value(0.0);
                n.set_max_numeric_value(duration);
                n.set_value(time.clone());
            });
            // With the keyboard on the bar, the arrows go 5 seconds back or forward.
            if bar_resp.has_focus() {
                let (back, fwd) = ui.input(|i| (i.key_pressed(egui::Key::ArrowLeft), i.key_pressed(egui::Key::ArrowRight)));
                if back || fwd {
                    seek = Some((self.peek.video_pos + if fwd { 5.0 } else { -5.0 }).clamp(0.0, duration));
                }
            }
            let track = Rect::from_center_size(bar.center(), Vec2::new(bar.width(), 4.0));
            ui.painter().rect_filled(track, rivet_look::theme::r_xs(), v.widgets.inactive.bg_fill);
            let frac = if duration > 0.0 { (self.peek.video_pos / duration).clamp(0.0, 1.0) as f32 } else { 0.0 };
            let done = Rect::from_min_max(track.min, Pos2::new(track.left() + track.width() * frac, track.bottom()));
            ui.painter().rect_filled(done, rivet_look::theme::r_xs(), v.selection.bg_fill);
            if bar_resp.hovered() || bar_resp.dragged() {
                ui.painter().circle_filled(Pos2::new(done.right(), track.center().y), 6.0, v.selection.bg_fill);
            }
            if (bar_resp.clicked() || bar_resp.drag_stopped())
                && let Some(p) = bar_resp.interact_pointer_pos() {
                    seek = Some((((p.x - track.left()) / track.width()).clamp(0.0, 1.0) as f64) * duration);
                }
            ui.label(egui::RichText::new(time).size(11.5 * rivet_look::fonts::scale()).color(v.weak_text_color()));
        });
        if let Some(pos) = seek {
            self.peek.video_pos = pos;
            if playing {
                self.peek_play(ctx, e);
            }
        } else if toggle {
            if playing {
                self.peek.stop();
            } else {
                self.peek_play(ctx, e);
            }
        }
    }

    fn peek_play(&mut self, ctx: &egui::Context, e: &Entry) {
        let Some(t) = &self.peek.tex else { return };
        let [w, h] = t.size();
        let (w, h) = (w & !1, h & !1);
        self.peek.player = None;
        self.peek.player = Player::start(&e.path, self.peek.video_pos, w.max(2), h.max(2), ctx);
        ctx.request_repaint();
    }

    /// Several items: their icons fanned out, and totals.
    /// The open folder's entry, read again only when the folder changes.
    fn peek_here(&mut self) -> Option<Entry> {
        let dir = self.current_dir()?;
        let mtime = self.tab().dir_mtime;
        match &self.peek.here {
            Some((p, m, e)) if *p == dir && *m == mtime => Some(e.clone()),
            _ => {
                let e = Entry::from_path(dir.clone(), &self.mime)?;
                self.peek.here = Some((dir, mtime, e.clone()));
                Some(e)
            }
        }
    }

    /// Sum up a selection of several items (`None` when fewer than two are shown).
    fn peek_summarise(&self) -> Option<Many> {
        let sel = self.tab().selected_entries();
        if sel.len() < 2 {
            return None;
        }
        let mut m = Many { count: sel.len(), first: sel.iter().take(3).map(|e| (*e).clone()).collect(), folders: 0, files: 0, bytes: 0, kinds: Vec::new(), newest: None, oldest: None };
        // Counted by file type first, then named: describing a type builds a string.
        let mut by_mime: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
        for e in &sel {
            if e.is_dir {
                m.folders += 1;
            } else {
                m.files += 1;
                m.bytes += e.size;
                *by_mime.entry(e.mime.as_str()).or_default() += 1;
            }
            if let Some(t) = e.modified {
                m.newest = Some(m.newest.map_or(t, |n| n.max(t)));
                m.oldest = Some(m.oldest.map_or(t, |o| o.min(t)));
            }
        }
        if m.folders > 0 {
            m.kinds.push((t!("peek-folder").into(), m.folders));
        }
        for (mime, n) in by_mime {
            let d = self.mime.describe(mime);
            match m.kinds.iter_mut().find(|(k, _)| *k == d) {
                Some((_, c)) => *c += n,
                None => m.kinds.push((d, n)),
            }
        }
        m.kinds.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        Some(m)
    }

    fn peek_many(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, many: Many, card_fill: Color32) {
        let v = ui.visuals().clone();
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 150.0), Sense::hover());
        ui.painter().rect_filled(rect, r_md(), card_fill);
        let shown: Vec<&Entry> = many.first.iter().collect();
        let n = shown.len() as f32;
        for (i, e) in shown.iter().enumerate().rev() {
            let off = (i as f32 - (n - 1.0) / 2.0) * 34.0;
            if let Some(t) = self.entry_texture(ctx, e, 80.0) {
                let r = Rect::from_center_size(rect.center() + Vec2::new(off, (i as f32) * -4.0), Vec2::splat(80.0));
                super::paint_tex(ui.painter(), &t, r, Color32::WHITE);
            }
        }
        ui.add_space(4.0);
        ui.label(egui::RichText::new(t!("peek-many-title", count = many.count)).size(16.0 * rivet_look::fonts::scale()).strong());
        let (folders, files) = (many.folders, many.files);
        let kind = match (folders > 0, files > 0) {
            (true, true) => "both",
            (true, false) => "folders",
            (false, true) => "files",
            (false, false) => "none",
        };
        ui.label(egui::RichText::new(t!("peek-many-summary", kind = kind, folders = folders, files = files)).color(v.weak_text_color()));
        let mut rows: Vec<(String, String)> = Vec::new();
        if files > 0 {
            rows.push((t!("props-size").into(), if folders > 0 { t!("peek-size-files-only", size = fmt::size(many.bytes)) } else { fmt::size(many.bytes) }));
        }
        // The most common kinds, e.g. "3 PNG image, 1 Folder".
        let kind_text: Vec<String> = many.kinds.iter().take(4).map(|(k, n)| format!("{n} × {k}")).collect();
        rows.push((t!("peek-kinds").into(), kind_text.join(", ")));
        rows.push((t!("peek-newest").into(), fmt_full(many.newest)));
        rows.push((t!("peek-oldest").into(), fmt_full(many.oldest)));
        let width = ui.available_width();
        self.peek_section(ui, t!("peek-selection"), rows, card_fill, width);
    }
}
