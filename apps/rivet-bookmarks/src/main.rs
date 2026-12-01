//! Rivet Bookmarks: bookmarks in groups, kept in a plain file. The window (`gui`) is where
//! they're arranged; `rivet-bookmarks serve` is the start page drawn from them for the
//! browser's home page (`serve`); and `rivet-bookmarks shell-plugin` puts them on Rivet
//! Shell's panel and in its launcher (`shell`). A link opens in the default browser wherever
//! it's chosen.

mod browsers;
mod gui;
mod icons;
mod import;
mod prefs;
mod serve;
mod service;
mod shell;
mod store;

use std::path::PathBuf;
use std::process::ExitCode;

const HELP: &str = "Rivet Bookmarks: bookmarks in groups, and a start page drawn from them

Usage:
  rivet-bookmarks                  Open the window
  rivet-bookmarks open TEXT        Open the first bookmark whose name or address has TEXT
  rivet-bookmarks list             Print every bookmark, a line each
  rivet-bookmarks import FILE|DIR  Add bookmarks from a browser's exported file, or from
                                   HomeLink's folder or its links.json
  rivet-bookmarks import [--stop-homelink]
                                   Add bookmarks from the HomeLink on this computer, then
                                   offer to stop its service (or stop it without asking)
  rivet-bookmarks export FILE      Write the bookmarks as a file browsers import (.html), or as
                                   HomeLink's links.json (.json)
  rivet-bookmarks serve [--port N] The start page, on 127.0.0.1 (port 7718 unless set)
  rivet-bookmarks service on|off|status
                                   Start the start page with your session, or stop doing so
  rivet-bookmarks homepage on|off|status [BROWSER]
                                   Make the start page each browser's home page (or one's,
                                   by name), or stop doing so
  rivet-bookmarks shell-plugin     Rivet Shell's Bookmarks plugin (the shell starts it)
  rivet-bookmarks --install-desktop-entry
                                   Add Rivet Bookmarks to the app launcher (for this user)
  rivet-bookmarks -h, --help       This help
  rivet-bookmarks -V, --version    The version

The bookmarks are kept in ~/.local/share/rivet-bookmarks/bookmarks, a plain file you can edit.";

/// Open a link in the person's default browser, the way every link here is opened: through the
/// desktop's handler for its kind (xdg-open, which asks mimeapps.list), never a browser chosen
/// here.
pub fn open_link(url: &str) -> Result<(), String> {
    let url = url.trim();
    if url.is_empty() {
        return Err("This link has no address.".into());
    }
    rivet_xdg::launch::open_url(url).map_err(|_| "Couldn't open the link. Install xdg-utils so links open in your browser.".to_string())
}

fn install_desktop_entry() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| format!("couldn't find this program: {e}"))?;
    let data = rivet_xdg::places::data_home();
    let entry = data.join("applications/rivet-bookmarks.desktop");
    let icon = data.join("icons/hicolor/scalable/apps/rivet-bookmarks.svg");
    let text = include_str!("../data/rivet-bookmarks.desktop").replace("Exec=rivet-bookmarks", &format!("Exec=\"{}\"", exe.display()));
    for (p, body) in [(&entry, text.as_str()), (&icon, gui::ICON_SVG)] {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        std::fs::write(p, body).map_err(|e| format!("couldn't write {}: {e}", p.display()))?;
    }
    let _ = std::process::Command::new("update-desktop-database").arg(data.join("applications")).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
    Ok(entry)
}

