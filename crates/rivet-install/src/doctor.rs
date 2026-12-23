//! The doctor: what the installed apps do without on this computer, what each missing piece
//! would add, and the one command that installs it here. Rivet Manager's Doctor page and
//! `rivetctl doctor` both show this report. It changes nothing: the commands it gives are for the
//! person to run, and the fixes that are Rivet's own (PDFium, Softcore's place on the login
//! screen, the file picker) are actions the programs already have.
//!
//! [`NEEDS`] is the list, one row per app and piece: a new app adds its own rows there. The
//! checks of the desktop as a whole (PATH, the login screen, the file picker, the tray) are in
//! [`run`]. It runs programs, reads files and asks the session bus: keep it off the UI thread.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::catalog::{Entry, Kind};
use crate::local::{self, Installed};
use crate::session;
use rivet_i18n::t;

/// A system's package manager, which names the install command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Manager {
    Dnf,
    /// Fedora's image-based editions (Silverblue, Kinoite): Fedora's packages, layered.
    RpmOstree,
    Apt,
    Pacman,
    Zypper,
    /// FreeBSD's pkg.
    Pkg,
}

impl Manager {
    /// From the text of /etc/os-release, and whether the system boots from an OSTree image.
    pub fn from_os_release(text: &str, ostree: bool) -> Option<Manager> {
        let field = |key: &str| {
            text.lines()
                .find_map(|l| l.strip_prefix(key)?.strip_prefix('='))
                .map(|v| {
                    v.trim()
                        .trim_matches(|c| c == '"' || c == '\'')
                        .to_lowercase()
                })
                .unwrap_or_default()
        };
        let (id, like) = (field("ID"), field("ID_LIKE"));
        let ids: Vec<&str> = std::iter::once(id.as_str())
            .chain(like.split_whitespace())
            .collect();
        ids.iter().find_map(|id| match *id {
            "fedora" | "rhel" | "centos" | "rocky" | "almalinux" if ostree => {
                Some(Manager::RpmOstree)
            }
            "fedora" | "rhel" | "centos" | "rocky" | "almalinux" => Some(Manager::Dnf),
            "debian" | "ubuntu" => Some(Manager::Apt),
            "arch" => Some(Manager::Pacman),
            "suse" | "opensuse" => Some(Manager::Zypper),
            id if id.starts_with("opensuse") => Some(Manager::Zypper),
            "freebsd" => Some(Manager::Pkg),
            _ => None,
        })
    }

    /// This computer's. Checks: `RIVET_DOCTOR_OS=fedora` (an os-release ID) pretends.
    pub fn here() -> Option<Manager> {
        if let Ok(id) = std::env::var("RIVET_DOCTOR_OS") {
            return Manager::from_os_release(&format!("ID={id}"), false);
        }
        let text = std::fs::read_to_string("/etc/os-release")
            .or_else(|_| std::fs::read_to_string("/usr/lib/os-release"))
            .ok()?;
        Manager::from_os_release(&text, Path::new("/run/ostree-booted").exists())
    }

    /// How people know the system, for "Rivet doesn't know a Fedora package…".
    pub fn system(self) -> &'static str {
        match self {
            Manager::Dnf | Manager::RpmOstree => "Fedora",
            Manager::Apt => t!("doctor-system-debian"),
            Manager::Pacman => "Arch",
            Manager::Zypper => "openSUSE",
            Manager::Pkg => "FreeBSD",
        }
    }

    /// The command that installs these packages. Never run here: it asks for a password.
    pub fn command(self, packages: &[&str]) -> String {
        let list = packages.join(" ");
        match self {
            Manager::Dnf => format!("sudo dnf install {list}"),
            Manager::RpmOstree => format!("rpm-ostree install {list}"),
            Manager::Apt => format!("sudo apt install {list}"),
            Manager::Pacman => format!("sudo pacman -S --needed {list}"),
            Manager::Zypper => format!("sudo zypper install {list}"),
            Manager::Pkg => format!("sudo pkg install {list}"),
        }
    }

    /// What to do after the command, when it isn't the obvious.
    pub fn after(self) -> Option<&'static str> {
        (self == Manager::RpmOstree)
            .then(|| t!("doctor-after-ostree"))
    }
}

/// The package that has a piece, on each system. `None` where no package is known: then the
/// report says so instead of guessing a name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Packages {
    /// Fedora's, which its image-based editions layer too.
    pub fedora: Option<&'static str>,
    /// The same name in Debian and in Ubuntu.
    pub debian: Option<&'static str>,
    pub arch: Option<&'static str>,
    pub opensuse: Option<&'static str>,
    pub freebsd: Option<&'static str>,
}

impl Packages {
    pub fn on(&self, m: Manager) -> Option<&'static str> {
        match m {
            Manager::Dnf | Manager::RpmOstree => self.fedora,
            Manager::Apt => self.debian,
            Manager::Pacman => self.arch,
            Manager::Zypper => self.opensuse,
            Manager::Pkg => self.freebsd,
        }
    }

    /// The same, with FreeBSD's package.
    const fn bsd(self, name: &'static str) -> Packages {
        Packages { freebsd: Some(name), ..self }
    }
}

const fn pkg(
    fedora: Option<&'static str>,
    debian: Option<&'static str>,
    arch: Option<&'static str>,
    opensuse: Option<&'static str>,
) -> Packages {
    Packages {
        fedora,
        debian,
        arch,
        opensuse,
        freebsd: None,
    }
}

/// The same name everywhere.
const fn same(name: &'static str) -> Packages {
    pkg(Some(name), Some(name), Some(name), Some(name))
}

// The package names, checked against each system's own lists of which package has which file
// (dnf repoquery --whatprovides, apt-file, pacman -F, zypper search --provides) on Fedora 45,
// Debian 13, Ubuntu 24.04, Arch and openSUSE Tumbleweed. None: not packaged there.
// Noto Sans CJK, with every language in one package.
const CJK_FONTS: Packages = pkg(
    Some("google-noto-sans-cjk-fonts"),
    Some("fonts-noto-cjk"),
    Some("noto-fonts-cjk"),
    Some("google-noto-sans-cjk-fonts"),
);
const FFMPEG: Packages = pkg(
    Some("ffmpeg-free"),
    Some("ffmpeg"),
    Some("ffmpeg"),
    Some("ffmpeg"),
).bsd("ffmpeg");
const GIT: Packages = same("git").bsd("git");
const CURL: Packages = same("curl").bsd("curl");
const GRIM: Packages = same("grim").bsd("grim");
const WL_CLIPBOARD: Packages = same("wl-clipboard").bsd("wl-clipboard");
const MATUGEN: Packages = pkg(Some("matugen"), None, Some("matugen"), None);
const PLAYERCTL: Packages = same("playerctl").bsd("playerctl");
const WIREPLUMBER: Packages = same("wireplumber").bsd("wireplumber");
const PACTL: Packages = pkg(
    Some("pulseaudio-utils"),
    Some("pulseaudio-utils"),
    Some("libpulse"),
    Some("pulseaudio-utils"),
).bsd("pulseaudio");
const PW_RECORD: Packages = pkg(
    Some("pipewire-utils"),
    Some("pipewire-bin"),
    Some("pipewire-audio"),
    Some("pipewire-tools"),
).bsd("pipewire");
const BRIGHTNESSCTL: Packages = same("brightnessctl");
const NMCLI: Packages = pkg(
    Some("NetworkManager"),
    Some("network-manager"),
    Some("networkmanager"),
    Some("NetworkManager"),
);
const BLUETOOTHCTL: Packages = pkg(
    Some("bluez"),
    Some("bluez"),
    Some("bluez-utils"),
    Some("bluez"),
);
const POWER_PROFILES: Packages = same("power-profiles-daemon");
const GAMMASTEP: Packages = same("gammastep").bsd("gammastep");
const ZIP: Packages = same("zip").bsd("zip");
const SEVEN_ZIP: Packages = same("7zip").bsd("7-zip");
const XZ: Packages = pkg(Some("xz"), Some("xz-utils"), Some("xz"), Some("xz"));
const ZSTD: Packages = same("zstd").bsd("zstd");
const OPENSSH: Packages = pkg(
    Some("openssh-clients"),
    Some("openssh-client"),
    Some("openssh"),
    Some("openssh-clients"),
).bsd("openssh-portable");
const SECRET_TOOL: Packages = pkg(
    Some("libsecret"),
    Some("libsecret-tools"),
    Some("libsecret"),
    Some("secret-tool"),
).bsd("libsecret");
const GNOME_KEYRING: Packages = same("gnome-keyring").bsd("gnome-keyring");
const HEIF: Packages = pkg(
    Some("libheif-tools"),
    Some("libheif-examples"),
    Some("libheif"),
    None,
).bsd("libheif");
const JXL: Packages = pkg(
    Some("libjxl-utils"),
    Some("libjxl-tools"),
    Some("libjxl"),
    Some("libjxl-tools"),
).bsd("libjxl");
const PODMAN: Packages = same("podman").bsd("podman");
const GREETD: Packages = pkg(Some("greetd"), None, Some("greetd"), Some("greetd"));
const CAGE: Packages = same("cage").bsd("cage");
const LIBMPV: Packages = pkg(
    Some("mpv-libs"),
    Some("libmpv2"),
    Some("mpv"),
    Some("libmpv2"),
).bsd("mpv");
/// Ubuntu 22.04 and the systems built on it (Linux Mint 21, Pop!_OS 22.04) have mpv 0.34,
/// whose library is libmpv1.
const LIBMPV_JAMMY: Packages = Packages {
    debian: Some("libmpv1"),
    ..LIBMPV
};

