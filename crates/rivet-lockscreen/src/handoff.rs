//! The folder each person's session leaves what the login screen needs in.
//!
//! greetd runs its greeter as its own user, which can't read people's home folders. So each
//! person's session leaves what the greeter needs in a shared folder, `/var/lib/rivet-greeter`,
//! made once by `sudo rivet-greeter --setup`: a copy of the wallpaper, the look (accent, style,
//! clock), the name, the picture and the session to start, in a folder named for their login.
//! The folder is like /tmp (anyone may add a folder, only its owner may change it), and the
//! greeter only trusts a person's folder, and the files in it, when that person owns them. With
//! no shared folder, nothing is left.
//!
//! Rivet Shell leaves them whenever the wallpaper or its colors change; `rivet-greeter sync`
//! does it from any other desktop.

use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::{Look, Person};

/// The shared folder (RIVET_GREETER_DIR names another, for checks and trying it out).
pub const DIR: &str = "/var/lib/rivet-greeter";

pub fn dir() -> PathBuf {
    std::env::var_os("RIVET_GREETER_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(DIR))
}

// ------------------------------------------------------------------ the session's side

/// Leave this person's look, name, picture and session for the greeter, and a copy of the
/// wallpaper when there is one. Blocks while the pictures are made smaller (a moment), so
/// call it on a thread. Err says why nothing was left.
pub fn publish(look: &Look, name: &str, wallpaper: Option<&Path>) -> Result<(), String> {
    let root = dir();
    if !root.is_dir() {
        return Err(format!("There's no {} yet: run sudo rivet-greeter --setup first", root.display()));
    }
    let login = crate::login_name();
    if login.is_empty() {
        return Err("Couldn't tell who is signed in".into());
    }
    let dir = root.join(&login);
    own_folder(&dir)?;
    let write = |name: &str, body: &[u8]| -> Result<(), String> {
        // Through a temporary file, so the greeter never reads half of one.
        let tmp = dir.join(format!(".{name}.new"));
        std::fs::write(&tmp, body).map_err(|e| format!("Couldn't write {} ({e})", tmp.display()))?;
        let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o644));
        std::fs::rename(&tmp, dir.join(name)).map_err(|e| format!("Couldn't write {name} ({e})"))
    };
    write("look", look.text().as_bytes())?;
    write("name", name.as_bytes())?;
    if let Some(cmd) = current_session() {
        write("session", cmd.as_bytes())?;
    }
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    if let Some(face) = [home.join(".face"), home.join(".face.icon")].iter().find(|p| p.is_file()).and_then(|p| small_png(p, 256, 256)) {
        write("face.png", &face)?;
    }
    // The wallpaper last: its time is when this person last changed it.
    if let Some(w) = wallpaper.filter(|w| w.is_file()) {
        let png = small_png(w, 2560, 1600).ok_or_else(|| format!("Couldn't open {} as a picture", w.display()))?;
        write("wallpaper.png", &png)?;
    }
    Ok(())
}

/// This person's folder in the shared one, made when it isn't there. Anyone may add to the
/// shared folder, so a link (or a folder) someone else left under this person's name is
/// refused: writing through it would put these files, and the folder's permissions, wherever
/// it points.
fn own_folder(dir: &Path) -> Result<(), String> {
    match std::fs::create_dir(dir) {
        Err(e) if e.kind() != std::io::ErrorKind::AlreadyExists => return Err(format!("Couldn't make {} ({e})", dir.display())),
        _ => {}
    }
    if !std::fs::symlink_metadata(dir).is_ok_and(|m| m.is_dir() && m.uid() == unsafe { libc::getuid() }) {
        return Err(format!("{} isn't a folder of your own: run sudo rivet-greeter --setup to clear it", dir.display()));
    }
    // Theirs and a real folder, in a folder where only its owner may replace it.
    let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o755));
    Ok(())
}

/// The most the greeter reads of a person's look, name or session, and the biggest picture
/// it opens: what a session leaves is far smaller.
const TEXT_MAX: u64 = 64 * 1024;
const PICTURE_MAX: u64 = 64 * 1024 * 1024;

