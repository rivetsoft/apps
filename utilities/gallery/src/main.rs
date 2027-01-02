//! The pictures of the parts every Rivet app shares, drawn by the parts themselves: the anatomy
//! of an app window (docs/screenshots/app-anatomy*.png) and the component gallery
//! (docs/screenshots/components/), so docs/ecosystem.md and docs/components.md stay current.
//!
//! `rivet-gallery OUT_DIR --theme light|dark [--retro] [--only NAME]` draws one theme; the colors
//! come from the chosen palette in XDG_CONFIG_HOME, which `utilities/lib/doc-pictures.sh` sets to
//! the Rivet scheme. Every scene is drawn in memory by rivet_kit's software renderer
//! (`RIVET_SHOT_SCALE=2` for sharp pictures), and the anatomy pictures are then put together from
//! those scenes with their parts outlined and numbered.
//!
//! `--style modern|retro|glass|beige` draws the components alone in that style, every one of
//! them, as `NAME-STYLE-THEME.png`: for looking at a change to a shared part in all four styles.
//! The pictures in docs/ are still light, dark and Retro.

#![forbid(unsafe_code)]

mod compose;
mod icons;
mod scenes;
mod stage;

use std::path::PathBuf;
use std::process::ExitCode;

const HELP: &str = "rivet-gallery: the pictures of the shared parts in docs/

Usage:
  rivet-gallery OUT_DIR --theme light|dark [--retro] [--only NAME]
  rivet-gallery OUT_DIR --theme light|dark --style modern|retro|glass|beige [--only NAME]

OUT_DIR is docs/screenshots: the anatomy pictures go there, the components in components/.
utilities/rivet-dev doc-pictures runs it for every theme in the Rivet scheme.
--style draws the components alone, all of them, in one of the four styles.";

fn main() -> ExitCode {
    rivet_kit::mem::alloc::setup();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut out = None;
    let mut theme = None;
    let mut retro = false;
    let mut style = None;
    let mut only = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                println!("{HELP}");
                return ExitCode::SUCCESS;
            }
            "--theme" => {
                i += 1;
                theme = args.get(i).cloned();
            }
            "--retro" => retro = true,
            "--style" => {
                i += 1;
                style = args.get(i).and_then(|s| rivet_look::style::Style::parse(s));
                if style.is_none() {
                    eprintln!("rivet-gallery: --style takes modern, retro, glass or beige\n\n{HELP}");
                    return ExitCode::FAILURE;
                }
            }
            "--only" => {
                i += 1;
                only = args.get(i).cloned();
            }
            a if out.is_none() && !a.starts_with('-') => out = Some(PathBuf::from(a)),
            a => {
                eprintln!("rivet-gallery: unknown option {a}\n\n{HELP}");
                return ExitCode::FAILURE;
            }
        }
        i += 1;
    }
    let (Some(out), Some(theme)) = (out, theme.filter(|t| t == "light" || t == "dark")) else {
        eprintln!("{HELP}");
        return ExitCode::FAILURE;
    };
    rivet_xdg::settings::hold();
    let run = stage::Run { light: theme == "light", retro, style };
    let parts = PathBuf::from(std::env::var("TMPDIR").unwrap_or_else(|_| "/tmp".into())).join(format!("rivet-gallery-{}{}", theme, if retro { "-retro" } else { "" }));
    let _ = std::fs::create_dir_all(&parts);
    let _ = std::fs::create_dir_all(out.join("components"));
    let wanted = |name: &str| only.as_deref().is_none_or(|o| o == name);
    for c in scenes::components(&run) {
        if wanted(c.name) {
            let file = out.join("components").join(format!("{}{}.png", c.name, run.component_suffix()));
            stage::shoot(&run, c.size, &file, c.draw, c.input);
            println!("Saved {}", file.display());
        }
    }
    if run.style.is_some() {
        return ExitCode::SUCCESS;
    }
    if wanted("icons") {
        icons::tiles(&run, &out, &parts);
        if !run.light && !run.retro {
            let docs = out.parent().unwrap_or(&out);
            icons::write_lists(docs);
            println!("Saved {}", docs.join("icons.md").display());
        }
    }
    for picture in compose::pictures(&run) {
        if wanted(picture.name) {
            let file = out.join(format!("{}{}.png", picture.name, run.suffix()));
            compose::make(&run, &parts, picture, &file);
            println!("Saved {}", file.display());
        }
    }
    ExitCode::SUCCESS
}
