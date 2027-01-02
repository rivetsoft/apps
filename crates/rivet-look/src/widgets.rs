//! Small drawn controls shared by the Rivet apps (they look the same in every icon theme): the
//! switch, check box and segmented choice, buttons, tags, avatars, the progress bar, the sound
//! meter and the spinner at its two sizes, and the font picker.

use std::sync::Arc;

use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};

use crate::a11y::{Access, Role};
use crate::fonts::ui_font;

/// Return was pressed for a dialog's highlighted button. True only when no control in the
/// dialog has the keyboard: a focused button, checkbox or text field takes Return itself, so
/// Tab to Cancel and Return cancels. Ask before drawing the dialog. It is false in the frame
/// a dialog opens, so the Return that opened it can't also answer it. A Return it answers to
/// is taken out of the input, so nothing under the dialog acts on it once the dialog closes.
pub fn return_default(ctx: &egui::Context) -> bool {
    if !ctx.input(|i| i.modifiers.is_none() && i.key_pressed(egui::Key::Enter)) {
        return false;
    }
    let (modal, focused) = ctx.memory(|m| (m.top_modal_layer(), m.focused()));
    let Some(modal) = modal else { return false };
    focused.is_none_or(|id| ctx.read_response(id).is_none_or(|r| r.layer_id != modal)) && spend_return(ctx)
}

/// Take Return out of the input, once a dialog has had it; true when it was there.
pub fn spend_return(ctx: &egui::Context) -> bool {
    ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter))
}

/// A small flat button with a drawn up / down chevron (looks the same in every icon theme).
/// Its name is "Move up" or "Move down"; a tooltip from [`Access::tip`] names it otherwise.
pub fn arrow_button(ui: &mut egui::Ui, up: bool, enabled: bool) -> egui::Response {
    let resp = ui.add_enabled(enabled, egui::Button::new("").frame_when_inactive(false).min_size(Vec2::new(24.0, 22.0))).role(Role::Button, if up { rivet_i18n::t!("move-up") } else { rivet_i18n::t!("move-down") });
    let c = resp.rect.center();
    let col = if enabled { ui.visuals().text_color() } else { ui.visuals().weak_text_color().gamma_multiply(0.5) };
    let (dy, tip) = if up { (-2.5, 2.5) } else { (2.5, -2.5) };
    let stroke = Stroke::new(1.8, col);
    ui.painter().line_segment([c + Vec2::new(-4.5, tip), c + Vec2::new(0.0, dy)], stroke);
    ui.painter().line_segment([c + Vec2::new(0.0, dy), c + Vec2::new(4.5, tip)], stroke);
    resp
}

/// A small flat button with a drawn trash can (red on hover). Its name is "Remove"; a tooltip
/// from [`Access::tip`] names it otherwise.
pub fn trash_button(ui: &mut egui::Ui) -> egui::Response {
    let resp = ui.add(egui::Button::new("").frame_when_inactive(false).min_size(Vec2::new(24.0, 22.0))).role(Role::Button, rivet_i18n::t!("remove"));
    let c = resp.rect.center();
    let col = if resp.hovered() { crate::theme::status(ui.ctx()).danger } else { ui.visuals().text_color() };
    let s = Stroke::new(1.5, col);
    let p = ui.painter();
    // lid and handle
    p.line_segment([c + Vec2::new(-5.5, -4.0), c + Vec2::new(5.5, -4.0)], s);
    p.line_segment([c + Vec2::new(-2.0, -4.0), c + Vec2::new(-2.0, -6.0)], s);
    p.line_segment([c + Vec2::new(-2.0, -6.0), c + Vec2::new(2.0, -6.0)], s);
    p.line_segment([c + Vec2::new(2.0, -6.0), c + Vec2::new(2.0, -4.0)], s);
    // can body
    p.add(egui::Shape::closed_line(vec![c + Vec2::new(-4.2, -2.0), c + Vec2::new(4.2, -2.0), c + Vec2::new(3.4, 6.0), c + Vec2::new(-3.4, 6.0)], s));
    p.line_segment([c + Vec2::new(-1.3, 0.0), c + Vec2::new(-1.1, 4.0)], Stroke::new(1.1, col));
    p.line_segment([c + Vec2::new(1.3, 0.0), c + Vec2::new(1.1, 4.0)], Stroke::new(1.1, col));
    resp
}

