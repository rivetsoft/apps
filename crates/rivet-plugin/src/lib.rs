//! Write a plugin for the Rivet apps in Rust (docs/extensions-api.md). A plugin's program reads
//! the app's messages on its standard input and answers on its standard output; [run] does that,
//! and calls a [Plugin]'s methods for what arrives. Everything a plugin sends or asks for goes
//! through [Cx]: status items, diagnostics, a line for the person, and reading or changing the
//! open document. API 3 adds the questions an app asks while the person works ([Plugin::complete],
//! [Plugin::hover], [Plugin::codeblock], [Plugin::links], [Plugin::tags]), each answered within a
//! short budget, settings changed while it runs ([Plugin::settings_changed]), and a place of its
//! own: small values ([Cx::get], [Cx::set]) and a folder ([Cx::data_dir]). A question the app
//! called off (`$/cancel`) before it was read is answered as cancelled without asking the plugin.
//!
//! ```no_run
//! use rivet_plugin::{Cx, Plugin, protocol::Event};
//!
//! struct Words;
//!
//! impl Plugin for Words {
//!     fn event(&mut self, cx: &mut Cx, ev: &Event) {
//!         let n = ev.document.as_ref().and_then(|d| d.text.as_ref()).map_or(0, |t| t.split_whitespace().count());
//!         cx.status("words", &format!("{n} words"));
//!     }
//! }
//!
//! fn main() {
//!     rivet_plugin::run(Words);
//! }
//! ```
//!
//! Standard error is the author's: it shows in the terminal the app was started from.

#![forbid(unsafe_code)]

use std::collections::{HashSet, VecDeque};
use std::io::{BufRead, Write};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};

use serde_json::{Map, Value, json};

use protocol::view::Node;
use protocol::{Applied, CodeBlock, Complete, CompletionItem, Completions, Diagnostic, Diagnostics, Document, EditRequest, Event, Hover, Init, Link, Links, Ready, Status, Tags, TextEdit, methods};
pub use rivet_ext_protocol as protocol;

/// What a command, a click or an action asks the app to do (API 1's outcome). A change to the
/// text needs `permissions=write`; [Cx::edit] is API 2's way, as one undo step.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    pub message: Option<String>,
    pub copy: Option<String>,
    pub insert: Option<String>,
    pub replace: Option<String>,
    /// An absolute path.
    pub open: Option<String>,
}

impl Outcome {
    /// Only a line for the person.
    pub fn message(text: impl Into<String>) -> Outcome {
        Outcome { message: Some(text.into()), ..Default::default() }
    }

    pub fn to_json(&self) -> Value {
        let mut o = serde_json::Map::new();
        for (k, v) in [("message", &self.message), ("copy", &self.copy), ("insert", &self.insert), ("replace", &self.replace), ("open", &self.open)] {
            if let Some(v) = v {
                o.insert(k.into(), v.clone().into());
            }
        }
        Value::Object(o)
    }
}

/// A row in a panel (API 1).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    pub id: Option<String>,
    pub label: String,
    pub sub: String,
    pub heading: bool,
    pub quiet: bool,
    /// `normal`, `accent`, `warning` or `danger`.
    pub state: String,
}

impl Row {
    pub fn to_json(&self) -> Value {
        let mut v = json!({"label": self.label, "sub": self.sub, "heading": self.heading, "quiet": self.quiet, "state": self.state});
        if let Some(id) = &self.id {
            v["id"] = id.clone().into();
        }
        v
    }
}

