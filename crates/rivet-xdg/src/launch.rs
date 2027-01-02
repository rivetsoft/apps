//! Opening files: default applications (mimeapps.list), "Open With" choices from
//! installed .desktop entries, and opening a terminal in a folder.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

use crate::places;

#[derive(Clone, Debug)]
pub struct DesktopApp {
    pub id: String,
    pub name: String,
    pub exec: String,
    pub icon: String,
    pub mimes: Vec<String>,
    /// Its menu categories (`TerminalEmulator`, `TextEditor`…).
    pub categories: Vec<String>,
    pub terminal: bool,
}

/// Where an app came from, when it isn't the system's own package: a Flatpak, a Snap or an
/// AppImage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Flatpak,
    Snap,
    AppImage,
}

impl Source {
    /// Its name, as each calls itself.
    pub fn label(self) -> &'static str {
        match self {
            Source::Flatpak => "Flatpak",
            Source::Snap => "Snap",
            Source::AppImage => "AppImage",
        }
    }
}

impl DesktopApp {
    /// Where it came from, from what its entry runs: `flatpak run`, a program in Snap's
    /// `snap/bin` (`/snap/bin`, or `/var/lib/snapd/snap/bin` where `/snap` isn't used), or an
    /// `.AppImage` file. None for the rest.
    pub fn source(&self) -> Option<Source> {
        let exec = self.exec.to_lowercase();
        if exec.split_whitespace().take(2).any(|w| w.ends_with("flatpak")) && exec.contains(" run ") {
            Some(Source::Flatpak)
        } else if exec.contains("/snap/bin/") {
            Some(Source::Snap)
        } else if exec.contains(".appimage") {
            Some(Source::AppImage)
        } else {
            None
        }
    }
}

fn app_dirs() -> Vec<PathBuf> {
    let mut v = vec![places::data_home().join("applications")];
    let dd = std::env::var("XDG_DATA_DIRS").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    for d in dd.split(':') {
        let p = PathBuf::from(d).join("applications");
        if !v.contains(&p) {
            v.push(p);
        }
    }
    v
}

/// One desktop entry file, read as an app, whether or not menus show it; its id is the file's name.
pub fn read_entry(path: &Path) -> Option<DesktopApp> {
    parse_entry(path, path.file_name()?.to_str()?.to_string(), true)
}

fn parse_desktop(path: &Path, id: String) -> Option<DesktopApp> {
    parse_entry(path, id, false)
}

/// `out_of_menus`: an entry kept out of menus (`NoDisplay`) counts too; one that is `Hidden`,
/// which stands for no app at all, never does.
fn parse_entry(path: &Path, id: String, out_of_menus: bool) -> Option<DesktopApp> {
    let text = std::fs::read_to_string(path).ok()?;
    let mut in_entry = false;
    let (mut name, mut exec, mut icon, mut mimes, mut categories) = (None, None, String::new(), Vec::new(), Vec::new());
    let mut hidden = false;
    let mut terminal = false;
    let mut is_app = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_entry {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else { continue };
        match k.trim() {
            "Name" => name = Some(v.trim().to_string()),
            "Exec" => exec = Some(v.trim().to_string()),
            "Icon" => icon = v.trim().to_string(),
            "MimeType" => mimes = v.split(';').filter(|s| !s.is_empty()).map(|s| s.to_string()).collect(),
            "Categories" => categories = v.split(';').filter(|s| !s.is_empty()).map(|s| s.to_string()).collect(),
            "NoDisplay" => hidden |= !out_of_menus && v.trim() == "true",
            "Hidden" => hidden |= v.trim() == "true",
            "Terminal" => terminal = v.trim() == "true",
            "Type" => is_app = v.trim() == "Application",
            _ => {}
        }
    }
    if hidden || !is_app {
        return None;
    }
    Some(DesktopApp { id, name: name?, exec: exec?, icon, mimes, categories, terminal })
}

