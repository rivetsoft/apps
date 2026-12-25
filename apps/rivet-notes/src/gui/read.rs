//! The reading view (Ctrl+Space): the open note as a rendered page over the window. Esc or
//! Ctrl+Space closes it. Links to other notes (`[[Name]]` or a relative `.md` path) open them
//! in place; Backspace goes back.

use rivet_i18n::t;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use eframe::egui::{self, Align2, Color32, Key, Pos2, Rect, Sense, Stroke, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::theme::{r_md, r_sm, r_xs};
use rivet_look::{builtin_icons, fonts, highlight, icons, palette, windows};

use super::*;
use crate::render::{self, Block, Inline, Style};

pub(super) struct Reading {
    /// Notes opened by following links, to go back to.
    back: Vec<PathBuf>,
    scroll_to: Option<f32>,
    offset: f32,
    viewport_h: f32,
    /// How far the page can scroll.
    max_offset: f32,
    images: HashMap<PathBuf, Option<egui::TextureHandle>>,
    win: windows::WinState,
}

/// The code blocks in `blocks`, those in lists and quotes too: (language, code).
fn code_blocks(blocks: &[Block], out: &mut Vec<(String, String)>) {
    for b in blocks {
        match b {
            Block::Code { lang, text } if !lang.is_empty() => out.push((lang.clone(), text.clone())),
            Block::Quote(inner) => code_blocks(inner, out),
            Block::List(items) => {
                for it in items {
                    code_blocks(&it.more, out);
                }
            }
            _ => {}
        }
    }
}

/// What a click in the page asks for.
enum Act {
    Url(String),
    Note(String),
    Tag(String),
    Copy(String),
}

/// How the page is drawn.
struct Pen<'a> {
    size: f32,
    /// Extra room between wrapped lines.
    gap: f32,
    fg: Color32,
    strong: Color32,
    /// Colored headings: H1 to H6.
    headings: Option<[Color32; 6]>,
    weak: Color32,
    accent: Color32,
    code_bg: Color32,
    colors: highlight::Colors,
    dir: PathBuf,
    images: &'a mut HashMap<PathBuf, Option<egui::TextureHandle>>,
    act: Option<Act>,
    /// The todo tags (super todos module on): their tasks show a due pill and flag, not text.
    todo_tags: Vec<String>,
    /// The words of the folded bullets still to draw, and how many carry them.
    folded: HashMap<String, usize>,
    /// Code blocks a plugin draws (API 3), by [crate::live::view_key].
    views: HashMap<u64, std::sync::Arc<rivet_ext::protocol::view::Node>>,
}

