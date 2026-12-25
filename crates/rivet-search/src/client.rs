//! The asking side: it starts the helper (a second copy of the program, `PROGRAM index …`),
//! sends it queries and keeps the newest answer. Dropping it ends the helper.

use std::io::{BufRead, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex};

use crate::{Config, Hit};

/// The helper's exit code when another one already keeps this index.
pub(crate) const TAKEN: u8 = 75;

/// What the helper found for a query.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Answer {
    pub id: u64,
    pub query: String,
    pub hits: Vec<Hit>,
}

impl Answer {
    pub(crate) fn json(&self) -> String {
        let marks = |m: &[(usize, usize)]| m.iter().map(|(a, b)| serde_json::json!([a, b])).collect::<Vec<_>>();
        let hits: Vec<_> = self.hits.iter().map(|h| serde_json::json!({ "path": h.path, "snippet": h.snippet, "marks": marks(&h.marks), "name_marks": marks(&h.name_marks) })).collect();
        serde_json::json!({ "id": self.id, "query": self.query, "hits": hits }).to_string()
    }

    pub(crate) fn parse(line: &str) -> Option<Answer> {
        let v: serde_json::Value = serde_json::from_str(line).ok()?;
        let marks = |m: &serde_json::Value, len: usize| -> Vec<(usize, usize)> {
            // Only ranges that fit the text they are for.
            m.as_array().map(|a| a.iter().filter_map(|r| Some((r.get(0)?.as_u64()? as usize, r.get(1)?.as_u64()? as usize))).filter(|(a, b)| a < b && *b <= len).collect()).unwrap_or_default()
        };
        let hits = v["hits"]
            .as_array()?
            .iter()
            .filter_map(|h| {
                let path = h["path"].as_str()?.to_string();
                let snippet = h["snippet"].as_str().unwrap_or_default().to_string();
                let name_len = path.rsplit('/').next().map_or(0, str::len);
                let (m, n) = (marks(&h["marks"], snippet.len()), marks(&h["name_marks"], name_len));
                Some(Hit { marks: m.into_iter().filter(|(a, b)| snippet.is_char_boundary(*a) && snippet.is_char_boundary(*b)).collect(), name_marks: n, path, snippet })
            })
            .collect();
        Some(Answer { id: v["id"].as_u64()?, query: v["query"].as_str()?.to_string(), hits })
    }
}

pub struct Client {
    child: Child,
    stdin: Option<ChildStdin>,
    latest: Arc<Mutex<Option<Arc<Answer>>>>,
    asked: (u64, String),
}

impl Client {
    /// Start the helper: `program` with `word` (the argument that names the helper) and the
    /// configuration. `wake` is called, on another thread, when an answer arrives.
    pub fn start(program: &Path, word: &str, cfg: &Config, wake: impl Fn() + Send + 'static) -> std::io::Result<Client> {
        let mut child = Command::new(program).arg(word).args(cfg.to_args()).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn()?;
        let (stdin, stdout) = (child.stdin.take(), child.stdout.take());
        let latest: Arc<Mutex<Option<Arc<Answer>>>> = Arc::default();
        let theirs = latest.clone();
        if let Some(out) = stdout {
            std::thread::Builder::new().name("search-answers".into()).spawn(move || {
                for line in std::io::BufReader::new(out).lines().map_while(Result::ok) {
                    if let Some(a) = Answer::parse(&line)
                        && let Ok(mut l) = theirs.lock()
                        && l.as_ref().is_none_or(|old| old.id < a.id)
                    {
                        *l = Some(Arc::new(a));
                        drop(l);
                        wake();
                    }
                }
            })?;
        }
        Ok(Client { child, stdin, latest, asked: (0, String::new()) })
    }

    /// Ask for the files that match `query`, unless that's what was last asked.
    pub fn ask(&mut self, query: &str) {
        let query = query.split_whitespace().collect::<Vec<_>>().join(" ");
        if query == self.asked.1 {
            return;
        }
        self.asked = (self.asked.0 + 1, query);
        self.send(&format!("q {} {}", self.asked.0, self.asked.1));
    }

    /// The answer to the query last asked, once it has come.
    pub fn answer(&self) -> Option<Arc<Answer>> {
        self.latest.lock().ok()?.clone().filter(|a| a.id == self.asked.0)
    }

    /// Start the index again from nothing.
    pub fn rebuild(&mut self) {
        self.send("rebuild");
    }

    fn send(&mut self, line: &str) {
        if let Some(stdin) = &mut self.stdin
            && writeln!(stdin, "{line}").and_then(|()| stdin.flush()).is_err()
        {
            self.stdin = None;
        }
    }

    /// Whether the helper still runs; `Some(false)` when it ended because another helper
    /// keeps the index (so starting it again is no use), `Some(true)` when it ended otherwise.
    pub fn ended(&mut self) -> Option<bool> {
        match self.child.try_wait() {
            Ok(Some(status)) => Some(status.code() != Some(i32::from(TAKEN))),
            _ => None,
        }
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        // Closing its input ends it; the kill is for one that's stuck in a file.
        self.stdin = None;
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_cross_the_pipe_whole() {
        let a = Answer { id: 7, query: "école \"x\"".into(), hits: vec![Hit { path: "/d/École.md".into(), snippet: "…the École de Paris…".into(), marks: vec![(7, 13)], name_marks: vec![(0, 6)] }] };
        assert_eq!(Answer::parse(&a.json()), Some(a.clone()));
        // Marks that don't fit their text are dropped rather than trusted.
        let bad = a.json().replace("[7,13]", "[7,999]").replace("[0,6]", "[8,2]");
        let got = Answer::parse(&bad).unwrap();
        assert!(got.hits[0].marks.is_empty() && got.hits[0].name_marks.is_empty());
        assert_eq!(Answer::parse("nonsense"), None);
    }
}
