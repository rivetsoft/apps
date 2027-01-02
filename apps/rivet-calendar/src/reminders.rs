//! Reminders, shown as desktop notifications whether the window is open or not.
//!
//! `rivet-calendar reminders` is a small program with no window that runs with the session: a
//! systemd user service (`rivet-calendar-reminders.service`, written when the window opens), or,
//! with no systemd or from a build, started by the window itself. One copy runs at a time (a lock
//! in the state folder). It works out when each event's alarms go off (`rivet_cal::alarm`), shows
//! each once with Snooze and Dismiss, and keeps what it showed in
//! `~/.local/state/rivet-calendar/reminders`, so a restart, a second copy or the same event in
//! two calendars never shows one twice. Turning reminders off in Preferences stops it and takes
//! the service away, and so does removing Calendar with Rivet Manager or rivet-tui
//! (`rivet-calendar reminders --remove-service`).
//!
//! It wakes once a minute at most when nothing is due (to see a calendar or the setting
//! changed), and works the alarms out again every half hour by the wall clock, so after a
//! suspend it catches up at once: what went off meanwhile and still matters is shown. When the
//! program is updated under it, it runs the new one; when it's removed, it stops. With no
//! notification service it keeps what's due and tries again each minute.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::Duration as StdDuration;

use chrono::{Datelike, Duration, Local, NaiveDateTime};
use rivet_cal::alarm::{Due, due, still_worth_it};
use rivet_i18n::t;

use crate::settings::Settings;

pub const UNIT: &str = "rivet-calendar-reminders.service";
/// The first line of the unit, so one someone wrote by hand is left alone.
const MADE_BY: &str = "# Made by Rivet Calendar";
/// How long Snooze puts a reminder off.
pub const SNOOZE_MINUTES: i64 = 10;
/// How long what was shown is remembered after it went off.
const KEEP_DAYS: i64 = 8;

fn state_dir() -> PathBuf {
    rivet_xdg::places::state_home().join("rivet-calendar")
}

/// What has been shown, and what's snoozed until when.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shown {
    shown: BTreeMap<String, NaiveDateTime>,
    snoozed: BTreeMap<String, NaiveDateTime>,
}

const STAMP: &str = "%Y%m%dT%H%M%S";

impl Shown {
    /// From the file's lines: `shown` or `snoozed`, a time and a reminder's key, a tab apart.
    fn parse(text: &str) -> Shown {
        let mut s = Shown::default();
        for line in text.lines() {
            let mut parts = line.splitn(3, '\t');
            let (Some(kind), Some(at), Some(key)) = (parts.next(), parts.next(), parts.next()) else { continue };
            let Ok(at) = NaiveDateTime::parse_from_str(at, STAMP) else { continue };
            match kind {
                "shown" => s.shown.insert(key.to_string(), at),
                "snoozed" => s.snoozed.insert(key.to_string(), at),
                _ => None,
            };
        }
        s
    }

    fn text(&self) -> String {
        let line = |kind: &str, (k, at): (&String, &NaiveDateTime)| format!("{kind}\t{}\t{k}\n", at.format(STAMP));
        self.shown.iter().map(|e| line("shown", e)).chain(self.snoozed.iter().map(|e| line("snoozed", e))).collect()
    }
}

/// Which reminders to show when, with what was shown kept in a file.
pub struct Reminders {
    path: PathBuf,
    shown: Shown,
    /// The alarms that go off around now, worked out from the calendars.
    pub upcoming: Vec<Due>,
}

impl Reminders {
    pub fn load(path: PathBuf) -> Reminders {
        let shown = std::fs::read_to_string(&path).map(|t| Shown::parse(&t)).unwrap_or_default();
        Reminders { path, shown, upcoming: Vec::new() }
    }

    /// The reminders to show at `now`: each that went off, isn't shown yet and still matters, and
    /// each snoozed one whose time came.
    pub fn to_show(&self, now: NaiveDateTime) -> Vec<Due> {
        self.upcoming
            .iter()
            .filter(|d| match self.shown.snoozed.get(&d.key) {
                Some(until) => *until <= now,
                None => !self.shown.shown.contains_key(&d.key) && still_worth_it(d, now),
            })
            .cloned()
            .collect()
    }

