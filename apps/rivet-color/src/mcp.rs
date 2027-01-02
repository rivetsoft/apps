//! `rivet-color mcp`: Rivet Color's tools for AI assistants, served by `rivet-tools` on standard
//! input and output, with no window. Each tool is declared once in `tools()`: what it does, its
//! arguments' schema and whether it reads, changes or destroys something. The AI Tools page in
//! Preferences lists the same tools. The rules are in docs/app-tools.md.
//!
//! The tools work on what the window keeps (`store`): the history and the palettes, which are
//! GIMP palette files. `pick_color` is the one that needs the screen: the person picks, as with
//! `rivet-color pick`.

use rivet_tools::{App, Tool, answer, refused};
use serde_json::{Value, json};

use crate::color::{Format, Harmony, Rgb, parse};
use crate::store;

const INSTRUCTIONS: &str = "Tools for Rivet Color, a color picker. A color is given as text: #d53f8c, rgb(213, 63, 140), hsl(329 64% 54%) or oklch(60% 0.18 350). convert, check_contrast, list_shades and list_harmony work a color out and keep nothing. list_history has the colors the person picked lately and list_palettes their saved palettes; add_to_palette saves a color in one. pick_color lets the person pick a color from the screen themselves.";

fn color_arg(about: &str) -> Value {
    json!({ "type": "string", "description": about })
}

/// The tools, as Preferences lists them and the tool server serves them.
pub fn tools() -> Vec<Tool> {
    let none = json!({ "type": "object", "properties": {}, "additionalProperties": false });
    vec![
        Tool::reads("convert", "Convert a color", "Write a color as hex, RGB, HSL and OKLCH.", json!({ "type": "object", "properties": { "color": color_arg("The color, written any of those ways.") }, "required": ["color"], "additionalProperties": false })),
        Tool::reads(
            "check_contrast",
            "Check contrast",
            "Measure how well text in one color stands out on another, from 1 to 21, and whether it passes WCAG AA and AAA for normal and large text.",
            json!({ "type": "object", "properties": { "text": color_arg("The text's color."), "background": color_arg("The color behind it.") }, "required": ["text", "background"], "additionalProperties": false }),
        ),
        Tool::reads(
            "list_shades",
            "List a color's shades",
            "See lighter tints and darker shades of a color, in even steps, lightest first.",
            json!({ "type": "object", "properties": { "color": color_arg("The color."), "steps": { "type": "integer", "minimum": 1, "maximum": 10, "description": "How many tints and how many shades. 4 unless said." } }, "required": ["color"], "additionalProperties": false }),
        ),
        Tool::reads(
            "list_harmony",
            "List matching colors",
            "See the colors that go with a color, as a complementary, analogous, triadic, split or square harmony, starting with the color itself.",
            json!({ "type": "object", "properties": { "color": color_arg("The color."), "harmony": { "type": "string", "enum": ["complementary", "analogous", "triadic", "split", "square"], "description": "Complementary unless said." } }, "required": ["color"], "additionalProperties": false }),
        ),
        Tool::reads("list_history", "List picked colors", "See the colors picked and copied lately, latest first.", json!({ "type": "object", "properties": { "limit": { "type": "integer", "minimum": 1, "maximum": 60, "description": "How many. 20 unless said." } }, "additionalProperties": false })),
        Tool::reads("list_palettes", "List palettes", "See the saved palettes, with their colors and the colors' names.", none.clone()),
        Tool::changes(
            "add_to_palette",
            "Add a color to a palette",
            "Save a color in a palette, with a name if one is given. A palette that isn't there yet is made.",
            json!({ "type": "object", "properties": { "palette": { "type": "string", "description": "The palette's name." }, "color": color_arg("The color to save."), "name": { "type": "string", "description": "What to call the color in the palette." } }, "required": ["palette", "color"], "additionalProperties": false }),
        ),
        Tool::changes("pick_color", "Start the screen color picker", "Start the color picker, so the person can pick a color from their screen. It waits until they click or press Escape, and the color goes in the history.", none).open_world(),
    ]
}

/// A color every way it is written.
fn written(c: Rgb) -> Value {
    json!({ "hex": c.hex(), "rgb": c.format(Format::Rgb), "hsl": c.format(Format::Hsl), "oklch": c.format(Format::Oklch) })
}