/// An on/off switch: a pill with a sliding knob, in the accent color when on, and in Retro with
/// the ink outline.
pub fn switch(ui: &mut egui::Ui, on: &mut bool, enabled: bool, label: &str) -> egui::Response {
    let size = egui::Vec2::new(36.0, 20.0);
    let (rect, resp) = ui.allocate_exact_size(size, if enabled { egui::Sense::click() } else { egui::Sense::hover() });
    let mut resp = resp.role(crate::a11y::Role::Switch, label).toggled(*on);
    if enabled && resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let v = ui.visuals().clone();
    let t = ui.ctx().animate_bool_responsive(resp.id, *on);
    let mut track = crate::palette::mix(v.widgets.inactive.bg_fill, v.selection.bg_fill, t);
    let mut knob = if t > 0.5 { crate::theme::StatusColors::on(v.selection.bg_fill) } else { v.text_color() };
    if !enabled {
        track = track.gamma_multiply(0.5);
        knob = knob.gamma_multiply(0.5);
    }
    if crate::theme::beige_drawn() {
        // Aged Beige: a sunken slot with a raised square knob that slides along it.
        let c = crate::beige::of(&v);
        let slot = if enabled { crate::palette::mix(c.well, v.selection.bg_fill, t) } else { c.face };
        crate::beige::paint_filled(ui.painter(), rect, slot, crate::beige::Bevel::Sunken, &c);
        let side = rect.height() - 4.0;
        let x = egui::lerp((rect.left() + 2.0)..=(rect.right() - 2.0 - side), t);
        crate::beige::paint_filled(ui.painter(), Rect::from_min_size(Pos2::new(x, rect.top() + 2.0), Vec2::splat(side)), c.face, crate::beige::Bevel::Raised, &c);
        if resp.has_focus() {
            crate::beige::paint_focus(ui.painter(), rect.shrink(3.0), c.text);
        }
        return resp;
    }
    let round = if crate::theme::retro() { 4.0 } else { rect.height() / 2.0 };
    ui.painter().rect_filled(rect, round, track);
    if crate::theme::retro() {
        ui.painter().rect_stroke(rect, round, egui::Stroke::new(1.5, crate::theme::retro_line(&v)), egui::StrokeKind::Inside);
    }
    let r = rect.height() / 2.0 - 3.5;
    let x = egui::lerp((rect.left() + r + 3.5)..=(rect.right() - r - 3.5), t);
    ui.painter().circle_filled(egui::Pos2::new(x, rect.center().y), r, knob);
    if resp.hovered() && enabled {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// A setting as a row: its name with one line under it, and its switch at the right.
pub fn switch_row(ui: &mut egui::Ui, on: &mut bool, enabled: bool, label: &str, hint: &str) -> egui::Response {
    switch_row_with(ui, on, enabled, label, hint, |_| {})
}

/// [switch_row] with something more beside the switch, such as a [tag].
pub fn switch_row_with(ui: &mut egui::Ui, on: &mut bool, enabled: bool, label: &str, hint: &str, extra: impl FnOnce(&mut egui::Ui)) -> egui::Response {
    let weak = ui.visuals().weak_text_color();
    ui.horizontal(|ui| {
        let r = ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let r = switch(ui, on, enabled, label);
            ui.add_space(8.0);
            extra(ui);
            ui.add_space(12.0);
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                let text = if enabled { ui.visuals().strong_text_color() } else { weak };
                ui.add(egui::Label::new(egui::RichText::new(label).color(text)).selectable(false).wrap());
                if !hint.is_empty() {
                    ui.add(egui::Label::new(egui::RichText::new(hint).small().color(weak)).selectable(false).wrap());
                }
            });
            r
        });
        r.inner
    })
    .inner
}

/// `button` marked with what it does, so it glows in that color under the pointer
/// ([`crate::glow`]): Primary is [`primary`], filled in the accent; Danger and Confirm keep
/// the button as it looks and only pick its glow.
pub fn with_role<'a>(ui: &egui::Ui, button: egui::Button<'a>, role: crate::glow::Role) -> egui::Button<'a> {
    use crate::glow::Role;
    use egui::class::HasClasses as _;
    match role {
        Role::Plain => button,
        Role::Primary => primary(ui, button),
        Role::Confirm => button.with_class(crate::glow::CONFIRM),
        Role::Danger => button.with_class(crate::glow::DANGER),
    }
}

/// A button for an action that removes or deletes something: outlined in the theme's danger
/// color, with a faint tint and a red glow on hover, so it reads as a warning without shouting.
pub fn danger_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    danger_button_hinted(ui, text, None)
}

/// `danger_button` with the key that presses it beside its words.
pub(crate) fn danger_button_hinted(ui: &mut egui::Ui, text: &str, key: Option<&str>) -> egui::Response {
    let danger = crate::theme::status(ui.ctx()).danger;
    let label = crate::palette::mix(ui.visuals().text_color(), danger, 0.6);
    ui.scope(|ui| {
        let w = &mut ui.visuals_mut().widgets;
        w.inactive.weak_bg_fill = egui::Color32::TRANSPARENT;
        w.inactive.bg_stroke = Stroke::new(1.0, danger.gamma_multiply(0.7));
        w.hovered.weak_bg_fill = danger.gamma_multiply(0.14);
        w.hovered.bg_stroke = Stroke::new(1.0, danger);
        w.active.weak_bg_fill = danger.gamma_multiply(0.24);
        w.active.bg_stroke = Stroke::new(1.0, danger);
        let mut button = egui::Button::new(egui::RichText::new(text).color(label));
        if let Some(k) = key {
            button = button.shortcut_text(egui::RichText::new(k).color(label));
        }
        ui.add(with_role(ui, button, crate::glow::Role::Danger).corner_radius(crate::theme::r_sm()))
    })
    .inner
}

/// A progress bar `h` high and as wide as the space, filled to `frac` (0 to 1) in the accent.
/// `label` names it for a screen reader, which also hears the percent.
pub fn progress_bar(ui: &mut egui::Ui, frac: f32, h: f32, label: &str) -> egui::Response {
    let frac = if frac.is_nan() { 0.0 } else { frac.clamp(0.0, 1.0) };
    let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), egui::Sense::hover());
    let resp = resp.role(Role::ProgressIndicator, label);
    ui.ctx().accesskit_node_builder(resp.id, |n| {
        n.set_min_numeric_value(0.0);
        n.set_max_numeric_value(100.0);
        n.set_numeric_value((frac * 100.0).round() as f64);
    });
    let v = ui.visuals();
    if crate::theme::beige_drawn() {
        // Aged Beige: a sunken well filled with blocks of the accent.
        let c = crate::beige::of(v);
        crate::beige::paint_filled(ui.painter(), r, c.well, crate::beige::Bevel::ThinSunken, &c);
        let inner = r.shrink(2.0);
        let block = (inner.height() * 0.66).max(4.0);
        let mut x = inner.left();
        while x < inner.left() + inner.width() * frac {
            let w = block.min(inner.right() - x);
            ui.painter().rect_filled(Rect::from_min_size(Pos2::new(x, inner.top()), Vec2::new(w, inner.height())), 0.0, v.selection.bg_fill);
            x += block + 2.0;
        }
        return resp;
    }
    let round = bar_round(h);
    ui.painter().rect_filled(r, round, track(v));
    if frac > 0.0 {
        let mut done = r;
        done.set_width((r.width() * frac).max(h));
        ui.painter().rect_filled(done, round, v.selection.bg_fill);
    }
    if crate::theme::retro() {
        ui.painter().rect_stroke(r, round, Stroke::new(1.5, crate::theme::retro_frame(v)), egui::StrokeKind::Outside);
    }
    resp
}

