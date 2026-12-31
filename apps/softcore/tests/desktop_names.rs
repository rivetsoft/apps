//! The desktop Softcore says it is to what it starts, end to end: a headless Softcore started
//! the way the Rivetsoft session starts it (rivetsoft-session: XDG_CURRENT_DESKTOP=Rivetsoft:softcore,
//! XDG_SESSION_DESKTOP=rivetsoft) keeps those names; started on its own, or in a window of
//! another desktop, it is softcore.
//!
//! Not run by default (it starts a compositor). Run it with:
//!
//!     cargo test -p softcore --test desktop_names -- --ignored

use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// What a program Softcore starts is told, started with `current` and `session` as the desktop.
fn told(runtime: &Path, current: Option<&str>, session: Option<&str>) -> (String, String) {
    let _ = std::fs::remove_dir_all(runtime);
    std::fs::create_dir_all(runtime.join("home")).unwrap();
    std::fs::set_permissions(runtime, std::os::unix::fs::PermissionsExt::from_mode(0o700)).unwrap();
    std::fs::write(runtime.join("settings"), "xwayland = false\nanimations = false\n").unwrap();
    let out = runtime.join("told");
    let mut c = Command::new(env!("CARGO_BIN_EXE_softcore"));
    c.args(["--headless", "--size", "640x400", "--spawn"])
        .arg(format!("printf '%s\\n%s\\n' \"$XDG_CURRENT_DESKTOP\" \"$XDG_SESSION_DESKTOP\" > '{0}.new' && mv '{0}.new' '{0}'", out.display()))
        .env("XDG_RUNTIME_DIR", runtime)
        .env("HOME", runtime.join("home"))
        .env("XDG_STATE_HOME", runtime.join("state"))
        .env("XDG_DATA_HOME", runtime.join("data"))
        .env("XDG_CONFIG_HOME", runtime.join("config"))
        .env("XDG_DATA_DIRS", runtime.join("none"))
        .env("SOFTCORE_CONFIG", runtime.join("settings"))
        .env("SOFTCORE_SESSION", runtime.join("session"))
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("DISPLAY")
        .env_remove("SOFTCORE_SOCKET")
        .env_remove("DBUS_SESSION_BUS_ADDRESS")
        .env_remove("XDG_CURRENT_DESKTOP")
        .env_remove("XDG_SESSION_DESKTOP")
        .stdout(Stdio::null())
        .stdin(Stdio::null());
    if let Some(d) = current {
        c.env("XDG_CURRENT_DESKTOP", d);
    }
    if let Some(s) = session {
        c.env("XDG_SESSION_DESKTOP", s);
    }
    let mut child = c.spawn().expect("couldn't start softcore");
    let deadline = Instant::now() + Duration::from_secs(40);
    while !out.exists() {
        assert!(Instant::now() < deadline, "what Softcore started never said what it was told");
        std::thread::sleep(Duration::from_millis(50));
    }
    unsafe { libc::kill(child.id() as i32, libc::SIGTERM) };
    let _ = child.wait();
    let text = std::fs::read_to_string(&out).unwrap();
    let mut lines = text.lines().map(String::from);
    (lines.next().unwrap_or_default(), lines.next().unwrap_or_default())
}

#[test]
#[ignore = "starts a headless Softcore; run with --ignored"]
fn the_rivetsoft_session_keeps_its_names() {
    let runtime = std::env::temp_dir().join(format!("softcore-desktop-names-{}", std::process::id()));
    let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
    assert_eq!(told(&runtime, Some("Rivetsoft:softcore"), Some("rivetsoft")), pair("Rivetsoft:softcore", "rivetsoft"));
    // greetd's initial session sets neither; the launcher does, and a login manager reading the
    // entry sets only XDG_CURRENT_DESKTOP from its DesktopNames.
    assert_eq!(told(&runtime, Some("Rivetsoft:softcore"), None), pair("Rivetsoft:softcore", "rivetsoft"));
    assert_eq!(told(&runtime, None, None), pair("softcore", "softcore"));
    assert_eq!(told(&runtime, Some("GNOME"), Some("gnome")), pair("softcore", "softcore"));
    let _ = std::fs::remove_dir_all(&runtime);
}
