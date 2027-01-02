//! `rivet-longshot mcp`: Rivet Long Shot's tools for AI assistants, served by `rivet-tools` on
//! standard input and output, with no window. Each tool is declared once in `tools()`: what it
//! does, its arguments' schema and whether it reads, changes or destroys something. The AI Tools
//! page in Preferences lists the same tools. The rules are in docs/app-tools.md.
//!
//! The tools work on picture files as the window does: a folder's pictures in Rivet Files'
//! order (`folder`), a picture's details (`rivet_media::picture`), and a turn saved into the
//! file (`save`), which keeps every pixel. `open_picture` is the one that opens a window.

use std::path::PathBuf;

use rivet_media::picture::{self, Orient};
use rivet_tools::{App, Tool, answer, refused};
use serde_json::{Value, json};

use crate::folder::{self, Order, SortKey};
use crate::save::{self, How};

const INSTRUCTIONS: &str = "Tools for Rivet Long Shot, a picture viewer. Paths are absolute. list_pictures gives a folder's pictures in the order the viewer steps through them, and read_details one picture's size, format and what the camera wrote down. turn_picture turns or flips a picture and saves it that way in its file, keeping every pixel. open_picture shows a picture to the person in a window.";

/// The most pictures one list gives.
const MOST: usize = 500;

fn path_arg(about: &str) -> Value {
    json!({ "type": "string", "description": about })
}

/// The tools, as Preferences lists them and the tool server serves them.
pub fn tools() -> Vec<Tool> {
    vec![
        Tool::reads(
            "list_pictures",
            "List a folder's pictures",
            "The pictures in a folder, in the order the viewer steps through them, each with its size and when it was changed.",
            json!({ "type": "object", "properties": { "folder": path_arg("The folder's absolute path."), "sort": { "type": "string", "enum": ["name", "size", "type", "modified"], "description": "By name unless said." }, "descending": { "type": "boolean" }, "limit": { "type": "integer", "minimum": 1, "maximum": MOST, "description": "How many. 100 unless said." } }, "required": ["folder"], "additionalProperties": false }),
        ),
        Tool::reads(
            "read_details",
            "Read a picture's details",
            "A picture's size in pixels, format, colors, frames and what the camera wrote down: when, the camera, the lens, the exposure and the place.",
            json!({ "type": "object", "properties": { "path": path_arg("The picture's absolute path.") }, "required": ["path"], "additionalProperties": false }),
        ),
        Tool::changes(
            "turn_picture",
            "Turn or flip a picture",
            "Turn a picture a quarter turn, upside down, or flip it, and save it that way in its file. Every pixel is kept, and turning it back undoes it.",
            json!({ "type": "object", "properties": { "path": path_arg("The picture's absolute path."), "turn": { "type": "string", "enum": ["right", "left", "upside_down", "flip_across", "flip_down"], "description": "right and left are quarter turns; flip_across swaps left and right; flip_down swaps top and bottom." } }, "required": ["path", "turn"], "additionalProperties": false }),
        ),
        Tool::changes(
            "open_picture",
            "Open a picture in Rivet Long Shot",
            "Show a picture to the person in a Rivet Long Shot window, with the rest of its folder to step through.",
            json!({ "type": "object", "properties": { "path": path_arg("The picture's absolute path."), "slideshow": { "type": "boolean", "description": "Start a slideshow of the folder from this picture." } }, "required": ["path"], "additionalProperties": false }),
        )
        .idempotent()
        .open_world(),
    ]
}

/// The absolute path in the argument `key`, or the refusal that says what to send.
fn path(args: &Value, key: &str) -> Result<PathBuf, Value> {
    let p = PathBuf::from(args[key].as_str().unwrap_or(""));
    if p.is_absolute() { Ok(p) } else { Err(refused(format!("Give {key} as an absolute path, such as /home/me/Pictures/cat.jpg."))) }
}

/// A picture file at the argument `path`.
fn picture_at(args: &Value) -> Result<PathBuf, Value> {
    let p = path(args, "path")?;
    if !p.is_file() {
        return Err(refused(format!("There's no file at {}.", p.display())));
    }
    if !picture::is_picture(&p) {
        return Err(refused(format!("{} isn't a picture Rivet Long Shot opens.", p.display())));
    }
    Ok(p)
}

fn seconds(t: Option<std::time::SystemTime>) -> u64 {
    t.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs())
}

