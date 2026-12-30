//! An app's settings file: plain `key=value` lines in `~/.config/rivet-APP/settings`, the format
//! every Rivet app keeps. A person can edit it by hand. Keys the app doesn't know are kept as they
//! were when it saves, so a file written by a newer version loses nothing, and lines that aren't
//! `key=value` are skipped. Screenshot runs call [hold] first, so a check never writes anyone's file.

use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::atomic::{AtomicBool, Ordering};

static HELD: AtomicBool = AtomicBool::new(false);

/// Never write a settings file from now on in this process: for screenshot runs and checks.
pub fn hold() {
    HELD.store(true, Ordering::Relaxed);
}

/// Whether [hold] was called.
pub fn held() -> bool {
    HELD.load(Ordering::Relaxed)
}

/// The settings file of the program `program` (`rivet-stopwatch`): `~/.config/rivet-stopwatch/settings`.
pub fn path(program: &str) -> PathBuf {
    crate::places::config_home().join(program).join("settings")
}

/// Set one key in a settings file and leave every other line as it is, comments included: for a
/// program changing another's file. Writes nothing after [hold].
pub fn write_key(file: &Path, key: &str, value: impl std::fmt::Display) -> std::io::Result<()> {
    if held() {
        return Ok(());
    }
    let before = match std::fs::read_to_string(file) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    // Through a link, so a dotfiles folder keeps its file.
    let file = std::fs::canonicalize(file).unwrap_or_else(|_| file.to_path_buf());
    if let Some(d) = file.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = file.with_extension("rivet-new");
    std::fs::write(&tmp, with_key(&before, key, &value.to_string()))?;
    std::fs::rename(&tmp, &file)
}

fn with_key(text: &str, key: &str, value: &str) -> String {
    let new = format!("{key}={}", value.replace(['\n', '\r'], " "));
    let is = |l: &str| !l.trim_start().starts_with('#') && l.split_once('=').is_some_and(|(k, _)| k.trim() == key);
    let mut lines: Vec<&str> = text.lines().collect();
    // The last line of a key is the one that counts.
    match lines.iter().rposition(|l| is(l)) {
        Some(i) => lines[i] = &new,
        None => lines.push(&new),
    }
    lines.iter().map(|l| format!("{l}\n")).collect()
}

/// The lines of one settings file, in the order they were read or set.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settings {
    lines: Vec<(String, String)>,
}

impl Settings {
    /// The settings of `program`, or none when the file isn't there or can't be read.
    pub fn load(program: &str) -> Settings {
        Settings::read(&path(program))
    }

    pub fn read(file: &Path) -> Settings {
        std::fs::read_to_string(file).map(|t| Settings::parse(&t)).unwrap_or_default()
    }

