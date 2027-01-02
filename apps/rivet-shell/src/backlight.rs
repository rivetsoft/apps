//! The built-in screen's brightness on Linux. The level is read from the kernel. It's set through
//! logind, which lets the session on screen do it without root, and by brightnessctl where logind
//! can't (an older one, or none). With neither, the computer counts as having no brightness to
//! set, so its slider and panel item stay away. FreeBSD's is in freebsd.rs.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::sync::mpsc::{Receiver, Sender, channel};

use zbus::blocking::Connection;
use zbus::zvariant::{OwnedValue, Structure};

const LOGIND: &str = "org.freedesktop.login1";
/// The caller's own session, or the person's when the shell runs as a service of theirs.
const SESSION: &str = "/org/freedesktop/login1/session/auto";
const SESSION_IFACE: &str = "org.freedesktop.login1.Session";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Change {
    To(u32),
    Up,
    Down,
}

impl Change {
    /// The level after this change, in the screen's own steps.
    fn from(self, now: u32, max: u32) -> u32 {
        let percent = |p: u32| ((max as u64 * p as u64 + 50) / 100) as u32;
        let step = percent(5).max(1);
        let to = match self {
            Change::To(p) => percent(p.min(100)),
            Change::Up => now.saturating_add(step),
            Change::Down => now.saturating_sub(step),
        };
        // Never quite dark: a black screen can't be turned back up by looking at it.
        to.clamp(percent(1).clamp(1, max), max)
    }
}

struct Screen {
    name: String,
    now: u32,
    max: u32,
}

struct Backlight {
    /// Where the kernel lists the screens (`/sys/class/backlight`).
    screens: PathBuf,
    /// The system bus, where logind can set a brightness.
    logind: Option<Connection>,
    /// Where programs are looked for.
    path: OsString,
}

impl Backlight {
    fn new(screens: PathBuf, bus: Option<Connection>, path: OsString) -> Backlight {
        Backlight { screens, logind: bus.filter(logind_can), path }
    }

    fn screen(&self) -> Option<Screen> {
        let dir = std::fs::read_dir(&self.screens).ok()?.flatten().next()?.path();
        let get = |f: &str| std::fs::read_to_string(dir.join(f)).ok()?.trim().parse::<u32>().ok();
        let (now, max) = (get("brightness")?, get("max_brightness").filter(|m| *m > 0)?);
        Some(Screen { name: dir.file_name()?.to_str()?.to_string(), now, max })
    }

    fn tool(&self) -> Option<PathBuf> {
        std::env::split_paths(&self.path).map(|d| d.join("brightnessctl")).find(|p| p.is_file())
    }

    fn level(&self) -> Option<u32> {
        let s = self.screen()?;
        (self.logind.is_some() || self.tool().is_some()).then(|| (s.now as f64 / s.max as f64 * 100.0).round() as u32)
    }

    fn set(&self, screen: &Screen, value: u32) -> Result<(), String> {
        let refused = match &self.logind {
            Some(bus) => match bus.call_method(Some(LOGIND), SESSION, Some(SESSION_IFACE), "SetBrightness", &("backlight", screen.name.as_str(), value)) {
                Ok(_) => return Ok(()),
                Err(e) => format!("logind: {e}"),
            },
            None => "logind can't set it".to_string(),
        };
        let Some(tool) = self.tool() else { return Err(refused) };
        let ran = Command::new(tool).args(["-q", "-c", "backlight", "-d", &screen.name, "set", &value.to_string()]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
        match ran {
            Ok(s) if s.success() => Ok(()),
            Ok(s) => Err(format!("{refused}; brightnessctl: {s}")),
            Err(e) => Err(format!("{refused}; brightnessctl: {e}")),
        }
    }

    /// Make one change and those waiting behind it, as one: a slider asks faster than a screen
    /// answers.
    fn change(&self, first: Change, waiting: &Receiver<Change>) -> Result<(), String> {
        let Some(s) = self.screen() else { return Ok(()) };
        let value = waiting.try_iter().fold(first.from(s.now, s.max), |v, c| c.from(v, s.max));
        if value == s.now { Ok(()) } else { self.set(&s, value) }
    }
}

/// Whether logind has a brightness to set for this session: it needs a seat (a session over SSH
/// has none), and systemd before 243 has no method for it.
fn logind_can(bus: &Connection) -> bool {
    let seat = crate::sysbus::property::<OwnedValue>(bus, LOGIND, SESSION, SESSION_IFACE, "Seat").ok().and_then(|v| Structure::try_from(v).ok()).and_then(|s| s.fields().first().and_then(|id| id.downcast_ref::<String>().ok()));
    if seat.is_none_or(|id| id.is_empty()) {
        return false;
    }
    let about = crate::sysbus::call(bus, LOGIND, SESSION, "org.freedesktop.DBus.Introspectable", "Introspect", &());
    about.ok().and_then(|m| m.body().deserialize::<String>().ok()).is_some_and(|xml| xml.contains("\"SetBrightness\""))
}

fn here() -> &'static Backlight {
    static HERE: OnceLock<Backlight> = OnceLock::new();
    HERE.get_or_init(|| Backlight::new("/sys/class/backlight".into(), crate::upower::system(), std::env::var_os("PATH").unwrap_or_default()))
}