pub fn all_apps() -> Vec<DesktopApp> {
    // The sandbox can't start the computer's programs, so there are none to offer.
    if places::in_flatpak() {
        return Vec::new();
    }
    let mut v: Vec<DesktopApp> = Vec::new();
    for d in app_dirs() {
        let mut stack = vec![(d.clone(), String::new())];
        while let Some((dir, prefix)) = stack.pop() {
            let Ok(rd) = std::fs::read_dir(&dir) else { continue };
            for e in rd.flatten() {
                let p = e.path();
                let fname = e.file_name().to_string_lossy().to_string();
                if p.is_dir() {
                    stack.push((p, format!("{prefix}{fname}-")));
                } else if fname.ends_with(".desktop") {
                    let id = format!("{prefix}{fname}");
                    if v.iter().any(|a| a.id == id) {
                        continue;
                    }
                    if let Some(a) = parse_desktop(&p, id) {
                        v.push(a);
                    }
                }
            }
        }
    }
    v.sort_by_key(|a| a.name.to_lowercase());
    v
}

/// The `Icon=` of the desktop entry a window with this app id belongs to: the entry named for
/// it, else one whose `StartupWMClass` it is. Entries kept out of menus count, since their
/// windows are still on screen.
pub fn window_icon_name(app_id: &str) -> Option<String> {
    window_icon_in(&app_dirs(), app_id)
}

/// The desktop entry a window with this app id belongs to, to start its app again: the entry
/// named for it, else one whose `StartupWMClass` it is. Entries kept out of menus count.
pub fn window_app(app_id: &str) -> Option<DesktopApp> {
    if places::in_flatpak() {
        return None;
    }
    window_app_in(&app_dirs(), app_id)
}

fn window_app_in(dirs: &[PathBuf], app_id: &str) -> Option<DesktopApp> {
    if app_id.is_empty() || app_id.contains('/') {
        return None;
    }
    let file = format!("{app_id}.desktop");
    if let Some(app) = dirs.iter().find_map(|d| parse_entry(&d.join(&file), file.clone(), true)) {
        return Some(app);
    }
    let class = |p: &Path| {
        let text = std::fs::read_to_string(p).ok()?;
        text.lines().map(str::trim).skip_while(|l| *l != "[Desktop Entry]").skip(1).take_while(|l| !l.starts_with('[')).filter_map(|l| l.split_once('=')).find(|(k, _)| k.trim() == "StartupWMClass").map(|(_, v)| v.trim().to_string())
    };
    let mut by_class = None;
    for e in dirs.iter().filter_map(|d| std::fs::read_dir(d).ok()).flat_map(|d| d.flatten()) {
        let name = e.file_name().to_string_lossy().to_string();
        if !name.ends_with(".desktop") {
            continue;
        }
        if name.eq_ignore_ascii_case(&file) {
            if let Some(app) = parse_entry(&e.path(), name, true) {
                return Some(app);
            }
        } else if by_class.is_none() && class(&e.path()).is_some_and(|c| c.eq_ignore_ascii_case(app_id)) {
            by_class = parse_entry(&e.path(), name, true);
        }
    }
    by_class
}

fn window_icon_in(dirs: &[PathBuf], app_id: &str) -> Option<String> {
    if app_id.is_empty() || app_id.contains('/') {
        return None;
    }
    // An entry's Icon and StartupWMClass.
    let read = |p: &Path| {
        let text = std::fs::read_to_string(p).ok()?;
        let entry = text.lines().map(str::trim).skip_while(|l| *l != "[Desktop Entry]").skip(1).take_while(|l| !l.starts_with('['));
        let (mut icon, mut class) = (None, None);
        for (k, v) in entry.filter_map(|l| l.split_once('=')) {
            match k.trim() {
                "Icon" => icon = Some(v.trim().to_string()).filter(|v| !v.is_empty()),
                "StartupWMClass" => class = Some(v.trim().to_string()),
                _ => {}
            }
        }
        Some((icon?, class))
    };
    let file = format!("{app_id}.desktop");
    if let Some((icon, _)) = dirs.iter().find_map(|d| read(&d.join(&file))) {
        return Some(icon);
    }
    let mut by_class = None;
    for e in dirs.iter().filter_map(|d| std::fs::read_dir(d).ok()).flat_map(|d| d.flatten()) {
        let name = e.file_name().to_string_lossy().to_string();
        if !name.ends_with(".desktop") {
            continue;
        }
        let Some((icon, class)) = read(&e.path()) else { continue };
        if name.eq_ignore_ascii_case(&file) {
            return Some(icon);
        }
        if by_class.is_none() && class.is_some_and(|c| c.eq_ignore_ascii_case(app_id)) {
            by_class = Some(icon);
        }
    }
    by_class
}

