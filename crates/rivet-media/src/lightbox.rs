//! The light box: a full-window preview for pictures, videos, music covers and text, shared by
//! the Rivet apps. ← / → (or the side arrows) step through its items; Esc, Space or a click
//! outside closes it; Return opens the file.
//!
//! Pictures are drawn on the stage Rivet Long Shot uses (`crate::stage`): the wheel or a pinch zooms,
//! a double-click goes between fitting and 100%, and a zoomed picture can be dragged.
//!
//! The app gives it the items, the colors and the open button's label, and gets back
//! `Event`s: it decides what opening, choosing an app or closing means.

use eframe::egui::{self, Color32, Key, Pos2, Rect, Sense, Stroke, Vec2};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};

use rivet_look::highlight;
use rivet_look::theme::{paint_tex, r_lg, r_md, status};
use rivet_look::{fonts, palette};

use crate::preview::{self, Kind, Player, Preview};
use crate::stage::{Shown, Stage};

/// Pictures in the light box are loaded up to this size (longest edge, pixels).
const QUICK_PX: u32 = 2048;
const CACHE: usize = 7;

/// One file to show.
#[derive(Clone, Debug)]
pub struct Item {
    /// Where its bytes are on this computer (a downloaded copy for server files).
    pub path: PathBuf,
    pub name: String,
    pub mime: String,
    pub size: u64,
    /// False while the app is still fetching it (a spinner is shown).
    pub ready: bool,
}

/// Colors from the app's theme.
pub struct Look {
    pub accent: Color32,
    pub code_colors: highlight::Colors,
    pub code_bg: Color32,
}

/// The open button at the bottom: "Open with Image Viewer", with the app's icon; `choose`
/// adds the half that picks another app.
pub struct Opener {
    pub label: String,
    pub icon: Option<egui::TextureHandle>,
    pub choose: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// Stepped to this item.
    Moved(usize),
    Open,
    ChooseApp,
    Close,
}

struct Loaded {
    preview: Preview,
    tex: Option<egui::TextureHandle>,
}

pub struct LightBox {
    items: Vec<Item>,
    idx: usize,
    cache: HashMap<PathBuf, Option<Loaded>>,
    tx: Sender<(PathBuf, Preview)>,
    rx: Receiver<(PathBuf, Preview)>,
    player: Option<Player>,
    video_pos: f64,
    /// The coloured text: for this file, in these theme colours.
    highlighted: Option<(PathBuf, highlight::Colors, egui::text::LayoutJob)>,
    /// Where a picture is zoomed and moved to.
    stage: Stage,
}

/// Whether the light box can show something for this kind of file.
pub fn viewable(mime: &str) -> bool {
    preview::kind_of(mime) != Kind::Other
}

/// 1234567 → "1.2 MB"
fn human_size(n: u64) -> String {
    const U: [&str; 6] = ["bytes", "kB", "MB", "GB", "TB", "PB"];
    if n < 1000 {
        return if n == 1 { "1 byte".into() } else { format!("{n} bytes") };
    }
    let mut v = n as f64;
    let mut i = 0;
    while v >= 1000.0 && i < U.len() - 1 {
        v /= 1000.0;
        i += 1;
    }
    format!("{:.1} {}", v, U[i])
}

impl LightBox {
    pub fn new(items: Vec<Item>, idx: usize) -> LightBox {
        let (tx, rx) = channel();
        LightBox { idx: idx.min(items.len().saturating_sub(1)), items, cache: HashMap::new(), tx, rx, player: None, video_pos: 0.0, highlighted: None, stage: Stage::default() }
    }

    pub fn current(&self) -> &Item {
        &self.items[self.idx]
    }

    pub fn index(&self) -> usize {
        self.idx
    }

    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// The app finished fetching this file: load it now.
    pub fn set_ready(&mut self, path: &Path) {
        for it in &mut self.items {
            if it.path == path {
                it.ready = true;
            }
        }
        self.cache.remove(path);
    }

    /// Step to an item (also what the arrows do).
    pub fn go(&mut self, to: usize) {
        if to >= self.items.len() || to == self.idx {
            return;
        }
        self.idx = to;
        self.player = None;
        self.video_pos = 0.0;
        self.stage.reset();
    }

