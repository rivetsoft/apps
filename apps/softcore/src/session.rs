//! The session's windows, kept and put back: after a login, the apps that were open when the
//! last session ended start again and each window goes back to its display, its workspace and
//! its column, or to where it floated.
//!
//! - Kept: every few minutes and as Softcore leaves, each window's app, title, command line
//!   and place are written to `$XDG_STATE_HOME/softcore/session`. Windows that went in the
//!   moments before Softcore was told to leave still count, since a shutdown ends the apps
//!   and Softcore together.
//! - Put back: the next Softcore reads the file. With `session_restore=always` it starts the
//!   apps itself; with `ask` it asks through a notification first (Restore, Not Now). An app is
//!   started once for each program it was (a browser with three windows is one start),
//!   through its desktop entry, else by the command line it had.
//! - Placed: each new window is matched to a kept one by its app id and, where one has the
//!   same title, by title, else in the order they were opened, and opens in that one's place
//!   (`Layout::open_restored`).
//! - Given up: a minute after the apps are started, whatever hasn't opened is forgotten, and
//!   the windows are written down as they then are. So an app that was started and showed no
//!   window, or went again at once, is in no later session: it is never started twice. A
//!   restore that Softcore itself didn't live through is not begun again unasked.
//!
//! The apps are started with `RIVET_SESSION_RESTORE` set to the run each window was
//! (`rivet_xdg::session::instance`), or `1` for one kept before runs were, so those that keep
//! what they had open (`rivet_xdg::session`) open what that run had again.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use smithay::reexports::calloop::channel;
use smithay::reexports::calloop::timer::{TimeoutAction, Timer};
use smithay::reexports::wayland_server::Resource;

use crate::config::SessionRestore;
use crate::layout::{InColumn, Stand};
use crate::state::State;

/// How often the windows are written down.
const EVERY: Duration = Duration::from_secs(180);
/// How long the apps started again have to show their windows.
const GIVE_UP: Duration = Duration::from_secs(60);
/// How long what the settings start has to open before the session's apps are started
/// unasked, so an app in both isn't started twice.
const SETTLE: Duration = Duration::from_secs(2);
/// How long the kept places wait for windows while the question stands unanswered.
const ASK_HOLD: Duration = Duration::from_secs(300);
/// Windows that went this short a time before Softcore leaves went with the session.
const JUST_CLOSED: Duration = Duration::from_secs(3);
/// How long to wait for something that shows notifications, which starts after Softcore.
const NOTIFIER: Duration = Duration::from_secs(45);

/// A window as it is kept.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Slot {
    pub app_id: String,
    pub title: String,
    /// The command line of the program it was a window of, where that can be read.
    pub command: Vec<String>,
    /// The windows of one program share a number: the program is started once for them all.
    pub group: u32,
    /// Which run of that program it was (`rivet_xdg::session::instance`), for an app that
    /// keeps what each of its runs had open.
    pub instance: String,
    /// None: it was put away in the scratchpad.
    pub stand: Option<Stand>,
    pub focused: bool,
}

/// What the file holds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kept {
    pub windows: Vec<Slot>,
}

#[derive(Default)]
pub struct Session {
    /// Where the windows are kept. None: this Softcore keeps none.
    file: Option<PathBuf>,
    /// The last session's windows that haven't opened yet.
    slots: Vec<Slot>,
    /// Those windows once the question has stood too long: no longer waited for, and
    /// started all the same if the answer is Restore after all.
    late: Vec<Slot>,
    /// The programs (`Slot::group`) one of whose windows has opened.
    seen: HashSet<u32>,
    /// The apps started again, and the apps a window of which has opened since.
    started: Vec<String>,
    arrived: HashSet<String>,
    /// The question is on screen.
    asking: bool,
    /// The apps were started: when their windows are given up on.
    until: Option<Instant>,
    /// The windows as they were just before the last one went.
    before_close: Option<(Instant, Vec<Slot>)>,
    /// What was last written, so the same isn't written again.
    written: String,
}

