//! The tool server an engine gets for a Rivet's computer: the Model Context Protocol, one JSON
//! message a line on standard input and output. Its three tools, `run`, `read_file` and
//! `write_file`, all run inside the Rivet's container. The engine is told to allow these and
//! nothing else, so the Rivet's tools never run on the desktop.
//!
//! The computer wakes on a tool call and sleeps after [IDLE] without one, and when the engine
//! closes the server.

use std::io::{BufRead, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::{Computer, HOME, SHARED};

/// The server's name, which the engines put in front of its tools (`mcp__computer__run`).
pub const NAME: &str = "computer";
/// How long a computer stays awake with no tool call.
pub const IDLE: Duration = Duration::from_secs(10 * 60);
const LIMIT: u64 = 120;
const MAX_LIMIT: u64 = 1800;

/// Answers the engine until it closes standard input, then puts the computer to sleep.
pub fn serve(computer: Computer, input: impl BufRead, mut output: impl Write) {
    let used = Arc::new(Mutex::new(Instant::now()));
    let closed = Arc::new(AtomicBool::new(false));
    let idle = {
        let (computer, used, closed) = (computer.clone(), used.clone(), closed.clone());
        std::thread::spawn(move || {
            while !closed.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_secs(2));
                let quiet = used.lock().map(|u| u.elapsed() > IDLE).unwrap_or(false);
                if quiet && computer.state() == crate::State::Awake {
                    let _ = computer.sleep();
                }
            }
        })
    };
    for line in input.lines() {
        let Ok(line) = line else { break };
        let Ok(message) = serde_json::from_str::<Value>(&line) else { continue };
        if let Some(reply) = handle(&computer, &message, &used)
            && writeln!(output, "{reply}").and_then(|_| output.flush()).is_err()
        {
            break;
        }
    }
    closed.store(true, Ordering::Relaxed);
    let _ = idle.join();
    let _ = computer.sleep();
}

