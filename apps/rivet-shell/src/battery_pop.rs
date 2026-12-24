//! The Battery popup, opened from the panel's battery item: the charge and what the charger is
//! doing, the time until full or empty, the battery's health, the power mode (when a daemon
//! offers one) and connected devices' batteries. Read through upower.rs.

use rivet_i18n::t;
use eframe::egui::{self, Align2, Pos2, Rect, Sense, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::icon::{self, Icon};
use rivet_look::palette::mix;
use rivet_look::theme::{r_md, r_sm};

use crate::conn::{FOOT, HEAD, ROW, SECTION, head, row, section};
use crate::glyph;
use crate::ui::{Act, Kit, Model, one_line, ui_font};
use crate::upower::{Battery, Charge, GadgetKind};

pub const WIDTH: f32 = 340.0;
const HERO: f32 = 58.0;
const METER: f32 = 18.0;
const LINE: f32 = 30.0;
const MODE: f32 = 58.0;
const GAP: f32 = 6.0;
/// Where the popup links to: the page with when the computer suspends.
const PAGE: &str = "Idle & Lock";

/// The battery as the status has it: UPower's reading, else the kernel's percent alone.
fn reading(m: &Model) -> Option<Battery> {
    m.status.power.clone().or_else(|| m.status.battery.map(|(pct, on)| Battery { pct, charge: if on { Charge::Charging } else { Charge::Discharging }, ..Default::default() }))
}

/// A tile's second row, when a mode's name needs one.
fn mode_extra(ctx: &egui::Context, modes: &[String]) -> f32 {
    let n = modes.len().max(1) as f32;
    let room = (WIDTH - 28.0 - (n - 1.0) * GAP) / n - 8.0;
    let wraps = modes.iter().any(|m| ctx.fonts_mut(|f| f.layout_no_wrap(mode_name(m).to_string(), ui_font(12.0), egui::Color32::WHITE).size().x) > room);
    if wraps { 14.0 } else { 0.0 }
}

pub fn height(m: &Model, ctx: &egui::Context) -> f32 {
    let Some(b) = reading(m) else { return 28.0 + HEAD };
    let mut h = 28.0 + HEAD + HERO + METER + GAP + FOOT;
    if b.health.is_some() {
        h += LINE;
    }
    if !m.status.profiles.is_empty() {
        h += SECTION + MODE + mode_extra(ctx, &m.status.profiles) + GAP;
    }
    if !b.devices.is_empty() {
        h += SECTION + b.devices.len() as f32 * ROW + GAP;
    }
    h
}

/// What the charger is doing, in a word or three.
pub fn state(c: Charge) -> &'static str {
    match c {
        Charge::Charging => t!("battery-pop-charging"),
        Charge::Discharging => t!("battery-pop-on-battery"),
        Charge::Full => t!("battery-pop-fully-charged"),
        Charge::NotCharging => t!("battery-pop-plugged-in-not-charging"),
        Charge::Unknown => "",
    }
}

/// The time left, when UPower has a guess.
fn time_left(b: &Battery) -> Option<String> {
    match b.charge {
        Charge::Charging if b.to_full > 0 => Some(t!("battery-pop-full-in", time = crate::upower::span(b.to_full))),
        Charge::Discharging if b.to_empty > 0 => {
            let t = t!("battery-pop-time-left", time = crate::upower::span(b.to_empty));
            let mut c = t.chars();
            Some(c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default())
        }
        _ => None,
    }
}

/// A power mode's name, as its tile shows it.
pub fn mode_name(mode: &str) -> &'static str {
    match mode {
        "power-saver" => t!("battery-pop-power-saver"),
        "performance" => t!("battery-pop-performance"),
        _ => t!("battery-pop-balanced"),
    }
}

fn gadget_icon(k: GadgetKind) -> Icon {
    match k {
        GadgetKind::Keyboard => Icon::Keyboard,
        GadgetKind::Headset => Icon::InputDevice,
        _ => Icon::Devices,
    }
}