    /// It's been shown: written down at once, so another copy or a restart doesn't show it.
    pub fn mark_shown(&mut self, key: &str, now: NaiveDateTime) {
        self.shown.snoozed.remove(key);
        self.shown.shown.insert(key.to_string(), now);
        self.save(now);
    }

    pub fn snooze(&mut self, key: &str, until: NaiveDateTime) {
        self.shown.snoozed.insert(key.to_string(), until);
        self.save(until);
    }

    /// When something is next to be shown.
    pub fn next(&self, now: NaiveDateTime) -> Option<NaiveDateTime> {
        let alarms = self.upcoming.iter().filter(|d| d.at > now && !self.shown.shown.contains_key(&d.key)).map(|d| d.at);
        alarms.chain(self.shown.snoozed.values().copied()).min()
    }

    fn save(&mut self, now: NaiveDateTime) {
        let keep = now - Duration::days(KEEP_DAYS);
        self.shown.shown.retain(|_, at| *at > keep);
        self.shown.snoozed.retain(|_, at| *at > keep);
        if let Some(dir) = self.path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = rivet_cal::store::write_atomic(&self.path, &self.shown.text());
    }
}

/// The lock one copy holds while it runs. Let go of when the program ends.
fn lock() -> Option<std::fs::File> {
    use std::os::fd::AsRawFd;
    let dir = state_dir();
    std::fs::create_dir_all(&dir).ok()?;
    let f = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(dir.join("reminders.lock")).ok()?;
    // SAFETY: flock on a file descriptor this File owns; it lets go when the File is dropped.
    (unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0).then_some(f)
}

/// Whether a copy is running.
pub fn running() -> bool {
    lock().is_none()
}

/// What the notification service says about a reminder it shows.
enum Said {
    Action(u32, String),
    Closed(u32),
}

const NAME: &str = "org.freedesktop.Notifications";

/// The service's signals about notifications, on a thread of their own.
fn listen(conn: &zbus::blocking::Connection) -> Option<Receiver<Said>> {
    let proxy = zbus::blocking::Proxy::new(conn, NAME, "/org/freedesktop/Notifications", NAME).ok()?;
    let signals = proxy.receive_all_signals().ok()?;
    let (tx, rx) = channel();
    std::thread::Builder::new()
        .name("reminder signals".into())
        .spawn(move || {
            for msg in signals {
                let header = msg.header();
                let said = match header.member().map(|m| m.as_str()) {
                    Some("ActionInvoked") => msg.body().deserialize::<(u32, String)>().ok().map(|(id, key)| Said::Action(id, key)),
                    Some("NotificationClosed") => msg.body().deserialize::<(u32, u32)>().ok().map(|(id, _)| Said::Closed(id)),
                    _ => None,
                };
                if let Some(s) = said
                    && tx.send(s).is_err()
                {
                    break;
                }
            }
        })
        .ok()?;
    Some(rx)
}

