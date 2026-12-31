//! The full-screen list: every app by category with what's installed and what each channel
//! offers, to install, update, remove and move between channels, with each job's progress.
//! Releases are read and installs run on threads of their own; the screen never waits on them.
//!
//! It also builds apps from source, one or several marked ones in a row, through the same
//! [`build::build`] as `rivetctl build`, and follows cargo while it does.
//!
//! Checks set the scene with `RIVETCTL_SELECT=APP` (the app picked), `RIVETCTL_DIALOG=remove,
//! channel, menu or help` (a dialog open over it) and `RIVETCTL_JOB=APP` (that app shown half
//! downloaded), beside rivet-install's `RIVET_WELCOME_RELEASES` and `RIVET_WELCOME_INSTALLED`.

use std::collections::{BTreeSet, HashMap};
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, Cell, Clear, Gauge, Paragraph, Row as TableRow, Table, TableState, Wrap,
};
use ratatui::{DefaultTerminal, Frame};
use rivet_install::channel::{self, Channel};
use rivet_install::install::Stage;
use rivet_install::state::Row;

use crate::apps::{self, Done, World};
use rivet_install::build;

enum Msg {
    World(World),
    Finished(String, Result<String, String>),
    /// One app of a build from source is done: where it is in the queue, and its version and
    /// commit or why not.
    Built(usize, Result<(String, String), String>),
}

/// What the menu offers, with the key that does the same.
const MENU: [(&str, KeyCode); 8] = [
    ("Install or Update", KeyCode::Enter),
    ("Build from Source", KeyCode::Char('b')),
    ("Mark", KeyCode::Char(' ')),
    ("Choose Channel", KeyCode::Char('c')),
    ("Keep at This Version", KeyCode::Char('p')),
    ("Remove", KeyCode::Char('r')),
    ("Update All", KeyCode::Char('U')),
    ("Check for Updates", KeyCode::Char('R')),
];

fn key_name(k: KeyCode) -> String {
    match k {
        KeyCode::Enter => "Enter".into(),
        KeyCode::Char(' ') => "Space".into(),
        KeyCode::Char(c) => c.to_string(),
        _ => String::new(),
    }
}

/// What the build screen shows, filled in by the thread that builds.
#[derive(Default)]
struct Progress {
    /// Which app of the queue is building.
    at: usize,
    since: Option<Instant>,
    /// What it's doing: "Compiling serde", "Getting the newest source…".
    step: String,
    /// Crates built, of how many, from cargo's progress line.
    count: Option<(u32, u32)>,
    log: Vec<String>,
}

/// Keep this many lines of the log on screen; the file has them all.
const LOG_LINES: usize = 5000;

impl Progress {
    fn take(&mut self, line: &str) {
        let t = line.trim();
        if t.starts_with("Building [") {
            self.count = build::crate_count(t).or(self.count);
            return;
        }
        if t.starts_with("Downloading ") && t.ends_with("crates") || t == "Downloading 1 crate" {
            return;
        }
        let words: Vec<&str> = t.split_whitespace().collect();
        match words.as_slice() {
            ["Compiling", name, ..] | ["Checking", name, ..] => {
                self.step = format!("Compiling {name}")
            }
            ["Downloaded", name, ..] if !name.chars().all(|c| c.is_ascii_digit()) => {
                self.step = format!("Downloading {name}")
            }
            ["Finished", ..] => self.step = "Installing".into(),
            _ if t.ends_with('…') && !t.starts_with("warning") => {
                self.step = t.trim_end_matches('…').to_string()
            }
            _ => {}
        }
        self.log.push(line.to_string());
        if self.log.len() > LOG_LINES {
            self.log.drain(..self.log.len() - LOG_LINES);
        }
    }
}

/// The lines that say why a build failed: cargo's first error and what follows it, or the end
/// of the log when it has no error line.
fn error_lines(log: &[String]) -> Vec<String> {
    let first = log.iter().position(|l| {
        let l = l.trim_start();
        l.starts_with("error") || l.starts_with("fatal:") || l.contains("cannot find -l")
    });
    match first {
        // A build script's own directives and cargo's framing say nothing about why.
        Some(i) => log[i..]
            .iter()
            .take_while(|l| {
                !l.starts_with("Putting back") && !l.starts_with("warning: build failed")
            })
            .filter(|l| {
                let t = l.trim_start();
                ![
                    "cargo:",
                    "--- stdout",
                    "--- stderr",
                    "process didn't exit successfully",
                    "note: run with `RUST_BACKTRACE",
                ]
                .iter()
                .any(|p| t.starts_with(p))
            })
            .take(12)
            .cloned()
            .collect(),
        None => {
            let tail: Vec<String> = log
                .iter()
                .rev()
                .filter(|l| !l.starts_with("Putting back"))
                .take(8)
                .cloned()
                .collect();
            tail.into_iter().rev().collect()
        }
    }
}

/// A path under the home folder as ~/…, the way it's typed.
fn tilde(path: &std::path::Path) -> String {
    match path.strip_prefix(rivet_xdg::places::home()) {
        Ok(rest) => format!("~/{}", rest.display()),
        Err(_) => path.display().to_string(),
    }
}

