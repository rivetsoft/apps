//! `rivet-files mcp`: Rivet Files' tools for AI assistants, over the Model Context Protocol on
//! standard input and output. JSON-RPC 2.0 messages, one per line, with `initialize`, `ping`,
//! `tools/list` and `tools/call`, as `rivetctl mcp` speaks it. Nothing but those messages goes
//! to standard output, and no window opens.
//!
//! Moving and copying use the window's own file operations, trashing goes to the desktop's
//! trash, and opening a file uses the apps and launching the window uses. A relative path is
//! from the home folder.

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::fsops::{self, OpKind, Progress};
use crate::launch;
use crate::mime::MimeDb;
use crate::model::Entry;

/// The protocol versions this speaks, newest first.
const VERSIONS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

const INSTRUCTIONS: &str = "Tools for Rivet Files, the file manager: list a folder, move, copy and trash files and folders, and open a file with an app. Paths can be absolute, start with ~, or be relative to the home folder. trash moves things to the trash, where the person can restore them; nothing here deletes for good.";

/// Entries a list shows at most.
const LIMIT: usize = 500;

/// Where the tools look and what they can do here.
pub struct Ctx {
    pub home: PathBuf,
    /// Whether there is a display to open an app's window on.
    pub display: bool,
}

impl Ctx {
    /// A path as typed: ~ and relative paths are from the home folder.
    fn path(&self, p: &str) -> PathBuf {
        let p = p.trim();
        if p == "~" {
            return self.home.clone();
        }
        match p.strip_prefix("~/") {
            Some(rest) => self.home.join(rest),
            None if Path::new(p).is_absolute() => PathBuf::from(p),
            None => self.home.join(p),
        }
    }
}

fn text<'a>(args: &'a Value, k: &str) -> Option<&'a str> {
    args.get(k).and_then(Value::as_str).filter(|s| !s.trim().is_empty())
}

fn tools() -> Value {
    let path = |what: &str| json!({ "type": "string", "description": format!("{what}: absolute, starting with ~, or relative to the home folder") });
    json!([
        {
            "name": "list",
            "title": "List a folder",
            "description": "What is in a folder, folders first: each entry's name, kind (folder, file or link), size in bytes, when it last changed and its file type.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": path("The folder, the home folder when left out"),
                    "hidden": { "type": "boolean", "description": "Include hidden entries (names starting with a dot)", "default": false },
                },
                "additionalProperties": false,
            },
            "annotations": { "readOnlyHint": true, "openWorldHint": false },
        },
        {
            "name": "move",
            "title": "Move or rename",
            "description": "Move a file or folder into another folder, or to a new path, which renames it. Nothing that is already at the new path is replaced.",
            "inputSchema": {
                "type": "object",
                "properties": { "from": path("What to move"), "to": path("A folder to move it into, or its new path") },
                "required": ["from", "to"],
                "additionalProperties": false,
            },
            "annotations": { "readOnlyHint": false, "destructiveHint": false, "idempotentHint": false, "openWorldHint": false },
        },
        {
            "name": "copy",
            "title": "Copy",
            "description": "Copy a file, or a folder with everything in it, into another folder or to a new path. Nothing that is already at the new path is replaced.",
            "inputSchema": {
                "type": "object",
                "properties": { "from": path("What to copy"), "to": path("A folder to copy it into, or the copy's path") },
                "required": ["from", "to"],
                "additionalProperties": false,
            },
            "annotations": { "readOnlyHint": false, "destructiveHint": false, "idempotentHint": false, "openWorldHint": false },
        },
        {
            "name": "trash",
            "title": "Move to the trash",
            "description": "Move a file or folder to the trash, where the person can restore it from Rivet Files or another file manager.",
            "inputSchema": { "type": "object", "properties": { "path": path("What to trash") }, "required": ["path"], "additionalProperties": false },
            "annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": false, "openWorldHint": false },
        },
        {
            "name": "open_with",
            "title": "Open with an app",
            "description": "Without app: the apps that can open a file, the default one first, with their ids. With app: open the file in that app's window. Opening needs a display; without one it fails and says so.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": path("The file or folder"),
                    "app": { "type": "string", "description": "The app's id from this tool's list, such as rivet-edit.desktop (.desktop may be left off)" },
                },
                "required": ["path"],
                "additionalProperties": false,
            },
            "annotations": { "readOnlyHint": false, "destructiveHint": false, "idempotentHint": false, "openWorldHint": true },
        },
    ])
}