pub fn mimeapps_default(mime: &str) -> Option<String> {
    let mut config_dirs = vec![places::config_home()];
    let sys = std::env::var("XDG_CONFIG_DIRS").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| "/etc/xdg".into());
    config_dirs.extend(sys.split(':').map(PathBuf::from));
    let files = mimeapps_lists(&config_dirs, &app_dirs(), &crate::defaults::desktops());
    // Each list read so far: its modification time and size when read, and its defaults.
    // Peek and the context menu ask every frame, so a list is read again only when it changes.
    type Lists = HashMap<PathBuf, ((Option<SystemTime>, u64), HashMap<String, String>)>;
    static LISTS: OnceLock<Mutex<Lists>> = OnceLock::new();
    let mut lists = LISTS.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
    for f in files {
        let Ok(meta) = std::fs::metadata(&f) else {
            lists.remove(&f);
            continue;
        };
        let stamp = (meta.modified().ok(), meta.len());
        if lists.get(&f).is_none_or(|(s, _)| *s != stamp) {
            let Ok(text) = std::fs::read_to_string(&f) else { continue };
            lists.insert(f.clone(), (stamp, parse_defaults(&text)));
        }
        if let Some(app) = lists.get(&f).and_then(|(_, d)| d.get(mime)) {
            return Some(app.clone());
        }
    }
    None
}

/// The mimeapps.list files to ask, in the spec's order: the config folders, then the data
/// folders' applications, each with the desktops' own lists (`gnome-mimeapps.list`) before the
/// shared one. Some distributions ship their defaults only in a desktop's list in /usr/share.
fn mimeapps_lists(config_dirs: &[PathBuf], app_dirs: &[PathBuf], desktops: &[String]) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for dir in config_dirs.iter().chain(app_dirs) {
        files.extend(desktops.iter().map(|d| dir.join(format!("{d}-mimeapps.list"))));
        files.push(dir.join("mimeapps.list"));
    }
    files.extend(app_dirs.iter().map(|d| d.join("defaults.list")));
    files
}

/// A mimeapps.list's [Default Applications]: each type's first app, the first line for a type winning.
pub(crate) fn parse_defaults(text: &str) -> HashMap<String, String> {
    let mut defaults = HashMap::new();
    let mut in_default = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_default = line == "[Default Applications]";
            continue;
        }
        if in_default
            && let Some((k, v)) = line.split_once('=')
            && let Some(first) = v.split(';').find(|s| !s.is_empty())
        {
            defaults.entry(k.trim().to_string()).or_insert_with(|| first.trim().to_string());
        }
    }
    defaults
}

/// Make an app the default for a file type, in the person's own mimeapps.list.
pub fn set_default_app(app_id: &str, mime: &str) -> Result<(), String> {
    crate::defaults::set_defaults(app_id, &[mime.to_string()]).map_err(|_| rivet_i18n::t!("cant-set-default").to_string())
}

pub fn default_app<'a>(apps: &'a [DesktopApp], mime: &str) -> Option<&'a DesktopApp> {
    if let Some(id) = mimeapps_default(mime)
        && let Some(a) = apps.iter().find(|a| a.id == id)
    {
        return Some(a);
    }
    apps.iter().find(|a| a.mimes.iter().any(|m| m == mime))
}

pub fn apps_for<'a>(apps: &'a [DesktopApp], mime: &str) -> Vec<&'a DesktopApp> {
    let media = format!("{}/*", mime.split('/').next().unwrap_or(""));
    let mut v: Vec<&DesktopApp> = apps.iter().filter(|a| a.mimes.iter().any(|m| m == mime || *m == media)).collect();
    if mime.starts_with("text/") || mime == "application/x-shellscript" {
        for a in apps.iter().filter(|a| a.mimes.iter().any(|m| m == "text/plain")) {
            if !v.iter().any(|x| x.id == a.id) {
                v.push(a);
            }
        }
    }
    v
}

pub(crate) fn split_exec(exec: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_q = false;
    let mut chars = exec.chars().peekable();
    let mut has = false;
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                in_q = !in_q;
                has = true;
            }
            '\\' if in_q => {
                if let Some(n) = chars.next() {
                    cur.push(n);
                }
            }
            ' ' if !in_q => {
                if has || !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                    has = false;
                }
            }
            _ => cur.push(c),
        }
    }
    if has || !cur.is_empty() {
        out.push(cur);
    }
    out
}

