//! The search box the apps and the shell share: a raised field with a magnifier, a calm hint,
//! a clear button while there's text and a ring in the accent while it has the keyboard. In
//! Retro it is a sticker: an ink outline, a hard shadow and the 4 px corner. Esc clears what's
//! typed first; with `results`, a second Esc asks to close, and the arrow keys and Enter go to
//! what it finds.

use std::hash::Hash;

use eframe::egui::{self, Align, Color32, Id, Key, Modifiers, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Vec2, epaint::RectShape};

use crate::a11y::{Access, Role};
use crate::palette::mix;
use crate::theme::{paint_tex, r_button, r_md, retro_ink, retro_line};

/// The box's height: a toolbar button's.
pub const HEIGHT: f32 = 32.0;

/// How wide a box at the standard size must be to show `hint` whole: the magnifier, the
/// text field's own margins and the room at each end.
pub fn width_for(ui: &egui::Ui, hint: &str) -> f32 {
    let font = 14.0;
    let pad = (HEIGHT * 0.3).round().clamp(6.0, 12.0);
    let text = ui.painter().layout_no_wrap(hint.to_string(), egui::FontId::proportional(font), Color32::WHITE).size().x;
    pad + (font + 2.0).round() + 8.0 + text + 8.0 + pad + 2.0
}

/// A key the box hands on to the results under it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchKey {
    Up,
    Down,
    Left,
    Right,
    Enter,
    /// Esc with nothing typed.
    Close,
}

/// What a key pressed in the box does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Empty the box.
    Clear,
    /// Hand the key on.
    Pass(SearchKey),
}

/// What `key` does in a box holding `query`, or `None` when it's the text field's own.
/// `results`: the box has results under it, which take the arrows, Enter and a second Esc.
/// `in_results`: one of them is chosen, so Left and Right move that rather than the cursor.
pub fn step(key: Key, query: &str, results: bool, in_results: bool) -> Option<Step> {
    let pass = |k| Some(Step::Pass(k));
    match key {
        Key::Escape if !query.is_empty() => Some(Step::Clear),
        _ if !results => None,
        Key::Escape => pass(SearchKey::Close),
        Key::ArrowUp => pass(SearchKey::Up),
        Key::ArrowDown => pass(SearchKey::Down),
        Key::ArrowLeft if in_results => pass(SearchKey::Left),
        Key::ArrowRight if in_results => pass(SearchKey::Right),
        Key::Enter => pass(SearchKey::Enter),
        _ => None,
    }
}

/// A search box, set up with the builder methods and drawn with [`SearchBox::show`].
pub struct SearchBox<'a> {
    query: &'a mut String,
    id: Id,
    hint: &'a str,
    width: f32,
    height: f32,
    font: f32,
    icon: Option<&'a egui::TextureHandle>,
    fill: Option<Color32>,
    focus: bool,
    hold_focus: bool,
    results: bool,
    in_results: bool,
    enabled: bool,
}

/// What happened in the box this frame.
pub struct SearchOutput {
    /// The text field's response.
    pub response: egui::Response,
    /// A key handed on to the results.
    pub key: Option<SearchKey>,
    /// What's typed changed: typing, the clear button or Esc.
    pub changed: bool,
}

impl<'a> SearchBox<'a> {
    pub fn new(query: &'a mut String, id_salt: impl Hash + std::fmt::Debug, hint: &'a str) -> Self {
        SearchBox { query, id: Id::unique(id_salt), hint, width: f32::INFINITY, height: HEIGHT, font: 14.0, icon: None, fill: None, focus: false, hold_focus: false, results: false, in_results: false, enabled: true }
    }

    /// How wide it is; all the width there is by default.
    pub fn width(mut self, w: f32) -> Self {
        self.width = w;
        self
    }

    /// How tall it is, and the size of its text.
    pub fn size(mut self, height: f32, font: f32) -> Self {
        (self.height, self.font) = (height, font);
        self
    }

