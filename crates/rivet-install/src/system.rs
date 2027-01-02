//! System updates: the packages the computer itself is made of, beside the Rivet apps.
//!
//! On Rivet Mixtape (a CachyOS install with Rivet's [rivet] repository and rivet-desktop; its
//! live session is never updated), Rivet
//! Manager is the system updater: one update covers pacman (Arch's, CachyOS's and Rivet's
//! repositories) and Flatpak. Everywhere else another program already has that job, so this is
//! off until the person turns it on, and then it only goes through PackageKit (or pkg, on
//! FreeBSD); until then the engine names the updater that's there, to open.
//!
//! Looking for updates never needs a password and never touches the system's package lists: on
//! pacman the lists are downloaded into the cache folder and pacman reads them from there, as
//! checkupdates does. Updating runs one fixed command as root (pkexec, sudo in a terminal), never
//! a shell: the package manager by its whole path in a system folder, with arguments written
//! here. Design in docs/system-updates.md.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use rivet_i18n::t;
use serde_json::{Value, json};

pub use crate::session::Ask;

/// Where the engine looks: this computer, or a folder and stand-in programs for a check.
#[derive(Clone, Debug)]
pub struct Env {
    /// "/" here; a test's folder with its own etc/os-release, proc and var/lib/pacman.
    pub root: PathBuf,
    /// Stand-in programs for a check, found only in this folder. They're never run as root:
    /// with this set nothing asks for a password.
    pub programs: Option<PathBuf>,
    /// Where the downloaded package lists and the last check are kept.
    pub cache: PathBuf,
    /// The desktop's name (XDG_CURRENT_DESKTOP), which picks between two updaters found.
    pub desktop: String,
}

/// The system folders programs are run from. A program in the person's own folders is never
/// run as root, whatever PATH says.
const SYSTEM_DIRS: [&str; 6] = ["usr/bin", "usr/sbin", "usr/local/bin", "usr/local/sbin", "bin", "sbin"];

impl Env {
    /// This computer. Checks: RIVET_SYSTEM_ROOT and RIVET_SYSTEM_PROGRAMS name a folder to read
    /// as the system and a folder of stand-in programs.
    pub fn here() -> Env {
        let var = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
        Env { root: var("RIVET_SYSTEM_ROOT").unwrap_or_else(|| PathBuf::from("/")), programs: var("RIVET_SYSTEM_PROGRAMS"), cache: crate::paths::cache().join("system"), desktop: std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default() }
    }

    fn at(&self, rel: &str) -> PathBuf {
        self.root.join(rel.trim_start_matches('/'))
    }

    /// A program by name: its whole path in a system folder.
    pub fn program(&self, name: &str) -> Option<PathBuf> {
        let runnable = |p: &PathBuf| std::fs::metadata(p).is_ok_and(|m| m.is_file() && std::os::unix::fs::PermissionsExt::mode(&m.permissions()) & 0o111 != 0);
        match &self.programs {
            Some(dir) => Some(dir.join(name)).filter(runnable),
            None => SYSTEM_DIRS.iter().map(|d| Path::new("/").join(d).join(name)).find(runnable),
        }
    }

    fn command(&self, name: &str) -> Result<Command, String> {
        let p = self.program(name).ok_or_else(|| t!("system-missing-program", program = name))?;
        let mut c = Command::new(p);
        // The programs' own words are read here, so they're asked for in English.
        c.env("LC_ALL", "C").stdin(Stdio::null());
        Ok(c)
    }
}

/// What kind of system this is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum System {
    /// Rivet Mixtape as installed: CachyOS with [rivet] and rivet-desktop.
    Mixtape,
    /// A live session started from an Arch ISO (Rivet Mixtape's): it's gone at the next start,
    /// and an update would only fill its memory.
    Live,
    /// Arch and what's made from it, without the Rivet desktop from [rivet].
    Arch,
    /// Any other Linux.
    Linux,
    /// A Linux that boots from an image (Silverblue, Bazzite): its updates aren't packages.
    Image,
    FreeBsd,
}

/// How updates are found and installed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend {
    /// pacman itself, as root for the update.
    Pacman,
    /// PackageKit, which asks for the password itself.
    PackageKit,
    /// FreeBSD's pkg, as root for the update.
    Pkg,
}

impl Backend {
    pub fn name(self) -> &'static str {
        match self {
            Backend::Pacman => "pacman",
            Backend::PackageKit => "PackageKit",
            Backend::Pkg => "pkg",
        }
    }
}

/// Another program that updates this system, to open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Updater {
    pub name: &'static str,
    program: PathBuf,
    args: &'static [&'static str],
}

impl Updater {
    /// Open it on its updates.
    pub fn open(&self) -> Result<(), String> {
        Command::new(&self.program).args(self.args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map(|mut c| drop(std::thread::spawn(move || c.wait()))).map_err(|e| e.to_string())
    }
}

/// The updaters looked for: the program, its name, how it opens on its updates, and the desktop
/// it belongs to.
const UPDATERS: [(&str, &str, &[&str], &str); 11] = [
    ("gnome-software", "GNOME Software", &["--mode=updates"], "gnome"),
    ("plasma-discover", "Discover", &["--mode", "update"], "kde"),
    ("pamac-manager", "Pamac", &["--updates"], ""),
    ("cosmic-store", "COSMIC Store", &[], "cosmic"),
    ("mintupdate", "Update Manager", &[], "cinnamon"),
    ("update-manager", "Software Updater", &[], ""),
    ("io.elementary.appcenter", "AppCenter", &[], "pantheon"),
    ("dnfdragora-updater", "dnfdragora", &[], ""),
    ("yumex", "Yum Extender", &[], ""),
    ("octopi", "Octopi", &[], ""),
    ("octopkg", "OctoPkg", &[], ""),
];

/// What this computer is, and whose job its updates are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Platform {
    pub system: System,
    /// As the system names itself: "CachyOS", "Fedora Linux 44 (Workstation Edition)".
    pub name: String,
    /// What updates would go through here, when anything can.
    pub backend: Option<Backend>,
    /// The updater the system already has.
    pub other: Option<Updater>,
    /// Flatpak is installed, so its apps update too.
    pub flatpak: bool,
}