pub fn launch_app(app: &DesktopApp, files: &[PathBuf]) -> Result<(), String> {
    let mut args = exec_args(app, files);
    if args.is_empty() {
        return Err(rivet_i18n::t!("nothing-to-run").into());
    }
    if app.terminal {
        args = in_terminal(args);
    }
    spawn_detached(&args, files.first().and_then(|f| f.parent()))
}

/// Expand a desktop entry's Exec= line into a command line for these files.
pub fn exec_args(app: &DesktopApp, files: &[PathBuf]) -> Vec<String> {
    let mut args: Vec<String> = Vec::new();
    let mut used = false;
    for tok in split_exec(&app.exec) {
        match tok.as_str() {
            "%f" | "%u" => {
                if let Some(f) = files.first() {
                    args.push(f.to_string_lossy().to_string());
                }
                used = true;
            }
            "%F" | "%U" => {
                args.extend(files.iter().map(|f| f.to_string_lossy().to_string()));
                used = true;
            }
            "%i" => {
                if !app.icon.is_empty() {
                    args.push("--icon".into());
                    args.push(app.icon.clone());
                }
            }
            "%c" => args.push(app.name.clone()),
            "%k" | "%d" | "%D" | "%n" | "%N" | "%v" | "%m" => {}
            t => args.push(t.replace("%%", "%")),
        }
    }
    if !used {
        args.extend(files.iter().map(|f| f.to_string_lossy().to_string()));
    }
    args
}

/// Variables the apps launched from here get on top of this program's own: a desktop shell
/// sets them for the session it runs (Rivet Shell names Qt's platform theme).
pub(crate) static ENV: std::sync::RwLock<Vec<(String, String)>> = std::sync::RwLock::new(Vec::new());

/// Give apps launched from now on this variable, or stop giving it (None).
pub fn set_env(key: &str, value: Option<&str>) {
    let mut env = ENV.write().unwrap_or_else(|e| e.into_inner());
    env.retain(|(k, _)| k != key);
    if let Some(v) = value {
        env.push((key.to_string(), v.to_string()));
    }
}

fn spawn_detached(args: &[String], cwd: Option<&Path>) -> Result<(), String> {
    let mut cmd = Command::new(&args[0]);
    cmd.args(&args[1..]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    cmd.envs(ENV.read().unwrap_or_else(|e| e.into_inner()).iter().map(|(k, v)| (k, v)));
    if let Some(d) = cwd
        && d.is_dir()
    {
        cmd.current_dir(d);
    }
    let mut child = cmd.spawn().map_err(|e| rivet_i18n::t!("cant-start", program = args[0].as_str(), error = e.to_string()))?;
    // Waited for, off to the side: an app that's closed is then gone from the process list,
    // not kept as a leftover until the program that started it quits.
    let _ = std::thread::Builder::new().name("launched app".into()).stack_size(64 * 1024).spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

/// Another Rivet program (`rivet-vice`, `rivet-longshot`), when it is installed: beside this program
/// (the same build or package), else on the path.
pub fn rivet_program(name: &str) -> Option<PathBuf> {
    if places::in_flatpak() {
        return None;
    }
    let beside = std::env::current_exe().ok().and_then(|p| std::fs::canonicalize(p).ok()).and_then(|p| p.parent().map(|d| d.join(name)));
    let on_path = std::env::var_os("PATH").and_then(|p| std::env::split_paths(&p).map(|d| d.join(name)).find(|c| c.is_file()));
    beside.filter(|p| p.is_file()).or(on_path)
}

/// Why [install_entry] didn't add the entry, in parts an app can say in its own language; its
/// `Display` is the English.
#[derive(Clone, Debug, PartialEq)]
pub enum EntryError {
    /// A development build doesn't add one; the words say so.
    Refused(String),
    /// This program couldn't be found, and why.
    NoProgram(String),
    /// A file or folder that couldn't be written, and why.
    Write(PathBuf, String),
}

impl std::fmt::Display for EntryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EntryError::Refused(why) => f.write_str(why),
            EntryError::NoProgram(e) => write!(f, "couldn't find this program: {e}"),
            EntryError::Write(p, e) => write!(f, "couldn't write {}: {e}", p.display()),
        }
    }
}

