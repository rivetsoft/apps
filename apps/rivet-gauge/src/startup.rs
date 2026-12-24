//! Startup Apps: the XDG autostart entries, the person's own (~/.config/autostart) over the
//! system's (/etc/xdg/autostart and the rest of XDG_CONFIG_DIRS). Turning one off writes the
//! person's copy with Hidden=true, as every desktop reads it; turning it on again writes
//! Hidden=false, so a system entry stays where it is.

use std::path::{Path, PathBuf};

/// One autostart entry.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// Its file name, such as syncthing-start.desktop.
    pub file: String,
    pub name: String,
    pub comment: String,
    pub exec: String,
    pub on: bool,
    /// Where it was read from: the person's copy, else the system's.
    pub path: PathBuf,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Startup {
    pub entries: Vec<Entry>,
    /// The person's autostart folder.
    pub own: PathBuf,
}

fn config_home() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|p| p.is_absolute()).unwrap_or_else(|| rivet_xdg::places::home().join(".config"))
}

fn config_dirs() -> Vec<PathBuf> {
    let dirs = std::env::var("XDG_CONFIG_DIRS").ok().filter(|d| !d.is_empty()).unwrap_or_else(|| "/etc/xdg".into());
    dirs.split(':').map(PathBuf::from).filter(|p| p.is_absolute()).collect()
}

impl Startup {
    pub fn load() -> Startup {
        Startup::from(&config_home().join("autostart"), &config_dirs().into_iter().map(|d| d.join("autostart")).collect::<Vec<_>>())
    }

    /// The entries in `own` over those in `system` (earlier folders first), by name.
    pub fn from(own: &Path, system: &[PathBuf]) -> Startup {
        let mut found: Vec<(String, PathBuf)> = Vec::new();
        for dir in std::iter::once(own).chain(system.iter().map(PathBuf::as_path)) {
            let Ok(rd) = std::fs::read_dir(dir) else { continue };
            let mut files: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "desktop")).collect();
            files.sort();
            for p in files {
                let file = p.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
                if !found.iter().any(|(f, _)| *f == file) {
                    found.push((file, p));
                }
            }
        }
        let mut entries: Vec<Entry> = found.into_iter().filter_map(|(file, path)| parse(&std::fs::read_to_string(&path).ok()?, file, path)).collect();
        entries.sort_by_key(|e| e.name.to_lowercase());
        Startup { entries, own: own.to_path_buf() }
    }

    /// Turn entry `i` on or off. `write` false (a screenshot) only changes it here.
    pub fn set(&mut self, i: usize, on: bool, write: bool) -> std::io::Result<()> {
        let Some(e) = self.entries.get_mut(i) else { return Ok(()) };
        if write {
            let text = std::fs::read_to_string(&e.path)?;
            let to = self.own.join(&e.file);
            std::fs::create_dir_all(&self.own)?;
            let tmp = to.with_extension("rivet-tmp");
            std::fs::write(&tmp, with_hidden(&text, !on))?;
            std::fs::rename(&tmp, &to)?;
            e.path = to;
        }
        e.on = on;
        Ok(())
    }
}

/// An entry's [Desktop Entry] group, or None for one that isn't for this desktop at all
/// (OnlyShowIn naming others, NotShowIn naming it).
fn parse(text: &str, file: String, path: PathBuf) -> Option<Entry> {
    let mut in_group = false;
    let (mut name, mut comment, mut exec, mut hidden, mut enabled) = (String::new(), String::new(), String::new(), false, true);
    let (mut only, mut not) = (None::<String>, None::<String>);
    for l in text.lines() {
        let l = l.trim();
        if l.starts_with('[') {
            in_group = l == "[Desktop Entry]";
            continue;
        }
        if !in_group {
            continue;
        }
        let Some((k, v)) = l.split_once('=') else { continue };
        let v = v.trim().to_string();
        match k.trim() {
            "Name" => name = v,
            "Comment" => comment = v,
            "Exec" => exec = v,
            "Hidden" => hidden = v.eq_ignore_ascii_case("true"),
            "X-GNOME-Autostart-enabled" => enabled = !v.eq_ignore_ascii_case("false"),
            "OnlyShowIn" => only = Some(v),
            "NotShowIn" => not = Some(v),
            _ => {}
        }
    }
    let desktops: Vec<String> = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default().split(':').map(str::to_lowercase).filter(|d| !d.is_empty()).collect();
    let names = |list: &str| list.split(';').map(str::to_lowercase).filter(|d| !d.is_empty()).collect::<Vec<_>>();
    if let Some(only) = only
        && !names(&only).iter().any(|d| desktops.contains(d))
    {
        return None;
    }
    if let Some(not) = not
        && names(&not).iter().any(|d| desktops.contains(d))
    {
        return None;
    }
    if name.is_empty() {
        name = file.trim_end_matches(".desktop").to_string();
    }
    Some(Entry { file, name, comment, exec, on: !hidden && enabled, path })
}

/// The entry's text with Hidden set (and GNOME's switch turned on, so it doesn't stay off).
fn with_hidden(text: &str, hidden: bool) -> String {
    let mut out = Vec::new();
    let mut in_group = false;
    let mut done = false;
    for l in text.lines() {
        let t = l.trim();
        if t.starts_with('[') {
            if in_group && !done {
                out.push(format!("Hidden={hidden}"));
                done = true;
            }
            in_group = t == "[Desktop Entry]";
            out.push(l.to_string());
            continue;
        }
        if in_group && (t.starts_with("Hidden=") || t.starts_with("X-GNOME-Autostart-enabled=")) {
            if !done {
                out.push(format!("Hidden={hidden}"));
                done = true;
            }
            continue;
        }
        out.push(l.to_string());
    }
    if in_group && !done {
        out.push(format!("Hidden={hidden}"));
    }
    let mut s = out.join("\n");
    s.push('\n');
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_entries_cover_the_systems_and_turn_off_and_on() {
        let dir = std::env::temp_dir().join(format!("rivet-gauge-startup-{}", std::process::id()));
        let (own, sys) = (dir.join("own"), dir.join("sys"));
        std::fs::create_dir_all(&own).unwrap();
        std::fs::create_dir_all(&sys).unwrap();
        std::fs::write(sys.join("sync.desktop"), "[Desktop Entry]\nName=Syncthing\nExec=syncthing serve\nX-GNOME-Autostart-enabled=false\n[Desktop Action x]\nName=Other\n").unwrap();
        std::fs::write(sys.join("tray.desktop"), "[Desktop Entry]\nName=Tray\nExec=tray\n").unwrap();
        std::fs::write(own.join("tray.desktop"), "[Desktop Entry]\nName=Tray\nExec=tray\nHidden=true\n").unwrap();
        let mut s = Startup::from(&own, std::slice::from_ref(&sys));
        let names: Vec<(&str, bool)> = s.entries.iter().map(|e| (e.name.as_str(), e.on)).collect();
        assert_eq!(names, vec![("Syncthing", false), ("Tray", false)]);
        s.set(0, true, true).unwrap();
        let written = std::fs::read_to_string(own.join("sync.desktop")).unwrap();
        assert!(written.contains("Hidden=false") && !written.contains("X-GNOME-Autostart-enabled") && written.contains("[Desktop Action x]"), "{written}");
        assert!(Startup::from(&own, &[sys]).entries[0].on);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
