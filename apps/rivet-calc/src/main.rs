//! Rivet Calc: A calculator with standard, scientific and programmer modes, and a history of your calculations.

#![forbid(unsafe_code)]

mod app;
mod calc;
mod history;
mod keypad;
mod keys;
mod mcp;
mod prefs;
mod settings;
mod sum;

use std::process::ExitCode;

const HELP: &str = "Rivet Calc: a calculator with scientific and programmer modes and a history

Usage:
  rivet-calc                           Open the window
  rivet-calc --screenshot FILE.png     Draw the window with sample data and save it
  rivet-calc --install-desktop-entry   Add Rivet Calc to the app launcher for this user
  rivet-calc mcp                       Serve its tools to AI assistants, on standard input and output
  rivet-calc --version                 Print the version";

/// The app's icon in each style, for the window, the launcher and the About page.
pub const ICON: rivet_look::app_icon::AppIcon = rivet_look::app_icon::AppIcon { program: "rivet-calc", retro: include_str!("../data/rivet-calc.svg"), modern: include_str!("../data/rivet-calc-modern.svg") };

/// Crash reports: kept on this computer only, with personal details taken out, and shown once
/// on the next start.
pub const CRASH: rivet_xdg::crash::App = rivet_xdg::crash::App { name: "Rivet Calc", id: "calc", state: "rivet-calc", version: env!("CARGO_PKG_VERSION"), repo: env!("CARGO_PKG_REPOSITORY") };

fn main() -> ExitCode {
    rivet_kit::mem::alloc::setup();
    rivet_xdg::crash::install(CRASH);
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let screenshot = rivet_kit::app::screenshot_arg(&mut args);
    match args.first().map(String::as_str) {
        Some("-h" | "--help" | "help") => {
            println!("{HELP}");
            return ExitCode::SUCCESS;
        }
        Some("-V" | "--version" | "version") => {
            println!("rivet-calc {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Some("mcp") => {
            rivet_xdg::settings::hold();
            mcp::app().serve();
            return ExitCode::SUCCESS;
        }
        Some("--install-desktop-entry") => {
            return match rivet_xdg::launch::install_entry("rivet-calc", include_str!("../data/rivet-calc.desktop"), ICON.desktop()) {
                Ok(p) => {
                    println!("Added {}", p.display());
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("rivet-calc: {e}");
                    ExitCode::FAILURE
                }
            };
        }
        Some(other) => {
            eprintln!("rivet-calc: unknown option {other}\n\n{HELP}");
            return ExitCode::FAILURE;
        }
        None => {}
    }
    let [size, min_size, _] = app::first_window(screenshot.is_none());
    // In the registry, so `mcp --all` in any Rivetsoft app finds this one however it was installed.
    if screenshot.is_none() {
        rivet_tools::announce("calc", "rivet-calc", "Rivet Calc", env!("CARGO_PKG_VERSION"), &mcp::tools());
    }
    let window = rivet_kit::app::Window { program: "rivet-calc", title: "Rivet Calc", icon: &ICON, size, min_size, shot_size: None, glow: false };
    rivet_kit::app::run(&window, screenshot, |_, shot| Box::new(app::App::new(shot)))
}
