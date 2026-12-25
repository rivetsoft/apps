//! The indexing thread: it walks the chosen folders, indexes what is new or changed, takes
//! out what is gone, then sleeps until the watcher hears of a change. It works a file at a
//! time within the budget (`budget`), and says how it is doing in a small status file the
//! settings read.

use std::collections::{BTreeSet, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};

use crate::budget::{Budget, Pause};
use crate::store::Store;
use crate::walk::{Found, Walker};
use crate::watch::{Wake, Watcher};
use crate::{Config, extract, fold};

/// What the indexer is doing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum State {
    /// Reading files into the index.
    #[default]
    Indexing,
    /// Up to date, and following changes.
    Ready,
    /// Waiting for the charger.
    OnBattery,
    /// Waiting for the computer to be less busy.
    Busy,
}

impl State {
    fn name(self) -> &'static str {
        match self {
            State::Indexing => "indexing",
            State::Ready => "ready",
            State::OnBattery => "battery",
            State::Busy => "busy",
        }
    }
}

/// How the index is, as the settings show it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Status {
    pub state: State,
    /// Files in the index, and how many of them with their text.
    pub files: u64,
    pub with_text: u64,
    /// Files still to read.
    pub waiting: u64,
    /// The index's size on disk.
    pub bytes: u64,
    /// The index is as big as it may get: new files are found by name only.
    pub full: bool,
    /// How long the last walk of every folder took to index, in seconds, and the processor
    /// time it used.
    pub took: Option<f32>,
    pub cpu: Option<f32>,
}

impl Status {
    fn json(&self) -> String {
        serde_json::json!({ "state": self.state.name(), "files": self.files, "with_text": self.with_text, "waiting": self.waiting, "bytes": self.bytes, "full": self.full, "took": self.took, "cpu": self.cpu }).to_string()
    }

    /// The status the indexer last wrote in `dir`, or None when it never ran there.
    pub fn read(dir: &Path) -> Option<Status> {
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("status")).ok()?).ok()?;
        let n = |k: &str| v[k].as_u64().unwrap_or(0);
        let state = match v["state"].as_str()? {
            "ready" => State::Ready,
            "battery" => State::OnBattery,
            "busy" => State::Busy,
            _ => State::Indexing,
        };
        Some(Status { state, files: n("files"), with_text: n("with_text"), waiting: n("waiting"), bytes: n("bytes"), full: v["full"].as_bool().unwrap_or(false), took: v["took"].as_f64().map(|x| x as f32), cpu: v["cpu"].as_f64().map(|x| x as f32) })
    }
}

/// What the indexing thread and the thread that answers share.
pub struct Shared {
    pub cfg: Config,
    pub store: RwLock<Store>,
    pub status: Mutex<Status>,
    /// Asked for: start the index again from nothing.
    pub rebuild: AtomicBool,
    pub stop: AtomicBool,
}

impl Shared {
    pub fn new(cfg: Config) -> std::io::Result<Arc<Shared>> {
        let store = Store::open(&cfg.dir)?;
        Ok(Arc::new(Shared { cfg, store: RwLock::new(store), status: Mutex::new(Status::default()), rebuild: AtomicBool::new(false), stop: AtomicBool::new(false) }))
    }
}

/// How long changes are left to settle before the folders they were in are looked at.
const SETTLE: Duration = Duration::from_millis(1500);
/// How often everything is walked where changes aren't heard, and where they are (in case
/// one was missed).
const WALK_BLIND: Duration = Duration::from_secs(10 * 60);
const WALK_LIVE: Duration = Duration::from_secs(6 * 60 * 60);

struct Indexer {
    shared: Arc<Shared>,
    walker: Walker,
    watcher: Watcher,
    budget: Budget,
    queue: VecDeque<Found>,
    queued: HashSet<PathBuf>,
    /// Folders something changed in, and when the last change was heard.
    dirty: BTreeSet<PathBuf>,
    heard: Instant,
    /// Files a parser crashed on: found by name only from then on.
    skip: HashSet<String>,
    with_text: u64,
    /// When the work in hand started, and the processor time used by then.
    started: Option<(Instant, Duration)>,
    wrote: Instant,
}