    /// Ask for a file's preview (once) on a background thread.
    fn request(&mut self, ctx: &egui::Context, i: usize) {
        let Some(e) = self.items.get(i) else { return };
        if !e.ready || self.cache.contains_key(&e.path) {
            return;
        }
        self.cache.insert(e.path.clone(), None);
        let (path, mime, size, tx, c) = (e.path.clone(), e.mime.clone(), e.size, self.tx.clone(), ctx.clone());
        std::thread::spawn(move || {
            let p = preview::load_px(&path, &mime, size, QUICK_PX);
            let _ = tx.send((path, p));
            c.request_repaint();
        });
    }

    fn poll(&mut self, ctx: &egui::Context) {
        while let Ok((path, mut p)) = self.rx.try_recv() {
            let tex = p.image.take().map(|img| ctx.load_texture(format!("quick:{}", path.display()), img, crate::stage::TEXTURE_OPTIONS));
            self.cache.insert(path, Some(Loaded { preview: p, tex }));
        }
        // Keep only the files around the current one.
        if self.cache.len() > CACHE {
            let keep: Vec<PathBuf> = (self.idx.saturating_sub(2)..(self.idx + 3).min(self.items.len())).map(|i| self.items[i].path.clone()).collect();
            self.cache.retain(|p, _| keep.contains(p));
        }
    }

