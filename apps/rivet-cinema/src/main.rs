//! Rivet Cinema: plays video and music files and folders, with a queue, previews on the seek
//! bar, tracks and subtitles, and where each file was left. Playback is libmpv's, loaded at run
//! time through rivet-media; this is the window around it and its place on the desktop.

mod glyphs;
mod gui;
mod keys;
mod mcp;
mod mpris;
mod prefs;
mod previews;
mod queue;
mod resume;
mod settings;
mod video;

rivet_i18n::catalog!("rivet-cinema");

use rivet_i18n::t;
use std::path::PathBuf;
use std::process::ExitCode;

/// Crash reports, kept on this computer and shown once on the next start.
pub const CRASH: rivet_xdg::crash::App = rivet_xdg::crash::App { name: "Rivet Cinema", id: "cinema", state: "rivet-cinema", version: env!("CARGO_PKG_VERSION"), repo: env!("CARGO_PKG_REPOSITORY") };

/// `rivet-cinema --help`: each command with what it does, lined up after it.
fn help() -> String {
    let rows = [
        ("rivet-cinema", t!("help-open-empty")),
        ("rivet-cinema FILE|FOLDER|PLAYLIST…", t!("help-play")),
        ("rivet-cinema --new-window FILE…", t!("help-new-window")),
        ("rivet-cinema mcp", t!("help-mcp")),
        ("rivet-cinema --install-desktop-entry", t!("help-desktop-entry")),
        ("rivet-cinema -h, --help", t!("help-help")),
        ("rivet-cinema -V, --version", t!("help-version")),
    ];
    let (col, under) = (38, 36);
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
    out.push_str(t!("help-libmpv"));
    out
}

/// The launcher entry and icon, in the user's data folder, running this program.
fn install_desktop_entry() -> Result<PathBuf, String> {
    rivet_xdg::install::refuse_dev("a launcher entry")?;
    let exe = std::env::current_exe().map_err(|e| t!("error-no-program", error = e.to_string()))?;
    let data = rivet_xdg::places::data_home();
    let entry = data.join("applications/rivet-cinema.desktop");
    let icon = data.join("icons/hicolor/scalable/apps/rivet-cinema.svg");
    let text = include_str!("../data/rivet-cinema.desktop").replace("Exec=rivet-cinema", &format!("Exec=\"{}\"", exe.display()));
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
    let mut files = Vec::new();
    let mut new_window = false;
    for a in &args {
        match a.as_str() {
            "-h" | "--help" | "help" => {
                println!("{}", help());
                return ExitCode::SUCCESS;
            }
            "-V" | "--version" | "version" => {
                println!("rivet-cinema {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            "--install-desktop-entry" => {
                return match install_desktop_entry() {
                    Ok(p) => {
                        println!("{}", t!("cli-added", path = p.display().to_string()));
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        eprintln!("rivet-cinema: {e}");
                        ExitCode::FAILURE
                    }
                };
            }
            "--new-window" => new_window = true,
            other if other.starts_with('-') && other.len() > 1 => {
                eprintln!("rivet-cinema: {}", t!("error-unknown-option", option = other));
                return ExitCode::FAILURE;
            }
            other => files.push(path_of(other)),
        }
    }
    if screenshot.is_none() {
        // One Rivet Cinema at a time: files opened while it runs join its queue.
        if !files.is_empty() && !new_window && mpris::send_to_running(&files) {
            return ExitCode::SUCCESS;
        }
        rivet_xdg::crash::install(CRASH);
    } else {
        files.clear();
    }
    // In the registry, so `mcp --all` in any Rivetsoft app finds this one however it was installed.
    if screenshot.is_none() {
        rivet_tools::announce("cinema", "rivet-cinema", "Rivet Cinema", env!("CARGO_PKG_VERSION"), &mcp::tools());
    }
    let window = rivet_kit::app::Window { program: "rivet-cinema", title: "Rivet Cinema", icon: &gui::ICON, size: [1100.0, 680.0], min_size: [360.0, 300.0], shot_size: None, glow: true };
    match rivet_kit::app::open(&window, screenshot, move |cc, shot| Box::new(gui::PlayApp::new(cc, files, shot.map(|s| s.path)))) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rivet-cinema: {}", t!("error-window", error = e.to_string()));
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod i18n_tests {
    #[test]
    fn every_word_is_translated() {
        assert_eq!(crate::I18N.problems(), Vec::<String>::new());
    }
}