/// What a plugin does. Every method has a default, so a plugin writes only what it adds. An
/// error's words are shown to the person as they are.
pub trait Plugin {
    /// After `initialize`: [Cx::init] says which app this is and what it can do.
    fn initialize(&mut self, _cx: &mut Cx) {}
    /// Something it listens for (`listen=`) happened.
    fn event(&mut self, _cx: &mut Cx, _ev: &Event) {}
    /// One of its commands was chosen. `context` is API 1's context (the open file, the folder,
    /// and with `read` the text and selection).
    fn command(&mut self, _cx: &mut Cx, command: &str, _context: &Value) -> Result<Outcome, String> {
        Err(format!("no command {command}"))
    }
    /// A panel's rows.
    fn panel(&mut self, _cx: &mut Cx, _panel: &str, _context: &Value) -> Result<Vec<Row>, String> {
        Ok(Vec::new())
    }
    /// A panel's row clicked.
    fn click(&mut self, _cx: &mut Cx, _panel: &str, _row: &str, _context: &Value) -> Result<Outcome, String> {
        Ok(Outcome::default())
    }
    /// The text formatted, by a formatter with no filter.
    fn format(&mut self, _cx: &mut Cx, formatter: &str, _context: &Value) -> Result<String, String> {
        Err(format!("no formatter {formatter}"))
    }
    /// A Files action on these paths.
    fn action(&mut self, _cx: &mut Cx, action: &str, _paths: &[String]) -> Result<Outcome, String> {
        Err(format!("no action {action}"))
    }
    /// Suggestions at `q.at` (`complete.ID=`, API 3). [Complete::typed] reads what's being typed.
    /// The app waits 300 ms, so answer fast or not at all.
    fn complete(&mut self, _cx: &mut Cx, _q: &Complete) -> Vec<CompletionItem> {
        Vec::new()
    }
    /// Words about the character at `q.at`, in Markdown (`hover.ID=`, API 3). 500 ms.
    fn hover(&mut self, _cx: &mut Cx, _q: &Complete) -> Option<Hover> {
        None
    }
    /// A Notes code block of one of its languages drawn as a view (`codeblock.ID=`, API 3); None
    /// has it shown as code.
    fn codeblock(&mut self, _cx: &mut Cx, _block: &CodeBlock) -> Option<Node> {
        None
    }
    /// Links a note has beyond its own (`links.ID=`, API 3).
    fn links(&mut self, _cx: &mut Cx, _doc: &Document) -> Vec<Link> {
        Vec::new()
    }
    /// Tags a note has beyond its own, without `#` (`tags.ID=`, API 3).
    fn tags(&mut self, _cx: &mut Cx, _doc: &Document) -> Vec<String> {
        Vec::new()
    }
    /// The person changed its settings while it ran (API 3); [Cx::init]'s settings are the new
    /// ones already.
    fn settings_changed(&mut self, _cx: &mut Cx) {}
}

/// The plugin's side of the conversation: what it sends the app, and what it asks of it.
pub struct Cx {
    /// What the app sent, read on a thread of its own so a call off can be seen before the
    /// question it calls off is answered.
    input: Receiver<Value>,
    output: Box<dyn Write>,
    /// What arrived while waiting for an answer, handled after.
    queue: VecDeque<Value>,
    /// Questions the app no longer wants answered (`$/cancel`), by id.
    cancelled: HashSet<String>,
    next: u64,
    /// What `initialize` said: the app, its version and what it can do. Default until it's in.
    pub init: Init,
    /// The API this program speaks with the app.
    pub api: u32,
}

