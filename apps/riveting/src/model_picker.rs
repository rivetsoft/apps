//! The model chip under a Rivet's message field, and the picker it opens: the models of each
//! provider that is installed (on this computer, or on Rivet Cloud while the Rivets run there),
//! under their provider's mark, with a search, favorites at the top and older models apart. The
//! model under the pointer gets a card beside the list with what the person's sign-in says about
//! their plan, a reasoning level for models that have one, and a favorite button. A pick is the
//! Rivet's own model from its next message on.

use eframe::egui::{self, Align2, Color32, Pos2, Rect, RichText, Sense, Stroke, TextureHandle, Vec2};
use rivet_engine::Protocol;
use rivet_look::a11y::{Access, Role};
use rivet_look::fonts::ui_font;
use rivet_look::palette::mix;
use rivet_look::theme::{self, r_button};
use rivet_usage::{Provider, State, until};

use crate::desk::{Edit, Rivet};
use crate::gui::App;
use crate::provider_view::SignIn;
use crate::providers::{self, ALL, EFFORTS, Model, Pick};

/// The picker's state between frames.
#[derive(Default)]
pub(crate) struct Picker {
    pub open: bool,
    pub search: String,
    /// One list with no provider headings ("By provider" off).
    pub flat: bool,
    /// The model whose card shows, by provider and id. It stays until another is hovered, so the
    /// pointer can move onto the card.
    pub card: Option<(Protocol, &'static str)>,
    /// The Older models list is open beside the picker.
    pub older: bool,
    pub focus: bool,
}

/// A provider's mark in Rivet's icon set.
pub(crate) fn mark(p: Protocol) -> &'static str {
    match p {
        Protocol::Claude => "rivet-provider-claude-symbolic",
        Protocol::Codex => "rivet-provider-codex-symbolic",
        Protocol::Grok => "rivet-provider-grok-symbolic",
        Protocol::OpenCode => "rivet-provider-opencode-symbolic",
    }
}

/// A model's favorite key: `claude:claude-opus-5-5`.
fn key(p: Protocol, m: &Model) -> String {
    format!("{}:{}", providers::id(p), m.id)
}

/// The reasoning stops the slider has: the provider's own, then each level.
const STOPS: [&str; 4] = ["", EFFORTS[0], EFFORTS[1], EFFORTS[2]];

/// What a click in the picker or its card asked for.
enum Act {
    Choose(Protocol, &'static str, String),
    Favorite(String),
}

const UV: Rect = Rect { min: Pos2::ZERO, max: Pos2 { x: 1.0, y: 1.0 } };

impl App {
    /// The providers the picker offers. On Rivet Cloud, those installed on the server; here,
    /// those turned on and installed (any, before the first look).
    fn offered(&self) -> Vec<Protocol> {
        if self.settings.on_cloud {
            return ALL.into_iter().filter(|p| self.cloud.engines.iter().any(|e| e["id"] == providers::id(*p) && e["installed"].as_bool() == Some(true))).collect();
        }
        ALL.into_iter().filter(|p| self.settings.providers.is_on(*p) && (self.status.is_empty() || self.status.iter().any(|(q, s)| q == p && *s != SignIn::NotInstalled))).collect()
    }

    /// Makes `setting` the Rivet's own model, from its next message on.
    fn set_model(&mut self, id: &str, setting: String) {
        let Some(r) = self.settings.desk.rivet(id).cloned() else { return };
        if r.model == setting {
            return;
        }
        match self.settings.desk.edit(id, Edit { name: r.name, title: r.title, soul: r.soul, model: setting.clone(), replies: r.replies }) {
            Ok(()) => {
                self.details.model_changed(id, &setting);
                self.save();
            }
            Err(e) => self.note = Some(e),
        }
    }