/// The packages with libmpv on the system this /etc/os-release describes.
fn libmpv_on(os_release: &str) -> Packages {
    let jammy = os_release.lines().any(|l| {
        matches!(
            l.split_once('='),
            Some(("UBUNTU_CODENAME" | "VERSION_CODENAME", v)) if v.trim_matches('"') == "jammy"
        )
    });
    if jammy {
        LIBMPV_JAMMY
    } else {
        LIBMPV
    }
}
const XKBCOMMON: Packages = pkg(
    Some("libxkbcommon"),
    Some("libxkbcommon0"),
    Some("libxkbcommon"),
    Some("libxkbcommon0"),
).bsd("libxkbcommon");
const EGL: Packages = pkg(
    Some("libglvnd-egl"),
    Some("libegl1"),
    Some("libglvnd"),
    Some("libglvnd"),
).bsd("libglvnd");
const NONE: Packages = pkg(None, None, None, None);

/// How a piece is looked for: the way the app itself finds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Find {
    /// Any of these programs on PATH.
    Program(&'static [&'static str]),
    /// Any of these libraries, by the names the app loads them by.
    Library(&'static [&'static str]),
    /// Rivet Reader's PDFium, beside the program or in the system's library folders.
    Pdfium,
    /// A keyring on the session bus (the Secret Service), which secret-tool talks to.
    Keyring,
}

/// One row: an app, a piece it does without, and what that piece adds.
#[derive(Clone, Copy, Debug)]
pub struct Need {
    /// The app's id in the catalog.
    pub app: &'static str,
    /// What the piece is called, as the person would install it.
    pub what: &'static str,
    pub find: Find,
    /// What the app does with it, as a short phrase.
    pub gives: &'static str,
    pub packages: Packages,
}

const fn need(
    app: &'static str,
    what: &'static str,
    find: Find,
    gives: &'static str,
    packages: Packages,
) -> Need {
    Need {
        app,
        what,
        find,
        gives,
        packages,
    }
}

const fn prog(names: &'static [&'static str]) -> Find {
    Find::Program(names)
}

impl Need {
    /// What the piece is called, in the person's language when it's words ("A keyring") rather
    /// than a program's name.
    pub fn shown(&self) -> &'static str {
        match self.find {
            Find::Keyring => t!("doctor-keyring"),
            _ => self.what,
        }
    }

    /// The message id of what it adds: `doctor-gives-APP-WHAT`.
    fn gives_id(&self) -> String {
        format!("doctor-gives-{}-{}", self.app, rivet_i18n::slug(self.what))
    }

    /// What the app does with it, in the person's language.
    pub fn gives_shown(&self) -> &'static str {
        crate::I18N.get(&self.gives_id()).unwrap_or(self.gives)
    }
}

/// What each app does without, in the catalog's order. Each row comes from the app's code: the
/// program it runs or the library it loads, and what it leaves out when that isn't there.
pub const NEEDS: &[Need] = &[
    need(
        "files",
        "ffmpeg",
        prog(&["ffmpeg"]),
        "Video thumbnails and previews, and Convert for pictures, video and audio",
        FFMPEG,
    ),
    need(
        "files",
        "7-Zip",
        prog(&["7z", "7zz", "7za"]),
        "Making 7z archives, and opening rar, iso and other archives",
        SEVEN_ZIP,
    ),
    need("files", "zip", prog(&["zip"]), "Making zip archives", ZIP),
    need("files", "xz", prog(&["xz"]), "Making tar.xz archives", XZ),
    need(
        "files",
        "zstd",
        prog(&["zstd"]),
        "Making tar.zst archives",
        ZSTD,
    ),
    need(
        "edit",
        "git",
        prog(&["git"]),
        "The Git panel: changes, commits and branches",
        GIT,
    ),
    need("ftp", "sftp", prog(&["sftp"]), "SFTP connections", OPENSSH),
    need(
        "ftp",
        "secret-tool",
        prog(&["secret-tool"]),
        "Remembering connection passwords",
        SECRET_TOOL,
    ),
    need(
        "ftp",
        "A keyring",
        Find::Keyring,
        "Remembering connection passwords",
        GNOME_KEYRING,
    ),
    need(
        "snip",
        "grim",
        prog(&["grim"]),
        "Taking the screenshot itself on Sway, Hyprland, niri and Softcore",
        GRIM,
    ),
    need(
        "snip",
        "wl-clipboard",
        prog(&["wl-copy"]),
        "A copied picture stays on the clipboard after the window closes",
        WL_CLIPBOARD,
    ),
    need(
        "color",
        "grim",
        prog(&["grim"]),
        "Its own picker with a loupe, on Sway, Hyprland, niri and Softcore",
        GRIM,
    ),
    need(
        "color",
        "wl-clipboard",
        prog(&["wl-copy"]),
        "Copying colors",
        WL_CLIPBOARD,
    ),
    need(
        "vice",
        "7-Zip",
        prog(&["7z", "7zz", "7za"]),
        "Opening and making 7z archives, and opening rar, iso and other archives",
        SEVEN_ZIP,
    ),
    need(
        "vice",
        "zip",
        prog(&["zip"]),
        "Making zip archives and adding to them",
        ZIP,
    ),
    need("vice", "xz", prog(&["xz"]), "Making tar.xz archives", XZ),
    need(
        "vice",
        "zstd",
        prog(&["zstd"]),
        "Making tar.zst archives",
        ZSTD,
    ),
    need(
        "cinema",
        "libmpv",
        Find::Library(&["libmpv.so.2", "libmpv.so.1", "libmpv.so"]),
        "Playing anything: Rivet Cinema plays through it",
        LIBMPV,
    ),
    need(
        "cinema",
        "ffmpeg",
        prog(&["ffmpeg"]),
        "Frames on the seek bar",
        FFMPEG,
    ),
    need(
        "calendar",
        "curl",
        prog(&["curl"]),
        "Subscribed calendars and online accounts",
        CURL,
    ),
    need(
        "calendar",
        "secret-tool",
        prog(&["secret-tool"]),
        "Staying signed in to online calendars",
        SECRET_TOOL,
    ),
    need(
        "calendar",
        "A keyring",
        Find::Keyring,
        "Staying signed in to online calendars",
        GNOME_KEYRING,
    ),
    need(
        "longshot",
        "libheif",
        prog(&["heif-dec", "heif-convert"]),
        "Opening HEIC and AVIF pictures",
        HEIF,
    ),
    need(
        "longshot",
        "libjxl",
        prog(&["djxl"]),
        "Opening JPEG XL pictures",
        JXL,
    ),
    need(
        "longshot",
        "wl-clipboard",
        prog(&["wl-copy", "xclip"]),
        "Copying pictures",
        WL_CLIPBOARD,
    ),
    need("reader", "PDFium", Find::Pdfium, "Opening PDFs", NONE.bsd("pdfium")),
    need(
        "greeter",
        "greetd",
        prog(&["greetd"]),
        "Showing the login screen at all",
        GREETD,
    ),
    need(
        "greeter",
        "cage",
        prog(&["cage", "sway", "softcore"]),
        "Something to show the login screen in: cage, Sway or Softcore",
        CAGE,
    ),
    need(
        "mail",
        "curl",
        prog(&["curl"]),
        "Signing in to Google and Microsoft accounts",
        CURL,
    ),
    need(
        "mail",
        "secret-tool",
        prog(&["secret-tool"]),
        "Staying signed in to your accounts",
        SECRET_TOOL,
    ),
    need(
        "mail",
        "A keyring",
        Find::Keyring,
        "Staying signed in to your accounts",
        GNOME_KEYRING,
    ),
    need(
        "riveting",
        "podman",
        prog(&["podman", "docker"]),
        "A computer of its own for each Rivet",
        PODMAN,
    ),
    need(
        "riveting",
        "secret-tool",
        prog(&["secret-tool"]),
        "Remembering API keys",
        SECRET_TOOL,
    ),
    need(
        "riveting",
        "A keyring",
        Find::Keyring,
        "Remembering API keys",
        GNOME_KEYRING,
    ),
    need(
        "rivetctl",
        "git",
        prog(&["git"]),
        "Building apps from source with rivetctl build",
        GIT,
    ),
    need(
        "shell",
        "matugen",
        prog(&["matugen"]),
        "Desktop colors from your wallpaper",
        MATUGEN,
    ),
    need(
        "shell",
        "playerctl",
        prog(&["playerctl"]),
        "Music controls on the panel and the lock screen",
        PLAYERCTL,
    ),
    need(
        "shell",
        "WirePlumber",
        prog(&["wpctl"]),
        "Volume",
        WIREPLUMBER,
    ),
    need(
        "shell",
        "pactl",
        prog(&["pactl"]),
        "Choosing sound devices in Settings",
        PACTL,
    ),
    need(
        "shell",
        "pw-record",
        prog(&["pw-record"]),
        "The music visualizer",
        PW_RECORD,
    ),
    need(
        "shell",
        "brightnessctl",
        prog(&["brightnessctl"]),
        "Screen brightness",
        BRIGHTNESSCTL,
    ),
    need(
        "shell",
        "NetworkManager",
        prog(&["nmcli"]),
        "Wi-Fi and network settings",
        NMCLI,
    ),
    need(
        "shell",
        "BlueZ",
        prog(&["bluetoothctl"]),
        "Bluetooth",
        BLUETOOTHCTL,
    ),
    need(
        "shell",
        "power-profiles-daemon",
        prog(&["powerprofilesctl"]),
        "Power modes",
        POWER_PROFILES,
    ),
    need(
        "shell",
        "gammastep",
        prog(&["gammastep", "hyprsunset", "wlsunset"]),
        "Night Light",
        GAMMASTEP,
    ),
];

