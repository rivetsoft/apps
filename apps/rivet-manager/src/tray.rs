//! `rivet-manager --tray`: a tray icon (StatusNotifierItem, with a dbusmenu menu: what Rivet
//! Shell, KDE, waybar and the others show) that looks for new releases when it starts and every
//! few hours after, marks itself and sends a notification when there are updates, and can install
//! them all from its menu. Clicking it opens the window. It started when you sign in (an
//! autostart entry), and goes away when the tray is turned off in the window's settings.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use rivet_xdg::tray::{self, Look, Pixmaps, Spec, Tray};
use zbus::blocking::Connection;
use zbus::message::Type as MsgType;
use zbus::zvariant::Value;

use rivet_i18n::t;

use crate::settings::Settings;
use crate::state::{self, Row};
use crate::{local, releases};
use rivet_install::build::{self, Cancel};

/// Only one tray at a time.
pub const BUS_NAME: &str = "io.github.ulinaaron.RivetManager.Tray";

/// Menu rows.
const M_OPEN: i32 = 1;
const M_CHECK: i32 = 2;
const M_UPDATE: i32 = 3;
const M_SYSTEM: i32 = 4;
const M_QUIT: i32 = 5;

enum Cmd {
    Open,
    Check,
    UpdateAll,
    /// Open the window on its System view; true starts the update too.
    OpenSystem(bool),
    /// What the last look for system updates found: its one-line summary, and what tells it from the last one announced.
    System(Option<(String, String)>),
    Quit,
    Checked(Result<(), String>),
    Rows(Vec<Row>),
    Busy(Option<String>),
    UpdatesDone(Vec<String>, Vec<String>),
}

#[derive(Default)]
struct TrayState {
    /// "Rivet Files 0.7.0"…
    updates: Vec<String>,
    /// The system's own updates, where Rivet Manager installs them: "12 updates, 240 MB to download".
    system: Option<String>,
    checking: bool,
    /// What it's installing now.
    busy: Option<String>,
    error: Option<String>,
}

impl TrayState {
    fn tooltip(&self) -> String {
        if let Some(b) = &self.busy {
            return b.clone();
        }
        if self.checking {
            return t!("tray-looking").into();
        }
        if let Some(e) = &self.error {
            return t!("tray-check-failed", error = e.as_str());
        }
        let apps = match self.updates.len() {
            0 => None,
            1 => Some(t!("tray-one-ready", apps = self.updates[0].as_str())),
            n => Some(t!("tray-many-ready", count = n, apps = self.updates.join(", "))),
        };
        let system = self.system.as_ref().map(|s| t!("tray-system-ready", summary = s.as_str()));
        match (apps, system) {
            (None, None) => t!("tray-up-to-date").into(),
            (a, s) => [a, s].into_iter().flatten().collect::<Vec<_>>().join("\n"),
        }
    }
}

/// The icon at a few sizes, as ARGB32 in network byte order (what the protocol wants), and
/// with a dot for "updates are ready".
fn pixmaps(badge: bool) -> Pixmaps {
    [16u32, 22, 24, 32, 48, 64]
        .into_iter()
        .filter_map(|px| {
            let img = rivet_look::icons::render_svg(crate::gui::ICON.desktop().as_bytes(), px)?;
            let mut rgba: Vec<[u8; 4]> = img.pixels.iter().map(|p| p.to_srgba_unmultiplied()).collect();
            if badge {
                draw_badge(&mut rgba, px as usize);
            }
            Some(tray::pixmap(px, &rgba))
        })
        .collect()
}

