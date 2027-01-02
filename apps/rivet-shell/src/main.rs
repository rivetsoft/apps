//! Rivet Shell: a panel, dock, desktop widgets and wallpaper for Wayland compositors, with
//! settings, in the Rivet apps' look.

mod access;
mod accounts;
use rivet_i18n::t;
use rivet_usage as ai;
mod ai_pop;
mod appmenu;
mod appmenu_ui;
mod audio;
mod auth;
mod auth_pop;
#[cfg(not(target_os = "freebsd"))]
mod backlight;
mod bar;
mod barlight;
mod battery_pop;
mod bluez;
mod board;
mod browser;
mod cc;
mod chrome;
mod clip;
mod clip_pop;
mod comp;
mod config;
mod conn;
mod cover;
mod devices;
mod displays;
mod dock_ui;
mod find;
#[cfg(target_os = "freebsd")]
mod freebsd;
mod glyph;
mod greeter;
mod guard;
mod idle;
mod input_source;
mod ipc;
mod keyring;
mod launcher;
mod lock;
mod login_screen;
mod mcp;
mod media_pop;
mod mpris;
mod netcfg;
mod night;
mod notes;
mod notes_pop;
mod osk;
mod overview;
mod panels;
mod places_pop;
mod plugin_calls;
mod plugin_store;
mod plugin_view;
mod plugins;
mod polkit;
mod portal;
mod power_dialog;
mod power_ui;
mod printers;
mod profile;
mod quick;
mod radio;
mod region;
mod settings_app;
mod shot;
mod softcore;
mod softcore_live;
mod softcore_pop;
mod sound_pop;
mod start_menu;
mod style;
mod sys;
mod sysbus;
#[cfg(test)]
mod testbus;
mod themed;
mod timedate;
mod toplevel;
mod tray;
mod tray_ui;
mod ui;
mod updates;
mod upower;
mod user;
mod viz;
mod vpn;
mod wall;
mod wall_pick;
mod wall_pop;
mod weather;
mod weather_ui;
mod wl;
mod xkb;
mod zoom;

rivet_i18n::catalog!("rivet-shell");