impl Session {
    /// Windows are still being put back, so what is open now isn't the whole session yet.
    fn pending(&self) -> bool {
        self.until.is_some() || (self.asking && !self.slots.is_empty())
    }
}

/// The file a Softcore keeps its windows in: `SOFTCORE_SESSION` when it names one, else the
/// one under XDG state for a Softcore on displays of its own. One in a window of another
/// desktop, or with no screen, keeps none unless told where.
fn file(nested: bool) -> Option<PathBuf> {
    match std::env::var_os("SOFTCORE_SESSION").filter(|f| !f.is_empty()) {
        Some(f) => Some(PathBuf::from(f)),
        None => (!nested).then(|| rivet_xdg::places::state_home().join("softcore/session")),
    }
}

/// Left beside the file while the apps are being started, and taken away when that is over:
/// one still there at the next start says Softcore didn't live through it.
fn trying(file: &Path) -> PathBuf {
    file.with_extension("restoring")
}

impl Slot {
    fn to_json(&self) -> Value {
        let mut v = json!({"app_id": self.app_id, "title": self.title, "command": self.command, "group": self.group, "instance": self.instance, "focused": self.focused});
        match &self.stand {
            None => v["scratchpad"] = json!(true),
            Some(s) => {
                v["output"] = json!(s.output);
                v["output_name"] = json!(s.output_name);
                v["workspace"] = json!(s.workspace);
                v["workspace_name"] = json!(s.workspace_name);
                match s.column {
                    Some(c) => v["column"] = json!({"index": c.column, "row": c.row, "width": c.width, "maximized": c.maximized, "tabbed": c.tabbed, "height": c.height}),
                    None => v["floating"] = json!({"position": s.pos.map(|(x, y)| [x, y]), "size": s.size.map(|(w, h)| [w, h])}),
                }
            }
        }
        v
    }

    fn from_json(v: &Value) -> Option<Slot> {
        let text = |k: &str| v[k].as_str().unwrap_or_default().to_string();
        let pair = |v: &Value| Some((v.get(0)?.as_i64()? as i32, v.get(1)?.as_i64()? as i32));
        let stand = if v["scratchpad"].as_bool() == Some(true) {
            None
        } else {
            let c = &v["column"];
            let column = c.is_object().then(|| InColumn {
                column: c["index"].as_u64().unwrap_or(0) as usize,
                row: c["row"].as_u64().unwrap_or(0) as usize,
                width: c["width"].as_f64().filter(|w| w.is_finite() && *w > 0.0).unwrap_or(0.5).clamp(0.05, 1.0),
                maximized: c["maximized"].as_bool().unwrap_or(false),
                tabbed: c["tabbed"].as_bool().unwrap_or(false),
                height: c["height"].as_f64().filter(|h| h.is_finite() && *h > 0.0),
            });
            Some(Stand {
                output: text("output"),
                output_name: text("output_name"),
                workspace: v["workspace"].as_u64().unwrap_or(0) as usize,
                workspace_name: v["workspace_name"].as_str().map(str::to_string),
                column,
                pos: pair(&v["floating"]["position"]),
                size: pair(&v["floating"]["size"]).filter(|(w, h)| *w > 0 && *h > 0),
            })
        };
        let app_id = text("app_id");
        (!app_id.is_empty()).then(|| Slot {
            app_id,
            title: text("title"),
            command: v["command"].as_array().map(|a| a.iter().filter_map(|s| s.as_str().map(str::to_string)).collect()).unwrap_or_default(),
            group: v["group"].as_u64().unwrap_or(0) as u32,
            instance: text("instance"),
            stand,
            focused: v["focused"].as_bool().unwrap_or(false),
        })
    }
}

impl Kept {
    pub fn to_text(&self) -> String {
        let v = json!({"version": 1, "windows": self.windows.iter().map(Slot::to_json).collect::<Vec<_>>()});
        serde_json::to_string_pretty(&v).unwrap_or_default() + "\n"
    }

    /// None: not a session Softcore can read (another version's, or not one at all).
    pub fn from_text(text: &str) -> Option<Kept> {
        let v: Value = serde_json::from_str(text).ok()?;
        if v["version"].as_u64() != Some(1) {
            return None;
        }
        Some(Kept { windows: v["windows"].as_array()?.iter().filter_map(Slot::from_json).collect() })
    }
}

