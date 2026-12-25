//! The open Rivet's details, in a sidebar on the right of its chat: its face, its name and title
//! (edited where they show), its provider, replies and soul as rows that open a menu or an
//! editor, its routines, its memories, its computer, its integrations, and under Advanced, archiving it. Every change is saved
//! at once. Preferences keeps what isn't one Rivet's.

use eframe::egui::{self, Color32, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::fonts::ui_font;
use rivet_look::theme::{self, r_md};
use rivet_team::desk::FACE_COLORS;

use crate::desk::{Conv, Edit, Replies, Rivet};
use crate::gui::{App, disclosure};
use crate::provider_view;

/// The name or the title, while it's edited where it shows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Inline {
    Name,
    Title,
}

/// What is typed for the Rivet `id`, kept between frames.
pub struct Details {
    id: Option<String>,
    edit: Edit,
    error: String,
    pub(crate) computer: crate::computer_view::ComputerUi,
    /// Scroll to the Computer section once (a screenshot hook).
    pub(crate) to_computer: bool,
    /// The computer's entry among the integrations.
    pub(crate) tools: crate::computer_tools_view::ToolsUi,
    /// Scroll to the Integrations section once (a screenshot hook).
    pub(crate) to_tools: bool,
    /// The name or title being edited in place, what's typed, and whether it still needs the focus.
    pub(crate) inline: Option<Inline>,
    draft: String,
    focus: bool,
    /// The Soul editor is open, with what's typed in it.
    pub(crate) soul_open: bool,
    soul: String,
    /// Advanced is unfolded.
    pub(crate) advanced: bool,
    /// Scroll to Advanced once (a screenshot hook).
    pub(crate) to_advanced: bool,
}

impl Default for Details {
    fn default() -> Self {
        Details {
            id: None,
            edit: Edit { name: String::new(), title: String::new(), soul: String::new(), model: String::new(), replies: Replies::Default },
            error: String::new(),
            computer: Default::default(),
            to_computer: false,
            tools: Default::default(),
            to_tools: false,
            inline: None,
            draft: String::new(),
            focus: false,
            soul_open: false,
            soul: String::new(),
            advanced: false,
            to_advanced: false,
        }
    }
}

impl Details {
    /// The model picker changed Rivet `id`'s model: what is typed here follows, so the next
    /// change made here doesn't put the old one back.
    pub(crate) fn model_changed(&mut self, id: &str, model: &str) {
        if self.id.as_deref() == Some(id) {
            self.edit.model = model.to_string();
        }
    }

    /// Starts editing the name or the title in place (also a screenshot hook).
    pub(crate) fn start_inline(&mut self, which: Inline) {
        self.draft = match which {
            Inline::Name => self.edit.name.clone(),
            Inline::Title => self.edit.title.clone(),
        };
        self.inline = Some(which);
        self.focus = true;
    }

    /// Opens the Soul editor with the soul as it's saved (also a screenshot hook).
    pub(crate) fn open_soul(&mut self) {
        self.soul = self.edit.soul.clone();
        self.soul_open = true;
    }
}

/// How wide the sidebar is.
pub const WIDTH: f32 = 320.0;

/// Whether the window is wide enough for the details beside the chat.
pub fn fits(ctx: &egui::Context) -> bool {
    ctx.content_rect().width() >= 960.0
}

/// A row with its name at the left and its value at the right, which opens something on a click.
fn row(ui: &mut egui::Ui, key: &str, value: &str, empty: bool) -> egui::Response {
    let v = ui.visuals().clone();
    let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 36.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(r.shrink2(Vec2::new(-4.0, 1.0)), theme::r_sm(), v.widgets.hovered.weak_bg_fill);
    }
    let p = ui.painter();
    let k = p.layout_no_wrap(key.to_string(), ui_font(13.5), v.weak_text_color());
    let kw = k.size().x;
    p.galley(Pos2::new(r.left() + 2.0, r.center().y - k.size().y / 2.0), k, v.weak_text_color());
    // The caret at the right, and the value before it, cut to the room left.
    let c = Pos2::new(r.right() - 8.0, r.center().y);
    p.add(egui::Shape::convex_polygon(vec![c + Vec2::new(-4.0, -2.0), c + Vec2::new(4.0, -2.0), c + Vec2::new(0.0, 3.0)], v.weak_text_color(), Stroke::NONE));
    let room = (r.width() - kw - 40.0).max(20.0);
    let color = if empty { v.weak_text_color() } else { v.strong_text_color() };
    let g = egui::WidgetText::from(RichText::new(value).size(13.5 * rivet_look::fonts::scale()).color(color)).into_galley(ui, Some(egui::TextWrapMode::Truncate), room, egui::TextStyle::Body);
    ui.painter().galley(Pos2::new(r.right() - 20.0 - g.size().x, r.center().y - g.size().y / 2.0), g, color);
    resp.role(Role::Button, format!("{key}: {value}"))
}

