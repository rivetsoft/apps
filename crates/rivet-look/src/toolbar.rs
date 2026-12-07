//! The toolbar Rivet Files, Rivet Vice and Rivet Mail share: flat icon buttons with tooltips,
//! the raised location bar with its folder buttons, the menu button drawn as three bars, and the
//! editor that arranges a toolbar. Each app keeps its own actions; these are only how they look
//! and what a screen reader hears.

use eframe::egui::{self, Color32, Stroke, StrokeKind, Vec2};

use crate::a11y::Access;
use crate::palette::mix;
use crate::theme::{r_button, r_md, r_sm, selected_tile};
use crate::widgets::{arrow_button, trash_button};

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
    let fg = if selected && !flat {
        ui.visuals().selection.stroke.color
    } else if selected {
        ui.visuals().strong_text_color()
    } else {
        ui.visuals().text_color()
    };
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
    if crate::theme::retro() {
        // Retro: a solid bar, ink outline, hard shadow, the 4 px corner. Never the soft shadow.
        let stroke = plain.unwrap_or_else(|| Stroke::new(1.5, crate::theme::retro_frame(v)));
        let fill = match plain {
            Some(_) => v.extreme_bg_color,
            None => mix(v.window_fill, v.text_color(), 0.04),
        };
        return egui::Frame::NONE.fill(fill).stroke(stroke).shadow(egui::Shadow { offset: [4, 4], blur: 0, spread: 0, color: crate::theme::retro_ink(v) }).corner_radius(r_button()).inner_margin(egui::Margin::same(4));
    }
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

/// A choice named by what is chosen, with an arrow after it, that opens `menu` below it: which
/// of a few views a window shows. Flat like [`icon_button`]; `chevron` is the arrow's icon.
pub fn choice_button<R>(ui: &mut egui::Ui, label: &str, chevron: Option<&egui::TextureHandle>, tip: &str, menu: impl FnOnce(&mut egui::Ui) -> R) -> egui::Response {
    let fg = ui.visuals().text_color();
    let btn = match chevron {
        Some(t) => egui::Button::new((egui::RichText::new(label).color(fg), egui::Image::from_texture(t).fit_to_exact_size(Vec2::splat(12.0)).tint(fg))),
        None => egui::Button::new(format!("{label} ▾")),
    };
    let btn = btn.min_size(BUTTON).frame_when_inactive(false);
    let r = egui::containers::menu::MenuButton::from_button(btn).ui(ui, menu).0;
    r.tip(tip)
}

/// Which sides of a window's content meet a panel of the chrome surface (the toolbar is always
/// above it): a sidebar at the left or the right, a bar below.
#[derive(Clone, Copy, Debug, Default)]
pub struct Around {
    pub left: bool,
    pub right: bool,
    pub bottom: bool,
}

/// A window's content set into the surface its toolbar and sidebars make, as in Rivet Files and
/// Riveting: `.0` frames the central panel in the chrome's fill, `.1` the content on the lowest
/// surface, its corners rounded where it meets a panel or a bar. Retro sets the content on a
/// card with an outline and a hard shadow, clear of the window's edges so both show.
pub fn inset(v: &egui::Visuals, around: Around) -> (egui::Frame, egui::Frame) {
    let mut outer = egui::Frame::NONE.fill(v.panel_fill);
    let mut inner = egui::Frame::NONE.fill(v.extreme_bg_color);
    if crate::theme::retro() {
        outer = outer.inner_margin(egui::Margin { left: if around.left { 0 } else { 10 }, top: 0, right: 10, bottom: 10 });
        inner = inner.corner_radius(r_button()).stroke(v.window_stroke).shadow(egui::Shadow { offset: [5, 5], ..v.window_shadow });
        return (outer, inner);
    }
    let lg = crate::theme::r_lg();
    let side = if around.right { lg } else { 0 };
    let corner = egui::CornerRadius { nw: lg, ne: side, sw: if around.bottom { lg } else { 0 }, se: if around.bottom { side } else { 0 } };
    (outer, inner.corner_radius(corner))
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

/// Draws a toolbar's items in a row, where the flexible ones share the width the others leave
/// free equally. Items up to the first flexible one are drawn from the left, items after the
/// last one are drawn from the right edge, and those between follow the flexible ones. `width`
/// is how wide an item that isn't flexible is expected to be, with its spacing, and `slack` is
/// width kept back so that guess can't push the row past the edge. `item` draws one item and
/// is given the width a flexible one gets.
pub fn flex_row<T: Copy>(ui: &mut egui::Ui, layout: &[T], flex: impl Fn(T) -> bool, width: impl Fn(T) -> f32, slack: f32, mut item: impl FnMut(&mut egui::Ui, T, f32)) {
    let (Some(first), Some(last)) = (layout.iter().position(|t| flex(*t)), layout.iter().rposition(|t| flex(*t))) else {
        for t in layout {
            item(ui, *t, 0.0);
        }
        return;
    };
    for t in &layout[..first] {
        item(ui, *t, 0.0);
    }
    let rest = &layout[first..];
    let fixed: f32 = rest.iter().filter(|t| !flex(**t)).map(|t| width(*t)).sum();
    let n = rest.iter().filter(|t| flex(**t)).count() as f32;
    let each = ((ui.available_width() - fixed - slack) / n).max(0.0);
    for t in &layout[first..=last] {
        item(ui, *t, if flex(*t) { each } else { 0.0 });
    }
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        // Right to left: drawn in reverse so the saved order reads left to right.
        for t in layout[last + 1..].iter().rev() {
            item(ui, *t, 0.0);
        }
    });
}

