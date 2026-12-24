//! The Rivet apps' plugin API as data (docs/extensions-api.md), shared by the apps' side
//! (`rivet-ext`) and a plugin's (`rivet-plugin`), with nothing but `serde_json` under it so a
//! plugin built on it stays small.
//!
//! An app and a plugin's program speak JSON-RPC 2.0, one message per line, over the program's
//! standard input and output. `initialize` settles which version of the API they speak and what
//! each can do ([Init], [Ready]). After it, the app sends [Event]s and calls (`command`, `panel`
//! and the rest), and the plugin sends what it shows ([Status], [Diagnostics]) and asks for the
//! open document ([methods::READ]) or a change to it ([EditRequest]).
//!
//! Offsets into a document are characters (Unicode scalar values) from its start, as egui counts
//! them, never bytes or UTF-16 units.

use serde_json::{Map, Value, json};

/// The newest API version an app built on this speaks.
pub const API: u32 = 2;

/// The oldest it still speaks. A version is kept for a year after the next one ships.
pub const API_MIN: u32 = 1;

/// Method names, in both directions.
pub mod methods {
    /// App to plugin, first: [Init](super::Init). Its answer is [Ready](super::Ready).
    pub const INITIALIZE: &str = "initialize";
    /// App to plugin, a notification: an [Event](super::Event).
    pub const EVENT: &str = "event";
    /// App to plugin: a command chosen (Quick Actions, its keys, a status item). API 1.
    pub const COMMAND: &str = "command";
    /// App to plugin: a panel's rows. API 1.
    pub const PANEL: &str = "panel";
    /// App to plugin: a panel's row clicked. API 1.
    pub const CLICK: &str = "click";
    /// App to plugin: format text. API 1.
    pub const FORMAT: &str = "format";
    /// App to plugin: a Files action. API 1.
    pub const ACTION: &str = "action";
    /// App to plugin, a notification: the app is done with the program.
    pub const EXIT: &str = "exit";

    /// Plugin to app: the open document ([Document](super::Document)). Needs `read`.
    pub const READ: &str = "document/read";
    /// Plugin to app: change the open document in one step ([EditRequest](super::EditRequest)),
    /// answered with [Applied](super::Applied). Needs `read` and `write`.
    pub const EDIT: &str = "document/edit";
    /// Plugin to app, a notification: a status bar item's words ([Status](super::Status)).
    pub const STATUS: &str = "status/set";
    /// Plugin to app, a notification: take a status bar item away (`{"id": …}`).
    pub const STATUS_CLEAR: &str = "status/clear";
    /// Plugin to app, a notification: the problems it found in a file ([Diagnostics](super::Diagnostics)).
    pub const DIAGNOSTICS: &str = "diagnostics/set";
    /// Plugin to app, a notification: a line for the person (`{"text": …, "error": false}`).
    pub const MESSAGE: &str = "window/message";
    /// Plugin to app, a notification: ask for a panel's rows again (`{"panel": …}`). API 1.
    pub const REFRESH: &str = "refresh";
}

/// What the app can do for a plugin, named in [Init::capabilities]. A plugin uses only what the
/// app names; an app that doesn't name one simply never offers it.
pub mod caps {
    /// Events ([Event](super::Event)) for the kinds a plugin listens for (`listen=`).
    pub const EVENTS: &str = "events";
    /// `document/read`.
    pub const DOCUMENT_READ: &str = "document.read";
    /// `document/edit`, one undo step each.
    pub const DOCUMENT_EDIT: &str = "document.edit";
    /// Keys for a plugin's commands (`command.ID=APPS|Title|Keys`).
    pub const COMMAND_KEYS: &str = "commands.keys";
    /// Status bar items (`status.ID=`).
    pub const STATUS_BAR: &str = "statusBar";
    /// Diagnostics, drawn under the text and listed with the app's own problems.
    pub const DIAGNOSTICS: &str = "diagnostics";
    /// API 1's panels, commands and outcomes.
    pub const PANELS: &str = "panels";
}

/// What happened in the app that a plugin can listen for (`listen=` in its plugin.conf).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EventKind {
    /// A document was opened, or became the one shown.
    Open,
    /// The shown document was saved.
    Save,
    /// The shown document changed; sent once typing pauses, never more than every 300 ms.
    Change,
    /// The window gained or lost the keyboard.
    Focus,
    /// A vault (Notes) or a folder (Edit) was opened.
    Folder,
    /// The shown document was closed, or another was shown in its place.
    Close,
}

