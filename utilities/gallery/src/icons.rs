//! The icon gallery: every icon Rivet draws, by name, each as a small picture in light and dark
//! (and Modern and Retro, for Rivet's icon family and the glyphs, which change with the style),
//! with the call that draws it, and docs/icons.md and docs/icons.json listing them. The icons come
//! from the crates' own lists (`icon::Icon::ALL`, `Glyph::ALL`, and every name
//! `builtin_icons::lookup` answers), so a new or redrawn icon shows up when this runs again.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use eframe::egui::{self, Color32, Rect, Vec2, pos2, vec2};
use rivet_look::builtin_icons::{self, BuiltinColors};
use rivet_look::glyphs::{self, Glyph};

use crate::stage::{self, Draw, Run};

/// One icon's square in the sheet, in points; the picture of each is cut from it.
const CELL: f32 = 40.0;
const COLS: usize = 16;

/// Which set an icon is from.
#[derive(Clone, Copy, PartialEq)]
pub enum Set {
    /// Rivet's icon family (`rivet_look::icon`), drawn from one source in both styles.
    Family(rivet_look::icon::Icon),
    Glyph(Glyph),
    /// Rivet's symbolic icons, white strokes tinted when drawn.
    Symbolic,
    /// Rivet's color icons for files, folders, drives and places.
    Color,
}

pub struct Icon {
    pub set: Set,
    /// The glyph's name, or the built-in icon's key.
    pub key: String,
    /// The icon names that reach a built-in icon.
    pub names: Vec<String>,
    /// A glyph's name in the interface (what a screen reader says).
    pub label: String,
}

impl Icon {
    fn folder(&self) -> &'static str {
        match self.set {
            Set::Family(_) => "family",
            Set::Glyph(_) => "glyphs",
            Set::Symbolic => "symbolic",
            Set::Color => "color",
        }
    }

    fn file(&self) -> String {
        self.key.trim_start_matches("s:").replace('(', "-").replace(')', "")
    }

    /// The call that draws it.
    pub fn call(&self) -> String {
        let name = self.names.first().map(String::as_str).unwrap_or(&self.key);
        match self.set {
            Set::Family(i) => format!("icon::paint(painter, rect, Icon::{i:?}, color, active)"),
            Set::Glyph(_) => format!("Glyph::{}", self.key),
            Set::Symbolic => format!("icons.symbol(ctx, &[\"{name}\"], 16.0)"),
            Set::Color => format!("icons.texture(ctx, &[\"{name}\"], 48)"),
        }
    }

    /// Whether Retro draws it differently.
    fn styled(&self) -> bool {
        matches!(self.set, Set::Glyph(_) | Set::Family(_))
    }
}

/// The source of the built-in set, read for the names its lookup answers.
const BUILTIN_SOURCE: &str = include_str!("../../../crates/rivet-look/src/builtin_icons.rs");

