//! The person's switches for one app: whether AI tools may use the app at all, whether a change
//! waits for the person's OK, and the tools turned off one by one. They are three keys ([KEYS])
//! in a plain `key=value` settings file, which is the app's own when it keeps one like that
//! ([Keys]) and `~/.config/PROGRAM/settings` otherwise. The app's settings window changes them;
//! its tool server reads them on every call, so a switch counts at once, with no restart.

use std::path::{Path, PathBuf};

use crate::Effect;

/// The keys in the settings file.
pub const KEYS: [&str; 3] = [ON, ASK, OFF];
const ON: &str = "ai_tools";
const ASK: &str = "ai_tools_ask";
const OFF: &str = "ai_tools_off";

/// A settings file that keeps text under keys: what an app's own settings type is to
/// [Switches::from_file] and [Switches::store]. `M` is only there so a crate can implement this
/// for a type from another crate, with a marker type of its own; leave it out otherwise.
pub trait Keys<M = ()> {
    fn get(&self, key: &str) -> Option<&str>;
    fn set(&mut self, key: &str, value: &str);
    fn remove(&mut self, key: &str);
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Switches {
    /// AI tools may use the app. On by default.
    pub on: bool,
    /// A tool that changes something, or reads something private, waits for the person's OK. On
    /// by default. A tool that
    /// destroys something always waits, whatever this says.
    pub ask: bool,
    /// The tools turned off, by their full names (`notes_write_note`).
    pub off: Vec<String>,
}

impl Default for Switches {
    fn default() -> Switches {
        Switches { on: true, ask: true, off: Vec::new() }
    }
}

/// A switch's value: `false` and `0` are off, anything else is on, as a switch that isn't there is.
fn flag(value: Option<&str>) -> bool {
    !matches!(value.map(str::trim), Some("false" | "0"))
}

/// The `key=value` lines of a settings file's text; other lines aren't settings.
fn pairs(text: &str) -> impl Iterator<Item = (&str, &str)> {
    text.lines().filter(|l| !l.trim_start().starts_with('#')).filter_map(|l| l.split_once('=')).map(|(k, v)| (k.trim(), v.trim()))
}

/// The settings file of the program `program`: `$XDG_CONFIG_HOME/PROGRAM/settings`, which is
/// `~/.config/PROGRAM/settings` unless the person moved it.
pub fn settings_path(program: &str) -> PathBuf {
    let home = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|p| p.is_absolute()).unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"));
    home.join(program).join("settings")
}

