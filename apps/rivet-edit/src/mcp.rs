//! `rivet-edit mcp`: the Model Context Protocol over standard input and output, so an AI
//! assistant (a Rivet in its computer, or any other) can read and change text files the way
//! Rivet Edit does, without a window. JSON-RPC 2.0 messages, one per line, with `initialize`,
//! `ping`, `tools/list` and `tools/call`, as `rivetctl mcp` speaks it. Nothing but those messages
//! goes to standard output.
//!
//! Files are read and written by the editor's own rules (`workspace::open_text` and
//! `write_text`): text only, up to the size a tab opens, and written whole or not at all with
//! the file's permissions kept. An edit is saved as it's made: the server keeps no open tabs
//! between calls (Rivet's computer starts it once for each call), and a window with the file open
//! reads the change from disk.

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_json::{Value, json};

use crate::workspace;

/// The protocol versions this speaks, newest first.
const VERSIONS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

const INSTRUCTIONS: &str = "Tools for Rivet Edit, the code editor: read a text file with open_file, change part of it with apply_edit, which replaces exact text and saves at once, or write a whole file with save. A relative path is from the home folder.";

/// Lines open_file gives unless asked for more.
const LINES: usize = 2000;

/// Where relative paths start: the home folder.
pub struct Ctx {
    pub home: PathBuf,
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
    let path = json!({ "type": "string", "description": "The file: absolute, from ~, or relative to the home folder" });
    json!([
        {
            "name": "open_file",
            "title": "Open a file",
            "description": "A text file's text as it is on disk, every space kept, so a part of it can be given to apply_edit. Long files come a part at a time.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": path,
                    "from": { "type": "integer", "minimum": 1, "description": "The first line to give, counting from 1", "default": 1 },
                    "lines": { "type": "integer", "minimum": 1, "description": "Lines to give at most", "default": LINES },
                },
                "required": ["path"],
                "additionalProperties": false,
            },
            "annotations": { "readOnlyHint": true, "openWorldHint": false },
        },
        {
            "name": "apply_edit",
            "title": "Apply an edit",
            "description": "Replace exact text in a file and save it. old_text must be in the file once, spaces and line breaks included, unless all is true; give enough lines around the change to make it so.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": path,
                    "old_text": { "type": "string", "description": "The text to replace, exactly as open_file gave it" },
                    "new_text": { "type": "string", "description": "What goes in its place; empty deletes it" },
                    "all": { "type": "boolean", "description": "Replace every place old_text is, not one", "default": false },
                },
                "required": ["path", "old_text", "new_text"],
                "additionalProperties": false,
            },
            "annotations": { "readOnlyHint": false, "destructiveHint": false, "idempotentHint": false, "openWorldHint": false },
        },
        {
            "name": "save",
            "title": "Save a file",
            "description": "Write a file whole with this text, making its folders. A file already there is replaced, and its old text is lost, so use apply_edit to change part of one.",
            "inputSchema": {
                "type": "object",
                "properties": { "path": path, "text": { "type": "string", "description": "The file's whole text" } },
                "required": ["path", "text"],
                "additionalProperties": false,
            },
            "annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": true, "openWorldHint": false },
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

/// A file's text as the editor opens it, or why it can't be.
fn read(path: &Path) -> Result<String, Value> {
    if path.is_dir() {
        return Err(refused(format!("{} is a folder. Name a file in it.", path.display())));
    }
    if !path.exists() {
        return Err(refused(format!("There's no file at {}. save makes a new one.", path.display())));
    }
    workspace::open_text(path).map_err(|e| refused(format!("{} can't be opened: {e}.", path.display())))
}

/// The line, counting from 1, that byte `at` is on.
fn line_of(text: &str, at: usize) -> usize {
    text[..at].matches('\n').count() + 1
}

fn open_file(ctx: &Ctx, args: &Value) -> Value {
    let Some(asked) = text(args, "path") else {
        return refused("open_file needs a path.".into());
    };
    let path = ctx.path(asked);
    let text = match read(&path) {
        Ok(t) => t,
        Err(e) => return e,
    };
    let total = text.lines().count();
    let from = args.get("from").and_then(Value::as_u64).unwrap_or(1).max(1) as usize;
    let count = args.get("lines").and_then(Value::as_u64).unwrap_or(LINES as u64).max(1) as usize;
    if from > total.max(1) {
        return refused(format!("{} has {total} lines, so there's no line {from}.", path.display()));
    }
    let part: String = text.split_inclusive('\n').skip(from - 1).take(count).collect();
    let to = (from + count - 1).min(total);
    let data = json!({ "path": path.display().to_string(), "from": from, "to": to, "lines": total, "bytes": text.len() });
    if from == 1 && to >= total {
        return answer(part, data, false);
    }
    answer(format!("{part}\n[lines {from} to {to} of {total}; open_file with from {} gives the next part]", to + 1), data, false)
}

