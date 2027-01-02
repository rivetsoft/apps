//! The full-screen monitor: Processes (a list or a tree to sort and find in, and to end, pause
//! and reprioritize from), Resources (graphs of the processor and each core, memory and swap,
//! disks, the network and graphics) and File Systems. rivet-meter reads on a thread of its own;
//! the screen is drawn again when a reading arrives or a key or the mouse changes something.
//!
//! Colors are rivet-tui's, and none at all when NO_COLOR is set: the chosen row is then shown
//! reversed and the keys in bold, so nothing is told by color alone.
//!
//! Checks set the scene with `GAUGECTL_SAMPLE=1` (made-up readings), `GAUGECTL_PAGE=resources` or
//! `file-systems`, `GAUGECTL_SELECT=NAME`, `GAUGECTL_FIND=TEXT`, `GAUGECTL_TREE=1`, `GAUGECTL_EVERYONE=1` and
//! `GAUGECTL_DIALOG=end, force, tree, pause, priority, menu or help`.

use std::cell::RefCell;
use std::cmp::Ordering;
use std::io;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use ratatui::crossterm::event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::SetTitle;
use ratatui::layout::{Constraint, Layout, Position, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Cell, Clear, Padding, Paragraph, Row as TableRow, Sparkline, Table, TableState, Wrap};
use ratatui::{DefaultTerminal, Frame};
use rivet_meter::{History, Reading, SensorKind, Signal, State, Task, Want, Watch};

/// How many readings a graph keeps: enough to fill a wide terminal.
const KEEP: usize = 300;

/// The styles, in rivet-tui's colors or in none.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub color: bool,
}

impl Look {
    /// Colors, unless NO_COLOR is set to anything (no-color.org).
    pub fn from_env() -> Look {
        Look { color: std::env::var_os("NO_COLOR").is_none_or(|v| v.is_empty()) }
    }

    fn fg(self, c: Color) -> Style {
        if self.color { Style::new().fg(c) } else { Style::new() }
    }

    fn dim(self) -> Style {
        if self.color { Style::new().fg(Color::DarkGray) } else { Style::new().add_modifier(Modifier::DIM) }
    }

    fn accent(self) -> Style {
        self.fg(Color::Cyan).add_modifier(Modifier::BOLD)
    }

    fn warn(self) -> Style {
        if self.color { Style::new().fg(Color::Yellow) } else { Style::new().add_modifier(Modifier::BOLD) }
    }

    /// The chosen row.
    fn picked(self) -> Style {
        if self.color { Style::new().bg(Color::Indexed(238)) } else { Style::new().add_modifier(Modifier::REVERSED) }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Processes,
    Resources,
    FileSystems,
}

impl Page {
    const ALL: [Page; 3] = [Page::Processes, Page::Resources, Page::FileSystems];

    fn name(self) -> &'static str {
        match self {
            Page::Processes => "Processes",
            Page::Resources => "Resources",
            Page::FileSystems => "File Systems",
        }
    }
}

/// What the processes are sorted by: a column of the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sort {
    Name,
    Pid,
    User,
    Cpu,
    Memory,
    Disk,
}

impl Sort {
    fn name(self) -> &'static str {
        match self {
            Sort::Name => "Name",
            Sort::Pid => "PID",
            Sort::User => "User",
            Sort::Cpu => "CPU",
            Sort::Memory => "Memory",
            Sort::Disk => "Disk",
        }
    }

    /// Numbers start with the largest, names with A.
    fn largest_first(self) -> bool {
        matches!(self, Sort::Cpu | Sort::Memory | Sort::Disk)
    }

    fn width(self) -> Constraint {
        match self {
            Sort::Name => Constraint::Min(20),
            Sort::Pid => Constraint::Length(7),
            Sort::User => Constraint::Length(10),
            Sort::Cpu => Constraint::Length(7),
            Sort::Memory => Constraint::Length(9),
            Sort::Disk => Constraint::Length(11),
        }
    }
}

/// Something asked about before it's done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ask {
    End,
    Kill,
    Tree,
    Pause,
}

impl Ask {
    fn key(self) -> char {
        match self {
            Ask::End => 'e',
            Ask::Kill => 'f',
            Ask::Tree => 'E',
            Ask::Pause => 'p',
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Dialog {
    /// What to do, to which process (its pid and name), and how many processes are under it.
    Ask(Ask, u32, String, usize),
    /// The process, its niceness now, and the level the cursor is on.
    Priority(u32, String, i32, usize),
    /// The choice the cursor is on.
    Menu(usize),
    Help,
}

/// What the menu offers, with the key that does the same.
const MENU: [(&str, char); 5] = [("End Process", 'e'), ("Force Quit", 'f'), ("End Process Tree", 'E'), ("Pause", 'p'), ("Priority", 'n')];

/// The priorities offered, with the niceness each one is.
const LEVELS: [(&str, i32); 5] = [("Very High", -10), ("High", -5), ("Normal", 0), ("Low", 5), ("Very Low", 10)];

/// What a click lands on, noted as the screen is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Hit {
    /// The same as pressing this key.
    Key(KeyCode),
    Page(Page),
    Sort(Sort),
    /// A process, by its place in the list.
    Row(usize),
    /// A line of the menu or of the priorities.
    Choice(usize),
    /// Inside a dialog, on nothing.
    Nothing,
    /// Outside a dialog, which closes it.
    Close,
}

/// The last readings of each number Resources graphs.
pub struct Graphs {
    pub cpu: History,
    cores: Vec<History>,
    pub memory: History,
    pub swap: History,
    pub disk_in: History,
    pub disk_out: History,
    pub net_in: History,
    pub net_out: History,
    pub gpu: History,
}

impl Graphs {
    fn new() -> Graphs {
        let h = || History::new(KEEP);
        Graphs { cpu: h(), cores: Vec::new(), memory: h(), swap: h(), disk_in: h(), disk_out: h(), net_in: h(), net_out: h(), gpu: h() }
    }

    /// A graph for each of `n` cores.
    pub fn cores(&mut self, n: usize) -> &mut Vec<History> {
        self.cores.resize_with(n, || History::new(KEEP));
        &mut self.cores
    }

    fn take(&mut self, r: &Reading) {
        self.cpu.push(r.cpu);
        for (h, v) in self.cores(r.cores.len()).iter_mut().zip(&r.cores) {
            h.push(*v);
        }
        if let Some(m) = r.memory {
            self.memory.push(share(m.total.saturating_sub(m.available), m.total));
            self.swap.push(share(m.swap_total.saturating_sub(m.swap_free), m.swap_total));
        }
        self.disk_in.push(r.disk.inward as f32);
        self.disk_out.push(r.disk.outward as f32);
        self.net_in.push(r.net.inward as f32);
        self.net_out.push(r.net.outward as f32);
        if let Some(b) = r.gpus.first().and_then(|g| g.busy) {
            self.gpu.push(b);
        }
    }
}

/// `part` of `whole`, from 0 to 100.
fn share(part: u64, whole: u64) -> f32 {
    if whole == 0 { 0.0 } else { (part as f64 / whole as f64 * 100.0) as f32 }
}

/// A size as people write it: "9.4 GB", "16 GB", "742 MB".
fn size(bytes: u64) -> String {
    let (v, unit) = match bytes {
        0..1_000 => return format!("{bytes} B"),
        1_000..1_000_000 => (bytes as f64 / 1e3, "kB"),
        1_000_000..1_000_000_000 => (bytes as f64 / 1e6, "MB"),
        1_000_000_000..1_000_000_000_000 => (bytes as f64 / 1e9, "GB"),
        _ => (bytes as f64 / 1e12, "TB"),
    };
    if v < 9.95 && (v * 10.0).round() % 10.0 != 0.0 { format!("{v:.1} {unit}") } else { format!("{v:.0} {unit}") }
}

fn rate(bytes: u64) -> String {
    format!("{}/s", size(bytes))
}

fn up_for(secs: u64) -> String {
    let (d, h, m) = (secs / 86_400, secs / 3600 % 24, secs / 60 % 60);
    if d > 0 {
        format!("Up for {d} d {h} h")
    } else if h > 0 {
        format!("Up for {h} h {m} min")
    } else {
        format!("Up for {m} min")
    }
}

fn state_name(s: State) -> &'static str {
    match s {
        State::Running => "Running",
        State::Sleeping => "Sleeping",
        State::Waiting => "Waiting for a disk",
        State::Stopped => "Paused",
        State::Zombie => "Ended, not yet cleared away",
        State::Idle => "Idle",
    }
}

/// Why something couldn't be done to a process, in a sentence or two.
fn problem(name: &str, e: &io::Error, raising: bool) -> String {
    match e.raw_os_error() {
        Some(libc::ESRCH) => format!("Couldn't reach {name}. It has already ended."),
        Some(libc::EACCES) if raising => format!("Couldn't raise {name}'s priority. Raising a priority takes an administrator."),
        Some(libc::EPERM | libc::EACCES) => format!("Couldn't reach {name}. It belongs to another user."),
        _ if e.kind() == io::ErrorKind::InvalidInput => format!("{name} is left alone. The system needs it running."),
        _ => format!("Couldn't reach {name}: {e}."),
    }
}

pub struct App {
    look: Look,
    page: Page,
    /// Whether processes come with their owner, processor share, memory and disk traffic, and
    /// the disks and network are read: Linux. Elsewhere those columns and graphs are left out.
    full: bool,
    reading: Option<Arc<Reading>>,
    graphs: Graphs,
    /// The processes shown, in order, each with its depth in the tree.
    rows: Vec<(Task, usize)>,
    sort: Sort,
    /// Sorted from the largest, or from Z.
    reversed: bool,
    tree: bool,
    everyone: bool,
    find: String,
    /// Keys go to Find.
    typing: bool,
    /// The process chosen, by pid.
    picked: Option<u32>,
    dialog: Option<Dialog>,
    /// The last thing that happened, for the line under the list.
    note: String,
    uid: u32,
    table: RefCell<TableState>,
    hits: RefCell<Vec<(Rect, Hit)>>,
    /// Read again now: something was done to a process.
    refresh: bool,
}

impl App {
    pub fn new(look: Look) -> App {
        let full = cfg!(target_os = "linux");
        App {
            look,
            page: Page::Processes,
            full,
            reading: None,
            graphs: Graphs::new(),
            rows: Vec::new(),
            sort: if full { Sort::Cpu } else { Sort::Name },
            reversed: full,
            tree: false,
            everyone: false,
            find: String::new(),
            typing: false,
            picked: None,
            dialog: None,
            note: String::new(),
            // SAFETY: getuid only gives a number.
            uid: unsafe { libc::getuid() },
            table: RefCell::new(TableState::default()),
            hits: RefCell::new(Vec::new()),
            refresh: false,
        }
    }

