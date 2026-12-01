//! Riveting: the window on your Rivets. The room they share, and the tasks they are doing.
//! Early alpha, held back from release.
//!
//! The roster comes from [`engine`], a stand-in for `crates/rivet-engine`. That crate is not
//! in this workspace yet, and this program does not add it.

mod engine;
mod gui;
mod settings;

use std::path::PathBuf;
use std::process::ExitCode;

const HELP: &str = "Riveting: read the room your Rivets share, and the tasks they are doing

Usage:
  riveting                          Open the window
  riveting --screenshot FILE        Draw the window to a PNG and quit
  riveting --install-desktop-entry  Add Riveting to the app launcher (for this user)
  riveting -h, --help               This help
  riveting -V, --version            The version

Early alpha, held back from release. Screenshot runs use sample data and never save settings.";

fn install_desktop_entry() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| format!("couldn't find this program: {e}"))?;
    let data = rivet_xdg::places::data_home();
    let entry = data.join("applications/riveting.desktop");
    let icon = data.join("icons/hicolor/scalable/apps/riveting.svg");
    let text = include_str!("../data/riveting.desktop").replace("Exec=riveting", &format!("Exec=\"{}\"", exe.display()));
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
    eprintln!("riveting: {e}");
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
    match args.first().map(String::as_str) {
        Some("-h" | "--help" | "help") => {
            println!("{HELP}");
            return ExitCode::SUCCESS;
        }
        Some("-V" | "--version" | "version") => {
            println!("riveting {}", env!("CARGO_PKG_VERSION"));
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
        Some(other) => return fail(format!("unknown option {other:?} (see --help)")),
        None => {}
    }
    if screenshot.is_some() && screenshot.as_ref().is_some_and(|p| p.as_os_str().is_empty()) {
        return fail("--screenshot needs a file");
    }
    if args.iter().any(|a| a == "--screenshot") || (std::env::args().any(|a| a == "--screenshot") && screenshot.is_none()) {
        return fail("--screenshot needs a file");
    }
    if screenshot.is_some() {
        let size = std::env::var("RIVET_SHOT_SIZE").ok().and_then(|v| {
            let (w, h) = v.split_once('x')?;
            Some([w.parse().ok()?, h.parse().ok()?])
        });
        rivet_kit::headless::run(size.unwrap_or([1100.0, 720.0]), move |cc| Box::new(gui::App::new(cc, screenshot)));
        return ExitCode::SUCCESS;
    }
    let mut viewport = eframe::egui::ViewportBuilder::default().with_title("Riveting").with_app_id("riveting").with_inner_size([1100.0, 720.0]).with_min_inner_size([760.0, 480.0]);
    if let Some(img) = rivet_look::icons::render_svg(gui::ICON_SVG.as_bytes(), 128) {
        let rgba = img.pixels.iter().flat_map(|p| p.to_srgba_unmultiplied()).collect();
        viewport = viewport.with_icon(eframe::egui::IconData { rgba, width: 128, height: 128 });
    }
    let options = eframe::NativeOptions { viewport, persist_window: false, ..Default::default() };
    match eframe::run_native("Riveting", options, Box::new(|cc| Ok(Box::new(gui::App::new(cc, None))))) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => fail(format!("couldn't open the window: {e}")),
    }
}
