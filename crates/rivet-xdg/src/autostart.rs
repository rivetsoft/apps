//! XDG autostart: the desktop entries that start when you sign in, the person's own
//! (~/.config/autostart) over the system's (/etc/xdg/autostart and the rest of XDG_CONFIG_DIRS).
//! Turning one off writes the person's copy with Hidden=true, as every desktop reads it, so a
//! system entry stays where it is, and everything else in the file (comments, keys this doesn't
//! know) is kept. Rivet Shell's Settings and Rivet Gauge list and change them here, and Softcore
//! starts them from here where there's no systemd to do it.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use crate::launch::{self, DesktopApp};
use crate::places;

/// One autostart entry.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    /// Its file name, such as syncthing-start.desktop.
    pub file: String,
    pub name: String,
    pub comment: String,
    pub exec: String,
    pub icon: String,
    /// The program TryExec names: the entry is left alone while it isn't installed.
    pub try_exec: String,
    pub on: bool,
    /// Off by X-GNOME-Autostart-enabled alone, which systemd doesn't read.
    pub gnome_off: bool,
    /// NoDisplay: a helper of the system's that no menu shows.
    pub background: bool,
    /// Whether the person has their own copy, and whether the system has one of this name.
    pub own: bool,
    pub system: bool,
    /// Where it was read from: the person's copy, else the system's.
    pub path: PathBuf,
}

impl Entry {
    /// Only an entry that is the person's alone can be removed: a system one can be turned off.
    pub fn removable(&self) -> bool {
        self.own && !self.system
    }

    /// Whether the program TryExec names is there (true when it names none).
    pub fn installed(&self) -> bool {
        self.try_exec.is_empty() || find_program(&self.try_exec)
    }

    /// Its command as a line for `sh -c`, the desktop entry's field codes taken out.
    pub fn shell_line(&self) -> String {
        // The value's own escape first: two backslashes in the file are one.
        let exec = self.exec.replace("\\\\", "\\");
        let app = DesktopApp { id: self.file.clone(), name: self.name.clone(), exec, icon: self.icon.clone(), mimes: Vec::new(), categories: Vec::new(), terminal: false };
        launch::exec_args(&app, &[]).iter().map(|a| format!("'{}'", a.replace('\'', "'\\''"))).collect::<Vec<_>>().join(" ")
    }
}

/// The autostart entries for a desktop.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Startup {
    pub entries: Vec<Entry>,
    /// The person's autostart folder.
    pub own: PathBuf,
    system: Vec<PathBuf>,
    desktops: Vec<String>,
}

/// The person's autostart folder.
pub fn own_dir() -> PathBuf {
    places::config_home().join("autostart")
}

/// The system's, the first to win first.
pub fn system_dirs() -> Vec<PathBuf> {
    let dirs = std::env::var("XDG_CONFIG_DIRS").ok().filter(|d| !d.is_empty()).unwrap_or_else(|| "/etc/xdg".into());
    dirs.split(':').map(PathBuf::from).filter(|p| p.is_absolute()).map(|p| p.join("autostart")).collect()
}

impl Startup {
    /// A list that isn't on disk, for screenshots.
    pub fn listing(entries: Vec<Entry>) -> Startup {
        Startup { entries, ..Startup::default() }
    }

    /// This session's: its folders and the desktop in XDG_CURRENT_DESKTOP.
    pub fn load() -> Startup {
        let desktops = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
        Startup::from(&own_dir(), &system_dirs(), &desktops)
    }

    /// The entries in `own` over those in `system` (earlier folders first), by name, without
    /// the ones meant for other desktops (`desktops` as XDG_CURRENT_DESKTOP gives it).
    pub fn from(own: &Path, system: &[PathBuf], desktops: &str) -> Startup {
        let desktops: Vec<String> = desktops.split(':').filter(|d| !d.is_empty()).map(String::from).collect();
        let mut s = Startup { entries: Vec::new(), own: own.to_path_buf(), system: system.to_vec(), desktops };
        s.reload();
        s
    }