/// The reply to one message. None for a notification.
pub fn handle(computer: &Computer, message: &Value, used: &Mutex<Instant>) -> Option<Value> {
    let id = message.get("id")?.clone();
    let method = message.get("method").and_then(Value::as_str).unwrap_or("");
    let params = message.get("params").cloned().unwrap_or(Value::Null);
    let result = match method {
        "initialize" => {
            let version = params.get("protocolVersion").and_then(Value::as_str).unwrap_or("2025-06-18");
            json!({"protocolVersion": version, "capabilities": {"tools": {}}, "serverInfo": {"name": NAME, "version": env!("CARGO_PKG_VERSION")}, "instructions": about(computer)})
        }
        "ping" => json!({}),
        "tools/list" => json!({"tools": tools()}),
        "tools/call" => {
            if let Ok(mut u) = used.lock() {
                *u = Instant::now();
            }
            let result = call(computer, &params);
            if let Ok(mut u) = used.lock() {
                *u = Instant::now();
            }
            result
        }
        _ => return Some(json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": format!("There's no {method} here.")}})),
    };
    Some(json!({"jsonrpc": "2.0", "id": id, "result": result}))
}

/// What the Rivet is told about its computer.
fn about(computer: &Computer) -> String {
    let s = &computer.settings;
    let mut text = format!("Your own computer: a Debian Linux container, where you are root, with your home folder at {HOME}. It keeps your files and what you install. ");
    let apps: Vec<String> = computer.apps().iter().map(|a| if a.name == a.program { a.program.to_string() } else { format!("{} ({})", a.program, a.name) }).collect();
    if !apps.is_empty() {
        text.push_str(&format!("It has these Rivet apps, by program: {}. It has no screen, so use them from the command line, where --help says what each one does. ", apps.join(", ")));
    }
    text.push_str(match (s.network, s.host) {
        (false, _) => "It has no network. ",
        (true, false) => "It has the internet. ",
        (true, true) => "It has the internet, and programs running on the person's computer answer at host.containers.internal (host.docker.internal under Docker). ",
    });
    if let Some(shared) = &s.shared {
        text.push_str(&format!("The person shared a folder with you at {SHARED}, {}. ", if shared.writable { "which you can change" } else { "to read only" }));
    }
    text.push_str("Nothing else of the person's computer is here.");
    text
}

fn tools() -> Value {
    json!([
        {"name": "run", "description": "Run a bash command in your computer, in your home folder, and get what it printed and its exit status.", "inputSchema": {"type": "object", "properties": {"command": {"type": "string"}, "timeout_secs": {"type": "integer", "description": format!("Seconds before it's stopped: {LIMIT} unless set, at most {MAX_LIMIT}.")}}, "required": ["command"]}},
        {"name": "read_file", "description": "Read a text file in your computer. A relative path is from your home folder.", "inputSchema": {"type": "object", "properties": {"path": {"type": "string"}}, "required": ["path"]}},
        {"name": "write_file", "description": "Write a text file in your computer, making its folders. A relative path is from your home folder. Replaces the file if it's there.", "inputSchema": {"type": "object", "properties": {"path": {"type": "string"}, "content": {"type": "string"}}, "required": ["path", "content"]}}
    ])
}

fn call(computer: &Computer, params: &Value) -> Value {
    let args = params.get("arguments").cloned().unwrap_or(Value::Null);
    let text = |k: &str| args.get(k).and_then(Value::as_str);
    let ran = match params.get("name").and_then(Value::as_str).unwrap_or("") {
        "run" => match text("command") {
            Some(c) => computer.run(c, Duration::from_secs(args.get("timeout_secs").and_then(Value::as_u64).unwrap_or(LIMIT).clamp(1, MAX_LIMIT))),
            None => return reply("run needs a command.", true),
        },
        "read_file" => match text("path") {
            Some(p) => computer.read_file(p, Duration::from_secs(LIMIT)),
            None => return reply("read_file needs a path.", true),
        },
        "write_file" => match (text("path"), text("content")) {
            (Some(p), Some(c)) => {
                if over(computer).is_some() {
                    return reply(&full(computer), true);
                }
                computer.write_file(p, c.as_bytes(), Duration::from_secs(LIMIT))
            }
            _ => return reply("write_file needs a path and its content.", true),
        },
        other => return reply(&format!("There's no tool called {other} here."), true),
    };
    let ran = match ran {
        Ok(r) => r,
        Err(e) => return reply(&e, true),
    };
    let mut out = ran.output;
    match ran.code {
        Some(0) => {}
        Some(n) => out.push_str(&format!("\n[exit status {n}]")),
        None => out.push_str("\n[stopped: it took too long]"),
    }
    if over(computer).is_some() {
        out.push_str(&format!("\n[{}]", full(computer)));
    }
    reply(out.trim_start_matches('\n'), ran.code != Some(0))
}

/// How far over its disk limit the home folder is, in megabytes.
fn over(computer: &Computer) -> Option<u64> {
    let limit = u64::from(computer.settings.disk_gb) * 1024;
    computer.home_mb().filter(|mb| *mb > limit).map(|mb| mb - limit)
}

fn full(computer: &Computer) -> String {
    format!("Your home folder is over its {} GB limit. Delete files before writing more.", computer.settings.disk_gb)
}

fn reply(text: &str, error: bool) -> Value {
    json!({"content": [{"type": "text", "text": text}], "isError": error})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Kind, Runtime, Settings};

    fn nowhere() -> Computer {
        Computer::new(Runtime::new(Kind::Podman, "/no/such/podman"), "ada", Settings { on: true, ..Settings::default() })
    }

    fn ask(c: &Computer, m: Value) -> Option<Value> {
        handle(c, &m, &Mutex::new(Instant::now()))
    }

    #[test]
    fn it_introduces_itself_and_lists_three_tools() {
        let c = nowhere();
        let init = ask(&c, json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-03-26"}})).unwrap();
        assert_eq!(init["result"]["protocolVersion"], "2025-03-26");
        assert_eq!(init["result"]["serverInfo"]["name"], NAME);
        assert!(ask(&c, json!({"jsonrpc": "2.0", "method": "notifications/initialized"})).is_none(), "a notification gets no reply");
        let list = ask(&c, json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"})).unwrap();
        let names: Vec<&str> = list["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["run", "read_file", "write_file"]);
        assert_eq!(ask(&c, json!({"jsonrpc": "2.0", "id": 3, "method": "resources/list"})).unwrap()["error"]["code"], -32601);
    }

    #[test]
    fn its_tools_run_at_the_computers_provider_and_it_sleeps_when_the_engine_closes() {
        let fake = std::sync::Arc::new(crate::fake::Fake::scripted(|argv, _| match argv {
            ["du", ..] => crate::Ran { code: Some(0), output: "12\t/home/rivet\n".into() },
            ["bash", "-lc", "false"] => crate::Ran { code: Some(3), output: "no".into() },
            _ => crate::Ran { code: Some(0), output: "done".into() },
        }));
        let c = Computer::at(fake.clone(), "home", "ada", Settings { on: true, ..Settings::default() }, None);
        let call = |n: u64, name: &str, arguments: Value| json!({"jsonrpc": "2.0", "id": n, "method": "tools/call", "params": {"name": name, "arguments": arguments}}).to_string();
        let input = [call(1, "write_file", json!({"path": "site/index.html", "content": "<h1>hi</h1>"})), call(2, "read_file", json!({"path": "site/index.html"})), call(3, "run", json!({"command": "false"})), call(4, "read_file", json!({"path": "nope"}))].join("\n");
        let mut output = Vec::new();
        serve(c.clone(), input.as_bytes(), &mut output);
        let replies: Vec<Value> = String::from_utf8(output).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        let said = |i: usize| (replies[i]["result"]["content"][0]["text"].as_str().unwrap().to_string(), replies[i]["result"]["isError"].as_bool().unwrap());
        assert_eq!(said(0), (String::new(), false));
        assert_eq!(said(1), ("<h1>hi</h1>".to_string(), false));
        assert_eq!(said(2), ("no\n[exit status 3]".to_string(), true));
        assert_eq!(said(3), ("cat: nope: No such file or directory\n[exit status 1]".to_string(), true));
        let id = c.id().unwrap();
        assert_eq!(fake.computer(&id).unwrap().files.get("/home/rivet/site/index.html").map(Vec::as_slice), Some(&b"<h1>hi</h1>"[..]));
        assert_eq!(c.state(), crate::State::Asleep, "closing the server puts the computer to sleep");
        assert_eq!(fake.computers().len(), 1);
    }

    #[test]
    fn it_tells_the_rivet_which_rivet_apps_its_computer_has() {
        let fake = std::sync::Arc::new(crate::fake::Fake::new());
        let c = Computer::at(fake.clone(), "home", "ada", Settings { on: true, ..Settings::default() }, None);
        let with = about(&c);
        assert!(with.contains("It has these Rivet apps, by program: rivet-notes (Rivet Notes), rivet (Rivet Files), rivet-edit (Rivet Edit), "), "{with}");
        assert!(with.contains(", rivetctl. It has no screen"), "{with}");
        assert!(!about(&c.with_image(crate::Image::Plain)).contains("Rivet apps"), "a plain computer doesn't mention them");
        assert!(fake.calls().is_empty(), "nothing is made or woken to say it");
    }

    #[test]
    fn a_call_without_a_runtime_fails_in_words() {
        let c = nowhere();
        let r = ask(&c, json!({"jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": {"name": "run", "arguments": {"command": "ls"}}})).unwrap();
        assert_eq!(r["result"]["isError"], true);
        assert_eq!(r["result"]["content"][0]["text"], crate::MISSING);
        let r = ask(&c, json!({"jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": {"name": "rm_rf", "arguments": {}}})).unwrap();
        assert!(r["result"]["content"][0]["text"].as_str().unwrap().contains("no tool called rm_rf"));
    }
}
