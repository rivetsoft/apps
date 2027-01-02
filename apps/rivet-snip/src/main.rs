//! Rivet Snip: clip and mark up a screenshot, then copy or save it. A compositor that takes
//! its own screenshots hands the picture over as a file or on standard input; anywhere else
//! `rivet-snip capture` takes one first.

mod capture;
mod doc;
mod export;
mod gui;
mod keys;
mod mcp;
mod paint;
mod prefs;
mod record;
mod settings;
mod tiles;

rivet_i18n::catalog!("rivet-snip");

use rivet_i18n::t;
use std::path::PathBuf;
use std::process::ExitCode;

/// `rivet-snip --help`: each command with what it does, lined up after it.
fn help() -> String {
    let rows = [
        ("rivet-snip FILE", t!("help-open-file")),
        ("rivet-snip -", t!("help-stdin")),
        ("rivet-snip capture [--delay SECONDS]", t!("help-capture")),
        ("rivet-snip --clipboard", t!("help-clipboard")),
        ("rivet-snip record", t!("help-record")),
        ("rivet-snip record --screen|--window|--region", t!("help-record-now")),
        ("  [--microphone] [--computer-sound] [--webm]", t!("help-record-options")),
        ("rivet-snip record --stop", t!("help-record-stop")),
        ("rivet-snip video FILE", t!("help-video")),
        ("rivet-snip", t!("help-empty")),
        ("rivet-snip mcp", t!("help-mcp")),
        ("rivet-snip --install-desktop-entry", t!("help-desktop-entry")),
        ("rivet-snip -h, --help", t!("help-help")),
        ("rivet-snip -V, --version", t!("help-version")),
    ];
    let mut out = format!("{}\n\n{}\n", t!("help-title"), t!("help-usage"));
    out.push_str(&rivet_app::help_rows(&rows, 36, 36));
    out.push('\n');
    out.push_str(t!("help-options"));
    out.push('\n');
    let mut replace = t!("help-replace").lines();
    out.push_str(&format!("{:<36}{}\n", "  --replace", replace.next().unwrap_or("")));
    for l in replace {
        out.push_str(&format!("{}{l}\n", " ".repeat(36)));
    }
    out.push('\n');
    out.push_str(t!("help-compositor"));
    out
}

fn main() -> ExitCode {
    rivet_app::App::with_args("rivet-snip", "Rivet Snip", &gui::ICON, rivet_app::meta!(), parse)
        .help_with(help)
        .words(&I18N)
        .desktop(include_str!("../data/rivet-snip.desktop"))
        .size([1100.0, 760.0], [640.0, 420.0])
        .shot_size([1100.0, 700.0])
        .tools(mcp::app)
        .commands(&[rivet_app::Command { word: "record", run: record_command }, rivet_app::Command { word: "video", run: video_command }])
        .run()
}

/// The arguments rivet_app doesn't answer: where the picture comes from.
fn parse(args: Vec<String>) -> Result<rivet_app::Opened, ExitCode> {
    let mut start = gui::Start::default();
    let (mut take, mut delay, mut from_clipboard, mut from_stdin) = (false, 0.0f32, false, false);
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "capture" => take = true,
            "--delay" => {
                i += 1;
                match args.get(i).and_then(|v| v.parse::<f32>().ok()).filter(|v| (0.0..=60.0).contains(v)) {
                    Some(v) => delay = v,
                    None => {
                        eprintln!("rivet-snip: {}", t!("error-delay"));
                        return Err(ExitCode::FAILURE);
                    }
                }
            }
            "--clipboard" => from_clipboard = true,
            "--replace" => start.replace = true,
            "-" => from_stdin = true,
            other if other.starts_with('-') => {
                eprintln!("rivet-snip: {}", t!("error-unknown-option", option = other));
                return Err(ExitCode::FAILURE);
            }
            // A file handed over by a file manager may come as an address.
            other => start.source = Some(PathBuf::from(other.strip_prefix("file://").map(rivet_xdg::places::percent_decode).unwrap_or_else(|| other.to_string()))),
        }
        i += 1;
    }
    if rivet_app::screenshot_requested() {
        // A check may be given a picture of its own; otherwise the window draws a sample one.
        if from_stdin {
            start.picture = Some(capture::stdin().map_err(|e| t!("cant-open-picture", error = e)));
        } else if let Some(file) = &start.source {
            start.picture = Some(capture::open(file).map_err(|e| format!("{e}.")));
        }
    } else {
        // The picture is read before the window opens, so a screenshot never has the window in it.
        if take {
            if delay > 0.0 {
                std::thread::sleep(std::time::Duration::from_secs_f32(delay));
            }
            start.picture = Some(capture::screen().map_err(|e| t!("cant-take-screenshot", error = e)));
            start.source = None;
            // A picture of the whole screen is most often wanted for one part of it.
            start.crop_first = true;
        } else if from_stdin {
            start.picture = Some(capture::stdin().map_err(|e| t!("cant-open-picture", error = e)));
            start.source = None;
        } else if from_clipboard {
            start.picture = Some(capture::clipboard().map_err(|e| t!("cant-open-clipboard", error = e)));
            start.source = None;
        } else if let Some(file) = &start.source {
            start.picture = Some(capture::open(file).map_err(|e| format!("{e}.")));
        }
        if start.source.is_none() {
            start.replace = false;
        }
    }
    Ok(Box::new(move |cc, shot| Box::new(gui::SnipApp::new(cc, start, shot.map(|s| s.path)))))
}

/// `rivet-snip record …`
fn record_command(args: &[String]) -> ExitCode {
    let mut args = args.to_vec();
    let mut delay = 0.0f32;
    if let Some(i) = args.iter().position(|a| a == "--delay") {
        args.remove(i);
        match (i < args.len()).then(|| args.remove(i)).and_then(|v| v.parse::<f32>().ok()).filter(|v| (0.0..=60.0).contains(v)) {
            Some(v) => delay = v,
            None => {
                eprintln!("rivet-snip: {}", t!("error-delay"));
                return ExitCode::FAILURE;
            }
        }
    }
    let asked = match record::parse(&args) {
        Ok(a) => a,
        Err(word) => {
            eprintln!("rivet-snip: {}", t!("error-unknown-option", option = word));
            return ExitCode::FAILURE;
        }
    };
    if asked.stop {
        return record::send_stop();
    }
    if let Some(frame) = asked.pick {
        return record::windows::pick(&frame);
    }
    match asked.start {
        Some(_) => record::run(asked.options, delay),
        None => record::windows::setup(rivet_app::screenshot()),
    }
}

/// `rivet-snip video FILE`: the window on a recording. `--problem TEXT` says why there is none.
fn video_command(args: &[String]) -> ExitCode {
    let screenshot = rivet_app::screenshot();
    match args {
        [flag, text] if flag == "--problem" => record::windows::problem(text.clone(), screenshot),
        [file] => record::windows::saved(PathBuf::from(file), screenshot),
        [] if screenshot.is_some() => record::windows::saved(PathBuf::new(), screenshot),
        _ => {
            println!("{}", help());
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
