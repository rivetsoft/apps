//! What's installed on this computer: each app's program (in ~/.local/bin, where the release
//! archives' installers put them, or anywhere on PATH) and the version it says it is.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::catalog::{Entry, Kind};
use crate::releases::Version;
use rivet_i18n::t;

#[derive(Clone, Debug, PartialEq)]
pub struct Installed {
    pub path: PathBuf,
    pub version: Option<Version>,
    /// In ~/.local/bin, so Rivet Manager can update and remove it. Otherwise it came from
    /// somewhere else (a distribution package, AUR, a build) and is left alone.
    pub ours: bool,
    /// Set for Rivet Manager when it isn't installed anywhere and this is it, running.
    pub running: Running,
}

/// How this program is running, when it wasn't found installed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Running {
    /// Found installed: the usual case.
    No,
    /// From an AppImage: one file, nothing installed.
    AppImage,
    /// From a folder that isn't on PATH (an unpacked download, a build).
    Folder,
}

/// Where programs are installed (the release archives' installers use the same folder).
pub fn bin_home() -> PathBuf {
    std::env::var_os("XDG_BIN_HOME").map(PathBuf::from).filter(|p| p.is_absolute()).unwrap_or_else(|| rivet_xdg::places::home().join(".local/bin"))
}

/// This program's file. When Rivet Manager has updated itself, Linux calls the file it started
/// from "… (deleted)": the new one now in its place is the one to point launchers at.
pub fn this_exe() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    match exe.to_str().and_then(|s| s.strip_suffix(" (deleted)")) {
        Some(p) => Some(PathBuf::from(p)),
        None => Some(exe),
    }
}

/// The file this program started from has been replaced or removed since (an update).
pub fn replaced() -> bool {
    std::fs::read_link("/proc/self/exe").is_ok_and(|p| p.to_string_lossy().ends_with(" (deleted)"))
}

/// Where an install that isn't Rivet Manager's came from, which says where to update it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Flatpak,
    /// The system's own folders (/usr/bin): a distribution package or the AUR.
    Package,
    /// Anywhere else on PATH (/usr/local/bin, a build).
    Elsewhere,
}

impl Installed {
    pub fn source(&self) -> Source {
        let p = self.path.to_string_lossy();
        if p.contains("/flatpak/") {
            Source::Flatpak
        } else if ["/usr/bin/", "/bin/", "/usr/sbin/", "/usr/games/"].iter().any(|d| p.starts_with(d)) {
            Source::Package
        } else {
            Source::Elsewhere
        }
    }

    /// For someone deciding where to update it: "from Flatpak" and so on.
    pub fn origin(&self) -> String {
        match self.source() {
            Source::Flatpak => t!("origin-flatpak").into(),
            Source::Package => t!("origin-packages").into(),
            Source::Elsewhere => t!("origin-folder", folder = self.path.parent().map(|d| d.display().to_string()).unwrap_or_default()),
        }
    }

    /// Why Rivet Manager won't touch it, and where to update it instead.
    pub fn left_alone(&self) -> String {
        match self.source() {
            Source::Flatpak => t!("left-alone-flatpak").into(),
            Source::Package => t!("left-alone-packages").into(),
            Source::Elsewhere => t!("left-alone-folder", folder = self.path.parent().map(|d| d.display().to_string()).unwrap_or_default(), program = crate::host().title),
        }
    }
}

/// The app as a Flatpak, such as Rivet Files from the bundle its releases once carried. Its
/// program isn't on PATH under the app's name, so it's looked for where Flatpak exports it.
fn flatpak(e: &Entry) -> Option<PathBuf> {
    let id = format!("io.github.rivetsoft.{}", e.dist);
    [rivet_xdg::places::data_home().join("flatpak/exports/bin"), PathBuf::from("/var/lib/flatpak/exports/bin")].into_iter().map(|d| d.join(&id)).find(|p| is_exe(p))
}

/// Is the install folder on PATH (so the apps run from a terminal too)?
pub fn bin_home_on_path() -> bool {
    let home = bin_home();
    std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d == home))
}