/// A file a person left, opened only when it's an ordinary file of theirs no bigger than
/// `max`. A link isn't followed and a pipe isn't waited on, and it's checked once open, so it
/// can't be changed for something else in between: the greeter reads these as its own user.
fn open_own(path: &Path, uid: u32, max: u64) -> Option<std::fs::File> {
    use std::os::unix::fs::OpenOptionsExt;
    let f = std::fs::File::options().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(path).ok()?;
    f.metadata().is_ok_and(|m| m.is_file() && m.uid() == uid && m.len() <= max).then_some(f)
}

fn read_own(path: &Path, uid: u32) -> Option<String> {
    use std::io::Read;
    let mut text = String::new();
    open_own(path, uid, TEXT_MAX)?.take(TEXT_MAX).read_to_string(&mut text).ok()?;
    Some(text)
}

/// A picture made no bigger than `w` by `h`, as PNG.
fn small_png(path: &Path, w: u32, h: u32) -> Option<Vec<u8>> {
    let img = image::ImageReader::open(path).ok()?.with_guessed_format().ok()?.decode().ok()?;
    let img = if img.width() > w || img.height() > h { img.resize(w, h, image::imageops::FilterType::Triangle) } else { img };
    let mut out = std::io::Cursor::new(Vec::new());
    img.to_rgb8().write_to(&mut out, image::ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

/// A desktop to sign in to, from its session file.
#[derive(Clone, Debug, PartialEq)]
pub struct Session {
    /// What it's called on the login screen.
    pub name: String,
    /// Its desktop names (DesktopNames), as XDG_CURRENT_DESKTOP gives them.
    pub desktops: Vec<String>,
    pub exec: String,
    /// An X11 session, started through startx.
    pub x11: bool,
}

impl Session {
    pub fn command(&self) -> Vec<String> {
        command(&self.exec)
    }
}

/// The installed sessions: Wayland's first, then X11's where startx is installed (an X11 one
/// with the same file name as a Wayland one is left out), each by file name.
pub fn sessions() -> Vec<Session> {
    let files = |dirs: [&str; 2]| {
        let mut v: Vec<PathBuf> = dirs.iter().filter_map(|d| std::fs::read_dir(d).ok()).flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "desktop")).collect();
        v.sort();
        v
    };
    let wayland = files(["/usr/share/wayland-sessions", "/usr/local/share/wayland-sessions"]);
    let x11 = if installed("startx") { files(["/usr/share/xsessions", "/usr/local/share/xsessions"]) } else { Vec::new() };
    let stems: Vec<_> = wayland.iter().filter_map(|p| p.file_stem()).collect();
    let wayland = wayland.iter().filter_map(|p| session_entry(&std::fs::read_to_string(p).ok()?, false));
    let x11 = x11.iter().filter(|p| p.file_stem().is_none_or(|s| !stems.contains(&s))).filter_map(|p| session_entry(&std::fs::read_to_string(p).ok()?, true));
    wayland.chain(x11).collect()
}

/// A program on the PATH, or at its full path.
fn installed(program: &str) -> bool {
    if program.contains('/') { Path::new(program).is_file() } else { std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(program).is_file())) }
}

/// A session file, unless its TryExec program isn't installed (Arch's Hyprland ships a uwsm
/// session beside the plain one, and uwsm is optional) or it's hidden.
fn session_entry(text: &str, x11: bool) -> Option<Session> {
    let get = |k: &str| text.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix('=').map(str::trim).map(String::from));
    if get("TryExec").is_some_and(|t| !installed(&t)) || get("Hidden").as_deref() == Some("true") || get("NoDisplay").as_deref() == Some("true") {
        return None;
    }
    let exec = get("Exec")?;
    let desktops = get("DesktopNames").unwrap_or_default().split(';').filter(|x| !x.is_empty()).map(String::from).collect();
    let name = get("Name").filter(|n| !n.is_empty()).unwrap_or_else(|| exec.clone());
    Some(Session { name, desktops, exec, x11 })
}