impl Pen<'_> {
    /// A heading's color: its level's when headings are colored, else the strong text color.
    fn heading(&self, level: u8) -> Color32 {
        self.headings.map_or(self.strong, |h| h[(level.max(1) as usize - 1).min(5)])
    }

    fn font(&self, scale: f32) -> egui::FontId {
        egui::FontId::new(self.size * scale, rivet_look::live::editor_family()) // check-app: allow (the note font the person picked; ui_font is the interface font)
    }
    fn mono(&self, scale: f32) -> egui::FontId {
        egui::FontId::monospace(self.size * 0.9 * scale)
    }

    fn rich(&self, text: &str, st: &Style, scale: f32) -> egui::RichText {
        let mut t = if st.code {
            egui::RichText::new(text).font(self.mono(scale)).background_color(self.code_bg)
        } else if st.bold {
            egui::RichText::new(text).font(egui::FontId::new(self.size * scale, rivet_look::live::editor_bold_family())) // check-app: allow (the note font the person picked; ui_font is the interface font)
        } else {
            egui::RichText::new(text).font(self.font(scale))
        };
        t = t.color(if st.bold { self.strong } else { self.fg });
        if st.bold {
            t = t.strong();
        }
        if st.italic {
            t = t.italics();
        }
        if st.strike {
            t = t.strikethrough();
        }
        t
    }

    /// One run of text, word by word so it wraps.
    fn words(&mut self, ui: &mut egui::Ui, text: &str, st: &Style, scale: f32, link: Option<&str>) {
        for w in text.split_inclusive(' ') {
            let rt = self.rich(w, st, scale);
            match link {
                Some(target) => {
                    let rt = rt.color(self.accent).underline();
                    let r = ui.add(egui::Label::new(rt).sense(Sense::click())).role(Role::Link, text).on_hover_cursor(egui::CursorIcon::PointingHand);
                    let r = if target.starts_with("[[") { r.on_hover_text(t!("read-open-link", name = target.trim_matches(['[', ']']))) } else { r.on_hover_text(target) };
                    if r.clicked() {
                        self.act = Some(if let Some(n) = target.strip_prefix("[[").and_then(|t| t.strip_suffix("]]")) {
                            Act::Note(n.to_string())
                        } else if target.contains("://") || target.starts_with("mailto:") {
                            Act::Url(target.to_string())
                        } else {
                            Act::Note(target.to_string())
                        });
                    }
                }
                None => {
                    ui.label(rt);
                }
            }
        }
    }

    /// A line (or paragraph) of inline Markdown, wrapping.
    fn line(&mut self, ui: &mut egui::Ui, text: &str, scale: f32) {
        self.line_in(ui, text, scale, true);
    }

    /// `wrap: false` keeps it on one line (table cells).
    fn line_in(&mut self, ui: &mut egui::Ui, text: &str, scale: f32, wrap: bool) {
        let parts = render::inlines(text);
        let gap = self.gap;
        let body = |ui: &mut egui::Ui, pen: &mut Self| {
            ui.spacing_mut().item_spacing = Vec2::new(0.0, gap);
            for p in &parts {
                match p {
                    Inline::Text(t, st) => pen.words(ui, t, st, scale, None),
                    Inline::Link(t, to, st) => pen.words(ui, t, st, scale, Some(to)),
                    Inline::Tag(t) => {
                        let rt = egui::RichText::new(format!("#{t}")).font(pen.font(scale * 0.92)).color(pen.accent).background_color(palette::mix(pen.code_bg, pen.accent, 0.18));
                        if ui.add(egui::Label::new(rt).sense(Sense::click())).role(Role::Link, t!("todos-tag", tag = t.as_str())).on_hover_text(t!("read-tag-tip")).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            pen.act = Some(Act::Tag(t.clone()));
                        }
                        ui.label(" ");
                    }
                    Inline::Image { alt, src } => pen.image(ui, alt, src),
                }
            }
        };
        if wrap {
            ui.horizontal_wrapped(|ui| body(ui, self));
        } else {
            ui.horizontal(|ui| body(ui, self));
        }
    }

    /// A picture next to the note (shown), or elsewhere (its description and a link).
    fn image(&mut self, ui: &mut egui::Ui, alt: &str, src: &str) {
        let local = !src.contains("://");
        if local {
            let path = self.dir.join(src.replace("%20", " "));
            let ctx = ui.ctx().clone();
            let max_w = ui.available_width().max(100.0);
            let tex = self.images.entry(path.clone()).or_insert_with(|| icons::load_picture(&path, 1600).map(|img| ctx.load_texture(format!("read:{}", path.display()), img, egui::TextureOptions::LINEAR))).clone();
            if let Some(t) = tex {
                let size = t.size_vec2() / ctx.pixels_per_point();
                let scale = (max_w / size.x).min(1.0);
                ui.add(egui::Image::from_texture(&t).fit_to_exact_size(size * scale).corner_radius(r_sm())).on_hover_text(alt);
                return;
            }
        }
        let label = if alt.is_empty() { src.to_string() } else { alt.to_string() };
        let rt = egui::RichText::new(t!("read-picture-shown", name = label.as_str())).font(self.font(0.9)).color(self.weak).background_color(self.code_bg);
        if ui.add(egui::Label::new(rt).sense(Sense::click())).role(Role::Link, t!("read-picture", name = label.as_str())).on_hover_text(src).clicked() && !local {
            self.act = Some(Act::Url(src.to_string()));
        }
    }

    fn blocks(&mut self, ui: &mut egui::Ui, blocks: &[Block]) {
        for b in blocks {
            self.block(ui, b);
        }
    }

    fn block(&mut self, ui: &mut egui::Ui, b: &Block) {
        let width = ui.available_width();
        match b {
            Block::Heading(n, t) => {
                let scale = [1.9, 1.5, 1.25, 1.1, 1.0, 0.92][(*n as usize - 1).min(5)];
                ui.add_space(if *n <= 2 { 14.0 } else { 8.0 });
                let (fg, strong) = (self.fg, self.strong);
                (self.fg, self.strong) = (self.heading(*n), self.heading(*n));
                self.line(ui, &format!("**{t}**"), scale);
                (self.fg, self.strong) = (fg, strong);
                if *n <= 2 {
                    ui.add_space(2.0);
                    let r = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover()).0;
                    ui.painter().line_segment([r.left_center(), r.right_center()], Stroke::new(1.0, palette::mix(self.code_bg, self.weak, 0.35)));
                }
                ui.add_space(6.0);
            }
            Block::Para(lines) => {
                // Soft line breaks join with a space; hard ones start a new line.
                let mut text = String::new();
                let mut groups = Vec::new();
                for (l, hard) in lines {
                    if !text.is_empty() {
                        text.push(' ');
                    }
                    text.push_str(l);
                    if *hard {
                        groups.push(std::mem::take(&mut text));
                    }
                }
                if !text.is_empty() {
                    groups.push(text);
                }
                for g in groups {
                    self.line(ui, &g, 1.0);
                }
                ui.add_space(10.0);
            }
            Block::Code { lang, text } if self.views.contains_key(&crate::live::view_key(lang, text)) => {
                // A plugin's view in place of the code, in the note's look.
                if let Some(node) = self.views.get(&crate::live::view_key(lang, text)) {
                    ui.add_space(4.0);
                    rivet_ext::ui::view(ui, node, super::live_edit::view_size(self.size));
                    ui.add_space(12.0);
                }
            }
            Block::Code { lang, text } => {
                let name = format!("code.{}", if lang.is_empty() { "txt" } else { lang.as_str() });
                let job = highlight::layout(text, &name, &self.colors, self.mono(1.0));
                let copy = text.clone();
                egui::Frame::NONE.fill(self.code_bg).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
                    ui.set_width(width - 28.0);
                    ui.horizontal(|ui| {
                        if !lang.is_empty() {
                            ui.label(egui::RichText::new(lang).small().color(self.weak));
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button(t!("text-copy")).on_hover_text(t!("read-copy-code")).clicked() {
                                self.act = Some(Act::Copy(copy.clone()));
                            }
                        });
                    });
                    egui::ScrollArea::horizontal().id_salt(("code", text.len(), text.as_ptr() as usize)).show(ui, |ui| {
                        ui.add(egui::Label::new(job).wrap_mode(egui::TextWrapMode::Extend));
                    });
                });
                ui.add_space(10.0);
            }
            Block::Quote(inner) => {
                let r = egui::Frame::NONE.inner_margin(egui::Margin { left: 16, right: 0, top: 2, bottom: 2 }).show(ui, |ui| {
                    ui.set_width(width - 16.0);
                    let fg = self.fg;
                    self.fg = self.weak;
                    self.blocks(ui, inner);
                    self.fg = fg;
                });
                let rr = r.response.rect;
                ui.painter().rect_filled(Rect::from_min_size(rr.min, Vec2::new(3.0, rr.height() - 8.0)), r_xs(), self.accent.gamma_multiply(0.7));
                ui.add_space(4.0);
            }
            Block::List(items) => {
                for it in items {
                    // An empty item is a bullet still to be written: nothing to show.
                    if it.text.trim().is_empty() && it.task.is_none() && it.sign.is_none() && it.number.is_none() && it.more.is_empty() {
                        continue;
                    }
                    let folded = match self.folded.get_mut(it.text.trim()) {
                        Some(n) if *n > 0 => {
                            *n -= 1;
                            true
                        }
                        _ => false,
                    };
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        // The editor's columns: each level one step in, the dot and the words at
                        // the same places in it.
                        use super::live_edit::{BULLET_DOT, BULLET_STEP, BULLET_TEXT};
                        ui.add_space(it.depth as f32 * BULLET_STEP * self.size);
                        let h = self.size * 1.3;
                        let (r, _) = ui.allocate_exact_size(Vec2::new(BULLET_TEXT * self.size, h), Sense::hover());
                        let c = Pos2::new(r.left() + BULLET_DOT * self.size, r.center().y + 2.0);
                        if folded {
                            // As the editor shows a folded bullet: an arrow pointing at it.
                            let a = Pos2::new(c.x - 12.0, c.y);
                            let k = 3.8;
                            ui.painter().add(egui::Shape::convex_polygon(vec![a + Vec2::new(-k * 0.6, -k), a + Vec2::new(k * 0.7, 0.0), a + Vec2::new(-k * 0.6, k)], self.weak, Stroke::NONE));
                        }
                        match (it.task, it.number) {
                            (None, _) if it.sign.is_some() => {
                                let sign = it.sign.unwrap_or(rivet_md::Sign::Note);
                                super::live_edit::sign_mark(ui.painter(), Rect::from_center_size(c, Vec2::splat(13.0)), sign, self.accent, self.weak);
                            }
                            (Some(done), _) => {
                                let b = Rect::from_center_size(c, Vec2::splat(13.0));
                                if done {
                                    ui.painter().rect_filled(b, rivet_look::theme::r_xs(), self.accent);
                                    let s = Stroke::new(1.6, Color32::WHITE);
                                    ui.painter().line_segment([c + Vec2::new(-3.5, 0.0), c + Vec2::new(-1.0, 2.8)], s);
                                    ui.painter().line_segment([c + Vec2::new(-1.0, 2.8), c + Vec2::new(3.8, -2.8)], s);
                                } else if it.doing {
                                    ui.painter().rect_stroke(b, rivet_look::theme::r_xs(), Stroke::new(1.3, self.accent), egui::StrokeKind::Inside);
                                    ui.painter().rect_filled(Rect::from_min_max(b.min, Pos2::new(b.center().x, b.max.y)).shrink(2.5), 1.5, self.accent);
                                } else {
                                    ui.painter().rect_stroke(b, rivet_look::theme::r_xs(), Stroke::new(1.2, self.weak), egui::StrokeKind::Inside);
                                }
                            }
                            (None, Some(n)) => {
                                ui.painter().text(Pos2::new(r.right() - 8.0, r.center().y), Align2::RIGHT_CENTER, format!("{n}."), self.font(0.95), self.weak);
                            }
                            (None, None) => {
                                // The editor's bullet, with its ring when folded.
                                if folded {
                                    ui.painter().circle_filled(c, (self.size * 0.45).max(6.5), self.weak.gamma_multiply(0.45));
                                }
                                ui.painter().circle_filled(c, (self.size * 0.17).max(2.2), self.accent);
                            }
                        }
                        // A super todo: its words and other tags, then its due date and flag.
                        let sup = it.task.and_then(|_| crate::tasks::parse_line(0, &format!("- [ ] {}", it.text))).filter(|t| !self.todo_tags.is_empty() && t.is_super(&self.todo_tags));
                        let words = match &sup {
                            Some(t) => {
                                let extra: Vec<String> = t.tags.iter().filter(|g| !self.todo_tags.contains(&g.to_lowercase())).map(|g| format!("#{g}")).collect();
                                if extra.is_empty() { t.title.clone() } else { format!("{} {}", t.title, extra.join(" ")) }
                            }
                            None => it.text.clone(),
                        };
                        let done = it.task == Some(true) || it.sign == Some(rivet_md::Sign::Cancelled);
                        let faint = matches!(it.sign, Some(rivet_md::Sign::Migrated | rivet_md::Sign::Scheduled));
                        let pills_w = sup.as_ref().map(|t| if t.due.is_some() { 120.0 } else { 0.0 } + if t.priority != crate::tasks::Priority::None { 24.0 } else { 0.0 }).unwrap_or(0.0);
                        let r = ui.vertical(|ui| {
                            ui.set_max_width((ui.available_width() - pills_w).max(80.0));
                            let (fg, strong) = (self.fg, self.strong);
                            if done || faint || it.quote {
                                self.fg = self.weak;
                            } else if it.heading > 0 {
                                (self.fg, self.strong) = (self.heading(it.heading), self.heading(it.heading));
                            }
                            // A heading's words at its size; a quote's beside its bar.
                            let scale = if it.heading > 0 { [1.9, 1.5, 1.25, 1.1, 1.0, 0.92][(it.heading as usize - 1).min(5)] } else { 1.0 };
                            let text = match (done, it.heading > 0) {
                                (true, _) => format!("~~{words}~~"),
                                (false, true) => format!("**{words}**"),
                                (false, false) if it.quote => format!("*{words}*"),
                                _ => words.clone(),
                            };
                            if it.quote {
                                let q = egui::Frame::NONE.inner_margin(egui::Margin { left: 12, ..Default::default() }).show(ui, |ui| self.line(ui, &text, scale));
                                let rr = q.response.rect;
                                ui.painter().rect_filled(Rect::from_min_size(rr.min, Vec2::new(3.0, rr.height())), r_xs(), self.accent.gamma_multiply(0.7));
                            } else {
                                self.line(ui, &text, scale);
                            }
                            (self.fg, self.strong) = (fg, strong);
                        });
                        if let Some(t) = sup {
                            let y = r.response.rect.top() + h / 2.0 + 2.0;
                            let mut x = r.response.rect.right() + 10.0;
                            if let Some(d) = t.due {
                                x = super::todos::due_pill(ui.painter(), Pos2::new(x, y), d, done, self.size).right() + 8.0;
                            }
                            if t.priority != crate::tasks::Priority::None {
                                super::todos::flag(ui.painter(), Pos2::new(x + 4.0, y), super::todos::priority_color(ui.ctx(), t.priority, self.weak));
                            }
                        }
                    });
                    // What's written under it (more paragraphs, code, quotes, tables), in line
                    // with its words.
                    if !it.more.is_empty() {
                        use super::live_edit::{BULLET_STEP, BULLET_TEXT};
                        let inset = (it.depth as f32 * BULLET_STEP + BULLET_TEXT) * self.size;
                        ui.add_space(4.0);
                        ui.horizontal_top(|ui| {
                            ui.add_space(inset);
                            ui.vertical(|ui| {
                                ui.set_width((ui.available_width()).max(80.0));
                                self.blocks(ui, &it.more);
                            });
                        });
                    }
                    ui.add_space(2.0);
                }
                ui.add_space(8.0);
            }
            Block::Table { head, rows } => {
                let line = palette::mix(self.code_bg, self.weak, 0.3);
                egui::Frame::NONE.stroke(Stroke::new(1.0, line)).corner_radius(r_sm()).inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
                    egui::ScrollArea::horizontal().id_salt(("table", head.join("|"))).show(ui, |ui| {
                        egui::Grid::new(("table-grid", head.join("|"))).striped(true).spacing([24.0, 8.0]).show(ui, |ui| {
                            for h in head {
                                ui.vertical(|ui| {
                                    let fg = self.fg;
                                    self.fg = self.strong;
                                    self.line_in(ui, &format!("**{h}**"), 1.0, false);
                                    self.fg = fg;
                                });
                            }
                            ui.end_row();
                            for row in rows {
                                for k in 0..head.len() {
                                    ui.vertical(|ui| self.line_in(ui, row.get(k).map(String::as_str).unwrap_or(""), 1.0, false));
                                }
                                ui.end_row();
                            }
                        });
                    });
                });
                ui.add_space(12.0);
            }
            Block::Rule => {
                ui.add_space(8.0);
                let r = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover()).0;
                ui.painter().line_segment([r.left_center(), r.right_center()], Stroke::new(1.0, palette::mix(self.code_bg, self.weak, 0.4)));
                ui.add_space(12.0);
            }
        }
    }
}