    /// What the page showing needs read, as Rivet Gauge asks.
    fn want(&self) -> Want {
        match self.page {
            Page::Processes => Want { tasks: true, ..Want::default() },
            Page::Resources => Want { sensors: true, gpus: true, ..Want::default() },
            Page::FileSystems => Want { disks: true, ..Want::default() },
        }
    }

    fn columns(&self) -> &'static [Sort] {
        if self.full { &[Sort::Name, Sort::Pid, Sort::User, Sort::Cpu, Sort::Memory, Sort::Disk] } else { &[Sort::Name, Sort::Pid] }
    }

    fn take(&mut self, r: Arc<Reading>) {
        self.graphs.take(&r);
        // A page that doesn't ask for the processes keeps the list it had.
        let keep = self.reading.as_ref().filter(|_| r.tasks.is_empty() && self.page != Page::Processes).map(|old| old.tasks.clone());
        self.reading = Some(match keep {
            Some(tasks) => Arc::new(Reading { tasks, ..(*r).clone() }),
            None => r,
        });
        self.rebuild();
    }

    /// The list again, after a reading or a change to what's shown; the chosen process stays
    /// chosen, and when it's gone the one in its place is.
    fn rebuild(&mut self) {
        let q = self.find.trim().to_lowercase();
        let has = |t: &Task| q.is_empty() || t.name.to_lowercase().contains(&q) || t.command.to_lowercase().contains(&q) || t.app.to_lowercase().contains(&q) || t.user.to_lowercase().contains(&q) || t.pid.to_string() == q;
        let mut tasks: Vec<Task> = match &self.reading {
            Some(r) => r.tasks.iter().filter(|t| self.everyone || !self.full || t.uid == self.uid).filter(|t| has(t)).cloned().collect(),
            None => Vec::new(),
        };
        let (sort, reversed) = (self.sort, self.reversed);
        tasks.sort_by(|a, b| {
            let o = match sort {
                Sort::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                Sort::Pid => a.pid.cmp(&b.pid),
                Sort::User => a.user.cmp(&b.user),
                Sort::Cpu => a.cpu.partial_cmp(&b.cpu).unwrap_or(Ordering::Equal),
                Sort::Memory => a.memory.cmp(&b.memory),
                Sort::Disk => (a.io.inward + a.io.outward).cmp(&(b.io.inward + b.io.outward)),
            };
            (if reversed { o.reverse() } else { o }).then(a.pid.cmp(&b.pid))
        });
        self.rows = if self.tree {
            let order = rivet_meter::tree(&tasks);
            let mut slots: Vec<Option<Task>> = tasks.into_iter().map(Some).collect();
            order.into_iter().filter_map(|(i, depth)| slots[i].take().map(|t| (t, depth))).collect()
        } else {
            tasks.into_iter().map(|t| (t, 0)).collect()
        };
        let at = match self.picked.and_then(|p| self.rows.iter().position(|(t, _)| t.pid == p)) {
            Some(i) => Some(i),
            None if self.rows.is_empty() => None,
            None => Some(self.table.borrow().selected().unwrap_or(0).min(self.rows.len() - 1)),
        };
        self.pick(at);
    }

    fn pick(&mut self, at: Option<usize>) {
        self.picked = at.and_then(|i| self.rows.get(i)).map(|(t, _)| t.pid);
        self.table.borrow_mut().select(at);
    }

    fn current(&self) -> Option<&Task> {
        let i = self.table.borrow().selected()?;
        self.rows.get(i).map(|(t, _)| t)
    }

    fn move_by(&mut self, d: isize) {
        if self.rows.is_empty() {
            return;
        }
        let at = self.table.borrow().selected().unwrap_or(0) as isize;
        self.pick(Some((at + d).clamp(0, self.rows.len() as isize - 1) as usize));
    }

    /// Sort by a column; the one already sorted by turns around.
    fn sort_by(&mut self, s: Sort) {
        if self.sort == s {
            self.reversed = !self.reversed;
        } else {
            self.sort = s;
            self.reversed = s.largest_first();
        }
        self.rebuild();
    }

    fn go(&mut self, page: Page) {
        self.page = page;
        self.typing = false;
    }

    /// How many processes are under this one.
    fn under(&self, pid: u32) -> usize {
        let Some(r) = &self.reading else { return 0 };
        let mut all = vec![pid];
        let mut i = 0;
        while i < all.len() {
            let parent = all[i];
            let kids: Vec<u32> = r.tasks.iter().filter(|t| t.ppid == parent && !all.contains(&t.pid)).map(|t| t.pid).collect();
            all.extend(kids);
            i += 1;
        }
        all.len() - 1
    }

    /// One key. False when it's time to go.
    pub fn key(&mut self, code: KeyCode, mods: KeyModifiers) -> bool {
        let ctrl = mods.contains(KeyModifiers::CONTROL);
        if ctrl && code == KeyCode::Char('c') {
            return false;
        }
        if let Some(d) = self.dialog.take() {
            self.dialog_key(d, code);
            return true;
        }
        if self.typing {
            match code {
                KeyCode::Esc => {
                    self.find.clear();
                    self.typing = false;
                    self.rebuild();
                }
                KeyCode::Enter => self.typing = false,
                KeyCode::Backspace => {
                    self.find.pop();
                    self.rebuild();
                }
                KeyCode::Char(c) if !ctrl => {
                    self.find.push(c);
                    self.rebuild();
                }
                KeyCode::Up => self.move_by(-1),
                KeyCode::Down => self.move_by(1),
                KeyCode::PageUp => self.move_by(-10),
                KeyCode::PageDown => self.move_by(10),
                _ => {}
            }
            return true;
        }
        match code {
            KeyCode::Char('q') => return false,
            KeyCode::Esc if self.find.is_empty() => return false,
            KeyCode::Esc => {
                self.find.clear();
                self.rebuild();
            }
            KeyCode::Char('1') => self.go(Page::Processes),
            KeyCode::Char('2') => self.go(Page::Resources),
            KeyCode::Char('3') => self.go(Page::FileSystems),
            KeyCode::Tab | KeyCode::BackTab => {
                let at = Page::ALL.iter().position(|p| *p == self.page).unwrap_or(0);
                let step = if code == KeyCode::Tab { 1 } else { Page::ALL.len() - 1 };
                self.go(Page::ALL[(at + step) % Page::ALL.len()]);
            }
            KeyCode::Char('?') => self.dialog = Some(Dialog::Help),
            KeyCode::Char('R') | KeyCode::F(5) => self.refresh = true,
            _ if self.page == Page::Processes => self.process_key(code, ctrl),
            _ => {}
        }
        true
    }

