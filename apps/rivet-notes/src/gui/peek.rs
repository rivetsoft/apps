//! Peek (F11, or the button at the top right): a panel on the right about the open note — how
//! it's shown (full width or centered, properties above the text), the file, its dates and its
//! properties.

use rivet_i18n::t;
use std::collections::BTreeMap;
use std::time::SystemTime;

use eframe::egui::{self, Align2, Sense, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::fonts;
use rivet_look::theme::{r_md, r_sm};

use super::*;

/// The widest a centered note's text gets, in points.
pub(super) const CENTERED_WIDTH: f32 = 720.0;

impl NotesApp {
    /// The open note's backlinks, worked out again only when the note or the list changes.
    pub(super) fn backlinks_now(&mut self) -> Backlinks {
        let Some(d) = self.doc.as_ref() else { return Backlinks::default() };
        let path = d.path.clone();
        if let Some((p, g, list)) = &self.backlinks
            && *p == path
            && *g == self.notes_gen
        {
            return list.clone();
        }
        fn add(list: &mut Vec<Backlink>, n: &vault::Note, context: &str) {
            match list.iter_mut().find(|x| x.0 == n.path) {
                Some(x) => x.2.push(context.to_string()),
                None => list.push((n.path.clone(), n.title.clone(), vec![context.to_string()])),
            }
        }
        let mut out = Backlinks::default();
        // Each linked block by its first line in the note.
        let mut blocks: BTreeMap<usize, BlockLinks> = BTreeMap::new();
        for n in self.notes.iter().filter(|n| n.path != path) {
            let mut here = false;
            for l in &n.links {
                if vault::link_home(&self.notes, &n.path, &l.target, l.section.as_deref()).is_none_or(|t| t.path != path) {
                    continue;
                }
                here = true;
                let block = l.section.as_deref().and_then(|s| Some((s, crate::outline::find(&d.body, s)?, super::journal::card(&d.title_buf.clone().unwrap_or_default(), &d.body, s)?)));
                match block {
                    Some((section, line, card)) => {
                        let label = card.lines.iter().map(|l| l.trim()).find(|l| !l.is_empty()).unwrap_or("…");
                        let label = if card.code { label.to_string() } else { super::journal::plain_words(label) };
                        let b = blocks.entry(line).or_insert_with(|| BlockLinks { section: section.to_string(), label, code: card.code, from: Vec::new() });
                        add(&mut b.from, n, &l.context);
                    }
                    None => add(&mut out.notes, n, &l.context),
                }
            }
            out.count += usize::from(here);
        }
        out.blocks = blocks.into_values().collect();
        out.notes.sort_by_key(|x| x.1.to_lowercase());
        for b in &mut out.blocks {
            b.from.sort_by_key(|x| x.1.to_lowercase());
        }
        self.backlinks = Some((path, self.notes_gen, out.clone()));
        out
    }

    pub(super) fn peek(&mut self, ui: &mut egui::Ui) {
        // The Todos page has its own, simpler Peek (it isn't the note that was open).
        if self.todo_page && self.s.super_todos {
            self.todo_peek(ui);
            return;
        }
        let back = self.backlinks_now();
        let full_icon = self.icon(ui.ctx(), &["rivet-full-width-symbolic", "format-justify-fill-symbolic"], 16.0);
        let center_icon = self.icon(ui.ctx(), &["rivet-centered-symbolic", "format-justify-center-symbolic"], 16.0);
        let mut go: Option<PathBuf> = None;
        let mut make: Option<String> = None;
        let mut show: Option<String> = None;
        let v = ui.visuals().clone();
        let weak = v.weak_text_color();
        // No title or close button: the toolbar's Peek button and F11 open and close it.
        egui::ScrollArea::vertical().id_salt("notes-peek").auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            // ---- how the note is shown
            // The width chosen here is this note's own; the default is in Preferences.
            let note = self.doc.as_ref().map(|d| d.path.clone());
            card(ui, t!("peek-display"), |ui| {
                let before = self.s.clone();
                if let Some(note) = &note {
                    // Width: this note's own; Reset goes back to the default.
                    let own = self.s.note_width(note);
                    let mut centered = self.s.centered_for(note);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        let was = centered;
                        icon_segment(ui, &mut centered, false, &full_icon, t!("peek-full-width"));
                        icon_segment(ui, &mut centered, true, &center_icon, t!("peek-centered"));
                        if centered != was {
                            self.s.set_note_width(note, Some(centered));
                        }
                        if own.is_some() {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let default = if self.s.centered { t!("peek-reset-centered") } else { t!("peek-reset-full") };
                                if ui.small_button(t!("peek-reset")).on_hover_text(default).clicked() {
                                    self.s.set_note_width(note, None);
                                }
                            });
                        }
                    });
                    ui.add_space(4.0);
                }
                ui.add_space(2.0);
                ui.checkbox(&mut self.s.show_properties, t!("peek-show-properties"));
                if self.s != before {
                    self.s.save();
                }
            });
            let Some(d) = self.doc.as_ref() else {
                ui.add_space(20.0);
                ui.vertical_centered(|ui| ui.label(egui::RichText::new(t!("peek-no-note")).color(weak)));
                return;
            };
            let vault = self.vault.clone().unwrap_or_default();
            let meta = std::fs::metadata(&d.path).ok();
            // ---- links: the notes linking here, and where this note links to
            if back.count > 0 {
                card(ui, &t!("peek-backlinks", count = back.count), |ui| {
                    let mut rows = |ui: &mut egui::Ui, from: &[Backlink]| {
                        for (p, title, lines) in from {
                            // The line the link is on shows on hover.
                            let tip = lines.first().cloned().unwrap_or_default();
                            if link_row(ui, title, true).on_hover_text(tip).clicked() {
                                go = Some(p.clone());
                            }
                        }
                    };
                    rows(ui, &back.notes);
                    for b in &back.blocks {
                        ui.add_space(2.0);
                        let text = egui::RichText::new(&b.label).font(fonts::ui_font(11.5)).color(weak);
                        let text = if b.code { text.monospace() } else { text };
                        let r = ui.add(egui::Label::new(text).truncate().sense(Sense::click()));
                        if r.role(Role::Link, &b.label).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            show = Some(b.section.clone());
                        }
                        ui.indent(("peek-block", &b.section), |ui| rows(ui, &b.from));
                    }
                });
            }
            let mut outgoing: Vec<String> = Vec::new();
            for l in crate::links::outgoing(&d.body) {
                if !outgoing.iter().any(|o| o.eq_ignore_ascii_case(&l.target)) {
                    outgoing.push(l.target);
                }
            }
            if !outgoing.is_empty() {
                card(ui, &t!("peek-links", count = outgoing.len()), |ui| {
                    for t in &outgoing {
                        match vault::resolve(&self.notes, &d.path, t) {
                            Some(n) => {
                                if link_row(ui, &n.title, true).on_hover_text(t!("peek-open-note")).clicked() {
                                    go = Some(n.path.clone());
                                }
                            }
                            None => {
                                if link_row(ui, t, false).on_hover_text(t!("peek-not-made")).clicked() {
                                    make = Some(t.clone());
                                }
                            }
                        }
                    }
                });
            }
            // ---- the open note and its neighbors
            self.graph_card(ui);
            self.plugin_cards(ui);
            let Some(d) = self.doc.as_ref() else { return };
            // ---- the file
            card(ui, t!("peek-file"), |ui| {
                let name = d.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let folder = d.path.parent().and_then(|p| p.strip_prefix(&vault).ok()).map(|p| p.to_string_lossy().replace('\\', "/")).filter(|p| !p.is_empty()).unwrap_or_else(|| t!("top-of-vault").into());
                let words = d.body.split_whitespace().count();
                let chars = d.body.chars().count();
                let lines = d.body.lines().count();
                let minutes = words.div_ceil(220).max(1);
                rows(
                    ui,
                    &[
                        (t!("peek-name"), name),
                        (t!("peek-folder"), folder),
                        (t!("peek-size"), meta.as_ref().map(|m| rivet_i18n::fmt::size(m.len())).unwrap_or_else(|| "—".into())),
                        (t!("peek-words"), rivet_i18n::fmt::integer(words as i64)),
                        (t!("peek-characters"), rivet_i18n::fmt::integer(chars as i64)),
                        (t!("peek-lines"), rivet_i18n::fmt::integer(lines as i64)),
                        (t!("peek-reading-time"), t!("peek-minutes", count = minutes)),
                        (
                            t!("peek-location"),
                            d.path
                                .parent()
                                .map(|p| {
                                    // The home folder as ~.
                                    let home = rivet_xdg::places::home();
                                    match p.strip_prefix(&home) {
                                        Ok(rest) if !home.as_os_str().is_empty() => format!("~/{}", rest.display()),
                                        _ => p.display().to_string(),
                                    }
                                })
                                .unwrap_or_default(),
                        ),
                    ],
                );
            });
            // ---- dates
            card(ui, t!("peek-dates"), |ui| {
                let edited = meta.as_ref().and_then(|m| m.modified().ok()).map(when).unwrap_or_else(|| "—".into());
                let created = d.fm.as_ref().and_then(|f| f.get("created").or_else(|| f.get("date"))).map(|x| x.as_text()).filter(|t| !t.is_empty()).or_else(|| meta.as_ref().and_then(|m| m.created().ok()).map(when)).unwrap_or_else(|| "—".into());
                let saved = if d.dirty { t!("peek-saving").to_string() } else { d.saved_at.clone().map(|t| t!("peek-today-at", time = t)).unwrap_or_else(|| t!("peek-unchanged").into()) };
                rows(ui, &[(t!("peek-edited"), edited), (t!("peek-created"), created), (t!("peek-saved"), saved)]);
            });
            // ---- properties (the frontmatter), edited as in the note's own Properties block
            let Some(d) = self.doc.as_mut() else { return };
            card(ui, t!("peek-properties"), |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                let changed = if d.fm.is_none() {
                    ui.label(egui::RichText::new(t!("peek-no-properties")).color(weak));
                    let add = ui.add(egui::Button::new(egui::RichText::new(t!("props-add-one")).size(12.5 * rivet_look::fonts::scale()).color(weak)).frame_when_inactive(false).corner_radius(r_sm())).clicked();
                    if add {
                        super::props::start(d, super::props::Place::Panel);
                    }
                    add
                } else {
                    super::props::editor(ui, d, super::props::Place::Panel)
                };
                if changed {
                    d.dirty = true;
                    d.edited_at = ui.input(|i| i.time);
                }
            });
        });
        if let Some(p) = go {
            self.open_note(&p);
        }
        if let Some(section) = show {
            self.show_section(&section, true);
        }
        if let Some(name) = make {
            let folder = self.doc.as_ref().and_then(|d| d.path.parent()).and_then(|p| self.vault.as_ref().and_then(|v| p.strip_prefix(v).ok())).map(|p| p.to_string_lossy().replace('\\', "/")).unwrap_or_default();
            self.new_note(&folder, &name);
        }
    }
}