/// How much a finding matters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Here,
    /// An app does without it: normal, and nothing breaks.
    Missing,
    /// Something set up isn't working: an app won't start, or something it was made to do
    /// isn't happening.
    Problem,
}

/// One of Rivet's own fixes, which the programs already have.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Install this app again (Rivet Reader's archive brings its PDFium).
    Reinstall(String),
    /// Put this compositor (Softcore) back on the login screen.
    LoginScreen(String),
    /// Make the login screen start the copy of this compositor installed here, instead of
    /// another one.
    LoginProgram(String),
    /// Make Rivet Files the file picker again, with this program.
    FilePicker(PathBuf),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fix {
    None,
    /// The command that installs it on this system.
    Command {
        packages: Vec<&'static str>,
        command: String,
    },
    Action(Action),
    /// Something to do by hand, in one sentence.
    Say(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub what: String,
    /// What it adds, or what's wrong.
    pub about: String,
    pub level: Level,
    pub fix: Fix,
}

/// The findings for one app, or for the computer as a whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    /// The app's id; empty for the computer.
    pub app: String,
    pub title: String,
    pub items: Vec<Item>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub manager: Option<Manager>,
    pub groups: Vec<Group>,
}

impl Report {
    pub fn items(&self) -> impl Iterator<Item = &Item> {
        self.groups.iter().flat_map(|g| &g.items)
    }

    /// How many pieces are at this level, each counted once however many apps use it.
    pub fn count(&self, level: Level) -> usize {
        self.items()
            .filter(|i| i.level == level)
            .map(|i| &i.what)
            .collect::<BTreeSet<_>>()
            .len()
    }

    /// One command for every missing package, when there's more than one.
    pub fn install_all(&self) -> Option<String> {
        let m = self.manager?;
        let mut all: Vec<&str> = Vec::new();
        for i in self.items().filter(|i| i.level != Level::Here) {
            if let Fix::Command { packages, .. } = &i.fix {
                for p in packages {
                    if !all.contains(p) {
                        all.push(p);
                    }
                }
            }
        }
        (all.len() > 1).then(|| m.command(&all))
    }
}

/// What the checks see. A check run (`RIVET_DOCTOR_MISSING=grim,ffmpeg,path`) pretends: nothing
/// on the computer is looked at, and only the pieces named are missing. The names are a piece's
/// `what` in lower case, or curl, tar, sha256sum, path, keyboard, opengl, portal and tray.
struct Probe {
    pretend: Option<BTreeSet<String>>,
    /// The session bus's names: those running, and those it can start.
    bus: Option<(Vec<String>, Vec<String>)>,
    ldconfig: Option<String>,
}

impl Probe {
    fn new() -> Probe {
        let pretend = std::env::var("RIVET_DOCTOR_MISSING").ok().map(|s| {
            s.split(',')
                .map(|p| p.trim().to_lowercase())
                .filter(|p| !p.is_empty())
                .collect()
        });
        Probe {
            pretend,
            bus: None,
            ldconfig: None,
        }
    }

    /// In a check run, whether this piece is here; `None` in a real one.
    fn pretended(&self, key: &str) -> Option<bool> {
        self.pretend
            .as_ref()
            .map(|p| !p.contains(&key.to_lowercase()))
    }

    fn here(&mut self, need: &Need, bin: &Path) -> bool {
        if let Some(here) = self.pretended(need.what) {
            return here;
        }
        match need.find {
            Find::Program(names) => names.iter().any(|n| on_path(n)),
            Find::Library(names) => loads(names),
            Find::Pdfium => pdfium(bin).is_some(),
            Find::Keyring => self.bus_name("org.freedesktop.secrets", true),
        }
    }

    /// Whether a name is on the session bus, or (with `startable`) one the bus starts when asked.
    fn bus_name(&mut self, name: &str, startable: bool) -> bool {
        let (running, can_start) = self
            .bus
            .get_or_insert_with(|| bus_names().unwrap_or_default());
        running.iter().any(|n| n == name) || (startable && can_start.iter().any(|n| n == name))
    }

    /// A library the apps' windows are linked to, by the system's list of them.
    fn system_library(&mut self, key: &str, names: &[&str]) -> bool {
        if let Some(here) = self.pretended(key) {
            return here;
        }
        let cache = self.ldconfig.get_or_insert_with(ldconfig);
        names.iter().any(|n| {
            cache
                .lines()
                .any(|l| l.trim_start().starts_with(&format!("{n} ")))
                || LIB_DIRS.iter().any(|d| Path::new(d).join(n).exists())
        })
    }
}

/// Whether a font for this language (fontconfig's name: `ja`, `zh-cn`) is installed.
fn has_font_for(lang: &str) -> bool {
    std::process::Command::new("fc-list")
        .args([&format!(":lang={lang}"), "family"])
        .stderr(std::process::Stdio::null())
        .output()
        .is_ok_and(|o| o.status.success() && !o.stdout.trim_ascii().is_empty())
}

