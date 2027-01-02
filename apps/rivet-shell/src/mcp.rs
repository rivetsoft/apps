//! `rivet-shell mcp`: Rivet Shell's tools for AI assistants, served by `rivet-tools` on standard input
//! and output. Each tool is declared once in `tools()`: what it does, its arguments' schema and
//! whether it reads, changes or destroys something. The AI Tools page in Settings lists the same
//! tools. The rules are in docs/app-tools.md.
//!
//! Every one works on the running shell, over the socket `rivet-shell msg` uses: `ask status` is
//! answered with the shell's state, and a change is the same message a key sends. Notifications
//! can hold sign-in codes, so reading them asks first. The clipboard history, log out, restart
//! and shut down aren't here.

use std::path::Path;
use std::time::{Duration, Instant};

use rivet_tools::{App, Tool, answer, refused};
use serde_json::{Value, json};

use crate::ipc;

const INSTRUCTIONS: &str = "Tools for Rivet Shell, the person's desktop: its panel, quick settings and wallpaper. status has the volume, screen brightness, what is playing, the network, the battery, and whether Do Not Disturb, night light and keep awake are on. list_notifications has the notifications still in the panel's list; it asks the person first, since they can hold sign-in codes. set_volume, set_brightness, control_media, turn and set_wallpaper change one of them, and lock_screen locks the screen, which only the person can unlock.";

/// How long a change has to show in the shell's status.
const SHOWS: Duration = Duration::from_secs(3);

/// The tools, as Settings lists them and the tool server serves them.
pub fn tools() -> Vec<Tool> {
    let none = json!({ "type": "object", "properties": {}, "additionalProperties": false });
    vec![
        Tool::reads("status", "See the desktop's status", "See the volume, brightness, what is playing, the network, the battery, and whether Do Not Disturb, night light and keep awake are on.", none.clone()),
        Tool::reads_private("list_notifications", "Read notifications", "Read the notifications in the panel's list, latest first.", json!({ "type": "object", "properties": { "limit": { "type": "integer", "minimum": 1, "maximum": 60, "description": "How many. 20 unless said." } }, "additionalProperties": false })),
        Tool::changes(
            "set_volume",
            "Set the volume",
            "Set how loud the computer is, or mute it.",
            json!({ "type": "object", "properties": { "level": { "type": "integer", "minimum": 0, "maximum": 100, "description": "The volume, in percent." }, "muted": { "type": "boolean", "description": "Mute or unmute." } }, "additionalProperties": false }),
        )
        .open_world(),
        Tool::changes("set_brightness", "Set the brightness", "Set how bright the computer's own screen is.", json!({ "type": "object", "properties": { "level": { "type": "integer", "minimum": 1, "maximum": 100, "description": "The brightness, in percent." } }, "required": ["level"], "additionalProperties": false })).open_world(),
        Tool::changes(
            "control_media",
            "Control what is playing",
            "Play, pause, stop or skip in the player the panel shows.",
            json!({ "type": "object", "properties": { "action": { "type": "string", "enum": ["play", "pause", "stop", "next", "previous"] } }, "required": ["action"], "additionalProperties": false }),
        )
        .open_world(),
        Tool::changes(
            "turn",
            "Turn a quick setting on or off",
            "Turn Do Not Disturb, night light or keep awake on or off.",
            json!({ "type": "object", "properties": { "setting": { "type": "string", "enum": ["do_not_disturb", "night_light", "keep_awake"] }, "on": { "type": "boolean" } }, "required": ["setting", "on"], "additionalProperties": false }),
        )
        .open_world(),
        Tool::changes(
            "set_wallpaper",
            "Change the wallpaper",
            "Put a picture on the desktop, and update any colors made from the wallpaper.",
            json!({ "type": "object", "properties": { "file": { "type": "string", "description": "The picture (JPEG, PNG or WebP), as an absolute path." }, "pick": { "type": "string", "enum": ["random", "next", "previous"], "description": "One from the person's wallpaper folder, in place of file." } }, "additionalProperties": false }),
        )
        .open_world(),
        Tool::changes("lock_screen", "Lock the screen", "Lock the screen, the same way the person's lock key does.", none).open_world(),
    ]
}

/// What the running shell answers to `ask WHAT`.
fn ask(what: &str) -> Result<Value, Value> {
    if !ipc::running() {
        return Err(refused("Rivet Shell isn't running in this session."));
    }
    let text = ipc::ask(&format!("ask {what}")).map_err(|_| refused("The running Rivet Shell didn't answer. If it was updated lately, it answers once the person signs in again."))?;
    serde_json::from_str(&text).map_err(|e| refused(format!("Rivet Shell's answer couldn't be read: {e}")))
}

fn status() -> Result<Value, Value> {
    ask("status")
}