fn is_exe(p: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

/// The program: in ~/.local/bin first, else on PATH.
pub fn find(bin: &str) -> Option<PathBuf> {
    let mine = bin_home().join(bin);
    if is_exe(&mine) {
        return Some(mine);
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).map(|d| d.join(bin)).find(|p| is_exe(p))
}

/// How long a program is given to say its version: one that's listed, and one just installed,
/// which the disk may be reading for the first time while another install writes to it.
const ASKED: Duration = Duration::from_secs(4);
const NEW: Duration = Duration::from_secs(30);

/// What `PROGRAM --version` says, given a few seconds. None when it isn't a Rivet app.
pub fn version_of(path: &Path) -> Option<Version> {
    parse_version_line(&version_text(path, ASKED)?)
}

/// The same for a program an install or a build just put there, given longer: a slow answer
/// then would read as a program that doesn't start, and put the old version back.
pub fn version_of_new(path: &Path) -> Option<Version> {
    parse_version_line(&version_text(path, NEW)?)
}

/// Whether the program at `path` is another app's under the name that app's program had before
/// (Rivet Files' `rivet`), so it's never taken for the app that has that name now (the rivet
/// command).
fn anothers_old_program(path: &Path, e: &Entry) -> Option<Entry> {
    crate::catalog::known().into_iter().find(|o| o.id != e.id && o.was.is_none() && o.bin_was.as_deref() == Some(e.bin.as_str()) && says_it_is(path, o))
}

/// Refuses to install over another app's program from before a rename (Rivet Files' `rivet`
/// where the rivet-build command would go), which that app still runs from, or to put one ahead of it
/// on the PATH (an older Rivet Files package's /usr/bin/rivet, which its launcher entry runs).
pub fn name_taken(e: &Entry) -> Result<(), String> {
    let Some(bin) = find(&e.bin) else { return Ok(()) };
    match anothers_old_program(&bin, e) {
        Some(o) => Err(t!("error-name-taken", path = bin.display().to_string(), app = o.title)),
        None => Ok(()),
    }
}

/// Whether `PROGRAM --version` names the app (`Rivet Files 0.12.0`), so a program of another
/// app by the same name is never taken for it.
fn says_it_is(path: &Path, e: &Entry) -> bool {
    version_text(path, ASKED).is_some_and(|out| out.lines().next().and_then(|l| l.trim().strip_prefix(e.title.as_str())).is_some_and(|rest| rest.starts_with(' ')))
}

/// Whether the program at `path` is this app from before it was renamed (`Entry::bin_before`).
/// A name only this app ever had (rivet-welcome) is enough. One another program may have
/// (`rivet`, which was Rivet Files' too) has to be a link to the new program, or say the old
/// name and a version (`rivet 0.4.0`, `rivetctl 0.11.0`), as the old program did.
fn is_before(path: &Path, e: &Entry) -> bool {
    let Some(old) = e.bin_before() else { return false };
    if e.bin_was.is_none() {
        return true;
    }
    let new = std::fs::canonicalize(bin_home().join(&e.bin)).ok();
    if new.is_some() && std::fs::canonicalize(path).ok() == new {
        return true;
    }
    version_text(path, ASKED).is_some_and(|out| out.lines().next().and_then(|l| l.trim().strip_prefix(old)).and_then(|rest| rest.strip_prefix(' ')).is_some_and(|v| Version::parse(v).is_some()))
}

/// The app's program in ~/.local/bin under the name it had before it was renamed, when that's
/// there and is this app (`is_before`): the old program itself, or the link left in its place.
pub fn program_before(e: &Entry) -> Option<PathBuf> {
    let old = bin_home().join(e.bin_before()?);
    old.symlink_metadata().ok()?;
    is_before(&old, e).then_some(old)
}

fn version_text(path: &Path, given: Duration) -> Option<String> {
    let mut child = Command::new(path).arg("--version").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if start.elapsed() < given => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
    let mut out = String::new();
    std::io::Read::read_to_string(child.stdout.as_mut()?, &mut out).ok()?;
    Some(out)
}

/// The programs whose names don't say "rivet", which say their own name before their version.
const OTHER_NAMES: [&str; 2] = ["softcore ", "gaugectl "];

/// "Rivet Files 0.7.0", "rivet-notes 0.2.0", "softcore 0.1.0" or "gaugectl 0.1.0" → the version
/// (another program that happens to have the same name doesn't say "rivet", "softcore" or
/// "gaugectl").
pub fn parse_version_line(out: &str) -> Option<Version> {
    let line = out.lines().next()?.trim();
    let lower = line.to_lowercase();
    if !lower.contains("rivet") && !OTHER_NAMES.iter().any(|n| lower.starts_with(n)) {
        return None;
    }
    line.split_whitespace().last().and_then(Version::parse)
}

/// The app's program as one of the system's packages installed it, found beside Rivet Manager's
/// own copy or alone: what Rivet Manager steps aside for.
#[derive(Clone, Debug, PartialEq)]
pub struct Packaged {
    pub path: PathBuf,
    pub version: Option<Version>,
    pub owner: Owner,
}

/// The package manager that installed a program, and the package it's in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Owner {
    /// rpm, dpkg or pacman.
    pub tool: &'static str,
    pub package: String,
}

/// The app's program from the system's packages: the first on PATH outside ~/.local/bin that
/// rpm, dpkg or pacman says is one of its packages' files. A program put in /usr/bin some other
/// way (make install) isn't one. (Runs those tools: keep it off the UI thread.)
pub fn packaged(e: &Entry) -> Option<Packaged> {
    if let Some(p) = pretend_packaged(e) {
        return p;
    }
    let path = std::env::var_os("PATH")?;
    let home = bin_home();
    let program = std::env::split_paths(&path).filter(|d| *d != home).map(|d| d.join(&e.bin)).find(|p| is_exe(p))?;
    let owner = owner(&program)?;
    Some(Packaged { version: version_of(&program), path: program, owner })
}

/// Checks: `RIVET_WELCOME_PACKAGED=files=0.16.0` pretends the system's packages have those.
fn pretend_packaged(e: &Entry) -> Option<Option<Packaged>> {
    let spec = std::env::var("RIVET_WELCOME_PACKAGED").ok()?;
    let found = spec.split(',').filter_map(|p| p.split_once('=')).find(|(id, _)| *id == e.id).map(|(_, v)| Packaged { path: PathBuf::from("/usr/bin").join(&e.bin), version: Version::parse(v), owner: Owner { tool: "rpm", package: e.dist.clone() } });
    Some(found)
}

