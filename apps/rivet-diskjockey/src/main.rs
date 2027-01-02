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
    let out = format!("{}\n\n{}\n", t!("help-title"), t!("help-usage"));
    out + rivet_app::help_rows(&rows, 45, 45).trim_end()
}

/// The app's icon in each style, for the window, the launcher and the About page.
pub const ICON: rivet_look::app_icon::AppIcon = rivet_look::app_icon::AppIcon { program: "rivet-diskjockey", retro: include_str!("../data/rivet-diskjockey.svg"), modern: include_str!("../data/rivet-diskjockey-modern.svg") };

fn main() -> ExitCode {
    rivet_app::App::new("rivet-diskjockey", "Rivet Disk Jockey", &ICON, rivet_app::meta!(), window).help_with(help).words(&I18N).desktop(include_str!("../data/rivet-diskjockey.desktop")).tools(mcp::app).files().run()
}

/// Opens on an image to write, or a drive to show.
fn window(cc: &eframe::CreationContext, shot: Option<rivet_app::Shot>, open: Vec<String>) -> Box<dyn eframe::App> {
    Box::new(app::App::new(cc, shot, open.first().map(PathBuf::from)))
}

#[cfg(test)]
mod i18n_tests {
    #[test]
    fn every_language_has_every_message() {
        assert_eq!(super::I18N.problems(), Vec::<String>::new());
    }
}