/// `--install-desktop-entry` for a Rivet app: its launcher entry (`desktop`, the text of
/// `data/PROGRAM.desktop`, with `Exec=PROGRAM` pointed at this very program) and its icon, for this
/// user. Returns where the entry went.
pub fn install_entry(program: &str, desktop: &str, icon_svg: &str) -> Result<PathBuf, EntryError> {
    crate::install::refuse_dev("a launcher entry").map_err(EntryError::Refused)?;
    let exe = std::env::current_exe().map_err(|e| EntryError::NoProgram(e.to_string()))?;
    let data = places::data_home();
    let entry = data.join(format!("applications/{program}.desktop"));
    let icon = data.join(format!("icons/hicolor/scalable/apps/{program}.svg"));
    let text = desktop.replace(&format!("Exec={program}"), &format!("Exec=\"{}\"", exe.display()));
    for (p, body) in [(&entry, text.as_str()), (&icon, icon_svg)] {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| EntryError::Write(d.to_path_buf(), e.to_string()))?;
        }
        std::fs::write(p, body).map_err(|e| EntryError::Write(p.clone(), e.to_string()))?;
    }
    let _ = Command::new("update-desktop-database").arg(data.join("applications")).stdout(Stdio::null()).stderr(Stdio::null()).status();
    Ok(entry)
}

/// Start a program with these arguments, apart from this one: it isn't waited on here, and its
/// output goes nowhere.
pub fn spawn(program: &Path, args: &[String]) -> Result<(), String> {
    let mut argv = vec![program.to_string_lossy().to_string()];
    argv.extend(args.iter().cloned());
    spawn_detached(&argv, None)
}

/// A file the desktop would run, or show as a page with scripts of its own, when opened by
/// its name: one that came from someone else (a mail attachment, a file linked from a note)
/// is not handed to [`open_url`].
pub fn runs_when_opened(name: &str) -> bool {
    const RUN: &[&str] = &[
        "desktop",
        "sh",
        "bash",
        "zsh",
        "fish",
        "csh",
        "ksh",
        "py",
        "pyc",
        "pl",
        "rb",
        "php",
        "js",
        "mjs",
        "lua",
        "jar",
        "appimage",
        "run",
        "bin",
        "elf",
        "out",
        "exe",
        "msi",
        "bat",
        "cmd",
        "com",
        "scr",
        "ps1",
        "vbs",
        "lnk",
        "url",
        "deb",
        "rpm",
        "flatpakref",
        "flatpakrepo",
        "snap",
        "html",
        "htm",
        "xhtml",
        "mht",
        "mhtml",
        "svg",
        "svgz",
    ];
    let name = name.trim().to_lowercase();
    // Without an ending the desktop looks inside the file to decide, so it could be anything.
    name.rsplit_once('.').is_none_or(|(_, end)| end.is_empty() || RUN.contains(&end))
}

/// Open a web address or folder with the desktop's default handler.
pub fn open_url(url: &str) -> Result<(), String> {
    spawn_detached(&["xdg-open".into(), url.to_string()], None)
}

/// Open a folder in a file manager: the one chosen for folders, else Rivet Files when it's
/// installed, else an app filed as a file manager. Not `xdg-open` alone: away from GNOME and KDE
/// it hands a folder to the first app that lists folders, which can be an editor.
pub fn show_folder(dir: &Path) -> Result<(), String> {
    if places::in_flatpak() {
        return spawn_detached(&["xdg-open".into(), dir.to_string_lossy().to_string()], None);
    }
    let apps = all_apps();
    let chosen = mimeapps_default("inode/directory");
    if let Some(a) = folder_app(&apps, chosen.as_deref()) {
        return launch_app(a, &[dir.to_path_buf()]);
    }
    if let Some(bin) = rivet_program("rivet-files") {
        return spawn(&bin, &[dir.to_string_lossy().to_string()]);
    }
    spawn_detached(&["xdg-open".into(), dir.to_string_lossy().to_string()], None)
}

/// The app that opens folders: `chosen` (mimeapps.list's default) when it's installed, else
/// Rivet Files, else the first app filed under FileManager that lists folders.
fn folder_app<'a>(apps: &'a [DesktopApp], chosen: Option<&str>) -> Option<&'a DesktopApp> {
    let lists = |a: &&DesktopApp| a.mimes.iter().any(|m| m == "inode/directory");
    chosen.and_then(|id| apps.iter().find(|a| a.id == id)).or_else(|| apps.iter().filter(lists).find(|a| a.id == "rivet-files.desktop")).or_else(|| apps.iter().filter(lists).find(|a| a.categories.iter().any(|c| c == "FileManager")))
}