/// Which package installed `path`, asked of each package manager this system has.
pub fn owner(path: &Path) -> Option<Owner> {
    // dpkg knows a file by the path its package names, which may be /bin on a merged /usr.
    let real = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let paths = if real == path { vec![path.to_path_buf()] } else { vec![path.to_path_buf(), real] };
    for p in &paths {
        let arg = p.to_string_lossy().into_owned();
        let asked: [(&'static str, &str, Vec<&str>); 3] = [("rpm", "rpm", vec!["-qf", "--qf", "%{NAME}\\n", &arg]), ("dpkg", "dpkg-query", vec!["-S", &arg]), ("pacman", "pacman", vec!["-Qqo", &arg])];
        for (tool, program, args) in asked {
            if !on_path(program) {
                continue;
            }
            if let Some(package) = run(program, &args, ASKED).and_then(|out| package_in(tool, &out)) {
                return Some(Owner { tool, package });
            }
        }
    }
    None
}

/// The package's name in what rpm -qf, dpkg-query -S or pacman -Qqo said when it found one:
/// "rivet-files", "rivet-files: /usr/bin/rivet-files" (dpkg; "a, b: path" when two share it).
fn package_in(tool: &str, out: &str) -> Option<String> {
    let line = out.lines().next()?.trim();
    let name = match tool {
        "dpkg" => line.split_once(": ")?.0.split(',').next()?.trim(),
        _ => line,
    };
    // A package's name never has a space: anything else is a message, not a name.
    let name = name.split(':').next()?.trim();
    (!name.is_empty() && !name.contains(char::is_whitespace)).then(|| name.to_string())
}

fn on_path(program: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| is_exe(&d.join(program))))
}

/// What a program printed, when it finished in time and said it succeeded.
fn run(program: &str, args: &[&str], given: Duration) -> Option<String> {
    let mut child = Command::new(program).args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s,
            Ok(None) if start.elapsed() < given => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    };
    let mut out = String::new();
    std::io::Read::read_to_string(child.stdout.as_mut()?, &mut out).ok()?;
    status.success().then_some(out)
}

/// Checks pretend what's installed (`RIVET_WELCOME_INSTALLED`).
pub(crate) fn pretending() -> bool {
    std::env::var_os("RIVET_WELCOME_INSTALLED").is_some()
}

/// Checks: `RIVET_WELCOME_INSTALLED=files=0.6.0,notes=0.2.0` pretends those are installed.
fn pretend(e: &Entry) -> Option<Option<Installed>> {
    let spec = std::env::var("RIVET_WELCOME_INSTALLED").ok()?;
    let found = spec.split(',').filter_map(|p| p.split_once('=')).find(|(id, _)| *id == e.id).map(|(_, v)| match v {
        // `manager=appimage`: Rivet Manager as it is when run from an AppImage.
        "appimage" => Installed { path: "/home/you/Rivet_Manager.AppImage".into(), version: Version::parse(crate::host().version), ours: false, running: Running::AppImage },
        _ => Installed { path: bin_home().join(&e.bin), version: Version::parse(v), ours: true, running: Running::No },
    });
    Some(found)
}

/// Is this app installed, and which version? (Runs the program: keep it off the UI thread.)
pub fn detect(e: &Entry) -> Option<Installed> {
    if let Some(p) = pretend(e) {
        return p;
    }
    // An install from before a rename (Rivet Welcome's, or Rivet Files' `rivet`) is this app,
    // to update.
    let found = find(&e.bin).filter(|p| anothers_old_program(p, e).is_none()).or_else(|| e.bin_before().and_then(find).filter(|p| is_before(p, e))).or_else(|| e.bin_was.as_deref().filter(|_| e.was.is_none()).and_then(find).filter(|p| says_it_is(p, e))).and_then(|path| {
        let version = version_of(&path);
        let ours = path.parent() == Some(bin_home().as_path());
        Some(Installed { path, version, ours, running: Running::No }).filter(|i| is_this_app(e, i))
    });
    // A Flatpak can take longer than the few seconds given to say its version: it's installed
    // either way.
    let found = found.or_else(|| flatpak(e).map(|path| Installed { version: version_of(&path), path, ours: false, running: Running::No }));
    // The program using this (Rivet Manager, rivet-tui) is here even when it isn't installed:
    // someone is using it.
    found.or_else(|| (e.id == crate::host().app).then(this_program).flatten())
}

/// Whether a program found under the app's name is the app. One that doesn't say a Rivet app's
/// version isn't, except a utility from the system's packages built before it said one (Arch's
/// rivet-cursors from Softcore 0.6.0): it's still this app, left to the packages, so a second
/// copy isn't installed in front of it.
fn is_this_app(e: &Entry, i: &Installed) -> bool {
    i.version.is_some() || (e.utility && i.source() == Source::Package)
}

/// This program as it is running now: the AppImage it came in, or the file itself.
fn this_program() -> Option<Installed> {
    let exe = std::env::current_exe().ok()?;
    let (path, running) = match appimage(&exe) {
        Some(file) => (file, Running::AppImage),
        None => (exe, Running::Folder),
    };
    Some(Installed { path, version: Version::parse(crate::host().version), ours: false, running })
}

/// The AppImage file this program was started from. Both variables are checked against where
/// the program is, since a program started by another AppImage inherits that one's.
fn appimage(exe: &Path) -> Option<PathBuf> {
    let file = PathBuf::from(std::env::var_os("APPIMAGE")?);
    let dir = PathBuf::from(std::env::var_os("APPDIR")?);
    (file.is_absolute() && exe.starts_with(&dir)).then_some(file)
}