impl EventKind {
    pub const ALL: [EventKind; 6] = [EventKind::Open, EventKind::Save, EventKind::Change, EventKind::Focus, EventKind::Folder, EventKind::Close];

    pub fn key(self) -> &'static str {
        match self {
            EventKind::Open => "open",
            EventKind::Save => "save",
            EventKind::Change => "change",
            EventKind::Focus => "focus",
            EventKind::Folder => "folder",
            EventKind::Close => "close",
        }
    }

    pub fn parse(s: &str) -> Option<EventKind> {
        EventKind::ALL.into_iter().find(|k| k.key() == s.trim())
    }
}

/// A document as a plugin sees it. `text` and `selections` are there only for a plugin with
/// `permissions=read`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Document {
    /// Its file; None for one never saved.
    pub file: Option<String>,
    /// Goes up by one or more with every change, so an edit can say which text it was made for.
    pub version: u64,
    /// Edit's language id (`rust`, `markdown`); `markdown` in Notes.
    pub language: String,
    pub text: Option<String>,
    /// Each selection as (anchor, cursor) in characters; the main one first. Empty ones are cursors.
    pub selections: Vec<(usize, usize)>,
}

impl Document {
    pub fn to_json(&self) -> Value {
        let mut o = Map::new();
        if let Some(f) = &self.file {
            o.insert("file".into(), f.clone().into());
        }
        o.insert("version".into(), self.version.into());
        o.insert("language".into(), self.language.clone().into());
        if let Some(t) = &self.text {
            o.insert("text".into(), t.clone().into());
            o.insert("selections".into(), self.selections.iter().map(|(a, b)| json!([a, b])).collect());
        }
        Value::Object(o)
    }

    pub fn from_json(v: &Value) -> Document {
        Document {
            file: v.get("file").and_then(Value::as_str).map(String::from),
            version: v.get("version").and_then(Value::as_u64).unwrap_or(0),
            language: str_of(v, "language"),
            text: v.get("text").and_then(Value::as_str).map(String::from),
            selections: v.get("selections").and_then(Value::as_array).map(|a| a.iter().filter_map(pair).collect()).unwrap_or_default(),
        }
    }

    /// Without what only a reader may see.
    pub fn unread(mut self) -> Document {
        self.text = None;
        self.selections.clear();
        self
    }
}

/// Something that happened: the `event` notification.
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub kind: EventKind,
    /// The document it's about (open, save, change, close), or the shown one.
    pub document: Option<Document>,
    /// The vault or folder (folder), or the open one.
    pub folder: Option<String>,
    /// For focus: whether the window has the keyboard now.
    pub focused: Option<bool>,
}

impl Event {
    pub fn to_json(&self) -> Value {
        let mut o = Map::new();
        o.insert("event".into(), self.kind.key().into());
        if let Some(d) = &self.document {
            o.insert("document".into(), d.to_json());
        }
        if let Some(f) = &self.folder {
            o.insert("folder".into(), f.clone().into());
        }
        if let Some(f) = self.focused {
            o.insert("focused".into(), f.into());
        }
        Value::Object(o)
    }

    pub fn from_json(v: &Value) -> Option<Event> {
        Some(Event { kind: EventKind::parse(v.get("event")?.as_str()?)?, document: v.get("document").map(Document::from_json), folder: v.get("folder").and_then(Value::as_str).map(String::from), focused: v.get("focused").and_then(Value::as_bool) })
    }
}

/// `initialize`: who's asking, and what it can do.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Init {
    /// The newest API the app speaks, and the oldest.
    pub api: u32,
    pub api_min: u32,
    /// The app's id (`notes`) and version.
    pub app: String,
    pub version: String,
    /// The plugin's own id.
    pub plugin: String,
    /// What the app can do ([caps]).
    pub capabilities: Vec<String>,
    /// The person's settings for it, as `setting.KEY` declared them.
    pub settings: Map<String, Value>,
}

impl Init {
    pub fn to_json(&self) -> Value {
        json!({"api": self.api, "apiMin": self.api_min, "app": self.app, "version": self.version, "plugin": self.plugin, "capabilities": self.capabilities, "settings": self.settings})
    }

    pub fn from_json(v: &Value) -> Init {
        Init {
            api: v.get("api").and_then(Value::as_u64).unwrap_or(1) as u32,
            api_min: v.get("apiMin").and_then(Value::as_u64).unwrap_or(1) as u32,
            app: str_of(v, "app"),
            version: str_of(v, "version"),
            plugin: str_of(v, "plugin"),
            capabilities: strings(v.get("capabilities")),
            settings: v.get("settings").and_then(Value::as_object).cloned().unwrap_or_default(),
        }
    }

