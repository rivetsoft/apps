//! Plugins: programs that add to the shell. A plugin is a folder with a `plugin.conf` and a
//! program (in any language); the shell runs the program and shows what it says as a panel
//! item ("plugin:ID" in a panel's zones), with a menu when it gives one, and tells it what
//! happens (clicks, and the shell's events: see `EVENTS`). The same events run the person's
//! own commands (hooks: `hook.EVENT=command` in the settings file).
//!
//! Folders looked in: the shell's own (`share/rivet-shell/plugins` beside the program, when
//! that isn't the person's own plugins folder, and in the system's data folders), the copy a
//! user install keeps (`~/.local/share/rivet-shell/included`), then the person's
//! (`~/.local/share/rivet-shell/plugins`: installed from the list, or put there by hand). A
//! plugin runs only once it's turned on in Settings.
//!
//! Only Disk Space comes with the shell. The other official plugins are in rivetsoft/plugins and
//! installed from the list (`MOVED`); an older shell's copy of one that's turned on is kept.
//!
//! `plugin.conf` (key=value lines):
//!   name=Disk Space          what people see
//!   description=…            a line about it
//!   author=…  version=…
//!   exec=./disk.sh           the program, from the plugin's folder
//!   mode=poll | stream       poll (the default): run every `interval` seconds, and again for
//!                            each event; stream: started once, kept running
//!   interval=30              seconds between runs (poll)
//!   events=lock,unlock       the shell's events it's told of (besides its own clicks)
//!   keyword=ftp              `@ftp` in the launcher shows only its entries
//!   requires=rivet-ftp|Rivet FTP
//!                            the program it needs, and its name: without it the plugin
//!                            doesn't run, and Settings says what it needs
//!   setting.vault=folder|Vault|The folder to show
//!                            a setting of its own, shown under it in Settings: its kind
//!                            (folder, text or toggle), label and hint. The program finds
//!                            the value in its environment (`RIVET_SET_VAULT`), and is
//!                            started again when it changes
//!
//! What a plugin says (poll: its whole output; stream: a line at a time) is a JSON object:
//!   {"text":"42%","icon":"drive-harddisk","tooltip":"…","state":"warning","hidden":false,
//!    "badge":true,
//!    "menu":[{"id":"home","label":"/home","sub":"12 GB free"},{"heading":true,"label":"Tasks"}],
//!    "launcher":[{"id":"new","label":"New Note","sub":"In Notes","icon":"…","query":true,
//!                 "scoped":false}],
//!    "notify":{"summary":"…","body":"…"}, "run":"launcher"}
//! every key optional; keys left out keep what they were (stream) or are empty (poll). `run`
//! is a `rivet-shell msg` command. A poll plugin may print plain text instead: the first line
//! is the text, the second the tooltip, the third the state (normal, accent, warning, danger).
//!
//! What a plugin is told: poll plugins in the environment (`RIVET_EVENT=click`,
//! `RIVET_BUTTON=left`…), stream plugins as a JSON line on their input
//! (`{"event":"click","button":"left"}`). Its own events: `start`, `poll`, `click` (button:
//! left, middle, right), `scroll` (direction: up, down), `menu` (id: the row clicked),
//! `launch` (id: its launcher entry chosen; query: what was typed, for an entry with `query`).
//!
//! API 2 (`shell_api=2` in plugin.conf): a `popup` of its own drawn from a tree of nodes
//! (`plugin_view`), `slots` in the shell's menus (`SLOT_MENUS`), and calls to the shell's
//! services (a line with `call`, answered on its input as `{"reply":ID,…}`: `plugin_calls`).
//! An older plugin is spoken to as before; one written for a newer API than the shell's isn't run.

use rivet_i18n::t;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The plugin API the shell speaks, newest and oldest: a plugin's `shell_api=` within them runs.
pub const API: u32 = 2;
pub const API_MIN: u32 = 1;

/// The shell's menus a plugin can put entries in (`slots`), with what each entry's event says.
/// The longest a plugin's entry in a menu (or its submenu's name) may be, in characters.
pub const SLOT_LABEL: usize = 60;

pub const SLOT_MENUS: &[(&str, &str)] = &[("rivet", "The app menu item's Rivet menu; `under` makes a submenu"), ("power", "The power menu, in its List style"), ("app", "An app's right-click menu in the launcher, the dock and plugins' popups; told the `app`")];

/// The shell's events: name, what it is, and what comes with it. Plugins that list one in
/// `events=` are told of it, and a hook can be set for each.
pub const EVENTS: &[(&str, &str, &str)] = &[
    ("start", "The shell started", ""),
    ("lock", "The screen is being locked", ""),
    ("unlock", "The screen was unlocked", ""),
    ("idle", "An idle step was reached", "stage: dim, lock, screen-off, suspend"),
    ("active", "Someone came back after idle", "stage"),
    ("wallpaper", "The wallpaper changed", "path"),
    ("colors", "The desktop's colors were remade", ""),
    ("style", "The style switched between dark and light", "mode: dark, light"),
    ("notification", "A notification arrived", "app, summary, body, urgency"),
    ("dnd", "Do Not Disturb turned on or off", "on: true, false"),
    ("workspace", "The active workspace changed", "key, name"),
    ("media", "What's playing changed", "title, artist, player, playing"),
    ("month", "The calendar shows a month (it opened, or moved to another)", "from, to: the first day it shows and the day after the last"),
];

/// Something that happened: its name and what comes with it.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Event {
    pub name: String,
    pub data: Vec<(String, String)>,
}

impl Event {
    pub fn new(name: &str, data: &[(&str, &str)]) -> Event {
        Event { name: name.to_string(), data: data.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect() }
    }
    /// As a stream plugin reads it.
    pub fn json(&self) -> String {
        let mut m = serde_json::Map::new();
        m.insert("event".into(), self.name.clone().into());
        for (k, v) in &self.data {
            m.insert(k.clone(), v.clone().into());
        }
        serde_json::Value::Object(m).to_string()
    }
    /// As a poll plugin, or a hook, finds it in its environment.
    pub fn env(&self) -> Vec<(String, String)> {
        let mut e = vec![("RIVET_EVENT".to_string(), self.name.clone())];
        e.extend(self.data.iter().map(|(k, v)| (format!("RIVET_{}", k.to_uppercase().replace('-', "_")), v.clone())));
        e
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Manifest {
    /// Its folder's name: what "plugin:ID" names.
    pub id: String,
    pub dir: PathBuf,
    pub name: String,
    pub description: String,
    pub author: String,
    pub version: String,
    pub exec: String,
    pub stream: bool,
    pub interval: u32,
    pub events: Vec<String>,
    /// From the shell's own folders (else the person's).
    pub official: bool,
    /// Its own settings, shown under it in Settings.
    pub settings: Vec<Setting>,
    /// Its word in the launcher: `@word` there shows only its entries.
    pub keyword: String,
    /// The program it needs (an app's), and that app's name.
    pub requires: Option<Requires>,
    /// The shell's plugin API it's written for: `shell_api=` (1 when it doesn't say; one that
    /// isn't a number is too new, as an `api=` that isn't one is for the apps).
    pub api: u32,
    /// What it may ask the shell for (`permissions=`, the shell's names in it: `SHELL_PERMISSIONS`).
    pub permissions: Vec<String>,
    /// Where its item goes when it's turned on and no panel has it yet: `start` or `end` of the
    /// first panel (empty: nowhere until the person adds it).
    pub place: String,
}

/// A program a plugin needs, usually the app whose plugin it is.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Requires {
    pub program: String,
    pub name: String,
}

impl Requires {
    /// `program|Name` (the name is the program's when left out).
    pub fn parse(v: &str) -> Option<Requires> {
        let (program, name) = v.split_once('|').unwrap_or((v, ""));
        let program = program.trim();
        if program.is_empty() || program.contains(['/', ' ']) {
            return None;
        }
        let name = Some(name.trim()).filter(|n| !n.is_empty()).unwrap_or(program);
        Some(Requires { program: program.to_string(), name: name.to_string() })
    }

    /// Is its program here: beside the shell's own, or on the PATH?
    pub fn here(&self) -> bool {
        program_here(&self.program)
    }
}

/// A program beside the shell's own (another Rivet app's), or on the PATH.
pub fn program_here(prog: &str) -> bool {
    use std::os::unix::fs::PermissionsExt;
    let runs = |p: &Path| std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0);
    let beside = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join(prog)));
    beside.is_some_and(|b| runs(&b)) || std::env::var_os("PATH").is_some_and(|path| std::env::split_paths(&path).any(|d| runs(&d.join(prog))))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SettingKind {
    #[default]
    Text,
    Folder,
    Toggle,
}

