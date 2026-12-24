//! Freezing apps in the background: an app none of whose windows has been in sight for
//! \`freeze_after\` seconds is paused, and goes on the moment one of them shows, takes the focus
//! or is shared. Off unless \`freeze_background\` is on or a window rule says \`freeze=on\`.
//!
//! An app is left running, whatever its rules say, while:
//! - it plays or records sound, or a screen is shared to it (its PipeWire streams that are
//!   running, from \`pw-dump\`; when that can't be asked, nothing is frozen);
//! - it is a media player, or has a window in full screen or one that says it shows a video
//!   or a game;
//! - it is busy: it used more than a little of the processor, or read or wrote more than a
//!   little (a download, a build), since the last look;
//! - one of its windows is being shared;
//! - it is part of the desktop: a client with a shell surface or the lock screen, Xwayland's
//!   bridge, the portal, or Softcore and what it is part of.
//!
//! Pausing uses the cgroup v2 freezer only when the app's systemd unit holds the app and
//! nothing else: a Flatpak sandbox (\`app-flatpak-…\`, \`flatpak-…\`), where everything is that
//! app's, or any other \`app-…\` scope or service whose processes are all the window's process
//! and what it started. A launcher's scope can hold more than that: the shell that started
//! the app, a job in the background, or a tray app with no window that opened this one. The
//! freezer would pause those too, so then the window's process and its children, minus any
//! other app's, are stopped with SIGSTOP through pidfds instead (a process id used again is
//! never signalled), and the rest of the scope keeps running.
//!
//! Which apps are frozen is written to a file in \`$XDG_RUNTIME_DIR\`, and a Softcore that
//! starts after one that crashed thaws them.

use std::collections::{HashMap, HashSet};
use std::os::fd::OwnedFd;
#[cfg(target_os = "linux")]
use std::os::fd::{AsRawFd, FromRawFd};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use smithay::reexports::calloop::RegistrationToken;
use smithay::reexports::calloop::timer::{TimeoutAction, Timer};
use smithay::reexports::wayland_server::Resource;
use smithay::reexports::wayland_server::backend::ClientId;

use crate::state::State;

/// How often apps out of sight are looked at.
const TICK: Duration = Duration::from_secs(5);
/// More than this share of one processor since the last look is busy.
const BUSY_CPU: f64 = 0.03;
/// More than this many bytes a second read or written is busy.
const BUSY_IO: f64 = 256.0 * 1024.0;
/// Sound found playing this long ago is too old to go by.
const AUDIO_STALE: Duration = Duration::from_secs(15);

/// Media players, by their app id: left running even while paused, as a queue may be next.
const MEDIA: &[&str] = &[
    "mpv",
    "*.mpv",
    "vlc",
    "org.videolan.vlc",
    "rivet-cinema",
    "*celluloid*",
    "totem",
    "org.gnome.totem",
    "*haruna*",
    "smplayer",
    "*spotify*",
    "*rhythmbox*",
    "*elisa*",
    "*strawberry*",
    "*clementine*",
    "audacious",
    "*lollypop*",
    "*amberol*",
    "*kodi*",
    "obs",
    "com.obsproject.studio",
    "*shortwave*",
    "*gnome.music*",
    "*decibels*",
    "*showtime*",
];

/// Processes never paused, by the name the kernel keeps (cut to 15 letters).
const PROTECTED: &[&str] = &["softcore", "rivet-shell", "rivet-greeter", "rivet-lockscreen", "Xwayland", "xwayland-satell", "xdg-desktop-por", "pipewire", "pipewire-pulse", "wireplumber", "dbus-daemon", "dbus-broker", "systemd", "rivet-computer-"];

/// What is known about one app (one client) when deciding.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Facts {
    /// In sight, focused or shared now.
    pub seen: bool,
    /// How long since it last was.
    pub hidden_for: Duration,
    /// What its windows' rules say: off if any says off, else on if any says on.
    pub rule: Option<bool>,
    pub enabled: bool,
    pub after: Duration,
    /// Part of the desktop.
    pub protected: bool,
    /// A media player, or a window in full screen or showing a video or a game.
    pub media: bool,
    /// Playing or recording sound, or reading a shared screen; None: couldn't be told.
    pub sound: Option<bool>,
    pub busy: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Running, and staying so (thawed if it was frozen).
    Run,
    /// Out of sight, not long enough yet or busy: looked at again later.
    Wait,
    Freeze,
}