/// `rivet-calendar reminders`: show reminders until reminders are turned off.
pub fn run() -> ExitCode {
    let Some(_held) = lock() else { return ExitCode::SUCCESS };
    let mut r = Reminders::load(state_dir().join("reminders"));
    let mut settings = Settings::load();
    let mut watch = rivet_cal::Watch::new(&settings.root());
    // When the alarms were last worked out, by the wall clock: a suspend doesn't move a
    // monotonic clock, and the alarms are on the wall clock.
    let mut worked_out: Option<NaiveDateTime> = None;
    let mut conn: Option<(zbus::blocking::Connection, Receiver<Said>)> = None;
    // The notifications showing: their ids and what they're for.
    let mut showing: BTreeMap<u32, Due> = BTreeMap::new();
    loop {
        let fresh = Settings::load();
        if !fresh.reminders {
            return ExitCode::SUCCESS;
        }
        if fresh.root() != settings.root() || fresh.hidden != settings.hidden {
            watch = rivet_cal::Watch::new(&fresh.root());
            worked_out = None;
        }
        settings = fresh;
        match replaced() {
            Some(Some(exe)) => {
                use std::os::unix::process::CommandExt;
                // The lock is closed on exec, so the new program takes it.
                let err = Command::new(exe).arg("reminders").exec();
                eprintln!("rivet-calendar: {err}");
                return ExitCode::FAILURE;
            }
            Some(None) => return ExitCode::SUCCESS,
            None => {}
        }
        let now = Local::now().naive_local();
        if worked_out.is_none_or(|t| needs_working_out(t, now)) || watch.changed() {
            let store = rivet_cal::Store::open(&settings.root());
            r.upcoming = due(&store, now - Duration::days(1), now + Duration::days(2), &settings.hidden);
            drop(store);
            rivet_kit::mem::alloc::trim_now();
            worked_out = Some(now);
        }
        // The notification service, once there is one (it can start after this does).
        if conn.is_none() {
            conn = zbus::blocking::Connection::session().ok().and_then(|c| Some((c.clone(), listen(&c)?)));
        }
        if let Some((c, _)) = &conn {
            for d in r.to_show(now) {
                match show(c, &d, &settings) {
                    Ok(id) => {
                        r.mark_shown(&d.key, now);
                        showing.insert(id, d);
                    }
                    // Nothing shows notifications yet: tried again in a minute, on the same
                    // connection (a new one would leave its listening thread behind).
                    Err(_) => break,
                }
            }
        }
        let wait = r.next(now).map(|t| (t - now).num_milliseconds().clamp(1000, 60_000)).unwrap_or(60_000);
        let Some((_, rx)) = &conn else {
            std::thread::sleep(StdDuration::from_millis(wait as u64));
            continue;
        };
        match rx.recv_timeout(StdDuration::from_millis(wait as u64)) {
            Ok(Said::Action(id, key)) => {
                if let Some(d) = showing.remove(&id) {
                    match key.as_str() {
                        "snooze" => r.snooze(&d.key, Local::now().naive_local() + Duration::minutes(SNOOZE_MINUTES)),
                        "default" => open(&d),
                        _ => {}
                    }
                }
            }
            Ok(Said::Closed(id)) => {
                showing.remove(&id);
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => conn = None,
        }
    }
}

/// Whether the alarms worked out at `then` need working out again at `now`: after half an hour,
/// or when the clock went back (set back, or another time zone).
fn needs_working_out(then: NaiveDateTime, now: NaiveDateTime) -> bool {
    now < then || now - then > Duration::minutes(30)
}

/// When this program's file was replaced or removed since it started: Some with the new one
/// to run, or Some(None) when it's gone.
fn replaced() -> Option<Option<PathBuf>> {
    let exe = std::env::current_exe().ok()?;
    let path = exe.to_str()?.strip_suffix(" (deleted)")?;
    let new = PathBuf::from(path);
    Some(new.is_file().then_some(new))
}

/// The notification's words: the event, then when it is and where.
pub fn words(d: &Due, clock_24: bool, this_year: i32) -> (String, String) {
    let title = if d.summary.trim().is_empty() { t!("untitled").to_string() } else { d.summary.trim().to_string() };
    let mut body = rivet_cal::face::span_words(d.start, d.end, d.all_day, clock_24, this_year);
    if !d.location.trim().is_empty() {
        body.push('\n');
        body.push_str(d.location.trim());
    }
    (title, body)
}

fn show(conn: &zbus::blocking::Connection, d: &Due, s: &Settings) -> Result<u32, String> {
    let (title, body) = words(d, s.clock_24, Local::now().year());
    rivet_xdg::notify::Note::new("Rivet Calendar", &title).icon("rivet-calendar").desktop_entry("rivet-calendar").body(&body).ms(0).action("default", t!("reminder-open")).action("snooze", t!("reminder-snooze")).action("dismiss", t!("reminder-dismiss")).send_on(conn)
}

/// The event in the window (a click on the reminder).
fn open(d: &Due) {
    if let Ok(exe) = std::env::current_exe() {
        let day = d.start.format("%Y-%m-%d").to_string(); // check-app: allow (a date as --date takes it)
        let _ = Command::new(exe).args(["--date", &day, "--event", &d.uid]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
    }
}

pub fn unit_path() -> PathBuf {
    rivet_xdg::places::config_home().join("systemd/user").join(UNIT)
}

/// The unit's text, running `exe`. A window opened from a reminder is left open when the service
/// stops (`KillMode=process`).
/// A program that's gone keeps it from starting, and one that keeps failing stops being restarted.
pub fn unit_text(exe: &Path) -> String {
    format!(
        "{MADE_BY}. Turning reminders off in its Preferences removes it.\n[Unit]\nDescription=Rivet Calendar reminders\nConditionPathExists={}\nStartLimitIntervalSec=300\nStartLimitBurst=5\n\n[Service]\nType=simple\nExecStart=\"{}\" reminders\nRestart=on-failure\nRestartSec=10\nKillMode=process\n\n[Install]\nWantedBy=default.target\n",
        exe.display(),
        exe.display()
    )
}

fn systemctl(args: &[&str]) -> Result<(), String> {
    let out = Command::new("systemctl").arg("--user").args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped()).output().map_err(|e| e.to_string())?;
    if out.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&out.stderr).trim().to_string()) }
}

