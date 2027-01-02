//! `rivet-build`: the command for Rivet apps (`rivet` before it was renamed). It makes, runs, checks, pictures, bundles and releases an
//! app from the `[package.metadata.rivet]` in its Cargo.toml, alone in its repository or in a
//! workspace of many with a `rivet.toml` (Rivet's own repository). docs/cli.md has the design.

mod catalog;
mod check;
mod doctor;
mod forward;
mod platform;
mod plugin;
mod project;
mod release;
mod shot;
#[cfg(test)]
mod tests;

use std::os::unix::process::CommandExt;
use std::process::{Command, ExitCode};

use project::{Mode, Platform, Project, Workspace, sh_quote};

pub type Result<T> = std::result::Result<T, String>;

const HELP: &str = "\
rivet-build: make, run, check, picture, bundle and release Rivetsoft apps

Usage: rivet-build <command> [APP] [options]

An app is a Cargo package with [package.metadata.rivet] in its Cargo.toml. In a workspace
(a rivet.toml at the top, as in rivetsoft/apps) commands name the app: rivet-build release notes.
In a repository of one app, the name can be left out.

  new NAME --line \"SENTENCE\" [--title \"Rivet Name\"] [--kind gui]
                           A new app that builds, from the shared crates, held back from release
  dev [APP] [--release] [-- ARGS]
                           Build the app and run it with ARGS
  check [APP… | all] [--fast] [--shots] [--json] [--skip STEP,…] [--strict]
                           Everything to run before a push, as one list: the metadata, what
                           drifts from the shared crates and Rivet's words, the format of changed
                           files, a changelog fragment when src/ changed, translations, clippy
                           (--fast skips it) and, with --shots, the pictures drawn again
  shot APP [OUT.png] [VAR=VALUE…] [-- ARGS]
                           Draw the app with its sample data at 1280x800 into OUT.png (a program
                           for the terminal runs in Rivet Terminal), or make its README pictures
                           again from its scenes, in each style they name
  bundle APP [--format F] [--platform P] [--dry-run]
                           Its AppImage in dist/, or another bundle: binary (the release program
                           alone), image (a server's container), arch. Linux only so far
  release …                Bump, changelog, ship and live, and a dry run of them all
                           (rivet-build release --help)
  doctor [APP]             What this computer is missing to build, picture and release the apps
  manifest [APP] [--sh]    What rivet-build knows about the apps (--sh: as the release scripts' names)
  catalog [--check | --publish DIR]
                           The catalog of apps Rivet Manager and rivet-tui fetch, from the apps'
                           metadata (rivet-build catalog --help)
  plugin pack [DIR] [--download URL] [--min-version VERSION]
                           A plugin's folder as ID-VERSION.tar.gz, with its SHA-256
                           and the release to add to its listing in rivetsoft/plugins
  help [COMMAND]           This, or the steps of release

Everything utilities/rivet-dev does is a rivet-build command too, with the same options:
";

unsafe extern "C" {
    fn signal(signum: i32, handler: usize) -> usize;
}

fn main() -> ExitCode {
    // Stop quietly when what reads the output stops (rivet-build help | head), as other commands do.
    // SAFETY: SIGPIPE (13) back to its default handler (0) before anything else runs.
    unsafe { signal(13, 0) };
    said_as_rivet();
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("rivet-build: {e}");
            ExitCode::from(1)
        }
    }
}

/// The command was `rivet` until 0.5.0, and that name still runs it where it was installed
/// under it: one line says the new name, apart from what the command prints. Not for a
/// version, which Rivet Manager asks.
fn said_as_rivet() {
    let mut args = std::env::args_os();
    let as_old = args.next().is_some_and(|a| std::path::Path::new(&a).file_name().is_some_and(|n| n == "rivet"));
    let quiet = args.any(|a| a == "--version" || a == "-V" || a == "version");
    if as_old && !quiet {
        eprintln!("{OLD_NAME_NOTE}");
    }
}

