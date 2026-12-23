//! Sidebar places: home and XDG user folders, bookmarks, mounted drives, recent files.

use std::path::{Path, PathBuf};

pub fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"))
}

/// True when this process is the Flatpak sandbox. Flatpak redirects
/// `XDG_CONFIG_HOME` and `XDG_DATA_HOME` into `~/.var/app/<id>/`, which would
/// hide the desktop's Trash, bookmarks, icon theme and color files.
/// `/.flatpak-info` exists only inside a sandbox; `FLATPAK_ID` can be passed on to a program a
/// Flatpak app starts outside it.
pub fn in_flatpak() -> bool {
    static IN: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *IN.get_or_init(|| Path::new("/.flatpak-info").is_file())
}

/// `~/.config` or `~/.local/share`, ignoring Flatpak's per-app XDG overrides.
pub fn xdg_base(home: &Path, from_env: Option<&Path>, flatpak: bool, relative: &str) -> PathBuf {
    if flatpak {
        home.join(relative)
    } else if let Some(p) = from_env {
        p.to_path_buf()
    } else {
        home.join(relative)
    }
}

pub fn config_home() -> PathBuf {
    let env = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from);
    xdg_base(&home(), env.as_deref(), in_flatpak(), ".config")
}

/// Where caches go: the shared thumbnail cache lives in `thumbnails/` under it.
pub fn cache_home() -> PathBuf {
    let env = std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from);
    xdg_base(&home(), env.as_deref(), in_flatpak(), ".cache")
}

pub fn state_home() -> PathBuf {
    let env = std::env::var_os("XDG_STATE_HOME").map(PathBuf::from);
    xdg_base(&home(), env.as_deref(), in_flatpak(), ".local/state")
}

pub fn data_home() -> PathBuf {
    let env = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from);
    xdg_base(&home(), env.as_deref(), in_flatpak(), ".local/share")
}

/// Host data directories Flatpak mounts under `/run/host` (icon themes, mime).
pub fn host_data_dirs() -> Vec<PathBuf> {
    if !in_flatpak() {
        return Vec::new();
    }
    ["/run/host/usr/local/share", "/run/host/usr/share", "/run/host/share"]
        .into_iter()
        .map(PathBuf::from)
        .filter(|p| p.is_dir())
        .collect()
}

#[derive(Clone, Debug)]
pub struct UserDirs {
    pub desktop: Option<PathBuf>,
    pub documents: Option<PathBuf>,
    pub download: Option<PathBuf>,
    pub music: Option<PathBuf>,
    pub pictures: Option<PathBuf>,
    pub videos: Option<PathBuf>,
    pub templates: Option<PathBuf>,
    pub public: Option<PathBuf>,
}

pub fn user_dirs() -> UserDirs {
    let h = home();
    let text = std::fs::read_to_string(config_home().join("user-dirs.dirs")).unwrap_or_default();
    let get = |key: &str, default: &str| -> Option<PathBuf> {
        let mut val: Option<PathBuf> = None;
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix(&format!("XDG_{key}_DIR=")) {
                let v = rest.trim().trim_matches('"').replace("$HOME", &h.to_string_lossy());
                let p = PathBuf::from(v);
                if p != h {
                    val = Some(p);
                }
            }
        }
        let p = val.unwrap_or_else(|| h.join(default));
        if p.is_dir() { Some(p) } else { None }
    };
    UserDirs {
        desktop: get("DESKTOP", "Desktop"),
        documents: get("DOCUMENTS", "Documents"),
        download: get("DOWNLOAD", "Downloads"),
        music: get("MUSIC", "Music"),
        pictures: get("PICTURES", "Pictures"),
        videos: get("VIDEOS", "Videos"),
        templates: get("TEMPLATES", "Templates"),
        public: get("PUBLICSHARE", "Public"),
    }
}

