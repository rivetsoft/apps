//! The Rivet apps' plugin API as data (docs/extensions-api.md), shared by the apps' side
//! (`rivet-ext`) and a plugin's (`rivet-plugin`), with nothing but `serde_json` under it so a
//! plugin built on it stays small.
//!
//! An app and a plugin's program speak JSON-RPC 2.0, one message per line, over the program's
//! standard input and output. `initialize` settles which version of the API they speak and what
//! each can do ([Init], [Ready]). After it, the app sends [Event]s and calls (`command`, `panel`
//! and the rest), and the plugin sends what it shows ([Status], [Diagnostics]) and asks for the
//! open document ([methods::READ]) or a change to it ([EditRequest]). API 3 adds questions the
//! app asks while the person works, each answered within a short budget or not at all
//! ([Complete], [Hover], [CodeBlock], [Links], [Tags]), a plugin's own small values
//! ([methods::STORAGE_GET]) and settings changed without a restart ([methods::SETTINGS_CHANGED]).
//! What a plugin shows in place of a Notes code block is a [view::Node]: data the app draws, never
//! pixels.
//!
//! Offsets into a document are characters (Unicode scalar values) from its start, as egui counts
//! them, never bytes or UTF-16 units.

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};

pub mod view;

/// The newest API version an app built on this speaks.
pub const API: u32 = 3;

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
    /// App to plugin: suggestions at a place in the document ([Complete](super::Complete)),
    /// answered with [Completions](super::Completions). API 3.
    pub const COMPLETE: &str = "complete";
    /// App to plugin: words about what's at a place ([Complete](super::Complete) again, without
    /// a trigger), answered with a [Hover](super::Hover) or null. API 3.
    pub const HOVER: &str = "hover";
    /// App to plugin: a Notes code block of the plugin's language ([CodeBlock](super::CodeBlock)),
    /// answered with `{"view": node}` ([view::Node](super::view::Node)) or null. API 3.
    pub const CODEBLOCK: &str = "codeblock/render";
    /// App to plugin: links a note has beyond its own ([Links](super::Links)). API 3.
    pub const LINKS: &str = "links";
    /// App to plugin: tags a note has beyond its own ([Tags](super::Tags)). API 3.
    pub const TAGS: &str = "tags";
    /// App to plugin, a notification: an answer no longer wanted (`{"id": …}`), so the plugin
    /// may stop working on it. API 3.
    pub const CANCEL: &str = "$/cancel";
    /// App to plugin, a notification: the person changed its settings (`{"settings": {…}}`),
    /// in place of starting the program again. API 3.
    pub const SETTINGS_CHANGED: &str = "settings/changed";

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
    /// Plugin to app: one of its small values (`{"key": …}`), answered `{"value": …}` with null
    /// for none. API 3.
    pub const STORAGE_GET: &str = "storage/get";
    /// Plugin to app: keep a small value (`{"key": …, "value": …}`), null to forget it. API 3.
    pub const STORAGE_SET: &str = "storage/set";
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
    /// `complete`: suggestions while typing (`complete.ID=`). API 3.
    pub const COMPLETE: &str = "complete";
    /// `hover`: words about what's under the pointer (`hover.ID=`). API 3.
    pub const HOVER: &str = "hover";
    /// `codeblock/render`: Notes code blocks drawn from a view (`codeblock.ID=`). API 3.
    pub const CODEBLOCKS: &str = "codeblocks";
    /// `links` and `tags`: more links and tags for a note (`links.ID=`, `tags.ID=`). API 3.
    pub const LINKS: &str = "links";
    pub const TAGS: &str = "tags";
    /// `storage/get` and `storage/set`, and a data folder of its own. API 3.
    pub const STORAGE: &str = "storage";
    /// `settings/changed` instead of a restart. API 3.
    pub const SETTINGS_CHANGED: &str = "settings.changed";
}

/// How long the app waits for each kind of answer. Past it, the answer is dropped without a
/// word and the program keeps running; nothing on the window's thread ever waits for one.
pub mod budget {
    use std::time::Duration;