    /// Read the folders again, for edits made by hand or by another program.
    pub fn reload(&mut self) {
        let mut files: Vec<String> = std::iter::once(&self.own).chain(&self.system).filter_map(|d| std::fs::read_dir(d).ok()).flat_map(|rd| rd.flatten().filter_map(|e| e.file_name().into_string().ok())).filter(|f| f.ends_with(".desktop")).collect();
        files.sort();
        files.dedup();
        let lang = Language::current();
        let mut entries: Vec<Entry> = files.into_iter().filter_map(|f| self.read(f, &lang)).collect();
        entries.sort_by_key(|e| e.name.to_lowercase());
        self.entries = entries;
    }

    fn read(&self, file: String, lang: &Language) -> Option<Entry> {
        let own_path = self.own.join(&file);
        let own = std::fs::read_to_string(&own_path).ok().map(|t| Parsed::of(&t, lang));
        let system = self.system.iter().map(|d| d.join(&file)).find_map(|p| std::fs::read_to_string(&p).ok().map(|t| (p, Parsed::of(&t, lang))));
        let (has_own, has_system) = (own.is_some(), system.is_some());
        let (path, mut p) = match (own, system) {
            // A copy that only says Hidden=true, as some desktops write, keeps the system's words.
            (Some(o), Some((_, s))) if o.exec.is_empty() => (own_path, Parsed { hidden: o.hidden, enabled: o.enabled && s.enabled, ..s }),
            (Some(o), _) => (own_path, o),
            (None, Some((p, s))) => (p, s),
            (None, None) => return None,
        };
        // What systemd's generator leaves out, or its condition keeps from this desktop.
        if p.skipped || !p.shown_in(&self.desktops) {
            return None;
        }
        if p.name.is_empty() {
            p.name = file.trim_end_matches(".desktop").to_string();
        }
        Some(Entry { file, name: p.name, comment: p.comment, exec: p.exec, icon: p.icon, try_exec: p.try_exec, on: !p.hidden && p.enabled, gnome_off: !p.hidden && !p.enabled, background: p.no_display, own: has_own, system: has_system, path })
    }

    /// The entries that start at sign-in: on, and their program installed.
    pub fn to_run(&self) -> impl Iterator<Item = &Entry> {
        self.entries.iter().filter(|e| e.on && !e.exec.is_empty() && e.installed())
    }

    /// Turn entry `i` on or off. `write` false (a screenshot) only changes it here.
    pub fn set(&mut self, i: usize, on: bool, write: bool) -> std::io::Result<()> {
        let Some(e) = self.entries.get(i) else { return Ok(()) };
        if !write {
            self.entries[i].on = on;
            return Ok(());
        }
        let file = e.file.clone();
        let to = self.own.join(&file);
        let mut text = std::fs::read_to_string(&e.path)?;
        // Turning a bare "Hidden=true" copy back on needs the system's entry under it, or the
        // person's copy would hide it with nothing to run.
        if on
            && e.system
            && Parsed::of(&text, &Language::default()).exec.is_empty()
            && let Some(system) = self.system.iter().find_map(|d| std::fs::read_to_string(d.join(&file)).ok())
        {
            text = system;
        }
        write_over(&to, &with_hidden(&text, !on))?;
        self.reload();
        Ok(())
    }

    /// Add an entry of the person's own that runs `command`, and give back its file name.
    pub fn add(&mut self, name: &str, command: &str, comment: &str, icon: &str) -> std::io::Result<String> {
        let exec = exec_value(command);
        self.add_exec(name, &exec, comment, icon)
    }

    /// Add an installed app, run as its launcher entry runs it.
    pub fn add_app(&mut self, app: &DesktopApp) -> std::io::Result<String> {
        // Field codes stand for files to open, and there are none at sign-in.
        let exec = app.exec.split(' ').filter(|w| !(w.len() == 2 && w.starts_with('%') && *w != "%%")).collect::<Vec<_>>().join(" ");
        self.add_exec(&app.name, &exec, "", &app.icon)
    }

