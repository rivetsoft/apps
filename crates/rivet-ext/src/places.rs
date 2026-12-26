//! Where plugins live. One folder per plugin, named by its id, holding its `plugin.conf`. Every
//! app looks in the same folders, so a plugin installed once reaches each app it adds to:
//!
//! | Folder | What |
//! | --- | --- |
//! | `$RIVET_PLUGINS/ID/` | While you write one |
//! | `~/.local/share/rivet-plugins/ID/` | The ones you installed, and your own |
//! | `~/.local/share/rivet-plugins/included/ID/` | The ones that come with an app, written out by it |
//! | `rivet-plugins/ID/` in each of `$XDG_DATA_DIRS` | The same, from a system install |
//!
//! The first folder with an id wins, so a plugin of your own replaces one that came with an app.

use std::path::{Path, PathBuf};

use crate::manifest::{Manifest, valid_id};

/// The manifest's file name, the same as Rivet Shell's.
pub const CONF: &str = "plugin.conf";

/// The person's plugins folder.
pub fn user_dir() -> PathBuf {
    rivet_xdg::places::data_home().join("rivet-plugins")
}

/// Where each plugin keeps its own files (API 3): `~/.local/share/rivet-plugins-data/ID/`, given to
/// its program as `RIVET_PLUGIN_DATA` and writable in its sandbox. It's kept when the plugin is
/// updated or removed, as its settings are.
pub fn data_root() -> PathBuf {
    rivet_xdg::places::data_home().join("rivet-plugins-data")
}

/// The most a plugin's data folder holds before the host keeps it read-only, in bytes.
pub const DATA_CAP: u64 = 64 << 20;

/// The most files and folders a plugin's data folder holds before the host keeps it read-only.
/// They're counted before its program starts, so the count has an end too.
pub const DATA_FILES: usize = 10_000;

/// How many bytes a folder's files take, counting at most `stop` (past it, the answer is only
/// "more"). A folder of more than [DATA_FILES] files and folders is "more" as well, whatever
/// they hold. Links aren't followed.
pub fn size_of(dir: &Path, stop: u64) -> u64 {
    size_within(dir, stop, DATA_FILES)
}

fn size_within(dir: &Path, stop: u64, files: usize) -> u64 {
    let mut total = 0;
    let mut seen = 0;
    let mut todo = vec![dir.to_path_buf()];
    while let Some(d) = todo.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            seen += 1;
            if seen > files {
                return stop.saturating_add(1);
            }
            let Ok(m) = e.metadata() else { continue };
            if m.is_dir() {
                todo.push(e.path());
            } else {
                total += m.len();
            }
            if total > stop {
                return total;
            }
        }
    }
    total
}

/// Where the apps write out the plugins they come with.
pub fn included_dir() -> PathBuf {
    user_dir().join("included")
}

/// Every folder plugins are looked for in, first wins.
pub fn dirs() -> Vec<PathBuf> {
    let mut d = Vec::new();
    if let Some(p) = std::env::var_os("RIVET_PLUGINS").filter(|p| !p.is_empty()) {
        d.push(PathBuf::from(p));
    }
    d.push(user_dir());
    d.push(included_dir());
    for s in rivet_xdg::places::host_data_dirs() {
        d.push(s.join("rivet-plugins"));
    }
    d
}

/// The plugins in these folders, first wins, sorted by name.
pub fn scan(dirs: &[PathBuf]) -> Vec<Manifest> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for dir in dirs {
        let Ok(rd) = std::fs::read_dir(dir) else { continue };
        let mut found: Vec<(String, PathBuf)> = rd.flatten().filter_map(|e| Some((e.file_name().to_str()?.to_string(), e.path()))).filter(|(id, p)| valid_id(id) && p.join(CONF).is_file()).collect();
        found.sort();
        for (id, p) in found {
            if seen.insert(id.clone())
                && let Ok(text) = std::fs::read_to_string(p.join(CONF))
            {
                out.push(Manifest::parse(&id, &p, &text));
            }
        }
    }
    out.sort_by_key(|m| (m.name.to_lowercase(), m.id.clone()));
    out
}

/// A plugin that comes with an app: its id and its files, as `(name, body)` with the
/// `plugin.conf` among them, compiled into the app with `include_str!`.
#[derive(Clone, Copy, Debug)]
pub struct Included {
    pub id: &'static str,
    pub files: &'static [(&'static str, &'static str)],
}

/// Writes out the plugins an app comes with, under [included_dir], when what's there differs
/// (a newer app brings a newer copy). The program `program=` names is made runnable.
pub fn write_included(root: &Path, included: &[Included]) {
    use std::os::unix::fs::PermissionsExt;
    for inc in included {
        if !valid_id(inc.id) {
            continue;
        }
        let dir = root.join(inc.id);
        let conf = inc.files.iter().find(|(n, _)| *n == CONF).map(|(_, b)| *b).unwrap_or("");
        let program = Manifest::parse(inc.id, &dir, conf).program.first().map(|p| p.trim_start_matches("./").to_string());
        for (name, body) in inc.files {
            if name.contains("..") || name.starts_with('/') {
                continue;
            }
            let path = dir.join(name);
            if std::fs::read_to_string(&path).is_ok_and(|b| b == *body) {
                continue;
            }
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let tmp = path.with_extension("rivet-new");
            if std::fs::write(&tmp, body).is_ok() {
                if program.as_deref() == Some(*name) {
                    let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755));
                }
                let _ = std::fs::rename(&tmp, &path);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_data_folder_is_measured_only_so_far() {
        let t = std::env::temp_dir().join(format!("rivet-ext-size-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        std::fs::create_dir_all(t.join("deep")).unwrap();
        for (name, len) in [("a", 10), ("b", 20), ("deep/c", 30)] {
            std::fs::write(t.join(name), vec![0u8; len]).unwrap();
        }
        assert_eq!(size_of(&t, 1000), 60);
        assert!(size_of(&t, 25) > 25);
        // Four entries: at most three counted is "more", whatever they hold.
        assert_eq!(size_within(&t, 1000, 3), 1001);
        assert_eq!(size_within(&t, 1000, 4), 60);
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn first_folder_wins_and_included_are_written() {
        let t = std::env::temp_dir().join(format!("rivet-ext-places-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        let (mine, inc) = (t.join("mine"), t.join("included"));
        std::fs::create_dir_all(mine.join("stats")).unwrap();
        std::fs::write(mine.join("stats/plugin.conf"), "name=My Stats").unwrap();
        std::fs::create_dir_all(mine.join("Bad Id")).unwrap();
        std::fs::write(mine.join("Bad Id/plugin.conf"), "name=Bad").unwrap();
        const FILES: &[(&str, &str)] = &[("plugin.conf", "name=Stats\nprogram=./stats.py"), ("stats.py", "print()"), ("../out", "x")];
        write_included(&inc, &[Included { id: "stats", files: FILES }, Included { id: "other", files: &[("plugin.conf", "name=Other")] }]);
        use std::os::unix::fs::PermissionsExt;
        assert_ne!(std::fs::metadata(inc.join("stats/stats.py")).unwrap().permissions().mode() & 0o111, 0);
        assert!(!t.join("out").exists());
        let found = scan(&[mine, inc]);
        let names: Vec<_> = found.iter().map(|m| m.name.as_str()).collect();
        assert_eq!(names, ["My Stats", "Other"]);
        let _ = std::fs::remove_dir_all(&t);
    }
}
