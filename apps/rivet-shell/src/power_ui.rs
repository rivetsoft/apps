//! The power menu, in the style chosen for the Power item: a dialog in the middle of the screen
//! (Dialog, drawn by `power_dialog`), a list (Menu), or a row of symbols under the item (Row).
//! Lock and suspend happen at once; the rest ask first, unless that's turned off.
//!
//! What the menu holds is here for anything else that offers the same actions (the app menu, a
//! start menu): [`shown`] is the list for this person and system, and [`choose`] is what picking
//! one does.

use rivet_i18n::t;
use rivet_look::a11y::{Access, Role};
use eframe::egui::{self, Align2, Color32, Pos2, Rect, Sense, Vec2};
use rivet_look::palette::mix;
use rivet_look::theme::r_md;

use crate::config::{PowerStyle, Settings};
use crate::sys::Power;
use crate::ui::{Act, Model, Popup, PopupKind, hover_fill, ui_font};

/// One thing the power menu does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Action {
    pub power: Power,
    /// Its name in the settings file.
    pub key: &'static str,
    pub label: &'static str,
    /// What it does, in a line.
    pub hint: &'static str,
    /// Whether it asks first: it closes the person's apps.
    pub asks: bool,
}

pub fn actions() -> [Action; 5] {
    let a = |power, key, label, hint, asks| Action { power, key, label, hint, asks };
    [
        a(Power::Lock, "lock", t!("power-ui-lock"), t!("power-ui-lock-hint"), false),
        a(Power::Suspend, "suspend", t!("power-ui-suspend"), t!("power-ui-suspend-hint"), false),
        a(Power::LogOut, "logout", t!("power-ui-log-out"), t!("power-ui-log-out-hint"), true),
        a(Power::Restart, "restart", t!("power-ui-restart"), t!("power-ui-restart-hint"), true),
        a(Power::ShutDown, "shutdown", t!("power-ui-shut-down"), t!("power-ui-shut-down-hint"), true),
    ]
}

/// What choosing an action does: it happens at once, or the power menu opens asking about it
/// (on `output`), as Ask before leaving says.
pub fn choose(power: Power, s: &Settings, output: &str) -> Act {
    let asks = actions().iter().any(|a| a.power == power && a.asks);
    if asks && s.power_confirm { Act::Open(Popup::at(PopupKind::power(Some(power)), f32::NAN, output)) } else { Act::Power(power) }
}

const PAD: f32 = 14.0;
const ROW_H: f32 = 38.0;
const TILE: f32 = 46.0;
const CAPTION: f32 = 24.0;

/// The actions this system offers (crate::sys::offers).
pub fn offered(s: &Settings) -> Vec<Action> {
    actions().into_iter().filter(|a| crate::sys::offers(a.power, s)).collect()
}

/// The actions that show (all that are offered, should every one be hidden).
pub fn shown(s: &Settings) -> Vec<Action> {
    let offered = offered(s);
    let all = |hide: &[String]| offered.iter().filter(|a| !hide.iter().any(|h| h == a.key)).copied().collect::<Vec<_>>();
    let v = all(&s.power_hide);
    if v.is_empty() { all(&[]) } else { v }
}

/// Whether the menu is the dialog in the middle of the screen, over a dim.
pub fn centred(s: &Settings) -> bool {
    s.power_style == PowerStyle::Dialog
}

/// Plugins' entries in the power menu (its List style).
fn slots(m: &crate::ui::Model) -> Vec<(String, String, crate::plugins::Event)> {
    if m.s.power_style == PowerStyle::Menu { crate::plugins::slots_in(&m.extra.plugins, "power", &[]) } else { Vec::new() }
}

/// The card's size on a screen of `full`.
pub fn size(s: &Settings, m: &crate::ui::Model, full: Rect, ctx: &egui::Context) -> Vec2 {
    let n = shown(s).len();
    match s.power_style {
        PowerStyle::Menu => Vec2::new(240.0, (n + slots(m).len()) as f32 * (ROW_H + 4.0) - 4.0 + PAD * 2.0 + if slots(m).is_empty() { 0.0 } else { 9.0 }),
        PowerStyle::Row => Vec2::new(row_w(n) + PAD * 2.0, TILE + CAPTION + PAD * 2.0 - 4.0),
        PowerStyle::Dialog => crate::power_dialog::size(ctx, full, n),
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
    let (style, ask, name) = (m.s.power_style, m.s.power_confirm, who(m.extra));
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
            for (i, &Action { power: pw, label, asks: sure, .. }) in acts.iter().enumerate() {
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
            for &Action { power: pw, label, asks: sure, .. } in &acts {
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
        // The dialog draws itself (power_dialog::show).
        PowerStyle::Dialog => {}
    }
}

/// Who is signed in, for a heading; "Power" when that isn't known.
pub fn who(extra: &crate::ui::Extra) -> String {
    if extra.user.is_empty() { t!("power-ui-power").to_string() } else { extra.user.clone() }
}

/// An action's symbol around `c`, `k` times the panel's size, from Rivet's icons.
pub fn icon(p: &egui::Painter, c: Pos2, k: f32, pw: Power, col: Color32) {
    rivet_look::icon::paint_status(p, Rect::from_center_size(c, Vec2::splat(crate::glyph::SIZE * k)), symbol(pw), col);
}

/// An action's symbol among Rivet's icons.
pub fn symbol(pw: Power) -> rivet_look::icon::Icon {
    use rivet_look::icon::Icon;
    match pw {
        Power::Lock => Icon::Lock,
        Power::Suspend => Icon::Suspend,
        Power::LogOut => Icon::LogOut,
        Power::Restart => Icon::Restart,
        Power::ShutDown => Icon::Power,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choosing_asks_only_about_what_closes_apps() {
        let mut s = Settings::default();
        assert!(s.power_confirm);
        for p in [Power::LogOut, Power::Restart, Power::ShutDown] {
            assert!(matches!(choose(p, &s, ""), Act::Open(Popup { kind: PopupKind::Power { confirm: Some(q), .. }, .. }) if q == p), "{p:?}");
        }
        for p in [Power::Lock, Power::Suspend] {
            assert_eq!(choose(p, &s, ""), Act::Power(p));
        }
        // Ask before leaving turned off: everything happens at once.
        s.power_confirm = false;
        assert_eq!(choose(Power::ShutDown, &s, ""), Act::Power(Power::ShutDown));
    }

    #[test]
    fn hidden_actions_stay_out_but_never_all_of_them() {
        let mut s = Settings { power_hide: vec!["suspend".into(), "logout".into()], ..Settings::default() };
        assert_eq!(shown(&s).iter().map(|a| a.key).collect::<Vec<_>>(), offered(&s).iter().map(|a| a.key).filter(|k| *k != "suspend" && *k != "logout").collect::<Vec<_>>());
        s.power_hide = actions().iter().map(|a| a.key.to_string()).collect();
        assert_eq!(shown(&s), offered(&s));
    }

    #[test]
    fn the_old_grid_is_the_dialog() {
        assert_eq!(PowerStyle::from("grid"), PowerStyle::Dialog);
        assert_eq!(PowerStyle::from("dialog"), PowerStyle::Dialog);
        assert_eq!(PowerStyle::from("menu"), PowerStyle::Menu);
        assert_eq!(PowerStyle::from("row"), PowerStyle::Row);
        assert!(centred(&Settings::default()));
    }
}
