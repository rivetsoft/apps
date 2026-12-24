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
fn buttons_and_fields_come_out_beveled_with_no_marked_edge_left() {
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

/// What sits on a selected row reads on it: Aged Beige's tile is the accent itself, so its text
/// and secondary text are the selection's own, at WCAG AA (4.5 to 1), light and dark, with the
/// style's own accent and with ones a person picked.
#[test]
fn text_on_a_selection_reads_at_aa() {
    use rivet_look::theme::{Look, Mode, apply, contrast, selected_text, selected_tile, selected_weak};
    let picked = [STOCK, egui::Color32::from_rgb(0xe6, 0x61, 0x00), egui::Color32::from_rgb(0x26, 0xa2, 0x69), egui::Color32::from_rgb(0xf6, 0xd3, 0x2d), egui::Color32::from_rgb(0x91, 0x41, 0xac)];
    for mode in [Mode::Light, Mode::Dark] {
        for accent in picked {
            let ctx = egui::Context::default();
            apply(&ctx, &Look { mode, accent, palette: None, terminal: false, style: rivet_look::style::Style::Beige });
            let v = ctx.global_style().visuals.clone();
            for bg in [v.panel_fill, v.window_fill, v.extreme_bg_color] {
                let (tile, _) = selected_tile(&v, bg);
                let text = selected_text(&v, v.strong_text_color());
                let weak = selected_weak(&v, v.weak_text_color());
                assert!(contrast(text, tile) >= 4.5, "{mode:?} {accent:?}: text {text:?} on {tile:?} is {:.2}", contrast(text, tile));
                assert!(contrast(weak, tile) >= 4.5, "{mode:?} {accent:?}: weak {weak:?} on {tile:?} is {:.2}", contrast(weak, tile));
                let ink = rivet_look::list::paint(&ctx.layer_painter(egui::LayerId::background()), egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(10.0, 10.0)), &v, bg, true, false, None);
                assert_eq!((ink.text, ink.weak), (text, weak), "a list row's text is the selection's");
            }
        }
    }
}
