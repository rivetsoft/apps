//! `rivet-terminal mcp`: Rivet Terminal's tools for AI assistants, served by `rivet-tools` on
//! standard input and output, with no window. Each tool is declared once in `tools()`: what it
//! does, its arguments' schema and whether it reads, changes or destroys something. The AI Tools
//! page in Preferences lists the same tools. The rules are in docs/app-tools.md.
//!
//! The terminals live in the Rivet Terminal that is running, so every tool asks it over its own
//! socket (`crate::instance`), the one a later launch hands its window to. A command is typed
//! into a new tab of the person's own shell, where they see it run; it can do anything they
//! can, so it always asks first. Reading a terminal asks too, unless the person turned that off:
//! it can show passwords and keys.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use rivet_tools::{App, Tool, answer, refused};
use rivet_xdg::instance::Message;
use serde_json::{Value, json};

use crate::instance::{self, SessionInfo};

const INSTRUCTIONS: &str = "Tools for Rivet Terminal, a terminal with tabs and split panes. list_sessions has the terminals open now, each with a number; read_output gives the last lines one of them shows, with what scrolled off above; it asks the person first, since a terminal can show passwords and keys. run_command opens a new tab in the person's shell and types a command there, where they watch it run: it always asks them first, and it answers as soon as the command is started, with the new terminal's number, so read its output with read_output afterwards.";

/// The most lines read_output gives, and how many unless said.
const MOST_LINES: u64 = 2000;
const USUAL_LINES: u64 = 200;

/// The tools, as Preferences lists them and the tool server serves them.
pub fn tools() -> Vec<Tool> {
    vec![
        Tool::reads("list_sessions", "List open terminals", "See the terminals open in Rivet Terminal, with each one's number, window, tab, folder and what is running in it.", json!({ "type": "object", "properties": {}, "additionalProperties": false })),
        Tool::reads_private(
            "read_output",
            "Read a terminal's output",
            "Read the last lines of a terminal, including what has scrolled out of view. Up to 2,000 lines.",
            json!({ "type": "object", "properties": { "session": { "type": "integer", "description": "The terminal's number, from list_sessions or run_command." }, "lines": { "type": "integer", "minimum": 1, "maximum": MOST_LINES, "description": "How many lines, counted from the end. 200 unless said." } }, "required": ["session"], "additionalProperties": false }),
        ),
        Tool::destroys(
            "run_command",
            "Run a command in a new tab",
            "Open a new tab in Rivet Terminal and run a command there in the person's shell, where they can see it.",
            json!({ "type": "object", "properties": { "command": { "type": "string", "description": "The command, on one line, as it would be typed." }, "folder": { "type": "string", "description": "The folder to run it in, as an absolute path. The home folder unless said." } }, "required": ["command"], "additionalProperties": false }),
        )
        .open_world(),
    ]
}

const NOT_OPEN: &str = "Rivet Terminal isn't open, so there are no terminals to read.";
const NO_ANSWER: &str = "Rivet Terminal didn't answer. Its window may be hidden or busy; try again when it's showing.";

/// Ask the running Rivet Terminal. The refusal says whether none runs or it didn't answer.
fn ask(msg: &Message) -> Result<Message, Value> {
    match instance::ask(msg) {
        None => Err(refused(NOT_OPEN)),
        Some(reply) if reply.get("answered").is_none() => Err(refused(NO_ANSWER)),
        Some(reply) => Ok(reply),
    }
}

fn session_json(s: &SessionInfo) -> Value {
    json!({ "session": s.id, "window": s.window, "tab": s.tab, "title": s.title, "folder": s.cwd, "running": s.running, "focused": s.focused })
}

fn list_sessions() -> Result<Value, Value> {
    let mut msg = Message::new();
    msg.push("ask", "sessions");
    let all = instance::sessions(&ask(&msg)?);
    if all.is_empty() {
        return Ok(answer("Rivet Terminal has no terminals open.", json!({ "sessions": [] })));
    }
    let lines: Vec<String> = all
        .iter()
        .map(|s| {
            let folder = s.cwd.as_ref().map(|d| format!(" in {}", d.display())).unwrap_or_default();
            let running = s.running.as_ref().map(|r| format!(", running {r}")).unwrap_or_default();
            format!("{}: window {}, tab {}: {}{folder}{running}", s.id, s.window, s.tab, s.title)
        })
        .collect();
    Ok(answer(lines.join("\n"), json!({ "sessions": all.iter().map(session_json).collect::<Vec<_>>() })))
}

