//! The power menu, in the style chosen for the Power item: a list (Menu), a row of symbols
//! under the item (Row), or large tiles in the middle of the screen (Grid). Lock and suspend
//! happen at once; the rest ask for a second click, unless that's turned off.

use rivet_i18n::t;
use rivet_look::a11y::{Access, Role};
use eframe::egui::{self, Align2, Color32, Pos2, Rect, Sense, Vec2};
use rivet_look::palette::mix;
use rivet_look::theme::{r_lg, r_md};

use crate::config::{PowerStyle, Settings};
use crate::sys::Power;
use crate::ui::{Act, Model, hover_fill, ui_font};

/// Each action: its name in the settings file, its label, and whether it asks first.
pub fn actions() -> [(Power, &'static str, &'static str, bool); 5] {
    [(Power::Lock, "lock", t!("power-ui-lock"), false), (Power::Suspend, "suspend", t!("power-ui-suspend"), false), (Power::LogOut, "logout", t!("power-ui-log-out"), true), (Power::Restart, "restart", t!("power-ui-restart"), true), (Power::ShutDown, "shutdown", t!("power-ui-shut-down"), true)]
}

const PAD: f32 = 14.0;
const ROW_H: f32 = 38.0;
const TILE: f32 = 46.0;
const BIG: Vec2 = Vec2::new(116.0, 104.0);
const GAP: f32 = 10.0;
const HEAD: f32 = 30.0;
const CAPTION: f32 = 24.0;

/// The actions this system offers (crate::sys::offers).
pub fn offered(s: &Settings) -> Vec<(Power, &'static str, &'static str, bool)> {
    actions().into_iter().filter(|a| crate::sys::offers(a.0, s)).collect()
}

/// The actions that show (all that are offered, should every one be hidden).
fn shown(s: &Settings) -> Vec<(Power, &'static str, bool)> {
    let offered = offered(s);
    let all = |hide: &[String]| offered.iter().filter(|a| !hide.iter().any(|h| h == a.1)).map(|a| (a.0, a.2, a.3)).collect::<Vec<_>>();
    let v = all(&s.power_hide);
    if v.is_empty() { all(&[]) } else { v }
}

fn cols(n: usize) -> usize {
    if n == 4 { 2 } else { n.min(3) }
}

/// Whether the menu opens in the middle of the screen, over a dim.
pub fn centred(s: &Settings) -> bool {
    s.power_style == PowerStyle::Grid
}

/// Plugins' entries in the power menu (its List style).
fn slots(m: &crate::ui::Model) -> Vec<(String, String, crate::plugins::Event)> {
    if m.s.power_style == PowerStyle::Menu { crate::plugins::slots_in(&m.extra.plugins, "power", &[]) } else { Vec::new() }
}

pub fn size(s: &Settings, m: &crate::ui::Model) -> Vec2 {
    let n = shown(s).len() + slots(m).len();
    match s.power_style {
        PowerStyle::Menu => Vec2::new(240.0, n as f32 * (ROW_H + 4.0) - 4.0 + PAD * 2.0 + if slots(m).is_empty() { 0.0 } else { 9.0 }),
        PowerStyle::Row => Vec2::new(row_w(n) + PAD * 2.0, TILE + CAPTION + PAD * 2.0 - 4.0),
        PowerStyle::Grid => {
            let (c, r) = (cols(n), n.div_ceil(cols(n)));
            Vec2::new(c as f32 * (BIG.x + GAP) - GAP + PAD * 2.0, HEAD + r as f32 * (BIG.y + GAP) - GAP + PAD * 2.0)
        }
    }
}

/// The row's inner width: its tiles, and room for the line under them.
fn row_w(n: usize) -> f32 {
    (n as f32 * (TILE + 6.0) - 6.0).max(164.0)
}

