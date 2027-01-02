//! Round two of the quick settings explorations, behind the same hidden quick_style setting:
//! layouts that leave the popup's card behind and draw over the whole screen themselves.
//! Island, a pill over the top panel that grows in place into the controls, with what's going
//! on (playing, the volume) shown in the pill; Radial, a ring round the pointer for the mouse and
//! touch, with rings of networks and outputs beyond it; Desk, the whole screen as a toy desk
//! (a radio for the volume, a lamp for night light, a cassette for what's playing, a meter for
//! the battery); Command, settings typed as words ("wifi off", "vol 30", "dark") with the state
//! as chips that light up as the words match.

use std::f32::consts::{PI, TAU};

use eframe::egui::{self, Align2, Color32, FontId, Key, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use rivet_i18n::t;
use rivet_look::a11y::{Access, Role};
use rivet_look::palette::mix;
use rivet_look::theme::r_sm;

use crate::config::QuickStyle;
use crate::glyph;
use crate::quick::{Toggle, toggles, tool_button};
use crate::quick_alt::{Ink, centred, fat_slider, focus_ring, more_of, open_more, radius_for, surface};
use crate::style::Slot;
use crate::ui::{Act, Kit, Model, Popup, PopupKind, one_line, ui_font};

// ------------------------------------------------------------------ shared

/// In pictures (rivet-shell --screenshot) only: the RIVET_SHELL_QUICK_* variables set the scene.
fn shot_var(name: &str) -> Option<String> {
    crate::config::NO_SAVE.load(std::sync::atomic::Ordering::Relaxed).then(|| std::env::var(name).ok()).flatten()
}

fn shot() -> bool {
    crate::config::NO_SAVE.load(std::sync::atomic::Ordering::Relaxed)
}

/// How far open it is (0 to 1, eased), and whether this is the frame it opened on.
fn opening(ctx: &egui::Context) -> (f32, bool) {
    let id = egui::Id::unique("quick-free-open");
    let now = ctx.input(|i| i.time);
    let (opened, last) = ctx.data(|d| d.get_temp::<(f64, f64)>(id)).unwrap_or((f64::MIN, f64::MIN));
    let fresh = now - last > 0.4;
    let opened = if fresh { now } else { opened };
    ctx.data_mut(|d| d.insert_temp(id, (opened, now)));
    if let Some(t) = shot_var("RIVET_SHELL_QUICK_T").and_then(|v| v.parse::<f32>().ok()) {
        return (ease(t.clamp(0.0, 1.0)), fresh);
    }
    if shot() {
        return (1.0, fresh);
    }
    let t = ((now - opened) / 0.34).clamp(0.0, 1.0) as f32;
    if t < 1.0 {
        ctx.request_repaint();
    }
    (ease(t), fresh)
}

/// Out fast, with a little overshoot, as a spring settles.
fn ease(t: f32) -> f32 {
    let c = 1.2;
    let u = t - 1.0;
    1.0 + (c + 1.0) * u * u * u + c * u * u
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn lerp_rect(a: Rect, b: Rect, t: f32) -> Rect {
    Rect::from_min_max(Pos2::new(lerp(a.left(), b.left(), t), lerp(a.top(), b.top(), t)), Pos2::new(lerp(a.right(), b.right(), t), lerp(a.bottom(), b.bottom(), t)))
}

fn temp<T: Clone + Send + Sync + 'static>(ctx: &egui::Context, key: &str) -> Option<T> {
    ctx.data(|d| d.get_temp::<T>(egui::Id::unique(("quick-free", key))))
}

fn set_temp<T: Clone + Send + Sync + 'static>(ctx: &egui::Context, key: &str, v: T) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique(("quick-free", key)), v));
}

pub fn show(ui: &mut egui::Ui, pop: &mut Popup, m: &mut Model, kit: &mut Kit) {
    let full = ui.max_rect();
    pop.card = None;
    pop.join = None;
    let anchor = pop.anchor_x;
    let PopupKind::Control { drag } = &mut pop.kind else { return };
    let (t, fresh) = opening(ui.ctx());
    // Under everything drawn after it: a click on nothing of ours closes.
    let back = ui.interact(full, egui::Id::unique("quick-free-back"), Sense::click()).role(Role::Button, t!("ui-close"));
    let mut acts = Vec::new();
    let mut esc = ui.input(|i| i.key_pressed(Key::Escape));
    let inside = match m.s.quick_style {
        QuickStyle::Island => island(ui, full, t, drag, m, kit, &mut acts),
        QuickStyle::Radial => radial(ui, full, t, fresh, anchor, drag, &mut esc, m, kit, &mut acts),
        QuickStyle::Desk => desk(ui, full, t, drag, m, kit, &mut acts),
        QuickStyle::Command => command(ui, full, t, fresh, &mut esc, m, kit, &mut acts),
        _ => Vec::new(),
    };
    let on_ours = ui.input(|i| i.pointer.interact_pos().is_some_and(|p| inside.iter().any(|r| r.contains(p))));
    if (back.clicked() || back.secondary_clicked()) && !on_ours || esc {
        acts.push(Act::Close);
    }
    m.acts.extend(acts);
}

/// The switches' colors.
fn tones(m: &Model, kit: &Kit) -> (Color32, Color32, Color32) {
    (kit.tone(m.s, Slot::Toggle), kit.accent(m.s), kit.tone(m.s, Slot::Slider))
}

/// What a switch is called and set to, on one line.
fn caption(t: &Toggle) -> String {
    format!("{} · {}", t.title, t.sub)
}

// ------------------------------------------------------------------ Island

#[derive(Clone, Copy, PartialEq)]
enum IslandState {
    /// At rest in the panel: what's playing.
    Pill,
    /// The volume changing, shown in the pill.
    Volume,
    /// Grown into the controls.
    Open,
}

const ISLAND_W: f32 = 508.0;

fn island_height() -> f32 {
    18.0 * 2.0 + 64.0 + 14.0 + 50.0 + 26.0 + 10.0 + 38.0 + 12.0 + 30.0
}

/// The island's body: dark in both modes, as a cut-out would be; ink with a hard shadow in Retro;
/// a dark display set in the case in Aged Beige.
fn island_body(ui: &egui::Ui, r: Rect, radius: f32, accent: Color32) -> Color32 {
    let v = ui.visuals();
    let p = ui.painter();
    if rivet_look::theme::beige_drawn() {
        let c = rivet_look::beige::of(v);
        let fill = mix(c.dark, Color32::BLACK, 0.55);
        rivet_look::beige::paint_filled(p, r, fill, rivet_look::beige::Bevel::Sunken, &c);
        return fill;
    }
    let fill = mix(INK, accent, 0.05);
    if rivet_look::style::retro(ui.ctx()) {
        p.rect_filled(r.translate(Vec2::splat(4.0)), radius, accent);
        p.rect_filled(r, radius, fill);
        p.rect_stroke(r, radius, Stroke::new(2.0, rivet_look::theme::retro_ink(v)), egui::StrokeKind::Inside);
    } else {
        p.add(Shape::Rect(egui::epaint::RectShape::filled(r.translate(Vec2::new(0.0, 6.0)), radius, Color32::from_black_alpha(90)).with_blur_width(18.0)));
        let glass = rivet_look::style::glass(ui.ctx());
        p.rect_filled(r, radius, if glass { fill.gamma_multiply(0.88) } else { fill });
        p.rect_stroke(r, radius, Stroke::new(1.0, mix(fill, Color32::WHITE, if glass { 0.22 } else { 0.08 })), egui::StrokeKind::Inside);
    }
    fill
}

const INK: Color32 = Color32::from_rgb(14, 14, 18); // check-app: allow (the island stays dark in every style and mode, as a cut-out does)

/// Visuals for what's drawn on the island: the style's own, made dark, on the island's body.
fn on_island(v: &egui::Visuals, body: Color32) -> egui::Visuals {
    let mut d = v.clone();
    d.dark_mode = true;
    d.panel_fill = body;
    d.window_fill = body;
    d.extreme_bg_color = mix(body, Color32::WHITE, 0.06);
    d.widgets.noninteractive.fg_stroke.color = mix(body, Color32::WHITE, 0.86);
    d.widgets.inactive.fg_stroke.color = mix(body, Color32::WHITE, 0.86);
    d.widgets.hovered.fg_stroke.color = Color32::WHITE;
    d.widgets.active.fg_stroke.color = Color32::WHITE;
    d.weak_text_color = Some(mix(body, Color32::WHITE, 0.55));
    d.window_stroke.color = mix(body, Color32::WHITE, 0.3);
    d
}

#[allow(clippy::too_many_arguments)]
fn island(ui: &mut egui::Ui, full: Rect, t: f32, drag: &mut Option<(u8, u32)>, m: &mut Model, kit: &mut Kit, acts: &mut Vec<Act>) -> Vec<Rect> {
    let state = match shot_var("RIVET_SHELL_QUICK_STATE").as_deref() {
        Some("pill") => IslandState::Pill,
        Some("volume") => IslandState::Volume,
        _ => IslandState::Open,
    };
    let (tone, accent, slide) = tones(m, kit);
    let top = crate::panels::room(&m.s.panels, m.output, crate::config::Edge::Top);
    let cy = if top > 0.0 { full.top() + top / 2.0 } else { full.top() + 22.0 };
    let pill = Rect::from_center_size(Pos2::new(full.center().x, cy), Vec2::new(360.0, 30.0));
    let goal = match state {
        IslandState::Pill => pill,
        IslandState::Volume => Rect::from_min_size(Pos2::new(full.center().x - 180.0, pill.top()), Vec2::new(360.0, 46.0)),
        IslandState::Open => Rect::from_min_size(Pos2::new(full.center().x - ISLAND_W / 2.0, pill.top()), Vec2::new(ISLAND_W, island_height())),
    };
    let r = lerp_rect(pill, goal, t);
    let radius = if rivet_look::theme::beige_drawn() { 0.0 } else { lerp(15.0, if state == IslandState::Open { 34.0 } else { 23.0 }, t.min(1.0)) };
    let body = island_body(ui, r, radius, accent);
    let v = on_island(ui.visuals(), body);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r));
    *child.visuals_mut() = v.clone();
    child.set_clip_rect(r);
    child.spacing_mut().item_spacing.y = 0.0;
    let small = match state {
        IslandState::Open => (1.0 - t * 2.5).clamp(0.0, 1.0),
        _ => 1.0,
    };
    if small > 0.0 && state != IslandState::Volume {
        child.set_opacity(small);
        pill_face(&mut child, r, m, kit, slide);
    }
    match state {
        IslandState::Volume => volume_face(&mut child, r, m, slide),
        IslandState::Open if t > 0.45 => {
            child.set_opacity(((t - 0.45) / 0.55).clamp(0.0, 1.0));
            island_open(&mut child, r.shrink(18.0), drag, m, kit, tone, accent, slide, acts);
        }
        _ => {}
    }
    vec![r]
}

/// The pill at rest, in the panel's middle in place of the clock: the time, and what's playing
/// (its cover, its title and a little level meter).
fn pill_face(ui: &mut egui::Ui, r: Rect, m: &Model, kit: &mut Kit, tone: Color32) {
    let v = ui.visuals().clone();
    let p = ui.painter().clone();
    let cy = r.center().y;
    let time = crate::ui::clock_text(&chrono::Local::now(), "%H:%M");
    let tg = p.layout_no_wrap(time, ui_font(13.5), v.strong_text_color());
    let tw = tg.size().x;
    p.galley(Pos2::new(r.right() - 16.0 - tw, cy - tg.size().y / 2.0), tg, v.strong_text_color());
    if let Some(md) = &m.status.media {
        let title = if md.artist.is_empty() { md.title.clone() } else { format!("{} · {}", md.title, md.artist) };
        let g = one_line(&p, &title, ui_font(12.5), v.text_color(), r.width() - tw - 100.0);
        p.galley(Pos2::new(r.left() + 36.0, cy - g.size().y / 2.0), g, v.text_color());
        let cr = Rect::from_center_size(Pos2::new(r.left() + 18.0, cy), Vec2::splat(20.0));
        match kit.cover(ui.ctx(), &md.art) {
            Some(c) => crate::bar::rounded_image(&p, &c.tex, cr, 10.0, Color32::WHITE),
            None => {
                p.circle_filled(cr.center(), 10.0, mix(v.panel_fill, tone, 0.4));
            }
        }
        // A little level meter that moves while it plays.
        let now = ui.input(|i| i.time) as f32;
        for k in 0..4 {
            let phase = if md.playing { (now * 5.0 + k as f32 * 1.7).sin() * 0.5 + 0.5 } else { 0.15 };
            let h = 4.0 + 10.0 * if shot() { [0.5, 0.9, 0.35, 0.7][k] } else { phase };
            let x = r.right() - tw - 48.0 + k as f32 * 5.0;
            p.rect_filled(Rect::from_min_max(Pos2::new(x, cy - h / 2.0), Pos2::new(x + 3.0, cy + h / 2.0)), 1.5, tone);
        }
        if md.playing && !shot() {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(60));
        }
    }
}

/// The volume changing, in the pill: the speaker, a level, the number.
fn volume_face(ui: &mut egui::Ui, r: Rect, m: &Model, tone: Color32) {
    let v = ui.visuals().clone();
    let p = ui.painter().clone();
    let (vol, muted) = m.status.volume.unwrap_or((0, false));
    let cy = r.center().y;
    glyph::speaker(&p, Pos2::new(r.left() + 26.0, cy), muted, v.strong_text_color());
    let track = Rect::from_min_max(Pos2::new(r.left() + 48.0, cy - 3.0), Pos2::new(r.right() - 58.0, cy + 3.0));
    p.rect_filled(track, rivet_look::theme::r_xs(), mix(v.panel_fill, Color32::WHITE, 0.16));
    p.rect_filled(Rect::from_min_size(track.min, Vec2::new(track.width() * vol.min(100) as f32 / 100.0, track.height())), 3.0, tone);
    p.text(Pos2::new(r.right() - 22.0, cy), Align2::RIGHT_CENTER, format!("{vol}"), FontId::monospace(14.0), v.strong_text_color());
}

