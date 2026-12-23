//! Browser colours: Chromium, Chrome, Brave, Edge and Helium take the theme's colour.
//!
//! These browsers read "managed policies": JSON files in a folder under `/etc`. Two of the
//! policies set the colour the browser makes its whole theme from, and light or dark. Rivet
//! keeps one file of its own in each installed browser's folder, writes it again when the
//! theme's colours change, and tells a running browser to read its policies again, so it
//! recolours without a restart. The tabs and toolbar stay the browser's own.
//!
//! The folders belong to root. Turning the feature on asks for the password once (`pkexec`)
//! to make Rivet's file and hand it to the person; after that the shell writes it with no
//! prompt. Nothing here runs or writes unless that file is there.

use rivet_i18n::t;
use std::path::{Path, PathBuf};

use crate::config::Settings;

/// Rivet's file in a policy folder. No other program's policies are read or changed.
const FILE: &str = "rivet-color.json";

/// A family of browsers: its name, the commands it is started by, and where it reads policies.
const KINDS: [(&str, &[&str], &str); 5] = [
    ("Chromium", &["chromium", "chromium-browser"], "etc/chromium/policies/managed"),
    ("Chrome", &["google-chrome-stable", "google-chrome"], "etc/opt/chrome/policies/managed"),
    ("Brave", &["brave-browser", "brave", "brave-origin"], "etc/brave/policies/managed"),
    ("Edge", &["microsoft-edge-stable", "microsoft-edge"], "etc/opt/edge/policies/managed"),
    // Helium has no folder of its own: it is built with Chromium's, so the two share Rivet's
    // file. `helium` is its own .deb and .rpm, `helium-browser` the AUR's.
    ("Helium", &["helium", "helium-browser"], "etc/chromium/policies/managed"),
];

/// Where each browser's program is, for one started by a script in a shared `bin` folder
/// (Arch's `chromium`, `brave` and `google-chrome-stable`), where the script's own folder
/// says nothing about which browser is running.
const PROGRAM_DIRS: [(&str, &[&str]); 4] =
    [("Chromium", &["/usr/lib/chromium", "/usr/lib64/chromium-browser", "/usr/lib/chromium-browser"]), ("Chrome", &["/opt/google/chrome"]), ("Brave", &["/opt/brave-bin", "/opt/brave.com/brave", "/opt/brave.com/brave-origin"]), ("Edge", &["/opt/microsoft/msedge"])];

/// Browsers that come as an AppImage: the name, and how the file's name starts (lowercased).
const APPIMAGES: [(&str, &str); 1] = [("Helium", "helium")];

/// Where AppImages are kept, under home: AppImageLauncher's folder, Gear Lever's, and the
/// person's own programs.
const APPIMAGE_DIRS: [&str; 3] = ["Applications", "AppImages", ".local/bin"];

/// A browser that is installed.
#[derive(Clone, Debug, PartialEq)]
pub struct Browser {
    pub name: &'static str,
    /// The command that starts it, as found on the path.
    command: PathBuf,
    /// Where the program itself is, which is how its running copies are told from another's.
    /// For an AppImage, the file itself: the program that keeps it open runs as that file.
    home: PathBuf,
    /// Rivet's file in its policy folder.
    file: PathBuf,
}

pub fn on_path(command: &str) -> Option<PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?).map(|d| d.join(command)).find(|p| p.is_file())
}

/// The browsers installed, each once (a command and its `-stable` twin are one browser).
pub fn found() -> Vec<Browser> {
    let mut out: Vec<Browser> = Vec::new();
    for (name, commands, dir) in KINDS {
        for c in commands {
            let Some(command) = on_path(c) else { continue };
            let real = std::fs::canonicalize(&command).unwrap_or_else(|_| command.clone());
            let home = program_home(name, &real, |d| Path::new(d).is_dir());
            if out.iter().all(|b| b.home != home) {
                out.push(Browser { name, command, home, file: Path::new("/").join(dir).join(FILE) });
            }
        }
    }
    let home = rivet_xdg::places::home();
    for (name, start) in APPIMAGES {
        let Some((_, _, dir)) = KINDS.iter().find(|k| k.0 == name) else { continue };
        for file in appimages(&home, start) {
            if out.iter().all(|b| b.home != file) {
                out.push(Browser { name, command: file.clone(), home: file, file: Path::new("/").join(dir).join(FILE) });
            }
        }
    }
    out
}