    /// Draw it over everything and handle its keys (taken here so what's behind doesn't also
    /// react). The app acts on the events.
    pub fn show(&mut self, ctx: &egui::Context, look: &Look, opener: &Opener) -> Vec<Event> {
        let mut events = Vec::new();
        if self.items.is_empty() {
            events.push(Event::Close);
            return events;
        }
        let (accent, code_colors, code_bg) = (look.accent, look.code_colors, look.code_bg);
        let open_label = opener.label.clone();
        let app_icon = opener.icon.clone();
        self.poll(ctx);
        let (idx, n) = (self.idx, self.items.len());
        // Load the current file first, then its neighbours so stepping feels instant.
        self.request(ctx, idx);
        if idx + 1 < n {
            self.request(ctx, idx + 1);
        }
        if idx > 0 {
            self.request(ctx, idx - 1);
        }

        let (left, right, home, end, close, enter) = ctx.input_mut(|i| {
            (
                i.consume_key(egui::Modifiers::NONE, Key::ArrowLeft) || i.consume_key(egui::Modifiers::NONE, Key::ArrowUp),
                i.consume_key(egui::Modifiers::NONE, Key::ArrowRight) || i.consume_key(egui::Modifiers::NONE, Key::ArrowDown),
                i.consume_key(egui::Modifiers::NONE, Key::Home),
                i.consume_key(egui::Modifiers::NONE, Key::End),
                i.consume_key(egui::Modifiers::NONE, Key::Escape) || i.consume_key(egui::Modifiers::NONE, Key::Space),
                // Return opens the file, like the Open button.
                i.consume_key(egui::Modifiers::NONE, Key::Enter),
            )
        });

        let screen = ctx.content_rect();
        let mut go: Option<usize> = None;
        let mut shut = close;
        let mut open_with = enter;
        let mut choose_app = false;
        let mut toggle_play = false;
        let e = self.current().clone();
        let kind = preview::kind_of(&e.mime);
        let loaded = self.cache.get(&e.path).and_then(|l| l.as_ref());
        let tex = loaded.and_then(|l| l.tex.clone());
        let facts: Vec<(String, String)> = loaded.map(|l| l.preview.facts.clone()).unwrap_or_default();
        let text = loaded.and_then(|l| l.preview.text.clone());
        let duration = loaded.and_then(|l| l.preview.duration).unwrap_or(0.0);
        let dims = loaded.and_then(|l| l.preview.dims);
        let loading = loaded.is_none();

        // Muted inline video: pick up decoded frames.
        if let Some(player) = &mut self.player {
            if let Some(frame) = player.frame()
                && let Some(l) = self.cache.get_mut(&e.path).and_then(|l| l.as_mut())
                && let Some(t) = &mut l.tex
            {
                t.set(frame, egui::TextureOptions::LINEAR);
            }
            self.video_pos = player.position().min(duration.max(0.0));
            if player.ended {
                self.player = None;
                self.video_pos = 0.0;
            } else {
                ctx.request_repaint_after(Player::next_frame_in());
            }
        }
        let playing = self.player.is_some();
        let video_pos = self.video_pos;

        let highlighted = match (&text, &self.highlighted) {
            (Some(_), Some((p, c, job))) if *p == e.path && *c == code_colors => Some(job.clone()),
            _ => None,
        };
        let needs_highlight = text.is_some() && highlighted.is_none();

        let stage = &mut self.stage;
        egui::Area::new(egui::Id::unique("quick-view")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
            let v = ui.visuals().clone();
            ui.set_min_size(screen.size());
            // Dimmed backdrop; clicking it closes.
            let bg = ui.interact(screen, egui::Id::unique("quick-bg"), Sense::click());
            ui.painter().rect_filled(screen, 0.0, Color32::from_black_alpha(215));
            if bg.clicked() {
                shut = true;
            }
            let white = Color32::from_gray(235);
            let dim = Color32::from_gray(170);

            // ---- top: name, position and facts; close button
            let top = Rect::from_min_size(screen.min, Vec2::new(screen.width(), 64.0));
            ui.painter().text(Pos2::new(top.center().x, top.top() + 22.0), egui::Align2::CENTER_CENTER, &e.name, fonts::ui_font(15.0), white);
            let mut sub = vec![format!("{} of {}", idx + 1, n)];
            if let Some((_, d)) = facts.iter().find(|(k, _)| k == "Dimensions" || k == "Resolution") {
                sub.push(d.clone());
            }
            if let Some((_, d)) = facts.iter().find(|(k, _)| k == "Duration") {
                sub.push(d.clone());
            }
            sub.push(human_size(e.size));
            ui.painter().text(Pos2::new(top.center().x, top.top() + 44.0), egui::Align2::CENTER_CENTER, sub.join("  ·  "), fonts::ui_font(12.0), dim);
            let close_r = Rect::from_center_size(Pos2::new(top.right() - 32.0, top.top() + 30.0), Vec2::splat(34.0));
            let cresp = ui.interact(close_r, egui::Id::unique("quick-close"), Sense::click()).on_hover_text("Close (Esc)");
            if cresp.hovered() {
                ui.painter().circle_filled(close_r.center(), 17.0, status(ui.ctx()).danger);
            }
            let c = close_r.center();
            let st = Stroke::new(2.0, white);
            ui.painter().line_segment([c + Vec2::new(-6.0, -6.0), c + Vec2::new(6.0, 6.0)], st);
            ui.painter().line_segment([c + Vec2::new(6.0, -6.0), c + Vec2::new(-6.0, 6.0)], st);
            if cresp.clicked() {
                shut = true;
            }
            // ---- bottom: a split button like Peek's — "Open with <app>" | choose another app.
            {
                let font = fonts::ui_font(13.5);
                let text_w = ui.painter().layout_no_wrap(open_label.clone(), font.clone(), white).size().x;
                let icon_w = if app_icon.is_some() { 26.0 } else { 0.0 };
                let chev_w = if opener.choose { 38.0 } else { 0.0 };
                let main_w = 14.0 + icon_w + text_w + 16.0;
                let full = Rect::from_center_size(Pos2::new(screen.center().x, screen.bottom() - 30.0), Vec2::new(main_w + chev_w, 36.0));
                let main_r = Rect::from_min_max(full.min, Pos2::new(full.left() + main_w, full.bottom()));
                let chev_r = Rect::from_min_max(Pos2::new(main_r.right(), full.top()), full.max);
                let mresp = ui.interact(main_r, egui::Id::unique("quick-open"), Sense::click());
                let cresp = opener.choose.then(|| ui.interact(chev_r, egui::Id::unique("quick-open-with"), Sense::click()));
                // Accent-tinted, solid. Retro outlines it in ink with a hard shadow and the 4 px corner.
                let retro = rivet_look::style::retro(ui.ctx());
                let rad = if retro { rivet_look::theme::r_button() } else { r_md() };
                let base = palette::mix(Color32::from_gray(24), accent, 0.42);
                let hover = palette::mix(Color32::from_gray(24), accent, 0.6);
                let border = if retro { Stroke::new(1.5, rivet_look::theme::retro_line(&v)) } else { Stroke::new(1.0, accent.gamma_multiply(0.85)) };
                if retro {
                    ui.painter().rect_filled(full.translate(Vec2::splat(3.0)), rad, rivet_look::theme::retro_ink(&v));
                }
                ui.painter().rect_filled(full, rad, base);
                let main_corners = if opener.choose { egui::CornerRadius { nw: rad, sw: rad, ne: 0, se: 0 } } else { egui::CornerRadius::same(rad) };
                if mresp.hovered() {
                    ui.painter().rect_filled(main_r, main_corners, hover);
                }
                if cresp.as_ref().is_some_and(|r| r.hovered()) {
                    ui.painter().rect_filled(chev_r, egui::CornerRadius { nw: 0, sw: 0, ne: rad, se: rad }, hover);
                }
                ui.painter().rect_stroke(full, rad, border, egui::StrokeKind::Inside);
                if opener.choose {
                    ui.painter().line_segment([Pos2::new(chev_r.left(), full.top() + 1.0), Pos2::new(chev_r.left(), full.bottom() - 1.0)], border);
                }
                let mut x = main_r.left() + 14.0;
                if let Some(t) = &app_icon {
                    paint_tex(ui.painter(), t, Rect::from_center_size(Pos2::new(x + 9.0, full.center().y), Vec2::splat(18.0)), Color32::WHITE);
                    x += icon_w;
                }
                ui.painter().text(Pos2::new(x, full.center().y), egui::Align2::LEFT_CENTER, &open_label, font, Color32::WHITE);
                if let Some(cresp) = cresp {
                    // The apps grid: pick another application.
                    let c = chev_r.center();
                    for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                        ui.painter().rect_filled(Rect::from_center_size(c + Vec2::new(dx * 3.4, dy * 3.4), Vec2::splat(5.0)), 1.5, Color32::WHITE);
                    }
                    if cresp.on_hover_text("Open with another application…").clicked() {
                        choose_app = true;
                    }
                }
                if mresp.on_hover_text(format!("{open_label} (Return)")).clicked() {
                    open_with = true;
                }
            }

            // ---- the stage
            let stage_rect = Rect::from_min_max(Pos2::new(screen.left() + 84.0, top.bottom() + 6.0), Pos2::new(screen.right() - 84.0, screen.bottom() - 60.0));
            if let Some(t) = &tex
                && kind == Kind::Image
            {
                let [w, h] = t.size();
                let size = dims.unwrap_or([w as u32, h as u32]);
                stage.show(ui, stage_rect, Shown { texture: t, size, alpha: false, vector: false });
            } else if let Some(t) = &tex {
                let ppp = ui.ctx().pixels_per_point();
                let size = t.size_vec2() / ppp;
                let scale = (stage_rect.width() / size.x).min(stage_rect.height() / size.y).min(1.0);
                let r = Rect::from_center_size(stage_rect.center(), size * scale);
                // The picture itself doesn't close the light box.
                let iresp = ui.interact(r, egui::Id::unique("quick-image"), Sense::click());
                egui::Image::from_texture(t).corner_radius(if rivet_look::style::retro(ui.ctx()) { rivet_look::theme::r_button() } else { r_md() }).paint_at(ui, r);
                if kind == Kind::Video {
                    if !playing {
                        let c = r.center();
                        ui.painter().circle_filled(c, 34.0, Color32::from_black_alpha(if iresp.hovered() { 200 } else { 150 }));
                        let tri = vec![c + Vec2::new(-10.0, -16.0), c + Vec2::new(17.0, 0.0), c + Vec2::new(-10.0, 16.0)];
                        ui.painter().add(egui::Shape::convex_polygon(tri, white, Stroke::NONE));
                    }
                    // A thin progress line under the video.
                    if duration > 0.0 {
                        let bar = Rect::from_min_size(Pos2::new(r.left(), r.bottom() + 8.0), Vec2::new(r.width(), 3.0));
                        ui.painter().rect_filled(bar, 1.5, Color32::from_white_alpha(40));
                        let f = (video_pos / duration).clamp(0.0, 1.0) as f32;
                        ui.painter().rect_filled(Rect::from_min_size(bar.min, Vec2::new(bar.width() * f, 3.0)), 1.5, v.selection.bg_fill);
                    }
                    if iresp.on_hover_text(if playing { "Pause" } else { "Play (muted)" }).clicked() {
                        toggle_play = true;
                    }
                }
            } else if let Some(job) = &highlighted {
                let w = stage_rect.width().min(900.0);
                let card = Rect::from_center_size(stage_rect.center(), Vec2::new(w, stage_rect.height()));
                // Solid underneath: the theme's panel colour can be see-through.
                let card_r = if rivet_look::style::retro(ui.ctx()) { rivet_look::theme::r_button() } else { r_lg() };
                if rivet_look::style::retro(ui.ctx()) {
                    ui.painter().rect_filled(card.translate(Vec2::splat(4.0)), card_r, rivet_look::theme::retro_ink(&v));
                }
                ui.painter().rect_filled(card, card_r, v.extreme_bg_color);
                ui.painter().rect_filled(card, card_r, code_bg);
                if rivet_look::style::retro(ui.ctx()) {
                    ui.painter().rect_stroke(card, card_r, Stroke::new(1.5, rivet_look::theme::retro_frame(&v)), egui::StrokeKind::Inside);
                }
                let _ = ui.interact(card, egui::Id::unique("quick-text"), Sense::click());
                let mut cui = ui.new_child(egui::UiBuilder::new().max_rect(card.shrink(18.0)));
                egui::ScrollArea::both().id_salt("quick-text-scroll").show(&mut cui, |ui| {
                    ui.add(egui::Label::new(job.clone()).wrap_mode(egui::TextWrapMode::Extend));
                });
            } else if loading || needs_highlight {
                ui.put(Rect::from_center_size(stage_rect.center(), Vec2::splat(32.0)), egui::Spinner::new().size(32.0).color(white));
            } else {
                ui.painter().text(stage_rect.center(), egui::Align2::CENTER_CENTER, "No preview for this file", fonts::ui_font(14.0), dim);
            }

            // ---- side arrows
            for (dir, x) in [(-1i32, screen.left() + 42.0), (1, screen.right() - 42.0)] {
                let target = idx as i32 + dir;
                if target < 0 || target >= n as i32 {
                    continue;
                }
                let r = Rect::from_center_size(Pos2::new(x, stage_rect.center().y), Vec2::splat(48.0));
                let resp = ui.interact(r, egui::Id::unique(("quick-arrow", dir)), Sense::click());
                ui.painter().circle_filled(r.center(), 24.0, if resp.hovered() { Color32::from_white_alpha(52) } else { Color32::from_white_alpha(22) });
                let c = r.center() + Vec2::new(-3.0 * dir as f32, 0.0);
                let d = dir as f32;
                let st = Stroke::new(2.4, white);
                ui.painter().line_segment([c + Vec2::new(-4.0 * d, -9.0), c + Vec2::new(5.0 * d, 0.0)], st);
                ui.painter().line_segment([c + Vec2::new(5.0 * d, 0.0), c + Vec2::new(-4.0 * d, 9.0)], st);
                if resp.on_hover_text(if dir < 0 { "Previous (left arrow key)" } else { "Next (right arrow key)" }).clicked() {
                    go = Some(target as usize);
                }
            }
        });

        // Syntax-highlight text the first time it is shown.
        if needs_highlight {
            let job = highlight::layout(text.as_deref().unwrap_or(""), &e.name, &code_colors, egui::FontId::monospace(13.0));
            self.highlighted = Some((e.path.clone(), code_colors, job));
            ctx.request_repaint();
        }
        if toggle_play {
            if self.player.is_some() {
                if let Some(p) = self.player.take() {
                    self.video_pos = p.position();
                }
            } else if let Some([w, h]) = self.cache.get(&e.path).and_then(|l| l.as_ref()).and_then(|l| l.tex.as_ref()).map(|t| t.size()) {
                self.player = Player::start(&e.path, self.video_pos, (w & !1).max(2), (h & !1).max(2), ctx);
            }
        }
        if left && idx > 0 {
            go = Some(idx - 1);
        }
        if right && idx + 1 < n {
            go = Some(idx + 1);
        }
        if home {
            go = Some(0);
        }
        if end && n > 0 {
            go = Some(n - 1);
        }
        if let Some(i) = go
            && i != self.idx
        {
            self.go(i);
            ctx.request_repaint();
            events.push(Event::Moved(i));
        }
        if open_with {
            events.push(Event::Open);
        }
        if choose_app {
            events.push(Event::ChooseApp);
        }
        if shut || open_with || choose_app {
            events.push(Event::Close);
        }
        events
    }
}