/// A sound meter, as in Rivet Recap: a bar 8 high filled to `level` (0 to 1) in the accent,
/// with a tick at `peak`. The caller scales both so ordinary sound fills most of it.
pub fn level(ui: &mut egui::Ui, level: f32, peak: f32, label: &str) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 8.0), egui::Sense::hover());
    let resp = resp.role(Role::Meter, label);
    let level = level.clamp(0.0, 1.0);
    ui.ctx().accesskit_node_builder(resp.id, |n| {
        n.set_min_numeric_value(0.0);
        n.set_max_numeric_value(100.0);
        n.set_numeric_value((level * 100.0).round() as f64);
    });
    let v = ui.visuals();
    let p = ui.painter();
    let beige = crate::theme::beige_drawn();
    let round = if beige { 0.0 } else { bar_round(8.0) };
    let inner = if beige {
        // Aged Beige: a sunken well, as the progress bar is, filled in the accent.
        let c = crate::beige::of(v);
        crate::beige::paint_filled(p, r, c.well, crate::beige::Bevel::ThinSunken, &c);
        r.shrink(1.0)
    } else {
        p.rect_filled(r, round, track(v));
        r
    };
    if level > 0.0 {
        p.rect_filled(Rect::from_min_size(inner.min, Vec2::new(inner.width() * level, inner.height())), round, v.selection.bg_fill);
    }
    let peak = peak.clamp(0.0, 1.0);
    if peak > 0.01 {
        let x = inner.left() + inner.width() * peak;
        p.line_segment([Pos2::new(x, r.top() - 1.0), Pos2::new(x, r.bottom() + 1.0)], Stroke::new(2.0, v.strong_text_color()));
    }
    if crate::theme::retro() {
        p.rect_stroke(r, round, Stroke::new(1.5, crate::theme::retro_frame(v)), egui::StrokeKind::Outside);
    }
    resp
}

fn track(v: &egui::Visuals) -> Color32 {
    crate::palette::mix(v.panel_fill, v.text_color(), 0.12)
}

fn bar_round(h: f32) -> f32 {
    if crate::theme::retro() { (h / 2.0).min(crate::theme::r_xs() as f32) } else { h / 2.0 }
}

/// The spinner's size beside a line of text, a row or a button.
pub const SPINNER: f32 = 14.0;
/// The spinner's size alone on a page or a pane that is still loading.
pub const SPINNER_PAGE: f32 = 28.0;

/// A spinner [`SPINNER`] big, in the weak text color, for a line or a row that is waiting.
pub fn spinner(ui: &mut egui::Ui) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(Vec2::splat(SPINNER), egui::Sense::hover());
    paint_spinner(ui, r.center(), false);
    resp.role(Role::ProgressIndicator, rivet_i18n::t!("loading"))
}

/// A spinner [`SPINNER_PAGE`] big, centered in the space left: a page or pane still loading.
pub fn page_spinner(ui: &mut egui::Ui) -> egui::Response {
    let r = ui.available_rect_before_wrap();
    let resp = ui.allocate_rect(r, egui::Sense::hover());
    paint_spinner(ui, r.center(), true);
    resp.role(Role::ProgressIndicator, rivet_i18n::t!("loading"))
}

/// Paint a spinner centered on `c`, at one of the two sizes (`page`: [`SPINNER_PAGE`]), for a
/// list or a picture that draws its own frame.
pub fn paint_spinner(ui: &egui::Ui, c: Pos2, page: bool) {
    let size = if page { SPINNER_PAGE } else { SPINNER };
    egui::Spinner::new().size(size).color(ui.visuals().weak_text_color()).paint_at(ui, Rect::from_center_size(c, Vec2::splat(size)));
}

/// A row of choices where one is on, as in Rivet Manager's views and Rivet Shell's panel
/// editor: the one on sits on the selected tile. Gives a response that is `changed` when a
/// click picks another.
pub fn segmented<T: PartialEq + Copy>(ui: &mut egui::Ui, value: &mut T, choices: &[(T, &str)]) -> egui::Response {
    segments(ui, value, choices, 24.0, f32::INFINITY)
}

/// [`segmented`] going on to further rows rather than past `width`, for a narrow window.
pub fn segmented_rows<T: PartialEq + Copy>(ui: &mut egui::Ui, value: &mut T, choices: &[(T, &str)], width: f32) -> egui::Response {
    segments(ui, value, choices, 24.0, width)
}

/// [`segmented`] with less room round each word, for a narrow window's toolbar.
pub fn segmented_tight<T: PartialEq + Copy>(ui: &mut egui::Ui, value: &mut T, choices: &[(T, &str)]) -> egui::Response {
    segments(ui, value, choices, 12.0, f32::INFINITY)
}