/// A blue dot with a white ring, in the bottom right corner.
fn draw_badge(px: &mut [[u8; 4]], size: usize) {
    let r = size as f32 * 0.24;
    let (cx, cy) = (size as f32 - r - 0.5, size as f32 - r - 0.5);
    for y in 0..size {
        for x in 0..size {
            let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
            let ring = (r + 0.5 - d).clamp(0.0, 1.0);
            let dot = (r - size as f32 * 0.07 + 0.5 - d).clamp(0.0, 1.0);
            if ring <= 0.0 {
                continue;
            }
            let p = &mut px[y * size + x];
            let blend = |base: [u8; 4], c: [u8; 3], t: f32| -> [u8; 4] {
                let a = base[3] as f32 / 255.0;
                let out_a = t + a * (1.0 - t);
                let mix = |i: usize| {
                    if out_a > 0.0 { ((c[i] as f32 * t + base[i] as f32 * a * (1.0 - t)) / out_a).round() as u8 } else { 0 }
                };
                [mix(0), mix(1), mix(2), (out_a * 255.0).round() as u8]
            };
            *p = blend(*p, [255, 255, 255], ring);
            *p = blend(*p, [0x35, 0x84, 0xe4], dot);
        }
    }
}

impl TrayState {
    /// The menu, as things stand.
    fn rows(&self) -> Vec<tray::Row> {
        let update = match (&self.busy, self.updates.len()) {
            (Some(b), _) => Some(tray::Row::disabled(M_UPDATE, b.clone())),
            (None, 0) => None,
            (None, 1) => Some(tray::Row::item(M_UPDATE, t!("tray-install-one"))),
            (None, n) => Some(tray::Row::item(M_UPDATE, t!("tray-install-many", count = n))),
        };
        let check = if self.checking { t!("tray-looking-menu") } else { t!("tray-check") };
        let mut rows = vec![tray::Row::item(M_OPEN, t!("tray-open")), tray::Row::Item { id: M_CHECK, label: check.into(), enabled: !self.checking && self.busy.is_none() }];
        rows.extend(update);
        if self.system.is_some() {
            rows.push(tray::Row::item(M_SYSTEM, t!("tray-system-update")));
        }
        rows.extend([tray::Row::Separator, tray::Row::item(M_QUIT, t!("tray-quit"))]);
        rows
    }

    fn look(&self) -> Look {
        Look { tooltip: self.tooltip(), attention: !self.updates.is_empty() || self.system.is_some() || self.busy.is_some(), rows: self.rows(), icon: None }
    }
}

/// Signals matching `rule`, each turned into a command by `f`, on a thread of their own.
fn listen(conn: &Connection, rule: zbus::MatchRule<'static>, tx: Sender<Cmd>, f: impl Fn(&zbus::Message) -> Option<Cmd> + Send + 'static) {
    let Ok(it) = zbus::blocking::MessageIterator::for_match_rule(rule, conn, Some(64)) else {
        return;
    };
    let _ = std::thread::Builder::new().name("rivet-manager signals".into()).spawn(move || {
        for m in it.flatten() {
            if let Some(c) = f(&m)
                && tx.send(c).is_err()
            {
                break;
            }
        }
    });
}

/// What's been announced already (so signing in again doesn't say the same thing again).
fn told_file() -> PathBuf {
    rivet_install::paths::cache().join("told")
}

/// When anything that changes the answer last changed: the releases list, the apps kept at a
/// version, the channels and the programs.
pub fn stamp(rows: &[Row]) -> Vec<Option<SystemTime>> {
    let changed = |p: PathBuf| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    let mut out = vec![releases::cache_stamp(), changed(rivet_install::pin::path()), changed(rivet_install::channel::own_path()), changed(crate::settings::path()), changed(rivet_install::build::own_path())];
    out.extend(rows.iter().map(|r| std::fs::metadata(local::bin_home().join(&r.entry.bin)).and_then(|m| m.modified()).ok()));
    out
}