impl Platform {
    /// Rivet Manager updates the system unless told not to: only on Rivet Mixtape.
    pub fn ours(&self) -> bool {
        self.system == System::Mixtape && self.backend.is_some()
    }
}

fn os_release(env: &Env) -> HashMap<String, String> {
    let text = std::fs::read_to_string(env.at("etc/os-release")).or_else(|_| std::fs::read_to_string(env.at("usr/lib/os-release"))).unwrap_or_default();
    text.lines().filter_map(|l| l.split_once('=')).map(|(k, v)| (k.trim().to_string(), v.trim().trim_matches('"').to_string())).collect()
}

/// pacman's settings name a [rivet] repository.
fn has_rivet_repo(env: &Env) -> bool {
    std::fs::read_to_string(env.at("etc/pacman.conf")).is_ok_and(|t| t.lines().any(|l| l.trim() == "[rivet]"))
}

/// pacman has this package installed (a folder NAME-VERSION-RELEASE in its local database).
fn pacman_has(env: &Env, package: &str) -> bool {
    std::fs::read_dir(env.at("var/lib/pacman/local")).is_ok_and(|d| {
        d.flatten().any(|e| {
            let n = e.file_name();
            let n = n.to_string_lossy();
            let mut parts = n.rsplitn(3, '-');
            (parts.next(), parts.next(), parts.next()).2 == Some(package)
        })
    })
}

/// PackageKit is here to be asked: its service and its pkcon command.
fn packagekit(env: &Env) -> bool {
    env.program("pkcon").is_some() && (env.programs.is_some() || env.at("usr/share/dbus-1/system-services/org.freedesktop.PackageKit.service").exists())
}

/// PackageKit drives pacman here (its alpm backend), so an Arch system can update through it.
fn packagekit_drives_pacman(env: &Env) -> bool {
    packagekit(env) && env.command("pkcon").and_then(|mut c| c.arg("backend-details").output().map_err(|e| e.to_string())).is_ok_and(|o| String::from_utf8_lossy(&o.stdout).lines().any(|l| l.starts_with("Name:") && l.contains("alpm")))
}

pub fn platform(env: &Env) -> Platform {
    let os = os_release(env);
    let id = os.get("ID").map(String::as_str).unwrap_or_default();
    let like = os.get("ID_LIKE").map(String::as_str).unwrap_or_default();
    let arch = id == "arch" || like.split_whitespace().any(|l| l == "arch");
    let system = if cfg!(target_os = "freebsd") || id == "freebsd" {
        System::FreeBsd
    } else if env.at("run/ostree-booted").exists() {
        System::Image
    } else if arch && env.at("run/archiso").exists() {
        System::Live
    } else if arch && env.program("pacman").is_some() && has_rivet_repo(env) && pacman_has(env, "rivet-desktop") {
        System::Mixtape
    } else if arch {
        System::Arch
    } else {
        System::Linux
    };
    let backend = match system {
        System::Mixtape if packagekit_drives_pacman(env) => Some(Backend::PackageKit),
        System::Mixtape => Some(Backend::Pacman),
        System::Arch => packagekit_drives_pacman(env).then_some(Backend::PackageKit),
        System::Linux => packagekit(env).then_some(Backend::PackageKit),
        System::Image | System::Live => None,
        System::FreeBsd => env.program("pkg").map(|_| Backend::Pkg),
    };
    let desktop = env.desktop.to_lowercase();
    let found: Vec<Updater> = UPDATERS.iter().filter_map(|(program, name, args, _)| Some(Updater { name, program: env.program(program)?, args })).collect();
    let other = UPDATERS.iter().filter(|u| !u.3.is_empty() && desktop.contains(u.3)).find_map(|u| found.iter().find(|f| f.name == u.1)).or(found.first()).cloned();
    let name = os.get("PRETTY_NAME").or(os.get("NAME")).cloned().unwrap_or_default();
    Platform { system, name, backend, other, flatpak: env.program("flatpak").is_some() }
}

/// Whether Rivet Manager updates the system here: the person's choice (system_updates= in
/// Rivet Manager's settings, which rivet-tui reads too), else on only where it's Manager's job.
pub fn enabled(p: &Platform) -> bool {
    p.backend.is_some() && choice().unwrap_or(p.ours())
}

/// What the person chose, when they did.
pub fn choice() -> Option<bool> {
    let f = rivet_xdg::settings::Settings::read(&crate::channel::settings_path());
    f.get("system_updates").map(|_| f.flag("system_updates", false))
}

pub fn set_enabled(on: bool) -> std::io::Result<()> {
    if rivet_xdg::settings::held() {
        return Ok(());
    }
    let path = crate::channel::settings_path();
    let mut f = rivet_xdg::settings::Settings::read(&path);
    f.set("system_updates", on);
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    f.write(&path)
}

/// One package that would change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub name: String,
    /// The version installed now; none for a package the update adds, or when it isn't told.
    pub from: Option<String>,
    pub to: String,
    /// Where it comes from, as people know it: "Arch", "CachyOS", "Rivet", "Flatpak", or a
    /// repository's own name.
    pub source: String,
    /// How much it downloads, when the package manager says.
    pub size: Option<u64>,
}

/// Why a restart follows the update.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reboot {
    Kernel,
    /// The libraries and services everything runs on (glibc, systemd, graphics drivers).
    Core,
}

