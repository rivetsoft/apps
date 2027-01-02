//! App tools: what a Rivet app lets an AI assistant do, declared once and served the same way in
//! every app. An app lists its tools ([Tool]): a short name, a title, a description, the schema
//! of its arguments and whether it reads, changes or destroys something ([Effect]). This crate
//! serves them over the Model Context Protocol on standard input and output as `PROGRAM mcp`
//! ([server]), named `APP_NAME` (`notes_search`), with the person's switches from the app's
//! Preferences applied ([Switches]) and the person's OK asked for before a change where it's
//! needed. A controller (rivet-tui, a Rivet's computer) lists and calls the apps' tools through
//! [client]. Design and rules: docs/app-tools.md.

#![forbid(unsafe_code)]

use serde_json::{Value, json};

pub mod client;
pub mod known;
pub mod server;
mod switches;

pub use server::{ASKED, About, App, Asker, Provider, Reply, serve, serve_stdio};
pub use switches::{KEYS, Switches};

/// What a tool does to the person's things. It decides the MCP annotations a tool is listed
/// with, the mark beside it in Preferences, and whether a call waits for the person's OK.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    /// Only reads: it changes nothing anywhere.
    Reads,
    /// Makes or changes something that can be changed back (a new note, a moved file). Asks
    /// first while Ask before a change is on.
    Changes,
    /// Loses or sends something that can't be taken back (replaces a file's text, trashes,
    /// sends a message). Always asks first.
    Destroys,
}

impl Effect {
    /// The effect a listed tool's annotations say it has: read-only, destructive, else changes.
    /// A tool listed with none is taken to destroy, as MCP's defaults have it.
    pub fn of(tool: &Value) -> Effect {
        let a = tool.get("annotations");
        let hint = |k: &str| a.and_then(|a| a.get(k)).and_then(Value::as_bool);
        match (hint("readOnlyHint"), hint("destructiveHint")) {
            (Some(true), _) => Effect::Reads,
            (_, Some(false)) => Effect::Changes,
            _ => Effect::Destroys,
        }
    }
}

/// One tool an app offers.
#[derive(Clone, Debug)]
pub struct Tool {
    /// Its name in the app, a verb and what it acts on (`search`, `write_note`): lowercase
    /// letters, digits and underscores. It is listed as `APP_NAME` ([full_name]).
    pub name: &'static str,
    /// A few words for a person: "Search notes".
    pub title: &'static str,
    /// What it does, for the assistant. Its first sentence is what Preferences shows.
    pub description: &'static str,
    /// The JSON schema of its arguments, an object.
    pub schema: Value,
    pub effect: Effect,
    /// Calling it twice with the same arguments does no more than calling it once.
    pub idempotent: bool,
    /// It reaches beyond the app's own files (opens another app, the network).
    pub open_world: bool,
}

impl Tool {
    fn new(effect: Effect, name: &'static str, title: &'static str, description: &'static str, schema: Value) -> Tool {
        Tool { name, title, description, schema, effect, idempotent: false, open_world: false }
    }

    pub fn reads(name: &'static str, title: &'static str, description: &'static str, schema: Value) -> Tool {
        Tool::new(Effect::Reads, name, title, description, schema)
    }

    pub fn changes(name: &'static str, title: &'static str, description: &'static str, schema: Value) -> Tool {
        Tool::new(Effect::Changes, name, title, description, schema)
    }

    pub fn destroys(name: &'static str, title: &'static str, description: &'static str, schema: Value) -> Tool {
        Tool::new(Effect::Destroys, name, title, description, schema)
    }

    pub fn idempotent(mut self) -> Tool {
        self.idempotent = true;
        self
    }

    pub fn open_world(mut self) -> Tool {
        self.open_world = true;
        self
    }

    /// The first sentence of its description, as Preferences shows it.
    pub fn about(&self) -> &'static str {
        first_sentence(self.description)
    }

    /// The tool as `tools/list` gives it, named for the app `app` (`notes`).
    pub fn listing(&self, app: &str) -> Value {
        let annotations = match self.effect {
            Effect::Reads => json!({ "readOnlyHint": true, "openWorldHint": self.open_world }),
            e => json!({ "readOnlyHint": false, "destructiveHint": e == Effect::Destroys, "idempotentHint": self.idempotent, "openWorldHint": self.open_world }),
        };
        json!({ "name": full_name(app, self.name), "title": self.title, "description": self.description, "inputSchema": self.schema, "annotations": annotations })
    }
}

/// A tool's name as assistants see it: the app's id, then the tool's own name (`notes_search`).
/// A controller with no app of its own (rivet-tui's own tools) passes an empty id.
pub fn full_name(app: &str, tool: &str) -> String {
    if app.is_empty() { tool.to_string() } else { format!("{app}_{tool}") }
}

/// Whether a name is one an assistant can be given: 1 to 64 letters, digits, `_` and `-`.
pub fn valid_name(name: &str) -> bool {
    (1..=64).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// The first sentence of `text`: up to its first full stop followed by a space, or all of it.
pub fn first_sentence(text: &str) -> &str {
    let text = text.trim();
    match text.find(". ") {
        Some(i) => &text[..=i],
        None => text,
    }
}

/// A tool's answer: text for the assistant, the same as data, not an error.
pub fn answer(text: impl Into<String>, data: Value) -> Value {
    json!({ "content": [{ "type": "text", "text": text.into() }], "structuredContent": data, "isError": false })
}

/// A tool's answer when it couldn't do what was asked: the sentence says what happened and what
/// to do, for the assistant to pass on.
pub fn refused(text: impl Into<String>) -> Value {
    let text = text.into();
    json!({ "content": [{ "type": "text", "text": text }], "structuredContent": { "error": text }, "isError": true })
}

/// A text answer with no data, for a controller's own messages.
pub fn said(text: impl Into<String>, error: bool) -> Value {
    json!({ "content": [{ "type": "text", "text": text.into() }], "isError": error })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tool_is_listed_with_its_app_and_its_effect() {
        let schema = json!({ "type": "object", "properties": {} });
        let t = Tool::reads("search", "Search notes", "Find notes. Gives paths.", schema.clone());
        let l = t.listing("notes");
        assert_eq!(l["name"], "notes_search");
        assert_eq!(l["annotations"], json!({ "readOnlyHint": true, "openWorldHint": false }));
        assert_eq!(t.about(), "Find notes.");
        let w = Tool::destroys("write_note", "Write a note", "Replace it.", schema.clone()).idempotent().listing("notes");
        assert_eq!(w["annotations"], json!({ "readOnlyHint": false, "destructiveHint": true, "idempotentHint": true, "openWorldHint": false }));
        let o = Tool::changes("open_with", "Open", "Open it.", schema).open_world().listing("files");
        assert_eq!(o["annotations"]["destructiveHint"], false);
        assert_eq!(o["annotations"]["openWorldHint"], true);
        assert_eq!([Effect::of(&l), Effect::of(&w), Effect::of(&o), Effect::of(&json!({}))], [Effect::Reads, Effect::Destroys, Effect::Changes, Effect::Destroys]);
        assert_eq!(full_name("", "list_apps"), "list_apps");
        assert!(valid_name("notes_search") && !valid_name("notes search") && !valid_name(""));
    }
}