pub fn run() -> ExitCode {
    let s = Settings::load();
    if !s.tray {
        eprintln!("{}", t!("cli-tray-off"));
        return ExitCode::SUCCESS;
    }
    let (tx, rx) = channel::<Cmd>();
    let st: Arc<Mutex<TrayState>> = Arc::default();
    let spec = Spec { bus_name: BUS_NAME, id: "rivet-manager", title: "Rivet Manager", category: "SystemServices", icon: pixmaps(false), attention_icon: pixmaps(true) };
    let clicks = Mutex::new(tx.clone());
    let look = st.lock().map(|s| s.look()).unwrap_or_default();
    let tray = match Tray::start(spec, look, move |e| {
        let c = match e {
            tray::Event::Activate => Cmd::Open,
            tray::Event::SecondaryActivate => Cmd::Check,
            tray::Event::Clicked(M_OPEN) => Cmd::Open,
            tray::Event::Clicked(M_CHECK) => Cmd::Check,
            tray::Event::Clicked(M_UPDATE) => Cmd::UpdateAll,
            tray::Event::Clicked(M_SYSTEM) => Cmd::OpenSystem(false),
            tray::Event::Clicked(M_QUIT) => Cmd::Quit,
            tray::Event::Clicked(_) => return,
        };
        if let Ok(t) = clicks.lock() {
            let _ = t.send(c);
        }
    }) {
        Ok(t) => t,
        Err(tray::StartError::AlreadyRunning) => {
            println!("{}", t!("cli-tray-running"));
            return ExitCode::SUCCESS;
        }
        Err(e) => {
            eprintln!("rivet-manager: {e}");
            return ExitCode::FAILURE;
        }
    };
    if !tray.shown() {
        eprintln!("{}", t!("cli-no-tray"));
    }
    let conn = tray.connection().clone();
    // A click on our notification opens the window.
    let notice: Arc<Mutex<u32>> = Arc::default();
    // The system updates' notification is its own, with an Update button.
    let system_notice: Arc<Mutex<u32>> = Arc::default();
    if let Ok(rule) = zbus::MatchRule::builder().msg_type(MsgType::Signal).interface("org.freedesktop.Notifications").and_then(|b| b.member("ActionInvoked")) {
        let (notice, system_notice) = (notice.clone(), system_notice.clone());
        listen(&conn, rule.build(), tx.clone(), move |m| {
            let (id, action): (u32, String) = m.body().deserialize().ok()?;
            if system_notice.lock().ok().is_some_and(|n| *n == id && id != 0) {
                return Some(Cmd::OpenSystem(action == "update"));
            }
            (notice.lock().ok().is_some_and(|n| *n == id && id != 0)).then_some(Cmd::Open)
        });
    }

    let changed = |st: &Arc<Mutex<TrayState>>| {
        if let Ok(g) = st.lock() {
            tray.show(g.look());
        }
    };

    let cancel = Cancel::default();
    let mut worker: Option<std::thread::JoinHandle<()>> = None;
    let mut rows: Vec<Row> = Vec::new();
    let mut seen = stamp(&rows);
    let mut settings_seen = std::fs::metadata(crate::settings::path()).and_then(|m| m.modified()).ok();
    let mut next_check = Instant::now();
    let mut retries = 0;
    let mut watched_at = Instant::now();
    let mut restart = false;
    let system_env = rivet_install::system::Env::here();
    let mut system_seen = None;
    // What's in the cache already, first (the check may take a while, or fail).
    if let Some((list, _)) = releases::load_cached() {
        let tx = tx.clone();
        std::thread::spawn(move || tx.send(Cmd::Rows(crate::rows(&list, Settings::load().channel))));
    }
    loop {
        let wait = next_check.saturating_duration_since(Instant::now()).min(Duration::from_secs(3));
        let cmd = rx.recv_timeout(wait).ok();
        match cmd {
            Some(Cmd::Open) => open_window(),
            Some(Cmd::OpenSystem(update)) => open_system(update),
            Some(Cmd::System(found)) => {
                if let Ok(mut g) = st.lock() {
                    g.system = found.as_ref().map(|(summary, _)| summary.clone());
                }
                changed(&st);
                match found {
                    Some((summary, signature)) => tell_system(&conn, &summary, &signature, &system_notice),
                    None => close_notice(&conn, &system_notice),
                }
            }
            Some(Cmd::Quit) => {
                // A build stops and puts back what was installed; a download finishes first.
                cancel.cancel();
                break;
            }
            Some(Cmd::Check) => next_check = Instant::now(),
            Some(Cmd::Checked(r)) => {
                if let Ok(mut g) = st.lock() {
                    g.checking = false;
                    g.error = r.as_ref().err().cloned();
                }
                let hours = Settings::load().check_hours;
                next_check = match r {
                    Ok(()) => {
                        retries = 0;
                        if hours == 0 { Instant::now() + Duration::from_secs(365 * 86_400) } else { Instant::now() + Duration::from_secs(hours as u64 * 3600) }
                    }
                    // Not online yet at sign-in, most likely: try again soon, a few times.
                    Err(_) if retries < 5 => {
                        retries += 1;
                        Instant::now() + Duration::from_secs(60 * retries)
                    }
                    Err(_) => Instant::now() + Duration::from_secs(3600),
                };
                changed(&st);
            }
            Some(Cmd::Rows(r)) => {
                rows = r;
                seen = stamp(&rows);
                let list = state::update_names(&rows);
                if let Ok(mut g) = st.lock() {
                    g.updates = list.clone();
                }
                changed(&st);
                tell(&conn, &list, &notice);
            }
            Some(Cmd::Busy(b)) => {
                if let Ok(mut g) = st.lock() {
                    g.busy = b;
                }
                changed(&st);
            }
            Some(Cmd::UpdatesDone(ok, failed)) => {
                if let Ok(mut g) = st.lock() {
                    g.busy = None;
                }
                changed(&st);
                let (summary, body) = if failed.is_empty() { (if ok.len() == 1 { t!("notify-updated").to_string() } else { t!("notify-apps-updated", count = ok.len()) }, ok.join(", ")) } else { (t!("notify-some-failed").to_string(), failed.join("\n")) };
                notify(&conn, &summary, &body, &notice);
                seen = vec![];
            }
            Some(Cmd::UpdateAll) => {
                let busy = st.lock().map(|g| g.busy.is_some()).unwrap_or(true);
                let todo: Vec<Row> = state::updates(&rows).into_iter().cloned().collect();
                if !busy && !todo.is_empty() {
                    let (tx, cancel) = (tx.clone(), cancel.clone());
                    worker = Some(std::thread::spawn(move || update_all(todo, tx, cancel)));
                }
            }
            None => {}
        }
        if Instant::now() >= next_check && !st.lock().map(|g| g.checking).unwrap_or(true) {
            if let Ok(mut g) = st.lock() {
                g.checking = true;
            }
            changed(&st);
            next_check = Instant::now() + Duration::from_secs(365 * 86_400);
            let tx = tx.clone();
            std::thread::spawn(move || {
                let r = releases::check();
                let ok = r.as_ref().map(|_| ()).map_err(Clone::clone);
                if let Ok(list) = r {
                    let _ = tx.send(Cmd::Rows(crate::rows(&list, Settings::load().channel)));
                }
                let _ = tx.send(Cmd::Checked(ok));
            });
            // The system's own updates, where they're Rivet Manager's to install. What it finds
            // is kept in a file the watch below reads, as the window's looks are.
            let env = system_env.clone();
            std::thread::spawn(move || {
                let p = rivet_install::system::platform(&env);
                if rivet_install::system::enabled(&p) {
                    let _ = rivet_install::system::check(&env, &p);
                }
            });
        }
        // Now and then: an app installed, updated or removed (here, in the window or by hand),
        // a check made in the window, the tray turned off.
        if watched_at.elapsed() >= Duration::from_secs(3) {
            watched_at = Instant::now();
            let now_settings = std::fs::metadata(crate::settings::path()).and_then(|m| m.modified()).ok();
            if now_settings != settings_seen {
                settings_seen = now_settings;
                if !Settings::load().tray {
                    break;
                }
            }
            // Rivet Manager was updated (here, in the window or from a terminal): the tray
            // starts again as the new version once nothing is installing.
            if local::replaced() && st.lock().map(|g| g.busy.is_none()).unwrap_or(false) {
                restart = true;
                break;
            }
            // A look for system updates here, in the window or by rivet-tui, or an update done.
            let system_now = rivet_install::system::last_check_stamp(&system_env);
            if system_now != system_seen {
                system_seen = system_now;
                let env = system_env.clone();
                let tx = tx.clone();
                std::thread::spawn(move || {
                    let on = rivet_install::system::enabled(&rivet_install::system::platform(&env));
                    let found = rivet_install::system::last_check(&env).filter(|f| on && !f.changes.is_empty());
                    tx.send(Cmd::System(found.map(|f| (f.summary(), f.signature()))))
                });
            }
            let now = stamp(&rows);
            if now != seen && st.lock().map(|g| g.busy.is_none()).unwrap_or(false) {
                seen = now;
                if let Some((list, _)) = releases::load_cached() {
                    let tx = tx.clone();
                    std::thread::spawn(move || tx.send(Cmd::Rows(crate::rows(&list, Settings::load().channel))));
                }
            }
        }
    }
    drop(tray);
    if let Some(w) = worker {
        let _ = w.join();
    }
    // Removed rather than updated: nothing to start again, so it stays gone.
    if restart && let Some(exe) = local::this_exe().filter(|p| p.is_file()) {
        use std::os::unix::process::CommandExt;
        drop(conn);
        let err = std::process::Command::new(exe).arg("--tray").exec();
        eprintln!("rivet-manager: couldn't start the new tray: {err}");
    }
    ExitCode::SUCCESS
}

