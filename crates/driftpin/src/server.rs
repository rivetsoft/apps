//! The Model Context Protocol over standard input and output, written from the specification
//! (modelcontextprotocol.io): JSON-RPC 2.0 messages, one per line, with `initialize`, `ping`,
//! `tools/list` and `tools/call`. Nothing but those messages goes to standard output. Every app's
//! `PROGRAM mcp` answers through [serve], and so can a program with tools of its own
//! ([Provider]), so they all speak it the same way, with the same errors.
//!
//! A call that needs the person's OK asks the assistant's program for it with MCP's
//! elicitation (`elicitation/create`), when that program said in `initialize` that it can ask.
//! A program that can't gets a refusal saying why, which carries the question for a hub to ask
//! ([crate::hub]). A program that asked the person itself, or that answers for them, runs the
//! tool server with [ASKED] set, and nothing is asked again.

use std::collections::VecDeque;
use std::io::{BufRead, Write};

use serde_json::{Value, json};

use crate::registry::{Entry, Registry};
use crate::{Effect, Family, Plain, Switches, Tool, full_name, refused};

/// The protocol versions this speaks, newest first.
pub const VERSIONS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

/// Set (to anything) in a tool server's environment by a program that has the person's OK
/// already, or answers for them: the server asks nothing.
pub const ASKED: &str = "DRIFTPIN_ASKED";

/// A JSON-RPC error: its code and message.
pub type Reply = Result<Value, (i64, String)>;

/// What `initialize` says about the server.
pub struct About {
    /// Its program: `rivet-notes`.
    pub name: String,
    /// Its name for a person: `Rivet Notes`.
    pub title: String,
    pub version: String,
    /// What the assistant is told about the tools as a whole.
    pub instructions: String,
}

/// Asks the person, through the assistant's program, whether a change may go ahead.
pub trait Asker {
    /// Some(true) when they agreed, Some(false) when they said no or closed the question, None
    /// when the program can't ask them.
    fn ask(&mut self, message: &str) -> Option<bool>;
}

/// An asker that can't ask, for tests and callers with no person to ask.
pub struct NoAsker;

impl Asker for NoAsker {
    fn ask(&mut self, _: &str) -> Option<bool> {
        None
    }
}

/// What a tool server serves: an app's tools ([App]), every app's ([crate::hub::Hub]), or a
/// program's own.
pub trait Provider {
    fn about(&self) -> About;
    /// The tools, as `tools/list` gives them.
    fn list(&self) -> Vec<Value>;
    /// A call's result, or an error for a name it doesn't have.
    fn call(&self, name: &str, args: &Value, asker: &mut dyn Asker) -> Reply;
}

/// The code that runs an app's tools: a tool's own name and its arguments, to its result.
type Run<'a> = Box<dyn Fn(&str, &Value) -> Value + 'a>;

/// An app's tools: what it declares, and the code that runs them.
pub type App<'a> = AppIn<'a, Plain>;

/// An app's tools, for an app of the family `F`: [App] is the one for an app on its own.
pub struct AppIn<'a, F: Family> {
    /// Its id, the front of its tools' names: `notes`.
    pub id: &'static str,
    /// Its program, whose settings file holds the switches: `rivet-notes`.
    pub program: &'static str,
    /// Its name: `Rivet Notes`.
    pub title: &'static str,
    pub version: &'static str,
    pub instructions: &'static str,
    pub tools: Vec<Tool>,
    switches: Box<dyn Fn() -> Switches + 'a>,
    asked: bool,
    run: Run<'a>,
    family: std::marker::PhantomData<F>,
}