/// How greetd starts a session: its command (an X11 one through startx), and what a login
/// manager tells it, as GDM does: the session's type for logind, and the desktop's names.
/// GNOME Shell won't start without them, and logind would count the session as a text one.
pub fn launch(cmd: &[String]) -> (Vec<String>, Vec<String>) {
    let Some(s) = sessions().into_iter().find(|s| s.command() == cmd) else { return (cmd.to_vec(), vec!["XDG_SESSION_TYPE=wayland".to_string()]) };
    let mut env = vec![format!("XDG_SESSION_TYPE={}", if s.x11 { "x11" } else { "wayland" })];
    if let Some(first) = s.desktops.first() {
        env.push(format!("XDG_CURRENT_DESKTOP={}", s.desktops.join(":")));
        env.push(format!("XDG_SESSION_DESKTOP={}", first.to_lowercase()));
    }
    let cmd = if s.x11 { ["startx", "/usr/bin/env"].iter().map(|w| w.to_string()).chain(cmd.iter().cloned()).collect() } else { cmd.to_vec() };
    (cmd, env)
}

/// The command of the session running now, by its desktop name.
fn current_session() -> Option<String> {
    let now = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    let now: Vec<&str> = now.split(':').filter(|x| !x.is_empty()).collect();
    sessions().into_iter().find(|s| s.desktops.iter().any(|n| now.iter().any(|c| c.eq_ignore_ascii_case(n)))).map(|s| s.exec)
}

/// The full name of who's running this, from the account (else the login).
pub fn full_name() -> String {
    let login = crate::login_name();
    let full = std::fs::read_to_string("/etc/passwd").ok().and_then(|t| t.lines().find(|l| l.split(':').next() == Some(login.as_str())).and_then(|l| l.split(':').nth(4).map(|g| g.split(',').next().unwrap_or("").trim().to_string())));
    full.filter(|f| !f.is_empty()).unwrap_or(login)
}

// ------------------------------------------------------------------ the greeter's side

/// The accounts left off the login screen, one login to a line. Trusted only from root, which
/// writes it (`rivet-greeter configure`): anyone may add a file to the shared folder.
pub const HIDDEN: &str = ".hidden";

pub fn hidden() -> Vec<String> {
    hidden_in(&dir())
}

fn hidden_in(root: &Path) -> Vec<String> {
    // A folder named by RIVET_GREETER_DIR is this account's own, for checks.
    let owner = if root == Path::new(DIR) { 0 } else { unsafe { libc::geteuid() } };
    read_own(&root.join(HIDDEN), owner).map(|t| t.lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect()).unwrap_or_default()
}

/// Leave the desktop this person signs in to unless they pick another at the login screen.
pub fn leave_session(command: &str) -> Result<(), String> {
    let root = dir();
    let login = crate::login_name();
    if !root.is_dir() || login.is_empty() {
        return Ok(());
    }
    let dir = root.join(&login);
    own_folder(&dir)?;
    let tmp = dir.join(".session.new");
    std::fs::write(&tmp, command).and_then(|_| std::fs::rename(&tmp, dir.join("session"))).map_err(|e| format!("Couldn't write session ({e})"))
}

/// The accounts the login screen can list, hidden or not: each one's login and name.
pub fn accounts() -> Vec<(String, String)> {
    accounts_in(&std::fs::read_to_string("/etc/passwd").unwrap_or_default())
}

pub fn accounts_in(passwd: &str) -> Vec<(String, String)> {
    passwd
        .lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split(':').collect();
            let (login, uid, gecos, shell) = (*f.first()?, f.get(2)?.parse::<u32>().ok()?, *f.get(4)?, *f.get(6)?);
            let listed = (1000..60000).contains(&uid) && !shell.ends_with("nologin") && !shell.ends_with("false");
            let name = gecos.split(',').next().map(str::trim).filter(|g| !g.is_empty()).unwrap_or(login);
            listed.then(|| (login.to_string(), name.to_string()))
        })
        .collect()
}

