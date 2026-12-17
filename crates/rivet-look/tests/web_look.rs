//! What the desktop makes of a look, written down for Burrow Bubble's web app to be checked against.
//! The web app draws the same palettes, accents and surfaces in a browser, where none of this
//! crate runs, so its color maths is JavaScript (src/app/look.js in rivetsoft/burrow-bubble). This
//! test keeps tests/web-look-vectors.json equal to what this crate gives for the same inputs.
//! Burrow Bubble keeps a copy, held to the commit of this repository it pins, and its own test
//! (tests/web/look-math.mjs there) holds look.js to that copy.
//!
//! After a change to the colors here, write the file again and commit it:
//!
//!   RIVET_WRITE_VECTORS=1 cargo test -p rivet-look --test web_look

use eframe::egui::{self, Color32};
use rivet_look::palette::{self, Palette};
use rivet_look::schemes::SCHEMES;
use rivet_look::theme::{self, ACCENTS, SURFACES_DARK, SURFACES_LIGHT};

fn hex(c: Color32) -> String {
    format!("\"#{:02x}{:02x}{:02x}\"", c.r(), c.g(), c.b())
}

fn opt(c: Option<Color32>) -> String {
    c.map(hex).unwrap_or_else(|| "null".into())
}

fn rgb([r, g, b]: [u8; 3]) -> Color32 {
    Color32::from_rgb(r, g, b)
}

/// A palette's colors under the names a color file gives them.
fn palette_json(p: &Palette) -> String {
    let fields = [
        ("accent", p.accent),
        ("accent_fg", p.accent_fg),
        ("window_bg", p.window_bg),
        ("window_fg", p.window_fg),
        ("view_bg", p.view_bg),
        ("view_fg", p.view_fg),
        ("headerbar_bg", p.headerbar_bg),
        ("sidebar_bg", p.sidebar_bg),
        ("popover_bg", p.popover_bg),
        ("secondary", p.secondary),
        ("tertiary", p.tertiary),
    ];
    format!("{{ {} }}", fields.iter().map(|(k, v)| format!("\"{k}\": {}", opt(*v))).collect::<Vec<_>>().join(", "))
}

/// The surfaces and text an app draws with a palette: what `theme::apply` sets.
fn theme_json(p: &Palette, accent: Color32) -> String {
    let ctx = egui::Context::default();
    theme::apply(&ctx, &theme::Look { mode: if p.is_dark() { theme::Mode::Dark } else { theme::Mode::Light }, accent, palette: Some(p), terminal: false, style: rivet_look::style::Style::Modern });
    let style = ctx.style_of(if p.is_dark() { egui::Theme::Dark } else { egui::Theme::Light });
    let v = &style.visuals;
    format!("{{ \"view\": {}, \"chrome\": {}, \"pop\": {}, \"faint\": {}, \"fg\": {}, \"weak\": {} }}", hex(v.extreme_bg_color), hex(v.panel_fill), hex(v.window_fill), hex(v.faint_bg_color), hex(v.text_color()), hex(v.weak_text_color()))
}

/// Colors spread over the cube, the same every run.
fn many() -> Vec<Color32> {
    let mut n: u32 = 0x2545_f491;
    (0..400)
        .map(|_| {
            n ^= n << 13;
            n ^= n >> 17;
            n ^= n << 5;
            Color32::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8)
        })
        .collect()
}

