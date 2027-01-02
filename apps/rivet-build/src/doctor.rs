//! `rivet-build doctor`: what this computer has and is missing to build, picture and release the apps.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use crate::Result;
use crate::project::{Mode, Workspace};

/// How to tell something is there.
#[derive(Debug, Clone, Copy)]
pub enum Probe {
    /// A program on the PATH.
    Program(&'static str),
    /// A shared library the system's loader finds, by the start of its file name.
    Library(&'static str),
    /// A library to build against: its pkg-config name, else its .so to link.
    Dev(&'static str, &'static str),
    /// A file in the workspace.
    InWorkspace(&'static str),
    /// A file on the system, in /usr or /usr/local.
    File(&'static str),
    /// A file in the Rivet build cache (~/.cache/rivet-build).
    InCache(&'static str),
}

/// Something an app or a command needs from the computer.
#[derive(Debug, Clone, Copy)]
pub struct Dep {
    pub key: &'static str,
    /// What it is for, in a few words.
    pub what: &'static str,
    pub probe: Probe,
    /// Packages that bring it on Fedora, Debian and Ubuntu, and Arch; or how to get it otherwise.
    pub fedora: &'static str,
    pub debian: &'static str,
    pub arch: &'static str,
    pub otherwise: &'static str,
}

const fn item(key: &'static str, what: &'static str, probe: Probe, fedora: &'static str, debian: &'static str, arch: &'static str) -> Dep {
    Dep { key, what, probe, fedora, debian, arch, otherwise: "" }
}

/// What apps name in system-deps.
pub const DEPS: &[Dep] = &[
    item("xkbcommon", "the keyboard library every window loads", Probe::Library("libxkbcommon.so.0"), "libxkbcommon libxkbcommon-x11", "libxkbcommon0 libxkbcommon-x11-0", "libxkbcommon libxkbcommon-x11"),
    item("xkbcommon-dev", "the keyboard library, to link", Probe::Dev("xkbcommon", "libxkbcommon.so"), "libxkbcommon-devel", "libxkbcommon-dev", "libxkbcommon"),
    item("pam-dev", "the password library, for the lock screen", Probe::Dev("pam", "libpam.so"), "pam-devel", "libpam0g-dev", "pam"),
    item("mpv", "libmpv, which plays video and music", Probe::Library("libmpv.so.2"), "mpv-libs", "libmpv2", "mpv"),
    Dep { key: "pdfium", what: "PDFium, which draws PDFs", probe: Probe::InWorkspace("target/lib/rivet-reader/libpdfium.so"), fedora: "", debian: "", arch: "", otherwise: "rivet-build pdfium" },
    item("pipewire", "PipeWire's pw-record, which records sound", Probe::Program("pw-record"), "pipewire-utils", "pipewire-bin", "pipewire"),
    item("pipewire-dev", "PipeWire, to link for screen sharing", Probe::Dev("libpipewire-0.3", "libpipewire-0.3.so"), "pipewire-devel", "libpipewire-0.3-dev", "libpipewire"),
    item("libseat", "seat access", Probe::Dev("libseat", "libseat.so"), "libseat-devel", "libseat-dev", "seatd"),
    item("libinput", "input devices", Probe::Dev("libinput", "libinput.so"), "libinput-devel", "libinput-dev", "libinput"),
    item("libudev", "device discovery", Probe::Dev("libudev", "libudev.so"), "systemd-devel", "libudev-dev", "systemd-libs"),
    item("gbm", "GPU buffers", Probe::Dev("gbm", "libgbm.so"), "mesa-libgbm-devel", "libgbm-dev", "mesa"),
    item("libdrm", "displays", Probe::Dev("libdrm", "libdrm.so"), "libdrm-devel", "libdrm-dev", "libdrm"),
    item("egl", "EGL", Probe::Dev("egl", "libEGL.so"), "libglvnd-devel", "libegl-dev", "libglvnd"),
    item("wayland", "Wayland, to link", Probe::Dev("wayland-server", "libwayland-server.so"), "wayland-devel", "libwayland-dev", "wayland"),
    item("libdisplay-info", "display names and modes", Probe::Dev("libdisplay-info", "libdisplay-info.so"), "libdisplay-info-devel", "libdisplay-info-dev", "libdisplay-info"),
    item("libclang", "clang, for PipeWire's bindings", Probe::Library("libclang"), "clang-devel", "libclang-dev", "clang"),
];

/// What the commands themselves need.
const TOOLS: &[(Dep, Need)] = &[
    (item("cargo", "Rust, to build anything", Probe::Program("cargo"), "cargo", "cargo", "rust"), Need::Always),
    (item("git", "versions, tags and changelog order", Probe::Program("git"), "git", "git", "git"), Need::Always),
    (item("python3", "rivet-build new and rivet-build check", Probe::Program("python3"), "python3", "python3", "python"), Need::Workspace),
    (item("curl", "downloads Zig, PDFium and the AppImage runtime", Probe::Program("curl"), "curl", "curl", "curl"), Need::Always),
    (item("binutils", "strip and objdump, for release programs", Probe::Program("objdump"), "binutils", "binutils", "binutils"), Need::Always),
    (item("squashfs-tools", "mksquashfs, which packs AppImages (rivet-build bundle)", Probe::Program("mksquashfs"), "squashfs-tools", "squashfs-tools", "squashfs-tools"), Need::Always),
    (Dep { key: "zig", what: "Zig and cargo-zigbuild, which link release programs for glibc 2.31", probe: Probe::InCache("zig-0.15.1/zig"), fedora: "", debian: "", arch: "", otherwise: "downloaded into ~/.cache/rivet-build by the first rivet-build bundle" }, Need::Later),
    (item("shared-mime-info", "the file-type database the tests read", Probe::File("share/mime/mime.cache"), "shared-mime-info", "shared-mime-info", "shared-mime-info"), Need::Workspace),
    (item("gh", "GitHub's command, for ship, live and publishing", Probe::Program("gh"), "gh", "gh", "github-cli"), Need::Releasing),
    (Dep { key: "matugen", what: "colors from a wallpaper, for the README and Shell pictures", probe: Probe::Program("matugen"), fedora: "", debian: "", arch: "matugen", otherwise: "cargo install matugen" }, Need::Pictures),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Need {
    /// Every repository.
    Always,
    /// Rivet's workspace only.
    Workspace,
    /// Fetched by the command that needs it.
    Later,
    /// Releasing from this computer.
    Releasing,
    /// Some README pictures.
    Pictures,
}

pub fn dep(key: &str) -> Option<&'static Dep> {
    DEPS.iter().find(|d| d.key == key)
}

pub fn tool(key: &str) -> Option<&'static Dep> {
    TOOLS.iter().map(|(d, _)| d).find(|d| d.key == key)
}

pub fn dep_names() -> Vec<&'static str> {
    DEPS.iter().map(|d| d.key).collect()
}

fn on_path(program: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(program).is_file()))
}

/// The first `rivet` on the PATH, when it isn't this program but Rivet Files' command from before
/// it was renamed rivet-files (its old program, or a link to rivet-files or to its AppImage).
pub fn files_rivet_first() -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    let first = std::env::split_paths(&path).map(|d| d.join("rivet")).find(|p| p.is_file())?;
    let real = first.canonicalize().ok()?;
    if std::env::current_exe().ok().and_then(|e| e.canonicalize().ok()) == Some(real.clone()) {
        return None;
    }
    is_files(&first, &real).then_some(first)
}

