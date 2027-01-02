//! Rivet Gauge: shows what the computer is busy with, and ends the programs that hog it.

mod app;
mod keys;
mod mcp;
mod pages;
mod prefs;
mod props;
mod sample;
mod settings;
use rivet_xdg::autostart as startup;

use std::process::ExitCode;

rivet_i18n::catalog!("rivet-gauge");

use rivet_i18n::t;

fn help() -> String {
    let rows = [("rivet-gauge", t!("help-open")), ("rivet-gauge --screenshot FILE.png", t!("help-screenshot")), ("rivet-gauge --install-desktop-entry", t!("help-desktop-entry")), ("rivet-gauge mcp", t!("help-mcp")), ("rivet-gauge --version", t!("help-version"))];
    let mut out = format!("{}\n\n{}\n", t!("help-title"), t!("help-usage"));
    for (cmd, words) in rows {
        out.push_str(&format!("  {cmd:<38}{words}\n"));
    }
    out.push('\n');
    out.push_str(t!("help-pages"));
    out
}

/// The app's icon in each style, for the window, the launcher and the About page.
pub const ICON: rivet_look::app_icon::AppIcon = rivet_look::app_icon::AppIcon { program: "rivet-gauge", retro: include_str!("../data/rivet-gauge.svg"), modern: include_str!("../data/rivet-gauge-modern.svg") };

/// Crash reports: kept on this computer only, with personal details taken out, and shown once
/// on the next start.
pub const CRASH: rivet_xdg::crash::App = rivet_xdg::crash::App { name: "Rivet Gauge", id: "gauge", state: "rivet-gauge", version: env!("CARGO_PKG_VERSION"), repo: env!("CARGO_PKG_REPOSITORY") };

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
            println!("rivet-gauge {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Some("mcp") => {
            rivet_xdg::settings::hold();
            mcp::app().serve();
            return ExitCode::SUCCESS;
        }
        Some("--install-desktop-entry") => {
            return match rivet_xdg::launch::install_entry("rivet-gauge", include_str!("../data/rivet-gauge.desktop"), ICON.desktop()) {
                Ok(p) => {
                    println!("{}", t!("cli-added", path = p.display().to_string()));
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("rivet-gauge: {e}");
                    ExitCode::FAILURE
                }
            };
        }
        Some(other) => {
            eprintln!("rivet-gauge: {}\n\n{}", t!("cli-unknown-option", option = other), help());
            return ExitCode::FAILURE;
        }
        None => {}
    }
    // In the registry, so `mcp --all` in any Rivetsoft app finds this one however it was installed.
    if screenshot.is_none() {
        rivet_tools::announce("gauge", "rivet-gauge", "Rivet Gauge", env!("CARGO_PKG_VERSION"), &mcp::tools());
    }
    let window = rivet_kit::app::Window { program: "rivet-gauge", title: "Rivet Gauge", icon: &ICON, size: [1100.0, 720.0], min_size: [560.0, 400.0], shot_size: None, glow: false };
    rivet_kit::app::run(&window, screenshot, |cc, shot| Box::new(app::App::new(cc, shot)))
}

#[cfg(test)]
mod i18n_tests {
    #[test]
    fn every_word_is_translated() {
        assert_eq!(crate::I18N.problems(), Vec::<String>::new());
    }
}