/// Icon name for a well-known folder (used both in the sidebar and in the file view).
pub fn special_folder_icon(path: &Path, dirs: &UserDirs) -> Option<&'static str> {
    if path == home() {
        return Some("user-home");
    }
    if path == Path::new("/") {
        return Some("drive-harddisk");
    }
    let pairs: [(&Option<PathBuf>, &'static str); 8] = [
        (&dirs.desktop, "user-desktop"),
        (&dirs.documents, "folder-documents"),
        (&dirs.download, "folder-download"),
        (&dirs.music, "folder-music"),
        (&dirs.pictures, "folder-pictures"),
        (&dirs.videos, "folder-videos"),
        (&dirs.templates, "folder-templates"),
        (&dirs.public, "folder-publicshare"),
    ];
    for (p, icon) in pairs {
        if p.as_deref() == Some(path) {
            return Some(icon);
        }
    }
    None
}

#[derive(Clone, Debug)]
pub struct Bookmark {
    pub path: PathBuf,
    pub label: String,
}

fn bookmarks_file() -> PathBuf {
    config_home().join("gtk-3.0/bookmarks")
}

pub fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len()
            && let Some(v) = std::str::from_utf8(&bytes[i + 1..i + 3]).ok().and_then(|x| u8::from_str_radix(x, 16).ok()) {
                out.push(v);
                i += 3;
                continue;
            }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

