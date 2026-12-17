//! Contrast of each style's text, secondary text, edges and chosen items on its surfaces
//! (WCAG ratios), for the styles exploration: cargo run -p rivet-look --example style_contrast
use eframe::egui::{self, Color32};
use rivet_look::style::Style;
use rivet_look::theme::{Look, Mode, apply, contrast};

fn main() {
    println!("| Style | Theme | Text (worst surface) | Secondary text | Control edge | Pop-up edge | Chosen text on its fill | Accent on chrome |");
    println!("|---|---|---|---|---|---|---|---|");
    let pink = Color32::from_rgb(0xd5, 0x3f, 0x8c);
    for (name, style, env) in [("Modern", Style::Modern, ""), ("Pixel", Style::Pixel, ""), ("Mono (accent)", Style::Mono, "accent=on"), ("Mono (gray)", Style::Mono, "accent=off"), ("Blueprint", Style::Blueprint, "")] {
        unsafe { std::env::set_var("RIVET_MONO", if env.is_empty() { "accent=on" } else { env }) };
        for dark in [true, false] {
            let ctx = egui::Context::default();
            // The Rivet scheme, as the screenshots use it (Mono and Blueprint leave it out).
            let css = if dark { include_str!("../../../utilities/lib/rivet-palette.css") } else { include_str!("../../../utilities/lib/rivet-palette-light.css") };
            let pal = rivet_look::palette::from_css(css);
            apply(&ctx, &Look { mode: if dark { Mode::Dark } else { Mode::Light }, accent: pink, palette: pal.as_ref(), terminal: false, style });
            let v = ctx.style_of(if dark { egui::Theme::Dark } else { egui::Theme::Light }).visuals.clone();
            let opaque = |c: Color32| {
                let [r, g, b, _] = c.to_srgba_unmultiplied();
                Color32::from_rgb(r, g, b)
            };
            let mut surfaces = vec![opaque(v.panel_fill), opaque(v.extreme_bg_color), v.window_fill, v.faint_bg_color];
            if style == Style::Blueprint {
                let k = rivet_look::blueprint::inks(dark);
                let more: Vec<Color32> = surfaces.iter().map(|s| rivet_look::glass::over(k.line, 0.19, *s)).collect();
                surfaces.extend(more);
            }
            let worst = |c: Color32| surfaces.iter().map(|s| contrast(c, *s)).fold(f32::MAX, f32::min);
            let text = v.text_color();
            let weak = v.weak_text_color();
            let edge = contrast(v.widgets.inactive.bg_stroke.color, opaque(v.panel_fill));
            let win = contrast(v.window_stroke.color, opaque(v.panel_fill));
            let chosen = contrast(v.selection.stroke.color, v.selection.bg_fill);
            let accent = contrast(v.selection.bg_fill, opaque(v.panel_fill));
            println!("| {name} | {} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} |", if dark { "dark" } else { "light" }, worst(text), worst(weak), edge, win, chosen, accent);
        }
    }
}