/// "2:05", or "1:02:05" past the hour.
fn clock(d: Duration) -> String {
    let s = d.as_secs();
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

/// An app that didn't build.
struct Failed {
    title: String,
    /// What build said, once what was installed is put back.
    said: String,
    error: Vec<String>,
    /// What to install, when the build stopped for something missing.
    missing: Option<String>,
}

/// A build from source of one app, or of several in a row.
struct Building {
    /// Id and title of each, in the order they're built.
    queue: Vec<(String, String)>,
    reference: String,
    progress: Arc<Mutex<Progress>>,
    cancel: build::Cancel,
    /// Lines scrolled back from the end of the log; 0 follows it.
    back: usize,
    /// The apps built so far, with their versions.
    built: Vec<(String, String)>,
    failed: Option<Failed>,
}

#[derive(Clone, Debug, PartialEq)]
enum Dialog {
    Remove(String),
    /// The app, and the choice the cursor is on (the three channels, then "follow").
    Channel(String, usize),
    /// The choice the cursor is on.
    Menu(usize),
    Help,
}

struct Ui {
    world: Option<World>,
    held: bool,
    /// The app picked, by id.
    selected: Option<String>,
    jobs: HashMap<String, Arc<Mutex<Stage>>>,
    dialog: Option<Dialog>,
    /// The last thing that happened, for the line at the bottom.
    note: String,
    checking: bool,
    quit_asked: bool,
    /// Apps marked to build in a row, by id.
    marked: BTreeSet<String>,
    building: Option<Building>,
    /// A log to show in the pager, which the event loop opens.
    open_log: Option<PathBuf>,
    tx: Sender<Msg>,
}

fn load(tx: &Sender<Msg>, held: bool, from: Option<Vec<rivet_install::releases::Release>>) {
    let tx = tx.clone();
    std::thread::spawn(move || {
        let w = match from {
            Some(r) => World::from(r, None, held),
            None => World::load(held),
        };
        let _ = tx.send(Msg::World(w));
    });
}

impl Ui {
    fn rows(&self) -> Vec<&Row> {
        self.world
            .as_ref()
            .map(|w| apps::ordered(&w.rows))
            .unwrap_or_default()
    }

    fn current(&self) -> Option<&Row> {
        let rows = self.rows();
        let id = self.selected.as_ref()?;
        rows.into_iter().find(|r| &r.entry.id == id)
    }

    fn move_by(&mut self, d: isize) {
        let ids: Vec<String> = self.rows().iter().map(|r| r.entry.id.clone()).collect();
        if ids.is_empty() {
            return;
        }
        let at = self
            .selected
            .as_ref()
            .and_then(|s| ids.iter().position(|i| i == s))
            .unwrap_or(0) as isize;
        let to = (at + d).clamp(0, ids.len() as isize - 1) as usize;
        self.selected = Some(ids[to].clone());
    }

    fn start(&mut self, r: &Row) {
        let id = r.entry.id.clone();
        if self.jobs.contains_key(&id) {
            return;
        }
        let p = Arc::new(Mutex::new(Stage::Downloading { got: 0, total: 0 }));
        self.jobs.insert(id.clone(), p.clone());
        let (r, tx) = (r.clone(), self.tx.clone());
        std::thread::spawn(move || {
            let set = |s: Stage| {
                if let Ok(mut g) = p.lock() {
                    *g = s;
                }
            };
            let out = match apps::install(&r, &set) {
                Ok(Done::Installed(v)) => Ok(format!("Installed {} {}.", r.entry.title, v.label())),
                Ok(Done::Already(v)) => Ok(format!(
                    "{} {} is already installed.",
                    r.entry.title,
                    v.label()
                )),
                Ok(Done::Kept(v)) => Ok(format!(
                    "{} is kept at {}; press p to let it update.",
                    r.entry.title,
                    v.label()
                )),
                Err(e) => Err(format!("{}: {e}", r.entry.title)),
            };
            let _ = tx.send(Msg::Finished(r.entry.id.clone(), out));
        });
    }

    /// Build the marked apps from source, in the list's order, or the one picked when none are.
    fn build(&mut self) {
        if self.building.is_some() {
            return;
        }
        let rows: Vec<Row> = if self.marked.is_empty() {
            self.current().cloned().into_iter().collect()
        } else {
            self.rows()
                .into_iter()
                .filter(|r| self.marked.contains(&r.entry.id))
                .cloned()
                .collect()
        };
        if rows.is_empty() {
            return;
        }
        if let Some(r) = rows.iter().find(|r| self.jobs.contains_key(&r.entry.id)) {
            self.note = format!(
                "{} is being installed; build it once that's done.",
                r.entry.title
            );
            return;
        }
        self.start_build(rows.into_iter().map(|r| r.entry).collect(), "main");
    }

    fn start_build(&mut self, entries: Vec<rivet_install::catalog::Entry>, reference: &str) {
        let progress = Arc::new(Mutex::new(Progress {
            since: Some(Instant::now()),
            ..Progress::default()
        }));
        let cancel = build::Cancel::default();
        self.building = Some(Building {
            queue: entries
                .iter()
                .map(|e| (e.id.clone(), e.title.clone()))
                .collect(),
            reference: reference.to_string(),
            progress: progress.clone(),
            cancel: cancel.clone(),
            back: 0,
            built: Vec::new(),
            failed: None,
        });
        let (tx, reference) = (self.tx.clone(), reference.to_string());
        std::thread::spawn(move || {
            for (i, e) in entries.iter().enumerate() {
                if let Ok(mut p) = progress.lock() {
                    p.at = i;
                    p.since = Some(Instant::now());
                    p.step = "Getting the source".into();
                    p.count = None;
                    p.log.clear();
                }
                let path = build::log_path(&e.id);
                if let Some(d) = path.parent() {
                    let _ = std::fs::create_dir_all(d);
                }
                let mut file = std::fs::File::create(&path)
                    .ok()
                    .map(std::io::BufWriter::new);
                let mut log = |l: &str| {
                    if let Some(f) = file.as_mut() {
                        let _ = writeln!(f, "{l}");
                    }
                    if let Ok(mut p) = progress.lock() {
                        p.take(l);
                    }
                };
                let out = build::build(e, &reference, Some(&mut log), Some(&cancel));
                if let (Err(err), Some(f)) = (&out, file.as_mut()) {
                    let _ = writeln!(f, "{err}");
                }
                drop(file);
                let stop = out.is_err();
                let _ = tx.send(Msg::Built(i, out));
                if stop {
                    break;
                }
            }
        });
    }

    /// One key while a build is on screen.
    fn build_key(&mut self, code: KeyCode, mods: KeyModifiers) -> bool {
        let Some(b) = self.building.as_mut() else {
            return true;
        };
        let lines = b.progress.lock().map(|p| p.log.len()).unwrap_or(0);
        match code {
            KeyCode::Up | KeyCode::Char('k') => b.back = (b.back + 1).min(lines),
            KeyCode::Down | KeyCode::Char('j') => b.back = b.back.saturating_sub(1),
            KeyCode::PageUp => b.back = (b.back + 10).min(lines),
            KeyCode::PageDown => b.back = b.back.saturating_sub(10),
            KeyCode::Home | KeyCode::Char('g') => b.back = lines,
            KeyCode::End | KeyCode::Char('G') => b.back = 0,
            KeyCode::Char('l') if b.failed.is_some() => {
                let at = b.progress.lock().map(|p| p.at).unwrap_or(0);
                if let Some((id, _)) = b.queue.get(at) {
                    self.open_log = Some(build::log_path(id));
                }
            }
            KeyCode::Enter | KeyCode::Esc | KeyCode::Char('q') if b.failed.is_some() => {
                self.building = None;
                self.refresh();
            }
            KeyCode::Esc | KeyCode::Char('q') => {
                b.cancel.cancel();
                self.note = "Stopping the build…".into();
            }
            KeyCode::Char('c') if mods.contains(KeyModifiers::CONTROL) => {
                // A second Ctrl+C, once the build was told to stop, quits.
                if b.cancel.asked() {
                    return false;
                }
                b.cancel.cancel();
                self.note = "Stopping the build…".into();
            }
            _ => {}
        }
        true
    }

    fn refresh(&mut self) {
        let releases = self.world.as_ref().map(|w| w.releases.clone());
        load(&self.tx, self.held, releases);
    }

    /// One key. False when it's time to go.
    fn key(&mut self, code: KeyCode, mods: KeyModifiers) -> bool {
        if self.building.is_some() {
            return self.build_key(code, mods);
        }
        if code == KeyCode::Char('c') && mods.contains(KeyModifiers::CONTROL) {
            return false;
        }
        if let Some(d) = self.dialog.clone() {
            self.dialog_key(d, code);
            return true;
        }
        let quitting = matches!(code, KeyCode::Char('q') | KeyCode::Esc);
        if quitting {
            if self.jobs.is_empty() || self.quit_asked {
                return false;
            }
            self.quit_asked = true;
            self.note = "An install is still running. Press q again to quit anyway, which can leave that app half installed.".into();
            return true;
        }
        self.quit_asked = false;
        match code {
            KeyCode::Up | KeyCode::Char('k') => self.move_by(-1),
            KeyCode::Down | KeyCode::Char('j') => self.move_by(1),
            KeyCode::PageUp => self.move_by(-10),
            KeyCode::PageDown => self.move_by(10),
            KeyCode::Home | KeyCode::Char('g') => self.move_by(-1000),
            KeyCode::End | KeyCode::Char('G') => self.move_by(1000),
            KeyCode::Char('?') => self.dialog = Some(Dialog::Help),
            KeyCode::Char('m') => self.dialog = Some(Dialog::Menu(0)),
            KeyCode::Char('b') => self.build(),
            KeyCode::Char(' ') => {
                if let Some(id) = self.selected.clone() {
                    if !self.marked.remove(&id) {
                        self.marked.insert(id);
                    }
                    self.move_by(1);
                }
            }
            KeyCode::Char('h') => {
                self.held = !self.held;
                self.note = if self.held {
                    "Showing the apps held back from release.".into()
                } else {
                    "Held apps hidden.".into()
                };
                self.refresh();
            }
            KeyCode::Char('R') | KeyCode::F(5) => {
                self.checking = true;
                self.note = "Looking for new releases…".into();
                let (tx, held) = (self.tx.clone(), self.held);
                std::thread::spawn(move || {
                    let _ = rivet_install::feed::refresh(true);
                    load(&tx, held, None);
                });
            }
            KeyCode::Enter | KeyCode::Char('i') | KeyCode::Char('u') => {
                if let Some(r) = self.current().cloned() {
                    if let (Some(p), Some(_)) = (&r.pinned, r.available()) {
                        self.note = format!(
                            "{} is kept at {}; press p to let it update.",
                            r.entry.title,
                            p.label()
                        );
                    } else if r.installed.is_some()
                        && r.update().is_none()
                        && r.install_copy().is_none()
                    {
                        self.note = format!("{} is up to date.", r.entry.title);
                    } else if let Some(needs) = r.needs_client() {
                        self.note = format!("{}: {needs}. Update rivetctl first: rivetctl update rivetctl.", r.entry.title);
                    } else if r.latest.is_none() && !rivet_install::catalog::builds_here() {
                        self.note = format!("{} has no download for this system; press b to build it from source.", r.entry.title);
                    } else if r.latest.is_none() {
                        self.note = format!(
                            "{} has nothing released on the {} channel yet.",
                            r.entry.title,
                            r.channel.name()
                        );
                    } else {
                        self.start(&r);
                    }
                }
            }
            KeyCode::Char('U') => {
                let ups: Vec<Row> = self
                    .world
                    .as_ref()
                    .map(|w| {
                        rivet_install::state::updates(&w.rows)
                            .into_iter()
                            .cloned()
                            .collect()
                    })
                    .unwrap_or_default();
                if ups.is_empty() {
                    self.note = self
                        .world
                        .as_ref()
                        .map(|w| apps::up_to_date(&w.rows))
                        .unwrap_or_else(|| "Every app is up to date.".into());
                }
                for r in ups {
                    self.start(&r);
                }
            }
            KeyCode::Char('r') | KeyCode::Delete => {
                if let Some(r) = self.current() {
                    self.dialog = match &r.installed {
                        Some(i) if i.ours => Some(Dialog::Remove(r.entry.id.clone())),
                        Some(i) => {
                            self.note = format!(
                                "{} can't be removed here: {}.",
                                r.entry.title,
                                i.left_alone()
                            );
                            None
                        }
                        None => {
                            self.note = format!("{} isn't installed.", r.entry.title);
                            None
                        }
                    };
                }
            }
            KeyCode::Char('p') => {
                if let (Some(r), Some(w)) = (self.current().cloned(), self.world.as_ref()) {
                    let done = if r.pinned.is_some() {
                        apps::unpin_app(&r).map(|()| match r.available() {
                            Some((_, v)) => {
                                format!("{} updates again: {} is ready.", r.entry.title, v.label())
                            }
                            None => format!("{} updates again.", r.entry.title),
                        })
                    } else {
                        apps::pin_app(w, &r, None, &|_| {}).map(|v| {
                            format!(
                                "{} stays at {} until you press p again.",
                                r.entry.title,
                                v.label()
                            )
                        })
                    };
                    self.note = done.unwrap_or_else(|e| format!("{}: {e}.", r.entry.title));
                    self.refresh();
                }
            }
            KeyCode::Char('c') => {
                if let Some(r) = self.current() {
                    let at = if r.own_channel {
                        Channel::ALL
                            .iter()
                            .position(|c| *c == r.channel)
                            .unwrap_or(0)
                    } else {
                        3
                    };
                    self.dialog = Some(Dialog::Channel(r.entry.id.clone(), at));
                }
            }
            _ => {}
        }
        true
    }

    fn dialog_key(&mut self, d: Dialog, code: KeyCode) {
        match d {
            Dialog::Help => self.dialog = None,
            Dialog::Menu(at) => match code {
                KeyCode::Up | KeyCode::Char('k') => {
                    self.dialog = Some(Dialog::Menu(at.saturating_sub(1)))
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    self.dialog = Some(Dialog::Menu((at + 1).min(MENU.len() - 1)))
                }
                KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('m') => self.dialog = None,
                KeyCode::Enter => {
                    self.dialog = None;
                    self.key(MENU[at].1, KeyModifiers::NONE);
                }
                k if MENU.iter().any(|(_, m)| *m == k) => {
                    self.dialog = None;
                    self.key(k, KeyModifiers::NONE);
                }
                _ => {}
            },
            Dialog::Remove(id) => match code {
                KeyCode::Char('r') | KeyCode::Char('y') => {
                    self.dialog = None;
                    if let Some(r) = self.rows().into_iter().find(|r| r.entry.id == id).cloned() {
                        self.note = match apps::remove(&r) {
                            Ok(()) => format!(
                                "Removed {}. Its settings and documents are still there.",
                                r.entry.title
                            ),
                            Err(e) => format!("{}: {e}", r.entry.title),
                        };
                        self.refresh();
                    }
                }
                KeyCode::Esc | KeyCode::Char('k') | KeyCode::Char('n') | KeyCode::Char('q') => {
                    self.dialog = None
                }
                _ => {}
            },
            Dialog::Channel(id, at) => match code {
                KeyCode::Up | KeyCode::Char('k') => {
                    self.dialog = Some(Dialog::Channel(id, at.saturating_sub(1)))
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    self.dialog = Some(Dialog::Channel(id, (at + 1).min(3)))
                }
                KeyCode::Esc | KeyCode::Char('q') => self.dialog = None,
                KeyCode::Enter => {
                    self.dialog = None;
                    let pick = Channel::ALL.get(at).copied();
                    let Some(r) = self.rows().into_iter().find(|r| r.entry.id == id).cloned()
                    else {
                        return;
                    };
                    if let Err(e) = channel::set_own(&id, pick) {
                        self.note = e;
                        return;
                    }
                    let Some(w) = self.world.take() else { return };
                    // The same releases, read again with the new channel.
                    let w = World::from(w.releases, w.offline, self.held);
                    let now = w.rows.iter().find(|x| x.entry.id == id).cloned();
                    self.world = Some(w);
                    let name = now.as_ref().map(|n| n.channel.name()).unwrap_or("");
                    self.note = match pick {
                        Some(_) => format!("{} follows {name} now.", r.entry.title),
                        None => format!(
                            "{} follows Rivet Manager's channel ({name}) again.",
                            r.entry.title
                        ),
                    };
                    // Installed: move it to what the channel offers now.
                    if let Some(n) = now.filter(|n| n.installed.is_some() && n.update().is_some()) {
                        self.start(&n);
                    }
                }
                _ => {}
            },
        }
    }

    fn take(&mut self, m: Msg) {
        match m {
            Msg::World(w) => {
                if self.checking {
                    self.checking = false;
                    self.note = match &w.offline {
                        Some(e) => format!("{e}. These are the releases from the last check."),
                        None => match rivet_install::state::updates(&w.rows).len() {
                            0 => "Every app is up to date.".into(),
                            1 => "1 update.".into(),
                            n => format!("{n} updates."),
                        },
                    };
                } else if let Some(e) = &w.offline
                    && self.world.is_none()
                {
                    self.note = format!("{e}. These are the releases from the last check.");
                } else if self.world.is_none()
                    && let Some(n) = rivet_install::feed::update_note()
                {
                    self.note = format!("{n}: press u on rivetctl.");
                }
                let first = w
                    .rows
                    .first()
                    .map(|_| apps::ordered(&w.rows)[0].entry.id.clone());
                self.world = Some(w);
                if self.current().is_none() {
                    self.selected = first;
                }
            }
            Msg::Finished(id, out) => {
                self.jobs.remove(&id);
                self.note = out.unwrap_or_else(|e| e);
                self.refresh();
            }
            Msg::Built(i, out) => {
                let Some(b) = self.building.as_mut() else {
                    return;
                };
                let title = b.queue.get(i).map(|q| q.1.clone()).unwrap_or_default();
                match out {
                    Ok((v, commit)) => {
                        b.built.push((title, v));
                        if b.built.len() < b.queue.len() {
                            return;
                        }
                        let short = commit.get(..7).unwrap_or(&commit);
                        self.note = match b.built.as_slice() {
                            [(t, v)] => format!(
                                "Built and installed {t} {v} from {} ({short}).",
                                b.reference
                            ),
                            all => format!(
                                "Built and installed {} apps from {} ({short}).",
                                all.len(),
                                b.reference
                            ),
                        };
                        self.building = None;
                        self.marked.clear();
                        self.refresh();
                    }
                    Err(_) if b.cancel.asked() => {
                        self.note = format!(
                            "Stopped building {title}. What was installed before is still there."
                        );
                        self.building = None;
                        self.refresh();
                    }
                    Err(e) => {
                        let log = b.progress.lock().map(|p| p.log.clone()).unwrap_or_default();
                        let missing = rivet_install::doctor::build_missing(
                            &log,
                            rivet_install::doctor::Manager::here(),
                        )
                        .or_else(|| {
                            e.starts_with("building from source needs")
                                .then(|| e.clone())
                        });
                        // The error is on screen above it, not "above" in a terminal.
                        let mut said = e.replace("; the lines above say why", "");
                        if let Some(c) = said.get_mut(..1) {
                            c.make_ascii_uppercase();
                        }
                        let rest: Vec<&str> =
                            b.queue.iter().skip(i + 1).map(|q| q.1.as_str()).collect();
                        if !rest.is_empty() {
                            said = format!("{said}. Not built: {}", rest.join(", "));
                        }
                        b.failed = Some(Failed {
                            title,
                            said: format!("{said}."),
                            error: error_lines(&log),
                            missing,
                        });
                        b.back = 0;
                        self.refresh();
                    }
                }
            }
        }
    }
}

fn dim() -> Style {
    Style::new().fg(Color::DarkGray)
}

fn accent() -> Style {
    Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD)
}

