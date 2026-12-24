//! Aged Beige's turn of what is drawn on the accent (`beige::onto_accent`) never reaches the
//! other styles, in a process of its own since the theme applied is remembered process-wide.

use eframe::egui::{self, Shape};

#[test]
fn modern_retro_and_glass_keep_the_colors_they_were_given() {
    use rivet_look::theme::{Look, Mode, apply};
    for style in [rivet_look::style::Style::Modern, rivet_look::style::Style::Retro, rivet_look::style::Style::Glass] {
        for mode in [Mode::Light, Mode::Dark] {
            let ctx = egui::Context::default();
            apply(&ctx, &Look { mode, accent: egui::Color32::from_rgb(0x35, 0x84, 0xe4), palette: None, terminal: false, style });
            let v = ctx.global_style().visuals.clone();
            let draw = |ctx: &egui::Context| {
                let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                    let p = ui.painter();
                    p.rect_filled(egui::Rect::from_min_size(egui::pos2(10.0, 10.0), egui::vec2(200.0, 24.0)), 0.0, v.selection.bg_fill);
                    p.text(egui::pos2(20.0, 16.0), egui::Align2::LEFT_TOP, "Chosen", egui::FontId::proportional(13.0), v.text_color());
                });
                out.textures_delta.clear();
                out.shapes
            };
            draw(&ctx);
            let shapes = draw(&ctx);
            fn texts(s: &Shape, out: &mut Vec<Option<egui::Color32>>) {
                match s {
                    Shape::Vec(v) => v.iter().for_each(|x| texts(x, out)),
                    Shape::Text(t) => out.push(t.override_text_color),
                    _ => {}
                }
            }
            let mut got = Vec::new();
            shapes.iter().for_each(|c| texts(&c.shape, &mut got));
            assert_eq!(got, vec![None], "{style:?} {mode:?}");
        }
    }
}
