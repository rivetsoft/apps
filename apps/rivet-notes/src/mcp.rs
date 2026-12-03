//! `rivet-notes mcp`: the Model Context Protocol over standard input and output, so an AI
//! assistant (a Rivet in its computer, or any other) can find, read and write notes without a
//! window. JSON-RPC 2.0 messages, one per line, with `initialize`, `ping`, `tools/list` and `tools/call`,
//! as `rivetctl mcp` speaks it. Nothing but those messages goes to standard output.
//!
//! The vaults are the ones Rivet Notes lists, else any folder the assistant names. A relative
//! vault folder is from the home folder; a note's path is from the top of its vault.

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_json::{Value, json};

use crate::tasks;
use crate::vault::{self, Note};

/// The protocol versions this speaks, newest first.
const VERSIONS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

const INSTRUCTIONS: &str = "Tools for Rivet Notes: Markdown notes in plain folders called vaults. A note is a .md file; its path is from the top of its vault, such as Projects/Plan.md. Notes can start with frontmatter (YAML between --- lines) and carry #tags. A todo is a Markdown list item with a box, such as - [ ] Call Sam, and - [x] when it's done. Use list_vaults to see the vaults; every other tool works in the first one unless you name another, by its name or its folder.";

/// Search results listed at most, unless the call asks for more.
const LIMIT: usize = 20;

/// Where the tools look: the home folder (for relative folders) and Notes' vaults.
pub struct Ctx {
    pub home: PathBuf,
    /// The vaults, latest first. None reads them from Notes' settings on each call, so a vault
    /// added in the window shows up without starting the server again.
    pub vaults: Option<Vec<PathBuf>>,
}

impl Ctx {
    fn vaults(&self) -> Vec<PathBuf> {
        self.vaults.clone().unwrap_or_else(|| crate::settings::Settings::load().vaults)
    }

    /// A folder as typed: ~ and relative paths are from the home folder.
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

    /// The vault a call names (a listed vault's name, or a folder), else the latest one.
    /// `make`: a folder that isn't there yet is fine (write_note makes it).
    fn vault(&self, args: &Value, make: bool) -> Result<PathBuf, String> {
        let vaults = self.vaults();
        let Some(asked) = text(args, "vault") else {
            return vaults.into_iter().next().ok_or_else(|| "Rivet Notes has no vaults yet. Name a folder as vault, such as Notes, and it is used as one.".to_string());
        };
        if let Some(v) = vaults.iter().find(|v| vault::vault_name(v).eq_ignore_ascii_case(asked.trim())) {
            return Ok(v.clone());
        }
        let dir = self.path(asked);
        if dir.is_dir() || (make && !dir.exists()) {
            Ok(dir)
        } else if dir.exists() {
            Err(format!("{} is a file, not a folder. Name a vault from list_vaults, or a folder.", dir.display()))
        } else {
            Err(format!("There's no vault called {asked} and no folder at {}. Name a vault from list_vaults, or a folder that exists.", dir.display()))
        }
    }
}

fn text<'a>(args: &'a Value, k: &str) -> Option<&'a str> {
    args.get(k).and_then(Value::as_str).filter(|s| !s.trim().is_empty())
}

