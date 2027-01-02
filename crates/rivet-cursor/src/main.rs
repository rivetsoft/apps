//! `rivet-cursors`: Rivet's cursor themes, and plugins', installed as ordinary cursor themes
//! (Xcursor and hyprcursor) for any desktop and any app. See docs/cursors.md.

#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::ExitCode;

use rivet_cursor::export::{self, Options};
use rivet_cursor::{Entry, Kind, Theme};

const USAGE: &str = "Rivet's cursors as ordinary cursor themes, for other desktops and apps.

Usage:
  rivet-cursors install [THEME...]   Install cursor themes (Rivet's own if none are named)
  rivet-cursors remove [THEME...]    Remove cursor themes installed here
  rivet-cursors list                 List the themes and where they're installed
  rivet-cursors --version            Print the version

THEME is rivet-modern, rivet-retro, rivet-glass, rivet-beige, a plugin's theme (PLUGIN/ID) or all.

Options:
  --to DIR         Install in DIR instead of ~/.local/share/icons
  --system         Install for everyone, in /usr/share/icons (needs sudo)
  --accent RRGGBB  The color of Retro's shadow and the busy ring (default e66100)
  --sizes LIST     Xcursor sizes in pixels (default 24,32,48,64,96)
  --no-hyprcursor  Leave out the hyprcursor theme

Then pick the theme in your desktop's settings, or set XCURSOR_THEME=Rivet-Modern
(and HYPRCURSOR_THEME=Rivet-Modern on Hyprland).";

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rivet-cursors: {e}");
            ExitCode::FAILURE
        }
    }
}

struct Args {
    command: String,
    themes: Vec<String>,
    icons: PathBuf,
    accent: [u8; 3],
    opts: Options,
}

fn parse(args: Vec<String>) -> Result<Args, String> {
    let mut it = args.into_iter();
    let command = it.next().unwrap_or_default();
    let command = if matches!(command.as_str(), "--version" | "-V") { "version".into() } else { command };
    let mut a = Args { command, themes: Vec::new(), icons: rivet_xdg::places::data_home().join("icons"), accent: rivet_cursor::DEFAULT_ACCENT, opts: Options::default() };
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--to" => a.icons = PathBuf::from(it.next().ok_or("--to needs a folder")?),
            "--system" => a.icons = PathBuf::from("/usr/share/icons"),
            "--accent" => a.accent = hex(&it.next().ok_or("--accent needs a color, such as e66100")?).ok_or("--accent needs a color, such as e66100")?,
            "--sizes" => {
                let v = it.next().ok_or("--sizes needs sizes, such as 24,48")?;
                a.opts.sizes = v.split(',').map(|s| s.trim().parse::<u32>().ok().filter(|n| (8..=256).contains(n))).collect::<Option<_>>().ok_or("--sizes takes sizes from 8 to 256, such as 24,48")?;
            }
            "--no-hyprcursor" => a.opts.hyprcursor = false,
            "-h" | "--help" => a.command = "help".into(),
            s if s.starts_with('-') => return Err(format!("{s} isn't an option. See rivet-cursors --help.")),
            s => a.themes.push(s.to_string()),
        }
    }
    Ok(a)
}

fn hex(v: &str) -> Option<[u8; 3]> {
    let v = v.trim_start_matches('#');
    let n = (v.len() == 6).then(|| u32::from_str_radix(v, 16).ok()).flatten()?;
    Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}

/// The themes named, from those that can be written: Rivet's own and the plugins'.
fn chosen(names: &[String], all: &[Entry]) -> Result<Vec<Entry>, String> {
    if names.is_empty() {
        return Ok(all.iter().filter(|e| matches!(e.kind, Kind::Rivet(_))).cloned().collect());
    }
    if names.iter().any(|n| n == "all") {
        return Ok(all.to_vec());
    }
    names.iter().map(|n| all.iter().find(|e| e.id == *n).cloned().ok_or_else(|| format!("There's no cursor theme {n}. See rivet-cursors list."))).collect()
}

fn run(args: Vec<String>) -> Result<(), String> {
    let a = parse(args)?;
    let all: Vec<Entry> = rivet_cursor::installed().into_iter().filter(|e| !matches!(e.kind, Kind::System)).collect();
    match a.command.as_str() {
        "install" => {
            std::fs::create_dir_all(&a.icons).map_err(|e| format!("Couldn't make {}: {e}", a.icons.display()))?;
            for e in chosen(&a.themes, &all)? {
                let theme = match e.kind {
                    Kind::Rivet(look) => Theme::rivet(look, a.accent),
                    _ => Theme::open(&e.id, a.accent).ok_or_else(|| format!("Couldn't open {}", e.id))?,
                };
                let dir = export::write(&theme, &e.id, &e.name, &a.icons, &a.opts).map_err(|err| format!("Couldn't install {}: {err}", e.name))?;
                println!("Installed {} in {}", e.name, dir.display());
            }
            Ok(())
        }
        "remove" => {
            for e in chosen(&a.themes, &all)? {
                match export::remove(&e.id, &a.icons).map_err(|err| format!("Couldn't remove {}: {err}", e.name))? {
                    Some(dir) => println!("Removed {} from {}", e.name, dir.display()),
                    None => println!("{} isn't installed in {}", e.name, a.icons.display()),
                }
            }
            Ok(())
        }
        "list" => {
            for e in &all {
                let at: Vec<String> = rivet_cursor::icon_dirs().iter().map(|d| d.join(export::folder_name(&e.id))).filter(|d| export::written_id(d).is_some()).map(|d| d.display().to_string()).collect();
                let at = if at.is_empty() { "not installed".to_string() } else { at.join(", ") };
                println!("{:<24} {:<20} {at}", e.id, e.name);
            }
            Ok(())
        }
        "version" => {
            println!("rivet-cursors {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        "help" | "" | "-h" | "--help" => {
            println!("{USAGE}");
            Ok(())
        }
        other => Err(format!("{other} isn't a command. See rivet-cursors --help.")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_cursor::Look;

    #[test]
    fn reads_its_arguments() {
        let a = parse(["install", "rivet-retro", "--to", "/tmp/i", "--accent", "#c01c28", "--sizes", "24,48", "--no-hyprcursor"].map(String::from).to_vec()).unwrap();
        assert_eq!((a.command.as_str(), a.themes, a.icons, a.accent), ("install", vec!["rivet-retro".to_string()], PathBuf::from("/tmp/i"), [0xc0, 0x1c, 0x28]));
        assert_eq!((a.opts.sizes, a.opts.hyprcursor), (vec![24, 48], false));
        assert!(parse(["install", "--sizes", "0"].map(String::from).to_vec()).is_err());
        assert!(parse(["install", "--bogus"].map(String::from).to_vec()).is_err());
        let all: Vec<Entry> = Look::ALL.into_iter().map(|l| Entry { id: rivet_cursor::rivet_id(l), name: l.name().into(), kind: Kind::Rivet(l) }).collect();
        assert_eq!(chosen(&[], &all).unwrap().len(), Look::ALL.len());
        assert!(chosen(&["nope".into()], &all).is_err());
    }
}
