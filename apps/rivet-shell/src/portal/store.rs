//! What xdg-desktop-portal keeps about apps, read and changed for Settings' Privacy page, with
//! no interface: the answers in its permission store (`org.freedesktop.impl.portal.PermissionStore`,
//! which the portal itself writes when an app first asks), and the launchers apps added through
//! DynamicLauncher (`~/.local/share/xdg-desktop-portal/applications`, each linked into
//! `~/.local/share/applications`, with its icon under `xdg-desktop-portal/icons`).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use zbus::blocking::Connection;
use zbus::zvariant::OwnedValue;

const STORE: &str = "org.freedesktop.impl.portal.PermissionStore";
const STORE_PATH: &str = "/org/freedesktop/impl/portal/PermissionStore";

/// The answers the portal keeps for each app: its table and the id in it, as the portal names them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Screenshot,
    Wallpaper,
    Notifications,
    Background,
    Location,
    Camera,
    Microphone,
    Speakers,
}

impl Kind {
    pub const ALL: [Kind; 8] = [Kind::Screenshot, Kind::Wallpaper, Kind::Notifications, Kind::Background, Kind::Location, Kind::Camera, Kind::Microphone, Kind::Speakers];

    pub fn table(self) -> (&'static str, &'static str) {
        match self {
            Kind::Screenshot => ("screenshot", "screenshot"),
            Kind::Wallpaper => ("wallpaper", "wallpaper"),
            Kind::Notifications => ("notifications", "notification"),
            Kind::Background => ("background", "background"),
            Kind::Location => ("location", "location"),
            Kind::Camera => ("devices", "camera"),
            Kind::Microphone => ("devices", "microphone"),
            Kind::Speakers => ("devices", "speakers"),
        }
    }
}

/// One app's answer for one kind. The app is its id (a Flatpak's, or a desktop entry's name),
/// or "" for apps outside a sandbox.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub kind: Kind,
    pub app: String,
    /// Allowed (yes), not allowed (no), or something else the portal keeps (ask, or the
    /// location's accuracy), which counts as allowed when it starts with anything but "no".
    pub allowed: bool,
}

/// Every answer kept, by kind and then app. An empty list when nothing has been asked yet (the
/// store makes a table when its first answer is kept).
pub fn answers(bus: &Connection) -> Result<Vec<Answer>, String> {
    let mut all = Vec::new();
    for kind in Kind::ALL {
        let (table, id) = kind.table();
        let reply = match bus.call_method(Some(STORE), STORE_PATH, Some(STORE), "Lookup", &(table, id)) {
            Ok(r) => r,
            Err(zbus::Error::MethodError(name, _, _)) if name.as_str() == "org.freedesktop.portal.Error.NotFound" => continue,
            Err(e) => return Err(e.to_string()),
        };
        let (apps, _): (HashMap<String, Vec<String>>, OwnedValue) = reply.body().deserialize().map_err(|e| e.to_string())?;
        let mut apps: Vec<(String, Vec<String>)> = apps.into_iter().collect();
        apps.sort();
        all.extend(apps.into_iter().map(|(app, said)| Answer { kind, app, allowed: said.first().is_some_and(|s| s != "no") }));
    }
    Ok(all)
}

/// Forgets an app's answer, so the portal asks it again next time (or, for notifications,
/// lets it notify again).
pub fn forget(bus: &Connection, kind: Kind, app: &str) -> Result<(), String> {
    let (table, id) = kind.table();
    bus.call_method(Some(STORE), STORE_PATH, Some(STORE), "DeletePermission", &(table, id, app)).map(|_| ()).map_err(|e| e.to_string())
}

/// Sets an app's answer.
pub fn set(bus: &Connection, kind: Kind, app: &str, allowed: bool) -> Result<(), String> {
    let (table, id) = kind.table();
    let said = vec![if allowed { "yes" } else { "no" }];
    bus.call_method(Some(STORE), STORE_PATH, Some(STORE), "SetPermission", &(table, true, id, app, said)).map(|_| ()).map_err(|e| e.to_string())
}

