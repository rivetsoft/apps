//! What rivet-tui (its commands, its full-screen list and its MCP server) and Rivet Manager's tools
//! for AI assistants do with an app: find it, install it, update it, remove it, keep it at a
//! version and move it to another channel. What is said names the program it's said by ([crate::host]).

use crate::build;
use crate::catalog::{self, Entry, Kind};
use crate::channel::{self, Channel};
use crate::install::{self, Stage};
use crate::local::{self, Source};
use crate::pin;
use crate::releases::{self, Release, Version};
use crate::state::{self, Row};
use serde_json::{Value, json};

/// Rivet Manager is the one asking, so nothing said names a rivet-tui command.
fn in_manager() -> bool {
    crate::host().app == "manager"
}

/// What Rivet Manager lists: the apps, with Rivet Shell and Softcore only where it installed them
/// itself, to update or remove. The desktop comes from its packages, Rivet Mixtape or rivet-tui.
pub fn manager_lists(r: &Row) -> bool {
    !matches!(r.entry.kind, Kind::Shell | Kind::Compositor) || r.installed.as_ref().is_some_and(|i| i.ours)
}

/// The releases, and every app with what's installed and what's offered.
pub struct World {
    pub releases: Vec<Release>,
    pub rows: Vec<Row>,
    /// Why GitHub couldn't be asked, when the list is the cached one.
    pub offline: Option<String>,
}

/// The list from GitHub, or the last one kept when GitHub can't be reached.
pub fn releases_now() -> (Vec<Release>, Option<String>) {
    match releases::check() {
        Ok(l) => (l, None),
        Err(e) => (releases::load_cached().map(|(l, _)| l).unwrap_or_default(), Some(e)),
    }
}

impl World {
    pub fn load(held: bool) -> World {
        let (releases, offline) = releases_now();
        World::from(releases, offline, held)
    }

    /// From the cached list only, without asking GitHub.
    pub fn cached(held: bool) -> World {
        let releases = releases::load_cached().map(|(l, _)| l).unwrap_or_default();
        World::from(releases, None, held)
    }

    pub fn from(releases: Vec<Release>, offline: Option<String>, held: bool) -> World {
        let mut rows = if held { state::rows_held(&releases, channel::default()) } else { state::rows(&releases, channel::default()) };
        if in_manager() {
            rows.retain(manager_lists);
        }
        World { releases, rows, offline }
    }

    /// The app by any of its names: files, rivet-files, "Rivet Files".
    pub fn find(&self, name: &str, held: bool) -> Result<&Row, String> {
        find(&self.rows, name, held)
    }

    /// What each channel offers this app.
    pub fn offered(&self, e: &Entry) -> [Option<Version>; 3] {
        Channel::ALL.map(|c| catalog::latest(e, &self.releases, c).map(|(_, v)| v))
    }
}

pub fn find<'a>(rows: &'a [Row], name: &str, held: bool) -> Result<&'a Row, String> {
    let n = name.trim().to_lowercase();
    if let Some(r) = rows.iter().find(|r| matches(&r.entry, &n)) {
        return Ok(r);
    }
    // Named, but installed for everyone by its own installer: say how.
    if let Some(e) = catalog::known().into_iter().find(|e| e.system && matches(e, &n)) {
        return Err(format!("{} is installed for everyone, not by {}: download {}-VERSION-{}-linux.tar.gz from its release (https://github.com/rivetsoft/apps/releases) and run ./install.sh in it", e.title, crate::host().title, e.dist, std::env::consts::ARCH));
    }
    if in_manager() {
        return Err(match catalog::known().into_iter().find(|e| matches(e, &n)) {
            Some(e) if matches!(e.kind, Kind::Shell | Kind::Compositor) => format!("{} isn't installed by Rivet Manager: it comes with the Rivetsoft desktop's packages, Rivet Mixtape or rivet-tui", e.title),
            Some(e) if e.held => format!("{} isn't released yet, so Rivet Manager can't install it", e.title),
            _ => format!("There's no app called {name}. list_apps has every app."),
        });
    }
    // Named, but held back: say so rather than "no app called".
    if !held && let Some(e) = catalog::known().into_iter().find(|e| e.held && matches(e, &n)) {
        if e.edge_while_held {
            return Err(format!("{} is held back from release, and only its edge builds go out: rivet-tui channel {} edge --held gives it the edge channel", e.title, e.id));
        }
        return Err(format!("{} is held back from release; include the held apps to use it (--held, or held: true)", e.title));
    }
    Err(format!("no app called {name} (see rivet-tui list)"))
}

