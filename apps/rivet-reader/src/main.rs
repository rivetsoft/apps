//! Rivet Reader: read PDFs and comics. The documents are rivet-doc's, on a thread of their own;
//! this is the window around them.

#![forbid(unsafe_code)]

mod gui;
mod keys;
mod mcp;
mod places;
mod prefs;
mod settings;
mod view;

rivet_i18n::catalog!("rivet-reader");

use rivet_i18n::t;
use std::path::PathBuf;
use std::process::ExitCode;

/// `rivet-reader --help`: each command with what it does, lined up after it.
fn help() -> String {
    let rows =
        [("rivet-reader", t!("help-open-empty")), ("rivet-reader FILE", t!("help-open-file")), ("rivet-reader mcp", t!("help-mcp")), ("rivet-reader --install-desktop-entry", t!("help-desktop-entry")), ("rivet-reader -h, --help", t!("help-help")), ("rivet-reader -V, --version", t!("help-version"))];
    let mut out = format!("{}\n\n{}\n", t!("help-title"), t!("help-usage"));
    out.push_str(&rivet_app::help_rows(&rows, 34, 32));
    out.push('\n');
    out.push_str(t!("help-resume"));
    out
}

fn main() -> ExitCode {
    rivet_kit::mem::alloc::setup();
    // Started by the window to read its documents: no window of its own.
    if let Some(code) = rivet_doc::apart::helper() {
        return ExitCode::from(code as u8);
    }
    rivet_app::App::with_args("rivet-reader", "Rivet Reader", &gui::ICON, rivet_app::meta!(), parse).help_with(help).words(&I18N).desktop(include_str!("../data/rivet-reader.desktop")).size([1100.0, 780.0], [560.0, 400.0]).shot_size([1100.0, 760.0]).tools(mcp::app).run()
}

/// The arguments rivet_app doesn't answer: the document to open.
fn parse(args: Vec<String>) -> Result<rivet_app::Opened, ExitCode> {
    let mut file = None;
    for a in &args {
        if a.starts_with('-') && a.len() > 1 {
            eprintln!("rivet-reader: {}", t!("error-unknown-option", option = a.as_str()));
            return Err(ExitCode::FAILURE);
        }
        file = Some(rivet_app::path_of(a));
    }
    // Checks open RIVET_READER_FILE when no file is named.
    if rivet_app::screenshot_requested() && file.is_none() {
        file = std::env::var_os("RIVET_READER_FILE").map(PathBuf::from);
    }
    Ok(Box::new(move |cc, shot| Box::new(gui::DocsApp::new(cc, file, shot.map(|s| s.path)))))
}

#[cfg(test)]
mod i18n_tests {
    #[test]
    fn every_word_is_translated() {
        assert_eq!(crate::I18N.problems(), Vec::<String>::new());
    }
}