    /// `complete`: typing goes on without it.
    pub const COMPLETE: Duration = Duration::from_millis(300);
    /// `hover`.
    pub const HOVER: Duration = Duration::from_millis(500);
    /// `codeblock/render`: the block shows as code until a view arrives.
    pub const CODEBLOCK: Duration = Duration::from_millis(2000);
    /// `links` and `tags`, for each note.
    pub const PROVIDE: Duration = Duration::from_millis(2000);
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

/// `complete` and `hover`: a place in a document. `at` is a character offset, the cursor for
/// `complete` and the character under the pointer for `hover`.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Complete {
    pub document: Document,
    pub at: usize,
    /// For `complete`: the character just typed when it's one of the plugin's triggers
    /// (`complete.ID=APPS|:`), else None (a word typed, or the person asked).
    pub trigger: Option<String>,
}

impl Complete {
    pub fn to_json(&self) -> Value {
        let mut v = json!({"document": self.document.to_json(), "at": self.at});
        if let Some(t) = &self.trigger {
            v["trigger"] = t.clone().into();
        }
        v
    }

    pub fn from_json(v: &Value) -> Complete {
        Complete { document: v.get("document").map(Document::from_json).unwrap_or_default(), at: v.get("at").and_then(Value::as_u64).unwrap_or(0) as usize, trigger: v.get("trigger").and_then(Value::as_str).map(String::from) }
    }

    /// The characters just before `at`, back to the first one `keep` turns away (at most 64),
    /// and where they start: what's being typed, for a plugin to complete.
    pub fn typed(&self, keep: impl Fn(char) -> bool) -> (usize, String) {
        let Some(text) = &self.document.text else { return (self.at, String::new()) };
        let before: Vec<char> = text.chars().take(self.at).collect();
        let n = before.iter().rev().take(64).take_while(|c| keep(**c)).count();
        (before.len() - n, before[before.len() - n..].iter().collect())
    }
}

/// What a suggestion is, for the icon the app shows beside it. A kind the app doesn't know is
/// shown as `text`.
pub const COMPLETION_KINDS: &[&str] = &["text", "emoji", "link", "tag", "keyword", "function", "variable", "value", "file"];

/// The most suggestions kept from one plugin's answer.
pub const MAX_COMPLETIONS: usize = 100;

/// One suggestion.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct CompletionItem {
    /// What the list shows.
    pub label: String,
    /// A few quiet words beside it.
    pub detail: String,
    /// One of [COMPLETION_KINDS].
    pub kind: String,
    /// What's matched against what's typed; the label when left out.
    pub filter: String,
    /// What goes in.
    pub text: String,
    /// The characters it takes the place of (`edit`); None for the word being typed (`insert`).
    pub range: Option<(usize, usize)>,
}

impl CompletionItem {
    /// `{"label", "detail", "kind", "filter", "insert": text}`, or `"edit": {"start", "end", "text"}`
    /// in place of `insert`.
    pub fn to_json(&self) -> Value {
        let mut v = json!({"label": self.label, "kind": self.kind});
        if !self.detail.is_empty() {
            v["detail"] = self.detail.clone().into();
        }
        if !self.filter.is_empty() && self.filter != self.label {
            v["filter"] = self.filter.clone().into();
        }
        match self.range {
            Some((start, end)) => v["edit"] = TextEdit { start, end, text: self.text.clone() }.to_json(),
            None => v["insert"] = self.text.clone().into(),
        }
        v
    }

    /// None without a label. Without `insert` or `edit`, the label goes in.
    pub fn from_json(v: &Value) -> Option<CompletionItem> {
        let label: String = v.get("label")?.as_str()?.chars().take(200).collect();
        if label.trim().is_empty() {
            return None;
        }
        let kind = v.get("kind").and_then(Value::as_str).filter(|k| COMPLETION_KINDS.contains(k)).unwrap_or("text").to_string();
        let edit = v.get("edit").and_then(TextEdit::from_json).filter(|e| e.start <= e.end);
        let (text, range) = match edit {
            Some(e) => (e.text, Some((e.start, e.end))),
            None => (v.get("insert").and_then(Value::as_str).map(String::from).unwrap_or_else(|| label.clone()), None),
        };
        let filter = v.get("filter").and_then(Value::as_str).map(String::from).unwrap_or_else(|| label.clone());
        Some(CompletionItem { detail: str_of(v, "detail").chars().take(200).collect(), kind, filter, text, range, label })
    }
}

