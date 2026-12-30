//! The login screen's side of the shell. The greeter itself is its own program now, Rivet
//! Greeter (`rivet-greeter`); the shell only leaves each person's wallpaper and look in the
//! folder it reads (rivet_lockscreen::handoff) whenever they change.
//!
//! `rivet-shell greeter`, which Rivet Shell 0.1.2 was itself, keeps working so no one's greetd
//! settings break: it runs rivet-greeter with the same words when it's installed, and the same
//! login screen from here (rivet_lockscreen::greet) when it isn't.

use rivet_i18n::t;
use std::path::PathBuf;

use crate::config::Settings;

pub fn dir() -> PathBuf {
    rivet_lockscreen::handoff::dir()
}

/// Leave this person's wallpaper, look, name, picture and session for the greeter, on a thread
/// (the picture takes a moment). `colors`: the accent, secondary and tertiary as shown now, so
/// colors made from the wallpaper reach the greeter too. Nothing happens without the folder.
pub fn publish(s: &Settings, colors: [[u8; 3]; 3]) {
    if !dir().is_dir() {
        return;
    }
    let pinned = s.greeter_session.clone();
    if !s.greeter_follow {
        // The look stays as it was left; the desktop chosen in Settings still counts.
        std::thread::spawn(move || leave_pinned(&pinned));
        return;
    }
    let mut look = s.lock_look();
    look.accent = colors[0];
    look.secondary = Some(colors[1]);
    look.tertiary = Some(colors[2]);
    let wallpaper = PathBuf::from(s.matugen_picture());
    let wallpaper = (!left_already(&wallpaper)).then_some(wallpaper);
    let name = crate::sys::user_name();
    std::thread::spawn(move || {
        // The lowest priority, so a wallpaper fading in on screen keeps its frames while this
        // makes the greeter's copy. Only Linux sets it per thread; FreeBSD's would be the shell's.
        #[cfg(target_os = "linux")]
        unsafe {
            libc::setpriority(libc::PRIO_PROCESS, libc::gettid() as libc::id_t, 19)
        };
        let _ = rivet_lockscreen::handoff::publish(&look, &name, wallpaper.as_deref());
        leave_pinned(&pinned);
    });
}

fn leave_pinned(session: &str) {
    if !session.is_empty() {
        let _ = rivet_lockscreen::handoff::leave_session(session);
    }
}

/// This wallpaper, as it is on disk now, was the last one left for the greeter: when only the
/// colors changed (matugen's answer comes after the wallpaper), its copy isn't made again.
fn left_already(wallpaper: &std::path::Path) -> bool {
    static LAST: std::sync::Mutex<Option<(PathBuf, Option<std::time::SystemTime>)>> = std::sync::Mutex::new(None);
    let now = (wallpaper.to_path_buf(), std::fs::metadata(wallpaper).and_then(|m| m.modified()).ok());
    let Ok(mut last) = LAST.lock() else { return false };
    if last.as_ref() == Some(&now) {
        return true;
    }
    *last = Some(now);
    false
}

/// Rivet Greeter: beside this program, else on the path.
fn rivet_greeter() -> Option<PathBuf> {
    let beside = std::env::current_exe().ok().and_then(|p| Some(p.parent()?.join("rivet-greeter")));
    let path = std::env::var_os("PATH").unwrap_or_else(|| "/usr/local/bin:/usr/bin".into());
    beside.into_iter().chain(std::env::split_paths(&path).map(|d| d.join("rivet-greeter"))).find(|p| p.is_file())
}

/// `rivet-shell greeter [WORDS]`: `rivet-greeter [WORDS]` when it's installed, else the login
/// screen (or `--setup`) from here. greetd's account has nobody's own folders on its path, and a
/// Rivet Shell put in /usr/local/bin by hand has no Rivet Greeter beside it, so this is what
/// keeps a login screen set up with 0.1.2 starting.
pub fn run(args: &[String]) -> std::process::ExitCode {
    if let Some(greeter) = rivet_greeter() {
        use std::os::unix::process::CommandExt;
        let e = std::process::Command::new(&greeter).args(args).exec();
        eprintln!("{}", t!("cli-greeter-fallback", path = greeter.display().to_string(), error = e.to_string()));
    }
    match args.first().map(String::as_str) {
        None => match rivet_lockscreen::greet("rivet-greeter", "Rivet Shell") {
            Ok(code) => std::process::ExitCode::from(code),
            Err(e) => {
                eprintln!("rivet-shell greeter: {e}");
                std::process::ExitCode::FAILURE
            }
        },
        Some("--setup") => setup(),
        Some(other) => {
            eprintln!("{}", t!("cli-greeter-unknown", word = format!("{other:?}")));
            std::process::ExitCode::FAILURE
        }
    }
}

/// `sudo rivet-shell greeter --setup` without Rivet Greeter: what 0.1.2 did, the shared folder
/// each person's session leaves its wallpaper and look in, and greetd's line.
fn setup() -> std::process::ExitCode {
    use std::os::unix::fs::PermissionsExt;
    let root = dir();
    if let Err(e) = std::fs::create_dir_all(&root).and_then(|_| std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o1777))) {
        eprintln!("{}", t!("cli-greeter-no-folder", path = root.display().to_string(), error = e.to_string()));
        return std::process::ExitCode::FAILURE;
    }
    let here = std::env::current_exe().ok();
    let real = here.as_ref().and_then(|p| std::fs::canonicalize(p).ok());
    let me = if real.is_some() && ["/usr/bin/rivet-shell", "/usr/local/bin/rivet-shell"].iter().any(|p| std::fs::canonicalize(p).ok() == real) { "rivet-shell".to_string() } else { here.map(|p| p.to_string_lossy().into_owned()).unwrap_or_else(|| "rivet-shell".into()) };
    let me = if me.contains(' ') { format!("'{me}'") } else { me };
    println!("{}\n\n{}\n\n[default_session]\ncommand = \"cage -s -- {me} greeter\"\nuser = \"greeter\"\n\n{}", t!("cli-greeter-made", path = root.display().to_string()), t!("cli-greeter-config", file = "/etc/greetd/config.toml"), t!("cli-greeter-after"));
    std::process::ExitCode::SUCCESS
}
