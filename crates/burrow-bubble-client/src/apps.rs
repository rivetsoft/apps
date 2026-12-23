//! Which apps sync with Burrow Bubble, and one switch per app for what it syncs, kept here so an
//! app's own Preferences and Rivet Manager turn the same switch without reading each other's
//! files. Each app's sync code also notes how its last pass went, for Welcome to show.
//!
//! Everything is in `~/.config/burrow-bubble/apps/APP/`: `sync` holds `on` or `off`, and
//! `last-data` and `last-settings` the last pass of the app's own sync and of its settings sync.
//! An app writes its switch the first time it reads it while this computer is paired, so a switch
//! that's there means the app reads it; an older version that doesn't has none, and Welcome says
//! so instead of showing a switch that does nothing. On a computer that isn't paired, nothing
//! here is written.
//!
//! Settings sync has its own switch already, its journal (`settings::is_on`), which every version
//! of an app reads.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// An app that syncs with Burrow Bubble.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct App {
    /// Its settings folder's name, which also names its settings on the server: rivet-notes.
    pub id: &'static str,
    pub name: &'static str,
    /// Its program, to tell whether it's installed.
    pub bin: &'static str,
    /// What its own sync keeps the same on every paired computer; None for an app that syncs
    /// only its settings.
    pub data: Option<Data>,
    /// It syncs its settings (look, fonts, keys) when that switch is on.
    pub settings: bool,
    /// Its name in the server's AI access switches (`ai`), when the server keeps one.
    pub ai: Option<&'static str>,
}

/// An app's own sync, and its switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Data {
    /// The switch's label, in English; show [Data::label_text].
    pub label: &'static str,
    /// What it syncs, as one sentence, in English; show [Data::what_text].
    pub what: &'static str,
    /// Whether it's on before anyone turns it, which is how the app behaved before the switch.
    pub default: bool,
}

impl Data {
    /// The switch's label in the person's language.
    pub fn label_text(&self) -> &'static str {
        match self.label {
            "Sync bookmarks" => rivet_i18n::t!("data-bookmarks-label"),
            "Sync calendars" => rivet_i18n::t!("data-calendars-label"),
            "Sync vaults" => rivet_i18n::t!("data-vaults-label"),
            other => other,
        }
    }

    /// What it syncs in the person's language.
    pub fn what_text(&self) -> &'static str {
        match self.label {
            "Sync bookmarks" => rivet_i18n::t!("data-bookmarks-what"),
            "Sync calendars" => rivet_i18n::t!("data-calendars-what"),
            "Sync vaults" => rivet_i18n::t!("data-vaults-what"),
            _ => self.what,
        }
    }
}

pub const BOOKMARKS: App = App { id: "rivet-bookmarks", name: "Rivet Bookmarks", bin: "rivet-bookmarks", data: Some(Data { label: "Sync bookmarks", what: "Your bookmarks and groups, and the start page on the server.", default: false }), settings: false, ai: Some("bookmarks") };

pub const CALENDAR: App = App { id: "rivet-calendar", name: "Rivet Calendar", bin: "rivet-calendar", data: Some(Data { label: "Sync calendars", what: "The calendars of the Burrow Bubble account in Rivet Calendar.", default: true }), settings: false, ai: Some("calendar") };

pub const NOTES: App = App { id: "rivet-notes", name: "Rivet Notes", bin: "rivet-notes", data: Some(Data { label: "Sync vaults", what: "Each vault whose own switch is on in Rivet Notes' Preferences.", default: true }), settings: true, ai: Some("notes") };

pub const EDIT: App = App { id: "rivet-edit", name: "Rivet Edit", bin: "rivet-edit", data: None, settings: true, ai: None };

pub const TERMINAL: App = App { id: "rivet-terminal", name: "Rivet Terminal", bin: "rivet-terminal", data: None, settings: true, ai: None };

/// Every app that syncs, in the order Welcome lists them.
pub const ALL: [App; 5] = [BOOKMARKS, CALENDAR, NOTES, EDIT, TERMINAL];

/// Which sync a pass was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The app's own: bookmarks, vaults, calendars.
    Data,
    Settings,
}

impl Part {
    fn file(self) -> &'static str {
        match self {
            Part::Data => "last-data",
            Part::Settings => "last-settings",
        }
    }
}

/// `~/.config/burrow-bubble`, where the connection is too.
fn base() -> PathBuf {
    crate::config_dir()
}

fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    std::fs::create_dir_all(path.parent().expect("a folder")).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("rivet-tmp");
    std::fs::write(&tmp, text).and_then(|_| std::fs::rename(&tmp, path)).map_err(|e| format!("Couldn't save {}: {e}", path.display()))
}

/// The app's switch as it's kept: None when the app hasn't written it yet.
pub fn switch(app: &str) -> Option<bool> {
    switch_in(&base(), app)
}

fn switch_in(base: &Path, app: &str) -> Option<bool> {
    match std::fs::read_to_string(base.join("apps").join(app).join("sync")).ok()?.trim() {
        "on" => Some(true),
        "off" => Some(false),
        _ => None,
    }
}