impl Cx {
    /// Over these streams instead of standard input and output, for tests.
    pub fn over(mut input: impl BufRead + Send + 'static, output: impl Write + 'static) -> Cx {
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let mut line = String::new();
            loop {
                line.clear();
                match input.read_line(&mut line) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {}
                }
                if let Ok(v) = serde_json::from_str::<Value>(&line)
                    && tx.send(v).is_err()
                {
                    break;
                }
            }
        });
        Cx { input: rx, output: Box::new(output), queue: VecDeque::new(), cancelled: HashSet::new(), next: 0, init: Init::default(), api: protocol::API }
    }

    fn send(&mut self, v: Value) {
        let _ = writeln!(self.output, "{v}").and_then(|_| self.output.flush());
    }

    fn notify(&mut self, method: &str, params: Value) {
        self.send(json!({"jsonrpc": "2.0", "method": method, "params": params}));
    }

    /// The next message from the app; None once it's gone.
    fn receive(&mut self) -> Option<Value> {
        if let Some(v) = self.queue.pop_front() {
            return Some(v);
        }
        self.input.recv().ok()
    }

    /// Takes in what has arrived without waiting, noting what the app called off. True when
    /// the question `id` is one of them.
    fn called_off(&mut self, id: &Value) -> bool {
        while let Ok(v) = self.input.try_recv() {
            self.queue.push_back(v);
        }
        for v in &self.queue {
            if v.get("method").and_then(Value::as_str) == Some(methods::CANCEL)
                && let Some(c) = v.get("params").and_then(|p| p.get("id"))
            {
                self.cancelled.insert(c.to_string());
            }
        }
        self.cancelled.remove(&id.to_string())
    }

    /// Asks the app and waits for its answer; what else arrives meanwhile is handled after.
    fn request(&mut self, method: &str, params: Value) -> Result<Value, String> {
        self.next += 1;
        let id = format!("p{}", self.next);
        self.send(json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        let mut held = Vec::new();
        let answer = loop {
            let Some(v) = self.receive() else { break Err("the app has gone".to_string()) };
            if v.get("method").is_none() && v.get("id").and_then(Value::as_str) == Some(id.as_str()) {
                break match v.get("error") {
                    Some(e) => Err(e.get("message").and_then(Value::as_str).unwrap_or("the app refused").to_string()),
                    None => Ok(v.get("result").cloned().unwrap_or(Value::Null)),
                };
            }
            held.push(v);
        };
        // Ahead of what's still queued, in the order they came.
        for v in held.into_iter().rev() {
            self.queue.push_front(v);
        }
        answer
    }

    /// Whether the app can do this ([protocol::caps]).
    pub fn can(&self, cap: &str) -> bool {
        self.init.can(cap)
    }

    /// Shows words in a status bar item it declared (`status.ID=`).
    pub fn status(&mut self, id: &str, text: &str) {
        self.set_status(Status { id: id.into(), text: text.into(), ..Default::default() });
    }

    pub fn set_status(&mut self, s: Status) {
        self.notify(methods::STATUS, s.to_json());
    }

    /// Takes a status bar item away.
    pub fn clear_status(&mut self, id: &str) {
        self.notify(methods::STATUS_CLEAR, json!({"id": id}));
    }

    /// Every problem it finds in a file now, in place of the ones before; none clears them.
    pub fn diagnostics(&mut self, file: &str, version: Option<u64>, items: Vec<Diagnostic>) {
        self.notify(methods::DIAGNOSTICS, Diagnostics { file: file.into(), version, items }.to_json());
    }

    /// A line for the person, where the app shows its notes.
    pub fn message(&mut self, text: &str, error: bool) {
        self.notify(methods::MESSAGE, json!({"text": text, "error": error}));
    }

    /// The open document, as the app has it now. Needs `permissions=read`.
    pub fn read(&mut self) -> Result<Document, String> {
        self.request(methods::READ, Value::Null).map(|v| Document::from_json(&v))
    }

    /// One of its own small values, kept by the app beside its switch (API 3), or None.
    pub fn get(&mut self, key: &str) -> Result<Option<String>, String> {
        self.request(methods::STORAGE_GET, json!({"key": key})).map(|v| v.get("value").and_then(Value::as_str).map(String::from))
    }

    /// Keeps a small value (at most 4096 characters, 64 of them), or forgets it with None (API 3).
    pub fn set(&mut self, key: &str, value: Option<&str>) -> Result<(), String> {
        self.request(methods::STORAGE_SET, json!({"key": key, "value": value})).map(|_| ())
    }

    /// Its own folder for files, kept across updates and writable in its sandbox, up to 64 MB
    /// (API 3). None from an older app.
    pub fn data_dir(&self) -> Option<PathBuf> {
        std::env::var_os("RIVET_PLUGIN_DATA").map(PathBuf::from).filter(|p| p.is_dir())
    }

    /// One of its settings as the person left it, or "" (its own default).
    pub fn setting(&self, key: &str) -> String {
        self.init.settings.get(key).and_then(Value::as_str).unwrap_or("").to_string()
    }

    /// Changes the open document in one step: one undo takes it all back. The edits are for
    /// `version` (from [Cx::read] or an event); when the text has moved on since, nothing is
    /// changed and [Applied::applied] is false. Needs `permissions=read,write`.
    pub fn edit(&mut self, version: u64, edits: Vec<TextEdit>, label: &str) -> Result<Applied, String> {
        let r = EditRequest { version, edits, label: label.into(), selections: None };
        self.request(methods::EDIT, r.to_json()).map(|v| Applied::from_json(&v))
    }
}

/// Answers the app until it goes away, on standard input and output.
pub fn run(plugin: impl Plugin) {
    let stdin = std::io::stdin();
    serve(plugin, Cx::over(std::io::BufReader::new(stdin), std::io::stdout()));
}

