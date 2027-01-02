//! Plugins for the apps, as Rivet Manager's Plugins view and `rivet-tui plugin` see them: every
//! plugin the apps can see (installed, or come with an app) beside every plugin in the apps' list
//! (`apps/registry.json` in rivetsoft/plugins), and installing, updating, removing and turning
//! one on or off. The list, the downloads and the folders are `rivet-ext`'s ([rivet_ext::store]),
//! the same code the apps and Rivet Shell use; what's here is held by the same lock, so Manager
//! and rivet-tui never install a plugin at once. Everything here touches the disk or the network,
//! so it's called from a thread or the command line, never from a frame.

use std::path::Path;

use rivet_ext::state::{self, State};
use rivet_ext::store::{self, Listing, Revocation, Store};
use rivet_ext::{Manifest, places};

use crate::catalog;

/// The apps that take plugins, by their catalog id, which is also how a plugin.conf names them.
pub const APPS: &[&str] = &["notes", "edit", "files"];

/// One plugin: what's installed, what the list offers, or both.
#[derive(Clone, Debug, Default)]
pub struct Plugin {
    pub id: String,
    pub name: String,
    pub description: String,
    pub author: String,
    /// The apps it adds to.
    pub apps: Vec<String>,
    /// The copy the apps see, when there is one.
    pub installed: Option<Manifest>,
    /// It's in the person's plugins folder, so it can be removed or updated.
    pub removable: bool,
    /// It came with an app (Readability with Notes): neither removed nor updated here.
    pub came_with: bool,
    /// Its listing, with the release that would be installed.
    pub listing: Option<Listing>,
    pub on: bool,
    /// Why the list took the installed version back, when it did.
    pub revoked: Option<String>,
    /// What it needs that isn't here (a program), from its plugin.conf.
    pub needs: Option<String>,
}

impl Plugin {
    /// The version the list would update the installed copy to.
    pub fn update(&self) -> Option<&str> {
        let (m, l) = (self.installed.as_ref()?, self.listing.as_ref()?);
        (self.removable && !l.version.is_empty() && l.version != m.version).then_some(l.version.as_str())
    }

    /// Can it be installed from the list (it's in the list and isn't here)?
    pub fn installable(&self) -> bool {
        self.installed.is_none() && self.listing.is_some()
    }
}

/// The apps that take plugins and are installed here, with their versions, for choosing the
/// release that runs on them. An app whose version can't be told is left out.
pub fn apps_here() -> Vec<(String, String)> {
    catalog::known().iter().filter(|e| APPS.contains(&e.id.as_str())).filter_map(|e| Some((e.id.clone(), crate::local::detect(e)?.version?.to_string()))).collect()
}

/// The apps' list, each listing with the release that runs on the apps here. The revocations
/// beside it are read and kept too.
pub fn fetch() -> Result<Vec<Listing>, String> {
    let have = apps_here();
    let have: Vec<(&str, &str)> = have.iter().map(|(a, v)| (a.as_str(), v.as_str())).collect();
    Store::apps().fetch(&have)
}

/// Every plugin the apps see, merged with the list (`None`: not read). Sorted by name.
pub fn look(list: Option<&[Listing]>) -> Vec<Plugin> {
    let st = Store::apps();
    let revoked: Vec<Revocation> = st.revoked();
    let on = State::load(&state::path());
    let included = places::included_dir();
    let mut out: Vec<Plugin> = places::scan(&places::dirs())
        .into_iter()
        .filter(|m| APPS.iter().any(|a| m.for_app(a)))
        .map(|m| {
            let apps = APPS.iter().filter(|a| m.for_app(a)).map(|a| a.to_string()).collect();
            Plugin {
                id: m.id.clone(),
                name: m.name.clone(),
                description: m.description.clone(),
                author: m.author.clone(),
                apps,
                removable: st.removable(&m.dir),
                came_with: m.dir.parent() == Some(included.as_path()),
                listing: None,
                on: on.is_on(&m.id),
                revoked: st.revoked_why(&m.id, &m.version, &m.dir, &revoked).map(String::from),
                needs: m.needs(),
                installed: Some(m),
            }
        })
        .collect();
    for l in list.unwrap_or_default() {
        match out.iter_mut().find(|p| p.id == l.id) {
            // A listing doesn't change what's shown for one that came with an app.
            Some(p) if p.came_with => {}
            Some(p) => p.listing = Some(l.clone()),
            None => out.push(Plugin { id: l.id.clone(), name: l.name.clone(), description: l.description.clone(), author: l.author.clone(), apps: l.apps.clone(), listing: Some(l.clone()), on: on.is_on(&l.id), ..Default::default() }),
        }
    }
    out.sort_by_key(|p| (p.name.to_lowercase(), p.id.clone()));
    out
}

