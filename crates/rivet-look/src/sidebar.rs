//! A window's sidebar and its rows, as in Rivet Files, Notes, Calendar and Recap: small-capital
//! headings (tags in Retro), rows with an icon, a label and a count, the chosen one on the
//! selected tile, and the empty state a page shows before it has anything in it.

use eframe::egui::{self, Pos2, Rect, Sense, Vec2};

use crate::a11y::{Access, Role};
use crate::fonts::ui_font;
use crate::theme::{paint_selected, r_button, r_md};

/// A navigation sidebar's width: places, folders, accounts, pages.
pub const NAV_WIDTH: f32 = 220.0;
/// A sidebar's width when it holds a tree or two-line rows: a file tree, notes, conversations.
pub const TREE_WIDTH: f32 = 260.0;
/// A sidebar row's height.
pub const ROW: f32 = 32.0;

/// The frame for a sidebar panel on the chrome's fill, as `toolbar::inset` expects beside it.
pub fn frame(v: &egui::Visuals) -> egui::Frame {
    egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin { left: 10, right: 10, top: 6, bottom: 8 })
}

/// A group's heading: small capitals, or a tag in the Retro style.
pub fn heading(ui: &mut egui::Ui, text: &str) {
    if crate::style::retro(ui.ctx()) {
        let i = text.bytes().map(usize::from).sum::<usize>();
        crate::ink::tag_heading(ui, text, 12.0, crate::style::drawn(ui.ctx()).bold(i), i);
    } else {
        ui.add_space(4.0);
        let weak = ui.visuals().weak_text_color().gamma_multiply(0.85);
        ui.label(egui::RichText::new(text.to_uppercase()).font(ui_font(10.5)).color(weak));
    }
    ui.add_space(2.0);
}

/// One row: an icon (tinted like the text), the label, and `count` at the right when it isn't
/// empty. Click it to choose it; the app keeps which one is chosen.
pub fn row(ui: &mut egui::Ui, icon: Option<&egui::TextureHandle>, label: &str, count: &str, selected: bool) -> egui::Response {
    let v = ui.visuals().clone();
    let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW), Sense::click());
    let resp = resp.role(Role::Button, label).selected(selected);
    let radius = if crate::theme::retro() { r_button() } else { r_md() };
    let text = if selected {
        paint_selected(ui.painter(), r, radius, &v, v.panel_fill, true)
    } else {
        if resp.hovered() {
            ui.painter().rect_filled(r, radius, crate::list::hover_fill(&v, v.panel_fill));
        }
        v.text_color()
    };
    let mut x = r.left() + 12.0;
    if let Some(t) = icon {
        let ir = Rect::from_center_size(Pos2::new(x + 8.0, r.center().y), Vec2::splat(16.0));
        crate::icon::paint_tone(ui.painter(), t.id(), ir, text, selected);
        ui.painter().image(t.id(), ir, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), text);
        x += 26.0;
    }
    let weak = if selected { text.gamma_multiply(0.8) } else { v.weak_text_color() };
    let mut right = r.right() - 10.0;
    if !count.is_empty() {
        let g = ui.painter().layout_no_wrap(count.to_string(), ui_font(12.0), weak);
        right -= g.size().x;
        ui.painter().galley(Pos2::new(right, r.center().y - g.size().y / 2.0), g, weak);
        right -= 8.0;
    }
    let mut job = egui::text::LayoutJob::simple_singleline(label.to_string(), ui_font(14.0), text);
    job.wrap = egui::text::TextWrapping::truncate_at_width((right - x).max(10.0));
    let g = ui.painter().layout_job(job);
    ui.painter().galley(Pos2::new(x, r.center().y - g.size().y / 2.0), g, text);
    resp
}

/// What a page shows while it has nothing in it: a title saying what will appear here, and one
/// line with the action that fills it (empty: none). Centered in the space left.
pub fn empty(ui: &mut egui::Ui, title: &str, action: &str) {
    ui.add_space(ui.available_height() * 0.3);
    ui.vertical_centered(|ui| {
        ui.label(egui::RichText::new(title).font(ui_font(18.0)).color(ui.visuals().strong_text_color()));
        if !action.is_empty() {
            ui.add_space(6.0);
            ui.label(egui::RichText::new(action).color(ui.visuals().weak_text_color()));
        }
    });
}
