//! `rivet-build release`: bump, changelog, ship and live, and the plan that says what they would do.

use std::path::Path;
use std::process::{Command, ExitCode};

use crate::Result;
use crate::forward;
use crate::project::{After, AppKind, Channel, Mode, Project, Workspace};

pub const HELP: &str = "\
Usage: rivet-build release <step> [APP] [options]

  rivet-build release APP --dry-run      What releasing the app would do, step by step, and its notes.
                                   Changes nothing
  rivet-build release changelog APP      The next release's notes (\"## Unreleased\" and changes/)
  rivet-build release bump APP [patch|minor|major|X.Y.Z]
                                   Set the next version, turn the notes into its changelog
                                   section and commit
  rivet-build release ship APP… | all [--dry-run]
                                   After the bump is merged: tag main and push the tag; GitHub
                                   builds the downloads into a draft release
  rivet-build release live APP… | all    Publish the drafts; then the workspace's targets run
  rivet-build release build APP [--draft|--publish]
                                   Build the downloads in dist/ and tag, on this computer
                                   (--draft: a draft of a tag on GitHub, as the workflow does;
                                   --publish: push and publish without the workflow)
  rivet-build release all [options]      Every app in turn (release-all)
  rivet-build release edge APP [--publish]
                                   An edge build of this commit
  rivet-build release targets            What runs after a release in this workspace (rivet.toml)

In a single-project repository APP can be left out. rivet-build release APP with other options
is rivet-build release build APP.
";

/// `rivet-build release …`
pub fn run(ws: &Workspace, args: &[String]) -> Result<ExitCode> {
    let Some((step, rest)) = args.split_first() else {
        print!("{HELP}");
        return Ok(ExitCode::SUCCESS);
    };
    let rest = rest.to_vec();
    match step.as_str() {
        "-h" | "--help" | "help" => {
            print!("{HELP}");
            Ok(ExitCode::SUCCESS)
        }
        "targets" => {
            targets(ws, None);
            Ok(ExitCode::SUCCESS)
        }
        "changelog" => forward::exec(ws, "changes", &named(ws, &rest)?),
        "bump" => forward::exec(ws, "bump", &named(ws, &rest)?),
        "ship" => forward::exec(ws, "ship", &named(ws, &rest)?),
        "live" => forward::exec(ws, "live", &named(ws, &rest)?),
        // `build` alone in a workspace names Rivet Build, the app, whose id it is.
        "build" if ws.mode == Mode::Single || rest.iter().any(|a| !a.starts_with('-')) => forward::exec(ws, "release", &named(ws, &rest)?),
        "all" => forward::exec(ws, "release-all", &rest),
        "edge" if rest.first().is_some_and(|a| a == "changed") => forward::exec(ws, "edge-changed", &[]),
        "edge" => forward::exec(ws, "edge", &named(ws, &rest)?),
        "edge-changed" => forward::exec(ws, "edge-changed", &rest),
        _ => {
            let dry = args.iter().any(|a| a == "--dry-run" || a == "-n");
            let name = args.iter().find(|a| !a.starts_with('-')).map(String::as_str);
            if dry {
                plan(ws, ws.app(name)?)?;
                Ok(ExitCode::SUCCESS)
            } else if ws.mode == Mode::Single {
                Err("rivet-build release: add --dry-run to see the plan (releasing a project on its own is coming: docs/cli.md)".into())
            } else {
                forward::exec(ws, "release", &named(ws, args)?)
            }
        }
    }
}

/// The arguments with the app's name first: the one named, else the one whose folder this is run
/// in. The scripts take a missing name as Rivet Files, which rivet-build never does.
fn named(ws: &Workspace, args: &[String]) -> Result<Vec<String>> {
    if args.first().is_some_and(|a| a == "all" || ws.is_app(a)) {
        return Ok(args.to_vec());
    }
    let p = ws.app(None)?;
    Ok(std::iter::once(p.meta.id.clone()).chain(args.iter().cloned()).collect())
}