impl NotesApp {
    /// Open or close the reading view (Ctrl+Space).
    pub(super) fn toggle_reading(&mut self, ctx: &egui::Context) {
        if self.reading.is_some() {
            self.reading = None;
            return;
        }
        if self.doc.is_none() {
            return;
        }
        self.save_now();
        // The editor gives up the keyboard while the page is up.
        if let Some(id) = ctx.memory(|m| m.focused()) {
            ctx.memory_mut(|m| m.surrender_focus(id));
        }
        self.reading = Some(Reading { back: Vec::new(), scroll_to: Some(0.0), offset: 0.0, viewport_h: 400.0, max_offset: 0.0, images: HashMap::new(), win: windows::WinState::new(30, Vec2::new(900.0, 4000.0)) });
    }

    /// Find a note from a link: `Name` (a title or file name) or a path relative to `dir`.
    fn link_target(&self, target: &str, dir: &Path) -> Option<PathBuf> {
        let t = target.split('#').next().unwrap_or(target).replace("%20", " ");
        if t.is_empty() {
            return None;
        }
        // Other files beside the note (pictures, PDFs) open too.
        let p = dir.join(&t);
        if p.is_file() {
            return Some(p);
        }
        vault::resolve(&self.notes, &dir.join("_"), &t).map(|n| n.path.clone())
    }

