//! Rivet Disk Jockey: looks after your drives, and writes images to USB sticks.

mod app;
mod disks;
mod keys;
mod mcp;
mod ops;
mod prefs;
mod settings;
mod writer;

use std::path::PathBuf;
use std::process::ExitCode;

use rivet_i18n::t;

rivet_i18n::catalog!("rivet-diskjockey");

fn help() -> String {
    let rows = [
        ("rivet-diskjockey", t!("help-open")),
        ("rivet-diskjockey IMAGE", t!("help-image")),
        ("rivet-diskjockey /dev/NAME", t!("help-device")),
        ("rivet-diskjockey --screenshot FILE.png", t!("help-screenshot")),
        ("rivet-diskjockey --install-desktop-entry", t!("help-desktop-entry")),
        ("rivet-diskjockey mcp", t!("help-mcp")),
        ("rivet-diskjockey --version", t!("help-version")),
    ];
    let mut out = format!("{}\n\n{}\n", t!("help-title"), t!("help-usage"));
    for (cmd, words) in rows {
        out.push_str(&format!("  {cmd:<43}{words}\n"));
    }
    out
}

/// The app's icon in each style, for the window, the launcher and the About page.
pub const ICON: rivet_look::app_icon::AppIcon = rivet_look::app_icon::AppIcon { program: "rivet-diskjockey", retro: include_str!("../data/rivet-diskjockey.svg"), modern: include_str!("../data/rivet-diskjockey-modern.svg") };

/// Crash reports: kept on this computer only, with personal details taken out, and shown once
/// on the next start.
pub const CRASH: rivet_xdg::crash::App = rivet_xdg::crash::App { name: "Rivet Disk Jockey", id: "diskjockey", state: "rivet-diskjockey", version: env!("CARGO_PKG_VERSION"), repo: env!("CARGO_PKG_REPOSITORY") };

fn main() -> ExitCode {
    rivet_i18n::register(&I18N);
    rivet_kit::mem::alloc::setup();
    rivet_xdg::crash::install(CRASH);
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let screenshot = rivet_kit::app::screenshot_arg(&mut args);
    match args.first().map(String::as_str) {
        Some("-h" | "--help" | "help") => {
            print!("{}", help());
            return ExitCode::SUCCESS;
        }
        Some("-V" | "--version" | "version") => {
            println!("rivet-diskjockey {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Some("mcp") => {
            rivet_xdg::settings::hold();
            mcp::app().serve();
            return ExitCode::SUCCESS;
        }
        Some("--install-desktop-entry") => {
            return match rivet_xdg::launch::install_entry("rivet-diskjockey", include_str!("../data/rivet-diskjockey.desktop"), ICON.desktop()) {
                Ok(p) => {
                    println!("{}", t!("cli-added", path = p.display().to_string()));
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("rivet-diskjockey: {e}");
                    ExitCode::FAILURE
                }
            };
        }
        Some(other) if other.starts_with('-') => {
            eprintln!("rivet-diskjockey: {}\n\n{}", t!("cli-unknown-option", option = other), help());
            return ExitCode::FAILURE;
        }
        _ => {}
    }
    // An image to write, or a drive to show.
    let open = args.first().map(PathBuf::from);
    // In the registry, so `mcp --all` in any Rivetsoft app finds this one however it was installed.
    if screenshot.is_none() {
        rivet_tools::announce("diskjockey", "rivet-diskjockey", "Rivet Disk Jockey", env!("CARGO_PKG_VERSION"), &mcp::tools());
    }
    let window = rivet_kit::app::Window { program: "rivet-diskjockey", title: "Rivet Disk Jockey", icon: &ICON, size: [1100.0, 720.0], min_size: [560.0, 400.0], shot_size: None, glow: false };
    rivet_kit::app::run(&window, screenshot, |cc, shot| Box::new(app::App::new(cc, shot, open)))
}

#[cfg(test)]
mod i18n_tests {
    #[test]
    fn every_language_has_every_message() {
        assert_eq!(super::I18N.problems(), Vec::<String>::new());
    }
}