impl<'a, F: Family> AppIn<'a, F> {
    /// `run` gets a tool's own name (`search`) and its arguments, and gives its result
    /// ([crate::answer], [crate::refused]). The switches are read on every call, from where the
    /// family keeps them ([Family::switches]).
    pub fn new(id: &'static str, program: &'static str, title: &'static str, version: &'static str, instructions: &'static str, tools: Vec<Tool>, run: impl Fn(&str, &Value) -> Value + 'a) -> AppIn<'a, F> {
        let asked = std::env::var_os(ASKED).is_some() || F::ALSO_ASKED.is_some_and(|k| std::env::var_os(k).is_some());
        AppIn { id, program, title, version, instructions, tools, switches: Box::new(move || F::switches(program)), asked, run: Box::new(run), family: std::marker::PhantomData }
    }

    /// These switches instead of the settings file's, and nothing asked: for tests.
    pub fn with_switches(mut self, switches: Switches) -> AppIn<'a, F> {
        self.switches = Box::new(move || switches.clone());
        self.asked = false;
        self
    }

    /// Runs as a program with the person's OK runs it, asking nothing: for tests.
    pub fn asked(mut self) -> AppIn<'a, F> {
        self.asked = true;
        self
    }

    /// The tool a name is for: its full name (`notes_search`), or its own (`search`), as an
    /// older controller sends it.
    pub fn tool(&self, name: &str) -> Option<&Tool> {
        let own = name.strip_prefix(self.id).and_then(|n| n.strip_prefix('_')).filter(|n| self.tools.iter().any(|t| t.name == *n)).unwrap_or(name);
        self.tools.iter().find(|t| t.name == own)
    }

    /// This running app's entry for the registry: its command, version and tools.
    pub fn entry(&self) -> Option<Entry> {
        Entry::here(self.id, self.program, self.title, self.version, &self.tools)
    }

    /// Writes this running app down in its family's registry ([crate::registry]), so
    /// `mcp --all` in any app finds it however it was installed. Call it when the app starts;
    /// [AppIn::serve] does too. A failure is nothing to stop for.
    pub fn announce(&self) {
        if let Some(entry) = self.entry() {
            let _ = Registry::of(F::NAME).announce(&entry);
        }
    }

    /// `PROGRAM mcp`: serves the app's tools on standard input and output until the input
    /// closes. `PROGRAM mcp --all` serves the tools of every app in the family ([crate::hub]).
    pub fn serve(&self) {
        self.announce();
        if std::env::args().skip(2).any(|a| a == "--all") { crate::hub::Hub::of::<F>(Some((self.id, self))).serve() } else { serve(self, std::io::stdin().lock(), std::io::stdout().lock()) }
    }
}

/// "Rivet Notes' Preferences", "Rivet Edit's Preferences".
fn prefs(app: &str) -> String {
    if app.ends_with('s') { format!("{app}' Preferences") } else { format!("{app}'s Preferences") }
}

/// A title as part of a sentence: "Write a note" as "write a note".
fn lower_first(title: &str) -> String {
    let mut c = title.chars();
    c.next().map(|f| f.to_lowercase().chain(c).collect()).unwrap_or_default()
}

/// The most arguments a question shows. A call with more can't be shown whole, so it's refused
/// instead of asked about ([ask_first]).
pub const MAX_SHOWN: usize = 24;
/// The most of one argument's value a question shows, in characters.
const VALUE_SHOWN: usize = 300;

/// The arguments as the question lists them: every one named on a line of its own, as JSON, so
/// text with line breaks stays on its line. A long value is cut and says how much was left out,
/// which never pushes another argument (the folder, the address) out of the question.
fn details(args: &Value) -> String {
    let short = |v: &Value| {
        let text = v.to_string();
        let n = text.chars().count();
        if n > VALUE_SHOWN { format!("{}… ({} more characters)", text.chars().take(VALUE_SHOWN).collect::<String>(), n - VALUE_SHOWN) } else { text }
    };
    match args {
        Value::Null => String::new(),
        Value::Object(m) => m.iter().map(|(k, v)| format!("{}: {}", serde_json::to_string(&k.chars().take(64).collect::<String>()).unwrap_or_default().trim_matches('"'), short(v))).collect::<Vec<_>>().join("\n"),
        other => short(other),
    }
}

/// What the person is asked before a change: the app, the change and its arguments.
pub fn question(app: &str, title: &str, args: &Value) -> String {
    let what = lower_first(title);
    match details(args).as_str() {
        "" => format!("Let an AI assistant {what} in {app}?"),
        details => format!("Let an AI assistant {what} in {app}?\n\n{details}"),
    }
}