/// A setting a plugin asks for: `setting.KEY=kind|Label|Hint`.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Setting {
    pub key: String,
    pub kind: SettingKind,
    pub label: String,
    pub hint: String,
}

/// The values of plugins' settings: (plugin, key, value).
pub type Values = Vec<(String, String, String)>;

/// The key of the shell's own setting for a plugin's panel icon: in its colours, or one colour.
pub const ICON_COLOR: &str = "_icon";

/// One plugin's values, as its program's environment has them (`RIVET_SET_KEY`).
fn env_of(values: &Values, id: &str) -> Vec<(String, String)> {
    // Keys starting with `_` are the shell's own for the plugin (its icon's colour).
    values.iter().filter(|(p, k, _)| p == id && !k.starts_with('_')).map(|(_, k, v)| (format!("RIVET_SET_{}", k.to_uppercase().replace('-', "_")), v.clone())).collect()
}

impl Manifest {
    pub fn parse(id: &str, dir: &Path, official: bool, text: &str) -> Option<Manifest> {
        let mut m = Manifest { id: id.to_string(), dir: dir.to_path_buf(), name: id.to_string(), interval: 30, official, api: 1, ..Default::default() };
        let mut bad_api = false;
        for line in text.lines() {
            let line = line.trim();
            if line.starts_with('#') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else { continue };
            let v = v.trim();
            match k.trim() {
                "name" => m.name = v.to_string(),
                "description" => m.description = v.to_string(),
                "author" => m.author = v.to_string(),
                "version" => m.version = v.to_string(),
                "exec" => m.exec = v.to_string(),
                "mode" => m.stream = v == "stream",
                "interval" => m.interval = v.parse::<u32>().unwrap_or(30).clamp(1, 86_400),
                "keyword" => m.keyword = v.trim_start_matches('@').to_lowercase().chars().filter(|c| c.is_alphanumeric() || *c == '-').collect(),
                "events" => m.events = v.split(',').map(str::trim).filter(|x| !x.is_empty()).map(String::from).collect(),
                "requires" => m.requires = Requires::parse(v),
                "shell_api" => m.api = v.parse::<u32>().unwrap_or(u32::MAX).max(1),
                // The apps' API: its number is theirs, but one that isn't a number is no plugin
                // anyone can run, here or there.
                "api" => bad_api |= v.parse::<u32>().is_err(),
                "permissions" => {
                    for p in v.split(',').map(str::trim) {
                        if rivet_ext::manifest::SHELL_PERMISSIONS.contains(&p) && !m.permissions.iter().any(|x| x == p) {
                            m.permissions.push(p.to_string());
                        }
                    }
                }
                "place" => m.place = if matches!(v, "start" | "end") { v.to_string() } else { String::new() },
                k => {
                    if let Some(key) = k.strip_prefix("setting.").filter(|x| !x.is_empty() && x.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')) {
                        let mut parts = v.splitn(3, '|').map(str::trim);
                        let kind = match parts.next().unwrap_or("") {
                            "folder" => SettingKind::Folder,
                            "toggle" => SettingKind::Toggle,
                            _ => SettingKind::Text,
                        };
                        let label = parts.next().filter(|l| !l.is_empty()).unwrap_or(key).to_string();
                        m.settings.push(Setting { key: key.to_string(), kind, label, hint: parts.next().unwrap_or("").to_string() });
                    }
                }
            }
        }
        // A plugin that comes with the shell speaks the person's language where its words are
        // the shell's: its name and description, while they're the ones it ships with.
        if BUNDLED.iter().any(|s| s.id == id) {
            for (field, key) in [(&mut m.name, "name"), (&mut m.description, "description")] {
                let msg = format!("plugin-{id}-{key}");
                if crate::I18N.english(&msg) == Some(field.as_str()) {
                    *field = crate::I18N.get(&msg).unwrap_or_default().to_string();
                }
            }
        }
        if bad_api {
            m.api = u32::MAX;
        }
        (!m.exec.is_empty()).then_some(m)
    }

    /// Written for a plugin API newer than this shell's: it isn't run, and Settings says so.
    pub fn too_new(&self) -> bool {
        !(API_MIN..=API).contains(&self.api)
    }

    /// The app it needs, when that isn't here: its name.
    pub fn needs(&self) -> Option<&str> {
        self.requires.as_ref().filter(|r| !r.here()).map(|r| r.name.as_str())
    }

    /// The program to run: a path from the plugin's folder, else a program beside the shell's
    /// own (another Rivet app's), else a command.
    fn command(&self, set: &[(String, String)]) -> Command {
        let mut parts = self.exec.split_whitespace();
        let prog = parts.next().unwrap_or_default();
        let local = self.dir.join(prog);
        let beside = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join(prog))).filter(|p| p.is_file());
        let mut c = match beside {
            _ if prog.contains('/') || local.is_file() => Command::new(local),
            Some(b) => Command::new(b),
            None => Command::new(prog),
        };
        c.args(parts).current_dir(&self.dir).env("RIVET_PLUGIN", &self.id).env("RIVET_PLUGIN_DIR", &self.dir).envs(set.iter().cloned());
        c
    }
}

/// The person's plugins folder.
pub fn user_dir() -> PathBuf {
    rivet_xdg::places::data_home().join("rivet-shell/plugins")
}

/// Where a user install keeps the plugins that come with the shell. The prefix beside
/// `~/.local/bin` is the person's own plugins folder, so the shell's cannot go there.
pub fn included_dir() -> PathBuf {
    rivet_xdg::places::data_home().join("rivet-shell/included")
}

/// True when `path` is the person's plugins folder (a user install's prefix share is that
/// folder, and marking it official would hide Remove on a plugin they added).
fn is_persons(path: &Path) -> bool {
    let user = user_dir();
    if path == user {
        return true;
    }
    let canon = |p: &Path| std::fs::canonicalize(p).ok();
    match (canon(path), canon(&user)) {
        (Some(a), Some(b)) => a == b,
        _ => false,
    }
}

/// An official folder, unless it is the person's own.
fn push_own(d: &mut Vec<(PathBuf, bool)>, path: PathBuf) {
    if !is_persons(&path) {
        d.push((path, true));
    }
}

/// A file that ships beside a plugin's `plugin.conf` (Disk Space's script).
struct ShipFile {
    name: &'static str,
    body: &'static str,
}

/// A plugin that ships with the shell, written out when an install didn't put it where the shell looks.
struct Ship {
    id: &'static str,
    conf: &'static str,
    files: &'static [ShipFile],
}

const BUNDLED: &[Ship] = &[Ship { id: "disk", conf: include_str!("../data/plugins/disk/plugin.conf"), files: &[ShipFile { name: "disk.sh", body: include_str!("../data/plugins/disk/disk.sh") }] }, Ship { id: "start-menu", conf: include_str!("../data/plugins/start-menu/plugin.conf"), files: &[] }];

/// The official plugins that came with Rivet Shell 0.6 and earlier, and are now in
/// rivetsoft/plugins, installed from the list.
pub const MOVED: &[&str] = &["1password", "bookmarks", "calendar", "color", "contacts", "edit", "ftp", "mail", "notes", "recap"];

/// The apps the moved app plugins need, as their releases in the list name them: an older
/// shell's copy doesn't, so the kept copy is told.
const MOVED_REQUIRES: &[(&str, &str)] = &[
    ("bookmarks", "rivet-bookmarks|Rivet Bookmarks"),
    ("calendar", "rivet-calendar|Rivet Calendar"),
    ("color", "rivet-color|Rivet Color"),
    ("contacts", "rivet-contacts|Rivet Contacts"),
    ("edit", "rivet-edit|Rivet Edit"),
    ("ftp", "rivet-ftp|Rivet FTP"),
    ("mail", "rivet-mail|Rivet Mail"),
    ("notes", "rivet-notes|Rivet Notes"),
    ("recap", "rivet-recap|Rivet Recap"),
];