    pub fn can(&self, cap: &str) -> bool {
        self.capabilities.iter().any(|c| c == cap)
    }
}

/// The answer to `initialize`: the API the plugin will speak, which is one the app named, and
/// what it uses. A plugin written for API 1 may answer anything (it isn't read).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Ready {
    pub api: u32,
    pub uses: Vec<String>,
}

impl Ready {
    pub fn to_json(&self) -> Value {
        json!({"api": self.api, "uses": self.uses})
    }

    pub fn from_json(v: &Value) -> Ready {
        Ready { api: v.get("api").and_then(Value::as_u64).unwrap_or(1) as u32, uses: strings(v.get("uses")) }
    }
}

/// The API version two sides speak: the newest both do, or None when they share none.
pub fn negotiate(app: (u32, u32), plugin: (u32, u32)) -> Option<u32> {
    let (hi, lo) = (app.0.min(plugin.0), app.1.max(plugin.1));
    (hi >= lo).then_some(hi)
}

/// One change to a text: the characters from `start` to `end` give way to `text`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextEdit {
    pub start: usize,
    pub end: usize,
    pub text: String,
}

impl TextEdit {
    pub fn to_json(&self) -> Value {
        json!({"start": self.start, "end": self.end, "text": self.text})
    }

    pub fn from_json(v: &Value) -> Option<TextEdit> {
        let n = |k: &str| v.get(k).and_then(Value::as_u64).map(|n| n as usize);
        Some(TextEdit { start: n("start")?, end: n("end")?, text: v.get("text")?.as_str()?.to_string() })
    }
}

/// `document/edit`: changes made for one version of the open document, applied as one step
/// (one undo takes them all back), or not at all.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct EditRequest {
    pub version: u64,
    pub edits: Vec<TextEdit>,
    /// What the step is called in the Edit menu's Undo, when the app shows one.
    pub label: String,
    /// Where the cursors go after, in the new text; left out, the app moves them with the text.
    pub selections: Option<Vec<(usize, usize)>>,
}

impl EditRequest {
    pub fn to_json(&self) -> Value {
        let mut v = json!({"version": self.version, "edits": self.edits.iter().map(TextEdit::to_json).collect::<Vec<_>>(), "label": self.label});
        if let Some(s) = &self.selections {
            v["selections"] = s.iter().map(|(a, b)| json!([a, b])).collect();
        }
        v
    }

    /// None when it isn't one: a missing version, or an edit without a range and text.
    pub fn from_json(v: &Value) -> Option<EditRequest> {
        let edits: Option<Vec<TextEdit>> = v.get("edits")?.as_array()?.iter().map(TextEdit::from_json).collect();
        Some(EditRequest { version: v.get("version")?.as_u64()?, edits: edits?, label: str_of(v, "label"), selections: v.get("selections").and_then(Value::as_array).map(|a| a.iter().filter_map(pair).collect()) })
    }
}

/// The answer to `document/edit`.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Applied {
    pub applied: bool,
    /// The document's version now.
    pub version: u64,
    /// Why not, for its author.
    pub reason: Option<String>,
}

impl Applied {
    pub fn to_json(&self) -> Value {
        let mut v = json!({"applied": self.applied, "version": self.version});
        if let Some(r) = &self.reason {
            v["reason"] = r.clone().into();
        }
        v
    }

    pub fn from_json(v: &Value) -> Applied {
        Applied { applied: v.get("applied").and_then(Value::as_bool).unwrap_or(false), version: v.get("version").and_then(Value::as_u64).unwrap_or(0), reason: v.get("reason").and_then(Value::as_str).map(String::from) }
    }
}

/// Why edits can't be applied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditError {
    /// An edit reaches past the end of the text, or ends before it starts.
    OutOfRange,
    /// Two edits change the same characters.
    Overlap,
}