fn list_pictures(args: &Value) -> Result<Value, Value> {
    let dir = path(args, "folder")?;
    if !dir.is_dir() {
        return Err(refused(format!("There's no folder at {}.", dir.display())));
    }
    let sort = args["sort"].as_str().unwrap_or("name");
    let Some(key) = SortKey::parse(sort) else { return Err(refused(format!("Pictures can't be sorted by {sort}. Use name, size, type or modified."))) };
    let order = Order { key, desc: args["descending"].as_bool().unwrap_or(false) };
    let limit = args["limit"].as_u64().unwrap_or(100).clamp(1, MOST as u64) as usize;
    let all = folder::list(&dir, None, order, &rivet_xdg::mime::MimeDb::load());
    if all.is_empty() {
        return Ok(answer(format!("There are no pictures in {}.", dir.display()), json!({ "folder": dir, "pictures": [], "total": 0 })));
    }
    let shown: Vec<&folder::Item> = all.iter().take(limit).collect();
    let mut lines: Vec<String> = shown.iter().map(|i| format!("{} ({} bytes)", i.name, i.size)).collect();
    if all.len() > shown.len() {
        lines.push(format!("… and {} more. Ask with a higher limit for them.", all.len() - shown.len()));
    }
    let data: Vec<Value> = shown.iter().map(|i| json!({ "path": i.path, "name": i.name, "bytes": i.size, "modified": seconds(i.modified), "type": i.mime })).collect();
    Ok(answer(lines.join("\n"), json!({ "folder": dir, "pictures": data, "total": all.len() })))
}

fn read_details(args: &Value) -> Result<Value, Value> {
    let p = picture_at(args)?;
    // Small frames: the details are wanted, not the pixels.
    let pic = picture::decode(&p, 64).map_err(|e| refused(format!("{} couldn't be read: {e}", p.display())))?;
    let meta = std::fs::metadata(&p).ok();
    let bytes = meta.as_ref().map_or(0, |m| m.len());
    let mut lines = vec![format!("{}: {} × {} pixels, {}, {bytes} bytes", p.file_name().unwrap_or_default().to_string_lossy(), pic.width, pic.height, pic.format)];
    if let Some(c) = &pic.color {
        lines.push(c.clone());
    }
    if pic.animated() {
        lines.push(format!("{} frames", pic.frames.len()));
    }
    lines.extend(pic.exif.iter().map(|(k, v)| format!("{k}: {v}")));
    let can_turn = save::how(&p, pic.animated()) != How::No;
    let details: serde_json::Map<String, Value> = pic.exif.iter().map(|(k, v)| (k.clone(), json!(v))).collect();
    Ok(answer(
        lines.join("\n"),
        json!({ "path": p, "width": pic.width, "height": pic.height, "format": pic.format, "color": pic.color, "transparency": pic.alpha, "frames": pic.frames.len(), "bytes": bytes, "modified": seconds(meta.and_then(|m| m.modified().ok())), "can_be_turned": can_turn, "details": details }),
    ))
}

fn turn_picture(args: &Value) -> Result<Value, Value> {
    let p = picture_at(args)?;
    let turn = match args["turn"].as_str().unwrap_or("") {
        "right" => Orient::default().turned_right(),
        "left" => Orient::default().turned_left(),
        "upside_down" => Orient::default().turned_right().turned_right(),
        "flip_across" => Orient::default().flipped_across(),
        "flip_down" => Orient::default().flipped_down(),
        other => return Err(refused(format!("A picture can't be turned {other:?}. Use right, left, upside_down, flip_across or flip_down."))),
    };
    let pic = picture::decode(&p, 64).map_err(|e| refused(format!("{} couldn't be read: {e}", p.display())))?;
    if save::how(&p, pic.animated()) == How::No {
        return Err(refused(format!("{} can only be turned for viewing: its kind of picture can't be saved turned. JPEG, PNG, WebP, TIFF, BMP, QOI, TGA and PNM pictures can.", p.display())));
    }
    save::save(&p, pic.orient, turn, pic.animated()).map_err(|e| refused(format!("{} wasn't changed: {e}", p.display())))?;
    let (w, h) = if turn.swaps() { (pic.height, pic.width) } else { (pic.width, pic.height) };
    Ok(answer(format!("Turned {} and saved it. It is now {w} × {h} pixels.", p.display()), json!({ "path": p, "width": w, "height": h })))
}