fn apply_edit(ctx: &Ctx, args: &Value) -> Value {
    let (Some(asked), Some(old), Some(new)) = (text(args, "path"), args.get("old_text").and_then(Value::as_str), args.get("new_text").and_then(Value::as_str)) else {
        return refused("apply_edit needs a path, old_text and new_text.".into());
    };
    if old.is_empty() {
        return refused("old_text is empty. Give the text to replace, or use save to write the whole file.".into());
    }
    let path = ctx.path(asked);
    let text = match read(&path) {
        Ok(t) => t,
        Err(e) => return e,
    };
    let places: Vec<usize> = text.match_indices(old).map(|(i, _)| i).collect();
    let all = args.get("all").and_then(Value::as_bool).unwrap_or(false);
    match places.len() {
        0 => return refused(format!("old_text isn't in {}. Open the file again and copy the text exactly, spaces and line breaks included.", path.display())),
        n if n > 1 && !all => {
            let lines: Vec<String> = places.iter().map(|p| line_of(&text, *p).to_string()).collect();
            return refused(format!("old_text is in {} {n} times, on lines {}. Give more of the text around the change, or set all to replace every one.", path.display(), lines.join(", ")));
        }
        _ => {}
    }
    let changed = if all { text.replace(old, new) } else { text.replacen(old, new, 1) };
    if let Err(e) = workspace::write_text(&path, &changed) {
        return refused(format!("{} couldn't be saved: {e}.", path.display()));
    }
    let line = line_of(&text, places[0]);
    let n = if all { places.len() } else { 1 };
    let said = if n == 1 { format!("Changed {} at line {line} and saved it.", path.display()) } else { format!("Changed {} in {n} places, from line {line}, and saved it.", path.display()) };
    answer(said, json!({ "path": path.display().to_string(), "replaced": n, "line": line, "saved": true }), false)
}

fn save(ctx: &Ctx, args: &Value) -> Value {
    let (Some(asked), Some(body)) = (text(args, "path"), args.get("text").and_then(Value::as_str)) else {
        return refused("save needs a path and the file's text.".into());
    };
    let path = ctx.path(asked);
    if path.is_dir() {
        return refused(format!("{} is a folder. Name a file in it.", path.display()));
    }
    let made = !path.exists();
    if let Some(dir) = path.parent()
        && let Err(e) = std::fs::create_dir_all(dir)
    {
        return refused(format!("The folder {} couldn't be made: {e}.", dir.display()));
    }
    match workspace::write_text(&path, body) {
        Ok(()) => answer(format!("Saved {}{}.", path.display(), if made { ", a new file" } else { "" }), json!({ "path": path.display().to_string(), "bytes": body.len(), "made": made }), false),
        Err(e) => refused(format!("{} couldn't be saved: {e}.", path.display())),
    }
}