/// Install every update in turn, saying which one it's on.
fn update_all(todo: Vec<Row>, tx: Sender<Cmd>, cancel: Cancel) {
    let (mut ok, mut failed) = (Vec::new(), Vec::new());
    for r in &todo {
        let Some((rel, v)) = r.update() else { continue };
        if cancel.asked() {
            break;
        }
        let busy = if build::wanted(&r.entry.id) { t!("tray-building", app = r.entry.title.as_str()) } else { t!("tray-updating", app = r.entry.title.as_str()) };
        let _ = tx.send(Cmd::Busy(Some(busy)));
        let saw = r.installed.as_ref().and_then(|i| i.version.as_ref());
        match build::or_download(&r.entry, rel, saw, &|_| {}, &cancel).and_then(|_| crate::install::list_on_login(&r.entry, &|_| {})) {
            Ok(()) => ok.push(format!("{} {}", r.entry.title, v.short())),
            Err(e) => failed.push(format!("{}: {e}", r.entry.title)),
        }
    }
    let _ = tx.send(Cmd::UpdatesDone(ok, failed));
}

/// A notification about updates not mentioned before.
fn tell(conn: &Connection, list: &[String], notice: &Arc<Mutex<u32>>) {
    if list.is_empty() || !Settings::load().notify {
        return;
    }
    let told: HashSet<String> = std::fs::read_to_string(told_file()).unwrap_or_default().lines().map(String::from).collect();
    if list.iter().all(|u| told.contains(u)) {
        return;
    }
    let p = told_file();
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = std::fs::write(&p, list.join("\n") + "\n");
    let summary = if list.len() == 1 { t!("notify-one-update").to_string() } else { t!("notify-many-updates", count = list.len()) };
    notify(conn, &summary, &list.join(", "), notice);
}