    fn process_key(&mut self, code: KeyCode, ctrl: bool) {
        match code {
            KeyCode::Up | KeyCode::Char('k') => self.move_by(-1),
            KeyCode::Down | KeyCode::Char('j') => self.move_by(1),
            KeyCode::PageUp => self.move_by(-10),
            KeyCode::PageDown => self.move_by(10),
            KeyCode::Home | KeyCode::Char('g') => self.move_by(-100_000),
            KeyCode::End | KeyCode::Char('G') => self.move_by(100_000),
            KeyCode::Char('/') => self.typing = true,
            KeyCode::Char('f') if ctrl => self.typing = true,
            KeyCode::Char('s') | KeyCode::Right | KeyCode::Left => {
                let cols = self.columns();
                let at = cols.iter().position(|c| *c == self.sort).unwrap_or(0);
                let step = if code == KeyCode::Left { cols.len() - 1 } else { 1 };
                self.sort_by(cols[(at + step) % cols.len()]);
            }
            KeyCode::Char('S') => self.sort_by(self.sort),
            KeyCode::Char('t') => {
                self.tree = !self.tree;
                self.rebuild();
            }
            KeyCode::Char('a') if self.full => {
                self.everyone = !self.everyone;
                self.rebuild();
            }
            KeyCode::Char('e') | KeyCode::Delete => self.ask(Ask::End),
            KeyCode::Char('f') => self.ask(Ask::Kill),
            KeyCode::Char('E') => self.ask(Ask::Tree),
            KeyCode::Char('p') => match self.current().map(|t| (t.pid, t.name.clone(), t.state)) {
                // Letting a paused process go on loses nothing, so it isn't asked about.
                Some((pid, name, State::Stopped)) => {
                    self.note = match rivet_meter::send(pid, Signal::Continue) {
                        Ok(()) => format!("{name} goes on."),
                        Err(e) => problem(&name, &e, false),
                    };
                    self.refresh = true;
                }
                Some(_) => self.ask(Ask::Pause),
                None => {}
            },
            KeyCode::Char('n') => {
                if let Some(t) = self.current() {
                    let at = LEVELS.iter().enumerate().min_by_key(|(_, (_, n))| (n - t.nice).abs()).map(|(i, _)| i).unwrap_or(2);
                    self.dialog = Some(Dialog::Priority(t.pid, t.name.clone(), t.nice, at));
                }
            }
            KeyCode::Char('m') | KeyCode::Enter if self.current().is_some() => self.dialog = Some(Dialog::Menu(0)),
            _ => {}
        }
    }

    fn ask(&mut self, what: Ask) {
        if let Some(t) = self.current() {
            self.dialog = Some(Dialog::Ask(what, t.pid, t.name.clone(), self.under(t.pid)));
        }
    }

    fn dialog_key(&mut self, d: Dialog, code: KeyCode) {
        match d {
            Dialog::Help => {}
            Dialog::Menu(at) => match code {
                KeyCode::Up | KeyCode::Char('k') => self.dialog = Some(Dialog::Menu(at.saturating_sub(1))),
                KeyCode::Down | KeyCode::Char('j') => self.dialog = Some(Dialog::Menu((at + 1).min(MENU.len() - 1))),
                KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('m') => {}
                KeyCode::Enter => self.process_key(KeyCode::Char(MENU[at].1), false),
                KeyCode::Char(c) if MENU.iter().any(|(_, k)| *k == c) => self.process_key(code, false),
                _ => self.dialog = Some(Dialog::Menu(at)),
            },
            Dialog::Ask(what, pid, name, under) => match code {
                KeyCode::Enter | KeyCode::Char('y') => self.act(what, pid, &name),
                KeyCode::Char(c) if c == what.key() => self.act(what, pid, &name),
                KeyCode::Esc | KeyCode::Char('n') | KeyCode::Char('q') => {}
                _ => self.dialog = Some(Dialog::Ask(what, pid, name, under)),
            },
            Dialog::Priority(pid, name, now, at) => match code {
                KeyCode::Up | KeyCode::Char('k') => self.dialog = Some(Dialog::Priority(pid, name, now, at.saturating_sub(1))),
                KeyCode::Down | KeyCode::Char('j') => self.dialog = Some(Dialog::Priority(pid, name, now, (at + 1).min(LEVELS.len() - 1))),
                KeyCode::Esc | KeyCode::Char('q') => {}
                KeyCode::Enter => {
                    let nice = LEVELS[at].1;
                    self.note = match rivet_meter::renice(pid, nice) {
                        Ok(()) => format!("{name}'s priority is {} now.", LEVELS[at].0),
                        Err(e) => problem(&name, &e, nice < now),
                    };
                    self.refresh = true;
                }
                _ => self.dialog = Some(Dialog::Priority(pid, name, now, at)),
            },
        }
    }

    fn act(&mut self, what: Ask, pid: u32, name: &str) {
        let done = match what {
            Ask::End => rivet_meter::send(pid, Signal::End).map(|()| format!("Asked {name} to end.")),
            Ask::Kill => rivet_meter::send(pid, Signal::Kill).map(|()| format!("Force quit {name}.")),
            Ask::Tree => rivet_meter::kill_tree(pid, Signal::End).map(|n| match n {
                0 | 1 => format!("Asked {name} to end."),
                2 => format!("Asked {name} and 1 process under it to end."),
                n => format!("Asked {name} and {} processes under it to end.", n - 1),
            }),
            Ask::Pause => rivet_meter::send(pid, Signal::Stop).map(|()| format!("Paused {name}.")),
        };
        self.note = done.unwrap_or_else(|e| problem(name, &e, false));
        self.refresh = true;
    }

    fn hit(&self, at: Rect, what: Hit) {
        self.hits.borrow_mut().push((at, what));
    }

    /// The mouse: a click does what the key under it does, picks a process, a page or a column
    /// to sort by; the right button opens the menu; the wheel moves through the list. False
    /// when it's time to go.
    pub fn mouse(&mut self, m: MouseEvent) -> bool {
        let step = match m.kind {
            MouseEventKind::ScrollUp => -1,
            MouseEventKind::ScrollDown => 1,
            MouseEventKind::Down(MouseButton::Left | MouseButton::Right) => 0,
            _ => return true,
        };
        if step != 0 {
            match &self.dialog {
                Some(Dialog::Menu(_) | Dialog::Priority(..)) => return self.key(if step < 0 { KeyCode::Up } else { KeyCode::Down }, KeyModifiers::NONE),
                Some(_) => {}
                None if self.page == Page::Processes => self.move_by(step * 3),
                None => {}
            }
            return true;
        }
        let at = Position::new(m.column, m.row);
        let hit = self.hits.borrow().iter().rev().find(|(r, _)| r.contains(at)).map(|(_, h)| *h);
        match hit {
            Some(Hit::Key(k)) => return self.key(k, KeyModifiers::NONE),
            Some(Hit::Page(p)) => self.go(p),
            Some(Hit::Sort(s)) => self.sort_by(s),
            Some(Hit::Row(i)) => {
                self.typing = false;
                self.pick(Some(i));
                if m.kind == MouseEventKind::Down(MouseButton::Right) {
                    self.dialog = Some(Dialog::Menu(0));
                }
            }
            Some(Hit::Choice(i)) => match self.dialog.take() {
                Some(Dialog::Menu(_)) => self.process_key(KeyCode::Char(MENU[i].1), false),
                Some(Dialog::Priority(pid, name, now, _)) => self.dialog = Some(Dialog::Priority(pid, name, now, i)),
                d => self.dialog = d,
            },
            Some(Hit::Close) => self.dialog = None,
            Some(Hit::Nothing) | None => {}
        }
        true
    }
}

fn centered(area: Rect, w: u16, h: u16) -> Rect {
    let (w, h) = (w.min(area.width), h.min(area.height));
    Rect { x: area.x + (area.width - w) / 2, y: area.y + (area.height - h) / 2, width: w, height: h }
}

/// A line of keys and what each does, as rivet-tui's footer has them; a click on one presses it.
fn hints(f: &mut Frame, app: &App, line: Rect, items: &[(&str, &str, Option<KeyCode>)]) {
    let mut spans = Vec::new();
    let mut x = line.x;
    for (k, what, code) in items {
        let (a, b) = (format!(" {k} "), format!("{what}  "));
        let w = (a.chars().count() + what.chars().count()) as u16;
        if let Some(code) = code
            && x.saturating_add(w) <= line.right()
        {
            app.hit(Rect::new(x, line.y, w, 1), Hit::Key(*code));
        }
        x = x.saturating_add((a.chars().count() + b.chars().count()) as u16);
        spans.push(Span::styled(a, app.look.accent()));
        spans.push(Span::raw(b));
    }
    f.render_widget(Paragraph::new(Line::from(spans)), line);
}

/// A graph of the last readings that fit, the newest at the right, against `top`.
fn graph(f: &mut Frame, area: Rect, h: &History, top: f32, style: Style) {
    let w = area.width as usize;
    if w == 0 || area.height == 0 {
        return;
    }
    let all: Vec<f32> = h.values().collect();
    let tail = &all[all.len().saturating_sub(w)..];
    let mut data = vec![0u64; w - tail.len()];
    data.extend(tail.iter().map(|v| (v / top.max(f32::MIN_POSITIVE) * 1000.0).clamp(0.0, 1000.0) as u64));
    f.render_widget(Sparkline::default().data(data).max(1000).style(style), area);
}