    /// The chip under a Rivet's message field: its provider's mark, its model and reasoning
    /// level. A click opens the picker above it.
    pub(crate) fn model_chip(&mut self, ui: &mut egui::Ui, rivet: &Rivet) {
        let v = ui.visuals().clone();
        let pick = self.pick_of(rivet);
        let (name, level, provider) = match &pick {
            Some(p) => (p.name(), if p.has_reasoning() && !p.effort.is_empty() { providers::effort_label(&p.effort) } else { "" }, p.provider),
            None => ("Pick a model".to_string(), "", None),
        };
        let tex = provider.and_then(|p| self.icon(ui.ctx(), mark(p)));
        let name_g = ui.painter().layout_no_wrap(name.clone(), ui_font(12.5), v.text_color());
        let level_g = ui.painter().layout_no_wrap(level.to_string(), ui_font(12.5), v.weak_text_color());
        let icon_w = if tex.is_some() { 20.0 } else { 0.0 };
        let level_w = if level.is_empty() { 0.0 } else { level_g.size().x + 6.0 };
        let (r, resp) = ui.allocate_exact_size(Vec2::new(10.0 + icon_w + name_g.size().x + level_w + 22.0, 24.0), Sense::click());
        let open = self.picker.open;
        let fill = if resp.hovered() || open { v.widgets.hovered.weak_bg_fill } else { v.widgets.inactive.weak_bg_fill };
        if theme::retro() {
            ui.painter().rect(r, r_button(), fill, Stroke::new(1.5, theme::retro_line(&v)), egui::StrokeKind::Inside);
        } else {
            ui.painter().rect_filled(r, 11.0, fill);
        }
        let mut x = r.left() + 10.0;
        if let Some(t) = &tex {
            ui.painter().image(t.id(), Rect::from_center_size(Pos2::new(x + 7.0, r.center().y), Vec2::splat(14.0)), UV, v.text_color());
            x += icon_w;
        }
        let name_w = name_g.size().x;
        ui.painter().galley(Pos2::new(x, r.center().y - name_g.size().y / 2.0), name_g, v.text_color());
        x += name_w + 6.0;
        if !level.is_empty() {
            ui.painter().galley(Pos2::new(x, r.center().y - level_g.size().y / 2.0), level_g, v.weak_text_color());
        }
        let c = Pos2::new(r.right() - 12.0, r.center().y);
        let dy = if open { -1.5 } else { 1.5 };
        let line = Stroke::new(1.3, v.weak_text_color());
        ui.painter().line_segment([c + Vec2::new(-3.5, -dy), c + Vec2::new(0.0, dy)], line);
        ui.painter().line_segment([c + Vec2::new(3.5, -dy), c + Vec2::new(0.0, dy)], line);
        let resp = resp.on_hover_text("Pick the model this Rivet answers with").role(Role::Button, format!("Model: {name}"));
        if resp.clicked() {
            self.picker = Picker { open: !open, flat: self.picker.flat, focus: true, ..Picker::default() };
        }
        if self.picker.open {
            self.model_popup(ui, rivet, pick, r);
        }
    }