/// Words a table in the code keeps in English (a const), in the person's language: the message
/// with this id, made at run time from the table's key, or the English when there's none.
pub fn word(id: &str, english: &'static str) -> &'static str {
    I18N.get(id).unwrap_or(english)
}

use std::path::PathBuf;
use std::process::ExitCode;

/// Where the descriptions start in `--help`.
const HELP_COLUMN: usize = 36;

/// `--help`. The commands are typed as they are in every language; what each does comes from the
/// catalog, in a column beside them (under a command too long to sit beside it).
fn help() -> String {
    let commands: [(&str, &str); 15] = [
        ("rivet-shell", t!("cli-help-start")),
        ("rivet-shell settings", t!("cli-help-settings")),
        ("rivet-shell settings updates", t!("cli-help-settings-updates")),
        ("rivet-shell colors PICTURE", t!("cli-help-colors")),
        ("rivet-shell palette [NAME|none]", t!("cli-help-palette")),
        ("rivet-shell plugin list|available|install NAME|remove NAME", t!("cli-help-plugin")),
        ("rivet-shell ai", t!("cli-help-ai")),
        ("rivet-shell lock", t!("cli-help-lock")),
        ("rivet-shell greeter", t!("cli-help-greeter")),
        ("rivet-shell msg COMMAND", t!("cli-help-msg")),
        ("rivet-shell mcp", t!("help-mcp")),
        ("rivet-shell --install-desktop-entry", t!("cli-help-desktop-entry")),
        ("rivet-shell --install-service", t!("cli-help-service")),
        ("rivet-shell -h, --help", t!("cli-help-help")),
        ("rivet-shell -V, --version", t!("cli-help-version")),
    ];
    let mut out = format!("{}\n\n{}\n", t!("cli-help-about"), t!("cli-help-usage"));
    for (command, about) in commands {
        let mut left = format!("  {command}");
        if left.len() >= HELP_COLUMN {
            out.push_str(&left);
            out.push('\n');
            left.clear();
        }
        for line in about.lines() {
            out.push_str(&format!("{left:<HELP_COLUMN$}{line}\n"));
            left.clear();
        }
    }
    out.push('\n');
    out.push_str(&t!("cli-help-after", niri = r#"spawn-at-startup "rivet-shell""#, lua = r#"hl.on("hyprland.start", function() hl.exec_cmd("rivet-shell") end)"#, conf = "exec-once = rivet-shell", sway = "exec rivet-shell"));
    out
}

fn install_desktop_entry() -> Result<PathBuf, String> {
    rivet_xdg::install::refuse_dev("a launcher entry")?;
    let exe = std::env::current_exe().map_err(|e| t!("cli-no-own-path", error = e.to_string()))?;
    let data = rivet_xdg::places::data_home();
    let entry = data.join("applications/rivet-shell-settings.desktop");
    let icon = data.join("icons/hicolor/scalable/apps/rivet-shell.svg");
    let text = include_str!("../data/rivet-shell-settings.desktop").replace("Exec=rivet-shell", &format!("Exec=\"{}\"", exe.display()));
    // The desktop portal's backend (src/portal), for the session bus to start with this program.
    let portal = data.join("xdg-desktop-portal/portals/rivet-shell.portal");
    let bus = data.join("dbus-1/services").join(format!("{}.service", portal::BUS_NAME));
    let program = std::env::var_os("APPIMAGE").map(PathBuf::from).unwrap_or_else(|| exe.clone()).display().to_string();
    let program = if program.contains(' ') { format!("\"{}\"", program.replace('\\', "\\\\").replace('"', "\\\"")) } else { program };
    let service = include_str!("../data/org.freedesktop.impl.portal.desktop.rivetshell.service").replace("Exec=/usr/bin/rivet-shell", &format!("Exec={program}"));
    for (p, body) in [(&entry, text.as_str()), (&icon, settings_app::ICON.desktop()), (&portal, include_str!("../data/rivet-shell.portal")), (&bus, service.as_str())] {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        std::fs::write(p, body).map_err(|e| t!("cli-couldnt-write", path = p.display().to_string(), error = e.to_string()))?;
    }
    let _ = std::process::Command::new("update-desktop-database").arg(data.join("applications")).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
    Ok(entry)
}

const SERVICE: &str = "rivet-shell.service";

fn systemctl(args: &[&str]) -> Result<(), String> {
    let out = std::process::Command::new("systemctl").arg("--user").args(args).output().map_err(|_| t!("cli-no-systemctl").to_string())?;
    if out.status.success() { Ok(()) } else { Err(t!("cli-systemctl-failed", args = args.join(" "), error = String::from_utf8_lossy(&out.stderr).trim().to_string())) }
}

/// Write the service for this user (with this program's own path) and turn it on, so the
/// shell starts with the graphical session.
fn install_service() -> Result<PathBuf, String> {
    rivet_xdg::install::refuse_dev("a service")?;
    let exe = std::env::current_exe().map_err(|e| t!("cli-no-own-path", error = e.to_string()))?;
    let unit = rivet_xdg::places::config_home().join("systemd/user").join(SERVICE);
    // Quoted as systemd reads it, for a path with spaces.
    let quoted = format!("\"{}\"", exe.display().to_string().replace('\\', "\\\\").replace('"', "\\\""));
    let text = include_str!("../data/rivet-shell.service").replace("ExecStart=rivet-shell", &format!("ExecStart={quoted}"));
    if let Some(d) = unit.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    std::fs::write(&unit, text).map_err(|e| t!("cli-couldnt-write", path = unit.display().to_string(), error = e.to_string()))?;
    systemctl(&["daemon-reload"])?;
    systemctl(&["enable", SERVICE])?;
    Ok(unit)
}

fn remove_service() -> Result<PathBuf, String> {
    let unit = rivet_xdg::places::config_home().join("systemd/user").join(SERVICE);
    if !unit.exists() {
        return Err(t!("cli-service-not-installed").into());
    }
    // Turned off, not stopped: a shell on screen stays until the session ends.
    let _ = systemctl(&["disable", SERVICE]);
    std::fs::remove_file(&unit).map_err(|e| t!("cli-couldnt-remove", path = unit.display().to_string(), error = e.to_string()))?;
    systemctl(&["daemon-reload"])?;
    Ok(unit)
}

/// Crash reports, kept for the person to share: the shell's own, shown in its Settings.
pub const CRASH: rivet_xdg::crash::App = rivet_xdg::crash::App { name: "Rivet Shell", id: "shell", state: "rivet-shell", version: env!("CARGO_PKG_VERSION"), repo: env!("CARGO_PKG_REPOSITORY") };

fn settings_window(screenshot: Option<PathBuf>) -> ExitCode {
    if screenshot.is_some() {
        rivet_xdg::crash::NO_WRITE.store(true, std::sync::atomic::Ordering::Relaxed);
        // Checks: RIVET_SHELL_WIN=960x2400 sizes the window, to see a long page in one picture.
        let size = std::env::var("RIVET_SHELL_WIN").ok().and_then(|v| v.split_once('x').and_then(|(w, h)| Some([w.parse().ok()?, h.parse().ok()?]))).unwrap_or([960.0, 680.0]);
        rivet_kit::headless::run(size, move |cc| Box::new(settings_app::SettingsApp::new(cc, screenshot)));
        return ExitCode::SUCCESS;
    }
    rivet_xdg::crash::install(CRASH);
    let glass = rivet_kit::glass::see_through("rivet-shell-settings");
    let mut viewport = eframe::egui::ViewportBuilder::default().with_title(t!("settings-window-title")).with_app_id("rivet-shell-settings").with_inner_size([960.0, 680.0]).with_min_inner_size([640.0, 420.0]).with_transparent(glass);
    if let Some(icon) = rivet_look::app_icon::start(&settings_app::ICON) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions { viewport, persist_window: false, ..Default::default() };
    rivet_kit::gui_libs::require();
    match eframe::run_native(
        // The name eframe keeps its own state under, not the window's title.
        "Rivet Shell Settings",
        options,
        Box::new(move |cc| {
            let app: Box<dyn eframe::App> = Box::new(settings_app::SettingsApp::new(cc, None));
            Ok(if glass { rivet_kit::glass::clear(app) } else { app })
        }),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rivet-shell: {}", t!("cli-settings-window-failed", error = e.to_string()));
            ExitCode::FAILURE
        }
    }
}

/// `rivet-shell plugin …`: the plugins installed and shared, and adding or removing one.
fn plugin_command(args: &[String]) -> ExitCode {
    let fail = |e: String| {
        eprintln!("rivet-shell: {e}");
        ExitCode::FAILURE
    };
    let on = config::Settings::load().plugins;
    match (args.first().map(String::as_str), args.get(1)) {
        (Some("list"), _) => {
            let revoked = plugin_store::revoked();
            let (official, third_party) = (t!("cli-plugin-official"), t!("cli-plugin-third-party"));
            // 12 in English; wider where a language's words are longer.
            let width = 12.max(official.chars().count()).max(third_party.chars().count());
            for m in plugins::found() {
                let from = if m.official || (plugin_store::removable(&m) && plugins::MOVED.contains(&m.id.as_str())) { official } else { third_party };
                let from = match m.needs() {
                    Some(app) => t!("cli-plugin-needs", from = from, app = app.to_string()),
                    None => from.to_string(),
                };
                match plugin_store::revoked_why(&m, &revoked) {
                    Some(why) => println!("{:<14} {:<20} {from:<width$} {}", m.id, m.name, t!("cli-plugin-revoked", why = why.to_string())),
                    None => println!("{:<14} {:<20} {from:<width$} {}", m.id, m.name, if on.contains(&m.id) { t!("cli-plugin-on") } else { t!("cli-plugin-off") }),
                }
            }
            ExitCode::SUCCESS
        }
        (Some("available"), _) => match plugin_store::fetch() {
            Ok(list) => {
                let have = plugins::found();
                for l in &list {
                    let needs = l.requires.as_ref().filter(|r| !r.here()).map(|r| format!("  {}", t!("cli-plugin-needs-mark", app = r.name.as_str())));
                    let mark = if have.iter().any(|m| m.id == l.id) { format!("  {}", t!("cli-plugin-installed-mark")) } else { needs.unwrap_or_default() };
                    println!("{:<14} {:<20} {:<8} {}{mark}", l.id, l.name, l.version, l.description);
                }
                if list.is_empty() {
                    println!("{}", t!("cli-plugin-none-shared"));
                }
                ExitCode::SUCCESS
            }
            Err(e) => fail(e),
        },
        (Some("install"), Some(what)) => {
            // A name from the list, else a file, a folder or an address.
            let local = what.contains('/') || what.contains('.') || std::path::Path::new(what).exists();
            let done = if local {
                plugin_store::install_from(what)
            } else {
                plugin_store::fetch().and_then(|list| match list.iter().find(|l| &l.id == what) {
                    Some(l) => plugin_store::install(l),
                    None => Err(t!("cli-plugin-unknown", name = what.as_str())),
                })
            };
            match done {
                Ok(m) => {
                    let _ = ipc::send("changed");
                    let next = if on.contains(&m.id) { String::new() } else { format!(" {}", t!("cli-plugin-turn-on")) };
                    println!("{}{next}", t!("cli-plugin-installed", name = m.name.as_str(), folder = m.dir.display().to_string()));
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        (Some("remove"), Some(id)) => match plugin_store::remove(id) {
            Ok(()) => {
                let _ = ipc::send("changed");
                println!("{}.", t!("cli-removed", path = id.as_str()));
                ExitCode::SUCCESS
            }
            Err(e) => fail(e),
        },
        _ => fail(t!("cli-plugin-what").into()),
    }
}

fn main() -> ExitCode {
    rivet_kit::mem::alloc::setup();
    rivet_i18n::register(&I18N);
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut screenshot = None;
    if let Some(i) = args.iter().position(|a| a == "--screenshot") {
        args.remove(i);
        if i < args.len() {
            screenshot = Some(PathBuf::from(args.remove(i)));
        }
    }
    match args.first().map(String::as_str) {
        Some("-h" | "--help" | "help") => {
            println!("{}", help());
            ExitCode::SUCCESS
        }
        Some("-V" | "--version" | "version") => {
            println!("rivet-shell {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        // Its tools for AI assistants, with no window.
        Some("mcp") => {
            rivet_xdg::settings::hold();
            mcp::app().serve();
            ExitCode::SUCCESS
        }
        // The Start Menu plugin's program (data/plugins/start-menu), run by the shell.
        Some("start-menu") => start_menu::run(),
        Some("--install-desktop-entry") => match install_desktop_entry() {
            Ok(p) => {
                println!("{}", t!("cli-added", path = p.display().to_string()));
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("rivet-shell: {e}");
                ExitCode::FAILURE
            }
        },
        Some("--install-service") => match install_service() {
            Ok(p) => {
                println!("{}\n{}", t!("cli-added", path = p.display().to_string()), t!("cli-service-added", command = format!("systemctl --user start {SERVICE}")));
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("rivet-shell: {e}");
                ExitCode::FAILURE
            }
        },
        Some("--remove-service") => match remove_service() {
            Ok(p) => {
                println!("{}\n{}", t!("cli-removed", path = p.display().to_string()), t!("cli-service-removed"));
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("rivet-shell: {e}");
                ExitCode::FAILURE
            }
        },
        // The file indexer, started by the shell as a helper (src/find.rs).
        Some(find::WORD) => rivet_search::serve(&args[1..]),
        Some("settings") => {
            // `rivet-shell settings updates`: Rivet Manager's Preferences comes here.
            if args.get(1).is_some_and(|p| p == "updates") {
                let _ = settings_app::OPEN_PAGE.set("Updates".into());
            }
            settings_window(screenshot)
        }
        // The desktop portal's questions (src/portal): the service the session bus starts, and
        // the window it opens for each question.
        Some("portal") => portal::run(),
        Some("portal-dialog") => portal::dialog::run(screenshot),
        Some("greeter") => greeter::run(&args[1..]),
        Some("lock") => match screenshot {
            Some(p) => lock::screenshot(p),
            None => lock::run(args.iter().any(|a| a == "--preview")),
        },
        Some("ai") => {
            print!("{}", ai::report());
            ExitCode::SUCCESS
        }
        Some("colors") => {
            // matugen on a picture, as the shell runs it, with the result shown.
            let Some(pic) = args.get(1).map(PathBuf::from) else {
                eprintln!("rivet-shell: colors PICTURE");
                return ExitCode::FAILURE;
            };
            let s = config::Settings::load();
            let (tx, rx) = std::sync::mpsc::channel();
            wall::run_matugen(&pic, s.color_mode, &s.scheme_type, s.matugen_contrast, move |r| {
                let _ = tx.send(r);
            });
            match rx.recv() {
                Ok(Ok(())) => {
                    println!("{}", t!("cli-colors-made", path = pic.display().to_string()));
                    ExitCode::SUCCESS
                }
                Ok(Err(e)) => {
                    eprintln!("rivet-shell: matugen: {e}");
                    ExitCode::FAILURE
                }
                Err(_) => ExitCode::FAILURE,
            }
        }
        // The template matugen fills to make Rivet's colors (for scripts that make them
        // somewhere other than the person's own folders).
        Some("matugen-template") => {
            print!("{}", rivet_look::palette::MATUGEN_TEMPLATE);
            ExitCode::SUCCESS
        }
        Some("palette") => {
            use rivet_look::schemes::{SCHEMES, Scheme};
            let name = args[1..].join(" ");
            if name.is_empty() {
                for s in &SCHEMES {
                    println!("{}", s.name);
                }
                return ExitCode::SUCCESS;
            }
            let mut s = config::Settings::load();
            if name.eq_ignore_ascii_case("none") {
                s.choose_palette("");
            } else if Scheme::by_name(&name).is_some() {
                s.choose_palette(&name);
            } else {
                eprintln!("rivet-shell: {}", t!("cli-no-palette", name = name.as_str()));
                return ExitCode::FAILURE;
            }
            s.save();
            let _ = ipc::send("changed");
            ExitCode::SUCCESS
        }
        Some("plugin") => plugin_command(&args[1..]),
        Some("msg") => {
            let line = args[1..].join(" ");
            if line.is_empty() {
                eprintln!("rivet-shell: {}", t!("cli-msg-what", commands = "launcher, settings, wallpaper PATH, reload, quit"));
                return ExitCode::FAILURE;
            }
            // The magnifier is the compositor's: no running shell needed.
            if let [what] = &args[2..]
                && args[1] == "zoom"
                && zoom::WORDS.contains(&what.as_str())
            {
                return match zoom::run(sys::Compositor::detect(), what) {
                    Ok(()) => ExitCode::SUCCESS,
                    Err(e) => {
                        eprintln!("rivet-shell: {e}");
                        ExitCode::FAILURE
                    }
                };
            }
            match ipc::send(&line) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("rivet-shell: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        Some(other) => {
            eprintln!("rivet-shell: {}", t!("cli-unknown-command", command = other.to_string()));
            ExitCode::FAILURE
        }
        None if screenshot.is_some() => {
            let path = screenshot.unwrap_or_default();
            // RIVET_SHOT_SIZE=WxH for documentation pictures (1100x700 by default).
            let size = std::env::var("RIVET_SHOT_SIZE").ok().and_then(|v| {
                let (w, h) = v.split_once('x')?;
                Some([w.parse().ok()?, h.parse().ok()?])
            });
            rivet_kit::headless::run(size.unwrap_or([1100.0, 700.0]), move |cc| Box::new(shot::ShotApp::new(cc, path)));
            ExitCode::SUCCESS
        }
        None => {
            if ipc::running() {
                eprintln!("rivet-shell: {}", t!("cli-already-running"));
                // Its own number, so the service doesn't keep trying.
                return ExitCode::from(3);
            }
            // The watcher: it starts the shell proper, and again if that one crashes
            // (RIVET_SHELL_NO_WATCH=1 runs the shell directly, for a debugger).
            if !guard::is_child() && std::env::var_os("RIVET_SHELL_NO_WATCH").is_none() {
                return guard::watch();
            }
            guard::log_panics();
            rivet_xdg::crash::install(CRASH);
            // A check of the watcher: RIVET_SHELL_CRASH=1 stops the shell as a bug would.
            if std::env::var_os("RIVET_SHELL_CRASH").is_some() {
                panic!("asked to crash (RIVET_SHELL_CRASH)");
            }
            let (tx, rx) = calloop::channel::channel::<wl::Msg>();
            let itx = tx.clone();
            if let Err(e) = ipc::listen(move |line, from| {
                let _ = itx.send(match line.strip_prefix("ask ") {
                    Some(what) => wl::Msg::Ask(what.to_string(), from),
                    None => wl::Msg::Ipc(line),
                });
            }) {
                eprintln!("rivet-shell: {e}");
            }
            // In the registry, so `mcp --all` in any Rivetsoft app finds this one however it was installed.
            rivet_tools::announce("shell", "rivet-shell", "Rivet Shell", env!("CARGO_PKG_VERSION"), &mcp::tools());
            // Rivet's dynamic icons, drawn again whenever the colors or style change while they're on.
            rivet_icons::follow::start(rivet_icons::follow::icons_home(), rivet_icons::follow::Inputs::desktop, true, |_| {});
            let r = wl::run(config::Settings::load(), rx, tx);
            ipc::cleanup();
            match r {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("rivet-shell: {e}");
                    ExitCode::FAILURE
                }
            }
        }
    }
}

#[cfg(test)]
mod i18n_tests {
    /// Names, the same in every language: a table's words that are only a name need no message.
    pub const NAMES: &[&str] = &["Bluetooth", "Softcore", "Tailscale", "ZeroTier", "Burrow Bubble"];

    #[test]
    fn every_word_is_translated() {
        assert_eq!(crate::I18N.problems(), Vec::<String>::new());
    }

    /// Words kept in English in tables (the English is what's saved or matched) are shown through
    /// `word`, by an id made from the table; each must be in the catalog with the same English.
    #[test]
    fn tables_have_their_words() {
        let mut missing = Vec::new();
        let mut want = |id: String, en: &str| {
            let name = crate::I18N.english(&id).is_none() && NAMES.contains(&en);
            if !en.is_empty() && !name && crate::I18N.english(&id) != Some(en) {
                missing.push(format!("{id} = {en}"));
            }
        };
        for (id, name, about) in crate::panels::ITEMS {
            want(format!("item-{id}"), name);
            want(format!("item-{id}-about"), about);
        }
        for (name, what, _) in crate::plugins::EVENTS {
            want(format!("event-{name}"), what);
        }
        for (area, _) in crate::profile::AREAS {
            want(format!("area-{}", rivet_i18n::slug(area)), area);
        }
        for a in crate::themed::APPS {
            // An app's own name needs no words unless it says more ("Discord with Vencord").
            if a.name.contains(' ') {
                want(format!("themed-{}", a.id), a.name);
            }
            if let crate::themed::Hook::Tell(what) = a.hook {
                want(format!("themed-{}-tell", a.id), what);
            }
        }
        assert_eq!(missing, Vec::<String>::new());
    }

    /// English `--help` is what scripts have always read: under C, POSIX or no locale it stays
    /// as it was before it was translated, to the byte.
    #[test]
    fn english_help_is_unchanged() {
        assert_eq!(format!("{}\n", super::help()), include_str!("../tests/help-en.txt"));
    }

    /// The `msg` commands in `--help` are typed as they are, so no translation may change one.
    #[test]
    fn help_keeps_the_commands_in_every_language() {
        let words = [
            "launcher",
            "control-center",
            "calendar",
            "power",
            "network",
            "bluetooth",
            "battery",
            "ai",
            "weather",
            "sound",
            "media",
            "clipboard",
            "clipboard N",
            "clipboard clear",
            "volume up|down|mute|N",
            "mic mute",
            "brightness up|down|N",
            "media play-pause|next|previous|raise",
            "dnd",
            "night-light",
            "keep-awake",
            "subpanel NAME",
            "open",
            "close",
            "stay",
            "lock",
            "unlock",
            "settings",
            "wallpaper PATH|random|next|previous",
            "reload",
            "quit",
        ];
        for (lang, text) in [
            ("en", include_str!("../locales/en/rivet-shell.ftl")),
            ("es", include_str!("../locales/es/rivet-shell.ftl")),
            ("de", include_str!("../locales/de/rivet-shell.ftl")),
            ("fr", include_str!("../locales/fr/rivet-shell.ftl")),
            ("pt-BR", include_str!("../locales/pt-BR/rivet-shell.ftl")),
            ("ja", include_str!("../locales/ja/rivet-shell.ftl")),
            ("zh-CN", include_str!("../locales/zh-CN/rivet-shell.ftl")),
        ] {
            let msg = text.split("\ncli-help-msg =").nth(1).and_then(|t| t.split("\ncli-help-desktop-entry").next()).unwrap_or_default();
            let missing: Vec<&str> = words.into_iter().filter(|w| !msg.contains(w)).collect();
            assert_eq!(missing, Vec::<&str>::new(), "{lang}");
        }
    }
}