/// The command of the session running now, when it's one of the installed ones.
pub fn session_now() -> Option<String> {
    current_session()
}

/// The people who can sign in (accounts with a home and a real shell), the one who changed
/// their wallpaper last first. Anyone who hasn't left a wallpaper gets Rivet's own, when it's
/// installed.
pub fn people() -> Vec<Person> {
    people_in(&std::fs::read_to_string("/etc/passwd").unwrap_or_default(), &dir(), crate::default_wallpaper(), &sessions())
}

fn people_in(passwd: &str, root: &Path, default_wallpaper: Option<PathBuf>, sessions: &[Session]) -> Vec<Person> {
    let hidden = hidden_in(root);
    let mut out: Vec<(Person, Option<SystemTime>)> = passwd
        .lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split(':').collect();
            let (login, uid, gecos, shell) = (*f.first()?, f.get(2)?.parse::<u32>().ok()?, *f.get(4)?, *f.get(6)?);
            if !(1000..60000).contains(&uid) || shell.ends_with("nologin") || shell.ends_with("false") {
                return None;
            }
            let dir = root.join(login);
            // Only a folder its owner made counts: anyone could make one under another's name.
            let own = std::fs::symlink_metadata(&dir).is_ok_and(|m| m.is_dir() && m.uid() == uid);
            let file = |n: &str| Some(dir.join(n)).filter(|p| own && open_own(p, uid, PICTURE_MAX).is_some());
            let read = |n: &str| own.then(|| dir.join(n)).and_then(|p| read_own(&p, uid)).unwrap_or_default();
            let wallpaper = file("wallpaper.png");
            let changed = wallpaper.as_ref().and_then(|p| std::fs::metadata(p).ok()?.modified().ok());
            let wallpaper = wallpaper.or_else(|| default_wallpaper.clone());
            let name = Some(crate::look::one_line(&read("name"))).filter(|n| !n.is_empty()).unwrap_or_else(|| gecos.split(',').next().filter(|g| !g.trim().is_empty()).unwrap_or(login).trim().to_string());
            // The desktop they chose at the login screen, or the one their session left, whichever is newer.
            let left = own.then(|| dir.join("session")).and_then(|p| Some((std::fs::symlink_metadata(&p).ok()?.modified().ok(), read_own(&p, uid)?)));
            let saved = [left, chosen(root, login)].into_iter().flatten().filter(|(_, s)| !s.trim().is_empty()).max_by_key(|(t, _)| *t).map(|(_, s)| s.trim().to_string());
            let session = offered(saved, sessions, met_rivetsoft(root, login)).unwrap_or_default();
            let faces = file("face.png").into_iter().chain([crate::accounts_face(login)]).collect();
            Some((Person { login: login.to_string(), name, look: Look::from_text(&read("look")), wallpaper, faces, session: command(&session) }, changed))
        })
        .collect();
    // Never everyone: with nobody listed, nobody could sign in.
    if out.iter().any(|(p, _)| !hidden.contains(&p.login)) {
        out.retain(|(p, _)| !hidden.contains(&p.login));
    }
    out.sort_by_key(|(_, changed)| std::cmp::Reverse(*changed));
    out.into_iter().map(|(p, _)| p).collect()
}

/// The greeter's own folder in the shared one, for the desktop each person chose there. It's
/// trusted only when the greeter's account made it, and so is each file in it.
pub const CHOSEN: &str = ".chosen";

fn greeter_owns(p: &Path) -> bool {
    std::fs::symlink_metadata(p).is_ok_and(|m| !m.is_symlink() && m.uid() == unsafe { libc::geteuid() })
}