/// Open with the desktop's default application.
pub fn open_default(apps: &[DesktopApp], mime: &str, path: &Path) -> Result<(), String> {
    // Host .desktop files point at binaries outside the sandbox. The runtime's
    // xdg-open asks the desktop portal to open the file with the real default app.
    if places::in_flatpak() {
        return spawn_detached(&["xdg-open".into(), path.to_string_lossy().to_string()], None);
    }
    if let Some(a) = default_app(apps, mime) {
        return launch_app(a, &[path.to_path_buf()]);
    }
    spawn_detached(&["xdg-open".into(), path.to_string_lossy().to_string()], None)
}

fn which(bin: &str) -> bool {
    std::env::var_os("PATH").map(|p| std::env::split_paths(&p).any(|d| d.join(bin).is_file())).unwrap_or(false)
}

/// The terminal to open: the one chosen in xdg-terminals.list (Settings → Default Apps writes it)
/// when it is installed, else `$TERMINAL`, else the first well-known one found.
fn terminal_command() -> Vec<String> {
    let chosen = crate::defaults::chosen_terminals();
    if !chosen.is_empty() {
        let apps = all_apps();
        if let Some(app) = chosen.iter().find_map(|id| apps.iter().find(|a| &a.id == id)) {
            let args = exec_args(app, &[]);
            if !args.is_empty() {
                return args;
            }
        }
    }
    if let Ok(t) = std::env::var("TERMINAL")
        && !t.is_empty()
        && which(&t)
    {
        return vec![t];
    }
    for t in ["x-terminal-emulator", "kitty", "alacritty", "foot", "wezterm", "ghostty", "gnome-terminal", "kgx", "ptyxis", "konsole", "xfce4-terminal", "tilix", "terminator", "xterm"] {
        if which(t) {
            return vec![t.to_string()];
        }
    }
    vec!["xterm".into()]
}

/// Run a shell command line in this folder (custom actions), maybe in a terminal window that
/// stays open until Enter so its output can be read.
pub fn run_shell(cmd: &str, dir: Option<&Path>, terminal: bool) -> Result<(), String> {
    if !terminal {
        return spawn_detached(&["sh".into(), "-c".into(), cmd.to_string()], dir);
    }
    let args = in_terminal(vec!["sh".into(), "-c".into(), format!("{cmd}; echo; printf 'Press Enter to close'; read _")]);
    spawn_detached(&args, dir)
}

/// A command line run in a new terminal window.
fn in_terminal(cmd: Vec<String>) -> Vec<String> {
    let mut args = terminal_command();
    let name = Path::new(&args[0]).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    // How each terminal is told what to run.
    let flag: &[&str] = match name.as_str() {
        "gnome-terminal" | "kgx" | "ptyxis" => &["--"],
        "wezterm" => &["start", "--"],
        "xfce4-terminal" | "terminator" => &["-x"],
        _ => &["-e"],
    };
    args.extend(flag.iter().map(|s| s.to_string()));
    args.extend(cmd);
    args
}

/// The terminal app that opens now, among these: the one chosen in xdg-terminals.list, else the
/// terminal app whose program is the one found.
pub fn terminal_app(apps: &[DesktopApp]) -> Option<&DesktopApp> {
    if let Some(a) = crate::defaults::chosen_terminals().iter().find_map(|id| apps.iter().find(|a| &a.id == id)) {
        return Some(a);
    }
    let program = |args: &[String]| args.first().and_then(|p| Path::new(p).file_name()).map(|n| n.to_os_string());
    let found = program(&terminal_command())?;
    apps.iter().filter(|a| a.categories.iter().any(|c| c == "TerminalEmulator")).find(|a| program(&exec_args(a, &[])).as_ref() == Some(&found))
}

pub fn open_terminal(dir: &Path) -> Result<(), String> {
    let t = terminal_command();
    spawn_detached(&t, Some(dir))
}