pub fn percent_encode_path(p: &Path) -> String {
    let mut out = String::new();
    for b in p.to_string_lossy().as_bytes() {
        let c = *b as char;
        if c.is_ascii_alphanumeric() || "/-_.~".contains(c) {
            out.push(c);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

/// Bookmarks shared with other Linux file managers (the standard bookmarks file).
pub fn load_bookmarks() -> Vec<Bookmark> {
    read_bookmarks(&std::fs::read_to_string(bookmarks_file()).unwrap_or_default()).into_iter().filter_map(|(_, b)| b).collect()
}

/// Each line of a bookmarks file as written, with the folder it names when it's a `file://` one.
fn read_bookmarks(text: &str) -> Vec<(String, Option<Bookmark>)> {
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|raw| {
            let line = raw.trim();
            let (uri, label) = match line.split_once(' ') {
                Some((u, l)) => (u, Some(l.to_string())),
                None => (line, None),
            };
            let place = uri.strip_prefix("file://").map(|p| {
                let path = PathBuf::from(percent_decode(p));
                let label = label.unwrap_or_else(|| path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "/".into()));
                Bookmark { path, label }
            });
            (raw.to_string(), place)
        })
        .collect()
}

fn bookmark_line(b: &Bookmark) -> String {
    let default = b.path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let mut s = format!("file://{}", percent_encode_path(&b.path));
    if b.label != default {
        s.push(' ');
        s.push_str(&b.label);
    }
    s
}

/// Change the bookmarks file as it is now on disk, not as it was read earlier: other file
/// managers write it too, and lines this one doesn't show (sftp://, smb://) stay as they are.
fn edit_bookmarks(file: &Path, edit: impl FnOnce(&mut Vec<(String, Option<Bookmark>)>)) -> std::io::Result<()> {
    let file = std::fs::canonicalize(file).unwrap_or_else(|_| file.to_path_buf());
    let text = match std::fs::read_to_string(&file) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    let mut lines = read_bookmarks(&text);
    edit(&mut lines);
    let mut out = String::new();
    for (line, _) in &lines {
        out.push_str(line);
        out.push('\n');
    }
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = file.with_file_name(format!(".bookmarks.rivet-{}", std::process::id()));
    std::fs::write(&tmp, out)?;
    std::fs::rename(&tmp, &file).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}

fn add_bookmark_in(file: &Path, path: &Path) -> std::io::Result<()> {
    edit_bookmarks(file, |lines| {
        if !lines.iter().any(|(_, b)| b.as_ref().is_some_and(|b| b.path == path)) {
            let label = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            lines.push((bookmark_line(&Bookmark { path: path.to_path_buf(), label }), None));
        }
    })
}

fn remove_bookmark_in(file: &Path, path: &Path) -> std::io::Result<()> {
    edit_bookmarks(file, |lines| lines.retain(|(_, b)| !b.as_ref().is_some_and(|b| b.path == path)))
}

fn rename_bookmark_in(file: &Path, path: &Path, label: &str) -> std::io::Result<()> {
    edit_bookmarks(file, |lines| {
        for (line, b) in lines.iter_mut() {
            if let Some(b) = b.as_mut().filter(|b| b.path == path) {
                b.label = label.to_string();
                *line = bookmark_line(b);
            }
        }
    })
}

/// Bookmark a folder, keeping everything else in the bookmarks file.
pub fn add_bookmark(path: &Path) -> std::io::Result<()> {
    add_bookmark_in(&bookmarks_file(), path)
}

/// Take a folder's bookmark out, keeping everything else in the bookmarks file.
pub fn remove_bookmark(path: &Path) -> std::io::Result<()> {
    remove_bookmark_in(&bookmarks_file(), path)
}

/// Give a folder's bookmark a new name, keeping everything else in the bookmarks file.
pub fn rename_bookmark(path: &Path, label: &str) -> std::io::Result<()> {
    rename_bookmark_in(&bookmarks_file(), path, label)
}

#[derive(Clone, Debug)]
pub struct Mount {
    pub path: PathBuf,
    pub label: String,
    pub device: String,
    pub removable: bool,
    pub network: bool,
}

#[cfg(not(target_os = "freebsd"))]
fn unescape_mount(s: &str) -> String {
    // /proc/mounts escapes space as \040 etc.
    let mut out: Vec<u8> = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' && i + 3 < b.len()
            && let Some(v) = std::str::from_utf8(&b[i + 1..i + 4]).ok().and_then(|x| u8::from_str_radix(x, 8).ok()) {
                out.push(v);
                i += 4;
                continue;
            }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

/// Every mounted file system: its device, where it's mounted and its type.
#[cfg(not(target_os = "freebsd"))]
fn mount_table() -> Vec<(String, String, String)> {
    let text = std::fs::read_to_string("/proc/self/mounts").unwrap_or_default();
    text.lines()
        .filter_map(|line| {
            let parts: Vec<&str> = line.split_whitespace().collect();
            (parts.len() >= 3).then(|| (parts[0].to_string(), unescape_mount(parts[1]), parts[2].to_string()))
        })
        .collect()
}

/// Every mounted file system, from getmntinfo: FreeBSD has no /proc/self/mounts.
#[cfg(target_os = "freebsd")]
fn mount_table() -> Vec<(String, String, String)> {
    let text = |s: &[libc::c_char]| unsafe { std::ffi::CStr::from_ptr(s.as_ptr()) }.to_string_lossy().into_owned();
    let mut list: *mut libc::statfs = std::ptr::null_mut();
    let n = unsafe { libc::getmntinfo(&mut list, libc::MNT_NOWAIT) };
    if n <= 0 || list.is_null() {
        return Vec::new();
    }
    unsafe { std::slice::from_raw_parts(list, n as usize) }.iter().map(|f| (text(&f.f_mntfromname), text(&f.f_mntonname), text(&f.f_fstypename))).collect()
}

/// User-visible mounted drives (USB sticks, other partitions, network shares).
pub fn mounts() -> Vec<Mount> {
    visible_mounts(mount_table(), &home())
}

fn visible_mounts(table: Vec<(String, String, String)>, home: &Path) -> Vec<Mount> {
    let mut v: Vec<Mount> = Vec::new();
    for (device, mp, fstype) in table {
        let (device, fstype) = (device.as_str(), fstype.as_str());
        let network = fstype.starts_with("nfs") || ["cifs", "smb3", "smbfs", "fuse.rclone", "fusefs.rclone"].contains(&fstype) || fstype.starts_with("fuse.sshfs") || fstype.starts_with("fusefs.sshfs");
        let user_visible = network
            || mp.starts_with("/media/")
            || mp.starts_with("/run/media/")
            || mp.starts_with("/mnt/")
            || (device.starts_with("/dev/") && (mp == "/home" || mp.starts_with("/data")));
        // Skip the partition holding the home folder; it is already reachable as Home.
        if !user_visible || mp.starts_with("/run/media/") && mp.matches('/').count() < 4 || home.starts_with(&mp) {
            continue;
        }
        if ["tmpfs", "proc", "sysfs", "devtmpfs", "overlay", "squashfs", "autofs", "devfs", "fdescfs", "procfs", "linprocfs", "linsysfs", "nullfs"].contains(&fstype) {
            continue;
        }
        let path = PathBuf::from(&mp);
        if v.iter().any(|m| m.path == path) {
            continue;
        }
        let label = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or(mp.clone());
        let removable = mp.starts_with("/media/") || mp.starts_with("/run/media/");
        v.push(Mount { path, label, device: device.to_string(), removable, network });
    }
    v
}

/// Network locations: mounted network shares plus anything the desktop's
/// virtual filesystem service has mounted under /run/user/<uid>/gvfs.
pub fn network_places() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = mounts().into_iter().filter(|m| m.network).map(|m| m.path).collect();
    let uid = unsafe { libc::getuid() };
    if let Ok(rd) = std::fs::read_dir(format!("/run/user/{uid}/gvfs")) {
        for e in rd.flatten() {
            v.push(e.path());
        }
    }
    v
}

/// (total bytes, free bytes) of the filesystem holding `path`.
pub fn disk_space(path: &Path) -> Option<(u64, u64)> {
    use std::collections::HashMap;
    use std::sync::Mutex;
    use std::time::{Duration, Instant};
    type Readings = HashMap<PathBuf, (Instant, Option<(u64, u64)>)>;
    static CACHE: Mutex<Option<Readings>> = Mutex::new(None);
    let mut guard = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    let cache = guard.get_or_insert_with(HashMap::new);
    if let Some((t, v)) = cache.get(path)
        && t.elapsed() < Duration::from_secs(5) {
            return *v;
        }
    let v = disk_space_now(path);
    cache.insert(path.to_path_buf(), (Instant::now(), v));
    v
}

/// Total and free bytes, read now.
fn disk_space_now(path: &Path) -> Option<(u64, u64)> {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    let c = CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut st: libc::statvfs = unsafe { std::mem::zeroed() };
    let r = unsafe { libc::statvfs(c.as_ptr(), &mut st) };
    if r != 0 {
        return None;
    }
    let bs = st.f_frsize as u64;
    Some((st.f_blocks as u64 * bs, st.f_bavail as u64 * bs))
}

/// Recently used files from the standard desktop history file.
pub fn recent_files() -> Vec<PathBuf> {
    let text = std::fs::read_to_string(data_home().join("recently-used.xbel")).unwrap_or_default();
    let mut items: Vec<(String, PathBuf)> = Vec::new();
    for chunk in text.split("<bookmark ").skip(1) {
        let Some(h) = chunk.find("href=\"") else { continue };
        let rest = &chunk[h + 6..];
        let Some(end) = rest.find('"') else { continue };
        let href = &rest[..end];
        let Some(p) = href.strip_prefix("file://") else { continue };
        let path = PathBuf::from(percent_decode(&p.replace("&amp;", "&")));
        let modified = chunk
            .find("modified=\"")
            .map(|i| chunk[i + 10..].split('"').next().unwrap_or("").to_string())
            .unwrap_or_default();
        if path.exists() && !items.iter().any(|(_, x)| *x == path) {
            items.push((modified, path));
        }
    }
    items.sort_by(|a, b| b.0.cmp(&a.0));
    items.into_iter().map(|i| i.1).take(200).collect()
}

/// A neutral sample folder for screenshots and checks, so they never show the
/// person's own files. Lives in the temp folder and is removed on exit.
pub fn make_demo_dir() -> Option<PathBuf> {
    let root = std::env::temp_dir().join(format!("rivet-demo-{}", std::process::id())).join("Home");
    for d in ["Desktop", "Documents", "Downloads", "Music", "Pictures", "Public", "Templates", "Videos"] {
        std::fs::create_dir_all(root.join(d)).ok()?;
    }
    for f in ["notes.txt", "wallpaper.png"] {
        std::fs::write(root.join(f), b"").ok()?;
    }
    Some(root)
}

/// Remove a folder made by `make_demo_dir` (only ever inside the temp folder).
pub fn remove_demo_dir(home: &Path) {
    if let Some(top) = home.parent() {
        let is_demo = top.starts_with(std::env::temp_dir()) && top.file_name().is_some_and(|n| n.to_string_lossy().starts_with("rivet-demo-"));
        if is_demo {
            let _ = std::fs::remove_dir_all(top);
        }
    }
}

/// A file's name as its stem and its extension (`.tar.gz` and the like as one), for making
/// a free name beside it: `photo.2.jpg`. A folder, or a name like `.bashrc`, is all stem.
pub fn split_name(name: &str, is_dir: bool) -> (String, String) {
    if is_dir || name.starts_with('.') && name.matches('.').count() == 1 {
        return (name.to_string(), String::new());
    }
    let lower = name.to_lowercase();
    for double in [".tar.gz", ".tar.bz2", ".tar.xz", ".tar.zst"] {
        if lower.ends_with(double) && name.len() > double.len() {
            let i = name.len() - double.len();
            return (name[..i].to_string(), name[i..].to_string());
        }
    }
    match name.rfind('.') {
        Some(i) if i > 0 => (name[..i].to_string(), name[i..].to_string()),
        _ => (name.to_string(), String::new()),
    }
}

pub fn trash_dir() -> PathBuf {
    data_home().join("Trash")
}

pub fn trash_is_empty() -> bool {
    std::fs::read_dir(trash_dir().join("files")).map(|mut r| r.next().is_none()).unwrap_or(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visible_mounts_on_linux_and_freebsd() {
        let row = |d: &str, m: &str, t: &str| (d.to_string(), m.to_string(), t.to_string());
        let table = vec![
            row("/dev/sda2", "/", "ext4"),
            row("/dev/sdb1", "/run/media/me/STICK", "vfat"),
            row("server:/srv", "/mnt/share", "nfs4"),
            row("zroot/ROOT/default", "/", "zfs"),
            row("zroot/home", "/home", "zfs"),
            row("devfs", "/dev", "devfs"),
            row("/dev/da0s1", "/media/da0s1", "msdosfs"),
            row("//me@nas/films", "/mnt/films", "smbfs"),
            row("me@box:", "/mnt/box", "fusefs.sshfs"),
            row("/usr/home/me/x", "/mnt/x", "nullfs"),
        ];
        let got: Vec<(String, bool, bool)> = visible_mounts(table, Path::new("/home/me")).into_iter().map(|m| (m.path.display().to_string(), m.removable, m.network)).collect();
        let want = [("/run/media/me/STICK", true, false), ("/mnt/share", false, true), ("/media/da0s1", true, false), ("/mnt/films", false, true), ("/mnt/box", false, true)];
        assert_eq!(got, want.map(|(p, r, n)| (p.to_string(), r, n)));
    }

    #[test]
    fn flatpak_keeps_the_real_xdg_directories() {
        let home = Path::new("/home/me");
        let redirected = Path::new("/home/me/.var/app/io.github.rivetsoft.rivet-files/config");
        assert_eq!(xdg_base(home, Some(redirected), true, ".config"), home.join(".config"));
        assert_eq!(xdg_base(home, Some(redirected), false, ".config"), redirected);
        assert_eq!(xdg_base(home, None, false, ".local/share"), home.join(".local/share"));
    }

    #[test]
    fn bookmark_edits_keep_the_rest_of_the_file() {
        let dir = std::env::temp_dir().join(format!("rivet-bookmarks-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("bookmarks");
        std::fs::write(&file, "file:///home/me/Music\nsftp://me@server/srv Server\nfile:///home/me/My%20Docs Docs\nsmb://nas/share\n").unwrap();
        add_bookmark_in(&file, Path::new("/home/me/Work Stuff")).unwrap();
        // Another file manager adds one while this one is open.
        let mut text = std::fs::read_to_string(&file).unwrap();
        text.push_str("trash:///\n");
        std::fs::write(&file, text).unwrap();
        rename_bookmark_in(&file, Path::new("/home/me/My Docs"), "Papers").unwrap();
        remove_bookmark_in(&file, Path::new("/home/me/Music")).unwrap();
        add_bookmark_in(&file, Path::new("/home/me/Work Stuff")).unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "sftp://me@server/srv Server\nfile:///home/me/My%20Docs Papers\nsmb://nas/share\nfile:///home/me/Work%20Stuff\ntrash:///\n");
        let places: Vec<_> = read_bookmarks(&std::fs::read_to_string(&file).unwrap()).into_iter().filter_map(|(_, b)| b).collect();
        assert_eq!(places.iter().map(|b| b.label.as_str()).collect::<Vec<_>>(), ["Papers", "Work Stuff"]);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
