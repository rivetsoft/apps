//! `rivet-shell lock`: the lock screen, its own program (as swaylock and hyprlock are), so the
//! session stays locked even if the shell stops. The screen itself (session lock, the face,
//! its look) is rivet-lockscreen's, shared with Rivet Greeter; this side gives it the person's
//! settings, checks the password with PAM (auth.rs), and tells the shell and logind it's locked,
//! and Rivet Lockbox, which gets the accepted password to unlock the keyring with (keyring.rs).
//!
//! If it dies while locked, the compositor keeps the screens locked; the shell starts it again
//! (it sees $XDG_RUNTIME_DIR/rivet-shell.locked still there). SIGUSR1 unlocks (what
//! `loginctl unlock-session` asks of the shell). `rivet-shell lock --preview` shows it over the
//! desktop without locking (Escape leaves), to try the look and the password safely.
//!
//! It never locks with a password check it can't trust (auth::trusted): it says why in a
//! notification and exits with `EXIT_UNTRUSTED`, before anything is locked.

use rivet_i18n::t;
use std::path::PathBuf;
use std::sync::atomic::Ordering;

use rivet_lockscreen::screen::{self, Mode, Screen};

use crate::config::Settings;

/// Left in the runtime directory while the screens are locked by this program.
pub fn marker() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("rivet-shell.locked")
}

/// Whether this person's lock screen left its mark: an ordinary file of their own. Where the
/// mark is in /tmp (no runtime folder), someone else's file there says nothing.
pub fn marked() -> bool {
    use std::os::unix::fs::MetadataExt;
    std::fs::symlink_metadata(marker()).is_ok_and(|m| m.is_file() && m.uid() == unsafe { libc::getuid() })
}

/// Exit codes the shell tells apart.
pub const EXIT_TAKEN: u8 = screen::EXIT_TAKEN;
/// It wouldn't lock: the system's password check can't be trusted.
pub const EXIT_UNTRUSTED: u8 = 3;

/// The person's picture: ~/.face, else AccountsService's.
pub(crate) fn avatar(login: &str) -> Option<eframe::egui::ColorImage> {
    rivet_lockscreen::avatar(&faces(login))
}

/// The person's picture's file, when there is one.
pub(crate) fn avatar_path(login: &str) -> Option<PathBuf> {
    faces(login).into_iter().find(|p| p.is_file())
}

fn faces(login: &str) -> Vec<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    vec![home.join(".face"), home.join(".face.icon"), rivet_lockscreen::accounts_face(login)]
}