/// Start the app (detached; it outlives this window).
pub fn open(e: &Entry, path: &Path) -> Result<(), String> {
    use std::os::unix::process::CommandExt;
    let mut cmd = Command::new(path);
    cmd.args(&e.open_args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    // Its own session, so closing this window doesn't take it along.
    // SAFETY: setsid is async-signal-safe, so it may run between fork and exec.
    unsafe {
        cmd.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    let mut child = cmd.spawn().map_err(|e| t!("error-start", error = e.to_string()))?;
    // Collected when it ends, so it doesn't linger as a zombie while this program runs.
    std::thread::spawn(move || child.wait());
    Ok(())
}

/// The app's own files outside its program: the launcher entries that run it, and its icons.
pub fn app_files(e: &Entry) -> Vec<PathBuf> {
    let data = rivet_xdg::places::data_home();
    let mut out = launchers(&bin_home().join(&e.bin));
    if let Ok(sizes) = std::fs::read_dir(data.join("icons/hicolor")) {
        for s in sizes.flatten() {
            for ext in ["svg", "png"] {
                let p = s.path().join(format!("apps/{}.{ext}", e.dist));
                if p.is_file() {
                    out.push(p);
                }
            }
        }
    }
    out
}

/// The launcher entries that run this program.
pub fn launchers(bin: &Path) -> Vec<PathBuf> {
    let data = rivet_xdg::places::data_home();
    let quoted = format!("\"{}\"", bin.display());
    let plain = bin.display().to_string();
    let mut out = Vec::new();
    if let Ok(dir) = std::fs::read_dir(data.join("applications")) {
        for f in dir.flatten() {
            let p = f.path();
            if p.extension().is_some_and(|x| x == "desktop")
                && let Ok(text) = std::fs::read_to_string(&p)
                && text.lines().any(|l| l.starts_with("Exec=") && (l.contains(&quoted) || l[5..].split_whitespace().next() == Some(plain.as_str())))
            {
                out.push(p);
            }
        }
    }
    out
}

/// Everything of the app's in the user's folders: its programs (under its name, its name from
/// before a rename, which runs it too, and Rivet Files' old `rivet`), the launcher entries that
/// run them, its icons, and what's in its own folders. Programs first.
pub fn installed_files(e: &Entry) -> Vec<PathBuf> {
    // Another app's program from before a rename has this name (Rivet Files' `rivet`): nothing
    // here is this app's.
    if anothers_old_program(&bin_home().join(&e.bin), e).is_some() {
        return Vec::new();
    }
    // Its files from before a rename, when the program there is this app's: a launcher entry
    // that runs another program by that name (Rivet Files' `rivet`) is that one's.
    let before = e.before().filter(|_| program_before(e).is_some());
    let old = old_program(e);
    let mut out: Vec<PathBuf> = std::iter::once(bin_home().join(&e.bin)).chain(program_before(e)).chain(old.clone()).filter(|p| p.symlink_metadata().is_ok()).collect();
    out.extend(app_files(e));
    out.extend(before.iter().flat_map(app_files));
    out.extend(old.iter().flat_map(|p| launchers(p)));
    for dir in own_folders(e) {
        files_in(&dir, &mut out);
    }
    let mut seen = std::collections::HashSet::new();
    out.retain(|p| seen.insert(p.clone()));
    out
}

/// Whether this is one of the app's programs in ~/.local/bin, rather than one of its other files.
pub fn is_program(p: &Path) -> bool {
    p.parent() == Some(bin_home().as_path())
}

/// Folders only this app puts things in: the libraries it loads from beside its program
/// (`lib/rivet-reader`, Rivet Reader's PDFium), and the plugins that come with Rivet Shell.
fn own_folders(e: &Entry) -> Vec<PathBuf> {
    let home = bin_home();
    let mut out = Vec::new();
    if e.bin.starts_with("rivet-") {
        out.push(home.parent().unwrap_or(&home).join("lib").join(&e.bin));
    }
    if e.bin == "rivet-shell" {
        out.push(rivet_xdg::places::data_home().join("rivet-shell/included"));
    }
    out
}

/// Copies an installer never got to move in, because it was stopped halfway (the power went,
/// its time ran out): `.PROGRAM.rivet-new-PID` beside the program and `FILE.rivet-new-PID`
/// among its libraries, as utilities/lib/install-app.sh names them.
pub(crate) fn unfinished_copies(e: &Entry) -> Vec<PathBuf> {
    let beside = format!(".{}.rivet-new-", e.bin);
    let mut out: Vec<PathBuf> = std::fs::read_dir(bin_home()).into_iter().flatten().flatten().map(|f| f.path()).filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with(&beside))).collect();
    for dir in own_folders(e) {
        files_in(&dir, &mut out);
    }
    out.retain(|p| p.file_name().and_then(|n| n.to_str()).and_then(|n| n.rsplit_once(".rivet-new-")).is_some_and(|(_, pid)| !pid.is_empty() && pid.bytes().all(|b| b.is_ascii_digit())));
    out
}

/// The files and links in a folder and the folders in it (a link to a folder isn't followed).
fn files_in(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(list) = std::fs::read_dir(dir) else { return };
    for f in list.flatten() {
        let p = f.path();
        match f.file_type() {
            Ok(t) if t.is_dir() => files_in(&p, out),
            Ok(_) => out.push(p),
            Err(_) => {}
        }
    }
}

/// The launcher reads its entries again.
pub fn entries_changed() {
    let _ = Command::new("update-desktop-database").arg(rivet_xdg::places::data_home().join("applications")).stdout(Stdio::null()).stderr(Stdio::null()).status();
}