/// Where the program behind `real` (a command, links followed) is. A command in a shared `bin`
/// folder is a script that starts the program from elsewhere: the browser's own folder when it
/// is known, else the script itself, which no running browser is.
fn program_home(name: &str, real: &Path, exists: impl Fn(&str) -> bool) -> PathBuf {
    let parent = real.parent().unwrap_or(Path::new("/"));
    if !parent.ends_with("bin") {
        return parent.to_path_buf();
    }
    let known = PROGRAM_DIRS.iter().find(|k| k.0 == name).map(|k| k.1).unwrap_or_default();
    known.iter().find(|d| exists(d)).map(PathBuf::from).unwrap_or_else(|| real.to_path_buf())
}

/// The AppImages in the usual folders under `home` whose name starts with `start`.
fn appimages(home: &Path, start: &str) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = APPIMAGE_DIRS
        .iter()
        .filter_map(|d| std::fs::read_dir(home.join(d)).ok())
        .flat_map(|rd| rd.flatten())
        .filter(|e| {
            let n = e.file_name().to_string_lossy().to_lowercase();
            n.starts_with(start) && n.ends_with(".appimage")
        })
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .collect();
    out.sort();
    out
}

impl Browser {
    /// Rivet's file is there and Rivet may write it: the one-time step has been done.
    pub fn ready(&self) -> bool {
        std::fs::OpenOptions::new().append(true).open(&self.file).is_ok()
    }

    fn running(&self) -> bool {
        let Ok(dir) = std::fs::read_dir("/proc") else { return false };
        dir.flatten().filter(|e| e.file_name().to_string_lossy().bytes().all(|b| b.is_ascii_digit())).any(|e| std::fs::read_link(e.path().join("exe")).is_ok_and(|exe| exe.starts_with(&self.home)))
    }
}

/// The one-time step: make Rivet's file in each browser's policy folder and give it to the
/// person, as root. Asks for the password; call it from a thread.
pub fn allow() -> Result<(), String> {
    let mut files: Vec<PathBuf> = found().into_iter().filter(|b| !b.ready()).map(|b| b.file).collect();
    files.dedup();
    if files.is_empty() {
        return Ok(());
    }
    // The paths are Rivet's own, with nothing in them a shell would read as more than a name.
    let uid = unsafe { libc::getuid() };
    let script: String = files.iter().map(|f| format!("mkdir -p '{}' && touch '{}' && chown {uid} '{}' && chmod 644 '{}'", f.parent().unwrap_or(Path::new("/")).display(), f.display(), f.display(), f.display())).collect::<Vec<_>>().join(" && ");
    let out = std::process::Command::new("pkexec").args(["sh", "-c", &script]).output().map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { t!("browser-pkexec-isnt-installed").to_string() } else { e.to_string() })?;
    match out.status.code() {
        Some(0) => Ok(()),
        // pkexec's own: the password window was closed, or the password was refused.
        Some(126) | Some(127) => Err(t!("browser-the-password-wasnt-given").to_string()),
        _ => Err(String::from_utf8_lossy(&out.stderr).trim().lines().last().unwrap_or(t!("browser-it-didnt-work")).to_string()),
    }
}

/// The policy file: the colour the browser makes its theme from. The browser paints its
/// window in that colour and picks light or dark text to suit, so a dark colour is what makes
/// it dark: there is no policy for light or dark itself. With nothing to set, an empty file
/// (the folder is root's, so the file can't be taken away).
fn text(look: Option<[u8; 3]>) -> String {
    match look {
        Some([r, g, b]) => format!("{{\"BrowserThemeColor\": \"#{r:02x}{g:02x}{b:02x}\"}}\n"),
        None => "{}\n".to_string(),
    }
}

/// The colour the browsers get, as the shell looks now (None: turned off): the desktop's own
/// window colour, which is dark under a dark theme, or the accent when that is chosen. The
/// window colour carries a little of the accent, which is where the browser takes the hue of
/// its buttons and outlines from; a plain grey gets a hue of the browser's own choosing.
///
/// Helium's comes without Darker: it paints its tab list down the side in exactly this colour,
/// so Darker would make the tab list near-black under a much lighter toolbar.
fn look(s: &Settings, helium: bool) -> Option<[u8; 3]> {
    if !s.browser_colors {
        return None;
    }
    let live = rivet_look::live::LiveLook::new();
    let pal = rivet_look::palette::shown(live.palette(), s.follow_desktop_colors);
    let dark = pal.map(|p| p.is_dark()).unwrap_or(s.theme != rivet_look::theme::Mode::Light);
    let accent = live.accent(&s.choice());
    let surface = pal.and_then(|p| p.window_bg).unwrap_or(if dark { eframe::egui::Color32::from_rgb(0x24, 0x24, 0x24) } else { eframe::egui::Color32::from_rgb(0xf6, 0xf5, 0xf4) }); // check-app: allow (written into the browser's own theme when the desktop has no palette)
    let c = if s.browser_accent { [accent.r(), accent.g(), accent.b()] } else { rivet_look::palette::mix(surface, accent, 0.06).to_array()[..3].try_into().unwrap_or_default() };
    Some(shade(c, by(s, helium)))
}

