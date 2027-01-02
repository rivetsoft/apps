//! Commands not written in Rust yet: run by the workspace's scripts (utilities/rivet-dev in
//! Rivet's repository), with the same arguments, so they behave exactly as before.

use std::os::unix::process::CommandExt;
use std::process::{Command, ExitCode};

use crate::Result;
use crate::project::{Mode, Workspace};

/// Every command rivet-dev has, with what it does, as `rivet-build help` lists them.
pub const COMMANDS: &[(&str, &str)] = &[
    ("apps", "Each app's version, last release tag and changes since"),
    ("changes", "What the app's next release notes say"),
    ("bump", "Set the app's next version and turn its notes into the changelog"),
    ("ship", "Tag the bumped version on main and push it; GitHub makes a draft release"),
    ("live", "Publish the drafts and rebuild the website"),
    ("release-all", "Every app one at a time: bump and release, asking first"),
    ("prune-releases", "Remove old releases' downloads; tags and notes stay"),
    ("yank", "Mark a release don't-use and hold that version in the catalog"),
    ("push", "Send the branch you're on to GitHub"),
    ("publish", "push, by its old name"),
    ("aur-bump", "Update Rivet Files' AUR PKGBUILDs for a published release"),
    ("arch-pkgbuild", "Point packaging/arch's PKGBUILDs at the last release tags"),
    ("arch-repo", "Build those PKGBUILDs into the rivet pacman repository in dist/arch"),
    ("fedora-spec", "Point packaging/fedora's specs at the last release tags"),
    ("fedora-srpm", "The source RPM for one spec, with its crates vendored for COPR"),
    ("fedora-check", "rivetsoft-desktop's spec requires every released app"),
    ("deb-source", "Point packaging/debian's folders at the last release tags"),
    ("deb-check", "rivetsoft-desktop's Debian package depends on every released app"),
    ("obs-source", "Everything OBS builds one package from, with its crates vendored"),
    ("edge", "An edge build of this commit in dist/edge (--publish: to the Edge channel)"),
    ("edge-changed", "The apps changed since their last edge build"),
    ("appimage", "The app's AppImage in dist/ (rivet-build bundle)"),
    ("portable", "Rivet Files' release program, linked for glibc 2.31"),
    ("portable-bin", "Where that program is"),
    ("check-glibc", "Fail if a program needs a glibc newer than --max"),
    ("pdfium", "Download the pinned PDFium where Rivet Reader finds it"),
    ("install", "Install the app for this user"),
    ("link", "A command that always runs this folder's build"),
    ("new", "A new app in apps/, from the shared crates"),
    ("app-shot", "Draw the app with its sample data into a picture (rivet-build shot)"),
    ("check-app", "What in an app drifts from the shared crates and Rivet's words (rivet-build check)"),
    ("copy", "copy sync: write every summary, lead and listing from the apps' copy blocks"),
    ("check-copy", "Where the public words drift from their copy blocks, or break a rule"),
    ("screenshots", "Rivet Files' README pictures"),
    ("readme-screenshots", "The pictures at the top of the main README"),
    ("notes-screenshots", "Rivet Notes' pictures"),
    ("shell-screenshots", "Rivet Shell's picture over a wallpaper"),
    ("ftp-screenshots", "Rivet FTP's pictures"),
    ("edit-screenshots", "Rivet Edit's pictures"),
    ("doc-pictures", "The anatomy pictures and the component gallery in docs/"),
    ("app-screenshots", "Snip, Vice, Calendar, Color, Long Shot, Fetch, Reader, Mail, Bookmarks and Recap's pictures"),
    ("cinema-screenshots", "Rivet Cinema's pictures"),
    ("softcore-screenshots", "Softcore's title bars picture"),
    ("bench", "The 100,000-file benchmark"),
    ("edit-bench", "How long Rivet Edit's frames take on a 100,000-line file"),
    ("qa", "Open every dialog in Rivet Files looking for crashes"),
    ("access-check", "Fail on a control in an app's main screens a screen reader can't name"),
    ("atspi-e2e", "Apps read through a real AT-SPI bus in a headless Softcore"),
    ("welcome-e2e", "Rivet Manager end to end against a stand-in GitHub"),
    ("rivet-tui-e2e", "rivet-tui end to end against the same stand-in GitHub"),
];

/// Is this a command the scripts run?
pub fn known(cmd: &str) -> bool {
    COMMANDS.iter().any(|(c, _)| *c == cmd)
}

/// The script commands go to, or why there's none.
fn script(ws: &Workspace, cmd: &str) -> Result<std::path::PathBuf> {
    if ws.mode == Mode::Single {
        return Err(format!("rivet {cmd} works in a Rivet workspace for now, and this is a project on its own (docs/cli.md, \"Outside Rivet's repository\")"));
    }
    ws.utilities().ok_or_else(|| format!("rivet {cmd}: rivet.toml names no utilities to run it"))
}

/// Run the command through the scripts in place of this program, as if they were run directly.
pub fn exec(ws: &Workspace, cmd: &str, args: &[String]) -> Result<ExitCode> {
    let script = script(ws, cmd)?;
    let err = Command::new("sh").arg(&script).arg(cmd).args(args).exec();
    Err(format!("couldn't run {}: {err}", script.display()))
}

/// The same, then come back here: for a command that runs more than one.
pub fn run(ws: &Workspace, cmd: &str, args: &[String]) -> Result<()> {
    let script = script(ws, cmd)?;
    let status = Command::new("sh").arg(&script).arg(cmd).args(args).status().map_err(|e| format!("couldn't run {}: {e}", script.display()))?;
    if status.success() { Ok(()) } else { Err(format!("{cmd} {} failed", args.join(" "))) }
}

/// What a command prints on standard output, whether it succeeds or not: for a command that
/// reports what it found as it fails (check-app --json).
pub fn output_any(ws: &Workspace, cmd: &str, args: &[String]) -> Result<String> {
    let script = script(ws, cmd)?;
    let out = Command::new("sh").arg(&script).arg(cmd).args(args).stderr(std::process::Stdio::inherit()).output().map_err(|e| format!("couldn't run {}: {e}", script.display()))?;
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// What a command prints, for showing inside another's.
pub fn output(ws: &Workspace, cmd: &str, args: &[String]) -> Result<String> {
    let script = script(ws, cmd)?;
    let out = Command::new("sh").arg(&script).arg(cmd).args(args).output().map_err(|e| format!("couldn't run {}: {e}", script.display()))?;
    if out.status.success() { Ok(String::from_utf8_lossy(&out.stdout).into_owned()) } else { Err(String::from_utf8_lossy(&out.stderr).trim().to_string()) }
}