/// The first screen's brightness in percent, where it can be set.
pub fn brightness() -> Option<u32> {
    here().level()
}

pub fn set_brightness(pct: u32) {
    ask(Change::To(pct));
}

pub fn change_brightness(up: bool) {
    ask(if up { Change::Up } else { Change::Down });
}

/// Hand a change to the one thread that makes them, in order.
fn ask(change: Change) {
    static TO: OnceLock<Sender<Change>> = OnceLock::new();
    let to = TO.get_or_init(|| {
        let (tx, rx) = channel();
        let _ = std::thread::Builder::new().name("rivet-shell brightness".into()).spawn(move || {
            while let Ok(first) = rx.recv() {
                if let Err(e) = here().change(first, &rx) {
                    eprintln!("rivet-shell: couldn't change the brightness: {e}");
                }
            }
        });
        tx
    });
    let _ = to.send(change);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use std::sync::atomic::{AtomicU32, Ordering};
    use zbus::blocking::MessageIterator;
    use zbus::zvariant::{ObjectPath, Value};

    /// A folder of this test's own, with a screen at 500 of 1000 in it.
    struct Desk(PathBuf);

    impl Desk {
        fn new() -> Desk {
            static N: AtomicU32 = AtomicU32::new(0);
            let d = std::env::temp_dir().join(format!("rivet-backlight-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
            let screen = d.join("screens/test_backlight");
            std::fs::create_dir_all(&screen).unwrap();
            std::fs::create_dir_all(d.join("bin")).unwrap();
            std::fs::write(screen.join("brightness"), "500\n").unwrap();
            std::fs::write(screen.join("max_brightness"), "1000\n").unwrap();
            Desk(d)
        }

        fn screens(&self) -> PathBuf {
            self.0.join("screens")
        }

        /// A brightnessctl that writes down how it was run.
        fn with_tool(self) -> Desk {
            // Written by another program: a test starting one meanwhile would hold the file open
            // for writing, and then it can't be run.
            let script = format!("#!/bin/sh\necho \"$@\" >> '{}'\n", self.0.join("ran").display());
            let ok = Command::new("sh").args(["-c", "printf '%s' \"$1\" > brightnessctl && chmod 755 brightnessctl", "sh", &script]).current_dir(self.0.join("bin")).status().unwrap();
            assert!(ok.success());
            self
        }

        fn ran(&self) -> String {
            std::fs::read_to_string(self.0.join("ran")).unwrap_or_default()
        }

        fn backlight(&self, bus: Option<Connection>) -> Backlight {
            Backlight::new(self.screens(), bus, self.0.join("bin").into())
        }
    }

    impl Drop for Desk {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[derive(Clone, Copy, PartialEq)]
    enum Login {
        Active,
        /// Another session is on screen.
        Away,
        NoSeat,
        /// systemd before 243.
        Old,
    }

    /// A fake logind on `bus`, whose SetBrightness writes the screen's file as the real one does.
    fn fake_logind(bus: &crate::testbus::Bus, screens: &Path, login: Login) {
        let (conn, screens) = (bus.connect(), screens.to_path_buf());
        let calls = MessageIterator::from(&conn);
        conn.request_name(LOGIND).unwrap();
        std::thread::spawn(move || {
            for msg in calls.flatten() {
                let h = msg.header();
                if h.message_type() != zbus::message::Type::MethodCall {
                    continue;
                }
                assert_eq!(h.path().map(|p| p.as_str()), Some(SESSION));
                let _ = match h.member().map(|m| m.as_str()) {
                    Some("Get") => {
                        let seat = if login == Login::NoSeat { ("", ObjectPath::try_from("/").unwrap()) } else { ("seat0", ObjectPath::try_from("/org/freedesktop/login1/seat/seat0").unwrap()) };
                        conn.reply(&h, &(Value::from(seat),))
                    }
                    Some("Introspect") => conn.reply(&h, &(if login == Login::Old { "<node/>" } else { "<node><method name=\"SetBrightness\"/></node>" },)),
                    Some("SetBrightness") if login == Login::Active => {
                        let (class, name, value): (String, String, u32) = msg.body().deserialize().unwrap();
                        assert_eq!(class, "backlight");
                        std::fs::write(screens.join(name).join("brightness"), format!("{value}\n")).unwrap();
                        conn.reply(&h, &())
                    }
                    Some("SetBrightness") => conn.reply_error(&h, "org.freedesktop.login1.NotInControl", &"Session is not in foreground, refusing."),
                    _ => conn.reply_error(&h, "org.freedesktop.DBus.Error.UnknownMethod", &"No such method"),
                };
            }
        });
    }

    /// Changes as the shell's thread makes them: the first with the rest waiting behind it.
    fn make(b: &Backlight, changes: &[Change]) -> Result<(), String> {
        let (tx, rx) = channel();
        changes[1..].iter().for_each(|c| tx.send(*c).unwrap());
        b.change(changes[0], &rx)
    }

    #[test]
    fn levels_keep_to_the_screens_steps() {
        assert_eq!((Change::To(50).from(1, 937), Change::To(100).from(1, 937), Change::To(300).from(1, 937)), (469, 937, 937));
        assert_eq!((Change::Up.from(900, 937), Change::Down.from(937, 937)), (937, 890));
        // Never dark, and a screen with few steps still moves by one.
        assert_eq!((Change::To(0).from(500, 1000), Change::Down.from(20, 1000)), (10, 10));
        assert_eq!((Change::Up.from(3, 7), Change::Down.from(3, 7), Change::Down.from(1, 7)), (4, 2, 1));
        assert_eq!(Change::To(100).from(0, u32::MAX), u32::MAX);
    }

    #[test]
    fn logind_sets_the_brightness() {
        let Some(bus) = crate::testbus::Bus::start() else {
            eprintln!("no dbus-daemon: skipped");
            return;
        };
        let desk = Desk::new().with_tool();
        fake_logind(&bus, &desk.screens(), Login::Active);
        let b = desk.backlight(Some(bus.connect()));
        assert_eq!(b.level(), Some(50));
        make(&b, &[Change::To(80)]).unwrap();
        assert_eq!(b.level(), Some(80));
        make(&b, &[Change::Down, Change::Down, Change::To(30), Change::Up]).unwrap();
        assert_eq!(b.level(), Some(35));
        assert_eq!(desk.ran(), "", "brightnessctl isn't needed");
    }

    #[test]
    fn brightnessctl_sets_it_where_logind_doesnt() {
        let desk = Desk::new().with_tool();
        let b = desk.backlight(None);
        assert_eq!(b.level(), Some(50));
        make(&b, &[Change::Up]).unwrap();
        assert_eq!(desk.ran(), "-q -c backlight -d test_backlight set 550\n");
        for login in [Login::Away, Login::NoSeat, Login::Old] {
            let Some(bus) = crate::testbus::Bus::start() else { return };
            let desk = Desk::new().with_tool();
            fake_logind(&bus, &desk.screens(), login);
            let b = desk.backlight(Some(bus.connect()));
            assert_eq!(b.logind.is_some(), login == Login::Away);
            make(&b, &[Change::To(20)]).unwrap();
            assert_eq!(desk.ran(), "-q -c backlight -d test_backlight set 200\n");
        }
    }

    /// This computer's own logind and screen: one step down, and the exact level put back. Run it
    /// with `cargo test -p rivet-shell this_computers -- --ignored --nocapture`.
    #[test]
    #[ignore = "changes this computer's brightness for a moment"]
    fn this_computers_brightness_moves_and_comes_back() {
        let b = Backlight::new("/sys/class/backlight".into(), crate::upower::system(), OsString::new());
        eprintln!("logind can set it: {}, level: {:?}", b.logind.is_some(), b.level());
        let Some(s) = b.screen() else { return };
        let asked = make(&b, &[Change::Down]);
        let moved = b.screen().unwrap().now;
        let back = b.set(&s, s.now);
        eprintln!("{}: {} of {}, down to {moved} ({asked:?}), back to {} ({back:?})", s.name, s.now, s.max, b.screen().unwrap().now);
        assert_eq!(b.screen().unwrap().now, s.now);
        assert!(asked.is_ok() && moved < s.now);
    }

    #[test]
    fn with_neither_there_is_no_brightness_to_set() {
        let desk = Desk::new();
        assert_eq!(desk.backlight(None).level(), None);
        let Some(bus) = crate::testbus::Bus::start() else { return };
        fake_logind(&bus, &desk.screens(), Login::Old);
        assert_eq!(desk.backlight(Some(bus.connect())).level(), None);
        // A session that isn't on screen keeps its slider, and a change says why it failed.
        let Some(bus) = crate::testbus::Bus::start() else { return };
        fake_logind(&bus, &desk.screens(), Login::Away);
        let b = desk.backlight(Some(bus.connect()));
        assert_eq!(b.level(), Some(50));
        assert!(make(&b, &[Change::Down]).unwrap_err().contains("not in foreground"));
    }
}