/// A tool's answer: text for the assistant, the same as data, and whether it failed.
fn answer(text: String, data: Value, error: bool) -> Value {
    json!({ "content": [{ "type": "text", "text": text }], "structuredContent": data, "isError": error })
}

fn refused(text: String) -> Value {
    answer(text.clone(), json!({ "error": text }), true)
}

/// A file or folder that must be there, or the words saying it isn't.
fn existing(ctx: &Ctx, args: &Value, key: &str, tool: &str) -> Result<PathBuf, Value> {
    let Some(p) = text(args, key) else { return Err(refused(format!("{tool} needs {key}."))) };
    let p = ctx.path(p);
    if p.symlink_metadata().is_err() {
        return Err(refused(format!("There's nothing at {}. Use list to check the name.", p.display())));
    }
    Ok(p)
}

fn kind(e: &Entry) -> &'static str {
    match (e.is_link, e.broken_link, e.is_dir) {
        (true, true, _) => "broken link",
        (true, false, true) => "link to a folder",
        (true, false, false) => "link to a file",
        (false, _, true) => "folder",
        (false, _, false) => "file",
    }
}

fn when(t: Option<std::time::SystemTime>) -> Option<String> {
    t.map(|t| chrono::DateTime::<chrono::Local>::from(t).to_rfc3339_opts(chrono::SecondsFormat::Secs, false))
}

fn list(ctx: &Ctx, args: &Value) -> Value {
    let dir = text(args, "path").map_or_else(|| ctx.home.clone(), |p| ctx.path(p));
    let hidden = args.get("hidden").and_then(Value::as_bool).unwrap_or(false);
    let rd = match std::fs::read_dir(&dir) {
        Ok(rd) => rd,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return refused(format!("There's no folder at {}. Check the path with list on the folder above it.", dir.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotADirectory => return refused(format!("{} is a file, not a folder. List the folder it's in.", dir.display())),
        Err(e) => return refused(format!("{} couldn't be read ({e}). This user may not have access to it.", dir.display())),
    };
    let db = MimeDb::load();
    let mut entries: Vec<Entry> = rd.flatten().filter_map(|e| Entry::from_path(e.path(), &db)).filter(|e| hidden || !e.name.starts_with('.')).collect();
    entries.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| rivet_xdg::order::natural_cmp_lower(&a.lower, &b.lower)));
    let total = entries.len();
    let shown: Vec<Value> = entries.iter().take(LIMIT).map(|e| json!({ "name": e.name, "kind": kind(e), "size": if e.is_dir { None } else { Some(e.size) }, "items": e.child_count, "changed": when(e.modified), "type": e.mime })).collect();
    let mut lines: Vec<String> = entries
        .iter()
        .take(LIMIT)
        .map(|e| {
            let size = if e.is_dir { e.child_count.map(|n| format!("{n} items")).unwrap_or_default() } else { fsops::human_size(e.size) };
            let name = if e.is_dir { format!("{}/", e.name) } else { e.name.clone() };
            format!("{name}  {}  {size}  {}", kind(e), when(e.modified).unwrap_or_default())
        })
        .collect();
    if total == 0 {
        lines.push(format!("{} is empty.", dir.display()));
    } else if total > LIMIT {
        lines.push(format!("…and {} more.", total - LIMIT));
    }
    answer(lines.join("\n"), json!({ "folder": dir.display().to_string(), "entries": shown, "total": total }), false)
}

/// Where a move or copy lands: inside `to` when it's a folder, else at `to` itself, never over
/// something that's there.
fn target(from: &Path, to: &Path) -> Result<PathBuf, String> {
    let dest = if to.is_dir() { to.join(from.file_name().unwrap_or_default()) } else { to.to_path_buf() };
    if dest.symlink_metadata().is_ok() {
        return Err(format!("There's already something at {}. Choose another name, or trash it first.", dest.display()));
    }
    if !dest.parent().is_some_and(Path::is_dir) {
        return Err(format!("The folder {} isn't there. Make it first, or choose a folder that exists.", dest.parent().unwrap_or(Path::new("/")).display()));
    }
    let real = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    if from.is_dir() && real(dest.parent().unwrap_or(Path::new("/"))).starts_with(real(from)) {
        return Err(format!("{} can't go inside itself. Choose a folder outside it.", from.display()));
    }
    Ok(dest)
}

