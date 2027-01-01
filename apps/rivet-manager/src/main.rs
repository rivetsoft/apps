//! Rivet Manager: installs and updates the Rivet apps from their GitHub releases, and keeps a
//! tray icon that looks for new ones.

mod gui;
mod keys;
mod settings;
mod tray;

rivet_i18n::catalog!("rivet-manager");

// The engine, shared with rivetctl.
use rivet_install::{catalog, doctor, install, local, releases, session, state};

use rivet_i18n::t;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

/// `rivet-manager --help`: each command with what it does, lined up after it.
fn help() -> String {
    let rows = [
        ("rivet-manager", t!("help-open")),
        ("rivet-manager --tray", t!("help-tray")),
        ("rivet-manager check", t!("help-check")),
        ("rivet-manager --system", t!("help-system")),
        ("rivet-manager list", t!("help-list")),
        ("rivet-manager install APP...", t!("help-install")),
        ("rivet-manager update", t!("help-update")),
        ("rivet-manager remove APP...", t!("help-remove")),
        ("rivet-manager remove-welcome", t!("help-remove-welcome")),
        ("rivet-manager --install-desktop-entry", t!("help-desktop-entry")),
        ("rivet-manager -h, --help", t!("help-help")),
        ("rivet-manager -V, --version", t!("help-version")),
    ];
    let col = 36;
    let mut out = format!("{}\n\n{}\n", t!("help-title"), t!("help-usage"));
    for (cmd, what) in rows {
        let cmd = format!("  {cmd}");
        // A command too long for the column has its words on the next line.
        if cmd.chars().count() < col {
            out.push_str(&format!("{cmd:<col$}"));
        } else {
            out.push_str(&cmd);
            out.push('\n');
            out.push_str(&" ".repeat(col));
        }
        let mut lines = what.lines();
        out.push_str(lines.next().unwrap_or(""));
        out.push('\n');
        for l in lines {
            out.push_str(&" ".repeat(col));
            out.push_str(l);
            out.push('\n');
        }
    }
    out.push('\n');
    out.push_str(t!("help-old-name"));
    out.push_str("\n\n");
    out.push_str(&t!("help-where", url = "https://github.com/rivetsoft/apps/releases"));
    out
}

/// The window's name on the session bus: a second `rivet-manager` asks it to come forward.
const WINDOW_NAME: &str = "io.github.ulinaaron.RivetManager";
const WINDOW_PATH: &str = "/io/github/ulinaaron/RivetManager";