fn matches(e: &Entry, n: &str) -> bool {
    e.named(n)
}

/// The group an app is listed under.
pub fn category(e: &Entry) -> &'static str {
    if e.utility {
        return "Utilities";
    }
    match e.id.as_str() {
        "shell" | "softcore" | "greeter" => "Desktop",
        "files" | "vice" | "longshot" | "reader" => "Files and documents",
        "edit" | "terminal" | "notes" => "Writing and code",
        "cinema" | "snip" | "color" => "Pictures and media",
        "ftp" | "calendar" => "Internet and time",
        "manager" | "tui" => "System",
        _ => "New",
    }
}

pub const CATEGORIES: [&str; 8] = ["Desktop", "Files and documents", "Writing and code", "Pictures and media", "Internet and time", "System", "Utilities", "New"];

/// The rows in list order: by category, then as the catalog has them.
pub fn ordered(rows: &[Row]) -> Vec<&Row> {
    let mut out: Vec<&Row> = rows.iter().collect();
    out.sort_by_key(|r| CATEGORIES.iter().position(|c| *c == category(&r.entry)));
    out
}

/// What happened when an app was asked to be installed or updated.
#[derive(Debug, PartialEq)]
pub enum Done {
    Installed(Version),
    Already(Version),
    /// Kept at this version, with an update left waiting.
    Kept(Version),
}

/// Stops the builds that installing and updating start, when rivet-tui is told to stop.
pub fn stop() -> build::Cancel {
    static STOP: std::sync::OnceLock<build::Cancel> = std::sync::OnceLock::new();
    STOP.get_or_init(Default::default).clone()
}

/// Install the app from its channel, or update it, as Rivet Manager's Install does. A copy
/// newer than the channel's (a build from source) is left as it is.
pub fn install(r: &Row, set: &dyn Fn(Stage)) -> Result<Done, String> {
    if let Some(i) = &r.installed
        && !i.ours
        && r.install_copy().is_none()
    {
        return Err(format!("not installed here: {}", i.left_alone()));
    }
    if let Some(v) = &r.entry.needs_client {
        if in_manager() {
            return Err(format!("{} needs Rivet Manager {v} or newer to install it: update Rivet Manager first", r.entry.title));
        }
        return Err(format!("{} needs rivet-tui {v} or newer to install it: update rivet-tui first (rivet-tui update rivet-tui)", r.entry.title));
    }
    let Some((rel, _)) = r.update().or(r.latest.as_ref()) else {
        if !catalog::builds_here() && in_manager() {
            return Err(format!("{} has no download for this system", r.entry.title));
        }
        if !catalog::builds_here() {
            return Err(format!("{} has no download for this system: build it from source with rivet-tui build {}", r.entry.title, r.entry.id));
        }
        return Err(format!("{} has nothing released on the {} channel yet", r.entry.title, r.channel.name()));
    };
    let have = r.installed.as_ref().and_then(|i| i.version.as_ref());
    if let (Some(p), Some(_)) = (&r.pinned, r.available())
        && r.install_copy().is_none()
    {
        return Ok(Done::Kept(have.unwrap_or(p).clone()));
    }
    if r.install_copy().is_none()
        && r.update().is_none()
        && let Some(h) = have
    {
        // The same version, or a newer one from a build: nothing to do, except a compositor's
        // place on the login screen when it's still missing (installing again tries again).
        install::list_on_login(&r.entry, set)?;
        return Ok(Done::Already(h.clone()));
    }
    let v = build::or_download(&r.entry, rel, have, set, &stop())?;
    install::list_on_login(&r.entry, set)?;
    Ok(Done::Installed(v))
}

/// The release of this app with version `v`, from any channel.
fn release_of<'a>(w: &'a World, e: &Entry, v: &Version) -> Result<&'a Release, String> {
    w.releases.iter().find(|r| catalog::release_version(e, r).as_ref() == Some(v) && catalog::archive(e, r).is_some()).ok_or_else(|| format!("{} {v} isn't in the releases ({} shows what each channel offers)", e.title, if in_manager() { "app_status" } else { "rivet-tui list" }))
}

