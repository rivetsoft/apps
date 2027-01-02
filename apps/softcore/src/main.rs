//! Softcore: the scrolling-tiling Wayland compositor for the Rivet desktop.

mod access;
mod app_shortcuts;
mod appearance;
mod backend;
mod blur;
mod candidates;
mod capture;
#[cfg(target_os = "linux")]
mod cast;
#[cfg(not(target_os = "linux"))]
#[path = "cast_none.rs"]
mod cast;
mod chord;
mod clip;
mod color;
mod config;
mod cursor;
mod desktop;
mod devices;
mod effects;
mod float;
mod foreign;
mod freeze;
mod fx;
mod gamma;
mod gestures;
mod glass;
mod handlers;
mod host;
mod idle_hold;
mod input;
mod install;
mod ipc;
mod keyboard;
mod layout;
mod lease;
mod lid;
mod limits;
mod locale;
mod mesh;
mod output_management;
mod output_power;
mod overview;
mod pacing;
mod pads;
mod picker;
mod pointers;
mod portal;
mod portal_desktop;
mod present;
mod render;
mod sandbox;
mod screencopy;
mod session;
mod settings_cli;
mod shm_damage;
mod shot;
mod spring;
mod state;
mod switcher;
mod tearing;
mod titlebar;
mod udev;
mod ui;
mod watch;
mod window_hints;
mod winicon;
mod wlr_toplevels;
mod wobbly;
mod workspaces;
mod xwayland;
mod zoom;

use std::os::fd::{AsRawFd, FromRawFd};
use std::time::Duration;

use smithay::reexports::calloop::generic::Generic;
use smithay::reexports::calloop::timer::{TimeoutAction, Timer};
use smithay::reexports::calloop::{EventLoop, Interest, Mode, PostAction};
use smithay::reexports::wayland_server::Display;

use crate::state::State;

rivet_i18n::catalog!("softcore");
pub(crate) use rivet_i18n::t;

const HELP: &str = "\
Softcore, the scrolling-tiling Wayland compositor for the Rivet desktop.

