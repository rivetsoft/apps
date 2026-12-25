//! The toolbar every app with one shares: the bar itself at one height ([`panel`], [`HEIGHT`]),
//! flat icon buttons with tooltips that show an icon or one of Rivet's [`Glyph`]s, the raised
//! location bar with its folder buttons, the menu button drawn as three bars, and the editor that
//! arranges a toolbar. Each app keeps its own actions; these are only how they look and what a
//! screen reader hears.

use eframe::egui::{self, Color32, Stroke, StrokeKind, Vec2};

use crate::a11y::Access;
use crate::glyphs::{self, Glyph};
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

/// How tall a window's toolbar is, its padding included, in every app: a row of [`BUTTON`]s with
/// [`frame`]'s padding above and below.
pub const HEIGHT: f32 = 50.0;

/// The frame of a toolbar panel.
pub fn frame(fill: Color32) -> egui::Frame {
    egui::Frame::NONE.fill(fill).inner_margin(egui::Margin::symmetric(SIDE_PAD, 9))
}

/// A window's toolbar: a panel along the top in `fill` (the chrome's), [`HEIGHT`] tall
/// whatever is on it, with no line under it. Show it before the sidebars and the content:
/// `toolbar::panel("notes-toolbar", fill).show(ui, |ui| ...)`.
pub fn panel(id: impl egui::AsIdSalt, fill: Color32) -> egui::Panel {
    egui::Panel::top(id).show_separator_line(false).resizable(false).exact_size(HEIGHT).frame(frame(fill))
}

/// What a toolbar button shows: an icon from the icon theme or Rivet's own, one of Rivet's
/// painted [`Glyph`]s, or nothing (its fallback text). An `Option<&TextureHandle>` and a
/// `Glyph` both turn into one, so `icon_button(ui, tex.as_ref(), …)` and
/// `icon_button(ui, Glyph::Find, …)` both work.
#[derive(Clone, Copy)]
pub enum Icon<'a> {
    None,
    Texture(&'a egui::TextureHandle),
    Glyph(Glyph),
}

impl<'a> From<Option<&'a egui::TextureHandle>> for Icon<'a> {
    fn from(t: Option<&'a egui::TextureHandle>) -> Self {
        t.map_or(Icon::None, Icon::Texture)
    }
}

impl<'a> From<&'a egui::TextureHandle> for Icon<'a> {
    fn from(t: &'a egui::TextureHandle) -> Self {
        Icon::Texture(t)
    }
}

impl From<Glyph> for Icon<'_> {
    fn from(g: Glyph) -> Self {
        Icon::Glyph(g)
    }
}

/// The button for `icon`: an empty one for a texture or a glyph (painted over by
/// [`paint_glyph`]) for a glyph, a text one otherwise.
fn icon_widget<'a>(icon: Icon<'a>, fallback: &str) -> egui::Button<'a> {
    match icon {
        Icon::Texture(_) | Icon::Glyph(_) => egui::Button::new(""),
        Icon::None => egui::Button::new(fallback.to_string()),
    }
}

/// Paint a button's symbol in the middle of its rect, faded when it can't be pressed: a glyph, or
/// a texture over its second tone when it's one of Rivet's icons.
fn paint_glyph(ui: &egui::Ui, icon: Icon, r: egui::Rect, fg: Color32, enabled: bool, active: bool) {
    let fg = if enabled { fg } else { fg.gamma_multiply(ui.visuals().disabled_alpha()) };
    let at = egui::Rect::from_center_size(r.center(), Vec2::splat(glyphs::SIZE));
    match icon {
        Icon::Glyph(g) => glyphs::paint_active(ui.painter(), at, g, fg, active),
        Icon::Texture(t) => {
            crate::icon::paint_tone(ui.painter(), t.id(), at, fg, active);
            crate::theme::paint_tex(ui.painter(), t, at, fg);
        }
        Icon::None => {}
    }
}

/// An icon button with a tooltip, which is also its name for a screen reader. `icon` is a
/// 16-pixel icon from the icon theme or Rivet's own, tinted with the text color, or one of
/// Rivet's painted [`Glyph`]s; without either `fallback` is shown as text. Flat buttons have
/// no frame until the pointer is over them, and `selected` (a view that is on, a panel that is
/// shown) draws the selected tile under it.
#[allow(clippy::too_many_arguments)]
pub fn icon_button<'a>(ui: &mut egui::Ui, icon: impl Into<Icon<'a>>, fallback: &str, tip: &str, enabled: bool, selected: bool, flat: bool, size: Vec2) -> egui::Response {
    let icon = icon.into();
    // Active buttons get the same look as a selected file; the icon keeps the normal text color.
    let fg = if selected && !flat {
        ui.visuals().selection.stroke.color
    } else if selected {
        crate::theme::selected_text(ui.visuals(), ui.visuals().strong_text_color())
    } else {
        ui.visuals().text_color()
    };
    let btn = icon_widget(icon, fallback);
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
    paint_glyph(ui, icon, resp.rect, fg, enabled, selected);
    // A screen reader hears "pressed" on the view or panel that is on, and a plain button
    // otherwise: Back and Reload are never toggles, and a flat button's tile is its only mark.
    ui.ctx().accesskit_node_builder(resp.id, |n| {
        if selected {
            n.set_toggled(egui::accesskit::Toggled::True);
        } else {
            n.clear_toggled();
        }
    });
    resp.tip(tip)
}