fn on_path(program: &str) -> bool {
    std::env::var_os("PATH")
        .is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(program).is_file()))
}

/// Whether one of these loads as the app loads it (dlopen), closed again at once.
fn loads(names: &[&str]) -> bool {
    names.iter().any(|n| {
        let Ok(c) = std::ffi::CString::new(*n) else {
            return false;
        };
        // SAFETY: a library the app itself loads the same way, by name; closed again at once.
        let h = unsafe { libc::dlopen(c.as_ptr(), libc::RTLD_LAZY | libc::RTLD_LOCAL) };
        if h.is_null() {
            return false;
        }
        unsafe { libc::dlclose(h) };
        true
    })
}

/// The folders Rivet Reader looks in for PDFium, after its own copy.
const LIB_DIRS: [&str; 6] = [
    "/usr/lib64",
    "/usr/lib",
    "/usr/local/lib",
    "/usr/lib/x86_64-linux-gnu",
    "/usr/lib/aarch64-linux-gnu",
    "/usr/lib/pdfium",
];

/// Rivet Reader's PDFium where Reader looks for it (rivet-doc's `pdfium_status`): beside the
/// program, then the folders in LD_LIBRARY_PATH, then the system's.
fn pdfium(bin: &Path) -> Option<PathBuf> {
    const LIB: &str = "libpdfium.so";
    let mut tries: Vec<PathBuf> = std::env::var_os("RIVET_PDFIUM")
        .map(PathBuf::from)
        .into_iter()
        .collect();
    if let Some(dir) = bin
        .canonicalize()
        .ok()
        .and_then(|b| b.parent().map(Path::to_path_buf))
    {
        tries.push(dir.join("../lib/rivet-reader").join(LIB));
        tries.push(dir.join("lib/rivet-reader").join(LIB));
    }
    if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        tries.push(home.join(".local/lib/rivet-reader").join(LIB));
    }
    for dir in ["/usr/lib", "/usr/local/lib", "/run/host/usr/lib"] {
        tries.push(Path::new(dir).join("rivet-reader").join(LIB));
    }
    let env = std::env::var("LD_LIBRARY_PATH").unwrap_or_default();
    tries.extend(
        env.split(':')
            .filter(|d| !d.is_empty())
            .map(|d| Path::new(d).join(LIB)),
    );
    tries.extend(LIB_DIRS.iter().map(|d| Path::new(d).join(LIB)));
    tries.into_iter().find(|p| p.is_file())
}

fn ldconfig() -> String {
    ["ldconfig", "/sbin/ldconfig", "/usr/sbin/ldconfig"]
        .iter()
        .find_map(|l| {
            let out = Command::new(l)
                .arg("-p")
                .stdin(Stdio::null())
                .stderr(Stdio::null())
                .output()
                .ok()?;
            out.status
                .success()
                .then(|| String::from_utf8_lossy(&out.stdout).to_string())
        })
        .unwrap_or_default()
}

fn bus_names() -> Option<(Vec<String>, Vec<String>)> {
    let conn = zbus::blocking::Connection::session().ok()?;
    let dbus = zbus::blocking::fdo::DBusProxy::new(&conn).ok()?;
    let running = dbus
        .list_names()
        .ok()?
        .into_iter()
        .map(|n| n.to_string())
        .collect();
    let startable = dbus
        .list_activatable_names()
        .unwrap_or_default()
        .into_iter()
        .map(|n| n.to_string())
        .collect();
    Some((running, startable))
}

/// The libraries a program is linked to that aren't here.
fn missing_linked(bin: &Path) -> Vec<String> {
    let Ok(out) = Command::new("ldd")
        .arg(bin)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
    else {
        return Vec::new();
    };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| l.contains("not found"))
        .filter_map(|l| l.split_whitespace().next().map(String::from))
        .collect()
}

fn package_fix(m: Option<Manager>, what: &str, packages: &[Packages]) -> Fix {
    let Some(m) = m else {
        return Fix::Say(t!("doctor-install-with-manager", what = what));
    };
    match packages
        .iter()
        .map(|p| p.on(m))
        .collect::<Option<Vec<&'static str>>>()
    {
        Some(packages) => Fix::Command {
            command: m.command(&packages),
            packages,
        },
        None => Fix::Say(t!("doctor-unknown-package", system = m.system(), what = what)),
    }
}

fn item(what: impl Into<String>, about: impl Into<String>, level: Level, fix: Fix) -> Item {
    Item {
        what: what.into(),
        about: about.into(),
        level,
        fix,
    }
}

/// When Rivet Files was made the file picker: whether that's broken now. `None` when it was never
/// made the picker. Rivet Files' portal_setup writes these files; this only reads them.
fn file_picker_broken(probe: &Probe) -> Option<bool> {
    if let Some(here) = probe.pretended("portal") {
        return Some(!here);
    }
    // Under rivet/ until Rivet Files' program was renamed rivet-files.
    let state = rivet_xdg::places::state_home();
    if !["rivet-files/portal-install", "rivet/portal-install"]
        .iter()
        .any(|f| state.join(f).is_file())
    {
        return None;
    }
    let data = rivet_xdg::places::data_home();
    let dir = rivet_xdg::places::config_home().join("xdg-desktop-portal");
    let desktops: Vec<String> = std::env::var("XDG_CURRENT_DESKTOP")
        .unwrap_or_default()
        .split(':')
        .map(|d| d.trim().to_lowercase())
        .filter(|d| !d.is_empty())
        .collect();
    let config = desktops
        .iter()
        .map(|d| format!("{d}-portals.conf"))
        .chain(["portals.conf".to_string()])
        .map(|n| dir.join(n))
        .find(|p| p.is_file());
    let first = config
        .and_then(|c| std::fs::read_to_string(c).ok())
        .and_then(|t| {
            let mut group = false;
            t.lines().find_map(|l| {
                let l = l.trim();
                if l.starts_with('[') {
                    group = l == "[preferred]";
                    return None;
                }
                let (k, v) = l.split_once('=')?;
                (group && k.trim() == "org.freedesktop.impl.portal.FileChooser").then(|| {
                    v.split(';')
                        .map(str::trim)
                        .find(|s| !s.is_empty())
                        .unwrap_or_default()
                        .to_string()
                })
            })
        });
    let service = std::fs::read_to_string(
        data.join("dbus-1/services/org.freedesktop.impl.portal.desktop.rivet.service"),
    )
    .unwrap_or_default();
    let program = service
        .lines()
        .find_map(|l| l.strip_prefix("Exec="))
        .and_then(|e| e.split_whitespace().next())
        .is_some_and(|p| Path::new(p).is_file());
    Some(
        !(first.as_deref() == Some("rivet")
            && data
                .join("xdg-desktop-portal/portals/rivet.portal")
                .is_file()
            && program),
    )
}