    fn model_popup(&mut self, ui: &mut egui::Ui, rivet: &Rivet, current: Option<Pick>, chip: Rect) {
        let ctx = ui.ctx().clone();
        let v = ui.visuals().clone();
        let offered = self.offered();
        let all = self.providers();
        let marks: Vec<(Protocol, Option<TextureHandle>)> = ALL.into_iter().map(|p| (p, self.icon(&ctx, mark(p)))).collect();
        let tex = |p: Protocol| marks.iter().find(|(q, _)| *q == p).and_then(|(_, t)| t.clone());
        let check = self.icon(&ctx, "rivet-check-symbolic");
        let star = self.icon(&ctx, "starred-symbolic");
        let recent = self.icon(&ctx, "document-open-recent-symbolic");
        let find = self.icon(&ctx, "system-search-symbolic");
        let current_key = current.as_ref().and_then(|p| Some(key(p.provider?, p.known()?)));
        let favorites = self.settings.favorite_models.clone();
        let q = self.picker.search.trim().to_lowercase();
        let searching = !q.is_empty();
        let matches = |p: Protocol, m: &Model| !searching || m.name.to_lowercase().contains(&q) || m.id.contains(&q) || providers::label(p).to_lowercase().contains(&q);
        let favs: Vec<(Protocol, &'static Model)> = favorites
            .iter()
            .filter_map(|k| {
                let pick = Pick::parse(k).ok()?;
                let p = pick.provider.filter(|p| offered.contains(p))?;
                Some((p, pick.known().filter(|m| all.model_on(p, m.id))?))
            })
            .filter(|(p, m)| matches(*p, m))
            .collect();
        let is_fav = |p: Protocol, m: &Model| favorites.contains(&key(p, m));
        let listed = |p: Protocol| -> Vec<&'static Model> { all.offered(p).filter(|m| (searching || !m.older) && matches(p, m) && (searching || !is_fav(p, m))).collect() };
        let has_older = offered.iter().any(|p| all.offered(*p).any(|m| m.older));
        let mut hovered: Option<(Protocol, &'static str)> = None;
        let mut chosen: Option<(Protocol, &'static Model)> = None;
        let mut older_row: Option<(Rect, bool)> = None;
        let mut search = std::mem::take(&mut self.picker.search);
        let mut flat = self.picker.flat;
        let focus = std::mem::take(&mut self.picker.focus);
        let row = |ui: &mut egui::Ui, p: Protocol, m: &'static Model, hovered: &mut Option<(Protocol, &'static str)>, chosen: &mut Option<(Protocol, &'static Model)>| {
            let resp = model_row(ui, tex(p).as_ref(), m.name, current_key.as_deref() == Some(key(p, m).as_str()), check.as_ref());
            if resp.hovered() {
                *hovered = Some((p, m.id));
            }
            if resp.clicked() {
                *chosen = Some((p, m));
            }
        };
        let popup = egui::Area::new(egui::Id::unique("riveting-model-picker")).order(egui::Order::Foreground).pivot(Align2::LEFT_BOTTOM).fixed_pos(chip.left_top() - Vec2::new(0.0, 6.0)).show(&ctx, |ui| {
            egui::Frame::popup(ui.style()).inner_margin(egui::Margin::same(6)).show(ui, |ui| {
                ui.set_width(300.0);
                ui.horizontal(|ui| {
                    if let Some(t) = &find {
                        let (r, _) = ui.allocate_exact_size(Vec2::new(22.0, 22.0), Sense::hover());
                        ui.painter().image(t.id(), Rect::from_center_size(r.center() + Vec2::new(3.0, 0.0), Vec2::splat(14.0)), UV, v.weak_text_color());
                    }
                    let field = ui.add(egui::TextEdit::singleline(&mut search).hint_text("Search models").frame(egui::Frame::NONE).desired_width(160.0)).accessible_name("Search models");
                    if focus {
                        field.request_focus();
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let by = ui.add(egui::Button::selectable(!flat, RichText::new("By provider").size(12.0))).on_hover_text("Group the models under their provider");
                        if by.clicked() {
                            flat = !flat;
                        }
                    });
                });
                ui.separator();
                let mut any = false;
                if !favs.is_empty() {
                    heading(ui, star.as_ref(), "Favorites");
                    for (p, m) in &favs {
                        row(ui, *p, m, &mut hovered, &mut chosen);
                    }
                    any = true;
                }
                for p in &offered {
                    let list = listed(*p);
                    if list.is_empty() {
                        continue;
                    }
                    if !flat {
                        if any {
                            ui.add_space(2.0);
                        }
                        heading(ui, tex(*p).as_ref(), providers::label(*p));
                    }
                    for m in list {
                        row(ui, *p, m, &mut hovered, &mut chosen);
                    }
                    any = true;
                }
                if offered.is_empty() {
                    ui.add(egui::Label::new(RichText::new("Install Claude Code, the Codex CLI or Grok Build to pick a model.").size(12.5).color(v.weak_text_color())).wrap());
                } else if !any {
                    ui.label(RichText::new(format!("No models match “{}”.", search.trim())).size(12.5).color(v.weak_text_color()));
                }
                if has_older && !searching {
                    ui.separator();
                    let resp = model_row(ui, recent.as_ref(), "Older models", false, None);
                    let r = resp.rect;
                    let c = Pos2::new(r.right() - 14.0, r.center().y);
                    let line = Stroke::new(1.3, v.weak_text_color());
                    ui.painter().line_segment([c + Vec2::new(-1.5, -3.5), c + Vec2::new(1.5, 0.0)], line);
                    ui.painter().line_segment([c + Vec2::new(-1.5, 3.5), c + Vec2::new(1.5, 0.0)], line);
                    older_row = Some((r, resp.hovered() || resp.clicked()));
                }
            });
        });
        self.picker.search = search;
        self.picker.flat = flat;
        if let Some((_, true)) = older_row {
            self.picker.older = true;
            self.picker.card = None;
        }
        if hovered.is_some() {
            self.picker.older = false;
            self.picker.card = hovered;
        }
        let mut older_rect = None;
        if self.picker.older
            && let Some((r, _)) = older_row
        {
            let mut older_hover = None;
            let area = egui::Area::new(egui::Id::unique("riveting-model-older")).order(egui::Order::Foreground).pivot(Align2::LEFT_BOTTOM).fixed_pos(Pos2::new(popup.response.rect.right() + 4.0, r.bottom() + 6.0)).show(&ctx, |ui| {
                egui::Frame::popup(ui.style()).inner_margin(egui::Margin::same(6)).show(ui, |ui| {
                    ui.set_width(240.0);
                    for p in &offered {
                        let old: Vec<&'static Model> = all.offered(*p).filter(|m| m.older).collect();
                        if old.is_empty() {
                            continue;
                        }
                        heading(ui, tex(*p).as_ref(), providers::label(*p));
                        for m in old {
                            row(ui, *p, m, &mut older_hover, &mut chosen);
                        }
                    }
                });
            });
            if older_hover.is_some() {
                self.picker.card = older_hover;
            }
            older_rect = Some(area.response.rect);
        }
        let beside = older_rect.unwrap_or(popup.response.rect);
        let mut act = chosen.map(|(p, m)| Act::Choose(p, m.id, if m.reasoning { current.as_ref().map(|c| c.effort.clone()).unwrap_or_default() } else { String::new() }));
        let mut card_rect = None;
        if let Some((p, id)) = self.picker.card
            && let Some(m) = providers::find(p, id)
        {
            let usage = if self.settings.on_cloud { None } else { self.quotas().get(providers::id(p)).cloned() };
            let is_current = current_key.as_deref() == Some(key(p, m).as_str());
            let effort = if is_current { current.as_ref().map(|c| c.effort.clone()).unwrap_or_default() } else { String::new() };
            let fav = is_fav(p, m);
            let area = egui::Area::new(egui::Id::unique("riveting-model-card")).order(egui::Order::Foreground).pivot(Align2::LEFT_TOP).fixed_pos(Pos2::new(beside.right() + 4.0, popup.response.rect.top())).show(&ctx, |ui| {
                egui::Frame::popup(ui.style()).inner_margin(egui::Margin::symmetric(12, 10)).show(ui, |ui| {
                    ui.set_width(260.0);
                    model_card(ui, p, m, tex(p).as_ref(), star.as_ref(), usage.as_ref(), &effort, fav)
                })
            });
            if let Some(a) = area.inner.inner {
                act = Some(a);
            }
            card_rect = Some(area.response.rect);
        }
        match act {
            Some(Act::Choose(p, id, effort)) => {
                let same_model = matches!(&current, Some(c) if c.provider == Some(p) && c.known().is_some_and(|m| m.id == id));
                let from_slider = same_model && current.as_ref().is_some_and(|c| c.effort != effort);
                self.set_model(&rivet.id, Pick { provider: Some(p), model: id.to_string(), effort }.setting());
                if !from_slider && chosen.is_some() {
                    self.picker.open = false;
                }
            }
            Some(Act::Favorite(k)) => {
                if let Some(i) = self.settings.favorite_models.iter().position(|f| *f == k) {
                    self.settings.favorite_models.remove(i);
                } else {
                    self.settings.favorite_models.push(k);
                }
                self.save();
            }
            None => {}
        }
        let inside = |p: Pos2| popup.response.rect.contains(p) || chip.contains(p) || older_rect.is_some_and(|r| r.contains(p)) || card_rect.is_some_and(|r| r.contains(p));
        let outside = ui.input(|i| i.pointer.any_click() && i.pointer.interact_pos().is_some_and(|p| !inside(p)));
        if outside || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.picker.open = false;
        }
    }
}

/// A provider's or the favorites' heading in the picker: its mark and its name, muted.
fn heading(ui: &mut egui::Ui, tex: Option<&TextureHandle>, text: &str) {
    let v = ui.visuals().clone();
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::hover());
    if let Some(t) = tex {
        ui.painter().image(t.id(), Rect::from_center_size(Pos2::new(r.left() + 15.0, r.center().y), Vec2::splat(13.0)), UV, v.weak_text_color());
    }
    ui.painter().text(Pos2::new(r.left() + 28.0, r.center().y), Align2::LEFT_CENTER, text, ui_font(12.0), v.weak_text_color());
}