/// The text with the edits made, all at once: each edit's range is in the text as it was, so
/// their order doesn't matter, but no two may overlap. Two inserts at one place go in the order
/// given.
pub fn apply(text: &str, edits: &[TextEdit]) -> Result<String, EditError> {
    let len = text.chars().count();
    let mut order: Vec<&TextEdit> = edits.iter().collect();
    order.sort_by_key(|e| (e.start, e.end));
    let mut last = 0;
    for e in &order {
        if e.start > e.end || e.end > len {
            return Err(EditError::OutOfRange);
        }
        if e.start < last {
            return Err(EditError::Overlap);
        }
        last = e.end;
    }
    let bytes: Vec<usize> = text.char_indices().map(|(b, _)| b).chain(std::iter::once(text.len())).collect();
    let mut out = String::with_capacity(text.len() + edits.iter().map(|e| e.text.len()).sum::<usize>());
    let mut at = 0;
    for e in order {
        out.push_str(&text[bytes[at]..bytes[e.start]]);
        out.push_str(&e.text);
        at = e.end;
    }
    out.push_str(&text[bytes[at]..]);
    Ok(out)
}

/// Where a character offset in the old text lands after the edits, which are in order and don't
/// overlap: after an insert made right at it, and at the end of an edit that covers it.
pub fn shift(offset: usize, edits: &[TextEdit]) -> usize {
    let mut delta: isize = 0;
    for e in edits {
        if e.end <= offset {
            delta += e.text.chars().count() as isize - (e.end - e.start) as isize;
        } else if e.start < offset {
            return (e.start as isize + delta) as usize + e.text.chars().count();
        }
    }
    (offset as isize + delta).max(0) as usize
}

/// How serious a problem is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    Error,
    Warning,
    Info,
    Hint,
}

impl Severity {
    pub fn key(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Info => "info",
            Severity::Hint => "hint",
        }
    }

    pub fn parse(s: &str) -> Option<Severity> {
        [Severity::Error, Severity::Warning, Severity::Info, Severity::Hint].into_iter().find(|x| x.key() == s)
    }

    /// As LSP numbers it: 1 error to 4 hint.
    pub fn lsp(self) -> u8 {
        self as u8 + 1
    }
}

/// One problem in a document.
#[derive(Clone, Debug, PartialEq)]
pub struct Diagnostic {
    pub start: usize,
    pub end: usize,
    pub severity: Severity,
    pub message: String,
}

/// The most problems kept for one file from one plugin.
pub const MAX_DIAGNOSTICS: usize = 1000;

/// `diagnostics/set`: every problem a plugin finds in one file now, in place of the ones it sent
/// before. An empty list clears them.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Diagnostics {
    pub file: String,
    /// The version they were found in; the app drops them once the text has moved on (and the
    /// plugin, listening for change, sends new ones).
    pub version: Option<u64>,
    pub items: Vec<Diagnostic>,
}

impl Diagnostics {
    pub fn to_json(&self) -> Value {
        let items: Vec<Value> = self.items.iter().map(|d| json!({"start": d.start, "end": d.end, "severity": d.severity.key(), "message": d.message})).collect();
        let mut v = json!({"file": self.file, "items": items});
        if let Some(n) = self.version {
            v["version"] = n.into();
        }
        v
    }

    /// Items that can't be read (no range, an unknown severity) are left out.
    pub fn from_json(v: &Value) -> Option<Diagnostics> {
        let items = v.get("items")?.as_array()?;
        let items = items
            .iter()
            .filter_map(|i| {
                let n = |k: &str| i.get(k).and_then(Value::as_u64).map(|n| n as usize);
                let (start, end) = (n("start")?, n("end")?);
                let severity = i.get("severity").and_then(Value::as_str).map_or(Some(Severity::Warning), Severity::parse)?;
                (start <= end).then(|| Diagnostic { start, end, severity, message: str_of(i, "message").chars().take(500).collect() })
            })
            .take(MAX_DIAGNOSTICS)
            .collect();
        Some(Diagnostics { file: v.get("file")?.as_str()?.to_string(), version: v.get("version").and_then(Value::as_u64), items })
    }
}

/// `status/set`: what a status bar item says. Its id is one the plugin declared (`status.ID=`).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Status {
    pub id: String,
    /// A few words; the app shortens anything past 40 characters.
    pub text: String,
    pub tooltip: String,
    /// One of its own commands, run when the item is clicked.
    pub command: Option<String>,
}

impl Status {
    pub fn to_json(&self) -> Value {
        let mut v = json!({"id": self.id, "text": self.text});
        if !self.tooltip.is_empty() {
            v["tooltip"] = self.tooltip.clone().into();
        }
        if let Some(c) = &self.command {
            v["command"] = c.clone().into();
        }
        v
    }