#[allow(clippy::too_many_arguments)]
fn island_open(ui: &mut egui::Ui, area: Rect, drag: &mut Option<(u8, u32)>, m: &mut Model, kit: &mut Kit, tone: Color32, accent: Color32, slide: Color32, acts: &mut Vec<Act>) {
    let v = ui.visuals().clone();
    let p = ui.painter().clone();
    let mut y = area.top();
    // ---- what's playing, larger
    if let Some(md) = m.status.media.clone() {
        let row = Rect::from_min_size(Pos2::new(area.left(), y), Vec2::new(area.width(), 64.0));
        let cr = Rect::from_min_size(row.min, Vec2::splat(64.0));
        match kit.cover(ui.ctx(), &md.art) {
            Some(c) => crate::bar::rounded_image(&p, &c.tex, cr, 14.0, Color32::WHITE),
            None => {
                p.rect_filled(cr, rivet_look::theme::r_md(), mix(v.panel_fill, accent, 0.3));
                glyph::play(&p, cr.center(), !md.playing, accent);
            }
        }
        let x = cr.right() + 14.0;
        let tw = row.right() - x - 120.0;
        let title = if md.title.is_empty() { t!("quick-playing") } else { md.title.as_str() };
        let g = one_line(&p, title, ui_font(14.5), v.strong_text_color(), tw);
        p.galley(Pos2::new(x, row.top() + 8.0), g, v.strong_text_color());
        let sub = if md.artist.is_empty() { md.player.clone() } else { md.artist.clone() };
        let g = one_line(&p, &sub, ui_font(12.5), v.weak_text_color(), tw);
        p.galley(Pos2::new(x, row.top() + 29.0), g, v.weak_text_color());
        let (at, len) = m.status.media_pos;
        let track = Rect::from_min_size(Pos2::new(x, row.bottom() - 8.0), Vec2::new(row.right() - x, 3.0));
        p.rect_filled(track, rivet_look::theme::r_xs(), mix(v.panel_fill, Color32::WHITE, 0.16));
        let f = if len > 0 { (at as f32 / len as f32).clamp(0.0, 1.0) } else { 0.0 };
        p.rect_filled(Rect::from_min_size(track.min, Vec2::new(track.width() * f, 3.0)), 1.5, Color32::WHITE);
        for (k, (cmd, tip)) in [("previous", t!("quick-previous")), ("play-pause", if md.playing { t!("quick-pause") } else { t!("quick-play") }), ("next", t!("quick-next"))].into_iter().enumerate() {
            let br = Rect::from_center_size(Pos2::new(row.right() - 100.0 + k as f32 * 38.0, row.top() + 22.0), Vec2::splat(32.0));
            let clicked = match k {
                1 => tool_button(ui, br, cmd, tip, &|p, c, col| glyph::play(p, c, !md.playing, col)),
                _ => tool_button(ui, br, cmd, tip, &|p, c, col| glyph::skip(p, c, k == 2, col)),
            };
            if clicked {
                acts.push(Act::Media([crate::mpris::Cmd::Previous, crate::mpris::Cmd::PlayPause, crate::mpris::Cmd::Next][k].clone()));
            }
        }
        y = row.bottom() + 14.0;
    }
    // ---- the switches as round buttons; the one pointed at says what it is underneath
    let ts = toggles(m);
    let n = ts.len().max(1) as f32;
    let step = (area.width() / n).min(60.0);
    let x0 = area.center().x - step * n / 2.0;
    let mut said: Option<String> = None;
    for (i, t) in ts.iter().enumerate() {
        let c = Pos2::new(x0 + step * (i as f32 + 0.5), y + 24.0);
        let r = Rect::from_center_size(c, Vec2::splat(46.0));
        let resp = ui.interact(r, egui::Id::unique(("island-key", t.title)), Sense::click()).role(Role::Switch, t.title).toggled(t.on).described(t.sub.as_str());
        let ink = surface(ui, r, radius_for(r, true), t.on, resp.hovered(), tone, accent);
        (t.glyph)(ui.painter(), c, ink.icon, t.on);
        focus_ring(ui, &resp, r, radius_for(r, true), accent);
        if resp.hovered() || resp.has_focus() {
            said = Some(caption(t));
        }
        if resp.secondary_clicked()
            && let Some((pg, _)) = more_of(t)
        {
            open_more(ui, m, pg, c.x, false, acts);
        } else if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            acts.push(t.act.clone());
        }
    }
    y += 50.0;
    let line = said.unwrap_or_else(|| {
        let on: Vec<&str> = ts.iter().filter(|t| t.on).map(|t| t.title).collect();
        on.join(" · ")
    });
    let g = one_line(&p, &line, ui_font(12.0), v.weak_text_color(), area.width());
    p.galley(Pos2::new(area.center().x - g.size().x / 2.0, y + 4.0), g, v.weak_text_color());
    y += 26.0 + 10.0;
    // ---- the volume and brightness, side by side
    let half = (area.width() - 10.0) / 2.0;
    if let Some((vol, muted)) = m.status.volume {
        let r = Rect::from_min_size(Pos2::new(area.left(), y), Vec2::new(half, 38.0));
        if let Some(nv) = fat_slider(ui, r, 0, vol, muted, true, drag, slide, &|p, c, col| glyph::speaker(p, c, muted, col), acts) {
            acts.push(Act::SetVolume(nv));
        }
    }
    if let Some(b) = m.status.brightness {
        let r = Rect::from_min_size(Pos2::new(area.left() + half + 10.0, y), Vec2::new(half, 38.0));
        if let Some(nv) = fat_slider(ui, r, 1, b, false, true, drag, slide, &|p, c, col| glyph::sun(p, c, col), acts) {
            acts.push(Act::SetBrightness(nv));
        }
    }
    y += 38.0 + 12.0;
    // ---- the battery and who, settings and power
    let row = Rect::from_min_size(Pos2::new(area.left(), y), Vec2::new(area.width(), 30.0));
    let mut x = row.left() + 2.0;
    if let Some((pct, charging)) = m.status.battery {
        glyph::battery(&p, Pos2::new(x + 12.0, row.center().y), 20.0, pct, charging, v.text_color());
        p.text(Pos2::new(x + 28.0, row.center().y), Align2::LEFT_CENTER, format!("{pct}%"), ui_font(12.5), v.text_color());
        x += 70.0;
    }
    let name = if m.extra.user.is_empty() { crate::auth::login_name() } else { m.extra.user.clone() };
    p.text(Pos2::new(x, row.center().y), Align2::LEFT_CENTER, name, ui_font(12.5), v.weak_text_color());
    let pr = Rect::from_center_size(Pos2::new(row.right() - 16.0, row.center().y), Vec2::splat(30.0));
    if tool_button(ui, pr, "power", t!("quick-lock-suspend-restart-shut-down"), &|p, c, col| glyph::power(p, c, col)) {
        acts.push(Act::Open(Popup::at(PopupKind::power(None), pr.center().x, m.output)));
    }
    let sr = pr.translate(Vec2::new(-36.0, 0.0));
    if tool_button(ui, sr, "settings", t!("quick-settings"), &|p, c, col| glyph::gear(p, c, col)) {
        acts.extend([Act::Close, Act::Settings]);
    }
}

// ------------------------------------------------------------------ Radial

const HUB: f32 = 46.0;
const RING0: f32 = 56.0;
const RING1: f32 = 124.0;
const ARC: f32 = 146.0;
const ARC_W: f32 = 16.0;
const NEST: f32 = 232.0;

/// The volume arc runs up the left side, the brightness arc up the right (angles from the right,
/// clockwise, as the screen's y runs down): where each starts (empty) and ends (full).
const VOL_ARC: (f32, f32) = (0.62 * PI, 1.38 * PI);
const BRIGHT_ARC: (f32, f32) = (0.38 * PI, -0.38 * PI);

fn at(c: Pos2, r: f32, a: f32) -> Pos2 {
    c + Vec2::new(a.cos(), a.sin()) * r
}

/// An annular sector as a mesh (an egui polygon has to be convex).
#[allow(clippy::too_many_arguments)]
fn sector(p: &egui::Painter, c: Pos2, r0: f32, r1: f32, a0: f32, a1: f32, fill: Color32, stroke: Stroke) {
    let steps = (((a1 - a0).abs() * r1) / 6.0).ceil().max(2.0) as usize;
    let mut mesh = egui::Mesh::default();
    for k in 0..=steps {
        let a = lerp(a0, a1, k as f32 / steps as f32);
        mesh.colored_vertex(at(c, r0, a), fill);
        mesh.colored_vertex(at(c, r1, a), fill);
        if k > 0 {
            let i = (k as u32) * 2;
            mesh.add_triangle(i - 2, i - 1, i);
            mesh.add_triangle(i - 1, i + 1, i);
        }
    }
    p.add(Shape::mesh(mesh));
    if stroke.width > 0.0 {
        let mut pts: Vec<Pos2> = (0..=steps).map(|k| at(c, r1, lerp(a0, a1, k as f32 / steps as f32))).collect();
        pts.extend((0..=steps).rev().map(|k| at(c, r0, lerp(a0, a1, k as f32 / steps as f32))));
        p.add(Shape::closed_line(pts, stroke));
    }
}

fn arc_line(p: &egui::Painter, c: Pos2, r: f32, a0: f32, a1: f32, stroke: Stroke) {
    let steps = (((a1 - a0).abs() * r) / 5.0).ceil().max(2.0) as usize;
    let pts: Vec<Pos2> = (0..=steps).map(|k| at(c, r, lerp(a0, a1, k as f32 / steps as f32))).collect();
    p.add(Shape::line(pts, stroke));
    p.circle_filled(at(c, r, a0), stroke.width / 2.0, stroke.color);
    p.circle_filled(at(c, r, a1), stroke.width / 2.0, stroke.color);
}

/// An angle brought to the span [from - PI, from + PI).
fn near(a: f32, from: f32) -> f32 {
    (a - from + PI).rem_euclid(TAU) - PI + from
}

/// How far along an arc the angle is (None when it's off the arc, with some slack at the ends).
fn along(a: f32, arc: (f32, f32)) -> Option<f32> {
    let mid = (arc.0 + arc.1) / 2.0;
    let a = near(a, mid);
    let f = (a - arc.0) / (arc.1 - arc.0);
    (-0.08..=1.08).contains(&f).then_some(f.clamp(0.0, 1.0))
}

/// A bubble in the ring beyond: its name, what it says under it, whether it's the one in use,
/// its signal (or its kind of output, from 100), and what a click does.
type NestItem = (String, String, bool, u8, Act);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Nest {
    Wifi,
    Bluetooth,
    Outputs,
}