fn hexes(list: &[Rgb]) -> Vec<String> {
    list.iter().map(|c| c.hex()).collect()
}

/// The color in the argument `key`, or the refusal that says what to send.
fn color(args: &Value, key: &str) -> Result<Rgb, Value> {
    let text = args[key].as_str().unwrap_or("");
    parse(text).ok_or_else(|| refused(format!("Give {key} as a color, such as #d53f8c, rgb(213, 63, 140), hsl(329 64% 54%) or oklch(60% 0.18 350). {text:?} isn't one.")))
}

fn harmony(id: &str) -> Option<Harmony> {
    Some(match id {
        "" | "complementary" => Harmony::Complementary,
        "analogous" => Harmony::Analogous,
        "triadic" => Harmony::Triadic,
        "split" => Harmony::Split,
        "square" => Harmony::Square,
        _ => return None,
    })
}

fn call(name: &str, args: &Value) -> Value {
    match run(name, args) {
        Ok(v) | Err(v) => v,
    }
}

fn run(name: &str, args: &Value) -> Result<Value, Value> {
    Ok(match name {
        "convert" => {
            let c = color(args, "color")?;
            let w = written(c);
            answer(format!("{}\n{}\n{}\n{}", c.hex(), c.format(Format::Rgb), c.format(Format::Hsl), c.format(Format::Oklch)), w)
        }
        "check_contrast" => {
            let (text, back) = (color(args, "text")?, color(args, "background")?);
            let ratio = (text.contrast(back) * 100.0).round() / 100.0;
            let passes = json!({ "aa_normal": ratio >= 4.5, "aa_large": ratio >= 3.0, "aaa_normal": ratio >= 7.0, "aaa_large": ratio >= 4.5 });
            let verdict = if ratio >= 7.0 {
                "It passes AA and AAA."
            } else if ratio >= 4.5 {
                "It passes AA, and AAA for large text only."
            } else if ratio >= 3.0 {
                "It passes AA for large text only."
            } else {
                "It passes neither AA nor AAA."
            };
            answer(format!("{} on {} has a contrast of {ratio}:1. {verdict}", text.hex(), back.hex()), json!({ "ratio": ratio, "passes": passes, "text": text.hex(), "background": back.hex() }))
        }
        "list_shades" => {
            let c = color(args, "color")?;
            let steps = args["steps"].as_u64().unwrap_or(4).clamp(1, 10) as usize;
            let all = hexes(&c.shades(steps));
            answer(all.join("\n"), json!({ "color": c.hex(), "tints": all[..steps], "shades": all[steps + 1..] }))
        }
        "list_harmony" => {
            let c = color(args, "color")?;
            let id = args["harmony"].as_str().unwrap_or("");
            let Some(h) = harmony(id) else { return Err(refused(format!("There's no harmony called {id}. Use complementary, analogous, triadic, split or square."))) };
            let all = hexes(&c.harmony(h));
            answer(all.join("\n"), json!({ "harmony": if id.is_empty() { "complementary" } else { id }, "colors": all }))
        }
        "list_history" => {
            let limit = args["limit"].as_u64().unwrap_or(20).clamp(1, store::HISTORY as u64) as usize;
            let list: Vec<Rgb> = store::load_history().into_iter().take(limit).collect();
            if list.is_empty() {
                return Ok(answer("No colors have been picked yet.", json!({ "colors": [] })));
            }
            answer(hexes(&list).join("\n"), json!({ "colors": list.iter().map(|c| written(*c)).collect::<Vec<_>>() }))
        }
        "list_palettes" => {
            let palettes = store::load_palettes();
            if palettes.is_empty() {
                return Ok(answer("There are no saved palettes yet.", json!({ "palettes": [] })));
            }
            let lines: Vec<String> = palettes.iter().map(|p| format!("{}: {}", p.name, p.colors.iter().map(|(c, n)| if n.is_empty() || *n == c.hex() { c.hex() } else { format!("{} ({n})", c.hex()) }).collect::<Vec<_>>().join(", "))).collect();
            let data: Vec<Value> = palettes.iter().map(|p| json!({ "name": p.name, "file": p.path, "colors": p.colors.iter().map(|(c, n)| json!({ "hex": c.hex(), "name": n })).collect::<Vec<_>>() })).collect();
            answer(lines.join("\n"), json!({ "palettes": data }))
        }
        "add_to_palette" => {
            let c = color(args, "color")?;
            let wanted = args["palette"].as_str().map(str::trim).filter(|n| !n.is_empty() && !n.contains('\n')).ok_or_else(|| refused("Give the palette's name as palette."))?;
            let label = args["name"].as_str().map(str::trim).filter(|n| !n.contains('\n')).unwrap_or("").to_string();
            let found = store::load_palettes().into_iter().find(|p| p.name.eq_ignore_ascii_case(wanted));
            let made = found.is_none();
            let mut palette = found.unwrap_or_else(|| store::Palette { name: wanted.to_string(), colors: Vec::new(), path: Default::default() });
            if palette.colors.iter().any(|(have, _)| *have == c) {
                return Ok(answer(format!("{} is in {} already.", c.hex(), palette.name), json!({ "added": false, "palette": palette.name })));
            }
            palette.colors.push((c, label));
            palette.save().map_err(|e| refused(format!("The palette couldn't be saved: {e}")))?;
            let how = if made { format!("Made the palette {} with {} in it.", palette.name, c.hex()) } else { format!("Added {} to {}, which now has {} colors.", c.hex(), palette.name, palette.colors.len()) };
            answer(how, json!({ "added": true, "made": made, "palette": palette.name, "file": palette.path, "colors": palette.colors.len() }))
        }
        "pick_color" => match crate::pick::pick() {
            Ok(Some(c)) => {
                store::remember(c);
                answer(format!("The person picked {}.", c.hex()), written(c))
            }
            Ok(None) => refused("The person closed the picker without picking a color."),
            Err(e) => refused(format!("The screen couldn't be picked from: {e}")),
        },
        other => refused(format!("There's no tool called {other}.")),
    })
}