pub fn verdict(f: &Facts) -> Verdict {
    if f.seen || f.protected || f.media || !f.rule.unwrap_or(f.enabled) {
        return Verdict::Run;
    }
    if f.sound != Some(false) {
        return Verdict::Run;
    }
    if f.hidden_for < f.after || f.busy {
        return Verdict::Wait;
    }
    Verdict::Freeze
}

pub fn is_media(app_id: &str) -> bool {
    !app_id.is_empty() && MEDIA.iter().any(|p| crate::config::glob(p, app_id))
}

/// How an app was paused, so it can be let go the same way.
enum Held {
    Group(PathBuf),
    /// Each process stopped: its id and start time (for the ledger), and its pidfd.
    Stopped(Vec<(i32, u64, OwnedFd)>),
}

struct App {
    pid: i32,
    last_seen: Instant,
    /// Processor ticks, and bytes read and written, at the last look.
    usage: Option<(Instant, u64, u64)>,
    busy: bool,
    held: Option<Held>,
}

#[derive(Default)]
struct Sound {
    pids: Option<HashSet<i32>>,
    at: Option<Instant>,
    asking: bool,
}

#[derive(Default)]
pub struct Freezer {
    apps: HashMap<ClientId, App>,
    sound: Arc<Mutex<Sound>>,
    timer: Option<RegistrationToken>,
    ledger: Option<PathBuf>,
}

impl Freezer {
    pub fn frozen(&self, client: &ClientId) -> bool {
        self.apps.get(client).is_some_and(|a| a.held.is_some())
    }

    fn write_ledger(&self) {
        let Some(path) = &self.ledger else { return };
        let mut text = format!("softcore {}\n", std::process::id());
        for app in self.apps.values() {
            match &app.held {
                Some(Held::Group(g)) => text += &format!("group {}\n", g.display()),
                Some(Held::Stopped(procs)) => {
                    for (pid, start, _) in procs {
                        text += &format!("pid {pid} {start}\n");
                    }
                }
                None => {}
            }
        }
        let _ = std::fs::write(path, text);
    }
}

/// Where the list of frozen apps is kept, for the Wayland socket this Softcore made.
fn ledger_path(socket: &str) -> Option<PathBuf> {
    let dir = std::env::var_os("XDG_RUNTIME_DIR")?;
    Some(Path::new(&dir).join(format!("softcore-frozen-{socket}")))
}

/// Thaw what a ledger lists, from this Softcore or one that has gone.
pub fn thaw_ledger(path: &Path) {
    let Ok(text) = std::fs::read_to_string(path) else { return };
    for line in text.lines() {
        let mut w = line.split(' ');
        match (w.next(), w.next(), w.next()) {
            (Some("group"), Some(g), None) => {
                let _ = std::fs::write(Path::new(g).join("cgroup.freeze"), "0");
            }
            (Some("pid"), Some(pid), Some(start)) => {
                if let (Ok(pid), Ok(start)) = (pid.parse::<i32>(), start.parse::<u64>())
                    && start_time(pid) == Some(start)
                    && let Some(fd) = pidfd(pid)
                {
                    signal(&fd, libc::SIGCONT);
                }
            }
            _ => {}
        }
    }
    let _ = std::fs::remove_file(path);
}

/// At start: thaw what a Softcore that stopped without thawing left frozen, and keep a
/// ledger of our own.
pub fn init(state: &mut State) {
    if let Some(dir) = std::env::var_os("XDG_RUNTIME_DIR")
        && let Ok(entries) = std::fs::read_dir(&dir)
    {
        for e in entries.flatten() {
            let name = e.file_name();
            if !name.to_string_lossy().starts_with("softcore-frozen-") {
                continue;
            }
            let owner = std::fs::read_to_string(e.path()).ok().and_then(|t| t.lines().next().and_then(|l| l.strip_prefix("softcore ")).and_then(|p| p.parse::<i32>().ok()));
            if owner.is_none_or(|p| p == std::process::id() as i32 || !alive(p)) {
                thaw_ledger(&e.path());
            }
        }
    }
    state.freezer.ledger = ledger_path(&state.socket);
    // A panic thaws everything too: a frozen app with no Softcore to wake it is stuck.
    if let Some(path) = state.freezer.ledger.clone() {
        let before = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            thaw_ledger(&path);
            before(info);
        }));
    }
    refresh(state);
}

/// Softcore is leaving: wake every app and drop the ledger.
pub fn leave(state: &mut State) {
    thaw_all(state);
    if let Some(path) = &state.freezer.ledger {
        let _ = std::fs::remove_file(path);
    }
}