/// Keep the desktop `login` chose at the login screen, for the next time.
pub fn remember(login: &str, cmd: &[String]) {
    if login.is_empty() || login.contains('/') || login.starts_with('.') {
        return;
    }
    let dir = dir().join(CHOSEN);
    if !dir.exists() && std::fs::create_dir(&dir).is_ok() {
        let _ = std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755));
    }
    if !greeter_owns(&dir) {
        return;
    }
    let tmp = dir.join(format!(".{login}.new"));
    if std::fs::write(&tmp, cmd.join(" ")).is_ok() {
        let _ = std::fs::rename(&tmp, dir.join(login));
    }
    if sessions().iter().any(Session::is_rivetsoft) {
        let _ = std::fs::write(dir.join(format!("{MET_RIVETSOFT}{login}")), "");
    }
}

/// Whether the greeter has offered `login` the Rivetsoft desktop at a sign-in already.
fn met_rivetsoft(root: &Path, login: &str) -> bool {
    let dir = root.join(CHOSEN);
    greeter_owns(&dir) && greeter_owns(&dir.join(format!("{MET_RIVETSOFT}{login}")))
}

/// The desktop `login` chose at the login screen, and when.
fn chosen(root: &Path, login: &str) -> Option<(Option<SystemTime>, String)> {
    let dir = root.join(CHOSEN);
    let f = dir.join(login);
    if !greeter_owns(&dir) || !greeter_owns(&f) {
        return None;
    }
    Some((std::fs::symlink_metadata(&f).ok()?.modified().ok(), read_own(&f, unsafe { libc::geteuid() })?))
}

/// The session offered when nobody has chosen one: the Rivetsoft desktop's, else Softcore's,
/// else the first.
pub fn default_session(sessions: &[Session]) -> Option<&Session> {
    sessions.iter().find(|s| s.is_rivetsoft()).or_else(|| sessions.iter().find(|s| s.is_softcore())).or_else(|| sessions.first())
}

impl Session {
    /// The Rivetsoft desktop (rivetsoft.desktop): Softcore as Rivetsoft.
    pub fn is_rivetsoft(&self) -> bool {
        self.desktops.iter().any(|d| d.eq_ignore_ascii_case("rivetsoft"))
    }

    /// Softcore on its own (softcore.desktop).
    fn is_softcore(&self) -> bool {
        !self.is_rivetsoft() && self.desktops.iter().any(|d| d.eq_ignore_ascii_case("softcore"))
    }
}

/// Marks, in the greeter's own folder, the people it has offered the Rivetsoft desktop: from
/// then on, a choice of Softcore on its own is theirs to keep.
const MET_RIVETSOFT: &str = ".rivetsoft.";

/// The desktop to offer someone who left or chose `saved`. Softcore on its own, from before
/// the Rivetsoft session was installed, turns into Rivetsoft once (`met` says it has); a
/// session that isn't installed any more turns into the default. With no sessions known,
/// what they had stays.
fn offered(saved: Option<String>, sessions: &[Session], met: bool) -> Option<String> {
    let fallback = || default_session(sessions).map(|s| s.exec.clone());
    let Some(saved) = saved.filter(|s| !s.trim().is_empty()) else { return fallback() };
    if sessions.is_empty() {
        return Some(saved);
    }
    let Some(s) = sessions.iter().find(|s| s.command() == command(&saved)) else { return fallback() };
    match sessions.iter().find(|d| d.is_rivetsoft()) {
        Some(desktop) if s.is_softcore() && !met => Some(desktop.exec.clone()),
        _ => Some(saved),
    }
}