    pub fn from_json(v: &Value) -> Option<Status> {
        Some(Status { id: v.get("id")?.as_str()?.to_string(), text: str_of(v, "text").chars().take(40).collect(), tooltip: str_of(v, "tooltip").chars().take(200).collect(), command: v.get("command").and_then(Value::as_str).map(String::from) })
    }
}

fn str_of(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or("").to_string()
}

fn strings(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(String::from).collect()).unwrap_or_default()
}

fn pair(v: &Value) -> Option<(usize, usize)> {
    let a = v.as_array()?;
    Some((a.first()?.as_u64()? as usize, a.get(1)?.as_u64()? as usize))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(start: usize, end: usize, text: &str) -> TextEdit {
        TextEdit { start, end, text: text.into() }
    }

    #[test]
    fn edits_apply_together_in_characters() {
        let t = "héllo wörld";
        assert_eq!(apply(t, &[e(6, 11, "there"), e(0, 1, "H")]).unwrap(), "Héllo there");
        assert_eq!(apply(t, &[e(5, 5, ","), e(11, 11, "!")]).unwrap(), "héllo, wörld!");
        assert_eq!(apply(t, &[e(0, 0, "a"), e(0, 0, "b")]).unwrap(), "abhéllo wörld");
        assert_eq!(apply(t, &[e(0, 12, "")]), Err(EditError::OutOfRange));
        assert_eq!(apply(t, &[e(3, 2, "")]), Err(EditError::OutOfRange));
        assert_eq!(apply(t, &[e(0, 4, ""), e(3, 5, "")]), Err(EditError::Overlap));
        assert_eq!(apply("", &[]).unwrap(), "");
    }

    #[test]
    fn offsets_move_with_the_text() {
        let edits = [e(0, 0, "ab"), e(4, 6, "x")];
        assert_eq!(shift(0, &edits), 2);
        assert_eq!(shift(3, &edits), 5);
        assert_eq!(shift(5, &edits), 7);
        assert_eq!(shift(9, &edits), 10);
    }

    #[test]
    fn versions_are_negotiated() {
        assert_eq!(negotiate((2, 1), (2, 2)), Some(2));
        assert_eq!(negotiate((2, 1), (1, 1)), Some(1));
        assert_eq!(negotiate((2, 1), (5, 3)), None);
        assert_eq!(negotiate((3, 2), (1, 1)), None);
    }

    #[test]
    fn messages_round_trip() {
        let d = Document { file: Some("/n/a.md".into()), version: 4, language: "markdown".into(), text: Some("hi".into()), selections: vec![(1, 2)] };
        assert_eq!(Document::from_json(&d.to_json()), d);
        assert_eq!(Document::from_json(&d.clone().unread().to_json()).text, None);
        let ev = Event { kind: EventKind::Change, document: Some(d), folder: Some("/n".into()), focused: None };
        assert_eq!(Event::from_json(&ev.to_json()), Some(ev));
        let r = EditRequest { version: 4, edits: vec![e(0, 1, "H")], label: "Capitalize".into(), selections: Some(vec![(1, 1)]) };
        assert_eq!(EditRequest::from_json(&r.to_json()), Some(r));
        assert_eq!(EditRequest::from_json(&json!({"version": 1, "edits": [{"start": 0}]})), None);
        let i = Init { api: 2, api_min: 1, app: "edit".into(), version: "0.9.0".into(), plugin: "todo".into(), capabilities: vec![caps::EVENTS.into()], settings: Map::new() };
        assert_eq!(Init::from_json(&i.to_json()), i);
        assert!(i.can(caps::EVENTS) && !i.can(caps::DIAGNOSTICS));
        let s = Status { id: "words".into(), text: "120 words".into(), tooltip: String::new(), command: Some("count".into()) };
        assert_eq!(Status::from_json(&s.to_json()), Some(s));
    }

    #[test]
    fn diagnostics_keep_what_can_be_read() {
        let v = json!({"file": "/a.rs", "version": 3, "items": [
            {"start": 0, "end": 4, "severity": "info", "message": "TODO"},
            {"start": 9, "end": 2, "message": "backwards"},
            {"start": 1, "end": 2, "severity": "fatal"},
            {"start": 5, "end": 6}
        ]});
        let d = Diagnostics::from_json(&v).unwrap();
        assert_eq!(d.items.len(), 2);
        assert_eq!((d.items[0].severity, d.items[1].severity), (Severity::Info, Severity::Warning));
        assert_eq!(Severity::Error.lsp(), 1);
        assert_eq!(Diagnostics::from_json(&d.to_json()), Some(d));
    }
}
