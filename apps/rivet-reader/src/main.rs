//! Rivet Reader: read PDFs and comics. The documents are rivet-doc's, on a thread of their own;
//! this is the window around them.

#![forbid(unsafe_code)]

mod gui;
mod keys;
mod places;
mod prefs;
mod settings;
mod view;

rivet_i18n::catalog!("rivet-reader");

use rivet_i18n::t;
use std::path::PathBuf;
use std::process::ExitCode;

/// Crash reports, kept on this computer and shown once on the next start.
pub const CRASH: rivet_xdg::crash::App = rivet_xdg::crash::App { name: "Rivet Reader", id: "reader", state: "rivet-reader", version: env!("CARGO_PKG_VERSION"), repo: env!("CARGO_PKG_REPOSITORY") };

/// `rivet-reader --help`: each command with what it does, lined up after it.
fn help() -> String {
    let rows = [
        ("rivet-reader", t!("help-open-empty")),
        ("rivet-reader FILE", t!("help-open-file")),
        ("rivet-reader --install-desktop-entry", t!("help-desktop-entry")),
        ("rivet-reader -h, --help", t!("help-help")),
        ("rivet-reader -V, --version", t!("help-version")),
    ];
    let (col, under) = (34, 32);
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
    out.push_str(t!("help-resume"));
    out
}

/// The launcher entry and icon, in the user's data folder, running this program.
fn install_desktop_entry() -> Result<PathBuf, String> {
    rivet_xdg::install::refuse_dev("a launcher entry")?;
    let exe = std::env::current_exe().map_err(|e| t!("error-no-program", error = e.to_string()))?;
    let data = rivet_xdg::places::data_home();
    let entry = data.join("applications/rivet-reader.desktop");
    let icon = data.join("icons/hicolor/scalable/apps/rivet-reader.svg");
    let text = include_str!("../data/rivet-reader.desktop").replace("Exec=rivet-reader", &format!("Exec=\"{}\"", exe.display()));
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
    // Started by the window to read its documents: no window of its own.
    if let Some(code) = rivet_doc::apart::helper() {
        return ExitCode::from(code as u8);
    }
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut screenshot = None;
    if let Some(i) = args.iter().position(|a| a == "--screenshot") {
        args.remove(i);
        if i < args.len() {
            screenshot = Some(PathBuf::from(args.remove(i)));
        }
    }
    let mut file = None;
    for a in &args {
        match a.as_str() {
            "-h" | "--help" | "help" => {
                println!("{}", help());
                return ExitCode::SUCCESS;
            }
            "-V" | "--version" | "version" => {
                println!("rivet-reader {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            "--install-desktop-entry" => {
                return match install_desktop_entry() {
                    Ok(p) => {
                        println!("{}", t!("cli-added", path = p.display().to_string()));
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        eprintln!("rivet-reader: {e}");
                        ExitCode::FAILURE
                    }
                };
            }
            other if other.starts_with('-') && other.len() > 1 => {
                eprintln!("rivet-reader: {}", t!("error-unknown-option", option = other));
                return ExitCode::FAILURE;
            }
            other => file = Some(path_of(other)),
        }
    }
    // Checks open RIVET_READER_FILE when no file is named.
    if screenshot.is_some() && file.is_none() {
        file = std::env::var_os("RIVET_READER_FILE").map(PathBuf::from);
    }
    if screenshot.is_some() {
        let size = std::env::var("RIVET_SHOT_SIZE").ok().and_then(|v| {
            let (w, h) = v.split_once('x')?;
            Some([w.parse().ok()?, h.parse().ok()?])
        });
        rivet_kit::headless::run(size.unwrap_or([1100.0, 760.0]), move |cc| Box::new(gui::DocsApp::new(cc, file, screenshot)));
        return ExitCode::SUCCESS;
    }
    rivet_xdg::crash::install(CRASH);
    let glass = rivet_kit::glass::see_through("rivet-reader");
    let mut viewport = eframe::egui::ViewportBuilder::default().with_title("Rivet Reader").with_app_id("rivet-reader").with_inner_size([1100.0, 780.0]).with_min_inner_size([560.0, 400.0]).with_transparent(glass);
    if let Some(icon) = rivet_look::app_icon::start(&gui::ICON) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions { viewport, persist_window: false, ..Default::default() };
    rivet_kit::gui_libs::require();
    match eframe::run_native(
        "Rivet Reader",
        options,
        Box::new(move |cc| {
            let app: Box<dyn eframe::App> = Box::new(gui::DocsApp::new(cc, file, None));
            Ok(if glass { rivet_kit::glass::clear(app) } else { app })
        }),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rivet-reader: {}", t!("error-window", error = e.to_string()));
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
