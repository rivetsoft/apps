//! The cloud icon on an app's status bar, and the popover it opens: how the app's sync with
//! Burrow Bubble is going, drawn the same in every app from a `Status` its sync code fills in.
//! Nothing shows while this computer isn't paired.

use crate::status::{State, Status, Tone};
use egui::{Color32, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use rivet_i18n::t;
use rivet_look::a11y::{Access, Role};
use std::time::{Duration, SystemTime};

/// What was pressed in the popover.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pressed {
    SyncNow,
    Preferences,
    /// Resolve the conflict at this place in `Status::conflicts`.
    Resolve(usize),
    /// Settle every conflict that can be with nothing lost.
    ResolveAll,
}

/// The state's color: the problem one in the warning color, syncing in the accent, the rest
/// in the weak text color, and off fainter still.
pub fn color(ctx: &egui::Context, v: &egui::Visuals, state: State) -> Color32 {
    match state {
        State::Problem => rivet_look::theme::status(ctx).warning,
        State::Syncing => v.selection.bg_fill,
        State::Off => v.weak_text_color().gamma_multiply(0.6),
        _ => v.weak_text_color(),
    }
}

/// Draws the icon for a state in a square: a cloud with a mark cut out of it. `bg` is what it
/// sits on, which the mark is drawn in. `turn` turns the syncing mark, in turns.
pub fn paint(ctx: &egui::Context, p: &egui::Painter, rect: Rect, state: State, bg: Color32, turn: f32) {
    let v = ctx.global_style().visuals.clone();
    let col = color(ctx, &v, state);
    let u = rect.width() / 16.0;
    let c = rect.center();
    let at = |x: f32, y: f32| c + Vec2::new(x, y) * u;
    let lobes = [(at(-3.5, 1.9), 3.0 * u), (at(-0.1, -0.7), 4.2 * u), (at(3.3, 1.7), 3.2 * u)];
    let body = Rect::from_min_max(at(-3.5, 0.7), at(3.3, 4.9));
    // Retro outlines the cloud in ink, as it does every sticker: each piece stroked, then all
    // filled over the inner halves, which leaves the outline of the whole.
    if rivet_look::style::retro(ctx) {
        let ink = Stroke::new(1.2 * u.max(1.0), rivet_look::theme::retro_line(&v));
        for (o, r) in lobes {
            p.circle_stroke(o, r, ink);
        }
        p.rect_stroke(body, 0.0, ink, egui::StrokeKind::Outside);
    }
    for (o, r) in lobes {
        p.circle_filled(o, r, col);
    }
    p.rect_filled(body, 0.0, col);
    let m = at(-0.1, 1.9);
    let line = Stroke::new(1.5 * u, bg);
    let pt = |x: f32, y: f32| m + Vec2::new(x, y) * u;
    match state {
        State::Synced => {
            p.add(egui::Shape::line(vec![pt(-2.2, 0.1), pt(-0.6, 1.6), pt(2.3, -1.4)], line));
        }
        State::Waiting => {
            p.line_segment([pt(0.0, 2.1), pt(0.0, -1.9)], line);
            p.add(egui::Shape::line(vec![pt(-1.8, -0.2), pt(0.0, -2.0), pt(1.8, -0.2)], line));
        }
        State::Syncing => {
            let start = turn * std::f32::consts::TAU;
            let arc: Vec<Pos2> = (0..=14).map(|i| m + Vec2::angled(start + i as f32 / 14.0 * 4.8) * 2.0 * u).collect();
            p.add(egui::Shape::line(arc, line));
        }
        State::Problem => {
            p.line_segment([pt(0.0, -2.2), pt(0.0, 0.5)], Stroke::new(1.7 * u, bg));
            p.circle_filled(pt(0.0, 2.0), 0.95 * u, bg);
        }
        State::Off => {
            p.line_segment([pt(-1.9, 0.0), pt(1.9, 0.0)], line);
        }
        State::Offline => {
            let (a, b) = (at(-6.0, -5.5), at(6.0, 6.0));
            p.line_segment([a, b], Stroke::new(3.6 * u, bg));
            p.line_segment([a, b], Stroke::new(1.4 * u, col));
        }
    }
}

/// The icon as a button on a status bar, and its popover. Returns what was pressed in it.
pub fn show(ui: &mut egui::Ui, status: &Status) -> Option<Pressed> {
    show_with(ui, status, true)
}