#[allow(clippy::too_many_arguments)]
fn radial(ui: &mut egui::Ui, full: Rect, t: f32, fresh: bool, anchor: f32, drag: &mut Option<(u8, u32)>, esc: &mut bool, m: &mut Model, kit: &mut Kit, acts: &mut Vec<Act>) -> Vec<Rect> {
    let ctx = ui.ctx().clone();
    let (tone, accent, slide) = tones(m, kit);
    let v = ui.visuals().clone();
    // Round the pointer where it was when it opened (else under the button it came from),
    // kept on the screen.
    if fresh {
        let from_shot = shot_var("RIVET_SHELL_QUICK_AT").and_then(|s| s.split_once(',').and_then(|(x, y)| Some(Pos2::new(x.parse().ok()?, y.parse().ok()?))));
        let top = crate::panels::room(&m.s.panels, m.output, crate::config::Edge::Top);
        let c = from_shot.or_else(|| ctx.input(|i| i.pointer.latest_pos())).unwrap_or(Pos2::new(if anchor.is_nan() { full.center().x } else { anchor }, full.top() + top + ARC + 40.0));
        set_temp(&ctx, "radial-at", c);
        let nest = match shot_var("RIVET_SHELL_QUICK_STATE").as_deref() {
            Some("wifi") => Some(Nest::Wifi),
            Some("bluetooth") => Some(Nest::Bluetooth),
            Some("outputs") => Some(Nest::Outputs),
            _ => None,
        };
        set_temp(&ctx, "radial-nest", nest);
    }
    let mut nest = temp::<Option<Nest>>(&ctx, "radial-nest").flatten();
    if *esc && nest.is_some() {
        *esc = false;
        nest = None;
    }
    // With a ring of networks or outputs open, the whole ring slides to make room for it.
    let room = if nest.is_some() { NEST + 56.0 } else { ARC + ARC_W + 10.0 };
    let want = temp::<Pos2>(&ctx, "radial-at").unwrap_or(full.center());
    let want = Pos2::new(want.x.clamp(full.left() + room, (full.right() - room).max(full.left() + room)), want.y.clamp(full.top() + room, (full.bottom() - room).max(full.top() + room)));
    let c = if shot() { want } else { Pos2::new(ctx.animate_value_with_time(egui::Id::unique("radial-x"), want.x, 0.18), ctx.animate_value_with_time(egui::Id::unique("radial-y"), want.y, 0.18)) };
    let s = lerp(0.55, 1.0, t);
    let (hub, r0, r1, arc) = (HUB * s, RING0 * s, RING1 * s, ARC * s);
    let p = ui.painter().clone();
    let fade = t.clamp(0.0, 1.0);
    // A soft dark round the ring, so it reads over any window.
    for k in 0..6 {
        let rr = arc + 30.0 + k as f32 * 26.0;
        p.circle_filled(c, rr, Color32::from_black_alpha((26.0 * fade) as u8));
    }
    let retro = rivet_look::style::retro(&ctx);
    let beige = rivet_look::theme::beige_drawn();
    let edge = if retro { rivet_look::theme::retro_ink(&v) } else { mix(v.panel_fill, v.text_color(), 0.14) };
    // The plate under the ring.
    if retro {
        p.circle_filled(c + Vec2::splat(4.0), arc + ARC_W, rivet_look::theme::retro_ink(&v));
    }
    let plate = if beige { rivet_look::beige::of(&v).face } else { v.panel_fill.gamma_multiply(if rivet_look::style::glass(&ctx) { 0.86 } else { 1.0 }) };
    p.circle_filled(c, arc + ARC_W, plate);
    p.circle_stroke(c, arc + ARC_W, Stroke::new(if retro { 2.0 } else { 1.0 }, edge));
    let ring = ui.interact(Rect::from_center_size(c, Vec2::splat((arc + ARC_W) * 2.0)), egui::Id::unique("radial-ring"), Sense::click_and_drag());
    let pointer = ring.hover_pos().or(ring.interact_pointer_pos());
    let polar = pointer.map(|q| {
        let d = q - c;
        (d.length(), d.y.atan2(d.x))
    });
    // ---- the switches round the hub
    let ts = toggles(m);
    let n = ts.len().max(1);
    let span = TAU / n as f32;
    let start = -PI / 2.0 - span / 2.0;
    let gap = 0.025;
    let mut said: Option<String> = None;
    let hovered_k = polar.and_then(|(d, a)| (d >= r0 && d <= r1).then(|| ((near(a, start + PI) - start).rem_euclid(TAU) / span) as usize % n));
    for (k, tg) in ts.iter().enumerate() {
        let (a0, a1) = (start + k as f32 * span + gap, start + (k + 1) as f32 * span - gap);
        let mid = (a0 + a1) / 2.0;
        let gc = at(c, (r0 + r1) / 2.0, mid);
        let key = ui.interact(Rect::from_center_size(gc, Vec2::splat(34.0)), egui::Id::unique(("radial-key", tg.title)), Sense::click()).role(Role::Switch, tg.title).toggled(tg.on).described(tg.sub.as_str());
        let hot = hovered_k == Some(k) || key.hovered();
        let ink = sector_paint(ui, &p, c, r0, r1, a0, a1, tg.on, hot, tone, accent);
        (tg.glyph)(&p, gc, ink.icon, tg.on);
        // A notch at the rim of the ones with a list: their ring opens from it.
        if more_of(tg).is_some_and(|(pg, _)| pg != crate::quick_alt::Page::Main) {
            p.circle_filled(at(c, r1 - 7.0, mid), 2.5, ink.sub);
        }
        if key.has_focus() {
            sector(&p, c, r0 - 2.0, r1 + 2.0, a0, a1, Color32::TRANSPARENT, Stroke::new(2.0, accent));
        }
        if hot || key.has_focus() {
            said = Some(caption(tg));
        }
        let ring_click = hovered_k == Some(k) && (ring.clicked() || ring.secondary_clicked());
        let secondary = key.secondary_clicked() || (hovered_k == Some(k) && ring.secondary_clicked());
        let opens = match tg.act {
            Act::Wifi(_) => Some(Nest::Wifi),
            Act::Bluetooth(_) => Some(Nest::Bluetooth),
            _ => None,
        };
        if secondary && opens.is_some() {
            nest = if nest == opens { None } else { opens };
        } else if key.clicked() || ring_click && !secondary {
            acts.push(tg.act.clone());
        }
        key.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    // ---- the volume and brightness arcs
    let arcs = [(0u8, VOL_ARC, m.status.volume.map(|v| v.0), m.status.volume.is_some_and(|v| v.1)), (1u8, BRIGHT_ARC, m.status.brightness, false)];
    let grab_id = egui::Id::unique("radial-grab");
    if (ring.drag_started() || ring.is_pointer_button_down_on() && ctx.data(|d| d.get_temp::<u8>(grab_id)).is_none())
        && let Some((d, a)) = polar
        && (d - arc).abs() <= ARC_W + 6.0
        && let Some(which) = arcs.iter().find(|x| x.2.is_some() && along(a, x.1).is_some()).map(|x| x.0)
    {
        ctx.data_mut(|dd| dd.insert_temp(grab_id, which));
    }
    if !ring.is_pointer_button_down_on() {
        ctx.data_mut(|d| d.remove::<u8>(grab_id));
    }
    let grab = ctx.data(|d| d.get_temp::<u8>(grab_id));
    for (which, span_a, val, muted) in arcs {
        let Some(val) = val else { continue };
        let mut shown = drag.filter(|d| d.0 == which).map(|d| d.1).unwrap_or(val);
        if grab == Some(which)
            && let Some((_, a)) = polar
        {
            let f = along(a, span_a).unwrap_or(if near(a, span_a.0).abs() < near(a, span_a.1).abs() { 0.0 } else { 1.0 });
            let nv = (f * 100.0).round() as u32;
            if *drag != Some((which, nv)) {
                *drag = Some((which, nv));
                acts.push(if which == 0 { Act::SetVolume(nv) } else { Act::SetBrightness(nv) });
            }
            shown = nv;
        } else if drag.is_some_and(|d| d.0 == which) && grab.is_none() {
            *drag = None;
        }
        let f = if muted { 0.0 } else { shown.min(100) as f32 / 100.0 };
        let track = if beige { rivet_look::beige::of(&v).dark.gamma_multiply(0.35) } else { mix(v.panel_fill, v.text_color(), 0.12) };
        arc_line(&p, c, arc, span_a.0, span_a.1, Stroke::new(ARC_W * s, track));
        let end = lerp(span_a.0, span_a.1, f);
        if f > 0.0 {
            arc_line(&p, c, arc, span_a.0, end, Stroke::new(ARC_W * s, slide));
        }
        let kc = at(c, arc, end);
        // The handle: focusable, the arrows step it.
        let knob = crate::quick_alt::slider_role(ui.interact(Rect::from_center_size(kc, Vec2::splat(26.0)), egui::Id::unique(("radial-knob", which)), Sense::click()), which, shown);
        if knob.has_focus() {
            let step = ctx.input(|i| i.key_pressed(Key::ArrowUp) as i32 + i.key_pressed(Key::ArrowRight) as i32 - i.key_pressed(Key::ArrowDown) as i32 - i.key_pressed(Key::ArrowLeft) as i32);
            if step != 0 {
                let nv = (shown as i32 + step * 5).clamp(0, 100) as u32;
                acts.push(if which == 0 { Act::SetVolume(nv) } else { Act::SetBrightness(nv) });
            }
        }
        let hot = knob.hovered() || grab == Some(which);
        if retro {
            p.circle_filled(kc + Vec2::splat(2.0), 11.0, rivet_look::theme::retro_ink(&v));
        }
        p.circle_filled(kc, 11.0, if beige { rivet_look::beige::of(&v).face } else { v.panel_fill });
        p.circle_stroke(kc, 11.0, Stroke::new(2.0, if hot { v.strong_text_color() } else { slide }));
        focus_ring(ui, &knob, Rect::from_center_size(kc, Vec2::splat(22.0)), 11.0, accent);
        // The symbol at the arc's start, the value at its end.
        let sym = at(c, arc, span_a.0 + (span_a.1 - span_a.0) * -0.09);
        if which == 0 {
            glyph::speaker(&p, sym, muted, v.text_color());
        } else {
            glyph::sun(&p, sym, v.text_color());
        }
        if hot || knob.has_focus() || grab == Some(which) {
            said = Some(format!("{} · {}%", if which == 0 { t!("quick-volume") } else { t!("quick-brightness") }, shown));
        }
        // Outputs: a click on the volume's symbol opens their ring.
        if which == 0 {
            let sr = Rect::from_center_size(sym, Vec2::splat(28.0));
            let sresp = ui.interact(sr, egui::Id::unique("radial-outputs"), Sense::click()).role(Role::Button, t!("quick-outputs"));
            focus_ring(ui, &sresp, sr, 14.0, accent);
            if sresp.hovered() {
                said = Some(t!("quick-outputs").to_string());
            }
            if sresp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                nest = if nest == Some(Nest::Outputs) { None } else { Some(Nest::Outputs) };
            }
        }
    }
    // ---- what's playing along the bottom, settings and power along the top
    if let Some(md) = m.status.media.clone() {
        for (k, (cmd, tip)) in [("previous", t!("quick-previous")), ("play-pause", if md.playing { t!("quick-pause") } else { t!("quick-play") }), ("next", t!("quick-next"))].into_iter().enumerate() {
            let a = PI / 2.0 + (1.0 - k as f32) * 0.2;
            let bc = at(c, arc, a);
            let br = Rect::from_center_size(bc, Vec2::splat(30.0));
            let resp = ui.interact(br, egui::Id::unique(("radial-media", cmd)), Sense::click()).role(Role::Button, tip);
            let ink = surface(ui, br, radius_for(br, true), k == 1 && md.playing, resp.hovered(), tone, accent);
            match k {
                1 => glyph::play(&p, bc, !md.playing, ink.icon),
                _ => glyph::skip(&p, bc, k == 2, ink.text),
            }
            focus_ring(ui, &resp, br, 15.0, accent);
            if resp.hovered() || resp.has_focus() {
                said = Some(format!("{} · {}", md.title, md.artist));
            }
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                acts.push(Act::Media([crate::mpris::Cmd::Previous, crate::mpris::Cmd::PlayPause, crate::mpris::Cmd::Next][k].clone()));
            }
        }
    }
    for (k, (id, tip)) in [("settings", t!("quick-settings")), ("power", t!("quick-lock-suspend-restart-shut-down"))].into_iter().enumerate() {
        let bc = at(c, arc, -PI / 2.0 + (k as f32 - 0.5) * 0.24);
        let br = Rect::from_center_size(bc, Vec2::splat(30.0));
        let clicked = if k == 0 { tool_button(ui, br, id, tip, &|p, c, col| glyph::gear(p, c, col)) } else { tool_button(ui, br, id, tip, &|p, c, col| glyph::power(p, c, col)) };
        if clicked {
            if k == 0 {
                acts.extend([Act::Close, Act::Settings]);
            } else {
                acts.push(Act::Open(Popup::at(PopupKind::power(None), bc.x, m.output)));
            }
        }
    }
    // ---- the hub: says what's pointed at; a click closes
    let hub_fill = if beige { rivet_look::beige::of(&v).face } else { mix(v.panel_fill, v.text_color(), 0.05) };
    p.circle_filled(c, hub, hub_fill);
    p.circle_stroke(c, hub, Stroke::new(1.0, edge));
    let words = said.unwrap_or_else(|| crate::ui::clock_text(&chrono::Local::now(), "%H:%M"));
    let (name, rest) = words.split_once(" · ").map(|(a, b)| (a.to_string(), b.to_string())).unwrap_or((words.clone(), String::new()));
    let g = centred(&p, &name, ui_font(12.5), v.strong_text_color(), hub * 2.0 - 10.0);
    let gh = g.size().y;
    p.galley(Pos2::new(c.x, c.y - gh / 2.0 - if rest.is_empty() { 0.0 } else { 7.0 }), g, v.strong_text_color());
    if !rest.is_empty() {
        let g = one_line(&p, &rest, ui_font(11.0), v.weak_text_color(), hub * 2.0 - 12.0);
        p.galley(Pos2::new(c.x - g.size().x / 2.0, c.y + gh / 2.0 - 5.0), g, v.weak_text_color());
    }
    let mut inside = vec![Rect::from_center_size(c, Vec2::splat((arc + ARC_W) * 2.0))];
    // ---- a ring beyond: networks, devices or outputs, fanned out from what opened it
    if let Some(which) = nest {
        let (from, items): (f32, Vec<NestItem>) = match which {
            Nest::Wifi => {
                let k = ts.iter().position(|t| matches!(t.act, Act::Wifi(_))).unwrap_or(0);
                let list = m.extra.radios.wifi.iter().take(6).map(|w| {
                    let sub = if w.active { t!("quick-on").to_string() } else { String::new() };
                    let act = if w.active || w.saved || !w.secure { Act::Radio(crate::radio::Job::WifiConnect { ssid: w.ssid.clone(), password: None }) } else { Act::Open(Popup::at(PopupKind::Network { ask: Some((w.ssid.clone(), String::new())) }, c.x, m.output)) };
                    (w.ssid.clone(), sub, w.active, w.signal, act)
                });
                (start + (k as f32 + 0.5) * span, list.collect())
            }
            Nest::Bluetooth => {
                let k = ts.iter().position(|t| matches!(t.act, Act::Bluetooth(_))).unwrap_or(0);
                let list = m.extra.radios.bt.iter().take(6).map(|d| (d.name.clone(), d.battery.map(|b| format!("{b}%")).unwrap_or_default(), d.connected, 0u8, Act::Open(Popup::at(PopupKind::Bluetooth, c.x, m.output))));
                (start + (k as f32 + 0.5) * span, list.collect())
            }
            Nest::Outputs => {
                let list = m.extra.audio.outputs.iter().take(6).map(|d| (d.label.clone(), d.sub.clone(), d.default, d.kind as u8 + 100, Act::Audio(crate::audio::Job::Default { input: false, name: d.name.clone() })));
                (PI, list.collect())
            }
        };
        let nr = NEST * s;
        let step = 0.36;
        let a0 = from - step * (items.len() as f32 - 1.0) / 2.0;
        if !items.is_empty() {
            arc_line(&p, c, arc + ARC_W + 20.0, a0 - 0.1, a0 + step * (items.len() as f32 - 1.0) + 0.1, Stroke::new(2.0, mix(v.panel_fill, accent, 0.6)));
        }
        let kinds = [crate::audio::DevKind::Speaker, crate::audio::DevKind::Headphones, crate::audio::DevKind::Headset, crate::audio::DevKind::Screen, crate::audio::DevKind::Bluetooth, crate::audio::DevKind::Network, crate::audio::DevKind::Mic];
        for (i, (name, sub, on, sig, act)) in items.into_iter().enumerate() {
            let a = a0 + step * i as f32;
            let bc = at(c, nr, a);
            let br = Rect::from_center_size(bc, Vec2::splat(54.0));
            let resp = ui.interact(br, egui::Id::unique(("radial-nest", i)), Sense::click()).role(Role::Button, name.as_str()).described(sub.as_str());
            if retro {
                p.circle_filled(bc + Vec2::splat(3.0), 27.0, rivet_look::theme::retro_ink(&v));
            }
            let ink = surface(ui, br, radius_for(br, true), on, resp.hovered(), tone, accent);
            if ink.under == Color32::TRANSPARENT {
                p.circle_filled(bc, 27.0, v.panel_fill);
            }
            match which {
                Nest::Wifi => glyph::wifi_signal(&p, bc, ink.icon, sig),
                Nest::Bluetooth => glyph::bluetooth(&p, bc, ink.icon, true),
                Nest::Outputs => crate::sound_pop::dev_glyph(&p, bc, kinds[(sig - 100) as usize % kinds.len()], ink.icon),
            }
            focus_ring(ui, &resp, br, 27.0, accent);
            // Its name on a label outside the bubble, away from the ring.
            let out = at(c, nr + 38.0, a);
            let right = a.cos() >= -0.2;
            let g = one_line(&p, &name, ui_font(12.5), v.strong_text_color(), 150.0);
            let sg = one_line(&p, &sub, ui_font(11.0), v.weak_text_color(), 150.0);
            let w = g.size().x.max(sg.size().x) + 16.0;
            let h = if sub.is_empty() { 24.0 } else { 38.0 };
            let lr = if a.sin().abs() > 0.85 {
                Rect::from_center_size(out + Vec2::new(0.0, a.sin() * 8.0), Vec2::new(w, h))
            } else if right {
                Rect::from_min_size(Pos2::new(out.x - 4.0, out.y - h / 2.0), Vec2::new(w, h))
            } else {
                Rect::from_min_size(Pos2::new(out.x - w + 4.0, out.y - h / 2.0), Vec2::new(w, h))
            };
            crate::ui::surface(&p, lr, &v, 0.97, r_sm(), true);
            p.galley(Pos2::new(lr.left() + 8.0, lr.top() + 4.0), g, v.strong_text_color());
            p.galley(Pos2::new(lr.left() + 8.0, lr.top() + 20.0), sg, v.weak_text_color());
            inside.push(br);
            inside.push(lr);
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                acts.push(act);
            }
        }
    }
    // A click on the hub closes, as the keyboard's Esc does.
    if ring.clicked() && polar.is_some_and(|(d, _)| d < hub) {
        acts.push(Act::Close);
    }
    set_temp(&ctx, "radial-nest", nest);
    inside
}