/// A note's name in Peek's link lists: link-colored when it's there, faint when it isn't yet.
fn link_row(ui: &mut egui::Ui, name: &str, exists: bool) -> egui::Response {
    let v = ui.visuals().clone();
    let col = if exists { v.hyperlink_color } else { v.weak_text_color() };
    let text = name.to_string();
    let r = ui.add(egui::Label::new(egui::RichText::new(text).font(fonts::ui_font(12.5)).color(col)).truncate().sense(Sense::click()));
    r.role(Role::Link, name).on_hover_cursor(egui::CursorIcon::PointingHand)
}

impl NotesApp {
    /// Peek for the Todos page: how it's shown, and a count of the vault's super todos.
    fn todo_peek(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let full_icon = self.icon(&ctx, &["rivet-full-width-symbolic", "format-justify-fill-symbolic"], 16.0);
        let center_icon = self.icon(&ctx, &["rivet-centered-symbolic", "format-justify-center-symbolic"], 16.0);
        let list_icon = self.icon(&ctx, &["view-list-symbolic"], 16.0);
        let board_icon = self.icon(&ctx, &["rivet-board-symbolic", "view-columns-symbolic", "view-grid-symbolic"], 16.0);
        let triggers = self.todo_tags();
        let t0 = chrono::Local::now().date_naive();
        let (mut todo, mut doing, mut done, mut late, mut today, mut week) = (0, 0, 0, 0, 0, 0);
        let mut notes = 0;
        for n in self.notes.iter().filter(|n| !self.is_template(n)) {
            let mut any = false;
            for it in n.tasks.iter().filter(|i| i.is_super(&triggers)) {
                any = true;
                if it.done {
                    done += 1;
                    continue;
                }
                if it.doing {
                    doing += 1
                } else {
                    todo += 1
                }
                match it.due {
                    Some(d) if d < t0 => late += 1,
                    Some(d) if d == t0 => today += 1,
                    Some(d) if d <= t0 + chrono::Days::new(7) => week += 1,
                    _ => {}
                }
            }
            if any {
                notes += 1;
            }
        }
        egui::ScrollArea::vertical().id_salt("todo-peek").auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            card(ui, t!("peek-display"), |ui| {
                let before = self.s.clone();
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    icon_segment(ui, &mut self.s.todo_board, false, &list_icon, t!("todos-list"));
                    icon_segment(ui, &mut self.s.todo_board, true, &board_icon, t!("todos-board"));
                    ui.add_space(8.0);
                    icon_segment(ui, &mut self.s.todo_centered, false, &full_icon, t!("peek-full-width"));
                    icon_segment(ui, &mut self.s.todo_centered, true, &center_icon, t!("peek-centered"));
                });
                if self.s != before {
                    self.s.save();
                }
            });
            card(ui, t!("peek-todos"), |ui| {
                rows(ui, &[(t!("todos-to-do"), rivet_i18n::fmt::integer(todo as i64)), (t!("todos-in-progress"), rivet_i18n::fmt::integer(doing as i64)), (t!("todos-done"), rivet_i18n::fmt::integer(done as i64))]);
            });
            card(ui, t!("peek-due"), |ui| {
                let danger = rivet_look::theme::status(&ctx).danger;
                let w = name_width(ui, &[t!("todos-overdue"), t!("todos-today"), t!("todos-next-7-days")]);
                ui.horizontal_top(|ui| {
                    let (lr, _) = ui.allocate_exact_size(Vec2::new(w, 18.0), Sense::hover());
                    ui.painter().text(lr.left_center(), Align2::LEFT_CENTER, t!("todos-overdue"), fonts::ui_font(12.5), ui.visuals().weak_text_color());
                    ui.label(egui::RichText::new(rivet_i18n::fmt::integer(late as i64)).font(fonts::ui_font(12.5)).color(if late > 0 { danger } else { ui.visuals().text_color() }));
                });
                rows(ui, &[(t!("todos-today"), rivet_i18n::fmt::integer(today as i64)), (t!("todos-next-7-days"), rivet_i18n::fmt::integer(week as i64))]);
            });
            card(ui, t!("peek-where"), |ui| {
                rows(ui, &[(t!("peek-notes"), rivet_i18n::fmt::integer(notes as i64)), (t!("peek-todo-tags"), triggers.iter().map(|t| format!("#{t}")).collect::<Vec<_>>().join(" "))]);
            });
        });
    }
}