/// Let every frozen app go: Softcore is leaving, or freezing was turned off.
pub fn thaw_all(state: &mut State) {
    let ids: Vec<ClientId> = state.freezer.apps.iter().filter(|(_, a)| a.held.is_some()).map(|(id, _)| id.clone()).collect();
    for id in ids {
        thaw(state, &id);
    }
}

/// Linux only: elsewhere there are no pidfds or cgroups to pause an app safely with.
fn wanted(state: &State) -> bool {
    cfg!(target_os = "linux") && (state.config.freeze_background || state.config.rules.iter().any(|r| r.freeze == Some(true)))
}

/// After every batch of events: wake any frozen app that is in sight again, note what is in
/// sight, and keep the timer going while freezing is wanted.
pub fn refresh(state: &mut State) {
    let want = wanted(state);
    if !want && state.freezer.apps.is_empty() {
        return;
    }
    let seen = seen_clients(state);
    let now = Instant::now();
    let mut wake = Vec::new();
    for id in &seen {
        if let Some(app) = state.freezer.apps.get_mut(id) {
            app.last_seen = now;
            app.usage = None;
            if app.held.is_some() {
                wake.push(id.clone());
            }
        }
    }
    for id in wake {
        thaw(state, &id);
    }
    if !want {
        thaw_all(state);
        state.freezer.apps.clear();
        if let Some(t) = state.freezer.timer.take() {
            state.handle.remove(t);
        }
        return;
    }
    if state.freezer.timer.is_none() {
        state.freezer.timer = state
            .handle
            .insert_source(Timer::from_duration(TICK), |_, _, state| {
                tick(state);
                TimeoutAction::ToDuration(TICK)
            })
            .ok();
    }
}

/// The clients with a window in sight, focused or being shared, or in the window switcher.
fn seen_clients(state: &State) -> HashSet<ClientId> {
    let mut ids = HashSet::new();
    let client_of = |id: &crate::layout::WinId| state.wins.get(id).and_then(|w| w.window.toplevel()).and_then(|t| t.wl_surface().client()).map(|c| c.id());
    for output in &state.outputs {
        let size = State::output_size(output);
        let area = crate::layout::Rect::new(0, 0, size.w, size.h);
        for t in state.tiles(output) {
            if !t.hidden && t.rect.intersects(&area) {
                ids.extend(client_of(&t.id));
            }
        }
    }
    if let Some(id) = state.layout.active_window() {
        ids.extend(client_of(&id));
    }
    if let Some(focus) = state.seat.get_keyboard().and_then(|k| k.current_focus()) {
        ids.extend(focus.client().map(|c| c.id()));
    }
    for cast in &state.casts.list {
        if let crate::capture::Source::Window(id) = &cast.source {
            ids.extend(client_of(id));
        }
    }
    if let Some(s) = &state.switcher {
        for c in &s.cards {
            ids.extend(client_of(&c.id));
        }
    }
    ids
}

/// Clients that are part of the desktop: shell surfaces and the lock screen.
fn desktop_clients(state: &State) -> HashSet<ClientId> {
    let mut ids = HashSet::new();
    for o in &state.outputs {
        for l in smithay::desktop::layer_map_for_output(o).layers() {
            ids.extend(l.wl_surface().client().map(|c| c.id()));
        }
    }
    for (_, s) in &state.lock.surfaces {
        ids.extend(s.wl_surface().client().map(|c| c.id()));
    }
    ids
}