/// A switch's sector, lit as a tile is in the style.
#[allow(clippy::too_many_arguments)]
fn sector_paint(ui: &egui::Ui, p: &egui::Painter, c: Pos2, r0: f32, r1: f32, a0: f32, a1: f32, on: bool, hot: bool, tone: Color32, accent: Color32) -> Ink {
    let v = ui.visuals();
    let retro = rivet_look::style::retro(ui.ctx());
    let beige = rivet_look::theme::beige_drawn();
    let (fg, weak) = (v.text_color(), v.weak_text_color());
    let lit = if tone == accent { v.selection.bg_fill } else { tone };
    let (fill, stroke, icon) = if beige {
        let b = rivet_look::beige::of(v);
        if on {
            let f = crate::quick::beige_held(v, lit);
            (f, Stroke::new(1.0, b.dark), rivet_look::theme::on(f))
        } else {
            (if hot { mix(b.face, b.highlight, 0.4) } else { mix(b.face, b.dark, 0.08) }, Stroke::new(1.0, b.dark), fg)
        }
    } else if on {
        let f = if retro { lit } else { mix(v.panel_fill, lit, rivet_look::theme::lit(v, 0.35)) };
        let f = if hot { mix(f, fg, 0.06) } else { f };
        (f, if retro { Stroke::new(2.0, rivet_look::theme::retro_ink(v)) } else { Stroke::new(1.0, mix(v.panel_fill, lit, 0.7)) }, if retro { rivet_look::theme::on(f) } else { rivet_look::theme::selected_text(v, if tone == accent { fg } else { tone }) })
    } else {
        (mix(v.panel_fill, fg, if hot { 0.11 } else { 0.05 }), if retro { Stroke::new(1.5, rivet_look::theme::retro_ink(v)) } else { Stroke::NONE }, weak)
    };
    sector(p, c, r0, r1, a0, a1, fill, stroke);
    Ink { icon, text: icon, sub: if on { icon } else { weak }, under: fill }
}

// ------------------------------------------------------------------ Desk

// The desk's own colors: things that are the color they are in every style and mode.
const PAPER: Color32 = Color32::from_rgb(246, 238, 218); // check-app: allow (a paper label is cream in every style)
const NOTE: Color32 = Color32::from_rgb(255, 226, 122); // check-app: allow (a sticky note is yellow in every style)
const TAPE: Color32 = Color32::from_rgb(58, 40, 30); // check-app: allow (tape is brown)
const SHELL: Color32 = Color32::from_rgb(44, 44, 50); // check-app: allow (a cassette's shell)
const RED: Color32 = Color32::from_rgb(214, 58, 48); // check-app: allow (the big red button, and the meter's red end)
const SKY_TOP: Color32 = Color32::from_rgb(92, 66, 170); // check-app: allow (the window's sky, as the dusk wallpaper)
const SKY_LOW: Color32 = Color32::from_rgb(236, 120, 96); // check-app: allow (the window's sky, as the dusk wallpaper)
const SUN: Color32 = Color32::from_rgb(255, 204, 120); // check-app: allow (the sun in the window)
const DARK_INK: Color32 = Color32::from_rgb(34, 30, 28); // check-app: allow (ink on paper)

/// Warm light for night light's color temperature.
fn warm(kelvin: u32) -> Color32 {
    let f = ((kelvin as f32 - 2500.0) / 4000.0).clamp(0.0, 1.0);
    Color32::from_rgb(255, lerp(150.0, 240.0, f) as u8, lerp(70.0, 230.0, f) as u8) // check-app: allow (the color of the light itself)
}

/// The style's way of drawing a thing on the desk.
struct Toy {
    retro: bool,
    beige: bool,
    glass: bool,
    dark: bool,
    ink: Color32,
    fg: Color32,
    weak: Color32,
    panel: Color32,
    accent: Color32,
    second: Color32,
    third: Color32,
    fourth: Color32,
}

impl Toy {
    fn new(ui: &egui::Ui, m: &Model, kit: &Kit) -> Toy {
        let v = ui.visuals();
        Toy {
            retro: rivet_look::style::retro(ui.ctx()),
            beige: rivet_look::theme::beige_drawn(),
            glass: rivet_look::style::glass(ui.ctx()),
            dark: v.dark_mode,
            ink: rivet_look::theme::retro_ink(v),
            fg: v.text_color(),
            weak: v.weak_text_color(),
            panel: v.panel_fill,
            accent: kit.accent(m.s),
            second: kit.tone(m.s, Slot::Toggle),
            third: kit.tone(m.s, Slot::Notify),
            fourth: kit.tone(m.s, Slot::Bar3),
        }
    }

    /// A body in this tone: tinted plastic; beige plastic in Aged Beige.
    fn body(&self, tone: Color32, v: &egui::Visuals) -> Color32 {
        if self.beige {
            rivet_look::beige::of(v).face
        } else if self.retro {
            tone
        } else {
            mix(self.panel, tone, if self.dark { 0.42 } else { 0.5 })
        }
    }

    /// A thing standing on the desk: its shadow, its body and its edge.
    fn block(&self, p: &egui::Painter, v: &egui::Visuals, r: Rect, radius: f32, fill: Color32) {
        if self.beige {
            let c = rivet_look::beige::of(v);
            rivet_look::beige::paint_filled(p, r, fill, rivet_look::beige::Bevel::Raised, &c);
            return;
        }
        if self.retro {
            p.rect_filled(r.translate(Vec2::splat(5.0)), radius, self.ink);
        } else {
            p.add(Shape::Rect(egui::epaint::RectShape::filled(r.translate(Vec2::new(0.0, 8.0)), radius, Color32::from_black_alpha(if self.dark { 110 } else { 60 })).with_blur_width(20.0)));
        }
        p.rect_filled(r, radius, if self.glass { fill.gamma_multiply(0.9) } else { fill });
        // A lit top edge, as plastic catches the light.
        if !self.retro {
            p.rect_filled(Rect::from_min_size(r.min + Vec2::new(radius * 0.6, 1.0), Vec2::new(r.width() - radius * 1.2, 2.0)), 1.0, mix(fill, Color32::WHITE, 0.25));
        }
        p.rect_stroke(r, radius, if self.retro { Stroke::new(2.0, self.ink) } else { Stroke::new(1.0, mix(fill, Color32::BLACK, 0.25)) }, egui::StrokeKind::Inside);
    }

    fn circle(&self, p: &egui::Painter, c: Pos2, r: f32, fill: Color32) {
        if self.retro {
            p.circle_filled(c + Vec2::splat(3.0), r, self.ink);
        } else if !self.beige {
            p.add(Shape::Circle(egui::epaint::CircleShape::filled(c + Vec2::new(0.0, 4.0), r, Color32::from_black_alpha(70))));
        }
        p.circle_filled(c, r, fill);
        p.circle_stroke(c, r, if self.retro { Stroke::new(2.0, self.ink) } else { Stroke::new(1.0, mix(fill, Color32::BLACK, 0.3)) });
    }

    /// Words pressed into a body: small capitals with a lit edge under them.
    fn engrave(&self, p: &egui::Painter, at: Pos2, text: &str, on: Color32) {
        let text = text.to_uppercase();
        let ink = if self.retro { rivet_look::theme::on(on) } else { mix(on, rivet_look::theme::on(on), 0.75) };
        p.text(at + Vec2::new(0.0, 1.0), Align2::CENTER_CENTER, &text, ui_font(10.5), mix(on, Color32::WHITE, 0.2));
        p.text(at, Align2::CENTER_CENTER, &text, ui_font(10.5), ink);
    }
}

const MAT: Vec2 = Vec2::new(1180.0, 560.0);

#[allow(clippy::too_many_arguments)]
fn desk(ui: &mut egui::Ui, full: Rect, t: f32, drag: &mut Option<(u8, u32)>, m: &mut Model, kit: &mut Kit, acts: &mut Vec<Act>) -> Vec<Rect> {
    let v = ui.visuals().clone();
    let toy = Toy::new(ui, m, kit);
    let p = ui.painter().clone();
    let fade = t.clamp(0.0, 1.0);
    p.rect_filled(full, 0.0, Color32::from_black_alpha(((if toy.glass { 70.0 } else { 120.0 }) * fade) as u8)); // check-app: allow (the whole screen's shade has no corners)
    let top = crate::panels::room(&m.s.panels, m.output, crate::config::Edge::Top);
    let mat = Rect::from_min_size(Pos2::new(full.center().x - MAT.x / 2.0, (full.top() + top + 26.0 + (1.0 - t) * 40.0).max(full.top() + 8.0)), MAT);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(full));
    child.set_opacity(fade);
    let ui = &mut child;
    let p = ui.painter().clone();
    // ---- the mat: a cutting mat with its grid; beige plastic in Aged Beige
    let mat_fill = if toy.beige { rivet_look::beige::of(&v).face } else { mix(v.panel_fill, toy.fourth, if toy.dark { 0.10 } else { 0.08 }) };
    if toy.beige {
        rivet_look::beige::paint_filled(&p, mat, mat_fill, rivet_look::beige::Bevel::Window, &rivet_look::beige::of(&v));
    } else {
        toy.block(&p, &v, mat, 24.0, mat_fill);
        let grid = mix(mat_fill, toy.fg, 0.06);
        let inner = mat.shrink(16.0);
        let mut x = inner.left();
        while x <= inner.right() {
            p.line_segment([Pos2::new(x, inner.top()), Pos2::new(x, inner.bottom())], Stroke::new(1.0, grid));
            x += 30.0;
        }
        let mut y = inner.top();
        while y <= inner.bottom() {
            p.line_segment([Pos2::new(inner.left(), y), Pos2::new(inner.right(), y)], Stroke::new(1.0, grid));
            y += 30.0;
        }
    }
    let at = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(mat.min + Vec2::new(x, y), Vec2::new(w, h));
    radio(ui, &toy, at(40.0, 56.0, 360.0, 236.0), drag, m, acts);
    cassette(ui, &toy, at(440.0, 40.0, 320.0, 190.0), m, kit, acts);
    lamp(ui, &toy, at(800.0, 14.0, 190.0, 290.0), m, acts);
    blind(ui, &toy, at(1004.0, 40.0, 146.0, 236.0), drag, m, acts);
    switch_panel(ui, &toy, at(40.0, 330.0, 540.0, 196.0), m, acts);
    profile_knob(ui, &toy, at(604.0, 330.0, 176.0, 196.0), m, acts);
    meter(ui, &toy, at(804.0, 342.0, 226.0, 172.0), m);
    red_button(ui, &toy, at(1052.0, 312.0, 110.0, 230.0), m, acts);
    vec![mat]
}