const OLD_NAME_NOTE: &str = "rivet is rivet-build now. Use rivet-build: the old name goes away in a later release.";

fn help() {
    print!("{HELP}");
    for (c, what) in forward::COMMANDS {
        println!("  {c:<23}  {what}");
    }
}

fn run(args: &[String]) -> Result<ExitCode> {
    let Some((cmd, rest)) = args.split_first() else {
        help();
        return Ok(ExitCode::SUCCESS);
    };
    let rest = rest.to_vec();
    match cmd.as_str() {
        "help" | "-h" | "--help" => {
            match rest.first().map(String::as_str) {
                Some("release") => print!("{}", release::HELP),
                Some("plugin") => print!("{}", plugin::HELP),
                Some("catalog") => print!("{}", catalog::HELP),
                _ => help(),
            }
            return Ok(ExitCode::SUCCESS);
        }
        "-V" | "--version" | "version" => {
            println!("rivet-build {}", env!("CARGO_PKG_VERSION"));
            return Ok(ExitCode::SUCCESS);
        }
        "doctor" => return doctor::run(Workspace::find().ok().as_ref(), &rest),
        "plugin" => return plugin::run(&rest),
        _ => {}
    }
    let ws = Workspace::find()?;
    match cmd.as_str() {
        "dev" => dev(&ws, &rest),
        "check" => check(&ws, &rest),
        "shot" => shot(&ws, &rest),
        "bundle" => bundle(&ws, &rest),
        "release" => release::run(&ws, &rest),
        "manifest" => manifest(&ws, &rest),
        "catalog" => catalog::run(&ws, &rest),
        "new" => new(&ws, &rest),
        c if forward::known(c) => forward::exec(&ws, c, &rest),
        c => Err(format!("no command {c} (rivet-build help lists them)")),
    }
}

/// The app named first, if the first word is one, and the words after it.
fn app_first<'a>(ws: &'a Workspace, args: &[String]) -> Result<(&'a Project, Vec<String>)> {
    match args.first() {
        Some(a) if ws.is_app(a) => Ok((ws.app(Some(a))?, args[1..].to_vec())),
        Some(a) if ws.mode == Mode::Workspace && !a.starts_with('-') => Err(ws.app(Some(a)).err().unwrap_or_default()),
        _ => Ok((ws.app(None)?, args.to_vec())),
    }
}

/// `rivet-build dev [APP] [--release] [-- ARGS]`: cargo run, for the app's package.
fn dev(ws: &Workspace, args: &[String]) -> Result<ExitCode> {
    let (p, rest) = app_first(ws, args)?;
    let (ours, theirs) = match rest.iter().position(|a| a == "--") {
        Some(i) => (&rest[..i], &rest[i + 1..]),
        None => (&rest[..], &[][..]),
    };
    let mut c = Command::new("cargo");
    c.current_dir(&ws.root).args(["run", "-p", &p.package, "--bin", &p.meta.program]);
    for a in ours {
        match a.as_str() {
            "--release" => {
                c.arg("--release");
            }
            other => return Err(format!("rivet-build dev: {other}? (the app's own options go after --)")),
        }
    }
    let err = c.arg("--").args(theirs).exec();
    Err(format!("couldn't run cargo: {err}"))
}

/// `rivet-build check [APP… | all] [--fast] [--shots] [--json] [--skip STEP,…] [--strict]`: every check
/// before a push, in one list (check.rs).
fn check(ws: &Workspace, args: &[String]) -> Result<ExitCode> {
    let (options, names) = check::Options::parse(args)?;
    let every = names == ["all"] || (names.is_empty() && ws.mode == Mode::Single);
    let picked: Vec<&Project> = if every {
        ws.projects.iter().collect()
    } else if names.is_empty() {
        vec![ws.app(None).map_err(|_| format!("name the apps, or all (one of: {})", ws.ids().join(", ")))?]
    } else {
        names.iter().map(|n| ws.app(Some(n))).collect::<Result<_>>()?
    };
    check::run(ws, &picked, every, &options)
}