/// The same, for an app with no Burrow Bubble Preferences to open (`preferences` false), whose
/// popover then has Sync Now alone.
pub fn show_with(ui: &mut egui::Ui, status: &Status, preferences: bool) -> Option<Pressed> {
    // Every app that shows the icon also keeps the server's copy of this desktop's colors
    // current, for the web app's "Follow your desktop" (nothing is sent while unpaired).
    crate::desktop::keep_sending();
    let now = SystemTime::now();
    let state = status.state_at(now)?;
    let ctx = ui.ctx().clone();
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
    let popup = egui::Popup::from_toggle_button_response(&resp);
    let open = egui::Popup::is_id_open(&ctx, egui::Popup::default_response_id(&resp));
    let v = ui.visuals().clone();
    let mut bg = v.panel_fill;
    if resp.hovered() || open {
        bg = v.widgets.hovered.weak_bg_fill;
        ui.painter().rect_filled(rect, rivet_look::theme::r_button(), bg);
    }
    let turn = (ctx.input(|i| i.time) as f32 * 0.9).fract();
    paint(&ctx, ui.painter(), Rect::from_center_size(rect.center(), Vec2::splat(16.0)), state, bg, turn);
    match state {
        State::Syncing => ctx.request_repaint_after(Duration::from_millis(33)),
        _ if status.syncing.is_some() => ctx.request_repaint_after(crate::status::SHOW_SYNCING_AFTER),
        _ => ctx.request_repaint_after(Duration::from_secs(30)),
    }
    let tip = status.tooltip(state, now);
    let resp = resp.role(Role::Button, t!("status-name", status = tip.as_str())).on_hover_cursor(egui::CursorIcon::PointingHand);
    if !open {
        resp.clone().on_hover_text(&tip);
    }
    let force = status.sample && std::env::var_os("BURROW_BUBBLE_POPOVER").is_some();
    let popup = if force { popup.open_memory(egui::SetOpenCommand::Bool(true)) } else { popup };
    let mut pressed = None;
    popup.align(egui::RectAlign::TOP_END).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).width(300.0).show(|ui| popover(ui, status, state, now, preferences, &mut pressed));
    pressed
}

fn popover(ui: &mut egui::Ui, s: &Status, state: State, now: SystemTime, preferences: bool, pressed: &mut Option<Pressed>) {
    let ctx = ui.ctx().clone();
    let v = ui.visuals().clone();
    let weak = v.weak_text_color();
    ui.set_width(300.0);
    ui.spacing_mut().item_spacing.y = 6.0;
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
        let bg = ui.visuals().window_fill;
        paint(&ctx, ui.painter(), Rect::from_center_size(r.center(), Vec2::splat(18.0)), state, bg, (ctx.input(|i| i.time) as f32 * 0.9).fract());
        ui.label(RichText::new(s.headline(state)).strong());
    });
    for (line, tone) in s.lines(state, now) {
        let text = match tone {
            Tone::Plain => RichText::new(line).color(weak),
            Tone::Problem => RichText::new(line).color(rivet_look::theme::status(&ctx).warning),
            Tone::Detail => RichText::new(line).small().color(weak),
        };
        ui.add(egui::Label::new(text).wrap());
    }
    for (i, c) in s.conflicts.iter().enumerate() {
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if c.path.is_some() && ui.button(t!("button-resolve")).clicked() {
                    *pressed = Some(Pressed::Resolve(i));
                    ui.close();
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    let name = ui.add(egui::Label::new(&c.name).truncate());
                    if !c.detail.is_empty() {
                        name.on_hover_text(&c.detail);
                    }
                });
            });
        });
    }
    if s.obvious > 0 && ui.button(t!("button-resolve-all")).on_hover_text(if s.obvious == s.conflicts.len() { t!("tip-resolve-all").to_string() } else { t!("tip-resolve-some", count = s.obvious) }).clicked() {
        *pressed = Some(Pressed::ResolveAll);
        ui.close();
    }
    ui.separator();
    egui::Grid::new("burrow-bubble-status").num_columns(2).spacing([12.0, 4.0]).show(ui, |ui| {
        ui.label(RichText::new(t!("field-server")).color(weak));
        ui.add(egui::Label::new(s.server_shown()).truncate());
        ui.end_row();
        if !s.device.is_empty() {
            ui.label(RichText::new(t!("field-this-computer")).color(weak));
            ui.add(egui::Label::new(&s.device).truncate());
            ui.end_row();
        }
    });
    ui.separator();
    ui.horizontal(|ui| {
        if ui.add_enabled(!matches!(state, State::Off | State::Syncing), egui::Button::new(t!("button-sync-now"))).clicked() {
            *pressed = Some(Pressed::SyncNow);
        }
        if preferences && ui.button(t!("button-preferences")).clicked() {
            *pressed = Some(Pressed::Preferences);
            ui.close();
        }
    });
}