pub fn run_executable(path: &Path) -> Result<(), String> {
    spawn_detached(&[path.to_string_lossy().to_string()], path.parent())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_windows_icon_comes_from_its_entry_by_name_or_window_class() {
        let dir = std::env::temp_dir().join(format!("rivet-xdg-window-icon-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("org.example.Draw.desktop"), "[Desktop Entry]\nNoDisplay=true\nIcon=draw\n[Desktop Action new]\nIcon=other\n").unwrap();
        std::fs::write(dir.join("vendor-chat.desktop"), "[Desktop Entry]\nIcon=chat\nStartupWMClass=Chat\n").unwrap();
        let find = |id: &str| window_icon_in(std::slice::from_ref(&dir), id);
        assert_eq!(find("org.example.Draw").as_deref(), Some("draw"));
        assert_eq!(find("org.example.draw").as_deref(), Some("draw"));
        assert_eq!(find("chat").as_deref(), Some("chat"));
        assert_eq!(find("nothing"), None);
        assert_eq!(find("../vendor-chat"), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn an_apps_source_is_read_from_what_it_runs() {
        let app = |exec: &str| DesktopApp { id: String::new(), name: String::new(), exec: exec.into(), icon: String::new(), mimes: Vec::new(), categories: Vec::new(), terminal: false };
        assert_eq!(app("/usr/bin/flatpak run --branch=stable --arch=x86_64 --command=run.sh dev.aunetx.deezer @@u %U @@").source(), Some(Source::Flatpak));
        assert_eq!(app("/var/lib/snapd/snap/bin/telegram-desktop -- %U").source(), Some(Source::Snap));
        assert_eq!(app("env BAMF_DESKTOP_FILE_HINT=x /snap/bin/moonlight %U").source(), Some(Source::Snap));
        assert_eq!(app("\"/home/me/Applications/figcraft-0.18.1-linux-x86_64.AppImage\" %F").source(), Some(Source::AppImage));
        assert_eq!(app("firefox %u").source(), None);
        assert_eq!(app("rivet-edit --run flatpak").source(), None);
    }

    #[test]
    fn a_folder_goes_to_a_file_manager_not_the_first_app_listing_folders() {
        let app = |id: &str, mimes: &[&str], cats: &[&str]| DesktopApp { id: id.into(), name: id.into(), exec: id.into(), icon: String::new(), mimes: mimes.iter().map(|s| s.to_string()).collect(), categories: cats.iter().map(|s| s.to_string()).collect(), terminal: false };
        let apps = [app("rivet-edit.desktop", &["text/plain", "inode/directory"], &["Development", "TextEditor"]), app("thunar.desktop", &["inode/directory"], &["System", "FileManager"]), app("rivet-files.desktop", &["inode/directory"], &["System", "FileManager"])];
        assert_eq!(folder_app(&apps, None).map(|a| a.id.as_str()), Some("rivet-files.desktop"));
        assert_eq!(folder_app(&apps, Some("thunar.desktop")).map(|a| a.id.as_str()), Some("thunar.desktop"));
        assert_eq!(folder_app(&apps, Some("gone.desktop")).map(|a| a.id.as_str()), Some("rivet-files.desktop"));
        assert_eq!(folder_app(&apps[..2], None).map(|a| a.id.as_str()), Some("thunar.desktop"));
        assert!(folder_app(&apps[..1], None).is_none());
    }

    #[test]
    fn a_lists_first_default_for_a_type_wins() {
        let d = parse_defaults("[Added Associations]\ntext/plain=added.desktop;\n[Default Applications]\ntext/plain=;edit.desktop;other.desktop\ntext/plain=late.desktop\nimage/png = view.desktop\n");
        assert_eq!(d.get("text/plain").map(String::as_str), Some("edit.desktop"));
        assert_eq!(d.get("image/png").map(String::as_str), Some("view.desktop"));
        assert_eq!(d.len(), 2);
    }

    #[test]
    fn a_desktops_own_system_list_is_asked_before_the_shared_ones() {
        let p = |s: &str| PathBuf::from(s);
        let files = mimeapps_lists(&[p("/home/me/.config"), p("/etc/xdg")], &[p("/home/me/.local/share/applications"), p("/usr/share/applications")], &["gnome".into()]);
        let order: Vec<_> = files.iter().map(|f| f.to_string_lossy().to_string()).collect();
        assert_eq!(
            order,
            [
                "/home/me/.config/gnome-mimeapps.list",
                "/home/me/.config/mimeapps.list",
                "/etc/xdg/gnome-mimeapps.list",
                "/etc/xdg/mimeapps.list",
                "/home/me/.local/share/applications/gnome-mimeapps.list",
                "/home/me/.local/share/applications/mimeapps.list",
                "/usr/share/applications/gnome-mimeapps.list",
                "/usr/share/applications/mimeapps.list",
                "/home/me/.local/share/applications/defaults.list",
                "/usr/share/applications/defaults.list",
            ]
        );
    }
}