fn move_or_copy(ctx: &Ctx, args: &Value, copy: bool) -> Value {
    let tool = if copy { "copy" } else { "move" };
    let from = match existing(ctx, args, "from", tool) {
        Ok(p) => p,
        Err(e) => return e,
    };
    let Some(to) = text(args, "to") else { return refused(format!("{tool} needs to.")) };
    let dest = match target(&from, &ctx.path(to)) {
        Ok(d) => d,
        Err(e) => return refused(e),
    };
    let progress = Progress::blank(if copy { OpKind::Copy } else { OpKind::Move }, 1, 0);
    let done = if copy { fsops::copy_recursive(&from, &dest, &progress) } else { fsops::move_path(&from, &dest, &progress) };
    if let Err(e) = done {
        return refused(format!("{} couldn't be {} to {} ({e}). Check that this user can change both folders.", from.display(), if copy { "copied" } else { "moved" }, dest.display()));
    }
    let text = format!("{} {} to {}.", if copy { "Copied" } else { "Moved" }, from.display(), dest.display());
    answer(text, json!({ "from": from.display().to_string(), "to": dest.display().to_string() }), false)
}

fn trash(ctx: &Ctx, args: &Value) -> Value {
    let path = match existing(ctx, args, "path", "trash") {
        Ok(p) => p,
        Err(e) => return e,
    };
    match fsops::trash(&path) {
        Ok(t) => answer(format!("Moved {} to the trash. The person can restore it from there.", path.display()), json!({ "path": path.display().to_string(), "in_trash": t.display().to_string() }), false),
        Err(e) => refused(format!("{} couldn't be moved to the trash ({e}). Check that this user can change the folder it's in.", path.display())),
    }
}

fn open_with(ctx: &Ctx, args: &Value) -> Value {
    let path = match existing(ctx, args, "path", "open_with") {
        Ok(p) => p,
        Err(e) => return e,
    };
    let db = MimeDb::load();
    let mime = Entry::from_path(path.clone(), &db).map(|e| e.mime).unwrap_or_else(|| "application/octet-stream".into());
    let apps = launch::all_apps();
    let default = launch::default_app(&apps, &mime).map(|a| a.id.clone());
    let Some(asked) = text(args, "app") else {
        let mut can: Vec<&launch::DesktopApp> = launch::apps_for(&apps, &mime);
        can.sort_by_key(|a| Some(&a.id) != default.as_ref());
        let list: Vec<Value> = can.iter().map(|a| json!({ "id": a.id, "name": a.name, "default": Some(&a.id) == default.as_ref() })).collect();
        let mut lines: Vec<String> = can.iter().map(|a| format!("{} ({}){}", a.name, a.id, if Some(&a.id) == default.as_ref() { ", the default" } else { "" })).collect();
        if lines.is_empty() {
            lines.push(format!("No app here says it opens {mime} files. Name any installed app's id to try one anyway."));
        } else {
            lines.insert(0, format!("Apps that open {} ({mime}):", path.display()));
        }
        return answer(lines.join("\n"), json!({ "path": path.display().to_string(), "type": mime, "apps": list }), false);
    };
    let id = if asked.ends_with(".desktop") { asked.trim().to_string() } else { format!("{}.desktop", asked.trim()) };
    let Some(app) = apps.iter().find(|a| a.id == id) else {
        return refused(format!("There's no app {id} here. Call open_with without app to see the apps that can open this file."));
    };
    if !ctx.display {
        return refused(format!("There's no display here, so {} can't open a window. Read or change the file with other tools instead.", app.name));
    }
    match launch::launch_app(app, std::slice::from_ref(&path)) {
        Ok(()) => answer(format!("Opened {} in {}.", path.display(), app.name), json!({ "path": path.display().to_string(), "app": app.id, "opened": true }), false),
        Err(e) => refused(format!("{} couldn't be started ({e}). Try another app from open_with's list.", app.name)),
    }
}