    /// The magnifier from the icon theme; without one it is drawn.
    pub fn icon(mut self, icon: Option<&'a egui::TextureHandle>) -> Self {
        self.icon = icon;
        self
    }

    /// Its fill, for a surface of the caller's own (see-through, say); else a little lighter
    /// than the window, as the location bar is.
    pub fn fill(mut self, fill: Color32) -> Self {
        self.fill = Some(fill);
        self
    }

    /// Take the keyboard this frame (on opening).
    pub fn focus(mut self, focus: bool) -> Self {
        self.focus = focus;
        self
    }

    /// Keep the keyboard: take it back whenever it is lost (a search that is the whole screen).
    pub fn hold_focus(mut self, hold: bool) -> Self {
        self.hold_focus = hold;
        self
    }

    /// Results under it take the arrows and Enter, and a second Esc; `in_results`: one is
    /// chosen, so Left and Right go to it too.
    pub fn results(mut self, results: bool, in_results: bool) -> Self {
        (self.results, self.in_results) = (results, in_results);
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn show(self, ui: &mut egui::Ui) -> SearchOutput {
        let SearchBox { query, id, hint, width, height, font, icon, fill, focus, hold_focus, results, in_results, enabled } = self;
        let mut key = None;
        let mut changed = false;
        // The keys are the box's only while it has the keyboard (or is about to).
        let live = enabled && (focus || hold_focus || ui.memory(|m| m.has_focus(id)));
        if live {
            for k in [Key::Escape, Key::ArrowUp, Key::ArrowDown, Key::ArrowLeft, Key::ArrowRight, Key::Enter] {
                let Some(s) = step(k, query, results, in_results) else { continue };
                if !ui.input_mut(|i| i.consume_key(Modifiers::NONE, k)) {
                    continue;
                }
                match s {
                    Step::Clear => {
                        query.clear();
                        changed = true;
                    }
                    Step::Pass(k) => key = key.or(Some(k)),
                }
            }
        }
        let width = if width.is_finite() { width } else { ui.available_width() };
        let size = Vec2::new(width, height);
        let inner = ui.allocate_ui_with_layout(size, egui::Layout::left_to_right(Align::Center), |ui| {
            if !enabled {
                ui.disable();
            }
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
            let v = ui.visuals().clone();
            let retro = crate::style::retro(ui.ctx());
            // The surface goes under the text, once it's known whether the field has the keyboard.
            let under = ui.painter().add(Shape::Noop);
            let pad = (height * 0.3).round().clamp(6.0, 12.0);
            let glyph = (font + 2.0).round();
            let icon_r = Rect::from_center_size(Pos2::new(rect.left() + pad + glyph / 2.0, rect.center().y), Vec2::splat(glyph));
            let has_text = !query.is_empty();
            let clear_r = Rect::from_center_size(Pos2::new(rect.right() - pad / 2.0 - 11.0, rect.center().y), Vec2::splat(22.0));
            let right = if has_text { clear_r.left() - 2.0 } else { rect.right() - pad };
            let text_r = Rect::from_min_max(Pos2::new(icon_r.right() + 8.0, rect.top()), Pos2::new(right.max(icon_r.right() + 9.0), rect.bottom()));
            let edit = egui::TextEdit::singleline(query).id(id).frame(egui::Frame::NONE).font(egui::FontId::proportional(font)).hint_text(hint).align(egui::Align2::LEFT_CENTER).min_size(Vec2::new(0.0, text_r.height())).desired_width(text_r.width());
            let resp = ui.put(text_r, edit);
            changed |= resp.changed();
            if focus || (hold_focus && enabled && !resp.has_focus()) {
                resp.request_focus();
            }
            // A box that holds the keyboard has it from its first frame on.
            let focused = resp.has_focus() || (hold_focus && enabled);
            let hovered = ui.rect_contains_pointer(rect);
            let glass = crate::theme::glass_drawn() && !retro;
            let beige = crate::theme::beige_drawn();
            let given = fill;
            let fill = given.unwrap_or_else(|| {
                if glass {
                    crate::glass::well(&v).fill
                } else if beige {
                    crate::beige::of(&v).well
                } else {
                    mix(v.window_fill, v.text_color(), 0.04)
                }
            });
            if has_text {
                let c = ui.interact(clear_r, id.with("clear"), Sense::click()).role(Role::Button, "Clear the search");
                if c.hovered() {
                    ui.painter().circle_filled(clear_r.center(), 10.0, mix(fill, v.text_color(), 0.12));
                }
                let col = if c.hovered() { v.strong_text_color() } else { v.weak_text_color() };
                let (m, d) = (clear_r.center(), 4.0);
                for (a, b) in [(Vec2::new(-d, -d), Vec2::new(d, d)), (Vec2::new(-d, d), Vec2::new(d, -d))] {
                    ui.painter().line_segment([m + a, m + b], Stroke::new(1.6, col));
                }
                if c.on_hover_cursor(egui::CursorIcon::PointingHand).tip(rivet_i18n::t!("search-clear")).clicked() {
                    query.clear();
                    changed = true;
                    resp.request_focus();
                }
            }
            let ink = if focused { v.text_color() } else { v.weak_text_color() };
            match icon {
                Some(t) => paint_tex(ui.painter(), t, icon_r, ink),
                None => magnifier(ui.painter(), icon_r, ink),
            }
            let accent = v.selection.bg_fill;
            let mut shapes = Vec::new();
            if retro {
                let radius = r_button();
                let (lift, ink) = (4.0, retro_ink(&v));
                if fill.a() == 255 {
                    shapes.push(Shape::Rect(RectShape::filled(rect.translate(Vec2::splat(lift)), radius, ink)));
                } else {
                    // Under a see-through fill, only the part of the shadow that shows past it.
                    shapes.push(Shape::rect_filled(Rect::from_min_max(Pos2::new(rect.right(), rect.top() + lift), Pos2::new(rect.right() + lift, rect.bottom())), 0, ink));
                    shapes.push(Shape::Rect(RectShape::filled(Rect::from_min_max(Pos2::new(rect.left() + lift, rect.bottom()), rect.max + Vec2::splat(lift)), egui::CornerRadius { sw: radius, se: radius, ..Default::default() }, ink)));
                }
                let edge = if focused { Stroke::new(2.0, accent) } else { Stroke::new(1.5, retro_line(&v)) };
                shapes.push(Shape::Rect(RectShape::new(rect, radius, fill, edge, StrokeKind::Inside)));
            } else if glass {
                shapes.extend(crate::glass::well_shapes(&v, rect, r_md(), given, hovered && enabled, focused));
            } else if beige {
                // Aged Beige: sunk into the face on the well color, as its other fields are, with
                // no shadow and no change on focus.
                let edge = crate::beige::stroke(crate::beige::Bevel::Sunken, &crate::beige::of(&v));
                shapes.push(Shape::Rect(RectShape::new(rect, 0, fill, edge, StrokeKind::Inside)));
            } else {
                let radius = r_md();
                let shadow = egui::Shadow { offset: [0, 1], blur: 6, spread: 0, color: Color32::from_black_alpha(if v.dark_mode { 90 } else { 40 }) };
                shapes.push(Shape::Rect(shadow.as_shape(rect, radius)));
                let edge = if focused {
                    Stroke::new(1.5, accent)
                } else if hovered && enabled {
                    Stroke::new(1.0, mix(fill, v.text_color(), 0.2))
                } else {
                    Stroke::NONE
                };
                shapes.push(Shape::Rect(RectShape::new(rect, radius, fill, edge, StrokeKind::Inside)));
            }
            ui.painter().set(under, Shape::Vec(shapes));
            resp.role(Role::SearchInput, hint)
        });
        SearchOutput { response: inner.inner, key, changed }
    }
}

/// A magnifying glass in `r`: a ring and its handle.
fn magnifier(p: &egui::Painter, r: Rect, color: Color32) {
    let s = r.width();
    let c = r.center() - Vec2::splat(s * 0.09);
    let ring = s * 0.3;
    let dir = Vec2::splat(std::f32::consts::FRAC_1_SQRT_2);
    let line = (s / 10.0).max(1.4);
    p.circle_stroke(c, ring, Stroke::new(line, color));
    p.line_segment([c + dir * ring, c + dir * (ring + s * 0.28)], Stroke::new(line * 1.2, color));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn esc_clears_first_and_closes_second() {
        assert_eq!(step(Key::Escape, "fire", true, false), Some(Step::Clear));
        assert_eq!(step(Key::Escape, "", true, false), Some(Step::Pass(SearchKey::Close)));
        // A box with nothing under it leaves the second Esc to the window.
        assert_eq!(step(Key::Escape, "fire", false, false), Some(Step::Clear));
        assert_eq!(step(Key::Escape, "", false, false), None);
    }

    #[test]
    fn arrows_and_enter_go_to_the_results() {
        assert_eq!(step(Key::ArrowDown, "f", true, false), Some(Step::Pass(SearchKey::Down)));
        assert_eq!(step(Key::ArrowUp, "", true, true), Some(Step::Pass(SearchKey::Up)));
        assert_eq!(step(Key::Enter, "f", true, false), Some(Step::Pass(SearchKey::Enter)));
        // Left and Right move the text cursor until a result is chosen.
        assert_eq!(step(Key::ArrowLeft, "f", true, false), None);
        assert_eq!(step(Key::ArrowRight, "f", true, true), Some(Step::Pass(SearchKey::Right)));
        // Without results, they're all the text field's.
        assert_eq!(step(Key::ArrowDown, "f", false, false), None);
        assert_eq!(step(Key::Enter, "f", false, false), None);
    }

    /// One frame of a box that holds the keyboard, with `keys` pressed and `text` typed.
    fn frame(ctx: &egui::Context, query: &mut String, keys: &[Key], text: &str) -> SearchOutput {
        let mut events: Vec<egui::Event> = keys.iter().map(|k| egui::Event::Key { key: *k, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }).collect();
        if !text.is_empty() {
            events.push(egui::Event::Text(text.into()));
        }
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 200.0))), events, ..Default::default() };
        let mut out = None;
        let mut frame = ctx.run_ui(input, |ui| {
            out = Some(SearchBox::new(query, "test-search", "Search apps…").hold_focus(true).results(true, false).show(ui));
        });
        frame.textures_delta.clear();
        out.unwrap()
    }

    #[test]
    fn a_held_box_takes_typing_and_hands_on_keys() {
        let ctx = egui::Context::default();
        let mut q = String::new();
        frame(&ctx, &mut q, &[], "");
        let out = frame(&ctx, &mut q, &[], "fi");
        assert_eq!(q, "fi");
        assert!(out.changed && out.response.has_focus());
        assert_eq!(frame(&ctx, &mut q, &[Key::ArrowDown], "").key, Some(SearchKey::Down));
        assert_eq!(frame(&ctx, &mut q, &[Key::Enter], "").key, Some(SearchKey::Enter));
        assert_eq!(q, "fi", "Enter goes to the results, not the text");
        let out = frame(&ctx, &mut q, &[Key::Escape], "");
        assert!(q.is_empty() && out.changed && out.key.is_none());
        assert_eq!(frame(&ctx, &mut q, &[Key::Escape], "").key, Some(SearchKey::Close));
        // The box still has the keyboard after both.
        assert!(frame(&ctx, &mut q, &[], "x").response.has_focus());
        assert_eq!(q, "x");
    }
}