fn segments<T: PartialEq + Copy>(ui: &mut egui::Ui, value: &mut T, choices: &[(T, &str)], pad: f32, width: f32) -> egui::Response {
    let v = ui.visuals().clone();
    let h = 28.0;
    let widths: Vec<f32> = choices.iter().map(|(_, t)| ui.painter().layout_no_wrap(t.to_string(), ui_font(13.0), v.text_color()).size().x + pad).collect();
    // Each choice's place from the control's corner, and the control's size.
    let mut at = Vec2::ZERO;
    let mut widest = 0.0f32;
    let places: Vec<Vec2> = widths
        .iter()
        .map(|w| {
            if at.x > 0.0 && at.x + w + 4.0 > width {
                at = Vec2::new(0.0, at.y + h - 4.0);
            }
            let place = at;
            at.x += w;
            widest = widest.max(at.x);
            place
        })
        .collect();
    let (r, mut whole) = ui.allocate_exact_size(Vec2::new(widest + 4.0, at.y + h), egui::Sense::hover());
    let radius = crate::theme::r_md();
    let beige = crate::theme::beige_drawn();
    if !beige {
        ui.painter().rect_filled(r, radius, v.widgets.inactive.weak_bg_fill);
        ui.painter().rect_stroke(r, radius, v.widgets.inactive.bg_stroke, egui::StrokeKind::Inside);
    }
    for (((val, text), w), place) in choices.iter().zip(widths).zip(places) {
        let cell = Rect::from_min_size(r.min + Vec2::splat(2.0) + place, Vec2::new(w, h - 4.0));
        let on = *value == *val;
        let resp = ui.interact(cell, whole.id.with(("choice", *text)), egui::Sense::click()).role(Role::RadioButton, *text).selected(on).toggled(on);
        let col = if beige {
            // Aged Beige: a row of buttons, the chosen one held in and filled in the accent, as a
            // chosen toggle button is.
            let c = crate::beige::of(&v);
            let down = on || resp.is_pointer_button_down_on();
            let fill = if on { c.accent } else { c.face };
            crate::beige::paint_filled(ui.painter(), cell, fill, if down { crate::beige::Bevel::Pressed } else { crate::beige::Bevel::Raised }, &c);
            let ink = if on { crate::theme::on(fill) } else { c.text };
            if down {
                ui.painter().text(cell.center() + Vec2::splat(1.0), egui::Align2::CENTER_CENTER, *text, ui_font(13.0), ink);
                Color32::TRANSPARENT
            } else {
                ink
            }
        } else if on {
            crate::theme::paint_selected(ui.painter(), cell, crate::theme::r_sm(), &v, v.widgets.inactive.weak_bg_fill, true)
        } else {
            if resp.hovered() {
                ui.painter().rect_filled(cell, crate::theme::r_sm(), crate::list::hover_fill(&v, v.widgets.inactive.weak_bg_fill));
            }
            v.text_color()
        };
        ui.painter().text(cell.center(), egui::Align2::CENTER_CENTER, *text, ui_font(13.0), col);
        let by_keyboard = resp.clicked() && !resp.clicked_by(egui::PointerButton::Primary);
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && !on {
            *value = *val;
            whole.mark_changed();
            if by_keyboard {
                let now = ui.input(|i| i.time);
                ui.ctx().data_mut(|d| d.insert_temp(whole.id.with("picked"), (text.to_string(), now)));
            }
        }
    }
    say_picked(ui, &whole, r);
    whole
}

/// Says the choice just picked from the keyboard, for a second: Orca says a radio button's
/// change only when it saw the Space itself, which it can't under most Wayland compositors.
fn say_picked(ui: &mut egui::Ui, whole: &egui::Response, r: Rect) {
    let key = whole.id.with("picked");
    let Some((text, at)) = ui.ctx().data(|d| d.get_temp::<(String, f64)>(key)) else { return };
    let now = ui.input(|i| i.time);
    if now - at > 1.5 {
        ui.ctx().data_mut(|d| d.remove::<(String, f64)>(key));
        return;
    }
    ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(1.6 - (now - at)));
    let said = ui.interact(Rect::from_min_size(r.min, Vec2::splat(1.0)), key.with((&text, at.to_bits())), egui::Sense::hover());
    said.role(Role::Label, rivet_i18n::t!("picked", choice = text.as_str())).announce();
}

/// Up to two initials for a name: the first letters of its first and last words; for an
/// address, the first letter of the part before the @. Empty for an empty name.
pub fn initials(name: &str) -> String {
    let first = |w: &str| w.chars().find(|c| c.is_alphanumeric());
    let words: Vec<&str> = if name.contains('@') { name.split('@').take(1).collect() } else { name.split_whitespace().collect() };
    let mut out: String = words.first().and_then(|w| first(w)).into_iter().collect();
    if words.len() > 1
        && let Some(c) = words.last().and_then(|w| first(w))
    {
        out.push(c);
    }
    out.to_uppercase()
}