fn call(ctx: &Ctx, name: &str, args: &Value) -> Result<Value, (i64, String)> {
    Ok(match name {
        "list" => list(ctx, args),
        "move" => move_or_copy(ctx, args, false),
        "copy" => move_or_copy(ctx, args, true),
        "trash" => trash(ctx, args),
        "open_with" => open_with(ctx, args),
        other => return Err((-32602, format!("There's no tool called {other}. tools/list has the tools."))),
    })
}

/// The answer to one message, or None for a notification.
pub fn handle(ctx: &Ctx, msg: &Value) -> Option<Value> {
    let id = msg.get("id").cloned();
    let method = msg.get("method").and_then(Value::as_str);
    let reply = |result: Result<Value, (i64, String)>| {
        let id = id.clone().unwrap_or(Value::Null);
        Some(match result {
            Ok(r) => json!({ "jsonrpc": "2.0", "id": id, "result": r }),
            Err((code, message)) => json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } }),
        })
    };
    let Some(method) = method else {
        // An answer to something this never asks, or not a request at all.
        return if msg.get("result").is_some() || msg.get("error").is_some() { None } else { reply(Err((-32600, "not a JSON-RPC request".into()))) };
    };
    // Notifications (initialized, cancelled…) get no answer.
    id.as_ref()?;
    let params = msg.get("params").cloned().unwrap_or(json!({}));
    reply(match method {
        "initialize" => {
            let asked = params.get("protocolVersion").and_then(Value::as_str).unwrap_or("");
            let version = VERSIONS.iter().find(|v| **v == asked).unwrap_or(&VERSIONS[0]);
            Ok(json!({
                "protocolVersion": version,
                "capabilities": { "tools": { "listChanged": false } },
                "serverInfo": { "name": "rivet-files", "title": "Rivet Files", "version": env!("CARGO_PKG_VERSION") },
                "instructions": INSTRUCTIONS,
            }))
        }
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": tools() })),
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or(json!({}));
            call(ctx, name, &args)
        }
        other => Err((-32601, format!("no method {other}"))),
    })
}

/// Answers messages from `input` on `out` until the input closes.
pub fn serve_on(ctx: &Ctx, input: impl BufRead, mut out: impl Write) {
    for line in input.lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(&line) {
            Ok(Value::Object(m)) => handle(ctx, &Value::Object(m)),
            Ok(_) => Some(json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32600, "message": "send one JSON-RPC message per line" } })),
            Err(e) => Some(json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32700, "message": format!("not JSON: {e}") } })),
        };
        if let Some(r) = reply
            && writeln!(out, "{r}").and_then(|()| out.flush()).is_err()
        {
            break;
        }
    }
}