/// The largest of the readings a graph `w` wide shows.
fn peak(h: &History, w: u16) -> f32 {
    let n = h.values().len();
    h.values().skip(n.saturating_sub(w as usize)).fold(0.0, f32::max)
}

pub fn draw(f: &mut Frame, app: &App) {
    app.hits.borrow_mut().clear();
    let [top, body, keys] = Layout::vertical([Constraint::Length(2), Constraint::Min(4), Constraint::Length(1)]).areas(f.area());
    draw_top(f, app, top);
    match (&app.reading, app.page) {
        (None, _) => f.render_widget(Paragraph::new(" Reading…").style(app.look.dim()), body),
        (Some(r), Page::Processes) => draw_processes(f, app, r, body),
        (Some(r), Page::Resources) => draw_resources(f, app, r, body),
        (Some(r), Page::FileSystems) => draw_file_systems(f, app, r, body),
    }
    draw_keys(f, app, keys);
    draw_dialog(f, app);
}

fn draw_top(f: &mut Frame, app: &App, area: Rect) {
    let line = Rect { height: 1, ..area };
    let mut spans = vec![Span::styled(" gaugectl ", app.look.accent()), Span::raw(" ")];
    let mut x = line.x + 11;
    for (i, p) in Page::ALL.iter().enumerate() {
        let label = format!(" {} {} ", i + 1, p.name());
        let w = label.chars().count() as u16;
        app.hit(Rect::new(x, line.y, w, 1), Hit::Page(*p));
        x += w + 1;
        let style = if *p == app.page { Style::new().add_modifier(Modifier::BOLD | Modifier::UNDERLINED) } else { app.look.dim() };
        spans.push(Span::styled(label, style));
        spans.push(Span::raw(" "));
    }
    f.render_widget(Paragraph::new(Line::from(spans)), line);
    let Some(r) = &app.reading else { return };
    let mut parts = vec![format!("CPU {:.0}%", r.cpu)];
    if let Some(m) = r.memory {
        parts.push(format!("Memory {:.0}%", share(m.total.saturating_sub(m.available), m.total)));
    }
    if let Some(b) = r.battery {
        parts.push(format!("Battery {}%", b.percent));
    }
    if r.uptime > 0 {
        parts.push(up_for(r.uptime));
    }
    // As many of them as fit beside the pages.
    while !parts.is_empty() {
        let text = format!("{} ", parts.join("   "));
        let w = text.chars().count() as u16;
        if x + w < line.right() {
            f.render_widget(Paragraph::new(text).style(app.look.dim()), Rect::new(line.right() - w, line.y, w, 1));
            break;
        }
        parts.pop();
    }
}

fn draw_keys(f: &mut Frame, app: &App, area: Rect) {
    let k = |c: char| Some(KeyCode::Char(c));
    if app.typing {
        hints(f, app, area, &[("Enter", "Keep", Some(KeyCode::Enter)), ("Esc", "Clear", Some(KeyCode::Esc)), ("Up, Down", "Pick a Process", None)]);
        return;
    }
    let mut items: Vec<(&str, &str, Option<KeyCode>)> = Vec::new();
    if app.page == Page::Processes {
        let paused = app.current().is_some_and(|t| t.state == State::Stopped);
        items.extend([("/", "Find", k('/')), ("s", "Sort", k('s')), ("t", "Tree", k('t'))]);
        if app.full {
            items.push(("a", if app.everyone { "Mine" } else { "Everyone" }, k('a')));
        }
        items.extend([("e", "End", k('e')), ("f", "Force Quit", k('f')), ("p", if paused { "Continue" } else { "Pause" }, k('p')), ("m", "Menu", k('m'))]);
    } else {
        items.push(("Tab", "Next Page", Some(KeyCode::Tab)));
    }
    items.extend([("?", "Help", k('?')), ("q", "Quit", k('q'))]);
    hints(f, app, area, &items);
}

fn draw_processes(f: &mut Frame, app: &App, r: &Reading, area: Rect) {
    let look = app.look;
    let [list, detail] = Layout::vertical([Constraint::Min(3), Constraint::Length(3)]).areas(area);
    let whose = match (app.full, app.everyone) {
        (false, _) => "Processes",
        (true, false) => "Your processes",
        (true, true) => "Every user's processes",
    };
    let mut block = Block::bordered().border_style(look.dim()).title(format!(" {whose} ({}) ", app.rows.len()));
    if app.typing || !app.find.is_empty() {
        let cursor = if app.typing { "▏" } else { "" };
        let style = if app.typing { look.accent() } else { Style::new() };
        block = block.title_top(Line::styled(format!(" Find: {}{cursor} ", app.find), style).right_aligned());
    }
    let inner = block.inner(list);
    if app.rows.is_empty() {
        let none = if app.find.trim().is_empty() { " No processes to show.".to_string() } else { format!(" No process matches “{}”.", app.find.trim()) };
        f.render_widget(Paragraph::new(none).style(look.dim()).block(block), list);
    } else {
        let cols = app.columns();
        let widths: Vec<Constraint> = cols.iter().map(|c| c.width()).collect();
        let right = |c: Sort| !matches!(c, Sort::Name | Sort::User);
        let cell = |text: String, c: Sort| if right(c) { Cell::from(Line::from(text).right_aligned()) } else { Cell::from(text) };
        let header = TableRow::new(cols.iter().map(|c| {
            let pad = if *c == Sort::Name { " " } else { "" };
            let text = if *c == app.sort { format!("{pad}{} {}", c.name(), if app.reversed { "▼" } else { "▲" }) } else { format!("{pad}{}", c.name()) };
            let style = if *c == app.sort { Style::new().add_modifier(Modifier::BOLD) } else { look.dim() };
            let line = Line::styled(text, style);
            Cell::from(if right(*c) { line.right_aligned() } else { line })
        }));
        let lines = app.rows.iter().map(|(t, depth)| {
            let paused = t.state == State::Stopped;
            TableRow::new(cols.iter().map(|c| match c {
                Sort::Name => {
                    let indent = if *depth == 0 { String::new() } else { format!("{}└ ", "  ".repeat(depth - 1)) };
                    let mut name = vec![Span::raw(format!(" {indent}{}", t.name))];
                    if paused {
                        name.push(Span::raw(" · Paused"));
                    }
                    // What it was started with, after the program itself.
                    if let Some((_, args)) = t.command.split_once(' ') {
                        name.push(Span::styled(format!("  {args}"), look.dim()));
                    }
                    Cell::from(Line::from(name))
                }
                Sort::Pid => cell(t.pid.to_string(), *c),
                Sort::User => cell(t.user.clone(), *c),
                Sort::Cpu => cell(format!("{:.1}%", t.cpu), *c),
                Sort::Memory => cell(size(t.memory), *c),
                Sort::Disk => cell(if t.io.inward + t.io.outward == 0 { String::new() } else { rate(t.io.inward + t.io.outward) }, *c),
            }))
            .style(if paused || t.state == State::Zombie { look.dim() } else { Style::new() })
        });
        let table = Table::new(lines, widths.clone()).header(header).row_highlight_style(look.picked()).block(block);
        let mut state = app.table.borrow_mut();
        f.render_stateful_widget(table, list, &mut state);
        // Where a click sorts and where it picks a process.
        let head = Rect { height: 1.min(inner.height), ..inner };
        for (c, at) in cols.iter().zip(Layout::horizontal(widths).spacing(1).split(head).iter()) {
            app.hit(*at, Hit::Sort(*c));
        }
        for (i, y) in (inner.y + 1..inner.bottom()).enumerate() {
            if state.offset() + i < app.rows.len() {
                app.hit(Rect::new(inner.x, y, inner.width, 1), Hit::Row(state.offset() + i));
            }
        }
    }
    let _ = r;
    let mut about = Vec::new();
    if let Some(t) = app.current() {
        about.push(Line::from(vec![Span::styled(format!(" {}", t.name), Style::new().add_modifier(Modifier::BOLD)), Span::styled(format!("  {}", t.command), look.dim())]));
        let mut facts = vec![format!("PID {}, started by {}", t.pid, t.ppid)];
        if app.full {
            facts.push(state_name(t.state).to_string());
            facts.push(if t.threads == 1 { "1 thread".to_string() } else { format!("{} threads", t.threads) });
            facts.push(format!("Niceness {}", t.nice));
            if !t.app.is_empty() {
                facts.push(if t.flatpak { format!("{} (Flatpak)", t.app) } else { t.app.clone() });
            }
        }
        about.push(Line::styled(format!(" {}", facts.join(" · ")), look.dim()));
    } else {
        about.extend([Line::from(""), Line::from("")]);
    }
    about.push(Line::from(format!(" {}", app.note)));
    f.render_widget(Paragraph::new(about), detail);
}