/// The volume as a radio: a dial to turn, a window that tunes to the sound output, and a mute key.
fn radio(ui: &mut egui::Ui, toy: &Toy, r: Rect, drag: &mut Option<(u8, u32)>, m: &Model, acts: &mut Vec<Act>) {
    let v = ui.visuals().clone();
    let p = ui.painter().clone();
    let body = toy.body(toy.accent, &v);
    let dark = mix(body, Color32::BLACK, 0.35);
    // The handle.
    p.rect_stroke(Rect::from_min_max(Pos2::new(r.left() + 90.0, r.top() - 26.0), Pos2::new(r.right() - 90.0, r.top() + 14.0)), 16.0, Stroke::new(7.0, if toy.retro { toy.ink } else { dark }), egui::StrokeKind::Middle);
    toy.block(&p, &v, r, 24.0, body);
    // The grille.
    let g = Rect::from_min_max(Pos2::new(r.left() + 24.0, r.top() + 28.0), Pos2::new(r.left() + 168.0, r.bottom() - 28.0));
    p.rect_filled(g, 12.0, mix(body, Color32::BLACK, 0.12)); // check-app: allow (a radio's grille)
    let mut y = g.top() + 10.0;
    while y < g.bottom() - 6.0 {
        let mut x = g.left() + 10.0;
        while x < g.right() - 6.0 {
            p.circle_filled(Pos2::new(x, y), 3.2, dark);
            x += 11.0;
        }
        y += 11.0;
    }
    // The tuning window: the output in use, and a needle at its place along the band.
    let right = Rect::from_min_max(Pos2::new(g.right() + 20.0, r.top() + 24.0), Pos2::new(r.right() - 22.0, r.bottom() - 24.0));
    let win = Rect::from_min_size(right.min, Vec2::new(right.width(), 44.0));
    let outs = &m.extra.audio.outputs;
    let cur = outs.iter().position(|d| d.default).unwrap_or(0);
    let wresp = ui.interact(win, egui::Id::unique("desk-tune"), Sense::click()).role(Role::Button, t!("quick-outputs"));
    p.rect_filled(win, 8.0, mix(COUNTER, toy.accent, 0.08)); // check-app: allow (a radio's window)
    let figure = mix(toy.accent, Color32::WHITE, 0.45);
    for k in 0..=20 {
        let x = win.left() + 10.0 + (win.width() - 20.0) * k as f32 / 20.0;
        let h = if k % 5 == 0 { 7.0 } else { 4.0 };
        p.line_segment([Pos2::new(x, win.bottom() - 6.0 - h), Pos2::new(x, win.bottom() - 6.0)], Stroke::new(1.0, figure.gamma_multiply(0.6)));
    }
    if !outs.is_empty() {
        let nx = win.left() + 10.0 + (win.width() - 20.0) * (cur as f32 + 0.5) / outs.len() as f32;
        p.line_segment([Pos2::new(nx, win.top() + 5.0), Pos2::new(nx, win.bottom() - 5.0)], Stroke::new(2.0, RED));
        let name = outs.get(cur).map(|d| d.label.clone()).unwrap_or_default();
        let gl = one_line(&p, &name, FontId::monospace(12.5), figure, win.width() - 20.0);
        p.galley(Pos2::new(win.left() + 10.0, win.top() + 6.0), gl, figure);
    }
    focus_ring(ui, &wresp, win, 8.0, toy.accent);
    if wresp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(t!("quick-outputs")).clicked()
        && let Some(next) = outs.get((cur + 1) % outs.len().max(1))
    {
        acts.push(Act::Audio(crate::audio::Job::Default { input: false, name: next.name.clone() }));
    }
    // The dial.
    let Some((vol, muted)) = m.status.volume else { return };
    let c = Pos2::new(right.center().x, win.bottom() + 74.0);
    let kr = 44.0;
    let dresp = crate::quick_alt::slider_role(ui.interact(Rect::from_center_size(c, Vec2::splat(kr * 2.0 + 16.0)), egui::Id::unique("desk-dial"), Sense::click_and_drag()), 0, vol);
    let mut shown = drag.filter(|d| d.0 == 0).map(|d| d.1).unwrap_or(vol);
    if dresp.dragged()
        && let Some(q) = dresp.interact_pointer_pos()
    {
        let d = q - c;
        let deg = d.x.atan2(-d.y).to_degrees().clamp(-135.0, 135.0);
        let nv = ((deg + 135.0) / 270.0 * 100.0).round() as u32;
        if *drag != Some((0, nv)) {
            *drag = Some((0, nv));
            acts.push(Act::SetVolume(nv));
        }
        shown = nv;
    } else if drag.is_some_and(|d| d.0 == 0) {
        *drag = None;
    }
    let wheel = if dresp.hovered() { ui.input(|i| i.smooth_scroll_delta().y) } else { 0.0 };
    let keys = if dresp.has_focus() { ui.input(|i| i.key_pressed(Key::ArrowUp) as i32 + i.key_pressed(Key::ArrowRight) as i32 - i.key_pressed(Key::ArrowDown) as i32 - i.key_pressed(Key::ArrowLeft) as i32) } else { 0 };
    let step = keys
        + if wheel > 0.0 {
            1
        } else if wheel < 0.0 {
            -1
        } else {
            0
        };
    if step != 0 {
        acts.push(Act::SetVolume((vol as i32 + step * 5).clamp(0, 100) as u32));
    }
    for k in 0..=10 {
        let a = (-135.0 + 27.0 * k as f32).to_radians() - PI / 2.0;
        let (i0, i1) = (kr + 6.0, kr + if k % 5 == 0 { 14.0 } else { 10.0 });
        p.line_segment([at(c, i0, a), at(c, i1, a)], Stroke::new(if k % 5 == 0 { 2.0 } else { 1.2 }, rivet_look::theme::on(body).gamma_multiply(0.7)));
    }
    let knob = if toy.beige { rivet_look::beige::of(&v).highlight } else { mix(body, Color32::WHITE, 0.28) };
    toy.circle(&p, c, kr, knob);
    for k in 0..24 {
        let a = k as f32 / 24.0 * TAU;
        p.line_segment([at(c, kr - 7.0, a), at(c, kr - 1.5, a)], Stroke::new(1.2, mix(knob, Color32::BLACK, 0.25)));
    }
    p.circle_filled(c, kr - 12.0, mix(knob, Color32::WHITE, 0.15));
    let a = (-135.0 + 270.0 * shown.min(100) as f32 / 100.0).to_radians() - PI / 2.0;
    p.line_segment([at(c, 6.0, a), at(c, kr - 14.0, a)], Stroke::new(4.0, if muted { toy.weak } else { mix(toy.accent, Color32::BLACK, 0.2) }));
    p.circle_filled(at(c, kr - 18.0, a), 3.5, if muted { toy.weak } else { toy.accent });
    focus_ring(ui, &dresp, Rect::from_center_size(c, Vec2::splat(kr * 2.0)), kr, toy.accent);
    dresp.on_hover_cursor(egui::CursorIcon::Grab);
    toy.engrave(&p, Pos2::new(c.x + 34.0, r.bottom() - 14.0), &format!("{} {shown}", t!("quick-volume")), body);
    // The mute key, lit while muted.
    let mr = Rect::from_min_size(Pos2::new(right.left(), r.bottom() - 30.0), Vec2::new(54.0, 22.0));
    let mresp = ui.interact(mr, egui::Id::unique("desk-mute"), Sense::click()).role(Role::Switch, t!("quick-mute")).toggled(muted);
    toy.block(&p, &v, mr, 5.0, if muted { mix(body, RED, 0.6) } else { mix(body, Color32::WHITE, 0.2) });
    p.text(mr.center(), Align2::CENTER_CENTER, t!("quick-mute").to_uppercase(), ui_font(9.5), rivet_look::theme::on(if muted { RED } else { body }));
    focus_ring(ui, &mresp, mr, 5.0, toy.accent);
    if mresp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        acts.push(Act::Mute);
    }
}

const COUNTER: Color32 = Color32::from_rgb(20, 18, 16); // check-app: allow (a radio's window is dark in every style)

/// What's playing as a cassette: its label, reels that wind as it plays, and piano keys under it.
fn cassette(ui: &mut egui::Ui, toy: &Toy, r: Rect, m: &Model, kit: &mut Kit, acts: &mut Vec<Act>) {
    let v = ui.visuals().clone();
    let p = ui.painter().clone();
    let Some(md) = m.status.media.clone() else {
        toy.engrave(&p, r.center(), t!("media-pop-nothing-is-playing"), mix(toy.panel, toy.fourth, 0.1));
        return;
    };
    let shell = if toy.beige { rivet_look::beige::of(&v).face } else { mix(SHELL, toy.third, 0.12) };
    toy.block(&p, &v, r, 12.0, shell);
    for c in [r.left_top() + Vec2::splat(12.0), r.right_top() + Vec2::new(-12.0, 12.0), r.left_bottom() + Vec2::new(12.0, -12.0), r.right_bottom() - Vec2::splat(12.0)] {
        p.circle_filled(c, 4.0, mix(shell, Color32::BLACK, 0.4));
    }
    // The label, with a stripe in the tone, the title and who it's by in pen.
    let label = Rect::from_min_max(Pos2::new(r.left() + 24.0, r.top() + 18.0), Pos2::new(r.right() - 24.0, r.top() + 134.0));
    p.rect_filled(label, 4.0, PAPER); // check-app: allow (a paper label)
    p.rect_filled(Rect::from_min_size(label.min + Vec2::new(0.0, 50.0), Vec2::new(label.width(), 6.0)), 0.0, toy.second);
    let title = if md.title.is_empty() { t!("quick-playing").to_string() } else { md.title.clone() };
    let g = one_line(&p, &title, ui_font(15.0), DARK_INK, label.width() - 50.0);
    p.galley(Pos2::new(label.left() + 30.0, label.top() + 8.0), g, DARK_INK);
    p.circle_filled(Pos2::new(label.left() + 15.0, label.top() + 18.0), 9.0, DARK_INK);
    p.text(Pos2::new(label.left() + 15.0, label.top() + 18.0), Align2::CENTER_CENTER, "A", ui_font(11.0), PAPER);
    // The window with its reels.
    let win = Rect::from_center_size(Pos2::new(label.center().x, label.top() + 88.0), Vec2::new(176.0, 46.0));
    p.rect_filled(win, 24.0, mix(SHELL, Color32::BLACK, 0.3)); // check-app: allow (a cassette's window)
    let (at_s, len) = m.status.media_pos;
    let f = if len > 0 { (at_s as f32 / len as f32).clamp(0.0, 1.0) } else { 0.0 };
    let turn = if md.playing && !shot() {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(50));
        ui.input(|i| i.time) as f32 * 2.2
    } else {
        0.4
    };
    for (k, pack) in [(0, lerp(23.0, 11.0, f)), (1, lerp(11.0, 23.0, f))] {
        let c = Pos2::new(win.center().x + if k == 0 { -56.0 } else { 56.0 }, win.center().y);
        p.circle_filled(c, pack, TAPE);
        p.circle_filled(c, 9.0, PAPER);
        for s in 0..6 {
            let a = turn + s as f32 * TAU / 6.0;
            p.line_segment([at(c, 3.0, a), at(c, 8.0, a)], Stroke::new(2.0, DARK_INK));
        }
    }
    let sub = if md.artist.is_empty() { md.player.clone() } else { md.artist.clone() };
    let g = one_line(&p, &sub, ui_font(12.0), DARK_INK.gamma_multiply(0.75), label.width() - 20.0);
    p.galley(Pos2::new(label.left() + 30.0, label.top() + 29.0), g, DARK_INK.gamma_multiply(0.75));
    // The bottom, where the tape shows.
    let b = r.bottom() - 8.0;
    p.add(Shape::convex_polygon(vec![Pos2::new(r.left() + 60.0, b), Pos2::new(r.left() + 78.0, b - 38.0), Pos2::new(r.right() - 78.0, b - 38.0), Pos2::new(r.right() - 60.0, b)], mix(shell, Color32::BLACK, 0.25), Stroke::NONE));
    for x in [r.center().x - 40.0, r.center().x + 40.0] {
        p.circle_filled(Pos2::new(x, b - 18.0), 5.0, mix(shell, Color32::BLACK, 0.55));
    }
    let _ = kit;
    // The piano keys.
    let kw = 92.0;
    for (k, (cmd, tip)) in [("previous", t!("quick-previous")), ("play-pause", if md.playing { t!("quick-pause") } else { t!("quick-play") }), ("next", t!("quick-next"))].into_iter().enumerate() {
        let down = k == 1 && md.playing;
        let kr = Rect::from_min_size(Pos2::new(r.center().x - 1.5 * kw - 8.0 + k as f32 * (kw + 8.0), r.bottom() + 16.0 + if down { 3.0 } else { 0.0 }), Vec2::new(kw, 44.0 - if down { 3.0 } else { 0.0 }));
        let resp = ui.interact(kr, egui::Id::unique(("desk-key", cmd)), Sense::click()).role(Role::Button, tip);
        let fill = if toy.beige {
            rivet_look::beige::of(&v).face
        } else if down {
            mix(toy.panel, toy.accent, 0.35)
        } else {
            mix(toy.panel, Color32::WHITE, if toy.dark { 0.12 } else { 0.6 })
        };
        toy.block(&p, &v, kr, 6.0, if resp.hovered() { mix(fill, toy.fg, 0.06) } else { fill });
        let col = rivet_look::theme::on(fill);
        match k {
            1 => glyph::play(&p, kr.center(), !md.playing, col),
            _ => glyph::skip(&p, kr.center(), k == 2, col),
        }
        focus_ring(ui, &resp, kr, 6.0, toy.accent);
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            acts.push(Act::Media([crate::mpris::Cmd::Previous, crate::mpris::Cmd::PlayPause, crate::mpris::Cmd::Next][k].clone()));
        }
    }
}

