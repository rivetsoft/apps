//! The Modern faces: the lock screen in the look of Rivet's apps and Rivet Shell's panels and
//! popups. See-through cards in the panel's color with a soft shadow and a hairline edge, the
//! interface font, and the accent kept for what has the keys and what's on.

use std::time::Duration;

use eframe::egui::{self, Align2, Color32, Pos2, Rect, Sense, Shadow, Stroke, StrokeKind, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::fonts::ui_font;

use crate::face::{Kit, LockAct, Track, View, fit, glyph, split_time, time_part};
use rivet_look::ink;
use rivet_i18n::t;

/// How see-through cards are, as the shell's widgets.
const CARD: f32 = 0.86;

/// A card as the shell draws its widgets and popups.
fn card(kit: &Kit, r: Rect, radius: f32, alpha: f32) {
    let p = &kit.p;
    let rad = corners(radius);
    if let Some((g, blurred)) = kit.glass {
        // Glass: as clear as its text allows over the wallpaper, blurred or not, with Glass's
        // edge and the light along its top.
        use rivet_look::glass;
        p.add(Shadow { offset: [0, (6.0 * kit.k) as i8], blur: (30.0 * kit.k) as u8, spread: 0, color: Color32::from_black_alpha(if kit.dark { 110 } else { 46 }) }.as_shape(r, rad));
        p.rect_filled(r, rad, glass::with_alpha(kit.surface, glass::alpha_over(&g, kit.surface, kit.text, kit.dark, glass::FRAME, blurred, false)));
        glass::paint_light(p, r, rad, &g, kit.dark);
        p.rect_stroke(r, rad, Stroke::new(1.0, glass::edge(kit.dark, g.edge as f32 / 100.0)), StrokeKind::Inside);
        return;
    }
    p.add(Shadow { offset: [0, (3.0 * kit.k) as i8], blur: (22.0 * kit.k) as u8, spread: 0, color: Color32::from_black_alpha(if kit.dark { 90 } else { 40 }) }.as_shape(r, rad));
    p.rect_filled(r, rad, kit.surface.gamma_multiply(alpha));
    p.rect_stroke(r, rad, Stroke::new(1.0, rivet_look::palette::mix(kit.surface, kit.text, 0.1).gamma_multiply(alpha)), StrokeKind::Inside);
}

fn corners(r: f32) -> egui::CornerRadius {
    egui::CornerRadius::same(r.clamp(0.0, 255.0).round() as u8)
}

/// Text straight on the wallpaper, with the soft shadow the shell's clock has.
fn on_wall(p: &egui::Painter, at: Pos2, align: Align2, text: &str, font: egui::FontId, col: Color32, k: f32) {
    p.text(at + Vec2::new(0.0, 1.5 * k), align, text, font.clone(), Color32::from_black_alpha(90));
    p.text(at, align, text, font, col);
}

/// The time large in the top left, as the shell's clock widget sits on the desktop, with what's
/// going on in cards under it; who it is and the field on one card near the bottom.
pub(crate) fn widgets_face(ui: &mut egui::Ui, kit: &Kit, v: &View, acts: &mut Vec<LockAct>) {
    let (p, full, k) = (&kit.p, kit.full, kit.k);
    let m = 56.0 * k;
    let time = v.now.format(time_part(v.clock_format)).to_string();
    let tf = ui_font(150.0 * k);
    let ts = ink::measure(p, &time, tf.clone());
    on_wall(p, Pos2::new(full.left() + m - 6.0 * k, full.top() + m - 24.0 * k), Align2::LEFT_TOP, &time, tf, Color32::WHITE, k);
    let dy = full.top() + m - 24.0 * k + ts.y - 10.0 * k;
    if v.date {
        on_wall(p, Pos2::new(full.left() + m, dy), Align2::LEFT_TOP, &crate::face::long_date(&v.now), ui_font(30.0 * k), Color32::from_white_alpha(230), k);
    }
    let mut y = dy + if v.date { 64.0 } else { 16.0 } * k;
    let w = 360.0 * k;
    if let Some(h) = status_card(kit, v, Rect::from_min_size(Pos2::new(full.left() + m, y), Vec2::new(w, 0.0))) {
        y += h + 14.0 * k;
    }
    if let Some(t) = &v.track {
        let r = Rect::from_min_size(Pos2::new(full.left() + m, y), Vec2::new(w, 96.0 * k));
        card(kit, r, kit.r_card, CARD);
        track_inside(ui, kit, v, t, r.shrink(14.0 * k), acts);
    }

    // The card: who, then the field, then power, with the note beside it.
    let cw = (440.0 * k).max(340.0);
    let pad = 22.0 * k;
    let av = 60.0 * k;
    let fh = (50.0 * k).max(40.0);
    let foot = if v.power || v.note.is_some() { 44.0 * k + 14.0 * k } else { 0.0 };
    let top = if v.user { av + 18.0 * k } else { 0.0 };
    let ch = pad + top + fh + foot + pad;
    let c = Rect::from_min_size(Pos2::new(full.center().x - cw / 2.0, full.bottom() - 96.0 * k - ch), Vec2::new(cw, ch));
    card(kit, c, kit.r_card, CARD + 0.08);
    if v.user {
        let ar = Rect::from_min_size(c.min + Vec2::splat(pad), Vec2::splat(av));
        avatar(kit, v, ar, kit.r_ctl * 1.4);
        let name = fit(p, v.name, &ui_font(24.0 * k), c.right() - pad - ar.right() - 16.0 * k);
        if v.locked {
            p.text(Pos2::new(ar.right() + 16.0 * k, ar.center().y - 1.0 * k), Align2::LEFT_BOTTOM, name, ui_font(24.0 * k), kit.text);
            p.text(Pos2::new(ar.right() + 16.0 * k, ar.center().y + 3.0 * k), Align2::LEFT_TOP, t!("locked"), ui_font(15.0 * k), kit.weak);
        } else {
            p.text(Pos2::new(ar.right() + 16.0 * k, ar.center().y), Align2::LEFT_CENTER, name, ui_font(24.0 * k), kit.text);
        }
    }
    let field = Rect::from_min_size(Pos2::new(c.left() + pad, c.top() + pad + top), Vec2::new(cw - 2.0 * pad, fh));
    password(ui, kit, v, field, acts);
    if foot > 0.0 {
        let fy = field.bottom() + 14.0 * k + 22.0 * k;
        if let Some(n) = v.note {
            let power_w = if v.power { 3.0 * 40.0 * k + 2.0 * 8.0 * k + 16.0 * k } else { 0.0 };
            note(kit, v, Pos2::new(c.left() + pad, fy), n, cw - 2.0 * pad - power_w);
        }
        if v.power {
            power(ui, kit, v, Pos2::new(c.right() - pad, fy), acts);
        }
    }
    said(kit, v, Pos2::new(full.center().x, c.bottom() + 30.0 * k), cw);
}

/// A tall see-through panel down the right, as the shell's sidebar would sit: the time at its
/// top, what's going on in the middle, who it is and the field at its foot. The wallpaper
/// stays clear beside it.
pub(crate) fn sidebar_face(ui: &mut egui::Ui, kit: &Kit, v: &View, acts: &mut Vec<LockAct>) {
    let (p, full, k) = (&kit.p, kit.full, kit.k);
    let m = 16.0 * k;
    let w = (full.width() * 0.27).max(420.0 * k).min(full.width() - 2.0 * m);
    let side = Rect::from_min_max(Pos2::new(full.right() - m - w, full.top() + m), full.max - Vec2::splat(m));
    card(kit, side, kit.r_card, CARD + 0.06);
    let pad = 32.0 * k;
    let inner = side.shrink(pad);
    let cx = side.center().x;
    let (hh, mm) = split_time(&v.now.format(time_part(v.clock_format)).to_string());
    let time = format!("{hh}:{mm}");
    p.text(Pos2::new(cx, inner.top() + 10.0 * k), Align2::CENTER_TOP, &time, ui_font(120.0 * k), kit.text);
    let dy = inner.top() + 10.0 * k + ink::measure(p, &time, ui_font(120.0 * k)).y;
    if v.date {
        p.text(Pos2::new(cx, dy - 6.0 * k), Align2::CENTER_TOP, crate::face::long_date(&v.now), ui_font(22.0 * k), kit.weak);
    }
    let mut y = dy + 56.0 * k;
    if let Some(n) = v.note {
        let n = &fit(p, n, &ui_font(16.0 * k), inner.width() - 16.0 * k);
        let nw = ink::measure(p, n, ui_font(16.0 * k)).x + 16.0 * k;
        note(kit, v, Pos2::new(cx - nw / 2.0, y), n, inner.width());
        y += 44.0 * k;
    }
    let sub = |h: f32, y: f32| Rect::from_min_size(Pos2::new(inner.left(), y), Vec2::new(inner.width(), h));
    if let Some(h) = status_rows(kit, v, sub(0.0, y), false) {
        y += h + 12.0 * k;
    }
    if let Some(t) = &v.track {
        let r = sub(88.0 * k, y);
        p.rect_filled(r, corners((kit.r_card - pad / 2.0).max(kit.r_tag)), kit.well.gamma_multiply(0.7));
        track_inside(ui, kit, v, t, r.shrink(12.0 * k), acts);
    }

    // The foot, built upward.
    let fh = (52.0 * k).max(40.0);
    let mut bottom = inner.bottom();
    if v.power {
        power(ui, kit, v, Pos2::new(cx + (3.0 * 40.0 * k + 2.0 * 8.0 * k) / 2.0, bottom - 20.0 * k), acts);
        bottom -= 40.0 * k + 26.0 * k;
    }
    said(kit, v, Pos2::new(cx, bottom - 6.0 * k), inner.width());
    bottom -= 30.0 * k;
    let field = Rect::from_min_max(Pos2::new(inner.left(), bottom - fh), Pos2::new(inner.right(), bottom));
    password(ui, kit, v, field, acts);
    if v.user {
        p.text(Pos2::new(cx, field.top() - 18.0 * k), Align2::CENTER_BOTTOM, fit(p, v.name, &ui_font(26.0 * k), inner.width()), ui_font(26.0 * k), kit.text);
        let av = 92.0 * k;
        let ar = Rect::from_center_size(Pos2::new(cx, field.top() - 18.0 * k - 40.0 * k - av / 2.0), Vec2::splat(av));
        avatar(kit, v, ar, kit.r_card);
    }
}

/// Their picture, else their initial on the accent.
fn avatar(kit: &Kit, v: &View, r: Rect, radius: f32) {
    match v.avatar {
        Some(t) => {
            kit.p.add(egui::epaint::RectShape::filled(r, corners(radius), Color32::WHITE).with_texture(t.id(), Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0))));
        }
        None => {
            kit.p.rect_filled(r, corners(radius), v.accent);
            let initial = v.name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
            kit.p.text(r.center(), Align2::CENTER_CENTER, initial, ui_font(r.height() * 0.46), rivet_look::theme::on(v.accent));
        }
    }
}