fn draw_resources(f: &mut Frame, app: &App, r: &Reading, area: Rect) {
    let look = app.look;
    let bold = Style::new().add_modifier(Modifier::BOLD);
    let title = |name: &str, value: String, rest: String| Line::from(vec![Span::raw(format!(" {name} ")), Span::styled(value, bold), Span::styled(format!("  {rest} "), look.dim())]);
    let flows = app.full;
    let gpu = r.gpus.first();
    let last = !r.sensors.is_empty() || gpu.is_some();
    // The cores get the rows the other graphs leave, in as many columns as that takes.
    let n = app.graphs.cores.len();
    let fixed = 4 + 4 + if flows { 4 } else { 0 } + if last { 3 } else { 0 };
    let wide = (area.width.saturating_sub(2) / 30).max(1) as usize;
    let core_rows = n.div_ceil(wide).min(area.height.saturating_sub(fixed) as usize) as u16;
    // The temperatures get a second line when there's room for one.
    let spare = u16::from(!r.sensors.is_empty() && area.height > fixed + core_rows);
    let [cpu_at, mem_at, flow_at, last_at] = Layout::vertical([Constraint::Length(4 + core_rows), Constraint::Length(4), Constraint::Length(if flows { 4 } else { 0 }), Constraint::Length(if last { 3 + spare } else { 0 })]).areas(area);

    let cores = match n {
        0 => String::new(),
        1 => "1 core".into(),
        n => format!("{n} cores"),
    };
    let load = if r.load.iter().any(|l| *l > 0.0) { format!("Load: {:.2}, {:.2}, {:.2}", r.load[0], r.load[1], r.load[2]) } else { String::new() };
    let block = Block::bordered().border_style(look.dim()).title(title("Processor", format!("{:.0}%", r.cpu), [cores, load].iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join("  ")));
    let inner = block.inner(cpu_at);
    f.render_widget(block, cpu_at);
    let [whole, grid] = Layout::vertical([Constraint::Length(2), Constraint::Min(0)]).areas(inner);
    graph(f, whole, &app.graphs.cpu, 100.0, look.fg(Color::Cyan));
    if grid.height > 0 && n > 0 {
        let cols = n.div_ceil(grid.height as usize);
        let w = grid.width / cols as u16;
        for (i, h) in app.graphs.cores.iter().enumerate() {
            let (col, row) = ((i / grid.height as usize) as u16, (i % grid.height as usize) as u16);
            let cell = Rect::new(grid.x + col * w, grid.y + row, w.saturating_sub(2), 1);
            let now = r.cores.get(i).copied().or(h.last()).unwrap_or(0.0);
            let mhz = r.mhz.get(i).copied().unwrap_or(0);
            let value = if mhz > 0 && cell.width >= 26 { format!(" {now:>3.0}%  {:.1} GHz", mhz as f32 / 1000.0) } else { format!(" {now:>3.0}%") };
            let (lw, vw) = (3.min(cell.width), (value.chars().count() as u16).min(cell.width.saturating_sub(3)));
            f.render_widget(Paragraph::new(format!("{i:>2}")).style(look.dim()), Rect { width: lw, ..cell });
            graph(f, Rect { x: cell.x + lw, width: cell.width.saturating_sub(lw + vw), ..cell }, h, 100.0, look.fg(Color::Cyan));
            f.render_widget(Paragraph::new(value), Rect { x: cell.right() - vw, width: vw, ..cell });
        }
    }

    match r.memory {
        Some(m) => {
            let swap = m.swap_total > 0;
            let [mem, swp] = Layout::horizontal(if swap { [Constraint::Percentage(50), Constraint::Percentage(50)] } else { [Constraint::Percentage(100), Constraint::Length(0)] }).areas(mem_at);
            let used = m.total.saturating_sub(m.available);
            let block = Block::bordered().border_style(look.dim()).title(title("Memory", format!("{:.0}%", share(used, m.total)), format!("{} of {}", size(used), size(m.total))));
            graph(f, block.inner(mem), &app.graphs.memory, 100.0, look.fg(Color::Green));
            f.render_widget(block, mem);
            if swap {
                let used = m.swap_total.saturating_sub(m.swap_free);
                let block = Block::bordered().border_style(look.dim()).title(title("Swap", format!("{:.0}%", share(used, m.swap_total)), format!("{} of {}", size(used), size(m.swap_total))));
                graph(f, block.inner(swp), &app.graphs.swap, 100.0, look.fg(Color::Magenta));
                f.render_widget(block, swp);
            }
        }
        None => f.render_widget(Paragraph::new(" Can't be read here.").style(look.dim()).block(Block::bordered().border_style(look.dim()).title(" Memory ")), mem_at),
    }

    if flows {
        let [disk, net] = Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).areas(flow_at);
        let pair = |f: &mut Frame, at: Rect, name: &str, rows: [(&str, &History, u64, Color); 2]| {
            let block = Block::bordered().border_style(look.dim()).title(format!(" {name} "));
            let inner = block.inner(at);
            f.render_widget(block, at);
            let top = rows.iter().map(|(_, h, _, _)| peak(h, inner.width)).fold(1000.0, f32::max);
            for (i, (label, h, now, color)) in rows.into_iter().enumerate() {
                let line = Rect { y: inner.y + i as u16, height: 1, ..inner };
                if line.y >= inner.bottom() || line.width < 24 {
                    continue;
                }
                f.render_widget(Paragraph::new(format!(" {label}")).style(look.dim()), Rect { width: 10, ..line });
                graph(f, Rect { x: line.x + 10, width: line.width - 22, ..line }, h, top, look.fg(color));
                f.render_widget(Paragraph::new(Line::from(rate(now)).right_aligned()), Rect { x: line.right() - 12, width: 11, ..line });
            }
        };
        pair(f, disk, "Disk Activity", [("Read", &app.graphs.disk_in, r.disk.inward, Color::Cyan), ("Written", &app.graphs.disk_out, r.disk.outward, Color::Magenta)]);
        pair(f, net, "Network", [("Received", &app.graphs.net_in, r.net.inward, Color::Cyan), ("Sent", &app.graphs.net_out, r.net.outward, Color::Magenta)]);
    }

    if last {
        let [gpu_at, heat_at] = Layout::horizontal(match (gpu.is_some(), r.sensors.is_empty()) {
            (true, false) => [Constraint::Percentage(50), Constraint::Percentage(50)],
            (true, true) => [Constraint::Percentage(100), Constraint::Length(0)],
            (false, _) => [Constraint::Length(0), Constraint::Percentage(100)],
        })
        .areas(last_at);
        if let Some(g) = gpu {
            let mut facts = Vec::new();
            if let (Some(used), Some(total)) = (g.vram_used, g.vram_total) {
                facts.push(format!("{} of {} video memory", size(used), size(total)));
            }
            if let Some(t) = g.temperature {
                facts.push(format!("{t:.0} °C"));
            }
            let block = Block::bordered().border_style(look.dim()).title(title("Graphics", g.busy.map(|b| format!("{b:.0}%")).unwrap_or_default(), g.name.clone()));
            let inner = block.inner(gpu_at);
            f.render_widget(block, gpu_at);
            let text = format!(" {} ", facts.join("  "));
            let tw = (text.chars().count() as u16).min(inner.width);
            if g.busy.is_some() {
                graph(f, Rect { width: inner.width - tw, ..inner }, &app.graphs.gpu, 100.0, look.fg(Color::Cyan));
            }
            f.render_widget(Paragraph::new(text), Rect { x: inner.right() - tw, y: inner.bottom().saturating_sub(1), width: tw, height: 1.min(inner.height) });
        }
        if !r.sensors.is_empty() {
            let mut spans = Vec::new();
            for s in &r.sensors {
                let value = match s.kind {
                    SensorKind::Temperature => format!("{:.0}\u{a0}°C", s.value),
                    SensorKind::Fan => format!("{:.0}\u{a0}RPM", s.value),
                };
                // Spaces that don't break, so a reading never wraps apart from its name.
                spans.push(Span::styled(format!("{}\u{a0}", s.label), look.dim()));
                let hot = s.kind == SensorKind::Temperature && s.value >= 85.0;
                spans.push(Span::styled(format!("{value}  "), if hot { look.warn() } else { Style::new() }));
            }
            f.render_widget(Paragraph::new(Line::from(spans)).wrap(Wrap { trim: true }).block(Block::bordered().border_style(look.dim()).title(" Temperatures ").padding(Padding::horizontal(1))), heat_at);
        }
    }
}