struct Raise(
    Arc<AtomicBool>,
    Arc<std::sync::Mutex<Option<eframe::egui::Context>>>,
    /// The System view was asked for (1), or the system's update (2).
    Arc<AtomicU8>,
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

    /// Come forward on the System view, and start its update when `update` says so (the
    /// password window still asks).
    fn show_system(&self, update: bool) {
        self.2.store(if update { 2 } else { 1 }, Ordering::Relaxed);
        self.show();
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
    let exe = local::this_exe().ok_or(t!("error-no-program"))?;
    let data = rivet_xdg::places::data_home();
    let entry = data.join("applications/rivet-manager.desktop");
    let icon = data.join("icons/hicolor/scalable/apps/rivet-manager.svg");
    let text = include_str!("../data/rivet-manager.desktop")
        .replace("Exec=rivet-manager", &format!("Exec=\"{}\"", exe.display()));
    for (p, body) in [(&entry, text.as_str()), (&icon, gui::ICON.desktop())] {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        std::fs::write(p, body).map_err(|e| t!("error-write", path = p.display().to_string(), error = e.to_string()))?;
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
            .map_err(|e| t!("error-make", path = alias.display().to_string(), error = e.to_string()))?;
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

/// What Rivet Manager lists: the apps, with Rivet Shell and Softcore only where it installed
/// them itself, to update or remove. The desktop comes from its packages, Rivet Mixtape or rivetctl.
fn rows(list: &[releases::Release], channel: settings::Channel) -> Vec<state::Row> {
    let mut rows = state::rows(list, channel);
    rows.retain(listed);
    rows
}

fn listed(r: &state::Row) -> bool {
    !matches!(r.entry.kind, catalog::Kind::Shell | catalog::Kind::Compositor) || r.installed.as_ref().is_some_and(|i| i.ours)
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
    for r in rows(&list, settings::Settings::load().channel) {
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
                    t!("cli-running-from", version = v, path = i.path.display().to_string())
                } else {
                    t!("cli-from", version = v, origin = i.origin(), path = i.path.display().to_string())
                }
            }
            None => "-".into(),
        };
        let out = r
            .latest
            .as_ref()
            .map(|(_, v)| v.to_string())
            .unwrap_or_else(|| if crate::catalog::builds_here() { t!("cli-not-released") } else { t!("cli-no-download") }.into());
        let needs = r.needs_client().map(|n| format!("  {n}")).unwrap_or_default();
        let mark = if !needs.is_empty() {
            needs
        } else if r.update().is_some() {
            format!("  {}", t!("cli-mark-update"))
        } else if r.pinned.is_some() && r.available().is_some() {
            format!("  {}", t!("cli-mark-update-kept"))
        } else if r.pinned.is_some() {
            format!("  {}", t!("cli-mark-kept"))
        } else {
            String::new()
        };
        println!("{}", t!("cli-list-line", id = format!("{:<10}", r.entry.id), title = format!("{:<16}", r.entry.title), have = format!("{have:<12}"), out = out, mark = mark));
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
    let rows = rows(&list, settings::Settings::load().channel);
    if let Some(note) = rivet_install::feed::update_note() {
        println!("{note}.");
    }
    let ups = state::updates(&rows);
    if ups.is_empty() {
        println!("{}", t!("cli-up-to-date"));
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
    let rows = rows(&list, settings::Settings::load().channel);
    let todo: Vec<&state::Row> = if names.is_empty() {
        state::updates(&rows)
    } else {
        let mut out = Vec::new();
        for n in names {
            let n = n.to_lowercase();
            match rows.iter().find(|r| r.entry.named(&n)) {
                Some(r) => out.push(r),
                None if catalog::known().iter().any(|e| e.named(&n) && matches!(e.kind, catalog::Kind::Shell | catalog::Kind::Compositor)) => {
                    eprintln!("rivet-manager: {}", t!("apps-desktop-elsewhere"));
                    return ExitCode::FAILURE;
                }
                None => {
                    eprintln!("{}", t!("cli-no-app", name = n));
                    return ExitCode::FAILURE;
                }
            }
        }
        out
    };
    if todo.is_empty() {
        println!("{}", t!("cli-nothing-to-update"));
        return ExitCode::SUCCESS;
    }
    let mut failed = false;
    let cancel = rivet_install::build::Cancel::default();
    if todo.iter().any(|r| rivet_install::build::wanted(&r.entry.id)) {
        rivet_install::build::cancel_on_signals(&cancel);
    }
    for r in todo {
        if cancel.asked() {
            break;
        }
        if r.installed.as_ref().is_some_and(|i| !i.ours) && r.install_copy().is_none() {
            eprintln!("{}", t!("cli-not-updated-here", app = r.entry.title.as_str(), why = r.installed.as_ref().map(|i| i.left_alone()).unwrap_or_default()));
            continue;
        }
        if let (Some(p), Some(_)) = (&r.pinned, r.available()) {
            println!("{}", t!("cli-kept-waits", app = r.entry.title.as_str(), version = p.label()));
            continue;
        }
        let Some((rel, v)) = r.update().or(r.latest.as_ref()) else {
            if crate::catalog::builds_here() {
                eprintln!("{}", t!("cli-not-released-yet", app = r.entry.title.as_str()));
            } else {
                eprintln!("{}", t!("cli-no-download-build", app = r.entry.title.as_str()));
            }
            failed = true;
            continue;
        };
        if r.install_copy().is_none()
            && r.installed.as_ref().and_then(|i| i.version.as_ref()) == Some(v)
        {
            println!("{}", t!("cli-already-installed", app = r.entry.title.as_str(), version = v.label()));
            if let Err(e) = install::list_on_login(&r.entry, &|_| {}) {
                eprintln!("{e}");
                failed = true;
            }
            continue;
        }
        println!("{}", t!("cli-installing", app = r.entry.title.as_str(), version = v.label()));
        let saw = r.installed.as_ref().and_then(|i| i.version.as_ref());
        let said = std::cell::Cell::new(None);
        let show = |s: install::Stage| {
            // A build takes minutes: say each new step once.
            if matches!(s, install::Stage::Building { .. } | install::Stage::Waiting) && said.replace(Some(std::mem::discriminant(&s))) != Some(std::mem::discriminant(&s)) {
                println!("{}", s.label());
            }
        };
        match rivet_install::build::or_download(&r.entry, rel, saw, &show, &cancel)
            .and_then(|v| install::list_on_login(&r.entry, &|_| {}).map(|()| v))
        {
            Ok(v) => println!("{}", t!("cli-installed", app = r.entry.title.as_str(), version = v.label())),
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
        eprintln!("{}", t!("cli-remove-which"));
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
            eprintln!("{}", t!("cli-no-app", name = n));
            failed = true;
            continue;
        };
        if !local::bin_home().join(&e.bin).exists() {
            eprintln!("{}", t!("cli-not-installed-here", app = e.title.as_str(), folder = local::bin_home().display().to_string()));
            failed = true;
            continue;
        }
        match local::remove(&e) {
            Ok(()) => println!("{}", t!("cli-removed", app = e.title.as_str())),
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
    rivet_i18n::register(&I18N);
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
    let goto = Arc::new(AtomicU8::new(0));
    match args.first().map(String::as_str) {
        Some("-h" | "--help" | "help") => {
            println!("{}", help());
            return ExitCode::SUCCESS;
        }
        Some("-V" | "--version" | "version") => {
            println!("rivet-manager {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Some("--install-desktop-entry") => {
            return match install_desktop_entry() {
                Ok(p) => {
                    println!("{}", t!("cli-added", path = p.display().to_string()));
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("rivet-manager: {e}");
                    ExitCode::FAILURE
                }
            };
        }
        Some("--tray" | "tray") => return tray::run(),
        // The window on its System view; --system-update also starts the update.
        Some("--system") => goto.store(1, Ordering::Relaxed),
        Some("--system-update") => goto.store(2, Ordering::Relaxed),
        Some("check") => return cli_check(),
        Some("list") => return cli_list(),
        Some("install") => {
            if args.len() < 2 {
                eprintln!("{}", t!("cli-install-which"));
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
                println!("{}", t!("cli-no-welcome"));
                return ExitCode::SUCCESS;
            }
            return match local::remove_before(&manager) {
                Ok(()) => {
                    println!("{}", t!("cli-welcome-removed"));
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("Rivet Welcome: {e}");
                    ExitCode::FAILURE
                }
            };
        }
        Some(other) => {
            eprintln!("{}", t!("cli-unknown-option", option = other));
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
            Box::new(gui::ManagerApp::new(cc, screenshot, raise, goto))
        });
        return ExitCode::SUCCESS;
    }
    // One window: a second start brings the first forward instead.
    let ctx_slot: Arc<std::sync::Mutex<Option<eframe::egui::Context>>> = Arc::default();
    let _bus = zbus::blocking::connection::Builder::session()
        .and_then(|b| b.serve_at(WINDOW_PATH, Raise(raise.clone(), ctx_slot.clone(), goto.clone())))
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
        let _ = match goto.load(Ordering::Relaxed) {
            0 => conn.call_method(Some(WINDOW_NAME), WINDOW_PATH, Some("io.github.ulinaaron.RivetManager1"), "Show", &()),
            n => conn.call_method(Some(WINDOW_NAME), WINDOW_PATH, Some("io.github.ulinaaron.RivetManager1"), "ShowSystem", &(n == 2)),
        };
        println!("{}", t!("cli-already-open"));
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
            let app: Box<dyn eframe::App> = Box::new(gui::ManagerApp::new(cc, None, raise, goto));
            Ok(if glass { rivet_kit::glass::clear(app) } else { app })
        }),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{}", t!("cli-window-failed", error = e.to_string()));
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_word_is_translated() {
        assert_eq!(crate::I18N.problems(), Vec::<String>::new());
    }
}