/// Every name written in the built-in set's source that `lookup` answers, by the key it reaches.
/// The source only offers the names; `lookup` decides.
fn builtin() -> Vec<Icon> {
    let mut keys: BTreeMap<(bool, &'static str), Vec<String>> = BTreeMap::new();
    for line in BUILTIN_SOURCE.lines().map(str::trim) {
        if line.starts_with("//") || line.contains("n if") || line.contains("r#") {
            continue;
        }
        for w in line.split('"').skip(1).step_by(2) {
            if w.is_empty() || w.contains(' ') || w.contains('<') {
                continue;
            }
            for name in [w.to_string(), format!("{w}-symbolic")] {
                if let Some((key, symbolic)) = builtin_icons::lookup(&name) {
                    let names = keys.entry((symbolic, key)).or_default();
                    if !names.contains(&name) {
                        names.push(name);
                    }
                }
            }
        }
    }
    keys.into_iter().map(|((symbolic, key), names)| Icon { set: if symbolic { Set::Symbolic } else { Set::Color }, key: key.to_string(), names, label: String::new() }).collect()
}

pub fn all() -> Vec<Icon> {
    let mut v: Vec<Icon> = rivet_look::icon::Icon::ALL.iter().map(|i| Icon { set: Set::Family(*i), key: i.name().to_string(), names: Vec::new(), label: i.label().to_string() }).collect();
    v.extend(Glyph::ALL.iter().map(|g| Icon { set: Set::Glyph(*g), key: format!("{g:?}"), names: Vec::new(), label: g.name().to_string() }));
    v.extend(builtin());
    v
}

fn sheet(icons: &[Icon]) -> Draw {
    let sets: Vec<(Set, String)> = icons.iter().map(|i| (i.set, i.key.clone())).collect();
    let mut textures: Option<Vec<Option<egui::TextureHandle>>> = None;
    Box::new(move |st, ui| {
        let v = st.ctx.global_style().visuals.clone();
        let colors = BuiltinColors { accent: v.selection.bg_fill, bg: v.panel_fill, fg: v.text_color(), dark: v.dark_mode };
        let ppp = st.ctx.pixels_per_point();
        let tex = textures.get_or_insert_with(|| {
            sets.iter()
                .map(|(set, key)| {
                    let (svg, pt) = match set {
                        Set::Glyph(_) | Set::Family(_) => return None,
                        Set::Symbolic => (builtin_icons::svg(key, &BuiltinColors { accent: Color32::WHITE, bg: Color32::BLACK, fg: Color32::WHITE, dark: true }), 24.0),
                        Set::Color => (builtin_icons::svg(key, &colors), 32.0),
                    };
                    let img = rivet_look::icons::render_svg(svg.as_bytes(), (pt * ppp * 2.0) as u32)?;
                    Some(st.ctx.load_texture(format!("icon-{key}"), img, egui::TextureOptions::LINEAR))
                })
                .collect()
        });
        egui::CentralPanel::no_frame().frame(egui::Frame::NONE.fill(v.panel_fill)).show(ui, |ui| {
            let p = ui.painter();
            for (i, (set, _)) in sets.iter().enumerate() {
                let c = pos2((i % COLS) as f32 * CELL + CELL / 2.0, (i / COLS) as f32 * CELL + CELL / 2.0);
                match (set, &tex[i]) {
                    (Set::Family(i), _) => rivet_look::icon::paint(p, Rect::from_center_size(c, Vec2::splat(24.0)), *i, v.text_color(), false),
                    (Set::Glyph(g), _) => glyphs::paint(p, Rect::from_center_size(c, Vec2::splat(24.0)), *g, v.text_color()),
                    (Set::Symbolic, Some(t)) => rivet_look::theme::paint_tex(p, t, Rect::from_center_size(c, Vec2::splat(24.0)), v.text_color()),
                    (Set::Color, Some(t)) => {
                        p.image(t.id(), Rect::from_center_size(c, Vec2::splat(32.0)), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                    }
                    _ => {}
                }
            }
        });
    })
}

/// Draw every icon's picture for this run into `out`/icons/SET/NAME-VARIANT.png.
pub fn tiles(run: &Run, out: &Path, parts: &Path) {
    let icons: Vec<Icon> = all().into_iter().filter(|i| !run.retro || i.styled()).collect();
    let rows = icons.len().div_ceil(COLS);
    let file = parts.join("icon-sheet.png");
    stage::shoot(run, [COLS as f32 * CELL, rows as f32 * CELL], &file, sheet(&icons), vec![]);
    let img = match image::open(&file) {
        Ok(img) => img,
        Err(e) => {
            eprintln!("rivet-gallery: couldn't read {}: {e}", file.display());
            return;
        }
    };
    let scale = img.width() as f32 / (COLS as f32 * CELL);
    let side = (CELL * scale).round() as u32;
    for (i, icon) in icons.iter().enumerate() {
        let at = vec2((i % COLS) as f32, (i / COLS) as f32) * CELL * scale;
        let dir = out.join("icons").join(icon.folder());
        let _ = std::fs::create_dir_all(&dir);
        let tile = img.crop_imm(at.x.round() as u32, at.y.round() as u32, side, side);
        if let Err(e) = tile.save(dir.join(format!("{}{}.png", icon.file(), run.component_suffix()))) {
            eprintln!("rivet-gallery: {e}");
        }
    }
    println!("Saved {} icons in {}", icons.len(), out.join("icons").display());
}

fn variants(icon: &Icon) -> Vec<&'static str> {
    if icon.styled() { vec!["light", "dark", "retro-light", "retro-dark"] } else { vec!["light", "dark"] }
}

/// A part of icons.md: its title, the line under it, and which icons it lists.
type Section = (&'static str, &'static str, fn(&Icon) -> bool);

fn json_text(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// docs/icons.md, the gallery to read, and docs/icons.json, the same list for the website.
pub fn write_lists(docs: &Path) {
    let icons = all();
    let family_count = icons.iter().filter(|i| matches!(i.set, Set::Family(_))).count();
    let glyph_count = icons.iter().filter(|i| matches!(i.set, Set::Glyph(_))).count();
    let symbolic_count = icons.iter().filter(|i| i.set == Set::Symbolic).count();
    let color_count = icons.iter().filter(|i| i.set == Set::Color).count();
    let mut md = format!(
        "# Icons

<!-- Made by utilities/gallery (rivet-build doc-pictures). Change the generator, not this page. -->

Every icon Rivetsoft draws, by name, with the call that draws it. Each set has its own job:

| Set | For |
| --- | --- |
| [Rivet icons](#rivet-icons) ({family_count}) | The icon family every set is moving to: one source per icon, a thin line with an accent second tone in Modern, a stronger line with a dot screen in larger areas in Retro (crates/rivet-look/icons) |
| [Glyphs](#glyphs) ({glyph_count}) | Controls: toolbar buttons, player controls, close, find, zoom. A glyph with a Rivet icon is drawn by it; the rest are painted shapes, a fifth heavier in Retro |
| [Symbolic icons](#symbolic-icons) ({symbolic_count}) | Rivet's own icons for an app's toolbar, sidebar and Preferences, by freedesktop icon name, tinted with the text |
| [Color icons](#color-icons) ({color_count}) | Files, folders, drives and places, colored from the palette |

Three more sets aren't listed here. The desktop's icon theme (`rivet_look::icons::IconTheme`) is
whatever theme the person chose. Terminal mode's Nerd Font glyphs (`rivet_look::nerd`) stand in for
the symbolic and color icons by the same names. Rivet Edit's file types are Material Design Icons
(`rivet_look::mdi`).

Rivet icons replace the other sets group by group (plans/icons.md). A glyph or a symbolic icon that
a Rivet icon stands in for is drawn by it: the glyph's `family()` names it, and a symbolic name
reaches it through the built-in key in its aliases. New code draws with `icon::paint`.

The pictures are drawn by the crates, so a new or redrawn icon shows up when they're made again
(`rivet-build doc-pictures`). [icons.json](icons.json) is the same list for the website.
"
    );
    let sections: [Section; 4] = [
        ("Rivet icons", "Light, dark, Retro light and Retro dark. Draw one with `icon::paint(painter, rect, Icon::Back, color, active)` or `icon::show(ui, Icon::Back, size)`; an app's icon theme hands out the ones that stand in for its symbolic names.", |i| matches!(i.set, Set::Family(_))),
        ("Glyphs", "Light, dark, Retro light and Retro dark. Draw one with `glyphs::paint(painter, rect, Glyph::Back, color)`, `glyphs::show(ui, Glyph::Back, size)` or `toolbar::icon_button(ui, Glyph::Back, …)`.", |i| matches!(i.set, Set::Glyph(_))),
        ("Symbolic icons", "Light and dark. Any of the names reaches the icon; `IconTheme::symbol` gives Rivet's own before the icon theme's.", |i| i.set == Set::Symbolic),
        ("Color icons", "Light and dark, in the palette's accent. Drawn by any of the names while the built-in set is on (`IconTheme::set_builtin`).", |i| i.set == Set::Color),
    ];
    for (title, line, pick) in sections {
        let last = match title {
            "Glyphs" | "Rivet icons" => "Read as",
            _ => "Also answers to",
        };
        let _ = write!(md, "\n## {title}\n\n{line}\n\n| Icon | Name | Call | {last} |\n| --- | --- | --- | --- |\n");
        for i in icons.iter().filter(|i| pick(i)) {
            let pics: String = variants(i).iter().map(|v| format!("<img src=\"screenshots/icons/{}/{}-{v}.png\" width=\"32\" alt=\"\">", i.folder(), i.file())).collect();
            let more = if let Set::Family(f) = i.set {
                let stands: Vec<String> = f.aliases().iter().map(|a| format!("`{a}`")).collect();
                if stands.is_empty() { i.label.clone() } else { format!("{} (stands in for {})", i.label, stands.join(", ")) }
            } else if i.styled() {
                i.label.clone()
            } else {
                i.names.iter().skip(1).map(|n| format!("`{n}`")).collect::<Vec<_>>().join(", ")
            };
            let _ = writeln!(md, "| {pics} | {} | `{}` | {more} |", i.key.trim_start_matches("s:"), i.call());
        }
    }
    let _ = std::fs::write(docs.join("icons.md"), md);
    let mut json = String::from("[\n");
    for (n, i) in icons.iter().enumerate() {
        let files: Vec<String> = variants(i).iter().map(|v| format!("\"{v}\": \"docs/screenshots/icons/{}/{}-{v}.png\"", i.folder(), i.file())).collect();
        let names: Vec<String> = i.names.iter().map(|s| format!("\"{}\"", json_text(s))).collect();
        let _ = write!(json, "  {{\"set\": \"{}\", \"name\": \"{}\", \"call\": \"{}\", \"label\": \"{}\", \"names\": [{}], \"files\": {{{}}}}}", i.folder(), json_text(i.key.trim_start_matches("s:")), json_text(&i.call()), json_text(&i.label), names.join(", "), files.join(", "));
        json.push_str(if n + 1 < icons.len() { ",\n" } else { "\n" });
    }
    json.push_str("]\n");
    let _ = std::fs::write(docs.join("icons.json"), json);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_set_is_found() {
        let all = all();
        assert_eq!(all.iter().filter(|i| matches!(i.set, Set::Family(_))).count(), rivet_look::icon::Icon::ALL.len());
        assert_eq!(all.iter().filter(|i| matches!(i.set, Set::Glyph(_))).count(), Glyph::ALL.len());
        assert!(all.iter().filter(|i| i.set == Set::Symbolic).count() > 40, "the built-in symbolic icons weren't found in its source");
        assert!(all.iter().filter(|i| i.set == Set::Color).count() > 15, "the built-in color icons weren't found in its source");
        assert!(all.iter().any(|i| i.key == "folder-documents"));
    }
}