/// Check the installed apps (from the rows both programs already have) and this computer.
pub fn run(apps: &[(Entry, Installed)]) -> Report {
    let manager = Manager::here();
    let mut probe = Probe::new();
    let mut computer = Vec::new();

    let base: Vec<(&str, &'static str)> =
        [("curl", "curl"), ("tar", "tar"), ("sha256sum", "coreutils")]
            .into_iter()
            .filter(|(p, _)| !probe.pretended(p).unwrap_or_else(|| on_path(p)))
            .collect();
    if !base.is_empty() {
        let names: Vec<&str> = base.iter().map(|(p, _)| *p).collect();
        let fix = match manager {
            Some(m) => {
                let packages: Vec<&'static str> = base.iter().map(|(_, k)| *k).collect();
                Fix::Command {
                    command: m.command(&packages),
                    packages,
                }
            }
            None => Fix::Say(t!("doctor-install-with-manager", what = crate::and_list(&names.iter().map(|n| n.to_string()).collect::<Vec<_>>()))),
        };
        computer.push(item(
            names.join(", "),
            t!("doctor-base-about"),
            Level::Problem,
            fix,
        ));
    }
    let bin = shown(&local::bin_home());
    let what = t!("doctor-path-what", folder = bin.as_str());
    if probe
        .pretended("path")
        .unwrap_or_else(local::bin_home_on_path)
    {
        computer.push(item(
            what,
            t!("doctor-path-here"),
            Level::Here,
            Fix::None,
        ));
    } else {
        computer.push(item(
            what,
            t!("doctor-path-missing"),
            Level::Problem,
            Fix::Say(t!("doctor-path-fix", folder = bin.as_str())),
        ));
    }
    if apps
        .iter()
        .any(|(e, i)| i.ours && !matches!(e.kind, Kind::Command | Kind::Compositor))
    {
        for (key, what, names, packages) in [
            (
                "keyboard",
                "libxkbcommon",
                &["libxkbcommon.so.0"][..],
                XKBCOMMON,
            ),
            ("opengl", "OpenGL", &["libEGL.so.1", "libGL.so.1"][..], EGL),
        ] {
            if !probe.system_library(key, names) {
                computer.push(item(
                    what,
                    t!("doctor-library-about"),
                    Level::Problem,
                    package_fix(manager, what, &[packages]),
                ));
            }
        }
    }
    if let Some((e, inst)) = apps.iter().find(|(e, _)| e.kind == Kind::Compositor) {
        // A check run shows Softcore listed unless RIVET_WELCOME_SESSION says otherwise, and
        // never looks at what the login screen or this session really run.
        let pretending = probe.pretend.is_some();
        let status = if pretending && std::env::var_os("RIVET_WELCOME_SESSION").is_none() {
            session::Status::Listed
        } else {
            session::status()
        };
        let what = t!("doctor-login-what", app = e.title.as_str());
        let runs_other = (!pretending && inst.ours)
            .then(|| session_runs_other(e, inst))
            .flatten();
        let fix_login = Fix::Action(Action::LoginProgram(e.id.clone()));
        if runs_other.is_none()
            && !pretending
            && inst.ours
            && let Some(about) = running_other(inst)
        {
            computer.push(item(
                t!("doctor-running-what", app = e.title.as_str()),
                about,
                Level::Problem,
                Fix::Say(t!("doctor-sign-out").into()),
            ));
        }
        computer.push(match status {
            _ if runs_other.is_some() => item(
                what,
                runs_other.unwrap_or_default(),
                Level::Problem,
                if status.needs_writing() {
                    fix_login
                } else {
                    Fix::Say(t!("doctor-remove-package", app = e.title.as_str()))
                },
            ),
            session::Status::Bypassed => item(
                what,
                t!("doctor-login-bypassed", app = e.title.as_str()),
                Level::Problem,
                fix_login,
            ),
            session::Status::Listed | session::Status::Other => item(
                what,
                t!("doctor-login-listed", app = e.title.as_str()),
                Level::Here,
                Fix::None,
            ),
            session::Status::Missing => item(
                what,
                t!("doctor-login-missing", app = e.title.as_str()),
                Level::Problem,
                Fix::Action(Action::LoginScreen(e.id.clone())),
            ),
            session::Status::Changed => item(
                what,
                t!("doctor-login-changed", app = e.title.as_str()),
                Level::Problem,
                Fix::Action(Action::LoginScreen(e.id.clone())),
            ),
        });
    }
    if let Some(broken) = file_picker_broken(&probe) {
        let what = t!("doctor-picker-what");
        computer.push(if broken {
            let fix = match apps.iter().find(|(e, _)| e.id == "files") {
                Some((_, i)) => Fix::Action(Action::FilePicker(i.path.clone())),
                None => Fix::Say(t!("doctor-picker-fix").into()),
            };
            item(
                what,
                t!("doctor-picker-broken"),
                Level::Problem,
                fix,
            )
        } else {
            item(
                what,
                t!("doctor-picker-here"),
                Level::Here,
                Fix::None,
            )
        });
    }
    let tray_on = probe.pretend.is_some()
        || crate::paths::tray_autostart().is_file()
        || crate::paths::old_tray_autostart().is_file();
    if tray_on && apps.iter().any(|(e, _)| e.kind == Kind::Manager) {
        computer.push(if probe.pretended("tray").unwrap_or_else(|| probe.bus_name("org.kde.StatusNotifierWatcher", false)) {
            item(t!("doctor-tray-what"), t!("doctor-tray-here"), Level::Here, Fix::None)
        } else {
            item(t!("doctor-tray-what"), t!("doctor-tray-missing"), Level::Missing, Fix::Say(t!("doctor-tray-fix").into()))
        });
    }
    if let Some(lang) = rivet_i18n::cjk() {
        let what = t!("doctor-cjk-what");
        computer.push(if probe.pretended("cjk-fonts").unwrap_or_else(|| has_font_for(lang)) {
            item(what, t!("doctor-cjk-here"), Level::Here, Fix::None)
        } else {
            item(what, t!("doctor-cjk-missing"), Level::Missing, package_fix(manager, what, &[CJK_FONTS]))
        });
    }

    let mut groups = vec![Group {
        app: String::new(),
        title: t!("doctor-computer").into(),
        items: computer,
    }];
    for (e, i) in apps {
        let mut items = Vec::new();
        if i.ours && probe.pretend.is_none() {
            let gone = missing_linked(&i.path);
            if !gone.is_empty() {
                items.push(item(
                    gone.join(", "),
                    t!("doctor-wont-start", app = e.title.as_str()),
                    Level::Problem,
                    Fix::Say(t!("doctor-install-package-with", libraries = crate::and_list(&gone))),
                ));
            }
            if matches!(e.kind, Kind::App | Kind::Shell | Kind::Manager)
                && !local::app_files(e)
                    .iter()
                    .any(|f| f.extension().is_some_and(|x| x == "desktop"))
            {
                items.push(item(
                    t!("doctor-launcher-what"),
                    t!("doctor-launcher-about", app = e.title.as_str()),
                    Level::Problem,
                    Fix::Say(t!("doctor-launcher-fix", command = format!("{} --install-desktop-entry", i.path.display()))),
                ));
            }
        }
        for n in NEEDS.iter().filter(|n| n.app == e.id) {
            let here = probe.here(n, &i.path);
            let fix = match (here, n.find) {
                (true, _) => Fix::None,
                // Releases bring their own PDFium; FreeBSD's comes from its packages.
                (false, Find::Pdfium) if manager == Some(Manager::Pkg) => package_fix(manager, n.shown(), &[n.packages]),
                (false, Find::Pdfium) => Fix::Action(Action::Reinstall(e.id.clone())),
                (false, _) if n.packages == LIBMPV => {
                    let os = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
                    package_fix(manager, n.shown(), &[libmpv_on(&os)])
                }
                (false, _) => package_fix(manager, n.shown(), &[n.packages]),
            };
            items.push(item(
                n.shown(),
                n.gives_shown(),
                if here { Level::Here } else { Level::Missing },
                fix,
            ));
        }
        if !items.is_empty() {
            groups.push(Group {
                app: e.id.clone(),
                title: e.title.clone(),
                items,
            });
        }
    }
    Report { manager, groups }
}

/// "Your Softcore session runs /usr/local/bin/softcore 0.1.0, not the installed 0.2.1", when
/// signing in starts a different program from the one installed here.
fn session_runs_other(e: &Entry, inst: &Installed) -> Option<String> {
    let (_, program) = session::runs()?;
    if program.canonicalize().ok() == inst.path.canonicalize().ok() {
        return None;
    }
    let ours = inst
        .version
        .as_ref()
        .map_or_else(|| shown(&inst.path), |v| v.label());
    Some(match local::version_of(&program) {
        Some(v) => t!("doctor-session-runs-other-version", app = e.title.as_str(), program = shown(&program), version = v.label(), ours = ours),
        None => t!("doctor-session-runs-other", app = e.title.as_str(), program = shown(&program), ours = ours),
    })
}

/// When the session running now started from an older copy (signed in before an update):
/// what to say.
fn running_other(inst: &Installed) -> Option<String> {
    let installed = inst.version.as_ref()?;
    session::running().into_iter().find_map(|(started, exe)| {
        let v = local::version_of(&exe)?;
        (&v != installed).then(|| t!("doctor-running-other", program = started.trim_end_matches(" (deleted)").to_string(), version = v.label(), installed = installed.label()))
    })
}

/// A path under the home folder as ~/….
fn shown(p: &Path) -> String {
    p.strip_prefix(rivet_xdg::places::home())
        .map(|r| format!("~/{}", r.display()))
        .unwrap_or_else(|_| p.display().to_string())
}

/// A library a build from source looks for, by its pkg-config name and the name it links by,
/// with the package that has its development files. Fedora's names were checked with
/// `dnf repoquery --whatprovides 'pkgconfig(NAME)'`, Debian's against CI's list.
const BUILD_LIBS: &[(&str, &str, Packages)] = &[
    (
        "xkbcommon",
        "xkbcommon",
        pkg(
            Some("libxkbcommon-devel"),
            Some("libxkbcommon-dev"),
            Some("libxkbcommon"),
            Some("libxkbcommon-devel"),
        ).bsd("libxkbcommon"),
    ),
    (
        "pam",
        "pam",
        pkg(
            Some("pam-devel"),
            Some("libpam0g-dev"),
            Some("pam"),
            Some("pam-devel"),
        ),
    ),
    (
        "libseat",
        "seat",
        pkg(
            Some("libseat-devel"),
            Some("libseat-dev"),
            Some("seatd"),
            Some("libseat-devel"),
        ).bsd("seatd"),
    ),
    (
        "libinput",
        "input",
        pkg(
            Some("libinput-devel"),
            Some("libinput-dev"),
            Some("libinput"),
            Some("libinput-devel"),
        ).bsd("libinput"),
    ),
    (
        "libudev",
        "udev",
        pkg(
            Some("systemd-devel"),
            Some("libudev-dev"),
            Some("systemd-libs"),
            Some("libudev-devel"),
        ).bsd("libudev-devd"),
    ),
    (
        "libsystemd",
        "systemd",
        pkg(
            Some("systemd-devel"),
            Some("libsystemd-dev"),
            Some("systemd-libs"),
            Some("systemd-devel"),
        ),
    ),
    (
        "gbm",
        "gbm",
        pkg(
            Some("mesa-libgbm-devel"),
            Some("libgbm-dev"),
            Some("mesa"),
            Some("libgbm-devel"),
        ).bsd("mesa-libs"),
    ),
    (
        "libdrm",
        "drm",
        pkg(
            Some("libdrm-devel"),
            Some("libdrm-dev"),
            Some("libdrm"),
            Some("libdrm-devel"),
        ).bsd("libdrm"),
    ),
    (
        "egl",
        "EGL",
        pkg(
            Some("libglvnd-devel"),
            Some("libegl-dev"),
            Some("libglvnd"),
            Some("Mesa-libEGL-devel"),
        ).bsd("libglvnd"),
    ),
    (
        "wayland-client",
        "wayland-client",
        pkg(
            Some("wayland-devel"),
            Some("libwayland-dev"),
            Some("wayland"),
            Some("wayland-devel"),
        ).bsd("wayland"),
    ),
    (
        "wayland-server",
        "wayland-server",
        pkg(
            Some("wayland-devel"),
            Some("libwayland-dev"),
            Some("wayland"),
            Some("wayland-devel"),
        ).bsd("wayland"),
    ),
    (
        "libpipewire-0.3",
        "pipewire-0.3",
        pkg(
            Some("pipewire-devel"),
            Some("libpipewire-0.3-dev"),
            Some("libpipewire"),
            Some("pipewire-devel"),
        ).bsd("pipewire"),
    ),
    (
        "libdisplay-info",
        "display-info",
        pkg(
            Some("libdisplay-info-devel"),
            Some("libdisplay-info-dev"),
            Some("libdisplay-info"),
            Some("libdisplay-info-devel"),
        ).bsd("libdisplay-info"),
    ),
    (
        "dbus-1",
        "dbus-1",
        pkg(
            Some("dbus-devel"),
            Some("libdbus-1-dev"),
            Some("dbus"),
            Some("dbus-1-devel"),
        ).bsd("dbus"),
    ),
    (
        "openssl",
        "ssl",
        pkg(
            Some("openssl-devel"),
            Some("libssl-dev"),
            Some("openssl"),
            Some("libopenssl-devel"),
        ).bsd("openssl"),
    ),
    (
        "libclang",
        "clang",
        pkg(
            Some("clang-devel"),
            Some("libclang-dev"),
            Some("clang"),
            Some("clang-devel"),
        ).bsd("llvm"),
    ),
];

const PKG_CONFIG: Packages = pkg(
    Some("pkgconf-pkg-config"),
    Some("pkg-config"),
    Some("pkgconf"),
    Some("pkg-config"),
).bsd("pkgconf");
const C_COMPILER: Packages = pkg(
    Some("gcc"),
    Some("build-essential"),
    Some("gcc"),
    Some("gcc"),
);

/// What build_missing_piece calls a missing C compiler.
const C_COMPILER_NAME: &str = "a C compiler";

/// What each app names in its Cargo.toml's `system-deps` that a build from source needs, by
/// the app's id (a test holds this to the metadata). What an app only loads once it runs
/// (libmpv, PipeWire's recorder) or fetches itself (PDFium) isn't here.
const APP_LIBS: &[(&str, &[&str])] = &[
    ("shell", &["xkbcommon", "pam"]),
    ("greeter", &["xkbcommon"]),
    ("softcore", &["libseat", "libinput", "libudev", "gbm", "libdrm", "xkbcommon", "egl", "wayland-server", "libpipewire-0.3", "libdisplay-info", "libclang"]),
];

/// Apps that need no system library to build and load none to run.
const NO_LIBS: &[&str] = &["fetch", "rivetctl", "cli"];

/// Something a build from source needs from this computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuildNeed {
    /// The program or library, as its package or pkg-config name has it.
    pub name: String,
    pub here: bool,
    /// The command that installs it, when it's missing and this system's package is known.
    pub command: Option<String>,
}

