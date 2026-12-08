//! Rivet Contacts: people kept as vCard files, one address book a folder, shared with khard and
//! vdirsyncer.

mod app;
mod sample;
mod settings;
mod shell;

use std::path::PathBuf;
use std::process::ExitCode;

const HELP: &str = "Rivet Contacts: people you write to and meet, in address books on this computer

Usage:
  rivet-contacts                       Open the window
  rivet-contacts FILE.vcf              Open the window and import that file
  rivet-contacts --open UID            Open the window on that contact
  rivet-contacts shell-plugin          Run as Rivet Shell's Contacts plugin
  rivet-contacts sync                  Sync every address book that's on a server
  rivet-contacts account list          The accounts address books sync with
  rivet-contacts account add URL USER [NAME]
                                       Add a CardDAV account (the password is read from input)
  rivet-contacts account add google|microsoft ADDRESS
                                       Add the contacts of an account Rivet Calendar or Rivet
                                       Mail signed in to (the browser opens if contacts need
                                       allowing)
  rivet-contacts account remove ID     Remove an account (its contacts on the server stay)
  rivet-contacts --install-desktop-entry
                                       Add Rivet Contacts to the app launcher
  rivet-contacts -h, --help            This help
  rivet-contacts -V, --version         The version

Address books are kept in ~/.local/share/rivet-contacts, one folder each and one
.vcf file per contact, so another program that uses that layout sees the same people.";

pub const CRASH: rivet_xdg::crash::App = rivet_xdg::crash::App { name: "Rivet Contacts", id: "contacts", state: "rivet-contacts", version: env!("CARGO_PKG_VERSION"), repo: env!("CARGO_PKG_REPOSITORY") };

fn install_desktop_entry() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| format!("couldn't find this program: {e}"))?;
    let data = rivet_xdg::places::data_home();
    let entry = data.join("applications/rivet-contacts.desktop");
    let icon = data.join("icons/hicolor/scalable/apps/rivet-contacts.svg");
    let text = include_str!("../data/rivet-contacts.desktop").replace("Exec=rivet-contacts", &format!("Exec=\"{}\"", exe.display()));
    for (p, body) in [(&entry, text.as_str()), (&icon, app::ICON_SVG)] {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        std::fs::write(p, body).map_err(|e| format!("couldn't write {}: {e}", p.display()))?;
    }
    let _ = std::process::Command::new("update-desktop-database").arg(data.join("applications")).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
    let _ = rivet_xdg::launch::set_default_app("rivet-contacts.desktop", "text/vcard");
    Ok(entry)
}

fn fail(e: impl std::fmt::Display) -> ExitCode {
    eprintln!("rivet-contacts: {e}");
    ExitCode::FAILURE
}