fn draw_file_systems(f: &mut Frame, app: &App, r: &Reading, area: Rect) {
    let look = app.look;
    let block = Block::bordered().border_style(look.dim()).title(" File Systems ");
    if r.disks.is_empty() {
        let none = if app.full { " No file systems to show." } else { " Can't be read here." };
        f.render_widget(Paragraph::new(none).style(look.dim()).block(block), area);
        return;
    }
    let header = TableRow::new([" Mounted At", "Device", "Kind", "Used", "Free"]).style(look.dim());
    let lines = r.disks.iter().map(|d| {
        let used = share(d.used(), d.total);
        let filled = ((used / 100.0 * 16.0).round() as usize).min(16);
        let bar = Line::from(vec![Span::styled("█".repeat(filled), if used >= 90.0 { look.warn() } else { look.fg(Color::Cyan) }), Span::styled("░".repeat(16 - filled), look.dim()), Span::raw(format!(" {used:>3.0}%"))]);
        TableRow::new(vec![Cell::from(format!(" {}", d.mount.display())), Cell::from(Span::styled(d.device.clone(), look.dim())), Cell::from(Span::styled(d.kind.clone(), look.dim())), Cell::from(bar), Cell::from(format!("{} free of {}", size(d.free), size(d.total)))])
    });
    let widths = [Constraint::Min(18), Constraint::Length(22), Constraint::Length(8), Constraint::Length(22), Constraint::Length(26)];
    f.render_widget(Table::new(lines, widths).header(header).block(block), area);
}

fn draw_dialog(f: &mut Frame, app: &App) {
    let Some(d) = &app.dialog else { return };
    let look = app.look;
    app.hit(f.area(), Hit::Close);
    // A dialog's frame, with its body's place and the line its keys go on.
    let frame = |f: &mut Frame, w: u16, h: u16, title: String| {
        let area = centered(f.area(), w, h);
        f.render_widget(Clear, area);
        app.hit(area, Hit::Nothing);
        let block = Block::bordered().title(title);
        let inner = block.inner(area);
        f.render_widget(block, area);
        let keys = Rect { y: inner.bottom().saturating_sub(1), height: 1.min(inner.height), ..inner };
        let body = Rect { x: inner.x + 1, y: inner.y + 1, width: inner.width.saturating_sub(2), height: inner.height.saturating_sub(3) };
        (body, keys)
    };
    match d {
        Dialog::Ask(what, _, name, under) => {
            let (title, line, yes) = match what {
                Ask::End => (format!(" End “{name}”? "), "Anything it hasn't saved may be lost.".to_string(), "End Process"),
                Ask::Kill => (format!(" Force quit “{name}”? "), "It ends at once, without saving anything.".to_string(), "Force Quit"),
                Ask::Tree => (
                    format!(" End “{name}” and its children? "),
                    match under {
                        0 => "It has started nothing, so only it ends. Anything it hasn't saved may be lost.".to_string(),
                        1 => "The 1 process it started ends too, and anything they haven't saved may be lost.".to_string(),
                        n => format!("The {n} processes it started end too, and anything they haven't saved may be lost."),
                    },
                    "End Them",
                ),
                Ask::Pause => (format!(" Pause “{name}”? "), "It stops where it is until you continue it.".to_string(), "Pause"),
            };
            let (body, keys) = frame(f, 66, 7, title);
            f.render_widget(Paragraph::new(line).wrap(Wrap { trim: true }), body);
            hints(f, app, keys, &[("Enter", yes, Some(KeyCode::Enter)), ("Esc", "Cancel", Some(KeyCode::Esc))]);
        }
        Dialog::Priority(_, name, now, at) => {
            let (body, keys) = frame(f, 62, LEVELS.len() as u16 + 6, format!(" Priority for “{name}” "));
            for (i, (level, nice)) in LEVELS.iter().enumerate() {
                let line = Rect { y: body.y + i as u16, height: 1, ..body };
                if line.y >= body.bottom() {
                    break;
                }
                app.hit(line, Hit::Choice(i));
                let mark = if nice == now { "  (now)" } else { "" };
                let text = format!(" {level:<12}{mark}");
                f.render_widget(Paragraph::new(text).style(if i == *at { look.picked() } else { Style::new() }), line);
            }
            let hint = Rect { y: body.bottom(), height: 1, ..body };
            f.render_widget(Paragraph::new("Raising a priority may need an administrator's password.").style(look.dim()), hint);
            hints(f, app, keys, &[("Enter", "Set Priority", Some(KeyCode::Enter)), ("Esc", "Cancel", Some(KeyCode::Esc))]);
        }
        Dialog::Menu(at) => {
            let t = app.current();
            let title = t.map(|t| format!(" {} ", t.name)).unwrap_or_default();
            let (body, _) = frame(f, 40, MENU.len() as u16 + 4, title);
            for (i, (what, key)) in MENU.iter().enumerate() {
                let line = Rect { x: body.x - 1, y: body.y + i as u16, width: body.width + 2, height: 1 };
                app.hit(line, Hit::Choice(i));
                let what = if *key == 'p' && t.is_some_and(|t| t.state == State::Stopped) { "Continue" } else { what };
                f.render_widget(Paragraph::new(format!("  {what:<28}{key:>6} ")).style(if i == *at { look.picked() } else { Style::new() }), line);
            }
        }
        Dialog::Help => {
            let rows: &[(&str, &str)] = &[
                ("1, 2, 3 or Tab", "Processes, Resources, File Systems"),
                ("Up, Down", "Pick a process"),
                ("/", "Find one by name, command, app, user or PID"),
                ("s, Left, Right", "Sort by the next column; S turns the order around"),
                ("t", "Show each process under the one that started it"),
                ("a", "Show every user's processes, or only yours"),
                ("e", "End it: it's asked to close"),
                ("f", "Force quit it: it ends at once"),
                ("E", "End it and every process it started"),
                ("p", "Pause it, or let it go on"),
                ("n", "Change its priority"),
                ("m or Enter", "Menu of what can be done with it"),
                ("R or F5", "Read again now"),
                ("q", "Quit"),
            ];
            let (body, keys) = frame(f, 74, rows.len() as u16 + 6, " Keys ".into());
            let mut lines: Vec<Line> = rows.iter().map(|(k, what)| Line::from(vec![Span::styled(format!(" {k:<16}"), look.accent()), Span::raw(*what)])).collect();
            lines.push(Line::from(""));
            lines.push(Line::styled(" The mouse works too: click a page, a column, a process or a key.", look.dim()));
            f.render_widget(Paragraph::new(lines), Rect { height: body.height + 1, ..body });
            f.render_widget(Paragraph::new(" Press any key to close.").style(look.dim()), keys);
        }
    }
}

fn event_loop(term: &mut DefaultTerminal, app: &mut App, watch: Option<&Watch>) -> io::Result<()> {
    let mut seen: Option<Arc<Reading>> = None;
    let mut dirty = true;
    loop {
        if let Some(r) = watch.and_then(|w| w.latest())
            && !seen.as_ref().is_some_and(|s| Arc::ptr_eq(s, &r))
        {
            seen = Some(r.clone());
            app.take(r);
            dirty = true;
        }
        if std::mem::take(&mut dirty) {
            term.draw(|f| draw(f, app))?;
        }
        if event::poll(Duration::from_millis(150))? {
            match event::read()? {
                Event::Key(k) if k.kind == KeyEventKind::Press => {
                    if !app.key(k.code, k.modifiers) {
                        return Ok(());
                    }
                    dirty = true;
                }
                // The pointer only moving changes nothing.
                Event::Mouse(m) if !matches!(m.kind, MouseEventKind::Moved | MouseEventKind::Drag(_) | MouseEventKind::Up(_)) => {
                    if !app.mouse(m) {
                        return Ok(());
                    }
                    dirty = true;
                }
                Event::Resize(..) => dirty = true,
                _ => {}
            }
        }
        if let Some(w) = watch {
            w.set_want(app.want());
            if std::mem::take(&mut app.refresh) {
                w.refresh();
            }
        }
    }
}

/// The scene checks ask for, from the environment.
fn scene(app: &mut App) {
    let var = |name: &str| std::env::var(name).ok().filter(|v| !v.is_empty());
    if var("GAUGECTL_SAMPLE").is_some() {
        app.full = true;
        app.uid = crate::sample::ME;
        crate::sample::graphs(&mut app.graphs);
        app.reading = Some(Arc::new(crate::sample::reading()));
    }
    app.tree = var("GAUGECTL_TREE").is_some();
    app.everyone = var("GAUGECTL_EVERYONE").is_some();
    app.find = var("GAUGECTL_FIND").unwrap_or_default();
    app.rebuild();
    if let Some(name) = var("GAUGECTL_SELECT") {
        let at = app.rows.iter().position(|(t, _)| t.name == name);
        if at.is_some() {
            app.pick(at);
        }
    }
    match var("GAUGECTL_PAGE").as_deref() {
        Some("resources") => app.page = Page::Resources,
        Some("file-systems") => app.page = Page::FileSystems,
        _ => {}
    }
    let key = match var("GAUGECTL_DIALOG").as_deref() {
        Some("end") => 'e',
        Some("force") => 'f',
        Some("tree") => 'E',
        Some("pause") => 'p',
        Some("priority") => 'n',
        Some("menu") => 'm',
        Some("help") => '?',
        _ => return,
    };
    app.key(KeyCode::Char(key), KeyModifiers::NONE);
}