/// Install this exact version, older or newer than what's there. A kept app stays where it is
/// unless it's this version it's kept at.
pub fn install_version(w: &World, r: &Row, v: &str, set: &dyn Fn(Stage)) -> Result<Done, String> {
    let v = Version::parse(v).ok_or_else(|| format!("{v} isn't a version number, such as 0.6.0"))?;
    if let Some(i) = &r.installed
        && !i.ours
    {
        return Err(format!("not installed here: {}", i.left_alone()));
    }
    if let Some(p) = r.pinned.as_ref().filter(|p| **p != v) {
        return Err(format!("it's kept at {p}; rivet-tui pin {} {v} moves it to {v}, or rivet-tui unpin {} lets it update", r.entry.id, r.entry.id));
    }
    if let Some(h) = r.installed.as_ref().and_then(|i| i.version.as_ref())
        && *h == v
    {
        return Ok(Done::Already(h.clone()));
    }
    let rel = release_of(w, &r.entry, &v)?;
    let have = r.installed.as_ref().and_then(|i| i.version.as_ref());
    let got = build::or_download(&r.entry, rel, have, set, &stop())?;
    install::list_on_login(&r.entry, set)?;
    Ok(Done::Installed(got))
}

/// Keep the app at a version: the one installed, or `version`, installed first when it isn't
/// the one here. Its updates are still listed, and never installed until it's let go.
pub fn pin_app(w: &World, r: &Row, version: Option<&str>, set: &dyn Fn(Stage)) -> Result<Version, String> {
    if let Some(i) = &r.installed
        && !i.ours
    {
        return Err(format!("not kept here: {}", i.left_alone()));
    }
    let have = r.installed.as_ref().and_then(|i| i.version.clone());
    let v = match (version, have) {
        (None, Some(h)) => h,
        (None, None) if r.installed.is_some() => {
            return Err(format!("{} doesn't say which version it is, so it can't be kept at one", r.entry.title));
        }
        (None, None) if in_manager() => return Err(format!("{} isn't installed; give a version to install and keep", r.entry.title)),
        (None, None) => {
            return Err(format!("{} isn't installed; rivet-tui pin {} VERSION installs that version and keeps it", r.entry.title, r.entry.id));
        }
        (Some(s), have) => {
            let v = Version::parse(s).ok_or_else(|| format!("{s} isn't a version number, such as 0.6.0"))?;
            if have.as_ref() != Some(&v) {
                let rel = release_of(w, &r.entry, &v)?;
                let have = r.installed.as_ref().and_then(|i| i.version.as_ref());
                // Kept at another version, it's kept at this one first: an install over an app
                // kept elsewhere is turned away. It goes back to the old one if this fails.
                let before = r.pinned.as_ref().filter(|p| **p != v);
                if before.is_some() {
                    pin::set(&r.entry.id, Some(&v))?;
                }
                if let Err(e) = build::or_download(&r.entry, rel, have, set, &stop()) {
                    if before.is_some() {
                        let _ = pin::set(&r.entry.id, before);
                    }
                    return Err(e);
                }
                install::list_on_login(&r.entry, set)?;
            }
            v
        }
    };
    pin::set(&r.entry.id, Some(&v))?;
    Ok(v)
}

/// Let a kept app update again.
pub fn unpin_app(r: &Row) -> Result<(), String> {
    if r.pinned.is_none() {
        return Err(format!("{} isn't kept at a version", r.entry.title));
    }
    pin::set(&r.entry.id, None)
}

/// Take the app away: its program, launcher entries and icons. Settings and documents stay.
pub fn remove(r: &Row) -> Result<(), String> {
    match &r.installed {
        Some(i) if i.ours => local::remove(&r.entry),
        // Removed already, but the login screen still lists it: removing again takes it off.
        None if r.session.is_some_and(|s| s.ours()) => local::remove(&r.entry),
        Some(i) => Err(format!("not removed: {}", i.left_alone())),
        None => Err(format!("{} isn't installed", r.entry.title)),
    }
}

/// Give the app a per-app channel; "default" lets it follow Rivet Manager's again.
pub fn set_channel(r: &Row, name: &str) -> Result<Option<Channel>, String> {
    let c = match name.trim().to_lowercase().as_str() {
        "default" | "follow" | "manager" | "welcome" => None,
        other => Some(Channel::parse(other).ok_or_else(|| format!("{name} isn't a channel: use stable, alpha, edge or default"))?),
    };
    channel::set_own(&r.entry.id, c)?;
    Ok(c)
}