fn centered(area: Rect, w: u16, h: u16) -> Rect {
    let w = w.min(area.width);
    let h = h.min(area.height);
    Rect {
        x: area.x + (area.width - w) / 2,
        y: area.y + (area.height - h) / 2,
        width: w,
        height: h,
    }
}

fn draw_build(f: &mut Frame, ui: &Ui, b: &Building) {
    let p = b.progress.lock();
    let Ok(p) = p else { return };
    let [top, step, rest, keys] = Layout::vertical([
        Constraint::Length(2),
        Constraint::Length(2),
        Constraint::Min(4),
        Constraint::Length(1),
    ])
    .areas(f.area());
    let title = b.queue.get(p.at).map(|q| q.1.as_str()).unwrap_or("");
    let mut head = vec![
        Span::styled(" rivetctl ", accent()),
        Span::raw(" Build from Source   "),
        Span::styled(title.to_string(), Style::new().add_modifier(Modifier::BOLD)),
    ];
    if b.queue.len() > 1 {
        head.push(Span::raw(format!("  {} of {}", p.at + 1, b.queue.len())));
    }
    head.push(Span::styled(format!("   from {}", b.reference), dim()));
    if b.failed.is_none()
        && let Some(t) = p.since
    {
        head.push(Span::raw(format!("   {}", clock(t.elapsed()))));
    }
    f.render_widget(Paragraph::new(Line::from(head)), top);

    let log_area = if let Some(fail) = &b.failed {
        let [s, e, l] = Layout::vertical([
            Constraint::Length(0),
            Constraint::Length(fail.error.len() as u16 + 3 + u16::from(fail.missing.is_some())),
            Constraint::Min(3),
        ])
        .areas(rest);
        let _ = s;
        let _ = step;
        let red = Style::new().fg(Color::Red);
        let mut body: Vec<Line> = fail
            .error
            .iter()
            .map(|l| Line::styled(format!(" {l}"), red))
            .collect();
        body.push(Line::styled(format!(" {}", fail.said), dim()));
        if let Some(m) = &fail.missing {
            body.push(Line::styled(
                format!(" {m}"),
                Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD),
            ));
        }
        f.render_widget(
            Paragraph::new(body).block(Block::bordered().border_style(red).title(Span::styled(
                format!(" {} didn't build ", fail.title),
                red.add_modifier(Modifier::BOLD),
            ))),
            e,
        );
        f.render_widget(
            Paragraph::new(Line::styled(
                format!(
                    " Whole log: {}",
                    tilde(&build::log_path(&b.queue[p.at.min(b.queue.len() - 1)].0))
                ),
                dim(),
            )),
            step,
        );
        l
    } else {
        let [text, bar] =
            Layout::vertical([Constraint::Length(1), Constraint::Length(1)]).areas(step);
        let doing = if b.cancel.asked() {
            "Stopping the build".to_string()
        } else {
            p.step.clone()
        };
        f.render_widget(
            Paragraph::new(Line::from(vec![Span::styled(
                format!(" {doing}…"),
                accent(),
            )])),
            text,
        );
        let (ratio, label) = match p.count {
            Some((n, of)) if of > 0 => {
                (f64::from(n) / f64::from(of), format!("{n} of {of} crates"))
            }
            _ => (0.0, String::new()),
        };
        f.render_widget(
            Gauge::default()
                .ratio(ratio.clamp(0.0, 1.0))
                .label(label)
                .gauge_style(Style::new().fg(Color::Cyan).bg(Color::Black)),
            bar,
        );
        rest
    };

    let h = log_area.height.saturating_sub(2) as usize;
    let end = p.log.len().saturating_sub(b.back.min(p.log.len()));
    let start = end.saturating_sub(h);
    let shown: Vec<Line> = p.log[start..end]
        .iter()
        .map(|l| {
            let t = l.trim_start();
            if t.starts_with("error") {
                Line::styled(l.clone(), Style::new().fg(Color::Red))
            } else if t.starts_with("warning") {
                Line::styled(l.clone(), Style::new().fg(Color::Yellow))
            } else {
                Line::from(l.clone())
            }
        })
        .collect();
    let where_ = if b.back > 0 {
        format!(" Log, {} lines up ", b.back)
    } else {
        " Log ".to_string()
    };
    f.render_widget(
        Paragraph::new(shown).block(Block::bordered().border_style(dim()).title(where_)),
        log_area,
    );

    let mut ks: Vec<Span> = Vec::new();
    let hints: &[(&str, &str)] = if b.failed.is_some() {
        &[
            ("l", "Open Log"),
            ("Up, Down", "Scroll"),
            ("Enter", "Back to the List"),
        ]
    } else {
        &[
            ("Esc", "Stop Building"),
            ("Up, Down", "Scroll"),
            ("End", "Follow"),
        ]
    };
    for (k, what) in hints {
        ks.push(Span::styled(format!(" {k} "), accent()));
        ks.push(Span::raw(format!("{what}  ")));
    }
    if b.failed.is_none() && b.cancel.asked() {
        ks = vec![Span::styled(format!(" {}", ui.note), dim())];
    }
    f.render_widget(Paragraph::new(Line::from(ks)), keys);
}

