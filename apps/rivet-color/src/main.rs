//! Rivet Color: pick a color from anywhere on the screen, copy it in the format you need, see
//! its shades and the colors that go with it, and keep colors in palettes. The window is
//! `gui`; `rivet-color pick` picks and copies with no window, for a key binding; and
//! `rivet-color shell-plugin` is Rivet Shell's Color plugin.

#![forbid(unsafe_code)]

mod color;
mod gui;
mod keys;
mod loupe;
mod overlay;
mod pick;
mod prefs;
mod settings;
mod shell;
mod store;

rivet_i18n::catalog!("rivet-color");

use rivet_i18n::t;
use std::path::PathBuf;
use std::process::ExitCode;

use color::{Format, Rgb, parse};

pub const CRASH: rivet_xdg::crash::App = rivet_xdg::crash::App { name: "Rivet Color", id: "color", state: "rivet-color", version: env!("CARGO_PKG_VERSION"), repo: env!("CARGO_PKG_REPOSITORY") };

/// `rivet-color --help`: each command with what it does, lined up after it.
fn help() -> String {
    let rows = [
        ("rivet-color", t!("help-open")),
        ("rivet-color COLOR", t!("help-open-color")),
        ("rivet-color pick [--format hex|rgb|hsl|oklch]", t!("help-pick")),
        ("rivet-color convert COLOR [--format …]", t!("help-convert")),
        ("rivet-color shell-plugin", t!("help-shell-plugin")),
        ("rivet-color --install-desktop-entry", t!("help-desktop-entry")),
        ("rivet-color -h, --help", t!("help-help")),
        ("rivet-color -V, --version", t!("help-version")),
    ];
    let (col, under) = (32, 32);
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
    out.push_str(t!("help-notes"));
    out
}

/// The launcher entry and icon, in the user's data folder, running this program.
fn install_desktop_entry() -> Result<PathBuf, String> {
    rivet_xdg::install::refuse_dev("a launcher entry")?;
    let exe = std::env::current_exe().map_err(|e| t!("error-no-program", error = e.to_string()))?;
    let data = rivet_xdg::places::data_home();
    let entry = data.join("applications/rivet-color.desktop");
    let icon = data.join("icons/hicolor/scalable/apps/rivet-color.svg");
    let text = include_str!("../data/rivet-color.desktop").replace("Exec=rivet-color", &format!("Exec=\"{}\"", exe.display()));
    for (p, body) in [(&entry, text.as_str()), (&icon, gui::ICON.desktop())] {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        std::fs::write(p, body).map_err(|e| t!("error-write", path = p.display().to_string(), error = e.to_string()))?;
    }
    let _ = std::process::Command::new("update-desktop-database").arg(data.join("applications")).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
    Ok(entry)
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
    let mut format = None;
    if let Some(i) = args.iter().position(|a| a == "--format" || a.starts_with("--format=")) {
        let word = match args.remove(i).split_once('=') {
            Some((_, w)) => w.to_string(),
            None if i < args.len() => args.remove(i),
            None => String::new(),
        };
        match Format::from_id(&word) {
            Some(f) => format = Some(f),
            None => return fail(t!("error-format")),
        }
    }
    let format = || format.unwrap_or_else(store::load_format);
    let mut start: Option<Rgb> = None;
    match args.first().map(String::as_str) {
        Some("-h" | "--help" | "help") => {
            println!("{}", help());
            return ExitCode::SUCCESS;
        }
        Some("-V" | "--version" | "version") => {
            println!("rivet-color {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Some("--install-desktop-entry") => {
            return match install_desktop_entry() {
                Ok(p) => {
                    println!("{}", t!("cli-added", path = p.display().to_string()));
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            };
        }
        Some("pick") => return pick_now(format()),
        Some("shell-plugin") => return shell::run(),
        Some("convert") => {
            let text = args[1..].join(" ");
            return match parse(&text) {
                Some(c) => {
                    println!("{}", c.format(format()));
                    ExitCode::SUCCESS
                }
                None => fail(t!("error-not-color", text = format!("{text:?}"))),
            };
        }
        Some(other) => match parse(&args.join(" ")) {
            Some(c) => start = Some(c),
            None => return fail(t!("error-unknown-option-or-color", option = format!("{other:?}"))),
        },
        None => {}
    }
    // Test hook: RIVET_COLOR_SCENE=loupe draws the picker's loupe instead of the window
    // (RIVET_COLOR_SCALE sets the screen's scale, 1 by default).
    if let Some(path) = screenshot.as_ref().filter(|_| std::env::var("RIVET_COLOR_SCENE").as_deref() == Ok("loupe")) {
        let scale = std::env::var("RIVET_COLOR_SCALE").ok().and_then(|s| s.parse().ok()).unwrap_or(1.0);
        return overlay::shot(path, scale).map(|_| ExitCode::SUCCESS).unwrap_or_else(fail);
    }
    if screenshot.is_some() {
        store::NO_SAVE.store(true, std::sync::atomic::Ordering::Relaxed);
        let size = std::env::var("RIVET_SHOT_SIZE").ok().and_then(|v| {
            let (w, h) = v.split_once('x')?;
            Some([w.parse().ok()?, h.parse().ok()?])
        });
        rivet_kit::headless::run(size.unwrap_or([960.0, 680.0]), move |cc| Box::new(gui::ColorApp::new(cc, start, screenshot)));
        return ExitCode::SUCCESS;
    }
    let glass = rivet_kit::glass::see_through("rivet-color");
    let mut viewport = eframe::egui::ViewportBuilder::default().with_title("Rivet Color").with_app_id("rivet-color").with_inner_size([960.0, 680.0]).with_min_inner_size([680.0, 460.0]).with_transparent(glass);
    if let Some(icon) = rivet_look::app_icon::start(&gui::ICON) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions { viewport, persist_window: false, ..Default::default() };
    rivet_kit::gui_libs::require();
    match eframe::run_native(
        "Rivet Color",
        options,
        Box::new(move |cc| {
            let app: Box<dyn eframe::App> = Box::new(gui::ColorApp::new(cc, start, None));
            Ok(if glass { rivet_kit::glass::clear(app) } else { app })
        }),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => fail(t!("error-window", error = e.to_string())),
    }
}

#[cfg(test)]
mod i18n_tests {
    #[test]
    fn every_word_is_translated() {
        assert_eq!(crate::I18N.problems(), Vec::<String>::new());
    }
}
