//! `rivet-snip mcp`: Rivet Snip's tools for AI assistants, served by `rivet-tools` on standard
//! input and output, with no window. Each tool is declared once in `tools()`: what it does, its
//! arguments' schema and whether it reads, changes or destroys something. The AI Tools page in
//! Preferences lists the same tools. The rules are in docs/app-tools.md.
//!
//! A screenshot is taken as `rivet-snip capture` takes one, and saved where Save puts it. A
//! recording is `rivet-snip record`'s own program, so its stop control is on the panel and the
//! person sees that the screen is being recorded.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use rivet_i18n::t;
use rivet_tools::{App, Tool, answer, refused};
use serde_json::{Value, json};

use crate::capture;
use crate::record::{self, Kind, Options, Target};
use crate::settings::Settings;

const INSTRUCTIONS: &str = "Tools for Rivet Snip, which takes screenshots and records the screen. take_screenshot saves a picture of the whole screen and answers with its file, which you can read if you can read files; with open it also opens in Rivet Snip for the person to crop and draw on. start_recording records the screen, or a window or region the person chooses, until stop_recording or until the person stops it from the panel. list_captures has the screenshots and recordings already saved, the newest first. Each shows whatever is on the person's screen, so take one only when they want it.";

/// How long stop_recording waits for the file to be finished.
const FINISH: Duration = Duration::from_secs(30);

/// The tools, as Preferences lists them and the tool server serves them.
pub fn tools() -> Vec<Tool> {
    vec![
        Tool::reads(
            "list_captures",
            "List screenshots and recordings",
            "The screenshots and screen recordings saved on this computer, the newest first.",
            json!({ "type": "object", "properties": { "kind": { "type": "string", "enum": ["screenshots", "recordings"], "description": "Only these. Both unless said." }, "limit": { "type": "integer", "minimum": 1, "maximum": 100, "description": "How many. 20 unless said." } }, "additionalProperties": false }),
        ),
        Tool::changes(
            "take_screenshot",
            "Take a screenshot",
            "Save a picture of the whole screen with the other screenshots.",
            json!({ "type": "object", "properties": { "delay": { "type": "number", "minimum": 0, "maximum": 30, "description": "Seconds to wait first. None unless said." }, "open": { "type": "boolean", "description": "Open it in Rivet Snip too, for the person to crop and mark up." } }, "additionalProperties": false }),
        )
        .open_world(),
        Tool::changes("open_picture", "Open a picture in Rivet Snip", "Open a picture in Rivet Snip's window, for the person to crop and mark up.", json!({ "type": "object", "properties": { "file": { "type": "string", "description": "The picture (PNG, JPEG or WebP), as an absolute path." } }, "required": ["file"], "additionalProperties": false })).open_world(),
        Tool::changes(
            "start_recording",
            "Record the screen",
            "Record the screen, or a window or region the person chooses, with sound if asked for.",
            json!({ "type": "object", "properties": { "what": { "type": "string", "enum": ["screen", "window", "region"], "description": "The screen unless said. The person chooses the window or drags the region." }, "microphone": { "type": "boolean", "description": "Record the microphone too." }, "computer_sound": { "type": "boolean", "description": "Record what the computer plays too." }, "format": { "type": "string", "enum": ["mp4", "webm"], "description": "mp4 unless said." } }, "additionalProperties": false }),
        )
        .open_world(),
        Tool::changes("stop_recording", "Stop recording the screen", "End the recording Rivet Snip is making and save it in Videos.", json!({ "type": "object", "properties": {}, "additionalProperties": false })).open_world(),
    ]
}

struct Saved {
    file: PathBuf,
    recording: bool,
    time: SystemTime,
    bytes: u64,
}

fn in_folder(dir: &Path, recording: bool, wanted: impl Fn(&str, &str) -> bool) -> Vec<Saved> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    entries
        .flatten()
        .filter_map(|e| {
            let file = e.path();
            let ext = file.extension()?.to_str()?.to_ascii_lowercase();
            let meta = file.metadata().ok().filter(|m| m.is_file() && wanted(&file.file_stem().unwrap_or_default().to_string_lossy(), &ext))?;
            Some(Saved { time: meta.modified().unwrap_or(SystemTime::UNIX_EPOCH), bytes: meta.len(), recording, file })
        })
        .collect()
}

/// The recordings in Videos, told from the other videos there by the name Rivet Snip gives them.
fn recordings() -> Vec<Saved> {
    let name = t!("record-file", date = "|");
    let (before, after) = name.split_once('|').unwrap_or((&name, ""));
    in_folder(&record::folder(), true, |stem, ext| ["mp4", "webm"].contains(&ext) && stem.starts_with(before) && stem.contains(after))
}

fn screenshots() -> Vec<Saved> {
    in_folder(&capture::folder(&Settings::load().save_dir), false, |_, ext| ["png", "jpg", "jpeg", "webp"].contains(&ext))
}

fn list_captures(args: &Value) -> Value {
    let kind = args["kind"].as_str().unwrap_or("");
    let limit = args["limit"].as_u64().unwrap_or(20).clamp(1, 100) as usize;
    let mut all = Vec::new();
    if kind != "recordings" {
        all.extend(screenshots());
    }
    if kind != "screenshots" {
        all.extend(recordings());
    }
    all.sort_by_key(|s| std::cmp::Reverse(s.time));
    let total = all.len();
    all.truncate(limit);
    if all.is_empty() {
        let what = if kind.is_empty() { "screenshots or recordings" } else { kind };
        return answer(format!("There are no {what} yet."), json!({ "captures": [], "total": 0 }));
    }
    let lines: Vec<String> = all.iter().map(|s| s.file.display().to_string()).collect();
    let data: Vec<Value> = all.iter().map(|s| json!({ "file": s.file, "kind": if s.recording { "recording" } else { "screenshot" }, "bytes": s.bytes, "saved": s.time.duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) })).collect();
    answer(lines.join("\n"), json!({ "captures": data, "total": total }))
}