/// This program where an install put it: $XDG_BIN_HOME, else ~/.local/bin, when it's there.
fn installed() -> Option<PathBuf> {
    let dir = std::env::var_os("XDG_BIN_HOME").filter(|d| !d.is_empty()).map(PathBuf::from).unwrap_or_else(|| rivet_xdg::places::home().join(".local/bin"));
    Some(dir.join("rivet-calendar")).filter(|p| p.is_file())
}

/// Keep reminders running with the session, or stop them (`on` false). An installed copy uses
/// the service, written again only when it changed; a build, or a computer with no systemd,
/// starts the program on its own. Takes a moment, so called off the window's thread.
pub fn keep(on: bool) {
    if !on {
        remove();
        return;
    }
    if !rivet_xdg::install::is_dev_build()
        && let Some(exe) = installed().or_else(|| std::env::current_exe().ok())
        && service(&exe).is_ok()
    {
        return;
    }
    if !running()
        && let Ok(exe) = std::env::current_exe()
    {
        use std::os::unix::process::CommandExt;
        let _ = Command::new(exe).arg("reminders").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).process_group(0).spawn();
    }
}

fn service(exe: &Path) -> Result<(), String> {
    let path = unit_path();
    let old = std::fs::read_to_string(&path).ok();
    if old.as_deref().is_some_and(|t| !t.starts_with(MADE_BY)) {
        // Someone's own unit: theirs to run.
        return Ok(());
    }
    let text = unit_text(exe);
    if old.as_deref() != Some(text.as_str()) {
        rivet_cal::store::write_atomic(&path, &text).map_err(|e| e.to_string())?;
        systemctl(&["daemon-reload"])?;
        systemctl(&["enable", UNIT])?;
        // Restarted, so a moved program is the one running.
        return systemctl(&["restart", UNIT]);
    }
    systemctl(&["start", UNIT])
}

/// Stop the service and take it away. A copy started on its own stops when it sees
/// reminders are off. Also what Rivet Manager runs before removing Calendar.
pub fn remove() {
    let path = unit_path();
    if std::fs::read_to_string(&path).is_ok_and(|t| t.starts_with(MADE_BY)) {
        let _ = systemctl(&["disable", "--now", UNIT]);
        let _ = std::fs::remove_file(&path);
        let _ = systemctl(&["daemon-reload"]);
    }
}