fn draw(f: &mut Frame, ui: &Ui) {
    if let Some(b) = &ui.building {
        draw_build(f, ui, b);
        return;
    }
    let [top, list, detail, keys] = Layout::vertical([
        Constraint::Length(2),
        Constraint::Min(4),
        Constraint::Length(4),
        Constraint::Length(1),
    ])
    .areas(f.area());
    let Some(w) = &ui.world else {
        f.render_widget(Paragraph::new("Reading the releases…").style(dim()), list);
        return;
    };
    let ups = rivet_install::state::updates(&w.rows).len();
    let mut head = vec![
        Span::styled(" rivetctl ", accent()),
        Span::raw(format!(
            " Rivetsoft's apps   Channel: {}",
            channel::default().name()
        )),
    ];
    if ups > 0 {
        head.push(Span::styled(
            format!("   {ups} update{}", if ups == 1 { "" } else { "s" }),
            Style::new().fg(Color::Yellow),
        ));
    }
    if ui.held {
        head.push(Span::styled("   Held apps shown", dim()));
    }
    if !ui.marked.is_empty() {
        head.push(Span::styled(
            format!("   {} marked, b builds them", ui.marked.len()),
            accent(),
        ));
    }
    f.render_widget(Paragraph::new(Line::from(head)), top);

    let mut lines = Vec::new();
    let mut select = None;
    let mut group = "";
    for r in apps::ordered(&w.rows) {
        let cat = apps::category(&r.entry);
        if cat != group {
            group = cat;
            lines.push(
                TableRow::new(vec![Cell::from(Line::from(Span::styled(
                    cat,
                    Style::new().add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
                )))])
                .top_margin(u16::from(!lines.is_empty())),
            );
        }
        if ui.selected.as_ref() == Some(&r.entry.id) {
            select = Some(lines.len());
        }
        let [s, a, e] = w.offered(&r.entry);
        let have = match &r.installed {
            Some(i) if i.ours => Span::styled(
                apps::short(i.version.as_ref()),
                Style::new().fg(Color::Green),
            ),
            Some(i) => Span::styled(
                format!("{} elsewhere", apps::short(i.version.as_ref())),
                dim(),
            ),
            None => Span::styled("-", dim()),
        };
        let offer = |v: Option<&rivet_install::releases::Version>, c: Channel| {
            let style = if c == r.channel {
                Style::new().add_modifier(Modifier::BOLD)
            } else {
                dim()
            };
            Span::styled(apps::short(v), style)
        };
        let status = if let Some(p) = ui.jobs.get(&r.entry.id) {
            let pct = p.lock().map(|s| (s.fraction() * 100.0) as u32).unwrap_or(0);
            Span::styled(format!("{pct}%"), accent())
        } else if r.interrupted.is_some() && r.update().is_some() {
            Span::styled("Reinstall", Style::new().fg(Color::Yellow))
        } else if let Some((_, v)) = r.update() {
            Span::styled(
                format!("Update to {}", v.short()),
                Style::new().fg(Color::Yellow),
            )
        } else if let (Some(_), Some((_, v))) = (&r.pinned, r.available()) {
            Span::styled(format!("Kept, {} waits", v.short()), dim())
        } else if r.pinned.is_some() {
            Span::styled("Kept", dim())
        } else if r.entry.held {
            Span::styled("Held", dim())
        } else {
            Span::raw("")
        };
        let mut name = if ui.marked.contains(&r.entry.id) {
            vec![
                Span::styled("✓ ", accent()),
                Span::styled(
                    r.entry.title.clone(),
                    Style::new().add_modifier(Modifier::BOLD),
                ),
            ]
        } else {
            vec![Span::raw(format!("  {}", r.entry.title))]
        };
        if r.own_channel {
            name.push(Span::styled("  (per-app channel)", dim()));
        }
        lines.push(TableRow::new(vec![
            Cell::from(Line::from(name)),
            Cell::from(have),
            Cell::from(offer(s.as_ref(), Channel::Stable)),
            Cell::from(offer(a.as_ref(), Channel::Pre)),
            Cell::from(offer(e.as_ref(), Channel::Edge)),
            Cell::from(status),
        ]));
    }
    let widths = [
        Constraint::Min(28),
        Constraint::Length(16),
        Constraint::Length(12),
        Constraint::Length(12),
        Constraint::Length(14),
        Constraint::Length(22),
    ];
    let header = TableRow::new(["App", "Installed", "Stable", "Alpha", "Edge", ""]).style(dim());
    let table = Table::new(lines, widths)
        .header(header)
        .row_highlight_style(Style::new().bg(Color::Indexed(238)))
        .block(Block::bordered().border_style(dim()));
    let mut state = TableState::default().with_selected(select);
    f.render_stateful_widget(table, list, &mut state);

    if let Some(r) = ui.current() {
        let [text, bar] =
            Layout::vertical([Constraint::Length(3), Constraint::Length(1)]).areas(detail);
        let follows = if r.own_channel {
            format!("Follows {} (per-app channel).", r.channel.name())
        } else {
            format!("Follows {}.", r.channel.name())
        };
        let mut l = vec![
            Line::from(vec![
                Span::styled(
                    format!(" {}", r.entry.title),
                    Style::new().add_modifier(Modifier::BOLD),
                ),
                Span::styled(format!("  {}", r.entry.bin), dim()),
            ]),
            Line::from(format!(" {}", apps::blurb(&r.entry))),
        ];
        let where_ = match &r.installed {
            Some(i) if !i.ours => format!(
                " {follows} Installed {}, so it's updated there.",
                i.origin()
            ),
            _ => match &r.pinned {
                Some(v) => format!(
                    " {follows} Kept at {}: press p to let it update.",
                    v.label()
                ),
                None => format!(" {follows}"),
            },
        };
        l.push(Line::styled(where_, dim()));
        f.render_widget(Paragraph::new(l).wrap(Wrap { trim: false }), text);
        if let Some(p) = ui.jobs.get(&r.entry.id) {
            let s = p.lock().map(|s| s.clone()).unwrap_or(Stage::Installing);
            f.render_widget(
                Gauge::default()
                    .ratio(f64::from(s.fraction()).clamp(0.0, 1.0))
                    .label(s.label())
                    .gauge_style(Style::new().fg(Color::Cyan).bg(Color::Black)),
                bar,
            );
        } else if !ui.note.is_empty() {
            f.render_widget(Paragraph::new(format!(" {}", ui.note)), bar);
        }
    }

    let hint = |k: &'static str, what: &'static str| {
        [
            Span::styled(format!(" {k} "), accent()),
            Span::raw(format!("{what}  ")),
        ]
    };
    let mut ks: Vec<Span> = Vec::new();
    for (k, what) in [
        ("Enter", "Install"),
        ("U", "Update All"),
        ("b", "Build"),
        ("c", "Channel"),
        ("p", "Keep"),
        ("r", "Remove"),
        ("h", "Held"),
        ("m", "Menu"),
        ("?", "Help"),
        ("q", "Quit"),
    ] {
        ks.extend(hint(k, what));
    }
    f.render_widget(Paragraph::new(Line::from(ks)), keys);

    match &ui.dialog {
        Some(Dialog::Remove(id)) => {
            let title = w
                .rows
                .iter()
                .find(|r| &r.entry.id == id)
                .map(|r| r.entry.title.as_str())
                .unwrap_or(id);
            let area = centered(f.area(), 66, 7);
            f.render_widget(Clear, area);
            let body = vec![
                Line::from(""),
                Line::from(" Its program, launcher entry and icons go. Its settings and"),
                Line::from(" documents stay."),
                Line::from(""),
                Line::from(vec![
                    Span::styled(" r ", accent()),
                    Span::raw("Remove   "),
                    Span::styled(" Esc ", accent()),
                    Span::raw("Keep It"),
                ]),
            ];
            f.render_widget(
                Paragraph::new(body).block(Block::bordered().title(format!(" Remove {title}? "))),
                area,
            );
        }
        Some(Dialog::Channel(id, at)) => {
            let Some(r) = w.rows.iter().find(|r| &r.entry.id == id) else {
                return;
            };
            let offered = w.offered(&r.entry);
            let area = centered(f.area(), 70, 10);
            f.render_widget(Clear, area);
            let default = channel::default();
            let mut body = vec![Line::from("")];
            let names = ["Stable", "Alpha", "Edge"];
            for (i, name) in names.iter().enumerate() {
                let v = apps::short(offered[i].as_ref());
                let line = format!("  {name:<10} {v}");
                body.push(if i == *at {
                    Line::styled(line, Style::new().bg(Color::Indexed(238)))
                } else {
                    Line::from(line)
                });
            }
            let follow = format!("  Follow Rivet Manager ({})", default.name());
            body.push(if *at == 3 {
                Line::styled(follow, Style::new().bg(Color::Indexed(238)))
            } else {
                Line::from(follow)
            });
            body.push(Line::from(""));
            body.push(Line::styled(
                " Edge is built from the newest code every night and can break.",
                dim(),
            ));
            body.push(Line::from(vec![
                Span::styled(" Enter ", accent()),
                Span::raw("Switch   "),
                Span::styled(" Esc ", accent()),
                Span::raw("Cancel"),
            ]));
            f.render_widget(
                Paragraph::new(body)
                    .block(Block::bordered().title(format!(" Channel for {} ", r.entry.title))),
                area,
            );
        }
        Some(Dialog::Menu(at)) => {
            let title = ui
                .current()
                .map(|r| r.entry.title.clone())
                .unwrap_or_default();
            let area = centered(f.area(), 40, MENU.len() as u16 + 4);
            f.render_widget(Clear, area);
            let mut body = vec![Line::from("")];
            for (i, (what, k)) in MENU.iter().enumerate() {
                let what = match *k {
                    KeyCode::Char(' ')
                        if ui.selected.as_ref().is_some_and(|s| ui.marked.contains(s)) =>
                    {
                        "Unmark"
                    }
                    KeyCode::Char('b') if !ui.marked.is_empty() => "Build Marked from Source",
                    _ => what,
                };
                let line = format!("  {what:<28}{:>6} ", key_name(*k));
                body.push(if i == *at {
                    Line::styled(line, Style::new().bg(Color::Indexed(238)))
                } else {
                    Line::from(line)
                });
            }
            f.render_widget(
                Paragraph::new(body).block(Block::bordered().title(format!(" {title} "))),
                area,
            );
        }
        Some(Dialog::Help) => {
            let area = centered(f.area(), 64, 20);
            f.render_widget(Clear, area);
            let rows = [
                ("Up, Down", "Pick an app"),
                ("Enter or i", "Install it, or install its update"),
                ("U", "Install every update"),
                ("c", "Choose its channel: stable, alpha or edge"),
                ("p", "Keep it at this version, or let it update again"),
                ("r", "Remove it (its settings and documents stay)"),
                ("b", "Build it from source, or every marked app"),
                ("Space", "Mark it, to build several in a row"),
                ("m", "Menu of what can be done with it"),
                ("R or F5", "Look for new releases"),
                ("h", "Show or hide the apps held back from release"),
                ("q", "Quit"),
            ];
            let mut body = vec![Line::from("")];
            for (k, what) in rows {
                body.push(Line::from(vec![
                    Span::styled(format!("  {k:<12}"), accent()),
                    Span::raw(what),
                ]));
            }
            body.push(Line::from(""));
            body.push(Line::styled(
                "  Rivet Manager sees every change made here.",
                dim(),
            ));
            body.push(Line::styled("  Press any key to close.", dim()));
            f.render_widget(
                Paragraph::new(body).block(Block::bordered().title(" Keys ")),
                area,
            );
        }
        None => {}
    }
}

