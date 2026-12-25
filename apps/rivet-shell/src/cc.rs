//! The notification cards in the corner and the on-screen display (`quick` has the quick
//! settings).

use eframe::egui::{self, Color32, Pos2, Rect, Sense, Vec2};
use rivet_i18n::t;
use rivet_look::a11y::{Access, Role};
use rivet_look::palette::mix;
use rivet_look::theme::r_md;

use crate::glyph;
use crate::notes::Note;
use crate::ui::{Act, Kit, Model, OsdKind, ago, one_line, ui_font, wrapped};

/// The cards' surface width (with room around the cards for shadows), by the width setting.
pub fn cards_width(s: &crate::config::Settings) -> f32 {
    match s.note_width {
        crate::config::LaunchSize::Small => 320.0,
        crate::config::LaunchSize::Medium => 380.0,
        crate::config::LaunchSize::Large => 460.0,
    }
}
const CARD_PAD: f32 = 10.0;
const CARD_GAP: f32 = 8.0;
/// The on-screen display's surface.
pub const OSD_W: f32 = 300.0;
pub const OSD_H: f32 = 64.0;

// ------------------------------------------------------------------ notification cards

fn card_height(n: &Note) -> f32 {
    let base = if n.body.is_empty() { 62.0 } else { 84.0 };
    base + if n.buttons().next().is_some() { 36.0 } else { 0.0 }
}

/// The cards' surface height for these notifications.
pub fn cards_height(notes: &[Note]) -> f32 {
    if notes.is_empty() {
        return 1.0;
    }
    CARD_PAD * 2.0 + notes.iter().map(card_height).sum::<f32>() + CARD_GAP * (notes.len() as f32 - 1.0)
}

/// Where the card at `at` is on a surface `width` wide (left, top, right, bottom), and the room
/// it has to itself round it.
pub fn card_place(notes: &[Note], width: f32, at: usize) -> ([f32; 4], f32) {
    let top = CARD_PAD + notes.iter().take(at).map(|n| card_height(n) + CARD_GAP).sum::<f32>();
    let h = notes.get(at).map_or(0.0, card_height);
    ([CARD_PAD, top, width - CARD_PAD, top + h], CARD_GAP - 2.0)
}

/// Notifications in the corner, newest on top.
pub fn cards(ui: &mut egui::Ui, m: &mut Model, kit: &mut Kit) {
    // The cards' own look over Appearance's: corners, how solid, colour, outline.
    let look = m.s.note_look();
    let (v, highlight) = crate::style::visuals(ui.visuals(), &look, &crate::style::Roles::new(&kit.look, m.s));
    *ui.visuals_mut() = v.clone();
    let accent = if m.s.note_look.highlight.is_none() && m.s.look.highlight.is_none() { kit.tone(m.s, crate::style::Slot::Notify) } else { highlight };
    let radius = crate::style::radius(&look);
    let full = ui.max_rect();
    let p = ui.painter().clone();
    let mut y = full.top() + CARD_PAD;
    let danger = rivet_look::theme::status(ui.ctx()).danger;
    for n in &m.extra.cards {
        let r = Rect::from_min_size(Pos2::new(full.left() + CARD_PAD, y), Vec2::new(full.width() - CARD_PAD * 2.0, card_height(n)));
        y = r.bottom() + CARD_GAP;
        let resp = ui.interact(r, egui::Id::unique(("card", n.id)), Sense::click()).role(Role::Button, format!("{}: {}", n.app, n.summary)).described(n.body.as_str());
        // Swiped sideways, by a finger or the pointer, the card goes along, and far enough it
        // is off the screen when let go.
        let (slid, let_go) = swipe(ui, resp.id, r);
        if let_go && swiped_away(slid, r.width()) {
            m.acts.push(Act::NoteHide(n.id));
        }
        let r = r.translate(Vec2::new(slid, 0.0));
        crate::ui::surface(&p, r, &v, look.opacity, radius, crate::ui::outline(ui.ctx(), m.s.border_popups, look.border));
        if n.urgency >= 2 {
            p.rect_filled(Rect::from_min_size(r.min + Vec2::new(0.0, 14.0), Vec2::new(3.0, r.height() - 28.0)), 2.0, danger);
        }
        if resp.hovered() {
            p.rect_filled(r.shrink(1.0), radius, mix(v.panel_fill, v.text_color(), 0.04));
        }
        note_body(ui, &p, n, r.shrink2(Vec2::new(14.0, 12.0)), m, kit, accent, false);
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            m.acts.push(Act::NoteClick(n.id));
        }
    }
}