/// Which kept window a new one is: one of its app with its title, else the first of its app.
fn pick(slots: &[Slot], app_id: &str, title: &str) -> Option<usize> {
    slots.iter().position(|s| s.app_id == app_id && s.title == title).or_else(|| slots.iter().position(|s| s.app_id == app_id))
}

/// A program's command line, to start it again with. Empty where it can't be read, and for
/// the program X11 windows come through, which isn't the app.
fn command_of(pid: i32) -> Vec<String> {
    #[cfg(target_os = "linux")]
    {
        if pid <= 1 || std::fs::read_to_string(format!("/proc/{pid}/comm")).is_ok_and(|c| c.starts_with("xwayland-satel")) {
            return Vec::new();
        }
        let Ok(bytes) = std::fs::read(format!("/proc/{pid}/cmdline")) else { return Vec::new() };
        bytes.split(|b| *b == 0).filter(|a| !a.is_empty()).map(|a| String::from_utf8_lossy(a).into_owned()).collect()
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = pid;
        Vec::new()
    }
}

/// Every window as it stands now, in the order they were opened. Dialogs are their windows'
/// to open again, and a window that names no app can't be matched to one.
pub fn snapshot(state: &State) -> Vec<Slot> {
    let mut ids: Vec<u32> = state.wins.keys().copied().collect();
    ids.sort_unstable();
    let focused = state.layout.active_window();
    let mut programs = Vec::new();
    let mut out = Vec::new();
    for id in ids {
        let win = &state.wins[&id];
        let Some(top) = win.window.toplevel() else { continue };
        let (title, app_id) = State::title_and_app_id(&win.window);
        if app_id.is_empty() || top.parent().is_some() {
            continue;
        }
        let mut stand = state.layout.stand(id);
        if stand.is_none() && !state.layout.scratch.contains(&id) {
            continue;
        }
        // A floating window comes back at the size it has, whoever chose it.
        if let Some(s) = stand.as_mut().filter(|s| s.column.is_none() && s.size.is_none()) {
            let size = win.window.geometry().size;
            s.size = (size.w > 0 && size.h > 0).then_some((size.w, size.h));
        }
        let client = state.dh.get_client(top.wl_surface().id()).ok();
        let program = (client.as_ref().map(|c| c.id()), app_id.clone());
        let group = programs.iter().position(|p| *p == program).unwrap_or_else(|| {
            programs.push(program);
            programs.len() - 1
        }) as u32;
        let pid = client.and_then(|c| c.get_credentials(&state.dh).ok()).map(|c| c.pid);
        let command = pid.map(command_of).unwrap_or_default();
        let instance = pid.and_then(|p| u32::try_from(p).ok()).filter(|p| *p > 1 && !command.is_empty()).map(rivet_xdg::session::instance).unwrap_or_default();
        out.push(Slot { app_id, title, command, group, instance, stand, focused: focused == Some(id) });
    }
    out
}

fn write(state: &mut State, windows: Vec<Slot>) {
    let Some(file) = state.session.file.clone() else { return };
    let text = Kept { windows }.to_text();
    if text == state.session.written && file.exists() {
        return;
    }
    let done = (|| {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir)?;
        }
        // Beside it and moved over, so a start never reads half of one; and the person's
        // alone, since command lines are in it.
        let part = file.with_extension("part");
        let mut f = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&part)?;
        f.write_all(text.as_bytes())?;
        std::fs::rename(&part, &file)
    })();
    match done {
        Ok(()) => state.session.written = text,
        Err(e) => tracing::warn!("couldn't keep the session's windows in {}: {e}", file.display()),
    }
}

/// Write the windows down, unless the last session's are still being put back.
pub fn save(state: &mut State) {
    if state.session.file.is_none() || state.config.session_restore == SessionRestore::Off || state.session.pending() {
        return;
    }
    let windows = snapshot(state);
    write(state, windows);
}