/// Take the app's programs, launcher entries, icons and own folders away (the caller holds its
/// lock).
pub fn clear(e: &Entry) -> Result<(), String> {
    for f in installed_files(e) {
        match std::fs::remove_file(&f) {
            Err(err) if is_program(&f) && err.kind() != std::io::ErrorKind::NotFound => {
                return Err(t!("error-remove", path = f.display().to_string(), error = err.to_string()));
            }
            _ => {}
        }
    }
    for dir in own_folders(e) {
        let _ = std::fs::remove_dir_all(dir);
    }
    entries_changed();
    Ok(())
}

/// What the app set up that starts its program from outside the launcher, taken away by the
/// program itself while it's still here: Rivet Files as the desktop's file picker, Rivet
/// Shell's service and Rivet Calendar's reminders. Left alone when it starts a copy from
/// somewhere else (a Flatpak, a package).
fn unregister(e: &Entry) {
    let (file, args): (PathBuf, &[&str]) = match e.id.as_str() {
        "files" => (rivet_xdg::places::data_home().join("dbus-1/services/org.freedesktop.impl.portal.desktop.rivet.service"), &["--file-picker", "off"]),
        "shell" => (rivet_xdg::places::config_home().join("systemd/user/rivet-shell.service"), &["--remove-service"]),
        "calendar" => (rivet_xdg::places::config_home().join("systemd/user/rivet-calendar-reminders.service"), &["reminders", "--remove-service"]),
        _ => return,
    };
    let Ok(text) = std::fs::read_to_string(&file) else { return };
    let starts = text.lines().filter_map(|l| l.strip_prefix("Exec=").or_else(|| l.strip_prefix("ExecStart="))).filter_map(|c| c.split_whitespace().next()).map(|p| PathBuf::from(p.trim_matches('"')));
    let ours: Vec<PathBuf> = std::iter::once(bin_home().join(&e.bin)).chain(old_program(e)).collect();
    if let Some(program) = starts.into_iter().find(|p| ours.contains(p)).filter(|p| is_exe(p)) {
        let _ = Command::new(program).args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
    }
}

/// The program this app had before only its program was renamed (Rivet Files' `rivet`), when
/// it's still in ~/.local/bin and is this app: a program that says it's this app, or a link to the
/// new one. Any other program by that name is never taken for it.
pub fn old_program(e: &Entry) -> Option<PathBuf> {
    // An app renamed whole keeps its old program's name as a link (`program_before`).
    if e.was.is_some() {
        return None;
    }
    let old = bin_home().join(e.bin_was.as_deref()?);
    old.symlink_metadata().ok()?;
    let new = std::fs::canonicalize(bin_home().join(&e.bin)).ok();
    let links_to_new = new.is_some() && std::fs::canonicalize(&old).ok() == new;
    (links_to_new || says_it_is(&old, e)).then_some(old)
}

/// Once the new program is in, takes the old one away (see `old_program`) with the launcher
/// entries that run it, and points a session bus service that started it (Rivet Files as the
/// file picker) at the new one. The caller holds the app's lock.
pub fn remove_old_program(e: &Entry) -> Result<(), String> {
    let new = bin_home().join(&e.bin);
    if !is_exe(&new) {
        return Ok(());
    }
    let Some(old) = old_program(e) else {
        return Ok(());
    };
    let entries = launchers(&old);
    repoint_services(&old, &new);
    std::fs::remove_file(&old).map_err(|err| t!("error-remove", path = old.display().to_string(), error = err.to_string()))?;
    for f in entries {
        let _ = std::fs::remove_file(f);
    }
    let _ = Command::new("update-desktop-database").arg(rivet_xdg::places::data_home().join("applications")).stdout(Stdio::null()).stderr(Stdio::null()).status();
    Ok(())
}

/// Session bus services of this user's (`~/.local/share/dbus-1/services`) that start `old`
/// start `new` instead.
fn repoint_services(old: &Path, new: &Path) {
    let dir = rivet_xdg::places::data_home().join("dbus-1/services");
    let Ok(list) = std::fs::read_dir(&dir) else {
        return;
    };
    let old = old.display().to_string();
    for f in list.flatten() {
        let p = f.path();
        let Ok(text) = std::fs::read_to_string(&p) else {
            continue;
        };
        let mut changed = false;
        let lines: Vec<String> = text
            .lines()
            .map(|l| match l.strip_prefix("Exec=") {
                Some(cmd) if cmd.split_whitespace().next() == Some(old.as_str()) => {
                    changed = true;
                    format!("Exec={}{}", new.display(), &cmd[old.len()..])
                }
                _ => l.to_string(),
            })
            .collect();
        if changed {
            let _ = std::fs::write(&p, lines.join("\n") + "\n");
        }
    }
}

/// The program this app had under its name before a rename (Rivet Welcome's), when it's still
/// in ~/.local/bin as a program of its own, beside this one and not as the link to it.
pub fn leftover_before(e: &Entry) -> Option<PathBuf> {
    let old = program_before(e)?;
    let own = old.symlink_metadata().is_ok_and(|m| m.is_file());
    (own && this_exe().as_deref() != Some(old.as_path())).then_some(old)
}

