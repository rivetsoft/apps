//! Rivet Bookmarks: bookmarks in groups, kept in a plain file. The window (`gui`) is where
//! they're arranged; `rivet-bookmarks serve` is the start page drawn from them for the
//! browser's home page (`serve`); and `rivet-bookmarks shell-plugin` puts them on Rivet
//! Shell's panel and in its launcher (`shell`). A link opens in the default browser wherever
//! it's chosen.

#![cfg_attr(not(test), forbid(unsafe_code))]

mod browsers;
mod cloud;
mod group_icons;
mod gui;
mod icons;
mod import;
mod keys;
mod mcp;
mod prefs;
mod serve;
mod service;
mod shell;
mod store;

use std::path::PathBuf;
use std::process::ExitCode;

const HELP: &str = "Rivet Bookmarks: keep your bookmarks in groups, with a start page for your browser

Usage:
  rivet-bookmarks                  Open the window
  rivet-bookmarks open TEXT        Open the first bookmark whose name or address has TEXT
  rivet-bookmarks list             Print every bookmark, a line each
  rivet-bookmarks import FILE      Add bookmarks from a browser's exported bookmarks file
  rivet-bookmarks export FILE      Write the bookmarks as a file browsers import
  rivet-bookmarks serve [--port N] The start page, on 127.0.0.1 (port 7718 unless set)
  rivet-bookmarks service on|off  Start the start page with your session, or stop doing so
  rivet-bookmarks service status|start|stop|restart
                                   How the start page is doing; start, stop or restart it now
  rivet-bookmarks homepage on|off|status [BROWSER]
                                   Make the start page each browser's home page (or one's,
                                   by name), or stop doing so
  rivet-bookmarks shell-plugin     Rivet Shell's Bookmarks plugin (the shell starts it)
  rivet-bookmarks mcp              Serve the bookmarks to AI assistants as tools, over standard
                                   input and output (MCP)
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
    rivet_xdg::install::refuse_dev("a launcher entry")?;
    let exe = std::env::current_exe().map_err(|e| format!("couldn't find this program: {e}"))?;
    let data = rivet_xdg::places::data_home();
    let entry = data.join("applications/rivet-bookmarks.desktop");
    let icon = data.join("icons/hicolor/scalable/apps/rivet-bookmarks.svg");
    let text = include_str!("../data/rivet-bookmarks.desktop").replace("Exec=rivet-bookmarks", &format!("Exec=\"{}\"", exe.display()));
    for (p, body) in [(&entry, text.as_str()), (&icon, gui::ICON.desktop())] {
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

/// Where crash reports go, and what the notice after one says.
pub const CRASH: rivet_xdg::crash::App = rivet_xdg::crash::App { name: "Rivet Bookmarks", id: "bookmarks", state: "rivet-bookmarks", version: env!("CARGO_PKG_VERSION"), repo: env!("CARGO_PKG_REPOSITORY") };

fn main() -> ExitCode {
    rivet_kit::mem::alloc::setup();
    rivet_xdg::crash::install(CRASH);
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
                    // An install or update: a start page already turned on runs the program just
                    // installed, from wherever it was turned on.
                    match service::repair(true) {
                        Ok(Some(t)) => println!("{t}"),
                        Ok(None) => {}
                        Err(e) => eprintln!("rivet-bookmarks: {e}"),
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            };
        }
        Some("shell-plugin") => return shell::run(),
        Some("mcp") => return mcp::serve(),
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
                Some("start" | "restart") => service::start().map(|_| service::status().describe()),
                Some("stop") => service::stop().map(|_| "The start page stopped. It starts again when you log in, or with: rivet-bookmarks service start".into()),
                Some("status") | None => {
                    let s = service::status();
                    println!("{}", s.describe());
                    return if s.failed() { ExitCode::FAILURE } else { ExitCode::SUCCESS };
                }
                Some(o) => Err(format!("service takes on, off, status, start, stop or restart, not {o:?}")),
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
            let p = PathBuf::from(rest());
            if p.as_os_str().is_empty() {
                return fail("name a bookmarks file a browser exported");
            }
            return match import::read(&p) {
                Ok(imported) => {
                    let mut book = store::Book::load();
                    let added = book.merge(imported);
                    if let Err(e) = book.save() {
                        return fail(e);
                    }
                    println!("Added {added} links from {}.", p.display());
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            };
        }
        Some("export") => {
            let p = PathBuf::from(rest());
            let book = store::Book::load();
            return match std::fs::write(&p, import::to_browser_html(&book)) {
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
        rivet_xdg::crash::NO_WRITE.store(true, std::sync::atomic::Ordering::Relaxed);
        store::NO_SAVE.store(true, std::sync::atomic::Ordering::Relaxed);
        let size = std::env::var("RIVET_SHOT_SIZE").ok().and_then(|v| {
            let (w, h) = v.split_once('x')?;
            Some([w.parse().ok()?, h.parse().ok()?])
        });
        rivet_kit::headless::run(size.unwrap_or([1040.0, 700.0]), move |cc| Box::new(gui::BookmarksApp::new(cc, screenshot)));
        return ExitCode::SUCCESS;
    }
    let glass = rivet_kit::glass::see_through("rivet-bookmarks");
    let mut viewport = eframe::egui::ViewportBuilder::default().with_title("Rivet Bookmarks").with_app_id("rivet-bookmarks").with_inner_size([1040.0, 700.0]).with_min_inner_size([520.0, 400.0]).with_transparent(glass);
    if let Some(icon) = rivet_look::app_icon::start(&gui::ICON) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions { viewport, persist_window: false, ..Default::default() };
    rivet_kit::gui_libs::require();
    // In the registry, so `mcp --all` in any Rivetsoft app finds this one however it was installed.
    rivet_tools::announce("bookmarks", "rivet-bookmarks", "Rivet Bookmarks", env!("CARGO_PKG_VERSION"), &mcp::tools());
    match eframe::run_native(
        "Rivet Bookmarks",
        options,
        Box::new(move |cc| {
            let app: Box<dyn eframe::App> = Box::new(gui::BookmarksApp::new(cc, None));
            Ok(if glass { rivet_kit::glass::clear(app) } else { app })
        }),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => fail(format!("couldn't open the window: {e}")),
    }
}

#[cfg(test)]
mod tests {

    /// A link opens through the desktop's default handler: `xdg-open` with the address, which
    /// picks the browser from mimeapps.list. A stand-in `xdg-open` on PATH records what it's given.
    #[test]
    fn links_open_through_the_default_handler() {
        let dir = std::env::temp_dir().join(format!("rivet-bookmarks-open-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("log");
        let fake = dir.join("xdg-open");
        // Written by a shell, not by this process: a test on another thread that starts a program
        // while this one holds the file open for writing would make running it fail as busy.
        let text = format!("#!/bin/sh\nprintf '%s\\n' \"$@\" >> '{}'\n", log.display());
        let mut writer = std::process::Command::new("sh").args(["-c", "cat > \"$1\" && chmod 755 \"$1\"", "sh"]).arg(&fake).stdin(std::process::Stdio::piped()).spawn().unwrap();
        std::io::Write::write_all(&mut writer.stdin.take().unwrap(), text.as_bytes()).unwrap();
        assert!(writer.wait().unwrap().success());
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