/// The field as Rivet's text fields are: a well with a ring in the accent while it has the keys.
fn password(ui: &mut egui::Ui, kit: &Kit, v: &View, field: Rect, acts: &mut Vec<LockAct>) {
    let (p, k) = (&kit.p, kit.k);
    let shake = v.since_error.map(|d| d.as_secs_f32()).filter(|t| *t < 0.45).map(|t| (t * 40.0).sin() * 10.0 * (1.0 - t / 0.45)).unwrap_or(0.0);
    let field = field.translate(Vec2::new(shake, 0.0));
    let error = v.since_error.is_some_and(|d| d < Duration::from_secs(2));
    let rad = corners(kit.r_ctl);
    p.rect_filled(field, rad, kit.well);
    let ring = if error {
        Stroke::new(2.0, kit.bad)
    } else if v.busy {
        Stroke::new(1.0, kit.weak)
    } else {
        Stroke::new(2.0, v.accent)
    };
    p.rect_stroke(field, rad, ring, StrokeKind::Inside);
    crate::face::password_node(ui, field);
    let pill = crate::face::session_pill(ui, kit, v, field, true, acts);
    let c = field.center();
    if v.busy {
        let t = ui.input(|i| i.time) as f32;
        for i in 0..3 {
            let a = 0.35 + 0.65 * (((t * 4.0 - i as f32 * 0.6).sin() + 1.0) / 2.0);
            p.circle_filled(Pos2::new(c.x + (i as f32 - 1.0) * 14.0 * k, c.y), 4.0 * k, kit.text.gamma_multiply(a));
        }
        ui.ctx().request_repaint_after(Duration::from_millis(50));
    } else if v.typed == 0 {
        p.text(Pos2::new(field.left() + 16.0 * k, c.y), Align2::LEFT_CENTER, t!("password"), ui_font(17.0 * k), kit.weak);
    } else {
        let step = 15.0 * k;
        let room = ((field.width() - pill - 32.0 * k) / step) as usize;
        for i in 0..v.typed.min(room) {
            p.circle_filled(Pos2::new(field.left() + 22.0 * k + i as f32 * step, c.y), 4.5 * k, kit.text);
        }
    }
}