/// An older shell's copies of the plugins that moved, in `included`: one that's turned on (`on`)
/// moves to the person's folder `user` (unless one is there already), so it keeps working,
/// offline too, until the list's release takes its place; the rest go. The ids moved.
pub fn keep_moved(included: &Path, user: &Path, on: &[String]) -> Vec<String> {
    let mut kept = Vec::new();
    for id in MOVED {
        let old = included.join(id);
        if !old.join("plugin.conf").is_file() {
            continue;
        }
        let to = user.join(id);
        if on.iter().any(|p| p == id) && to.symlink_metadata().is_err() {
            let moved = std::fs::create_dir_all(user).and_then(|_| std::fs::rename(&old, &to));
            if moved.is_ok() {
                if let Some((_, req)) = MOVED_REQUIRES.iter().find(|(m, _)| m == id) {
                    let conf = to.join("plugin.conf");
                    let text = std::fs::read_to_string(&conf).unwrap_or_default();
                    if !text.lines().any(|l| l.trim_start().starts_with("requires=")) {
                        let nl = if text.ends_with('\n') || text.is_empty() { "" } else { "\n" };
                        let _ = std::fs::write(&conf, format!("{text}{nl}requires={req}\n"));
                    }
                }
                kept.push(id.to_string());
                continue;
            }
            // Never lose it: left where it is, and the shell still finds it there.
            eprintln!("rivet-shell: couldn't move {} to {}", old.display(), to.display());
            continue;
        }
        let _ = std::fs::remove_dir_all(&old);
    }
    kept
}

fn write_if_changed(path: &Path, body: &str, exec: bool) -> std::io::Result<()> {
    if std::fs::read_to_string(path).ok().as_deref() != Some(body) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, body)?;
    }
    if exec {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = std::fs::metadata(path)?.permissions();
        if perms.mode() & 0o111 == 0 {
            perms.set_mode(perms.mode() | 0o755);
            std::fs::set_permissions(path, perms)?;
        }
    }
    Ok(())
}

/// Put the shell's plugins in `into`. A file already the same is left alone.
pub fn install_bundled(into: &Path) -> std::io::Result<()> {
    for ship in BUNDLED {
        let dir = into.join(ship.id);
        write_if_changed(&dir.join("plugin.conf"), ship.conf, false)?;
        for file in ship.files {
            write_if_changed(&dir.join(file.name), file.body, true)?;
        }
    }
    Ok(())
}

/// Write the shell's plugins into the user install's folder, and keep the turned-on ones that
/// moved to the list (`keep_moved`), once per process. Tests don't: they would touch the
/// person's real folders.
fn seed_bundled() {
    if cfg!(test) {
        return;
    }
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let on = std::fs::read_to_string(crate::config::path()).map(|t| crate::config::Settings::from_text(&t).plugins).unwrap_or_default();
        let kept = keep_moved(&included_dir(), &user_dir(), &on);
        if !kept.is_empty() {
            eprintln!("rivet-shell: kept {} in {} until the plugin list's release replaces it", kept.join(", "), user_dir().display());
        }
        let _ = install_bundled(&included_dir());
    });
}

/// True when `path` is a folder only this person or the system can put things in. The checkout's
/// folder is a path from wherever the shell was built, looked in before the person's own
/// plugins: on another computer that path may be free for anyone to make (a build under /tmp, or
/// in a home folder that's someone else's here), and what's in it would run as this person.
fn own_folder(path: &Path) -> bool {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    // SAFETY: geteuid has no arguments and can't fail.
    let me = unsafe { libc::geteuid() };
    std::fs::metadata(path).is_ok_and(|m| m.is_dir() && (m.uid() == me || m.uid() == 0) && m.permissions().mode() & 0o022 == 0)
}

/// Where plugins are looked for, and whether each is the shell's own.
pub fn dirs() -> Vec<(PathBuf, bool)> {
    let mut d: Vec<(PathBuf, bool)> = Vec::new();
    // Checks, and plugins being written: RIVET_SHELL_PLUGINS=folder.
    if let Ok(p) = std::env::var("RIVET_SHELL_PLUGINS") {
        d.push((PathBuf::from(p), false));
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(prefix) = exe.parent().and_then(Path::parent)
    {
        push_own(&mut d, prefix.join("share/rivet-shell/plugins"));
    }
    // A checkout: the plugins beside the source, when that folder is still there. A release
    // binary's path isn't, so this adds nothing for an install.
    let source = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/data/plugins"));
    if own_folder(&source) {
        push_own(&mut d, source);
    }
    let sys = std::env::var("XDG_DATA_DIRS").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    for s in sys.split(':') {
        push_own(&mut d, PathBuf::from(s).join("rivet-shell/plugins"));
    }
    push_own(&mut d, included_dir());
    d.push((user_dir(), false));
    let mut seen = Vec::new();
    d.retain(|(p, _)| {
        let new = !seen.contains(p);
        seen.push(p.clone());
        new
    });
    d
}

/// Every plugin installed, by name; the first folder with an id wins.
pub fn found() -> Vec<Manifest> {
    seed_bundled();
    let mut out: Vec<Manifest> = Vec::new();
    for (dir, official) in dirs() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let path = e.path();
            let Some(id) = path.file_name().and_then(|n| n.to_str()).map(String::from) else { continue };
            if out.iter().any(|m| m.id == id) || id.contains([',', ';', '=', '+', '/']) {
                continue;
            }
            if let Ok(text) = std::fs::read_to_string(path.join("plugin.conf"))
                && let Some(m) = Manifest::parse(&id, &path, official, &text)
            {
                out.push(m);
            }
        }
    }
    out.sort_by_key(|m| m.name.to_lowercase());
    out
}

static CACHE: Mutex<Option<(Instant, Vec<Manifest>)>> = Mutex::new(None);

/// Read the folders again next time: a plugin was installed or removed.
pub fn forget_found() {
    if let Ok(mut c) = CACHE.lock() {
        *c = None;
    }
}

/// `found`, read at most every couple of seconds (for what's drawn every frame).
pub fn found_cached() -> Vec<Manifest> {
    let Ok(mut c) = CACHE.lock() else { return found() };
    match &*c {
        Some((at, list)) if at.elapsed() < Duration::from_secs(2) => list.clone(),
        _ => {
            let list = found();
            *c = Some((Instant::now(), list.clone()));
            list
        }
    }
}

/// How an item's text is coloured.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum State {
    #[default]
    Normal,
    Accent,
    Warning,
    Danger,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct MenuRow {
    pub id: String,
    pub label: String,
    pub sub: String,
    /// A title over the rows after it (a line, when it has no label), not a row to click.
    pub heading: bool,
    /// An icon's name, or a picture's path.
    pub icon: String,
    /// A task's box before the label: ' ' (to do), '/' (started) or 'x' (done).
    pub mark: Option<char>,
    /// The colour of its second line.
    pub state: State,
    /// In weaker text (a note more than a thing).
    pub quiet: bool,
    /// Rows of its own: clicking it shows them in the menu's place, with a way back.
    pub rows: Vec<MenuRow>,
}

/// A menu's rows as a plugin gave them. A row's own `menu` is read one level down, no deeper.
pub fn menu_rows(rows: &[serde_json::Value], depth: usize) -> Vec<MenuRow> {
    let f = |r: &serde_json::Value, k: &str| r.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let b = |r: &serde_json::Value, k: &str| r.get(k).and_then(|x| x.as_bool()).unwrap_or(false);
    rows.iter()
        .take(60)
        .map(|r| MenuRow {
            id: f(r, "id"),
            label: f(r, "label"),
            sub: f(r, "sub"),
            heading: b(r, "heading"),
            icon: f(r, "icon"),
            mark: f(r, "mark").chars().next().map(|c| c.to_ascii_lowercase()).filter(|c| matches!(c, ' ' | '/' | 'x')),
            state: state(&f(r, "state")),
            quiet: b(r, "quiet"),
            rows: if depth == 0 { r.get("menu").and_then(|x| x.as_array()).map(|x| menu_rows(x, 1)).unwrap_or_default() } else { Vec::new() },
        })
        .filter(|r| !r.label.is_empty() || r.heading)
        .collect()
}

/// An entry a plugin puts in the launcher.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct LaunchRow {
    pub id: String,
    pub label: String,
    pub sub: String,
    pub icon: String,
    /// It takes what's typed: it shows for any search, and is told the words.
    pub query: bool,
    /// Only under the plugin's own word (`@notes plan`), not in an ordinary search.
    pub scoped: bool,
}

/// An event a plugin gives the shell's calendar: on a day (an event over several days comes
/// once for each), with its time on that day (empty: all day, or carried over from the day
/// before) and its calendar's colour.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct DayEvent {
    pub id: String,
    pub day: Option<chrono::NaiveDate>,
    pub title: String,
    pub time: String,
    pub color: Option<[u8; 3]>,
    /// Its online meeting's link, for a Join button (empty: none).
    pub join: String,
    /// The meeting's service, for the button's tooltip ("Google Meet").
    pub service: String,
}

/// An entry a plugin puts in one of the shell's menus (`SLOT_MENUS`): which, the submenu it
/// goes under (empty: none), and what it's called. Choosing it tells the plugin `slot` with the
/// menu and the id.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Slot {
    pub menu: String,
    pub under: String,
    pub id: String,
    pub label: String,
    pub icon: String,
    /// In an app's menu: only for these apps (None: every app), and never for these.
    pub only: Option<Vec<String>>,
    pub except: Vec<String>,
}