/// The answer to `complete`.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Completions {
    pub items: Vec<CompletionItem>,
}

impl Completions {
    pub fn to_json(&self) -> Value {
        json!({"items": self.items.iter().map(CompletionItem::to_json).collect::<Vec<_>>()})
    }

    /// Items that can't be read are left out, and only the first [MAX_COMPLETIONS] kept.
    pub fn from_json(v: &Value) -> Completions {
        let items = v.get("items").and_then(Value::as_array).map(|a| a.iter().filter_map(CompletionItem::from_json).take(MAX_COMPLETIONS).collect()).unwrap_or_default();
        Completions { items }
    }
}

/// The answer to `hover`: Markdown, and the characters it's about.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Hover {
    /// At most 4000 characters.
    pub text: String,
    pub range: Option<(usize, usize)>,
}

impl Hover {
    pub fn to_json(&self) -> Value {
        let mut v = json!({"text": self.text});
        if let Some((a, b)) = self.range {
            v["range"] = json!([a, b]);
        }
        v
    }

    /// None for nothing to say (null, or no text).
    pub fn from_json(v: &Value) -> Option<Hover> {
        let text: String = v.get("text")?.as_str()?.chars().take(4000).collect();
        (!text.trim().is_empty()).then(|| Hover { text, range: v.get("range").and_then(pair) })
    }
}

/// `codeblock/render`: one fenced block of a language the plugin declared
/// (`codeblock.ID=notes|chart`). Its answer is `{"view": node}` ([view::Node]), or null to have
/// it shown as code.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct CodeBlock {
    /// The fence's language, in small letters (`chart`).
    pub language: String,
    /// What's between the fences.
    pub text: String,
    /// The note it's in.
    pub file: Option<String>,
}

impl CodeBlock {
    pub fn to_json(&self) -> Value {
        let mut v = json!({"language": self.language, "text": self.text});
        if let Some(f) = &self.file {
            v["file"] = f.clone().into();
        }
        v
    }

    pub fn from_json(v: &Value) -> CodeBlock {
        CodeBlock { language: str_of(v, "language"), text: str_of(v, "text"), file: v.get("file").and_then(Value::as_str).map(String::from) }
    }
}

/// The most links or tags kept from one plugin for one note.
pub const MAX_PROVIDED: usize = 500;

/// A link a plugin finds in a note: to the note `target` names (as `[[target]]` would), from
/// the characters `start` to `end`.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Link {
    pub target: String,
    pub start: usize,
    pub end: usize,
    /// What sort of link it is, in the plugin's words (`mention`).
    pub kind: String,
}

/// The answer to `links {"document"}`: links a note has beyond its own. They're added to the
/// ones Notes finds; a plugin never takes one away.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Links {
    pub links: Vec<Link>,
}

impl Links {
    pub fn to_json(&self) -> Value {
        json!({"links": self.links.iter().map(|l| json!({"target": l.target, "start": l.start, "end": l.end, "kind": l.kind})).collect::<Vec<_>>()})
    }

    pub fn from_json(v: &Value) -> Links {
        let read = |l: &Value| {
            let target: String = l.get("target")?.as_str()?.trim().chars().take(200).collect();
            let n = |k: &str| l.get(k).and_then(Value::as_u64).map(|n| n as usize);
            let (start, end) = (n("start").unwrap_or(0), n("end").unwrap_or(0));
            (!target.is_empty() && start <= end).then(|| Link { target, start, end, kind: str_of(l, "kind").chars().take(40).collect() })
        };
        Links { links: v.get("links").and_then(Value::as_array).map(|a| a.iter().filter_map(read).take(MAX_PROVIDED).collect()).unwrap_or_default() }
    }
}

/// The answer to `tags {"document"}`: tags a note has beyond its own, without `#`, each a word
/// (letters, digits, `-`, `_` and `/`). Given as strings, or as `{"tag", "start", "end"}`.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Tags {
    pub tags: Vec<String>,
}

impl Tags {
    pub fn to_json(&self) -> Value {
        json!({"tags": self.tags})
    }

