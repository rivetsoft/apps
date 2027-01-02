//! Rivet Vice: open an archive and see what is in it, take out all or some of it, and make
//! new archives. The work is the `rivet-archive` crate's, which Rivet Files' Compress and
//! Extract use too; this is the window around it, and a command line for other programs.

#![forbid(unsafe_code)]

mod gui;
mod keys;
mod prefs;
mod settings;

rivet_i18n::catalog!("rivet-vice");

use rivet_i18n::t;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;

use rivet_archive::{Format, Limit};

/// Crash reports, kept on this computer and shown once on the next start.
pub const CRASH: rivet_xdg::crash::App = rivet_xdg::crash::App { name: "Rivet Vice", id: "vice", state: "rivet-vice", version: env!("CARGO_PKG_VERSION"), repo: env!("CARGO_PKG_REPOSITORY") };

/// `rivet-vice --help`: each command with what it does, lined up after it.
fn help() -> String {
    let rows = [
        ("rivet-vice", t!("help-open-empty")),
        ("rivet-vice ARCHIVE", t!("help-open-archive")),
        ("rivet-vice FILE… (not archives)", t!("help-open-files")),
        ("rivet-vice --extract-here ARCHIVE…", t!("help-extract-here")),
        ("rivet-vice --extract-to FOLDER ARCHIVE…", t!("help-extract-to")),
        ("    --no-limit", t!("help-no-limit")),
        ("rivet-vice --compress [--format zip|tar.gz|tar.xz|tar.zst|7z] FILE…", t!("help-compress")),
        ("rivet-vice --install-desktop-entry", t!("help-desktop-entry")),
        ("rivet-vice -h, --help", t!("help-help")),
        ("rivet-vice -V, --version", t!("help-version")),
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
    out.push_str(t!("help-names"));
    out
}

/// The launcher entry and icon, in the user's data folder, running this program.
fn install_desktop_entry() -> Result<PathBuf, String> {
    rivet_xdg::install::refuse_dev("a launcher entry")?;
    let exe = std::env::current_exe().map_err(|e| t!("error-no-program", error = e.to_string()))?;
    let data = rivet_xdg::places::data_home();
    let entry = data.join("applications/rivet-vice.desktop");
    let icon = data.join("icons/hicolor/scalable/apps/rivet-vice.svg");
    let text = include_str!("../data/rivet-vice.desktop").replace("Exec=rivet-vice", &format!("Exec=\"{}\"", exe.display()));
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

/// The work with no window: extract or compress, saying what was made.
fn headless(extract_to: Option<Option<PathBuf>>, limit: Limit, compress: Option<Format>, files: &[PathBuf]) -> ExitCode {
    let go = AtomicBool::new(false);
    if files.is_empty() {
        eprintln!("rivet-vice: {}", t!("error-nothing-named"));
        return ExitCode::FAILURE;
    }
    let mut failed = false;
    if let Some(format) = compress {
        if !format.available() {
            eprintln!("rivet-vice: {}", t!("error-no-tool", kind = format.ext()));
            return ExitCode::FAILURE;
        }
        let dir = files[0].parent().map(PathBuf::from).unwrap_or_default();
        let archive = rivet_archive::free_name(&dir, &dir.join(format!("{}{}", rivet_archive::suggest_name(files), format.ext())));
        match rivet_archive::compress(files, &archive, format, &go) {
            Ok(()) => println!("{}", archive.display()),
            Err(e) => {
                eprintln!("rivet-vice: {e}");
                failed = true;
            }
        }
    } else if let Some(to) = extract_to {
        for a in files {
            if !a.is_file() {
                eprintln!("rivet-vice: {}", t!("error-no-file", path = a.display().to_string()));
                failed = true;
                continue;
            }
            let into = to.clone().or_else(|| a.parent().map(PathBuf::from)).unwrap_or_default();
            match std::fs::create_dir_all(&into).map_err(|e| e.to_string()).and_then(|_| rivet_archive::extract_within(a, &into, limit, &go, &rivet_archive::free_name)) {
                Ok(made) => println!("{}", made.display()),
                // Nobody to ask here, so it is left, with how to go on.
                Err(e) if e == rivet_archive::OVER_LIMIT => {
                    let most = Limit::USUAL;
                    eprintln!("rivet-vice: {}", t!("error-past-limit", path = a.display().to_string(), size = rivet_i18n::fmt::size(most.bytes), files = rivet_i18n::fmt::integer(most.files as i64)));
                    failed = true;
                }
                Err(e) => {
                    eprintln!("rivet-vice: {}: {e}", a.display());
                    failed = true;
                }
            }
        }
    }
    if failed { ExitCode::FAILURE } else { ExitCode::SUCCESS }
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
    let mut files: Vec<PathBuf> = Vec::new();
    // None: a window. Some(None): extract beside each archive. Some(Some(folder)): into it.
    let mut extract_to: Option<Option<PathBuf>> = None;
    let (mut compress, mut format) = (false, None);
    let mut limit = Limit::USUAL;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" | "help" => {
                println!("{}", help());
                return ExitCode::SUCCESS;
            }
            "-V" | "--version" | "version" => {
                println!("rivet-vice {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            "--install-desktop-entry" => {
                return match install_desktop_entry() {
                    Ok(p) => {
                        println!("{}", t!("cli-added", path = p.display().to_string()));
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        eprintln!("rivet-vice: {e}");
                        ExitCode::FAILURE
                    }
                };
            }
            "--extract-here" => extract_to = Some(None),
            "--extract-to" => {
                i += 1;
                match args.get(i) {
                    Some(dir) => extract_to = Some(Some(path_of(dir))),
                    None => {
                        eprintln!("rivet-vice: {}", t!("error-extract-to"));
                        return ExitCode::FAILURE;
                    }
                }
            }
            "--no-limit" => limit = Limit::NONE,
            "--compress" => compress = true,
            "--format" => {
                i += 1;
                let id = args.get(i).map(|f| f.trim_start_matches('.')).unwrap_or_default();
                match Format::ALL.into_iter().find(|f| f.ext().trim_start_matches('.') == id) {
                    Some(f) => format = Some(f),
                    None => {
                        eprintln!("rivet-vice: {}", t!("error-format"));
                        return ExitCode::FAILURE;
                    }
                }
            }
            other if other.starts_with('-') && other.len() > 1 => {
                eprintln!("rivet-vice: {}", t!("error-unknown-option", option = other));
                return ExitCode::FAILURE;
            }
            other => files.push(path_of(other)),
        }
        i += 1;
    }
    if compress || extract_to.is_some() {
        return headless(extract_to, limit, compress.then(|| format.unwrap_or(Format::Zip)), &files);
    }
    // One archive opens; anything else is something to compress.
    let start = match files.as_slice() {
        [] => gui::Start::Empty,
        [one] if rivet_archive::is_archive(one) => gui::Start::Open(one.clone()),
        _ => gui::Start::Compress(files),
    };
    if screenshot.is_some() {
        let size = std::env::var("RIVET_SHOT_SIZE").ok().and_then(|v| {
            let (w, h) = v.split_once('x')?;
            Some([w.parse().ok()?, h.parse().ok()?])
        });
        rivet_kit::headless::run(size.unwrap_or([900.0, 600.0]), move |cc| Box::new(gui::ViceApp::new(cc, start, screenshot)));
        return ExitCode::SUCCESS;
    }
    let glass = rivet_kit::glass::see_through("rivet-vice");
    let mut viewport = eframe::egui::ViewportBuilder::default().with_title("Rivet Vice").with_app_id("rivet-vice").with_inner_size([900.0, 620.0]).with_min_inner_size([520.0, 360.0]).with_transparent(glass);
    if let Some(icon) = rivet_look::app_icon::start(&gui::ICON) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions { viewport, persist_window: false, ..Default::default() };
    rivet_kit::gui_libs::require();
    match eframe::run_native(
        "Rivet Vice",
        options,
        Box::new(move |cc| {
            let app: Box<dyn eframe::App> = Box::new(gui::ViceApp::new(cc, start, None));
            Ok(if glass { rivet_kit::glass::clear(app) } else { app })
        }),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rivet-vice: {}", t!("error-window", error = e.to_string()));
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