fn tools() -> Value {
    let vault = json!({ "type": "string", "description": "The vault: its name from list_vaults, or a folder (relative folders are from the home folder). Left out, the vault Rivet Notes used last" });
    let note = json!({ "type": "string", "description": "The note's path from the top of the vault, such as Projects/Plan.md (.md may be left off), or its title" });
    json!([
        {
            "name": "list_vaults",
            "title": "List the vaults",
            "description": "The vaults Rivet Notes knows, latest first, with each one's folder and how many notes it has.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false },
            "annotations": { "readOnlyHint": true, "openWorldHint": false },
        },
        {
            "name": "search",
            "title": "Search notes",
            "description": "Find notes in a vault by words in their title, path or text, by tag, or both. Gives each note's path, title and tags, and the lines the words are on.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "query": { "type": "string", "description": "Words to find, in any case" },
                    "tag": { "type": "string", "description": "A tag the notes must have, with or without #; work also finds work/clients" },
                    "vault": vault,
                    "limit": { "type": "integer", "minimum": 1, "description": "Notes to list at most", "default": LIMIT },
                },
                "additionalProperties": false,
            },
            "annotations": { "readOnlyHint": true, "openWorldHint": false },
        },
        {
            "name": "open_note",
            "title": "Read a note",
            "description": "A note's Markdown as written, frontmatter included, with its title, tags and todos (each with its line number).",
            "inputSchema": { "type": "object", "properties": { "note": note, "vault": vault }, "required": ["note"], "additionalProperties": false },
            "annotations": { "readOnlyHint": true, "openWorldHint": false },
        },
        {
            "name": "write_note",
            "title": "Write a note",
            "description": "Make a note, or replace a note's whole text, with this Markdown. Makes the folders it needs. Replacing loses the old text, so read the note first and send it back changed.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "note": { "type": "string", "description": "The note's path from the top of the vault, such as Projects/Plan.md; .md is added when it's left off" },
                    "markdown": { "type": "string", "description": "The note's whole text, frontmatter included if it has any" },
                    "vault": vault,
                },
                "required": ["note", "markdown"],
                "additionalProperties": false,
            },
            "annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": true, "openWorldHint": false },
        },
        {
            "name": "tick_todo",
            "title": "Check or uncheck a todo",
            "description": "Mark one todo in a note as done, or as not done. Name the todo by its words or by its line number from open_note. The rest of the line stays as it is.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "note": note,
                    "todo": { "type": "string", "description": "The todo's words, or enough of them to tell it apart from the note's other todos" },
                    "line": { "type": "integer", "minimum": 1, "description": "The todo's line number in the note, counting from 1 at the top of the file" },
                    "done": { "type": "boolean", "description": "true to check it, false to uncheck it", "default": true },
                    "vault": vault,
                },
                "required": ["note"],
                "additionalProperties": false,
            },
            "annotations": { "readOnlyHint": false, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false },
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

/// The note a call names: a path in the vault (with or without .md), else a note's file name
/// or title.
fn find_note(root: &Path, asked: &str) -> Result<PathBuf, String> {
    let rel = asked.trim().trim_start_matches('/');
    for p in [root.join(rel), root.join(format!("{rel}.md"))] {
        if p.is_file() {
            return Ok(p);
        }
    }
    let notes = vault::scan(root);
    match vault::resolve(&notes, &root.join(".rivet-mcp"), rel) {
        Some(n) => Ok(n.path.clone()),
        None => Err(format!("There's no note {asked} in {}. Use search to find its path.", root.display())),
    }
}

/// How many lines the frontmatter takes, so a todo's line in the body is a line in the file.
fn body_offset(text: &str) -> usize {
    let (_, body) = vault::split(text);
    text[..text.len() - body.len()].matches('\n').count()
}

/// A todo as the tools show it: its line in the file (from 1), its words and whether it's done.
fn todo_json(it: &tasks::Item, offset: usize) -> Value {
    json!({ "line": it.line + offset + 1, "text": it.title, "done": it.done, "started": it.doing, "markdown": it.raw })
}

/// Write a note's text through a file beside it, so a note is never left half written.
fn save(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = path.with_extension("md.rivet-tmp");
    std::fs::write(&tmp, text).and_then(|_| std::fs::rename(&tmp, path))
}

fn rel(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).to_string_lossy().replace('\\', "/")
}

fn list_vaults(ctx: &Ctx) -> Value {
    let list: Vec<Value> = ctx
        .vaults()
        .iter()
        .map(|v| {
            let notes = if v.is_dir() { Some(vault::scan(v).len()) } else { None };
            json!({ "name": vault::vault_name(v), "folder": v.display().to_string(), "notes": notes, "exists": notes.is_some() })
        })
        .collect();
    if list.is_empty() {
        return answer("Rivet Notes has no vaults yet. Name a folder as vault in the other tools, such as Notes, and it is used as one.".into(), json!({ "vaults": [] }), false);
    }
    let lines: Vec<String> = list
        .iter()
        .map(|v| match v["notes"].as_u64() {
            Some(n) => format!("{}: {} ({n} notes)", v["name"].as_str().unwrap_or(""), v["folder"].as_str().unwrap_or("")),
            None => format!("{}: {} (the folder is gone)", v["name"].as_str().unwrap_or(""), v["folder"].as_str().unwrap_or("")),
        })
        .collect();
    answer(lines.join("\n"), json!({ "vaults": list }), false)
}

