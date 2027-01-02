//! Plugins from other people: the list anyone can add theirs to (`shell/registry.json` in
//! rivetsoft/plugins, which the website shows too), and putting one in the person's plugins
//! folder or taking it out again. The list, its revocations and installing are `rivet-ext`'s
//! (`rivet_ext::store`), shared with Rivet Manager, rivet-tui and the apps; what's here is the
//! shell's own: its list, its folder and its check of what it installs. Everything here
//! downloads or touches the disk, so it's called from a thread or the command line, never from
//! a frame.
//!
//! Installing never turns a plugin on: that stays the person's choice in Settings. The official
//! plugins are in the list too (their source in rivetsoft/plugins' `shell/plugins`), all but
//! Disk Space, which comes with the shell. A listing can name the app it needs.

use rivet_i18n::t;
use std::path::{Path, PathBuf};

use rivet_ext::store::{self, Store};
pub use rivet_ext::store::{Listing, Release, Revocation};

use crate::plugins::{MOVED, Manifest, found, user_dir};

/// The shell's list: `RIVET_SHELL_REGISTRY=FILE-or-URL` reads another (checks, and trying a
/// listing before proposing it); its revocations are `revoked.json` beside it.
fn shell_store() -> Store {
    Store {
        name: "shell",
        index: store::INDEX.into(),
        list: "https://raw.githubusercontent.com/rivetsoft/plugins/main/shell/registry.json".into(),
        env: "RIVET_SHELL_REGISTRY",
        dir: user_dir(),
        kept: rivet_xdg::places::state_home().join("rivet-shell/revoked.json"),
        official_home: "https://github.com/rivetsoft/plugins/tree/main/shell/plugins/".into(),
        covers: rivet_xdg::places::cache_home().join("rivet-shell/plugin-covers"),
        for_whom: Some("Rivet Shell".into()),
        agent: concat!("rivet-shell/", env!("CARGO_PKG_VERSION")).into(),
    }
}

/// A listing's cover as a file on this computer, read and kept (see [Store::cover]).
pub fn cover(l: &Listing) -> Option<std::path::PathBuf> {
    shell_store().cover(l)
}

/// The revocations last read (none when they never have been).
pub fn revoked() -> Vec<Revocation> {
    shell_store().revoked()
}

/// Why an installed plugin is turned off for good, if it is: only one the person installed, and
/// only the version taken back.
pub fn revoked_why<'a>(m: &Manifest, list: &'a [Revocation]) -> Option<&'a str> {
    if m.official {
        return None;
    }
    shell_store().revoked_why(&m.id, &m.version, &m.dir, list)
}

/// Read the revocations beside the list and keep them. None when they can't be read just now
/// (then the ones kept before still count).
pub fn check_revoked() -> Option<Vec<Revocation>> {
    shell_store().check_revoked()
}

/// The list, from the network (or the file or address in `RIVET_SHELL_REGISTRY`), each listing
/// with the release this shell would install. The revocations beside it are read too.
pub fn fetch() -> Result<Vec<Listing>, String> {
    shell_store().fetch(&[("shell", env!("CARGO_PKG_VERSION"))])
}

/// Where the moved plugins already installed from the list are noted (one id a line), so the
/// list is read for them only until each is.
fn moved_path() -> PathBuf {
    rivet_xdg::places::state_home().join("rivet-shell/moved-plugins")
}

fn moved_done() -> Vec<String> {
    std::fs::read_to_string(moved_path()).unwrap_or_default().lines().map(str::trim).filter(|l| store::valid_id(l)).map(String::from).collect()
}

/// The official plugins that moved to the list, turned on, whose release from the list isn't
/// installed yet.
pub fn moved_pending(on: &[String]) -> Vec<String> {
    let done = moved_done();
    MOVED.iter().filter(|id| on.iter().any(|p| p == *id) && !done.iter().any(|d| d == *id)).map(|id| id.to_string()).collect()
}

/// Install the list's release of each moved plugin that's turned on, once, in place of the copy an
/// older shell left (or where there's none). True when one was installed;
/// an error when the list can't be read or an install failed, to try again later. A plugin the
/// list doesn't have yet waits too.
pub fn settle_moved(on: &[String]) -> Result<bool, String> {
    let pending = moved_pending(on);
    if pending.is_empty() {
        return Ok(false);
    }
    let list = fetch()?;
    let have = found();
    let mut done = moved_done();
    let (mut changed, mut failed) = (false, None);
    for id in &pending {
        let Some(l) = list.iter().find(|l| &l.id == id && l.official) else { continue };
        match have.iter().find(|m| &m.id == id) {
            // One the system put there (a package): left as it is. A copy in the person's folder is
            // replaced even at the same version: an older shell's copy isn't the pinned release.
            Some(m) if !removable(m) => done.push(id.clone()),
            _ => match install(l) {
                Ok(_) => {
                    done.push(id.clone());
                    changed = true;
                }
                Err(e) => failed = Some(format!("{}: {e}", l.name)),
            },
        }
    }
    let path = moved_path();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(&path, done.iter().map(|d| format!("{d}\n")).collect::<String>());
    match failed {
        Some(e) => Err(e),
        None => Ok(changed),
    }
}

/// Is any plugin the person installed here? Only then is there anything to take back.
pub fn any_installed() -> bool {
    found().iter().any(removable)
}

/// Is this plugin one the person installed (in their folder), so it can be removed or updated?
pub fn removable(m: &Manifest) -> bool {
    !m.official && shell_store().removable(&m.dir)
}