/// Every few seconds while freezing is wanted: decide for each app out of sight.
fn tick(state: &mut State) {
    if !wanted(state) {
        return;
    }
    use smithay::reexports::wayland_protocols::wp::content_type::v1::server::wp_content_type_v1::Type as ContentType;
    use smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel;
    use smithay::wayland::content_type::ContentTypeSurfaceCachedState;

    // Each client's windows, as rule, media and full screen.
    #[derive(Default)]
    struct Windows {
        rule: Option<bool>,
        media: bool,
    }
    let mut clients: HashMap<ClientId, (smithay::reexports::wayland_server::Client, Windows)> = HashMap::new();
    for win in state.wins.values() {
        let Some(top) = win.window.toplevel() else { continue };
        let Some(client) = top.wl_surface().client() else { continue };
        let (_, app_id) = State::title_and_app_id(&win.window);
        let full = top.with_committed_state(|s| s.is_some_and(|s| s.states.contains(xdg_toplevel::State::Fullscreen)));
        let shows = smithay::wayland::compositor::with_states(top.wl_surface(), |d| *d.cached_state.get::<ContentTypeSurfaceCachedState>().current().content_type());
        let entry = &mut clients.entry(client.id()).or_insert_with(|| (client.clone(), Windows::default())).1;
        entry.media |= full || win.windowed || is_media(&app_id) || matches!(shows, ContentType::Video | ContentType::Game);
        entry.rule = match (entry.rule, win.rule.freeze) {
            (Some(false), _) | (_, Some(false)) => Some(false),
            (a, b) => a.or(b),
        };
    }
    // Apps whose windows have all closed are let go and forgotten.
    let gone: Vec<ClientId> = state.freezer.apps.keys().filter(|id| !clients.contains_key(*id)).cloned().collect();
    for id in gone {
        thaw(state, &id);
        state.freezer.apps.remove(&id);
    }
    let seen = seen_clients(state);
    let desktop = desktop_clients(state);
    let now = Instant::now();
    let own = std::process::id() as i32;
    let pids: HashMap<ClientId, i32> = clients.iter().filter_map(|(id, (c, _))| c.get_credentials(&state.dh).ok().map(|cr| (id.clone(), cr.pid))).collect();
    let all_pids: HashSet<i32> = pids.values().copied().collect();
    let after = Duration::from_secs(state.config.freeze_after.into());
    let sound = {
        let s = state.freezer.sound.lock().unwrap();
        s.at.filter(|at| now.duration_since(*at) < AUDIO_STALE).and(s.pids.clone())
    };
    let mut ask_sound = false;
    let mut changed = false;
    for (id, (_, w)) in &clients {
        let Some(&pid) = pids.get(id) else { continue };
        let app = state.freezer.apps.entry(id.clone()).or_insert_with(|| App { pid, last_seen: now, usage: None, busy: false, held: None });
        if seen.contains(id) {
            app.last_seen = now;
        }
        let hidden_for = now.duration_since(app.last_seen);
        let others: HashSet<i32> = all_pids.iter().copied().filter(|p| *p != pid).collect();
        let procs = if app.held.is_none() { tree_of(pid, &others) } else { Vec::new() };
        let protected = desktop.contains(id) || pid <= 1 || pid == own || (app.held.is_none() && procs.first() != Some(&pid)) || ancestors(own).contains(&pid) || comm(pid).is_some_and(|c| PROTECTED.contains(&c.as_str()));
        // Busy since the last look, only measured once it might be frozen.
        if app.held.is_none() && !seen.contains(id) && hidden_for + TICK >= after {
            let (cpu, io) = usage(&procs);
            app.busy = match app.usage {
                Some((at, c0, i0)) => {
                    let secs = now.duration_since(at).as_secs_f64().max(0.001);
                    let hz = unsafe { libc::sysconf(libc::_SC_CLK_TCK) }.max(1) as f64;
                    (cpu.saturating_sub(c0) as f64 / hz / secs) > BUSY_CPU || (io.saturating_sub(i0) as f64 / secs) > BUSY_IO
                }
                None => true,
            };
            app.usage = Some((now, cpu, io));
            ask_sound = true;
        }
        let facts = Facts {
            seen: seen.contains(id),
            hidden_for,
            rule: w.rule,
            enabled: state.config.freeze_background,
            after,
            protected,
            media: w.media,
            // A frozen app plays nothing; PipeWire is only asked about apps still running.
            sound: if app.held.is_some() { Some(false) } else { sound.as_ref().map(|s| procs.iter().any(|p| s.contains(p))) },
            busy: app.busy,
        };
        tracing::trace!("freeze: process {pid}: {facts:?}");
        match verdict(&facts) {
            Verdict::Freeze if app.held.is_none() => {
                app.held = hold(pid, &procs, &others);
                if app.held.is_some() {
                    tracing::debug!("froze the app with process {pid}");
                    changed = true;
                }
            }
            Verdict::Run if app.held.is_some() => {
                let id = id.clone();
                thaw(state, &id);
            }
            _ => {}
        }
    }
    if changed {
        state.freezer.write_ledger();
    }
    if ask_sound {
        ask_for_sound(&state.freezer.sound);
    }
}

/// Wake one app, however it was paused.
fn thaw(state: &mut State, id: &ClientId) {
    let Some(app) = state.freezer.apps.get_mut(id) else { return };
    match app.held.take() {
        Some(Held::Group(g)) => {
            let _ = std::fs::write(g.join("cgroup.freeze"), "0");
        }
        Some(Held::Stopped(fds)) => {
            for (_, _, fd) in &fds {
                signal(fd, libc::SIGCONT);
            }
        }
        None => return,
    }
    app.usage = None;
    app.busy = false;
    tracing::debug!("woke the app with process {}", app.pid);
    state.freezer.write_ledger();
}