/// The location bar's raised surface: a lighter fill and a soft shadow, with even padding so
/// the pills inside (`r_sm`) nest in its corners (`r_md`). `plain` draws a flat box with
/// that edge instead (Rivet Files' terminal mode).
pub fn location_frame(v: &egui::Visuals, plain: Option<Stroke>) -> egui::Frame {
    if crate::theme::beige_drawn() {
        // Aged Beige: a field sunk into the face.
        let c = crate::beige::of(v);
        return egui::Frame::NONE.fill(c.well).stroke(crate::beige::stroke(crate::beige::Bevel::Sunken, &c)).inner_margin(egui::Margin::same(3));
    }
    if crate::theme::retro() {
        // Retro: a solid bar, ink outline, hard shadow, the 4 px corner. Never the soft shadow.
        let stroke = plain.unwrap_or_else(|| Stroke::new(1.5, crate::theme::retro_frame(v)));
        let fill = match plain {
            Some(_) => v.extreme_bg_color,
            None => mix(v.window_fill, v.text_color(), 0.04),
        };
        return crate::ink::retro_frame(egui::Frame::NONE.fill(fill), v).stroke(stroke).inner_margin(egui::Margin::same(4));
    }
    if crate::theme::glass_drawn() && plain.is_none() {
        // Glass: a well in the surface, not a solid bar on it.
        let w = crate::glass::well(v);
        return egui::Frame::NONE.fill(w.fill).stroke(w.edge).corner_radius(r_md()).inner_margin(egui::Margin::same(4));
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
/// thing), named by its tooltip like [`icon_button`], and showing an icon or a glyph as it does.
pub fn icon_menu_button<'a, R>(ui: &mut egui::Ui, icon: impl Into<Icon<'a>>, fallback: &str, tip: &str, enabled: bool, menu: impl FnOnce(&mut egui::Ui) -> R) -> egui::Response {
    let icon = icon.into();
    let fg = if enabled { ui.visuals().text_color() } else { ui.visuals().weak_text_color() };
    let btn = icon_widget(icon, fallback).min_size(BUTTON).frame_when_inactive(false);
    let r = ui.add_enabled_ui(enabled, |ui| egui::containers::menu::MenuButton::from_button(btn).ui(ui, menu).0).inner;
    paint_glyph(ui, icon, r.rect, fg, true, false);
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
    if crate::theme::beige_drawn() {
        // Aged Beige: the content in a well sunk into the face, a little clear of its edges.
        let c = crate::beige::of(v);
        outer = outer.inner_margin(egui::Margin { left: if around.left { 0 } else { 4 }, top: 0, right: 4, bottom: if around.bottom { 0 } else { 4 } });
        return (outer, inner.stroke(crate::beige::stroke(crate::beige::Bevel::Sunken, &c)));
    }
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

/// The menu button: three bars ([`Glyph::Menu`]), the same in every icon theme, opening `menu`
/// below it. It is a [`BUTTON`] like the rest of the toolbar, and sits at its right end.
pub fn menu_button<R>(ui: &mut egui::Ui, tip: &str, menu: impl FnOnce(&mut egui::Ui) -> R) -> egui::Response {
    icon_menu_button(ui, Glyph::Menu, "", tip, true, menu)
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
                        if !item.fixed() && trash_button(ui).on_hover_text(rivet_i18n::t!("toolbar-remove")).clicked() {
                            op = Some((i, 0));
                        }
                    });
                    if arrow_button(ui, false, i + 1 < n).on_hover_text(rivet_i18n::t!("move-down")).clicked() {
                        op = Some((i, 1));
                    }
                    if arrow_button(ui, true, i > 0).on_hover_text(rivet_i18n::t!("move-up")).clicked() {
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
        if ui.button(rivet_i18n::t!("toolbar-reset")).clicked() {
            *layout = default.to_vec();
            changed = true;
        }
    });
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs one frame with a toolbar of `row` and gives the toolbar's rect.
    fn bar(row: impl Fn(&mut egui::Ui)) -> egui::Rect {
        let ctx = egui::Context::default();
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(800.0, 600.0))), ..Default::default() };
        let mut rect = egui::Rect::NOTHING;
        let mut full = ctx.run_ui(input, |ui| {
            rect = panel("test-toolbar", Color32::DARK_GRAY).show(ui, |ui| ui.horizontal(|ui| row(ui))).response.rect;
        });
        full.textures_delta.clear();
        rect
    }

    #[test]
    fn a_toolbar_is_one_height_whatever_is_on_it() {
        let buttons = bar(|ui| {
            icon_button(ui, Glyph::Back, "", "Back", true, false, true, BUTTON);
            icon_button(ui, Glyph::Find, "", "Find", false, true, true, BUTTON);
            menu_button(ui, "Menu", |ui| ui.label("Preferences"));
        });
        let small = bar(|ui| {
            icon_button(ui, Glyph::Close, "", "Close", true, false, true, SMALL_BUTTON);
        });
        let text = bar(|ui| {
            icon_button(ui, None, "Open", "Open a file", true, false, false, BUTTON);
        });
        for r in [buttons, small, text] {
            assert_eq!(r.height(), HEIGHT, "{r:?}");
        }
        assert_eq!(BUTTON.y + 2.0 * 9.0, HEIGHT);
    }

    #[test]
    fn a_glyph_button_paints_its_glyph() {
        let ctx = egui::Context::default();
        let mut out = ctx.run_ui(Default::default(), |ui| {
            icon_button(ui, Glyph::Play, "", "Play", true, false, true, BUTTON);
        });
        out.textures_delta.clear();
        // Its background and the triangle, at least.
        assert!(!out.shapes.is_empty());
        let tex = ctx.load_texture("t", egui::ColorImage::new([16, 16], vec![Color32::WHITE; 256]), Default::default());
        assert!(matches!(Icon::from(Some(&tex)), Icon::Texture(_)));
        assert!(matches!(Icon::from(None::<&egui::TextureHandle>), Icon::None));
        assert!(matches!(Icon::from(Glyph::Find), Icon::Glyph(Glyph::Find)));
    }
}