/// A launcher an app added through the portal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Launcher {
    /// Its desktop file's name (`org.example.App.thing.desktop`).
    pub id: String,
    pub name: String,
    /// Its icon, as the desktop file names it: a path the portal wrote, or a theme's name.
    pub icon: String,
}

fn launchers_dir(data: &Path) -> PathBuf {
    data.join("xdg-desktop-portal/applications")
}

/// The launchers apps added, by name. `data` is the person's data folder (`~/.local/share`).
pub fn launchers(data: &Path) -> Vec<Launcher> {
    let Ok(dir) = std::fs::read_dir(launchers_dir(data)) else { return Vec::new() };
    let mut all: Vec<Launcher> = dir
        .flatten()
        .filter_map(|e| {
            let id = e.file_name().to_str()?.to_string();
            if !id.ends_with(".desktop") {
                return None;
            }
            let text = std::fs::read_to_string(e.path()).ok()?;
            let key = |k: &str| entry_key(&text, k);
            Some(Launcher { name: key("Name").unwrap_or_else(|| id.trim_end_matches(".desktop").to_string()), icon: key("Icon").unwrap_or_default(), id })
        })
        .collect();
    all.sort_by_key(|l| l.name.to_lowercase());
    all
}

/// A key of the `[Desktop Entry]` group, untranslated.
fn entry_key(text: &str, key: &str) -> Option<String> {
    let mut in_entry = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            in_entry = line == "[Desktop Entry]";
        } else if in_entry
            && let Some((k, v)) = line.split_once('=')
            && k.trim() == key
        {
            return Some(v.trim().to_string());
        }
    }
    None
}

/// Removes a launcher: its link among the apps, its desktop file, and its icon when the portal
/// wrote it. Nothing outside the portal's own folders is touched.
pub fn remove(data: &Path, launcher: &Launcher) -> Result<(), String> {
    if launcher.id.contains('/') || !launcher.id.ends_with(".desktop") {
        return Err(format!("not a launcher: {}", launcher.id));
    }
    let file = launchers_dir(data).join(&launcher.id);
    let link = data.join("applications").join(&launcher.id);
    if std::fs::read_link(&link).is_ok_and(|to| to.ends_with(Path::new("xdg-desktop-portal/applications").join(&launcher.id))) {
        std::fs::remove_file(&link).map_err(|e| e.to_string())?;
    }
    let icons = data.join("xdg-desktop-portal/icons");
    let icon = Path::new(&launcher.icon);
    if icon.is_absolute() && icon.starts_with(&icons) && !launcher.icon.contains("/../") {
        let _ = std::fs::remove_file(icon);
    }
    match std::fs::remove_file(&file) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
        _ => Ok(()),
    }
}