/// Answers the app on `cx`'s streams until they close.
pub fn serve(mut plugin: impl Plugin, mut cx: Cx) {
    while let Some(v) = cx.receive() {
        let Some(method) = v.get("method").and_then(Value::as_str).map(String::from) else { continue };
        let params = v.get("params").cloned().unwrap_or(Value::Null);
        let id = v.get("id").cloned();
        let s = |k: &str| params.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        let ctx = params.get("context").cloned().unwrap_or(Value::Null);
        if let Some(id) = &id
            && method != methods::INITIALIZE
            && cx.called_off(id)
        {
            cx.send(json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32800, "message": "cancelled"}}));
            continue;
        }
        let doc = || params.get("document").map(Document::from_json).unwrap_or_default();
        let answer: Result<Value, String> = match method.as_str() {
            methods::INITIALIZE => {
                cx.init = Init::from_json(&params);
                cx.api = protocol::negotiate((cx.init.api, cx.init.api_min), (protocol::API, protocol::API_MIN)).unwrap_or(protocol::API);
                plugin.initialize(&mut cx);
                Ok(Ready { api: cx.api, uses: Vec::new() }.to_json())
            }
            methods::EVENT => {
                if let Some(ev) = Event::from_json(&params) {
                    plugin.event(&mut cx, &ev);
                }
                continue;
            }
            methods::EXIT => break,
            methods::CANCEL => {
                if let Some(c) = params.get("id") {
                    cx.cancelled.insert(c.to_string());
                }
                continue;
            }
            methods::SETTINGS_CHANGED => {
                cx.init.settings = params.get("settings").and_then(Value::as_object).cloned().unwrap_or_else(Map::new);
                plugin.settings_changed(&mut cx);
                continue;
            }
            methods::COMPLETE => Ok(Completions { items: plugin.complete(&mut cx, &Complete::from_json(&params)) }.to_json()),
            methods::HOVER => Ok(plugin.hover(&mut cx, &Complete::from_json(&params)).map_or(Value::Null, |h| h.to_json())),
            methods::CODEBLOCK => Ok(plugin.codeblock(&mut cx, &CodeBlock::from_json(&params)).map_or(Value::Null, |n| json!({"view": n.to_json()}))),
            methods::LINKS => Ok(Links { links: plugin.links(&mut cx, &doc()) }.to_json()),
            methods::TAGS => Ok(Tags { tags: plugin.tags(&mut cx, &doc()) }.to_json()),
            methods::COMMAND => plugin.command(&mut cx, &s("command"), &ctx).map(|o| o.to_json()),
            methods::PANEL => plugin.panel(&mut cx, &s("panel"), &ctx).map(|rows| json!({"rows": rows.iter().map(Row::to_json).collect::<Vec<_>>()})),
            methods::CLICK => plugin.click(&mut cx, &s("panel"), &s("row"), &ctx).map(|o| o.to_json()),
            methods::FORMAT => plugin.format(&mut cx, &s("formatter"), &ctx).map(|t| json!({"text": t})),
            methods::ACTION => {
                let paths: Vec<String> = params.get("paths").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(String::from).collect()).unwrap_or_default();
                plugin.action(&mut cx, &s("action"), &paths).map(|o| o.to_json())
            }
            other => Err(format!("{other} isn't something this plugin answers")),
        };
        let Some(id) = id else { continue };
        match answer {
            Ok(result) => cx.send(json!({"jsonrpc": "2.0", "id": id, "result": result})),
            Err(message) => cx.send(json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32000, "message": message}})),
        }
    }
}

/// Today's date as `YYYY-MM-DD`, from the computer's clock in its own time zone (`date`), or in
/// UTC where that can't be run.
pub fn today() -> String {
    let local = std::process::Command::new("date").arg("+%F").output().ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).filter(|d| d.len() == 10);
    local.unwrap_or_else(|| {
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        civil((secs / 86_400) as i64)
    })
}