/// One model in the picker: its provider's mark, its name and a check when it's the one in use.
fn model_row(ui: &mut egui::Ui, tex: Option<&TextureHandle>, name: &str, current: bool, check: Option<&TextureHandle>) -> egui::Response {
    let v = ui.visuals().clone();
    let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(r, theme::r_sm(), v.widgets.hovered.weak_bg_fill);
    }
    if let Some(t) = tex {
        ui.painter().image(t.id(), Rect::from_center_size(Pos2::new(r.left() + 15.0, r.center().y), Vec2::splat(16.0)), UV, v.text_color());
    }
    ui.painter().text(Pos2::new(r.left() + 32.0, r.center().y), Align2::LEFT_CENTER, name, ui_font(13.5), v.text_color());
    if current && let Some(t) = check {
        ui.painter().image(t.id(), Rect::from_center_size(Pos2::new(r.right() - 16.0, r.center().y), Vec2::splat(16.0)), UV, v.text_color());
    }
    resp.role(Role::Button, if current { format!("{name}, in use") } else { name.to_string() })
}

/// A label on the left of a card row and what is drawn on its right.
fn card_row(ui: &mut egui::Ui, label: &str, right: impl FnOnce(&egui::Painter, Rect)) {
    let v = ui.visuals().clone();
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::hover());
    ui.painter().text(Pos2::new(r.left(), r.center().y), Align2::LEFT_CENTER, label, ui_font(12.5), v.weak_text_color());
    right(ui.painter(), r);
}