fn call(ctx: &Ctx, name: &str, args: &Value) -> Result<Value, (i64, String)> {
    Ok(match name {
        "open_file" => open_file(ctx, args),
        "apply_edit" => apply_edit(ctx, args),
        "save" => save(ctx, args),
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
                "serverInfo": { "name": "rivet-edit", "title": "Rivet Edit", "version": env!("CARGO_PKG_VERSION") },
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

/// Answers messages from `input` on `output` until the input closes.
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

pub fn serve() -> ExitCode {
    let ctx = Ctx { home: rivet_xdg::places::home() };
    serve_on(&ctx, std::io::stdin().lock(), std::io::stdout().lock());
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAIN: &str = "fn main() {\n    let name = \"world\";\n    println!(\"hello {name}\");\n    println!(\"bye {name}\");\n}\n";

    /// A home folder with one source file in it, apart from every other test's.
    fn scratch(name: &str) -> (Ctx, PathBuf) {
        let home = std::env::temp_dir().join(format!("rivet-edit-mcp-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(home.join("site/src")).unwrap();
        std::fs::write(home.join("site/src/main.rs"), MAIN).unwrap();
        (Ctx { home: home.clone() }, home)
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
    fn opens_a_file_whole_or_a_part_at_a_time() {
        let (ctx, home) = scratch("open");
        let r = call_ok(&ctx, "open_file", json!({ "path": "site/src/main.rs" }));
        assert_eq!(r["content"][0]["text"], MAIN, "exactly as on disk");
        assert_eq!(r["structuredContent"]["lines"], 5);
        let part = call_ok(&ctx, "open_file", json!({ "path": "~/site/src/main.rs", "from": 2, "lines": 2 }));
        assert_eq!(part["content"][0]["text"], "    let name = \"world\";\n    println!(\"hello {name}\");\n\n[lines 2 to 3 of 5; open_file with from 4 gives the next part]");
        assert!(call_err(&ctx, "open_file", json!({ "path": "site/src/main.rs", "from": 9 })).contains("has 5 lines"));
        assert!(call_err(&ctx, "open_file", json!({ "path": "site" })).contains("is a folder"));
        assert!(call_err(&ctx, "open_file", json!({ "path": "nope.txt" })).contains("There's no file at"));
        std::fs::write(home.join("logo.png"), b"\x89PNG\0\0").unwrap();
        assert!(call_err(&ctx, "open_file", json!({ "path": home.join("logo.png").display().to_string() })).contains("isn't a text file"));
        std::fs::remove_dir_all(home).ok();
    }

    #[test]
    fn applies_an_edit_and_saves_it() {
        let (ctx, home) = scratch("edit");
        let file = home.join("site/src/main.rs");
        let r = call_ok(&ctx, "apply_edit", json!({ "path": "site/src/main.rs", "old_text": "\"world\"", "new_text": "\"Rivet\"" }));
        assert_eq!(r["structuredContent"]["line"], 2);
        assert_eq!(std::fs::read_to_string(&file).unwrap(), MAIN.replace("\"world\"", "\"Rivet\""), "saved at once");
        let twice = call_err(&ctx, "apply_edit", json!({ "path": "site/src/main.rs", "old_text": "println!", "new_text": "eprintln!" }));
        assert!(twice.contains("2 times, on lines 3, 4"), "{twice}");
        let r = call_ok(&ctx, "apply_edit", json!({ "path": "site/src/main.rs", "old_text": "println!", "new_text": "eprintln!", "all": true }));
        assert_eq!(r["structuredContent"]["replaced"], 2);
        assert!(call_err(&ctx, "apply_edit", json!({ "path": "site/src/main.rs", "old_text": "  let  name", "new_text": "x" })).contains("isn't in"));
        assert!(call_err(&ctx, "apply_edit", json!({ "path": "site/src/main.rs", "old_text": "", "new_text": "x" })).contains("old_text is empty"));
        assert!(call_err(&ctx, "apply_edit", json!({ "path": "site/src/main.rs" })).contains("needs a path, old_text and new_text"));
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "fn main() {\n    let name = \"Rivet\";\n    eprintln!(\"hello {name}\");\n    eprintln!(\"bye {name}\");\n}\n");
        std::fs::remove_dir_all(home).ok();
    }

    #[test]
    fn saves_new_files_and_keeps_permissions() {
        let (ctx, home) = scratch("save");
        let r = call_ok(&ctx, "save", json!({ "path": "notes/todo.md", "text": "- [ ] ship\n" }));
        assert_eq!(r["structuredContent"]["made"], true);
        assert_eq!(std::fs::read_to_string(home.join("notes/todo.md")).unwrap(), "- [ ] ship\n");
        use std::os::unix::fs::PermissionsExt;
        let script = home.join("run.sh");
        std::fs::write(&script, "echo old\n").unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let r = call_ok(&ctx, "save", json!({ "path": "run.sh", "text": "echo new\n" }));
        assert_eq!(r["structuredContent"]["made"], false);
        assert_eq!(std::fs::metadata(&script).unwrap().permissions().mode() & 0o777, 0o755);
        assert!(call_err(&ctx, "save", json!({ "path": "site", "text": "x" })).contains("is a folder"));
        std::fs::remove_dir_all(home).ok();
    }

    #[test]
    fn speaks_mcp_on_stdio() {
        let (ctx, home) = scratch("stdio");
        let input = [
            json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "t", "version": "1" } } }),
            json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
            json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }),
            json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": { "name": "open_file", "arguments": { "path": "site/src/main.rs" } } }),
            json!({ "jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": { "name": "apply_edit", "arguments": { "path": "site/src/main.rs", "old_text": "bye", "new_text": "goodbye" } } }),
            json!({ "jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": { "name": "save", "arguments": { "path": "site/README.md", "text": "# Site\n" } } }),
            json!({ "jsonrpc": "2.0", "id": 6, "method": "tools/call", "params": { "name": "delete_file", "arguments": {} } }),
            json!({ "jsonrpc": "2.0", "id": 7, "method": "resources/list" }),
            json!({ "jsonrpc": "2.0", "id": 8, "method": "ping" }),
        ];
        let text: String = input.iter().map(|m| format!("{m}\n")).collect::<String>() + "not json\n";
        let mut out = Vec::new();
        serve_on(&ctx, text.as_bytes(), &mut out);
        let replies: Vec<Value> = String::from_utf8(out).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        assert_eq!(replies.len(), 9, "the notification gets no reply");
        assert_eq!(replies[0]["result"]["protocolVersion"], "2025-06-18");
        assert_eq!(replies[0]["result"]["serverInfo"]["name"], "rivet-edit");
        let names: Vec<&str> = replies[1]["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["open_file", "apply_edit", "save"]);
        for r in &replies[2..5] {
            assert_eq!(r["result"]["isError"], false, "{r}");
        }
        assert!(std::fs::read_to_string(home.join("site/src/main.rs")).unwrap().contains("goodbye {name}"));
        assert_eq!(std::fs::read_to_string(home.join("site/README.md")).unwrap(), "# Site\n");
        assert_eq!((replies[5]["id"].as_i64(), replies[5]["error"]["code"].as_i64()), (Some(6), Some(-32602)));
        assert_eq!((replies[6]["id"].as_i64(), replies[6]["error"]["code"].as_i64()), (Some(7), Some(-32601)));
        assert_eq!(replies[7]["result"], json!({}));
        assert_eq!(replies[8]["error"]["code"], -32700);
        std::fs::remove_dir_all(home).ok();
    }
}