/// The libraries a build of `id` looks for, by pkg-config name. An app not named here or in
/// [NO_LIBS] is a window, which loads the keyboard library.
fn app_libs(id: &str) -> &'static [&'static str] {
    match APP_LIBS.iter().find(|(a, _)| *a == id) {
        Some((_, libs)) => libs,
        None if NO_LIBS.contains(&id) => &[],
        None => &["xkbcommon"],
    }
}

/// Everything to have before building `id`: git, Rust (`cargo_here` says whether it's there and
/// new enough), a C compiler and linker, then the app's libraries. Runs programs, so not for
/// the thread that draws.
pub fn build_needs(id: &str) -> Vec<BuildNeed> {
    let manager = Manager::here();
    let path = crate::build::tool_path();
    let program = |p: &str| {
        std::env::split_paths(&path).any(|d| d.join(p).is_file())
    };
    let need = |name: &str, here: bool, packages: Packages| BuildNeed {
        name: name.to_string(),
        here,
        command: manager.filter(|_| !here).and_then(|m| packages.on(m).map(|p| m.command(&[p]))),
    };
    // Checks: RIVET_DOCTOR_MISSING names what to show as missing, and nothing else is looked at.
    let pretend = std::env::var("RIVET_DOCTOR_MISSING").ok();
    let missing = |name: &str| pretend.as_ref().map(|m| m.split(',').any(|x| x.trim() == name));
    let mut out = vec![
        need("git", missing("git").map_or_else(|| program("git"), |m| !m), pkg(Some("git"), Some("git"), Some("git"), Some("git")).bsd("git")),
        {
            let here = missing("rust").map_or_else(crate::build::rust_is_new_enough, |m| !m);
            // rustup's own command: distributions' Rust is often older than the apps need.
            let command = (!here).then(|| if program("rustup") { "rustup default stable".to_string() } else { "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh".to_string() });
            BuildNeed { name: "Rust".into(), here, command }
        },
        need("C compiler", missing("cc").map_or_else(|| program("cc"), |m| !m), C_COMPILER),
    ];
    let libs = app_libs(id);
    if !libs.is_empty() {
        out.push(need("pkg-config", missing("pkg-config").map_or_else(|| program("pkg-config"), |m| !m), PKG_CONFIG));
    }
    for name in libs {
        let Some((pc, _, packages)) = BUILD_LIBS.iter().find(|(pc, ..)| pc == name) else { continue };
        let here = missing(pc).map_or_else(|| Command::new("pkg-config").args(["--exists", pc]).stdin(Stdio::null()).status().is_ok_and(|s| s.success()), |m| !m);
        out.push(need(pc, here, *packages));
    }
    out
}