/// A .desktop Exec line as a command: its field codes (%f, %U…) left out.
fn command(exec: &str) -> Vec<String> {
    exec.split_whitespace().filter(|w| !(w.len() == 2 && w.starts_with('%'))).map(String::from).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn me() -> (String, u32) {
        (crate::login_name(), unsafe { libc::getuid() })
    }

    /// The session leaves this person's wallpaper and look, and the greeter finds them. Skipped
    /// as root (CI may run as root, and root has no account the greeter lists).
    #[test]
    fn publish_then_find() {
        let (login, uid) = me();
        if uid == 0 {
            return;
        }
        let dir = std::env::temp_dir().join(format!("rivet-greeter-dir-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let wall = crate::demo_wallpaper(&dir).unwrap();
        // SAFETY: no other test reads this variable.
        unsafe { std::env::set_var("RIVET_GREETER_DIR", &dir) };
        let look = Look { accent: [200, 40, 120], secondary: Some([0, 132, 184]), clock_format: "%H.%M".into(), ..Look::default() };
        publish(&look, "Sam Rivers", Some(&wall)).unwrap();
        let passwd = format!("{login}:x:{uid}:{uid}:Someone Else:/home/{login}:/bin/bash\nnobody:x:65534:65534::/:/sbin/nologin\n");
        let people = people_in(&passwd, &dir, None, &[]);
        assert_eq!(people.len(), 1);
        let p = &people[0];
        assert_eq!(p.wallpaper.as_deref(), Some(dir.join(&login).join("wallpaper.png").as_path()));
        assert_eq!((p.name.as_str(), p.look.accent, p.look.secondary, p.look.clock_format.as_str()), ("Sam Rivers", [200, 40, 120], Some([0, 132, 184]), "%H.%M"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A folder under someone's name that someone else owns is not trusted: their account is
    /// listed with nothing from it.
    #[test]
    fn a_folder_someone_else_owns_is_ignored() {
        let (_, uid) = me();
        let dir = std::env::temp_dir().join(format!("rivet-greeter-other-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("sam")).unwrap();
        std::fs::write(dir.join("sam/name"), "Not Sam").unwrap();
        std::fs::write(dir.join("sam/look"), "accent=#ff0000\n").unwrap();
        // The folder is this account's, so for an account with any other uid it isn't trusted.
        let other = if uid == 1000 { 1001 } else { 1000 };
        let people = people_in(&format!("sam:x:{other}:{other}:Sam Rivers,,,:/home/sam:/bin/zsh\n"), &dir, None, &[]);
        assert_eq!(people.len(), 1);
        assert_eq!((people[0].name.as_str(), people[0].look.accent, people[0].wallpaper.is_none()), ("Sam Rivers", Look::default().accent, true));
        // With Rivet's wallpaper installed, someone who left none is shown on it.
        let people = people_in(&format!("sam:x:{other}:{other}:Sam Rivers,,,:/home/sam:/bin/zsh\n"), &dir, Some(PathBuf::from("/rivet/dusk.png")), &[]);
        assert_eq!(people[0].wallpaper.as_deref(), Some(Path::new("/rivet/dusk.png")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A link someone else left under this person's name isn't written through: nothing
    /// lands where it points, and that folder keeps its permissions.
    #[test]
    fn a_link_under_my_name_is_not_written_through() {
        let dir = std::env::temp_dir().join(format!("rivet-greeter-link-{}", std::process::id()));
        let aside = dir.join("private");
        std::fs::create_dir_all(&aside).unwrap();
        std::fs::set_permissions(&aside, std::fs::Permissions::from_mode(0o700)).unwrap();
        std::os::unix::fs::symlink(&aside, dir.join("me")).unwrap();
        assert!(own_folder(&dir.join("me")).is_err());
        assert_eq!(std::fs::metadata(&aside).unwrap().permissions().mode() & 0o777, 0o700);
        assert!(own_folder(&dir.join("fresh")).is_ok() && dir.join("fresh").is_dir());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// What a person leaves is read only when it's an ordinary file of a sensible size: a
    /// link to something else, a pipe (which would never answer) and a huge file are skipped.
    #[test]
    fn links_pipes_and_huge_files_are_not_read() {
        let (login, uid) = me();
        if uid == 0 {
            return;
        }
        let dir = std::env::temp_dir().join(format!("rivet-greeter-odd-{}", std::process::id()));
        let mine = dir.join(&login);
        std::fs::create_dir_all(&mine).unwrap();
        std::fs::write(dir.join("elsewhere"), "Linked Name").unwrap();
        std::os::unix::fs::symlink(dir.join("elsewhere"), mine.join("name")).unwrap();
        let pipe = std::ffi::CString::new(mine.join("look").to_str().unwrap()).unwrap();
        assert_eq!(unsafe { libc::mkfifo(pipe.as_ptr(), 0o644) }, 0);
        std::fs::File::create(mine.join("session")).unwrap().set_len(TEXT_MAX + 1).unwrap();
        std::fs::File::create(mine.join("wallpaper.png")).unwrap().set_len(PICTURE_MAX + 1).unwrap();
        let people = people_in(&format!("{login}:x:{uid}:{uid}:Sam Rivers:/home/{login}:/bin/bash\n"), &dir, None, &[]);
        let p = &people[0];
        assert_eq!((p.name.as_str(), &p.look, p.wallpaper.is_none()), ("Sam Rivers", &Look::default(), true));
        assert!(!p.session.iter().any(|w| w.contains('\0')));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_session_whose_try_exec_is_missing_is_left_out() {
        let uwsm = "[Desktop Entry]\nName=Hyprland (uwsm-managed)\nExec=uwsm start -e -D Hyprland hyprland.desktop\nTryExec=/nonexistent/uwsm\nDesktopNames=Hyprland\n";
        assert_eq!(session_entry(uwsm, false), None);
        let plain = "[Desktop Entry]\nName=Hyprland\nExec=/usr/bin/start-hyprland\nTryExec=sh\nDesktopNames=Hyprland\n";
        assert_eq!(session_entry(plain, false), Some(Session { name: "Hyprland".into(), desktops: vec!["Hyprland".into()], exec: "/usr/bin/start-hyprland".into(), x11: false }));
        assert_eq!(session_entry("[Desktop Entry]\nName=Old\nExec=old\nHidden=true\n", false), None);
    }

    /// The desktop chosen at the login screen and the one the session left: the newer wins.
    #[test]
    fn the_newer_of_the_chosen_and_the_left_desktop_wins() {
        let (login, uid) = me();
        if uid == 0 {
            return;
        }
        let dir = std::env::temp_dir().join(format!("rivet-greeter-chosen-{}", std::process::id()));
        std::fs::create_dir_all(dir.join(&login)).unwrap();
        std::fs::create_dir_all(dir.join(CHOSEN)).unwrap();
        let (left, chose) = (dir.join(&login).join("session"), dir.join(CHOSEN).join(&login));
        std::fs::write(&left, "left-desktop --x").unwrap();
        std::fs::write(&chose, "chosen-desktop").unwrap();
        let at = |p: &Path, secs: u64| std::fs::File::options().write(true).open(p).unwrap().set_modified(SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(secs)).unwrap();
        let passwd = format!("{login}:x:{uid}:{uid}:Sam:/home/{login}:/bin/bash\n");
        at(&left, 1_000);
        at(&chose, 2_000);
        assert_eq!(people_in(&passwd, &dir, None, &[])[0].session, ["chosen-desktop"]);
        at(&left, 3_000);
        assert_eq!(people_in(&passwd, &dir, None, &[])[0].session, ["left-desktop", "--x"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn hidden_accounts_are_left_off_but_never_all_of_them() {
        let dir = std::env::temp_dir().join(format!("rivet-greeter-hidden-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let passwd = "sam:x:1000:1000:Sam:/home/sam:/bin/bash\nkim:x:1001:1001:Kim:/home/kim:/bin/bash\n";
        let names = |dir: &Path| people_in(passwd, dir, None, &[]).into_iter().map(|p| p.login).collect::<Vec<_>>();
        std::fs::write(dir.join(HIDDEN), "kim\n").unwrap();
        assert_eq!(names(&dir), ["sam"]);
        std::fs::write(dir.join(HIDDEN), "kim\nsam\n").unwrap();
        assert_eq!(names(&dir).len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_unknown_session_is_still_a_wayland_one() {
        assert_eq!(launch(&["no-such-session".into()]), (vec!["no-such-session".to_string()], vec!["XDG_SESSION_TYPE=wayland".to_string()]));
    }

    fn session(name: &str, desktops: &[&str], exec: &str) -> Session {
        Session { name: name.into(), desktops: desktops.iter().map(|d| d.to_string()).collect(), exec: exec.into(), x11: false }
    }

    /// With nothing chosen, the login screen offers the Rivetsoft desktop, else Softcore on its
    /// own, else the first, whatever order their files are in.
    #[test]
    fn the_default_is_the_rivetsoft_desktop() {
        let (gnome, softcore, rivetsoft) = (session("GNOME", &["GNOME"], "gnome-session"), session("Softcore", &["softcore"], "/usr/bin/softcore-session"), session("Rivetsoft", &["Rivetsoft", "softcore"], "/usr/bin/rivetsoft-session"));
        assert_eq!(default_session(&[gnome.clone(), softcore.clone(), rivetsoft.clone()]), Some(&rivetsoft));
        assert_eq!(default_session(&[gnome.clone(), softcore.clone()]), Some(&softcore));
        assert_eq!(default_session(std::slice::from_ref(&gnome)), Some(&gnome));
        assert_eq!(default_session(&[]), None);
        assert!(rivetsoft.is_rivetsoft() && !rivetsoft.is_softcore() && softcore.is_softcore() && !gnome.is_softcore());
    }

    /// Someone whose desktop was Softcore before the Rivetsoft session came is offered
    /// Rivetsoft, once: after a sign-in that offered it, Softcore stays theirs if they pick it.
    #[test]
    fn softcore_turns_into_rivetsoft_once() {
        let (gnome, softcore, rivetsoft) = (session("GNOME", &["GNOME"], "gnome-session"), session("Softcore", &["softcore"], "/usr/bin/softcore-session"), session("Rivetsoft", &["Rivetsoft", "softcore"], "/usr/bin/rivetsoft-session"));
        let both = [gnome.clone(), softcore.clone(), rivetsoft.clone()];
        let offer = |saved: Option<&str>, sessions: &[Session], met: bool| offered(saved.map(String::from), sessions, met);
        assert_eq!(offer(Some("/usr/bin/softcore-session"), &both, false).as_deref(), Some("/usr/bin/rivetsoft-session"));
        assert_eq!(offer(Some("/usr/bin/softcore-session"), &both, true).as_deref(), Some("/usr/bin/softcore-session"));
        // Another desktop chosen stays chosen.
        assert_eq!(offer(Some("gnome-session"), &both, false).as_deref(), Some("gnome-session"));
        // Without the Rivetsoft session, Softcore stays.
        assert_eq!(offer(Some("/usr/bin/softcore-session"), &[gnome.clone(), softcore.clone()], false).as_deref(), Some("/usr/bin/softcore-session"));
        // Softcore's entry gone with the update (rivet-desktop): the default, Rivetsoft.
        assert_eq!(offer(Some("/usr/bin/softcore-session"), &[gnome.clone(), rivetsoft.clone()], true).as_deref(), Some("/usr/bin/rivetsoft-session"));
        // Nothing chosen yet: the default.
        assert_eq!(offer(None, &both, false).as_deref(), Some("/usr/bin/rivetsoft-session"));
        // No sessions known: what they had.
        assert_eq!(offer(Some("left-desktop --x"), &[], false).as_deref(), Some("left-desktop --x"));
    }

    /// Signing in at the login screen marks that it offered Rivetsoft, in the greeter's own
    /// folder only.
    #[test]
    fn the_mark_is_the_greeters_own() {
        let dir = std::env::temp_dir().join(format!("rivet-greeter-met-{}", std::process::id()));
        std::fs::create_dir_all(dir.join(CHOSEN)).unwrap();
        assert!(!met_rivetsoft(&dir, "sam"));
        std::fs::write(dir.join(CHOSEN).join(".rivetsoft.sam"), "").unwrap();
        assert!(met_rivetsoft(&dir, "sam") && !met_rivetsoft(&dir, "kim"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn exec_lines_lose_field_codes() {
        assert_eq!(command("Hyprland %U --x"), ["Hyprland", "--x"]);
    }
}
