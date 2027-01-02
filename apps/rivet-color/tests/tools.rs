//! Rivet Color's tools through the built program, in a throwaway home: listed and called as a
//! controller does (`rivet_tools::client`), and a change asked about as an AI app has it.

use rivet_tools::check::{Home, call, reply, text};
use serde_json::json;

const COLOR: &str = env!("CARGO_BIN_EXE_rivet-color");

#[test]
fn a_controller_lists_and_calls_the_tools() {
    let home = Home::new("color");
    assert_eq!(home.list("color", COLOR), ["color_convert", "color_check_contrast", "color_list_shades", "color_list_harmony", "color_list_history", "color_list_palettes", "color_add_to_palette", "color_pick_color"]);
    assert_eq!(home.call("color", COLOR, "convert", json!({ "color": "hsl(0 100% 50%)" }), false)["structuredContent"]["hex"], "#ff0000");
    assert_eq!(text(&home.call("color", COLOR, "list_palettes", json!({}), false)), "There are no saved palettes yet.");
    // A change waits for the person: a controller that can't ask is told so.
    let add = json!({ "palette": "Website", "color": "#d53f8c", "name": "pink" });
    let no = home.call("color", COLOR, "add_to_palette", add.clone(), false);
    assert_eq!(no["isError"], true);
    assert!(!home.path().join(".local/share/rivet-color/palettes").exists());
    // With their OK, the palette is made as a GIMP palette file, and the next color joins it.
    let made = home.call("color", COLOR, "add_to_palette", add.clone(), true);
    assert_eq!(text(&made), "Made the palette Website with #d53f8c in it.");
    home.call("color", COLOR, "add_to_palette", json!({ "palette": "website", "color": "#0084b8" }), true);
    assert_eq!(text(&home.call("color", COLOR, "add_to_palette", add, true)), "#d53f8c is in Website already.");
    let file = std::fs::read_to_string(home.path().join(".local/share/rivet-color/palettes/Website.gpl")).unwrap();
    assert!(file.starts_with("GIMP Palette\nName: Website\n") && file.contains("213  63 140\tpink\n") && file.contains("  0 132 184\t#0084b8\n"), "{file}");
    let listed = home.call("color", COLOR, "list_palettes", json!({}), false);
    assert_eq!(listed["structuredContent"]["palettes"][0]["colors"], json!([{ "hex": "#d53f8c", "name": "pink" }, { "hex": "#0084b8", "name": "#0084b8" }]));
}

#[test]
fn an_ai_app_is_asked_before_a_palette_changes() {
    let home = Home::new("color-ask");
    let add = json!({ "palette": "Website", "color": "#d53f8c" });
    let r = home.talk(COLOR, &["mcp"], true, &[call(1, "color_add_to_palette", add.clone()), reply(1, false), call(2, "color_add_to_palette", add), reply(2, true), call(3, "color_list_palettes", json!({}))]);
    assert_eq!(r[0]["result"]["serverInfo"]["name"], "rivet-color");
    assert!(r[1]["params"]["message"].as_str().unwrap().starts_with("Let an AI assistant add a color to a palette in Rivet Color?"), "{}", r[1]);
    assert_eq!(text(&r[2]["result"]), "The person said no, so nothing changed in Rivet Color.");
    assert_eq!(text(&r[4]["result"]), "Made the palette Website with #d53f8c in it.");
    assert_eq!(text(&r[5]["result"]), "Website: #d53f8c");
    // The person's switch turns a tool off.
    home.file(".config/rivet-color/settings", "ai_tools_off=color_pick_color\n");
    assert!(!home.list("color", COLOR).contains(&"color_pick_color".to_string()));
}