/// How much of a limit is used, in the usage popover's colors.
fn level(ui: &egui::Ui, used: f32) -> Color32 {
    let sc = theme::status(ui.ctx());
    if used >= 90.0 {
        sc.danger
    } else if used >= 75.0 {
        sc.warning
    } else {
        ui.visuals().selection.bg_fill
    }
}

/// The card beside a model: its name, the plan and limits the person's sign-in reports for its
/// provider, its reasoning level and the favorite button. Rows the sign-in doesn't report are
/// left out.
#[allow(clippy::too_many_arguments)]
fn model_card(ui: &mut egui::Ui, p: Protocol, m: &'static Model, tex: Option<&TextureHandle>, star: Option<&TextureHandle>, usage: Option<&Provider>, effort: &str, fav: bool) -> Option<Act> {
    let v = ui.visuals().clone();
    let mut act = None;
    ui.horizontal(|ui| {
        if let Some(t) = tex {
            let (r, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
            ui.painter().image(t.id(), r, UV, v.text_color());
        }
        ui.label(RichText::new(m.name).font(ui_font(14.5)).color(v.strong_text_color()));
    });
    ui.add_space(4.0);
    if let Some(u) = usage.filter(|u| u.state == State::Ok) {
        if !u.plan.is_empty() {
            card_row(ui, "Plan", |painter, r| {
                painter.text(Pos2::new(r.right(), r.center().y), Align2::RIGHT_CENTER, &u.plan, ui_font(12.5), v.text_color());
            });
        }
        for w in &u.windows {
            let left = (100.0 - w.used).clamp(0.0, 100.0);
            let col = level(ui, w.used);
            let empty = mix(v.panel_fill, v.text_color(), 0.18);
            card_row(ui, &format!("{} left", w.name), |painter, r| {
                let text = painter.layout_no_wrap(format!("{left:.0}%"), ui_font(12.5), v.text_color());
                let tw = text.size().x;
                painter.galley(Pos2::new(r.right() - tw, r.center().y - text.size().y / 2.0), text, v.text_color());
                let lit = (left / 10.0).round() as usize;
                for i in 0..10 {
                    let x = r.right() - tw - 8.0 - (10 - i) as f32 * 4.0;
                    painter.rect_filled(Rect::from_min_size(Pos2::new(x, r.center().y - 5.0), Vec2::new(2.5, 10.0)), 1.0, if i < lit { col } else { empty });
                }
            });
        }
        if let Some(w) = u.windows.iter().filter(|w| w.reset > 0).min_by_key(|w| w.reset) {
            card_row(ui, &format!("{} resets", w.name), |painter, r| {
                painter.text(Pos2::new(r.right(), r.center().y), Align2::RIGHT_CENTER, until(w.reset), ui_font(12.5), v.text_color());
            });
        }
        ui.add_space(4.0);
    }
    if m.reasoning {
        ui.separator();
        card_row(ui, "Reasoning", |painter, r| {
            painter.text(Pos2::new(r.right(), r.center().y), Align2::RIGHT_CENTER, providers::effort_label(effort), ui_font(12.5), v.text_color());
        });
        let at = STOPS.iter().position(|s| *s == effort).unwrap_or(0);
        if let Some(e) = reasoning_slider(ui, at) {
            act = Some(Act::Choose(p, m.id, STOPS[e].to_string()));
        }
        ui.add_space(4.0);
    }
    ui.separator();
    let label = if fav { "Remove from Favorites" } else { "Add to Favorites" };
    let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::click());
    ui.painter().rect_filled(r, theme::r_sm(), if resp.hovered() { v.widgets.hovered.weak_bg_fill } else { v.widgets.inactive.weak_bg_fill });
    let text = ui.painter().layout_no_wrap(label.to_string(), ui_font(13.0), v.text_color());
    let x = r.center().x - (text.size().x + 20.0) / 2.0;
    if let Some(t) = star {
        ui.painter().image(t.id(), Rect::from_center_size(Pos2::new(x + 7.0, r.center().y), Vec2::splat(14.0)), UV, if fav { theme::status(ui.ctx()).warning } else { v.text_color() });
    }
    ui.painter().galley(Pos2::new(x + 20.0, r.center().y - text.size().y / 2.0), text, v.text_color());
    if resp.role(Role::Button, label).clicked() {
        act = Some(Act::Favorite(key(p, m)));
    }
    act
}