/// Run the indexer until `shared.stop` is set (and `wake` called). Call it on a thread of
/// its own.
pub fn run(shared: Arc<Shared>, watcher: Watcher) {
    crate::budget::lower();
    let skip = std::fs::read_to_string(shared.cfg.dir.join("skip")).unwrap_or_default().lines().map(String::from).collect();
    let walker = Walker::new(&shared.cfg.roots, &shared.cfg.excluded);
    let mut ix = Indexer { shared, walker, watcher, budget: Budget::new(), queue: VecDeque::new(), queued: HashSet::new(), dirty: BTreeSet::new(), heard: Instant::now(), skip, with_text: 0, started: None, wrote: Instant::now() };
    // A file being parsed when the last run ended killed it: leave its text alone from now on.
    let marker = ix.shared.cfg.dir.join("reading");
    if let Ok(path) = std::fs::read_to_string(&marker) {
        ix.skip.insert(path.clone());
        let all: Vec<&str> = ix.skip.iter().map(String::as_str).collect();
        let _ = std::fs::write(ix.shared.cfg.dir.join("skip"), all.join("\n"));
        let _ = std::fs::remove_file(&marker);
    }
    let (mut walk_due, mut walked) = (true, Instant::now());
    while !ix.shared.stop.load(Ordering::Relaxed) {
        if ix.shared.rebuild.swap(false, Ordering::Relaxed) {
            if let Ok(mut s) = ix.shared.store.write() {
                let _ = s.clear();
            }
            ix.skip.clear();
            let _ = std::fs::remove_file(ix.shared.cfg.dir.join("skip"));
            (ix.queue, ix.queued, ix.dirty) = Default::default();
            walk_due = true;
        }
        let pause = if walk_due || !ix.queue.is_empty() || !ix.dirty.is_empty() { ix.budget.pause() } else { None };
        if let Some(p) = pause {
            ix.say(match p {
                Pause::Battery => State::OnBattery,
                Pause::Busy => State::Busy,
            });
            let heard = ix.watcher.wait(Duration::from_secs(5));
            walk_due |= ix.take(heard);
            continue;
        }
        if walk_due {
            ix.walk();
            (walk_due, walked) = (false, Instant::now());
            continue;
        }
        if !ix.dirty.is_empty() && ix.heard.elapsed() >= SETTLE {
            for dir in std::mem::take(&mut ix.dirty) {
                ix.look(&dir);
            }
            continue;
        }
        if let Some(job) = ix.queue.pop_front() {
            ix.queued.remove(&job.0);
            let began = Instant::now();
            ix.index(job);
            ix.budget.rest(began.elapsed());
            if ix.queue.is_empty() {
                ix.done();
            } else {
                ix.say(State::Indexing);
            }
            let heard = ix.watcher.wait(Duration::ZERO);
            walk_due |= ix.take(heard);
            continue;
        }
        ix.say(State::Ready);
        let every = if ix.watcher.live() { WALK_LIVE } else { WALK_BLIND };
        let wait = if ix.dirty.is_empty() { every.saturating_sub(walked.elapsed()) } else { SETTLE.saturating_sub(ix.heard.elapsed()) };
        let heard = ix.watcher.wait(wait.max(Duration::from_millis(50)));
        walk_due |= ix.take(heard) || walked.elapsed() >= every;
    }
}

impl Indexer {
    /// Note what the watcher heard. True when everything is to be walked again.
    fn take(&mut self, heard: crate::watch::Heard) -> bool {
        if !heard.dirs.is_empty() {
            self.heard = Instant::now();
            self.dirty.extend(heard.dirs);
        }
        if heard.all {
            self.walker.forget_rules();
        }
        heard.all
    }

    fn begin(&mut self) {
        if self.started.is_none() {
            self.started = Some((Instant::now(), cpu_time()));
        }
    }

    fn enqueue(&mut self, f: Found) {
        let changed = self.shared.store.read().ok().is_none_or(|s| s.meta(&f.0.to_string_lossy()) != Some((f.1, f.2)));
        if changed && self.queued.insert(f.0.clone()) {
            self.queue.push_back(f);
        }
    }

    /// Walk every chosen folder: watch each folder, queue what is new or changed, and take
    /// out what's no longer there (or no longer wanted).
    fn walk(&mut self) {
        self.begin();
        self.watcher.clear();
        self.walker.forget_rules();
        let (mut dirs, mut files) = (Vec::new(), Vec::new());
        for root in self.walker.roots().to_vec() {
            self.walker.tree(&root, &mut |d| dirs.push(d.to_path_buf()), &mut |f| files.push(f));
        }
        dirs.iter().for_each(|d| self.watcher.add(d));
        let seen: HashSet<&str> = files.iter().filter_map(|f| f.0.to_str()).collect();
        if let Ok(mut s) = self.shared.store.write() {
            for gone in s.paths(|p| !seen.contains(p)) {
                let _ = s.remove(&gone);
            }
        }
        self.with_text = self.shared.store.read().map_or(0, |s| s.docs_with_text());
        files.into_iter().for_each(|f| self.enqueue(f));
        if self.queue.is_empty() {
            self.done();
        }
    }