impl Slot {
    /// Whether it shows in an app's menu for `app` (a desktop id without `.desktop`).
    pub fn for_app(&self, app: &str) -> bool {
        let is = |x: &String| x.trim_end_matches(".desktop") == app;
        self.only.as_ref().is_none_or(|o| o.iter().any(is)) && !self.except.iter().any(is)
    }
}

/// What a plugin shows on the panel, and in its menu.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Item {
    /// The plugin's name (for its menu's title and hover text).
    pub name: String,
    /// The plugin's word in the launcher (from its plugin.conf).
    pub keyword: String,
    pub text: String,
    /// An icon's name in the icon theme, or a picture's path.
    pub icon: String,
    pub tooltip: String,
    pub state: State,
    pub hidden: bool,
    /// A dot on the item: something wants attention.
    pub badge: bool,
    pub menu: Vec<MenuRow>,
    pub launcher: Vec<LaunchRow>,
    /// Events for the shell's calendar, for the month it shows (it's told which: `month`).
    pub events: Vec<DayEvent>,
    /// It has said `events` at least once: it's a calendar, even in a month with none.
    pub calendar: bool,
    /// It stopped and couldn't be started again.
    pub failed: bool,
    /// The API it speaks (from its plugin.conf).
    pub api: u32,
    /// API 2: its own popup, opened by its item instead of `menu`.
    pub popup: Option<crate::plugin_view::View>,
    /// API 2: its entries in the shell's menus.
    pub slots: Vec<Slot>,
    /// What it may ask the shell for (from its plugin.conf).
    pub permissions: Vec<String>,
    /// It comes with the shell: its entries in the shell's menus need no name after them.
    pub official: bool,
}

impl Item {
    /// What one of its entries reads as in the shell's menus: a plugin's own after its name, so
    /// its "Shut Down" never passes for the shell's.
    pub fn slot_label(&self, s: &Slot) -> String {
        if self.official { s.label.clone() } else { t!("plugin-slot-from", label = s.label.as_str(), plugin = self.name.as_str()).to_string() }
    }
}

/// The plugins' items, by plugin id.
pub type Items = Vec<(String, Item)>;

pub fn item<'a>(items: &'a Items, id: &str) -> Option<&'a Item> {
    items.iter().find(|(i, _)| i == id).map(|(_, it)| it)
}

/// Every plugin's entries in one of the shell's menus, in the plugins' order: the plugin, the
/// entry's label, and the event that tells it (with `more`, such as the app a menu is for).
pub fn slots_in(items: &Items, menu: &str, more: &[(&str, &str)]) -> Vec<(String, String, Event)> {
    let mut out = Vec::new();
    for (pid, it) in items.iter().filter(|(_, it)| !it.failed) {
        let app = more.iter().find(|(k, _)| *k == "app").map(|(_, v)| *v);
        for s in it.slots.iter().filter(|s| s.menu == menu && app.is_none_or(|a| s.for_app(a))) {
            let mut d = vec![("menu", menu), ("id", s.id.as_str())];
            d.extend_from_slice(more);
            out.push((pid.clone(), it.slot_label(s), Event::new("slot", &d)));
        }
    }
    out
}

/// What a plugin said, taken into its item; what it asked for besides comes back.
#[derive(Debug, PartialEq, Default)]
pub struct Asks {
    pub notify: Option<(String, String)>,
    pub run: Option<String>,
}

/// Take a plugin's message into `item`. `fresh`: keys left out are emptied (a poll plugin's
/// whole answer) rather than kept (a stream plugin's update).
pub fn take(item: &mut Item, text: &str, fresh: bool) -> Asks {
    let text = text.trim();
    let mut asks = Asks::default();
    let (name, keyword, api) = (std::mem::take(&mut item.name), std::mem::take(&mut item.keyword), item.api);
    if fresh {
        *item = Item::default();
    }
    (item.name, item.keyword, item.api) = (name, keyword, api);
    let Some(v) = text.starts_with('{').then(|| serde_json::from_str::<serde_json::Value>(text).ok()).flatten() else {
        // Plain text: the text, its tooltip, its state.
        if !text.starts_with('{') {
            let mut lines = text.lines();
            item.text = lines.next().unwrap_or("").trim().to_string();
            item.tooltip = lines.next().unwrap_or("").trim().to_string();
            item.state = state(lines.next().unwrap_or(""));
        }
        return asks;
    };
    let s = |k: &str| v.get(k).and_then(|x| x.as_str().map(String::from).or_else(|| x.as_f64().map(|n| n.to_string())));
    if let Some(t) = s("text") {
        item.text = t.replace('\n', " ");
    }
    if let Some(t) = s("icon") {
        item.icon = t;
    }
    if let Some(t) = s("tooltip") {
        item.tooltip = t;
    }
    if let Some(t) = s("state") {
        item.state = state(&t);
    }
    if let Some(h) = v.get("hidden").and_then(|x| x.as_bool()) {
        item.hidden = h;
    }
    if let Some(rows) = v.get("menu").and_then(|x| x.as_array()) {
        item.menu = menu_rows(rows, 0);
    }
    if let Some(h) = v.get("badge").and_then(|x| x.as_bool()) {
        item.badge = h;
    }
    if let Some(rows) = v.get("launcher").and_then(|x| x.as_array()) {
        let f = |r: &serde_json::Value, k: &str| r.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
        let b = |r: &serde_json::Value, k: &str| r.get(k).and_then(|x| x.as_bool()).unwrap_or(false);
        item.launcher = rows.iter().take(400).map(|r| LaunchRow { id: f(r, "id"), label: f(r, "label"), sub: f(r, "sub"), icon: f(r, "icon"), query: b(r, "query"), scoped: b(r, "scoped") }).filter(|r| !r.label.is_empty() && !r.id.is_empty()).collect();
    }
    if let Some(rows) = v.get("events").and_then(|x| x.as_array()) {
        let f = |r: &serde_json::Value, k: &str| r.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
        item.calendar = true;
        item.events = rows
            .iter()
            .take(3000)
            .map(|r| DayEvent { id: f(r, "id"), day: chrono::NaiveDate::parse_from_str(&f(r, "day"), "%Y-%m-%d").ok(), title: f(r, "title"), time: f(r, "time"), color: hex(&f(r, "color")), join: Some(f(r, "join")).filter(|u| u.starts_with("https://")).unwrap_or_default(), service: f(r, "service") })
            .filter(|e| e.day.is_some() && !e.title.is_empty())
            .collect();
    }
    if item.api >= 2 {
        match v.get("popup") {
            Some(serde_json::Value::Null) => item.popup = None,
            Some(p) => item.popup = crate::plugin_view::parse(p),
            None => {}
        }
        if let Some(rows) = v.get("slots").and_then(|x| x.as_array()) {
            let f = |r: &serde_json::Value, k: &str| crate::plugin_view::cut(r.get(k).and_then(|x| x.as_str()).unwrap_or(""));
            item.slots = rows
                .iter()
                .take(40)
                .map(|r| {
                    let list = |k: &str| r.get(k).and_then(|x| x.as_array()).map(|a| a.iter().filter_map(|x| x.as_str()).take(500).map(crate::plugin_view::cut).collect::<Vec<_>>());
                    // A menu entry's words fit a menu row.
                    let short = |k: &str| f(r, k).chars().take(SLOT_LABEL).collect::<String>();
                    Slot { menu: f(r, "menu"), under: short("under"), id: f(r, "id"), label: short("label"), icon: f(r, "icon"), only: list("only"), except: list("except").unwrap_or_default() }
                })
                .filter(|s| !s.id.is_empty() && !s.label.is_empty() && SLOT_MENUS.iter().any(|(m, _)| *m == s.menu))
                .collect();
        }
    }
    if let Some(n) = v.get("notify") {
        let f = |k: &str| n.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
        let summary = n.as_str().map(String::from).unwrap_or_else(|| f("summary"));
        if !summary.is_empty() {
            asks.notify = Some((summary, f("body")));
        }
    }
    asks.run = s("run").filter(|r| !r.trim().is_empty());
    asks
}

/// `#rrggbb`.
fn hex(s: &str) -> Option<[u8; 3]> {
    let h = s.trim().strip_prefix('#')?;
    let n = |i: usize| u8::from_str_radix(h.get(i..i + 2)?, 16).ok();
    Some([n(0)?, n(2)?, n(4)?])
}

fn state(v: &str) -> State {
    match v.trim() {
        "accent" => State::Accent,
        "warning" => State::Warning,
        "danger" | "error" | "critical" => State::Danger,
        _ => State::Normal,
    }
}