    /// Draw the page (if open) and handle its keys.
    pub(super) fn reading_view(&mut self, ctx: &egui::Context) {
        let Some(mut rd) = self.reading.take() else { return };
        let Some(d) = self.doc.as_ref() else { return };
        // Keys: Esc and Ctrl+Space close; Backspace goes back; arrows and pages scroll. Not while
        // something else has the keyboard (the editor, beside the window, or a field).
        let free = ctx.memory(|m| m.focused()).is_none();
        let (esc, back, up, down, pgup, pgdn, home, end) = ctx.input_mut(|i| {
            if !free {
                return Default::default();
            }
            let none = egui::Modifiers::NONE;
            (
                i.consume_key(none, Key::Escape),
                i.consume_key(none, Key::Backspace) || i.consume_key(egui::Modifiers::ALT, Key::ArrowLeft),
                i.consume_key(none, Key::ArrowUp),
                i.consume_key(none, Key::ArrowDown),
                i.consume_key(none, Key::PageUp),
                i.consume_key(none, Key::PageDown) || i.consume_key(none, Key::Space),
                i.consume_key(none, Key::Home),
                i.consume_key(none, Key::End),
            )
        });
        if esc {
            return;
        }
        let step = 48.0;
        let page = (rd.viewport_h - 60.0).max(step);
        let delta = if up {
            -step
        } else if down {
            step
        } else if pgup {
            -page
        } else if pgdn {
            page
        } else {
            0.0
        };
        if delta != 0.0 {
            rd.scroll_to = Some((rd.offset + delta).clamp(0.0, rd.max_offset));
        }
        if home {
            rd.scroll_to = Some(0.0);
        }
        if end {
            rd.scroll_to = Some(rd.max_offset);
        }
        let path = d.path.clone();
        let fm = d.fm.clone();
        // Folded journal bullets stay folded here: what's under them is left out.
        let folds = self.folds.of(&path);
        let all = crate::outline::bullets(&d.body);
        let keys = crate::outline::keys(&d.body, &all);
        let journal = self.s.journal_blocks;
        let hidden = crate::outline::hidden_lines(&all, &keys, &|k, c| journal && super::journal::fold_of(&folds, k, c));
        let lines: Vec<&str> = d.body.split('\n').collect();
        let mut folded: HashMap<String, usize> = HashMap::new();
        for (b, k) in all.iter().zip(&keys) {
            if journal && b.children && !hidden.get(b.line).copied().unwrap_or(false) && super::journal::fold_of(&folds, k, b.collapsed) {
                // As the reading view has its words: without a heading's or quote's mark.
                let w = crate::outline::words(lines[b.line], b);
                let w = w.strip_prefix("> ").unwrap_or(if crate::live::heading_level(w) > 0 { w.trim_start_matches('#').trim() } else { w });
                *folded.entry(w.to_string()).or_default() += 1;
            }
        }
        // Zoomed into a bullet: its words are the title, and what's under it the page.
        let zoomed = d.zoom.as_deref().filter(|_| self.s.live_mode).and_then(|k| super::zoom::line_of(&d.body, k)).and_then(|z| all.iter().find(|b| b.line == z));
        let shown = |n: usize| !hidden.get(n).copied().unwrap_or(false) && zoomed.is_none_or(|z| n > z.line && n <= z.end);
        let cut = zoomed.and_then(|z| all.iter().find(|c| c.line > z.line && c.line <= z.end && c.depth == z.depth + 1)).map(|c| c.ws.clone()).unwrap_or_default();
        let body = lines.iter().enumerate().filter(|(n, _)| shown(*n)).map(|(_, l)| l.strip_prefix(cut.as_str()).unwrap_or(l)).collect::<Vec<_>>().join("\n");
        let zoom_title = zoomed.map(|z| crate::outline::words(lines[z.line], z).to_string());
        let blocks = render::parse(&body);
        // The code blocks a plugin draws: their views, asked for when they aren't in yet.
        let mut codes = Vec::new();
        code_blocks(&blocks, &mut codes);
        let langs = self.view_langs();
        let mut views = HashMap::new();
        for (lang, text) in codes.into_iter().filter(|(l, _)| langs.contains(&l.trim().to_lowercase())) {
            if let Some(v) = self.code_view(&lang, &text) {
                views.insert(crate::live::view_key(&lang, &text), v);
            }
        }
        let v = ctx.global_style().visuals.clone();
        let accent = self.look.accent(&self.choice());
        let code_bg = palette::mix(v.extreme_bg_color, v.text_color(), 0.06);
        let todo_tags = if self.s.super_todos { self.todo_tags() } else { Vec::new() };
        let mut pen = Pen {
            size: self.s.editor_size * fonts::scale(),
            gap: (self.s.editor_size * fonts::scale() * (self.s.line_spacing - 1.2)).max(2.0),
            fg: v.text_color(),
            strong: v.strong_text_color(),
            headings: self.heading_colors(&v),
            weak: v.weak_text_color(),
            accent,
            code_bg,
            colors: highlight::colors(v.text_color(), code_bg, accent, builtin_icons::derive_secondary(accent), builtin_icons::derive_tertiary(accent)),
            dir: path.parent().map(Path::to_path_buf).unwrap_or_default(),
            images: &mut rd.images,
            act: None,
            todo_tags,
            folded,
            views,
        };
        let title = zoom_title.clone().unwrap_or_else(|| fm.as_ref().and_then(|f| f.get("title")).map(|x| x.as_text()).filter(|t| !t.is_empty()).unwrap_or_else(|| path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()));
        let tags: Vec<String> = if zoom_title.is_some() { Vec::new() } else { fm.as_ref().map(|f| f.tags()).unwrap_or_default() };
        // Skip a first heading that only repeats the title.
        let blocks: &[Block] = match blocks.first() {
            Some(Block::Heading(1, t)) if *t == title => &blocks[1..],
            _ => &blocks,
        };
        let close_icon = self.icon(ctx, &["window-close-symbolic"], 14.0);
        let chrome = windows::Chrome { title: title.clone(), icon: None, close: close_icon, flush: true };
        let area = ctx.content_rect().shrink(24.0);
        let mut close = false;
        let mut go_back = back && !rd.back.is_empty();
        let has_back = !rd.back.is_empty();
        let mut win = std::mem::replace(&mut rd.win, windows::WinState::new(0, Vec2::ZERO));
        let scroll_to = rd.scroll_to.take();
        let mut scrolled = None;
        let shown = windows::show(ctx, &mut win, &chrome, area, Vec2::new(420.0, 300.0), |ui| {
            let mut sa = egui::ScrollArea::vertical().id_salt(("reading", path.to_string_lossy().into_owned())).auto_shrink([false, false]);
            if let Some(y) = scroll_to {
                sa = sa.vertical_scroll_offset(y);
            }
            let out = sa.show(ui, |ui| {
                // The page: a readable column in the middle of the window.
                let full = ui.available_width();
                let col = (full - 64.0).clamp(200.0, 720.0);
                ui.add_space(18.0);
                ui.horizontal_top(|ui| {
                    ui.add_space(((full - col) / 2.0).max(0.0));
                    ui.vertical(|ui| {
                        ui.set_width(col);
                        if has_back && ui.add(egui::Button::new(egui::RichText::new(t!("read-back")).color(pen.weak)).frame(false)).on_hover_text(t!("read-back-tip")).clicked() {
                            go_back = true;
                        }
                        ui.label(egui::RichText::new(&title).font(egui::FontId::new(pen.size * 2.1, rivet_look::live::editor_bold_family())).color(pen.strong)); // check-app: allow (the note font the person picked; ui_font is the interface font)
                        if !tags.is_empty() {
                            ui.add_space(4.0);
                            ui.horizontal_wrapped(|ui| {
                                for t in &tags {
                                    let rt = egui::RichText::new(format!("#{t}")).font(pen.font(0.85)).color(pen.accent).background_color(palette::mix(code_bg, accent, 0.18));
                                    if ui.add(egui::Label::new(rt).sense(Sense::click())).role(Role::Link, t!("todos-tag", tag = t.as_str())).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                        pen.act = Some(Act::Tag(t.clone()));
                                    }
                                }
                            });
                        }
                        ui.add_space(14.0);
                        if blocks.is_empty() {
                            ui.label(egui::RichText::new(t!("read-empty")).color(pen.weak));
                        }
                        pen.blocks(ui, blocks);
                    });
                });
                ui.add_space(40.0);
            });
            scrolled = Some((out.state.clamped_offset().y, out.inner_rect.height(), (out.content_size.y - out.inner_rect.height()).max(0.0)));
        });
        rd.win = win;
        if let Some((offset, viewport_h, max_offset)) = scrolled {
            rd.offset = offset;
            rd.viewport_h = viewport_h;
            rd.max_offset = max_offset;
        }
        if !shown.open {
            close = true;
        }
        let act = pen.act.take();
        let dir = pen.dir.clone();
        match act {
            // A note can come from someone else (a shared vault, a download), so its links
            // are held to what Mail's are.
            Some(Act::Url(u)) => match link_kind(&u, self.vault.as_deref(), &self.s.link_apps) {
                LinkKind::Open => {
                    let _ = rivet_xdg::launch::open_url(&u);
                }
                LinkKind::Ask(kind) => self.link_ask = Some(LinkAsk { url: u, kind, always: false }),
                LinkKind::RefusedFile(name) => self.note_msg = Some((t!("read-file-refused", name = name), true)),
                LinkKind::Refused => self.note_msg = Some((t!("read-link-refused").into(), true)),
            },
            Some(Act::Copy(t)) => {
                ctx.copy_text(t);
                self.note_msg = Some((t!("read-code-copied").into(), false));
            }
            Some(Act::Tag(t)) => {
                self.search = format!("#{t}");
                close = true;
            }
            Some(Act::Note(n)) => match self.link_target(&n, &dir) {
                Some(p) if p.extension().is_some_and(|x| x == "md" || x == "markdown") => {
                    rd.back.push(path.clone());
                    self.open_note(&p);
                    rd.scroll_to = Some(0.0);
                }
                Some(p) if file_opens(self.vault.as_deref(), &p) => {
                    let _ = rivet_xdg::launch::open_url(&p.to_string_lossy());
                }
                Some(p) => self.note_msg = Some((t!("read-file-refused", name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()), true)),
                None => self.note_msg = Some((t!("read-no-note", name = n.as_str()), true)),
            },
            None => {}
        }
        if go_back && let Some(p) = rd.back.pop() {
            self.open_note(&p);
            rd.scroll_to = Some(0.0);
        }
        if !close {
            self.reading = Some(rd);
        }
    }
}

