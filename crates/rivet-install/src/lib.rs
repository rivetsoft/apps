//! Installing, updating and removing the Rivet apps from their GitHub releases, with no
//! interface. Rivet Manager (a window and a tray icon) and rivet-tui (a terminal) are two faces on
//! this one engine, so they read the same releases, keep the same cache and take the same lock:
//!
//! - `catalog`: the apps by name, and which release of each a channel offers.
//! - `feed`: the catalog, fetched and kept in the cache folder, with its icons.
//! - `channel`: Stable, Alpha and Edge, for every app or as a per-app channel.
//! - `releases`: the list from GitHub, kept in the cache folder.
//! - `local`: what is installed here, and taking an app away.
//! - `pin`: apps kept at the version they have, whose updates are left out.
//! - `install`: download, check, unpack and install a release, with the lock that keeps two
//!   programs off one app.
//! - `state`: each app with what is installed and what its channel offers.
//! - `build`: building from source instead, at a release's tag, and which apps are.
//! - `session`: a compositor's entry on the login screen, the one step that asks for root.
//! - `doctor`: what the installed apps do without here, and the command that installs it.
//! - `apps`: what rivet-tui and the tools for AI assistants do with an app.
//! - `report`: the doctor's report as text or JSON.
//! - `tools`: the tools for AI assistants, served by rivet-tui and Rivet Manager.
//! - `system`: the system's own updates (pacman, PackageKit, pkg and Flatpak), where they're
//!   Rivet Manager's job or the person turned them on.
//!
//! - `paths`: its folders, `~/.config/rivet-manager` and `~/.cache/rivet-manager`, moved from
//!   Rivet Welcome's once, so a computer that already has Rivet Welcome is read as it is.

rivet_i18n::catalog!("rivet-install");

pub mod apps;
pub mod build;
pub mod catalog;
pub mod channel;
pub mod doctor;
pub mod feed;
mod index;
pub mod install;
pub mod local;
pub mod paths;
pub mod pin;
pub mod plugins;
/// Plugins for the apps, which [plugins] works through.
pub use rivet_ext;
pub mod releases;
pub mod report;
pub mod session;
pub mod signed;
pub mod state;
pub mod system;
pub mod tools;
pub mod tray;

use std::sync::OnceLock;

/// The program using the engine: named in what it says, and told apart from the other one.
#[derive(Clone, Debug)]
pub struct Host {
    /// How people know it: "Rivet Manager", "rivet-tui".
    pub title: &'static str,
    /// Its version, which it reports for itself when it isn't installed.
    pub version: &'static str,
    /// Its id in the catalog ("manager", "rivet-tui"): that entry is this program, running.
    pub app: &'static str,
}

static HOST: OnceLock<Host> = OnceLock::new();

/// Say which program this is, once, before anything else.
pub fn set_host(h: Host) {
    let _ = HOST.set(h);
}

pub fn host() -> &'static Host {
    HOST.get_or_init(|| Host { title: "Rivet Manager", version: env!("CARGO_PKG_VERSION"), app: "manager" })
}

/// Names in a list as the language writes them: "a, b and c".
pub(crate) fn and_list(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => rivet_i18n::t!("list-and", rest = rest.join(", "), last = last.as_str()),
    }
}

/// What it calls itself to GitHub: "rivet-manager/0.5.0".
pub fn agent() -> String {
    format!("{}/{}", host().title.to_lowercase().replace(' ', "-"), host().version)
}

/// For a test that needs the environment changed: the folders XDG names, or what a check run
/// pretends is missing. The environment is one for the whole process and tests run side by
/// side, so changing it here would move the folders under another test (a lock looked for in
/// another cache folder, apps#319's run). The test runs itself again as a program of its own
/// with the environment it wants.
///
/// False in the test as cargo started it, once the copy has run and passed; true in the copy,
/// which then does the test's work.
#[cfg(test)]
pub(crate) fn in_its_own_process(test: &str, env: &[(&str, &std::ffi::OsStr)]) -> bool {
    const MARK: &str = "RIVET_INSTALL_TEST_ALONE";
    if std::env::var(MARK).is_ok_and(|t| t == test) {
        return true;
    }
    let out = std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact", test, "--nocapture", "--test-threads=1"]).envs(env.iter().copied()).env(MARK, test).output().unwrap();
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success() && said.contains("1 passed"), "{test} on its own:\n{said}");
    false
}

#[cfg(test)]
mod i18n_tests {
    #[test]
    fn every_message_is_translated() {
        assert_eq!(crate::I18N.problems(), Vec::<String>::new());
    }
}