/// Run a hook's command (a shell line), told of the event in its environment.
pub fn run_hook(cmd: &str, ev: &Event) {
    let mut c = Command::new("sh");
    c.args(["-c", cmd]).envs(ev.env()).stdin(Stdio::null());
    match c.spawn() {
        // Waited for, off to the side, so it doesn't stay a zombie.
        Ok(mut child) => {
            std::thread::spawn(move || {
                let _ = child.wait();
            });
        }
        Err(e) => eprintln!("rivet-shell: hook for {}: {e}", ev.name),
    }
}

enum Tell {
    Event(Event),
    /// A line as it's written: an answer to a call.
    Line(String),
    Stop,
}

/// A call a plugin made to the shell (API 2): the plugin, and what it said.
pub type Call = (String, serde_json::Value);

struct Running {
    manifest: Manifest,
    /// Its settings as it was started with them.
    set: Vec<(String, String)>,
    /// Set when it's stopped: what it still says is dropped (another run may have its place).
    retired: Arc<AtomicBool>,
    tx: Sender<Tell>,
}

/// The plugins that are on: their programs kept running, and what they show.
pub struct Plugins {
    items: Arc<Mutex<Items>>,
    calls: Arc<Mutex<Vec<Call>>>,
    generation: Arc<AtomicU64>,
    wake: Arc<dyn Fn() + Send + Sync>,
    running: Vec<Running>,
}

impl Plugins {
    pub fn new(wake: impl Fn() + Send + Sync + 'static) -> Plugins {
        Plugins { items: Default::default(), calls: Default::default(), generation: Default::default(), wake: Arc::new(wake), running: Vec::new() }
    }

    pub fn get(&self) -> Items {
        self.items.lock().map(|i| i.clone()).unwrap_or_default()
    }

    pub fn generation(&self) -> u64 {
        self.generation.load(Ordering::Relaxed)
    }

    /// The calls plugins made since last asked.
    pub fn take_calls(&self) -> Vec<Call> {
        self.calls.lock().map(|mut c| std::mem::take(&mut *c)).unwrap_or_default()
    }

    /// Answer a plugin's call: a line on its input (a stream plugin's; a poll plugin has none).
    pub fn reply(&self, id: &str, line: String) {
        if let Some(r) = self.running.iter().find(|r| r.manifest.id == id) {
            let _ = r.tx.send(Tell::Line(line));
        }
    }