fn read_output(args: &Value) -> Result<Value, Value> {
    let Some(id) = args["session"].as_u64() else { return Err(refused("Give session as a terminal's number. list_sessions has them.")) };
    let lines = args["lines"].as_u64().unwrap_or(USUAL_LINES).clamp(1, MOST_LINES);
    let mut msg = Message::new();
    msg.push("ask", "output").push("session", id.to_string()).push("lines", lines.to_string());
    let reply = ask(&msg)?;
    if reply.get("missing").is_some() {
        return Err(refused(format!("There's no terminal numbered {id}. list_sessions has the ones open now.")));
    }
    let out: Vec<&str> = reply.all("line").collect();
    Ok(answer(out.join("\n"), json!({ "session": id, "lines": out })))
}

fn run_command(args: &Value) -> Result<Value, Value> {
    let command = args["command"].as_str().map(str::trim).unwrap_or("");
    if command.is_empty() {
        return Err(refused("Give the command to run as command."));
    }
    if command.contains(['\n', '\r']) {
        return Err(refused("Give command on one line. Join commands with && or ; as you would type them."));
    }
    let folder = match args["folder"].as_str().filter(|f| !f.is_empty()) {
        Some(f) => {
            let p = PathBuf::from(f);
            if !p.is_absolute() || !p.is_dir() {
                return Err(refused(format!("There's no folder at {f}. Give folder as an absolute path.")));
            }
            Some(p)
        }
        None => None,
    };
    let mut msg = Message::new();
    msg.push("ask", "run").push("run", command);
    if let Some(f) = &folder {
        msg.push("dir", f.to_string_lossy());
    }
    let reply = match instance::ask(&msg) {
        Some(reply) => reply,
        None => {
            // None is running: start one, and ask it once its window is up.
            let me = std::env::current_exe().map_err(|e| refused(format!("Rivet Terminal couldn't find its own program: {e}")))?;
            rivet_xdg::launch::spawn(&me, &[]).map_err(|e| refused(format!("Rivet Terminal couldn't be opened: {e}")))?;
            let until = Instant::now() + Duration::from_secs(10);
            loop {
                std::thread::sleep(Duration::from_millis(250));
                match instance::ask(&msg) {
                    Some(reply) => break reply,
                    None if Instant::now() < until => {}
                    None => return Err(refused("Rivet Terminal was started but its window didn't come up, so the command wasn't run.")),
                }
            }
        }
    };
    if reply.get("answered").is_none() {
        return Err(refused(format!("{NO_ANSWER} The command may not have run: list_sessions shows whether a new tab opened.")));
    }
    let Some(id) = reply.get("session").and_then(|s| s.parse::<u64>().ok()) else { return Err(refused(format!("The new tab couldn't be opened, so the command wasn't run{}", reply.get("error").map(|e| format!(": {e}")).unwrap_or_else(|| ".".into())))) };
    Ok(answer(format!("Started in terminal {id}. It runs in a tab the person can see; read_output with session {id} shows how it went."), json!({ "session": id, "command": command, "folder": folder })))
}

fn call(name: &str, args: &Value) -> Value {
    let done = match name {
        "list_sessions" => list_sessions(),
        "read_output" => read_output(args),
        "run_command" => run_command(args),
        other => Err(refused(format!("There's no tool called {other}."))),
    };
    match done {
        Ok(v) | Err(v) => v,
    }
}

/// The app's tools with the code that runs them.
pub fn app() -> App<'static> {
    App::new("terminal", "rivet-terminal", "Rivet Terminal", env!("CARGO_PKG_VERSION"), INSTRUCTIONS, tools(), call)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_tools::{Effect, Provider};

    #[test]
    fn lists_its_tools_with_their_effects() {
        let listed = app().with_switches(rivet_tools::Switches::default()).list();
        let effects: Vec<(&str, Effect)> = listed.iter().map(|t| (t["name"].as_str().unwrap(), Effect::of(t))).collect();
        assert_eq!(effects, [("terminal_list_sessions", Effect::Reads), ("terminal_read_output", Effect::ReadsPrivate), ("terminal_run_command", Effect::Destroys)]);
    }

    #[test]
    fn says_what_to_send() {
        let said = |v: Value| v["content"][0]["text"].as_str().unwrap().to_string();
        assert!(said(call("run_command", &json!({ "command": "  " }))).starts_with("Give the command"));
        assert!(said(call("run_command", &json!({ "command": "ls\nrm -rf x" }))).starts_with("Give command on one line"));
        assert!(said(call("run_command", &json!({ "command": "ls", "folder": "/no/such/folder" }))).starts_with("There's no folder at"));
        assert!(said(call("read_output", &json!({}))).starts_with("Give session"));
    }
}