/// The editor's icon for a flexible space: two bars with an arrow stretching between them.
pub fn paint_flexible_space(p: &egui::Painter, r: egui::Rect, color: Color32) {
    let (c, s) = (r.center(), Stroke::new(1.5, color));
    for x in [-7.5f32, 7.5] {
        p.line_segment([c + Vec2::new(x, -6.0), c + Vec2::new(x, 6.0)], s);
    }
    p.line_segment([c + Vec2::new(-4.5, 0.0), c + Vec2::new(4.5, 0.0)], s);
    for dir in [-1.0f32, 1.0] {
        let tip = c + Vec2::new(4.5 * dir, 0.0);
        p.line_segment([tip, tip + Vec2::new(-3.0 * dir, -3.0)], s);
        p.line_segment([tip, tip + Vec2::new(-3.0 * dir, 3.0)], s);
    }
}

/// Something an app lets people place on its toolbar.
pub trait Item: Copy + PartialEq {
    /// Its name in the toolbar editor.
    fn label(self) -> &'static str;
    /// The item the toolbar is built around (Rivet Files' location bar): its row is tinted and
    /// its name bold in the editor.
    fn anchor(self) -> bool;
    /// Can be moved but not removed.
    fn fixed(self) -> bool;
    /// Can be on the toolbar more than once (a gap, a flexible space).
    fn repeats(self) -> bool;
}

/// The toolbar editor Rivet Files has in Preferences: [`editor_rows`], then [`editor_buttons`].
/// Returns whether `layout` changed.
pub fn editor<T: Item>(ui: &mut egui::Ui, layout: &mut Vec<T>, all: &[T], default: &[T], icon: impl FnMut(&egui::Ui, egui::Rect, T)) -> bool {
    let changed = editor_rows(ui, layout, icon);
    ui.add_space(6.0);
    editor_buttons(ui, layout, all, default) || changed
}

/// The editor's rows, one per item with its icon, name, move up and down and remove. `icon`
/// draws an item's icon in the 18-point square it is given. A window can scroll these and keep
/// [`editor_buttons`] below them in view. Returns whether `layout` changed.
pub fn editor_rows<T: Item>(ui: &mut egui::Ui, layout: &mut Vec<T>, mut icon: impl FnMut(&egui::Ui, egui::Rect, T)) -> bool {
    let mut changed = false;
    ui.add_space(2.0);
    let mut op: Option<(usize, i32)> = None; // (index, -1 up / +1 down / 0 remove)
    let n = layout.len();
    for (i, item) in layout.clone().into_iter().enumerate() {
        let anchor = item.anchor();
        let row_fill = if anchor { ui.visuals().selection.bg_fill.gamma_multiply(0.18) } else { Color32::TRANSPARENT };
        egui::Frame::NONE.fill(row_fill).corner_radius(r_sm()).inner_margin(egui::Margin::symmetric(6, 2)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.set_width(ui.available_width());
                let (r, _) = ui.allocate_exact_size(Vec2::splat(18.0), egui::Sense::hover());
                icon(ui, r, item);
                let label = if anchor { egui::RichText::new(item.label()).strong() } else { egui::RichText::new(item.label()) };
                ui.label(label);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    // A fixed-width slot keeps the arrows lined up in every row.
                    ui.allocate_ui_with_layout(Vec2::new(28.0, 22.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.set_min_width(28.0);
                        if !item.fixed() && trash_button(ui).on_hover_text("Remove from the toolbar").clicked() {
                            op = Some((i, 0));
                        }
                    });
                    if arrow_button(ui, false, i + 1 < n).on_hover_text("Move down").clicked() {
                        op = Some((i, 1));
                    }
                    if arrow_button(ui, true, i > 0).on_hover_text("Move up").clicked() {
                        op = Some((i, -1));
                    }
                });
            });
        });
    }
    if let Some((i, d)) = op {
        match d {
            0 => {
                layout.remove(i);
            }
            -1 => layout.swap(i, i - 1),
            _ => layout.swap(i, i + 1),
        }
        changed = true;
    }
    changed
}

/// The editor's buttons: a choice of the items not on the toolbar, and a reset. Returns whether
/// `layout` changed.
pub fn editor_buttons<T: Item>(ui: &mut egui::Ui, layout: &mut Vec<T>, all: &[T], default: &[T]) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        let missing: Vec<T> = all.iter().copied().filter(|t| t.repeats() || (!t.fixed() && !layout.contains(t))).collect();
        egui::ComboBox::from_id_salt("toolbar-add").selected_text("Add a button…").width(200.0).show_ui(ui, |ui| {
            for t in missing {
                if ui.selectable_label(false, t.label()).clicked() {
                    layout.push(t);
                    changed = true;
                }
            }
        });
        if ui.button("Reset to Default").clicked() {
            *layout = default.to_vec();
            changed = true;
        }
    });
    changed
}