/// A day counted from 1970-01-01 as `YYYY-MM-DD`.
pub fn civil(days: i64) -> String {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[derive(Clone, Default)]
    struct Sink(Arc<Mutex<Vec<u8>>>);

    impl Write for Sink {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(b);
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    impl Sink {
        fn lines(&self) -> Vec<Value> {
            String::from_utf8(self.0.lock().unwrap().clone()).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect()
        }
    }

    struct Upper;

    impl Plugin for Upper {
        fn command(&mut self, cx: &mut Cx, command: &str, _: &Value) -> Result<Outcome, String> {
            let doc = cx.read()?;
            let text = doc.text.unwrap_or_default();
            let applied = cx.edit(doc.version, vec![TextEdit { start: 0, end: text.chars().count(), text: text.to_uppercase() }], command)?;
            Ok(Outcome::message(if applied.applied { "done" } else { "moved on" }))
        }
    }

    #[test]
    fn a_command_reads_and_edits_through_the_app() {
        let input = [
            json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {"api": 2, "apiMin": 1, "app": "edit", "capabilities": ["document.edit"]}}),
            json!({"jsonrpc": "2.0", "id": 1, "method": "command", "params": {"command": "upper"}}),
            // While the plugin waits for the document, an event arrives first: it's held.
            json!({"jsonrpc": "2.0", "method": "event", "params": {"event": "focus", "focused": true}}),
            json!({"jsonrpc": "2.0", "id": "p1", "result": {"version": 3, "language": "rust", "text": "abc", "selections": [[0, 0]]}}),
            json!({"jsonrpc": "2.0", "id": "p2", "result": {"applied": true, "version": 4}}),
        ]
        .iter()
        .map(|v| format!("{v}\n"))
        .collect::<String>();
        let out = Sink::default();
        serve(Upper, Cx::over(std::io::Cursor::new(input.into_bytes()), out.clone()));
        let sent = out.lines();
        assert_eq!(sent[0]["result"], json!({"api": 2, "uses": []}));
        assert_eq!(sent[1]["method"], "document/read");
        assert_eq!(sent[2]["method"], "document/edit");
        assert_eq!(sent[2]["params"]["edits"], json!([{"start": 0, "end": 3, "text": "ABC"}]));
        assert_eq!(sent[2]["params"]["version"], 3);
        assert_eq!(sent[3], json!({"jsonrpc": "2.0", "id": 1, "result": {"message": "done"}}));
        assert_eq!(sent.len(), 4);
    }

    struct Picky;

    impl Plugin for Picky {
        fn command(&mut self, cx: &mut Cx, _: &str, _: &Value) -> Result<Outcome, String> {
            cx.read().map(|_| Outcome::default())
        }
        fn complete(&mut self, _: &mut Cx, q: &Complete) -> Vec<CompletionItem> {
            vec![CompletionItem { label: format!("at {}", q.at), ..Default::default() }]
        }
    }

    #[test]
    fn a_question_called_off_before_its_turn_isnt_asked() {
        let input = [
            json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {"api": 3, "apiMin": 1, "app": "edit"}}),
            json!({"jsonrpc": "2.0", "id": 1, "method": "command", "params": {"command": "x"}}),
            // While the command waits for the document, a question comes and is called off.
            json!({"jsonrpc": "2.0", "id": 2, "method": "complete", "params": {"at": 4}}),
            json!({"jsonrpc": "2.0", "method": "$/cancel", "params": {"id": 2}}),
            json!({"jsonrpc": "2.0", "id": "p1", "result": {"version": 1, "text": "abcd"}}),
            json!({"jsonrpc": "2.0", "id": 3, "method": "complete", "params": {"at": 5}}),
            json!({"jsonrpc": "2.0", "method": "settings/changed", "params": {"settings": {"insert": "shortcode"}}}),
        ]
        .iter()
        .map(|v| format!("{v}\n"))
        .collect::<String>();
        let out = Sink::default();
        serve(Picky, Cx::over(std::io::Cursor::new(input.into_bytes()), out.clone()));
        let sent = out.lines();
        assert_eq!(sent[0]["result"]["api"], 3);
        assert_eq!(sent[2]["id"], 1);
        assert_eq!(sent[3], json!({"jsonrpc": "2.0", "id": 2, "error": {"code": -32800, "message": "cancelled"}}));
        assert_eq!(sent[4]["result"]["items"][0]["label"], "at 5");
        assert_eq!(sent.len(), 5);
    }

    #[test]
    fn an_older_app_gets_its_own_api() {
        let input = format!("{}\n", json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {"api": 1, "app": "notes"}}));
        let out = Sink::default();
        serve(Upper, Cx::over(std::io::Cursor::new(input.into_bytes()), out.clone()));
        assert_eq!(out.lines()[0]["result"]["api"], 1);
    }

    #[test]
    fn dates() {
        assert_eq!(civil(0), "1970-01-01");
        assert_eq!(civil(20_811), "2026-12-24");
        assert_eq!(civil(11_016), "2000-02-29");
        assert_eq!(today().len(), 10);
    }
}