    /// Look at one folder something changed in.
    fn look(&mut self, dir: &Path) {
        self.begin();
        let under = |p: &str, d: &Path| Path::new(p).starts_with(d);
        if !dir.is_dir() || !self.walker.wanted_dir(dir) {
            self.watcher.drop_under(dir);
            if let Ok(mut s) = self.shared.store.write() {
                for gone in s.paths(|p| under(p, dir)) {
                    let _ = s.remove(&gone);
                }
            }
            return;
        }
        let (files, dirs) = self.walker.list(dir);
        let here: HashSet<&Path> = files.iter().map(|f| f.0.as_path()).collect();
        if let Ok(mut s) = self.shared.store.write() {
            for gone in s.paths(|p| Path::new(p).parent() == Some(dir) && !here.contains(Path::new(p))) {
                let _ = s.remove(&gone);
            }
            // Folders that were here and aren't, with all that was in them.
            for was in self.watcher.children(dir) {
                if !dirs.contains(&was) {
                    self.watcher.drop_under(&was);
                    for gone in s.paths(|p| under(p, &was)) {
                        let _ = s.remove(&gone);
                    }
                }
            }
        }
        self.watcher.add(dir);
        files.into_iter().for_each(|f| self.enqueue(f));
        // Folders that are new here, with all that is in them.
        for d in dirs {
            if !self.watcher.has(&d) {
                let (mut sub, mut found) = (Vec::new(), Vec::new());
                self.walker.tree(&d, &mut |x| sub.push(x.to_path_buf()), &mut |f| found.push(f));
                sub.iter().for_each(|x| self.watcher.add(x));
                found.into_iter().for_each(|f| self.enqueue(f));
            }
        }
        if self.queue.is_empty() {
            self.done();
        }
    }

    /// Read one file into the index.
    fn index(&mut self, (path, mtime, size): Found) {
        let Some(p) = path.to_str() else { return };
        let kind = extract::kind(&path);
        let room = self.shared.store.read().is_ok_and(|s| s.live() < self.shared.cfg.max_bytes);
        let text = if room && !self.skip.contains(p) {
            let marker = self.shared.cfg.dir.join("reading");
            let risky = extract::risky(kind);
            if risky {
                let _ = std::fs::write(&marker, p);
            }
            let t = extract::text(&path, kind, size);
            if risky {
                let _ = std::fs::remove_file(&marker);
            }
            t
        } else {
            None
        };
        let (folded, caps) = text.map(|t| fold::fold(&t, extract::TEXT_LIMIT)).unwrap_or_default();
        if let Ok(mut s) = self.shared.store.write() {
            let had = s.text_len(p);
            if s.put(p, mtime, size, &folded, &caps).is_ok() {
                self.with_text = self.with_text + u64::from(!folded.is_empty()) - u64::from(had.is_some_and(|n| n > 0)).min(self.with_text);
            }
        }
    }

    /// The work in hand is finished.
    fn done(&mut self) {
        if let Ok(mut s) = self.shared.store.write() {
            let _ = s.tidy();
        }
        if let Some((at, cpu)) = self.started.take() {
            let (took, used) = (at.elapsed().as_secs_f32(), (cpu_time().saturating_sub(cpu)).as_secs_f32());
            if let Ok(mut st) = self.shared.status.lock() {
                // Only work worth telling of: a walk that read a good few files.
                if took > 1.0 || st.took.is_none() {
                    (st.took, st.cpu) = (Some(took), Some(used));
                }
            }
        }
        self.wrote = Instant::now() - Duration::from_secs(60);
        self.say(State::Ready);
    }

    /// Set the status, and write it for the settings when it changed (a count alone, every
    /// two seconds at most).
    fn say(&mut self, state: State) {
        let (files, bytes, live) = self.shared.store.read().map_or((0, 0, 0), |s| (s.count() as u64, s.bytes(), s.live()));
        let Ok(mut st) = self.shared.status.lock() else { return };
        let new = Status { state, files, with_text: self.with_text, waiting: self.queue.len() as u64, bytes, full: live >= self.shared.cfg.max_bytes, took: st.took, cpu: st.cpu };
        if new == *st {
            return;
        }
        let write = new.state != st.state || self.wrote.elapsed() > Duration::from_secs(2);
        *st = new;
        if write {
            self.wrote = Instant::now();
            let tmp = self.shared.cfg.dir.join("status.new");
            if std::fs::write(&tmp, st.json()).is_ok() {
                let _ = std::fs::rename(tmp, self.shared.cfg.dir.join("status"));
            }
        }
    }
}