    fn add_exec(&mut self, name: &str, exec: &str, comment: &str, icon: &str) -> std::io::Result<String> {
        let line = |s: &str| s.replace(['\n', '\r'], " ").trim().to_string();
        let (name, exec, comment, icon) = (line(name), line(exec), line(comment), line(icon));
        if name.is_empty() || exec.is_empty() {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "an entry needs a name and a command"));
        }
        let mut slug: String = name.chars().map(|c| if c.is_alphanumeric() || c == '.' || c == '-' { c.to_ascii_lowercase() } else { '-' }).take(60).collect();
        slug = slug.trim_matches(['-', '.']).to_string();
        if slug.is_empty() {
            slug = "startup".into();
        }
        let taken = |f: &str| self.own.join(f).symlink_metadata().is_ok() || self.system.iter().any(|d| d.join(f).exists());
        let mut file = format!("{slug}.desktop");
        let mut n = 2;
        while taken(&file) {
            file = format!("{slug}-{n}.desktop");
            n += 1;
        }
        let value = |s: &str| s.replace('\\', "\\\\");
        let mut text = format!("[Desktop Entry]\nType=Application\nName={}\nExec={exec}\n", value(&name));
        for (key, v) in [("Comment", comment), ("Icon", icon)] {
            if !v.is_empty() {
                text.push_str(&format!("{key}={}\n", value(&v)));
            }
        }
        write_over(&self.own.join(&file), &text)?;
        self.reload();
        Ok(file)
    }

    /// Remove an entry that is the person's alone. A system one stays: turn it off instead.
    pub fn remove(&mut self, i: usize) -> std::io::Result<()> {
        let Some(e) = self.entries.get(i).filter(|e| e.removable()) else { return Ok(()) };
        std::fs::remove_file(&e.path)?;
        self.reload();
        Ok(())
    }

    /// When the folders or an entry in them last changed, to notice edits made elsewhere.
    pub fn stamp(&self) -> Vec<(PathBuf, Option<std::time::SystemTime>)> {
        let changed = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
        std::iter::once(&self.own).chain(&self.system).map(|d| (d.clone(), changed(d))).chain(self.entries.iter().map(|e| (e.path.clone(), changed(&e.path)))).collect()
    }
}

/// The drop-in [`hold_back_units`] writes.
const HOLD: &str = "50-rivet-off.conf";

/// The service systemd's generator makes of an entry, such as app-nm\\x2dapplet@autostart.service.
pub fn unit_name(file: &str) -> String {
    let name = file.strip_suffix(".desktop").unwrap_or(file);
    let mut out = String::from("app-");
    for (i, b) in name.bytes().enumerate() {
        if b.is_ascii_alphanumeric() || b == b':' || b == b'_' || (b == b'.' && i > 0) {
            out.push(b as char);
        } else {
            out.push_str(&format!("\\x{b:02x}"));
        }
    }
    out + "@autostart.service"
}

/// Keep systemd from starting the entries that only GNOME's switch turns off: a drop-in under
/// `runtime` (XDG_RUNTIME_DIR) whose condition fails. The ones written before go first.
pub fn hold_back_units(s: &Startup, runtime: &Path) -> std::io::Result<()> {
    let units = runtime.join("systemd/user");
    for d in std::fs::read_dir(&units).into_iter().flatten().flatten() {
        if std::fs::remove_file(d.path().join(HOLD)).is_ok() {
            let _ = std::fs::remove_dir(d.path());
        }
    }
    for e in s.entries.iter().filter(|e| e.gnome_off) {
        let dir = units.join(format!("{}.d", unit_name(&e.file)));
        std::fs::create_dir_all(&dir)?;
        std::fs::write(dir.join(HOLD), "[Service]\nExecCondition=false\n")?;
    }
    Ok(())
}

/// Replace a file in one step, through a link if it is one (a dotfiles folder's).
fn write_over(to: &Path, text: &str) -> std::io::Result<()> {
    let to = std::fs::canonicalize(to).unwrap_or_else(|_| to.to_path_buf());
    if let Some(d) = to.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = to.with_extension("rivet-tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, &to)
}

fn find_program(name: &str) -> bool {
    let runs = |p: &Path| std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0);
    if name.contains('/') {
        return runs(Path::new(name));
    }
    std::env::var_os("PATH").is_some_and(|path| std::env::split_paths(&path).any(|d| runs(&d.join(name))))
}

/// A command as typed, as an Exec= value: one that needs a shell (pipes, variables, single
/// quotes) goes through `sh -c`, escaped as the desktop entry spec has it.
pub fn exec_value(command: &str) -> String {
    let command = command.trim();
    let needs_shell = command.contains(['|', '&', ';', '<', '>', '$', '`', '*', '?', '~', '#', '(', ')', '\'', '\\']);
    let exec = if needs_shell {
        let quoted: String = command.chars().flat_map(|c| matches!(c, '"' | '`' | '$' | '\\').then_some('\\').into_iter().chain([c])).collect();
        // The value is read as a string first, which takes one backslash of every two.
        format!("sh -c \"{}\"", quoted.replace('\\', "\\\\"))
    } else {
        command.to_string()
    };
    exec.replace('%', "%%")
}

