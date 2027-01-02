//! Rivet Long Shot: open a picture and step through the rest of its folder, with zoom, turning,
//! slideshows, camera details and animations. Reading pictures is the `rivet-media` crate's
//! work, and the stage that zooms and turns them is the one Rivet Files' Preview uses too.

#![forbid(unsafe_code)]

mod demo;
mod folder;
mod gui;
mod keys;
mod loader;
mod mcp;
mod prefs;
mod save;
mod settings;

rivet_i18n::catalog!("rivet-longshot");

use rivet_i18n::t;
use std::path::PathBuf;
use std::process::ExitCode;

/// Where crash reports go, and the issue form they're shared on.
pub const CRASH: rivet_xdg::crash::App = rivet_xdg::crash::App { name: "Rivet Long Shot", id: "longshot", state: "rivet-longshot", version: env!("CARGO_PKG_VERSION"), repo: env!("CARGO_PKG_REPOSITORY") };

/// `rivet-longshot --help`: each command with what it does, lined up after it.
fn help() -> String {
    let rows = [
        ("rivet-longshot", t!("help-open-empty")),
        ("rivet-longshot PICTURE", t!("help-open-picture")),
        ("rivet-longshot FOLDER", t!("help-open-folder")),
        ("rivet-longshot --sort name|size|type|modified [--desc] PICTURE", t!("help-sort")),
        ("rivet-longshot --slideshow PICTURE", t!("help-slideshow")),
        ("rivet-longshot mcp", t!("help-mcp")),
        ("rivet-longshot --install-desktop-entry", t!("help-desktop-entry")),
        ("rivet-longshot -h, --help", t!("help-help")),
        ("rivet-longshot -V, --version", t!("help-version")),
    ];
    let (col, under) = (40, 36);
    let mut out = format!("{}\n\n{}\n", t!("help-title"), t!("help-usage"));
    for (cmd, what) in rows {
        let cmd = format!("  {cmd}");
        // A command too long for the column has its words on the lines under it.
        let mut lines = what.lines();
        if cmd.chars().count() < col {
            out.push_str(&format!("{cmd:<col$}{}\n", lines.next().unwrap_or("")));
        } else {
            out.push_str(&cmd);
            out.push('\n');
        }
        for l in lines {
            out.push_str(&format!("{}{l}\n", " ".repeat(under)));
        }
    }
    out.push('\n');
    out.push_str(t!("help-keys"));
    out
}

/// The launcher entry and icon, in the user's data folder, running this program.
fn install_desktop_entry() -> Result<PathBuf, String> {
    rivet_xdg::install::refuse_dev("a launcher entry")?;
    let exe = std::env::current_exe().map_err(|e| t!("error-no-program", error = e.to_string()))?;
    let data = rivet_xdg::places::data_home();
    let entry = data.join("applications/rivet-longshot.desktop");
    let icon = data.join("icons/hicolor/scalable/apps/rivet-longshot.svg");
    let text = include_str!("../data/rivet-longshot.desktop").replace("Exec=rivet-longshot", &format!("Exec=\"{}\"", exe.display()));
    for (p, body) in [(&entry, text.as_str()), (&icon, gui::ICON.desktop())] {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        std::fs::write(p, body).map_err(|e| t!("error-write", path = p.display().to_string(), error = e.to_string()))?;
    }
    let _ = std::process::Command::new("update-desktop-database").arg(data.join("applications")).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
    Ok(entry)
}

/// A path as it was handed over: a file manager may give an address.
fn path_of(arg: &str) -> PathBuf {
    let p = PathBuf::from(arg.strip_prefix("file://").map(rivet_xdg::places::percent_decode).unwrap_or_else(|| arg.to_string()));
    std::path::absolute(&p).unwrap_or(p)
}

fn main() -> ExitCode {
    rivet_i18n::register(&I18N);
    rivet_kit::mem::alloc::setup();
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut screenshot = None;
    if let Some(i) = args.iter().position(|a| a == "--screenshot") {
        args.remove(i);
        if i < args.len() {
            screenshot = Some(PathBuf::from(args.remove(i)));
        }
    }
    // Its tools for AI assistants, with no window.
    if args.first().map(String::as_str) == Some("mcp") {
        rivet_xdg::settings::hold();
        mcp::app().serve();
        return ExitCode::SUCCESS;
    }
    let mut start = gui::Start::default();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" | "help" => {
                println!("{}", help());
                return ExitCode::SUCCESS;
            }
            "-V" | "--version" | "version" => {
                println!("rivet-longshot {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            "--install-desktop-entry" => {
                return match install_desktop_entry() {
                    Ok(p) => {
                        println!("{}", t!("cli-added", path = p.display().to_string()));
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        eprintln!("rivet-longshot: {e}");
                        ExitCode::FAILURE
                    }
                };
            }
            "--sort" => {
                i += 1;
                match args.get(i).and_then(|s| folder::SortKey::parse(s)) {
                    Some(k) => start.order.key = k,
                    None => {
                        eprintln!("rivet-longshot: {}", t!("error-sort"));
                        return ExitCode::FAILURE;
                    }
                }
            }
            "--desc" => start.order.desc = true,
            "--slideshow" => start.slideshow = true,
            other if other.starts_with('-') && other.len() > 1 => {
                eprintln!("rivet-longshot: {}", t!("error-unknown-option", option = other));
                return ExitCode::FAILURE;
            }
            other => start.path = Some(path_of(other)),
        }
        i += 1;
    }
    if screenshot.is_some() {
        settings::NO_SAVE.store(true, std::sync::atomic::Ordering::Relaxed);
    } else {
        rivet_xdg::crash::install(CRASH);
    }
    // In the registry, so `mcp --all` in any Rivetsoft app finds this one however it was installed.
    if screenshot.is_none() {
        rivet_tools::announce("longshot", "rivet-longshot", "Rivet Long Shot", env!("CARGO_PKG_VERSION"), &mcp::tools());
    }
    let window = rivet_kit::app::Window { program: "rivet-longshot", title: "Rivet Long Shot", icon: &gui::ICON, size: [1100.0, 720.0], min_size: [480.0, 320.0], shot_size: None, glow: false };
    match rivet_kit::app::open(&window, screenshot, move |cc, shot| Box::new(gui::ViewApp::new(cc, start, shot.map(|s| s.path)))) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rivet-longshot: {}", t!("error-window", error = e.to_string()));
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