/// The processor time this thread has used.
fn cpu_time() -> Duration {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: fills in the timespec.
    unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t) };
    Duration::new(t.tv_sec as u64, t.tv_nsec as u32)
}

/// Start the indexer on a thread: what it shares, and how to wake it.
pub fn start(cfg: Config) -> std::io::Result<(Arc<Shared>, Wake, std::thread::JoinHandle<()>)> {
    let shared = Shared::new(cfg)?;
    let (watcher, wake) = Watcher::new()?;
    let s = shared.clone();
    let thread = std::thread::Builder::new().name("index".into()).spawn(move || run(s, watcher))?;
    Ok((shared, wake, thread))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn until(what: &str, mut ok: impl FnMut() -> bool) {
        let end = Instant::now() + Duration::from_secs(30);
        while !ok() {
            assert!(Instant::now() < end, "waited too long for {what}");
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    #[test]
    fn indexes_a_folder_and_follows_its_changes() {
        crate::budget::OFF.store(true, Ordering::Relaxed);
        let base = std::env::temp_dir().join(format!("rivet-search-index-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (docs, dir) = (base.join("Documents"), base.join("cache"));
        std::fs::create_dir_all(docs.join("work")).unwrap();
        std::fs::write(docs.join("work/plan.md"), "# Plan\nShip the Launcher search before Friday.").unwrap();
        std::fs::write(docs.join("shopping.txt"), "oat milk, coffee").unwrap();
        std::fs::write(docs.join("photo.jpg"), [0xFFu8, 0xD8, 0, 0]).unwrap();
        crate::extract::tests::zip_with(&docs.join("letter.docx"), "word/document.xml", "<w:p><w:r><w:t>Dear landlord</w:t></w:r></w:p>");
        let cfg = Config { roots: vec![docs.clone()], excluded: Vec::new(), dir: dir.clone(), max_bytes: crate::MAX_BYTES };
        let (shared, wake, thread) = start(cfg.clone()).unwrap();
        let find = |q: &str| {
            let mut s = shared.store.write().unwrap();
            s.remap();
            crate::query::search(&s, q, 10, &|| false).into_iter().map(|h| h.path.rsplit('/').next().unwrap().to_string()).collect::<Vec<_>>()
        };
        let ready = || shared.status.lock().unwrap().state == State::Ready;
        until("the first walk", || ready() && shared.status.lock().unwrap().files == 4);
        assert_eq!(find("launcher search"), ["plan.md"]);
        assert_eq!(find("landlord"), ["letter.docx"]);
        assert_eq!(find("photo"), ["photo.jpg"]);
        let st = Status::read(&dir).unwrap();
        assert_eq!((st.state, st.files, st.with_text), (State::Ready, 4, 3));
        if shared.status.lock().unwrap().state == State::Ready && cfg!(target_os = "linux") {
            // A new file, a changed one, a removed one and a new folder with a file in it.
            std::fs::write(docs.join("work/todo.md"), "call the plumber").unwrap();
            std::fs::write(docs.join("shopping.txt"), "oat milk, coffee, batteries").unwrap();
            std::fs::remove_file(docs.join("photo.jpg")).unwrap();
            std::fs::create_dir_all(docs.join("taxes/2026")).unwrap();
            std::fs::write(docs.join("taxes/2026/receipt.txt"), "plumber invoice").unwrap();
            until("the changes", || find("plumber").len() == 2 && find("batteries").len() == 1 && find("photo").is_empty());
            std::fs::rename(docs.join("taxes"), base.join("elsewhere")).unwrap();
            until("the folder moved away", || find("plumber") == ["todo.md"]);
            // A new rule leaves a folder out.
            std::fs::write(docs.join(".gitignore"), "work/\n").unwrap();
            until("the rule", || find("plumber").is_empty() && find("launcher").is_empty());
        }
        shared.rebuild.store(true, Ordering::Relaxed);
        wake.wake();
        until("the rebuild", || ready() && !find("coffee").is_empty());
        shared.stop.store(true, Ordering::Relaxed);
        wake.wake();
        thread.join().unwrap();
        // Opened again, nothing needs reading.
        let (shared, wake, thread) = start(cfg).unwrap();
        until("the second run", || shared.status.lock().unwrap().state == State::Ready);
        assert!(shared.store.read().unwrap().count() >= 2);
        shared.stop.store(true, Ordering::Relaxed);
        wake.wake();
        thread.join().unwrap();
        let _ = std::fs::remove_dir_all(&base);
    }
}