impl Reboot {
    /// Before the update: what it will ask for.
    pub fn ahead(self) -> &'static str {
        match self {
            Reboot::Kernel => t!("system-reboot-ahead-kernel"),
            Reboot::Core => t!("system-reboot-ahead-core"),
        }
    }

    /// After it.
    pub fn now(self) -> &'static str {
        match self {
            Reboot::Kernel => t!("system-reboot-kernel"),
            Reboot::Core => t!("system-reboot-core"),
        }
    }

    fn key(self) -> &'static str {
        match self {
            Reboot::Kernel => "kernel",
            Reboot::Core => "core",
        }
    }
}

/// What a package's name says about restarting.
fn reboot_for(name: &str) -> Option<Reboot> {
    let n = name.to_lowercase();
    let kernel = (n == "linux" || n.starts_with("linux-") || n.starts_with("kernel") || n.starts_with("freebsd-kernel")) && !["headers", "firmware", "docs", "tools", "devel", "api"].iter().any(|w| n.contains(w));
    if kernel {
        return Some(Reboot::Kernel);
    }
    let core = ["glibc", "libc6", "systemd", "systemd-libs", "dbus", "dbus-broker", "linux-firmware", "amd-ucode", "intel-ucode", "mesa", "freebsd-runtime", "freebsd-clibs"];
    (core.contains(&n.as_str()) || n.starts_with("nvidia")).then_some(Reboot::Core)
}

/// The program keeping snapshots of this system, to go back to.
fn snapshots(env: &Env) -> Option<&'static str> {
    let any = |dir: &str| std::fs::read_dir(env.at(dir)).is_ok_and(|mut d| d.next().is_some());
    if env.program("snapper").is_some() && any("etc/snapper/configs") {
        Some("Snapper")
    } else if env.program("timeshift").is_some() && (env.at("etc/timeshift/timeshift.json").exists() || env.at("etc/timeshift.json").exists()) {
        Some("Timeshift")
    } else {
        None
    }
}

/// The snapshots hint, for a program that keeps them (Snapper, Timeshift).
pub fn snapshots_note(program: &str) -> String {
    t!("system-snapshots", program = program)
}

/// What looking for updates found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Check {
    pub changes: Vec<Change>,
    /// A restart will follow, and why.
    pub reboot: Option<Reboot>,
    /// Snapper or Timeshift, when one keeps snapshots here.
    pub snapshots: Option<String>,
    /// The keyrings among the packages, which are updated before the rest.
    pub keyrings: Vec<String>,
    /// Flatpak couldn't be asked: what it said. The packages are still listed.
    pub flatpak_error: Option<String>,
    /// When, in seconds since 1970.
    pub when: u64,
}

impl Check {
    /// How much there is to download, when every package says its size.
    pub fn download(&self) -> Option<u64> {
        self.changes.iter().map(|c| c.size).sum::<Option<u64>>().filter(|n| *n > 0)
    }

    /// One line: "12 updates, 240 MB to download".
    pub fn summary(&self) -> String {
        match (self.changes.len(), self.download()) {
            (0, _) => t!("system-up-to-date").into(),
            (n, Some(size)) => t!("system-summary-size", count = n, size = rivet_i18n::fmt::size(size)),
            (n, None) => t!("system-summary", count = n),
        }
    }

    /// What was announced is told apart by this: the packages and their new versions.
    pub fn signature(&self) -> String {
        self.changes.iter().map(|c| format!("{}={}", c.name, c.to)).collect::<Vec<_>>().join(" ")
    }

    pub fn json(&self) -> Value {
        json!({
            "updates": self.changes.iter().map(|c| json!({"name": c.name, "from": c.from, "to": c.to, "source": c.source, "download_bytes": c.size})).collect::<Vec<_>>(),
            "download_bytes": self.download(),
            "restart": self.reboot.map(Reboot::key),
            "snapshots": self.snapshots,
            "keyrings": self.keyrings,
            "flatpak_error": self.flatpak_error,
            "checked": self.when,
        })
    }

    fn from_json(v: &Value) -> Option<Check> {
        let text = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).map(String::from);
        Some(Check {
            changes: v.get("updates")?.as_array()?.iter().filter_map(|c| Some(Change { name: text(c, "name")?, from: text(c, "from"), to: text(c, "to")?, source: text(c, "source")?, size: c.get("download_bytes").and_then(Value::as_u64) })).collect(),
            reboot: match v.get("restart").and_then(Value::as_str) {
                Some("kernel") => Some(Reboot::Kernel),
                Some("core") => Some(Reboot::Core),
                _ => None,
            },
            snapshots: text(v, "snapshots"),
            keyrings: v.get("keyrings").and_then(Value::as_array).map(|a| a.iter().filter_map(|k| k.as_str().map(String::from)).collect()).unwrap_or_default(),
            flatpak_error: text(v, "flatpak_error"),
            when: v.get("checked")?.as_u64()?,
        })
    }
}

fn last_check_file(env: &Env) -> PathBuf {
    env.cache.join("last-check.json")
}

/// The last check, kept so the window and the tray show the same thing without looking twice.
pub fn last_check(env: &Env) -> Option<Check> {
    Check::from_json(&serde_json::from_str(&std::fs::read_to_string(last_check_file(env)).ok()?).ok()?)
}

