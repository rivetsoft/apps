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

const PICKED: [egui::Color32; 5] = [STOCK, egui::Color32::from_rgb(0xe6, 0x61, 0x00), egui::Color32::from_rgb(0x26, 0xa2, 0x69), egui::Color32::from_rgb(0xf6, 0xd3, 0x2d), egui::Color32::from_rgb(0x91, 0x41, 0xac)];

/// Every fill Aged Beige draws something active in (a chosen row, tab or toggle, a lit menu
/// item, a held-in toggle button, the main button pressed, each under the pointer) holds its
/// text and secondary text at WCAG AA (4.5 to 1) and its symbols at 3 to 1, and a toggle that is
/// on stands 3 to 1 off one that is off, light and dark, with the style's accent and picked ones.
#[test]
fn active_fills_read_at_aa() {
    use egui::class::HasClasses as _;
    use rivet_look::theme::{Look, Mode, apply, contrast, on, selected_text, selected_weak, weak_on};
    for mode in [Mode::Light, Mode::Dark] {
        for accent in PICKED {
            let ctx = egui::Context::default();
            apply(&ctx, &Look { mode, accent, palette: None, terminal: false, style: rivet_look::style::Style::Beige });
            let v = ctx.global_style().visuals.clone();
            let c = rivet_look::beige::of(&v);
            let a = v.selection.bg_fill;
            assert_eq!(a, c.accent);
            let mix = rivet_look::palette::mix;
            let fills = [("chosen", a), ("chosen, pointed at", mix(a, egui::Color32::WHITE, 0.08)), ("chosen, tinted", mix(a, c.text, 0.05)), ("main button held", mix(a, egui::Color32::BLACK, 0.15))];
            for (name, fill) in fills {
                let (text, weak) = (on(fill), weak_on(fill));
                assert!(contrast(text, fill) >= 4.5, "{mode:?} {accent:?} {name}: text {:.2}", contrast(text, fill));
                assert!(contrast(weak, fill) >= 4.5, "{mode:?} {accent:?} {name}: secondary text {:.2}", contrast(weak, fill));
            }
            let pairs = [("selection text", v.selection.stroke.color), ("selected_text", selected_text(&v, v.strong_text_color())), ("selected_text of the normal text", selected_text(&v, v.text_color())), ("selected_weak", selected_weak(&v, v.weak_text_color()))];
            for (name, col) in pairs {
                assert!(contrast(col, a) >= 4.5, "{mode:?} {accent:?}: {name} {col:?} on {a:?} is {:.2}", contrast(col, a));
            }
            // A toggle that is on, held in in the accent, against one that is off (a raised face,
            // a switch's well): the style's own accent stands 3 to 1 off it. A picked accent may
            // be as close to the face as the face is, so there the held-in bevel says it: its
            // top and left edge turns from the light one to the dark one, 3 to 1 apart.
            let own = accent == STOCK;
            for (name, off) in [("face", c.face), ("well", c.well)] {
                let fill = contrast(a, off);
                assert!(fill >= 3.0 || (!own && contrast(c.dark, c.highlight) >= 3.0), "{mode:?} {accent:?}: on vs off on the {name} is {fill:.2}");
            }
            // egui's own chosen buttons and menu items under the pointer: their words on their fill.
            let mut out = ctx.run_ui(Default::default(), |ui| {
                let chosen: egui::widget_style::ButtonStyle = ui.widget_style(ui.next_auto_id(), &egui::class::Classes::default().with_class(egui::Button::CLASS_SELECTED));
                let f = chosen.atom_layout.frame.fill;
                assert!(contrast(chosen.atom_layout.text_style.color, f) >= 4.5, "{mode:?} {accent:?}: a chosen button's words");
                let sel = ui.style().interact_selectable(&ui.interact(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(4.0, 4.0)), egui::Id::unique("x"), egui::Sense::click()), true);
                assert!(contrast(sel.fg_stroke.color, sel.bg_fill) >= 4.5, "{mode:?} {accent:?}: a selectable label's words");
            });
            out.textures_delta.clear();
        }
    }
}