/// Night light as a desk lamp: pull the chain; it glows in night light's own warmth.
fn lamp(ui: &mut egui::Ui, toy: &Toy, r: Rect, m: &Model, acts: &mut Vec<Act>) {
    let v = ui.visuals().clone();
    let p = ui.painter().clone();
    let Some(night) = m.extra.night.clone() else { return };
    let on = night.on;
    let body = toy.body(toy.second, &v);
    let arm = if toy.retro { toy.ink } else { mix(body, Color32::BLACK, 0.3) };
    let base = Rect::from_center_size(Pos2::new(r.center().x - 30.0, r.bottom() - 26.0), Vec2::new(120.0, 22.0));
    let j0 = Pos2::new(base.center().x + 10.0, base.top());
    let j1 = Pos2::new(r.left() + 30.0, r.top() + 150.0);
    let j2 = Pos2::new(r.center().x + 10.0, r.top() + 60.0);
    let (t1, t2, m2, m1) = (j2 + Vec2::new(-18.0, 4.0), j2 + Vec2::new(8.0, -20.0), j2 + Vec2::new(74.0, 26.0), j2 + Vec2::new(14.0, 76.0));
    if on {
        let glow = warm(night.kelvin);
        let floor = r.bottom() - 16.0;
        p.add(Shape::convex_polygon(vec![m1, m2, Pos2::new(m2.x + 70.0, floor), Pos2::new(m1.x - 40.0, floor)], glow.gamma_multiply(0.22), Stroke::NONE));
        p.add(Shape::convex_polygon(vec![m1, m2, Pos2::new(m2.x + 30.0, floor), Pos2::new(m1.x - 10.0, floor)], glow.gamma_multiply(0.18), Stroke::NONE));
        p.add(Shape::Rect(egui::epaint::RectShape::filled(Rect::from_center_size(Pos2::new((m1.x + m2.x) / 2.0 + 20.0, floor - 2.0), Vec2::new(150.0, 14.0)), 7.0, glow.gamma_multiply(0.35)).with_blur_width(14.0)));
    }
    toy.block(&p, &v, base, 11.0, body);
    for (a, b) in [(j0, j1), (j1, j2)] {
        p.line_segment([a, b], Stroke::new(7.0, arm));
    }
    for j in [j0, j1, j2] {
        p.circle_filled(j, 6.5, if toy.retro { toy.ink } else { mix(body, Color32::WHITE, 0.2) });
    }
    if toy.retro {
        p.add(Shape::convex_polygon(vec![t1 + Vec2::splat(4.0), t2 + Vec2::splat(4.0), m2 + Vec2::splat(4.0), m1 + Vec2::splat(4.0)], toy.ink, Stroke::NONE));
    }
    p.add(Shape::convex_polygon(vec![t1, t2, m2, m1], body, if toy.retro { Stroke::new(2.0, toy.ink) } else { Stroke::new(1.0, mix(body, Color32::BLACK, 0.3)) }));
    p.line_segment([m1, m2], Stroke::new(4.0, if on { warm(night.kelvin) } else { mix(body, Color32::BLACK, 0.4) }));
    // The chain, with its bead.
    let top = m1 + (m2 - m1) * 0.3;
    let bead = top + Vec2::new(0.0, 46.0);
    let mut y = top.y + 3.0;
    while y < bead.y - 6.0 {
        p.circle_stroke(Pos2::new(top.x, y), 1.6, Stroke::new(1.0, toy.fg));
        y += 4.5;
    }
    let br = Rect::from_center_size(bead, Vec2::splat(26.0));
    let resp = ui.interact(br, egui::Id::unique("desk-lamp"), Sense::click()).role(Role::Switch, t!("quick-night-light")).toggled(on);
    let shade = ui.interact(Rect::from_points(&[t1, t2, m2, m1]), egui::Id::unique("desk-shade"), Sense::click()).role(Role::Switch, t!("quick-night-light")).toggled(on);
    p.circle_filled(bead, 6.0, if resp.hovered() || shade.hovered() { toy.accent } else { toy.fg });
    focus_ring(ui, &resp, Rect::from_center_size(bead, Vec2::splat(14.0)), 7.0, toy.accent);
    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() | shade.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        acts.push(Act::NightLight(!on));
    }
    let label = if on { format!("{} · {} K", t!("quick-night-light"), night.kelvin) } else { t!("quick-night-light").to_string() };
    toy.engrave(&p, Pos2::new(base.center().x, base.bottom() + 12.0), &label, mix(toy.panel, toy.fourth, 0.1));
}

/// The brightness as a window with a roller blind: pull the blind down to dim the screen.
fn blind(ui: &mut egui::Ui, toy: &Toy, r: Rect, drag: &mut Option<(u8, u32)>, m: &Model, acts: &mut Vec<Act>) {
    let v = ui.visuals().clone();
    let p = ui.painter().clone();
    let Some(b) = m.status.brightness else { return };
    let frame = if toy.beige { rivet_look::beige::of(&v).face } else { mix(toy.panel, Color32::WHITE, if toy.dark { 0.14 } else { 0.7 }) };
    let body = Rect::from_min_max(r.min, Pos2::new(r.right(), r.bottom() - 22.0));
    toy.block(&p, &v, body, 6.0, frame);
    let glass = body.shrink(12.0);
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(glass.left_top(), SKY_TOP);
    mesh.colored_vertex(glass.right_top(), SKY_TOP);
    mesh.colored_vertex(glass.left_bottom(), SKY_LOW);
    mesh.colored_vertex(glass.right_bottom(), SKY_LOW);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    p.add(Shape::mesh(mesh));
    p.circle_filled(Pos2::new(glass.center().x + 14.0, glass.bottom() - 40.0), 22.0, SUN);
    p.line_segment([Pos2::new(glass.center().x, glass.top()), Pos2::new(glass.center().x, glass.bottom())], Stroke::new(4.0, frame));
    p.line_segment([Pos2::new(glass.left(), glass.center().y), Pos2::new(glass.right(), glass.center().y)], Stroke::new(4.0, frame));
    let resp = crate::quick_alt::slider_role(ui.interact(glass.expand(6.0), egui::Id::unique("desk-blind"), Sense::click_and_drag()), 1, b);
    let mut shown = drag.filter(|d| d.0 == 1).map(|d| d.1).unwrap_or(b);
    if resp.is_pointer_button_down_on()
        && let Some(q) = resp.interact_pointer_pos()
    {
        let nv = (100.0 - ((q.y - glass.top()) / glass.height()).clamp(0.0, 1.0) * 100.0).round() as u32;
        if *drag != Some((1, nv)) {
            *drag = Some((1, nv));
            acts.push(Act::SetBrightness(nv));
        }
        shown = nv;
    } else if drag.is_some_and(|d| d.0 == 1) {
        *drag = None;
    }
    if resp.has_focus() {
        let step = ui.input(|i| i.key_pressed(Key::ArrowUp) as i32 - i.key_pressed(Key::ArrowDown) as i32);
        if step != 0 {
            acts.push(Act::SetBrightness((b as i32 + step * 5).clamp(0, 100) as u32));
        }
    }
    let cover = glass.height() * (1.0 - shown.min(100) as f32 / 100.0);
    let sheet = Rect::from_min_size(glass.min, Vec2::new(glass.width(), cover.max(6.0)));
    let cloth = if toy.beige { rivet_look::beige::of(&v).highlight } else { mix(PAPER, toy.second, 0.12) };
    p.rect_filled(sheet, 0.0, cloth); // check-app: allow (a roller blind)
    let mut y = sheet.top() + 7.0;
    while y < sheet.bottom() - 2.0 {
        p.line_segment([Pos2::new(sheet.left(), y), Pos2::new(sheet.right(), y)], Stroke::new(1.0, mix(cloth, Color32::BLACK, 0.12)));
        y += 7.0;
    }
    let rail = Rect::from_min_size(Pos2::new(glass.left() - 4.0, sheet.bottom() - 3.0), Vec2::new(glass.width() + 8.0, 6.0));
    p.rect_filled(rail, 3.0, mix(cloth, Color32::BLACK, 0.35)); // check-app: allow (a roller blind's rail)
    p.circle_stroke(Pos2::new(glass.center().x, rail.bottom() + 8.0), 6.0, Stroke::new(2.5, mix(cloth, Color32::BLACK, 0.45)));
    focus_ring(ui, &resp, glass, 2.0, toy.accent);
    resp.on_hover_cursor(egui::CursorIcon::ResizeVertical);
    toy.engrave(&p, Pos2::new(r.center().x, r.bottom() - 8.0), &format!("{} {shown}", t!("quick-brightness")), mix(toy.panel, toy.fourth, 0.1));
}

/// The switches as flip switches on a plate, each with a lamp over it.
fn switch_panel(ui: &mut egui::Ui, toy: &Toy, r: Rect, m: &Model, acts: &mut Vec<Act>) {
    let v = ui.visuals().clone();
    let p = ui.painter().clone();
    let plate = if toy.beige { rivet_look::beige::of(&v).face } else { mix(toy.panel, toy.fg, if toy.dark { 0.09 } else { 0.06 }) };
    toy.block(&p, &v, r, 12.0, plate);
    for c in [r.left_top() + Vec2::splat(12.0), r.right_top() + Vec2::new(-12.0, 12.0), r.left_bottom() + Vec2::new(12.0, -12.0), r.right_bottom() - Vec2::splat(12.0)] {
        p.circle_filled(c, 4.5, mix(plate, Color32::WHITE, 0.2));
        p.line_segment([c + Vec2::new(-3.0, 3.0), c + Vec2::new(3.0, -3.0)], Stroke::new(1.2, mix(plate, Color32::BLACK, 0.4)));
    }
    let ts: Vec<Toggle> = toggles(m).into_iter().filter(|t| !matches!(t.act, Act::NightLight(_) | Act::NextProfile)).collect();
    let n = ts.len().max(1) as f32;
    let w = ((r.width() - 30.0) / n).min(80.0);
    let x0 = r.center().x - w * n / 2.0;
    for (i, tg) in ts.iter().enumerate() {
        let col = Rect::from_min_size(Pos2::new(x0 + i as f32 * w, r.top() + 16.0), Vec2::new(w, r.height() - 28.0));
        let resp = ui.interact(col, egui::Id::unique(("desk-switch", tg.title)), Sense::click()).role(Role::Switch, tg.title).toggled(tg.on).described(tg.sub.as_str());
        let cx = col.center().x;
        // The lamp.
        let lamp = Pos2::new(cx, col.top() + 10.0);
        let lit = if tg.on { if toy.second == toy.accent { toy.accent } else { toy.second } } else { mix(plate, Color32::BLACK, 0.45) };
        if tg.on && !toy.beige {
            p.circle_filled(lamp, 11.0, lit.gamma_multiply(0.22));
        }
        p.circle_filled(lamp, 5.5, lit);
        p.circle_stroke(lamp, 5.5, Stroke::new(1.0, mix(plate, Color32::BLACK, 0.5)));
        // The switch: a plate with a lever up for on, down for off.
        let sr = Rect::from_center_size(Pos2::new(cx, col.top() + 62.0), Vec2::new(30.0, 52.0));
        let well = mix(plate, Color32::BLACK, 0.3);
        if toy.beige {
            rivet_look::beige::paint_filled(&p, sr, rivet_look::beige::of(&v).face, rivet_look::beige::Bevel::Sunken, &rivet_look::beige::of(&v));
        } else {
            p.rect_filled(sr, 8.0, well); // check-app: allow (a flip switch's plate)
        }
        let dir = if tg.on { -1.0 } else { 1.0 };
        let tip = Pos2::new(cx, sr.center().y + dir * 20.0);
        let lever = if resp.hovered() {
            toy.accent
        } else if toy.retro {
            toy.ink
        } else {
            mix(toy.panel, Color32::WHITE, if toy.dark { 0.55 } else { 0.9 })
        };
        p.line_segment([sr.center(), tip], Stroke::new(7.0, mix(lever, Color32::BLACK, 0.15)));
        toy.circle(&p, tip, 8.0, lever);
        p.circle_filled(sr.center(), 5.0, mix(well, Color32::BLACK, 0.3));
        let on_plate = if toy.beige { rivet_look::beige::of(&v).face } else { plate };
        let g = centred(&p, tg.title, ui_font(11.0), rivet_look::theme::on(on_plate).gamma_multiply(0.85), w - 6.0);
        let gh = g.size().y;
        p.galley(Pos2::new(cx, sr.bottom() + 10.0), g, toy.fg);
        let sub = one_line(&p, &tg.sub, ui_font(10.0), toy.weak, w - 6.0);
        p.galley(Pos2::new(cx - sub.size().x / 2.0, sr.bottom() + 12.0 + gh), sub, toy.weak);
        focus_ring(ui, &resp, col, 6.0, toy.accent);
        if let Some((pg, tipw)) = more_of(tg).filter(|(pg, _)| *pg != crate::quick_alt::Page::Main) {
            let tr = Rect::from_center_size(Pos2::new(cx + 18.0, col.top() + 10.0), Vec2::splat(18.0));
            let ink = Ink { icon: toy.fg, text: toy.fg, sub: toy.weak, under: plate };
            if crate::quick_alt::chevron_button(ui, tr, tg.title, tipw, ink) {
                open_more(ui, m, pg, tr.center().x, false, acts);
                continue;
            }
        }
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            acts.push(tg.act.clone());
        }
    }
}

/// The power mode as a rotary switch with three places.
fn profile_knob(ui: &mut egui::Ui, toy: &Toy, r: Rect, m: &Model, acts: &mut Vec<Act>) {
    let v = ui.visuals().clone();
    let p = ui.painter().clone();
    let Some(cur) = m.status.profile.clone() else { return };
    let body = toy.body(toy.third, &v);
    toy.block(&p, &v, r, 16.0, body);
    let c = Pos2::new(r.center().x, r.top() + 98.0);
    let places = [("power-saver", t!("quick-power-saver"), -55.0f32), ("balanced", t!("quick-balanced"), 0.0), ("performance", t!("quick-performance"), 55.0)];
    let ink = rivet_look::theme::on(body);
    for (key, name, deg) in places {
        let a = deg.to_radians() - PI / 2.0;
        let on = cur == key;
        let lc = at(c, 58.0, a) + Vec2::new(0.0, -6.0);
        let g = centred(&p, name, ui_font(10.5), if on { ink } else { ink.gamma_multiply(0.65) }, 72.0);
        let gr = Rect::from_center_size(lc + Vec2::new(0.0, g.size().y / 2.0 - 6.0), g.size() + Vec2::splat(6.0));
        let resp = ui.interact(gr, egui::Id::unique(("desk-profile", key)), Sense::click()).role(Role::RadioButton, name).toggled(on);
        p.galley(Pos2::new(lc.x, lc.y - 6.0), g, if on || resp.hovered() { ink } else { ink.gamma_multiply(0.65) });
        p.line_segment([at(c, 38.0, a), at(c, 44.0, a)], Stroke::new(2.0, ink.gamma_multiply(0.7)));
        focus_ring(ui, &resp, gr, 4.0, toy.accent);
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && m.status.profiles.iter().any(|p| p == key) {
            acts.push(Act::Profile(key.to_string()));
        }
    }
    let deg = places.iter().find(|x| x.0 == cur).map(|x| x.2).unwrap_or(0.0);
    let kresp = ui.interact(Rect::from_center_size(c, Vec2::splat(64.0)), egui::Id::unique("desk-profile-knob"), Sense::click()).role(Role::Button, t!("quick-power-mode"));
    let knob = if toy.beige { rivet_look::beige::of(&v).highlight } else { mix(body, Color32::WHITE, 0.3) };
    toy.circle(&p, c, 30.0, knob);
    let a = deg.to_radians() - PI / 2.0;
    // A pointer knob: a bar across it, pointing at the place.
    p.line_segment([at(c, -20.0, a), at(c, 24.0, a)], Stroke::new(9.0, mix(knob, Color32::BLACK, 0.25)));
    p.circle_filled(at(c, 18.0, a), 3.0, toy.accent);
    focus_ring(ui, &kresp, Rect::from_center_size(c, Vec2::splat(60.0)), 30.0, toy.accent);
    if kresp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        acts.push(Act::NextProfile);
    }
    toy.engrave(&p, Pos2::new(c.x, r.bottom() - 18.0), t!("quick-power-mode"), body);
}

