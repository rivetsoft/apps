//! TODO Highlighter, an example plugin for Rivet Edit: each TODO, FIXME, XXX and HACK note in
//! the open file becomes a diagnostic, from the word to the end of its line (FIXME and XXX as
//! warnings, the rest as information), the status bar counts them, and List TODOs (Ctrl+Alt+T)
//! names their lines. Its plugin.conf is beside it.

use rivet_plugin::protocol::{Diagnostic, EventKind, Severity};
use rivet_plugin::{Cx, Outcome, Plugin, protocol::Event};
use serde_json::Value;

const MARKS: [(&str, Severity); 4] = [("FIXME", Severity::Warning), ("XXX", Severity::Warning), ("TODO", Severity::Info), ("HACK", Severity::Info)];

/// The notes in a text, as diagnostics in characters, with each one's line (from 1).
fn find(text: &str) -> Vec<(usize, Diagnostic)> {
    let mut out = Vec::new();
    let mut at = 0;
    for (n, line) in text.split('\n').enumerate() {
        let chars: Vec<(usize, char)> = line.char_indices().collect();
        for (i, &(byte, _)) in chars.iter().enumerate() {
            let rest = &line[byte..];
            let before = i.checked_sub(1).map(|j| chars[j].1);
            let Some((mark, severity)) = MARKS.iter().find(|(m, _)| rest.starts_with(m)) else { continue };
            let after = rest[mark.len()..].chars().next();
            let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
            if word(before) || word(after) {
                continue;
            }
            let message = rest[mark.len()..].trim_start_matches([':', '(', ')', ' ']).trim();
            out.push((n + 1, Diagnostic { start: at + i, end: at + chars.len(), severity: *severity, message: if message.is_empty() { mark.to_string() } else { format!("{mark}: {message}") } }));
            break;
        }
        at += chars.len() + 1;
    }
    out
}

#[derive(Default)]
struct Todos {
    /// The lines of the last file's notes.
    lines: Vec<usize>,
}

impl Plugin for Todos {
    fn event(&mut self, cx: &mut Cx, ev: &Event) {
        let Some(doc) = ev.document.as_ref() else { return };
        let Some(file) = doc.file.clone() else { return };
        if ev.kind == EventKind::Close {
            cx.diagnostics(&file, None, Vec::new());
            cx.clear_status("todos");
            return;
        }
        let Some(text) = doc.text.as_deref() else { return };
        let found = find(text);
        self.lines = found.iter().map(|(l, _)| *l).collect();
        let n = found.len();
        cx.status(
            "todos",
            &match n {
                0 => "No TODOs".to_string(),
                1 => "1 TODO".to_string(),
                n => format!("{n} TODOs"),
            },
        );
        cx.diagnostics(&file, Some(doc.version), found.into_iter().map(|(_, d)| d).collect());
    }

    fn command(&mut self, _: &mut Cx, command: &str, _: &Value) -> Result<Outcome, String> {
        if command != "list" {
            return Err(format!("no command {command}"));
        }
        Ok(Outcome::message(match self.lines.as_slice() {
            [] => "No TODOs in this file".to_string(),
            [one] => format!("One TODO, on line {one}"),
            lines => format!("TODOs on lines {}", lines.iter().map(|l| l.to_string()).collect::<Vec<_>>().join(", ")),
        }))
    }
}

fn main() {
    rivet_plugin::run(Todos::default());
}

#[cfg(test)]
mod tests {
    #[test]
    fn finds_marks_as_words() {
        let found = super::find("fn a() {} // TODO: name it\nlet todo = 1; // FIXME\nTODOS and XTODO aren't\n/* XXX later */");
        let got: Vec<(usize, &str)> = found.iter().map(|(l, d)| (*l, d.message.as_str())).collect();
        assert_eq!(got, [(1, "TODO: name it"), (2, "FIXME"), (4, "XXX: later */")]);
        assert_eq!((found[0].1.start, found[0].1.end), (13, 26));
    }
}
