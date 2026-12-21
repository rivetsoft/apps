use std::collections::HashMap;
use std::ops::Range;
use std::sync::mpsc::{Receiver, Sender, channel};

use crate::{Dict, Speller};

/// How far along the checker is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    /// The dictionary is being read.
    Loading,
    /// Ready, checking in this language (`en_US`).
    Ready(String),
    /// No dictionary was given: none is installed for the language.
    Missing,
    /// The dictionary couldn't be read: why.
    Failed(String),
}

enum Job {
    Check(u64, String, Vec<Range<usize>>),
    Suggest(String),
    Add(String),
    Ignore(String),
    Settle(Sender<()>),
}

enum Reply {
    Status(Status),
    Checked(u64, Vec<Range<usize>>),
    Suggested(String, Vec<String>),
}

/// How many suggestions a menu gets.
const SUGGESTIONS: usize = 5;

/// A speller on a thread of its own, for a window: the window sends its text when it changes
/// and draws the answer when it comes, so a frame never waits on the dictionary. Only the
/// newest text waiting is checked. `wake` is called when an answer is ready (an egui app passes
/// a repaint).
pub struct Checker {
    tx: Sender<Job>,
    rx: Receiver<Reply>,
    status: Status,
    checked: Option<(u64, Vec<Range<usize>>)>,
    suggestions: HashMap<String, Vec<String>>,
}

impl Checker {
    /// Starts reading `dict` (None: there's none, and the checker stays [`Status::Missing`]).
    pub fn start(dict: Option<Dict>, wake: impl Fn() + Send + 'static) -> Checker {
        let (tx, jobs) = channel::<Job>();
        let (back, rx) = channel::<Reply>();
        let status = if dict.is_some() { Status::Loading } else { Status::Missing };
        if let Some(d) = dict {
            let spawned = std::thread::Builder::new().name("spell".into()).spawn(move || run(d, jobs, back, wake));
            if let Err(e) = spawned {
                return Checker { tx, rx, status: Status::Failed(e.to_string()), checked: None, suggestions: HashMap::new() };
            }
        }
        Checker { tx, rx, status, checked: None, suggestions: HashMap::new() }
    }

    pub fn status(&self) -> &Status {
        &self.status
    }

    /// Checks `text`, leaving out the ranges in `skip`. `id` comes back with the answer, so
    /// the window knows which text it was about.
    pub fn check(&self, id: u64, text: String, skip: Vec<Range<usize>>) {
        let _ = self.tx.send(Job::Check(id, text, skip));
    }

    /// Asks for words that may be meant instead of `word` (see [`Checker::suggestions`]).
    pub fn suggest(&self, word: &str) {
        if !self.suggestions.contains_key(word) {
            let _ = self.tx.send(Job::Suggest(word.to_string()));
        }
    }

    /// Adds a word to the person's own list; the last text is checked again.
    pub fn add(&self, word: &str) {
        let _ = self.tx.send(Job::Add(word.to_string()));
    }

    /// Takes a word as spelled right while the checker runs; the last text is checked again.
    pub fn ignore(&self, word: &str) {
        let _ = self.tx.send(Job::Ignore(word.to_string()));
    }

    /// Takes in the answers that came; true when there were any.
    pub fn update(&mut self) -> bool {
        let mut any = false;
        while let Ok(r) = self.rx.try_recv() {
            any = true;
            match r {
                Reply::Status(s) => self.status = s,
                Reply::Checked(id, bad) => self.checked = Some((id, bad)),
                Reply::Suggested(w, list) => {
                    self.suggestions.insert(w, list);
                }
            }
        }
        any
    }

    /// The newest answer to [`Checker::check`], once: its id and the misspelled words' ranges.
    pub fn take_checked(&mut self) -> Option<(u64, Vec<Range<usize>>)> {
        self.checked.take()
    }

    /// The suggestions for a word, once they've come.
    pub fn suggestions(&self, word: &str) -> Option<&[String]> {
        self.suggestions.get(word).map(Vec::as_slice)
    }