/// How much `look` shades the colour: the accent's own shade, else Darker, which Helium skips.
fn by(s: &Settings, helium: bool) -> i32 {
    match (s.browser_accent, helium) {
        (true, _) => s.browser_accent_shade,
        (false, true) => 0,
        (false, false) => -(s.browser_darker.min(100) as i32),
    }
}

/// Whether a policy folder gets Helium's colour: Helium reads it. Helium has no folder or
/// switch of its own, so Chromium beside it reads the same file and gets Helium's colour too.
fn helium_reads(all: &[Browser], file: &Path) -> bool {
    all.iter().any(|b| b.name == "Helium" && b.file == file)
}

/// Every browser installed takes Helium's colour, so Darker changes none of them.
pub fn darker_unused(all: &[Browser]) -> bool {
    !all.is_empty() && all.iter().all(|b| helium_reads(all, &b.file))
}

/// A colour darker (`by` below 0, to -100) or lighter (above, to 100). Darker scales it down,
/// which keeps its hue and how strong the hue is: the browser takes its buttons' colour from
/// the hue, and a colour mixed toward black turns grey first and then strongly tinted. It stops
/// just short of black, where there is no hue left to read. Lighter mixes toward white.
fn shade(c: [u8; 3], by: i32) -> [u8; 3] {
    let t = by.clamp(-100, 100) as f32 / 100.0;
    if t < 0.0 {
        // The brightest part ends no lower than this, so the others still stand apart from it.
        const FLOOR: f32 = 14.0;
        let top = c.iter().copied().max().unwrap_or(0) as f32;
        let least = if top > FLOOR { FLOOR / top } else { 1.0 };
        let k = 1.0 + t * (1.0 - least);
        c.map(|v| (v as f32 * k).round() as u8)
    } else {
        c.map(|v| (v as f32 + (255.0 - v as f32) * t * 0.9).round() as u8)
    }
}