/// Under the field: what the check said, and Caps Lock, as plain lines no wider than `room`.
fn said(kit: &Kit, v: &View, at: Pos2, room: f32) {
    let mut y = at.y;
    let col = if kit.dark { Color32::WHITE } else { kit.text };
    if let Some((m, bad)) = v.message {
        let c = if bad { kit.bad } else { col };
        for line in crate::face::message_lines(m, |t| fit(&kit.p, t, &ui_font(15.0 * kit.k), room)) {
            on_wall_or_card(kit, Pos2::new(at.x, y), &line, c);
            y += 24.0 * kit.k;
        }
    }
    if v.caps_lock {
        on_wall_or_card(kit, Pos2::new(at.x, y), t!("caps-lock-is-on"), col);
    }
}

fn on_wall_or_card(kit: &Kit, at: Pos2, text: &str, col: Color32) {
    kit.p.text(at, Align2::CENTER_CENTER, text, ui_font(15.0 * kit.k), col);
}

/// The person's note: a dot in the accent, then the line, all of it no wider than `room`.
fn note(kit: &Kit, v: &View, left_mid: Pos2, text: &str, room: f32) {
    let k = kit.k;
    kit.p.circle_filled(left_mid + Vec2::new(4.0 * k, 0.0), 4.0 * k, v.accent);
    kit.p.text(left_mid + Vec2::new(16.0 * k, 0.0), Align2::LEFT_CENTER, fit(&kit.p, text, &ui_font(16.0 * k), room - 16.0 * k), ui_font(16.0 * k), kit.text);
}

