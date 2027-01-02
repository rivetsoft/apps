//! Rivet Color: pick a color from anywhere on the screen, copy it in the format you need, see
//! its shades and the colors that go with it, and keep colors in palettes. The window is
//! `gui`; `rivet-color pick` picks and copies with no window, for a key binding; and
//! `rivet-color shell-plugin` is Rivet Shell's Color plugin.

#![forbid(unsafe_code)]

mod color;
mod gui;
mod keys;
mod loupe;
mod mcp;
mod overlay;
mod pick;
mod prefs;
mod settings;
mod shell;
mod store;

rivet_i18n::catalog!("rivet-color");

use rivet_i18n::t;
use std::process::ExitCode;

use color::{Format, Rgb, parse};

/// `rivet-color --help`: each command with what it does, lined up after it.
fn help() -> String {
    let rows = [
        ("rivet-color", t!("help-open")),
        ("rivet-color COLOR", t!("help-open-color")),
        ("rivet-color pick [--format hex|rgb|hsl|oklch]", t!("help-pick")),
        ("rivet-color convert COLOR [--format …]", t!("help-convert")),
        ("rivet-color mcp", t!("help-mcp")),
        ("rivet-color shell-plugin", t!("help-shell-plugin")),
        ("rivet-color --install-desktop-entry", t!("help-desktop-entry")),
        ("rivet-color -h, --help", t!("help-help")),
        ("rivet-color -V, --version", t!("help-version")),
    ];
    let mut out = format!("{}\n\n{}\n", t!("help-title"), t!("help-usage"));
    out.push_str(&rivet_app::help_rows(&rows, 32, 32));
    out.push('\n');
    out.push_str(t!("help-notes"));
    out
}

fn fail(e: impl std::fmt::Display) -> ExitCode {
    eprintln!("rivet-color: {e}");
    ExitCode::FAILURE
}

/// Pick with no window: copy, remember and print.
fn pick_now(format: Format) -> ExitCode {
    match pick::pick() {
        Ok(Some(c)) => {
            let text = c.format(format);
            store::remember(c);
            let copied = pick::copy(&text);
            if !copied {
                eprintln!("rivet-color: {}", t!("error-copy"));
            }
            // A key binding has no window to show the answer in: a short notice says what was
            // copied, with a square of the color as its icon.
            let summary = if copied { t!("notice-copied", code = text.as_str()) } else { t!("notice-picked", code = text.as_str()) };
            let body = if copied { "" } else { t!("notice-install-clipboard") };
            let _ = rivet_xdg::notify::notify("Rivet Color", &shell::swatch(c), &summary, body, 2500, true);
            println!("{text}");
            ExitCode::SUCCESS
        }
        Ok(None) => ExitCode::from(2),
        Err(e) => {
            let _ = rivet_xdg::notify::notify("Rivet Color", "rivet-color", t!("notice-cant-pick"), &e, -1, false);
            fail(e)
        }
    }
}

fn main() -> ExitCode {
    rivet_app::App::with_args("rivet-color", "Rivet Color", &gui::ICON, rivet_app::meta!(), asked).help_with(help).words(&I18N).desktop(include_str!("../data/rivet-color.desktop")).size([960.0, 680.0], [680.0, 460.0]).tools(mcp::app).shell_plugin(shell::run).run()
}

/// The arguments rivet_app doesn't answer: picking and converting with no window, or the color to
/// open it on.
fn asked(mut args: Vec<String>) -> Result<rivet_app::Opened, ExitCode> {
    let mut format = None;
    if let Some(i) = args.iter().position(|a| a == "--format" || a.starts_with("--format=")) {
        let word = match args.remove(i).split_once('=') {
            Some((_, w)) => w.to_string(),
            None if i < args.len() => args.remove(i),
            None => String::new(),
        };
        format = Some(Format::from_id(&word).ok_or_else(|| fail(t!("error-format")))?);
    }
    let format = || format.unwrap_or_else(store::load_format);
    let mut start: Option<Rgb> = None;
    match args.first().map(String::as_str) {
        Some("pick") => return Err(pick_now(format())),
        Some("convert") => {
            let text = args[1..].join(" ");
            return Err(match parse(&text) {
                Some(c) => {
                    println!("{}", c.format(format()));
                    ExitCode::SUCCESS
                }
                None => fail(t!("error-not-color", text = format!("{text:?}"))),
            });
        }
        Some(other) => start = Some(parse(&args.join(" ")).ok_or_else(|| fail(t!("error-unknown-option-or-color", option = format!("{other:?}"))))?),
        None => {}
    }
    if let Some(path) = rivet_app::screenshot() {
        // Test hook: RIVET_COLOR_SCENE=loupe draws the picker's loupe instead of the window
        // (RIVET_COLOR_SCALE sets the screen's scale, 1 by default).
        if std::env::var("RIVET_COLOR_SCENE").as_deref() == Ok("loupe") {
            let scale = std::env::var("RIVET_COLOR_SCALE").ok().and_then(|s| s.parse().ok()).unwrap_or(1.0);
            return Err(overlay::shot(&path, scale).map(|_| ExitCode::SUCCESS).unwrap_or_else(fail));
        }
        store::NO_SAVE.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    Ok(Box::new(move |cc, shot| Box::new(gui::ColorApp::new(cc, start, shot.map(|s| s.path)))))
}

#[cfg(test)]
mod i18n_tests {
    #[test]
    fn every_word_is_translated() {
        assert_eq!(crate::I18N.problems(), Vec::<String>::new());
    }
}