/// A notification about system updates not mentioned before, with a button that starts them.
fn tell_system(conn: &Connection, summary: &str, signature: &str, notice: &Arc<Mutex<u32>>) {
    let file = rivet_install::paths::cache().join("system/told");
    if !Settings::load().notify || std::fs::read_to_string(&file).is_ok_and(|t| t == signature) {
        return;
    }
    if let Some(d) = file.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = std::fs::write(&file, signature);
    notify_with(conn, t!("notify-system"), summary, notice, &["default", t!("notify-open"), "update", t!("notify-system-update")]);
}

fn close_notice(conn: &Connection, notice: &Arc<Mutex<u32>>) {
    let id = notice.lock().map(|mut n| std::mem::take(&mut *n)).unwrap_or(0);
    if id != 0 {
        let _ = conn.call_method(Some("org.freedesktop.Notifications"), "/org/freedesktop/Notifications", Some("org.freedesktop.Notifications"), "CloseNotification", &id);
    }
}

fn notify(conn: &Connection, summary: &str, body: &str, notice: &Arc<Mutex<u32>>) {
    notify_with(conn, summary, body, notice, &["default", t!("notify-open")]);
}

/// `actions` is each button's id, then its label.
fn notify_with(conn: &Connection, summary: &str, body: &str, notice: &Arc<Mutex<u32>>, actions: &[&str]) {
    let replaces = notice.lock().map(|n| *n).unwrap_or(0);
    let hints: HashMap<&str, Value> = HashMap::from([("desktop-entry", Value::from("rivet-manager"))]);
    let reply = conn.call_method(Some("org.freedesktop.Notifications"), "/org/freedesktop/Notifications", Some("org.freedesktop.Notifications"), "Notify", &("Rivet Manager", replaces, "rivet-manager", summary, body, actions.to_vec(), hints, -1i32));
    if let Ok(m) = reply
        && let Ok(id) = m.body().deserialize::<u32>()
        && let Ok(mut n) = notice.lock()
    {
        *n = id;
    }
}