/// The languages whose Name and Comment to read, the closest first.
#[derive(Default)]
struct Language(Vec<String>);

impl Language {
    fn current() -> Language {
        let lang = ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|v| std::env::var(v).ok().filter(|v| !v.is_empty())).unwrap_or_default();
        let lang = lang.split(['.', '@']).next().unwrap_or_default();
        let mut v = Vec::new();
        if !lang.is_empty() && lang != "C" && lang != "POSIX" {
            v.push(lang.to_string());
            if let Some((short, _)) = lang.split_once('_') {
                v.push(short.to_string());
            }
        }
        Language(v)
    }
}

/// An entry's [Desktop Entry] group.
struct Parsed {
    name: String,
    comment: String,
    exec: String,
    icon: String,
    try_exec: String,
    hidden: bool,
    enabled: bool,
    no_display: bool,
    skipped: bool,
    /// X-GNOME-Autostart-Phase: GNOME's session starts it, so systemd leaves it to GNOME alone.
    gnome_phase: bool,
    only: Option<String>,
    not: Option<String>,
}

impl Parsed {
    fn of(text: &str, lang: &Language) -> Parsed {
        let mut p = Parsed { name: String::new(), comment: String::new(), exec: String::new(), icon: String::new(), try_exec: String::new(), hidden: false, enabled: true, no_display: false, skipped: false, gnome_phase: false, only: None, not: None };
        let mut in_group = false;
        // How close the language of the name and comment kept so far is.
        let (mut name_rank, mut comment_rank) = (usize::MAX, usize::MAX);
        for l in text.lines() {
            let l = l.trim();
            if l.starts_with('[') {
                in_group = l == "[Desktop Entry]";
                continue;
            }
            if !in_group || l.starts_with('#') {
                continue;
            }
            let Some((k, v)) = l.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim().to_string());
            let (k, rank) = match k.split_once('[') {
                Some((k, l)) => match lang.0.iter().position(|x| Some(x.as_str()) == l.strip_suffix(']')) {
                    Some(i) => (k, i),
                    None => continue,
                },
                None => (k, lang.0.len()),
            };
            match k {
                "Name" if rank < name_rank => (p.name, name_rank) = (v, rank),
                "Comment" if rank < comment_rank => (p.comment, comment_rank) = (v, rank),
                _ if rank < lang.0.len() => {}
                "Exec" => p.exec = v,
                "Icon" => p.icon = v,
                "TryExec" => p.try_exec = v,
                "Hidden" => p.hidden = v.eq_ignore_ascii_case("true"),
                "NoDisplay" => p.no_display = v.eq_ignore_ascii_case("true"),
                "X-GNOME-Autostart-enabled" => p.enabled = !v.eq_ignore_ascii_case("false"),
                "X-GNOME-Autostart-Phase" => p.gnome_phase = true,
                "X-systemd-skip" => p.skipped |= v.eq_ignore_ascii_case("true"),
                "OnlyShowIn" => p.only = Some(v),
                "NotShowIn" => p.not = Some(v),
                _ => {}
            }
        }
        p
    }

    /// Whether OnlyShowIn and NotShowIn let these desktops have it. Names are matched exactly,
    /// as systemd's condition matches them.
    fn shown_in(&self, desktops: &[String]) -> bool {
        let named = |list: &str| list.split(';').filter(|d| !d.is_empty()).any(|d| desktops.iter().any(|x| x == d));
        let gnome = self.gnome_phase && desktops.iter().any(|d| d == "GNOME");
        self.only.as_deref().is_none_or(named) && !self.not.as_deref().is_some_and(named) && !gnome
    }
}

/// The entry's text with Hidden set (and GNOME's switch dropped, so it doesn't stay off).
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
        let key = t.split_once('=').map(|(k, _)| k.trim());
        if in_group && matches!(key, Some("Hidden" | "X-GNOME-Autostart-enabled")) {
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
mod tests;