/// A person's color, the same every time for the same `key` (an address, a contact's id).
pub fn avatar_color(key: &str) -> Color32 {
    const C: [[u8; 3]; 8] = [[0x5b, 0x8d, 0xef], [0x3f, 0xa8, 0x7c], [0xd9, 0x77, 0x3c], [0xb0, 0x5c, 0xd6], [0xd6, 0x4f, 0x6f], [0x2f, 0x9f, 0xb8], [0xa0, 0x8a, 0x2e], [0x6c, 0x74, 0xd8]];
    let n = key.trim().to_lowercase().bytes().fold(0u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    let [r, g, b] = C[(n % 8) as usize];
    Color32::from_rgb(r, g, b)
}

/// Paint a person's picture centered on `c`: their initials on a circle of `color`, with the
/// ink ring in Retro.
pub fn paint_avatar(p: &egui::Painter, v: &egui::Visuals, c: Pos2, radius: f32, name: &str, color: Color32) {
    p.circle_filled(c, radius, color);
    if crate::theme::retro() {
        p.circle_stroke(c, radius - 0.75, Stroke::new(1.5, crate::theme::retro_line(v)));
    }
    p.text(c, egui::Align2::CENTER_CENTER, initials(name), ui_font(radius * 0.8), crate::theme::on(color));
}

/// A person's picture `size` across, named for a screen reader.
pub fn avatar(ui: &mut egui::Ui, size: f32, name: &str, color: Color32) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    paint_avatar(ui.painter(), ui.visuals(), r.center(), size / 2.0, name, color);
    resp.role(Role::Image, name)
}

/// Paint a check box in `r`: filled in `color` (None: the accent) with a tick when `on`, an
/// outline in it when off. For rows that draw their own check boxes, as Calendar's list does.
pub fn paint_check(p: &egui::Painter, v: &egui::Visuals, r: Rect, on: bool, color: Option<Color32>) {
    if crate::theme::beige_drawn() && color.is_none() {
        crate::beige::paint_check(p, r, on, &crate::beige::of(v));
        return;
    }
    let c = color.unwrap_or(v.selection.bg_fill);
    let radius = crate::theme::r_xs();
    if on {
        p.rect_filled(r, radius, c);
        if crate::theme::retro() {
            p.rect_stroke(r, radius, Stroke::new(1.5, crate::theme::retro_line(v)), egui::StrokeKind::Inside);
        }
        let m = r.center();
        let s = r.width() / 16.0;
        p.add(egui::Shape::line(vec![m + Vec2::new(-3.5, 0.0) * s, m + Vec2::new(-1.0, 2.8) * s, m + Vec2::new(3.8, -2.8) * s], Stroke::new(1.6, crate::theme::on(c))));
    } else {
        p.rect_stroke(r, radius, Stroke::new(1.5, c), egui::StrokeKind::Inside);
    }
}

/// A check box 16 across in `color` (None: the accent), and its label. A click flips `on`.
pub fn checkbox(ui: &mut egui::Ui, on: &mut bool, color: Option<Color32>, label: &str) -> egui::Response {
    let v = ui.visuals().clone();
    let g = ui.painter().layout_no_wrap(label.to_string(), ui_font(13.0), v.text_color());
    let (r, resp) = ui.allocate_exact_size(Vec2::new(16.0 + if label.is_empty() { 0.0 } else { 8.0 + g.size().x }, 20.0f32.max(g.size().y)), egui::Sense::click());
    let mut resp = resp.role(Role::CheckBox, label);
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let bx = Rect::from_min_size(Pos2::new(r.left(), r.center().y - 8.0), Vec2::splat(16.0));
    if resp.hovered() && !*on && !crate::theme::beige_drawn() {
        ui.painter().rect_filled(bx, crate::theme::r_xs(), crate::list::hover_fill(&v, v.panel_fill));
    }
    paint_check(ui.painter(), &v, bx, *on, color);
    ui.painter().galley(Pos2::new(bx.right() + 8.0, r.center().y - g.size().y / 2.0), g, v.text_color());
    resp.toggled(*on)
}

/// A filled accent button: the main thing to do in a dialog or on a page.
pub fn primary_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    let b = egui::Button::new(egui::RichText::new(text).color(ui.visuals().selection.stroke.color)).corner_radius(crate::theme::r_button());
    ui.add(primary(ui, b))
}

/// `button` as the main thing to do: filled in the accent, and in Retro lightened under the
/// pointer and darkened when pressed. Give its words `selection.stroke.color`.
pub fn primary<'a>(ui: &egui::Ui, button: egui::Button<'a>) -> egui::Button<'a> {
    use egui::class::HasClasses as _;
    let b = button.with_class(crate::theme::PRIMARY);
    if crate::theme::retro() || crate::theme::glass_drawn() || crate::theme::beige_drawn() { b } else { b.fill(ui.visuals().selection.bg_fill) }
}

/// Buttons drawn in `add` stay flat until they are pointed at, in Retro too: a "…" menu, a row
/// of tool buttons.
pub fn quiet<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    use egui::class::HasClasses as _;
    ui.scope_builder(egui::UiBuilder::new().with_class(crate::theme::QUIET), add).inner
}

/// A button with words at `height`: a toolbar's ([`crate::toolbar::BUTTON`]) or, in a section's
/// header, a smaller one ([`crate::toolbar::SMALL_BUTTON`]), with room either side of its words
/// so it sits level with the icon buttons, fields and choices beside it. `primary` fills it in
/// the accent like [`primary_button`], for the main thing to do.
pub fn text_button(ui: &mut egui::Ui, text: &str, primary: bool, height: f32) -> egui::Response {
    let v = ui.visuals();
    let b = if primary { self::primary(ui, egui::Button::new(egui::RichText::new(text).color(v.selection.stroke.color))) } else { egui::Button::new(text) };
    ui.scope(|ui| {
        ui.spacing_mut().button_padding.x = (height * 0.38).round();
        ui.add(b.corner_radius(crate::theme::r_button()).min_size(Vec2::new(0.0, height)))
    })
    .inner
}

