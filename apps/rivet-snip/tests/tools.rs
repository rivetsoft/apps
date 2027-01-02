//! Rivet Snip's tools through the built program, in a throwaway home: listed and called as a
//! controller does (`rivet_tools::client`). Nothing here takes a picture of a screen or records one.

use rivet_tools::check::{Home, text};
use serde_json::json;

const SNIP: &str = env!("CARGO_BIN_EXE_rivet-snip");

#[test]
fn a_controller_lists_the_tools_and_what_was_saved() {
    let home = Home::new("snip");
    assert_eq!(home.list("snip", SNIP), ["snip_list_captures", "snip_take_screenshot", "snip_open_picture", "snip_start_recording", "snip_stop_recording"]);
    let list = |args| home.call("snip", SNIP, "list_captures", args, false);
    assert_eq!(text(&list(json!({}))), "There are no screenshots or recordings yet.");
    let shot = home.file("Pictures/Screenshots/Screenshot from 2027-01-02 10-00-00.png", "x");
    let film = home.file("Videos/Screen recording from 2027-01-02 10-05-00.mp4", "x");
    // Not Rivet Snip's: a video of the person's own.
    home.file("Videos/holiday.mp4", "x");
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(60);
    std::fs::File::options().write(true).open(&shot).unwrap().set_modified(old).unwrap();
    let both = list(json!({}));
    let files: Vec<&str> = both["structuredContent"]["captures"].as_array().unwrap().iter().map(|c| c["file"].as_str().unwrap()).collect();
    assert_eq!(files, [film.to_str().unwrap(), shot.to_str().unwrap()]);
    assert_eq!(list(json!({ "kind": "screenshots" }))["structuredContent"]["total"], 1);
}

#[test]
fn the_screen_waits_for_the_persons_ok() {
    let home = Home::new("snip-ask");
    for tool in ["take_screenshot", "start_recording", "stop_recording"] {
        assert_eq!(home.call("snip", SNIP, tool, json!({}), false)["isError"], true, "{tool}");
    }
    assert!(!home.path().join("Pictures").exists());
    assert_eq!(text(&home.call("snip", SNIP, "stop_recording", json!({}), true)), "Rivet Snip isn't recording.");
    let notes = home.file("notes.txt", "not a picture");
    assert_eq!(home.call("snip", SNIP, "open_picture", json!({ "file": notes }), true)["isError"], true);
}