impl App {
    /// The Rivet whose details show: the open chat's, unless it's archived.
    pub(crate) fn details_rivet(&self) -> Option<Rivet> {
        let Some(Conv::Chat(id)) = &self.open else { return None };
        self.settings.desk.visible().find(|r| &r.id == id).cloned()
    }

    /// Opens the chat with the Rivet `id`, with its details showing.
    pub(crate) fn show_details(&mut self, id: &str) {
        self.open_conv(Conv::Chat(id.to_string()));
        self.details_open = true;
        self.details_over = true;
    }

    /// Whether the details show: beside the chat in a window wide enough, else in the roster's place.
    pub(crate) fn details_shown(&self, ctx: &egui::Context) -> bool {
        if fits(ctx) { self.details_open } else { self.details_over }
    }

    pub(crate) fn details_panel(&mut self, ui: &mut egui::Ui) {
        let Some(r) = self.details_rivet() else { return };
        let mut d = std::mem::take(&mut self.details);
        if d.id.as_deref() != Some(r.id.as_str()) {
            let keep = Details {
                to_computer: d.to_computer,
                inline: d.inline,
                soul_open: d.soul_open,
                advanced: d.advanced,
                to_advanced: d.to_advanced,
                computer: if d.id.is_none() { d.computer } else { Default::default() },
                to_tools: d.to_tools,
                tools: if d.id.is_none() { d.tools } else { Default::default() },
                ..Details::default()
            };
            d = Details { id: Some(r.id.clone()), edit: Edit { name: r.name.clone(), title: r.title.clone(), soul: r.soul.clone(), model: r.model.clone(), replies: r.replies }, ..keep };
            // Hooks set before the first frame start from the Rivet as it is.
            if let Some(which) = d.inline {
                d.start_inline(which);
            }
            if d.soul_open {
                d.open_soul();
            }
        }
        let weak = ui.visuals().weak_text_color();
        let danger = theme::status(ui.ctx()).danger;
        let retro = theme::retro();
        let status = self.provider_status();
        let mut typed = false;
        let mut archive = false;
        let mut may_changed = None;
        let mut computer = None;
        let computer_ui = d.computer.clone();
        let to_computer = std::mem::take(&mut d.to_computer);
        let to_tools = std::mem::take(&mut d.to_tools);
        let mut tools_ui = std::mem::take(&mut d.tools);
        let mut color = None;
        // A group of fields on a faint card, with its name above it.
        let group = |ui: &mut egui::Ui, title: &str, add: &mut dyn FnMut(&mut egui::Ui)| {
            ui.add_space(14.0);
            ui.label(RichText::new(title).size(12.5 * rivet_look::fonts::scale()).strong().color(ui.visuals().strong_text_color()));
            ui.add_space(2.0);
            let v = ui.visuals().clone();
            egui::Frame::NONE.fill(v.faint_bg_color).stroke(v.widgets.noninteractive.bg_stroke).corner_radius(r_md()).inner_margin(10).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 4.0;
                add(ui);
            });
        };
        let mut soul_at = None;
        let mut face_pick = None;
        egui::ScrollArea::vertical().id_salt("riveting-details").auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            ui.vertical_centered(|ui| {
                ui.add_space(4.0);
                // A click on the face offers a picture in place of the drawing, or the drawing back.
                let (fr, resp) = ui.allocate_exact_size(Vec2::splat(96.0), Sense::click());
                self.faces.card_face(ui, fr.shrink(2.0), &r.face);
                let resp = resp.role(Role::Button, "Change the face").on_hover_text("Change the face").on_hover_cursor(egui::CursorIcon::PointingHand);
                egui::Popup::menu(&resp).show(|ui| {
                    ui.set_min_width(180.0);
                    if ui.button("Choose a Picture…").clicked() {
                        face_pick = Some(true);
                    }
                    if !r.face.picture.is_empty() && ui.button("Use the Drawing").clicked() {
                        face_pick = Some(false);
                    }
                });
                ui.add_space(4.0);
                // The name and the title: a click edits either where it shows. Enter or leaving
                // the field keeps it, Escape puts it back.
                for (which, text, size, empty, tip) in [(Inline::Name, r.name.as_str(), 18.0, "Name", "Rename"), (Inline::Title, r.title.as_str(), 14.0, "Add a title", "Change the title")] {
                    if d.inline == Some(which) {
                        let field = ui.add(egui::TextEdit::singleline(&mut d.draft).font(ui_font(size)).align(egui::Align2::CENTER_CENTER).hint_text(empty).char_limit(if which == Inline::Name { 40 } else { 60 }).desired_width(ui.available_width() - 16.0)).accessible_name(tip);
                        if std::mem::take(&mut d.focus) {
                            field.request_focus();
                        }
                        let (enter, escape) = ui.input(|i| (i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::Escape)));
                        if escape {
                            d.inline = None;
                        } else if field.lost_focus() || enter {
                            d.inline = None;
                            let text = d.draft.trim().to_string();
                            let slot = if which == Inline::Name { &mut d.edit.name } else { &mut d.edit.title };
                            if *slot != text && (!text.is_empty() || which == Inline::Title) {
                                *slot = text;
                                typed = true;
                            }
                        }
                        continue;
                    }
                    let shown = if text.is_empty() { empty } else { text };
                    if text.is_empty() && which == Inline::Name {
                        continue;
                    }
                    let rich = if which == Inline::Name { RichText::new(shown).size(size).strong() } else { RichText::new(shown).size(size).color(weak) };
                    let rich = if text.is_empty() { rich.italics() } else { rich };
                    let resp = ui.add(egui::Label::new(rich).sense(Sense::click()).truncate()).on_hover_text(tip).on_hover_cursor(egui::CursorIcon::Text);
                    if resp.hovered() {
                        let rr = resp.rect;
                        ui.painter().rect_filled(rr.expand2(Vec2::new(6.0, 1.0)), theme::r_sm(), ui.visuals().widgets.hovered.weak_bg_fill.gamma_multiply(0.6));
                        // A dotted line under the words says they can be changed.
                        let y = rr.bottom() + 1.0;
                        let mut x = rr.left();
                        while x < rr.right() {
                            ui.painter().hline(x..=(x + 2.0).min(rr.right()), y, Stroke::new(1.0, weak));
                            x += 4.0;
                        }
                    }
                    if resp.clicked() {
                        d.start_inline(which);
                    }
                }
                ui.add_space(4.0);
                // The face's colors, the one in use ringed. A picture has none.
                let colors: &[[u8; 3]] = if r.face.picture.is_empty() { &FACE_COLORS } else { &[] };
                let (gap, dot) = (8.0, 20.0);
                let n = colors.len() as f32;
                let (row, _) = ui.allocate_exact_size(if colors.is_empty() { Vec2::ZERO } else { Vec2::new(n * dot + (n - 1.0) * gap, dot + 4.0) }, Sense::hover());
                for (k, &c) in colors.iter().enumerate() {
                    let rect = Rect::from_min_size(Pos2::new(row.left() + k as f32 * (dot + gap), row.top() + 2.0), Vec2::splat(dot));
                    let resp = ui.interact(rect, ui.scope_id().with(("face-color", k)), Sense::click());
                    let on = c == r.face.color;
                    let p = ui.painter();
                    p.circle_filled(rect.center(), dot / 2.0 - 1.0, Color32::from_rgb(c[0], c[1], c[2]));
                    if on || resp.hovered() {
                        p.circle_stroke(rect.center(), dot / 2.0 + 1.5, Stroke::new(2.0, if on { ui.visuals().strong_text_color() } else { weak }));
                    }
                    let resp = resp.role(Role::RadioButton, format!("Color {}", k + 1)).selected(on).on_hover_text("Use this color");
                    if resp.clicked() && !on {
                        color = Some(c);
                    }
                }
            });
            if !d.error.is_empty() {
                ui.label(RichText::new(&d.error).color(danger));
            }
            // Provider, Replies and Soul: a row each, the value at the right.
            ui.add_space(12.0);
            let v = ui.visuals().clone();
            let stroke = if retro { Stroke::new(1.5, theme::retro_frame(&v)) } else { v.widgets.noninteractive.bg_stroke };
            let shadow = ui.painter().add(egui::Shape::Noop);
            let card = egui::Frame::NONE.fill(v.faint_bg_color).stroke(stroke).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(8, 2)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 0.0;
                let all = self.providers();
                let default = provider_view::default_label(&all, &status);
                let model = row(ui, "Provider", &provider_view::short(&d.edit.model, &all, &status), false);
                egui::Popup::menu(&model).show(|ui| {
                    ui.set_min_width(220.0);
                    typed |= provider_view::menu(ui, &mut d.edit.model, &all, &status, &default);
                });
                ui.separator();
                let replies = row(ui, "Replies", d.edit.replies.label(), false);
                egui::Popup::menu(&replies).show(|ui| {
                    ui.set_min_width(200.0);
                    for choice in Replies::ALL {
                        typed |= ui.selectable_value(&mut d.edit.replies, choice, choice.label()).changed();
                    }
                });
                ui.separator();
                let first = d.edit.soul.lines().find(|l| !l.trim().is_empty()).unwrap_or("").trim().to_string();
                let soul = row(ui, "Soul", if first.is_empty() { "Not set" } else { &first }, first.is_empty());
                if soul.clicked() {
                    if d.soul_open {
                        d.soul_open = false;
                    } else {
                        d.open_soul();
                    }
                }
                soul.rect
            });
            if retro {
                ui.painter().set(shadow, egui::Shape::rect_filled(card.response.rect.translate(Vec2::splat(3.0)), r_md(), theme::retro_ink(&v)));
            }
            soul_at = Some((card.inner, card.response.rect));
            group(ui, "Routines", &mut |ui| self.routines_section(ui, &r.id));
            let memories = self.memory_count(&r.id);
            group(ui, &if memories == 0 { "Memories".to_string() } else { format!("Memories ({memories})") }, &mut |ui| self.memories_section(ui, &r.id, &r.name));
            if !self.settings.on_cloud {
                if to_computer {
                    ui.scroll_to_cursor(Some(egui::Align::Min));
                }
                let mut picked = None;
                group(ui, "Computer", &mut |ui| picked = self.computer_section(ui, &r, &computer_ui));
                computer = picked;
            } else if !self.cloud.computers.is_null() {
                // A Rivet on the server has its computer there: its settings, then its tools.
                if to_computer || to_tools {
                    ui.scroll_to_cursor(Some(egui::Align::Min));
                }
                let mut picked = None;
                group(ui, "Computer", &mut |ui| {
                    picked = self.server_computer_section(ui, &r);
                    tools_ui.given(self.server_computer_tools(&r.id));
                    if let Some(blocked) = self.computer_tools_entry(ui, &r, &mut tools_ui, "Tools") {
                        picked = Some(rivet_computer::Settings { blocked, ..picked.take().unwrap_or_else(|| r.computer.clone()) });
                    }
                });
                computer = picked;
            }
            if !self.settings.on_cloud {
                if to_tools {
                    ui.scroll_to_cursor(Some(egui::Align::Min));
                }
                let mut blocked = None;
                group(ui, "Integrations", &mut |ui| {
                    self.integrations_section(ui, &r.id);
                    blocked = self.computer_tools_entry(ui, &r, &mut tools_ui, "Computer");
                });
                if let Some(blocked) = blocked {
                    computer = Some(rivet_computer::Settings { blocked, ..computer.take().unwrap_or_else(|| r.computer.clone()) });
                }
            }
            // Advanced, folded: the danger zone, a box in the negative color with an item for
            // each action that's hard to take back, which more can join.
            ui.add_space(18.0);
            let resp = disclosure(ui, d.advanced, RichText::new("Advanced").size(12.5 * rivet_look::fonts::scale()).strong(), weak).role(Role::Button, "Advanced").expanded(d.advanced);
            let opened = resp.clicked() && !d.advanced;
            if resp.clicked() {
                d.advanced = !d.advanced;
            }
            if d.advanced {
                // What this Rivet's changes to Rivets' names, titles and faces may do without a
                // card. Only the person turns these on; nothing a Rivet writes reaches them.
                ui.add_space(4.0);
                let mut may = r.may;
                ui.checkbox(&mut may.own, "Can change its own name, title and face");
                ui.checkbox(&mut may.others, "Can change other Rivets' name, title and face");
                let team = self.settings.desk.team_of(&r.id).is_some() && self.settings.desk.overall_lead().is_none_or(|o| o.id != r.id);
                let what = if team { "When off, each change waits in the chat as a card for you. On a team, it changes only its own team's Rivets." } else { "When off, each change waits in the chat as a card for you." };
                ui.add(egui::Label::new(RichText::new(what).size(12.5 * rivet_look::fonts::scale()).color(weak)).wrap());
                if may != r.may {
                    may_changed = Some(may);
                }
                ui.add_space(10.0);
                let shadow = ui.painter().add(egui::Shape::Noop);
                let items = [("Destroy this Rivet", format!("{} leaves the sidebar. Its chat and memory are kept, and you can restore it.", r.name), "Destroy Rivet…")];
                let zone = egui::Frame::NONE.fill(v.faint_bg_color).stroke(Stroke::new(if retro { 2.0 } else { 1.0 }, danger)).corner_radius(r_md()).inner_margin(12).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    for (k, (title, what, button)) in items.iter().enumerate() {
                        if k > 0 {
                            ui.separator();
                        }
                        ui.label(RichText::new(*title).strong().color(ui.visuals().strong_text_color()));
                        ui.add(egui::Label::new(RichText::new(what).size(12.5 * rivet_look::fonts::scale()).color(weak)).wrap());
                        ui.add_space(4.0);
                        let b = ui.add(egui::Button::new(RichText::new(*button).color(danger)).fill(Color32::TRANSPARENT).stroke(Stroke::new(if retro { 1.5 } else { 1.0 }, danger)));
                        archive |= b.clicked();
                    }
                });
                if retro {
                    ui.painter().set(shadow, egui::Shape::rect_filled(zone.response.rect.translate(Vec2::splat(3.0)), r_md(), theme::retro_ink(&v)));
                }
                if opened || std::mem::take(&mut d.to_advanced) {
                    zone.response.scroll_to_me(Some(egui::Align::Max));
                }
            }
            ui.add_space(12.0);
        });
        // The Soul editor, over the details under its row, until Save or Cancel.
        if d.soul_open
            && let Some((row_rect, card)) = soul_at
        {
            let at = Pos2::new(card.left(), row_rect.bottom() + 4.0);
            let mut done = None;
            egui::Area::new(egui::Id::unique("riveting-soul")).order(egui::Order::Foreground).fixed_pos(at).show(ui.ctx(), |ui| {
                let v = ui.visuals().clone();
                let frame = egui::Frame::popup(ui.style());
                let frame = if retro { frame.stroke(Stroke::new(2.0, theme::retro_frame(&v))).shadow(egui::epaint::Shadow { offset: [5, 5], blur: 0, spread: 0, color: theme::retro_ink(&v) }) } else { frame };
                frame.show(ui, |ui| {
                    ui.set_width(card.width());
                    ui.label(RichText::new("Soul").strong().color(v.strong_text_color()));
                    let field = ui.add(egui::TextEdit::multiline(&mut d.soul).hint_text("How this Rivet thinks and talks").desired_rows(9).desired_width(f32::INFINITY)).accessible_name("Soul");
                    if !field.has_focus() && d.soul == d.edit.soul && !ui.memory(|m| m.focused().is_some()) {
                        field.request_focus();
                    }
                    ui.add(egui::Label::new(RichText::new("This Rivet reads it, with its title, before every answer.").small().color(weak)).wrap());
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("Save").clicked() || ui.input(|i| i.key_pressed(egui::Key::Enter) && i.modifiers.command) {
                                done = Some(true);
                            }
                            if ui.button("Cancel").clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                                done = Some(false);
                            }
                        });
                    });
                });
            });
            match done {
                Some(true) => {
                    d.soul_open = false;
                    if d.soul != d.edit.soul {
                        d.edit.soul = d.soul.clone();
                        typed = true;
                    }
                }
                Some(false) => d.soul_open = false,
                None => {}
            }
        }
        match face_pick {
            Some(true) => self.choose_face(&r.id),
            Some(false) if self.settings.desk.clear_picture(&r.id) => self.save(),
            _ => {}
        }
        if let Some(c) = color
            && let Some(x) = self.settings.desk.rivets.iter_mut().find(|x| x.id == r.id)
        {
            x.face.color = c;
            self.save();
        }
        if typed {
            match self.settings.desk.edit(&r.id, d.edit.clone()) {
                Ok(()) => d.error.clear(),
                Err(e) => {
                    d.error = e;
                    d.edit = Edit { name: r.name.clone(), title: r.title.clone(), soul: r.soul.clone(), model: r.model.clone(), replies: r.replies };
                }
            }
            self.save();
        }
        if let Some(c) = computer
            && let Some(x) = self.settings.desk.rivets.iter_mut().find(|x| x.id == r.id)
        {
            x.computer = c;
            self.save();
        }
        if let Some(may) = may_changed
            && let Some(x) = self.settings.desk.rivets.iter_mut().find(|x| x.id == r.id)
        {
            x.may = may;
            self.save();
        }
        if archive {
            self.ask_archive(r.id.clone(), true);
        }
        d.tools = tools_ui;
        self.details = d;
    }
}
