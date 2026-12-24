//! Word Goal, an example plugin for Rivet Notes: how far the open note is toward a word goal
//! (its Goal setting, 500 words when empty), in the status bar, counted again each time typing
//! pauses; and Insert Today's Date (Ctrl+Alt+D), which puts the date at the cursor as one undo
//! step. Its plugin.conf is beside it.

use rivet_plugin::protocol::{EventKind, Status, TextEdit};
use rivet_plugin::{Cx, Outcome, Plugin, protocol::Event};
use serde_json::Value;

struct WordGoal {
    goal: usize,
}

/// The words in a note, counted as Notes counts them.
fn words(text: &str) -> usize {
    text.split_whitespace().count()
}

impl Plugin for WordGoal {
    fn initialize(&mut self, cx: &mut Cx) {
        self.goal = cx.init.settings.get("goal").and_then(|v| v.as_str()).and_then(|g| g.trim().parse().ok()).filter(|g| *g > 0).unwrap_or(500);
    }

    fn event(&mut self, cx: &mut Cx, ev: &Event) {
        match (ev.kind, ev.document.as_ref().and_then(|d| d.text.as_deref())) {
            (EventKind::Close, _) => cx.clear_status("goal"),
            (_, Some(text)) => {
                let n = words(text);
                let text = if n >= self.goal { format!("Goal met: {n} words") } else { format!("{n} of {} words", self.goal) };
                cx.set_status(Status { id: "goal".into(), text, tooltip: format!("Your goal is {} words a note", self.goal), command: None });
            }
            _ => {}
        }
    }

    fn command(&mut self, cx: &mut Cx, command: &str, _: &Value) -> Result<Outcome, String> {
        if command != "date" {
            return Err(format!("no command {command}"));
        }
        let doc = cx.read()?;
        let len = doc.text.as_deref().map_or(0, |t| t.chars().count());
        let (a, b) = doc.selections.first().copied().unwrap_or((len, len));
        let edit = TextEdit { start: a.min(b).min(len), end: a.max(b).min(len), text: rivet_plugin::today() };
        let done = cx.edit(doc.version, vec![edit], "Insert Today's Date")?;
        Ok(if done.applied { Outcome::default() } else { Outcome::message("The note changed while the date was on its way; try again") })
    }
}

fn main() {
    rivet_plugin::run(WordGoal { goal: 500 });
}
