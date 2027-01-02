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

fn main() -> ExitCode {
    let [size, min_size, _] = app::first_window(!rivet_app::screenshot_requested());
    rivet_app::App::new("rivet-calc", "Rivet Calc", &ICON, rivet_app::meta!(), |_, shot, _| Box::new(app::App::new(shot))).help(HELP).desktop(include_str!("../data/rivet-calc.desktop")).size(size, min_size).tools(mcp::app).run()
}
