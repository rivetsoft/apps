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
use std::process::ExitCode;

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
    let mut out = format!("{}\n\n{}\n", t!("help-title"), t!("help-usage"));
    out.push_str(&rivet_app::help_rows(&rows, 38, 36));
    out.push('\n');
    out.push_str(t!("help-libmpv"));
    out
}

fn main() -> ExitCode {
    rivet_app::App::with_args("rivet-cinema", "Rivet Cinema", &gui::ICON, rivet_app::meta!(), parse).help_with(help).words(&I18N).desktop(include_str!("../data/rivet-cinema.desktop")).size([1100.0, 680.0], [360.0, 300.0]).glow().tools(mcp::app).run()
}

/// The arguments rivet_app doesn't answer: what to play, and whether in a window of its own.
fn parse(args: Vec<String>) -> Result<rivet_app::Opened, ExitCode> {
    let mut files = Vec::new();
    let mut new_window = false;
    for a in &args {
        match a.as_str() {
            "--new-window" => new_window = true,
            other if other.starts_with('-') && other.len() > 1 => {
                eprintln!("rivet-cinema: {}", t!("error-unknown-option", option = other));
                return Err(ExitCode::FAILURE);
            }
            other => files.push(rivet_app::path_of(other)),
        }
    }
    if rivet_app::screenshot_requested() {
        files.clear();
    } else if !files.is_empty() && !new_window && mpris::send_to_running(&files) {
        // One Rivet Cinema at a time: files opened while it runs join its queue.
        return Err(ExitCode::SUCCESS);
    }
    Ok(Box::new(move |cc, shot| Box::new(gui::PlayApp::new(cc, files, shot.map(|s| s.path)))))
}

#[cfg(test)]
mod i18n_tests {
    #[test]
    fn every_word_is_translated() {
        assert_eq!(crate::I18N.problems(), Vec::<String>::new());
    }
}