/// A link to another app's kind of address, and whether "always" is ticked in its question.
pub(super) struct LinkAsk {
    url: String,
    kind: String,
    always: bool,
}

/// What a click on an address in a note does.
#[derive(Debug, PartialEq)]
enum LinkKind {
    /// Handed to the desktop.
    Open,
    /// Another app's kind of address (`zotero:`): the person is asked first.
    Ask(String),
    /// A `file:` address outside the vault, or of a file that opening would run.
    RefusedFile(String),
    /// One that runs something where it lands, or isn't an address.
    Refused,
}

/// A note can come from someone else (a shared vault, a download), so its links are sorted:
/// web, mail, phone and map links open, as in Mail; a `file:` address is held to the vault as
/// a linked file is; an address that is a script is refused; and any other app's kind is
/// asked about, until the person says to always open that kind (`always`).
fn link_kind(url: &str, vault: Option<&Path>, always: &[String]) -> LinkKind {
    let Some((kind, rest)) = url.trim().split_once(':') else { return LinkKind::Refused };
    let kind = kind.to_ascii_lowercase();
    let named = kind.starts_with(|c: char| c.is_ascii_lowercase()) && kind.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "+-.".contains(c));
    if !named || rest.is_empty() {
        return LinkKind::Refused;
    }
    if rivet_html::opens_outside(url.trim()) {
        return LinkKind::Open;
    }
    match kind.as_str() {
        "file" => {
            let path = PathBuf::from(percent_decoded(rest.strip_prefix("//").unwrap_or(rest).split(['#', '?']).next().unwrap_or_default()));
            if file_opens(vault, &path) { LinkKind::Open } else { LinkKind::RefusedFile(path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()) }
        }
        "javascript" | "vbscript" | "data" | "blob" | "about" | "view-source" => LinkKind::Refused,
        _ if always.contains(&kind) => LinkKind::Open,
        _ => LinkKind::Ask(kind),
    }
}