/// A one-line text field at `height`, `width` wide, its text centered in it top to bottom, to
/// stand beside [`text_button`]s and [`choice`]s. Add a font or a hint, then `ui.add` it.
pub fn field(text: &mut dyn egui::TextBuffer, width: f32, height: f32) -> egui::TextEdit<'_> {
    egui::TextEdit::singleline(text).desired_width(width).min_size(Vec2::new(0.0, height)).align(egui::Align2::LEFT_CENTER).margin(egui::Margin::symmetric((height * 0.3).round() as i8, 2))
}

/// A drop-down choice at `height`, at least `width` wide, showing `selected`, with `menu` as
/// its list: egui's combo box drawn level with [`text_button`]s and [`field`]s.
pub fn choice<'a, R>(ui: &mut egui::Ui, id: impl egui::AsIdSalt, selected: impl egui::IntoAtoms<'a>, width: f32, height: f32, menu: impl FnOnce(&mut egui::Ui) -> R) -> egui::InnerResponse<Option<R>> {
    ui.scope(|ui| {
        let s = ui.spacing_mut();
        s.interact_size.y = height;
        s.button_padding.x = (height * 0.3).round();
        egui::ComboBox::from_id_salt(id).selected_text(selected).width(width).show_ui(ui, menu)
    })
    .inner
}

/// A small colored label ("Alpha", "Newer"): `color` mixed into the surface. In Retro a soft
/// round pill, shorter than a button and with no edge or shadow, so it never reads as one.
pub fn tag(ui: &mut egui::Ui, text: &str, color: Color32) -> egui::Response {
    if crate::theme::retro() {
        return pill(ui, text, color);
    }
    let v = ui.visuals();
    let bg = crate::palette::mix(v.panel_fill, color, if v.dark_mode { 0.28 } else { 0.18 });
    let fg = crate::palette::mix(color, v.strong_text_color(), if v.dark_mode { 0.35 } else { 0.25 });
    let line = if crate::theme::retro() { Stroke::new(1.5, crate::theme::retro_frame(v)) } else { Stroke::NONE };
    let (bg, fg, line, radius) = if crate::theme::glass_drawn() { crate::glass::tag_look(v, color) } else { (bg, fg, line, crate::theme::r_button()) };
    egui::Frame::NONE
        .fill(bg)
        .corner_radius(radius)
        .stroke(line)
        .inner_margin(egui::Margin::symmetric(6, 1))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).font(ui_font(11.0)).color(fg));
        })
        .response
}

/// Retro's [`tag`].
fn pill(ui: &mut egui::Ui, text: &str, color: Color32) -> egui::Response {
    let v = ui.visuals();
    let bg = crate::palette::mix(v.panel_fill, color, if v.dark_mode { 0.32 } else { 0.22 });
    let fg = crate::palette::mix(color, v.strong_text_color(), if v.dark_mode { 0.25 } else { 0.35 });
    let g = ui.painter().layout_no_wrap(text.to_string(), ui_font(10.5), fg);
    let (r, resp) = ui.allocate_exact_size(Vec2::new(g.size().x + 14.0, 16.0), egui::Sense::hover());
    ui.painter().rect_filled(r, egui::CornerRadius::same(8), bg);
    ui.painter().galley(r.center() - g.size() / 2.0, g, fg);
    resp.role(Role::Label, text)
}

/// A button with a symbol: in Retro, Rivet's own `icon` beside `label`; otherwise `plain`, with
/// the symbol written in its text ("+ New Event").
pub fn symbol_button(ui: &mut egui::Ui, icons: &mut crate::icons::IconTheme, icon: &str, plain: &str, label: &str) -> egui::Response {
    let tex = if crate::theme::retro() { icons.symbolic(ui.ctx(), icon, 32) } else { None };
    match tex {
        Some(t) => {
            let img = egui::Image::new(egui::load::SizedTexture::from_handle(&t)).fit_to_exact_size(Vec2::splat(14.0)).tint(ui.visuals().text_color());
            ui.add(egui::Button::image_and_text(img, label))
        }
        None => ui.button(plain),
    }
}

/// Text on one line, cut with an ellipsis to fit `max` points. Line breaks become spaces.
pub fn one_line(p: &egui::Painter, text: &str, font: egui::FontId, color: Color32, max: f32) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.replace('\n', " "), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(max.max(10.0));
    p.layout_job(job)
}