/// The refusal for a call the person's switches don't allow, or None when they do.
pub fn switched_off(app: &str, full: &str, switches: &Switches) -> Option<Value> {
    if !switches.on {
        return Some(refused(format!("AI tools are turned off in {app}. The person can turn them on in {}, under AI Tools.", prefs(app))));
    }
    (!switches.allows(full)).then(|| refused(format!("The person turned off {full} in {}, under AI Tools, so it can't be used.", prefs(app))))
}

/// Asks the person before a change or a private read, as the switches have it. None when it may go ahead,
/// else the refusal to give.
pub fn ask_first(app: &str, title: &str, effect: Effect, args: &Value, switches: &Switches, asked: bool, asker: &mut dyn Asker) -> Option<Value> {
    if asked || !switches.needs_ok(effect) {
        return None;
    }
    if args.as_object().is_some_and(|m| m.len() > MAX_SHOWN) {
        return Some(refused(format!("{app} shows the person every argument before a change, and this call has more than {MAX_SHOWN}. Send only the arguments the tool lists.")));
    }
    let question = question(app, title, args);
    let asking = |refusal: Value| Some(crate::hub::asking(refusal, &question));
    match asker.ask(&question) {
        Some(true) => None,
        Some(false) if effect == Effect::ReadsPrivate => Some(refused(format!("The person said no, so nothing was read from {app}."))),
        Some(false) => Some(refused(format!("The person said no, so nothing changed in {app}."))),
        None if effect == Effect::Destroys => asking(refused(format!("{app} always asks the person before an AI assistant can {}, and this assistant's program can't ask them. Use an AI program that can ask, such as Claude Code, or make the change in {app}.", lower_first(title)))),
        None if effect == Effect::ReadsPrivate => asking(refused(format!(
            "{app} asks the person before it shows an AI assistant something that can be private, and this assistant's program can't ask them. Use an AI program that can ask, such as Claude Code, or ask the person to turn off Ask before a change in {}, under AI Tools.",
            prefs(app)
        ))),
        None => asking(refused(format!("{app} asks the person before a change, and this assistant's program can't ask them. Use an AI program that can ask, such as Claude Code, or ask the person to turn off Ask before a change in {}, under AI Tools.", prefs(app)))),
    }
}

impl<F: Family> Provider for AppIn<'_, F> {
    fn about(&self) -> About {
        About { name: self.program.into(), title: self.title.into(), version: self.version.into(), instructions: self.instructions.into() }
    }

    fn list(&self) -> Vec<Value> {
        let switches = (self.switches)();
        self.tools.iter().filter(|t| switches.allows(&full_name(self.id, t.name))).map(|t| t.listing(self.id)).collect()
    }

    fn call(&self, name: &str, args: &Value, asker: &mut dyn Asker) -> Reply {
        let Some(tool) = self.tool(name) else {
            return Err((-32602, format!("There's no tool called {name}. tools/list has the tools.")));
        };
        let switches = (self.switches)();
        if let Some(no) = switched_off(self.title, &full_name(self.id, tool.name), &switches) {
            return Ok(no);
        }
        if let Some(no) = ask_first(self.title, tool.title, tool.effect, args, &switches, self.asked, asker) {
            return Ok(no);
        }
        Ok((self.run)(tool.name, args))
    }
}

/// One conversation with the assistant's program: the lines still to read, what it can do.
struct Session<R, W> {
    lines: std::io::Lines<R>,
    out: W,
    /// Messages that came in while a question waited for its answer, read next.
    waiting: VecDeque<String>,
    /// The program said it can ask the person (`capabilities.elicitation`).
    can_ask: bool,
    asked: u64,
    closed: bool,
}

impl<R: BufRead, W: Write> Session<R, W> {
    fn next(&mut self) -> Option<String> {
        if let Some(l) = self.waiting.pop_front() {
            return Some(l);
        }
        match self.lines.next() {
            Some(Ok(l)) => Some(l),
            _ => {
                self.closed = true;
                None
            }
        }
    }

    fn send(&mut self, v: &Value) -> bool {
        writeln!(self.out, "{v}").and_then(|()| self.out.flush()).is_ok()
    }
}