/// A window is about to go: remember how things stood, in case it goes because the session
/// is ending.
pub fn closing(state: &mut State) {
    if state.session.file.is_none() || state.config.session_restore == SessionRestore::Off || state.session.pending() {
        return;
    }
    if state.session.before_close.as_ref().is_none_or(|(at, _)| at.elapsed() >= JUST_CLOSED) {
        state.session.before_close = Some((Instant::now(), snapshot(state)));
    }
}

/// Softcore is leaving: the windows as they are, or as they were before the session's end
/// began taking them away.
pub fn leave(state: &mut State) {
    let Some(file) = state.session.file.clone() else { return };
    let _ = std::fs::remove_file(trying(&file));
    if state.config.session_restore == SessionRestore::Off || state.session.pending() {
        return;
    }
    let now = snapshot(state);
    let windows = match state.session.before_close.take() {
        Some((at, was)) if at.elapsed() < JUST_CLOSED && was.len() > now.len() => was,
        _ => now,
    };
    write(state, windows);
}

/// As Softcore starts: read the last session's windows, and start their apps or ask.
pub fn init(state: &mut State) {
    state.session.file = file(state.nested);
    let Some(file) = state.session.file.clone() else { return };
    let _ = state.handle.insert_source(Timer::from_duration(EVERY), |_, _, state| {
        save(state);
        TimeoutAction::ToDuration(EVERY)
    });
    let mode = state.config.session_restore;
    let Some(kept) = std::fs::read_to_string(&file).ok().and_then(|t| Kept::from_text(&t)) else { return };
    if mode == SessionRestore::Off || kept.windows.is_empty() {
        return;
    }
    tracing::info!("{} windows from the last session", kept.windows.len());
    state.session.slots = kept.windows;
    // The last time didn't end well: ask, whatever the setting says.
    let unfinished = std::fs::remove_file(trying(&file)).is_ok();
    if mode == SessionRestore::Always && !unfinished {
        let _ = state.handle.insert_source(Timer::from_duration(SETTLE), |_, _, state| {
            relaunch(state);
            TimeoutAction::Drop
        });
    } else {
        ask(state);
    }
}

/// Ask through a notification, on a thread of its own: the answer comes when it comes.
fn ask(state: &mut State) {
    let (tx, rx) = channel::channel::<bool>();
    let listening = state.handle.insert_source(rx, |event, _, state| {
        if let channel::Event::Msg(yes) = event {
            answer(state, yes);
        }
    });
    if listening.is_err() {
        return;
    }
    state.session.asking = true;
    let (title, body) = (crate::t!("session-ask").to_string(), crate::t!("session-ask-windows", count = state.session.slots.len() as i64));
    let (restore, later) = (crate::t!("session-restore"), crate::t!("session-not-now"));
    std::thread::spawn(move || {
        let note = rivet_xdg::notify::Note::new("Softcore", &title).icon("softcore").body(&body).ms(0).action("restore", restore).action("later", later);
        let start = Instant::now();
        let chosen = loop {
            match note.send_and_wait() {
                Ok(key) => break key,
                Err(_) if start.elapsed() < NOTIFIER => std::thread::sleep(Duration::from_secs(1)),
                Err(e) => {
                    tracing::warn!("couldn't ask about the last session's windows: {e}");
                    break None;
                }
            }
        };
        let _ = tx.send(chosen.as_deref() == Some("restore"));
    });
    let _ = state.handle.insert_source(Timer::from_duration(ASK_HOLD), |_, _, state| {
        if state.session.asking {
            state.session.late = std::mem::take(&mut state.session.slots);
            state.layout.restored_done();
        }
        TimeoutAction::Drop
    });
}

/// The question's answer: Restore, or anything else.
pub fn answer(state: &mut State, yes: bool) {
    if !state.session.asking {
        return;
    }
    if yes {
        if state.session.slots.is_empty() {
            state.session.slots = std::mem::take(&mut state.session.late);
        }
        relaunch(state);
    } else {
        finish(state);
    }
}