fn vectors() -> String {
    let mut t = String::from("{\n  \"accents\": [\n");
    t.push_str(&ACCENTS.iter().map(|(c, name)| format!("    {{ \"name\": \"{name}\", \"color\": {} }}", hex(rgb(*c)))).collect::<Vec<_>>().join(",\n"));
    t.push_str("\n  ],\n  \"surfaces\": {\n");
    let scale = |list: &[(Option<[u8; 3]>, &str)]| list.iter().map(|(c, name)| format!("{{ \"name\": \"{name}\", \"color\": {} }}", opt(c.map(rgb)))).collect::<Vec<_>>().join(", ");
    t.push_str(&format!("    \"usual\": [{}, {}],\n    \"dark\": [{}],\n    \"light\": [{}]\n  }},\n  \"schemes\": [\n", hex(rgb(theme::SURFACES[0])), hex(rgb(theme::SURFACES[1])), scale(&SURFACES_DARK), scale(&SURFACES_LIGHT)));
    // Each scheme as a desktop palette, and what an app draws with it.
    let schemes: Vec<String> = SCHEMES
        .iter()
        .map(|s| {
            let css = s.palette_css();
            let p = palette::from_css(&css).expect("a scheme's palette");
            let c = s.colors();
            let roles = [s.bg(), s.fg(), c.comment, c.keyword, c.string, c.number, c.function, c.type_, c.punct];
            format!("    {{ \"name\": \"{}\", \"dark\": {}, \"colors\": [{}], \"palette\": {}, \"theme\": {} }}", s.name, s.dark, roles.iter().map(|c| hex(*c)).collect::<Vec<_>>().join(", "), palette_json(&p), theme_json(&p, p.accent.unwrap()))
        })
        .collect();
    t.push_str(&schemes.join(",\n"));
    // An accent and a surface of one's own, in dark and in light: every surface on the scale and
    // a few of any color, plain and tinted.
    t.push_str("\n  ],\n  \"own\": [\n");
    let mut own = Vec::new();
    let accents: Vec<Color32> = ACCENTS.iter().map(|(c, _)| rgb(*c)).chain(many().into_iter().take(12)).collect();
    for dark in [true, false] {
        let scale: Vec<Option<Color32>> = if dark { SURFACES_DARK.iter().map(|(c, _)| c.map(rgb)).collect() } else { SURFACES_LIGHT.iter().map(|(c, _)| c.map(rgb)).collect() };
        for (i, accent) in accents.iter().enumerate() {
            for chosen in scale.iter().copied().chain(many().into_iter().skip(20 + i).take(2).map(Some)) {
                for tint in [false, true] {
                    let surface = palette::surface(*accent, chosen, tint, dark);
                    let p = palette::from_css(&palette::own_css(dark, *accent, surface)).expect("an own palette");
                    own.push(format!("    {{ \"dark\": {dark}, \"accent\": {}, \"chosen\": {}, \"tint\": {tint}, \"surface\": {}, \"palette\": {}, \"theme\": {} }}", hex(*accent), opt(chosen), opt(surface), palette_json(&p), theme_json(&p, *accent)));
                }
            }
        }
    }
    t.push_str(&own.join(",\n"));
    // The secondary and tertiary made from an accent.
    t.push_str("\n  ],\n  \"roles\": [\n");
    let roles: Vec<String> = ACCENTS
        .iter()
        .map(|(c, _)| rgb(*c))
        .chain([Color32::BLACK, Color32::WHITE, Color32::from_gray(128), Color32::from_rgb(255, 0, 0), Color32::from_rgb(0, 255, 0), Color32::from_rgb(0, 0, 255)])
        .chain(many())
        .map(|a| {
            let (s, t) = palette::made_roles(a);
            format!("    {{ \"accent\": {}, \"secondary\": {}, \"tertiary\": {} }}", hex(a), hex(s), hex(t))
        })
        .collect();
    t.push_str(&roles.join(",\n"));
    // The text on a fill: a chat bubble in a Rivet's color, a face's initial.
    t.push_str("\n  ],\n  \"on_fill\": [\n");
    let on: Vec<String> = ACCENTS
        .iter()
        .map(|(c, _)| rgb(*c))
        .chain([[0xe9, 0xde, 0xe5], [0xe0, 0x7a, 0xab], [0xff, 0xf2, 0x70], [0x3e, 0xcf, 0x9a], [0x40, 0xa3, 0xca]].map(rgb))
        .chain([Color32::BLACK, Color32::WHITE, Color32::from_gray(118), Color32::from_gray(119), Color32::from_rgb(255, 0, 0), Color32::from_rgb(0, 255, 0), Color32::from_rgb(0, 0, 255)])
        .chain(many())
        .map(|f| format!("    {{ \"fill\": {}, \"text\": {} }}", hex(f), hex(palette::on_fill(f))))
        .collect();
    t.push_str(&on.join(",\n"));
    t.push_str("\n  ]\n}\n");
    t
}

#[test]
fn the_web_apps_vectors_are_what_the_desktop_makes() {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/web-look-vectors.json");
    let made = vectors();
    if std::env::var_os("RIVET_WRITE_VECTORS").is_some() {
        std::fs::write(&file, &made).unwrap();
    }
    let kept = std::fs::read_to_string(&file).unwrap_or_default();
    assert!(kept == made, "{} is not what rivet-look makes now. Write it again with RIVET_WRITE_VECTORS=1 and check Burrow Bubble's web app against it (node tests/web/look-math.mjs in rivetsoft/burrow-bubble, after moving its pin).", file.display());
}

#[test]
fn the_made_roles_and_surfaces_are_the_shells() {
    // Rivet's pink: the secondary keeps its hue with less color, the tertiary sits a sixth round.
    let (s, t) = palette::made_roles(Color32::from_rgb(0xd5, 0x3f, 0x8c));
    assert_ne!(s, t);
    assert_eq!(palette::surface(Color32::RED, None, false, true), None, "the usual gray is left alone");
    assert_eq!(palette::surface(Color32::RED, Some(Color32::BLACK), false, true), Some(Color32::BLACK));
    assert_eq!(palette::surface(Color32::from_rgb(200, 0, 0), None, true, true), Some(palette::mix(Color32::from_gray(0x30), Color32::from_rgb(200, 0, 0), 0.12)));
    assert_eq!(palette::surface(Color32::from_rgb(200, 0, 0), Some(Color32::WHITE), true, false), Some(palette::mix(Color32::WHITE, Color32::from_rgb(200, 0, 0), 0.07)));
}
