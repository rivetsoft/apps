//! `rivet-vice mcp`: Rivet Vice's tools for AI assistants, served by `rivet-tools` on standard
//! input and output, with no window. Each tool is declared once in `tools()`: what it does, its
//! arguments' schema and whether it reads, changes or destroys something. The AI Tools page in
//! Preferences lists the same tools. The rules are in docs/app-tools.md.
//!
//! The work is `rivet-archive`'s, as the window's is. Extracting never writes over a file (a
//! name that is taken gets a number after it) and is held to the usual limit, since there is
//! nobody here to ask about an archive that unpacks to more.

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use rivet_archive::{Format, Limit};
use rivet_tools::{App, Tool, answer, refused};
use serde_json::{Value, json};

const INSTRUCTIONS: &str = "Tools for Rivet Vice, an archive manager. Paths on this computer are absolute; paths inside an archive are as list_archive gives them, with / between folders. list_archive shows what is in a zip, tar, 7z or other archive without unpacking it. extract takes all of it out, or only the paths named, and never writes over a file that is there. compress makes a new archive from files and folders.";

/// The most entries one list gives.
const MOST: usize = 1000;

/// The tools, as Preferences lists them and the tool server serves them.
pub fn tools() -> Vec<Tool> {
    vec![
        Tool::reads(
            "list_archive",
            "List what is in an archive",
            "See the files and folders in an archive, with their unpacked sizes, without extracting anything.",
            json!({ "type": "object", "properties": { "archive": { "type": "string", "description": "The archive's absolute path." }, "folder": { "type": "string", "description": "Only what is in this folder of the archive, and the folders under it." }, "limit": { "type": "integer", "minimum": 1, "maximum": MOST, "description": "How many entries. 200 unless said." } }, "required": ["archive"], "additionalProperties": false }),
        ),
        Tool::changes(
            "extract",
            "Extract an archive",
            "Take everything out of an archive, or only some of it, into a folder. Nothing already there is written over: a name that is taken gets a number after it.",
            json!({ "type": "object", "properties": { "archive": { "type": "string", "description": "The archive's absolute path." }, "into": { "type": "string", "description": "The folder to extract into, an absolute path. The archive's own folder unless said." }, "paths": { "type": "array", "items": { "type": "string" }, "description": "Only these, as list_archive gives them. A folder brings what is in it." } }, "required": ["archive"], "additionalProperties": false }),
        ),
        Tool::changes(
            "compress",
            "Make an archive",
            "Make a new archive from files and folders, and save it beside the first of them. The files stay where they are.",
            json!({ "type": "object", "properties": { "files": { "type": "array", "items": { "type": "string" }, "minItems": 1, "description": "The files and folders to put in it, as absolute paths." }, "format": { "type": "string", "enum": ["zip", "tar.gz", "tar.xz", "tar.zst", "7z"], "description": "zip unless said." } }, "required": ["files"], "additionalProperties": false }),
        ),
    ]
}

/// The absolute path in the argument `key`, or the refusal that says what to send.
fn path(args: &Value, key: &str) -> Result<PathBuf, Value> {
    let p = PathBuf::from(args[key].as_str().unwrap_or(""));
    if p.is_absolute() { Ok(p) } else { Err(refused(format!("Give {key} as an absolute path, such as /home/me/Downloads/photos.zip."))) }
}

/// The archive at the argument `archive`.
fn archive(args: &Value) -> Result<PathBuf, Value> {
    let a = path(args, "archive")?;
    if !a.is_file() {
        return Err(refused(format!("There's no file at {}.", a.display())));
    }
    if !rivet_archive::is_archive(&a) {
        return Err(refused(format!("{} isn't an archive Rivet Vice opens.", a.display())));
    }
    Ok(a)
}

fn list_archive(args: &Value) -> Result<Value, Value> {
    let a = archive(args)?;
    let all = rivet_archive::list(&a, &AtomicBool::new(false)).map_err(|e| refused(format!("{} couldn't be read: {e}", a.display())))?;
    let folder = args["folder"].as_str().unwrap_or("").trim_matches('/');
    let inside: Vec<&rivet_archive::Entry> = all.iter().filter(|e| folder.is_empty() || e.path.strip_prefix(folder).is_some_and(|rest| rest.starts_with('/'))).collect();
    let limit = args["limit"].as_u64().unwrap_or(200).clamp(1, MOST as u64) as usize;
    let (files, bytes) = (inside.iter().filter(|e| !e.dir).count(), inside.iter().map(|e| e.size).sum::<u64>());
    if inside.is_empty() {
        let what = if folder.is_empty() { format!("{} is empty.", a.display()) } else { format!("There's nothing in {folder} in {}.", a.display()) };
        return Ok(answer(what, json!({ "archive": a, "entries": [], "files": 0, "bytes": 0 })));
    }
    let mut lines: Vec<String> = inside.iter().take(limit).map(|e| if e.dir { format!("{}/", e.path) } else { format!("{} ({} bytes)", e.path, e.size) }).collect();
    if inside.len() > limit {
        lines.push(format!("… and {} more. Ask for a folder, or with a higher limit.", inside.len() - limit));
    }
    lines.push(format!("{files} files, {bytes} bytes unpacked."));
    let data: Vec<Value> = inside.iter().take(limit).map(|e| json!({ "path": e.path, "folder": e.dir, "bytes": e.size, "modified": e.modified })).collect();
    Ok(answer(lines.join("\n"), json!({ "archive": a, "entries": data, "total": inside.len(), "files": files, "bytes": bytes })))
}