/// A rounded section with a small heading.
pub(super) fn card(ui: &mut egui::Ui, title: &str, body: impl FnOnce(&mut egui::Ui)) {
    let v = ui.visuals().clone();
    egui::Frame::NONE.fill(v.extreme_bg_color).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(12, 10)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(egui::RichText::new(title.to_uppercase()).font(fonts::ui_font(11.0)).strong().color(v.weak_text_color()));
        ui.add_space(2.0);
        body(ui);
    });
    ui.add_space(4.0);
}

/// The names' column in [rows]: 92 points, or wide enough for the longest name (a language's
/// words can be longer), up to half the card.
fn name_width(ui: &egui::Ui, names: &[&str]) -> f32 {
    let widest = names.iter().map(|k| ui.painter().layout_no_wrap(k.to_string(), fonts::ui_font(12.5), egui::Color32::WHITE).size().x + 10.0).fold(92.0, f32::max);
    widest.min(ui.available_width() * 0.5).max(92.0_f32.min(ui.available_width()))
}

/// Name / value lines, the names in a fixed column and the values wrapped beside them.
fn rows(ui: &mut egui::Ui, items: &[(&str, String)]) {
    let weak = ui.visuals().weak_text_color();
    let fg = ui.visuals().text_color();
    let w = name_width(ui, &items.iter().map(|(k, _)| *k).collect::<Vec<_>>());
    for (k, val) in items {
        ui.horizontal_top(|ui| {
            let (lr, _) = ui.allocate_exact_size(Vec2::new(w, 18.0), Sense::hover());
            ui.painter().with_clip_rect(lr).text(lr.left_center(), Align2::LEFT_CENTER, *k, fonts::ui_font(12.5), weak);
            ui.add(egui::Label::new(egui::RichText::new(val).font(fonts::ui_font(12.5)).color(fg)).wrap());
        });
    }
}