/// Bring each browser's file up to date with the settings and the theme, and have the ones
/// running read it. Does nothing for a browser whose file was never made.
pub fn apply(s: &Settings) {
    let all: Vec<Browser> = found().into_iter().filter(Browser::ready).collect();
    if all.is_empty() {
        return;
    }
    let (plain, helium) = (text(look(s, false)), text(look(s, true)));
    for b in &all {
        let text = if helium_reads(&all, &b.file) { &helium } else { &plain };
        if std::fs::read_to_string(&b.file).is_ok_and(|old| &old == text) {
            continue;
        }
        if let Err(e) = std::fs::write(&b.file, text) {
            eprintln!("rivet-shell: browser colors: {}: {e}", b.file.display());
        }
    }
    // Every running one, also those whose file was already right: two can share a folder.
    for b in all.iter().filter(|b| b.running()) {
        crate::sys::spawn(&b.command.to_string_lossy(), &["--refresh-platform-policy", "--no-startup-window"]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_policy_file() {
        assert_eq!(text(Some([0xe6, 0x61, 0x00])), "{\"BrowserThemeColor\": \"#e66100\"}\n");
        assert_eq!(text(None), "{}\n");
    }

    #[test]
    fn shades() {
        assert_eq!(shade([44, 40, 37], 0), [44, 40, 37]);
        // All the way down keeps the colour's proportions, just short of black.
        assert_eq!(shade([44, 40, 37], -100), [14, 13, 12]);
        assert_eq!(shade([200, 100, 50], -50), [107, 53, 27]);
        assert_eq!(shade([200, 100, 50], 100), [250, 240, 235]);
        // Already at the floor: left alone.
        assert_eq!(shade([10, 8, 8], -100), [10, 8, 8]);
    }

    /// What is on this machine: `cargo test -p rivet-shell browsers_here -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn browsers_here() {
        for b in found() {
            println!("{} {:?} home {:?} file {:?} ready {} running {}", b.name, b.command, b.home, b.file, b.ready(), b.running());
        }
    }

    #[test]
    fn helium_skips_darker() {
        let s = Settings { browser_darker: 100, browser_accent_shade: -40, ..Settings::default() };
        assert_eq!(by(&s, false), -100);
        assert_eq!(by(&s, true), 0);
        // The accent's shade is chosen for every browser, Helium too.
        let accent = Settings { browser_accent: true, ..s };
        assert_eq!(by(&accent, false), -40);
        assert_eq!(by(&accent, true), -40);
    }

    #[test]
    fn helium_s_colour_goes_to_the_folder_it_reads() {
        let at = |name: &'static str, dir: &str| Browser { name, command: PathBuf::from(dir), home: PathBuf::from(dir), file: Path::new("/").join(KINDS.iter().find(|k| k.0 == name).map(|k| k.2).unwrap_or_default()).join(FILE) };
        let (chromium, helium, brave) = (at("Chromium", "/usr/lib/chromium"), at("Helium", "/opt/helium-browser-bin"), at("Brave", "/opt/brave-bin"));
        // Alone, Chromium keeps Darker.
        assert!(!helium_reads(std::slice::from_ref(&chromium), &chromium.file));
        // Beside Helium it shares Helium's file, so it gets Helium's colour; Brave keeps its own.
        let all = [chromium.clone(), helium.clone(), brave.clone()];
        assert!(helium_reads(&all, &chromium.file) && helium_reads(&all, &helium.file) && !helium_reads(&all, &brave.file));
        assert!(!darker_unused(&all));
        assert!(darker_unused(&[chromium, helium.clone()]));
        assert!(darker_unused(&[helium]) && !darker_unused(&[brave]) && !darker_unused(&[]));
    }

    /// The colours this machine's browsers get at Darker 100%:
    /// `cargo test -p rivet-shell seeds_here -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn seeds_here() {
        let s = Settings { browser_colors: true, browser_darker: 100, ..Settings::default() };
        println!("others {:?} helium {:?}", look(&s, false), look(&s, true));
    }

    #[test]
    fn rivets_file_is_in_each_browsers_own_folder() {
        for (_, _, dir) in KINDS {
            assert!(dir.ends_with("policies/managed") && !dir.starts_with('/'));
        }
    }

    #[test]
    fn helium_reads_chromiums_folder() {
        let folder = |name: &str| KINDS.iter().find(|k| k.0 == name).map(|k| k.2);
        assert_eq!(folder("Helium"), folder("Chromium"));
        // Each AppImage is a browser that has a folder.
        assert!(APPIMAGES.iter().all(|(name, _)| folder(name).is_some()));
    }

    #[test]
    fn program_homes() {
        let there = |d: &str| ["/usr/lib/chromium", "/opt/brave-bin"].contains(&d);
        // Arch's launchers are scripts side by side in /usr/bin: each is its own browser.
        assert_eq!(program_home("Chromium", Path::new("/usr/bin/chromium"), there), Path::new("/usr/lib/chromium"));
        assert_eq!(program_home("Brave", Path::new("/usr/bin/brave"), there), Path::new("/opt/brave-bin"));
        // Not where it is known to be: only the script itself, never all of /usr/bin.
        assert_eq!(program_home("Chrome", Path::new("/usr/bin/google-chrome-stable"), there), Path::new("/usr/bin/google-chrome-stable"));
        // A link into the browser's own folder, as Helium's packages and Chrome's .deb make.
        assert_eq!(program_home("Helium", Path::new("/opt/helium-browser-bin/helium-wrapper"), there), Path::new("/opt/helium-browser-bin"));
        assert_eq!(program_home("Chrome", Path::new("/opt/google/chrome/google-chrome"), there), Path::new("/opt/google/chrome"));
    }

    #[test]
    fn helium_appimages_are_found() {
        let home = std::env::temp_dir().join(format!("rivet-shell-appimages-{}", std::process::id()));
        for (dir, file) in [("Applications", "Helium-0.22.7.1-x86_64.AppImage"), ("AppImages", "helium.appimage"), (".local/bin", "helium-browser"), ("Applications", "capy-0.11.0-x86_64.AppImage"), ("Downloads", "helium-0.22.7.1-x86_64.AppImage")] {
            std::fs::create_dir_all(home.join(dir)).unwrap();
            std::fs::write(home.join(dir).join(file), "").unwrap();
        }
        std::fs::create_dir_all(home.join("AppImages/helium-old.AppImage")).unwrap();
        let found = appimages(&home, "helium");
        let _ = std::fs::remove_dir_all(&home);
        assert_eq!(found, vec![home.join("AppImages/helium.appimage"), home.join("Applications/Helium-0.22.7.1-x86_64.AppImage")]);
    }
}
