//! `rivet-cinema mcp`: Rivet Cinema's tools for AI assistants, served by `rivet-tools` on
//! standard input and output, with no window. Each tool is declared once in `tools()`: what it
//! does, its arguments' schema and whether it reads, changes or destroys something. The AI Tools
//! page in Preferences lists the same tools. The rules are in docs/app-tools.md.
//!
//! What plays is the running window's, so the tools ask it over D-Bus: MPRIS, as the media keys
//! do, and Rivet Cinema's own calls beside it (`crate::mpris`).

use std::path::PathBuf;

use rivet_tools::{App, Tool, answer, refused};
use serde_json::{Value, json};

use crate::mpris::{self, Remote};

const INSTRUCTIONS: &str = "Tools for Rivet Cinema, a player for video and music files. now_playing says what is playing and how far in, and list_queue what comes after it. play_files plays files, folders or playlists, or adds them to the end of the queue, and opens Rivet Cinema if it isn't open. control_playback pauses, resumes, stops, skips and seeks in the Rivet Cinema that is open. Paths are absolute, and times are in seconds.";

const ACTIONS: [&str; 7] = ["play", "pause", "stop", "next", "previous", "seek_to", "seek_by"];

/// The tools, as Preferences lists them and the tool server serves them.
pub fn tools() -> Vec<Tool> {
    vec![
        Tool::reads("now_playing", "See what is playing", "Get the title, artist and file Rivet Cinema is playing, how far in it is and how long it is.", json!({ "type": "object", "properties": {}, "additionalProperties": false })),
        Tool::reads("list_queue", "List the queue", "See the files in Rivet Cinema's queue, in order, and which one is playing.", json!({ "type": "object", "properties": {}, "additionalProperties": false })),
        Tool::changes(
            "play_files",
            "Play files",
            "Play video or music files, folders or playlists in Rivet Cinema, or add them to the end of its queue.",
            json!({ "type": "object", "properties": { "files": { "type": "array", "items": { "type": "string" }, "minItems": 1, "description": "The files, folders and playlists, as absolute paths." }, "add": { "type": "boolean", "description": "Add them to the end of the queue and leave what is playing alone. Without it the first of them plays now." } }, "required": ["files"], "additionalProperties": false }),
        )
        .open_world(),
        Tool::changes(
            "control_playback",
            "Control playback",
            "Play, pause, stop, skip or seek in Rivet Cinema while it's open.",
            json!({ "type": "object", "properties": { "action": { "type": "string", "enum": ACTIONS }, "seconds": { "type": "number", "description": "For seek_to, seconds from the start. For seek_by, seconds forward, or back below zero." } }, "required": ["action"], "additionalProperties": false }),
        )
        .open_world(),
    ]
}

fn remote() -> Result<Remote, Value> {
    Remote::find().ok_or_else(|| refused("Rivet Cinema isn't open, so nothing is playing."))
}

fn failed(e: String) -> Value {
    refused(format!("Rivet Cinema didn't answer: {e}"))
}

/// `1:02:03`, or `2:03` under an hour.
fn clock(seconds: f64) -> String {
    let s = seconds.max(0.0) as u64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

fn now_playing() -> Result<Value, Value> {
    let p = remote()?.playing().map_err(failed)?;
    let data = json!({ "status": p.status.to_lowercase(), "title": p.title, "artist": p.artist, "album": p.album, "file": p.file, "position": p.position, "length": p.length, "volume": p.volume });
    if p.title.is_empty() && p.file.is_none() {
        return Ok(answer("Rivet Cinema is open with nothing playing.", data));
    }
    let by = if p.artist.is_empty() { String::new() } else { format!(" by {}", p.artist) };
    Ok(answer(format!("{}: {}{by}, {} of {}", p.status, p.title, clock(p.position), clock(p.length)), data))
}

fn list_queue() -> Result<Value, Value> {
    let (files, current) = remote()?.queue().map_err(failed)?;
    if files.is_empty() {
        return Ok(answer("The queue is empty.", json!({ "files": [], "current": null })));
    }
    let lines: Vec<String> = files.iter().enumerate().map(|(i, f)| format!("{}. {f}{}", i + 1, if Some(i) == current { " (playing)" } else { "" })).collect();
    Ok(answer(lines.join("\n"), json!({ "files": files, "current": current.map(|i| i + 1) })))
}

fn play_files(args: &Value) -> Result<Value, Value> {
    let files: Vec<PathBuf> = args["files"].as_array().map(|f| f.iter().filter_map(Value::as_str).map(PathBuf::from).collect()).unwrap_or_default();
    if files.is_empty() {
        return Err(refused("Give what to play as files, each an absolute path."));
    }
    if let Some(bad) = files.iter().find(|f| !f.is_absolute() || !f.exists()) {
        return Err(refused(format!("There's nothing at {}. Give each file as an absolute path.", bad.display())));
    }
    let add = args["add"].as_bool().unwrap_or(false);
    let done = json!({ "files": files, "added": add });
    if mpris::hand_over(&files, !add) {
        return Ok(answer(if add { "Added to Rivet Cinema's queue." } else { "Playing in Rivet Cinema." }, done));
    }
    let me = std::env::current_exe().map_err(|e| refused(format!("Rivet Cinema couldn't find its own program: {e}")))?;
    let args: Vec<String> = files.iter().map(|f| f.to_string_lossy().into_owned()).collect();
    rivet_xdg::launch::spawn(&me, &args).map_err(|e| refused(format!("Rivet Cinema couldn't be opened: {e}")))?;
    Ok(answer("Opened Rivet Cinema and started playing.", done))
}

fn control_playback(args: &Value) -> Result<Value, Value> {
    let action = args["action"].as_str().unwrap_or("");
    if !ACTIONS.contains(&action) {
        return Err(refused(format!("Give action as one of {}.", ACTIONS.join(", "))));
    }
    let seconds = args["seconds"].as_f64();
    if action.starts_with("seek") && seconds.is_none() {
        return Err(refused(format!("Give seconds for {action}.")));
    }
    remote()?.control(action, seconds.unwrap_or(0.0)).map_err(failed)?;
    Ok(answer("Done.", json!({ "action": action })))
}

fn call(name: &str, args: &Value) -> Value {
    let done = match name {
        "now_playing" => now_playing(),
        "list_queue" => list_queue(),
        "play_files" => play_files(args),
        "control_playback" => control_playback(args),
        other => Err(refused(format!("There's no tool called {other}."))),
    };
    match done {
        Ok(v) | Err(v) => v,
    }
}

/// The app's tools with the code that runs them.
pub fn app() -> App<'static> {
    App::new("cinema", "rivet-cinema", "Rivet Cinema", env!("CARGO_PKG_VERSION"), INSTRUCTIONS, tools(), call)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_tools::{Effect, Provider};

    #[test]
    fn lists_its_tools_with_their_effects() {
        let listed = app().with_switches(rivet_tools::Switches::default()).list();
        let effects: Vec<(&str, Effect)> = listed.iter().map(|t| (t["name"].as_str().unwrap(), Effect::of(t))).collect();
        assert_eq!(effects, [("cinema_now_playing", Effect::Reads), ("cinema_list_queue", Effect::Reads), ("cinema_play_files", Effect::Changes), ("cinema_control_playback", Effect::Changes)]);
    }

    #[test]
    fn times_read_as_a_clock() {
        assert_eq!((clock(123.9), clock(3723.0), clock(-1.0)), ("2:03".into(), "1:02:03".into(), "0:00".into()));
    }
}