/// The reasoning slider: the provider's own level, then Low, Medium and High. Returns the stop
/// a click or drag moved it to.
fn reasoning_slider(ui: &mut egui::Ui, at: usize) -> Option<usize> {
    let v = ui.visuals().clone();
    let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::click_and_drag());
    let resp = resp.on_hover_text("How long the model thinks before it answers. Higher is slower.").role(Role::Slider, "Reasoning");
    let n = STOPS.len() - 1;
    let inner = r.shrink2(Vec2::new(8.0, 0.0));
    let x_of = |i: usize| inner.left() + inner.width() * i as f32 / n as f32;
    let picked = resp.interact_pointer_pos().filter(|_| resp.clicked() || resp.dragged()).map(|p| (((p.x - inner.left()) / inner.width()).clamp(0.0, 1.0) * n as f32).round() as usize);
    let shown = picked.unwrap_or(at);
    let accent = v.selection.bg_fill;
    let painter = ui.painter();
    painter.rect_filled(r, 6.0, mix(v.panel_fill, v.text_color(), 0.1));
    let knob_x = x_of(shown);
    painter.rect_filled(Rect::from_min_max(r.min, Pos2::new(knob_x + 6.0, r.bottom())), 6.0, accent.gamma_multiply(0.55));
    for i in 1..n {
        let x = x_of(i);
        if (x - knob_x).abs() > 1.0 {
            painter.line_segment([Pos2::new(x, r.center().y - 5.0), Pos2::new(x, r.center().y + 5.0)], Stroke::new(1.0, mix(v.panel_fill, v.text_color(), 0.35)));
        }
    }
    let knob = Rect::from_center_size(Pos2::new(knob_x, r.center().y), Vec2::new(12.0, 22.0));
    painter.rect(knob, 4.0, Color32::WHITE, Stroke::new(1.0, mix(accent, Color32::BLACK, 0.2)), egui::StrokeKind::Inside);
    picked.filter(|p| *p != at)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_provider_has_a_mark_in_the_icon_set() {
        for p in ALL {
            let name = mark(p);
            assert!(rivet_look::builtin_icons::lookup(name).is_some(), "{name}");
        }
        assert!(rivet_look::builtin_icons::lookup("rivet-check-symbolic").is_some());
    }
}
