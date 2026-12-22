//! Rivet Manager: installs and updates the Rivet apps from their GitHub releases, and keeps a
//! tray icon that looks for new ones.

mod gui;
mod keys;
mod settings;
mod tray;

// The engine, shared with rivetctl.
use rivet_install::{catalog, doctor, install, local, releases, session, state};

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

const HELP: &str = "Rivet Manager: install and update the Rivet apps, with a tray icon for what's new

Usage:
  rivet-manager                     Open the window (and the tray, when it's on)
  rivet-manager --tray              Only the tray icon: it looks for updates when it starts
                                    and every few hours, and opens the window when clicked
  rivet-manager check               Look for updates and list them (exits 2 when there are some)
  rivet-manager list                Every app, with what's installed and what's released
  rivet-manager install APP...      Install or update apps by name (files, notes, edit, …)
  rivet-manager update              Install every update
  rivet-manager remove APP...       Remove apps it installed (their settings and files stay)
  rivet-manager remove-welcome      Remove a Rivet Welcome still here from before the rename
  rivet-manager --install-desktop-entry
                                    Add Rivet Manager to the app launcher (for this user)
  rivet-manager -h, --help          This help
  rivet-manager -V, --version       The version

rivet-welcome, its name before it was Rivet Manager, runs it too.

Apps are installed for you alone (no password): programs in ~/.local/bin, and the apps in
your launcher, from the archives on https://github.com/rivetsoft/apps/releases.";

/// The window's name on the session bus: a second `rivet-manager` asks it to come forward.
const WINDOW_NAME: &str = "io.github.ulinaaron.RivetManager";
const WINDOW_PATH: &str = "/io/github/ulinaaron/RivetManager";

struct Raise(
    Arc<AtomicBool>,
    Arc<std::sync::Mutex<Option<eframe::egui::Context>>>,
);

#[zbus::interface(name = "io.github.ulinaaron.RivetManager1")]
impl Raise {
    fn show(&self) {
        self.0.store(true, Ordering::Relaxed);
        if let Ok(c) = self.1.lock()
            && let Some(ctx) = c.as_ref()
        {
            ctx.request_repaint();
        }
    }
}

/// Rivet Welcome's files become Rivet Manager's, once: its folders move (rivet-install leaves
/// links at the old names for an older rivetctl), and its launcher entry and the tray's sign-in
/// entry are replaced by Rivet Manager's. Nothing happens on a computer that never had it.
fn take_over() {
    rivet_install::paths::migrate();
    if rivet_xdg::install::is_dev_build() {
        return;
    }
    if rivet_xdg::places::data_home().join("applications/rivet-welcome.desktop").exists() {
        if let Err(e) = install_desktop_entry() {
            eprintln!("rivet-manager: {e}");
        }
    } else if rivet_install::paths::old_tray_autostart().exists()
        && let Err(e) = settings::set_autostart(settings::Settings::load().tray)
    {
        eprintln!("rivet-manager: {e}");
    }
}

/// The launcher entry and icon, in the user's data folder, running this program.
fn install_desktop_entry() -> Result<PathBuf, String> {
    rivet_xdg::install::refuse_dev("a launcher entry")?;
    let exe = local::this_exe().ok_or("couldn't find this program")?;
    let data = rivet_xdg::places::data_home();
    let entry = data.join("applications/rivet-manager.desktop");
    let icon = data.join("icons/hicolor/scalable/apps/rivet-manager.svg");
    let text = include_str!("../data/rivet-manager.desktop")
        .replace("Exec=rivet-manager", &format!("Exec=\"{}\"", exe.display()));
    for (p, body) in [(&entry, text.as_str()), (&icon, gui::ICON.desktop())] {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        std::fs::write(p, body).map_err(|e| format!("couldn't write {}: {e}", p.display()))?;
    }
    // Rivet Welcome's entry and icon, from before the rename, go.
    for old in ["applications/rivet-welcome.desktop", "icons/hicolor/scalable/apps/rivet-welcome.svg"] {
        let _ = std::fs::remove_file(data.join(old));
    }
    // Installed in ~/.local/bin, rivet-welcome there runs it too, so scripts and shortcuts from
    // before the rename keep working. It replaces Rivet Welcome's own program.
    if exe.parent() == Some(local::bin_home().as_path())
        && let Some(name) = exe.file_name()
    {
        let alias = local::bin_home().join("rivet-welcome");
        let beside = local::bin_home().join(".rivet-welcome.rivet-manager-new");
        let _ = std::fs::remove_file(&beside);
        std::os::unix::fs::symlink(name, &beside)
            .and_then(|()| std::fs::rename(&beside, &alias))
            .map_err(|e| format!("couldn't make {}: {e}", alias.display()))?;
    }
    // The tray starts this copy at sign-in from now on.
    if settings::Settings::load().tray {
        settings::set_autostart(true)?;
    }
    let _ = std::process::Command::new("update-desktop-database")
        .arg(data.join("applications"))
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    Ok(entry)
}

/// The list, from GitHub (or the last one, when GitHub can't be reached).
fn releases_now() -> Vec<releases::Release> {
    match releases::check() {
        Ok(l) => l,
        Err(e) => {
            eprintln!("rivet-manager: {e}");
            releases::load_cached().map(|(l, _)| l).unwrap_or_default()
        }
    }
}

fn cli_list() -> ExitCode {
    let list = releases_now();
    for r in state::rows(&list, settings::Settings::load().channel) {
        let have = match &r.installed {
            Some(i) => {
                let v = i
                    .version
                    .as_ref()
                    .map(|v| v.to_string())
                    .unwrap_or_else(|| "?".into());
                if i.ours {
                    v
                } else if i.running != local::Running::No {
                    format!("{v} (running from {})", i.path.display())
                } else {
                    format!("{v} ({}: {})", i.origin(), i.path.display())
                }
            }
            None => "-".into(),
        };
        let out = r
            .latest
            .as_ref()
            .map(|(_, v)| v.to_string())
            .unwrap_or_else(|| if crate::catalog::builds_here() { "not released" } else { "no download for this system" }.into());
        let needs = r.needs_client().map(|n| format!("  {n}")).unwrap_or_default();
        let mark = if !needs.is_empty() {
            needs.as_str()
        } else if r.update().is_some() {
            "  ← update"
        } else if r.pinned.is_some() && r.available().is_some() {
            "  ← update, kept at this version"
        } else if r.pinned.is_some() {
            "  kept at this version"
        } else {
            ""
        };
        println!(
            "{:<10} {:<16} installed {:<12} released {out}{mark}",
            r.entry.id, r.entry.title, have
        );
    }
    ExitCode::SUCCESS
}

fn cli_check() -> ExitCode {
    let list = match releases::check() {
        Ok(l) => l,
        Err(e) => {
            eprintln!("rivet-manager: {e}");
            return ExitCode::FAILURE;
        }
    };
    let rows = state::rows(&list, settings::Settings::load().channel);
    if let Some(note) = rivet_install::feed::update_note() {
        println!("{note}.");
    }
    let ups = state::updates(&rows);
    if ups.is_empty() {
        println!("The Rivet apps are up to date.");
        return ExitCode::SUCCESS;
    }
    for r in ups {
        if let (Some(i), Some((_, v))) = (&r.installed, r.update()) {
            let have = i
                .version
                .as_ref()
                .map(|v| v.label())
                .unwrap_or_else(|| "?".into());
            println!("{}: {have} → {}", r.entry.title, v.label());
        }
    }
    ExitCode::from(2)
}

/// Install (or update) these apps, or every update when `names` is empty.
fn cli_install(names: &[String]) -> ExitCode {
    let list = releases_now();
    let rows = state::rows(&list, settings::Settings::load().channel);
    let todo: Vec<&state::Row> = if names.is_empty() {
        state::updates(&rows)
    } else {
        let mut out = Vec::new();
        for n in names {
            let n = n.to_lowercase();
            match rows.iter().find(|r| r.entry.named(&n)) {
                Some(r) => out.push(r),
                None => {
                    eprintln!("rivet-manager: no app called {n} (see rivet-manager list)");
                    return ExitCode::FAILURE;
                }
            }
        }
        out
    };
    if todo.is_empty() {
        println!("Nothing to update.");
        return ExitCode::SUCCESS;
    }
    let mut failed = false;
    for r in todo {
        if r.installed.as_ref().is_some_and(|i| !i.ours) && r.install_copy().is_none() {
            eprintln!(
                "{}: not updated here, {}",
                r.entry.title,
                r.installed
                    .as_ref()
                    .map(|i| i.left_alone())
                    .unwrap_or_default()
            );
            continue;
        }
        if let (Some(p), Some(_)) = (&r.pinned, r.available()) {
            println!(
                "{} is kept at {}, so its update waits.",
                r.entry.title,
                p.label()
            );
            continue;
        }
        let Some((rel, v)) = r.update().or(r.latest.as_ref()) else {
            if crate::catalog::builds_here() {
                eprintln!("{}: not released yet", r.entry.title);
            } else {
                eprintln!("{}: no download for this system (build it from source with rivetctl build)", r.entry.title);
            }
            failed = true;
            continue;
        };
        if r.install_copy().is_none()
            && r.installed.as_ref().and_then(|i| i.version.as_ref()) == Some(v)
        {
            println!("{} {} is already installed.", r.entry.title, v.label());
            if let Err(e) = install::list_on_login(&r.entry, &|_| {}) {
                eprintln!("{e}");
                failed = true;
            }
            continue;
        }
        println!("Installing {} {}…", r.entry.title, v.label());
        let saw = r.installed.as_ref().and_then(|i| i.version.as_ref());
        match install::update(&r.entry, rel, saw, &|_| {})
            .and_then(|v| install::list_on_login(&r.entry, &|_| {}).map(|()| v))
        {
            Ok(v) => println!("Installed {} {}.", r.entry.title, v.label()),
            Err(e) => {
                eprintln!("{}: {e}", r.entry.title);
                failed = true;
            }
        }
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn cli_remove(names: &[String]) -> ExitCode {
    if names.is_empty() {
        eprintln!("rivet-manager: remove which app? (see rivet-manager list)");
        return ExitCode::FAILURE;
    }
    let mut failed = false;
    for n in names {
        let n = n.to_lowercase();
        let Some(e) =
            catalog::with_discovered(&releases::load_cached().map(|(l, _)| l).unwrap_or_default())
                .into_iter()
                .find(|e| e.named(&n))
        else {
            eprintln!("rivet-manager: no app called {n} (see rivet-manager list)");
            failed = true;
            continue;
        };
        if !local::bin_home().join(&e.bin).exists() {
            eprintln!(
                "{}: not installed here (in {})",
                e.title,
                local::bin_home().display()
            );
            failed = true;
            continue;
        }
        match local::remove(&e) {
            Ok(()) => println!("Removed {}.", e.title),
            Err(err) => {
                eprintln!("{}: {err}", e.title);
                failed = true;
            }
        }
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

pub const CRASH: rivet_xdg::crash::App = rivet_xdg::crash::App { name: "Rivet Manager", id: "manager", state: "rivet-manager", version: env!("CARGO_PKG_VERSION"), repo: env!("CARGO_PKG_REPOSITORY") };

fn main() -> ExitCode {
    rivet_kit::mem::alloc::setup();
    rivet_install::set_host(rivet_install::Host {
        title: "Rivet Manager",
        version: env!("CARGO_PKG_VERSION"),
        app: "manager",
    });
    rivet_xdg::crash::install(CRASH);
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut screenshot = None;
    if let Some(i) = args.iter().position(|a| a == "--screenshot") {
        args.remove(i);
        if i < args.len() {
            screenshot = Some(PathBuf::from(args.remove(i)));
        }
    }
    if screenshot.is_none() && !matches!(args.first().map(String::as_str), Some("-h" | "--help" | "help" | "-V" | "--version" | "version")) {
        take_over();
    }
    match args.first().map(String::as_str) {
        Some("-h" | "--help" | "help") => {
            println!("{HELP}");
            return ExitCode::SUCCESS;
        }
        Some("-V" | "--version" | "version") => {
            println!("rivet-manager {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Some("--install-desktop-entry") => {
            return match install_desktop_entry() {
                Ok(p) => {
                    println!("Added {}", p.display());
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("rivet-manager: {e}");
                    ExitCode::FAILURE
                }
            };
        }
        Some("--tray" | "tray") => return tray::run(),
        Some("check") => return cli_check(),
        Some("list") => return cli_list(),
        Some("install") => {
            if args.len() < 2 {
                eprintln!("rivet-manager: install which app? (see rivet-manager list)");
                return ExitCode::FAILURE;
            }
            return cli_install(&args[1..]);
        }
        Some("update") => return cli_install(&[]),
        Some("remove") => return cli_remove(&args[1..]),
        Some("remove-welcome") => {
            let Some(manager) = catalog::known().into_iter().find(|e| e.kind == catalog::Kind::Manager) else {
                return ExitCode::FAILURE;
            };
            if local::leftover_before(&manager).is_none() {
                println!("There's no Rivet Welcome here to remove.");
                return ExitCode::SUCCESS;
            }
            return match local::remove_before(&manager) {
                Ok(()) => {
                    println!("Removed Rivet Welcome. Its settings are Rivet Manager's now.");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("Rivet Welcome: {e}");
                    ExitCode::FAILURE
                }
            };
        }
        Some(other) => {
            eprintln!("rivet-manager: unknown option {other} (see --help)");
            return ExitCode::FAILURE;
        }
        None => {}
    }
    let raise = Arc::new(AtomicBool::new(false));
    if screenshot.is_some() {
        let size = std::env::var("RIVET_SHOT_SIZE").ok().and_then(|v| {
            let (w, h) = v.split_once('x')?;
            Some([w.parse().ok()?, h.parse().ok()?])
        });
        rivet_kit::headless::run(size.unwrap_or([1000.0, 720.0]), move |cc| {
            Box::new(gui::ManagerApp::new(cc, screenshot, raise))
        });
        return ExitCode::SUCCESS;
    }
    // One window: a second start brings the first forward instead.
    let ctx_slot: Arc<std::sync::Mutex<Option<eframe::egui::Context>>> = Arc::default();
    let _bus = zbus::blocking::connection::Builder::session()
        .and_then(|b| b.serve_at(WINDOW_PATH, Raise(raise.clone(), ctx_slot.clone())))
        .and_then(|b| b.build())
        .ok()
        .and_then(|conn| {
            use zbus::fdo::{RequestNameFlags, RequestNameReply};
            match conn.request_name_with_flags(WINDOW_NAME, RequestNameFlags::DoNotQueue.into()) {
                Ok(RequestNameReply::PrimaryOwner | RequestNameReply::AlreadyOwner) => {
                    Some(Ok(conn))
                }
                // zbus answers a name someone else holds with NameTaken, not Exists.
                Ok(_) | Err(zbus::Error::NameTaken) => Some(Err(conn)),
                Err(_) => None,
            }
        });
    if let Some(Err(conn)) = &_bus {
        let _ = conn.call_method(
            Some(WINDOW_NAME),
            WINDOW_PATH,
            Some("io.github.ulinaaron.RivetManager1"),
            "Show",
            &(),
        );
        println!("Rivet Manager is already open.");
        return ExitCode::SUCCESS;
    }
    let glass = rivet_kit::glass::see_through("rivet-manager");
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title("Rivet Manager")
        .with_app_id("rivet-manager")
        .with_inner_size([1000.0, 720.0])
        .with_min_inner_size([520.0, 380.0])
        .with_transparent(glass);
    if let Some(icon) = rivet_look::app_icon::start(&gui::ICON) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        persist_window: false,
        ..Default::default()
    };
    rivet_kit::gui_libs::require();
    match eframe::run_native(
        "Rivet Manager",
        options,
        Box::new(move |cc| {
            if let Ok(mut c) = ctx_slot.lock() {
                *c = Some(cc.egui_ctx.clone());
            }
            let app: Box<dyn eframe::App> = Box::new(gui::ManagerApp::new(cc, None, raise));
            Ok(if glass { rivet_kit::glass::clear(app) } else { app })
        }),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rivet-manager: couldn't open the window: {e}");
            ExitCode::FAILURE
        }
    }
}