/// Whether a card `width` wide, let go this far to the side of where it was taken, goes.
pub fn swiped_away(slid: f32, width: f32) -> bool {
    slid.abs() >= (width * 0.3).min(110.0)
}

/// How far the finger or the pointer has to go sideways before a card goes with it.
const SWIPE_START: f32 = 12.0;

/// A card or a row in `r` taken by the finger or the pointer and swiped sideways: how far it
/// has gone, and whether it was let go just now. Up and down is left to the list it is in.
pub fn swipe(ui: &egui::Ui, id: egui::Id, r: Rect) -> (f32, bool) {
    let (down, released, from, at) = ui.input(|i| (i.pointer.primary_down(), i.pointer.primary_released(), i.pointer.press_origin(), i.pointer.interact_pos()));
    let key = id.with("swipe");
    let was: f32 = ui.data(|d| d.get_temp(key)).unwrap_or(0.0);
    let now = match (down, from, at) {
        (true, Some(from), Some(at)) if r.contains(from) => {
            let by = at - from;
            if was != 0.0 || (by.x.abs() >= SWIPE_START && by.x.abs() > by.y.abs() * 2.0) { by.x } else { 0.0 }
        }
        _ => 0.0,
    };
    ui.data_mut(|d| d.insert_temp(key, now));
    if now != 0.0 {
        ui.ctx().request_repaint();
        return (now, false);
    }
    // Fingers the compositor took back let go far off the surface: that is no swipe.
    (was, was != 0.0 && released && at.is_some_and(|p| p.x > -5000.0))
}

/// A notification in `r`: icon, app and time, title, text, its buttons, and a close button
/// (`history`: removes it from the history; else takes the card off the screen).
#[allow(clippy::too_many_arguments)]
fn note_body(ui: &mut egui::Ui, p: &egui::Painter, n: &Note, r: Rect, m: &mut Model, kit: &mut Kit, accent: Color32, history: bool) {
    let v = ui.visuals().clone();
    let icon_px = if history { 26.0 } else { 34.0 };
    let ir = Rect::from_min_size(r.min + Vec2::new(0.0, 2.0), Vec2::splat(icon_px));
    match kit.note_icon(ui.ctx(), n, m.apps, icon_px) {
        Some(t) => {
            p.image(t.id(), ir, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        }
        None => {
            p.circle_filled(ir.center(), icon_px / 2.0, accent.gamma_multiply(0.25));
            glyph::bell(p, ir.center(), accent, false);
        }
    }
    let tx = ir.right() + 12.0;
    let tw = r.right() - tx - 6.0;
    let weak = v.weak_text_color();
    let head = format!("{} · {}", if n.app.is_empty() { t!("cc-notification") } else { n.app.as_str() }, ago(n.at));
    let g = one_line(p, &head, ui_font(11.5), weak, tw - 20.0);
    p.galley(Pos2::new(tx, r.top()), g, weak);
    let g = one_line(p, &n.summary, ui_font(14.0), v.strong_text_color(), tw);
    let mut yy = r.top() + 17.0;
    let gh = g.size().y;
    p.galley(Pos2::new(tx, yy), g, v.strong_text_color());
    yy += gh + 2.0;
    if !n.body.is_empty() {
        let g = wrapped(p, &n.body, ui_font(12.5), v.text_color(), tw, if history { 1 } else { 2 });
        p.galley(Pos2::new(tx, yy), g, v.text_color());
    }
    // Close.
    let xr = Rect::from_center_size(Pos2::new(r.right() - 6.0, r.top() + 7.0), Vec2::splat(20.0));
    let xresp = ui.interact(xr, egui::Id::unique(("note-x", n.id, history)), Sense::click()).role(Role::Button, t!("cc-dismiss"));
    if xresp.hovered() {
        p.circle_filled(xr.center(), 10.0, mix(v.panel_fill, v.text_color(), 0.12));
    }
    glyph::x(p, xr.center(), 3.5, weak);
    if xresp.on_hover_text(if history { t!("cc-remove") } else { t!("cc-hide") }).clicked() {
        m.acts.push(if history { Act::NoteRemove(n.id) } else { Act::NoteHide(n.id) });
    }
    // The app's buttons.
    if !history {
        let mut bx = tx;
        for (k, label) in n.buttons().take(3) {
            let g = p.layout_no_wrap(label.clone(), ui_font(12.5), v.text_color());
            let br = Rect::from_min_size(Pos2::new(bx, r.bottom() - 28.0), Vec2::new(g.size().x + 24.0, 28.0));
            if br.right() > r.right() {
                break;
            }
            let resp = ui.interact(br, egui::Id::unique(("note-btn", n.id, k)), Sense::click());
            p.rect_filled(br, r_md(), mix(v.panel_fill, v.text_color(), if resp.hovered() { 0.16 } else { 0.08 }));
            p.galley(br.center() - g.size() / 2.0, g, v.text_color());
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                m.acts.push(Act::NoteAction(n.id, k.clone()));
            }
            bx = br.right() + 6.0;
        }
    }
}