/// The window on its System view, starting the update when `update` says so.
fn open_system(update: bool) {
    if let Some(exe) = local::this_exe() {
        let _ = std::process::Command::new(exe).arg(if update { "--system-update" } else { "--system" }).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().map(|mut c| std::thread::spawn(move || c.wait()));
    }
}

/// The window, as its own program (it says so and quits when one is open already).
pub fn open_window() {
    if let Some(exe) = local::this_exe() {
        let entry = crate::catalog::known().into_iter().find(|e| e.kind == crate::catalog::Kind::Manager);
        if let Some(e) = entry {
            let _ = local::open(&crate::catalog::Entry { open_args: Vec::new(), ..e }, &exe);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icons_and_menu() {
        let p = pixmaps(true);
        assert_eq!(p.len(), 6);
        let (w, h, data) = &p[3];
        assert_eq!((*w, *h, data.len()), (32, 32, 32 * 32 * 4));
        // The badge's corner is opaque blue-ish.
        let i = ((32 - 6) * 32 + (32 - 6)) * 4;
        assert_eq!(data[i], 255);
        assert!(data[i + 3] > data[i + 1]);
        let st = TrayState { updates: vec!["Rivet Files 0.7.0".into(), "Rivet Notes 0.2.0".into()], ..Default::default() };
        let rows = st.rows();
        assert_eq!(rows.len(), 5);
        assert_eq!(rows[2], tray::Row::item(M_UPDATE, t!("tray-install-many", count = 2)));
        assert_eq!(st.tooltip(), t!("tray-many-ready", count = 2, apps = "Rivet Files 0.7.0, Rivet Notes 0.2.0"));
        assert!(st.look().attention);
        // With nothing to install, there's no row for it.
        assert_eq!(TrayState::default().rows().len(), 4);
        // System updates get a row and a line of their own.
        let st = TrayState { system: Some("12 updates, 240 MB to download".into()), ..Default::default() };
        assert_eq!(st.rows()[2], tray::Row::item(M_SYSTEM, t!("tray-system-update")));
        assert_eq!(st.tooltip(), t!("tray-system-ready", summary = "12 updates, 240 MB to download"));
        assert!(st.look().attention);
    }
}