/// Whether the app's own sync is on: its switch, else what it did before there was one.
pub fn on(app: &App) -> bool {
    switch(app.id).unwrap_or(app.data.is_some_and(|d| d.default))
}

/// The app's switch, written with `before` (how the app behaved until now) the first time the
/// app asks while this computer is paired. An app calls it wherever it reads whether to sync.
pub fn claim(app: &str, before: bool) -> bool {
    let base = base();
    claim_in(&base, app, before, base.join("connection").exists())
}

/// `claim` in a Burrow Bubble folder given, for an app's tests.
pub fn claim_in(base: &Path, app: &str, before: bool, paired: bool) -> bool {
    if let Some(on) = switch_in(base, app) {
        return on;
    }
    if paired {
        let _ = set_in(base, app, before);
    }
    before
}

/// Turns the app's own sync on or off. A running app takes it at its next pass.
pub fn set(app: &str, on: bool) -> Result<(), String> {
    set_in(&base(), app, on)
}

/// `set` in a Burrow Bubble folder given, for an app's tests.
pub fn set_in(base: &Path, app: &str, on: bool) -> Result<(), String> {
    if switch_in(base, app) == Some(on) {
        return Ok(());
    }
    write_atomic(&base.join("apps").join(app).join("sync"), if on { "on\n" } else { "off\n" })
}

/// How a pass went: when it ended, and what it said or its error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Last {
    pub at: SystemTime,
    pub result: Result<String, String>,
}

/// Notes how a pass went, for Welcome. Nothing is noted on a computer that isn't paired, and a
/// note that can't be written is let go: the pass still happened.
pub fn note(app: &str, part: Part, result: &Result<String, String>) {
    let base = base();
    if base.join("connection").exists() {
        note_in(&base, app, part, result, SystemTime::now());
    }
}

fn note_in(base: &Path, app: &str, part: Part, result: &Result<String, String>, at: SystemTime) {
    let secs = at.duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let (ok, line) = match result {
        Ok(s) => (true, s.as_str()),
        Err(e) => (false, e.as_str()),
    };
    let _ = write_atomic(&base.join("apps").join(app).join(part.file()), &format!("at={secs}\nok={ok}\nline={}\n", line.replace('\n', " ")));
}

/// How the app's last pass of that sync went, if it has noted one.
pub fn last(app: &str, part: Part) -> Option<Last> {
    last_in(&base(), app, part)
}

fn last_in(base: &Path, app: &str, part: Part) -> Option<Last> {
    let text = std::fs::read_to_string(base.join("apps").join(app).join(part.file())).ok()?;
    let get = |k: &str| text.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix('='));
    let at = SystemTime::UNIX_EPOCH + Duration::from_secs(get("at")?.parse().ok()?);
    let line = get("line").unwrap_or_default().to_string();
    Some(Last { at, result: if get("ok") == Some("true") { Ok(line) } else { Err(line) } })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("rivet-apps-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn an_app_writes_its_switch_once_paired_and_reads_it_after() {
        let base = folder("claim");
        assert!(claim_in(&base, "rivet-bookmarks", true, false));
        assert!(!base.exists(), "nothing written on a computer that isn't paired");
        assert_eq!(switch_in(&base, "rivet-bookmarks"), None);

        assert!(claim_in(&base, "rivet-bookmarks", true, true), "the first ask keeps how the app behaved");
        assert_eq!(switch_in(&base, "rivet-bookmarks"), Some(true));
        set_in(&base, "rivet-bookmarks", false).unwrap();
        assert!(!claim_in(&base, "rivet-bookmarks", true, true), "the switch wins over what the app did before");
        assert_eq!(std::fs::read_to_string(base.join("apps/rivet-bookmarks/sync")).unwrap(), "off\n");
        assert_eq!(switch_in(&base, "rivet-notes"), None, "each app has its own");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn each_sync_notes_its_own_last_pass() {
        let base = folder("last");
        let then = SystemTime::UNIX_EPOCH + Duration::from_secs(1_764_700_000);
        assert_eq!(last_in(&base, "rivet-notes", Part::Data), None);
        note_in(&base, "rivet-notes", Part::Data, &Ok("Up to date.".into()), then);
        note_in(&base, "rivet-notes", Part::Settings, &Err("The server can't be reached: timeout\nafter 10 s".into()), then);
        assert_eq!(last_in(&base, "rivet-notes", Part::Data), Some(Last { at: then, result: Ok("Up to date.".into()) }));
        assert_eq!(last_in(&base, "rivet-notes", Part::Settings).unwrap().result, Err("The server can't be reached: timeout after 10 s".to_string()));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn an_app_that_never_wrote_its_switch_shows_how_it_behaved_before() {
        assert!(!BOOKMARKS.data.unwrap().default, "bookmarks sync was off until turned on");
        assert!(NOTES.data.unwrap().default && CALENDAR.data.unwrap().default, "vaults and calendars synced before there was a switch");
        for a in ALL {
            assert!(a.data.is_some() || a.settings, "{} syncs something", a.name);
        }
    }
}