impl Switches {
    fn from_get<'a>(get: impl Fn(&str) -> Option<&'a str>) -> Switches {
        let off = get(OFF).unwrap_or("").split(',').map(str::trim).filter(|t| crate::valid_name(t)).map(str::to_string).collect();
        Switches { on: flag(get(ON)), ask: flag(get(ASK)), off }
    }

    /// The switches in an app's own settings; the defaults for keys it doesn't have.
    pub fn from_file<M, F: Keys<M>>(f: &F) -> Switches {
        Switches::from_get(|k| f.get(k))
    }

    /// Writes the switches into an app's own settings, for an app that saves its settings whole.
    pub fn store<M, F: Keys<M>>(&self, f: &mut F) {
        f.set(ON, if self.on { "true" } else { "false" });
        f.set(ASK, if self.ask { "true" } else { "false" });
        if self.off.is_empty() {
            f.remove(OFF);
        } else {
            f.set(OFF, &self.off.join(","));
        }
    }

    /// The switches in settings text.
    pub fn parse(text: &str) -> Switches {
        Switches::from_get(|k| pairs(text).filter(|(key, _)| *key == k).last().map(|(_, v)| v))
    }

    /// Settings text with these switches in it. Every other line stays as it was, comments
    /// included.
    pub fn apply(&self, text: &str) -> String {
        let off = self.off.join(",");
        let mut want: Vec<(&str, Option<String>)> = vec![(ON, Some(self.on.to_string())), (ASK, Some(self.ask.to_string())), (OFF, (!off.is_empty()).then_some(off))];
        let mut out = String::new();
        for line in text.lines() {
            let key = line.split_once('=').map(|(k, _)| k.trim()).filter(|_| !line.trim_start().starts_with('#'));
            match key.and_then(|k| want.iter().position(|(w, _)| *w == k)) {
                Some(i) => {
                    if let Some(v) = want[i].1.take() {
                        out.push_str(&format!("{}={v}\n", want[i].0));
                    }
                }
                None => {
                    out.push_str(line);
                    out.push('\n');
                }
            }
        }
        for (k, v) in want {
            if let Some(v) = v {
                out.push_str(&format!("{k}={v}\n"));
            }
        }
        out
    }

    /// The switches of the program `program` as `~/.config/PROGRAM/settings` has them now.
    pub fn load(program: &str) -> Switches {
        Switches::read(&settings_path(program))
    }

    /// The switches in the settings file at `path`; the defaults when it can't be read.
    pub fn read(path: &Path) -> Switches {
        Switches::parse(&std::fs::read_to_string(path).unwrap_or_default())
    }

    /// Writes the switches into the settings file at `path`, keeping its other lines.
    pub fn write(&self, path: &Path) -> std::io::Result<()> {
        let text = self.apply(&std::fs::read_to_string(path).unwrap_or_default());
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension(format!("tmp{}", std::process::id()));
        std::fs::write(&tmp, text)?;
        std::fs::rename(&tmp, path)
    }

    /// Writes the switches into `~/.config/PROGRAM/settings`, keeping its other lines.
    pub fn save(&self, program: &str) -> std::io::Result<()> {
        self.write(&settings_path(program))
    }

    /// Whether the tool with this full name may be listed and called.
    pub fn allows(&self, tool: &str) -> bool {
        self.on && !self.off.iter().any(|t| t == tool)
    }

    /// Turns one tool on or off, by its full name.
    pub fn set(&mut self, tool: &str, on: bool) {
        self.off.retain(|t| t != tool);
        if !on {
            self.off.push(tool.to_string());
        }
    }

    /// Whether a call to a tool with this effect waits for the person's OK.
    pub fn needs_ok(&self, effect: Effect) -> bool {
        match effect {
            Effect::Reads => false,
            Effect::Changes | Effect::ReadsPrivate => self.ask,
            Effect::Destroys => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An app's own settings: a list of keys and values.
    #[derive(Default)]
    struct Own(Vec<(String, String)>);

    impl Keys for Own {
        fn get(&self, key: &str) -> Option<&str> {
            self.0.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
        }
        fn set(&mut self, key: &str, value: &str) {
            self.remove(key);
            self.0.push((key.into(), value.into()));
        }
        fn remove(&mut self, key: &str) {
            self.0.retain(|(k, _)| k != key);
        }
    }

    #[test]
    fn switches_round_trip_and_keep_other_lines() {
        let s = Switches::parse("theme=dark\n");
        assert_eq!(s, Switches::default());
        assert!(s.allows("notes_search") && s.needs_ok(Effect::Changes) && !s.needs_ok(Effect::Reads));
        let text = "# mine\ntheme=dark\nai_tools_off=notes_search, bad name ,notes_tick_todo\nai_tools_ask=false\n";
        let mut s = Switches::parse(text);
        assert_eq!(s.off, ["notes_search", "notes_tick_todo"]);
        assert!(!s.allows("notes_search") && s.allows("notes_open_note"));
        assert!(!s.needs_ok(Effect::ReadsPrivate) && Switches::default().needs_ok(Effect::ReadsPrivate));
        assert!(!s.needs_ok(Effect::Changes) && s.needs_ok(Effect::Destroys), "a tool that destroys always asks");
        s.set("notes_search", true);
        s.set("notes_write_note", false);
        s.on = false;
        let text = s.apply(text);
        assert_eq!(text, "# mine\ntheme=dark\nai_tools_off=notes_tick_todo,notes_write_note\nai_tools_ask=false\nai_tools=false\n");
        assert!(!Switches::parse(&text).allows("notes_open_note"), "the main switch turns every tool off");
        s.off.clear();
        assert_eq!(s.apply(&text), "# mine\ntheme=dark\nai_tools_ask=false\nai_tools=false\n");
    }

    #[test]
    fn an_apps_own_settings_hold_them() {
        let mut own = Own::default();
        assert_eq!(Switches::from_file(&own), Switches::default());
        let s = Switches { on: true, ask: false, off: vec!["a_b".into()] };
        s.store(&mut own);
        assert_eq!(Switches::from_file(&own), s);
        Switches::default().store(&mut own);
        assert_eq!(own.get("ai_tools_off"), None);
    }

    #[test]
    fn a_file_keeps_them() {
        let dir = std::env::temp_dir().join(format!("driftpin-switches-{}", std::process::id()));
        let path = dir.join("app").join("settings");
        assert_eq!(Switches::read(&path), Switches::default());
        let s = Switches { on: false, ask: true, off: vec!["a_b".into()] };
        s.write(&path).unwrap();
        assert_eq!(Switches::read(&path), s);
        let _ = std::fs::remove_dir_all(dir);
    }
}