/// The battery's charge with a bar under it, on a card of its own.
fn status_card(kit: &Kit, v: &View, at: Rect) -> Option<f32> {
    let pad = 16.0 * kit.k;
    let rows = rows(v);
    if rows == 0 {
        return None;
    }
    let h = 2.0 * pad + rows as f32 * 44.0 * kit.k - 10.0 * kit.k;
    let r = Rect::from_min_size(at.min, Vec2::new(at.width(), h));
    card(kit, r, kit.r_card, CARD);
    status_rows(kit, v, r.shrink(pad), true);
    Some(h)
}

fn rows(v: &View) -> usize {
    v.battery.is_some() as usize
}

fn status_rows(kit: &Kit, v: &View, r: Rect, _on_card: bool) -> Option<f32> {
    let (p, k) = (&kit.p, kit.k);
    if rows(v) == 0 {
        return None;
    }
    let mut y = r.top();
    let row = |y: f32, label: &str, value: String| {
        p.text(Pos2::new(r.left(), y + 12.0 * k), Align2::LEFT_CENTER, label, ui_font(16.0 * k), kit.weak);
        p.text(Pos2::new(r.right(), y + 12.0 * k), Align2::RIGHT_CENTER, value, ui_font(16.0 * k), kit.text);
    };
    if let Some(b) = v.battery {
        row(y, t!("battery"), format!("{b}%"));
        let bar = Rect::from_min_size(Pos2::new(r.left(), y + 28.0 * k), Vec2::new(r.width(), 5.0 * k));
        p.rect_filled(bar, 3.0 * k, kit.well);
        p.rect_filled(Rect::from_min_size(bar.min, Vec2::new(bar.width() * b as f32 / 100.0, bar.height())), 3.0 * k, v.accent.gamma_multiply(0.85));
        y += 44.0 * k;
    }
    Some(y - r.top())
}