pub fn menu(ui: &mut egui::Ui, confirm: &mut Option<Power>, m: &mut Model) {
    let v = ui.visuals().clone();
    let danger = rivet_look::theme::status(ui.ctx()).danger;
    let acts = shown(m.s);
    let area = ui.max_rect();
    let p = ui.painter().clone();
    let (style, ask, name) = (m.s.power_style, m.s.power_confirm, who(m));
    let mut click = |ui: &mut egui::Ui, r: Rect, pw: Power, label: &str, sure: bool| -> (bool, bool) {
        let resp = ui.interact(r, egui::Id::unique(("power", label)), Sense::click()).role(Role::Button, label);
        let hot = resp.hovered();
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            if sure && ask && *confirm != Some(pw) {
                *confirm = Some(pw);
            } else {
                m.acts.push(Act::Power(pw));
            }
        }
        (hot, *confirm == Some(pw))
    };
    match style {
        PowerStyle::Menu => {
            for (i, &(pw, label, sure)) in acts.iter().enumerate() {
                let r = Rect::from_min_size(Pos2::new(area.left(), area.top() + i as f32 * (ROW_H + 4.0)), Vec2::new(area.width(), ROW_H));
                let (hot, asking) = click(ui, r, pw, label, sure);
                if asking {
                    p.rect_filled(r, r_md(), danger.gamma_multiply(0.2));
                } else if hot {
                    hover_fill(&p, r, &v);
                }
                let col = if asking { danger } else { v.text_color() };
                icon(&p, Pos2::new(r.left() + 20.0, r.center().y), 1.0, pw, col);
                let text = if asking { t!("power-ui-click-again-to", action = label) } else { label.to_string() };
                p.text(Pos2::new(r.left() + 42.0, r.center().y), Align2::LEFT_CENTER, text, ui_font(14.0), col);
            }
            // After the actions, a line, then what plugins put here.
            let top = area.top() + acts.len() as f32 * (ROW_H + 4.0);
            let extra = slots(m);
            if !extra.is_empty() {
                p.hline(area.left() + 8.0..=area.right() - 8.0, top + 2.0, egui::Stroke::new(1.0, mix(v.panel_fill, v.text_color(), 0.1)));
            }
            for (k, (pid, label, ev)) in extra.into_iter().enumerate() {
                let r = Rect::from_min_size(Pos2::new(area.left(), top + 9.0 + k as f32 * (ROW_H + 4.0)), Vec2::new(area.width(), ROW_H));
                let resp = ui.interact(r, egui::Id::unique(("power-slot", k)), Sense::click()).role(Role::MenuItem, label.as_str());
                if resp.hovered() {
                    hover_fill(&p, r, &v);
                }
                p.text(Pos2::new(r.left() + 42.0, r.center().y), Align2::LEFT_CENTER, &label, ui_font(14.0), v.text_color());
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    m.acts.push(Act::Plugin(pid, ev));
                    m.acts.push(Act::Close);
                }
            }
        }
        PowerStyle::Row => {
            let n = acts.len() as f32;
            let mut x = (area.center().x - (n * (TILE + 6.0) - 6.0) / 2.0).round();
            // Under the tiles: what the pointer is on, or what's being asked.
            let mut caption: Option<(String, Color32)> = None;
            for &(pw, label, sure) in &acts {
                let r = Rect::from_min_size(Pos2::new(x, area.top()), Vec2::splat(TILE));
                x += TILE + 6.0;
                let (hot, asking) = click(ui, r, pw, label, sure);
                let fill = if asking { danger.gamma_multiply(0.22) } else { mix(v.panel_fill, v.text_color(), if hot { 0.14 } else { 0.06 }) };
                p.rect_filled(r, r_md(), fill);
                icon(&p, r.center(), 1.15, pw, if asking { danger } else { v.text_color() });
                if asking {
                    caption = Some((t!("power-ui-click-again-to", action = label), danger));
                } else if hot && caption.is_none() {
                    caption = Some((label.to_string(), v.text_color()));
                }
            }
            let (text, col) = caption.unwrap_or((name, v.weak_text_color()));
            p.text(Pos2::new(area.center().x, area.top() + TILE + CAPTION / 2.0 + 2.0), Align2::CENTER_CENTER, text, ui_font(12.5), col);
        }
        PowerStyle::Grid => {
            // Who's signed in, and how long the computer has been up.
            p.text(Pos2::new(area.left() + 4.0, area.top() + 10.0), Align2::LEFT_CENTER, name, ui_font(14.0), v.strong_text_color());
            let up = crate::sys::uptime();
            p.text(Pos2::new(area.right() - 4.0, area.top() + 10.0), Align2::RIGHT_CENTER, t!("power-ui-up-hours", hours = (up / 3600).to_string(), minutes = (up / 60 % 60).to_string()), ui_font(12.5), v.weak_text_color());
            let c = cols(acts.len());
            for (i, &(pw, label, sure)) in acts.iter().enumerate() {
                // A last row that isn't full sits in the middle.
                let (row, in_row) = (i / c, (acts.len() - i / c * c).min(c));
                let left = (area.center().x - (in_row as f32 * (BIG.x + GAP) - GAP) / 2.0).round();
                let r = Rect::from_min_size(Pos2::new(left + (i % c) as f32 * (BIG.x + GAP), area.top() + HEAD + row as f32 * (BIG.y + GAP)), BIG);
                let (hot, asking) = click(ui, r, pw, label, sure);
                let fill = if asking { danger.gamma_multiply(0.22) } else { mix(v.panel_fill, v.text_color(), if hot { 0.14 } else { 0.06 }) };
                p.rect_filled(r, r_lg(), fill);
                let col = if asking { danger } else { v.text_color() };
                icon(&p, Pos2::new(r.center().x, r.top() + 42.0), 2.1, pw, col);
                p.text(Pos2::new(r.center().x, r.bottom() - 22.0), Align2::CENTER_CENTER, if asking { t!("power-ui-click-again") } else { label }, ui_font(13.5), col);
            }
        }
    }
}

fn who(m: &Model) -> String {
    if m.extra.user.is_empty() { t!("power-ui-power").to_string() } else { m.extra.user.clone() }
}

/// An action's symbol around `c`, `k` times the panel's size, from Rivet's icons.
pub fn icon(p: &egui::Painter, c: Pos2, k: f32, pw: Power, col: Color32) {
    use rivet_look::icon::Icon;
    let i = match pw {
        Power::Lock => Icon::Lock,
        Power::Suspend => Icon::Suspend,
        Power::LogOut => Icon::LogOut,
        Power::Restart => Icon::Restart,
        Power::ShutDown => Icon::Power,
    };
    rivet_look::icon::paint_status(p, Rect::from_center_size(c, Vec2::splat(crate::glyph::SIZE * k)), i, col);
}
