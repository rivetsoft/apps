//! `rivet-bookmarks mcp`: the Model Context Protocol over standard input and output, so an AI
//! assistant (a Rivet in its computer, or any other) can read the bookmarks and add to them
//! without a window. JSON-RPC 2.0 messages, one per line, with `initialize`, `ping`, `tools/list`
//! and `tools/call`, as `rivetctl mcp` speaks it. Nothing but those messages goes to standard
//! output.
//!
//! It reads and writes the one bookmarks file through `rivet-marks`, so the window, the start
//! page and the panel show a new link within two seconds. A group Rivet Cloud keeps from AI is
//! left out.

use std::io::{BufRead, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use serde_json::{Value, json};

use crate::store::{self, Book, Group, Link};

/// The protocol versions this speaks, newest first.
const VERSIONS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

const INSTRUCTIONS: &str = "Tools for Rivet Bookmarks: links kept in named groups, in the order the window and the start page show them. Use list_groups to see the groups, list_group for the links in one, and add_link to keep a new link.";

/// The group a link goes in when the call names none and there are no groups yet.
const FIRST_GROUP: &str = "Bookmarks";

/// Where the tools look: the bookmarks file.
pub struct Ctx {
    pub book: PathBuf,
}

impl Ctx {
    fn load(&self) -> Book {
        std::fs::read_to_string(&self.book).map(|t| Book::parse(&t)).unwrap_or_default()
    }

    fn save(&self, book: &Book) -> std::io::Result<()> {
        store::write_atomic(&self.book, &book.text())
    }
}

fn text<'a>(args: &'a Value, k: &str) -> Option<&'a str> {
    args.get(k).and_then(Value::as_str).filter(|s| !s.trim().is_empty())
}

/// Whether Rivet Cloud keeps this group from AI.
fn kept_from_ai(g: &Group) -> bool {
    g.ai == "no"
}

fn kept(name: &str) -> Value {
    refused(format!("The group {name} is kept from AI, so its links can't be read or added to here."))
}

