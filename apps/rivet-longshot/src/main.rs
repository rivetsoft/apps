//! Rivet Long Shot: open a picture and step through the rest of its folder, with zoom, turning,
//! slideshows, camera details and animations. Reading pictures is the `rivet-media` crate's
//! work, and the stage that zooms and turns them is the one Rivet Files' Preview uses too.

#![forbid(unsafe_code)]

mod demo;
mod folder;
mod gui;
mod keys;
mod loader;
mod mcp;
mod prefs;
mod save;
mod settings;

rivet_i18n::catalog!("rivet-longshot");

use rivet_i18n::t;
use std::path::PathBuf;
use std::process::ExitCode;

/// `rivet-longshot --help`: each command with what it does, lined up after it.
fn help() -> String {
    let rows = [
        ("rivet-longshot", t!("help-open-empty")),
        ("rivet-longshot PICTURE", t!("help-open-picture")),
        ("rivet-longshot FOLDER", t!("help-open-folder")),
        ("rivet-longshot --sort name|size|type|modified [--desc] PICTURE", t!("help-sort")),
        ("rivet-longshot --slideshow PICTURE", t!("help-slideshow")),
        ("rivet-longshot mcp", t!("help-mcp")),
        ("rivet-longshot --install-desktop-entry", t!("help-desktop-entry")),
        ("rivet-longshot -h, --help", t!("help-help")),
        ("rivet-longshot -V, --version", t!("help-version")),
    ];
    let (col, under) = (40, 36);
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
    out.push_str(t!("help-keys"));
    out
}

/// A path as it was handed over: a file manager may give an address.
fn path_of(arg: &str) -> PathBuf {
    let p = PathBuf::from(arg.strip_prefix("file://").map(rivet_xdg::places::percent_decode).unwrap_or_else(|| arg.to_string()));
    std::path::absolute(&p).unwrap_or(p)
}

fn main() -> ExitCode {
    rivet_app::App::with_args("rivet-longshot", "Rivet Long Shot", &gui::ICON, rivet_app::meta!(), parse).help_with(help).words(&I18N).desktop(include_str!("../data/rivet-longshot.desktop")).size([1100.0, 720.0], [480.0, 320.0]).tools(mcp::app).run()
}

/// The arguments rivet_app doesn't answer: how to sort, and the picture or folder to open.
fn parse(args: Vec<String>) -> Result<rivet_app::Opened, ExitCode> {
    let mut start = gui::Start::default();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--sort" => {
                i += 1;
                match args.get(i).and_then(|s| folder::SortKey::parse(s)) {
                    Some(k) => start.order.key = k,
                    None => {
                        eprintln!("rivet-longshot: {}", t!("error-sort"));
                        return Err(ExitCode::FAILURE);
                    }
                }
            }
            "--desc" => start.order.desc = true,
            "--slideshow" => start.slideshow = true,
            other if other.starts_with('-') && other.len() > 1 => {
                eprintln!("rivet-longshot: {}", t!("error-unknown-option", option = other));
                return Err(ExitCode::FAILURE);
            }
            other => start.path = Some(path_of(other)),
        }
        i += 1;
    }
    Ok(Box::new(move |cc, shot| Box::new(gui::ViewApp::new(cc, start, shot.map(|s| s.path)))))
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_word_is_translated() {
        assert_eq!(crate::I18N.problems(), Vec::<String>::new());
    }
}