    /// Waits until everything sent so far is done, then takes in the answers. For checks and
    /// screenshots, which draw a single frame that must already show them.
    pub fn settle(&mut self) {
        let (tx, rx) = channel();
        if self.tx.send(Job::Settle(tx)).is_ok() {
            let _ = rx.recv_timeout(std::time::Duration::from_secs(20));
        }
        self.update();
    }
}

fn run(d: Dict, jobs: Receiver<Job>, back: Sender<Reply>, wake: impl Fn()) {
    let mut sp = match Speller::load(&d) {
        Ok(s) => s,
        Err(e) => {
            let _ = back.send(Reply::Status(Status::Failed(e)));
            wake();
            // Answer settles, so nothing waits on a checker that has no dictionary.
            for j in jobs {
                if let Job::Settle(done) = j {
                    let _ = done.send(());
                }
            }
            return;
        }
    };
    let _ = back.send(Reply::Status(Status::Ready(sp.lang().to_string())));
    wake();
    let mut last: Option<(u64, String, Vec<Range<usize>>)> = None;
    while let Ok(first) = jobs.recv() {
        let mut batch = vec![first];
        batch.extend(jobs.try_iter());
        // Only the newest text is worth checking; the rest go in order.
        let newest = batch.iter().rposition(|j| matches!(j, Job::Check(..)));
        let mut recheck = false;
        let mut settles = Vec::new();
        for (i, j) in batch.into_iter().enumerate() {
            match j {
                Job::Check(id, text, skip) => {
                    if Some(i) == newest {
                        last = Some((id, text, skip));
                        recheck = true;
                    }
                }
                Job::Suggest(w) => {
                    let list = sp.suggest(&w, SUGGESTIONS);
                    let _ = back.send(Reply::Suggested(w, list));
                }
                Job::Add(w) => {
                    if let Err(e) = sp.add(&w) {
                        eprintln!("rivet-spell: couldn't add {w:?} to the personal word list: {e}");
                        sp.ignore(&w);
                    }
                    recheck = true;
                }
                Job::Ignore(w) => {
                    sp.ignore(&w);
                    recheck = true;
                }
                Job::Settle(done) => settles.push(done),
            }
        }
        if recheck && let Some((id, text, skip)) = &last {
            let bad = sp.misspelled(text, skip);
            let _ = back.send(Reply::Checked(*id, bad));
        }
        for s in settles {
            let _ = s.send(());
        }
        wake();
    }
}

#[cfg(test)]
#[allow(clippy::single_range_in_vec_init)]
mod tests {
    use super::*;

    #[test]
    fn checks_on_its_own_thread() {
        let dir = std::env::temp_dir().join(format!("rivet-spell-worker-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("xx_XX.aff"), "SET UTF-8\nTRY aeiourtnslcdmh\n").unwrap();
        std::fs::write(dir.join("xx_XX.dic"), "3\nthe\nnote\nvault\n").unwrap();
        let d = Dict { lang: "xx_XX".into(), aff: dir.join("xx_XX.aff"), dic: dir.join("xx_XX.dic") };
        let mut c = Checker::start(Some(d), || {});
        c.check(1, "the note".into(), vec![]);
        c.check(2, "the noet vualt".into(), vec![9..14]);
        c.suggest("noet");
        c.settle();
        assert_eq!(c.status(), &Status::Ready("xx_XX".into()));
        assert_eq!(c.take_checked(), Some((2, vec![4..8])));
        assert!(c.suggestions("noet").unwrap().contains(&"note".to_string()));
        c.ignore("noet");
        c.settle();
        assert_eq!(c.take_checked(), Some((2, vec![])));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn without_a_dictionary_nothing_waits() {
        let mut c = Checker::start(None, || {});
        c.check(1, "anything".into(), vec![]);
        c.settle();
        assert_eq!(c.status(), &Status::Missing);
        assert_eq!(c.take_checked(), None);
    }
}