pub fn popup(ui: &mut egui::Ui, m: &mut Model, kit: &mut Kit) {
    let accent = kit.tone(m.s, crate::style::Slot::Slider);
    let v = ui.visuals().clone();
    ui.spacing_mut().item_spacing.y = 0.0;
    let mut acts: Vec<Act> = Vec::new();
    let Some(b) = reading(m) else {
        head(ui, t!("battery-pop-battery"), t!("battery-pop-no-battery"), None, accent);
        return;
    };
    let low = b.pct <= 15 && !b.charging();
    let danger = rivet_look::theme::status(ui.ctx()).danger;
    head(ui, t!("battery-pop-battery"), state(b.charge), None, accent);

    // The charge: the battery's icon, the percent, and the time left.
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), HERO), Sense::hover());
    let p = ui.painter().clone();
    let col = if low { danger } else { v.text_color() };
    glyph::battery(&p, Pos2::new(r.left() + 20.0, r.center().y), 36.0, b.pct, b.charging(), col);
    let pct = format!("{}%", b.pct);
    let g = p.layout_no_wrap(pct, ui_font(24.0), v.strong_text_color());
    let x = r.left() + 48.0;
    let tw = g.size().x;
    p.galley(Pos2::new(x, r.center().y - g.size().y / 2.0), g, v.strong_text_color());
    if let Some(t) = time_left(&b) {
        let g = one_line(&p, &t, ui_font(12.5), v.weak_text_color(), r.right() - x - tw - 14.0);
        p.galley(Pos2::new(r.right() - 2.0 - g.size().x, r.center().y - g.size().y / 2.0), g, v.weak_text_color());
    }

    // How full it is, as a bar.
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), METER), Sense::hover());
    let track = Rect::from_center_size(r.center(), Vec2::new(r.width() - 4.0, 6.0));
    p.rect_filled(track, track.height() / 2.0, mix(v.panel_fill, v.text_color(), 0.16));
    let frac = (b.pct as f32 / 100.0).clamp(0.0, 1.0);
    if frac > 0.0 {
        p.rect_filled(Rect::from_min_size(track.min, Vec2::new(track.width() * frac, track.height())), track.height() / 2.0, if low { danger } else { accent });
    }
    if let Some(h) = b.health {
        let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), LINE), Sense::hover());
        p.text(Pos2::new(r.left() + 2.0, r.center().y), Align2::LEFT_CENTER, t!("battery-pop-battery-health"), ui_font(12.5), v.weak_text_color());
        p.text(Pos2::new(r.right() - 2.0, r.center().y), Align2::RIGHT_CENTER, format!("{h}%"), ui_font(12.5), v.text_color());
    }
    ui.add_space(GAP);

    // The power mode: one tile for each the daemon offers.
    let modes = m.status.profiles.clone();
    if !modes.is_empty() {
        section(ui, t!("battery-pop-power-mode"));
        let tall = MODE + mode_extra(ui.ctx(), &modes);
        let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), tall), Sense::hover());
        let n = modes.len() as f32;
        let w = (r.width() - (n - 1.0) * GAP) / n;
        let now = m.status.profile.clone().unwrap_or_default();
        for (i, mode) in modes.iter().enumerate() {
            let t = Rect::from_min_size(Pos2::new(r.left() + i as f32 * (w + GAP), r.top()), Vec2::new(w, tall - 4.0));
            let on = *mode == now;
            let name = mode_name(mode);
            let resp = ui.interact(t, egui::Id::unique(("battery-mode", i)), Sense::click()).role(Role::RadioButton, name).selected(on);
            let fg = if on {
                rivet_look::theme::paint_selected(&p, t, r_md(), &v, v.panel_fill, false)
            } else {
                p.rect_filled(t, r_md(), mix(v.panel_fill, v.text_color(), if resp.hovered() { 0.09 } else { 0.04 }));
                v.text_color()
            };
            glyph::profile(&p, Pos2::new(t.center().x, t.top() + 18.0), fg, mode);
            let g = crate::ui::wrapped(&p, name, ui_font(12.0), fg, t.width() - 8.0, 2);
            if g.rows.len() == 1 {
                p.galley(Pos2::new(t.center().x - g.size().x / 2.0, t.bottom() - 10.0 - g.size().y / 2.0), g, fg);
            } else {
                // Each row centered, the last where a single one sits.
                let top = t.bottom() - 10.0 - g.rows[0].rect().height() / 2.0 - (g.size().y - g.rows[0].rect().height());
                for row in &g.rows {
                    let words: String = row.glyphs.iter().map(|c| c.chr).collect();
                    p.text(Pos2::new(t.center().x, top + row.rect().center().y), Align2::CENTER_CENTER, words.trim(), ui_font(12.0), fg);
                }
            }
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && !on {
                acts.push(Act::Profile(mode.clone()));
            }
        }
        ui.add_space(GAP);
    }

    // Connected devices' batteries.
    if !b.devices.is_empty() {
        section(ui, t!("battery-pop-devices"));
        for d in &b.devices {
            let sub = if d.charging { t!("battery-pop-percent-charging", percent = d.pct.to_string()) } else { format!("{}%", d.pct) };
            let (r, _) = row(ui, false, &d.name, &sub, None, 30.0);
            let c = Pos2::new(r.left() + 17.0, r.center().y);
            icon::paint_status(ui.painter(), Rect::from_center_size(c, Vec2::splat(glyph::SIZE)), gadget_icon(d.kind), v.text_color());
            glyph::battery(ui.painter(), Pos2::new(r.right() - 16.0, r.center().y), glyph::BATTERY, d.pct, d.charging, if d.pct <= 15 && !d.charging { danger } else { v.weak_text_color() });
        }
        ui.add_space(GAP);
    }

    // The way to the settings for when the computer suspends.
    let label = t!("battery-pop-idle-lock-settings");
    let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), FOOT), Sense::click());
    let resp = resp.role(Role::Button, label);
    let col = if resp.hovered() { v.strong_text_color() } else { v.text_color() };
    if resp.hovered() {
        ui.painter().rect_filled(r.shrink2(Vec2::new(0.0, 2.0)), r_sm(), mix(v.panel_fill, v.text_color(), 0.07));
    }
    glyph::gear(ui.painter(), Pos2::new(r.left() + 14.0, r.center().y), col);
    ui.painter().text(Pos2::new(r.left() + 30.0, r.center().y), Align2::LEFT_CENTER, label, ui_font(12.5), col);
    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        acts.extend([Act::Close, Act::SettingsPage(PAGE)]);
    }
    m.acts.extend(acts);
}