/// Rivet Snip itself with these arguments, on its own, so it stays when the assistant goes.
fn start(args: &[String]) -> Result<(), Value> {
    let me = std::env::current_exe().map_err(|e| refused(format!("Rivet Snip couldn't find its own program: {e}")))?;
    rivet_xdg::launch::spawn(&me, args).map_err(|e| refused(format!("Rivet Snip couldn't be started: {e}")))
}

fn take_screenshot(args: &Value) -> Result<Value, Value> {
    let delay = args["delay"].as_f64().unwrap_or(0.0).clamp(0.0, 30.0);
    std::thread::sleep(Duration::from_secs_f64(delay));
    let picture = capture::screen().map_err(|e| refused(format!("The screenshot couldn't be taken: {e}")))?;
    let png = rivet_kit::png_bytes(&picture).map_err(|e| refused(format!("The screenshot couldn't be saved: {e}")))?;
    let dir = capture::folder(&Settings::load().save_dir);
    let file = capture::free(dir.join(capture::name_now()));
    std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&file, png)).map_err(|e| refused(format!("The screenshot couldn't be saved in {}: {e}", dir.display())))?;
    let open = args["open"].as_bool().unwrap_or(false);
    if open {
        start(&[file.to_string_lossy().into_owned()])?;
    }
    let and = if open { " and opened it in Rivet Snip" } else { "" };
    Ok(answer(format!("Saved a screenshot as {}{and}.", file.display()), json!({ "file": file, "width": picture.size[0], "height": picture.size[1], "opened": open })))
}

fn open_picture(args: &Value) -> Result<Value, Value> {
    let file = PathBuf::from(args["file"].as_str().unwrap_or(""));
    if !file.is_absolute() {
        return Err(refused("Give file as an absolute path, such as /home/me/Pictures/screen.png."));
    }
    capture::open(&file).map_err(|e| refused(format!("{e}.")))?;
    start(&[file.to_string_lossy().into_owned()])?;
    Ok(answer(format!("Opened {} in Rivet Snip.", file.display()), json!({ "opened": file })))
}

fn start_recording(args: &Value) -> Result<Value, Value> {
    if record::running() {
        return Err(refused("Rivet Snip is recording already. stop_recording ends that one."));
    }
    let on = |k: &str| args[k].as_bool().unwrap_or(false);
    let target = Target::from_name(args["what"].as_str().unwrap_or("screen"));
    let options = Options { target, microphone: on("microphone"), computer: on("computer_sound"), kind: if args["format"] == "webm" { Kind::Webm } else { Kind::Mp4 } };
    start(&options.args())?;
    // It listens as it starts and stops listening when it can't record, which its window explains.
    let begun = Instant::now();
    while !record::running() && begun.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(100));
    }
    std::thread::sleep(Duration::from_secs(1));
    if !record::running() {
        return Err(refused("The recording didn't start, or the person canceled it. If something is missing, Rivet Snip's window tells them what."));
    }
    let text = match target {
        Target::Screen => "Rivet Snip is recording the screen, once the person allows it if their desktop asks.",
        Target::Window => "Rivet Snip records the window the person chooses.",
        Target::Region => "Rivet Snip records the region the person drags.",
    };
    Ok(answer(format!("{text} stop_recording ends it, and so can the person from the panel."), json!({ "recording": target.name(), "microphone": options.microphone, "computer_sound": options.computer })))
}

fn stop_recording() -> Result<Value, Value> {
    let before: Vec<PathBuf> = recordings().into_iter().map(|s| s.file).collect();
    if !record::ask_to_stop() {
        return Err(refused("Rivet Snip isn't recording."));
    }
    let asked = Instant::now();
    while record::running() {
        if asked.elapsed() > FINISH {
            return Ok(answer("Stopped. The recording is still being saved; list_captures has it once it's done.", json!({ "stopped": true, "file": null })));
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    match recordings().into_iter().filter(|s| !before.contains(&s.file)).max_by_key(|s| s.time) {
        Some(s) => Ok(answer(format!("Saved the recording as {}.", s.file.display()), json!({ "stopped": true, "file": s.file, "bytes": s.bytes }))),
        None => Ok(answer("Stopped. Nothing had been recorded yet, so nothing was saved.", json!({ "stopped": true, "file": null }))),
    }
}

fn call(name: &str, args: &Value) -> Value {
    let done = match name {
        "list_captures" => Ok(list_captures(args)),
        "take_screenshot" => take_screenshot(args),
        "open_picture" => open_picture(args),
        "start_recording" => start_recording(args),
        "stop_recording" => stop_recording(),
        other => Err(refused(format!("There's no tool called {other}."))),
    };
    match done {
        Ok(v) | Err(v) => v,
    }
}

/// The app's tools with the code that runs them.
pub fn app() -> App<'static> {
    App::new("snip", "rivet-snip", "Rivet Snip", env!("CARGO_PKG_VERSION"), INSTRUCTIONS, tools(), call)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_tools::{Effect, Provider};

    #[test]
    fn lists_its_tools_with_their_effects() {
        let listed = app().with_switches(rivet_tools::Switches::default()).list();
        let effects: Vec<(&str, Effect)> = listed.iter().map(|t| (t["name"].as_str().unwrap(), Effect::of(t))).collect();
        assert_eq!(effects, [("snip_list_captures", Effect::Reads), ("snip_take_screenshot", Effect::Changes), ("snip_open_picture", Effect::Changes), ("snip_start_recording", Effect::Changes), ("snip_stop_recording", Effect::Changes)]);
    }
}