fn search(ctx: &Ctx, args: &Value) -> Value {
    let query = text(args, "query").map(|q| q.trim().to_lowercase());
    let tag = text(args, "tag").map(|t| t.trim().trim_start_matches('#').to_lowercase());
    if query.is_none() && tag.is_none() {
        return refused("search needs words in query, a tag, or both.".into());
    }
    let root = match ctx.vault(args, false) {
        Ok(r) => r,
        Err(e) => return refused(e),
    };
    let limit = args.get("limit").and_then(Value::as_u64).map_or(LIMIT, |n| n.max(1) as usize);
    let has_tag = |n: &Note| tag.as_ref().is_none_or(|t| n.tags.iter().any(|x| x.to_lowercase() == *t || x.to_lowercase().starts_with(&format!("{t}/"))));
    let mut found = Vec::new();
    for n in vault::scan(&root).iter().filter(|n| has_tag(n)) {
        let mut lines = Vec::new();
        if let Some(q) = &query {
            let body = std::fs::read_to_string(&n.path).unwrap_or_default();
            lines = body.lines().enumerate().filter(|(_, l)| l.to_lowercase().contains(q.as_str())).take(3).map(|(i, l)| json!({ "line": i + 1, "text": l.trim() })).collect();
            let named = n.title.to_lowercase().contains(q.as_str()) || n.rel.to_lowercase().contains(q.as_str());
            if lines.is_empty() && !named {
                continue;
            }
        }
        found.push(json!({ "note": n.rel, "title": n.title, "tags": n.tags, "lines": lines }));
    }
    let total = found.len();
    found.truncate(limit);
    let what = match (&query, &tag) {
        (Some(q), Some(t)) => format!("{q} in notes tagged #{t}"),
        (Some(q), None) => q.clone(),
        (None, Some(t)) => format!("notes tagged #{t}"),
        (None, None) => String::new(),
    };
    if found.is_empty() {
        return answer(format!("No notes match {what} in {}.", vault::vault_name(&root)), json!({ "vault": root.display().to_string(), "notes": [], "total": 0 }), false);
    }
    let mut text: Vec<String> = found
        .iter()
        .map(|f| {
            let mut s = format!("{} ({})", f["note"].as_str().unwrap_or(""), f["title"].as_str().unwrap_or(""));
            for l in f["lines"].as_array().into_iter().flatten() {
                s.push_str(&format!("\n  {}: {}", l["line"], l["text"].as_str().unwrap_or("")));
            }
            s
        })
        .collect();
    if total > found.len() {
        text.push(format!("…and {} more. Ask with a higher limit to see them.", total - found.len()));
    }
    answer(text.join("\n"), json!({ "vault": root.display().to_string(), "notes": found, "total": total }), false)
}

fn open_note(ctx: &Ctx, args: &Value) -> Value {
    let Some(asked) = text(args, "note") else { return refused("open_note needs the note's path or title.".into()) };
    let root = match ctx.vault(args, false) {
        Ok(r) => r,
        Err(e) => return refused(e),
    };
    let path = match find_note(&root, asked) {
        Ok(p) => p,
        Err(e) => return refused(e),
    };
    let (Ok(markdown), Some(n)) = (std::fs::read_to_string(&path), vault::read_note(&root, &path)) else {
        return refused(format!("{} couldn't be read. Check that it's a text file this user can read.", path.display()));
    };
    let offset = body_offset(&markdown);
    let todos: Vec<Value> = n.tasks.iter().map(|t| todo_json(t, offset)).collect();
    answer(markdown.clone(), json!({ "note": n.rel, "title": n.title, "tags": n.tags, "todos": todos, "markdown": markdown }), false)
}

fn write_note(ctx: &Ctx, args: &Value) -> Value {
    let (Some(asked), Some(markdown)) = (text(args, "note"), args.get("markdown").and_then(Value::as_str)) else {
        return refused("write_note needs the note's path and its markdown.".into());
    };
    let root = match ctx.vault(args, true) {
        Ok(r) => r,
        Err(e) => return refused(e),
    };
    let mut path = root.join(asked.trim().trim_start_matches('/'));
    if !path.extension().is_some_and(|x| x.eq_ignore_ascii_case("md") || x.eq_ignore_ascii_case("markdown")) {
        let mut name = path.file_name().map(|n| n.to_os_string()).unwrap_or_default();
        name.push(".md");
        path.set_file_name(name);
    }
    if path.is_dir() {
        return refused(format!("{} is a folder. Give the note a file name inside it.", path.display()));
    }
    let made = !path.exists();
    if let Err(e) = save(&path, markdown) {
        return refused(format!("{} couldn't be written ({e}). Check that the folder is one this user can change.", path.display()));
    }
    let note = rel(&root, &path);
    let text = if made { format!("Made {note} in {}.", vault::vault_name(&root)) } else { format!("Replaced the text of {note} in {}.", vault::vault_name(&root)) };
    answer(text, json!({ "note": note, "folder": root.display().to_string(), "made": made }), false)
}