/// Pause an app: its cgroup when that holds the app alone, else its processes one by one.
fn hold(pid: i32, procs: &[i32], others: &HashSet<i32>) -> Option<Held> {
    if let Some(group) = own_group(pid, procs, others)
        && std::fs::write(group.join("cgroup.freeze"), "1").is_ok()
    {
        return Some(Held::Group(group));
    }
    // The start time is read after the pidfd is open, so it is that process's.
    let held: Vec<(i32, u64, OwnedFd)> = procs.iter().filter_map(|p| pidfd(*p).and_then(|fd| start_time(*p).map(|s| (*p, s, fd)))).collect();
    if held.is_empty() {
        return None;
    }
    for (_, _, fd) in &held {
        signal(fd, libc::SIGSTOP);
    }
    Some(Held::Stopped(held))
}

/// The cgroup the process is in, when freezing it pauses this app and nothing else (see the
/// top of this file): a systemd scope or service named for an app, holding no other client, no
/// protected process and not Softcore, and, unless it is a Flatpak sandbox, nothing but
/// \`tree\`, the process and what it started.
fn own_group(pid: i32, tree: &[i32], others: &HashSet<i32>) -> Option<PathBuf> {
    let text = std::fs::read_to_string(format!("/proc/{pid}/cgroup")).ok()?;
    let rel = text.lines().find_map(|l| l.strip_prefix("0::"))?;
    let leaf = rel.rsplit('/').next()?;
    let dir = Path::new("/sys/fs/cgroup").join(rel.trim_start_matches('/'));
    let own = std::process::id() as i32;
    let members = group_procs(&dir);
    let fine = members.iter().all(|p| *p != own && !others.contains(p) && comm(*p).is_none_or(|c| !PROTECTED.contains(&c.as_str())));
    (fine && group_is_the_app(leaf, pid, &members, tree) && dir.join("cgroup.freeze").exists()).then_some(dir)
}

/// Whether a unit's processes are one app alone: a Flatpak sandbox holding the process, or an
/// app's scope or service holding only the process and what it started.
pub fn group_is_the_app(leaf: &str, pid: i32, members: &[i32], tree: &[i32]) -> bool {
    if !app_unit(leaf) || !members.contains(&pid) {
        return false;
    }
    flatpak_unit(leaf) || members.iter().all(|p| tree.contains(p))
}

/// A Flatpak sandbox's unit: everything in it is the one app's, its helpers (bwrap,
/// xdg-dbus-proxy) included.
fn flatpak_unit(leaf: &str) -> bool {
    leaf.starts_with("app-flatpak-") || leaf.starts_with("flatpak-")
}

/// A unit systemd made for one app: \`app-…\` scopes and services (launchers and Flatpak's
/// \`app-flatpak-…\`), and the older \`flatpak-…\` scopes.
pub fn app_unit(leaf: &str) -> bool {
    (leaf.starts_with("app-") || leaf.starts_with("flatpak-")) && (leaf.ends_with(".scope") || leaf.ends_with(".service")) && !leaf.contains("softcore") && !leaf.contains("rivet-shell") && !leaf.contains("portal")
}

/// Every process in a cgroup and the ones beneath it.
fn group_procs(dir: &Path) -> Vec<i32> {
    let mut out: Vec<i32> = std::fs::read_to_string(dir.join("cgroup.procs")).map(|t| t.lines().filter_map(|l| l.trim().parse().ok()).collect()).unwrap_or_default();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for e in entries.flatten() {
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                out.extend(group_procs(&e.path()));
            }
        }
    }
    out
}

/// Each process's parent, from /proc.
fn parents() -> HashMap<i32, i32> {
    let mut map = HashMap::new();
    let Ok(entries) = std::fs::read_dir("/proc") else { return map };
    for e in entries.flatten() {
        let Some(pid) = e.file_name().to_str().and_then(|n| n.parse::<i32>().ok()) else { continue };
        if let Some(ppid) = stat_fields(pid).and_then(|f| f.get(1).and_then(|p| p.parse().ok())) {
            map.insert(pid, ppid);
        }
    }
    map
}

/// A process and everything it started, leaving out other apps and protected processes, and
/// everything they started.
pub fn tree_of(pid: i32, others: &HashSet<i32>) -> Vec<i32> {
    tree_in(pid, others, &parents(), &|p| comm(p).is_some_and(|c| PROTECTED.contains(&c.as_str())))
}