fn open_picture(args: &Value) -> Result<Value, Value> {
    let p = picture_at(args)?;
    let me = std::env::current_exe().map_err(|e| refused(format!("Rivet Long Shot couldn't find its own program: {e}")))?;
    let mut words = vec![p.to_string_lossy().into_owned()];
    if args["slideshow"].as_bool().unwrap_or(false) {
        words.insert(0, "--slideshow".into());
    }
    rivet_xdg::launch::spawn(&me, &words).map_err(|e| refused(format!("Rivet Long Shot's window couldn't be opened: {e}")))?;
    Ok(answer(format!("Opened {} in Rivet Long Shot.", p.display()), json!({ "opened": p })))
}

fn call(name: &str, args: &Value) -> Value {
    let done = match name {
        "list_pictures" => list_pictures(args),
        "read_details" => read_details(args),
        "turn_picture" => turn_picture(args),
        "open_picture" => open_picture(args),
        other => Err(refused(format!("There's no tool called {other}."))),
    };
    match done {
        Ok(v) | Err(v) => v,
    }
}

/// The app's tools with the code that runs them.
pub fn app() -> App<'static> {
    App::new("longshot", "rivet-longshot", "Rivet Long Shot", env!("CARGO_PKG_VERSION"), INSTRUCTIONS, tools(), call)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_tools::Provider;
    use std::path::Path;

    fn png(path: &Path, w: u32, h: u32) {
        image::RgbImage::from_fn(w, h, |x, _| image::Rgb([if x == 0 { 255 } else { 0 }, 0, 0])).save(path).unwrap();
    }

    #[test]
    fn lists_its_tools_with_their_effects() {
        let listed = app().with_switches(rivet_tools::Switches::default()).list();
        let names: Vec<&str> = listed.iter().map(|t| t["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["longshot_list_pictures", "longshot_read_details", "longshot_turn_picture", "longshot_open_picture"]);
        assert_eq!(listed.iter().map(rivet_tools::Effect::of).collect::<Vec<_>>(), [rivet_tools::Effect::Reads, rivet_tools::Effect::Reads, rivet_tools::Effect::Changes, rivet_tools::Effect::Changes]);
    }

    #[test]
    fn lists_reads_and_turns_pictures() {
        let dir = rivet_app::test::TempDir::new("longshot-tools");
        for name in ["page 10.png", "page 2.png", ".hidden.png"] {
            png(&dir.path().join(name), 4, 2);
        }
        std::fs::write(dir.path().join("notes.txt"), "not a picture").unwrap();
        let r = call("list_pictures", &json!({ "folder": dir.path() }));
        let names: Vec<&str> = r["structuredContent"]["pictures"].as_array().unwrap().iter().map(|p| p["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["page 2.png", "page 10.png"], "numbers count as numbers, and hidden files and other files are left out");
        assert!(Path::new(r["structuredContent"]["pictures"][0]["path"].as_str().unwrap()).starts_with(dir.path()));
        assert_eq!(call("list_pictures", &json!({ "folder": "Pictures" }))["isError"], true);
        let two = dir.path().join("page 2.png");
        let r = call("read_details", &json!({ "path": two }));
        assert_eq!((r["structuredContent"]["width"].as_u64(), r["structuredContent"]["height"].as_u64(), r["structuredContent"]["format"].as_str()), (Some(4), Some(2), Some("PNG")));
        assert_eq!(r["structuredContent"]["can_be_turned"], true);
        // A quarter turn right: the red left edge becomes the top edge.
        let r = call("turn_picture", &json!({ "path": two, "turn": "right" }));
        assert_eq!((r["structuredContent"]["width"].as_u64(), r["structuredContent"]["height"].as_u64()), (Some(2), Some(4)), "{r}");
        let turned = image::open(&two).unwrap().to_rgb8();
        assert_eq!((turned.width(), turned.height()), (2, 4));
        assert!(turned.get_pixel(0, 0).0 == [255, 0, 0] && turned.get_pixel(1, 0).0 == [255, 0, 0] && turned.get_pixel(0, 1).0 == [0, 0, 0]);
        assert_eq!(call("turn_picture", &json!({ "path": two, "turn": "sideways" }))["isError"], true);
        assert_eq!(call("read_details", &json!({ "path": dir.path().join("notes.txt") }))["isError"], true);
    }
}