/// How long the apps have: `GIVE_UP`, or for a check that can't wait a minute, the seconds
/// `SOFTCORE_SESSION_WAIT` says.
fn give_up_after() -> Duration {
    std::env::var("SOFTCORE_SESSION_WAIT").ok().and_then(|s| s.parse().ok()).filter(|s| (1..=600).contains(s)).map_or(GIVE_UP, Duration::from_secs)
}

fn quoted(arg: &str) -> String {
    format!("'{}'", arg.replace('\'', "'\\''"))
}

/// Start the apps whose windows haven't opened, once for each program they were.
fn relaunch(state: &mut State) {
    state.session.asking = false;
    state.session.late.clear();
    let Some(file) = state.session.file.clone() else { return };
    let mut programs: Vec<u32> = Vec::new();
    for s in &state.session.slots {
        if !programs.contains(&s.group) {
            programs.push(s.group);
        }
    }
    let _ = std::fs::write(trying(&file), "");
    let mut gone = Vec::new();
    for group in programs {
        // One of its windows is here: something else started it (the settings, autostart).
        if state.session.seen.contains(&group) {
            continue;
        }
        let Some(slot) = state.session.slots.iter().find(|s| s.group == group).cloned() else { continue };
        let entry = rivet_xdg::launch::window_app(&slot.app_id);
        // A terminal program's window is its terminal's, which is started as itself.
        let command = match entry {
            Some(app) if app.terminal => Vec::new(),
            Some(app) => rivet_xdg::launch::exec_args(&app, &[]),
            None => slot.command.clone(),
        };
        if command.is_empty() {
            gone.push(group);
            continue;
        }
        tracing::info!("starting {} again", slot.app_id);
        let run = if slot.instance.is_empty() { "1" } else { &slot.instance };
        state.spawn(&format!("{}={} exec {}", rivet_xdg::session::RESTORE, quoted(run), command.iter().map(|a| quoted(a)).collect::<Vec<_>>().join(" ")));
        if !state.session.started.contains(&slot.app_id) {
            state.session.started.push(slot.app_id);
        }
    }
    state.session.slots.retain(|s| !gone.contains(&s.group));
    if state.session.slots.is_empty() {
        finish(state);
        return;
    }
    let wait = give_up_after();
    state.session.until = Some(Instant::now() + wait);
    let _ = state.handle.insert_source(Timer::from_duration(wait), |_, _, state| {
        give_up(state);
        TimeoutAction::Drop
    });
}

/// Time is up: what hasn't opened is forgotten. The windows written down next are the ones
/// that did, so an app that showed nothing isn't started by the next session.
fn give_up(state: &mut State) {
    if state.session.until.is_none() {
        return;
    }
    let s = &mut state.session;
    for app in std::mem::take(&mut s.started) {
        if !s.arrived.contains(&app) {
            tracing::warn!("{app} was started again and showed no window");
        }
    }
    if !s.slots.is_empty() {
        tracing::info!("{} windows of the last session didn't open", s.slots.len());
    }
    finish(state);
}

/// Putting the session back is over, however it went.
fn finish(state: &mut State) {
    let s = &mut state.session;
    s.asking = false;
    s.until = None;
    s.slots.clear();
    s.late.clear();
    s.started.clear();
    s.seen.clear();
    s.arrived.clear();
    if let Some(file) = &s.file {
        let _ = std::fs::remove_file(trying(file));
    }
    state.layout.restored_done();
    save(state);
}

/// A new window: the kept one it is, when it is one, which is then no longer waited for.
pub fn claim(state: &mut State, app_id: &str, title: &str) -> Option<Slot> {
    let s = &mut state.session;
    s.file.as_ref()?;
    if s.until.is_some() {
        s.arrived.insert(app_id.to_string());
    }
    let slot = s.slots.remove(pick(&s.slots, app_id, title)?);
    s.seen.insert(slot.group);
    Some(slot)
}

/// A claimed window is in its place: when it was the last one waited for, that is that.
pub fn placed(state: &mut State) {
    if state.session.slots.is_empty() && state.session.until.is_some() {
        finish(state);
    }
}