fn tick_todo(ctx: &Ctx, args: &Value) -> Value {
    let Some(asked) = text(args, "note") else { return refused("tick_todo needs the note's path or title.".into()) };
    let words = text(args, "todo").map(|t| t.trim().to_lowercase());
    let line = args.get("line").and_then(Value::as_u64).map(|l| l as usize);
    if words.is_none() && line.is_none() {
        return refused("tick_todo needs the todo's words or its line number.".into());
    }
    let done = args.get("done").and_then(Value::as_bool).unwrap_or(true);
    let root = match ctx.vault(args, false) {
        Ok(r) => r,
        Err(e) => return refused(e),
    };
    let path = match find_note(&root, asked) {
        Ok(p) => p,
        Err(e) => return refused(e),
    };
    let Ok(markdown) = std::fs::read_to_string(&path) else {
        return refused(format!("{} couldn't be read. Check that it's a text file this user can read.", path.display()));
    };
    let offset = body_offset(&markdown);
    let (_, body) = vault::split(&markdown);
    let todos = tasks::scan(body);
    let note = rel(&root, &path);
    let picked: Vec<&tasks::Item> = match (line, &words) {
        (Some(l), _) => todos.iter().filter(|t| t.line + offset + 1 == l).collect(),
        (None, Some(w)) => {
            let exact: Vec<&tasks::Item> = todos.iter().filter(|t| t.title.to_lowercase() == *w).collect();
            if exact.is_empty() { todos.iter().filter(|t| t.raw.to_lowercase().contains(w.as_str())).collect() } else { exact }
        }
        (None, None) => Vec::new(),
    };
    let it = match picked.as_slice() {
        [it] => *it,
        [] => {
            let which = line.map_or_else(|| format!("with the words {}", words.clone().unwrap_or_default()), |l| format!("on line {l}"));
            return refused(format!("{note} has no todo {which}. Use open_note to see its todos and their lines."));
        }
        many => {
            let list: Vec<String> = many.iter().map(|t| format!("line {}: {}", t.line + offset + 1, t.title)).collect();
            return refused(format!("More than one todo in {note} matches. Name one by its line: {}.", list.join("; ")));
        }
    };
    if it.done == done && !it.doing {
        let state = if done { "done" } else { "not done" };
        return answer(format!("{} is already {state} in {note}.", it.title), json!({ "note": note, "todo": todo_json(it, offset), "changed": false }), false);
    }
    let indent = it.raw.len() - it.raw.trim_start().len();
    let mut new = it.raw.clone();
    new.replace_range(indent + 3..indent + 4, if done { "x" } else { " " });
    let Some(changed) = tasks::replace_line(&markdown, it.line + offset, &new) else {
        return refused(format!("{note} changed while it was being read. Try again."));
    };
    if let Err(e) = save(&path, &changed) {
        return refused(format!("{} couldn't be written ({e}). Check that the folder is one this user can change.", path.display()));
    }
    let after = tasks::parse_line(it.line, &new).unwrap_or_else(|| it.clone());
    let text = if done { format!("Checked {} in {note}.", it.title) } else { format!("Unchecked {} in {note}.", it.title) };
    answer(text, json!({ "note": note, "todo": todo_json(&after, offset), "changed": true }), false)
}