// ------------------------------------------------------------------ on-screen display

/// How much the on-screen display is scaled by its size setting.
fn osd_scale(s: &crate::config::Settings) -> f32 {
    match s.osd_size {
        crate::config::LaunchSize::Small => 0.85,
        crate::config::LaunchSize::Medium => 1.0,
        crate::config::LaunchSize::Large => 1.25,
    }
}

/// The on-screen display's surface size, in points.
pub fn osd_size(s: &crate::config::Settings) -> (f32, f32) {
    let k = osd_scale(s);
    ((OSD_W * k).round(), (OSD_H * k).round())
}

/// Volume or brightness as it changes: a small pill with a bar.
pub fn osd(ui: &mut egui::Ui, m: &mut Model, kit: &mut Kit) {
    let Some((kind, value, muted)) = m.extra.osd else { return };
    let v = ui.visuals().clone();
    let accent = match m.s.osd_color {
        Some(role) => crate::style::Roles::new(&kit.look, m.s).get(role, v.panel_fill),
        None => kit.tone(m.s, crate::style::Slot::Slider),
    };
    let k = osd_scale(m.s);
    let font = |size: f32| ui_font(size * k);
    let r = ui.max_rect().shrink(8.0 * k);
    let p = ui.painter().clone();
    crate::ui::surface(&p, r, &v, 0.97, (r.height() / 2.0) as u8, m.s.border_popups);
    let fg = v.text_color();
    // The symbols are drawn at their usual size on a layer scaled by `k`, so they stay sharp.
    let glyphs = egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("rivet-osd-glyphs"));
    ui.ctx().set_transform_layer(glyphs, egui::emath::TSTransform::from_scaling(k));
    let gp = ui.ctx().layer_painter(glyphs);
    let at = |c: Pos2| Pos2::new(c.x / k, c.y / k);
    if matches!(kind, OsdKind::CapsLock | OsdKind::NumLock) {
        // The key's symbol (lit in the accent when on), its name, and on or off.
        let on = value != 0;
        let c = Pos2::new(r.left() + 30.0 * k, r.center().y);
        let col = if on { accent } else { v.weak_text_color() };
        let key = Rect::from_center_size(at(c), Vec2::splat(24.0));
        gp.rect_stroke(key, 5.0, egui::Stroke::new(1.6, col), egui::StrokeKind::Inside); // check-app: allow (a key's outline in the Caps Lock symbol)
        if kind == OsdKind::CapsLock {
            // An arrow up over a bar: ⇪.
            let s = egui::Stroke::new(1.6, col);
            let c = at(c);
            gp.add(egui::Shape::closed_line(vec![c + Vec2::new(0.0, -7.0), c + Vec2::new(5.5, -1.0), c + Vec2::new(2.5, -1.0), c + Vec2::new(2.5, 3.0), c + Vec2::new(-2.5, 3.0), c + Vec2::new(-2.5, -1.0), c + Vec2::new(-5.5, -1.0)], s));
            gp.line_segment([c + Vec2::new(-2.5, 6.0), c + Vec2::new(2.5, 6.0)], s);
        } else {
            p.text(c, egui::Align2::CENTER_CENTER, "1", font(13.0), col);
        }
        let name = if kind == OsdKind::CapsLock { t!("cc-caps-lock") } else { t!("cc-num-lock") };
        p.text(Pos2::new(r.left() + 56.0 * k, r.center().y), egui::Align2::LEFT_CENTER, name, font(14.0), fg);
        p.text(Pos2::new(r.right() - 20.0 * k, r.center().y), egui::Align2::RIGHT_CENTER, if on { t!("cc-on") } else { t!("cc-off") }, font(13.0), if on { accent } else { v.weak_text_color() });
        return;
    }
    let c = at(Pos2::new(r.left() + 26.0 * k, r.center().y));
    match kind {
        OsdKind::Volume => glyph::speaker(&gp, c, muted, fg),
        OsdKind::Mic => glyph::mic(&gp, c, fg, muted),
        OsdKind::Brightness => glyph::sun(&gp, c, fg),
        OsdKind::CapsLock | OsdKind::NumLock => {}
    }
    let text = if muted { t!("cc-muted").to_string() } else { format!("{value}%") };
    let g = p.layout_no_wrap(text, font(13.0), fg);
    p.galley(Pos2::new(r.right() - 18.0 * k - g.size().x, r.center().y - g.size().y / 2.0), g, fg);
    let track = Rect::from_min_max(Pos2::new(r.left() + 48.0 * k, r.center().y - 3.0 * k), Pos2::new(r.right() - 64.0 * k, r.center().y + 3.0 * k));
    p.rect_filled(track, 3.0 * k, mix(v.panel_fill, fg, 0.14));
    let frac = if muted { 0.0 } else { (value as f32 / 100.0).clamp(0.0, 1.0) };
    p.rect_filled(Rect::from_min_size(track.min, Vec2::new(track.width() * frac, track.height())), 3.0 * k, accent);
}