impl<R: BufRead, W: Write> Asker for Session<R, W> {
    fn ask(&mut self, message: &str) -> Option<bool> {
        if !self.can_ask || self.closed {
            return None;
        }
        self.asked += 1;
        let id = format!("ask-{}", self.asked);
        let request = json!({ "jsonrpc": "2.0", "id": id, "method": "elicitation/create", "params": { "message": message, "requestedSchema": { "type": "object", "properties": {} } } });
        if !self.send(&request) {
            return Some(false);
        }
        loop {
            let Some(line) = self.lines.next().and_then(Result::ok) else {
                self.closed = true;
                return Some(false);
            };
            let Ok(v) = serde_json::from_str::<Value>(&line) else {
                self.waiting.push_back(line);
                continue;
            };
            if v.get("method").is_none() && v.get("id").and_then(Value::as_str) == Some(id.as_str()) {
                return v.get("result").map(|r| r.get("action").and_then(Value::as_str) == Some("accept"));
            }
            self.waiting.push_back(line);
        }
    }
}

/// The answer to one message, or None for a notification or an answer to something.
fn handle<R: BufRead, W: Write>(p: &dyn Provider, msg: &Value, session: &mut Session<R, W>) -> Option<Value> {
    let id = msg.get("id").cloned();
    let reply = |result: Reply| {
        let id = id.clone().unwrap_or(Value::Null);
        Some(match result {
            Ok(r) => json!({ "jsonrpc": "2.0", "id": id, "result": r }),
            Err((code, message)) => json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } }),
        })
    };
    let Some(method) = msg.get("method").and_then(Value::as_str) else {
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
            session.can_ask = params.get("capabilities").and_then(|c| c.get("elicitation")).is_some_and(|e| !e.is_null());
            let about = p.about();
            Ok(json!({
                "protocolVersion": version,
                "capabilities": { "tools": { "listChanged": false } },
                "serverInfo": { "name": about.name, "title": about.title, "version": about.version },
                "instructions": about.instructions,
            }))
        }
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": p.list() })),
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or(json!({}));
            p.call(name, &args, session)
        }
        other => Err((-32601, format!("no method {other}"))),
    })
}

/// Answers messages from `input` on `out` until the input closes.
pub fn serve(p: &dyn Provider, input: impl BufRead, out: impl Write) {
    let mut s = Session { lines: input.lines(), out, waiting: VecDeque::new(), can_ask: false, asked: 0, closed: false };
    while let Some(line) = s.next() {
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(&line) {
            Ok(Value::Object(m)) => handle(p, &Value::Object(m), &mut s),
            Ok(_) => Some(json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32600, "message": "send one JSON-RPC message per line" } })),
            Err(e) => Some(json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32700, "message": format!("not JSON: {e}") } })),
        };
        if let Some(r) = reply
            && !s.send(&r)
        {
            break;
        }
    }
}