/// The log in the person's pager, with the list put away while it's open.
fn page(term: &mut DefaultTerminal, path: &std::path::Path) {
    ratatui::restore();
    let pager = std::env::var("PAGER").ok().filter(|p| !p.trim().is_empty());
    let mut cmd = match &pager {
        Some(p) => {
            let mut c = std::process::Command::new("sh");
            c.arg("-c").arg(format!("{p} \"$1\"")).arg("sh").arg(path);
            c
        }
        None => {
            let mut c = std::process::Command::new("less");
            c.arg("+G").arg(path);
            c
        }
    };
    let _ = cmd.status();
    *term = ratatui::init();
}

fn event_loop(term: &mut DefaultTerminal, ui: &mut Ui, rx: &Receiver<Msg>) -> std::io::Result<()> {
    loop {
        while let Ok(m) = rx.try_recv() {
            ui.take(m);
        }
        if let Some(path) = ui.open_log.take() {
            page(term, &path);
        }
        term.draw(|f| draw(f, ui))?;
        if event::poll(Duration::from_millis(120))?
            && let Event::Key(k) = event::read()?
            && k.kind == KeyEventKind::Press
            && !ui.key(k.code, k.modifiers)
        {
            return Ok(());
        }
    }
}

pub fn run(held: bool) -> ExitCode {
    // sudo's prompt would land in the middle of the list: Softcore's login screen step asks in
    // the desktop's password window instead.
    rivet_install::session::ask_in_window();
    // SAFETY: isatty only looks at the descriptors.
    if unsafe { libc::isatty(0) != 1 || libc::isatty(1) != 1 } {
        eprintln!(
            "rivetctl: the full-screen list needs a terminal; see rivetctl --help for the commands"
        );
        return ExitCode::FAILURE;
    }
    let (tx, rx) = channel();
    let mut ui = Ui {
        world: None,
        held,
        selected: std::env::var("RIVETCTL_SELECT").ok(),
        jobs: HashMap::new(),
        dialog: None,
        note: String::new(),
        checking: false,
        quit_asked: false,
        marked: BTreeSet::new(),
        building: None,
        open_log: None,
        tx,
    };
    load(&ui.tx, held, None);
    // Checks: a dialog open, or an app half downloaded, once the list is in.
    if let Ok(Msg::World(w)) = rx.recv_timeout(Duration::from_secs(30)) {
        ui.take(Msg::World(w));
    }
    if let Ok(id) = std::env::var("RIVETCTL_JOB") {
        ui.jobs.insert(
            id,
            Arc::new(Mutex::new(Stage::Downloading {
                got: 4_200_000,
                total: 9_800_000,
            })),
        );
    }
    let id = ui.selected.clone().unwrap_or_default();
    ui.dialog = match std::env::var("RIVETCTL_DIALOG").as_deref() {
        Ok("remove") => Some(Dialog::Remove(id)),
        Ok("channel") => Some(Dialog::Channel(id, 2)),
        Ok("menu") => Some(Dialog::Menu(1)),
        Ok("help") => Some(Dialog::Help),
        _ => None,
    };
    let mut term = ratatui::init();
    let out = event_loop(&mut term, &mut ui, &rx);
    ratatui::restore();
    // The same for an app being installed that builds from source.
    let compiling: Vec<&String> = ui.jobs.iter().filter(|(_, j)| j.lock().is_ok_and(|s| matches!(*s, Stage::Building { .. } | Stage::Waiting))).map(|(id, _)| id).collect();
    if !compiling.is_empty() {
        apps::stop().cancel();
        eprintln!("rivetctl: stopping the build and putting back what was installed…");
        let mut left = compiling.len();
        while left > 0 && let Ok(m) = rx.recv_timeout(Duration::from_secs(60)) {
            if matches!(&m, Msg::Finished(id, _) if compiling.contains(&id)) {
                left -= 1;
            }
        }
    }
    // Quit in the middle of a build: stop it, and wait for what was installed to be put back.
    if let Some(b) = &ui.building
        && b.failed.is_none()
    {
        b.cancel.cancel();
        eprintln!("rivetctl: stopping the build and putting back what was installed…");
        while let Ok(m) = rx.recv_timeout(Duration::from_secs(60)) {
            if matches!(m, Msg::Built(..)) {
                break;
            }
        }
    }
    match out {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rivetctl: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    fn ui() -> Ui {
        let list = rivet_install::releases::parse(include_str!(
            "../../rivet-manager/data/demo-releases.json"
        ))
        .unwrap();
        let (tx, _rx) = channel();
        let mut u = Ui {
            world: None,
            held: false,
            selected: None,
            jobs: HashMap::new(),
            dialog: None,
            note: String::new(),
            checking: false,
            quit_asked: false,
            marked: BTreeSet::new(),
            building: None,
            open_log: None,
            tx,
        };
        let mut w = World::from(list, None, false);
        // Not what this computer happens to have.
        for r in &mut w.rows {
            r.installed = None;
        }
        u.take(Msg::World(w));
        u
    }

    fn screen(u: &Ui) -> String {
        let mut t = Terminal::new(TestBackend::new(110, 40)).unwrap();
        t.draw(|f| draw(f, u)).unwrap();
        let buf = t.backend().buffer().clone();
        (0..buf.area.height)
            .map(|y| {
                (0..buf.area.width)
                    .map(|x| buf[(x, y)].symbol().to_string())
                    .collect::<String>()
                    + "\n"
            })
            .collect()
    }

    #[test]
    fn lists_apps_by_category_and_moves() {
        let mut u = ui();
        let s = screen(&u);
        assert!(
            s.contains("Files and documents") && s.contains("Rivet Files") && s.contains("Stable"),
            "{s}"
        );
        let first = u.selected.clone().unwrap();
        u.key(KeyCode::Down, KeyModifiers::NONE);
        assert_ne!(u.selected.as_ref(), Some(&first));
        u.key(KeyCode::Up, KeyModifiers::NONE);
        assert_eq!(u.selected.as_ref(), Some(&first));
        // Held apps stay out.
        assert!(!s.contains("Rivet Mail"));
    }

    #[test]
    fn dialogs_open_and_close() {
        let mut u = ui();
        u.key(KeyCode::Char('c'), KeyModifiers::NONE);
        assert!(matches!(u.dialog, Some(Dialog::Channel(_, 3))));
        assert!(screen(&u).contains("Follow Rivet Manager"));
        u.key(KeyCode::Esc, KeyModifiers::NONE);
        assert!(u.dialog.is_none());
        u.key(KeyCode::Char('?'), KeyModifiers::NONE);
        assert!(screen(&u).contains("Keys"));
        u.key(KeyCode::Char('x'), KeyModifiers::NONE);
        assert!(u.dialog.is_none());
        // Nothing installed: nothing to remove, and it says so.
        u.key(KeyCode::Char('r'), KeyModifiers::NONE);
        assert!(u.dialog.is_none() && u.note.contains("isn't installed"));
        assert!(!u.key(KeyCode::Char('q'), KeyModifiers::NONE));
    }

    /// A build on screen, as the building thread would have left it.
    fn building(u: &mut Ui, log: &[&str], failed: Option<&str>) {
        let mut p = Progress {
            since: Some(Instant::now()),
            ..Progress::default()
        };
        for l in log {
            p.take(l);
        }
        u.building = Some(Building {
            queue: vec![
                ("fetch".into(), "Rivet Fetch".into()),
                ("snip".into(), "Rivet Snip".into()),
            ],
            reference: "main".into(),
            progress: Arc::new(Mutex::new(p)),
            cancel: build::Cancel::default(),
            back: 0,
            built: Vec::new(),
            failed: None,
        });
        if let Some(e) = failed {
            u.take(Msg::Built(0, Err(e.into())));
        }
    }

    const CARGO: [&str; 5] = [
        "Getting the newest source…",
        "Building Rivet Fetch from main (97fe667)…",
        "   Compiling libc v0.2.191",
        "   Compiling wayland-client v0.31.11",
        "    Building [=========>             ] 41/112: wayland-client, libc(build)",
    ];

    #[test]
    fn follows_cargo() {
        let mut p = Progress::default();
        for l in CARGO {
            p.take(l);
        }
        assert_eq!(p.step, "Compiling wayland-client");
        assert_eq!(p.count, Some((41, 112)));
        // The progress line moves the gauge and stays out of the log.
        assert_eq!(p.log.len(), 4);
        p.take("    Finished `release` profile [optimized] target(s) in 1m 02s");
        assert_eq!(p.step, "Installing");
        assert_eq!(clock(Duration::from_secs(125)), "2:05");
        assert_eq!(clock(Duration::from_secs(3725)), "1:02:05");
    }

    #[test]
    fn error_lines_are_cargos_first_error() {
        let log: Vec<String> = [
            "   Compiling a v1",
            "warning: unused",
            "error[E0308]: mismatched types",
            " --> src/main.rs:3:5",
            "error: could not compile `a`",
            "Putting back what was installed before…",
        ]
        .map(String::from)
        .to_vec();
        assert_eq!(error_lines(&log), log[2..5].to_vec());
        let none: Vec<String> = ["one", "two"].map(String::from).to_vec();
        assert_eq!(error_lines(&none), none);
    }

    #[test]
    fn marks_and_builds_from_the_menu() {
        let mut u = ui();
        let first = u.selected.clone().unwrap();
        u.key(KeyCode::Char(' '), KeyModifiers::NONE);
        assert!(u.marked.contains(&first) && u.selected.as_ref() != Some(&first));
        assert!(screen(&u).contains("1 marked, b builds them"));
        u.key(KeyCode::Char('m'), KeyModifiers::NONE);
        assert_eq!(u.dialog, Some(Dialog::Menu(0)));
        let s = screen(&u);
        assert!(
            s.contains("Build Marked from Source") && s.contains("Install or Update"),
            "{s}"
        );
        u.key(KeyCode::Down, KeyModifiers::NONE);
        assert_eq!(u.dialog, Some(Dialog::Menu(1)));
        u.key(KeyCode::Esc, KeyModifiers::NONE);
        assert!(u.dialog.is_none() && u.building.is_none());
    }

    #[test]
    fn shows_a_build_and_stops_it() {
        let mut u = ui();
        building(&mut u, &CARGO, None);
        let s = screen(&u);
        assert!(
            s.contains("Build from Source")
                && s.contains("Rivet Fetch  1 of 2")
                && s.contains("from main"),
            "{s}"
        );
        assert!(
            s.contains("Compiling wayland-client…")
                && s.contains("41 of 112 crates")
                && s.contains("Compiling libc v0.2.191"),
            "{s}"
        );
        u.key(KeyCode::Up, KeyModifiers::NONE);
        assert!(screen(&u).contains("Log, 1 lines up"));
        assert!(u.key(KeyCode::Esc, KeyModifiers::NONE));
        assert!(u.building.as_ref().unwrap().cancel.asked());
        assert!(screen(&u).contains("Stopping the build"));
        u.take(Msg::Built(0, Err(build::cancelled_message())));
        assert!(u.building.is_none() && u.note.starts_with("Stopped building Rivet Fetch."));
    }

    #[test]
    fn shows_a_failed_build() {
        let mut u = ui();
        let mut log = CARGO.to_vec();
        log.extend([
            "error: failed to run custom build command for `smithay-client-toolkit v0.20.0`",
            "  The system library `xkbcommon` required by crate `smithay-client-toolkit` was not found.",
            "Putting back what was installed before…",
        ]);
        building(
            &mut u,
            &log,
            Some(
                "Rivet Fetch didn't build from main (97fe667); the lines above say why. Nothing was left installed",
            ),
        );
        let s = screen(&u);
        assert!(
            s.contains("Rivet Fetch didn't build") && s.contains("The system library `xkbcommon`"),
            "{s}"
        );
        assert!(
            s.contains("Building needs the development files for xkbcommon")
                && s.contains("Whole log: ~/"),
            "{s}"
        );
        assert!(
            s.contains("Nothing was left installed. Not built: Rivet Snip")
                && !s.contains("lines above"),
            "{s}"
        );
        u.key(KeyCode::Char('l'), KeyModifiers::NONE);
        assert_eq!(u.open_log, Some(build::log_path("fetch")));
        u.key(KeyCode::Enter, KeyModifiers::NONE);
        assert!(u.building.is_none());
    }

    #[test]
    fn several_built_in_a_row() {
        let mut u = ui();
        building(&mut u, &CARGO, None);
        u.take(Msg::Built(0, Ok(("0.1.0".into(), "97fe667f2".into()))));
        assert!(u.building.is_some());
        u.take(Msg::Built(1, Ok(("0.2.0".into(), "97fe667f2".into()))));
        assert!(u.building.is_none());
        assert_eq!(u.note, "Built and installed 2 apps from main (97fe667).");
    }

    /// Text dumps of the build screens, for looking at: `RIVETCTL_RENDERS=DIR cargo test -p
    /// rivetctl renders -- --ignored`.
    #[test]
    #[ignore]
    fn renders() {
        let dir = std::path::PathBuf::from(std::env::var("RIVETCTL_RENDERS").unwrap());
        std::fs::create_dir_all(&dir).unwrap();
        let mut u = ui();
        u.key(KeyCode::Char(' '), KeyModifiers::NONE);
        u.key(KeyCode::Char('m'), KeyModifiers::NONE);
        std::fs::write(dir.join("menu.txt"), screen(&u)).unwrap();
        u.dialog = None;
        building(&mut u, &CARGO, None);
        std::fs::write(dir.join("building.txt"), screen(&u)).unwrap();
        let mut log = CARGO.to_vec();
        log.extend(["error: failed to run custom build command for `smithay-client-toolkit v0.20.0`", "  The system library `xkbcommon` required by crate `smithay-client-toolkit` was not found."]);
        building(
            &mut u,
            &log,
            Some("Rivet Fetch didn't build from main (97fe667); the lines above say why"),
        );
        std::fs::write(dir.join("failed.txt"), screen(&u)).unwrap();
    }
}
