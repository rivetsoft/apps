//! The player's card, opened from the Now Playing item (and the Now Playing widget): the cover
//! on a plate made from it (blurred, or in Retro its color), the track and where it's from, how
//! far in it is (click or drag to jump), the buttons the player offers (shuffle, previous, play
//! or pause, next, repeat), its volume, and every other player there is, to switch to.

use rivet_i18n::t;
use std::time::{Duration, Instant};

use eframe::egui::{self, Align2, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::palette::mix;
use rivet_look::theme::{r_lg, r_md, r_sm};

use crate::glyph;
use crate::mpris::Cmd;
use crate::quick::tool_button;
use crate::ui::{Act, Kit, Model, on, one_line, ui_font};

pub const WIDTH: f32 = 372.0;
pub const PAD: f32 = 18.0;
const ART: f32 = 112.0;
const GAP: f32 = 14.0;
const VIZ: f32 = 26.0;
const PROGRESS: f32 = 34.0;
const CONTROLS: f32 = 50.0;
const VOLUME: f32 = 30.0;
const CHIP: f32 = 28.0;
const CHIP_GAP: f32 = 6.0;
const EMPTY: f32 = 96.0;

/// How many players' chips fit on a row of the switcher.
const PER_ROW: usize = 3;

pub fn height(m: &Model) -> f32 {
    let Some(md) = &m.status.media else { return EMPTY };
    let mut h = PAD * 2.0 + ART + GAP;
    if m.s.media_viz && m.extra.viz.is_some() {
        h += VIZ + 8.0;
    }
    if m.status.media_clock.len > 0.0 {
        h += PROGRESS + 4.0;
    }
    h += CONTROLS;
    if md.volume.is_some() {
        h += 8.0 + VOLUME;
    }
    let n = m.status.players.len();
    if n > 1 {
        let rows = n.div_ceil(PER_ROW) as f32;
        h += GAP + rows * CHIP + (rows - 1.0) * CHIP_GAP;
    }
    h
}

/// 3:07, or 1:02:45 past the hour.
pub fn clock(secs: u32) -> String {
    if secs >= 3600 { format!("{}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60) } else { format!("{}:{:02}", secs / 60, secs % 60) }
}

pub fn popup(ui: &mut egui::Ui, m: &mut Model, kit: &mut Kit) {
    let v = ui.visuals().clone();
    let weak = v.weak_text_color();
    let area = ui.max_rect();
    let p = ui.painter().clone();
    let Some(md) = m.status.media.clone() else {
        p.text(area.center() - Vec2::new(0.0, 9.0), Align2::CENTER_CENTER, t!("media-pop-nothing-is-playing"), ui_font(13.5), v.text_color());
        p.text(area.center() + Vec2::new(0.0, 11.0), Align2::CENTER_CENTER, t!("media-pop-music-and-videos-from-any-app-show-here"), ui_font(12.0), weak);
        return;
    };
    let retro = rivet_look::theme::retro();
    let accent = kit.tone(m.s, crate::style::Slot::Active);
    let cover = kit.cover(ui.ctx(), &md.art);

    // The plate: the cover, blurred, under a veil of the card's own color; in Retro, the
    // cover's color, flat and outlined.
    let plate = Rect::from_min_max(area.min - Vec2::splat(PAD - 6.0), Pos2::new(area.right() + PAD - 6.0, area.top() + ART + 10.0));
    let pr = (r_lg() as f32 - 4.0).max(0.0);
    match &cover {
        Some(c) if !retro => {
            crate::bar::rounded_image(&p, &c.blur, plate, pr, Color32::WHITE);
            let veil = if v.dark_mode { 0.58 } else { 0.66 };
            p.rect_filled(plate, pr, v.panel_fill.gamma_multiply(veil));
        }
        Some(c) => {
            p.rect_filled(plate, pr, mix(v.panel_fill, c.tone, if v.dark_mode { 0.35 } else { 0.28 }));
            p.rect_stroke(plate, pr, Stroke::new(1.0, rivet_look::theme::retro_frame(&v)), egui::StrokeKind::Inside);
        }
        None => {
            p.rect_filled(plate, pr, mix(v.panel_fill, accent, 0.10));
        }
    }

    // The cover, else the player's icon on a tile, else a play symbol.
    let cr = Rect::from_min_size(area.min + Vec2::new(-2.0, -2.0), Vec2::splat(ART));
    let radius = r_md() as f32;
    match &cover {
        Some(c) if retro => {
            p.rect_filled(cr.translate(Vec2::splat(3.0)), radius, rivet_look::theme::retro_ink(&v));
            rivet_look::ink::picture(&p, cr, c.tex.id(), radius, rivet_look::theme::retro_strong(&v), 1.5);
        }
        Some(c) => {
            p.add(egui::Shape::Rect(egui::epaint::RectShape::filled(cr.translate(Vec2::new(0.0, 3.0)), radius, Color32::from_black_alpha(if v.dark_mode { 90 } else { 40 })).with_blur_width(10.0)));
            crate::bar::rounded_image(&p, &c.tex, cr, radius, Color32::WHITE);
        }
        None => {
            p.rect_filled(cr, radius, mix(v.panel_fill, accent, 0.2));
            match kit.player_icon(ui.ctx(), m.apps, &md.app, 56.0) {
                Some(t) => {
                    p.image(t.id(), Rect::from_center_size(cr.center(), Vec2::splat(56.0)), Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                }
                None => glyph::play(&p, cr.center(), true, accent),
            }
        }
    }

    // The track beside it: the title (two lines at most), who it's by, the album.
    let tx = cr.right() + 14.0;
    let tw = area.right() - tx;
    let mut y = cr.top() + 2.0;
    let title = if md.title.is_empty() { t!("media-pop-playing") } else { md.title.as_str() };
    let mut job = egui::text::LayoutJob::single_section(title.replace('\n', " "), egui::TextFormat { font_id: ui_font(16.0), color: v.strong_text_color(), ..Default::default() });
    job.wrap = egui::text::TextWrapping { max_width: tw, max_rows: 2, break_anywhere: false, overflow_character: Some('…') };
    let g = p.layout_job(job);
    let h = g.size().y;
    p.galley(Pos2::new(tx, y), g, v.strong_text_color());
    y += h + 4.0;
    let by = if md.artist.is_empty() { md.site.as_str() } else { md.artist.as_str() };
    // On the plate, a step stronger than the card's own text, so they read over any cover.
    for (text, size, col) in [(by, 13.0, mix(v.text_color(), v.strong_text_color(), 0.6)), (md.album.as_str(), 12.5, v.text_color())] {
        if text.is_empty() {
            continue;
        }
        let g = one_line(&p, text, ui_font(size), col, tw);
        let h = g.size().y;
        p.galley(Pos2::new(tx, y), g, col);
        y += h + 3.0;
    }
    // Where it plays, at the cover's foot: the player, to bring to the front.
    let icon = kit.player_icon(ui.ctx(), m.apps, &md.app, 16.0);
    let app_name = crate::ui::find_app(m.apps, &md.app).map(|a| a.name.clone()).unwrap_or_else(|| md.player.clone());
    let label = one_line(&p, &md.player, ui_font(12.0), v.text_color(), tw - 44.0);
    let ow = label.size().x + if icon.is_some() { 22.0 } else { 0.0 } + 26.0;
    let or = Rect::from_min_size(Pos2::new(tx - 6.0, cr.bottom() - 26.0), Vec2::new(ow.min(tw + 6.0), 26.0));
    let resp = ui.interact(or, egui::Id::unique("media-open"), Sense::click()).role(Role::Button, t!("media-pop-open-app", app = app_name.as_str()));
    if resp.hovered() {
        p.rect_filled(or, r_sm(), mix(v.panel_fill, v.text_color(), 0.12));
    }
    let mut x = or.left() + 6.0;
    if let Some(t) = &icon {
        p.image(t.id(), Rect::from_center_size(Pos2::new(x + 8.0, or.center().y), Vec2::splat(16.0)), Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        x += 22.0;
    }
    let lh = label.size().y;
    p.galley(Pos2::new(x, or.center().y - lh / 2.0), label, v.text_color());
    arrow_out(&p, Pos2::new(or.right() - 11.0, or.center().y), if resp.hovered() { v.strong_text_color() } else { weak });
    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(t!("media-pop-open-app", app = app_name.as_str())).clicked() {
        m.acts.push(Act::MediaOpen);
    }
    let mut y = cr.bottom() + 2.0 + GAP;

    if m.s.media_viz
        && let Some(bands) = &m.extra.viz
    {
        let vr = Rect::from_min_size(Pos2::new(area.left(), y), Vec2::new(area.width(), VIZ));
        crate::bar::viz_bars(&p, vr, bands, if md.playing { accent.gamma_multiply(0.8) } else { mix(v.panel_fill, v.text_color(), 0.2) });
        y += VIZ + 8.0;
    }

    let c = m.status.media_clock;
    if c.len > 0.0 {
        let row = Rect::from_min_size(Pos2::new(area.left(), y), Vec2::new(area.width(), PROGRESS));
        seek_bar(ui, &p, row, &md, c, accent, m);
        y += PROGRESS + 4.0;
        if md.playing {
            // The bar moves on its own: a point every half second at most.
            ui.ctx().request_repaint_after(Duration::from_millis(500));
        }
    }

    // Shuffle at the start, repeat at the end, where the player has them; the rest between.
    let cy = y + CONTROLS / 2.0;
    let cx = area.center().x;
    let ink = |hot: bool, on: bool| {
        if on {
            accent
        } else if hot {
            v.strong_text_color()
        } else {
            v.text_color()
        }
    };
    if let Some(on) = md.shuffle {
        let br = Rect::from_center_size(Pos2::new(area.left() + 18.0, cy), Vec2::splat(34.0));
        if toggle_button(ui, br, "media-shuffle", if on { t!("media-pop-shuffle-on") } else { t!("media-pop-shuffle-off") }, on, accent, &|p, c, hot| shuffle(p, c, ink(hot, on))) {
            m.acts.push(Act::Media(Cmd::Shuffle(!on)));
        }
    }
    if let Some(r) = md.repeat {
        let br = Rect::from_center_size(Pos2::new(area.right() - 18.0, cy), Vec2::splat(34.0));
        let on = r != crate::mpris::Repeat::Off;
        if toggle_button(ui, br, "media-repeat", r.label(), on, accent, &|p, c, hot| repeat(p, c, ink(hot, on), r == crate::mpris::Repeat::Track)) {
            m.acts.push(Act::Media(Cmd::Repeat(r.next())));
        }
    }
    for (dx, cmd, tip, forward, can) in [(-64.0, Cmd::Previous, t!("media-pop-previous"), false, md.can_prev), (64.0, Cmd::Next, t!("media-pop-next"), true, md.can_next)] {
        let br = Rect::from_center_size(Pos2::new(cx + dx, cy), Vec2::splat(38.0));
        if !can {
            glyph::skip(&p, br.center(), forward, mix(v.panel_fill, v.text_color(), 0.3));
            continue;
        }
        if tool_button(ui, br, tip, tip, &|p, c, col| glyph::skip(p, c, forward, col)) {
            m.acts.push(Act::Media(cmd));
        }
    }
    let pc = Pos2::new(cx, cy);
    let br = Rect::from_center_size(pc, Vec2::splat(46.0));
    let tip = if md.playing { t!("media-pop-pause") } else { t!("media-pop-play") };
    let resp = ui.interact(br, egui::Id::unique("media-play"), Sense::click()).role(Role::Button, tip);
    let fill = if resp.hovered() { mix(accent, v.text_color(), 0.12) } else { accent };
    if retro {
        p.circle_filled(pc + Vec2::splat(2.5), 23.0, rivet_look::theme::retro_ink(&v));
        p.circle(pc, 23.0, fill, Stroke::new(1.5, rivet_look::theme::retro_strong(&v)));
    } else {
        p.circle_filled(pc, 23.0, fill);
    }
    glyph::play(&p, pc + Vec2::new(if md.playing { 0.0 } else { 1.0 }, 0.0), !md.playing, on(accent));
    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip).clicked() {
        m.acts.push(Act::Media(Cmd::PlayPause));
    }
    let mut y = y + CONTROLS;

    if let Some(vol) = md.volume {
        y += 8.0;
        let row = Rect::from_min_size(Pos2::new(area.left(), y), Vec2::new(area.width(), VOLUME));
        volume_row(ui, &p, row, vol, accent, m);
        y += VOLUME;
    }

    if m.status.players.len() > 1 {
        y += GAP;
        switcher(ui, &p, Rect::from_min_max(Pos2::new(area.left(), y), Pos2::new(area.right(), area.bottom())), &md, accent, m, kit);
    }
}

/// How far in it is, with the times under it: click or drag along it to jump.
fn seek_bar(ui: &mut egui::Ui, p: &egui::Painter, row: Rect, md: &crate::sys::Media, c: crate::mpris::Clock, accent: Color32, m: &mut Model) {
    let v = ui.visuals().clone();
    let weak = v.weak_text_color();
    let track = Rect::from_min_max(Pos2::new(row.left(), row.top() + 5.0), Pos2::new(row.right(), row.top() + 9.0));
    let id = egui::Id::unique("media-seek");
    let resp = ui.interact(track.expand2(Vec2::new(0.0, 8.0)), id, if md.can_seek { Sense::click_and_drag() } else { Sense::hover() }).role(Role::Slider, t!("media-pop-position"));
    let at = c.at(Instant::now());
    resp.ctx.accesskit_node_builder(resp.id, |n| {
        n.set_numeric_value(at);
        n.set_min_numeric_value(0.0);
        n.set_max_numeric_value(c.len);
        n.set_value(t!("media-pop-position-of", at = clock(at as u32), length = clock(c.len as u32)));
    });
    let held = ui.ctx().data(|d| d.get_temp::<f32>(id));
    let pointer = resp.interact_pointer_pos().map(|p| ((p.x - track.left()) / track.width()).clamp(0.0, 1.0));
    let mut part = c.part(Instant::now());
    if md.can_seek {
        if resp.dragged() {
            if let Some(f) = pointer {
                ui.ctx().data_mut(|d| d.insert_temp(id, f));
                part = f;
            }
        } else if resp.drag_stopped() || resp.clicked() {
            if let Some(f) = pointer.or(held) {
                m.acts.push(Act::Media(Cmd::SetPosition(f as f64 * c.len)));
                part = f;
            }
            ui.ctx().data_mut(|d| d.remove::<f32>(id));
        } else if let Some(f) = held {
            part = f;
        }
    }
    p.rect_filled(track, track.height() / 2.0, mix(v.panel_fill, v.text_color(), 0.14));
    p.rect_filled(Rect::from_min_max(track.min, Pos2::new(track.left() + track.width() * part, track.bottom())), 2.0, if md.playing { accent } else { mix(accent, v.panel_fill, 0.35) });
    if md.can_seek && (resp.hovered() || resp.dragged()) {
        let k = Pos2::new(track.left() + track.width() * part, track.center().y);
        p.circle_filled(k, 6.5, v.panel_fill);
        p.circle_stroke(k, 6.5, Stroke::new(2.0, accent));
    }
    if md.can_seek {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    let shown = (part as f64 * c.len) as u32;
    p.text(Pos2::new(row.left(), row.bottom() - 9.0), Align2::LEFT_CENTER, clock(if held.is_some() { shown } else { at as u32 }), ui_font(11.5), weak);
    p.text(Pos2::new(row.right(), row.bottom() - 9.0), Align2::RIGHT_CENTER, clock(c.len as u32), ui_font(11.5), weak);
}

/// The player's own volume: a speaker, a thin slider, the percent.
fn volume_row(ui: &mut egui::Ui, p: &egui::Painter, row: Rect, vol: u32, accent: Color32, m: &mut Model) {
    let v = ui.visuals().clone();
    let ic = Pos2::new(row.left() + 10.0, row.center().y);
    glyph::speaker(p, ic, vol == 0, if vol == 0 { v.weak_text_color() } else { v.text_color() });
    let track = Rect::from_min_max(Pos2::new(row.left() + 32.0, row.center().y - 2.0), Pos2::new(row.right() - 46.0, row.center().y + 2.0));
    let id = egui::Id::unique("media-volume");
    let resp = ui.interact(track.expand2(Vec2::new(6.0, 10.0)), id, Sense::click_and_drag()).role(Role::Slider, t!("media-pop-player-volume"));
    resp.ctx.accesskit_node_builder(resp.id, |n| {
        n.set_numeric_value(vol as f64);
        n.set_min_numeric_value(0.0);
        n.set_max_numeric_value(100.0);
        n.set_value(format!("{vol}%"));
    });
    let held = ui.ctx().data(|d| d.get_temp::<u32>(id));
    let mut shown = held.unwrap_or(vol);
    if let Some(x) = resp.interact_pointer_pos().filter(|_| resp.dragged() || resp.clicked()) {
        let nv = (((x.x - track.left()) / track.width()).clamp(0.0, 1.0) * 100.0).round() as u32;
        if held != Some(nv) {
            ui.ctx().data_mut(|d| d.insert_temp(id, nv));
            m.acts.push(Act::Media(Cmd::Volume(nv as f64 / 100.0)));
        }
        shown = nv;
    } else if resp.drag_stopped() || (held.is_some() && !resp.dragged()) {
        ui.ctx().data_mut(|d| d.remove::<u32>(id));
    }
    let frac = shown.min(100) as f32 / 100.0;
    p.rect_filled(track, track.height() / 2.0, mix(v.panel_fill, v.text_color(), 0.16));
    p.rect_filled(Rect::from_min_size(track.min, Vec2::new(track.width() * frac, track.height())), 2.0, accent);
    let knob = Rect::from_center_size(Pos2::new(track.left() + track.width() * frac, track.center().y), Vec2::new(12.0, 18.0));
    let hot = resp.hovered() || resp.dragged();
    p.rect_filled(knob, knob.height() / 2.0, v.panel_fill);
    p.rect_stroke(knob, knob.height() / 2.0, Stroke::new(1.5, if hot { accent } else { mix(v.panel_fill, v.text_color(), 0.45) }), egui::StrokeKind::Inside);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    p.text(Pos2::new(row.right(), row.center().y), Align2::RIGHT_CENTER, format!("{shown}%"), ui_font(12.0), v.weak_text_color());
}

/// Every player there is, as chips with their apps' icons: the one shown is filled.
fn switcher(ui: &mut egui::Ui, p: &egui::Painter, area: Rect, md: &crate::sys::Media, accent: Color32, m: &mut Model, kit: &mut Kit) {
    let v = ui.visuals().clone();
    let tabs = m.status.players.clone();
    let per = tabs.len().min(PER_ROW);
    let w = (area.width() - CHIP_GAP * (per as f32 - 1.0)) / per as f32;
    for (i, t) in tabs.iter().enumerate() {
        let (row, col) = (i / PER_ROW, i % PER_ROW);
        let r = Rect::from_min_size(Pos2::new(area.left() + col as f32 * (w + CHIP_GAP), area.top() + row as f32 * (CHIP + CHIP_GAP)), Vec2::new(w, CHIP));
        let shown = t.bus == md.bus;
        let resp = ui.interact(r, egui::Id::unique(("media-player", i)), Sense::click()).role(Role::Button, t!("media-pop-show-player", player = t.name.as_str()));
        let resp = resp.toggled(shown);
        let fill = if shown {
            mix(v.panel_fill, accent, 0.22)
        } else if resp.hovered() {
            mix(v.panel_fill, v.text_color(), 0.1)
        } else {
            mix(v.panel_fill, v.text_color(), 0.05)
        };
        let radius = if rivet_look::theme::square() { 0.0 } else { CHIP / 2.0 };
        p.rect_filled(r, radius, fill);
        if shown {
            p.rect_stroke(r, radius, Stroke::new(1.0, mix(v.panel_fill, accent, 0.6)), egui::StrokeKind::Inside);
        }
        let mut x = r.left() + 8.0;
        if let Some(icon) = kit.player_icon(ui.ctx(), m.apps, &t.app, 16.0) {
            p.image(icon.id(), Rect::from_center_size(Pos2::new(x + 8.0, r.center().y), Vec2::splat(16.0)), Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
            x += 22.0;
        }
        let dot = if t.playing { 10.0 } else { 0.0 };
        let col = if shown { v.strong_text_color() } else { v.text_color() };
        let g = one_line(p, &t.name, ui_font(12.0), col, r.right() - x - 8.0 - dot);
        let gh = g.size().y;
        p.galley(Pos2::new(x, r.center().y - gh / 2.0), g, col);
        if t.playing {
            p.circle_filled(Pos2::new(r.right() - 10.0, r.center().y), 3.0, accent);
        }
        let tip = if t.title.is_empty() { t.name.clone() } else { format!("{}: {}", t.name, t.title) };
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip).clicked() && !shown {
            m.acts.push(Act::Media(Cmd::Pick(t.bus.clone())));
        }
    }
}

/// A button that's on or off: on, a soft fill and a dot under it.
#[allow(clippy::too_many_arguments)]
fn toggle_button(ui: &mut egui::Ui, r: Rect, id: &str, tip: &str, on: bool, accent: Color32, draw: &dyn Fn(&egui::Painter, Pos2, bool)) -> bool {
    let v = ui.visuals().clone();
    let resp = ui.interact(r, egui::Id::unique(id), Sense::click()).role(Role::Switch, tip).toggled(on);
    let p = ui.painter();
    if resp.hovered() {
        p.rect_filled(r, r_sm(), mix(v.panel_fill, v.text_color(), 0.09));
    }
    draw(p, r.center() - Vec2::new(0.0, if on { 2.0 } else { 0.0 }), resp.hovered());
    if on {
        p.circle_filled(Pos2::new(r.center().x, r.center().y + 9.0), 1.8, accent);
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip).clicked()
}

/// Two crossing arrows.
fn shuffle(p: &egui::Painter, c: Pos2, col: Color32) {
    let s = Stroke::new(1.6, col);
    let pts = |a: [f32; 2], b: [f32; 2], cc: [f32; 2], d: [f32; 2]| {
        let curve = egui::epaint::CubicBezierShape::from_points_stroke([c + Vec2::from(a), c + Vec2::from(b), c + Vec2::from(cc), c + Vec2::from(d)], false, Color32::TRANSPARENT, s);
        p.add(curve);
    };
    pts([-7.0, -4.0], [-1.0, -4.0], [1.0, 4.0], [6.0, 4.0]);
    pts([-7.0, 4.0], [-1.0, 4.0], [1.0, -4.0], [6.0, -4.0]);
    for y in [-4.0, 4.0] {
        p.line_segment([c + Vec2::new(4.0, y - 2.5), c + Vec2::new(6.8, y)], s);
        p.line_segment([c + Vec2::new(4.0, y + 2.5), c + Vec2::new(6.8, y)], s);
    }
}

/// A loop of arrows; repeating one track, a small 1 in it.
fn repeat(p: &egui::Painter, c: Pos2, col: Color32, one: bool) {
    let s = Stroke::new(1.6, col);
    let r = Rect::from_center_size(c, Vec2::new(14.0, 9.0));
    p.add(egui::Shape::line(vec![Pos2::new(r.left() + 3.0, r.bottom()), Pos2::new(r.left(), r.bottom()), Pos2::new(r.left(), r.top()), Pos2::new(r.right() - 1.0, r.top())], s));
    p.add(egui::Shape::line(vec![Pos2::new(r.right() - 3.0, r.top()), Pos2::new(r.right(), r.top()), Pos2::new(r.right(), r.bottom()), Pos2::new(r.left() + 1.0, r.bottom())], s));
    p.line_segment([Pos2::new(r.right() - 3.5, r.top() - 2.5), Pos2::new(r.right() - 1.0, r.top())], s);
    p.line_segment([Pos2::new(r.left() + 3.5, r.bottom() + 2.5), Pos2::new(r.left() + 1.0, r.bottom())], s);
    if one {
        p.text(c, Align2::CENTER_CENTER, "1", ui_font(8.5), col);
    }
}

/// An arrow out of a corner: opens elsewhere.
fn arrow_out(p: &egui::Painter, c: Pos2, col: Color32) {
    let s = Stroke::new(1.4, col);
    p.line_segment([c + Vec2::new(-3.0, 3.0), c + Vec2::new(3.0, -3.0)], s);
    p.line_segment([c + Vec2::new(-1.0, -3.0), c + Vec2::new(3.0, -3.0)], s);
    p.line_segment([c + Vec2::new(3.0, -3.0), c + Vec2::new(3.0, 1.0)], s);
}

#[cfg(test)]
mod tests {
    #[test]
    fn times() {
        assert_eq!(super::clock(187), "3:07");
        assert_eq!(super::clock(3765), "1:02:45");
    }
}