/// When the last check was written, for a program watching for another's.
pub fn last_check_stamp(env: &Env) -> Option<SystemTime> {
    std::fs::metadata(last_check_file(env)).and_then(|m| m.modified()).ok()
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Run a program that only reads, and give what it printed. A failure gives its last line.
fn read(mut c: Command, ok: &[i32]) -> Result<String, String> {
    let name = Path::new(c.get_program()).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let out = c.stdout(Stdio::piped()).stderr(Stdio::piped()).output().map_err(|e| t!("system-run", program = name.as_str(), error = e.to_string()))?;
    if out.status.success() || out.status.code().is_some_and(|c| ok.contains(&c)) {
        return Ok(String::from_utf8_lossy(&out.stdout).into_owned());
    }
    let said = String::from_utf8_lossy(&out.stderr);
    let last = said.lines().rfind(|l| !l.trim().is_empty()).unwrap_or("").trim().trim_start_matches("error: ").to_string();
    Err(if last.is_empty() { t!("system-run-failed", program = name.as_str()) } else { last })
}

/// Look for updates: the system's packages and Flatpak's apps. Nothing is changed, and no
/// password is asked for.
pub fn check(env: &Env, p: &Platform) -> Result<Check, String> {
    let mut changes = match p.backend {
        Some(Backend::Pacman) => pacman_check(env)?,
        Some(Backend::PackageKit) => packagekit_check(env)?,
        Some(Backend::Pkg) => pkg_check(env)?,
        None => Vec::new(),
    };
    let keyrings = changes.iter().filter(|c| c.name.ends_with("-keyring")).map(|c| c.name.clone()).collect();
    let reboot = changes.iter().filter_map(|c| reboot_for(&c.name)).fold(None, |a, r| if a == Some(Reboot::Kernel) { a } else { Some(r) });
    let mut flatpak_error = None;
    if p.flatpak {
        match flatpak_check(env) {
            Ok(apps) => changes.extend(apps),
            Err(e) => flatpak_error = Some(e),
        }
    }
    let found = Check { changes, reboot, snapshots: snapshots(env).map(String::from), keyrings, flatpak_error, when: now() };
    if std::fs::create_dir_all(&env.cache).is_ok() {
        // Whole or not at all: the window and the tray read it while another check writes it.
        let _ = crate::paths::write_whole(&last_check_file(env), serde_json::to_string_pretty(&found.json()).unwrap_or_default().as_bytes());
    }
    Ok(found)
}

/// A pacman repository as people know it.
fn repo_label(repo: &str) -> String {
    match repo {
        "core" | "extra" | "multilib" | "core-testing" | "extra-testing" | "multilib-testing" => "Arch".into(),
        "rivet" => "Rivet".into(),
        r if r.starts_with("cachyos") => "CachyOS".into(),
        r => r.into(),
    }
}

/// pacman's database folder, as pacman-conf gives it.
fn pacman_dbpath(env: &Env) -> PathBuf {
    let said = env.command("pacman-conf").ok().and_then(|mut c| {
        c.arg("DBPath");
        read(c, &[]).ok()
    });
    match said.as_deref().map(str::trim) {
        Some(p) if !p.is_empty() && env.root == Path::new("/") => PathBuf::from(p),
        _ => env.at("var/lib/pacman"),
    }
}

/// The package lists, downloaded into the cache folder beside a link to what's installed, so
/// pacman answers from them without root and the system's own lists stay as they were (a
/// system whose lists are newer than its packages is the partial upgrade Arch warns about).
fn pacman_sync(env: &Env) -> Result<PathBuf, String> {
    let db = env.cache.join("pacman");
    let sync = db.join("sync");
    std::fs::create_dir_all(&sync).map_err(|e| e.to_string())?;
    let local = db.join("local");
    let target = pacman_dbpath(env).join("local");
    if std::fs::read_link(&local).ok().as_ref() != Some(&target) {
        let _ = std::fs::remove_file(&local);
        std::os::unix::fs::symlink(&target, &local).map_err(|e| e.to_string())?;
    }
    let conf = |args: &[&str]| {
        env.command("pacman-conf").and_then(|mut c| {
            c.args(args);
            read(c, &[])
        })
    };
    let repos: Vec<String> = conf(&["--repo-list"])?.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    if repos.is_empty() {
        return Err(t!("system-no-repos").into());
    }
    // A list from a repository pacman no longer has would still be read.
    for old in std::fs::read_dir(&sync).into_iter().flatten().flatten() {
        let name = old.file_name().to_string_lossy().into_owned();
        if !repos.iter().any(|r| name == format!("{r}.db") || name == format!("{r}.db.sig")) {
            let _ = std::fs::remove_file(old.path());
        }
    }
    for repo in &repos {
        let servers: Vec<String> = conf(&[&format!("--repo={repo}"), "Server"])?.lines().map(|l| l.trim().trim_end_matches('/').to_string()).filter(|l| !l.is_empty()).collect();
        let file = sync.join(format!("{repo}.db"));
        let fetch = |url: &str, to: &Path| -> Result<(), String> {
            let part = to.with_extension("part");
            let mut c = env.command("curl")?;
            c.args(["-fsSL", "--connect-timeout", "15", "--max-time", "300", "-o"]).arg(&part);
            // Only when the mirror's copy is newer than the one here.
            if to.exists() {
                c.arg("-z").arg(to);
            }
            c.arg("--").arg(url);
            read(c, &[])?;
            if std::fs::metadata(&part).is_ok_and(|m| m.len() > 0) {
                std::fs::rename(&part, to).map_err(|e| e.to_string())?;
            } else {
                let _ = std::fs::remove_file(&part);
            }
            Ok(())
        };
        // The first few mirrors, until one answers.
        let got = servers.iter().take(4).any(|s| {
            let ok = fetch(&format!("{s}/{repo}.db"), &file).is_ok() && file.exists();
            if ok {
                // A repository that signs its list (Rivet's does): pacman checks it against this.
                let sig = sync.join(format!("{repo}.db.sig"));
                if fetch(&format!("{s}/{repo}.db.sig"), &sig).is_err() {
                    let _ = std::fs::remove_file(&sig);
                }
            }
            ok
        });
        if !got {
            return Err(t!("system-download-failed", repo = repo.as_str()));
        }
    }
    Ok(db)
}

fn pacman_check(env: &Env) -> Result<Vec<Change>, String> {
    let db = pacman_sync(env)?;
    let pacman = |args: &[&str], ok: &[i32]| {
        env.command("pacman").and_then(|mut c| {
            c.arg("--dbpath").arg(&db).args(args);
            read(c, ok)
        })
    };
    // "name old -> new", with "[ignored]" after the ones IgnorePkg holds back. 1: none.
    let listed = pacman(&["-Qu"], &[1])?;
    let mut from = HashMap::new();
    let mut plain = Vec::new();
    for l in listed.lines().filter(|l| !l.contains("[ignored]")) {
        let w: Vec<&str> = l.split_whitespace().collect();
        if let [name, old, "->", new, ..] = w[..] {
            from.insert(name.to_string(), old.to_string());
            plain.push(Change { name: name.into(), from: Some(old.into()), to: new.into(), source: String::new(), size: None });
        }
    }
    if plain.is_empty() {
        return Ok(plain);
    }
    // The whole transaction as pacman would run it, with what each package downloads and the
    // packages it adds. When pacman can't work it out unasked, the plain list stands.
    let Ok(full) = pacman(&["-Sup", "--print-format", "%n\t%v\t%s\t%r"], &[]) else {
        return Ok(plain);
    };
    let changes: Vec<Change> = full
        .lines()
        .filter_map(|l| {
            let mut f = l.split('\t');
            let (name, to, size, repo) = (f.next()?, f.next()?, f.next()?, f.next()?);
            Some(Change { name: name.into(), from: from.get(name).cloned(), to: to.into(), source: repo_label(repo.trim()), size: size.trim().parse().ok() })
        })
        .collect();
    Ok(if changes.is_empty() { plain } else { changes })
}

/// "name-1:2.3-4.fc44.x86_64" as pkcon writes a package: its name, then its version.
fn split_package(id: &str) -> (String, String) {
    let b = id.as_bytes();
    let at = (1..b.len().saturating_sub(1)).find(|i| b[*i] == b'-' && b[i + 1].is_ascii_digit());
    match at {
        Some(i) => {
            let v = &id[i + 1..];
            // The architecture after the last dot isn't part of the version.
            let v = v.rsplit_once('.').filter(|(_, arch)| ["x86_64", "noarch", "i686", "aarch64", "amd64", "all", "any", "i386", "arm64"].contains(arch)).map(|(v, _)| v).unwrap_or(v);
            (id[..i].into(), v.into())
        }
        None => (id.into(), String::new()),
    }
}

fn packagekit_check(env: &Env) -> Result<Vec<Change>, String> {
    // Fresh lists first; PackageKit's own service fetches them, with no password.
    if let Ok(mut c) = env.command("pkcon") {
        let _ = c.args(["--plain", "refresh"]).stdout(Stdio::null()).stderr(Stdio::null()).status();
    }
    let mut c = env.command("pkcon")?;
    c.args(["--plain", "get-updates"]);
    // 5: there are none.
    let said = read(c, &[5])?;
    Ok(said
        .lines()
        .filter_map(|l| {
            // "Enhancement  ImageMagick-1:7.1.2.38-2.fc44.x86_64 (updates)", with a summary after on some.
            let (before, after) = l.split_once(" (")?;
            let repo = after.split(')').next()?;
            let mut words = before.split_whitespace();
            let (_kind, id) = (words.next()?, words.next_back()?);
            let (name, to) = split_package(id);
            (!to.is_empty()).then(|| Change { name, from: None, to, source: repo.into(), size: None })
        })
        .collect())
}

/// What FreeBSD's pkg says a dry run of the upgrade would do.
fn pkg_check(env: &Env) -> Result<Vec<Change>, String> {
    let run = |args: &[&str]| -> Result<String, String> {
        let mut c = env.command("pkg")?;
        let out = c.args(args).stdout(Stdio::piped()).stderr(Stdio::piped()).output().map_err(|e| t!("system-run", program = "pkg", error = e.to_string()))?;
        let said = String::from_utf8_lossy(&out.stdout).into_owned();
        // A dry run that found work ends with 1, so what it printed says how it went.
        if said.contains("to be UPGRADED") || said.contains("to be INSTALLED") || said.contains("up to date") || said.contains("up-to-date") {
            Ok(said)
        } else {
            Err(String::from_utf8_lossy(&out.stderr).lines().rfind(|l| !l.trim().is_empty()).unwrap_or("").trim().trim_start_matches("pkg: ").to_string())
        }
    };
    // With fresh catalogs where this account may fetch them, else the ones last fetched.
    let said = run(&["upgrade", "-n"]).or_else(|_| run(&["upgrade", "-n", "-U"])).map_err(|e| if e.is_empty() { t!("system-run-failed", program = "pkg") } else { e })?;
    let mut changes = Vec::new();
    let mut section = "";
    for l in said.lines() {
        if !l.starts_with(char::is_whitespace) {
            section = if l.contains("to be UPGRADED") {
                "up"
            } else if l.contains("to be INSTALLED") {
                "new"
            } else {
                ""
            };
            continue;
        }
        let Some((name, rest)) = l.trim().split_once(": ") else { continue };
        // "curl: 8.5.0 -> 8.6.0 [FreeBSD]", or "foo: 1.0 [FreeBSD]" for one it adds.
        let rest = rest.split(" [").next().unwrap_or(rest);
        match (section, rest.split_once(" -> ")) {
            ("up", Some((old, new))) => changes.push(Change { name: name.into(), from: Some(old.trim().into()), to: new.trim().into(), source: "FreeBSD".into(), size: None }),
            ("new", None) => changes.push(Change { name: name.into(), from: None, to: rest.trim().into(), source: "FreeBSD".into(), size: None }),
            _ => {}
        }
    }
    Ok(changes)
}

/// "134.9 MB" as Flatpak writes a size (with a no-break space), in bytes.
fn flatpak_size(s: &str) -> Option<u64> {
    let s = s.replace('\u{a0}', " ");
    let mut parts = s.split_whitespace();
    let n: f64 = parts.next()?.replace(',', ".").parse().ok()?;
    let unit = match parts.next()?.to_lowercase().as_str() {
        "bytes" | "b" => 1.0,
        "kb" => 1e3,
        "mb" => 1e6,
        "gb" => 1e9,
        _ => return None,
    };
    Some((n * unit) as u64)
}

fn flatpak_check(env: &Env) -> Result<Vec<Change>, String> {
    let mut c = env.command("flatpak")?;
    c.args(["remote-ls", "--updates", "--columns=application,name,version,branch,download-size"]);
    let said = read(c, &[])?;
    let mut seen = std::collections::HashSet::new();
    Ok(said
        .lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').map(str::trim).collect();
            let [id, name, version, branch, size] = f[..] else { return None };
            // The same app installed for everyone and for this person is listed twice.
            seen.insert(format!("{id}/{branch}")).then(|| Change { name: if name.is_empty() { id.into() } else { name.into() }, from: None, to: if version.is_empty() { branch.into() } else { version.into() }, source: "Flatpak".into(), size: flatpak_size(size) })
        })
        .collect())
}

