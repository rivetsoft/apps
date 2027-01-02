//! A stand-in app's tool server for end-to-end checks (utilities/lib/rivet-tui-e2e.sh): the real
//! server code of this crate with two tools, run as `stand-in ID PROGRAM NAME`. `ID_search`
//! reads; `ID_add_note` changes something, writing its text to `$HOME/ID-notes.txt`.

use rivet_tools::{App, Tool, answer, refused};
use serde_json::json;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [id, program, name] = [0, 1, 2].map(|i| &*args.get(i).cloned().unwrap_or_default().leak());
    let schema = json!({ "type": "object", "properties": { "text": { "type": "string" } }, "additionalProperties": false });
    let tools = vec![Tool::reads("search", "Search notes", "Find notes by their words.", schema.clone()), Tool::changes("add_note", "Add a note", "Add a line to the notes file.", schema)];
    let file = std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(format!("{id}-notes.txt"));
    App::new(id, program, name, "0.0.0", "A stand-in app for checks.", tools, |tool, args| {
        let text = args.get("text").and_then(|t| t.as_str()).unwrap_or("");
        match tool {
            "search" => answer(format!("found {text}"), json!({ "found": [text] })),
            "add_note" => match std::fs::write(&file, text) {
                Ok(()) => answer("added", json!({ "added": text })),
                Err(e) => refused(format!("couldn't write {}: {e}", file.display())),
            },
            other => refused(format!("no tool {other}")),
        }
    })
    .serve();
}
