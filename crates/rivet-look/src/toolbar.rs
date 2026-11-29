//! The toolbar Rivet Files and Rivet Vice share: flat icon buttons with tooltips, the raised
//! location bar with its folder buttons, and the menu button drawn as three bars. Each app
//! keeps its own actions; these are only how they look and what a screen reader hears.

use eframe::egui::{self, Color32, Stroke, StrokeKind, Vec2};

use crate::a11y::Access;
use crate::palette::mix;
use crate::theme::{r_md, r_sm, selected_tile};

/// Left and right padding of a toolbar; a status bar under it uses the same so the two line up.
pub const SIDE_PAD: i8 = 12;
/// A toolbar button.
pub const BUTTON: Vec2 = Vec2::new(34.0, 32.0);
/// A smaller one, for a status bar or a panel's header.
pub const SMALL_BUTTON: Vec2 = Vec2::new(30.0, 28.0);
/// The gap that splits the buttons into groups.
pub const GROUP_GAP: f32 = 7.0;
/// Between two buttons in a group.
pub const SPACING: f32 = 5.0;

/// The frame of a toolbar panel.
pub fn frame(fill: Color32) -> egui::Frame {
    egui::Frame::NONE.fill(fill).inner_margin(egui::Margin::symmetric(SIDE_PAD, 9))
}

/// An icon button with a tooltip, which is also its name for a screen reader. `icon` is a
/// 16-pixel icon from the icon theme or Rivet's own, tinted with the text color; without one
/// `fallback` is shown as text. Flat buttons have no frame until the pointer is over them, and
/// `selected` (a view that is on, a panel that is shown) draws the selected tile under it.
#[allow(clippy::too_many_arguments)]
pub fn icon_button(ui: &mut egui::Ui, icon: Option<&egui::TextureHandle>, fallback: &str, tip: &str, enabled: bool, selected: bool, flat: bool, size: Vec2) -> egui::Response {
    // Active buttons get the same look as a selected file; the icon keeps the normal text color.
    let fg = if selected && !flat { ui.visuals().selection.stroke.color } else if selected { ui.visuals().strong_text_color() } else { ui.visuals().text_color() };
    let btn = match icon {
        Some(t) => egui::Button::image(egui::Image::from_texture(t).fit_to_exact_size(Vec2::splat(16.0)).tint(fg)),
        None => egui::Button::new(fallback),
    };
    // A slot underneath the button for the selected tile.
    let under = ui.painter().add(egui::Shape::Noop);
    let btn = btn.selected(selected && !flat).min_size(size).frame_when_inactive(!flat || (selected && !flat));
    let resp = ui.add_enabled(enabled, btn);
    if selected && flat {
        let v = ui.visuals();
        let (fill, stroke) = selected_tile(v, v.panel_fill);
        let r = resp.rect;
        ui.painter().set(under, egui::Shape::Vec(vec![egui::Shape::rect_filled(r, r_sm(), fill), egui::Shape::rect_stroke(r, r_sm(), stroke, StrokeKind::Inside)]));
    }
    resp.tip(tip)
}

/// The location bar's raised surface: a lighter fill and a soft shadow, with even padding so
/// the pills inside (`r_sm`) nest in its corners (`r_md`). `plain` draws a flat box with
/// that edge instead (Rivet Files' terminal mode).
pub fn location_frame(v: &egui::Visuals, plain: Option<Stroke>) -> egui::Frame {
    let (fill, shadow, stroke) = match plain {
        Some(stroke) => (v.extreme_bg_color, egui::Shadow::NONE, stroke),
        None => (mix(v.window_fill, v.text_color(), 0.04), egui::Shadow { offset: [0, 1], blur: 6, spread: 0, color: Color32::from_black_alpha(if v.dark_mode { 90 } else { 40 }) }, Stroke::NONE),
    };
    egui::Frame::NONE.fill(fill).shadow(shadow).stroke(stroke).corner_radius(r_md()).inner_margin(egui::Margin::same(4))
}

/// One folder button in the location bar, with an optional icon before it. The last one, where
/// you are, is drawn selected and bold.
pub fn crumb(ui: &mut egui::Ui, icon: Option<&egui::TextureHandle>, label: &str, current: bool) -> egui::Response {
    let fg = if current { ui.visuals().selection.stroke.color } else { ui.visuals().text_color() };
    let text = if current { egui::RichText::new(label).strong().color(fg) } else { egui::RichText::new(label) };
    let btn = match icon {
        Some(t) => egui::Button::image_and_text(egui::Image::from_texture(t).fit_to_exact_size(Vec2::splat(16.0)).tint(fg), text),
        None => egui::Button::new(text),
    };
    ui.add(btn.selected(current).frame_when_inactive(current).min_size(Vec2::new(0.0, 24.0)))
}

/// An icon button that opens `menu` below it (a choice of views, a choice of ways to do one
/// thing), named by its tooltip like [`icon_button`].
pub fn icon_menu_button<R>(ui: &mut egui::Ui, icon: Option<&egui::TextureHandle>, fallback: &str, tip: &str, enabled: bool, menu: impl FnOnce(&mut egui::Ui) -> R) -> egui::Response {
    let fg = if enabled { ui.visuals().text_color() } else { ui.visuals().weak_text_color() };
    let btn = match icon {
        Some(t) => egui::Button::image(egui::Image::from_texture(t).fit_to_exact_size(Vec2::splat(16.0)).tint(fg)),
        None => egui::Button::new(fallback),
    };
    let btn = btn.min_size(BUTTON).frame_when_inactive(false);
    let r = ui.add_enabled_ui(enabled, |ui| egui::containers::menu::MenuButton::from_button(btn).ui(ui, menu).0).inner;
    r.tip(tip)
}

/// The menu button: three bars, the same in every icon theme, opening `menu` below it.
pub fn menu_button<R>(ui: &mut egui::Ui, tip: &str, menu: impl FnOnce(&mut egui::Ui) -> R) -> egui::Response {
    let fg = ui.visuals().text_color();
    let btn = egui::Button::new("").min_size(BUTTON).frame_when_inactive(false);
    let r = egui::containers::menu::MenuButton::from_button(btn).ui(ui, menu);
    let c = r.0.rect.center();
    for dy in [-4.5f32, 0.0, 4.5] {
        ui.painter().line_segment([c + Vec2::new(-6.5, dy), c + Vec2::new(6.5, dy)], Stroke::new(1.8, fg));
    }
    r.0.tip(tip)
}