/// Who holds the package manager's lock.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lock {
    Free,
    /// A package manager is running: its name.
    Busy(String),
    /// The lock file is there and nothing that takes it is running.
    Stale(PathBuf),
}

/// The programs that take pacman's lock.
const LOCKERS: [&str; 9] = ["pacman", "pamac", "pamac-daemon", "yay", "paru", "packagekitd", "octopi", "makepkg", "pikaur"];

/// pacman's lock, and who has it.
pub fn pacman_lock(env: &Env) -> Lock {
    let file = pacman_dbpath(env).join("db.lck");
    if !file.exists() {
        return Lock::Free;
    }
    let running = std::fs::read_dir(env.at("proc")).into_iter().flatten().flatten().filter(|d| d.file_name().to_string_lossy().bytes().all(|b| b.is_ascii_digit())).find_map(|d| {
        let comm = std::fs::read_to_string(d.path().join("comm")).ok()?;
        let comm = comm.trim();
        LOCKERS.contains(&comm).then(|| comm.to_string())
    });
    match running {
        Some(p) => Lock::Busy(p),
        // As the person will type it: from the real root.
        None => Lock::Stale(file.strip_prefix(&env.root).map(|r| Path::new("/").join(r)).unwrap_or(file)),
    }
}

/// Why the update didn't happen, or stopped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Problem {
    /// The package manager is busy, or its lock was left behind.
    Locked(Lock),
    /// The password window was closed, or the password was wrong.
    Declined,
    /// The keyring went in, then the second password wasn't given: the command that does the
    /// rest.
    Partway(String),
    /// Nothing here can ask for a password: the command to run instead.
    CantAsk(String),
    /// It ran and failed: its last words, and the command that finishes the job by hand.
    Failed(String, String),
}