/// What an app draws on the accent in its normal colors comes out in the selection's: text,
/// secondary text, a line and a symbolic icon; text beside it, a full-color picture and a colored
/// mark are left as they are.
#[test]
fn the_normal_colors_on_the_accent_turn_to_the_selection_s() {
    use rivet_look::theme::{Look, Mode, apply, contrast};
    for mode in [Mode::Light, Mode::Dark] {
        for accent in PICKED {
            let ctx = egui::Context::default();
            apply(&ctx, &Look { mode, accent, palette: None, terminal: false, style: rivet_look::style::Style::Beige });
            let v = ctx.global_style().visuals.clone();
            let (a, text, weak) = (v.selection.bg_fill, v.text_color(), v.weak_text_color());
            let red = egui::Color32::from_rgb(0xd0, 0x20, 0x20);
            frame(&ctx, |_| {});
            let shapes = frame(&ctx, |ui| {
                let p = ui.painter();
                let row = egui::Rect::from_min_size(egui::pos2(10.0, 10.0), egui::vec2(200.0, 24.0));
                p.rect_filled(row, 0.0, a);
                p.text(egui::pos2(20.0, 16.0), egui::Align2::LEFT_TOP, "Chosen", egui::FontId::proportional(13.0), text);
                p.text(egui::pos2(100.0, 16.0), egui::Align2::LEFT_TOP, "12 KB", egui::FontId::proportional(11.0), weak);
                p.line_segment([egui::pos2(180.0, 14.0), egui::pos2(186.0, 22.0)], egui::Stroke::new(1.5, text));
                p.circle_filled(egui::pos2(196.0, 22.0), 3.0, red);
                let uv = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
                p.image(egui::TextureId::User(7), egui::Rect::from_min_size(egui::pos2(150.0, 14.0), egui::vec2(16.0, 16.0)), uv, text);
                p.image(egui::TextureId::User(8), egui::Rect::from_min_size(egui::pos2(130.0, 14.0), egui::vec2(16.0, 16.0)), uv, egui::Color32::WHITE);
                p.text(egui::pos2(20.0, 60.0), egui::Align2::LEFT_TOP, "Beside", egui::FontId::proportional(13.0), text);
            });
            let mut texts = Vec::new();
            let mut meshes = Vec::new();
            let mut lines = Vec::new();
            let mut dots = Vec::new();
            fn walk<'a>(s: &'a Shape, t: &mut Vec<&'a epaint::TextShape>, m: &mut Vec<&'a epaint::Mesh>, l: &mut Vec<egui::Stroke>, d: &mut Vec<egui::Color32>) {
                match s {
                    Shape::Vec(v) => v.iter().for_each(|x| walk(x, t, m, l, d)),
                    Shape::Text(x) => t.push(x),
                    Shape::Mesh(x) => m.push(x),
                    Shape::LineSegment { stroke, .. } => l.push(*stroke),
                    Shape::Circle(c) => d.push(c.fill),
                    _ => {}
                }
            }
            for cs in &shapes {
                walk(&cs.shape, &mut texts, &mut meshes, &mut lines, &mut dots);
            }
            let words = |w: &str| *texts.iter().find(|t| t.galley.text() == w).expect(w);
            let ink = |t: &epaint::TextShape| t.override_text_color.unwrap_or(t.fallback_color);
            let (chosen, size, beside) = (words("Chosen"), words("12 KB"), words("Beside"));
            assert!(contrast(ink(chosen), a) >= 4.5, "{mode:?} {accent:?}: text on the accent {:.2}", contrast(ink(chosen), a));
            assert!(contrast(ink(size), a) >= 4.5, "{mode:?} {accent:?}: secondary text on the accent {:.2}", contrast(ink(size), a));
            assert_eq!(beside.override_text_color, None, "text off the accent is left alone");
            assert!(lines.iter().all(|l| contrast(l.color, a) >= 3.0), "{mode:?} {accent:?}: a line on the accent");
            assert_eq!(dots, vec![red], "a colored mark keeps its color");
            let tint = |id: u64| meshes.iter().find(|m| m.texture_id == egui::TextureId::User(id)).map(|m| m.vertices[0].color).unwrap();
            assert!(contrast(tint(7), a) >= 3.0, "{mode:?} {accent:?}: a symbolic icon on the accent");
            assert_eq!(tint(8), egui::Color32::WHITE, "a full-color picture is left alone");
        }
    }
}