fn git(dir: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git").arg("-C").arg(dir).args(args).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// The release notes' fragments: changes/*.md.
fn fragments(p: &Project) -> usize {
    std::fs::read_dir(p.dir.join("changes")).map(|d| d.flatten().filter(|e| e.path().extension().is_some_and(|x| x == "md")).count()).unwrap_or(0)
}

/// What releasing the app would do from where it is now. Changes nothing.
pub fn plan(ws: &Workspace, p: &Project) -> Result<()> {
    let m = &p.meta;
    let r = &m.release;
    let tag = p.tag();
    let changelog = std::fs::read_to_string(p.dir.join("CHANGELOG.md")).unwrap_or_default();
    let has_section = changelog.lines().any(|l| l.strip_prefix("## ").is_some_and(|h| h.split_whitespace().next() == Some(p.version.as_str())));
    let mut tagged = git(&ws.root, &["tag", "-l", &tag]).is_some_and(|t| !t.is_empty());
    // A version it had under the name before a rename is released too: its numbers carry on.
    let as_old = r.old_name.as_ref().map(|o| format!("{o}-v{}", p.version)).filter(|t| !tagged && git(&ws.root, &["tag", "-l", t]).is_some_and(|t| !t.is_empty()));
    tagged |= as_old.is_some();
    let last = git(&ws.root, &["describe", "--tags", "--abbrev=0", "--match", &format!("{}[0-9]*", r.tag)]);
    let pending = fragments(p);
    let unreleased = changelog.lines().any(|l| l.trim() == "## Unreleased");
    let n = |c: &str| if ws.mode == Mode::Single { format!("rivet-build release {c}") } else { format!("rivet-build release {c} {}", m.id) };

    println!("{} {} ({})", m.name, p.version, p.rel);
    let channel = match r.channel {
        Channel::Stable => "full releases",
        Channel::Alpha => "pre-releases (Alpha in Rivet Manager)",
        Channel::Unreleased => "not released yet",
    };
    println!("  Channel:        {channel}");
    println!("  Tags:           {}X.Y.Z", r.tag);
    println!("  Last release:   {}", last.as_deref().unwrap_or("none yet"));
    println!("  Downloads:      {}", p.downloads().join(", "));
    if m.kind == AppKind::Compositor {
        println!("                  built on Ubuntu 24.04 by the Release workflow; no AppImage");
    }
    if r.system {
        println!("                  installed for everyone by its own install.sh; no AppImage");
    }
    if let Some(old) = &r.old_name {
        println!("                  and {old}-{}-{}-linux.tar.gz under its old name", p.version, std::env::consts::ARCH);
    }
    if ws.mode == Mode::Workspace
        && let Some(f) = p.freebsd_download_at(&p.version)
    {
        println!("                  and {f} (alpha), built in a FreeBSD VM after the draft is made");
    }
    println!();
    if r.channel == Channel::Unreleased {
        println!("{} isn't released yet (channel = \"unreleased\" in its Cargo.toml).", m.name);
        return Ok(());
    }
    if r.held {
        println!("{} is held back from release (held = true in its [package.metadata.rivet.release]).", m.name);
        println!("Releasing it takes removing held there and HOLD=1 in utilities/lib/apps.sh.");
        return Ok(());
    }

    let mut steps: Vec<String> = Vec::new();
    if let Some(old) = &as_old {
        println!("{} was released as {old}: the next release starts with a bump.", p.version);
    } else if tagged {
        println!("{tag} is already tagged: the next release starts with a bump.");
    } else if has_section {
        println!("{} is bumped (CHANGELOG.md has its section) and not tagged yet.", p.version);
    }
    if tagged || !has_section {
        let notes = if pending > 0 || unreleased { format!("{pending} {} in changes/{}", if pending == 1 { "note" } else { "notes" }, if unreleased { " and \"## Unreleased\"" } else { "" }) } else { "no notes yet".into() };
        steps.push(format!("{}  [patch|minor|major]\n     Sets the version in Cargo.toml, turns {notes} into its CHANGELOG.md section and commits. Merge it in a pull request.", n("bump")));
    }
    let next = if tagged { "NEXT" } else { p.version.as_str() };
    let next_downloads = p.downloads_at(next).join(" and ");
    if ws.mode == Mode::Workspace {
        let repo = ws.config.as_ref().map(|c| c.workspace.repo.as_str()).unwrap_or("");
        steps.push(format!("{}\n     On main: tags {}{next} and pushes it. GitHub's Release workflow builds {next_downloads} and makes a draft release on {repo}.", n("ship"), r.tag));
        let publish = match r.channel {
            Channel::Stable if r.tag == "v" => "the repository's latest release",
            Channel::Stable => "a full release, not the latest",
            _ => "a pre-release",
        };
        steps.push(format!("{}\n     Publishes the draft as {publish}.", n("live")));
    } else {
        steps.push(format!("Tag {}{next} and push it, then make the GitHub release with {next_downloads}.\n     (rivet-build release does this for a project on its own in a later version; docs/cli.md.)", r.tag));
    }
    println!("\nSteps:");
    for (i, s) in steps.iter().enumerate() {
        println!("  {}. {s}", i + 1);
    }
    targets(ws, Some(p));

    if ws.mode == Mode::Workspace {
        println!("\nNotes:");
        match forward::output(ws, "changes", std::slice::from_ref(&m.id)) {
            Ok(text) => {
                for l in text.lines().skip_while(|l| l.trim().is_empty() || l.ends_with("next release:")) {
                    println!("  {l}");
                }
            }
            Err(e) => println!("  (couldn't read them: {e})"),
        }
    }
    println!("\nDry run: nothing was changed.");
    Ok(())
}

/// What runs after an app's release (or every app's), from rivet.toml.
pub fn targets(ws: &Workspace, p: Option<&Project>) {
    let all = ws.config.as_ref().map(|c| c.target.as_slice()).unwrap_or(&[]);
    let list: Vec<_> = all.iter().filter(|t| p.is_none_or(|p| t.applies(p))).collect();
    if list.is_empty() {
        match p {
            Some(_) => println!("\nNothing runs after the GitHub release: the release ends there."),
            None => println!("No release targets: a release ends at its GitHub release."),
        }
        return;
    }
    match p {
        Some(_) => println!("\nThen, from rivet.toml:"),
        None => println!("After an app's GitHub release (rivet.toml):"),
    }
    for t in list {
        let when = match t.after {
            After::Publish => "once published",
            After::Nightly => "every night",
        };
        let only = match p {
            None if !t.apps.is_empty() => format!(" (only {})", t.apps.join(", ")),
            None if !t.except.is_empty() => format!(" (not {})", t.except.join(", ")),
            _ => String::new(),
        };
        println!("  {:<10} {when}: {}{only}\n  {:<10} by {}", t.name, t.what, "", t.by);
    }
}