    pub fn parse(text: &str) -> Settings {
        let mut s = Settings::default();
        for line in text.lines() {
            let line = line.trim();
            if line.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                s.lines.push((k.trim().to_string(), v.trim().to_string()));
            }
        }
        s
    }

    pub fn text(&self) -> String {
        self.lines.iter().map(|(k, v)| format!("{k}={v}\n")).collect()
    }

    /// The text of `key`, if it's set (the last line, when it's set more than once).
    pub fn get(&self, key: &str) -> Option<&str> {
        self.lines.iter().rev().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }

    /// Every value of a key set on more than one line (`room=`, `room=`), in order.
    pub fn all<'a>(&'a self, key: &'a str) -> impl Iterator<Item = &'a str> + 'a {
        self.lines.iter().filter(move |(k, _)| k == key).map(|(_, v)| v.as_str())
    }

    /// The keys, each once, in the order they first appear.
    pub fn keys(&self) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::new();
        for (k, _) in &self.lines {
            if !out.contains(&k.as_str()) {
                out.push(k);
            }
        }
        out
    }

    /// Every line, in order, as key and value.
    pub fn lines(&self) -> impl Iterator<Item = (&str, &str)> {
        self.lines.iter().map(|(k, v)| (k.as_str(), v.as_str()))
    }

    /// `key` read as a number (or anything else that parses), or `default` when it's missing or
    /// doesn't parse.
    pub fn value<T: FromStr>(&self, key: &str, default: T) -> T {
        self.get(key).and_then(|v| v.parse().ok()).unwrap_or(default)
    }

    /// `key` as true or false (`true`, `false`, `1`, `0`), or `default`.
    pub fn flag(&self, key: &str, default: bool) -> bool {
        match self.get(key) {
            Some("true" | "1") => true,
            Some("false" | "0") => false,
            _ => default,
        }
    }

    /// `key` as text, or `default` when it's missing.
    pub fn text_or(&self, key: &str, default: &str) -> String {
        self.get(key).unwrap_or(default).to_string()
    }

    /// Set `key` to `value`, in place when it's already there. A value is one line: line breaks
    /// become spaces.
    pub fn set(&mut self, key: &str, value: impl std::fmt::Display) {
        self.set_all(key, [value]);
    }

    /// Set `key` to these values, a line each, where its first line was (at the end when it's
    /// new); none takes it out.
    pub fn set_all<V: std::fmt::Display>(&mut self, key: &str, values: impl IntoIterator<Item = V>) {
        let at = self.lines.iter().position(|(k, _)| k == key).unwrap_or(self.lines.len());
        self.lines.retain(|(k, _)| k != key);
        let at = at.min(self.lines.len());
        let new: Vec<(String, String)> = values.into_iter().map(|v| (key.to_string(), v.to_string().replace(['\n', '\r'], " "))).collect();
        self.lines.splice(at..at, new);
    }

    /// Add one more line for `key`, after the others.
    pub fn add(&mut self, key: &str, value: impl std::fmt::Display) {
        self.lines.push((key.to_string(), value.to_string().replace(['\n', '\r'], " ")));
    }

    /// Set every `key=value` line of `text`, keeping the keys it doesn't mention: for an app
    /// that writes all of its own keys as text and must keep the keys of a newer version. A key
    /// on several lines in `text` replaces all of that key's lines.
    pub fn update(&mut self, text: &str) {
        let new = Settings::parse(text);
        for k in new.keys() {
            self.set_all(k, new.all(k));
        }
    }

    pub fn remove(&mut self, key: &str) {
        self.lines.retain(|(k, _)| k != key);
    }

    /// Write the file of `program`, whole or not at all. Does nothing after [hold].
    pub fn save(&self, program: &str) -> std::io::Result<()> {
        self.write(&path(program))
    }

    pub fn write(&self, file: &Path) -> std::io::Result<()> {
        if held() {
            return Ok(());
        }
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = file.with_extension("tmp");
        std::fs::write(&tmp, self.text())?;
        std::fs::rename(&tmp, file)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn one_key_changes_and_the_rest_stays() {
        let text = "# mine\ntray=true\nfuture=1\n# tray=no\n";
        assert_eq!(super::with_key(text, "tray", "false"), "# mine\ntray=false\nfuture=1\n# tray=no\n");
        assert_eq!(super::with_key(text, "notify", "false"), format!("{text}notify=false\n"));
    }

    use super::*;

    #[test]
    fn unknown_keys_and_order_survive_a_save() {
        let mut s = Settings::parse("# a comment\nsound=true\nfrom_a_newer_version=7\nnot a setting\nvolume = 40\n");
        assert!(s.flag("sound", false));
        assert_eq!(s.value("volume", 0u32), 40);
        assert_eq!(s.value("missing", 3u32), 3);
        assert_eq!(s.value("sound", 5u32), 5, "a value that doesn't parse gives the default");
        s.set("sound", false);
        s.set("theme", "dark\nsneaky=1");
        assert_eq!(s.text(), "sound=false\nfrom_a_newer_version=7\nvolume=40\ntheme=dark sneaky=1\n");
    }

    #[test]
    fn an_update_keeps_the_keys_it_does_not_name() {
        let mut s = Settings::parse("theme=light\nfrom_a_newer_version=7\nrecent=/a\n");
        s.update("theme=dark\nrecent=\nnew_key=x=y\n");
        assert_eq!(s.text(), "theme=dark\nfrom_a_newer_version=7\nrecent=\nnew_key=x=y\n");
    }

    #[test]
    fn repeated_keys_are_kept_and_listed() {
        let mut s = Settings::parse("room=a\ntheme=dark\nroom=b\nfrom_a_newer_version=7\n");
        assert_eq!(s.all("room").collect::<Vec<_>>(), ["a", "b"]);
        assert_eq!(s.get("room"), Some("b"));
        assert_eq!(s.keys(), ["room", "theme", "from_a_newer_version"]);
        assert_eq!(s.text(), "room=a\ntheme=dark\nroom=b\nfrom_a_newer_version=7\n");
        s.add("room", "c");
        assert_eq!(s.all("room").count(), 3);
        s.set_all("room", ["x", "y"]);
        assert_eq!(s.text(), "room=x\nroom=y\ntheme=dark\nfrom_a_newer_version=7\n");
        s.update("theme=light\nroom=z\n");
        assert_eq!(s.text(), "room=z\ntheme=light\nfrom_a_newer_version=7\n");
        s.set_all("room", Vec::<String>::new());
        assert_eq!(s.keys(), ["theme", "from_a_newer_version"]);
    }

    #[test]
    fn a_held_process_writes_nothing() {
        let dir = std::env::temp_dir().join(format!("rivet-xdg-settings-{}", std::process::id()));
        let file = dir.join("settings");
        let mut s = Settings::default();
        s.set("a", 1);
        s.write(&file).unwrap();
        assert_eq!(Settings::read(&file).get("a"), Some("1"));
        hold();
        s.set("a", 2);
        s.write(&file).unwrap();
        assert_eq!(Settings::read(&file).get("a"), Some("1"));
        let _ = std::fs::remove_dir_all(dir);
    }
}