/// What's playing: the cover's place, the title and artist, and back, play or pause, and next.
fn track_inside(ui: &mut egui::Ui, kit: &Kit, v: &View, t: &Track, r: Rect, acts: &mut Vec<LockAct>) {
    let (p, k) = (&kit.p, kit.k);
    let art = Rect::from_min_size(r.min, Vec2::splat(r.height()));
    p.rect_filled(art, corners(kit.r_ctl), rivet_look::palette::mix(kit.well, v.accent, 0.35));
    glyph::note(p, art.center(), kit.text, k);
    let tx = art.right() + 14.0 * k;
    let play = Pos2::new(r.right() - 52.0 * k, r.center().y);
    // The text stops short of the back button.
    let room = play.x - 36.0 * k - 17.0 * k - 10.0 * k - tx;
    let title = fit(p, t.title, &ui_font(17.0 * k), room);
    let artist = fit(p, t.artist, &ui_font(15.0 * k), room);
    crate::face::track_node(ui, t, r, title != t.title || artist != t.artist);
    p.text(Pos2::new(tx, r.center().y - 2.0 * k), Align2::LEFT_BOTTOM, title, ui_font(17.0 * k), kit.text);
    p.text(Pos2::new(tx, r.center().y + 3.0 * k), Align2::LEFT_TOP, artist, ui_font(15.0 * k), kit.weak);
    glyph::skip(p, play - Vec2::new(36.0 * k, 0.0), kit.text, k, true);
    p.circle_filled(play, 17.0 * k, v.accent);
    let on = rivet_look::theme::on(v.accent);
    if t.playing {
        glyph::pause(p, play, on, k)
    } else {
        glyph::play(p, play, on, k)
    }
    glyph::skip(p, play + Vec2::new(36.0 * k, 0.0), kit.text, k, false);
    for (dx, a) in [(-36.0, LockAct::Previous), (0.0, LockAct::PlayPause), (36.0, LockAct::Next)] {
        crate::face::media_button(ui, play + Vec2::new(dx * k, 0.0), 34.0 * k, a, acts);
    }
}

/// Suspend, restart and shut down as plain icon buttons ending at `right_mid`, filled on hover;
/// a second click within a few seconds does it.
fn power(ui: &mut egui::Ui, kit: &Kit, v: &View, right_mid: Pos2, acts: &mut Vec<LockAct>) {
    let (p, k) = (&kit.p, kit.k);
    let size = 40.0 * k;
    let gap = 8.0 * k;
    let mut x = right_mid.x - size / 2.0;
    for a in [LockAct::ShutDown, LockAct::Restart, LockAct::Suspend] {
        let c = Pos2::new(x, right_mid.y);
        let r = Rect::from_center_size(c, Vec2::splat(size));
        let resp = ui.interact(r, egui::Id::unique(("lock-power", a as u8)), Sense::click()).role(Role::Button, a.label());
        let asking = v.confirm == Some(a);
        if asking {
            p.rect_filled(r, corners(kit.r_ctl), v.accent);
        } else if resp.hovered() {
            p.rect_filled(r, corners(kit.r_ctl), rivet_look::palette::mix(kit.surface, kit.text, 0.12));
        }
        let col = if asking { rivet_look::theme::on(v.accent) } else { kit.text };
        match a {
            LockAct::Suspend => glyph::moon(p, c, col, false),
            LockAct::Restart => glyph::refresh(p, c, col),
            LockAct::ShutDown => glyph::power(p, c, col),
            _ => {}
        }
        if asking {
            p.text(Pos2::new(right_mid.x, r.top() - 12.0 * k), Align2::RIGHT_BOTTOM, format!("{}? Click again", a.label()), ui_font(14.0 * k), kit.text);
        }
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(a.label()).clicked() {
            acts.push(a);
        }
        x -= size + gap;
    }
}