impl Problem {
    /// A whole sentence, or two.
    pub fn text(&self) -> String {
        match self {
            Problem::Locked(Lock::Busy(p)) => t!("system-locked-by", program = p.as_str()),
            Problem::Locked(Lock::Stale(f)) => t!("system-lock-stale", command = format!("sudo rm {}", f.display())),
            Problem::Locked(Lock::Free) => String::new(),
            Problem::Declined => t!("system-declined").into(),
            Problem::Partway(c) => t!("system-declined-partway", command = c.as_str()),
            Problem::CantAsk(c) => t!("system-cant-ask", program = crate::host().title, command = c.as_str()),
            Problem::Failed(detail, c) if detail.is_empty() => t!("system-failed-plain", command = c.as_str()),
            Problem::Failed(detail, c) => t!("system-failed", detail = detail.as_str(), command = c.as_str()),
        }
    }

    /// The same problem once the keyring is in. A password not given then leaves pacman's
    /// lists refreshed and the keyring new with the rest as it was, which isn't "nothing was
    /// updated": the rest has to follow.
    fn after_keyring(self, by_hand: &str) -> Problem {
        match self {
            Problem::Declined => Problem::Partway(by_hand.to_string()),
            other => other,
        }
    }
}

/// Where an update is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// The keyring, before the packages it signs.
    Keyring,
    Packages,
    Flatpak,
    /// A line the package manager printed.
    Line(String),
}

impl Step {
    pub fn label(&self) -> String {
        match self {
            Step::Keyring => t!("system-step-keyring").into(),
            Step::Packages => t!("system-step-packages").into(),
            Step::Flatpak => t!("system-step-flatpak").into(),
            Step::Line(l) => l.clone(),
        }
    }
}

/// How an update went.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    /// How many packages and Flatpak apps it set out to change.
    pub updated: usize,
    /// Restart now, and why.
    pub reboot: Option<Reboot>,
    /// Settings files the update left a new version beside (.pacnew), for the person to merge.
    pub pacnew: Vec<PathBuf>,
    /// The packages updated but Flatpak's apps didn't: what it said.
    pub flatpak_error: Option<String>,
}

impl Outcome {
    /// The .pacnew files in one sentence, when there are any.
    pub fn pacnew_note(&self) -> Option<String> {
        (!self.pacnew.is_empty()).then(|| t!("system-pacnew", count = self.pacnew.len(), files = self.pacnew.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", ")))
    }

    /// Flatpak's failure in one sentence.
    pub fn flatpak_note(&self) -> Option<String> {
        self.flatpak_error.as_ref().map(|e| t!("system-flatpak-failed", detail = e.as_str()))
    }
}

/// The command that runs `argv` as root the way `ask` says. None when nothing can ask.
fn as_root(env: &Env, ask: Ask, argv: &[String]) -> Option<Command> {
    // Stand-in programs are a check's: they run as whoever runs the check.
    if env.programs.is_some() || ask == Ask::None {
        let mut c = Command::new(&argv[0]);
        c.args(&argv[1..]);
        return Some(c);
    }
    let asker = match ask {
        Ask::Window => env.program("pkexec")?,
        _ => env.program("sudo").or_else(|| env.program("doas"))?,
    };
    let mut c = Command::new(asker);
    c.args(argv);
    Some(c)
}

