//! Files in the launcher: found by their names and by what's in them, through `rivet-search`.
//! The shell starts the indexer as a helper (`rivet-shell index …`), a second copy of itself
//! at the lowest priority, asks it what the launcher's words find and ends it when the
//! setting goes off or the shell does.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use rivet_search::{Answer, Client, Config};

use crate::config::Settings;

/// The helper's word on the command line.
pub const WORD: &str = "index";

/// The folders indexed: Documents, Desktop and Downloads, Rivet Notes' vaults and the ones
/// the person added.
pub fn folders(s: &Settings) -> Vec<PathBuf> {
    let mut out = rivet_search::default_roots();
    let notes = rivet_xdg::settings::Settings::load("rivet-notes");
    let vaults = notes.get("vaults").unwrap_or_default().split('\u{1f}').filter(|v| !v.is_empty()).map(PathBuf::from).collect::<Vec<_>>();
    for p in vaults.into_iter().chain(s.find_folders.iter().map(PathBuf::from)) {
        if p.is_absolute() && !out.contains(&p) {
            out.push(p);
        }
    }
    out
}

/// What the helper is to index, or None when finding files is off or there is nothing to index.
pub fn config(s: &Settings) -> Option<Config> {
    let roots = folders(s);
    (s.find_files && !roots.is_empty()).then(|| Config::new(roots, s.find_excluded.iter().map(PathBuf::from).collect()))
}

pub struct Finder {
    client: Option<Client>,
    cfg: Option<Config>,
    generation: Arc<AtomicU64>,
    wake: Arc<dyn Fn() + Send + Sync>,
    /// What the launcher shows: the newest answer, kept while the next is on its way.
    shown: Option<Arc<Answer>>,
    /// When the helper was last started, so one that keeps ending isn't started in a loop.
    started: Instant,
}

impl Finder {
    /// `wake` is called, on another thread, when an answer arrives.
    pub fn start(s: &Settings, wake: impl Fn() + Send + Sync + 'static) -> Finder {
        let mut f = Finder { client: None, cfg: None, generation: Arc::default(), wake: Arc::new(wake), shown: None, started: Instant::now() };
        f.set(s);
        f
    }

    fn spawn(&mut self) {
        let (generation, wake) = (self.generation.clone(), self.wake.clone());
        self.started = Instant::now();
        self.client = self.cfg.as_ref().and_then(|cfg| {
            let program = std::env::current_exe().ok()?;
            Client::start(&program, WORD, cfg, move || {
                generation.fetch_add(1, Ordering::Relaxed);
                wake();
            })
            .ok()
        });
    }

    /// Take the settings: the helper starts, ends, or starts again with other folders.
    pub fn set(&mut self, s: &Settings) {
        let cfg = config(s);
        if cfg != self.cfg {
            (self.cfg, self.client, self.shown) = (cfg, None, None);
            self.spawn();
        }
    }

    /// Counts up with every answer.
    pub fn generation(&self) -> u64 {
        self.generation.load(Ordering::Relaxed)
    }

    /// Ask for the files the launcher's words find; what there is to show for them so far.
    pub fn ask(&mut self, query: &str) -> Option<Arc<Answer>> {
        // A command (`@word`) has its own entries, and a letter alone finds too much.
        if query.trim_start().starts_with('@') || !rivet_search::worth_asking(query) {
            self.shown = None;
            return None;
        }
        // A helper that ended is started again, a minute apart at most; one that ended
        // because another session's helper keeps the index is left.
        match self.client.as_mut().map(|c| c.ended()) {
            Some(Some(false)) => self.client = None,
            Some(Some(true)) if self.started.elapsed() > Duration::from_secs(60) => self.spawn(),
            _ => {}
        }
        let client = self.client.as_mut()?;
        client.ask(query);
        if let Some(a) = client.answer() {
            self.shown = Some(a);
        }
        self.shown.clone()
    }

    /// Start the index again from nothing.
    pub fn rebuild(&mut self) {
        if let Some(c) = &mut self.client {
            c.rebuild();
        }
    }
}

/// Files for checks and screenshots (`RIVET_SHELL_FILES=1`): what "budget" would find.
pub fn sample(query: &str) -> Answer {
    use rivet_search::Hit;
    let home = rivet_xdg::places::home();
    // The word marked wherever it is in each line.
    let hit = |rest: &str, snippet: &str| {
        let marks: Vec<(usize, usize)> = snippet.to_lowercase().match_indices("budget").map(|(at, w)| (at, at + w.len())).collect();
        let name_marks = if snippet.is_empty() { vec![(0, 6)] } else { Vec::new() };
        Hit { path: home.join(rest).to_string_lossy().into_owned(), snippet: snippet.to_string(), marks, name_marks }
    };
    let hits = vec![
        hit("Documents/Budget 2026.ods", ""),
        hit("Documents/Minutes/March.md", "…the committee agreed the budget for the roof repairs and set a date for the…"),
        hit("Documents/House/Renovation plan.pdf", "…kitchen first, then the bathroom, if the Budget allows. Quotes from two…"),
        hit("Notes/Trip to Lisbon.md", "Flights are booked. Daily budget: 60 euros, not counting the tram…"),
    ];
    Answer { id: 1, query: query.to_string(), hits }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_or_nothing_to_index_means_no_helper() {
        let mut s = Settings { find_files: false, find_folders: vec!["/tmp".into()], ..Settings::default() };
        assert_eq!(config(&s), None);
        s.find_files = true;
        s.find_excluded = vec!["/tmp/out".into()];
        let c = config(&s).unwrap();
        assert!(c.roots.contains(&PathBuf::from("/tmp")));
        assert_eq!(c.excluded, [PathBuf::from("/tmp/out")]);
    }

    #[test]
    fn the_samples_marks_are_on_the_word() {
        for h in sample("budget").hits {
            assert!(h.snippet.is_empty() || h.marks.len() == 1);
            for (a, b) in h.marks {
                assert_eq!(h.snippet[a..b].to_lowercase(), "budget", "{}", h.snippet);
            }
        }
    }
}