pub fn tree_in(pid: i32, others: &HashSet<i32>, parents: &HashMap<i32, i32>, protected: &dyn Fn(i32) -> bool) -> Vec<i32> {
    if !parents.contains_key(&pid) || protected(pid) {
        return Vec::new();
    }
    let mut children: HashMap<i32, Vec<i32>> = HashMap::new();
    for (c, p) in parents {
        children.entry(*p).or_default().push(*c);
    }
    let mut out = vec![pid];
    let mut i = 0;
    while i < out.len() {
        let mut kids = children.get(&out[i]).cloned().unwrap_or_default();
        kids.sort();
        for k in kids {
            if !others.contains(&k) && !protected(k) && !out.contains(&k) {
                out.push(k);
            }
        }
        i += 1;
    }
    out
}

fn ancestors(pid: i32) -> Vec<i32> {
    let mut out = Vec::new();
    let mut p = pid;
    while let Some(pp) = stat_fields(p).and_then(|f| f.get(1).and_then(|p| p.parse::<i32>().ok())) {
        if pp <= 0 || out.contains(&pp) {
            break;
        }
        out.push(pp);
        p = pp;
    }
    out
}

/// /proc/PID/stat's fields after the name: state is 0, the parent 1, utime 11, stime 12,
/// the start time 19.
fn stat_fields(pid: i32) -> Option<Vec<String>> {
    let text = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let rest = &text[text.rfind(')')? + 1..];
    Some(rest.split_whitespace().map(str::to_string).collect())
}

fn start_time(pid: i32) -> Option<u64> {
    stat_fields(pid)?.get(19)?.parse().ok()
}

fn alive(pid: i32) -> bool {
    Path::new(&format!("/proc/{pid}")).exists()
}

fn comm(pid: i32) -> Option<String> {
    std::fs::read_to_string(format!("/proc/{pid}/comm")).ok().map(|c| c.trim_end().to_string())
}

/// Processor ticks, and bytes read and written, of some processes together.
fn usage(procs: &[i32]) -> (u64, u64) {
    let (mut cpu, mut io) = (0u64, 0u64);
    for p in procs {
        if let Some(f) = stat_fields(*p) {
            cpu += f.get(11).and_then(|v| v.parse::<u64>().ok()).unwrap_or(0) + f.get(12).and_then(|v| v.parse::<u64>().ok()).unwrap_or(0);
        }
        if let Ok(text) = std::fs::read_to_string(format!("/proc/{p}/io")) {
            for l in text.lines() {
                if let Some(v) = l.strip_prefix("rchar: ").or_else(|| l.strip_prefix("wchar: ")) {
                    io += v.trim().parse::<u64>().unwrap_or(0);
                }
            }
        }
    }
    (cpu, io)
}

#[cfg(target_os = "linux")]
fn pidfd(pid: i32) -> Option<OwnedFd> {
    let fd = unsafe { libc::syscall(libc::SYS_pidfd_open, pid, 0) };
    // Safety: a new descriptor, owned by nothing else.
    (fd >= 0).then(|| unsafe { OwnedFd::from_raw_fd(fd as i32) })
}

#[cfg(target_os = "linux")]
fn signal(fd: &OwnedFd, sig: i32) {
    unsafe {
        libc::syscall(libc::SYS_pidfd_send_signal, fd.as_raw_fd(), sig, std::ptr::null::<libc::siginfo_t>(), 0);
    }
}

/// No pidfds: nothing is ever paused (see `wanted`), so there is nothing to wake either.
#[cfg(not(target_os = "linux"))]
fn pidfd(_: i32) -> Option<OwnedFd> {
    None
}

#[cfg(not(target_os = "linux"))]
fn signal(_: &OwnedFd, _: i32) {}

/// Ask PipeWire, on a thread of its own, which processes have streams running.
fn ask_for_sound(sound: &Arc<Mutex<Sound>>) {
    {
        let mut s = sound.lock().unwrap();
        if s.asking || s.at.is_some_and(|at| at.elapsed() < TICK) {
            return;
        }
        s.asking = true;
    }
    let sound = sound.clone();
    let _ = std::thread::Builder::new().name("freeze-sound".into()).spawn(move || {
        // Softcore doesn't wait for what it starts (SIGCHLD is ignored), so the answer is
        // whatever pw-dump printed, read to its end, and only taken when it's whole JSON.
        let pids = std::process::Command::new("pw-dump")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .spawn()
            .ok()
            .and_then(|mut child| {
                let mut out = Vec::new();
                let read = child.stdout.take().map(|mut s| std::io::Read::read_to_end(&mut s, &mut out));
                let _ = child.wait();
                read?.ok()?;
                serde_json::from_slice::<serde_json::Value>(&out).ok()
            })
            .map(|v| streaming_pids(&v));
        let mut s = sound.lock().unwrap();
        if pids.is_none() && s.pids.is_some() {
            tracing::warn!("couldn't ask PipeWire what is playing; apps aren't frozen until it answers");
        }
        s.pids = pids;
        s.at = Some(Instant::now());
        s.asking = false;
    });
}