/// Run a command that changes the system, giving each line it prints as it comes and keeping
/// them in the log. Its exit code, and the last lines it printed.
fn stream(mut c: Command, log: &mut Option<std::fs::File>, said: &dyn Fn(Step)) -> std::io::Result<(Option<i32>, Vec<String>)> {
    let mut child = c.env("LC_ALL", "C").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
    let (tx, rx) = std::sync::mpsc::channel::<String>();
    let mut readers = Vec::new();
    let out = child.stdout.take().map(|s| Box::new(s) as Box<dyn std::io::Read + Send>);
    let err = child.stderr.take().map(|s| Box::new(s) as Box<dyn std::io::Read + Send>);
    for pipe in [out, err].into_iter().flatten() {
        let tx = tx.clone();
        readers.push(std::thread::spawn(move || {
            // A progress bar rewrites its line with a carriage return: only what it ended on counts.
            for l in BufReader::new(pipe).split(b'\n').map_while(Result::ok) {
                let l = String::from_utf8_lossy(&l);
                if let Some(last) = l.split('\r').rfind(|p| !p.trim().is_empty()) {
                    let _ = tx.send(last.trim_end().to_string());
                }
            }
        }));
    }
    drop(tx);
    let mut tail = Vec::new();
    for l in rx {
        if let Some(f) = log {
            let _ = writeln!(f, "{l}");
        }
        tail.push(l.clone());
        if tail.len() > 40 {
            tail.remove(0);
        }
        said(Step::Line(l));
    }
    for r in readers {
        let _ = r.join();
    }
    Ok((child.wait()?.code(), tail))
}

/// The last thing a package manager said that explains a failure.
fn last_words(tail: &[String]) -> String {
    tail.iter().rev().find(|l| l.starts_with("error:") || l.starts_with("pkg:") || l.contains("Fatal error")).or(tail.iter().rev().find(|l| !l.trim().is_empty())).map(|l| l.trim().trim_start_matches("error: ").trim_start_matches("pkg: ").to_string()).unwrap_or_default()
}

/// Where the last update's whole output is kept, for a bug report.
pub fn log_file(env: &Env) -> PathBuf {
    env.cache.join("last-update.log")
}

/// Settings files with a new version left beside them since `since`, under /etc.
fn pacnew_since(env: &Env, since: SystemTime) -> Vec<PathBuf> {
    fn walk(dir: &Path, depth: usize, since: SystemTime, out: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let Ok(kind) = e.file_type() else { continue };
            if kind.is_dir() && depth < 6 {
                walk(&e.path(), depth + 1, since, out);
            } else if e.file_name().to_string_lossy().ends_with(".pacnew") && e.metadata().and_then(|m| m.modified()).is_ok_and(|m| m >= since) {
                out.push(e.path());
            }
        }
    }
    let mut out = Vec::new();
    walk(&env.at("etc"), 0, since, &mut out);
    out.sort();
    // As the person will type them: from the real root.
    out.into_iter().map(|p| p.strip_prefix(&env.root).map(|r| Path::new("/").join(r)).unwrap_or(p)).collect()
}

/// The running kernel's modules are gone (the update replaced them with the new kernel's), so
/// nothing more can be loaded until a restart.
fn kernel_replaced(env: &Env) -> bool {
    let Ok(release) = std::fs::read_to_string(env.at("proc/sys/kernel/osrelease")) else {
        return false;
    };
    env.at("usr/lib/modules").is_dir() && !env.at("usr/lib/modules").join(release.trim()).exists()
}

