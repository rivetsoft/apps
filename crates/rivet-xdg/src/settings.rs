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
                s.set(k.trim(), v.trim());
            }
        }
        s
    }

    pub fn text(&self) -> String {
        self.lines.iter().map(|(k, v)| format!("{k}={v}\n")).collect()
    }

    /// The text of `key`, if it's set.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.lines.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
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
        let value = value.to_string().replace(['\n', '\r'], " ");
        match self.lines.iter_mut().find(|(k, _)| k == key) {
            Some(l) => l.1 = value,
            None => self.lines.push((key.to_string(), value)),
        }
    }

    /// Set every `key=value` line of `text`, keeping the keys it doesn't mention: for an app
    /// that writes all of its own keys as text and must keep the keys of a newer version.
    pub fn update(&mut self, text: &str) {
        for (k, v) in Settings::parse(text).lines {
            self.set(&k, v);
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