/// The battery as a meter with a needle (the processor's use on a computer without one).
fn meter(ui: &mut egui::Ui, toy: &Toy, r: Rect, m: &Model) {
    let v = ui.visuals().clone();
    let p = ui.painter().clone();
    let (value, label, low_is_bad) = match m.status.battery {
        Some((pct, _)) => (pct as f32, t!("board-battery"), true),
        None => (m.status.cpu, t!("board-processor"), false),
    };
    let body = toy.body(toy.fourth, &v);
    toy.block(&p, &v, r, 12.0, body);
    let face = Rect::from_min_max(r.min + Vec2::splat(14.0), Pos2::new(r.right() - 14.0, r.top() + 118.0));
    p.rect_filled(face, 6.0, PAPER); // check-app: allow (a meter's face)
    let pivot = Pos2::new(face.center().x, face.bottom() + 18.0);
    let rad = 96.0;
    let ang = |f: f32| (-48.0 + 96.0 * f).to_radians() - PI / 2.0;
    let red = if low_is_bad { (0.0, 0.2) } else { (0.8, 1.0) };
    arc_line(&p, pivot, rad - 6.0, ang(red.0), ang(red.1), Stroke::new(5.0, RED));
    for k in 0..=10 {
        let a = ang(k as f32 / 10.0);
        p.line_segment([at(pivot, rad - 18.0, a), at(pivot, rad - if k % 5 == 0 { 4.0 } else { 10.0 }, a)], Stroke::new(if k % 5 == 0 { 2.0 } else { 1.0 }, DARK_INK));
    }
    let face_clip = p.with_clip_rect(face);
    face_clip.text(Pos2::new(face.left() + 10.0, face.bottom() - 20.0), Align2::LEFT_CENTER, label.to_uppercase(), ui_font(10.5), DARK_INK.gamma_multiply(0.8));
    let a = ang((value / 100.0).clamp(0.0, 1.0));
    face_clip.line_segment([pivot, at(pivot, rad - 4.0, a)], Stroke::new(2.0, DARK_INK));
    p.rect_filled(Rect::from_min_max(Pos2::new(face.left(), face.bottom() - 10.0), face.max), 0.0, mix(PAPER, Color32::BLACK, 0.1));
    let ink = rivet_look::theme::on(body);
    p.text(Pos2::new(r.center().x, r.bottom() - 26.0), Align2::CENTER_CENTER, format!("{:.0}%", value), FontId::monospace(17.0), ink);
    if let Some((_, true)) = m.status.battery {
        glyph::battery(&p, Pos2::new(r.right() - 34.0, r.bottom() - 26.0), 18.0, value as u32, true, ink);
    }
}

/// The big red button (lock, suspend, restart, shut down) and a sticky note for Settings.
fn red_button(ui: &mut egui::Ui, toy: &Toy, r: Rect, m: &Model, acts: &mut Vec<Act>) {
    let v = ui.visuals().clone();
    let p = ui.painter().clone();
    let c = Pos2::new(r.center().x, r.top() + 50.0);
    let resp = ui.interact(Rect::from_center_size(c, Vec2::splat(86.0)), egui::Id::unique("desk-power"), Sense::click()).role(Role::Button, t!("quick-lock-suspend-restart-shut-down"));
    toy.circle(&p, c, 42.0, if toy.beige { rivet_look::beige::of(&v).dark } else { mix(SHELL, toy.panel, 0.2) });
    let dome = if resp.hovered() { mix(RED, Color32::WHITE, 0.12) } else { RED };
    p.circle_filled(c + Vec2::new(0.0, if resp.is_pointer_button_down_on() { 2.0 } else { 0.0 }), 32.0, dome);
    p.circle_filled(c + Vec2::new(-9.0, -11.0), 9.0, mix(dome, Color32::WHITE, 0.35));
    glyph::power(&p, c, Color32::WHITE);
    focus_ring(ui, &resp, Rect::from_center_size(c, Vec2::splat(84.0)), 42.0, toy.accent);
    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(t!("quick-lock-suspend-restart-shut-down")).clicked() {
        acts.push(Act::Open(Popup::at(PopupKind::power(None), c.x, m.output)));
    }
    // The note.
    let note = Rect::from_min_size(Pos2::new(r.left() + 4.0, r.top() + 116.0), Vec2::new(r.width() - 8.0, 96.0));
    let nresp = ui.interact(note, egui::Id::unique("desk-settings"), Sense::click()).role(Role::Button, t!("quick-settings"));
    if toy.retro {
        p.rect_filled(note.translate(Vec2::splat(4.0)), 0.0, toy.ink); // check-app: allow (a sticky note is square)
    } else {
        p.add(Shape::Rect(egui::epaint::RectShape::filled(note.translate(Vec2::new(2.0, 5.0)), 0.0, Color32::from_black_alpha(70)).with_blur_width(8.0)));
    }
    let paper = if nresp.hovered() { mix(NOTE, Color32::WHITE, 0.2) } else { NOTE };
    p.rect_filled(note, 0.0, paper); // check-app: allow (a sticky note is square)
    p.add(Shape::convex_polygon(vec![note.right_bottom() - Vec2::new(20.0, 0.0), note.right_bottom() - Vec2::new(0.0, 20.0), note.right_bottom() - Vec2::new(20.0, 20.0)], mix(paper, Color32::BLACK, 0.18), Stroke::NONE));
    p.rect_filled(Rect::from_min_size(note.min + Vec2::new(note.width() / 2.0 - 22.0, -6.0), Vec2::new(44.0, 14.0)), 0.0, Color32::from_white_alpha(120));
    glyph::gear(&p, Pos2::new(note.center().x, note.top() + 34.0), DARK_INK);
    p.text(Pos2::new(note.center().x, note.top() + 62.0), Align2::CENTER_CENTER, t!("quick-settings"), ui_font(13.0), DARK_INK);
    focus_ring(ui, &nresp, note, 0.0, toy.accent);
    if nresp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        acts.extend([Act::Close, Act::Settings]);
    }
}

// ------------------------------------------------------------------ Command

/// What a command shows at its right before it's run.
#[derive(Clone, Copy, PartialEq)]
enum Preview {
    None,
    Level(u32, u32),
    Switch(bool),
}

/// A command the words could mean: what it says, the setting it's about (for its chip), and what
/// running it does.
struct Cmd {
    label: String,
    topic: &'static str,
    preview: Preview,
    acts: Vec<Act>,
}

fn topic_of(act: &Act) -> &'static str {
    match act {
        Act::Wifi(_) => "wifi",
        Act::Bluetooth(_) => "bluetooth",
        Act::Vpn(..) => "vpn",
        Act::NightLight(_) => "night",
        Act::Dnd(_) => "dnd",
        Act::KeepAwake(_) => "awake",
        Act::MicMute => "mic",
        Act::FloatingLayout => "float",
        Act::DarkStyle(_) => "dark",
        Act::NextProfile => "power",
        _ => "",
    }
}

fn aliases(topic: &str) -> &'static [&'static str] {
    match topic {
        "wifi" => &["wifi", "wi-fi", "wlan", "wireless", "network"],
        "bluetooth" => &["bluetooth", "bt"],
        "vpn" => &["vpn"],
        "night" => &["night", "nightlight", "warm"],
        "dnd" => &["dnd", "quiet", "disturb", "notifications"],
        "awake" => &["awake", "caffeine", "coffee"],
        "mic" => &["mic", "microphone"],
        "float" => &["float", "floating"],
        "dark" => &["dark", "light", "theme"],
        "power" => &["power", "profile", "saver", "balanced", "performance"],
        "vol" => &["vol", "volume", "sound", "louder", "quieter", "mute", "unmute"],
        "bright" => &["bright", "brightness", "screen", "dim"],
        "media" => &["play", "pause", "next", "previous", "prev", "skip", "music"],
        "output" => &["output", "speaker", "speakers", "headphones"],
        "settings" => &["settings", "preferences"],
        "session" => &["lock", "suspend", "sleep", "restart", "reboot", "shutdown", "shut", "logout"],
        _ => &[],
    }
}

fn says(head: &str, topic: &str) -> bool {
    aliases(topic).iter().any(|a| a.starts_with(head) || (head.starts_with(a) && a.len() >= 2))
}

fn commands(q: &str, m: &Model) -> Vec<Cmd> {
    let q = q.trim().to_lowercase();
    let words: Vec<&str> = q.split_whitespace().collect();
    let Some(&head) = words.first() else { return Vec::new() };
    let rest = &words[1..];
    let on = rest.iter().any(|w| matches!(*w, "on" | "yes"));
    let off = rest.iter().any(|w| matches!(*w, "off" | "no"));
    let num = rest.iter().find_map(|w| w.trim_end_matches('%').parse::<u32>().ok()).map(|n| n.min(100));
    let up = rest.iter().any(|w| matches!(*w, "up" | "+")) || matches!(head, "louder");
    let down = rest.iter().any(|w| matches!(*w, "down" | "-")) || matches!(head, "quieter" | "dim");
    let mut out = Vec::new();
    for tg in toggles(m) {
        let topic = topic_of(&tg.act);
        if topic.is_empty() || !says(head, topic) {
            continue;
        }
        if topic == "power" {
            let profiles: Vec<String> = if m.status.profiles.is_empty() { vec!["power-saver".into(), "balanced".into(), "performance".into()] } else { m.status.profiles.clone() };
            for key in profiles {
                let name = match key.as_str() {
                    "power-saver" => t!("quick-power-saver"),
                    "performance" => t!("quick-performance"),
                    _ => t!("quick-balanced"),
                };
                if rest.iter().all(|w| name.to_lowercase().contains(w)) || head.len() > 5 && key.contains(head) {
                    out.push(Cmd { label: format!("{} · {name}", tg.title), topic, preview: Preview::Switch(m.status.profile.as_deref() == Some(key.as_str())), acts: vec![Act::Profile(key)] });
                }
            }
            continue;
        }
        let want = if topic == "dark" && head.starts_with("light") {
            false
        } else if on {
            true
        } else if off {
            false
        } else {
            !tg.on
        };
        let act = match &tg.act {
            Act::Wifi(_) => Some(Act::Wifi(want)),
            Act::Bluetooth(_) => Some(Act::Bluetooth(want)),
            Act::Vpn(k, _) => Some(Act::Vpn(k.clone(), want)),
            Act::NightLight(_) => Some(Act::NightLight(want)),
            Act::Dnd(_) => Some(Act::Dnd(want)),
            Act::KeepAwake(_) => Some(Act::KeepAwake(want)),
            Act::DarkStyle(_) => Some(Act::DarkStyle(want)),
            a => (want != tg.on).then(|| a.clone()),
        };
        let label = if want { t!("quick-command-turn-on", what = tg.title.to_string()) } else { t!("quick-command-turn-off", what = tg.title.to_string()) };
        out.push(Cmd { label, topic, preview: Preview::Switch(want), acts: act.into_iter().collect() });
        // Wi-Fi with a name after it: join that network.
        if topic == "wifi" {
            let name = rest.iter().filter(|w| !matches!(**w, "on" | "off")).copied().collect::<Vec<_>>().join(" ");
            for n in m.extra.radios.wifi.iter().filter(|n| !name.is_empty() && n.ssid.to_lowercase().starts_with(&name)) {
                out.insert(0, Cmd { label: format!("{} · {}", tg.title, n.ssid), topic, preview: Preview::Switch(n.active), acts: vec![Act::Radio(crate::radio::Job::WifiConnect { ssid: n.ssid.clone(), password: None })] });
            }
            out.push(Cmd { label: t!("quick-networks").to_string(), topic, preview: Preview::None, acts: vec![Act::Open(Popup::at(PopupKind::Network { ask: None }, f32::NAN, m.output))] });
        }
        if topic == "bluetooth" {
            out.push(Cmd { label: t!("quick-devices").to_string(), topic, preview: Preview::None, acts: vec![Act::Open(Popup::at(PopupKind::Bluetooth, f32::NAN, m.output))] });
        }
    }
    let levels: [(&'static str, Option<u32>, bool); 2] = [("vol", m.status.volume.map(|v| v.0), m.status.volume.is_some_and(|v| v.1)), ("bright", m.status.brightness, false)];
    for (topic, cur, muted) in levels {
        let Some(cur) = cur else { continue };
        if !says(head, topic) {
            continue;
        }
        let say = |n: u32| if topic == "vol" { t!("quick-command-volume", level = n.to_string()) } else { t!("quick-command-brightness", level = n.to_string()) };
        let set = |n: u32| if topic == "vol" { Act::SetVolume(n) } else { Act::SetBrightness(n) };
        if topic == "vol" && (head.starts_with("mu") || head.starts_with("unm") || rest.contains(&"mute")) {
            out.push(Cmd { label: if muted { t!("quick-unmute") } else { t!("quick-mute") }.to_string(), topic, preview: Preview::Switch(!muted), acts: vec![Act::Mute] });
            continue;
        }
        let goals: Vec<u32> = match num {
            Some(n) => vec![n],
            None if up => vec![(cur + 10).min(100)],
            None if down => vec![cur.saturating_sub(10)],
            None => vec![(cur + 10).min(100), cur.saturating_sub(10)],
        };
        for n in goals {
            out.push(Cmd { label: say(n), topic, preview: Preview::Level(cur, n), acts: vec![set(n)] });
        }
        if topic == "vol" && num.is_none() {
            out.push(Cmd { label: if muted { t!("quick-unmute") } else { t!("quick-mute") }.to_string(), topic, preview: Preview::Switch(!muted), acts: vec![Act::Mute] });
        }
    }
    if says(head, "output") || m.extra.audio.outputs.iter().any(|d| d.label.to_lowercase().starts_with(&q)) {
        for d in &m.extra.audio.outputs {
            out.push(Cmd { label: format!("{} · {}", t!("quick-outputs"), d.label), topic: "vol", preview: Preview::Switch(d.default), acts: vec![Act::Audio(crate::audio::Job::Default { input: false, name: d.name.clone() })] });
        }
    }
    if let Some(md) = &m.status.media
        && says(head, "media")
    {
        let all = [(t!("quick-play"), crate::mpris::Cmd::PlayPause, !md.playing), (t!("quick-pause"), crate::mpris::Cmd::PlayPause, md.playing), (t!("quick-next"), crate::mpris::Cmd::Next, true), (t!("quick-previous"), crate::mpris::Cmd::Previous, true)];
        for (name, cmd, shown) in all {
            if shown && (name.to_lowercase().starts_with(head) || head == "music" || head == "skip" && matches!(cmd, crate::mpris::Cmd::Next)) {
                out.push(Cmd { label: format!("{name} · {}", md.title), topic: "media", preview: Preview::None, acts: vec![Act::Media(cmd)] });
            }
        }
    }
    if says(head, "settings") {
        out.push(Cmd { label: t!("quick-settings").to_string(), topic: "settings", preview: Preview::None, acts: vec![Act::Close, Act::Settings] });
    }
    if says(head, "session") {
        out.push(Cmd { label: t!("quick-lock-suspend-restart-shut-down").to_string(), topic: "session", preview: Preview::None, acts: vec![Act::Open(Popup::at(PopupKind::power(None), f32::NAN, m.output))] });
    }
    out.truncate(6);
    out
}

/// A chip: a setting and its state, lit while it's on; ringed while the words are about it.
struct Chip {
    text: String,
    topic: &'static str,
    on: bool,
    glyph: crate::quick::Draw,
    act: Option<Act>,
    fill: Option<String>,
}

fn chips(m: &Model) -> Vec<Chip> {
    let mut v: Vec<Chip> = toggles(m).into_iter().map(|t| Chip { text: caption(&t), topic: topic_of(&t.act), on: t.on, glyph: t.glyph, act: Some(t.act), fill: None }).collect();
    if let Some((vol, muted)) = m.status.volume {
        let g: crate::quick::Draw = if muted { |p, c, col, _| glyph::speaker(p, c, true, col) } else { |p, c, col, _| glyph::speaker(p, c, false, col) };
        v.insert(0, Chip { text: if muted { t!("quick-muted").to_string() } else { format!("{vol}%") }, topic: "vol", on: false, glyph: g, act: None, fill: Some("vol ".into()) });
    }
    if let Some(b) = m.status.brightness {
        v.insert(1.min(v.len()), Chip { text: format!("{b}%"), topic: "bright", on: false, glyph: |p, c, col, _| glyph::sun(p, c, col), act: None, fill: Some("bright ".into()) });
    }
    if let Some(md) = &m.status.media {
        let g: crate::quick::Draw = if md.playing { |p, c, col, _| glyph::play(p, c, false, col) } else { |p, c, col, _| glyph::play(p, c, true, col) };
        v.push(Chip { text: md.title.clone(), topic: "media", on: md.playing, glyph: g, act: Some(Act::Media(crate::mpris::Cmd::PlayPause)), fill: None });
    }
    v
}

const CMD_W: f32 = 660.0;
const FIELD: f32 = 52.0;
const CHIP: f32 = 30.0;
const ROW: f32 = 42.0;

/// Where each chip goes in rows [width] wide, and how tall the rows are.
fn chip_places(p: &egui::Painter, list: &[Chip], width: f32) -> (Vec<Rect>, f32) {
    let (mut x, mut y) = (0.0, 0.0);
    let mut out = Vec::new();
    for c in list {
        let w = (p.layout_no_wrap(c.text.clone(), ui_font(12.5), Color32::WHITE).size().x + 44.0).min(width);
        if x + w > width && x > 0.0 {
            x = 0.0;
            y += CHIP + 8.0;
        }
        out.push(Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, CHIP)));
        x += w + 8.0;
    }
    (out, if list.is_empty() { 0.0 } else { y + CHIP })
}

