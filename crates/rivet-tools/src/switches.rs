//! The person's AI Tools switches for one app, kept in that app's own settings file
//! (`rivet_xdg::settings`) under [KEYS]: whether AI tools may use the app at all, whether a
//! change waits for the person's OK, and the tools turned off one by one. The app's Preferences
//! change them (`rivet_look::prefs::tools`); its tool server, rivet-tui and a Rivet's computer
//! read them on every call, so a switch counts at once, with no restart.

use crate::Effect;

/// The keys in an app's settings file, all portable: settings sync carries them to the
/// person's other computers.
pub const KEYS: [&str; 3] = [ON, ASK, OFF];
const ON: &str = "ai_tools";
const ASK: &str = "ai_tools_ask";
const OFF: &str = "ai_tools_off";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Switches {
    /// AI tools may use the app. On by default.
    pub on: bool,
    /// A tool that changes something waits for the person's OK. On by default. A tool that
    /// destroys something always waits, whatever this says.
    pub ask: bool,
    /// The tools turned off, by their full names (`notes_write_note`), the names a Rivet's
    /// computer blocks tools by too.
    pub off: Vec<String>,
}

impl Default for Switches {
    fn default() -> Switches {
        Switches { on: true, ask: true, off: Vec::new() }
    }
}

impl Switches {
    /// The switches in a settings file; the defaults for keys it doesn't have.
    pub fn from_file(f: &rivet_xdg::settings::Settings) -> Switches {
        let off = f.get(OFF).unwrap_or("").split(',').map(str::trim).filter(|t| crate::valid_name(t)).map(str::to_string).collect();
        Switches { on: f.flag(ON, true), ask: f.flag(ASK, true), off }
    }

    /// Writes the switches into a settings file, for an app that saves its settings whole.
    pub fn store(&self, f: &mut rivet_xdg::settings::Settings) {
        f.set(ON, self.on);
        f.set(ASK, self.ask);
        if self.off.is_empty() {
            f.remove(OFF);
        } else {
            f.set(OFF, self.off.join(","));
        }
    }

    /// The switches of the program `program` (`rivet-notes`) as its settings file has them now.
    pub fn load(program: &str) -> Switches {
        Switches::from_file(&rivet_xdg::settings::Settings::load(program))
    }

    /// The switches in the settings file at `path`, for a program whose file isn't its own name's
    /// (rivet-tui's own tools are in Rivet Manager's).
    pub fn read(path: &std::path::Path) -> Switches {
        Switches::from_file(&rivet_xdg::settings::Settings::read(path))
    }

    /// Writes the switches into the settings file at `path`, keeping its other keys.
    pub fn write(&self, path: &std::path::Path) -> std::io::Result<()> {
        let mut f = rivet_xdg::settings::Settings::read(path);
        self.store(&mut f);
        f.write(path)
    }

    /// Writes the switches into the program's settings file as it is on disk now, keeping its
    /// other keys.
    pub fn save(&self, program: &str) -> std::io::Result<()> {
        let mut f = rivet_xdg::settings::Settings::load(program);
        self.store(&mut f);
        f.save(program)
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
            Effect::Changes => self.ask,
            Effect::Destroys => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switches_round_trip_and_keep_other_keys() {
        let f = rivet_xdg::settings::Settings::parse(
            "theme=dark
",
        );
        let s = Switches::from_file(&f);
        assert_eq!(s, Switches::default());
        assert!(s.allows("notes_search") && s.needs_ok(Effect::Changes) && !s.needs_ok(Effect::Reads));
        let mut f = rivet_xdg::settings::Settings::parse(
            "theme=dark
ai_tools_off=notes_search, bad name ,notes_tick_todo
ai_tools_ask=false
",
        );
        let mut s = Switches::from_file(&f);
        assert_eq!(s.off, ["notes_search", "notes_tick_todo"]);
        assert!(!s.allows("notes_search") && s.allows("notes_open_note"));
        assert!(!s.needs_ok(Effect::Changes) && s.needs_ok(Effect::Destroys), "a tool that destroys always asks");
        s.set("notes_search", true);
        s.set("notes_write_note", false);
        s.on = false;
        s.store(&mut f);
        assert_eq!(
            f.text(),
            "theme=dark
ai_tools_off=notes_tick_todo,notes_write_note
ai_tools_ask=false
ai_tools=false
"
        );
        assert!(!Switches::from_file(&f).allows("notes_open_note"), "the main switch turns every tool off");
        s.off.clear();
        s.store(&mut f);
        assert_eq!(f.get("ai_tools_off"), None);
    }
}