/// Whether Rivet Shell answers the portal here: its `.portal` file is installed, for this person
/// or everyone. Settings shows the portal's pages and sections only then.
pub fn answering() -> bool {
    let mut dirs = vec![rivet_xdg::places::data_home()];
    dirs.extend(rivet_xdg::places::host_data_dirs());
    dirs.iter().any(|d| d.join("xdg-desktop-portal/portals/rivet-shell.portal").is_file())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    type Tables = Arc<Mutex<HashMap<(String, String), HashMap<String, Vec<String>>>>>;

    /// The permission store, as far as these calls go.
    struct FakeStore {
        tables: Tables,
    }

    /// The store's answer for an entry it doesn't have.
    #[derive(Debug, zbus::DBusError)]
    #[zbus(prefix = "org.freedesktop.portal.Error")]
    enum StoreError {
        #[zbus(error)]
        ZBus(zbus::Error),
        NotFound(String),
    }

    #[zbus::interface(name = "org.freedesktop.impl.portal.PermissionStore")]
    impl FakeStore {
        fn lookup(&self, table: String, id: String) -> Result<(HashMap<String, Vec<String>>, OwnedValue), StoreError> {
            let entry = self.tables.lock().unwrap().get(&(table, id.clone())).cloned();
            Ok((entry.ok_or(StoreError::NotFound(format!("No entry for {id}")))?, OwnedValue::from(0u32)))
        }

        fn delete_permission(&self, table: String, id: String, app: String) {
            if let Some(apps) = self.tables.lock().unwrap().get_mut(&(table, id)) {
                apps.remove(&app);
            }
        }

        fn set_permission(&self, table: String, _create: bool, id: String, app: String, said: Vec<String>) {
            self.tables.lock().unwrap().entry((table, id)).or_default().insert(app, said);
        }
    }

    #[test]
    fn answers_are_read_forgotten_and_set() {
        let Some(bus) = crate::testbus::Bus::start() else { return };
        let tables: Tables = Arc::default();
        let shot = HashMap::from([("org.example.Paint".to_string(), vec!["yes".to_string()]), (String::new(), vec!["no".to_string()])]);
        tables.lock().unwrap().insert(("screenshot".into(), "screenshot".into()), shot);
        let _store = zbus::blocking::connection::Builder::address(bus.address()).unwrap().name(STORE).unwrap().serve_at(STORE_PATH, FakeStore { tables: tables.clone() }).unwrap().build().unwrap();
        let client = bus.connect();
        // Kinds nothing has asked about yet have no entry, and are left out.
        let got = answers(&client).unwrap();
        assert_eq!(got, vec![Answer { kind: Kind::Screenshot, app: String::new(), allowed: false }, Answer { kind: Kind::Screenshot, app: "org.example.Paint".into(), allowed: true }]);
        forget(&client, Kind::Screenshot, "").unwrap();
        set(&client, Kind::Notifications, "org.example.Chat", false).unwrap();
        let got = answers(&client).unwrap();
        assert_eq!(got, vec![Answer { kind: Kind::Screenshot, app: "org.example.Paint".into(), allowed: true }, Answer { kind: Kind::Notifications, app: "org.example.Chat".into(), allowed: false }]);
    }

    #[test]
    fn a_launcher_is_listed_and_removed_with_its_link_and_icon() {
        let data = std::env::temp_dir().join(format!("rivet-shell-launchers-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        let dir = data.join("xdg-desktop-portal/applications");
        let icons = data.join("xdg-desktop-portal/icons/64x64");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::create_dir_all(&icons).unwrap();
        std::fs::create_dir_all(data.join("applications")).unwrap();
        let icon = icons.join("org.example.Browser.news.png");
        std::fs::write(&icon, b"png").unwrap();
        std::fs::write(dir.join("org.example.Browser.news.desktop"), format!("[Desktop Entry]\nType=Application\nName=News\nName[de]=Nachrichten\nIcon={}\nExec=browser news\n", icon.display())).unwrap();
        std::os::unix::fs::symlink("../xdg-desktop-portal/applications/org.example.Browser.news.desktop", data.join("applications/org.example.Browser.news.desktop")).unwrap();
        // The person's own entry, with no link of the portal's, is never touched.
        std::fs::write(data.join("applications/mine.desktop"), "[Desktop Entry]\nName=Mine\n").unwrap();
        let got = launchers(&data);
        assert_eq!(got, vec![Launcher { id: "org.example.Browser.news.desktop".into(), name: "News".into(), icon: icon.display().to_string() }]);
        remove(&data, &got[0]).unwrap();
        assert!(launchers(&data).is_empty());
        assert!(!icon.exists() && std::fs::symlink_metadata(data.join("applications/org.example.Browser.news.desktop")).is_err());
        assert!(data.join("applications/mine.desktop").exists());
        assert!(remove(&data, &Launcher { id: "../applications/mine.desktop".into(), name: String::new(), icon: String::new() }).is_err());
        let _ = std::fs::remove_dir_all(&data);
    }
}
