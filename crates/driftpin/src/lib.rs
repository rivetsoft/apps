//! Tools an AI assistant can use, for a desktop app. The app lists its tools once ([Tool]): a
//! short name, a title, a description, the schema of its arguments and whether the tool reads,
//! changes or destroys something ([Effect]). Driftpin serves them over the Model Context Protocol
//! on standard input and output as `PROGRAM mcp` ([server], [App::serve]), named `APP_NAME`
//! (`notes_search`), with the person's switches applied ([Switches]) and their OK asked for
//! before a change.
//!
//! Each app writes down where it is ([registry]), so one app can serve every app's tools at once
//! as `PROGRAM mcp --all` ([hub]) however each was installed, and [setup] writes the lines an
//! assistant's settings need. A program that offers other apps' tools calls them through
//! [client].
//!
//! ```no_run
//! use driftpin::{App, Tool, answer, refused};
//! use serde_json::json;
//!
//! let tools = vec![Tool::reads("count", "Count the words", "Count the words in a text.", json!({ "type": "object", "properties": { "text": { "type": "string" } }, "required": ["text"] }))];
//! let app: App = App::new("words", "words", "Words", "1.0.0", "Tools for Words.", tools, |tool, args| match tool {
//!     "count" => answer(args["text"].as_str().unwrap_or("").split_whitespace().count().to_string(), json!({})),
//!     other => refused(format!("There's no tool called {other}.")),
//! });
//! if std::env::args().nth(1).as_deref() == Some("mcp") {
//!     app.serve();
//! }
//! ```

#![forbid(unsafe_code)]

use serde_json::{Value, json};

pub mod client;
pub mod hub;
pub mod registry;
pub mod server;
pub mod setup;
mod switches;

pub use server::{ASKED, About, App, Asker, Provider, Reply, serve, serve_stdio};
pub use switches::{KEYS, Keys, Switches};

/// A group of apps that share one registry and one way of keeping their switches: a suite from
/// one maker, or a single app. [Plain] is the one to use until you need your own.
pub trait Family {
    /// The registry's folder under the XDG data folder: `driftpin` for
    /// `~/.local/share/driftpin/apps`.
    const NAME: &'static str;
    /// What the apps are called together, for `PROGRAM mcp --all`: "Rivetsoft apps".
    const TITLE: &'static str;
    /// Another environment variable that means the person's OK is in hand, besides [ASKED]: for a
    /// family whose older programs set a name of their own.
    const ALSO_ASKED: Option<&'static str> = None;

    /// The person's switches for the program `program`, read on every call. Unless a family says
    /// otherwise, they are in `~/.config/PROGRAM/settings` ([Switches::load]).
    fn switches(program: &str) -> Switches {
        Switches::load(program)
    }

    /// Apps of this family that may be installed without having written themselves in the
    /// registry yet (a package nobody has opened): their id, program and name. `mcp --all` serves
    /// the ones on the PATH too.
    fn known() -> Vec<(&'static str, &'static str, &'static str)> {
        Vec::new()
    }
}

/// The family of an app on its own: the registry in `~/.local/share/driftpin/apps`, switches in
/// `~/.config/PROGRAM/settings`.
pub struct Plain;

impl Family for Plain {
    const NAME: &'static str = "driftpin";
    const TITLE: &'static str = "Every app";
}

/// What a tool does to the person's things. It decides the MCP annotations a tool is listed
/// with, the mark beside it in the app's settings, and whether a call waits for the person's OK.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    /// Only reads: it changes nothing anywhere.
    Reads,
    /// Only reads, but what it reads can hold something private (a terminal's output, the
    /// clipboard). Asks first while Ask before a change is on.
    ReadsPrivate,
    /// Makes or changes something that can be changed back (a new note, a moved file). Asks
    /// first while Ask before a change is on.
    Changes,
    /// Loses or sends something that can't be taken back (replaces a file's text, trashes,
    /// sends a message). Always asks first.
    Destroys,
}

/// The key in a listed tool's `_meta` that is true when it reads something private.
pub const PRIVATE: &str = "driftpin/private";

impl Effect {
    /// The effect a listed tool's annotations say it has: read-only, destructive, else changes.
    /// A tool listed with none is taken to destroy, as MCP's defaults have it. MCP has no
    /// annotation for a tool that reads something private: its `_meta` says so ([PRIVATE]).
    pub fn of(tool: &Value) -> Effect {
        let a = tool.get("annotations");
        let hint = |k: &str| a.and_then(|a| a.get(k)).and_then(Value::as_bool);
        match (hint("readOnlyHint"), hint("destructiveHint")) {
            (Some(true), _) if tool["_meta"][PRIVATE] == true => Effect::ReadsPrivate,
            (Some(true), _) => Effect::Reads,
            (_, Some(false)) => Effect::Changes,
            _ => Effect::Destroys,
        }
    }

    /// One word for it: `reads`, `changes` or `destroys`; `reads_private` for a tool that reads
    /// something private.
    pub fn word(self) -> &'static str {
        match self {
            Effect::Reads => "reads",
            Effect::ReadsPrivate => "reads_private",
            Effect::Changes => "changes",
            Effect::Destroys => "destroys",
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
    /// What it does, for the assistant. Its first sentence is what the app's settings show.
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

    /// A tool that only reads, but what it reads can hold something private.
    pub fn reads_private(name: &'static str, title: &'static str, description: &'static str, schema: Value) -> Tool {
        Tool::new(Effect::ReadsPrivate, name, title, description, schema)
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

    /// The first sentence of its description, as the app's settings show it.
    pub fn about(&self) -> &'static str {
        first_sentence(self.description)
    }

    /// The tool as `tools/list` gives it, named for the app `app` (`notes`).
    pub fn listing(&self, app: &str) -> Value {
        let annotations = match self.effect {
            Effect::Reads | Effect::ReadsPrivate => json!({ "readOnlyHint": true, "openWorldHint": self.open_world }),
            e => json!({ "readOnlyHint": false, "destructiveHint": e == Effect::Destroys, "idempotentHint": self.idempotent, "openWorldHint": self.open_world }),
        };
        let mut listing = json!({ "name": full_name(app, self.name), "title": self.title, "description": self.description, "inputSchema": self.schema, "annotations": annotations });
        if self.effect == Effect::ReadsPrivate {
            listing["_meta"] = json!({ PRIVATE: true });
        }
        listing
    }
}

/// A tool's name as assistants see it: the app's id, then the tool's own name (`notes_search`).
/// A program with no app of its own passes an empty id.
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

/// A text answer with no data, for a program's own messages.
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
        // One that reads something private is still listed as read-only, and a controller knows it.
        let p = Tool::reads_private("read_output", "Read", "Read it.", json!({})).listing("terminal");
        assert_eq!((&p["annotations"], Effect::of(&p)), (&l["annotations"], Effect::ReadsPrivate));
        assert!(l.get("_meta").is_none());
        assert_eq!(full_name("", "list_apps"), "list_apps");
        assert!(valid_name("notes_search") && !valid_name("notes search") && !valid_name(""));
    }
}