/// From \`pw-dump\`: the processes behind streams that are running (sound played or recorded,
/// a shared screen read).
pub fn streaming_pids(dump: &serde_json::Value) -> HashSet<i32> {
    let objects = dump.as_array().map(Vec::as_slice).unwrap_or_default();
    let mut client_pid: HashMap<u64, i32> = HashMap::new();
    for o in objects {
        if o["type"] == "PipeWire:Interface:Client" {
            let props = &o["info"]["props"];
            let pid = props["application.process.id"].as_str().and_then(|p| p.parse().ok()).or_else(|| props["application.process.id"].as_i64().map(|p| p as i32)).or_else(|| props["pipewire.sec.pid"].as_i64().map(|p| p as i32));
            if let (Some(id), Some(pid)) = (o["id"].as_u64(), pid) {
                client_pid.insert(id, pid);
            }
        }
    }
    let mut out = HashSet::new();
    for o in objects {
        if o["type"] != "PipeWire:Interface:Node" || o["info"]["state"] != "running" {
            continue;
        }
        let props = &o["info"]["props"];
        if !props["media.class"].as_str().is_some_and(|c| c.starts_with("Stream/")) {
            continue;
        }
        let client = props["client.id"].as_u64().or_else(|| o["info"]["client-id"].as_u64());
        if let Some(pid) = client.and_then(|c| client_pid.get(&c)) {
            out.insert(*pid);
        }
        if let Some(pid) = props["application.process.id"].as_str().and_then(|p| p.parse().ok()).or_else(|| props["application.process.id"].as_i64().map(|p| p as i32)) {
            out.insert(pid);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hidden() -> Facts {
        Facts { seen: false, hidden_for: Duration::from_secs(600), rule: None, enabled: true, after: Duration::from_secs(120), protected: false, media: false, sound: Some(false), busy: false }
    }

    #[test]
    fn an_idle_app_out_of_sight_long_enough_is_frozen() {
        assert_eq!(verdict(&hidden()), Verdict::Freeze);
        assert_eq!(verdict(&Facts { hidden_for: Duration::from_secs(30), ..hidden() }), Verdict::Wait);
        assert_eq!(verdict(&Facts { busy: true, ..hidden() }), Verdict::Wait);
    }

    #[test]
    fn what_keeps_an_app_running() {
        for f in [Facts { seen: true, ..hidden() }, Facts { protected: true, ..hidden() }, Facts { media: true, ..hidden() }, Facts { sound: Some(true), ..hidden() }, Facts { sound: None, ..hidden() }, Facts { enabled: false, ..hidden() }] {
            assert_eq!(verdict(&f), Verdict::Run, "{f:?}");
        }
    }

    #[test]
    fn a_rule_says_otherwise_but_never_over_what_must_run() {
        assert_eq!(verdict(&Facts { enabled: false, rule: Some(true), ..hidden() }), Verdict::Freeze);
        assert_eq!(verdict(&Facts { enabled: true, rule: Some(false), ..hidden() }), Verdict::Run);
        assert_eq!(verdict(&Facts { rule: Some(true), media: true, ..hidden() }), Verdict::Run);
        assert_eq!(verdict(&Facts { rule: Some(true), sound: Some(true), ..hidden() }), Verdict::Run);
        assert_eq!(verdict(&Facts { rule: Some(true), protected: true, ..hidden() }), Verdict::Run);
    }

    #[test]
    fn media_players_by_app_id() {
        for id in ["mpv", "org.videolan.VLC", "rivet-cinema", "io.github.celluloid_player.Celluloid", "com.spotify.Client", "com.obsproject.Studio"] {
            assert!(is_media(id), "{id}");
        }
        for id in ["", "obsidian", "org.mozilla.firefox", "rivet-files"] {
            assert!(!is_media(id), "{id}");
        }
    }

    #[test]
    fn only_an_apps_own_unit_is_frozen_whole() {
        assert!(app_unit("app-flatpak-org.mozilla.firefox-12345.scope"));
        assert!(app_unit("app-rivet-files@a1b2.service") && app_unit("flatpak-org.gimp.GIMP-99.scope"));
        for leaf in ["session-2.scope", "softcore-session.target", "app-softcore@x.service", "app-rivet-shell@x.service", "xdg-desktop-portal.service", "app.slice", "app-x.slice", "init.scope"] {
            assert!(!app_unit(leaf), "{leaf}");
        }
    }

    #[test]
    fn a_scope_is_frozen_whole_only_when_it_holds_the_app_alone() {
        let scope = "app-foot-1234.scope";
        // The window's process and what it started.
        assert!(group_is_the_app(scope, 10, &[10, 11, 12], &[10, 11, 12]));
        // The shell that launched it and a job in the background are in the scope too: no.
        assert!(!group_is_the_app(scope, 10, &[7, 8, 10], &[10]));
        // A tray app with no window that opened this one: no.
        assert!(!group_is_the_app("app-tray@ab12.service", 21, &[20, 21], &[21]));
        // A Flatpak sandbox is the app's whole, its bwrap and dbus proxy included.
        assert!(group_is_the_app("app-flatpak-org.gimp.GIMP-99.scope", 33, &[30, 31, 32, 33], &[33]));
        assert!(group_is_the_app("flatpak-org.gimp.GIMP-99.scope", 33, &[30, 33], &[33]));
        // Not a unit of the app's, or not holding the process.
        assert!(!group_is_the_app("session-2.scope", 10, &[10], &[10]));
        assert!(!group_is_the_app(scope, 10, &[11], &[10, 11]));
    }

    #[test]
    fn a_tree_leaves_out_other_apps_and_the_desktop() {
        // 10 is a terminal; 11 its shell, 12 a build in it; 13 another app started from the
        // shell, with 14 under it; 15 a portal it started.
        let parents: HashMap<i32, i32> = [(10, 1), (11, 10), (12, 11), (13, 11), (14, 13), (15, 10), (20, 1)].into();
        let others: HashSet<i32> = [13].into();
        let tree = tree_in(10, &others, &parents, &|p| p == 15);
        assert_eq!(tree, vec![10, 11, 12]);
        assert!(tree_in(15, &HashSet::new(), &parents, &|p| p == 15).is_empty());
        assert!(tree_in(99, &HashSet::new(), &parents, &|_| false).is_empty());
    }

    #[test]
    fn sound_and_shared_screens_come_from_running_streams() {
        let dump: serde_json::Value = serde_json::from_str(
            r#"[
            {"id": 40, "type": "PipeWire:Interface:Client", "info": {"props": {"application.process.id": "4242", "pipewire.sec.pid": 4242}}},
            {"id": 41, "type": "PipeWire:Interface:Client", "info": {"props": {"pipewire.sec.pid": 5151}}},
            {"id": 42, "type": "PipeWire:Interface:Client", "info": {"props": {"application.process.id": "6161"}}},
            {"id": 50, "type": "PipeWire:Interface:Node", "info": {"state": "running", "props": {"media.class": "Stream/Output/Audio", "client.id": 40}}},
            {"id": 51, "type": "PipeWire:Interface:Node", "info": {"state": "running", "props": {"media.class": "Stream/Input/Video", "client.id": 41}}},
            {"id": 52, "type": "PipeWire:Interface:Node", "info": {"state": "suspended", "props": {"media.class": "Stream/Output/Audio", "client.id": 42}}},
            {"id": 53, "type": "PipeWire:Interface:Node", "info": {"state": "running", "props": {"media.class": "Audio/Sink", "client.id": 42}}}
        ]"#,
        )
        .unwrap();
        assert_eq!(streaming_pids(&dump), [4242, 5151].into());
    }

    /// A real process, stopped and woken through a pidfd, and the ledger that thaws it after a
    /// Softcore that froze it is gone.
    #[test]
    fn a_stopped_process_is_woken_from_the_ledger() {
        let mut child = std::process::Command::new("sleep").arg("30").spawn().unwrap();
        let pid = child.id() as i32;
        let state_of = |pid: i32| stat_fields(pid).and_then(|f| f.first().cloned()).unwrap_or_default();
        let held = hold(pid, &[pid], &HashSet::new()).expect("held");
        assert!(matches!(held, Held::Stopped(_)));
        let wait = |want: &str| {
            (0..100).any(|_| {
                std::thread::sleep(Duration::from_millis(10));
                state_of(pid) == want
            })
        };
        assert!(wait("T"), "stopped: {}", state_of(pid));
        let ledger = std::env::temp_dir().join(format!("softcore-frozen-test-{}", std::process::id()));
        std::fs::write(&ledger, format!("softcore 999999999\npid {pid} {}\npid {pid} 1\n", start_time(pid).unwrap())).unwrap();
        thaw_ledger(&ledger);
        assert!(wait("S"), "woken: {}", state_of(pid));
        assert!(!ledger.exists());
        let _ = child.kill();
        let _ = child.wait();
    }
}