/// Lock the session (or, with `preview`, only show the lock screen) until the password is given.
pub fn run(preview: bool) -> std::process::ExitCode {
    crate::guard::log_panics();
    if let Err(why) = crate::auth::trusted() {
        eprintln!("rivet-shell lock: not locking: {}", why.detail(crate::auth::service()));
        tell(t!("lock-cant-lock-the-screen"), why.says());
        return std::process::ExitCode::from(EXIT_UNTRUSTED);
    }
    let s = Settings::load();
    let login = crate::auth::login_name();
    let me = rivet_lockscreen::Person { name: crate::sys::user_name(), look: s.lock_look(), wallpaper: (!s.wallpaper.is_empty()).then(|| PathBuf::from(&s.wallpaper)), faces: faces(&login), session: Vec::new(), login };
    let screen = Screen {
        mode: if preview { Mode::Preview } else { Mode::Lock },
        people: vec![me],
        sessions: Vec::new(),
        check: |user, pw, _| {
            let ok = crate::auth::check(user, pw);
            // The same password unlocks the keyring's login collection, when it's that one's too.
            if ok.is_ok() {
                crate::keyring::unlock_with(pw);
            }
            ok
        },
        on_locked,
        app_id: "rivet-shell-lock",
        title: "Rivet Shell",
    };
    match screen::run(screen) {
        Ok(code) => std::process::ExitCode::from(code),
        Err(e) => {
            eprintln!("rivet-shell lock: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}

/// A notification that stays until it's dismissed.
fn tell(summary: &str, body: &str) {
    let Ok(c) = zbus::blocking::Connection::session() else { return };
    let mut hints = std::collections::HashMap::<&str, zbus::zvariant::Value>::new();
    hints.insert("urgency", zbus::zvariant::Value::U8(2));
    let _ = c.call_method(Some("org.freedesktop.Notifications"), "/org/freedesktop/Notifications", Some("org.freedesktop.Notifications"), "Notify", &("Rivet Shell", 0u32, "system-lock-screen", summary, body, Vec::<&str>::new(), hints, 0i32));
}

/// The screens locked or unlocked: the mark the shell looks for, and logind's hint for other
/// programs that ask it.
fn on_locked(on: bool) {
    if on {
        crate::keyring::screen_locked();
        // Never through a link: with no runtime folder the mark is in /tmp, where anyone could
        // leave one pointing at a file of this person's.
        use std::{io::Write, os::unix::fs::OpenOptionsExt};
        if let Ok(mut f) = std::fs::File::options().write(true).create(true).truncate(true).custom_flags(libc::O_NOFOLLOW).open(marker()) {
            let _ = f.write_all(std::process::id().to_string().as_bytes());
        }
    } else {
        let _ = std::fs::remove_file(marker());
    }
    std::thread::spawn(move || {
        if let Ok(c) = zbus::blocking::Connection::system() {
            let _ = c.call_method(Some("org.freedesktop.login1"), "/org/freedesktop/login1/session/auto", Some("org.freedesktop.login1.Session"), "SetLockedHint", &(on,));
        }
    });
}

/// `rivet-shell lock --screenshot FILE`: the lock screen over the demo wallpaper, with made-up
/// state. Hooks: RIVET_LOCK_TYPED=N (dots), RIVET_LOCK_ERROR=1 (a wrong password),
/// RIVET_LOCK_CONFIRM=1 (Shut Down asking for a second click), and the rest in
/// rivet_lockscreen::shot; RIVET_SHELL_THEME, RIVET_SHELL_ACCENT, RIVET_SHELL_SECONDARY and
/// RIVET_SHELL_TERTIARY (colors like e07aab), RIVET_SHELL_RADIUS (the corners, in points) and
/// RIVET_SHELL_WALL (a picture to show instead of the made-up wallpaper).
pub fn screenshot(path: PathBuf) -> std::process::ExitCode {
    crate::config::NO_SAVE.store(true, Ordering::Relaxed);
    let mut s = Settings::default();
    if let Ok(t) = std::env::var("RIVET_SHELL_THEME") {
        s.theme = if t == "light" { rivet_look::theme::Mode::Light } else { rivet_look::theme::Mode::Dark };
    }
    if let Some(c) = std::env::var("RIVET_SHELL_ACCENT").ok().and_then(|h| u32::from_str_radix(h.trim_start_matches('#'), 16).ok()) {
        s.accent = [(c >> 16) as u8, (c >> 8) as u8, c as u8];
        s.follow_desktop_colors = false;
    }
    let color = |k: &str| std::env::var(k).ok().and_then(|h| u32::from_str_radix(h.trim_start_matches('#'), 16).ok()).map(|c| [(c >> 16) as u8, (c >> 8) as u8, c as u8]);
    s.secondary = color("RIVET_SHELL_SECONDARY").or(s.secondary);
    s.tertiary = color("RIVET_SHELL_TERTIARY").or(s.tertiary);
    if let Some(r) = std::env::var("RIVET_SHELL_RADIUS").ok().and_then(|r| r.parse::<f32>().ok()) {
        s.look.radius = Some(r);
    }
    rivet_lockscreen::shot::run(path, s.lock_look(), false, std::env::var_os("RIVET_SHELL_WALL").map(PathBuf::from));
    std::process::ExitCode::SUCCESS
}