pub fn serve() {
    let ctx = Ctx { home: crate::places::home(), display: crate::cli::current_session() != crate::cli::Session::Headless };
    serve_on(&ctx, std::io::stdin().lock(), std::io::stdout().lock());
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A home folder of the test's own, apart from every other test's.
    fn scratch(name: &str) -> (Ctx, PathBuf) {
        let home = std::env::temp_dir().join(format!("rivet-files-mcp-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(home.join("Documents/Old")).unwrap();
        std::fs::create_dir_all(home.join("Pictures")).unwrap();
        std::fs::write(home.join("Documents/notes.txt"), "hello").unwrap();
        std::fs::write(home.join(".hidden"), "x").unwrap();
        (Ctx { home: home.clone(), display: false }, home)
    }

    fn call_ok(ctx: &Ctx, name: &str, args: Value) -> Value {
        let r = call(ctx, name, &args).unwrap();
        assert_eq!(r["isError"], false, "{name}: {}", r["content"][0]["text"]);
        r
    }

    fn call_err(ctx: &Ctx, name: &str, args: Value) -> String {
        let r = call(ctx, name, &args).unwrap();
        assert_eq!(r["isError"], true, "{name} should fail");
        r["content"][0]["text"].as_str().unwrap().to_string()
    }

    #[test]
    fn lists_a_folder() {
        let (ctx, home) = scratch("list");
        let r = call_ok(&ctx, "list", json!({}));
        let names: Vec<&str> = r["structuredContent"]["entries"].as_array().unwrap().iter().map(|e| e["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["Documents", "Pictures"]);
        let r = call_ok(&ctx, "list", json!({ "path": "Documents", "hidden": true }));
        let e = &r["structuredContent"]["entries"];
        assert_eq!((e[0]["name"].as_str(), e[0]["kind"].as_str()), (Some("Old"), Some("folder")));
        assert_eq!((e[1]["kind"].as_str(), e[1]["size"].as_u64(), e[1]["type"].as_str()), (Some("file"), Some(5), Some("text/plain")));
        assert!(e[1]["changed"].as_str().is_some());
        assert_eq!(call_ok(&ctx, "list", json!({ "path": "~", "hidden": true }))["structuredContent"]["total"], 3);
        assert!(call_err(&ctx, "list", json!({ "path": "Nope" })).contains("no folder at"));
        assert!(call_err(&ctx, "list", json!({ "path": "Documents/notes.txt" })).contains("is a file"));
        std::fs::remove_dir_all(home).ok();
    }

    #[test]
    fn moves_and_renames() {
        let (ctx, home) = scratch("move");
        call_ok(&ctx, "move", json!({ "from": "Documents/notes.txt", "to": "~/Pictures" }));
        assert!(home.join("Pictures/notes.txt").is_file() && !home.join("Documents/notes.txt").exists());
        call_ok(&ctx, "move", json!({ "from": "Pictures/notes.txt", "to": home.join("Pictures/renamed.txt").display().to_string() }));
        assert_eq!(std::fs::read_to_string(home.join("Pictures/renamed.txt")).unwrap(), "hello");
        std::fs::write(home.join("Documents/renamed.txt"), "other").unwrap();
        assert!(call_err(&ctx, "move", json!({ "from": "Pictures/renamed.txt", "to": "Documents" })).contains("already something"));
        assert!(call_err(&ctx, "move", json!({ "from": "Documents", "to": "Documents/Old" })).contains("inside itself"));
        assert!(call_err(&ctx, "move", json!({ "from": "Gone.txt", "to": "Documents" })).contains("nothing at"));
        assert!(call_err(&ctx, "move", json!({ "from": "Documents", "to": "No/Such/Place" })).contains("isn't there"));
        std::fs::remove_dir_all(home).ok();
    }

    #[test]
    fn copies_files_and_folders() {
        let (ctx, home) = scratch("copy");
        std::fs::write(home.join("Documents/Old/deep.txt"), "deep").unwrap();
        call_ok(&ctx, "copy", json!({ "from": "Documents", "to": "Pictures/Backup" }));
        assert_eq!(std::fs::read_to_string(home.join("Pictures/Backup/Old/deep.txt")).unwrap(), "deep");
        call_ok(&ctx, "copy", json!({ "from": "Documents/notes.txt", "to": "Pictures" }));
        assert!(home.join("Pictures/notes.txt").is_file() && home.join("Documents/notes.txt").is_file());
        assert!(call_err(&ctx, "copy", json!({ "from": "Documents/notes.txt", "to": "Pictures" })).contains("already something"));
        std::fs::remove_dir_all(home).ok();
    }

    #[test]
    fn trashes_into_the_desktops_trash() {
        let _env = crate::ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let (ctx, home) = scratch("trash");
        // A scratch Trash, never the real one.
        unsafe { std::env::set_var("XDG_DATA_HOME", home.join(".local/share")) };
        let r = call_ok(&ctx, "trash", json!({ "path": "Documents/notes.txt" }));
        unsafe { std::env::remove_var("XDG_DATA_HOME") };
        assert!(!home.join("Documents/notes.txt").exists());
        assert_eq!(std::fs::read_to_string(home.join(".local/share/Trash/files/notes.txt")).unwrap(), "hello");
        assert!(std::fs::read_to_string(home.join(".local/share/Trash/info/notes.txt.trashinfo")).unwrap().contains("Documents/notes.txt"));
        assert!(r["structuredContent"]["in_trash"].as_str().unwrap().ends_with("Trash/files/notes.txt"));
        assert!(call_err(&ctx, "trash", json!({ "path": "Documents/notes.txt" })).contains("nothing at"));
        std::fs::remove_dir_all(home).ok();
    }

    #[test]
    fn open_with_lists_apps_and_needs_a_display() {
        let _env = crate::ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let (ctx, home) = scratch("open");
        let apps = home.join(".local/share/applications");
        std::fs::create_dir_all(&apps).unwrap();
        std::fs::write(apps.join("test-editor.desktop"), "[Desktop Entry]\nType=Application\nName=Test Editor\nExec=true %f\nMimeType=text/plain;\n").unwrap();
        // Only the scratch apps, never the computer's own.
        unsafe {
            std::env::set_var("XDG_DATA_HOME", home.join(".local/share"));
            std::env::set_var("XDG_DATA_DIRS", home.join("none"));
            std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
        }
        let listed = call(&ctx, "open_with", &json!({ "path": "Documents/notes.txt" })).unwrap();
        let headless = call(&ctx, "open_with", &json!({ "path": "Documents/notes.txt", "app": "test-editor" })).unwrap();
        let unknown = call(&ctx, "open_with", &json!({ "path": "Documents/notes.txt", "app": "nope" })).unwrap();
        let shown = Ctx { home: home.clone(), display: true };
        let opened = call(&shown, "open_with", &json!({ "path": "Documents/notes.txt", "app": "test-editor.desktop" })).unwrap();
        unsafe {
            std::env::remove_var("XDG_DATA_HOME");
            std::env::remove_var("XDG_DATA_DIRS");
            std::env::remove_var("XDG_CONFIG_HOME");
        }
        assert_eq!(listed["structuredContent"]["apps"], json!([{ "id": "test-editor.desktop", "name": "Test Editor", "default": true }]));
        assert_eq!(listed["structuredContent"]["type"], "text/plain");
        assert_eq!(headless["isError"], true);
        assert!(headless["content"][0]["text"].as_str().unwrap().contains("no display here"));
        assert!(unknown["content"][0]["text"].as_str().unwrap().contains("no app nope.desktop"));
        assert_eq!(opened["structuredContent"]["opened"], true);
        std::fs::remove_dir_all(home).ok();
    }

    #[test]
    fn speaks_mcp_on_stdio() {
        let _env = crate::ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let (ctx, home) = scratch("stdio");
        unsafe { std::env::set_var("XDG_DATA_HOME", home.join(".local/share")) };
        let input = [
            json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "t", "version": "1" } } }),
            json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
            json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }),
            json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": { "name": "list", "arguments": { "path": "Documents" } } }),
            json!({ "jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": { "name": "copy", "arguments": { "from": "Documents/notes.txt", "to": "Pictures" } } }),
            json!({ "jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": { "name": "move", "arguments": { "from": "Pictures/notes.txt", "to": "Pictures/moved.txt" } } }),
            json!({ "jsonrpc": "2.0", "id": 6, "method": "tools/call", "params": { "name": "trash", "arguments": { "path": "Pictures/moved.txt" } } }),
            json!({ "jsonrpc": "2.0", "id": 7, "method": "tools/call", "params": { "name": "open_with", "arguments": { "path": "Documents/notes.txt" } } }),
            json!({ "jsonrpc": "2.0", "id": 8, "method": "tools/call", "params": { "name": "delete_forever", "arguments": {} } }),
            json!({ "jsonrpc": "2.0", "id": 9, "method": "resources/list" }),
            json!({ "jsonrpc": "2.0", "id": 10, "method": "ping" }),
        ];
        let text: String = input.iter().map(|m| format!("{m}\n")).collect::<String>() + "not json\n";
        let mut out = Vec::new();
        serve_on(&ctx, text.as_bytes(), &mut out);
        unsafe { std::env::remove_var("XDG_DATA_HOME") };
        let replies: Vec<Value> = String::from_utf8(out).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        assert_eq!(replies.len(), 11, "the notification gets no reply");
        assert_eq!(replies[0]["result"]["protocolVersion"], "2025-06-18");
        assert_eq!(replies[0]["result"]["serverInfo"]["name"], "rivet-files");
        let names: Vec<&str> = replies[1]["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["list", "move", "copy", "trash", "open_with"]);
        for r in &replies[2..7] {
            assert_eq!(r["result"]["isError"], false, "{r}");
        }
        assert!(home.join(".local/share/Trash/files/moved.txt").is_file() && !home.join("Pictures/moved.txt").exists());
        assert_eq!((replies[7]["id"].as_i64(), replies[7]["error"]["code"].as_i64()), (Some(8), Some(-32602)));
        assert_eq!((replies[8]["id"].as_i64(), replies[8]["error"]["code"].as_i64()), (Some(9), Some(-32601)));
        assert_eq!(replies[9]["result"], json!({}));
        assert_eq!(replies[10]["error"]["code"], -32700);
        std::fs::remove_dir_all(home).ok();
    }
}