fn fail(e: impl std::fmt::Display) -> ExitCode {
    eprintln!("rivet-bookmarks: {e}");
    ExitCode::FAILURE
}

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut screenshot = None;
    if let Some(i) = args.iter().position(|a| a == "--screenshot") {
        args.remove(i);
        if i < args.len() {
            screenshot = Some(PathBuf::from(args.remove(i)));
        }
    }
    let rest = || args[1..].join(" ");
    match args.first().map(String::as_str) {
        Some("-h" | "--help" | "help") => {
            println!("{HELP}");
            return ExitCode::SUCCESS;
        }
        Some("-V" | "--version" | "version") => {
            println!("rivet-bookmarks {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Some("--install-desktop-entry") => {
            return match install_desktop_entry() {
                Ok(p) => {
                    println!("Added {}", p.display());
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            };
        }
        Some("shell-plugin") => return shell::run(),
        Some("serve") => {
            let mut s = store::Settings::load();
            if let Some(i) = args.iter().position(|a| a == "--port") {
                match args.get(i + 1).and_then(|p| p.parse().ok()) {
                    Some(p) => s.port = p,
                    None => return fail("--port takes a number"),
                }
            }
            return serve::run(s.port).map(|_| ExitCode::SUCCESS).unwrap_or_else(fail);
        }
        Some("service") => {
            let r = match args.get(1).map(String::as_str) {
                Some("on") => service::install().map(|_| format!("The start page starts with your session: {}", store::Settings::load().address())),
                Some("off") => service::remove().map(|_| "The start page no longer starts with your session.".into()),
                Some("status") | None => Ok(service::status().describe()),
                Some(o) => Err(format!("service takes on, off or status, not {o:?}")),
            };
            return match r {
                Ok(t) => {
                    println!("{t}");
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            };
        }
        Some("homepage") => {
            let which = args.get(2).map(|s| s.to_lowercase());
            let found: Vec<browsers::Browser> = browsers::found(&rivet_xdg::places::home()).into_iter().filter(|b| which.as_ref().is_none_or(|w| b.name.to_lowercase() == *w)).collect();
            if found.is_empty() {
                return fail(format!("no browser found here: set its home page to {} in its settings", store::Settings::load().address()));
            }
            let addr = store::Settings::load().address();
            let mut failed = false;
            for b in found {
                let r = match args.get(1).map(String::as_str) {
                    Some("on") => b.turn_on(&addr).map(|_| if b.running() { "uses the start page from its next start" } else { "uses the start page" }),
                    Some("off") => b.turn_off().map(|_| "no longer uses the start page"),
                    _ => Ok(match (b.profile.is_some(), b.is_on(), b.running()) {
                        (false, _, _) => "has no profile yet: open it once",
                        (_, true, true) => "uses the start page (open now)",
                        (_, true, false) => "uses the start page",
                        (_, false, _) => "doesn't use the start page",
                    }),
                };
                match r {
                    Ok(t) => println!("{}: {t}", b.name),
                    Err(e) => {
                        eprintln!("{}: {e}", b.name);
                        failed = true;
                    }
                }
            }
            return if failed { ExitCode::FAILURE } else { ExitCode::SUCCESS };
        }
        Some("list") => {
            for g in store::Book::load().groups {
                for l in g.links {
                    println!("{}\t{}\t{}", g.name, l.title(), l.url);
                }
            }
            return ExitCode::SUCCESS;
        }
        Some("open") => {
            let q = rest().to_lowercase();
            let book = store::Book::load();
            let found = book.links().map(|(_, _, l)| l).find(|l| l.name.to_lowercase().contains(&q) || l.url.to_lowercase().contains(&q));
            return match found {
                Some(l) => open_link(&l.url).map(|_| ExitCode::SUCCESS).unwrap_or_else(fail),
                None => fail(format!("no bookmark has {q:?} in its name or address")),
            };
        }
        Some("import") => {
            let stop = args.iter().any(|a| a == "--stop-homelink");
            let named: Vec<&String> = args[1..].iter().filter(|a| *a != "--stop-homelink").collect();
            let found = if named.is_empty() { import::find() } else { None };
            let p = match (&found, named.is_empty()) {
                (Some(h), _) => h.dir.clone(),
                (None, true) => return fail("no HomeLink found here: name its folder, or a bookmarks file"),
                (None, false) => PathBuf::from(named.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(" ")),
            };
            return match import::read(&p) {
                Ok(imported) => {
                    let (mut book, mut s) = (store::Book::load(), store::Settings::load());
                    let added = import::apply(&mut book, &mut s, imported);
                    if let Err(e) = book.save() {
                        return fail(e);
                    }
                    s.save();
                    println!("Added {added} links from {}.", p.display());
                    if let Some(svc) = found.and_then(|h| h.service).filter(service::unit_active) {
                        use std::io::IsTerminal;
                        let yes = stop || {
                            if std::io::stdin().is_terminal() {
                                eprint!("Stop HomeLink's service ({})? Its files stay as they are. [y/N] ", svc.unit);
                                let mut a = String::new();
                                let _ = std::io::stdin().read_line(&mut a);
                                a.trim().eq_ignore_ascii_case("y")
                            } else {
                                false
                            }
                        };
                        if yes {
                            if let Err(e) = service::stop_homelink(&svc) {
                                return fail(e);
                            }
                            println!("Stopped HomeLink ({}).", svc.unit);
                        } else {
                            println!("HomeLink is still running ({}). Stop it with: rivet-bookmarks import --stop-homelink", svc.unit);
                        }
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            };
        }
        Some("export") => {
            let p = PathBuf::from(rest());
            let book = store::Book::load();
            let text = if p.extension().is_some_and(|e| e == "json") { import::to_homelink(&book) } else { import::to_browser_html(&book) };
            return match std::fs::write(&p, text) {
                Ok(()) => {
                    println!("Exported {} links to {}", book.link_count(), p.display());
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            };
        }
        Some(other) => return fail(format!("unknown option {other:?} (see --help)")),
        None => {}
    }
    if screenshot.is_some() {
        store::NO_SAVE.store(true, std::sync::atomic::Ordering::Relaxed);
        let size = std::env::var("RIVET_SHOT_SIZE").ok().and_then(|v| {
            let (w, h) = v.split_once('x')?;
            Some([w.parse().ok()?, h.parse().ok()?])
        });
        rivet_kit::headless::run(size.unwrap_or([1040.0, 700.0]), move |cc| Box::new(gui::BookmarksApp::new(cc, screenshot)));
        return ExitCode::SUCCESS;
    }
    let mut viewport = eframe::egui::ViewportBuilder::default().with_title("Rivet Bookmarks").with_app_id("rivet-bookmarks").with_inner_size([1040.0, 700.0]).with_min_inner_size([520.0, 400.0]);
    if let Some(img) = rivet_look::icons::render_svg(gui::ICON_SVG.as_bytes(), 128) {
        let rgba = img.pixels.iter().flat_map(|p| p.to_srgba_unmultiplied()).collect();
        viewport = viewport.with_icon(eframe::egui::IconData { rgba, width: 128, height: 128 });
    }
    let options = eframe::NativeOptions { viewport, persist_window: false, ..Default::default() };
    match eframe::run_native("Rivet Bookmarks", options, Box::new(|cc| Ok(Box::new(gui::BookmarksApp::new(cc, None))))) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => fail(format!("couldn't open the window: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    /// A link opens through the desktop's default handler: `xdg-open` with the address, which
    /// picks the browser from mimeapps.list. A stand-in `xdg-open` on PATH records what it's given.
    #[test]
    fn links_open_through_the_default_handler() {
        let dir = std::env::temp_dir().join(format!("rivet-bookmarks-open-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("log");
        let fake = dir.join("xdg-open");
        std::fs::write(&fake, format!("#!/bin/sh\nprintf '%s\\n' \"$@\" >> '{}'\n", log.display())).unwrap();
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
        let path = std::env::var("PATH").unwrap_or_default();
        // Safe here: no other test in this program reads PATH or starts a program by name.
        unsafe { std::env::set_var("PATH", format!("{}:{path}", dir.display())) };
        super::open_link(" https://example.org/a?b=c ").unwrap();
        let mut said = String::new();
        for _ in 0..50 {
            said = std::fs::read_to_string(&log).unwrap_or_default();
            if !said.is_empty() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        unsafe { std::env::set_var("PATH", path) };
        assert_eq!(said, "https://example.org/a?b=c\n");
        assert!(super::open_link("  ").is_err());
        let _ = std::fs::remove_dir_all(dir);
    }
}