/// The shell's check of a plugin before it's installed: a plugin.conf with a program to run,
/// and no plugin of the shell's own by that name, which would hide it.
fn check(id: &str, root: &Path, text: &str) -> Result<String, String> {
    let Some(m) = Manifest::parse(id, root, false, text) else {
        return Err(t!("plugin-store-its-plugin-conf-doesnt-say-which-program-to-run").into());
    };
    // One of the shell's own would hide it: the shell's folders are looked in first.
    if let Some(own) = found().into_iter().find(|o| o.id == id && !removable(o) && o.dir != root) {
        return Err(t!("plugin-store-already-here", name = own.name.as_str(), folder = own.dir.display().to_string()));
    }
    Ok(m.version)
}

/// The plugin as it is once installed in this folder.
fn installed(dir: PathBuf) -> Result<Manifest, String> {
    let id = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let text = std::fs::read_to_string(dir.join("plugin.conf")).map_err(|e| e.to_string())?;
    Manifest::parse(&id, &dir, false, &text).ok_or_else(|| t!("plugin-store-the-plugin-didnt-install").to_string())
}

/// Install a plugin from the list: the archive of the release chosen for it is downloaded and
/// must match the checksum pinned in the list, and hold the version the list names. The plugin
/// as it is once installed (off until it's turned on).
pub fn install(l: &Listing) -> Result<Manifest, String> {
    shell_store().install(l, &check).and_then(installed)
}

/// Install from an archive on this computer, a plugin's folder, or an address: for a plugin
/// that isn't in the list (nothing is checked against a checksum, since there is none).
pub fn install_from(source: &str) -> Result<Manifest, String> {
    shell_store().install_from(source, &check).and_then(installed)
}

/// Take a plugin out of the person's folder. Its settings stay in the settings file, so
/// installing it again finds them.
pub fn remove(id: &str) -> Result<(), String> {
    shell_store().remove(id)
}

/// The listing a newer version of this installed plugin is in.
pub fn update<'a>(m: &Manifest, list: &'a [Listing]) -> Option<&'a Listing> {
    if !removable(m) {
        return None;
    }
    store::update(&m.id, &m.version, list)
}

/// Sample listings, for screenshots.
pub fn sample() -> Vec<Listing> {
    let l = |id: &str, name: &str, description: &str, author: &str, version: &str| {
        let r = Release { version: version.into(), download: format!("https://example.org/{id}-{version}.tar.gz"), sha256: "0".repeat(64), ..Default::default() };
        Listing { id: id.into(), name: name.into(), description: description.into(), author: author.into(), homepage: format!("https://example.org/{id}"), version: r.version.clone(), download: r.download.clone(), sha256: r.sha256.clone(), releases: vec![r], ..Default::default() }
    };
    vec![l("weather", t!("plugin-store-weather"), t!("plugin-store-todays-forecast-on-the-panel-and-the-week-in-its"), "Sam Rivera", "1.2"), l("pomodoro", t!("plugin-store-pomodoro"), t!("plugin-store-a-work-timer-on-the-panel-that-tells-you-when-to"), "Kit Okafor", "0.4")]
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_ext::store::valid_id;

    /// The copy of the list Rivet Shell 0.6.0 and earlier read (made in rivetsoft/plugins from its
    /// pinned releases): every listing in it must be one those shells would show, and none may
    /// take the name of a plugin that comes with the shell.
    #[test]
    fn the_list_for_older_shells_is_sound() {
        let raw: serde_json::Value = serde_json::from_str(include_str!("../../../plugins/registry.json")).unwrap();
        let own = concat!(env!("CARGO_MANIFEST_DIR"), "/data/plugins");
        for l in raw["plugins"].as_array().unwrap() {
            let f = |k: &str| l[k].as_str().unwrap_or("");
            assert!(valid_id(f("id")) && !f("name").is_empty(), "{l} needs a valid id and a name");
            assert!(!Path::new(own).join(f("id")).exists(), "{} is the id of a plugin that comes with the shell", f("id"));
            assert!(f("release").starts_with("https://raw.githubusercontent.com/rivetsoft/plugins/main/shell/v1/"), "{} should point at its pinned release file", f("id"));
            assert!(!f("description").is_empty() && !f("author").is_empty() && f("homepage").starts_with("https://"), "{} needs a description, author and homepage", f("id"));
        }
    }

    #[test]
    fn the_shell_holds_to_its_own_minimum() {
        let r = |v: &str, min: &str| Release { version: v.into(), download: format!("https://x.org/w-{v}.tar.gz"), sha256: "a".repeat(64), min_version: min.into(), ..Default::default() };
        let l = Listing { id: "weather".into(), name: "Weather".into(), releases: vec![r("1.2", "99.0"), r("1.1", "")], ..Default::default() };
        assert_eq!(store::choose(&l, &[("shell", env!("CARGO_PKG_VERSION"))], &[]).map(|r| r.version.as_str()), Some("1.1"));
    }

    #[test]
    fn only_what_the_person_installed_is_revoked() {
        let list = vec![Revocation { id: "weather".into(), versions: vec!["1.0".into()], reason: "It sent your location away.".into() }];
        let mine = Manifest { id: "weather".into(), version: "1.0".into(), dir: user_dir().join("weather"), ..Default::default() };
        assert_eq!(revoked_why(&mine, &list), Some("It sent your location away."));
        assert_eq!(revoked_why(&Manifest { official: true, ..mine.clone() }, &list), None);
        assert_eq!(revoked_why(&Manifest { dir: PathBuf::from("/usr/share/rivet-shell/plugins/weather"), ..mine }, &list), None);
    }
}