#[allow(clippy::too_many_arguments)]
fn command(ui: &mut egui::Ui, full: Rect, t: f32, fresh: bool, esc: &mut bool, m: &mut Model, kit: &mut Kit, acts: &mut Vec<Act>) -> Vec<Rect> {
    let ctx = ui.ctx().clone();
    let v = ui.visuals().clone();
    let (tone, accent, slide) = tones(m, kit);
    if fresh {
        set_temp(&ctx, "cmd-q", shot_var("RIVET_SHELL_QUICK_QUERY").unwrap_or_default());
        set_temp(&ctx, "cmd-sel", 0usize);
    }
    let mut q: String = temp(&ctx, "cmd-q").unwrap_or_default();
    let mut sel: usize = temp(&ctx, "cmd-sel").unwrap_or(0);
    let p = ui.painter().clone();
    let rows = commands(&q, m);
    let mut list = chips(m);
    // A level the words are about shows where it'll go.
    if let Some(Cmd { topic, preview: Preview::Level(a, b), .. }) = rows.first() {
        for c in list.iter_mut().filter(|c| c.topic == *topic) {
            c.text = format!("{a}% → {b}%");
        }
    }
    let inner_w = CMD_W - 28.0;
    let (places, chips_h) = chip_places(&p, &list, inner_w);
    let results_h = if q.trim().is_empty() { 0.0 } else { 10.0 + ROW * rows.len().max(1) as f32 };
    let h = 14.0 + FIELD + 1.0 + 14.0 + results_h + if results_h > 0.0 { 12.0 } else { 0.0 } + chips_h + 16.0;
    let card = Rect::from_min_size(Pos2::new(full.center().x - CMD_W / 2.0, full.top() + full.height() * 0.15 - (1.0 - t) * 18.0), Vec2::new(CMD_W, h));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(full));
    child.set_opacity(t.clamp(0.0, 1.0));
    let ui = &mut child;
    let p = ui.painter().clone();
    if rivet_look::style::retro(&ctx) {
        p.rect_filled(card.translate(Vec2::splat(5.0)), rivet_look::theme::r_lg(), rivet_look::theme::retro_ink(&v));
    }
    crate::ui::surface(&p, card, &v, if rivet_look::style::retro(&ctx) { 1.0 } else { 0.98 }, rivet_look::theme::r_lg(), true);
    let inner = card.shrink2(Vec2::new(14.0, 14.0));
    // ---- the words
    let field = Rect::from_min_size(inner.min, Vec2::new(inner.width(), FIELD));
    glyph::sliders(&p, Pos2::new(field.left() + 16.0, field.center().y), accent);
    let edit = egui::TextEdit::singleline(&mut q).frame(egui::Frame::NONE).hint_text(t!("quick-command-hint")).font(ui_font(18.0)).desired_width(field.width() - 44.0).id(egui::Id::unique("quick-command-field"));
    let tr = Rect::from_min_max(Pos2::new(field.left() + 40.0, field.center().y - 14.0), Pos2::new(field.right(), field.center().y + 14.0));
    let resp = ui.put(tr, edit);
    if fresh || !resp.has_focus() && !ctx.memory(|mm| mm.focused().is_some()) {
        resp.request_focus();
    }
    if resp.changed() {
        sel = 0;
    }
    let (up, down, enter) = ui.input(|i| (i.key_pressed(Key::ArrowUp), i.key_pressed(Key::ArrowDown), i.key_pressed(Key::Enter)));
    if down && !rows.is_empty() {
        sel = (sel + 1) % rows.len();
    }
    if up && !rows.is_empty() {
        sel = (sel + rows.len() - 1) % rows.len();
    }
    if *esc && !q.is_empty() {
        *esc = false;
        q.clear();
    }
    let mut run: Option<usize> = (enter && !rows.is_empty()).then_some(sel.min(rows.len().saturating_sub(1)));
    let sep = field.bottom() + 0.5;
    p.line_segment([Pos2::new(card.left(), sep), Pos2::new(card.right(), sep)], Stroke::new(1.0, mix(v.panel_fill, v.text_color(), 0.08)));
    let mut y = sep + 14.0;
    // ---- what the words could mean
    let first = rows.first();
    if results_h > 0.0 {
        if rows.is_empty() {
            p.text(Pos2::new(inner.left() + 12.0, y + ROW / 2.0), Align2::LEFT_CENTER, t!("quick-command-nothing", query = q.trim().to_string()), ui_font(13.0), v.weak_text_color());
        }
        for (i, c) in rows.iter().enumerate() {
            let r = Rect::from_min_size(Pos2::new(inner.left(), y + i as f32 * ROW), Vec2::new(inner.width(), ROW - 4.0));
            let rresp = ui.interact(r, egui::Id::unique(("quick-command-row", i)), Sense::click()).role(Role::Button, c.label.as_str());
            if rresp.hovered() {
                sel = i;
            }
            let picked = i == sel;
            let ink = if picked { surface(ui, r, radius_for(r, false), true, false, accent, accent) } else { Ink { icon: v.text_color(), text: v.text_color(), sub: v.weak_text_color(), under: v.panel_fill } };
            let g = chip_glyph(&list, c.topic);
            if let Some(g) = g {
                g(&p, Pos2::new(r.left() + 20.0, r.center().y), ink.icon, picked);
            }
            let lg = one_line(&p, &c.label, ui_font(14.0), ink.text, r.width() - 190.0);
            p.galley(Pos2::new(r.left() + 42.0, r.center().y - lg.size().y / 2.0), lg, ink.text);
            preview(&p, &v, Rect::from_min_max(Pos2::new(r.right() - 150.0, r.top()), Pos2::new(r.right() - 12.0, r.bottom())), c.preview, slide, accent, ink);
            if rresp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                run = Some(i);
            }
        }
        y += results_h + 2.0;
        p.line_segment([Pos2::new(card.left(), y - 6.0), Pos2::new(card.right(), y - 6.0)], Stroke::new(1.0, mix(v.panel_fill, v.text_color(), 0.06)));
        y += 6.0;
    }
    // ---- the chips: everything's state at a glance, ringed and showing the change while the words are about them
    for (c, pl) in list.iter().zip(&places) {
        let r = pl.translate(Vec2::new(inner.left(), y));
        let cresp = ui.interact(r, egui::Id::unique(("quick-command-chip", c.text.as_str(), c.topic)), Sense::click()).role(if c.act.is_some() { Role::Switch } else { Role::Button }, c.text.as_str()).toggled(c.on);
        let about = first.is_some_and(|f| f.topic == c.topic && !c.topic.is_empty());
        let shown_on = match first.map(|f| f.preview) {
            Some(Preview::Switch(b)) if about && c.act.is_some() => b,
            _ => c.on,
        };
        let ink = surface(ui, r, radius_for(r, true), shown_on, cresp.hovered(), tone, accent);
        (c.glyph)(&p, Pos2::new(r.left() + 18.0, r.center().y), ink.icon, shown_on);
        let g = one_line(&p, &c.text, ui_font(12.5), ink.text, r.width() - 40.0);
        p.galley(Pos2::new(r.left() + 32.0, r.center().y - g.size().y / 2.0), g, ink.text);
        if about {
            p.rect_stroke(r.expand(2.0), radius_for(r, true) + 2.0, Stroke::new(2.0, accent), egui::StrokeKind::Outside);
        }
        focus_ring(ui, &cresp, r, radius_for(r, true), accent);
        if cresp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            match (&c.act, &c.fill) {
                (Some(a), _) => acts.push(a.clone()),
                (None, Some(f)) => {
                    q = f.clone();
                    resp.request_focus();
                }
                _ => {}
            }
        }
    }
    if let Some(i) = run
        && let Some(c) = rows.get(i)
    {
        acts.extend(c.acts.iter().cloned());
        q.clear();
        sel = 0;
    }
    set_temp(&ctx, "cmd-q", q);
    set_temp(&ctx, "cmd-sel", sel);
    vec![card]
}

fn chip_glyph(list: &[Chip], topic: &str) -> Option<crate::quick::Draw> {
    match topic {
        "settings" => Some(|p, c, col, _| glyph::gear(p, c, col)),
        "session" => Some(|p, c, col, _| glyph::power(p, c, col)),
        _ => list.iter().find(|c| c.topic == topic).map(|c| c.glyph),
    }
}

/// What a command will change: a level from and to, or a switch as it'll be.
fn preview(p: &egui::Painter, v: &egui::Visuals, r: Rect, what: Preview, slide: Color32, accent: Color32, ink: Ink) {
    match what {
        Preview::None => {}
        Preview::Level(a, b) => {
            let track = Rect::from_min_max(Pos2::new(r.left(), r.center().y - 3.0), Pos2::new(r.right() - 44.0, r.center().y + 3.0));
            p.rect_filled(track, 3.0, mix(ink.under, v.text_color(), 0.14)); // check-app: allow (a level's track, as a switch's)
            let (lo, hi) = (a.min(b) as f32 / 100.0, a.max(b) as f32 / 100.0);
            p.rect_filled(Rect::from_min_size(track.min, Vec2::new(track.width() * lo, track.height())), 3.0, slide);
            p.rect_filled(Rect::from_min_max(Pos2::new(track.left() + track.width() * lo, track.top()), Pos2::new(track.left() + track.width() * hi, track.bottom())), 0.0, if b > a { slide.gamma_multiply(0.45) } else { mix(ink.under, slide, 0.25) });
            let x = track.left() + track.width() * b as f32 / 100.0;
            p.circle_filled(Pos2::new(x, track.center().y), 6.0, ink.under);
            p.circle_stroke(Pos2::new(x, track.center().y), 6.0, Stroke::new(2.0, slide));
            p.text(Pos2::new(r.right(), r.center().y), Align2::RIGHT_CENTER, format!("{b}%"), ui_font(12.5), ink.sub);
        }
        Preview::Switch(on) => {
            let sw = Rect::from_min_size(Pos2::new(r.right() - 34.0, r.center().y - 9.0), Vec2::new(34.0, 18.0));
            let fill = if on { accent } else { mix(ink.under, v.text_color(), 0.2) };
            p.rect_filled(sw, 9.0, fill); // check-app: allow (a switch is round)
            let kx = if on { sw.right() - 9.0 } else { sw.left() + 9.0 };
            p.circle_filled(Pos2::new(kx, sw.center().y), 6.5, if on { rivet_look::theme::on(accent) } else { v.panel_fill });
        }
    }
}