/// What a build from source stopped for, from its output: the library or tool that wasn't there.
fn build_missing_piece(output: &[String]) -> Option<(String, Packages)> {
    let lib = |name: &str| {
        let name = name.trim_matches(|c: char| c == '`' || c == '\'' || c == '"');
        BUILD_LIBS
            .iter()
            .find(|(pc, link, _)| {
                *pc == name || *link == name || name.strip_prefix("lib") == Some(link)
            })
            .map(|(pc, _, p)| (pc.to_string(), *p))
            .unwrap_or((name.to_string(), NONE))
    };
    let word = |rest: &str| {
        rest.split(|c: char| c.is_whitespace() || c == ',' || c == ':')
            .next()
            .unwrap_or("")
            .to_string()
    };
    for l in output {
        let l = l.trim();
        if l.contains("linker `cc` not found") || l.contains("failed to find tool \"cc\"") {
            return Some((C_COMPILER_NAME.into(), C_COMPILER));
        }
        if l.contains("Could not run `") && l.contains("pkg-config")
            || l.contains("pkg-config: command not found")
            || l.contains("pkg-config: not found")
        {
            return Some(("pkg-config".into(), PKG_CONFIG));
        }
        if l.contains("Unable to find libclang") {
            return Some(lib("libclang"));
        }
        if let Some(rest) = l.split("The system library `").nth(1) {
            return Some(lib(rest.split('`').next().unwrap_or("")));
        }
        if let Some(rest) = l
            .split("No package '")
            .nth(1)
            .or_else(|| l.split("Package '").nth(1))
        {
            return Some(lib(rest.split('\'').next().unwrap_or("")));
        }
        if let Some(rest) = l
            .strip_prefix("Package ")
            .filter(|r| r.contains("was not found in the pkg-config search path"))
        {
            return Some(lib(&word(rest)));
        }
        if let Some(rest) = l
            .split("cannot find -l")
            .nth(1)
            .or_else(|| l.split("unable to find library -l").nth(1))
        {
            return Some(lib(&word(rest)));
        }
        if l.contains("security/pam_appl.h") && l.contains("No such file") {
            return Some(lib("pam"));
        }
        if l.contains("xkbcommon/xkbcommon.h") && l.contains("No such file") {
            return Some(lib("xkbcommon"));
        }
    }
    None
}