/// Is this `rivet` Rivet Files?
pub fn is_files(path: &Path, real: &Path) -> bool {
    let name = real.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    name == "rivet-files" || name.contains("Rivet_Files") || Command::new(path).arg("--version").output().is_ok_and(|o| String::from_utf8_lossy(&o.stdout).starts_with("Rivet Files"))
}

const LIB_DIRS: &[&str] = &["/usr/lib64", "/usr/lib", "/lib64", "/lib", "/usr/lib/x86_64-linux-gnu", "/lib/x86_64-linux-gnu", "/usr/lib/aarch64-linux-gnu", "/usr/local/lib", "/usr/local/lib64"];

fn library(start: &str) -> bool {
    LIB_DIRS.iter().any(|d| std::fs::read_dir(d).is_ok_and(|mut it| it.any(|e| e.is_ok_and(|e| e.file_name().to_string_lossy().starts_with(start)))))
}

fn cache() -> PathBuf {
    std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".cache")).join("rivet-build")
}

/// Is it there?
pub fn present(d: &Dep, root: Option<&Path>) -> bool {
    match d.probe {
        Probe::Program(p) => on_path(p),
        Probe::Library(l) => library(l),
        // FreeBSD has no pkg-config file for libraries in its base system (PAM), only the library.
        Probe::Dev(pc, so) => on_path("pkg-config") && Command::new("pkg-config").args(["--exists", pc]).status().is_ok_and(|s| s.success()) || library(so),
        // FreeBSD's PDFium is a package, which Reader loads from the system.
        Probe::InWorkspace(_) if d.key == "pdfium" && cfg!(target_os = "freebsd") => library("libpdfium.so"),
        Probe::InWorkspace(f) => root.is_some_and(|r| r.join(f).is_file()),
        Probe::File(f) => ["/usr", "/usr/local"].iter().any(|d| Path::new(d).join(f).exists()),
        Probe::InCache(f) => cache().join(f).is_file(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Distro {
    Fedora,
    Debian,
    Arch,
    FreeBsd,
    Other,
}

fn distro() -> Distro {
    let text = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
    let ids: Vec<&str> = text.lines().filter_map(|l| l.strip_prefix("ID=").or_else(|| l.strip_prefix("ID_LIKE="))).flat_map(|v| v.trim_matches('"').split(' ')).collect();
    if ids.iter().any(|i| matches!(*i, "fedora" | "rhel" | "centos")) {
        Distro::Fedora
    } else if ids.iter().any(|i| matches!(*i, "debian" | "ubuntu")) {
        Distro::Debian
    } else if ids.contains(&"arch") {
        Distro::Arch
    } else if ids.contains(&"freebsd") {
        Distro::FreeBsd
    } else {
        Distro::Other
    }
}

/// How to get it, on this computer's distribution.
pub fn fix(d: &Dep) -> String {
    let packages = match distro() {
        Distro::Fedora if !d.fedora.is_empty() => Some(format!("sudo dnf install {}", d.fedora)),
        Distro::Debian if !d.debian.is_empty() => Some(format!("sudo apt install {}", d.debian)),
        Distro::Arch if !d.arch.is_empty() => Some(format!("sudo pacman -S {}", d.arch)),
        Distro::FreeBsd => freebsd(d.key).map(|p| format!("sudo pkg install {p}")),
        _ => None,
    };
    match packages {
        Some(p) => p,
        None if !d.otherwise.is_empty() => d.otherwise.to_string(),
        None => format!("Fedora: {}; Debian and Ubuntu: {}; Arch: {}", d.fedora, d.debian, d.arch),
    }
}

/// FreeBSD's package for each, checked with pkg rquery on FreeBSD 15.2; None where its base
/// system has it (PAM) or no package does.
fn freebsd(key: &str) -> Option<&'static str> {
    Some(match key {
        "xkbcommon" | "xkbcommon-dev" => "libxkbcommon",
        "mpv" => "mpv",
        "pdfium" => "pdfium",
        "pipewire" | "pipewire-dev" => "pipewire",
        "libseat" => "seatd",
        "libinput" => "libinput",
        "libudev" => "libudev-devd",
        "gbm" => "mesa-libs",
        "libdrm" => "libdrm",
        "egl" => "libglvnd",
        "wayland" => "wayland",
        "libdisplay-info" => "libdisplay-info",
        "libclang" => "llvm",
        "cargo" => "rust",
        "git" => "git",
        "python3" => "python3",
        "curl" => "curl",
        "binutils" => "binutils",
        "squashfs-tools" => "squashfs-tools",
        "shared-mime-info" => "shared-mime-info",
        "gh" => "gh",
        _ => return None,
    })
}

/// `rivet-build doctor [APP]`: every tool and every app's system libraries, or one app's.
pub fn run(ws: Option<&Workspace>, args: &[String]) -> Result<ExitCode> {
    let root = ws.map(|w| w.root.as_path());
    let mut missing_needed = false;
    let row = |state: &str, d: &Dep, extra: &str| {
        if extra.is_empty() {
            println!("  {state:<8} {:<17} {}", d.key, d.what);
        } else {
            println!("  {state:<8} {:<17} {}: {extra}", d.key, d.what);
        }
    };
    match ws {
        Some(w) if w.mode == Mode::Workspace => println!("Rivet workspace at {}", w.root.display()),
        Some(w) => println!("Rivetsoft app {} at {}", w.projects[0].meta.name, w.root.display()),
        None => println!("Not in a Rivetsoft app; checking this computer only."),
    }
    let one = match (ws, args.iter().find(|a| !a.starts_with('-'))) {
        (Some(w), Some(name)) => Some(w.app(Some(name))?),
        (None, Some(name)) => return Err(format!("{name}: not in a Rivetsoft app, so there are no apps to look at")),
        (Some(w), None) if w.mode == Mode::Single => Some(&w.projects[0]),
        _ => None,
    };
    println!("\nTools");
    for (d, need) in TOOLS {
        if *need == Need::Workspace && ws.is_none_or(|w| w.mode != Mode::Workspace) {
            continue;
        }
        if present(d, root) {
            row("ok", d, "");
        } else if *need == Need::Later {
            row("later", d, &fix(d));
        } else {
            if *need == Need::Always && matches!(d.key, "cargo" | "git") {
                missing_needed = true;
            }
            let when = match need {
                Need::Releasing => " (only to release from this computer)",
                Need::Pictures => " (only for those pictures)",
                _ => "",
            };
            row("missing", d, &format!("{}{when}", fix(d)));
        }
    }
    if let Some(old) = files_rivet_first() {
        println!("  {:<8} {:<17} {} runs Rivet Files (now rivet-files), not this command: remove it once nothing you use runs rivet for Files (rm {}), or update Files with Rivet Manager or rivet-tui, which removes it", "clash", "rivet", old.display(), old.display());
    }
    let Some(ws) = ws else { return Ok(if missing_needed { ExitCode::from(1) } else { ExitCode::SUCCESS }) };
    println!("\nSystem libraries");
    let projects: Vec<_> = match one {
        Some(p) => vec![p],
        None => ws.projects.iter().collect(),
    };
    let mut keys: Vec<&str> = Vec::new();
    for p in &projects {
        for k in &p.meta.system_deps {
            if !keys.contains(&k.as_str()) {
                keys.push(k);
            }
        }
    }
    for k in keys {
        let Some(d) = dep(k) else { continue };
        let users: Vec<&str> = projects.iter().filter(|p| p.meta.system_deps.iter().any(|x| x == k)).map(|p| p.meta.name.as_str()).collect();
        let who = if users.len() > 4 { format!("{} apps", users.len()) } else { users.join(", ") };
        if present(d, root) {
            println!("  {:<8} {:<17} {} ({who})", "ok", d.key, d.what);
        } else {
            if one.is_some() {
                missing_needed = true;
            }
            println!("  {:<8} {:<17} {} ({who}): {}", "missing", d.key, d.what, fix(d));
        }
    }
    Ok(if missing_needed { ExitCode::from(1) } else { ExitCode::SUCCESS })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn freebsd_has_a_package_for_each_piece_it_doesnt_build_in() {
        let none = ["pam-dev", "zig", "matugen"];
        for d in DEPS.iter().chain(TOOLS.iter().map(|(d, _)| d)) {
            assert_eq!(freebsd(d.key).is_none(), none.contains(&d.key), "{}", d.key);
        }
    }
}