    pub fn from_json(v: &Value) -> Tags {
        let read = |t: &Value| {
            let s = t.as_str().or_else(|| t.get("tag").and_then(Value::as_str))?;
            let s = s.trim().trim_start_matches('#');
            (!s.is_empty() && s.chars().count() <= 64 && s.chars().all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '/'))).then(|| s.to_string())
        };
        let mut tags: Vec<String> = Vec::new();
        for t in v.get("tags").and_then(Value::as_array).into_iter().flatten().filter_map(read) {
            if !tags.iter().any(|x| x.eq_ignore_ascii_case(&t)) && tags.len() < MAX_PROVIDED {
                tags.push(t);
            }
        }
        Tags { tags }
    }
}

/// How many small values a plugin keeps (`storage/set`), and how long each may be.
pub const MAX_STORED: usize = 64;
pub const MAX_STORED_LEN: usize = 4096;

/// A key for `storage/get` and `storage/set`: up to 64 letters, digits, `-`, `_` and `.`.
pub fn storage_key_ok(k: &str) -> bool {
    !k.is_empty() && k.len() <= 64 && k.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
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
    fn api_three_speaks_to_one_and_two() {
        assert_eq!(negotiate((API, API_MIN), (2, 2)), Some(2));
        assert_eq!(negotiate((API, API_MIN), (1, 1)), Some(1));
        assert_eq!(negotiate((API, API_MIN), (3, 1)), Some(3));
        assert_eq!(negotiate((2, 1), (3, 1)), Some(2));
    }

    #[test]
    fn completions_and_hovers() {
        let doc = Document { file: None, version: 2, language: "rust".into(), text: Some("let x = :smi".into()), selections: vec![(12, 12)] };
        let c = Complete { document: doc, at: 12, trigger: Some(":".into()) };
        assert_eq!(Complete::from_json(&c.to_json()), c);
        assert_eq!(c.typed(|ch| ch.is_alphanumeric() || ch == ':'), (8, ":smi".into()));
        let v = json!({"items": [
            {"label": ":smile:", "detail": "😄", "edit": {"start": 8, "end": 12, "text": "😄"}, "kind": "emoji", "filter": "smile"},
            {"label": "plain"},
            {"label": "  "},
            {"insert": "no label"},
            {"label": "odd", "kind": "sparkle", "insert": "odd()"}
        ]});
        let got = Completions::from_json(&v);
        assert_eq!(got.items.len(), 3);
        assert_eq!((got.items[0].text.as_str(), got.items[0].range, got.items[0].filter.as_str()), ("😄", Some((8, 12)), "smile"));
        assert_eq!((got.items[1].text.as_str(), got.items[1].range, got.items[1].kind.as_str()), ("plain", None, "text"));
        assert_eq!((got.items[2].text.as_str(), got.items[2].kind.as_str()), ("odd()", "text"));
        assert_eq!(Completions::from_json(&got.to_json()), got);
        let h = Hover { text: "**smile**".into(), range: Some((1, 2)) };
        assert_eq!(Hover::from_json(&h.to_json()), Some(h));
        assert_eq!(Hover::from_json(&json!({"text": " "})), None);
        assert_eq!(Hover::from_json(&Value::Null), None);
    }

    #[test]
    fn links_and_tags_providers() {
        let l = Links::from_json(&json!({"links": [{"target": "Ada", "start": 3, "end": 7, "kind": "mention"}, {"target": "", "start": 0, "end": 1}, {"target": "Back", "start": 5, "end": 2}]}));
        assert_eq!(l.links, [Link { target: "Ada".into(), start: 3, end: 7, kind: "mention".into() }]);
        assert_eq!(Links::from_json(&l.to_json()), l);
        let t = Tags::from_json(&json!({"tags": ["#people", {"tag": "People"}, "two words", "work/rivet", {"tag": "x", "start": 1, "end": 2}]}));
        assert_eq!(t.tags, ["people", "work/rivet", "x"]);
        assert!(storage_key_ok("best.words") && !storage_key_ok("a b") && !storage_key_ok(""));
        let b = CodeBlock { language: "chart".into(), text: "a: 1".into(), file: Some("/n/a.md".into()) };
        assert_eq!(CodeBlock::from_json(&b.to_json()), b);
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