/// A font family list you can type into to narrow it, where Return picks the closest match.
/// `value` empty means the system's font, listed as `system_label`; `filter` holds what was
/// typed while the list is open. Gives true when the choice changed.
pub fn font_picker(ui: &mut egui::Ui, id: &str, value: &mut String, families: &[String], filter: &mut String, system_label: &str) -> bool {
    let mut changed = false;
    let current = if value.is_empty() { system_label.to_string() } else { value.clone() };
    // Narrower where the window has less room, so a narrow window's card isn't pushed wider: up
    // to what's in view, less a card's and a page's margins. (In a grid, the room left in the
    // row is last frame's column, so it can't be asked.)
    let width = 260.0f32.min(ui.clip_rect().right() - ui.cursor().left() - 48.0).max(120.0);
    let opened = egui::ComboBox::from_id_salt(id).selected_text(current).width(width).truncate().height(320.0).show_ui(ui, |ui| {
        let typed = ui.add(egui::TextEdit::singleline(filter).hint_text(rivet_i18n::t!("font-hint")).desired_width(f32::INFINITY));
        typed.request_focus();
        let pick_best = ui.input(|i| i.key_pressed(egui::Key::Enter));
        ui.add_space(4.0);
        let words = filter.trim().to_string();
        let mut matches: Vec<(i32, &String)> = families.iter().filter_map(|f| crate::quick::fuzzy_score(f, &words).map(|s| (s, f))).collect();
        if !words.is_empty() {
            matches.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(b.1)));
        }
        let show_system = words.is_empty() || crate::quick::fuzzy_score(system_label, &words).is_some();
        if pick_best
            && !words.is_empty()
            && let Some((_, best)) = matches.first()
        {
            *value = (*best).clone();
            changed = true;
            ui.close();
        }
        if show_system && ui.selectable_label(value.is_empty(), system_label).clicked() {
            value.clear();
            changed = true;
        }
        if show_system && !matches.is_empty() {
            ui.separator();
        }
        if matches.is_empty() && !show_system {
            ui.label(egui::RichText::new(rivet_i18n::t!("font-none")).color(ui.visuals().weak_text_color()));
        }
        for (_, fam) in matches {
            if ui.selectable_label(*value == *fam, fam.as_str()).clicked() {
                *value = fam.clone();
                changed = true;
            }
        }
    });
    if opened.inner.is_none() {
        filter.clear();
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(ctx: &egui::Context, click: Option<Pos2>, mut draw: impl FnMut(&mut egui::Ui)) {
        let mut events = Vec::new();
        if let Some(pos) = click {
            events.push(egui::Event::PointerMoved(pos));
            for pressed in [true, false] {
                events.push(egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() });
            }
        }
        let raw = egui::RawInput { events, screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 300.0))), ..Default::default() };
        let mut out = ctx.run_ui(raw, |ui| draw(ui));
        out.textures_delta.clear();
    }

    #[test]
    fn initials_of_names_and_addresses() {
        assert_eq!(initials("Ada Lovelace"), "AL");
        assert_eq!(initials("Grace Brewster Hopper"), "GH");
        assert_eq!(initials("rivet@example.com"), "R");
        assert_eq!(initials("élan vital"), "ÉV");
        assert_eq!(initials("Harbor"), "H");
        assert_eq!(initials(""), "");
    }

    #[test]
    fn a_person_keeps_their_color() {
        assert_eq!(avatar_color("Sam@Example.org"), avatar_color("sam@example.org"));
        let all: std::collections::HashSet<_> = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"].iter().map(|k| avatar_color(k)).collect();
        assert!(all.len() > 3);
    }

    #[test]
    fn space_picks_a_segment_and_keeps_the_keyboard_on_it() {
        use egui::Key;
        let ctx = egui::Context::default();
        let mut pick = 0;
        let choices = [(0, "Installed"), (1, "Updates"), (2, "All")];
        let key = |key| egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() };
        let run = |ctx: &egui::Context, events: Vec<egui::Event>, pick: &mut i32| {
            let raw = egui::RawInput { events, screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 300.0))), ..Default::default() };
            let mut out = ctx.run_ui(raw, |ui| {
                segmented(ui, pick, &choices);
            });
            out.textures_delta.clear();
        };
        run(&ctx, vec![], &mut pick);
        run(&ctx, vec![key(Key::Tab)], &mut pick);
        run(&ctx, vec![key(Key::Tab)], &mut pick);
        run(&ctx, vec![], &mut pick);
        let on = ctx.memory(|m| m.focused());
        assert!(on.is_some());
        run(&ctx, vec![key(Key::Space), egui::Event::Key { key: Key::Space, physical_key: None, pressed: false, repeat: false, modifiers: Default::default() }], &mut pick);
        run(&ctx, vec![], &mut pick);
        run(&ctx, vec![], &mut pick);
        assert_eq!(pick, 1);
        assert_eq!(ctx.memory(|m| m.focused()), on, "the keyboard stays on the picked choice");
    }

    #[test]
    fn a_click_picks_another_segment() {
        let ctx = egui::Context::default();
        let mut pick = 0;
        let mut r = Rect::NOTHING;
        let choices = [(0, "Installed"), (1, "Updates"), (2, "All")];
        for _ in 0..2 {
            frame(&ctx, None, |ui| r = segmented(ui, &mut pick, &choices).rect);
        }
        let mut changed = false;
        frame(&ctx, Some(Pos2::new(r.right() - 10.0, r.center().y)), |ui| changed = segmented(ui, &mut pick, &choices).changed());
        assert_eq!(pick, 2);
        assert!(changed);
    }

    #[test]
    fn a_click_flips_the_check_box() {
        let ctx = egui::Context::default();
        let mut on = false;
        let mut r = Rect::NOTHING;
        for _ in 0..2 {
            frame(&ctx, None, |ui| r = checkbox(ui, &mut on, None, "Work").rect);
        }
        frame(&ctx, Some(r.center()), |ui| {
            checkbox(ui, &mut on, None, "Work");
        });
        assert!(on);
    }

    #[test]
    fn bars_take_the_whole_width_at_their_height() {
        let ctx = egui::Context::default();
        let mut sizes = Vec::new();
        frame(&ctx, None, |ui| {
            ui.set_width(300.0);
            sizes = vec![progress_bar(ui, 0.4, 6.0, "Downloading").rect.size(), progress_bar(ui, f32::NAN, 6.0, "Downloading").rect.size(), level(ui, 2.0, 0.5, "Microphone").rect.size(), spinner(ui).rect.size()];
        });
        assert_eq!(sizes, vec![Vec2::new(300.0, 6.0), Vec2::new(300.0, 6.0), Vec2::new(300.0, 8.0), Vec2::splat(SPINNER)]);
    }

    #[test]
    fn one_line_never_wraps() {
        let ctx = egui::Context::default();
        let mut rows = 0;
        frame(&ctx, None, |ui| rows = one_line(ui.painter(), "A long subject\nwith a second line that goes on", ui_font(13.0), Color32::WHITE, 60.0).rows.len());
        assert_eq!(rows, 1);
    }
}

