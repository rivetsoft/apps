//! Aged Beige's bevels as a window's shapes go out, in a process of its own: the theme it
//! applies is remembered for the whole process, which would reach other tests' windows.

use eframe::egui::{self, Shape, epaint};
use rivet_look::beige::{NAVY, bevel_of, colors};

const STOCK: egui::Color32 = egui::Color32::from_rgb(0x35, 0x84, 0xe4);

fn frame(ctx: &egui::Context, add: impl FnOnce(&mut egui::Ui)) -> Vec<epaint::ClippedShape> {
    let mut add = Some(add);
    let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
        if let Some(a) = add.take() {
            a(ui);
        }
    });
    out.textures_delta.clear();
    out.shapes
}

fn count(shapes: &[epaint::ClippedShape], f: impl Fn(&Shape) -> bool + Copy) -> usize {
    fn walk(s: &Shape, f: &dyn Fn(&Shape) -> bool) -> usize {
        (f(s) as usize) + if let Shape::Vec(v) = s { v.iter().map(|x| walk(x, f)).sum() } else { 0 }
    }
    shapes.iter().map(|c| walk(&c.shape, &f)).sum()
}

#[test]
fn buttons_and_fields_come_out_bevelled_with_no_marked_edge_left() {
    let ctx = egui::Context::default();
    rivet_look::theme::apply(&ctx, &rivet_look::theme::Look { mode: rivet_look::theme::Mode::Light, accent: STOCK, palette: None, terminal: false, style: rivet_look::style::Style::Beige });
    let mut text = String::from("hello");
    let mut on = true;
    let draw = |ui: &mut egui::Ui| {
        let _ = ui.button("Open");
        ui.text_edit_singleline(&mut text);
        ui.checkbox(&mut on, "Hidden files");
    };
    frame(&ctx, |_| {});
    let shapes = frame(&ctx, draw);
    let marked = count(&shapes, |s| match s {
        Shape::Rect(r) => bevel_of(r.stroke).is_some(),
        Shape::Circle(c) => bevel_of(c.stroke).is_some(),
        _ => false,
    });
    assert_eq!(marked, 0, "every marked edge became a bevel");
    let c = colors(false, NAVY);
    let lit = count(&shapes, |s| matches!(s, Shape::Rect(r) if r.fill == c.highlight));
    assert!(lit >= 4, "the button, the field and the check box have their light edges ({lit})");
}

#[test]
fn a_field_sits_in_a_sunken_well() {
    let ctx = egui::Context::default();
    rivet_look::theme::apply(&ctx, &rivet_look::theme::Look { mode: rivet_look::theme::Mode::Light, accent: STOCK, palette: None, terminal: false, style: rivet_look::style::Style::Beige });
    let mut text = String::from("hello");
    frame(&ctx, |_| {});
    let shapes = frame(&ctx, |ui| {
        ui.text_edit_singleline(&mut text);
    });
    let c = colors(false, NAVY);
    let well = count(&shapes, |s| matches!(s, Shape::Rect(r) if r.fill == c.well));
    let dark = count(&shapes, |s| matches!(s, Shape::Rect(r) if r.fill == c.dark));
    assert!(well >= 1 && dark >= 2, "well {well}, dark edges {dark}");
}