fn sync() -> ExitCode {
    let (done, failed) = rivet_card::sync::sync_all(&settings::Settings::load().root());
    println!("{} down, {} up, {} removed, {} merged, {} conflict copies", done.down, done.up, done.removed, done.merged, done.copies);
    for (dir, why) in &failed {
        eprintln!("rivet-contacts: {}: {why}", dir.display());
    }
    if failed.is_empty() { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

fn account(args: &[String]) -> ExitCode {
    let root = settings::Settings::load().root();
    let added = |r: Result<Vec<PathBuf>, String>| match r {
        Ok(dirs) => {
            println!("Added {} address book{}", dirs.len(), if dirs.len() == 1 { "" } else { "s" });
            sync()
        }
        Err(e) => fail(e),
    };
    match (args.first().map(String::as_str), args.get(1).map(String::as_str)) {
        (Some("list"), _) => {
            for a in rivet_card::accounts::accounts() {
                let kind = a.provider.map(|p| p.key()).unwrap_or("carddav");
                println!("{}\t{kind}\t{}\t{}", a.id, a.user, a.name);
            }
            ExitCode::SUCCESS
        }
        (Some("remove"), Some(id)) => match rivet_card::sync::remove_account(&root, id) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => fail(e),
        },
        (Some("add"), Some(kind @ ("google" | "microsoft"))) => {
            let Some(user) = args.get(2) else { return fail(format!("account add {kind} ADDRESS")) };
            let Some(s) = rivet_card::sync::sign_ins().into_iter().find(|s| s.provider.is_some_and(|p| p.key() == kind) && s.user.eq_ignore_ascii_case(user)) else {
                return fail(format!("{user} isn't signed in. Add it in Rivet Calendar or Rivet Mail first."));
            };
            let stop = std::sync::atomic::AtomicBool::new(false);
            added(rivet_card::sync::add_signed_in(&root, &s, &stop))
        }
        (Some("add"), Some(url)) => {
            let Some(user) = args.get(2) else { return fail("account add URL USER [NAME] (the password is read from input)") };
            if std::io::IsTerminal::is_terminal(&std::io::stdin()) {
                eprint!("Password: ");
            }
            let mut pass = String::new();
            let _ = std::io::stdin().read_line(&mut pass);
            added(rivet_card::sync::add_carddav(&root, url, user, pass.trim_end_matches(['\r', '\n']), &args[3..].join(" ")))
        }
        _ => fail("account list | account add URL USER [NAME] | account add google|microsoft ADDRESS | account remove ID"),
    }
}

fn main() -> ExitCode {
    rivet_xdg::crash::install(CRASH);
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let screenshot = args.iter().position(|a| a == "--screenshot").and_then(|i| {
        args.remove(i);
        (i < args.len()).then(|| PathBuf::from(args.remove(i)))
    });
    match args.first().map(String::as_str) {
        Some("-h" | "--help" | "help") => {
            println!("{HELP}");
            return ExitCode::SUCCESS;
        }
        Some("-V" | "--version" | "version") => {
            println!("rivet-contacts {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Some("shell-plugin") => return shell::run(),
        Some("sync") => return sync(),
        Some("account") => return account(&args[1..]),
        Some("--install-desktop-entry") => {
            return match install_desktop_entry() {
                Ok(p) => {
                    println!("Added {}", p.display());
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("rivet-contacts: {e}");
                    ExitCode::FAILURE
                }
            };
        }
        _ => {}
    }
    let open = args.iter().position(|a| a == "--open").and_then(|i| args.get(i + 1).cloned());
    let import = args.into_iter().find(|a| !a.starts_with('-') && Some(a) != open.as_ref()).map(PathBuf::from);
    if screenshot.is_some() {
        rivet_xdg::crash::NO_WRITE.store(true, std::sync::atomic::Ordering::Relaxed);
        let size = std::env::var("RIVET_SHOT_SIZE").ok().and_then(|v| {
            let (w, h) = v.split_once('x')?;
            Some([w.parse().ok()?, h.parse().ok()?])
        });
        rivet_kit::headless::run(size.unwrap_or([1100.0, 720.0]), move |cc| Box::new(app::ContactsApp::new(cc, import, None, screenshot)));
        return ExitCode::SUCCESS;
    }
    let mut viewport = eframe::egui::ViewportBuilder::default().with_title("Rivet Contacts").with_app_id("rivet-contacts").with_inner_size([1100.0, 720.0]).with_min_inner_size([420.0, 480.0]);
    if let Some(img) = rivet_look::icons::render_svg(app::ICON_SVG.as_bytes(), 128) {
        let rgba = img.pixels.iter().flat_map(|p| p.to_srgba_unmultiplied()).collect();
        viewport = viewport.with_icon(eframe::egui::IconData { rgba, width: 128, height: 128 });
    }
    let options = eframe::NativeOptions { viewport, persist_window: false, ..Default::default() };
    match eframe::run_native("Rivet Contacts", options, Box::new(move |cc| Ok(Box::new(app::ContactsApp::new(cc, import, open, None))))) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rivet-contacts: couldn't open the window: {e}");
            ExitCode::FAILURE
        }
    }
}
