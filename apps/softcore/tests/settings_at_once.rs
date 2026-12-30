//! `softcore settings set` run by several programs at once (Settings and a terminal): every
//! change is kept, along with the comments and the keys it doesn't know.

use std::process::{Command, Stdio};

#[test]
fn changes_made_at_once_are_all_kept() {
    let dir = std::env::temp_dir().join(format!("softcore-settings-at-once-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let settings = dir.join("settings");
    std::fs::write(&settings, "# mine\nsomething_newer = 7\n").unwrap();
    let keys = ["numlock", "left_handed", "tap_and_drag", "middle_click_paste", "disable_while_typing", "layout_per_window", "tap_to_click", "natural_scroll"];
    let running: Vec<_> = keys.iter().map(|k| Command::new(env!("CARGO_BIN_EXE_softcore")).args(["settings", "set", k, "true"]).env("SOFTCORE_CONFIG", &settings).stdout(Stdio::null()).spawn().unwrap()).collect();
    for mut r in running {
        assert!(r.wait().unwrap().success());
    }
    let text = std::fs::read_to_string(&settings).unwrap();
    assert!(text.starts_with("# mine\nsomething_newer = 7\n"), "{text}");
    for k in keys {
        assert!(text.contains(&format!("{k}=true")), "{k} was lost:\n{text}");
    }
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1, "a file was left behind");
    let _ = std::fs::remove_dir_all(&dir);
}