pub fn run(every: Duration, mouse: bool) -> ExitCode {
    // SAFETY: isatty only looks at the descriptors.
    if unsafe { libc::isatty(0) != 1 || libc::isatty(1) != 1 } {
        eprintln!("gaugectl: the monitor needs a terminal to draw in");
        return ExitCode::FAILURE;
    }
    let mut app = App::new(Look::from_env());
    scene(&mut app);
    // Made-up readings stay as they are; the computer's are read on a thread of their own.
    let watch = app.reading.is_none().then(|| Watch::start(every, app.want(), || {}));
    if mouse {
        // A panic gives the mouse back to the terminal too, before ratatui puts the screen back.
        let before = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let _ = execute!(io::stdout(), DisableMouseCapture);
            before(info);
        }));
    }
    let mut term = ratatui::init();
    let _ = execute!(io::stdout(), SetTitle("gaugectl"));
    if mouse {
        let _ = execute!(io::stdout(), EnableMouseCapture);
    }
    let out = event_loop(&mut term, &mut app, watch.as_ref());
    if mouse {
        let _ = execute!(io::stdout(), DisableMouseCapture);
    }
    ratatui::restore();
    match out {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("gaugectl: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::buffer::Buffer;

    /// The sample afternoon, as a Linux computer reads it, in color or not.
    fn app(color: bool) -> App {
        let mut a = App::new(Look { color });
        a.full = true;
        a.sort = Sort::Cpu;
        a.reversed = true;
        a.uid = crate::sample::ME;
        crate::sample::graphs(&mut a.graphs);
        a.take(Arc::new(crate::sample::reading()));
        a
    }

    fn buffer(a: &App, w: u16, h: u16) -> Buffer {
        let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
        t.draw(|f| draw(f, a)).unwrap();
        t.backend().buffer().clone()
    }

    fn text(buf: &Buffer) -> String {
        (0..buf.area.height).map(|y| (0..buf.area.width).map(|x| buf[(x, y)].symbol().replace('\u{a0}', " ")).collect::<String>().trim_end().to_string() + "\n").collect()
    }

    fn screen(a: &App) -> String {
        text(&buffer(a, 110, 34))
    }

    /// Where `word` is on the screen.
    fn find(a: &App, word: &str) -> (u16, u16) {
        let s = screen(a);
        let (y, line) = s.lines().enumerate().find(|(_, l)| l.contains(word)).unwrap_or_else(|| panic!("{word} isn't on screen:\n{s}"));
        (line[..line.find(word).unwrap()].chars().count() as u16, y as u16)
    }

    fn click(a: &mut App, word: &str, button: MouseButton) -> bool {
        let (column, row) = find(a, word);
        a.mouse(MouseEvent { kind: MouseEventKind::Down(button), column, row, modifiers: KeyModifiers::NONE })
    }

    fn press(a: &mut App, c: char) {
        assert!(a.key(KeyCode::Char(c), KeyModifiers::NONE));
    }

    fn names(a: &App) -> Vec<&str> {
        a.rows.iter().map(|(t, _)| t.name.as_str()).collect()
    }

    #[test]
    fn lists_your_processes_busiest_first_and_sorts() {
        let mut a = app(true);
        let s = screen(&a);
        assert!(s.contains("Your processes (16)") && s.contains("CPU ▼") && s.contains("9.8%") && s.contains("812 MB") && s.contains("12 MB/s"), "{s}");
        assert_eq!(names(&a)[..2], ["rustc", "firefox"]);
        assert!(!names(&a).contains(&"NetworkManager"));
        press(&mut a, 'a');
        assert!(screen(&a).contains("Every user's processes (18)") && names(&a).contains(&"NetworkManager"));
        // The next column, then the same one turned around.
        press(&mut a, 's');
        assert_eq!((a.sort, a.reversed, names(&a)[0]), (Sort::Memory, true, "firefox"));
        press(&mut a, 'S');
        assert_eq!((a.reversed, names(&a)[0]), (false, "gaugectl"));
        a.key(KeyCode::Left, KeyModifiers::NONE);
        assert_eq!(a.sort, Sort::Cpu);
    }

    #[test]
    fn the_chosen_process_stays_chosen() {
        let mut a = app(true);
        a.key(KeyCode::Down, KeyModifiers::NONE);
        assert_eq!(a.current().unwrap().name, "firefox");
        press(&mut a, 's');
        assert_eq!(a.current().unwrap().name, "firefox");
        let mut r = crate::sample::reading();
        r.tasks.retain(|t| t.name != "firefox");
        a.take(Arc::new(r));
        assert!(a.current().is_some(), "the one in its place is chosen");
    }

    #[test]
    fn finds_by_typing() {
        let mut a = app(true);
        press(&mut a, '/');
        for c in "fire".chars() {
            press(&mut a, c);
        }
        assert_eq!(names(&a), ["firefox", "Isolated Web Co", "Isolated Web Co"], "by name, command and app");
        assert!(screen(&a).contains("Find: fire▏"));
        // Letters are typed, not run: q doesn't quit and e doesn't end.
        press(&mut a, 'q');
        assert!(a.dialog.is_none() && screen(&a).contains("No process matches “fireq”."));
        a.key(KeyCode::Backspace, KeyModifiers::NONE);
        a.key(KeyCode::Enter, KeyModifiers::NONE);
        assert!(!a.typing && a.rows.len() == 3);
        assert!(a.key(KeyCode::Esc, KeyModifiers::NONE), "Esc clears what was found before it quits");
        assert_eq!(a.rows.len(), 16);
        assert!(!a.key(KeyCode::Esc, KeyModifiers::NONE));
    }

    #[test]
    fn shows_a_tree() {
        let mut a = app(true);
        press(&mut a, 't');
        let at = |name: &str| a.rows.iter().position(|(t, _)| t.name == name).unwrap();
        assert_eq!(a.rows[at("rustc")].1, 4, "softcore, rivet-terminal, fish, cargo, rustc");
        assert!(at("softcore") < at("rivet-terminal") && at("rivet-terminal") < at("fish") && at("fish") < at("cargo"));
        assert!(screen(&a).contains("      └ rustc"), "{}", screen(&a));
    }

    #[test]
    fn asks_before_ending_and_ends() {
        use std::os::unix::process::ExitStatusExt;
        let mut a = app(true);
        let mut child = std::process::Command::new("sleep").arg("30").spawn().unwrap();
        let mut r = crate::sample::reading();
        r.tasks.push(Task { pid: child.id(), ppid: std::process::id(), name: "sleep".into(), uid: crate::sample::ME, cpu: 99.0, ..Task::default() });
        a.take(Arc::new(r));
        a.pick(Some(0));
        assert_eq!(a.current().unwrap().name, "sleep");
        // Asked, and told no.
        press(&mut a, 'e');
        assert!(screen(&a).contains("End “sleep”?") && screen(&a).contains("Anything it hasn't saved may be lost."));
        a.key(KeyCode::Esc, KeyModifiers::NONE);
        assert!(a.dialog.is_none() && child.try_wait().unwrap().is_none());
        // Its priority, from the list.
        press(&mut a, 'n');
        assert!(screen(&a).contains("Priority for “sleep”") && screen(&a).contains("Normal        (now)"));
        a.key(KeyCode::Down, KeyModifiers::NONE);
        a.key(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(a.note, "sleep's priority is Low now.");
        // Raising it back takes an administrator, unless this system lets its users.
        press(&mut a, 'n');
        a.key(KeyCode::Up, KeyModifiers::NONE);
        a.key(KeyCode::Up, KeyModifiers::NONE);
        a.key(KeyCode::Enter, KeyModifiers::NONE);
        assert!(["Couldn't raise sleep's priority. Raising a priority takes an administrator.", "sleep's priority is Very High now."].contains(&a.note.as_str()), "{}", a.note);
        // Paused after asking, and going on without.
        press(&mut a, 'p');
        assert!(screen(&a).contains("Pause “sleep”?"));
        a.key(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(a.note, "Paused sleep.");
        let mut r = (**a.reading.as_ref().unwrap()).clone();
        r.tasks.last_mut().unwrap().state = State::Stopped;
        a.take(Arc::new(r));
        assert!(screen(&a).contains("sleep · Paused") && screen(&a).contains("p Continue"));
        press(&mut a, 'p');
        assert_eq!(a.note, "sleep goes on.");
        // Ended from the menu.
        press(&mut a, 'm');
        a.key(KeyCode::Enter, KeyModifiers::NONE);
        assert!(matches!(a.dialog, Some(Dialog::Ask(Ask::End, ..))));
        a.key(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(a.note, "Asked sleep to end.");
        assert!(a.refresh);
        assert_eq!(child.wait().unwrap().signal(), Some(libc::SIGTERM));
        // It's gone now, and so says the next try.
        press(&mut a, 'f');
        assert!(screen(&a).contains("Force quit “sleep”?"));
        a.key(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(a.note, "Couldn't reach sleep. It has already ended.");
    }

    #[test]
    fn says_how_many_a_tree_takes() {
        let mut a = app(true);
        a.pick(a.rows.iter().position(|(t, _)| t.name == "firefox"));
        press(&mut a, 'E');
        let s = screen(&a);
        assert!(s.contains("End “firefox” and its children?") && s.contains("The 2 processes it started end too"), "{s}");
        press(&mut a, 'n');
        assert!(a.dialog.is_none());
    }

    #[test]
    fn the_mouse_does_what_the_keys_do() {
        let mut a = app(true);
        click(&mut a, "Disk", MouseButton::Left);
        assert_eq!((a.sort, a.reversed), (Sort::Disk, true));
        click(&mut a, "Disk ▼", MouseButton::Left);
        assert!(!a.reversed, "a second click turns the order around");
        click(&mut a, "pipewire", MouseButton::Left);
        assert_eq!(a.current().unwrap().name, "pipewire");
        let at = a.table.borrow().selected().unwrap();
        a.mouse(MouseEvent { kind: MouseEventKind::ScrollDown, column: 5, row: 5, modifiers: KeyModifiers::NONE });
        assert_eq!(a.table.borrow().selected().unwrap(), at + 3);
        // The right button opens the menu on the process under it, and a click picks from it.
        click(&mut a, "syncthing", MouseButton::Right);
        assert_eq!((a.current().unwrap().name.as_str(), &a.dialog), ("syncthing", &Some(Dialog::Menu(0))));
        click(&mut a, "Force Quit", MouseButton::Left);
        assert!(matches!(a.dialog, Some(Dialog::Ask(Ask::Kill, ..))));
        click(&mut a, "Cancel", MouseButton::Left);
        assert!(a.dialog.is_none());
        // A dialog closes on a click outside it.
        press(&mut a, 'n');
        click(&mut a, "Very Low", MouseButton::Left);
        assert!(matches!(a.dialog, Some(Dialog::Priority(.., 4))));
        click(&mut a, "gaugectl", MouseButton::Left);
        assert!(a.dialog.is_none());
        // Pages, and the keys along the bottom.
        click(&mut a, "2 Resources", MouseButton::Left);
        assert_eq!(a.page, Page::Resources);
        click(&mut a, "Next Page", MouseButton::Left);
        assert_eq!(a.page, Page::FileSystems);
        click(&mut a, "1 Processes", MouseButton::Left);
        click(&mut a, "Tree", MouseButton::Left);
        assert!(a.tree);
        assert!(!click(&mut a, "q Quit", MouseButton::Left));
    }

    #[test]
    fn graphs_the_resources() {
        let mut a = app(true);
        press(&mut a, '2');
        assert_eq!(a.want(), Want { sensors: true, gpus: true, ..Want::default() });
        let s = screen(&a);
        for want in
            ["Processor 23%  16 cores  Load: 1.84, 1.52, 1.21", "Memory 59%  9.4 GB of 16 GB", "Swap 8%  300 MB of 4 GB", "Disk Activity", "Read", "14 MB/s", "Network", "Received", "2.4 MB/s", "Graphics 18%  AMD graphics", "1.1 GB of 4 GB video memory", "Tctl 61 °C", "fan1 2350 RPM", "3.8 GHz", "█"]
        {
            assert!(s.contains(want), "{want} is missing:\n{s}");
        }
        assert!(s.lines().filter(|l| l.contains("GHz")).count() >= 4, "every core has a line:\n{s}");
        // A small terminal still has every core.
        let small = text(&buffer(&a, 80, 24));
        assert!(small.contains("15") && small.contains("Graphics") && small.contains("Sent"), "{small}");
    }

    #[test]
    fn lists_the_file_systems() {
        let mut a = app(true);
        press(&mut a, '3');
        let s = screen(&a);
        assert!(s.contains("/run/media/me/Backups") && s.contains("btrfs") && s.contains("611 GB free of 952 GB") && s.contains("36%"), "{s}");
    }

    #[test]
    fn no_color_means_none() {
        let mut a = app(false);
        for (page, dialog) in [('1', None), ('1', Some('e')), ('1', Some('n')), ('1', Some('m')), ('1', Some('?')), ('2', None), ('3', None)] {
            a.dialog = None;
            press(&mut a, page);
            if let Some(d) = dialog {
                press(&mut a, d);
            }
            let buf = buffer(&a, 110, 34);
            assert!(buf.content.iter().all(|c| c.fg == Color::Reset && c.bg == Color::Reset), "page {page}, dialog {dialog:?}");
        }
        a.dialog = None;
        press(&mut a, '1');
        // The chosen row is told apart by being reversed.
        let buf = buffer(&a, 110, 34);
        let (_, y) = find(&a, "rustc");
        assert!(buf[(5, y)].modifier.contains(Modifier::REVERSED) && !buf[(5, y + 1)].modifier.contains(Modifier::REVERSED));
        // And with colors, by rivet-tui's.
        let buf = buffer(&app(true), 110, 34);
        assert_eq!(buf[(5, y)].bg, Color::Indexed(238));
        assert_eq!(buf[(1, 0)].fg, Color::Cyan);
    }

    /// What FreeBSD reads: the processor, memory and the processes' names.
    #[test]
    fn leaves_out_what_a_system_doesnt_read() {
        let mut a = App::new(Look { color: true });
        a.full = false;
        a.sort = Sort::Name;
        a.reversed = false;
        let full = crate::sample::reading();
        let r = Reading { cpu: 12.0, memory: full.memory, uptime: 600, tasks: full.tasks.iter().map(|t| Task { pid: t.pid, ppid: t.ppid, name: t.name.clone(), ..Task::default() }).collect(), ..Reading::default() };
        a.take(Arc::new(r));
        let s = screen(&a);
        assert!(s.contains("Processes (18)") && s.contains("Name ▲") && s.contains("PID") && s.contains("PID 2790, started by 2698"), "{s}");
        assert!(!s.contains("User") && !s.contains("Disk") && !s.contains("Everyone") && !s.contains("Niceness"), "{s}");
        press(&mut a, 't');
        assert!(screen(&a).contains("└ rivet-shell"));
        press(&mut a, '2');
        let s = screen(&a);
        assert!(s.contains("Processor 12%") && s.contains("Memory 59%") && !s.contains("Disk Activity") && !s.contains("Network") && !s.contains("Graphics"), "{s}");
        press(&mut a, '3');
        assert!(screen(&a).contains("Can't be read here."));
    }

    #[test]
    fn sizes_as_people_write_them() {
        assert_eq!([size(0), size(999), size(1_500), size(9_400_000_000), size(16_000_000_000), size(742_000_000), size(4_000_000_000), size(2_000_000_000_000)], ["0 B", "999 B", "1.5 kB", "9.4 GB", "16 GB", "742 MB", "4 GB", "2 TB"]);
        assert_eq!([up_for(300), up_for(3 * 3600 + 25 * 60), up_for(2 * 86_400 + 3 * 3600)], ["Up for 5 min", "Up for 3 h 25 min", "Up for 2 d 3 h"]);
    }

    #[test]
    fn this_computer_reads_and_draws() {
        let mut a = App::new(Look { color: true });
        let mut m = rivet_meter::Meter::new();
        for page in Page::ALL {
            a.go(page);
            a.take(Arc::new(m.read(a.want())));
            let s = screen(&a);
            assert!(s.contains("gaugectl") && s.contains("Quit"), "{s}");
        }
    }

    /// Text dumps of every screen, for looking at: `GAUGECTL_RENDERS=DIR cargo test -p gaugectl renders -- --ignored`.
    #[test]
    #[ignore]
    fn renders() {
        let dir = std::path::PathBuf::from(std::env::var("GAUGECTL_RENDERS").unwrap());
        std::fs::create_dir_all(&dir).unwrap();
        let mut a = app(true);
        let save = |name: &str, a: &App| {
            std::fs::write(dir.join(format!("{name}.txt")), screen(a)).unwrap();
            std::fs::write(dir.join(format!("{name}-80x24.txt")), text(&buffer(a, 80, 24))).unwrap();
        };
        save("processes", &a);
        press(&mut a, 't');
        save("tree", &a);
        for (name, key) in [("end", 'e'), ("tree-end", 'E'), ("priority", 'n'), ("menu", 'm'), ("help", '?')] {
            press(&mut a, key);
            save(name, &a);
            a.dialog = None;
        }
        press(&mut a, '2');
        save("resources", &a);
        press(&mut a, '3');
        save("file-systems", &a);
    }
}