#[cfg(test)]
mod return_tests {
    use super::*;
    use eframe::egui::{Event, Key, Modifiers, RawInput};

    /// One frame of a dialog with a highlighted button, Cancel and (optionally) a text field
    /// that takes the keyboard, with `key` pressed. Gives (Return as the default, OK clicked,
    /// Cancel clicked).
    fn frame(ctx: &egui::Context, key: Option<Key>, mut field: Option<&mut String>) -> (bool, bool, bool) {
        let events = key.map(|key| Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }).into_iter().collect();
        let mut out = (false, false, false);
        let mut full = ctx.run_ui(RawInput { events, ..Default::default() }, |ui| {
            let ctx = ui.ctx().clone();
            out.0 = return_default(&ctx);
            egui::Modal::new(egui::Id::unique("test-dialog")).show(&ctx, |ui| {
                if let Some(text) = field.as_deref_mut() {
                    let r = ui.text_edit_singleline(text);
                    if !r.has_focus() && !r.lost_focus() {
                        r.request_focus();
                    }
                }
                out.1 = ui.button("OK").clicked();
                out.2 = ui.button("Cancel").clicked();
            });
        });
        full.textures_delta.clear();
        out
    }

    #[test]
    fn return_in_a_dialog_s_text_box_is_a_new_line() {
        let ctx = egui::Context::default();
        let mut text = String::from("one");
        let frame = |events: Vec<Event>, text: &mut String| {
            let mut full = ctx.run_ui(RawInput { events, ..Default::default() }, |ui| {
                assert!(!return_default(ui.ctx()), "the text box has the keyboard");
                egui::Modal::new(egui::Id::unique("test-dialog")).show(ui.ctx(), |ui| {
                    let r = ui.add(egui::TextEdit::multiline(text).id(egui::Id::unique("test-notes")));
                    if !r.has_focus() && !r.lost_focus() {
                        r.request_focus();
                    }
                });
                spend_return(ui.ctx());
            });
            full.textures_delta.clear();
        };
        frame(vec![], &mut text);
        frame(vec![], &mut text);
        frame(vec![Event::Key { key: Key::End, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }], &mut text);
        frame(vec![Event::Key { key: Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }, Event::Text("two".into())], &mut text);
        assert_eq!(text, "one\ntwo");
    }

    #[test]
    fn the_return_a_dialog_answers_to_is_spent() {
        let ctx = egui::Context::default();
        frame(&ctx, None, None);
        frame(&ctx, None, None);
        let events = vec![Event::Key { key: Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }];
        let mut full = ctx.run_ui(RawInput { events, ..Default::default() }, |ui| {
            assert!(return_default(ui.ctx()));
            assert!(!ui.input(|i| i.key_pressed(Key::Enter)), "Return was left for what's under the dialog");
            egui::Modal::new(egui::Id::unique("test-dialog")).show(ui.ctx(), |ui| ui.label("?"));
        });
        full.textures_delta.clear();
    }

    #[test]
    fn return_is_the_highlighted_button_until_tab_moves_the_keyboard() {
        let ctx = egui::Context::default();
        // The frame the dialog opens in: a Return that opened it doesn't answer it.
        assert_eq!(frame(&ctx, Some(Key::Enter), None), (false, false, false));
        frame(&ctx, None, None);
        // Nothing focused: Return is the default.
        assert_eq!(frame(&ctx, Some(Key::Enter), None), (true, false, false));
        // Tab reaches OK, then Cancel; Return then presses Cancel and only Cancel.
        frame(&ctx, Some(Key::Tab), None);
        frame(&ctx, None, None);
        assert_eq!(frame(&ctx, Some(Key::Enter), None), (false, true, false));
        frame(&ctx, Some(Key::Tab), None);
        frame(&ctx, None, None);
        assert_eq!(frame(&ctx, Some(Key::Enter), None), (false, false, true));
    }

    #[test]
    fn return_in_a_text_field_is_left_to_the_field() {
        let ctx = egui::Context::default();
        let mut text = String::new();
        frame(&ctx, None, Some(&mut text));
        frame(&ctx, None, Some(&mut text));
        assert_eq!(frame(&ctx, Some(Key::Enter), Some(&mut text)), (false, false, false));
        // Tab leaves the field for OK.
        frame(&ctx, Some(Key::Tab), Some(&mut text));
    }
}

/// A wavy line under text from `x0` to `x1`, its middle at `y`: how a misspelled word is
/// marked. `size` is the text's size, which the wave's height and length follow.
pub fn squiggle(p: &egui::Painter, x0: f32, x1: f32, y: f32, size: f32, color: Color32) {
    let amp = (size * 0.085).clamp(1.0, 2.2);
    let step = amp * 2.0;
    let mut points = Vec::with_capacity(((x1 - x0) / step) as usize + 2);
    let mut x = x0;
    let mut up = true;
    while x < x1 {
        points.push(Pos2::new(x, y + if up { -amp } else { amp } * 0.5));
        x += step;
        up = !up;
    }
    points.push(Pos2::new(x1, y + if up { -amp } else { amp } * 0.5));
    if points.len() >= 2 {
        p.add(egui::Shape::line(points, Stroke::new((size * 0.07).clamp(1.0, 1.6), color)));
    }
}
