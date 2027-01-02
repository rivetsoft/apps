//! Rivet Manager's tools through the built program, in a throwaway home: listed and called as a
//! controller does (`rivet_tools::client`), and a change asked about as an AI app has it. Nothing
//! here asks GitHub: only the tools that read what is on this computer are run.

use std::os::unix::fs::PermissionsExt;

use rivet_tools::check::{Home, call, reply, text};
use serde_json::json;

const MANAGER: &str = env!("CARGO_BIN_EXE_rivet-manager");

/// A stand-in for an app Rivet Manager installed: a program that says its version.
fn notes(home: &Home) -> std::path::PathBuf {
    let p = home.file(".local/bin/rivet-notes", "#!/bin/sh\necho 'rivet-notes 0.8.0'\n");
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    p
}

#[test]
fn a_controller_lists_and_calls_the_tools() {
    let home = Home::new("manager");
    let names = ["list_apps", "app_status", "install_app", "update_apps", "pin_app", "remove_app", "list_plugins", "install_plugin", "turn_plugin", "remove_plugin", "doctor"];
    assert_eq!(home.list("manager", MANAGER), names.map(|n| format!("manager_{n}")));
    let program = notes(&home);
    assert!(home.call("manager", MANAGER, "doctor", json!({}), false)["structuredContent"]["groups"].is_array());

    // A change waits for the person: a controller that can't ask is told so.
    assert_eq!(home.call("manager", MANAGER, "pin_app", json!({ "app": "notes" }), false)["isError"], true);
    let kept = home.call("manager", MANAGER, "pin_app", json!({ "app": "notes" }), true);
    assert_eq!(text(&kept), "Rivet Notes stays at 0.8.0 until it's let go.");
    assert_eq!(text(&home.call("manager", MANAGER, "pin_app", json!({ "app": "notes", "unpin": true }), true)), "Rivet Notes updates again.");

    // What it can't do is said without a rivet-tui command.
    let shell = home.call("manager", MANAGER, "remove_app", json!({ "app": "shell" }), true);
    assert!(text(&shell).starts_with("Rivet Shell isn't installed by Rivet Manager"), "{shell}");
    let missing = home.call("manager", MANAGER, "pin_app", json!({ "app": "sofa" }), true);
    assert_eq!(text(&missing), "There's no app called sofa. list_apps has every app.");

    assert!(program.exists());
    assert_eq!(text(&home.call("manager", MANAGER, "remove_app", json!({ "app": "notes" }), true)), "Removed Rivet Notes. Its settings and documents are still there.");
    assert!(!program.exists());
}

#[test]
fn an_ai_app_is_asked_and_the_switches_are_rivet_tuis_too() {
    let home = Home::new("manager-ask");
    let program = notes(&home);
    let remove = json!({ "app": "notes" });
    // With Ask first off, removing still asks.
    home.file(".config/rivet-manager/settings", "ai_tools_ask=false\n");
    let r = home.talk(MANAGER, &["mcp"], true, &[call(1, "manager_remove_app", remove.clone()), reply(1, false), call(2, "manager_remove_app", remove.clone()), reply(2, true)]);
    assert_eq!(r[0]["result"]["serverInfo"]["name"], "rivet-manager");
    assert!(r[1]["params"]["message"].as_str().unwrap().starts_with("Let an AI assistant remove an app in Rivet Manager?"), "{}", r[1]);
    assert_eq!(text(&r[2]["result"]), "The person said no, so nothing changed in Rivet Manager.");
    assert!(text(&r[4]["result"]).starts_with("Removed Rivet Notes."), "{}", r[4]);
    assert!(!program.exists());
    // A switch is kept under the name rivet-tui lists, and turns the tool off here as well.
    home.file(".config/rivet-manager/settings", "ai_tools_off=remove_app\n");
    assert!(!home.list("manager", MANAGER).contains(&"manager_remove_app".to_string()));
    assert_eq!(home.call("manager", MANAGER, "remove_app", remove, true)["isError"], true);
}