#[cfg(test)]
mod swipe_tests {
    use super::*;
    use eframe::egui::{Context, Event, Modifiers, PointerButton, RawInput};

    /// One frame with these events: what `swipe` says of a card at (20, 20), 300 by 80.
    fn frame(ctx: &Context, events: Vec<Event>) -> (f32, bool) {
        let mut said = (0.0, false);
        let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 300.0))), events, ..Default::default() };
        let mut out = ctx.run_ui(input, |ui| said = swipe(ui, egui::Id::unique("card"), Rect::from_min_size(Pos2::new(20.0, 20.0), Vec2::new(300.0, 80.0))));
        out.textures_delta.clear();
        said
    }

    fn button(pos: Pos2, pressed: bool) -> Event {
        Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }
    }

    #[test]
    fn a_card_swiped_sideways_goes_and_one_nudged_or_scrolled_stays() {
        let ctx = Context::default();
        let from = Pos2::new(60.0, 50.0);
        // Far to the side and let go: gone.
        frame(&ctx, vec![Event::PointerMoved(from), button(from, true)]);
        assert_eq!(frame(&ctx, vec![Event::PointerMoved(Pos2::new(66.0, 50.0))]), (0.0, false), "not far enough to be a swipe yet");
        assert_eq!(frame(&ctx, vec![Event::PointerMoved(Pos2::new(200.0, 56.0))]), (140.0, false));
        let at = Pos2::new(200.0, 56.0);
        let (slid, let_go) = frame(&ctx, vec![button(at, false), Event::PointerGone]);
        assert!(let_go && swiped_away(slid, 300.0));
        assert_eq!(frame(&ctx, vec![]), (0.0, false));
        // A little to the side: let go, but not far enough to go.
        frame(&ctx, vec![Event::PointerMoved(from), button(from, true)]);
        frame(&ctx, vec![Event::PointerMoved(Pos2::new(90.0, 50.0))]);
        let (slid, let_go) = frame(&ctx, vec![button(Pos2::new(90.0, 50.0), false)]);
        assert!(let_go && !swiped_away(slid, 300.0));
        // Up and down is the list's, and a press beside the card is not the card's.
        frame(&ctx, vec![Event::PointerMoved(from), button(from, true)]);
        assert_eq!(frame(&ctx, vec![Event::PointerMoved(Pos2::new(75.0, 120.0))]), (0.0, false));
        assert_eq!(frame(&ctx, vec![button(Pos2::new(75.0, 120.0), false)]), (0.0, false));
        let beside = Pos2::new(350.0, 200.0);
        frame(&ctx, vec![Event::PointerMoved(beside), button(beside, true)]);
        assert_eq!(frame(&ctx, vec![Event::PointerMoved(Pos2::new(100.0, 200.0))]), (0.0, false));
        frame(&ctx, vec![button(Pos2::new(100.0, 200.0), false)]);
        // Fingers taken back mid-swipe dismiss nothing.
        frame(&ctx, vec![Event::PointerMoved(from), button(from, true)]);
        frame(&ctx, vec![Event::PointerMoved(Pos2::new(220.0, 50.0))]);
        let away = Pos2::new(-10_000.0, -10_000.0);
        assert!(!frame(&ctx, vec![Event::PointerMoved(away), button(away, false), Event::PointerGone]).1);
    }
}