/// One line for a build from source that stopped because something wasn't installed: what to
/// install, as this system's command when its package is known. None when the output names
/// nothing missing.
pub fn build_missing(output: &[String], m: Option<Manager>) -> Option<String> {
    let (what, packages) = build_missing_piece(output)?;
    let cmd = m.and_then(|m| packages.on(m).map(|p| m.command(&[p])));
    Some(match (what.as_str(), cmd) {
        (C_COMPILER_NAME, Some(c)) => t!("build-needs-compiler-command", command = c),
        (C_COMPILER_NAME, None) => t!("build-needs-compiler").into(),
        ("pkg-config", Some(c)) => t!("build-needs-tool-command", tool = what, command = c),
        ("pkg-config", None) => t!("build-needs-tool", tool = what),
        (_, Some(c)) => t!("build-needs-files-command", library = what, command = c),
        (_, None) => t!("build-needs-files", library = what),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The libraries a build is checked for are the ones each app's metadata names.
    #[test]
    fn a_builds_libraries_match_each_apps_system_deps() {
        // The metadata's names, as the pkg-config names a build looks for. None: not a
        // library the build needs.
        let pc = |d: &str| match d {
            "xkbcommon" | "xkbcommon-dev" => Some("xkbcommon"),
            "pam-dev" => Some("pam"),
            "pipewire-dev" => Some("libpipewire-0.3"),
            "wayland" => Some("wayland-server"),
            "mpv" | "pdfium" | "pipewire" => None,
            other => Some(BUILD_LIBS.iter().find(|(p, ..)| *p == other).unwrap_or_else(|| panic!("{other} isn't in BUILD_LIBS")).0),
        };
        for e in crate::catalog::known() {
            let toml = std::fs::read_to_string(format!("{}/../../apps/{}/Cargo.toml", env!("CARGO_MANIFEST_DIR"), e.dist)).unwrap();
            let line = toml.lines().find_map(|l| l.strip_prefix("system-deps = ")).unwrap_or("[]");
            let mut want: Vec<&str> = line.trim_matches(['[', ']']).split(',').map(|d| d.trim().trim_matches('"')).filter(|d| !d.is_empty()).filter_map(pc).collect();
            let mut have = app_libs(&e.id).to_vec();
            want.sort_unstable();
            have.sort_unstable();
            assert_eq!(have, want, "{}", e.id);
        }
    }

    /// Each row's phrase is in the English catalog word for word, under its id, so the table and
    /// what translators see never drift apart.
    #[test]
    fn every_need_has_its_words_in_the_catalog() {
        let en = include_str!("../locales/en/rivet-install.ftl");
        for n in NEEDS {
            let line = format!("{} = {}", n.gives_id(), n.gives);
            assert!(en.lines().any(|l| l == line), "locales/en is missing: {line}");
        }
    }

    #[test]
    fn systems_are_told_apart_by_os_release() {
        let m = |t: &str| Manager::from_os_release(t, false);
        assert_eq!(
            m("NAME=\"Fedora Linux\"\nID=fedora\nVERSION_ID=45\n"),
            Some(Manager::Dnf)
        );
        assert_eq!(
            Manager::from_os_release("ID=fedora\nVARIANT_ID=silverblue\n", true),
            Some(Manager::RpmOstree)
        );
        assert_eq!(
            m("ID=nobara\nID_LIKE=\"rhel centos fedora\"\n"),
            Some(Manager::Dnf)
        );
        assert_eq!(m("ID=debian\n"), Some(Manager::Apt));
        assert_eq!(m("ID=ubuntu\nID_LIKE=debian\n"), Some(Manager::Apt));
        assert_eq!(
            m("ID=linuxmint\nID_LIKE=\"ubuntu debian\"\n"),
            Some(Manager::Apt)
        );
        assert_eq!(m("ID=arch\n"), Some(Manager::Pacman));
        assert_eq!(m("ID=cachyos\nID_LIKE=arch\n"), Some(Manager::Pacman));
        assert_eq!(
            m("ID=\"opensuse-tumbleweed\"\nID_LIKE=\"opensuse suse\"\n"),
            Some(Manager::Zypper)
        );
        assert_eq!(m("ID='opensuse-leap'\n"), Some(Manager::Zypper));
        assert_eq!(m("NAME=FreeBSD\nVERSION=\"15.2-RELEASE\"\nID=freebsd\n"), Some(Manager::Pkg));
        assert_eq!(
            m("ID_LIKE=arch\nID=debian\n"),
            Some(Manager::Apt),
            "ID wins over ID_LIKE"
        );
        assert_eq!(m("ID=nixos\n"), None);
        assert_eq!(m("ID=gentoo\n"), None);
        assert_eq!(m(""), None);
    }

    #[test]
    fn each_manager_gets_its_own_command() {
        let p = &["grim", "wl-clipboard"];
        assert_eq!(
            Manager::Dnf.command(p),
            "sudo dnf install grim wl-clipboard"
        );
        assert_eq!(
            Manager::RpmOstree.command(p),
            "rpm-ostree install grim wl-clipboard"
        );
        assert_eq!(
            Manager::Apt.command(p),
            "sudo apt install grim wl-clipboard"
        );
        assert_eq!(
            Manager::Pacman.command(p),
            "sudo pacman -S --needed grim wl-clipboard"
        );
        assert_eq!(
            Manager::Zypper.command(p),
            "sudo zypper install grim wl-clipboard"
        );
        assert!(Manager::RpmOstree.after().is_some() && Manager::Dnf.after().is_none());
    }

    #[test]
    fn each_system_installs_its_own_package_name() {
        let fix = |m| package_fix(Some(m), "libmpv", &[LIBMPV]);
        assert_eq!(
            fix(Manager::Dnf),
            Fix::Command {
                packages: vec!["mpv-libs"],
                command: "sudo dnf install mpv-libs".into()
            }
        );
        assert_eq!(
            fix(Manager::RpmOstree),
            Fix::Command {
                packages: vec!["mpv-libs"],
                command: "rpm-ostree install mpv-libs".into()
            }
        );
        assert_eq!(
            fix(Manager::Apt),
            Fix::Command {
                packages: vec!["libmpv2"],
                command: "sudo apt install libmpv2".into()
            }
        );
        assert_eq!(
            fix(Manager::Pacman),
            Fix::Command {
                packages: vec!["mpv"],
                command: "sudo pacman -S --needed mpv".into()
            }
        );
        let apt = |os_release| package_fix(Some(Manager::Apt), "libmpv", &[libmpv_on(os_release)]);
        let jammy = Fix::Command {
            packages: vec!["libmpv1"],
            command: "sudo apt install libmpv1".into(),
        };
        assert_eq!(apt("ID=ubuntu\nVERSION_ID=\"22.04\"\nVERSION_CODENAME=jammy\nUBUNTU_CODENAME=jammy\n"), jammy);
        assert_eq!(apt("ID=linuxmint\nID_LIKE=\"ubuntu debian\"\nVERSION_CODENAME=virginia\nUBUNTU_CODENAME=jammy\n"), jammy);
        assert_eq!(apt("ID=ubuntu\nVERSION_CODENAME=noble\nUBUNTU_CODENAME=noble\n"), fix(Manager::Apt));
        assert_eq!(apt("ID=debian\nVERSION_CODENAME=bookworm\n"), fix(Manager::Apt));
        assert!(
            matches!(package_fix(Some(Manager::Apt), "matugen", &[MATUGEN]), Fix::Say(s) if s.contains("Debian or Ubuntu") && s.contains("matugen"))
        );
        assert!(matches!(package_fix(None, "grim", &[GRIM]), Fix::Say(s) if s.contains("grim")));
    }

    #[test]
    fn the_table_names_real_apps_and_each_piece_once_per_app() {
        let ids: Vec<String> = crate::catalog::known().into_iter().map(|e| e.id).collect();
        let mut seen = BTreeSet::new();
        for n in NEEDS {
            assert!(ids.iter().any(|i| i == n.app), "{} isn't an app", n.app);
            assert!(seen.insert((n.app, n.what)), "{} {} twice", n.app, n.what);
            assert!(
                !n.gives.is_empty() && !n.gives.ends_with('.'),
                "{} {}: a short phrase",
                n.app,
                n.what
            );
            if let Find::Program(p) | Find::Library(p) = n.find {
                assert!(!p.is_empty());
            }
            // A piece from the system has a package somewhere; Rivet's own PDFium has none.
            let known = [Manager::Dnf, Manager::Apt, Manager::Pacman, Manager::Zypper]
                .iter()
                .filter(|m| n.packages.on(**m).is_some())
                .count();
            assert_eq!(known == 0, n.find == Find::Pdfium, "{} {}", n.app, n.what);
            for m in [Manager::Dnf, Manager::Apt, Manager::Pacman, Manager::Zypper, Manager::Pkg] {
                assert!(
                    n.packages
                        .on(m)
                        .is_none_or(|p| !p.is_empty() && !p.contains(' ')),
                    "{} {}",
                    n.app,
                    n.what
                );
            }
        }
    }

    #[test]
    fn a_check_run_finds_only_whats_named_missing() {
        if !crate::in_its_own_process("doctor::tests::a_check_run_finds_only_whats_named_missing", &[("RIVET_DOCTOR_MISSING", "grim,matugen,wl-clipboard,7-zip".as_ref()), ("RIVET_DOCTOR_OS", "ubuntu".as_ref())]) {
            return;
        }
        let entry = |id: &str| {
            crate::catalog::known()
                .into_iter()
                .find(|e| e.id == id)
                .unwrap()
        };
        let apps: Vec<(Entry, Installed)> = ["snip", "shell", "edit", "files", "vice"]
            .into_iter()
            .map(entry)
            .map(|e| {
                let i = Installed {
                    path: local::bin_home().join(&e.bin),
                    version: None,
                    ours: true,
                    running: local::Running::No,
                };
                (e, i)
            })
            .collect();
        let r = run(&apps);
        assert_eq!(r.manager, Some(Manager::Apt));
        assert_eq!(r.count(Level::Problem), 0);
        assert_eq!(
            r.count(Level::Missing),
            4,
            "7-Zip counts once for both Files and Vice"
        );
        let snip = r.groups.iter().find(|g| g.app == "snip").unwrap();
        let grim = snip.items.iter().find(|i| i.what == "grim").unwrap();
        assert_eq!(
            grim.fix,
            Fix::Command {
                packages: vec!["grim"],
                command: "sudo apt install grim".into()
            }
        );
        assert!(
            r.groups.iter().all(|g| g.app != "color"),
            "apps that aren't installed are left out"
        );
        let shell = r.groups.iter().find(|g| g.app == "shell").unwrap();
        assert!(matches!(
            &shell
                .items
                .iter()
                .find(|i| i.what == "matugen")
                .unwrap()
                .fix,
            Fix::Say(_)
        ));
        assert_eq!(
            r.install_all().as_deref(),
            Some("sudo apt install grim wl-clipboard 7zip")
        );
    }

    #[test]
    fn build_missing_names_the_package() {
        let out = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let pc = out(&[
            "  The system library `xkbcommon` required by crate `smithay-client-toolkit` was not found.",
        ]);
        assert_eq!(
            build_missing(&pc, Some(Manager::Dnf)).as_deref(),
            Some(
                "Building needs the development files for xkbcommon: sudo dnf install libxkbcommon-devel"
            )
        );
        assert_eq!(
            build_missing(&pc, Some(Manager::Apt)).as_deref(),
            Some(
                "Building needs the development files for xkbcommon: sudo apt install libxkbcommon-dev"
            )
        );
        let ld = out(&["          /usr/bin/ld: cannot find -lpam: No such file or directory"]);
        assert!(
            build_missing(&ld, Some(Manager::Pacman))
                .unwrap()
                .ends_with("sudo pacman -S --needed pam")
        );
        assert_eq!(
            build_missing(&pc, Some(Manager::Pkg)).as_deref(),
            Some("Building needs the development files for xkbcommon: sudo pkg install libxkbcommon")
        );
        let lld = out(&["rust-lld: error: unable to find library -lpam"]);
        assert!(
            build_missing(&lld, Some(Manager::Zypper))
                .unwrap()
                .ends_with("sudo zypper install pam-devel")
        );
        let pkgconf =
            out(&["Package libpipewire-0.3 was not found in the pkg-config search path."]);
        assert!(
            build_missing(&pkgconf, Some(Manager::Dnf))
                .unwrap()
                .ends_with("pipewire-devel")
        );
        let tool = out(&["error: linker `cc` not found"]);
        assert_eq!(
            build_missing(&tool, Some(Manager::Apt)).as_deref(),
            Some("Building needs a C compiler: sudo apt install build-essential")
        );
        let unknown = out(&["Package 'libfoo', required by 'virtual:world', not found"]);
        assert_eq!(
            build_missing(&unknown, Some(Manager::Dnf)).as_deref(),
            Some(
                "Building needs the development files for libfoo. Install them from your system's packages."
            )
        );
        assert_eq!(
            build_missing(
                &out(&["error[E0308]: mismatched types"]),
                Some(Manager::Dnf)
            ),
            None
        );
    }
}