/// `softcore msg session`: how things stand.
pub fn status(state: &State) -> Value {
    let s = &state.session;
    json!({
        "file": s.file,
        "restore": state.config.session_restore.name(),
        "asking": s.asking,
        "restoring": s.until.is_some(),
        "waiting_for": s.slots.iter().map(|s| json!({"app_id": s.app_id, "title": s.title})).collect::<Vec<_>>(),
    })
}

/// `softcore msg session save|restore|forget`.
pub fn ask_ipc(state: &mut State, what: &str) -> Result<Value, String> {
    if state.session.file.is_none() {
        return Err("this Softcore keeps no session (SOFTCORE_SESSION names a file for one in a window or with no screen)".into());
    }
    match what {
        "save" => save(state),
        "forget" => finish(state),
        "restore" => {
            if state.session.until.is_some() {
                return Err("the last session's windows are being put back already".into());
            }
            if state.session.slots.is_empty() && state.session.late.is_empty() {
                let file = state.session.file.clone().unwrap_or_default();
                let kept = std::fs::read_to_string(&file).ok().and_then(|t| Kept::from_text(&t)).ok_or(format!("no session is kept in {}", file.display()))?;
                state.session.slots = kept.windows;
            }
            state.session.asking = true;
            answer(state, true);
        }
        other => return Err(format!("session: save, restore or forget, not {other:?}")),
    }
    Ok(status(state))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slot(app: &str, title: &str, group: u32, column: usize) -> Slot {
        Slot {
            app_id: app.into(),
            title: title.into(),
            command: vec![app.into(), "--new".into()],
            group,
            instance: format!("{}-{column}", 100 + group),
            stand: Some(Stand { output: "Make Model 1".into(), output_name: "DP-1".into(), workspace: 1, workspace_name: None, column: Some(InColumn { column, row: 0, width: 0.3333, maximized: false, tabbed: true, height: Some(0.4) }), pos: None, size: None }),
            focused: column == 0,
        }
    }

    #[test]
    fn the_file_reads_back_as_it_was_written() {
        let mut floating = slot("org.example.Viewer", "A \"quoted\" title", 2, 0);
        floating.stand = Some(Stand { output: "eDP-1".into(), output_name: "eDP-1".into(), workspace: 0, workspace_name: Some("chat".into()), column: None, pos: Some((40, -12)), size: Some((640, 480)) });
        let mut away = slot("org.example.Notes", "", 3, 0);
        away.stand = None;
        let kept = Kept { windows: vec![slot("rivet-files", "Pictures", 0, 0), slot("rivet-files", "Music", 0, 1), floating, away] };
        assert_eq!(Kept::from_text(&kept.to_text()), Some(kept));
    }

    #[test]
    fn what_is_no_session_is_not_read() {
        assert_eq!(Kept::from_text(""), None);
        assert_eq!(Kept::from_text("{\"version\": 2, \"windows\": []}"), None);
        assert_eq!(Kept::from_text("{\"version\": 1}"), None);
        // A window that names no app is left out, and a width that makes no sense is the usual one.
        let kept = Kept::from_text("{\"version\": 1, \"windows\": [{\"title\": \"x\"}, {\"app_id\": \"a\", \"column\": {\"index\": 2, \"width\": -4}}]}").unwrap();
        assert_eq!(kept.windows.len(), 1);
        assert_eq!(kept.windows[0].stand.as_ref().and_then(|s| s.column).map(|c| (c.column, c.width)), Some((2, 0.5)));
    }

    #[test]
    fn a_window_is_matched_by_its_title_and_else_in_order() {
        let slots = vec![slot("rivet-files", "Pictures", 0, 0), slot("rivet-edit", "notes.md", 1, 1), slot("rivet-files", "Music", 0, 2)];
        assert_eq!(pick(&slots, "rivet-files", "Music"), Some(2));
        assert_eq!(pick(&slots, "rivet-files", "Home"), Some(0));
        assert_eq!(pick(&slots, "rivet-edit", ""), Some(1));
        assert_eq!(pick(&slots, "rivet-notes", "Music"), None);
    }

    #[test]
    fn a_command_is_quoted_for_the_shell() {
        assert_eq!(quoted("it's here"), "'it'\\''s here'");
    }
}