pub fn kind(k: Kind) -> &'static str {
    match k {
        Kind::App => "app",
        Kind::Shell => "shell",
        Kind::Manager => "manager",
        Kind::Command => "command",
        Kind::Compositor => "compositor",
    }
}

pub fn source(s: Source) -> &'static str {
    match s {
        Source::Flatpak => "flatpak",
        Source::Package => "package",
        Source::Elsewhere => "elsewhere",
    }
}

/// One app as JSON (`list --json`, the MCP server).
pub fn row_json(w: &World, r: &Row) -> Value {
    let [stable, alpha, edge] = w.offered(&r.entry).map(|v| v.map(|v| v.to_string()));
    let installed = r.installed.as_ref().map(|i| {
        json!({
            "version": i.version.as_ref().map(|v| v.to_string()),
            "path": i.path.display().to_string(),
            "managed": i.ours,
            "source": if i.ours { "rivet" } else { source(i.source()) },
        })
    });
    // The system's own package of it, which updates it on Stable (crate::state::Row::package_covers).
    let package = r.packaged.as_ref().map(|p| {
        json!({
            "name": p.owner.package,
            "manager": p.owner.tool,
            "version": p.version.as_ref().map(|v| v.to_string()),
            "path": p.path.display().to_string(),
            "updates_it": r.package_covers(),
        })
    });
    json!({
        "id": r.entry.id,
        "title": r.entry.title,
        "program": r.entry.bin,
        "kind": kind(r.entry.kind),
        "category": category(&r.entry),
        "description": blurb(&r.entry),
        "held": r.entry.held,
        "installed": installed,
        "package": package,
        "channel": r.channel.name(),
        "own_channel": r.own_channel,
        "offered": { "stable": stable, "alpha": alpha, "edge": edge },
        "update": r.update().map(|(_, v)| v.to_string()),
        "needs": r.needs_client(),
        "interrupted": r.interrupted.as_ref().map(|v| v.to_string()),
        "pinned": r.pinned.as_ref().map(|v| v.to_string()),
        "update_waiting": r.pinned.as_ref().and(r.available()).map(|(_, v)| v.to_string()),
        "withdrawn": r.withdrawn().is_some(),
        "login_screen": r.session.map(|s| match s {
            crate::session::Status::Listed => "listed",
            crate::session::Status::Other => "listed by another install",
            crate::session::Status::Changed => "needs updating",
            crate::session::Status::Missing => "not listed",
            crate::session::Status::Bypassed => "starts another copy",
        }),
    })
}

/// "0.7.0", "edge 2222222", or "-".
pub fn short(v: Option<&Version>) -> String {
    v.map(Version::short).unwrap_or_else(|| "-".into())
}

/// What the app is: its short summary, the same everywhere (rivet-build copy).
pub fn blurb(e: &Entry) -> &str {
    &e.blurb
}

/// What to say when there's nothing to install, naming the apps kept at a version with an update waiting.
pub fn up_to_date(rows: &[Row]) -> String {
    let kept: Vec<&Row> = rows.iter().filter(|r| r.pinned.is_some() && r.available().is_some()).collect();
    let behind: Vec<String> = rows
        .iter()
        .filter_map(|r| {
            let (_, v) = r.newer_elsewhere()?;
            let i = r.installed.as_ref()?;
            Some(format!(" {} {} is out: {}.", r.entry.title, v.short(), i.left_alone()))
        })
        .collect();
    let said = match kept.as_slice() {
        [_, ..] if in_manager() => format!("Nothing to install. Kept at their versions: {} (pin_app with unpin: true lets one update).", kept.iter().map(|r| r.entry.title.as_str()).collect::<Vec<_>>().join(", ")),
        [] if !behind.is_empty() => "Nothing to install.".into(),
        [] => "Every app is up to date.".into(),
        [r] => format!("Nothing to install: {} is kept at its version (rivet-tui unpin {} lets it update).", r.entry.title, r.entry.id),
        _ => format!("Nothing to install: {} are kept at their versions (rivet-tui unpin APP lets one update).", kept.iter().map(|r| r.entry.title.as_str()).collect::<Vec<_>>().join(", ")),
    };
    said + &behind.concat()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_app_for_everyone_says_how_to_install_it() {
        for held in [false, true] {
            let e = find(&[], "greeter", held).unwrap_err();
            assert!(e.starts_with("Rivet Greeter is installed for everyone") && e.contains("./install.sh"), "{e}");
        }
    }
}