fn list_notifications(args: &Value) -> Result<Value, Value> {
    let limit = args["limit"].as_u64().unwrap_or(20).clamp(1, 60) as usize;
    let all = ask("notifications")?.as_array().cloned().unwrap_or_default();
    let total = all.len();
    if total == 0 {
        return Ok(answer("There are no notifications.", json!({ "notifications": [], "total": 0 })));
    }
    let shown: Vec<Value> = all.into_iter().take(limit).collect();
    let word = |n: &Value, k: &str| n[k].as_str().unwrap_or("").to_string();
    let lines: Vec<String> = shown.iter().map(|n| [format!("{}, {}: {}", word(n, "at"), word(n, "app"), word(n, "title")), word(n, "text")].into_iter().filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n")).collect();
    Ok(answer(lines.join("\n\n"), json!({ "notifications": shown, "total": total })))
}

fn send(line: &str) -> Result<(), Value> {
    ipc::send(line).map_err(|e| refused(format!("Rivet Shell couldn't be told: {e}")))
}

/// Waits for a change to show in the shell's status; whether it did.
fn shows(is: impl Fn(&Value) -> bool) -> bool {
    let start = Instant::now();
    loop {
        if status().is_ok_and(|s| is(&s)) {
            return true;
        }
        if start.elapsed() > SHOWS {
            return false;
        }
        std::thread::sleep(Duration::from_millis(150));
    }
}

fn clock(seconds: u64) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// The status as lines.
fn words(s: &Value) -> String {
    let mut lines = Vec::new();
    let level = |v: &Value| format!("{}%{}", v["level"], if v["muted"] == true { ", muted" } else { "" });
    if s["volume"].is_object() {
        lines.push(format!("Volume: {}", level(&s["volume"])));
    }
    if s["microphone"].is_object() {
        lines.push(format!("Microphone: {}", level(&s["microphone"])));
    }
    if let Some(b) = s["brightness"].as_u64() {
        lines.push(format!("Brightness: {b}%"));
    }
    let m = &s["media"];
    if m.is_object() {
        let by = m["artist"].as_str().filter(|a| !a.is_empty()).map(|a| format!(" by {a}")).unwrap_or_default();
        let at = m["length"].as_u64().filter(|l| *l > 0).map(|l| format!(", {} of {}", clock(m["position"].as_u64().unwrap_or(0)), clock(l))).unwrap_or_default();
        lines.push(format!("{}: {}{by} in {}{at}", if m["playing"] == true { "Playing" } else { "Paused" }, m["title"].as_str().unwrap_or(""), m["player"].as_str().unwrap_or("")));
    } else {
        lines.push("Nothing is playing.".into());
    }
    lines.push(format!("Network: {}", s["network"].as_str().unwrap_or("not connected")));
    if s["battery"].is_object() {
        lines.push(format!("Battery: {}%{}", s["battery"]["level"], if s["battery"]["charging"] == true { ", charging" } else { "" }));
    }
    for (key, name) in SETTINGS {
        lines.push(format!("{name}: {}", if s[key] == true { "on" } else { "off" }));
    }
    lines.join("\n")
}

/// The quick settings a tool turns on or off: the key in the status, and the name people see.
const SETTINGS: [(&str, &str); 3] = [("do_not_disturb", "Do Not Disturb"), ("night_light", "Night light"), ("keep_awake", "Keep awake")];

fn set_volume(args: &Value) -> Result<Value, Value> {
    let s = status()?;
    let (level, muted) = (args["level"].as_u64().map(|l| l.min(100)), args["muted"].as_bool());
    if level.is_none() && muted.is_none() {
        return Err(refused("Give level, muted or both."));
    }
    if !s["volume"].is_object() {
        return Err(refused("There's no sound output to set."));
    }
    if let Some(l) = level {
        send(&format!("volume {l}"))?;
    }
    if let Some(m) = muted {
        send(if m { "volume mute on" } else { "volume mute off" })?;
    }
    let done = |s: &Value| level.is_none_or(|l| s["volume"]["level"] == l) && muted.is_none_or(|m| s["volume"]["muted"] == m);
    if !shows(done) {
        return Err(refused("The volume didn't change."));
    }
    let text = match (level, muted) {
        (Some(l), Some(true)) => format!("The volume is {l}%, muted."),
        (Some(l), _) => format!("The volume is {l}%."),
        (None, Some(true)) => "The sound is muted.".into(),
        (None, _) => "The sound is on.".into(),
    };
    Ok(answer(text, json!({ "level": level, "muted": muted })))
}

fn set_brightness(args: &Value) -> Result<Value, Value> {
    let level = args["level"].as_u64().ok_or_else(|| refused("Give level, from 1 to 100."))?.clamp(1, 100);
    if status()?["brightness"].is_null() {
        return Err(refused("This computer has no screen whose brightness Rivet Shell can set."));
    }
    if cfg!(target_os = "linux") && !crate::sys::has("brightnessctl") {
        return Err(refused("Rivet Shell changes the brightness with brightnessctl, which isn't installed on this computer."));
    }
    send(&format!("brightness {level}"))?;
    // A backlight has steps of its own, so it can settle a little beside what was asked.
    if !shows(|s| s["brightness"].as_u64().is_some_and(|b| b.abs_diff(level) <= 2)) {
        return Err(refused("The brightness didn't change."));
    }
    Ok(answer(format!("The brightness is {level}%."), json!({ "level": level })))
}

fn control_media(args: &Value) -> Result<Value, Value> {
    let action = args["action"].as_str().unwrap_or("");
    if !["play", "pause", "stop", "next", "previous"].contains(&action) {
        return Err(refused("Give action as play, pause, stop, next or previous."));
    }
    if !status()?["media"].is_object() {
        return Err(refused("Nothing is open that plays."));
    }
    send(&format!("media {action}"))?;
    Ok(answer("Done. status has what is playing now.", json!({ "action": action })))
}

fn turn(args: &Value) -> Result<Value, Value> {
    let key = args["setting"].as_str().unwrap_or("");
    let Some((_, name)) = SETTINGS.iter().find(|(k, _)| *k == key) else { return Err(refused("Give setting as do_not_disturb, night_light or keep_awake.")) };
    let on = args["on"].as_bool().ok_or_else(|| refused("Give on as true or false."))?;
    let word = if on { "on" } else { "off" };
    status()?;
    let command = match key {
        "do_not_disturb" => "dnd",
        "night_light" => "night-light",
        _ => "keep-awake",
    };
    send(&format!("{command} {word}"))?;
    if !shows(|s| s[key] == on) {
        return Err(refused(format!("{name} couldn't be turned {word} here.")));
    }
    Ok(answer(format!("{name} is {word}."), json!({ "setting": key, "on": on })))
}

fn set_wallpaper(args: &Value) -> Result<Value, Value> {
    let before = status()?["wallpaper"].clone();
    let what = match (args["file"].as_str(), args["pick"].as_str()) {
        (Some(f), None) => {
            let p = Path::new(f);
            let kind = p.extension().and_then(|e| e.to_str()).is_some_and(|e| ["jpg", "jpeg", "png", "webp"].contains(&e.to_ascii_lowercase().as_str()));
            if !p.is_absolute() || !kind || !p.is_file() || f.trim() != f || f.contains('\n') {
                return Err(refused(format!("There's no picture at {f}. Give a JPEG, PNG or WebP file as an absolute path.")));
            }
            f.to_string()
        }
        (None, Some(p)) if ["random", "next", "previous"].contains(&p) => p.to_string(),
        _ => return Err(refused("Give a picture as file, or pick as random, next or previous.")),
    };
    send(&format!("wallpaper {what}"))?;
    let file = args["file"].as_str();
    if !shows(|s| file.map_or(s["wallpaper"] != before, |f| s["wallpaper"] == f)) {
        return Err(refused("The wallpaper didn't change. The wallpaper folder may have no other picture."));
    }
    let now = status()?["wallpaper"].clone();
    Ok(answer(format!("The wallpaper is {}.", now.as_str().unwrap_or("")), json!({ "wallpaper": now })))
}

fn lock_screen() -> Result<Value, Value> {
    status()?;
    send("lock")?;
    if !shows(|s| s["locked"] == true) {
        return Err(refused("The screen didn't lock."));
    }
    Ok(answer("The screen is locked.", json!({ "locked": true })))
}

fn call(name: &str, args: &Value) -> Value {
    let done = match name {
        "status" => status().map(|s| answer(words(&s), s)),
        "list_notifications" => list_notifications(args),
        "set_volume" => set_volume(args),
        "set_brightness" => set_brightness(args),
        "control_media" => control_media(args),
        "turn" => turn(args),
        "set_wallpaper" => set_wallpaper(args),
        "lock_screen" => lock_screen(),
        other => Err(refused(format!("There's no tool called {other}."))),
    };
    match done {
        Ok(v) | Err(v) => v,
    }
}

/// The app's tools with the code that runs them.
pub fn app() -> App<'static> {
    App::new("shell", "rivet-shell", "Rivet Shell", env!("CARGO_PKG_VERSION"), INSTRUCTIONS, tools(), call)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_tools::{Effect, Provider};

    #[test]
    fn lists_its_tools_with_their_effects() {
        let listed = app().with_switches(rivet_tools::Switches::default()).list();
        let names: Vec<&str> = listed.iter().map(|t| t["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["shell_status", "shell_list_notifications", "shell_set_volume", "shell_set_brightness", "shell_control_media", "shell_turn", "shell_set_wallpaper", "shell_lock_screen"]);
        assert!(listed.iter().skip(2).all(|t| Effect::of(t) == Effect::Changes) && Effect::of(&listed[0]) == Effect::Reads && Effect::of(&listed[1]) == Effect::ReadsPrivate);
    }

    #[test]
    fn says_the_status_in_lines() {
        let s = json!({ "volume": { "level": 40, "muted": true }, "media": { "title": "Song one", "artist": "Test Band", "player": "Rivet Cinema", "playing": true, "position": 63, "length": 200 }, "network": "Wi-Fi, Home", "battery": { "level": 80, "charging": true }, "night_light": true });
        assert_eq!(words(&s), "Volume: 40%, muted\nPlaying: Song one by Test Band in Rivet Cinema, 1:03 of 3:20\nNetwork: Wi-Fi, Home\nBattery: 80%, charging\nDo Not Disturb: off\nNight light: on\nKeep awake: off");
    }
}
