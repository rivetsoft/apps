//! `rivet-build shot`: an app's pictures, drawn with its sample data in a throwaway home folder. A
//! window draws itself (`--screenshot`); a program for the terminal is drawn running in Rivet
//! Terminal. Styles come from rivet-look's list, so a new style needs no app's metadata changed.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use crate::Result;
use crate::forward;
use crate::project::{AppKind, Project, Scene, Styles, Workspace};

/// `rivet-build shot APP [OUT.png] [VAR=VALUE…] [-- ARGS]`, `rivet-build shot APP [--list]`, `rivet-build shot readme`
pub fn run(ws: &Workspace, p: &Project, rest: &[String]) -> Result<ExitCode> {
    let m = &p.meta;
    if !matches!(m.kind, AppKind::Gui | AppKind::Tui | AppKind::Cli) {
        return match &m.screenshots {
            Some(c) => forward::exec(ws, c, rest),
            None => Err(format!("{} is a {} program, with no window or terminal of its own to draw, so rivet-build shot skips it", m.name, m.kind.word())),
        };
    }
    if rest.iter().any(|a| a == "--list") {
        for s in &m.scene {
            let env: Vec<String> = s.env.iter().map(|(k, v)| format!("{k}={v}")).collect();
            let styles = scene_styles(ws, s)?.into_iter().flatten().collect::<Vec<_>>().join(", ");
            println!("{} {}{}{}", s.out, env.join(" "), if s.args.is_empty() { String::new() } else { format!(" -- {}", s.args.join(" ")) }, if styles.is_empty() { String::new() } else { format!(" [{styles}]") });
        }
        if let Some(c) = &m.screenshots {
            println!("(all of them: rivet {c})");
        }
        return Ok(ExitCode::SUCCESS);
    }
    if let Some(out) = rest.first().filter(|a| a.ends_with(".png")) {
        let (vars, args) = split(&rest[1..]);
        let scene = Scene { out: out.clone(), env: vars.into_iter().collect(), args, styles: None };
        let out = std::env::current_dir().map(|d| d.join(out)).map_err(|e| e.to_string())?;
        draw(ws, p, &scene, &out, None)?;
        return Ok(ExitCode::SUCCESS);
    }
    if !m.scene.is_empty() && rest.is_empty() {
        for s in &m.scene {
            for style in scene_styles(ws, s)? {
                let out = ws.root.join(s.out.replace("{style}", style.as_deref().unwrap_or("")));
                draw(ws, p, s, &out, style.as_deref())?;
            }
        }
        return Ok(ExitCode::SUCCESS);
    }
    match &m.screenshots {
        Some(c) => forward::exec(ws, c, rest),
        None => Err(format!("{} has no scenes or screenshots command in its [package.metadata.rivet]; rivet-build shot {} OUT.png draws it", m.name, m.id)),
    }
}

/// VAR=VALUE words, then what follows --.
fn split(words: &[String]) -> (Vec<(String, String)>, Vec<String>) {
    let cut = words.iter().position(|w| w == "--").unwrap_or(words.len());
    let vars = words[..cut].iter().filter_map(|w| w.split_once('=')).map(|(k, v)| (k.to_string(), v.to_string())).collect();
    (vars, words.get(cut + 1..).map(<[String]>::to_vec).unwrap_or_default())
}

/// The styles a scene is drawn in: None once in the desktop's style, else each style's word.
fn scene_styles(ws: &Workspace, s: &Scene) -> Result<Vec<Option<String>>> {
    Ok(match &s.styles {
        None => vec![None],
        Some(Styles::All(_)) => ws.styles()?.into_iter().map(Some).collect(),
        Some(Styles::These(list)) => {
            let known = ws.styles()?;
            if let Some(bad) = list.iter().find(|x| !known.contains(x)) {
                return Err(format!("scene {}: rivet-look has no style {bad} (one of: {})", s.out, known.join(", ")));
            }
            list.iter().cloned().map(Some).collect()
        }
    })
}

/// Draw one picture.
fn draw(ws: &Workspace, p: &Project, s: &Scene, out: &Path, style: Option<&str>) -> Result<()> {
    let mut env: Vec<(String, String)> = s.env.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
    if let Some(st) = style {
        // How rivet-look is told the style to draw in, for checks and screenshots.
        env.push(("RIVET_STYLE".into(), st.into()));
    }
    if p.meta.kind == AppKind::Gui {
        let mut pass = vec![p.meta.id.clone(), out.to_string_lossy().into_owned()];
        pass.extend(env.iter().map(|(k, v)| format!("{k}={v}")));
        return forward::run(ws, "app-shot", &pass);
    }
    terminal(ws, p, s, out, &env)
}

/// A program for the terminal, drawn running in Rivet Terminal at 1280x800 in the Rivet scheme.
fn terminal(ws: &Workspace, p: &Project, s: &Scene, out: &Path, env: &[(String, String)]) -> Result<()> {
    let built = Command::new("cargo").current_dir(&ws.root).args(["build", "-q", "-p", "rivet-terminal", "-p", &p.package]).status().map_err(|e| format!("couldn't run cargo: {e}"))?;
    if !built.success() {
        return Err("the build failed".into());
    }
    let bin = std::env::var_os("CARGO_TARGET_DIR").map(PathBuf::from).unwrap_or_else(|| ws.root.join("target")).join("debug");
    let home = std::env::temp_dir().join(format!("rivet-shot-{}", std::process::id()));
    std::fs::create_dir_all(home.join("home")).and_then(|_| std::fs::create_dir_all(home.join("config/rivet"))).map_err(|e| format!("couldn't make {}: {e}", home.display()))?;
    if let Some(palette) = ws.utilities().and_then(|u| u.parent().map(|d| d.join("lib/rivet-palette.css"))).filter(|p| p.is_file()) {
        let _ = std::fs::copy(palette, home.join("config/rivet/palette.css"));
    }
    let path = std::env::join_paths(std::iter::once(bin.clone()).chain(std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect::<Vec<_>>()).unwrap_or_default())).map_err(|e| e.to_string())?;
    let status = Command::new(bin.join("rivet-terminal"))
        .arg("--screenshot")
        .arg(out)
        .arg("-e")
        // Kept open after a command ends, as Rivet Terminal closes a window whose program ended.
        .args(["sh", "-c", "\"$0\" \"$@\"; exec sleep 600"])
        .arg(&p.meta.program)
        .args(&s.args)
        .env("HOME", home.join("home"))
        .env("TMPDIR", &home)
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_CACHE_HOME", home.join("cache"))
        .env("RIVET_SHOT_SIZE", std::env::var("RIVET_SHOT_SIZE").unwrap_or_else(|_| "1280x800".into()))
        .env("RIVET_SHOT_AFTER", std::env::var("RIVET_SHOT_AFTER").unwrap_or_else(|_| "200".into()))
        .env("PATH", path)
        .envs(env.iter().cloned())
        .status();
    let _ = std::fs::remove_dir_all(&home);
    match status {
        Ok(s) if s.success() => {
            println!("Saved {}", out.display());
            Ok(())
        }
        Ok(_) => Err(format!("Rivet Terminal couldn't draw {}", p.meta.program)),
        Err(e) => Err(format!("couldn't run rivet-terminal: {e}")),
    }
}
