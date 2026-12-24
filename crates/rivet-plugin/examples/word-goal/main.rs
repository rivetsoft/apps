//! Word Goal, an example plugin for Rivet Notes: how far the open note is toward a word goal
//! (its Goal setting, 500 words when empty), in the status bar, counted again each time typing
//! pauses; and Insert Today's Date (Ctrl+Alt+D), which puts the date at the cursor as one undo
//! step. API 3: a new goal applies at once, without a restart; the most words a note has reached
//! is kept as one of its small values (`best`); and each note that meets the goal is written in
//! `met.txt` in its own data folder. Its plugin.conf is beside it.

use rivet_plugin::protocol::{self, EventKind, Status, TextEdit};
use rivet_plugin::{Cx, Outcome, Plugin, protocol::Event};
use serde_json::Value;

struct WordGoal {
    goal: usize,
    /// The most words a note has reached, kept by the app.
    best: usize,
    /// The note whose goal was last met, so it's written down once.
    met: Option<String>,
}

impl WordGoal {
    fn read_goal(&mut self, cx: &Cx) {
        self.goal = cx.setting("goal").trim().parse().ok().filter(|g| *g > 0).unwrap_or(500);
    }
}

/// The words in a note, counted as Notes counts them.
fn words(text: &str) -> usize {
    text.split_whitespace().count()
}

impl Plugin for WordGoal {
    fn initialize(&mut self, cx: &mut Cx) {
        self.read_goal(cx);
        if cx.can(protocol::caps::STORAGE) {
            self.best = cx.get("best").ok().flatten().and_then(|b| b.parse().ok()).unwrap_or(0);
        }
    }

    fn settings_changed(&mut self, cx: &mut Cx) {
        self.read_goal(cx);
    }

    fn event(&mut self, cx: &mut Cx, ev: &Event) {
        match (ev.kind, ev.document.as_ref().and_then(|d| d.text.as_deref())) {
            (EventKind::Close, _) => cx.clear_status("goal"),
            (_, Some(text)) => {
                let n = words(text);
                if n > self.best && cx.can(protocol::caps::STORAGE) {
                    self.best = n;
                    let _ = cx.set("best", Some(&n.to_string()));
                }
                let file = ev.document.as_ref().and_then(|d| d.file.clone()).unwrap_or_default();
                if n >= self.goal && self.met.as_deref() != Some(file.as_str()) {
                    self.met = Some(file.clone());
                    if let Some(dir) = cx.data_dir() {
                        use std::io::Write;
                        let line = format!("{}\t{n}\t{file}\n", rivet_plugin::today());
                        let _ = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("met.txt")).and_then(|mut f| f.write_all(line.as_bytes()));
                    }
                }
                let text = if n >= self.goal { format!("Goal met: {n} words") } else { format!("{n} of {} words", self.goal) };
                let tooltip = if self.best > 0 { format!("Your goal is {} words a note; your best is {}", self.goal, self.best) } else { format!("Your goal is {} words a note", self.goal) };
                cx.set_status(Status { id: "goal".into(), text, tooltip, command: None });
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
    rivet_plugin::run(WordGoal { goal: 500, best: 0, met: None });
}