fn extract(args: &Value) -> Result<Value, Value> {
    let a = archive(args)?;
    let into = match args.get("into").filter(|v| !v.is_null()) {
        Some(_) => path(args, "into")?,
        None => a.parent().map(PathBuf::from).unwrap_or_default(),
    };
    let paths: Vec<String> = args["paths"].as_array().map(|p| p.iter().filter_map(Value::as_str).map(|s| s.trim_matches('/').to_string()).filter(|s| !s.is_empty()).collect()).unwrap_or_default();
    std::fs::create_dir_all(&into).map_err(|e| refused(format!("The folder {} couldn't be made: {e}", into.display())))?;
    let go = AtomicBool::new(false);
    let failed = |e: String| {
        if e == rivet_archive::OVER_LIMIT {
            let most = Limit::USUAL;
            refused(format!("{} unpacks to more than {} bytes or {} files, so it was left. The person can extract it in Rivet Vice, which asks them first.", a.display(), most.bytes, most.files))
        } else {
            refused(format!("{} wasn't extracted: {e}", a.display()))
        }
    };
    if paths.is_empty() {
        let made = rivet_archive::extract_within(&a, &into, Limit::USUAL, &go, &rivet_archive::free_name).map_err(failed)?;
        return Ok(answer(format!("Extracted {} to {}.", a.display(), made.display()), json!({ "made": [made] })));
    }
    let made = rivet_archive::extract_some_within(&a, &paths, &into, Limit::USUAL, &go).map_err(failed)?;
    if made.is_empty() {
        return Err(refused(format!("None of those paths are in {}. list_archive has the paths.", a.display())));
    }
    Ok(answer(format!("Extracted {} from {} to:\n{}", made.len(), a.display(), made.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join("\n")), json!({ "made": made })))
}

fn compress(args: &Value) -> Result<Value, Value> {
    let files: Vec<PathBuf> = args["files"].as_array().map(|f| f.iter().filter_map(Value::as_str).map(PathBuf::from).collect()).unwrap_or_default();
    if files.is_empty() {
        return Err(refused("Give the files and folders to compress as files, each an absolute path."));
    }
    if let Some(bad) = files.iter().find(|f| !f.is_absolute() || !f.exists()) {
        return Err(refused(format!("There's nothing at {}. Give each file as an absolute path.", bad.display())));
    }
    let id = args["format"].as_str().unwrap_or("zip").trim_start_matches('.');
    let Some(format) = Format::ALL.into_iter().find(|f| f.ext().trim_start_matches('.') == id) else { return Err(refused(format!("Rivet Vice doesn't make {id} archives. Use zip, tar.gz, tar.xz, tar.zst or 7z."))) };
    if !format.available() {
        return Err(refused(format!("The program that makes {} archives isn't installed on this computer. zip archives need zip, tar archives tar, and 7z archives 7z.", format.ext())));
    }
    let dir = files[0].parent().map(PathBuf::from).unwrap_or_default();
    let made = rivet_archive::free_name(&dir, &dir.join(format!("{}{}", rivet_archive::suggest_name(&files), format.ext())));
    rivet_archive::compress(&files, &made, format, &AtomicBool::new(false)).map_err(|e| refused(format!("The archive wasn't made: {e}")))?;
    let bytes = std::fs::metadata(&made).map_or(0, |m| m.len());
    Ok(answer(format!("Made {} ({bytes} bytes).", made.display()), json!({ "made": made, "bytes": bytes })))
}

fn call(name: &str, args: &Value) -> Value {
    let done = match name {
        "list_archive" => list_archive(args),
        "extract" => extract(args),
        "compress" => compress(args),
        other => Err(refused(format!("There's no tool called {other}."))),
    };
    match done {
        Ok(v) | Err(v) => v,
    }
}

/// The app's tools with the code that runs them.
pub fn app() -> App<'static> {
    App::new("vice", "rivet-vice", "Rivet Vice", env!("CARGO_PKG_VERSION"), INSTRUCTIONS, tools(), call)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_tools::Provider;

    #[test]
    fn lists_its_tools_with_their_effects() {
        let listed = app().with_switches(rivet_tools::Switches::default()).list();
        let names: Vec<&str> = listed.iter().map(|t| t["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["vice_list_archive", "vice_extract", "vice_compress"]);
        assert_eq!(listed.iter().map(rivet_tools::Effect::of).collect::<Vec<_>>(), [rivet_tools::Effect::Reads, rivet_tools::Effect::Changes, rivet_tools::Effect::Changes]);
    }

    #[test]
    fn says_what_to_send() {
        assert!(call("list_archive", &json!({ "archive": "photos.zip" }))["content"][0]["text"].as_str().unwrap().contains("absolute path"));
        assert!(call("list_archive", &json!({ "archive": "/no/such/photos.zip" }))["content"][0]["text"].as_str().unwrap().starts_with("There's no file at"));
        assert_eq!(call("compress", &json!({ "files": [] }))["isError"], true);
        assert!(call("compress", &json!({ "files": ["/"], "format": "rar" }))["content"][0]["text"].as_str().unwrap().contains("doesn't make rar"));
    }
}