Usage:
  softcore [OPTIONS]        Start Softcore
  softcore msg [-j] WORDS   Ask a running Softcore (softcore msg for the list)
  softcore settings         Show or change settings (softcore settings help)
  softcore portal           The service apps reach through xdg-desktop-portal: screen
                            sharing, screenshots, dark or light, keeping the screen
                            awake, shortcuts and the wallpaper
  softcore validate         Check the settings file and say what couldn't be read
  softcore install          Put the session's files in place; --system installs Softcore
                            for everyone and lists it in the login manager
  softcore doctor           Say which Softcore the login screen's session starts, and
                            whether it is this one
  softcore --screenshot OUT.png
                            Save a picture of a panel (SOFTCORE_PANEL: keys, quit,
                            errors, chord or shot; SOFTCORE_THEME: light or dark;
                            SOFTCORE_SCREEN: the screen's size, WIDTHxHEIGHT)

Options:
  --tty                On displays of its own (the default from a TTY)
  --winit              In a window of the desktop that is running (the default there)
  --headless           With no screen: a display in memory, for checks and screenshots
  --size WIDTHxHEIGHT  The headless display's size (1280x800); more than one, split by
                       commas, for as many displays side by side
  --spawn COMMAND      Run a command once started (may be given more than once)
  --portal             Also run the screen-sharing service (always on, on displays of its own)
  --greeter COMMAND    Show one program, such as greetd's login screen, and stop when it
                       ends: no session, portal, X11 apps or programs from the settings
  -h, --help           This
  -V, --version        The version

Settings: ~/.config/softcore/settings (key=value; see the README).
";

enum Where {
    Auto,
    Winit,
    Headless,
    Tty,
}

fn main() {
    // Softcore's own surfaces are see-through over its blur under Glass, squeezed into the band
    // like everything else's (rivet-look's `glass::banded`).
    // SAFETY: the first thing Softcore does, before any thread is started.
    unsafe { std::env::set_var("RIVET_GLASS_BAND", "1") };
    rivet_look::glass::set_blurs(true);
    rivet_i18n::register(&I18N);
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("msg") => std::process::exit(ipc::client(&args[1..])),
        Some("portal") => std::process::exit(portal::run()),
        Some("install") => std::process::exit(install::run(&args[1..], false)),
        Some("uninstall") => std::process::exit(install::run(&args[1..], true)),
        Some("doctor") => std::process::exit(install::doctor()),
        Some("settings") => std::process::exit(settings_cli::run(&args[1..])),
        Some("validate") => {
            let c = config::load();
            for e in &c.errors {
                eprintln!("{e}");
            }
            if c.errors.is_empty() {
                println!("{}: nothing wrong", config::config_file().display());
            }
            std::process::exit(if c.errors.is_empty() { 0 } else { 1 });
        }
        Some("--screenshot") => {
            let Some(out) = args.get(1) else { fail("--screenshot needs a file to save the picture in") };
            if let Err(e) = ui::screenshot(std::path::Path::new(out)) {
                fail(&format!("couldn't save the picture: {e}"));
            }
            return;
        }
        Some("-h" | "--help" | "help") => {
            print!("{HELP}");
            return;
        }
        Some("-V" | "--version") => {
            println!("softcore {}", env!("CARGO_PKG_VERSION"));
            return;
        }
        _ => {}
    }

    let mut place = Where::Auto;
    let mut sizes = vec![(1280, 800)];
    let mut spawn = Vec::new();
    let mut portal = false;
    let mut greeter = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--winit" => place = Where::Winit,
            "--headless" => place = Where::Headless,
            "--tty" => place = Where::Tty,
            "--portal" => portal = true,
            "--size" => match it.next().and_then(|s| s.split(',').map(|s| s.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)))).collect::<Option<Vec<_>>>()) {
                Some(s) => sizes = s,
                None => fail("--size needs a size like 1280x800, or sizes like 1280x800,1920x1080"),
            },
            "--greeter" => match it.next() {
                Some(c) => greeter = Some(c.clone()),
                None => fail("--greeter needs a command, such as rivet-greeter"),
            },
            "--spawn" => match it.next() {
                Some(c) => spawn.push(c.clone()),
                None => fail("--spawn needs a command"),
            },
            other => fail(&format!("softcore doesn't know {other:?} (softcore --help)")),
        }
    }

    // A session on displays of its own, not a window on another desktop or the login screen.
    if greeter.is_none() && matches!(place, Where::Auto | Where::Tty) && std::env::var_os("WAYLAND_DISPLAY").is_none() && std::env::var_os("DISPLAY").is_none() {
        // SAFETY: no thread has been started yet.
        unsafe { locale::load() };
    }

    if let Ok(filter) = tracing_subscriber::EnvFilter::try_from_default_env() {
        tracing_subscriber::fmt().with_env_filter(filter).with_writer(std::io::stderr).init();
    } else {
        tracing_subscriber::fmt().with_env_filter("warn,softcore=info").with_writer(std::io::stderr).init();
    }
    // Which copy started is what tells an old session from an updated one in the log.
    tracing::info!("softcore {} from {}", env!("CARGO_PKG_VERSION"), std::env::current_exe().map_or_else(|_| "an unknown place".into(), |p| p.display().to_string()));
    limits::raise();
    // Programs Softcore starts aren't waited for; this lets them go when they finish.
    unsafe {
        libc::signal(libc::SIGCHLD, libc::SIG_IGN);
    }

    let has_desktop = std::env::var_os("WAYLAND_DISPLAY").is_some() || std::env::var_os("DISPLAY").is_some();
    let place = match place {
        Where::Auto if has_desktop => Where::Winit,
        Where::Auto => Where::Tty,
        p => p,
    };

    let mut event_loop: EventLoop<'static, State> = EventLoop::try_new().unwrap_or_else(|e| fail(&format!("couldn't start: {e}")));
    let display: Display<State> = Display::new().unwrap_or_else(|e| fail(&format!("couldn't start: {e}")));
    config::GREETER.store(greeter.is_some(), std::sync::atomic::Ordering::Relaxed);
    let config = config::load();
    let mut state = State::new(display, event_loop.handle(), event_loop.get_signal(), !matches!(place, Where::Tty), config);

    let started = match place {
        Where::Headless => backend::init_headless(&event_loop, &mut state, &sizes),
        Where::Tty => udev::init(&event_loop, &mut state),
        _ => backend::init_winit(&event_loop, &mut state),
    };
    if let Err(e) = started {
        fail(&e);
    }

    event_loop
        .handle()
        .insert_source(Timer::from_duration(Duration::from_secs(2)), |_, _, state| {
            state.check_files();
            state.watch_lock();
            udev::unstick(state);
            TimeoutAction::ToDuration(Duration::from_secs(2))
        })
        .expect("a timer");
    watch::start(&event_loop.handle(), &mut state);
    freeze::init(&mut state);

    if greeter.is_none() {
        xwayland::start(&mut state);
    }
    tracing::info!("Softcore is up: WAYLAND_DISPLAY={} SOFTCORE_SOCKET={}", state.socket, state.ipc.path().display());
    // For whoever started it (a script, a check) to find it.
    println!("WAYLAND_DISPLAY={}\nSOFTCORE_SOCKET={}", state.socket, state.ipc.path().display());

    if let Some(x11) = &state.x11 {
        println!("DISPLAY=:{}", x11.display);
    }
    if !state.config.errors.is_empty() {
        state.ui.show(ui::Panel::Errors);
    }
    // greetd's login screen: the one program, and Softcore leaves with it (greetd then starts
    // the session the person signed in to). Nothing of a session is started around it.
    if let Some(command) = &greeter {
        let Some(mut child) = state.start(command) else { fail(&format!("couldn't run {command:?}")) };
        event_loop
            .handle()
            .insert_source(Timer::from_duration(Duration::from_millis(250)), move |_, _, state| {
                // Softcore doesn't wait for what it starts (SIGCHLD is ignored), so once the
                // program has ended there's nothing left to wait for: an error means it's gone.
                if matches!(child.try_wait(), Ok(None)) {
                    return TimeoutAction::ToDuration(Duration::from_millis(250));
                }
                state.signal.stop();
                TimeoutAction::Drop
            })
            .expect("a timer");
    }
    // The screen-sharing service first, so it is there when the desktop's portal looks for it.
    if greeter.is_none()
        && (portal || !state.nested)
        && let Ok(exe) = std::env::current_exe()
    {
        state.spawn(&format!("exec '{}' portal", exe.display().to_string().replace('\'', "'\\''")));
    }
    // On displays of its own Softcore is the session. D-Bus and systemd are told where it is,
    // so what they start (the portal, apps) finds it; then the session's target is started,
    // which is what the desktop's portal and other session services wait for. A mark says
    // this Softcore started it, so a second one beside it doesn't end the first's session.
    let session_mark = (!state.nested && greeter.is_none()).then(|| std::env::var_os("XDG_RUNTIME_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir).join(format!("softcore-session.{}", std::process::id())));
    if let Some(mark) = &session_mark {
        let display = if state.x11.is_some() { " DISPLAY" } else { "" };
        // Entries turned off the GNOME way, which systemd would start all the same.
        if let Some(runtime) = std::env::var_os("XDG_RUNTIME_DIR") {
            use rivet_xdg::autostart;
            let entries = autostart::Startup::from(&autostart::own_dir(), &autostart::system_dirs(), &desktop::names().current);
            if let Err(e) = autostart::hold_back_units(&entries, std::path::Path::new(&runtime)) {
                eprintln!("softcore: couldn't hold back a startup app: {e}");
            }
        }
        state.spawn(&format!(
            "dbus-update-activation-environment --systemd WAYLAND_DISPLAY XDG_CURRENT_DESKTOP XDG_SESSION_DESKTOP XDG_SESSION_TYPE SOFTCORE_SOCKET RIVET_GLASS_BAND{display} ${{QT_QPA_PLATFORMTHEME:+QT_QPA_PLATFORMTHEME}} ${{XCURSOR_THEME:+XCURSOR_THEME}} ${{XCURSOR_SIZE:+XCURSOR_SIZE}} ${{LANG:+LANG}} ${{LANGUAGE:+LANGUAGE}} ${{LC_MESSAGES:+LC_MESSAGES}} ${{LC_TIME:+LC_TIME}} ${{LC_NUMERIC:+LC_NUMERIC}} ${{LC_MONETARY:+LC_MONETARY}} ${{LC_PAPER:+LC_PAPER}} ${{LC_MEASUREMENT:+LC_MEASUREMENT}}; systemctl --user is-active -q softcore-session.target || {{ systemctl --user daemon-reload; systemctl --user start softcore-session.target && : > '{}'; }}",
            mark.display()
        ));
    }
    let from_settings = if greeter.is_none() { state.config.spawn.clone() } else { Vec::new() };
    for c in from_settings.iter().chain(&spawn) {
        state.spawn(c);
    }
    // What starts at sign-in (XDG autostart). With systemd the session's target has it done;
    // without (FreeBSD, and some Linux systems) Softcore starts the entries itself.
    if session_mark.is_some() && !std::path::Path::new("/run/systemd/system").is_dir() {
        use rivet_xdg::autostart;
        for e in autostart::Startup::from(&autostart::own_dir(), &autostart::system_dirs(), &desktop::names().current).to_run() {
            state.spawn(&format!("exec {}", e.shell_line()));
        }
    }
    // The windows of the session before this one, after what the settings start.
    if greeter.is_none() {
        session::init(&mut state);
    }

    // Asked to stop (a kill, Ctrl+C in the terminal it was started from): leave as tidily as
    // through the leave key, so the sockets it made don't stay behind. The signal handler
    // only writes to an eventfd, which wakes the loop.
    static STOP: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1);
    extern "C" fn stop(_: libc::c_int) {
        let one = 1u64;
        unsafe {
            libc::write(STOP.load(std::sync::atomic::Ordering::Relaxed), (&one as *const u64).cast(), 8);
        }
    }
    let fd = unsafe { libc::eventfd(0, libc::EFD_CLOEXEC | libc::EFD_NONBLOCK) };
    if fd < 0 {
        fail(&format!("couldn't start: {}", std::io::Error::last_os_error()));
    }
    // Safety: just made, and owned by nothing else. Kept open as long as the loop is, so a
    // second signal never writes anywhere else.
    let fd = unsafe { std::fs::File::from_raw_fd(fd) };
    STOP.store(fd.as_raw_fd(), std::sync::atomic::Ordering::Relaxed);
    event_loop
        .handle()
        .insert_source(Generic::new(fd, Interest::READ, Mode::Level), |_, fd, state| {
            let _ = std::io::Read::read(&mut &**fd, &mut [0u8; 8]);
            state.signal.stop();
            Ok(PostAction::Continue)
        })
        .expect("a stop signal");
    unsafe {
        libc::signal(libc::SIGTERM, stop as extern "C" fn(libc::c_int) as libc::sighandler_t);
        libc::signal(libc::SIGINT, stop as extern "C" fn(libc::c_int) as libc::sighandler_t);
    }

    let ran = event_loop.run(None, &mut state, |state| state.refresh());
    // The windows as they stand, for the next session to put back.
    session::leave(&mut state);
    // No app is left paused with no Softcore to wake it.
    freeze::leave(&mut state);
    if let Some(b) = state.backend.as_mut() {
        b.leave();
    }
    // The session ends with the Softcore that began it, and systemd forgets where it was.
    if let Some(mark) = session_mark.filter(|m| m.exists()) {
        let _ = std::fs::remove_file(&mark);
        let _ = std::process::Command::new("sh")
            .arg("-c")
            .arg(format!(
                "systemctl --user stop softcore-session.target; systemctl --user unset-environment WAYLAND_DISPLAY XDG_CURRENT_DESKTOP XDG_SESSION_DESKTOP XDG_SESSION_TYPE SOFTCORE_SOCKET RIVET_GLASS_BAND DISPLAY{}",
                // Qt's platform theme too, when it was this session's and not from before it.
                if std::env::var_os("QT_QPA_PLATFORMTHEME").is_none() { " QT_QPA_PLATFORMTHEME" } else { "" }
            ))
            .spawn();
    }
    if let Err(e) = ran {
        fail(&format!("Softcore stopped: {e}"));
    }
}

fn fail(message: &str) -> ! {
    eprintln!("softcore: {message}");
    std::process::exit(1)
}

#[cfg(test)]
mod i18n_tests {
    #[test]
    fn every_word_is_translated() {
        assert_eq!(crate::I18N.problems(), Vec::<String>::new());
    }
}
