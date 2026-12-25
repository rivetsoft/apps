//! Rivet Snip: clip and mark up a screenshot, then copy or save it. A compositor that takes
//! its own screenshots hands the picture over as a file or on standard input; anywhere else
//! `rivet-snip capture` takes one first.

mod capture;
mod doc;
mod export;
mod gui;
mod keys;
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
        ("rivet-snip --install-desktop-entry", t!("help-desktop-entry")),
        ("rivet-snip -h, --help", t!("help-help")),
        ("rivet-snip -V, --version", t!("help-version")),
    ];
    let (col, under) = (36, 36);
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

/// Where crash reports go, and the issue form they're shared on.
pub const CRASH: rivet_xdg::crash::App = rivet_xdg::crash::App { name: "Rivet Snip", id: "snip", state: "rivet-snip", version: env!("CARGO_PKG_VERSION"), repo: env!("CARGO_PKG_REPOSITORY") };

/// The launcher entry and icon, in the user's data folder, running this program.
fn install_desktop_entry() -> Result<PathBuf, String> {
    rivet_xdg::install::refuse_dev("a launcher entry")?;
    let exe = std::env::current_exe().map_err(|e| t!("error-no-program", error = e.to_string()))?;
    let data = rivet_xdg::places::data_home();
    let entry = data.join("applications/rivet-snip.desktop");
    let icon = data.join("icons/hicolor/scalable/apps/rivet-snip.svg");
    let text = include_str!("../data/rivet-snip.desktop").replace("Exec=rivet-snip", &format!("Exec=\"{}\"", exe.display()));
    for (p, body) in [(&entry, text.as_str()), (&icon, gui::ICON.desktop())] {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        std::fs::write(p, body).map_err(|e| t!("error-write", path = p.display().to_string(), error = e.to_string()))?;
    }
    let _ = std::process::Command::new("update-desktop-database").arg(data.join("applications")).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
    Ok(entry)
}

fn main() -> ExitCode {
    rivet_i18n::register(&I18N);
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
    match args.first().map(String::as_str) {
        Some("record") => return record_command(&args[1..], screenshot),
        Some("video") => return video_command(&args[1..], screenshot),
        _ => {}
    }
    let mut start = gui::Start::default();
    let (mut take, mut delay, mut from_clipboard, mut from_stdin) = (false, 0.0f32, false, false);
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" | "help" => {
                println!("{}", help());
                return ExitCode::SUCCESS;
            }
            "-V" | "--version" | "version" => {
                println!("rivet-snip {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            "--install-desktop-entry" => {
                return match install_desktop_entry() {
                    Ok(p) => {
                        println!("{}", t!("cli-added", path = p.display().to_string()));
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        eprintln!("rivet-snip: {e}");
                        ExitCode::FAILURE
                    }
                };
            }
            "capture" => take = true,
            "--delay" => {
                i += 1;
                match args.get(i).and_then(|v| v.parse::<f32>().ok()).filter(|v| (0.0..=60.0).contains(v)) {
                    Some(v) => delay = v,
                    None => {
                        eprintln!("rivet-snip: {}", t!("error-delay"));
                        return ExitCode::FAILURE;
                    }
                }
            }
            "--clipboard" => from_clipboard = true,
            "--replace" => start.replace = true,
            "-" => from_stdin = true,
            other if other.starts_with('-') => {
                eprintln!("rivet-snip: {}", t!("error-unknown-option", option = other));
                return ExitCode::FAILURE;
            }
            // A file handed over by a file manager may come as an address.
            other => start.source = Some(PathBuf::from(other.strip_prefix("file://").map(rivet_xdg::places::percent_decode).unwrap_or_else(|| other.to_string()))),
        }
        i += 1;
    }
    if screenshot.is_some() {
        rivet_xdg::crash::NO_WRITE.store(true, std::sync::atomic::Ordering::Relaxed);
        // A check may be given a picture of its own; otherwise the window draws a sample one.
        if from_stdin {
            start.picture = Some(capture::stdin().map_err(|e| t!("cant-open-picture", error = e)));
        } else if let Some(file) = &start.source {
            start.picture = Some(capture::open(file).map_err(|e| format!("{e}.")));
        }
        let size = std::env::var("RIVET_SHOT_SIZE").ok().and_then(|v| {
            let (w, h) = v.split_once('x')?;
            Some([w.parse().ok()?, h.parse().ok()?])
        });
        rivet_kit::headless::run(size.unwrap_or([1100.0, 700.0]), move |cc| Box::new(gui::SnipApp::new(cc, start, screenshot)));
        return ExitCode::SUCCESS;
    }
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
    let glass = rivet_kit::glass::see_through("rivet-snip");
    let mut viewport = eframe::egui::ViewportBuilder::default().with_title("Rivet Snip").with_app_id("rivet-snip").with_inner_size([1100.0, 760.0]).with_min_inner_size([640.0, 420.0]).with_transparent(glass);
    if let Some(icon) = rivet_look::app_icon::start(&gui::ICON) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions { viewport, persist_window: false, ..Default::default() };
    rivet_kit::gui_libs::require();
    match eframe::run_native(
        "Rivet Snip",
        options,
        Box::new(move |cc| {
            let app: Box<dyn eframe::App> = Box::new(gui::SnipApp::new(cc, start, None));
            Ok(if glass { rivet_kit::glass::clear(app) } else { app })
        }),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rivet-snip: {}", t!("error-window", error = e.to_string()));
            ExitCode::FAILURE
        }
    }
}

/// `rivet-snip record …`
fn record_command(args: &[String], screenshot: Option<PathBuf>) -> ExitCode {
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
        None => record::windows::setup(screenshot),
    }
}

/// `rivet-snip video FILE`: the window on a recording. `--problem TEXT` says why there is none.
fn video_command(args: &[String], screenshot: Option<PathBuf>) -> ExitCode {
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