fn tools() -> Value {
    let group = json!({ "type": "string", "description": "The group's name, in any case" });
    json!([
        {
            "name": "list_groups",
            "title": "List the groups",
            "description": "The groups of bookmarks, in the order they're shown, with how many links each has.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false },
            "annotations": { "readOnlyHint": true, "openWorldHint": false },
        },
        {
            "name": "list_group",
            "title": "List a group's links",
            "description": "The links in one group, in order: each one's name, address, note, tags and whether it's a favorite.",
            "inputSchema": { "type": "object", "properties": { "group": group }, "required": ["group"], "additionalProperties": false },
            "annotations": { "readOnlyHint": true, "openWorldHint": false },
        },
        {
            "name": "add_link",
            "title": "Add a link",
            "description": "Keep a link at the end of a group, making the group when there's none by that name. An address that's already in the group isn't added twice.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "url": { "type": "string", "description": "The address; example.org gets https:// in front" },
                    "name": { "type": "string", "description": "What it's called; left out, the site's name is shown" },
                    "group": { "type": "string", "description": "The group's name; left out, the first group" },
                    "note": { "type": "string", "description": "A line shown under the name" },
                    "tags": { "type": "array", "items": { "type": "string" } },
                    "favorite": { "type": "boolean", "description": "Shown on the start page and the panel", "default": true },
                },
                "required": ["url"],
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

fn link_json(l: &Link) -> Value {
    json!({ "name": l.title(), "url": l.url, "note": l.note, "tags": l.tags, "favorite": l.favorite })
}

fn list_groups(ctx: &Ctx) -> Value {
    let book = ctx.load();
    let groups: Vec<&Group> = book.groups.iter().filter(|g| !kept_from_ai(g)).collect();
    if groups.is_empty() {
        return answer("There are no bookmarks yet. add_link keeps the first one.".into(), json!({ "groups": [] }), false);
    }
    let lines: Vec<String> = groups.iter().map(|g| format!("{}  {} {}", g.name, g.links.len(), if g.links.len() == 1 { "link" } else { "links" })).collect();
    let data: Vec<Value> = groups.iter().map(|g| json!({ "name": g.name, "icon": g.icon, "links": g.links.len() })).collect();
    answer(lines.join("\n"), json!({ "groups": data }), false)
}

fn list_group(ctx: &Ctx, args: &Value) -> Value {
    let Some(asked) = text(args, "group") else {
        return refused("list_group needs a group: its name from list_groups.".into());
    };
    let book = ctx.load();
    let Some(g) = book.groups.iter().find(|g| g.name.eq_ignore_ascii_case(asked.trim())) else {
        return refused(format!("There's no group called {asked}. list_groups has the groups."));
    };
    if kept_from_ai(g) {
        return kept(&g.name);
    }
    let lines: Vec<String> = g.links.iter().map(|l| format!("{}  {}", l.title(), l.url)).collect();
    let text = if lines.is_empty() { format!("{} has no links yet.", g.name) } else { lines.join("\n") };
    answer(text, json!({ "group": g.name, "links": g.links.iter().map(link_json).collect::<Vec<_>>() }), false)
}

fn add_link(ctx: &Ctx, args: &Value) -> Value {
    let url = store::normalize_url(&store::one_line(text(args, "url").unwrap_or("")));
    if url.is_empty() {
        return refused("add_link needs a url, such as https://example.org.".into());
    }
    let mut book = ctx.load();
    let asked = text(args, "group").map(store::one_line);
    let found = match &asked {
        Some(name) => book.groups.iter().position(|g| g.name.eq_ignore_ascii_case(name)),
        None => book.groups.iter().position(|g| !kept_from_ai(g)),
    };
    let made = found.is_none();
    let gi = match found {
        Some(i) if kept_from_ai(&book.groups[i]) => return kept(&book.groups[i].name),
        Some(i) => i,
        None => {
            book.groups.push(Group { name: asked.unwrap_or_else(|| FIRST_GROUP.to_string()), ..Default::default() });
            book.groups.len() - 1
        }
    };
    let group = book.groups[gi].name.clone();
    if let Some(there) = book.groups[gi].links.iter().find(|l| l.url == url) {
        return answer(format!("{url} is in {group} already, as {}.", there.title()), json!({ "group": group, "link": link_json(there), "added": false }), false);
    }
    let tags: Vec<String> = args.get("tags").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(store::one_line).filter(|t| !t.is_empty()).collect();
    let link = Link { note: store::one_line(text(args, "note").unwrap_or("")), tags, favorite: args.get("favorite").and_then(Value::as_bool).unwrap_or(true), ..Link::new(&store::one_line(text(args, "name").unwrap_or("")), &url) };
    let data = json!({ "group": group, "link": link_json(&link), "added": true, "group_made": made });
    let said = format!("Added {} to {group}{}.", link.title(), if made { ", a new group" } else { "" });
    book.groups[gi].links.push(link);
    match ctx.save(&book) {
        Ok(()) => answer(said, data, false),
        Err(e) => refused(format!("The bookmarks couldn't be saved: {e}")),
    }
}

fn call(ctx: &Ctx, name: &str, args: &Value) -> Result<Value, (i64, String)> {
    Ok(match name {
        "list_groups" => list_groups(ctx),
        "list_group" => list_group(ctx, args),
        "add_link" => add_link(ctx, args),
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
                "serverInfo": { "name": "rivet-bookmarks", "title": "Rivet Bookmarks", "version": env!("CARGO_PKG_VERSION") },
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
    let ctx = Ctx { book: store::book_path() };
    serve_on(&ctx, std::io::stdin().lock(), std::io::stdout().lock());
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A bookmarks file with two groups, one of them kept from AI, apart from every other test's.
    fn scratch(name: &str) -> (Ctx, PathBuf) {
        let dir = std::env::temp_dir().join(format!("rivet-bookmarks-mcp-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let book = dir.join("bookmarks");
        std::fs::write(&book, "[Work]\nicon=💼\nlink=Wiki\nurl=https://wiki.example.com\nnote=Team pages\ntags=docs, team\nlink=\nurl=https://mail.example.com\nfavorite=no\n\n[Private]\nai=no\nlink=Bank\nurl=https://bank.example.com\n").unwrap();
        (Ctx { book }, dir)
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
    fn lists_groups_but_not_one_kept_from_ai() {
        let (ctx, dir) = scratch("groups");
        let r = call_ok(&ctx, "list_groups", json!({}));
        assert_eq!(r["structuredContent"], json!({ "groups": [{ "name": "Work", "icon": "💼", "links": 2 }] }));
        assert_eq!(r["content"][0]["text"], "Work  2 links");
        let empty = Ctx { book: dir.join("none") };
        assert!(call_ok(&empty, "list_groups", json!({}))["content"][0]["text"].as_str().unwrap().starts_with("There are no bookmarks yet."));
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn lists_a_groups_links() {
        let (ctx, dir) = scratch("group");
        let r = call_ok(&ctx, "list_group", json!({ "group": "work" }));
        assert_eq!(r["structuredContent"]["links"][0], json!({ "name": "Wiki", "url": "https://wiki.example.com", "note": "Team pages", "tags": ["docs", "team"], "favorite": true }));
        assert_eq!(r["structuredContent"]["links"][1]["name"], "mail.example.com", "a link with no name shows its site");
        assert_eq!(r["content"][0]["text"], "Wiki  https://wiki.example.com\nmail.example.com  https://mail.example.com");
        assert!(call_err(&ctx, "list_group", json!({ "group": "Private" })).contains("kept from AI"));
        assert!(call_err(&ctx, "list_group", json!({ "group": "Home" })).contains("no group called Home"));
        assert!(call_err(&ctx, "list_group", json!({})).contains("needs a group"));
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn adds_links_and_makes_groups() {
        let (ctx, dir) = scratch("add");
        let r = call_ok(&ctx, "add_link", json!({ "url": "docs.example.com/start", "name": "Docs", "tags": ["docs"] }));
        assert_eq!(r["structuredContent"], json!({ "group": "Work", "link": { "name": "Docs", "url": "https://docs.example.com/start", "note": "", "tags": ["docs"], "favorite": true }, "added": true, "group_made": false }));
        assert_eq!(r["content"][0]["text"], "Added Docs to Work.");
        let again = call_ok(&ctx, "add_link", json!({ "url": "https://docs.example.com/start", "group": "WORK" }));
        assert_eq!(again["structuredContent"]["added"], false, "an address in the group already isn't added twice");
        let r = call_ok(&ctx, "add_link", json!({ "url": "https://trains.example.net", "group": "Trip", "favorite": false }));
        assert_eq!(r["content"][0]["text"], "Added trains.example.net to Trip, a new group.");
        assert!(call_err(&ctx, "add_link", json!({ "url": "https://x.example", "group": "private" })).contains("kept from AI"));
        assert!(call_err(&ctx, "add_link", json!({ "url": " " })).contains("needs a url"));
        let book = ctx.load();
        assert_eq!(book.groups.iter().map(|g| (g.name.as_str(), g.links.len())).collect::<Vec<_>>(), [("Work", 3), ("Private", 1), ("Trip", 1)]);
        assert_eq!(book.groups[1].ai, "no", "the rest of the file is kept as it was");
        assert!(!book.groups[2].links[0].favorite);
        let fresh = Ctx { book: dir.join("fresh/bookmarks") };
        call_ok(&fresh, "add_link", json!({ "url": "https://a.example" }));
        assert_eq!(fresh.load().groups[0].name, FIRST_GROUP, "with no groups, the first one is made");
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn speaks_mcp_on_stdio() {
        let (ctx, dir) = scratch("stdio");
        let input = [
            json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "t", "version": "1" } } }),
            json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
            json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }),
            json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": { "name": "list_groups", "arguments": {} } }),
            json!({ "jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": { "name": "list_group", "arguments": { "group": "Work" } } }),
            json!({ "jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": { "name": "add_link", "arguments": { "url": "https://news.example.org", "group": "Reading" } } }),
            json!({ "jsonrpc": "2.0", "id": 6, "method": "tools/call", "params": { "name": "delete_group", "arguments": {} } }),
            json!({ "jsonrpc": "2.0", "id": 7, "method": "resources/list" }),
            json!({ "jsonrpc": "2.0", "id": 8, "method": "ping" }),
        ];
        let text: String = input.iter().map(|m| format!("{m}\n")).collect::<String>() + "not json\n";
        let mut out = Vec::new();
        serve_on(&ctx, text.as_bytes(), &mut out);
        let replies: Vec<Value> = String::from_utf8(out).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        assert_eq!(replies.len(), 9, "the notification gets no reply");
        assert_eq!(replies[0]["result"]["protocolVersion"], "2025-06-18");
        assert_eq!(replies[0]["result"]["serverInfo"]["name"], "rivet-bookmarks");
        let names: Vec<&str> = replies[1]["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["list_groups", "list_group", "add_link"]);
        for r in &replies[2..5] {
            assert_eq!(r["result"]["isError"], false, "{r}");
        }
        assert!(std::fs::read_to_string(&ctx.book).unwrap().contains("[Reading]\n\nlink=\nurl=https://news.example.org\n"));
        assert_eq!((replies[5]["id"].as_i64(), replies[5]["error"]["code"].as_i64()), (Some(6), Some(-32602)));
        assert_eq!((replies[6]["id"].as_i64(), replies[6]["error"]["code"].as_i64()), (Some(7), Some(-32601)));
        assert_eq!(replies[7]["result"], json!({}));
        assert_eq!(replies[8]["error"]["code"], -32700);
        std::fs::remove_dir_all(dir).ok();
    }
}
