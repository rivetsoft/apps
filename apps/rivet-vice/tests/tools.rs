//! Rivet Vice's tools through the built program, in a throwaway home: listed and called as a
//! controller does (`rivet_tools::client`), and an extraction asked about as an AI app has it.

use rivet_tools::check::{Home, call, reply, text};
use serde_json::json;

const VICE: &str = env!("CARGO_BIN_EXE_rivet-vice");

#[test]
fn a_controller_lists_and_calls_the_tools() {
    // The tools run the system's archive programs; a computer without tar has none to check.
    if !rivet_archive::Format::TarGz.available() {
        return;
    }
    let home = Home::new("vice");
    assert_eq!(home.list("vice", VICE), ["vice_list_archive", "vice_extract", "vice_compress"]);
    let (a, b) = (home.file("Documents/trip/notes.txt", "packing list"), home.file("Documents/trip/photos/beach.txt", "sand"));
    let trip = a.parent().unwrap().to_path_buf();
    // Making an archive is a change: a controller that can't ask is refused, and nothing is made.
    let make = json!({ "files": [trip], "format": "tar.gz" });
    assert_eq!(home.call("vice", VICE, "compress", make.clone(), false)["isError"], true);
    let made = home.call("vice", VICE, "compress", make, true);
    assert_eq!(made["isError"], false, "{made}");
    let archive = made["structuredContent"]["made"].as_str().unwrap().to_string();
    assert_eq!(archive, home.path().join("Documents/trip.tar.gz").to_str().unwrap());
    let listed = home.call("vice", VICE, "list_archive", json!({ "archive": archive }), false);
    assert_eq!(listed["structuredContent"]["files"], 2, "{listed}");
    let paths: Vec<&str> = listed["structuredContent"]["entries"].as_array().unwrap().iter().filter(|e| e["folder"] == false).map(|e| e["path"].as_str().unwrap()).collect();
    assert!(paths.contains(&"trip/notes.txt") && paths.contains(&"trip/photos/beach.txt"), "{paths:?}");
    let photos = home.call("vice", VICE, "list_archive", json!({ "archive": archive, "folder": "trip/photos" }), false);
    assert_eq!(photos["structuredContent"]["files"], 1);
    // One file out of it, into another folder.
    let out = home.path().join("out");
    let some = home.call("vice", VICE, "extract", json!({ "archive": archive, "into": out, "paths": ["trip/photos/beach.txt"] }), true);
    assert_eq!(some["isError"], false, "{some}");
    assert_eq!(std::fs::read_to_string(out.join("trip/photos/beach.txt")).unwrap(), "sand");
    assert!(!out.join("trip/notes.txt").exists());
    // All of it beside the archive: the folder that is there already isn't written over.
    let all = home.call("vice", VICE, "extract", json!({ "archive": archive }), true);
    let made = std::path::PathBuf::from(all["structuredContent"]["made"][0].as_str().unwrap());
    assert!(made != a.parent().unwrap() && made.starts_with(home.path().join("Documents")), "{all}");
    assert_eq!(std::fs::read_to_string(made.join("notes.txt")).unwrap(), "packing list");
    assert_eq!(std::fs::read_to_string(&b).unwrap(), "sand");
}

#[test]
fn an_ai_app_is_asked_before_an_archive_is_extracted() {
    if !rivet_archive::Format::TarGz.available() {
        return;
    }
    let home = Home::new("vice-ask");
    let note = home.file("trip/notes.txt", "packing list");
    let made = home.call("vice", VICE, "compress", json!({ "files": [note], "format": "tar.gz" }), true);
    let archive = made["structuredContent"]["made"].as_str().unwrap().to_string();
    // The whole conversation runs before anything is looked at, so each answer gets a folder.
    let (refused, out) = (home.path().join("refused"), home.path().join("out"));
    let r = home.talk(VICE, &["mcp"], true, &[call(1, "vice_extract", json!({ "archive": archive, "into": refused })), reply(1, false), call(2, "vice_extract", json!({ "archive": archive, "into": out })), reply(2, true)]);
    assert!(r[1]["params"]["message"].as_str().unwrap().starts_with("Let an AI assistant extract an archive in Rivet Vice?"), "{}", r[1]);
    assert_eq!(text(&r[2]["result"]), "The person said no, so nothing changed in Rivet Vice.");
    assert!(!refused.exists());
    assert_eq!(r[4]["result"]["isError"], false, "{}", r[4]);
    assert_eq!(std::fs::read_to_string(out.join("notes.txt")).unwrap(), "packing list");
}