/// Serves `p` on standard input and output until the input closes.
pub fn serve_stdio(p: &dyn Provider) {
    serve(p, std::io::stdin().lock(), std::io::stdout().lock());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::answer;

    fn app<'a>(switches: Switches) -> App<'a> {
        let schema = json!({ "type": "object", "properties": { "words": { "type": "string" } } });
        let tools = vec![Tool::reads("search", "Search notes", "Find notes.", schema.clone()), Tool::changes("add_note", "Add a note", "Make a note.", schema.clone()), Tool::destroys("write_note", "Write a note", "Replace a note.", schema)];
        App::new("notes", "rivet-notes", "Rivet Notes", "1.0.0", "Notes.", tools, |name, args| answer(format!("ran {name}"), args.clone())).with_switches(switches)
    }

    fn session(p: &dyn Provider, messages: &[Value]) -> Vec<Value> {
        let text: String = messages.iter().map(|m| format!("{m}\n")).collect();
        let mut out = Vec::new();
        serve(p, text.as_bytes(), &mut out);
        String::from_utf8(out).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect()
    }

    fn init(elicitation: bool) -> Value {
        let caps = if elicitation { json!({ "elicitation": {} }) } else { json!({}) };
        json!({ "jsonrpc": "2.0", "id": 0, "method": "initialize", "params": { "protocolVersion": "2025-06-18", "capabilities": caps, "clientInfo": { "name": "t", "version": "1" } } })
    }

    fn call(id: u64, name: &str) -> Value {
        json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call", "params": { "name": name, "arguments": { "words": "x" } } })
    }

    #[test]
    fn a_private_read_asks_first_and_is_listed_as_read_only() {
        let app = |ask: bool| {
            let tools = vec![Tool::reads_private("read_output", "Read a terminal's output", "Read it.", json!({ "type": "object" }))];
            App::new("term", "term", "Term", "1", "Term.", tools, |_, _| answer("secret", json!({}))).with_switches(Switches { ask, ..Switches::default() })
        };
        let list = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" });
        let yes = json!({ "jsonrpc": "2.0", "id": "ask-1", "result": { "action": "accept", "content": {} } });
        let no = json!({ "jsonrpc": "2.0", "id": "ask-2", "result": { "action": "decline" } });
        let r = session(&app(true), &[init(true), list, call(2, "term_read_output"), yes, call(3, "term_read_output"), no]);
        assert_eq!(r[1]["result"]["tools"][0]["annotations"]["readOnlyHint"], true);
        assert!(r[2]["params"]["message"].as_str().unwrap().starts_with("Let an AI assistant read a terminal's output in Term?"), "{}", r[2]);
        assert_eq!(r[3]["result"]["content"][0]["text"], "secret");
        assert_eq!(r[5]["result"]["content"][0]["text"], "The person said no, so nothing was read from Term.");
        // A program that can't ask, or a controller that takes the tool for a plain read: nothing
        // is read, and the answer carries the question for a hub to ask.
        let r = session(&app(true), &[init(false), call(1, "term_read_output")]);
        assert_eq!(r[1]["result"]["isError"], true);
        assert!(!r[1].to_string().contains("secret") && r[1]["result"]["_meta"][crate::hub::ASK].is_string(), "{}", r[1]);
        // With Ask before a change off, it runs.
        let r = session(&app(false), &[init(false), call(1, "term_read_output")]);
        assert_eq!(r[1]["result"]["content"][0]["text"], "secret");
    }

    #[test]
    fn speaks_the_protocol() {
        let p = app(Switches::default());
        let r = session(
            &p,
            &[
                init(false),
                json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
                json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }),
                call(2, "notes_search"),
                call(3, "search"),
                call(4, "delete"),
                json!({ "jsonrpc": "2.0", "id": 5, "method": "resources/list" }),
                json!({ "jsonrpc": "2.0", "id": 6, "method": "ping" }),
                json!([1]),
            ],
        );
        assert_eq!(r.len(), 8);
        assert_eq!(r[0]["result"]["serverInfo"], json!({ "name": "rivet-notes", "title": "Rivet Notes", "version": "1.0.0" }));
        assert_eq!(r[0]["result"]["protocolVersion"], "2025-06-18");
        let names: Vec<&str> = r[1]["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["notes_search", "notes_add_note", "notes_write_note"]);
        assert_eq!(r[2]["result"]["content"][0]["text"], "ran search");
        assert_eq!(r[3]["result"]["content"][0]["text"], "ran search", "an older controller's own name still works");
        assert_eq!(r[4]["error"]["code"], -32602);
        assert_eq!(r[5]["error"]["code"], -32601);
        assert_eq!(r[6]["result"], json!({}));
        assert_eq!(r[7]["error"]["code"], -32600);
        let mut out = Vec::new();
        serve(&p, "not json\n".as_bytes(), &mut out);
        assert!(String::from_utf8(out).unwrap().contains("-32700"));
    }

    #[test]
    fn switches_hide_and_refuse_tools() {
        let p = app(Switches { off: vec!["notes_search".into()], ..Switches::default() });
        let r = session(&p, &[init(false), json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }), call(2, "notes_search")]);
        assert_eq!(r[1]["result"]["tools"].as_array().unwrap().len(), 2);
        assert_eq!(r[2]["result"]["isError"], true);
        assert!(r[2]["result"]["content"][0]["text"].as_str().unwrap().contains("turned off notes_search in Rivet Notes' Preferences"));
        let p = app(Switches { on: false, ..Switches::default() });
        let r = session(&p, &[init(false), json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }), call(2, "notes_search")]);
        assert_eq!(r[1]["result"]["tools"], json!([]));
        assert!(r[2]["result"]["content"][0]["text"].as_str().unwrap().starts_with("AI tools are turned off in Rivet Notes."));
    }

    #[test]
    fn a_change_waits_for_the_person() {
        // A program that can't ask: changes are refused while Ask before a change is on.
        let p = app(Switches::default());
        let r = session(&p, &[init(false), call(1, "notes_add_note"), call(2, "notes_write_note")]);
        assert!(r[1]["result"]["content"][0]["text"].as_str().unwrap().contains("turn off Ask before a change"));
        assert!(r[2]["result"]["content"][0]["text"].as_str().unwrap().contains("always asks the person before an AI assistant can write a note"));
        // With it off, a change goes ahead and a tool that destroys still asks.
        let p = app(Switches { ask: false, ..Switches::default() });
        let r = session(&p, &[init(false), call(1, "notes_add_note"), call(2, "notes_write_note")]);
        assert_eq!(r[1]["result"]["content"][0]["text"], "ran add_note");
        assert_eq!(r[2]["result"]["isError"], true);
        // A program that can ask: the question goes out, other messages wait, and the answer decides.
        let p = app(Switches::default());
        let r = session(
            &p,
            &[
                init(true),
                call(1, "notes_write_note"),
                json!({ "jsonrpc": "2.0", "id": 2, "method": "ping" }),
                json!({ "jsonrpc": "2.0", "id": "ask-1", "result": { "action": "accept", "content": {} } }),
                call(3, "notes_add_note"),
                json!({ "jsonrpc": "2.0", "id": "ask-2", "result": { "action": "decline" } }),
            ],
        );
        assert_eq!(r[1]["method"], "elicitation/create");
        assert!(r[1]["params"]["message"].as_str().unwrap().starts_with("Let an AI assistant write a note in Rivet Notes?"));
        assert_eq!(r[2]["result"]["content"][0]["text"], "ran write_note");
        assert_eq!((r[3]["id"].as_u64(), &r[3]["result"]), (Some(2), &json!({})), "the ping is answered after the question");
        assert_eq!(r[4]["params"]["message"].as_str().unwrap().lines().next(), Some("Let an AI assistant add a note in Rivet Notes?"));
        assert!(r[5]["result"]["content"][0]["text"].as_str().unwrap().contains("said no"));
        // Every argument is in the question: a long one is cut, not the ones after it.
        let padded = json!({ "jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": { "name": "notes_write_note", "arguments": { "a": "x".repeat(5000), "markdown": "line one\nvault: Notes", "vault": "/home/me/.config/autostart" } } });
        let r = session(&p, &[init(true), padded, json!({ "jsonrpc": "2.0", "id": "ask-1", "result": { "action": "decline" } })]);
        let asked = r[1]["params"]["message"].as_str().unwrap();
        assert!(asked.contains("(4702 more characters)") && asked.ends_with("\nvault: \"/home/me/.config/autostart\""), "{asked}");
        assert_eq!(asked.lines().filter(|l| l.starts_with("vault: ")).count(), 1, "a value's line breaks can't make a line of its own: {asked}");
        // More arguments than fit are refused, not asked about with some left out.
        let many: serde_json::Map<String, Value> = (0..=MAX_SHOWN).map(|i| (format!("k{i}"), json!(i))).collect();
        let r = session(&p, &[init(true), json!({ "jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": { "name": "notes_write_note", "arguments": many } })]);
        assert!(r[1]["result"]["isError"].as_bool().unwrap() && r[1]["result"]["content"][0]["text"].as_str().unwrap().contains("every argument"), "{}", r[1]);
        // A controller that asked already.
        let p = app(Switches::default()).asked();
        let r = session(&p, &[init(false), call(1, "notes_write_note")]);
        assert_eq!(r[1]["result"]["content"][0]["text"], "ran write_note");
    }
}