    /// Start the plugins turned on that aren't running, stop the ones turned off (or changed,
    /// or gone).
    pub fn sync(&mut self, enabled: &[String], values: &Values) {
        let found = if enabled.is_empty() { Vec::new() } else { found() };
        // A release taken back never runs, whatever the settings say; nor does an app's plugin
        // without its app (it starts once the app is installed).
        let revoked = if found.iter().any(crate::plugin_store::removable) { crate::plugin_store::revoked() } else { Vec::new() };
        let want: Vec<&Manifest> = found.iter().filter(|m| enabled.contains(&m.id) && crate::plugin_store::revoked_why(m, &revoked).is_none() && m.needs().is_none() && !m.too_new()).collect();
        let mut changed = false;
        self.running.retain(|r| {
            let keep = want.iter().any(|m| **m == r.manifest && env_of(values, &m.id) == r.set);
            if !keep {
                r.retired.store(true, Ordering::Relaxed);
                let _ = r.tx.send(Tell::Stop);
                changed = true;
            }
            keep
        });
        if changed && let Ok(mut items) = self.items.lock() {
            items.retain(|(id, _)| want.iter().any(|m| &m.id == id) && self.running.iter().any(|r| &r.manifest.id == id));
        }
        for m in want {
            if self.running.iter().any(|r| r.manifest.id == m.id) {
                continue;
            }
            let (tx, rx) = mpsc::channel();
            let retired = Arc::new(AtomicBool::new(false));
            let shared = Shared { id: m.id.clone(), items: self.items.clone(), calls: self.calls.clone(), generation: self.generation.clone(), wake: self.wake.clone(), retired: retired.clone(), owed: Arc::new(AtomicUsize::new(0)), tx: tx.clone() };
            shared.update(|it| (it.name, it.keyword, it.api, it.permissions, it.official) = (m.name.clone(), m.keyword.clone(), m.api.min(API), m.permissions.clone(), m.official));
            let (man, set) = (m.clone(), env_of(values, &m.id));
            let theirs = set.clone();
            std::thread::spawn(move || if man.stream { stream(man, theirs, rx, shared) } else { poll(man, theirs, rx, shared) });
            self.running.push(Running { manifest: m.clone(), set, retired, tx });
            changed = true;
        }
        if changed {
            self.generation.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Tell one plugin of something (a click on its item).
    pub fn send(&self, id: &str, ev: Event) {
        if let Some(r) = self.running.iter().find(|r| r.manifest.id == id) {
            let _ = r.tx.send(Tell::Event(ev));
        }
    }

    /// Tell every plugin that asked to hear of this event.
    pub fn emit(&self, ev: &Event) {
        for r in self.running.iter().filter(|r| r.manifest.events.iter().any(|e| e == &ev.name)) {
            let _ = r.tx.send(Tell::Event(ev.clone()));
        }
    }

    pub fn stop(&mut self) {
        for r in self.running.drain(..) {
            let _ = r.tx.send(Tell::Stop);
        }
    }
}

impl Drop for Plugins {
    fn drop(&mut self) {
        self.stop();
    }
}

/// A plugin's place in what the shell shows.
struct Shared {
    id: String,
    items: Arc<Mutex<Items>>,
    calls: Arc<Mutex<Vec<Call>>>,
    generation: Arc<AtomicU64>,
    wake: Arc<dyn Fn() + Send + Sync>,
    retired: Arc<AtomicBool>,
    /// Its calls taken (and `busy` answers) not yet written to its input: one that doesn't read
    /// them can't make the shell keep more than twice `MOST_OWED`.
    owed: Arc<AtomicUsize>,
    /// Its input, for a `busy` answer.
    tx: Sender<Tell>,
}

/// The most calls a plugin may have waiting for their answers; more are answered `busy`, and
/// past twice as many, while it still reads none of it, dropped.
const MOST_OWED: usize = 32;

impl Shared {
    fn update(&self, f: impl FnOnce(&mut Item)) {
        if self.retired.load(Ordering::Relaxed) {
            return;
        }
        let changed = match self.items.lock() {
            Ok(mut items) => {
                let at = match items.iter().position(|(i, _)| i == &self.id) {
                    Some(at) => at,
                    None => {
                        items.push((self.id.clone(), Item::default()));
                        items.len() - 1
                    }
                };
                let before = items[at].1.clone();
                f(&mut items[at].1);
                items[at].1 != before
            }
            Err(_) => false,
        };
        if changed {
            self.generation.fetch_add(1, Ordering::Relaxed);
            (self.wake)();
        }
    }

    /// What the plugin said: its item, and what it asked for.
    fn said(&self, name: &str, text: &str, fresh: bool) {
        // API 2: a call to the shell, kept for its thread to answer; it changes nothing shown.
        if !fresh
            && text.trim_start().starts_with('{')
            && let Ok(v) = serde_json::from_str::<serde_json::Value>(text)
            && v.get("call").is_some_and(|c| c.is_string())
        {
            let api = self.items.lock().ok().and_then(|i| item(&i, &self.id).map(|it| it.api)).unwrap_or(1);
            if api >= 2 && !self.retired.load(Ordering::Relaxed) {
                let owed = self.owed.load(Ordering::Relaxed);
                if owed < MOST_OWED
                    && let Ok(mut c) = self.calls.lock()
                {
                    self.owed.fetch_add(1, Ordering::Relaxed);
                    c.push((self.id.clone(), v));
                } else if owed < 2 * MOST_OWED {
                    self.owed.fetch_add(1, Ordering::Relaxed);
                    let busy = serde_json::json!({"reply": v.get("id").cloned().unwrap_or(serde_json::Value::Null), "call": v.get("call").cloned().unwrap_or_default(), "error": "busy"});
                    let _ = self.tx.send(Tell::Line(busy.to_string()));
                }
                (self.wake)();
            }
            return;
        }
        let mut asks = Asks::default();
        self.update(|it| {
            asks = take(it, text, fresh);
            it.failed = false;
        });
        if let Some((summary, body)) = asks.notify {
            crate::sys::spawn("notify-send", &notify_args(name, &summary, &body));
        }
        if let Some(cmd) = asks.run
            && let Err(e) = crate::ipc::send(cmd.trim())
        {
            eprintln!("rivet-shell: plugin {}: {e}", self.id);
        }
    }

    fn gone(&self) {
        if self.retired.load(Ordering::Relaxed) {
            return;
        }
        if let Ok(mut items) = self.items.lock() {
            items.retain(|(i, _)| i != &self.id);
        }
        self.generation.fetch_add(1, Ordering::Relaxed);
        (self.wake)();
    }
}

/// notify-send's arguments for a plugin's notification. Its words come after `--`, so a summary
/// that starts with a dash is shown, not read as one of notify-send's options.
fn notify_args<'a>(name: &'a str, summary: &'a str, body: &'a str) -> [&'a str; 5] {
    ["-a", name, "--", summary, body]
}

/// The most a plugin may say at once: a poll plugin's whole answer, or one line of a stream
/// plugin's. More is dropped, so a plugin that never stops printing can't fill the shell's memory.
const MAX_SAID: u64 = 1 << 20;

/// Run a poll plugin and take what it prints. One that prints more than [MAX_SAID] is stopped.
fn output_capped(c: &mut Command) -> std::io::Result<Vec<u8>> {
    let mut child = c.stdout(Stdio::piped()).spawn()?;
    let mut out = Vec::new();
    let read = child.stdout.take().map(|o| o.take(MAX_SAID + 1).read_to_end(&mut out));
    let over = out.len() as u64 > MAX_SAID;
    if over {
        let _ = child.kill();
    }
    let _ = child.wait();
    match read {
        Some(Err(e)) => Err(e),
        _ if over => Err(std::io::Error::other("it printed more than 1 MB")),
        _ => Ok(out),
    }
}

/// A stream plugin's next line: None once its output ended, Some(None) for a line longer than
/// [MAX_SAID], which is skipped without being kept.
fn next_line(r: &mut impl BufRead) -> Option<Option<String>> {
    let mut buf = Vec::new();
    match r.by_ref().take(MAX_SAID).read_until(b'\n', &mut buf) {
        Ok(0) | Err(_) => return None,
        Ok(_) => {}
    }
    if buf.ends_with(b"\n") || (buf.len() as u64) < MAX_SAID {
        return Some(Some(String::from_utf8_lossy(&buf).into_owned()));
    }
    loop {
        let (end, used) = match r.fill_buf() {
            Ok(b) if !b.is_empty() => match b.iter().position(|c| *c == b'\n') {
                Some(i) => (true, i + 1),
                None => (false, b.len()),
            },
            _ => return None,
        };
        r.consume(used);
        if end {
            return Some(None);
        }
    }
}

/// A poll plugin: run now, every `interval`, and for each event; what it prints is its item.
fn poll(m: Manifest, set: Vec<(String, String)>, rx: Receiver<Tell>, shared: Shared) {
    let mut ev = Event::new("start", &[]);
    loop {
        let mut c = m.command(&set);
        c.envs(ev.env()).stdin(Stdio::null()).stderr(Stdio::inherit());
        match output_capped(&mut c) {
            Ok(out) => shared.said(&m.name, &String::from_utf8_lossy(&out), true),
            Err(e) => {
                eprintln!("rivet-shell: plugin {}: {e}", m.id);
                shared.update(|it| it.failed = true);
            }
        }
        // A poll plugin has no input to answer a call on: answers are dropped.
        let next = loop {
            match rx.recv_timeout(Duration::from_secs(m.interval as u64)) {
                Ok(Tell::Line(_)) => continue,
                other => break other,
            }
        };
        match next {
            Ok(Tell::Event(e)) => ev = e,
            Err(RecvTimeoutError::Timeout) => ev = Event::new("poll", &[]),
            Ok(Tell::Stop | Tell::Line(_)) | Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    shared.gone();
}

/// A stream plugin: kept running (started again when it stops, a few times a minute at
/// most); each line it prints updates its item, and events are written to it.
fn stream(m: Manifest, set: Vec<(String, String)>, rx: Receiver<Tell>, shared: Shared) {
    let mut starts: Vec<Instant> = Vec::new();
    let shared = Arc::new(shared);
    'run: loop {
        let now = Instant::now();
        starts.retain(|t| now.duration_since(*t) < Duration::from_secs(60));
        if starts.len() >= 5 {
            eprintln!("rivet-shell: plugin {} keeps stopping; left off", m.id);
            shared.update(|it| it.failed = true);
            // Still listening, so turning it off (or the shell quitting) ends this.
            loop {
                match rx.recv() {
                    Ok(Tell::Event(_) | Tell::Line(_)) => {}
                    _ => break 'run,
                }
            }
        }
        starts.push(now);
        let mut c = m.command(&set);
        c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::inherit());
        let mut child = match c.spawn() {
            Ok(c) => c,
            Err(e) => {
                eprintln!("rivet-shell: plugin {}: {e}", m.id);
                std::thread::sleep(Duration::from_secs(2));
                continue;
            }
        };
        let mut stdin = child.stdin.take();
        let done = Arc::new(AtomicBool::new(false));
        if let Some(out) = child.stdout.take() {
            let (sh, name, done) = (shared.clone(), m.name.clone(), done.clone());
            std::thread::spawn(move || {
                let mut out = BufReader::new(out);
                while let Some(line) = next_line(&mut out) {
                    match line {
                        Some(line) if !line.trim().is_empty() => sh.said(&name, &line, false),
                        Some(_) => {}
                        None => eprintln!("rivet-shell: plugin {name}: a line longer than 1 MB was skipped"),
                    }
                }
                done.store(true, Ordering::Relaxed);
            });
        }
        let mut tell = |line: &str| {
            if let Some(i) = stdin.as_mut() {
                let _ = writeln!(i, "{line}").and_then(|_| i.flush());
            }
        };
        tell(&if m.api >= 2 { Event::new("start", &[("api", &m.api.min(API).to_string())]) } else { Event::new("start", &[]) }.json());
        loop {
            match rx.recv_timeout(Duration::from_millis(500)) {
                Ok(Tell::Event(e)) => tell(&e.json()),
                Ok(Tell::Line(l)) => {
                    tell(&l);
                    if shared.owed.load(Ordering::Relaxed) > 0 {
                        shared.owed.fetch_sub(1, Ordering::Relaxed);
                    }
                }
                Err(RecvTimeoutError::Timeout) => {
                    if done.load(Ordering::Relaxed) || !matches!(child.try_wait(), Ok(None)) {
                        let _ = child.kill();
                        let _ = child.wait();
                        std::thread::sleep(Duration::from_secs(2));
                        continue 'run;
                    }
                }
                Ok(Tell::Stop) | Err(RecvTimeoutError::Disconnected) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    break 'run;
                }
            }
        }
    }
    shared.gone();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Real programs: a poll plugin run for its start and for a click, a stream plugin told of
    /// an event it asked for, and both gone once turned off.
    #[test]
    fn takes_settings_rows_and_launcher_entries() {
        let m = Manifest::parse("notes", Path::new("/p/notes"), true, "name=Notes\nkeyword=@Notes\nexec=rivet-notes shell-plugin\nsetting.vault=folder|Vault|The folder\nsetting.all=toggle|Every task\nsetting.bad key=text|x\nsetting.word=odd\n").unwrap();
        assert_eq!(m.settings.iter().map(|s| (s.key.as_str(), s.kind, s.label.as_str(), s.hint.as_str())).collect::<Vec<_>>(), [("vault", SettingKind::Folder, "Vault", "The folder"), ("all", SettingKind::Toggle, "Every task", ""), ("word", SettingKind::Text, "word", "")]);
        assert_eq!(m.keyword, "notes");
        let values: Values = vec![("notes".into(), "vault".into(), "/v".into()), ("other".into(), "x".into(), "1".into())];
        assert_eq!(env_of(&values, "notes"), [("RIVET_SET_VAULT".to_string(), "/v".to_string())]);
        let mut it = Item::default();
        take(&mut it, r#"{"badge":true,"menu":[{"heading":true,"label":"Tasks"},{"heading":true},{"id":"a","label":"Call","sub":"Today","mark":"/","state":"accent"},{"label":"Nothing","quiet":true},{"id":"x"}],"launcher":[{"id":"new","label":"New Note","query":true},{"label":"no id"}]}"#, false);
        assert!(it.badge);
        assert_eq!(it.menu.len(), 4);
        assert!(it.menu[0].heading && it.menu[1].heading && it.menu[1].label.is_empty());
        assert_eq!((it.menu[2].mark, it.menu[2].state, it.menu[3].quiet), (Some('/'), State::Accent, true));
        take(&mut it, r#"{"menu":[{"label":"Work","sub":"2 links","menu":[{"id":"a","label":"Docs","menu":[{"id":"deeper","label":"No"}]},{"id":"b","label":"Mail"}]},{"id":"c","label":"Plain"}]}"#, false);
        assert_eq!(it.menu[0].rows.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["a", "b"]);
        assert!(it.menu[0].rows[0].rows.is_empty(), "one level down, no deeper");
        assert!(it.menu[1].rows.is_empty());
        assert_eq!(it.launcher, [LaunchRow { id: "new".into(), label: "New Note".into(), query: true, ..Default::default() }]);
        // Left out later: kept.
        take(&mut it, r#"{"text":"2"}"#, false);
        assert!(it.badge && it.launcher.len() == 1);
    }

    #[test]
    fn takes_events_for_the_calendar() {
        let mut it = Item::default();
        assert!(!it.calendar);
        take(&mut it, r##"{"hidden":true,"events":[{"id":"a","day":"2026-11-24","title":"Lunch","time":"12:00","color":"#e0573f"},{"id":"b","day":"not a day","title":"x"},{"id":"c","day":"2026-11-25","title":""}]}"##, false);
        assert!(it.calendar && it.hidden);
        assert_eq!(it.events.len(), 1);
        assert_eq!(it.events[0].color, Some([0xe0, 0x57, 0x3f]));
        assert_eq!(it.events[0].day, chrono::NaiveDate::from_ymd_opt(2026, 11, 24));
        // A month with none: still a calendar.
        take(&mut it, r#"{"events":[]}"#, false);
        assert!(it.calendar && it.events.is_empty());
    }

    #[test]
    fn runs_plugins() {
        let root = std::env::temp_dir().join(format!("rivet-shell-plugins-{}", std::process::id()));
        let make = |id: &str, conf: &str, script: &str| {
            let d = root.join(id);
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join("plugin.conf"), conf).unwrap();
            // Written by another process: a program forked meanwhile by any thread here would
            // hold a copy of our handle until it runs its own, and running a file still open for
            // writing fails with "Text file busy". The writer's handle never leaves it.
            let ok = Command::new("sh").args(["-c", "printf '%s' \"$1\" > run.sh && chmod 755 run.sh", "sh", script]).current_dir(&d).status().unwrap();
            assert!(ok.success());
        };
        make("poller", "name=Poller\nexec=./run.sh\ninterval=600\n", "#!/bin/sh\necho \"$RIVET_EVENT $RIVET_BUTTON\"\necho tip\n");
        make("streamer", "name=Streamer\nexec=./run.sh\nmode=stream\nevents=lock\n", "#!/bin/sh\necho '{\"text\":\"up\",\"icon\":\"x\"}'\nwhile read -r line; do case \"$line\" in *lock*) echo '{\"text\":\"locked\"}';; esac; done\n");
        // SAFETY: only this test reads the variable.
        unsafe { std::env::set_var("RIVET_SHELL_PLUGINS", &root) };
        let mut p = Plugins::new(|| {});
        let none = Values::new();
        p.sync(&["poller".to_string(), "streamer".to_string(), "missing".to_string()], &none);
        let wait = |p: &Plugins, id: &str, text: &str| {
            let end = Instant::now() + Duration::from_secs(5);
            while Instant::now() < end {
                if item(&p.get(), id).is_some_and(|i| i.text == text) {
                    return true;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            false
        };
        assert!(wait(&p, "poller", "start"), "{:?}", p.get());
        assert_eq!(item(&p.get(), "poller").map(|i| (i.name.clone(), i.tooltip.clone())), Some(("Poller".into(), "tip".into())));
        p.send("poller", Event::new("click", &[("button", "left")]));
        assert!(wait(&p, "poller", "click left"), "{:?}", p.get());
        assert!(wait(&p, "streamer", "up"), "{:?}", p.get());
        // Not asked for: not told. Asked for: told, and the icon it gave before stays.
        p.emit(&Event::new("wallpaper", &[]));
        p.emit(&Event::new("lock", &[]));
        assert!(wait(&p, "streamer", "locked"), "{:?}", p.get());
        assert_eq!(item(&p.get(), "streamer").map(|i| i.icon.clone()), Some("x".into()));
        assert_eq!(item(&p.get(), "poller").map(|i| i.text.clone()), Some("click left".into()));
        // A setting of its own: in its environment, and it's run again when it changes.
        make("asker", "name=Asker\nexec=./run.sh\ninterval=600\nsetting.place=folder|Place|Where\n", "#!/bin/sh\necho \"at $RIVET_SET_PLACE\"\n");
        let on = ["poller".to_string(), "streamer".to_string(), "asker".to_string()];
        p.sync(&on, &none);
        assert!(wait(&p, "asker", "at"), "{:?}", p.get());
        p.sync(&on, &vec![("asker".to_string(), "place".to_string(), "/tmp".to_string())]);
        assert!(wait(&p, "asker", "at /tmp"), "{:?}", p.get());
        assert_eq!(item(&p.get(), "streamer").map(|i| i.text.clone()), Some("locked".into()));
        // Turned off: stopped, and its item goes.
        p.sync(&["poller".to_string()], &none);
        assert!(item(&p.get(), "streamer").is_none());
        p.sync(&[], &none);
        let end = Instant::now() + Duration::from_secs(5);
        while Instant::now() < end && !p.get().is_empty() {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(p.get().is_empty(), "{:?}", p.get());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn reads_a_manifest_and_what_plugins_say() {
        let m = Manifest::parse("disk", Path::new("/p/disk"), true, "# a plugin\nname=Disk Space\nexec=./disk.sh --all\nmode=stream\nevents=unlock, wallpaper\ninterval=0\n").unwrap();
        assert_eq!((m.name.as_str(), m.stream, m.interval, m.events.len(), m.official), ("Disk Space", true, 1, 2, true));
        assert!(Manifest::parse("x", Path::new("/p/x"), false, "name=No program").is_none());
        // A stream plugin's update keeps what it leaves out.
        let mut it = Item { name: "Disk".into(), ..Default::default() };
        let asks = take(&mut it, r#"{"text":"42%","icon":"drive-harddisk","state":"warning","menu":[{"id":"h","label":"/home","sub":"1 GB"},{"id":"x"}],"notify":{"summary":"Low","body":"b"},"run":"launcher"}"#, false);
        assert_eq!((it.text.as_str(), it.state, it.menu.len(), it.name.as_str()), ("42%", State::Warning, 1, "Disk"));
        assert_eq!(asks, Asks { notify: Some(("Low".into(), "b".into())), run: Some("launcher".into()) });
        take(&mut it, r#"{"tooltip":"t"}"#, false);
        assert_eq!((it.text.as_str(), it.tooltip.as_str(), it.icon.as_str()), ("42%", "t", "drive-harddisk"));
        // A poll plugin's answer is all there is; plain text works too.
        take(&mut it, "12 GB\nFree on /\ndanger\n", true);
        assert_eq!((it.text.as_str(), it.tooltip.as_str(), it.state, it.icon.as_str(), it.menu.len()), ("12 GB", "Free on /", State::Danger, "", 0));
        // Broken JSON changes nothing it shows.
        take(&mut it, "{oops", false);
        assert_eq!(it.text, "12 GB");
        let ev = Event::new("idle", &[("stage", "screen-off")]);
        assert_eq!(ev.json(), r#"{"event":"idle","stage":"screen-off"}"#);
        assert!(ev.env().contains(&("RIVET_STAGE".to_string(), "screen-off".to_string())));
    }

    /// The plugins that ship are the folders in data/plugins, and installing them writes a
    /// runnable copy the shell treats as its own, not as one the person added.
    #[test]
    fn bundled_plugins_are_the_ones_that_ship() {
        let root = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/data/plugins"));
        let mut on_disk: Vec<String> = std::fs::read_dir(&root).unwrap().flatten().filter(|e| e.path().join("plugin.conf").is_file()).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        on_disk.sort();
        let mut embedded: Vec<&str> = BUNDLED.iter().map(|s| s.id).collect();
        embedded.sort();
        assert_eq!(on_disk, embedded);
        let into = std::env::temp_dir().join(format!("rivet-shell-bundled-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&into);
        install_bundled(&into).unwrap();
        for ship in BUNDLED {
            let dir = into.join(ship.id);
            let text = std::fs::read_to_string(dir.join("plugin.conf")).unwrap();
            let m = Manifest::parse(ship.id, &dir, true, &text).unwrap();
            assert_eq!(m.id, ship.id);
            assert!(!m.exec.is_empty(), "{} has no program", ship.id);
            for file in ship.files {
                let path = dir.join(file.name);
                assert_eq!(std::fs::read_to_string(&path).unwrap(), file.body);
                use std::os::unix::fs::PermissionsExt;
                assert_ne!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o111, 0, "{} is not runnable", file.name);
            }
        }
        // The person's folder is never listed as the shell's own.
        let listed = dirs();
        assert!(listed.iter().any(|(p, official)| p == &included_dir() && *official));
        assert!(listed.iter().any(|(p, official)| p == &user_dir() && !*official));
        let _ = std::fs::remove_dir_all(&into);
    }

    /// Upgrading from a shell that came with them: the ones turned on move to the person's
    /// folder and keep working; the rest go, and one already in the person's folder stays as it is.
    #[test]
    fn moved_plugins_that_are_on_are_kept() {
        let root = std::env::temp_dir().join(format!("rivet-shell-moved-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (included, user) = (root.join("included"), root.join("plugins"));
        for id in ["notes", "calendar", "1password", "ftp", "disk"] {
            std::fs::create_dir_all(included.join(id)).unwrap();
            std::fs::write(
                included.join(id).join("plugin.conf"),
                format!(
                    "name={id}
version=1
exec=rivet-{id} shell-plugin
"
                ),
            )
            .unwrap();
        }
        std::fs::write(
            included.join("1password/1password.py"),
            "#!/usr/bin/env python3
",
        )
        .unwrap();
        std::fs::create_dir_all(user.join("ftp")).unwrap();
        std::fs::write(
            user.join("ftp/plugin.conf"),
            "name=FTP
version=1.1
exec=rivet-ftp shell-plugin
",
        )
        .unwrap();
        let on: Vec<String> = ["notes", "1password", "ftp", "disk"].map(String::from).to_vec();
        assert_eq!(keep_moved(&included, &user, &on), ["1password", "notes"]);
        assert!(user.join("notes/plugin.conf").is_file() && user.join("1password/1password.py").is_file());
        // An app's plugin kept from an older shell names its app, as its release in the list does.
        let notes = std::fs::read_to_string(user.join("notes/plugin.conf")).unwrap();
        assert_eq!(Manifest::parse("notes", &user.join("notes"), false, &notes).unwrap().requires.map(|r| r.name), Some("Rivet Notes".into()));
        assert!(!included.join("notes").exists() && !included.join("1password").exists());
        // Off: it goes, and the list has it.
        assert!(!included.join("calendar").exists() && !user.join("calendar").exists());
        // Already installed from the list: that one stays, the old copy goes.
        assert!(std::fs::read_to_string(user.join("ftp/plugin.conf")).unwrap().contains("version=1.1") && !included.join("ftp").exists());
        // Disk Space still comes with the shell.
        assert!(included.join("disk/plugin.conf").is_file() && !user.join("disk").exists());
        // A second start has nothing left to do.
        assert!(keep_moved(&included, &user, &on).is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn an_app_plugin_names_its_app() {
        let m = Manifest::parse(
            "ftp",
            Path::new("/p/ftp"),
            false,
            "exec=rivet-ftp shell-plugin
requires=rivet-ftp|Rivet FTP
",
        )
        .unwrap();
        assert_eq!(m.requires, Some(Requires { program: "rivet-ftp".into(), name: "Rivet FTP".into() }));
        assert_eq!(Requires::parse("rivet-ftp").map(|r| r.name), Some("rivet-ftp".into()));
        assert!(Requires::parse("").is_none() && Requires::parse("/usr/bin/x|X").is_none());
        let gone = Manifest { requires: Requires::parse("rivet-no-such-app-here|Rivet Nothing"), ..m.clone() };
        assert_eq!(gone.needs(), Some("Rivet Nothing"));
        let sh = Manifest { requires: Requires::parse("sh|A shell"), ..m };
        assert_eq!(sh.needs(), None);
    }

    #[test]
    fn its_shell_api_and_permissions_are_read() {
        let m = |t: &str| Manifest::parse("p", Path::new("/x"), false, &format!("exec=./p\n{t}")).unwrap();
        assert_eq!((m("").api, m("").too_new()), (1, false));
        assert_eq!((m("shell_api=2").api, m("shell_api=2").too_new()), (2, false));
        assert!(m("shell_api=9").too_new());
        // A number that isn't one is refused here as it is by the apps (rivet-ext).
        assert!(m("shell_api=abc").too_new());
        assert!(m("api=abc\nshell_api=2").too_new());
        // The apps' api= is theirs: an API 3 plugin for the apps still runs here.
        assert!(!m("api=3\nshell_api=2").too_new());
        assert!(!m("api=3").too_new());
        assert_eq!(m("permissions=apps, network,launch,apps,root").permissions, ["apps", "launch"]);
        let ext = rivet_ext::Manifest::parse("p", Path::new("/x"), "name=P\nprogram=./p\npermissions=read,apps,launch");
        assert!(ext.dropped.is_empty(), "{:?}", ext.dropped);
    }

    #[test]
    fn a_plugins_own_entries_carry_its_name() {
        let slot = Slot { menu: "power".into(), id: "x".into(), label: "Shut Down".into(), ..Default::default() };
        let theirs = Item { name: "Weather".into(), ..Default::default() };
        assert!(theirs.slot_label(&slot).contains("Weather"));
        assert_ne!(theirs.slot_label(&slot), "Shut Down");
        assert_eq!(Item { official: true, ..theirs }.slot_label(&slot), "Shut Down");
    }

    #[test]
    fn a_plugin_that_doesnt_read_its_answers_has_few_calls_kept() {
        let items = Arc::new(Mutex::new(vec![("p".to_string(), Item { api: 2, ..Default::default() })]));
        let calls = Arc::new(Mutex::new(Vec::new()));
        let (tx, rx) = mpsc::channel();
        let sh = Shared { id: "p".into(), items, calls: calls.clone(), generation: Arc::new(AtomicU64::new(0)), wake: Arc::new(|| {}), retired: Arc::new(AtomicBool::new(false)), owed: Arc::new(AtomicUsize::new(0)), tx };
        for k in 0..100 {
            sh.said("P", &format!(r#"{{"call":"apps","id":{k}}}"#), false);
        }
        assert_eq!(calls.lock().unwrap().len(), MOST_OWED);
        // The next ones are told it's busy, as long as those answers are few; the rest are dropped.
        let busy: Vec<String> = rx.try_iter().filter_map(|t| if let Tell::Line(l) = t { Some(l) } else { None }).collect();
        assert_eq!(busy.len(), MOST_OWED);
        assert_eq!(busy[0], r#"{"call":"apps","error":"busy","reply":32}"#);
        // Each answer written frees a place.
        sh.owed.store(MOST_OWED - 1, Ordering::Relaxed);
        sh.said("P", r#"{"call":"apps"}"#, false);
        assert_eq!(calls.lock().unwrap().len(), MOST_OWED + 1);
    }

    #[test]
    fn a_plugin_that_never_stops_printing_is_cut_off() {
        let mut c = Command::new("sh");
        c.args(["-c", "echo 42%"]);
        assert_eq!(output_capped(&mut c).unwrap(), b"42%\n");
        let mut c = Command::new("sh");
        c.args(["-c", "while :; do echo xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx; done"]);
        assert!(output_capped(&mut c).is_err());

        let long = "x".repeat(MAX_SAID as usize + 10);
        let text = format!("{{\"text\":\"a\"}}\n{long}\n{{\"text\":\"b\"}}\nlast");
        let mut r = BufReader::with_capacity(4096, text.as_bytes());
        assert_eq!(next_line(&mut r), Some(Some("{\"text\":\"a\"}\n".into())));
        assert_eq!(next_line(&mut r), Some(None), "a line past the limit is skipped");
        assert_eq!(next_line(&mut r), Some(Some("{\"text\":\"b\"}\n".into())));
        assert_eq!(next_line(&mut r), Some(Some("last".into())));
        assert_eq!(next_line(&mut r), None);
    }

    #[test]
    fn a_notification_cant_pass_options() {
        let args = notify_args("Weather", "--hint=string:image-path:/etc/passwd", "-u critical");
        assert_eq!(args.iter().position(|a| *a == "--"), Some(2));
        assert_eq!(&args[3..], ["--hint=string:image-path:/etc/passwd", "-u critical"]);
    }

    #[test]
    fn a_checkouts_folder_anyone_can_write_isnt_the_shells_own() {
        use std::os::unix::fs::PermissionsExt;
        let d = std::env::temp_dir().join(format!("rivet-shell-own-folder-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(own_folder(&d));
        std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o777)).unwrap();
        assert!(!own_folder(&d), "anyone could add a plugin there");
        assert!(!own_folder(&d.join("missing")));
        let _ = std::fs::remove_dir_all(&d);
    }
}