/// The lock installing, updating and removing plugins hold.
fn lock() -> Result<crate::install::Lock, String> {
    crate::install::lock("plugins")
}

/// The plugin as installed in this folder.
fn installed(dir: &Path) -> Result<Manifest, String> {
    let id = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let text = std::fs::read_to_string(dir.join(places::CONF)).map_err(|e| e.to_string())?;
    Ok(Manifest::parse(&id, dir, &text))
}

/// Install a plugin from the list, or update it: the release chosen for the apps here,
/// checked against the list's checksum. It stays off until it's turned on.
pub fn install(l: &Listing) -> Result<Manifest, String> {
    let _lock = lock()?;
    installed(&Store::apps().install(l, &store::check_app_plugin)?)
}

/// Install from an archive, a folder or an address, for a plugin that isn't in the list.
pub fn install_from(source: &str) -> Result<Manifest, String> {
    let _lock = lock()?;
    installed(&Store::apps().install_from(source, &store::check_app_plugin)?)
}

/// Take a plugin out of the person's folder; its switch and settings stay, for installing it again.
pub fn remove(id: &str) -> Result<(), String> {
    let _lock = lock()?;
    Store::apps().remove(id)
}

/// Turn a plugin on or off, for every app it adds to. Each app notices within two seconds.
pub fn set_on(id: &str, on: bool) -> Result<(), String> {
    let path = state::path();
    let mut s = State::load(&path);
    s.turn(id, on);
    if !on {
        s.allow_unsandboxed(id, false);
    }
    s.save(&path).map_err(|e| e.to_string())
}

/// Is this plugin turned on?
pub fn is_on(id: &str) -> bool {
    State::load(&state::path()).is_on(id)
}

/// Sample plugins, for screenshots.
pub fn sample() -> Vec<Plugin> {
    let m = |id: &str, name: &str, version: &str| Manifest { id: id.into(), name: name.into(), author: "Rivetsoft".into(), version: version.into(), ..Default::default() };
    let l = |id: &str, name: &str, description: &str, author: &str, apps: &[&str], version: &str| Listing { id: id.into(), name: name.into(), description: description.into(), author: author.into(), apps: apps.iter().map(|a| a.to_string()).collect(), version: version.into(), ..Default::default() };
    let apps = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    vec![
        Plugin {
            id: "case".into(),
            name: "Change Case".into(),
            description: "Turns the selected text uppercase, lowercase or Title Case".into(),
            author: "Rivetsoft".into(),
            apps: apps(&["notes", "edit"]),
            installed: Some(m("case", "Change Case", "1.0")),
            removable: true,
            listing: Some(l("case", "Change Case", "", "Rivetsoft", &["notes", "edit"], "1.1")),
            on: true,
            ..Default::default()
        },
        Plugin { id: "checksums".into(), name: "Checksums".into(), description: "Copies a file's SHA-256 checksum".into(), author: "Rivetsoft".into(), apps: apps(&["files"]), installed: Some(m("checksums", "Checksums", "1.0")), came_with: true, ..Default::default() },
        Plugin {
            id: "readability".into(),
            name: "Readability".into(),
            description: "How easy the open note is to read, its long sentences and the words it leans on".into(),
            author: "Rivetsoft".into(),
            apps: apps(&["notes"]),
            installed: Some(m("readability", "Readability", "1.0")),
            came_with: true,
            on: true,
            ..Default::default()
        },
        Plugin {
            id: "word-goal".into(),
            name: "Word Goal".into(),
            description: "A daily word count goal in Peek, and how close today's notes are to it".into(),
            author: "Sam Rivera".into(),
            apps: apps(&["notes"]),
            listing: Some(l("word-goal", "Word Goal", "", "Sam Rivera", &["notes"], "0.3")),
            ..Default::default()
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sample_shows_each_state() {
        let s = sample();
        assert_eq!(s.iter().find(|p| p.id == "case").and_then(|p| p.update()), Some("1.1"));
        assert!(s.iter().find(|p| p.id == "word-goal").is_some_and(|p| p.installable()));
        assert!(s.iter().find(|p| p.id == "readability").is_some_and(|p| p.came_with && p.update().is_none() && !p.installable()));
    }
}
