//! Which plugins are on, and their settings: `~/.config/rivet-plugins/settings`, shared by every
//! app, `key=value` lines like each app's own settings file. `plugin.ID=on` turns one on (one
//! switch for every app it adds to); `plugin.ID.KEY=value` is one of its settings. Lines this
//! doesn't know are kept as they are.

use std::path::{Path, PathBuf};

/// The file.
pub fn path() -> PathBuf {
    rivet_xdg::places::config_home().join("rivet-plugins/settings")
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    /// The plugins turned on, by id.
    pub on: Vec<String>,
    /// Settings: (plugin, key, value).
    pub values: Vec<(String, String, String)>,
    /// The plugins allowed to run without a sandbox where there's none: `unsandboxed.ID=allowed`.
    pub unsandboxed: Vec<String>,
    /// Lines kept as they were.
    other: Vec<String>,
}

impl State {
    pub fn parse(text: &str) -> State {
        let mut s = State::default();
        for line in text.lines() {
            if let Some((id, v)) = line.trim().strip_prefix("unsandboxed.").and_then(|r| r.split_once('='))
                && v.trim() == "allowed"
            {
                s.allow_unsandboxed(id.trim(), true);
                continue;
            }
            let rest = line.trim().strip_prefix("plugin.").and_then(|r| r.split_once('='));
            match rest {
                Some((k, v)) => match k.trim().split_once('.') {
                    Some((id, key)) => s.set(id, key, v.trim()),
                    None if v.trim() == "on" => s.turn(k.trim(), true),
                    None => {}
                },
                None if !line.trim().is_empty() => s.other.push(line.to_string()),
                None => {}
            }
        }
        s
    }

    pub fn text(&self) -> String {
        let mut out = String::new();
        for l in &self.other {
            out.push_str(l);
            out.push('\n');
        }
        for id in &self.on {
            out.push_str(&format!("plugin.{id}=on\n"));
        }
        for id in &self.unsandboxed {
            out.push_str(&format!("unsandboxed.{id}=allowed\n"));
        }
        for (id, k, v) in &self.values {
            out.push_str(&format!("plugin.{id}.{k}={}\n", v.replace('\n', " ")));
        }
        out
    }

    pub fn load(path: &Path) -> State {
        std::fs::read_to_string(path).map(|t| State::parse(&t)).unwrap_or_default()
    }

    /// Writes the file whole, through a file beside it, so an app reading it never sees half.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(d) = path.parent() {
            std::fs::create_dir_all(d)?;
        }
        let tmp = path.with_extension("new");
        std::fs::write(&tmp, self.text())?;
        std::fs::rename(&tmp, path)
    }

    pub fn is_on(&self, id: &str) -> bool {
        self.on.iter().any(|x| x == id)
    }

    pub fn turn(&mut self, id: &str, on: bool) {
        self.on.retain(|x| x != id);
        if on {
            self.on.push(id.to_string());
        }
    }

    pub fn allows_unsandboxed(&self, id: &str) -> bool {
        self.unsandboxed.iter().any(|x| x == id)
    }

    pub fn allow_unsandboxed(&mut self, id: &str, allow: bool) {
        self.unsandboxed.retain(|x| x != id);
        if allow {
            self.unsandboxed.push(id.to_string());
        }
    }

    pub fn get(&self, id: &str, key: &str) -> Option<&str> {
        self.values.iter().find(|(p, k, _)| p == id && k == key).map(|(_, _, v)| v.as_str())
    }

    /// Sets a value; an empty one is taken out.
    pub fn set(&mut self, id: &str, key: &str, value: &str) {
        self.values.retain(|(p, k, _)| !(p == id && k == key));
        if !value.is_empty() {
            self.values.push((id.to_string(), key.to_string(), value.to_string()));
        }
    }

    /// One plugin's settings as its program's environment has them: `RIVET_SET_KEY`.
    pub fn env(&self, id: &str) -> Vec<(String, String)> {
        self.values.iter().filter(|(p, _, _)| p == id).map(|(_, k, v)| (format!("RIVET_SET_{}", k.to_uppercase().replace('-', "_")), v.clone())).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_keeps_what_it_doesnt_know() {
        let s = State::parse("# mine\nplugin.stats=on\nplugin.fmt=off\nplugin.stats.vault=/home/me/Notes\nlater=1\n");
        assert!(s.is_on("stats") && !s.is_on("fmt"));
        assert_eq!(s.get("stats", "vault"), Some("/home/me/Notes"));
        assert_eq!(s.env("stats"), [("RIVET_SET_VAULT".to_string(), "/home/me/Notes".to_string())]);
        let again = State::parse(&s.text());
        assert_eq!(again, s);
        assert!(s.text().starts_with("# mine\nlater=1\n"));
    }

    #[test]
    fn allowed_without_a_sandbox() {
        let mut s = State::parse("plugin.peek=on\nunsandboxed.peek=allowed\nunsandboxed.other=no\n");
        assert!(s.allows_unsandboxed("peek") && !s.allows_unsandboxed("other"));
        assert_eq!(State::parse(&s.text()), s);
        s.allow_unsandboxed("peek", false);
        assert!(!s.text().contains("unsandboxed.peek"));
    }

    #[test]
    fn turning_and_setting() {
        let mut s = State::default();
        s.turn("a", true);
        s.turn("a", true);
        s.set("a", "k", "v");
        s.set("a", "k", "");
        assert_eq!(s.text(), "plugin.a=on\n");
        s.turn("a", false);
        assert_eq!(s.text(), "");
    }
}