/// The app's tools with the code that runs them.
pub fn app() -> App<'static> {
    App::new("color", "rivet-color", "Rivet Color", env!("CARGO_PKG_VERSION"), INSTRUCTIONS, tools(), call)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_tools::Provider;

    #[test]
    fn lists_its_tools_with_their_effects() {
        let listed = app().with_switches(rivet_tools::Switches::default()).list();
        let names: Vec<&str> = listed.iter().map(|t| t["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["color_convert", "color_check_contrast", "color_list_shades", "color_list_harmony", "color_list_history", "color_list_palettes", "color_add_to_palette", "color_pick_color"]);
        let changes: Vec<&str> = listed.iter().filter(|t| rivet_tools::Effect::of(t) != rivet_tools::Effect::Reads).map(|t| t["name"].as_str().unwrap()).collect();
        assert_eq!(changes, ["color_add_to_palette", "color_pick_color"]);
    }

    #[test]
    fn works_colors_out() {
        let r = call("convert", &json!({ "color": "rgb(213, 63, 140)" }));
        assert_eq!(r["structuredContent"]["hex"], "#d53f8c");
        assert_eq!(call("convert", &json!({ "color": "pinkish" }))["isError"], true);
        let r = call("check_contrast", &json!({ "text": "#000000", "background": "#ffffff" }));
        assert_eq!(r["structuredContent"]["ratio"], 21.0);
        assert_eq!(r["structuredContent"]["passes"]["aaa_normal"], true);
        let r = call("check_contrast", &json!({ "text": "#777777", "background": "#ffffff" }));
        assert_eq!(r["structuredContent"]["passes"], json!({ "aa_normal": false, "aa_large": true, "aaa_normal": false, "aaa_large": false }));
        let r = call("list_shades", &json!({ "color": "#d53f8c", "steps": 2 }));
        assert_eq!((r["structuredContent"]["tints"].as_array().unwrap().len(), r["structuredContent"]["shades"].as_array().unwrap().len()), (2, 2));
        let r = call("list_harmony", &json!({ "color": "#d53f8c", "harmony": "triadic" }));
        assert_eq!(r["structuredContent"]["colors"].as_array().unwrap().len(), 3);
        assert_eq!(r["structuredContent"]["colors"][0], "#d53f8c");
        assert_eq!(call("list_harmony", &json!({ "color": "#d53f8c", "harmony": "loud" }))["isError"], true);
    }
}
