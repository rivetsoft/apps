//! Rivet Shell's tools through the built program, in a throwaway home: listed and called as a
//! controller does (`rivet_tools::client`), with no shell running there.

use rivet_tools::check::{Home, text};
use serde_json::json;

const SHELL: &str = env!("CARGO_BIN_EXE_rivet-shell");

#[test]
fn a_controller_lists_and_calls_the_tools() {
    let home = Home::new("shell");
    assert_eq!(home.list("shell", SHELL), ["shell_status", "shell_list_notifications", "shell_set_volume", "shell_set_brightness", "shell_control_media", "shell_turn", "shell_set_wallpaper", "shell_lock_screen"]);
    assert_eq!(text(&home.call("shell", SHELL, "status", json!({}), false)), "Rivet Shell isn't running in this session.");
    assert_eq!(text(&home.call("shell", SHELL, "lock_screen", json!({}), true)), "Rivet Shell isn't running in this session.");
    // A change waits for the person's OK.
    let no = home.call("shell", SHELL, "turn", json!({ "setting": "do_not_disturb", "on": true }), false);
    assert!(no["isError"] == true && !text(&no).contains("isn't running"), "{no}");
    // So does reading notifications.
    let no = home.call("shell", SHELL, "list_notifications", json!({}), false);
    assert!(no["_meta"][rivet_tools::hub::ASK].as_str().unwrap().starts_with("Let an AI assistant read notifications in Rivet Shell?"), "{no}");
    // The switches are the shell's own settings'.
    home.file(".config/rivet-shell/settings", "ai_tools_off=shell_lock_screen\n");
    assert!(!home.list("shell", SHELL).contains(&"shell_lock_screen".to_string()));
}