/// Install what [check] found: the keyring first when one is among the packages, then the
/// rest, then Flatpak's apps. Each root step is one fixed command; `said` hears where it is
/// and every line printed. A keyring makes two commands, so the password is asked for twice.
pub fn update(env: &Env, p: &Platform, found: &Check, ask: Ask, said: &dyn Fn(Step)) -> Result<Outcome, Problem> {
    // A moment earlier, since a file's time is coarser than the clock's.
    let started = SystemTime::now() - std::time::Duration::from_secs(2);
    let _ = std::fs::create_dir_all(&env.cache);
    let mut log = std::fs::File::create(log_file(env)).ok();
    let path = |name: &str, by_hand: &str| env.program(name).map(|p| p.display().to_string()).ok_or_else(|| Problem::Failed(t!("system-missing-program", program = name), by_hand.to_string()));
    let root = |argv: Vec<String>, by_hand: &str, log: &mut Option<std::fs::File>| -> Result<(), Problem> {
        let by_hand = by_hand.to_string();
        let Some(c) = as_root(env, ask, &argv) else {
            return Err(Problem::CantAsk(by_hand));
        };
        let asked = env.programs.is_none() && ask == Ask::Window;
        match stream(c, log, said) {
            Ok((Some(0), _)) => Ok(()),
            // pkexec: 126 when the window was closed or the password was wrong, 127 when no
            // polkit agent is running to show one.
            Ok((Some(126), _)) if asked => Err(Problem::Declined),
            Ok((Some(127), _)) if asked => Err(Problem::CantAsk(by_hand)),
            Ok((_, tail)) => Err(Problem::Failed(last_words(&tail), by_hand)),
            Err(e) => Err(Problem::Failed(e.to_string(), by_hand)),
        }
    };
    let packages = found.changes.iter().filter(|c| c.source != "Flatpak").count();
    match p.backend {
        Some(Backend::Pacman) if packages > 0 => {
            match pacman_lock(env) {
                Lock::Free => {}
                held => return Err(Problem::Locked(held)),
            }
            let pacman = path("pacman", "sudo pacman -Syu")?;
            let keyring = !found.keyrings.is_empty();
            if keyring {
                // The new packages may be signed with keys only the new keyring has.
                said(Step::Keyring);
                let mut argv = vec![pacman.clone(), "-Sy".into(), "--needed".into(), "--noconfirm".into(), "--".into()];
                argv.extend(found.keyrings.iter().cloned());
                root(argv, &format!("sudo pacman -Sy --needed {}", found.keyrings.join(" ")), &mut log)?;
            }
            said(Step::Packages);
            root(vec![pacman, "-Syu".into(), "--noconfirm".into()], "sudo pacman -Syu", &mut log).map_err(|e| if keyring { e.after_keyring("sudo pacman -Syu") } else { e })?;
        }
        Some(Backend::PackageKit) if packages > 0 => {
            said(Step::Packages);
            // PackageKit asks for the password itself, through polkit.
            let mut c = Command::new(path("pkcon", "pkcon update")?);
            c.args(["--plain", "-y", "update"]);
            match stream(c, &mut log, said) {
                Ok((Some(0), _)) => {}
                Ok((_, tail)) if tail.iter().any(|l| l.contains("authentication") || l.contains("not authorized") || l.contains("Failed to obtain auth")) => return Err(Problem::Declined),
                Ok((_, tail)) => return Err(Problem::Failed(last_words(&tail), "pkcon update".into())),
                Err(e) => return Err(Problem::Failed(e.to_string(), "pkcon update".into())),
            }
        }
        Some(Backend::Pkg) if packages > 0 => {
            said(Step::Packages);
            root(vec![path("pkg", "pkg upgrade")?, "upgrade".into(), "-y".into()], "pkg upgrade", &mut log)?;
        }
        _ => {}
    }
    let mut outcome = Outcome { updated: found.changes.len(), ..Default::default() };
    if p.flatpak && found.changes.iter().any(|c| c.source == "Flatpak") {
        said(Step::Flatpak);
        // Flatpak asks for a password itself where an app is installed for everyone.
        let ran = env.program("flatpak").ok_or_else(|| t!("system-missing-program", program = "flatpak")).and_then(|f| {
            let mut c = Command::new(f);
            c.args(["update", "-y", "--noninteractive"]);
            stream(c, &mut log, said).map_err(|e| e.to_string())
        });
        outcome.flatpak_error = match ran {
            Ok((Some(0), _)) => None,
            Ok((_, tail)) => Some(last_words(&tail)),
            Err(e) => Some(e),
        };
    }
    outcome.pacnew = pacnew_since(env, started);
    outcome.reboot = if kernel_replaced(env) { Some(Reboot::Kernel) } else { found.reboot }.or_else(|| env.at("run/reboot-required").exists().then_some(Reboot::Core));
    // What was found is installed now: the next reader sees nothing waiting.
    let _ = std::fs::remove_file(last_check_file(env));
    Ok(outcome)
}

/// Restart the computer, as the session lets its person. The command to run when it can't.
pub fn restart(env: &Env) -> Result<(), String> {
    let (program, args, by_hand): (&str, &[&str], &str) = if cfg!(target_os = "freebsd") { ("shutdown", &["-r", "now"], "shutdown -r now") } else { ("systemctl", &["reboot"], "systemctl reboot") };
    let run = env.command(program).and_then(|mut c| c.args(args).status().map_err(|e| e.to_string()));
    match run {
        Ok(s) if s.success() => Ok(()),
        _ => Err(t!("system-restart-failed", command = by_hand)),
    }
}

/// Sample data for a check run (a screenshot): a Mixtape with updates waiting ("mixtape"),
/// another Linux with GNOME Software ("other"), or FreeBSD ("freebsd").
pub fn sample(kind: &str) -> (Platform, Check) {
    let c = |name: &str, from: &str, to: &str, source: &str, size: u64| Change { name: name.into(), from: (!from.is_empty()).then(|| from.into()), to: to.into(), source: source.into(), size: (size > 0).then_some(size) };
    let updater = |name: &'static str| Updater { name, program: PathBuf::from("/usr/bin/true"), args: &[] };
    match kind {
        "other" => (Platform { system: System::Linux, name: "Fedora Linux 44 (Workstation Edition)".into(), backend: Some(Backend::PackageKit), other: Some(updater("GNOME Software")), flatpak: true }, Check::default()),
        "freebsd" => (
            Platform { system: System::FreeBsd, name: "FreeBSD 15.2-RELEASE".into(), backend: Some(Backend::Pkg), other: None, flatpak: false },
            Check { changes: vec![c("curl", "8.19.0", "8.19.1", "FreeBSD", 0), c("mesa-libs", "26.2.4", "26.2.5", "FreeBSD", 0), c("pipewire", "1.6.2", "1.6.3", "FreeBSD", 0)], when: now().saturating_sub(180), ..Default::default() },
        ),
        _ => (
            Platform { system: System::Mixtape, name: "CachyOS".into(), backend: Some(Backend::Pacman), other: None, flatpak: true },
            Check {
                changes: vec![
                    c("linux-cachyos", "6.18.2-2", "6.18.3-1", "CachyOS", 148_532_011),
                    c("mesa", "1:26.2.4-1", "1:26.2.5-1", "Arch", 11_204_332),
                    c("systemd", "262.2-1", "263-1", "Arch", 12_046_973),
                    c("pipewire", "1:1.6.2-1", "1:1.6.3-1", "Arch", 1_873_144),
                    c("firefox", "147.0-1", "147.0.1-1", "Arch", 78_114_230),
                    c("rivet-shell", "0.12.0-1", "0.13.0-1", "Rivet", 9_412_870),
                    c("rivet-files", "0.15.0-1", "0.15.1-1", "Rivet", 6_120_448),
                    c("softcore", "0.8.0-1", "0.9.0-1", "Rivet", 5_733_196),
                    c("Spotify", "", "1.2.77", "Flatpak", 134_900_000),
                ],
                reboot: Some(Reboot::Kernel),
                snapshots: Some("Snapper".into()),
                when: now().saturating_sub(180),
                ..Default::default()
            },
        ),
    }
}

#[cfg(test)]
mod tests;