/// After an install or update: a service that runs another copy runs the installed one.
pub fn repair() {
    if let (Ok(text), Some(exe)) = (std::fs::read_to_string(unit_path()), installed())
        && text.starts_with(MADE_BY)
        && text != unit_text(&exe)
    {
        let _ = service(&exe);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn at(d: u32, h: u32, m: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, d).unwrap().and_hms_opt(h, m, 0).unwrap()
    }

    fn standup(day: u32) -> Due {
        Due { key: format!("standup|202612{day:02}T093000|10"), at: at(day, 9, 20), uid: "standup".into(), summary: "Standup".into(), location: "Room 2".into(), start: at(day, 9, 30), end: at(day, 9, 45), all_day: false }
    }

    fn file(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("rivet-calendar-reminders-{name}-{}", std::process::id()));
        let _ = std::fs::remove_file(&p);
        p
    }

    #[test]
    fn a_reminder_shows_once_even_after_a_restart() {
        let path = file("once");
        let mut r = Reminders::load(path.clone());
        r.upcoming = vec![standup(8), standup(9)];
        assert!(r.to_show(at(8, 9, 19)).is_empty());
        assert_eq!(r.next(at(8, 9, 19)), Some(at(8, 9, 20)));
        let now = r.to_show(at(8, 9, 21));
        assert_eq!(now, [standup(8)]);
        r.mark_shown(&now[0].key, at(8, 9, 21));
        assert!(r.to_show(at(8, 9, 22)).is_empty());
        assert_eq!(r.next(at(8, 9, 22)), Some(at(9, 9, 20)));
        // Started again, as after a restart or by a second copy.
        let mut again = Reminders::load(path.clone());
        again.upcoming = vec![standup(8), standup(9)];
        assert!(again.to_show(at(8, 9, 25)).is_empty());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn a_snoozed_reminder_comes_back_once() {
        let path = file("snooze");
        let mut r = Reminders::load(path.clone());
        r.upcoming = vec![standup(8)];
        r.mark_shown(&standup(8).key, at(8, 9, 20));
        r.snooze(&standup(8).key, at(8, 9, 30));
        assert!(r.to_show(at(8, 9, 29)).is_empty());
        assert_eq!(r.next(at(8, 9, 29)), Some(at(8, 9, 30)));
        let mut again = Reminders::load(path.clone());
        again.upcoming = vec![standup(8)];
        assert_eq!(again.to_show(at(8, 9, 30)), [standup(8)], "a snooze outlasts a restart");
        again.mark_shown(&standup(8).key, at(8, 9, 30));
        assert!(again.to_show(at(8, 9, 31)).is_empty());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn what_was_shown_is_forgotten_after_a_week() {
        let path = file("prune");
        let mut r = Reminders::load(path.clone());
        r.mark_shown("old", at(1, 9, 0));
        r.mark_shown("new", at(12, 9, 0));
        assert_eq!(Shown::parse(&std::fs::read_to_string(&path).unwrap()).shown.keys().collect::<Vec<_>>(), ["new"]);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn the_file_reads_back_as_written() {
        let mut s = Shown::default();
        s.shown.insert("a|20261208T093000|From { by: TimeDelta { secs: -600, nanos: 0 }, from_end: false }".into(), at(8, 9, 20));
        s.snoozed.insert("b".into(), at(8, 9, 30));
        assert_eq!(Shown::parse(&s.text()), s);
        assert_eq!(Shown::parse("nonsense\nshown\tnot-a-time\tk\n"), Shown::default());
    }

    #[test]
    fn the_notification_says_the_event_when_and_where() {
        let (title, body) = words(&standup(8), true, 2026);
        assert_eq!(title, "Standup");
        assert_eq!(body, "Tue, Dec 8 · 09:30–09:45\nRoom 2");
        let (title, _) = words(&Due { summary: " ".into(), ..standup(8) }, true, 2026);
        assert_eq!(title, "Untitled event");
    }

    #[test]
    fn the_service_runs_the_program_and_leaves_opened_windows() {
        let text = unit_text(Path::new("/home/sam/.local/bin/rivet-calendar"));
        assert!(text.starts_with(MADE_BY));
        assert!(text.contains("ExecStart=\"/home/sam/.local/bin/rivet-calendar\" reminders\n"));
        assert!(text.contains("KillMode=process\n") && text.contains("WantedBy=default.target\n"));
        assert!(text.contains("ConditionPathExists=/home/sam/.local/bin/rivet-calendar\n"), "a removed program isn't started again and again");
        assert!(text.contains("StartLimitBurst=5\n"));
    }

    #[test]
    fn alarms_are_worked_out_again_after_a_suspend_or_a_clock_change() {
        assert!(!needs_working_out(at(8, 9, 0), at(8, 9, 29)));
        assert!(needs_working_out(at(8, 9, 0), at(8, 9, 31)));
        assert!(needs_working_out(at(8, 9, 0), at(11, 7, 0)), "woken days later");
        assert!(needs_working_out(at(8, 9, 0), at(8, 8, 0)), "the clock went back");
    }
}