/// One half of a two-way switch.
/// One half of a two-way switch, as an icon (its name in the tooltip).
fn icon_segment(ui: &mut egui::Ui, value: &mut bool, this: bool, icon: &Option<egui::TextureHandle>, name: &str) {
    let on = *value == this;
    let v = ui.visuals().clone();
    let fg = if on { rivet_look::theme::selected_text(&v, v.strong_text_color()) } else { v.text_color() };
    let b = match icon {
        Some(t) => egui::Button::image(egui::Image::from_texture(t).fit_to_exact_size(Vec2::splat(16.0)).tint(fg)),
        None => egui::Button::new(name),
    };
    // The chosen one sits on Rivet's selected tile.
    let under = ui.painter().add(egui::Shape::Noop);
    let r = ui.add(b.frame_when_inactive(false).min_size(Vec2::new(34.0, 28.0)).corner_radius(rivet_look::theme::r_sm()));
    if on {
        let (fill, stroke) = rivet_look::theme::selected_tile(&v, v.extreme_bg_color);
        ui.painter().set(under, egui::Shape::Vec(vec![egui::Shape::rect_filled(r.rect, rivet_look::theme::r_sm(), fill), egui::Shape::rect_stroke(r.rect, rivet_look::theme::r_sm(), stroke, egui::StrokeKind::Inside)]));
    }
    if r.role(Role::RadioButton, name).selected(on).on_hover_text(name).clicked() {
        *value = this;
    }
}

#[allow(dead_code)]
fn segment(ui: &mut egui::Ui, value: &mut bool, this: bool, label: &str) -> egui::Response {
    let r = ui.selectable_label(*value == this, label);
    if r.clicked() {
        *value = this;
    }
    r
}

fn when(t: SystemTime) -> String {
    let t: chrono::DateTime<chrono::Local> = t.into();
    let today = chrono::Local::now().date_naive();
    if t.date_naive() == today {
        t!("peek-today-at", time = rivet_i18n::fmt::time(&t))
    } else if Some(t.date_naive()) == today.pred_opt() {
        t!("peek-yesterday-at", time = rivet_i18n::fmt::time(&t))
    } else {
        crate::when::date_time(&t)
    }
}