fn call(ctx: &Ctx, name: &str, args: &Value) -> Result<Value, (i64, String)> {
    Ok(match name {
        "list_vaults" => list_vaults(ctx),
        "search" => search(ctx, args),
        "open_note" => open_note(ctx, args),
        "write_note" => write_note(ctx, args),
        "tick_todo" => tick_todo(ctx, args),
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
                "serverInfo": { "name": "rivet-notes", "title": "Rivet Notes", "version": env!("CARGO_PKG_VERSION") },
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
    // Nothing here opens a window or saves Notes' settings.
    crate::settings::NO_SAVE.store(true, std::sync::atomic::Ordering::Relaxed);
    let ctx = Ctx { home: rivet_xdg::places::home(), vaults: None };
    serve_on(&ctx, std::io::stdin().lock(), std::io::stdout().lock());
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A home folder with one vault in it, apart from every other test's.
    fn scratch(name: &str) -> (Ctx, PathBuf) {
        let home = std::env::temp_dir().join(format!("rivet-notes-mcp-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        let v = home.join("Notes");
        std::fs::create_dir_all(v.join("Projects")).unwrap();
        std::fs::write(v.join("Inbox.md"), "Ideas to sort. #inbox\n\n- [ ] Call Sam\n- [ ] Call the bank #task\n- [x] Pick a theme\n").unwrap();
        std::fs::write(v.join("Projects/Plan.md"), "---\ntitle: The plan\ntags: [work/rivet]\n---\n# Plan\n\nShip the FTP client.\n- [ ] Ship it\n").unwrap();
        (Ctx { home: home.clone(), vaults: Some(vec![v]) }, home)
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
    fn lists_vaults() {
        let (ctx, home) = scratch("list");
        let r = call_ok(&ctx, "list_vaults", json!({}));
        assert_eq!(r["structuredContent"]["vaults"][0]["name"], "Notes");
        assert_eq!(r["structuredContent"]["vaults"][0]["notes"], 2);
        let none = Ctx { home: home.clone(), vaults: Some(Vec::new()) };
        assert!(call_ok(&none, "list_vaults", json!({}))["content"][0]["text"].as_str().unwrap().contains("no vaults yet"));
        // With no vault, the tools ask for one in words.
        assert!(call_err(&none, "search", json!({ "query": "x" })).contains("no vaults yet"));
        std::fs::remove_dir_all(home).ok();
    }

    #[test]
    fn searches_text_and_tags() {
        let (ctx, home) = scratch("search");
        let r = call_ok(&ctx, "search", json!({ "query": "CALL" }));
        assert_eq!(r["structuredContent"]["notes"][0]["note"], "Inbox.md");
        assert_eq!(r["structuredContent"]["notes"][0]["lines"][0]["line"], 3);
        // A parent tag finds the nested one; a vault by its folder, relative to home.
        let r = call_ok(&ctx, "search", json!({ "tag": "#work", "vault": "Notes" }));
        assert_eq!(r["structuredContent"]["notes"][0]["note"], "Projects/Plan.md");
        let r = call_ok(&ctx, "search", json!({ "query": "ship", "tag": "inbox" }));
        assert_eq!(r["structuredContent"]["total"], 0);
        assert!(call_err(&ctx, "search", json!({})).contains("needs words"));
        assert!(call_err(&ctx, "search", json!({ "query": "x", "vault": "Elsewhere" })).contains("no vault called Elsewhere"));
        std::fs::remove_dir_all(home).ok();
    }

    #[test]
    fn opens_a_note_by_path_or_title() {
        let (ctx, home) = scratch("open");
        let r = call_ok(&ctx, "open_note", json!({ "note": "Projects/Plan" }));
        assert!(r["content"][0]["text"].as_str().unwrap().starts_with("---\ntitle: The plan"));
        // The todo's line counts the frontmatter.
        assert_eq!(r["structuredContent"]["todos"][0], json!({ "line": 8, "text": "Ship it", "done": false, "started": false, "markdown": "- [ ] Ship it" }));
        assert_eq!(call_ok(&ctx, "open_note", json!({ "note": "the plan" }))["structuredContent"]["note"], "Projects/Plan.md");
        assert!(call_err(&ctx, "open_note", json!({ "note": "Nope" })).contains("Use search"));
        std::fs::remove_dir_all(home).ok();
    }

    #[test]
    fn writes_notes_and_folders() {
        let (ctx, home) = scratch("write");
        let r = call_ok(&ctx, "write_note", json!({ "note": "Journal/2026/Dec 3", "markdown": "# Today\n" }));
        assert_eq!(r["structuredContent"], json!({ "note": "Journal/2026/Dec 3.md", "folder": home.join("Notes").display().to_string(), "made": true }));
        assert_eq!(std::fs::read_to_string(home.join("Notes/Journal/2026/Dec 3.md")).unwrap(), "# Today\n");
        let r = call_ok(&ctx, "write_note", json!({ "note": "Inbox.md", "markdown": "Empty now\n" }));
        assert_eq!(r["structuredContent"]["made"], false);
        assert_eq!(std::fs::read_to_string(home.join("Notes/Inbox.md")).unwrap(), "Empty now\n");
        // A new vault folder is made too.
        call_ok(&ctx, "write_note", json!({ "note": "a", "markdown": "x", "vault": "Fresh" }));
        assert!(home.join("Fresh/a.md").is_file());
        assert!(call_err(&ctx, "write_note", json!({ "note": "a" })).contains("needs"));
        std::fs::remove_dir_all(home).ok();
    }

    #[test]
    fn ticks_todos_by_words_or_line() {
        let (ctx, home) = scratch("tick");
        let inbox = home.join("Notes/Inbox.md");
        call_ok(&ctx, "tick_todo", json!({ "note": "Inbox", "todo": "call sam" }));
        assert!(std::fs::read_to_string(&inbox).unwrap().contains("- [x] Call Sam\n- [ ] Call the bank #task\n"));
        // Two match "call": it asks which.
        call_ok(&ctx, "tick_todo", json!({ "note": "Inbox", "todo": "call sam", "done": false }));
        assert!(call_err(&ctx, "tick_todo", json!({ "note": "Inbox", "todo": "call" })).contains("line 3: Call Sam; line 4: Call the bank"));
        let r = call_ok(&ctx, "tick_todo", json!({ "note": "Inbox", "line": 4 }));
        assert_eq!(r["structuredContent"]["todo"]["done"], true);
        assert!(std::fs::read_to_string(&inbox).unwrap().contains("- [x] Call the bank #task\n"));
        // Past the frontmatter, by line.
        call_ok(&ctx, "tick_todo", json!({ "note": "Projects/Plan.md", "line": 8 }));
        assert!(std::fs::read_to_string(home.join("Notes/Projects/Plan.md")).unwrap().ends_with("- [x] Ship it\n"));
        assert_eq!(call_ok(&ctx, "tick_todo", json!({ "note": "Inbox", "todo": "Pick a theme" }))["structuredContent"]["changed"], false);
        assert!(call_err(&ctx, "tick_todo", json!({ "note": "Inbox", "line": 1 })).contains("no todo on line 1"));
        std::fs::remove_dir_all(home).ok();
    }

    #[test]
    fn speaks_mcp_on_stdio() {
        let (ctx, home) = scratch("stdio");
        let input = [
            json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "t", "version": "1" } } }),
            json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
            json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }),
            json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": { "name": "list_vaults", "arguments": {} } }),
            json!({ "jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": { "name": "search", "arguments": { "query": "sam" } } }),
            json!({ "jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": { "name": "open_note", "arguments": { "note": "Inbox" } } }),
            json!({ "jsonrpc": "2.0", "id": 6, "method": "tools/call", "params": { "name": "write_note", "arguments": { "note": "New", "markdown": "- [ ] One\n" } } }),
            json!({ "jsonrpc": "2.0", "id": 7, "method": "tools/call", "params": { "name": "tick_todo", "arguments": { "note": "New", "todo": "One" } } }),
            json!({ "jsonrpc": "2.0", "id": 8, "method": "tools/call", "params": { "name": "delete_vault", "arguments": {} } }),
            json!({ "jsonrpc": "2.0", "id": 9, "method": "resources/list" }),
            json!({ "jsonrpc": "2.0", "id": 10, "method": "ping" }),
        ];
        let text: String = input.iter().map(|m| format!("{m}\n")).collect::<String>() + "not json\n";
        let mut out = Vec::new();
        serve_on(&ctx, text.as_bytes(), &mut out);
        let replies: Vec<Value> = String::from_utf8(out).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        assert_eq!(replies.len(), 11, "the notification gets no reply");
        assert_eq!(replies[0]["result"]["protocolVersion"], "2025-06-18");
        assert_eq!(replies[0]["result"]["serverInfo"]["name"], "rivet-notes");
        let names: Vec<&str> = replies[1]["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["list_vaults", "search", "open_note", "write_note", "tick_todo"]);
        for r in &replies[2..7] {
            assert_eq!(r["result"]["isError"], false, "{r}");
        }
        assert_eq!(std::fs::read_to_string(home.join("Notes/New.md")).unwrap(), "- [x] One\n");
        assert_eq!((replies[7]["id"].as_i64(), replies[7]["error"]["code"].as_i64()), (Some(8), Some(-32602)));
        assert_eq!((replies[8]["id"].as_i64(), replies[8]["error"]["code"].as_i64()), (Some(9), Some(-32601)));
        assert_eq!(replies[9]["result"], json!({}));
        assert_eq!(replies[10]["error"]["code"], -32700);
        std::fs::remove_dir_all(home).ok();
    }
}