/// `rivet-build shot …` (shot.rs), with `rivet-build shot readme` for the main README's pictures.
fn shot(ws: &Workspace, args: &[String]) -> Result<ExitCode> {
    if args.first().is_some_and(|a| a == "readme") {
        return forward::exec(ws, "readme-screenshots", &args[1..]);
    }
    let (p, rest) = app_first(ws, args)?;
    shot::run(ws, p, &rest)
}

/// `rivet-build bundle APP [--platform P] [--format F] [--dry-run]` (platform.rs).
fn bundle(ws: &Workspace, args: &[String]) -> Result<ExitCode> {
    let (p, rest) = app_first(ws, args)?;
    let mut platform = Platform::Linux;
    let mut format: Option<String> = None;
    let mut dry = false;
    let mut words = rest.iter();
    while let Some(a) = words.next() {
        match a.as_str() {
            "--dry-run" | "-n" => dry = true,
            "--portable" => format = Some("binary".into()),
            "--platform" => {
                let w = words.next().ok_or("--platform linux, macos or windows")?;
                platform = Platform::parse(w).ok_or_else(|| format!("no platform {w} (linux, macos or windows)"))?;
            }
            "--format" => format = Some(words.next().ok_or("--format: which bundle (rivet-build bundle --help)")?.clone()),
            other => return Err(format!("rivet-build bundle: {other}? (--platform, --format or --dry-run)")),
        }
    }
    platform::bundle(ws, p, platform, format.as_deref(), dry)
}

/// `rivet-build new NAME [--kind KIND] …`: the generator, which has a template for gui apps so far.
fn new(ws: &Workspace, args: &[String]) -> Result<ExitCode> {
    let mut pass = Vec::new();
    let mut words = args.iter();
    while let Some(a) = words.next() {
        if a == "--kind" {
            let k = words.next().ok_or("--kind gui, tui, cli or server")?;
            match k.as_str() {
                "gui" => {}
                "tui" | "cli" | "server" | "compositor" | "shell-plugin" => return Err(format!("rivet-build new --kind {k}: only gui apps have a template so far (docs/cli.md)")),
                other => return Err(format!("no kind {other} (gui, tui, cli, server, compositor or shell-plugin)")),
            }
        } else {
            pass.push(a.clone());
        }
    }
    forward::exec(ws, "new", &pass)
}

/// `rivet-build manifest [APP] [--sh]`
fn manifest(ws: &Workspace, args: &[String]) -> Result<ExitCode> {
    let sh = args.iter().any(|a| a == "--sh");
    let name = args.iter().find(|a| !a.starts_with('-'));
    let picked: Vec<&Project> = match (name, ws.mode) {
        (None, Mode::Workspace) => ws.projects.iter().collect(),
        (n, _) => vec![ws.app(n.map(String::as_str))?],
    };
    if sh {
        let [p] = picked.as_slice() else { return Err("rivet-build manifest --sh: name one app".into()) };
        for (k, v) in p.shell_vars() {
            println!("{k}={}", sh_quote(&v));
        }
        return Ok(ExitCode::SUCCESS);
    }
    println!("{:<14} {:<17} {:<17} {:<11} {:<10} {:<9} FOLDER", "APP", "NAME", "PROGRAM", "KIND", "CHANNEL", "VERSION");
    for p in picked {
        let r = &p.meta.release;
        let channel = match (r.channel, r.held) {
            (project::Channel::Unreleased, _) => "unreleased",
            (_, true) if r.edge_while_held => "held, edge",
            (_, true) => "held",
            (project::Channel::Stable, _) => "stable",
            (project::Channel::Alpha, _) => "alpha",
        };
        println!("{:<14} {:<17} {:<17} {:<11} {:<10} {:<9} {}", p.meta.id, p.meta.name, p.meta.program, p.meta.kind.word(), channel, p.version, p.rel);
    }
    Ok(ExitCode::SUCCESS)
}