/// `%20` and the like as the bytes they stand for.
fn percent_decoded(text: &str) -> String {
    let b = text.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = (b[i] == b'%').then(|| text.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok())).flatten();
        match hex {
            Some(byte) => {
                out.push(byte);
                i += 3;
            }
            None => {
                out.push(b[i]);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

impl NotesApp {
    /// The question before a link to another app's kind of address opens, with a box to
    /// tick to stop being asked about that kind.
    pub(super) fn link_question(&mut self, ctx: &egui::Context) {
        let Some(mut ask) = self.link_ask.take() else { return };
        let shown: String = if ask.url.chars().count() > 80 { ask.url.chars().take(79).chain(['…']).collect() } else { ask.url.clone() };
        let q = rivet_look::dialog::Question::new(t!("read-link-ask-title"), t!("read-link-ask-open")).line(&shown);
        let always = t!("read-link-ask-always", kind = ask.kind.as_str());
        let answer = rivet_look::dialog::confirm_with(ctx, "notes-link-ask", &q, |ui| {
            rivet_look::widgets::checkbox(ui, &mut ask.always, None, &always);
        });
        match answer {
            Some(rivet_look::dialog::Answer::Yes) => {
                if ask.always && !self.s.link_apps.contains(&ask.kind) {
                    self.s.link_apps.push(ask.kind.clone());
                    self.s.save();
                }
                let _ = rivet_xdg::launch::open_url(&ask.url);
            }
            Some(rivet_look::dialog::Answer::No) => {}
            None => self.link_ask = Some(ask),
        }
    }
}

/// Whether a file a note links to is handed to the desktop: one inside the vault (where a
/// link, `../` or a full path really leads), and not one that opening would run.
fn file_opens(vault: Option<&Path>, file: &Path) -> bool {
    let (Some(Ok(vault)), Ok(file)) = (vault.map(std::fs::canonicalize), std::fs::canonicalize(file)) else { return false };
    file.starts_with(&vault) && !rivet_xdg::launch::runs_when_opened(&file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())
}

#[cfg(test)]
mod link_tests {
    use super::*;

    /// A note's link to a file opens what is in the vault and is a document; not a file
    /// outside it (by `../`, a full path or a link planted in the vault), nor a launcher.
    #[test]
    fn linked_files_stay_in_the_vault() {
        let dir = std::env::temp_dir().join(format!("rivet-notes-links-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let vault = dir.join("vault");
        std::fs::create_dir_all(vault.join("Trips")).unwrap();
        std::fs::write(vault.join("Trips/tickets.pdf"), "%PDF").unwrap();
        std::fs::write(vault.join("Trips/run me.desktop"), "[Desktop Entry]").unwrap();
        std::fs::write(vault.join("Trips/page.html"), "<script>").unwrap();
        std::fs::write(vault.join("Trips/README"), "x").unwrap();
        std::fs::write(dir.join("keys.txt"), "secret").unwrap();
        std::os::unix::fs::symlink(dir.join("keys.txt"), vault.join("Trips/map.txt")).unwrap();

        let v = Some(vault.as_path());
        assert!(file_opens(v, &vault.join("Trips/tickets.pdf")));
        assert!(file_opens(v, &vault.join("Trips/../Trips/tickets.pdf")));
        assert!(!file_opens(v, &vault.join("Trips/../../keys.txt")));
        assert!(!file_opens(v, &dir.join("keys.txt")));
        assert!(!file_opens(v, &vault.join("Trips/map.txt")));
        assert!(!file_opens(v, &vault.join("Trips/run me.desktop")));
        assert!(!file_opens(v, &vault.join("Trips/page.html")));
        assert!(!file_opens(v, &vault.join("Trips/README")));
        assert!(!file_opens(None, &vault.join("Trips/tickets.pdf")));

        // Addresses: the ones Mail opens open; another app's kind is asked about until the
        // person says always; a file address is held to the vault; a script is refused.
        let always = ["zotero".to_string()];
        let kind = |url: &str| link_kind(url, v, &always);
        assert_eq!(kind("https://example.org/a?b#c"), LinkKind::Open);
        assert_eq!(kind("mailto:sam@example.org"), LinkKind::Open);
        assert_eq!(kind("obsidian://open?vault=Work"), LinkKind::Ask("obsidian".into()));
        assert_eq!(kind("Obsidian://open"), LinkKind::Ask("obsidian".into()));
        assert_eq!(kind("zotero://select/items/1_ABC"), LinkKind::Open);
        assert_eq!(kind("ZOTERO://select"), LinkKind::Open);
        assert_eq!(link_kind("zotero://select", v, &[]), LinkKind::Ask("zotero".into()));
        assert_eq!(kind(&format!("file://{}", vault.join("Trips/tickets.pdf").display())), LinkKind::Open);
        assert_eq!(kind(&format!("file://{}/Trips/run%20me.desktop", vault.display())), LinkKind::RefusedFile("run me.desktop".into()));
        assert_eq!(kind(&format!("file://{}", dir.join("keys.txt").display())), LinkKind::RefusedFile("keys.txt".into()));
        assert_eq!(kind("file:///etc/passwd"), LinkKind::RefusedFile("passwd".into()));
        assert_eq!(link_kind("file:///etc/passwd", v, &["file".to_string()]), LinkKind::RefusedFile("passwd".into()));
        for url in ["javascript:alert(1)", "JavaScript:alert(1)", "data:text/html,<script>", "vbscript:x", "no address", "://x", "zotero:", "1x://y", "a b://c"] {
            assert_eq!(kind(url), LinkKind::Refused, "{url}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