/// Takes that older program away, with the launcher entries that run it, its icon and, for
/// Rivet Manager, the tray's old sign-in entry. The app itself and its settings stay.
pub fn remove_before(e: &Entry) -> Result<(), String> {
    let _lock = crate::install::lock(&e.id)?;
    let Some(old) = leftover_before(e) else {
        return Ok(());
    };
    let mut files = e.before().as_ref().map(app_files).unwrap_or_default();
    if e.kind == Kind::Manager {
        files.push(crate::paths::old_tray_autostart());
    }
    std::fs::remove_file(&old).map_err(|err| t!("error-remove", path = old.display().to_string(), error = err.to_string()))?;
    for f in files {
        let _ = std::fs::remove_file(f);
    }
    let _ = Command::new("update-desktop-database").arg(rivet_xdg::places::data_home().join("applications")).stdout(Stdio::null()).stderr(Stdio::null()).status();
    Ok(())
}

/// Take the app off this computer: its program in ~/.local/bin, the launcher entries that run
/// it, and its icons. Settings and documents stay.
pub fn remove(e: &Entry) -> Result<(), String> {
    // Not while it's being installed or updated.
    let _lock = crate::install::lock(&e.id)?;
    let bin = bin_home().join(&e.bin);
    // A compositor takes its session's files away itself, while its program is still here.
    if e.kind == Kind::Compositor && is_exe(&bin) {
        let _ = Command::new(&bin).arg("uninstall").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
    }
    unregister(e);
    clear(e)?;
    crate::install::forget_backup(&e.id);
    // Installed again later, it comes at the newest version rather than the one it was kept at.
    crate::pin::forget(&e.id)?;
    if e.kind == Kind::Compositor && crate::session::supported() {
        crate::session::remove(crate::session::Ask::here()).map_err(|r| t!("error-still-listed", app = crate::session::NAME, reason = r.reason()))?;
    }
    // Rivet Manager itself: the tray no longer starts at sign-in.
    if e.kind == Kind::Manager {
        for p in [crate::paths::tray_autostart(), crate::paths::old_tray_autostart()] {
            match std::fs::remove_file(&p) {
                Err(err) if err.kind() != std::io::ErrorKind::NotFound => {
                    return Err(t!("error-remove", path = p.display().to_string(), error = err.to_string()));
                }
                _ => {}
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_utility_from_the_packages_that_says_no_version_is_still_the_app() {
        let known = crate::catalog::known();
        let cursors = known.iter().find(|e| e.id == "cursors").unwrap();
        let notes = known.iter().find(|e| e.id == "notes").unwrap();
        let at = |p: &str, v: Option<&str>| Installed { path: p.into(), version: v.and_then(Version::parse), ours: false, running: Running::No };
        assert!(is_this_app(cursors, &at("/usr/bin/rivet-cursors", None)));
        assert!(!is_this_app(cursors, &at("/opt/x/rivet-cursors", None)), "only the system's packages");
        assert!(!is_this_app(notes, &at("/usr/bin/rivet-notes", None)), "only a utility");
        assert!(is_this_app(notes, &at("/usr/bin/rivet-notes", Some("0.7.0"))));
    }

    /// The folders are named by the environment, so this runs as a program of its own.
    #[test]
    fn an_older_program_under_the_old_name_is_removed_and_a_link_is_left_alone() {
        let home = std::env::temp_dir().join(format!("rivet-install-before-{}", std::process::id()));
        let (bin, data, config, cache) = (home.join("bin"), home.join("data"), home.join("config"), home.join("cache"));
        if !crate::in_its_own_process("local::tests::an_older_program_under_the_old_name_is_removed_and_a_link_is_left_alone", &[("XDG_BIN_HOME", bin.as_os_str()), ("XDG_DATA_HOME", data.as_os_str()), ("XDG_CONFIG_HOME", config.as_os_str()), ("XDG_CACHE_HOME", cache.as_os_str())]) {
            return;
        }
        // This process's own folders are the ones the first named.
        let home = PathBuf::from(std::env::var_os("XDG_BIN_HOME").unwrap()).parent().unwrap().to_path_buf();
        let (bin, data, config, cache) = (home.join("bin"), home.join("data"), home.join("config"), home.join("cache"));
        let _ = std::fs::remove_dir_all(&home);
        for d in [bin.clone(), data.join("applications"), data.join("icons/hicolor/scalable/apps"), config.join("autostart"), cache] {
            std::fs::create_dir_all(d).unwrap();
        }
        let manager = crate::catalog::known().into_iter().find(|e| e.kind == Kind::Manager).unwrap();
        assert_eq!(leftover_before(&manager), None, "nothing there");
        std::fs::write(bin.join("rivet-manager"), "new").unwrap();
        std::os::unix::fs::symlink("rivet-manager", bin.join("rivet-welcome")).unwrap();
        assert_eq!(leftover_before(&manager), None, "the link that runs Rivet Manager isn't an older program");
        remove_before(&manager).unwrap();
        assert!(bin.join("rivet-welcome").symlink_metadata().is_ok());
        std::fs::remove_file(bin.join("rivet-welcome")).unwrap();
        std::fs::write(bin.join("rivet-welcome"), "old").unwrap();
        let old_entry = data.join("applications/rivet-welcome.desktop");
        std::fs::write(&old_entry, format!("[Desktop Entry]\nExec=\"{}\"\n", bin.join("rivet-welcome").display())).unwrap();
        let new_entry = data.join("applications/rivet-manager.desktop");
        std::fs::write(&new_entry, format!("[Desktop Entry]\nExec=\"{}\"\n", bin.join("rivet-manager").display())).unwrap();
        let old_icon = data.join("icons/hicolor/scalable/apps/rivet-welcome.svg");
        std::fs::write(&old_icon, "<svg/>").unwrap();
        std::fs::write(crate::paths::old_tray_autostart(), "x").unwrap();
        std::fs::write(crate::paths::tray_autostart(), "x").unwrap();
        assert_eq!(leftover_before(&manager), Some(bin.join("rivet-welcome")));
        remove_before(&manager).unwrap();
        assert!(!bin.join("rivet-welcome").exists() && !old_entry.exists() && !old_icon.exists() && !crate::paths::old_tray_autostart().exists(), "Rivet Welcome's program, entry, icon and sign-in entry are gone");
        assert!(bin.join("rivet-manager").exists() && new_entry.exists() && crate::paths::tray_autostart().exists(), "Rivet Manager's own stay");
        assert_eq!(leftover_before(&manager), None);
        let _ = std::fs::remove_dir_all(&home);
    }

    /// Rivet Build was Rivet CLI, and its program `rivet`, which was Rivet Files' before that.
    /// An old Rivet CLI is found and updated, and its `rivet` stays as a link to rivet-build.
    /// Rivet Files' old `rivet`, or anyone else's, is never taken for it or removed with it.
    #[test]
    fn an_old_rivet_is_rivet_build_only_when_it_says_so() {
        let home = std::env::temp_dir().join(format!("rivet-install-build-{}", std::process::id()));
        let (bin, data) = (home.join("bin"), home.join("data"));
        if !crate::in_its_own_process("local::tests::an_old_rivet_is_rivet_build_only_when_it_says_so", &[("XDG_BIN_HOME", bin.as_os_str()), ("XDG_DATA_HOME", data.as_os_str()), ("PATH", bin.as_os_str())]) {
            return;
        }
        let home = PathBuf::from(std::env::var_os("XDG_BIN_HOME").unwrap()).parent().unwrap().to_path_buf();
        let (bin, data) = (home.join("bin"), home.join("data"));
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(data.join("applications")).unwrap();
        std::fs::create_dir_all(&bin).unwrap();
        let k = crate::catalog::known();
        let (build, files, tui) = (k.iter().find(|e| e.id == "build").unwrap(), k.iter().find(|e| e.id == "files").unwrap(), k.iter().find(|e| e.id == "tui").unwrap());
        let program = |name: &str, says: &str| {
            let p = bin.join(name);
            let _ = std::fs::remove_file(&p);
            std::fs::write(&p, format!("#!/bin/sh\necho '{says}'\n")).unwrap();
            std::fs::set_permissions(&p, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
        };
        program("rivet", "Rivet Files 0.11.1");
        let entry = data.join("applications/rivet-files.desktop");
        std::fs::write(&entry, format!("[Desktop Entry]\nExec=\"{}\"\n", bin.join("rivet").display())).unwrap();
        assert!(detect(build).is_none(), "Rivet Files' old program isn't Rivet Build");
        assert_eq!(program_before(build), None);
        clear(build).unwrap();
        assert!(bin.join("rivet").exists() && entry.exists(), "removing Rivet Build leaves Rivet Files alone");
        assert_eq!(detect(files).and_then(|i| i.version), Version::parse("0.11.1"), "it's still Rivet Files, to update");
        // Another program by that name that says a version isn't it either.
        program("rivet", "rivet version 3");
        assert!(detect(build).is_none());
        // Rivet CLI, as it was released: this app, to update.
        program("rivet", "rivet 0.4.0");
        assert_eq!(detect(build).and_then(|i| i.version), Version::parse("0.4.0"));
        assert_eq!(program_before(build), Some(bin.join("rivet")));
        assert_eq!(leftover_before(build), Some(bin.join("rivet")));
        assert_eq!(old_program(build), None, "it's left as a link, not taken away");
        assert_eq!(old_program(files), None, "Rivet CLI isn't Rivet Files' old program");
        // Updated: rivet-build is in, and rivet is a link to it, as its install.sh leaves it.
        program("rivet-build", "rivet-build 0.5.0");
        std::fs::remove_file(bin.join("rivet")).unwrap();
        std::os::unix::fs::symlink("rivet-build", bin.join("rivet")).unwrap();
        assert_eq!(detect(build).map(|i| (i.path, i.version)), Some((bin.join("rivet-build"), Version::parse("0.5.0"))));
        assert_eq!(leftover_before(build), None, "a link is no leftover");
        let mine = installed_files(build);
        assert!(mine.contains(&bin.join("rivet-build")) && mine.contains(&bin.join("rivet")), "{mine:?}");
        clear(build).unwrap();
        assert!(!bin.join("rivet-build").exists() && bin.join("rivet").symlink_metadata().is_err(), "the program and its old name both go");
        // rivetctl is Rivet Manager TUI the same way.
        program("rivetctl", "rivetctl 0.11.0");
        assert_eq!(detect(tui).map(|i| (i.path, i.version)), Some((bin.join("rivetctl"), Version::parse("0.11.0"))));
        program("rivetctl", "something else 1.0.0");
        assert!(detect(tui).is_none());
        let _ = std::fs::remove_dir_all(&home);
    }

    /// Removing Rivet Files stops it being the desktop's file picker first, and removing Rivet
    /// Reader takes its PDFium with it (STE-446).
    #[test]
    fn removing_an_app_takes_what_it_set_up() {
        let home = std::env::temp_dir().join(format!("rivet-install-remove-{}", std::process::id()));
        let (bin, data, config, cache) = (home.join("bin"), home.join("data"), home.join("config"), home.join("cache"));
        if !crate::in_its_own_process("local::tests::removing_an_app_takes_what_it_set_up", &[("XDG_BIN_HOME", bin.as_os_str()), ("XDG_DATA_HOME", data.as_os_str()), ("XDG_CONFIG_HOME", config.as_os_str()), ("XDG_CACHE_HOME", cache.as_os_str()), ("PATH", "/usr/bin:/bin".as_ref())]) {
            return;
        }
        let home = PathBuf::from(std::env::var_os("XDG_BIN_HOME").unwrap()).parent().unwrap().to_path_buf();
        let (bin, data) = (home.join("bin"), home.join("data"));
        let _ = std::fs::remove_dir_all(&home);
        for d in [bin.clone(), data.join("applications"), data.join("dbus-1/services"), home.join("lib/rivet-reader/licenses")] {
            std::fs::create_dir_all(d).unwrap();
        }
        let log = home.join("asked");
        let files = bin.join("rivet-files");
        std::fs::write(&files, format!("#!/bin/sh\n[ \"$1\" = --version ] && echo 'Rivet Files 0.13.0' && exit\necho \"$@\" >> '{}'\n", log.display())).unwrap();
        std::fs::set_permissions(&files, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
        let service = data.join("dbus-1/services/org.freedesktop.impl.portal.desktop.rivet.service");
        std::fs::write(&service, format!("[D-BUS Service]\nName=org.freedesktop.impl.portal.desktop.rivet\nExec={} --portal\n", files.display())).unwrap();
        let k = crate::catalog::known();
        remove(k.iter().find(|e| e.id == "files").unwrap()).unwrap();
        assert_eq!(std::fs::read_to_string(&log).unwrap_or_default(), "--file-picker off\n", "Rivet Files was asked to stop being the file picker");
        assert!(!files.exists());

        let reader = bin.join("rivet-reader");
        std::fs::write(&reader, "#!/bin/sh\necho 'Rivet Reader 0.2.0'\n").unwrap();
        std::fs::set_permissions(&reader, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
        std::fs::write(home.join("lib/rivet-reader/libpdfium.so"), "pdfium").unwrap();
        std::fs::write(home.join("lib/rivet-reader/licenses/pdfium.txt"), "license").unwrap();
        remove(k.iter().find(|e| e.id == "reader").unwrap()).unwrap();
        assert!(!reader.exists() && !home.join("lib/rivet-reader").exists(), "its PDFium went with it");
        assert!(home.join("lib").is_dir(), "the folder of every app's libraries stays");
        let _ = std::fs::remove_dir_all(&home);
    }

    /// An install is checked by asking the new program its version, and a program whose answer
    /// isn't read is taken for one that doesn't start and put back: gaugectl's wasn't, so it
    /// could never be installed or built here. Every program in the catalog says its name or
    /// its title before its version.
    #[test]
    fn every_program_in_the_catalog_has_a_version_line_that_reads() {
        for e in crate::catalog::known() {
            for name in [&e.bin, &e.title] {
                assert_eq!(parse_version_line(&format!("{name} 1.2.3\n")), Version::parse("1.2.3"), "{name}");
            }
        }
    }

    #[test]
    fn package_names_from_each_package_manager() {
        assert_eq!(package_in("rpm", "rivet-files\n"), Some("rivet-files".into()));
        assert_eq!(package_in("pacman", "softcore\n"), Some("softcore".into()));
        assert_eq!(package_in("dpkg", "rivet-files: /usr/bin/rivet-files\n"), Some("rivet-files".into()));
        assert_eq!(package_in("dpkg", "rivet-files:amd64: /usr/bin/rivet-files\n"), Some("rivet-files".into()));
        assert_eq!(package_in("dpkg", "a, b: /usr/bin/x\n"), Some("a".into()));
        assert_eq!(package_in("rpm", "file /usr/bin/x is not owned by any package\n"), None);
        assert_eq!(package_in("rpm", ""), None);
    }

    #[test]
    fn where_installs_came_from() {
        let at = |p: &str| Installed { path: p.into(), version: None, ours: false, running: Running::No };
        assert_eq!(at("/usr/bin/rivet-files").source(), Source::Package);
        assert_eq!(at("/var/lib/flatpak/exports/bin/io.github.rivetsoft.rivet-files").source(), Source::Flatpak);
        assert_eq!(at("/usr/local/bin/rivet-shell").source(), Source::Elsewhere);
        assert!(at("/usr/local/bin/rivet-shell").origin().contains("/usr/local/bin"));
    }

    #[test]
    fn version_lines() {
        assert_eq!(parse_version_line("Rivet Files 0.7.0\n"), Version::parse("0.7.0"));
        assert_eq!(parse_version_line("rivet-notes 0.2.0"), Version::parse("0.2.0"));
        assert_eq!(parse_version_line("rivet-shell 0.1.0-beta.1"), Version::parse("0.1.0-beta.1"));
        assert_eq!(parse_version_line("softcore 0.1.0\n"), Version::parse("0.1.0"));
        assert_eq!(parse_version_line("gaugectl 0.1.0\n"), Version::parse("0.1.0"));
        assert_eq!(parse_version_line("softcorex 0.1.0"), None);
        assert_eq!(parse_version_line("gaugectlx 0.1.0"), None);
        assert_eq!(parse_version_line("rivet 2.1 (some other program)"), None);
        assert_eq!(parse_version_line("GNU coreutils 9.4"), None);
        assert_eq!(parse_version_line(""), None);
    }
}
