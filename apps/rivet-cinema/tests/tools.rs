//! Rivet Cinema's tools through the built program, in a throwaway home with no session bus:
//! listed and called as a controller does (`rivet_tools::client`), with no Rivet Cinema open.

use rivet_tools::check::{Home, text};
use serde_json::json;

const CINEMA: &str = env!("CARGO_BIN_EXE_rivet-cinema");

#[test]
fn a_controller_lists_and_calls_the_tools() {
    let home = Home::new("cinema");
    assert_eq!(home.list("cinema", CINEMA), ["cinema_now_playing", "cinema_list_queue", "cinema_play_files", "cinema_control_playback"]);
    for (tool, args) in [("now_playing", json!({})), ("list_queue", json!({})), ("control_playback", json!({ "action": "pause" }))] {
        let r = home.call("cinema", CINEMA, tool, args, true);
        assert!(r["isError"] == true && text(&r) == "Rivet Cinema isn't open, so nothing is playing.", "{tool}: {r}");
    }
    let song = home.file("Music/song.ogg", "");
    assert_eq!(home.call("cinema", CINEMA, "play_files", json!({ "files": [song] }), false)["isError"], true, "playing is a change, so it asks");
    let none = home.call("cinema", CINEMA, "play_files", json!({ "files": ["/no/such/song.ogg"] }), true);
    assert!(text(&none).starts_with("There's nothing at /no/such/song.ogg"), "{none}");
    let r = home.call("cinema", CINEMA, "control_playback", json!({ "action": "seek_to" }), true);
    assert_eq!(text(&r), "Give seconds for seek_to.");
}
