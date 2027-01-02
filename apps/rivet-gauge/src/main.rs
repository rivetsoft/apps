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
    out.push_str(&rivet_app::help_rows(&rows, 40, 40));
    out.push('\n');
    out.push_str(t!("help-pages"));
    out
}

/// The app's icon in each style, for the window, the launcher and the About page.
pub const ICON: rivet_look::app_icon::AppIcon = rivet_look::app_icon::AppIcon { program: "rivet-gauge", retro: include_str!("../data/rivet-gauge.svg"), modern: include_str!("../data/rivet-gauge-modern.svg") };

fn main() -> ExitCode {
    rivet_app::App::new("rivet-gauge", "Rivet Gauge", &ICON, rivet_app::meta!(), |cc, shot, _| Box::new(app::App::new(cc, shot))).help_with(help).words(&I18N).desktop(include_str!("../data/rivet-gauge.desktop")).tools(mcp::app).run()
}

#[cfg(test)]
mod i18n_tests {
    #[test]
    fn every_word_is_translated() {
        assert_eq!(crate::I18N.problems(), Vec::<String>::new());
    }
}
