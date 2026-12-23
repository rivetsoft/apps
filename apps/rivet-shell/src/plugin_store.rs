//! Plugins from other people: the list anyone can add theirs to (`shell/registry.json` in
//! rivetsoft/plugins, which the website shows too), and putting one in the person's plugins
//! folder or taking it out again. Everything here downloads or touches the disk, so it's called
//! from a thread or the command line, never from a frame.
//!
//! Every release of a listed plugin is pinned in the list: its version, its archive and the
//! archive's SHA-256, newest first, and the oldest shell it runs on. Each one is reviewed before
//! it's added, and an update is a new release at the top. Beside the list, `revoked.json` names
//! releases that turned out to be harmful: an installed one is turned off and stays off, and none
//! is offered again. Installing never turns a plugin on: that stays the person's choice in Settings.
//!
//! The official plugins are in the list too (their source in rivetsoft/plugins' `shell/plugins`),
//! all but Disk Space, which comes with the shell. A listing can name the app it needs.

use rivet_i18n::t;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};

use crate::plugins::{MOVED, Manifest, Requires, found, user_dir};

/// The list, as published. `RIVET_SHELL_REGISTRY=FILE-or-URL` reads another (checks, and trying
/// a listing before proposing it); its revocations are `revoked.json` beside it.
const REGISTRY: &str = "https://raw.githubusercontent.com/rivetsoft/plugins/main/shell/registry.json";

/// Where an official plugin's source is: a listing whose homepage is its folder here is Rivetsoft's.
const OFFICIAL_HOME: &str = "https://github.com/rivetsoft/plugins/tree/main/shell/plugins/";

/// The biggest download taken: a plugin is a script or a small program.
const MAX_BYTES: &str = "33554432";

/// One release of a listed plugin, as pinned in the list.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Release {
    /// The same text as `version=` in its plugin.conf.
    pub version: String,
    /// A `.tar.gz` with the plugin's folder (or its files) in it, and that archive's checksum.
    pub download: String,
    pub sha256: String,
    /// The oldest shell it runs on (empty: any).
    pub min_version: String,
}

/// One plugin in the list.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Listing {
    /// The folder it's installed as, and what `plugin:ID` names.
    pub id: String,
    pub name: String,
    pub description: String,
    pub author: String,
    /// Where its source is, for anyone who wants to read it first.
    pub homepage: String,
    /// Its releases, newest first.
    pub releases: Vec<Release>,
    /// The app it needs (`"requires": {"program": "rivet-ftp", "name": "Rivet FTP"}`).
    pub requires: Option<Requires>,
    /// One of Rivetsoft's: its homepage is its folder in rivetsoft/plugins.
    pub official: bool,
    /// The release this shell would install (see `choose`): its version, archive and checksum.
    pub version: String,
    pub download: String,
    pub sha256: String,
}

/// A release taken back: an installed copy is turned off and none is offered.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Revocation {
    pub id: String,
    /// The versions taken back (empty: every one).
    pub versions: Vec<String>,
    /// Why, in one sentence.
    pub reason: String,
}

impl Revocation {
    fn covers(&self, id: &str, version: &str) -> bool {
        self.id == id && (self.versions.is_empty() || self.versions.iter().any(|v| v == version))
    }
}

/// An id is a folder name and part of a setting's key: small letters, digits, `-` and `_`.
pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 40 && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_') && id.starts_with(|c: char| c.is_ascii_alphanumeric())
}

/// An address the shell will read: https, or for a list read from a file on this computer, a
/// file there too (`file://`), which is how an author tries a listing before proposing it.
fn address_ok(url: &str, local: bool) -> bool {
    url.starts_with("https://") || (local && url.starts_with("file://"))
}

/// A version as dotted numbers ("0.7.0"), with anything after a `-` or `+` left off. None when
/// it isn't one.
fn numbers(v: &str) -> Option<Vec<u64>> {
    let v = v.split(['-', '+']).next().unwrap_or("");
    v.split('.').map(|p| p.parse::<u64>().ok().filter(|_| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))).collect()
}

/// Is version `a` the same as `b` or older, compared as dotted numbers (missing parts are 0)?
pub fn at_most(a: &str, b: &str) -> bool {
    let (Some(mut a), Some(mut b)) = (numbers(a), numbers(b)) else { return false };
    let n = a.len().max(b.len());
    a.resize(n, 0);
    b.resize(n, 0);
    a <= b
}

/// One release from the list, or None when it isn't one the shell would install.
fn parse_release(r: &serde_json::Value, local: bool) -> Option<Release> {
    let f = |k: &str| r.get(k).and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
    let rel = Release { version: f("version"), download: f("download"), sha256: f("sha256").to_lowercase(), min_version: f("min_version") };
    let sum_ok = rel.sha256.len() == 64 && rel.sha256.chars().all(|c| c.is_ascii_hexdigit());
    let min_ok = rel.min_version.is_empty() || (rel.min_version.chars().all(|c| c.is_ascii_digit() || c == '.') && numbers(&rel.min_version).is_some());
    let download_ok = address_ok(&rel.download, local) && rel.download.ends_with(".tar.gz");
    (!rel.version.is_empty() && rel.version.chars().count() <= 40 && download_ok && sum_ok && min_ok).then_some(rel)
}

/// The list from its JSON, with every release it pins. A listing with an id that isn't a folder
/// name, or no release the shell could install (a listing from before releases were pinned has
/// none), is left out rather than failing the rest; so is a release that isn't usable.
pub fn parse(text: &str, local: bool) -> Result<Vec<Listing>, String> {
    let v: serde_json::Value = serde_json::from_str(text).map_err(|_| t!("plugin-store-the-plugin-list-isnt-readable").to_string())?;
    let rows = v.get("plugins").and_then(|p| p.as_array()).ok_or(t!("plugin-store-the-plugin-list-isnt-readable"))?;
    let mut out: Vec<Listing> = Vec::new();
    for r in rows {
        let f = |k: &str| r.get(k).and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
        let mut releases: Vec<Release> = Vec::new();
        for rel in r.get("releases").and_then(|x| x.as_array()).into_iter().flatten().filter_map(|x| parse_release(x, local)) {
            if !releases.iter().any(|o| o.version == rel.version) {
                releases.push(rel);
            }
        }
        let homepage = Some(f("homepage")).filter(|h| h.starts_with("https://")).unwrap_or_default();
        let requires = r.get("requires").and_then(|q| {
            let g = |k: &str| q.get(k).and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
            Requires::parse(&format!("{}|{}", g("program"), g("name")))
        });
        let official = homepage.strip_prefix(OFFICIAL_HOME).is_some_and(|rest| rest == f("id"));
        let l = Listing { id: f("id"), name: f("name"), description: f("description"), author: f("author"), homepage, releases, requires, official, ..Default::default() };
        if valid_id(&l.id) && !l.name.is_empty() && !l.releases.is_empty() && !out.iter().any(|o| o.id == l.id) {
            out.push(l);
        }
    }
    out.sort_by_key(|l| l.name.to_lowercase());
    Ok(out)
}

/// The release this shell installs from a listing: the newest it runs on (`shell` is its
/// version) that hasn't been taken back.
pub fn choose<'a>(l: &'a Listing, shell: &str, revoked: &[Revocation]) -> Option<&'a Release> {
    l.releases.iter().find(|r| (r.min_version.is_empty() || at_most(&r.min_version, shell)) && !revoked.iter().any(|x| x.covers(&l.id, &r.version)))
}

/// Each listing with the release this shell would install filled in; a listing with none is left out.
pub fn chosen(list: Vec<Listing>, shell: &str, revoked: &[Revocation]) -> Vec<Listing> {
    list.into_iter()
        .filter_map(|l| {
            let r = choose(&l, shell, revoked)?.clone();
            Some(Listing { version: r.version, download: r.download, sha256: r.sha256, ..l })
        })
        .collect()
}

/// The revocations from their JSON. A row without an id or a reason is left out.
pub fn parse_revoked(text: &str) -> Result<Vec<Revocation>, String> {
    let v: serde_json::Value = serde_json::from_str(text).map_err(|_| t!("plugin-store-the-list-of-revoked-plugins-isnt-readable").to_string())?;
    let rows = v.get("revoked").and_then(|p| p.as_array()).ok_or(t!("plugin-store-the-list-of-revoked-plugins-isnt-readable"))?;
    Ok(rows
        .iter()
        .filter_map(|r| {
            let id = r.get("id").and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
            let reason = r.get("reason").and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
            let versions = r.get("versions").and_then(|x| x.as_array()).into_iter().flatten().filter_map(|x| x.as_str()).map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect();
            (valid_id(&id) && !reason.is_empty()).then_some(Revocation { id, versions, reason })
        })
        .collect())
}

/// Where the last revocations read are kept, so a plugin stays off while the computer is offline.
fn revoked_path() -> PathBuf {
    rivet_xdg::places::state_home().join("rivet-shell/revoked.json")
}

/// The revocations last read (none when they never have been).
pub fn revoked() -> Vec<Revocation> {
    std::fs::read_to_string(revoked_path()).ok().and_then(|t| parse_revoked(&t).ok()).unwrap_or_default()
}

fn keep_revoked(list: &[Revocation]) {
    let rows: Vec<serde_json::Value> = list.iter().map(|r| serde_json::json!({ "id": r.id, "versions": r.versions, "reason": r.reason })).collect();
    let text = serde_json::to_string_pretty(&serde_json::json!({ "revoked": rows })).unwrap_or_default();
    let path = revoked_path();
    if std::fs::read_to_string(&path).ok().as_deref() == Some(text.as_str()) {
        return;
    }
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let tmp = path.with_extension("json.new");
    if std::fs::write(&tmp, &text).is_ok() {
        let _ = std::fs::rename(&tmp, &path);
    }
}

/// Why an installed plugin is turned off for good, if it is: only one the person installed, and
/// only the version taken back.
pub fn revoked_why<'a>(m: &Manifest, list: &'a [Revocation]) -> Option<&'a str> {
    if !removable(m) {
        return None;
    }
    list.iter().find(|r| r.covers(&m.id, &m.version)).map(|r| r.reason.as_str())
}

/// Where the list comes from: `RIVET_SHELL_REGISTRY`, else the published one. True when it's a
/// file on this computer.
fn source() -> (String, bool) {
    let from = std::env::var("RIVET_SHELL_REGISTRY").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| REGISTRY.to_string());
    let local = !from.contains("://");
    (from, local)
}

/// Read the revocations beside the list and keep them. None when they can't be read just now
/// (then the ones kept before still count). A list on this computer with no `revoked.json`
/// beside it takes nothing back.
pub fn check_revoked() -> Option<Vec<Revocation>> {
    let (from, local) = source();
    let at = match from.rsplit_once('/') {
        Some((dir, _)) => format!("{dir}/revoked.json"),
        None => "revoked.json".to_string(),
    };
    let text = if local {
        match std::fs::read_to_string(&at) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => r#"{"revoked":[]}"#.to_string(),
            Err(_) => return None,
        }
    } else {
        get(&at)?
    };
    let list = parse_revoked(&text).ok()?;
    keep_revoked(&list);
    Some(list)
}

/// The list, from the network (or the file or address in `RIVET_SHELL_REGISTRY`), each listing
/// with the release this shell would install. The revocations beside it are read too.
pub fn fetch() -> Result<Vec<Listing>, String> {
    let (from, local) = source();
    let text = if local { std::fs::read_to_string(&from).map_err(|e| t!("plugin-store-couldnt-read", file = from.as_str(), e = e.to_string()))? } else { get(&from).ok_or(t!("plugin-store-couldnt-get-the-plugin-list-check-your-connectio"))? };
    let list = parse(&text, local)?;
    let revoked = check_revoked().unwrap_or_else(revoked);
    Ok(chosen(list, env!("CARGO_PKG_VERSION"), &revoked))
}

/// Where the moved plugins already installed from the list are noted (one id a line), so the
/// list is read for them only until each is.
fn moved_path() -> PathBuf {
    rivet_xdg::places::state_home().join("rivet-shell/moved-plugins")
}

fn moved_done() -> Vec<String> {
    std::fs::read_to_string(moved_path()).unwrap_or_default().lines().map(str::trim).filter(|l| valid_id(l)).map(String::from).collect()
}

/// The official plugins that moved to the list, turned on, whose release from the list isn't
/// installed yet.
pub fn moved_pending(on: &[String]) -> Vec<String> {
    let done = moved_done();
    MOVED.iter().filter(|id| on.iter().any(|p| p == *id) && !done.iter().any(|d| d == *id)).map(|id| id.to_string()).collect()
}

/// Install the list's release of each moved plugin that's turned on, once, in place of the copy an
/// older shell left (or where there's none). True when one was installed;
/// an error when the list can't be read or an install failed, to try again later. A plugin the
/// list doesn't have yet waits too.
pub fn settle_moved(on: &[String]) -> Result<bool, String> {
    let pending = moved_pending(on);
    if pending.is_empty() {
        return Ok(false);
    }
    let list = fetch()?;
    let have = found();
    let mut done = moved_done();
    let (mut changed, mut failed) = (false, None);
    for id in &pending {
        let Some(l) = list.iter().find(|l| &l.id == id && l.official) else { continue };
        match have.iter().find(|m| &m.id == id) {
            // One the system put there (a package): left as it is. A copy in the person's folder is
            // replaced even at the same version: an older shell's copy isn't the pinned release.
            Some(m) if !removable(m) => done.push(id.clone()),
            _ => match install(l) {
                Ok(_) => {
                    done.push(id.clone());
                    changed = true;
                }
                Err(e) => failed = Some(format!("{}: {e}", l.name)),
            },
        }
    }
    let path = moved_path();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(&path, done.iter().map(|d| format!("{d}\n")).collect::<String>());
    match failed {
        Some(e) => Err(e),
        None => Ok(changed),
    }
}

/// Is any plugin the person installed here? Only then is there anything to take back.
pub fn any_installed() -> bool {
    found().iter().any(removable)
}

/// A small text file from an address, or None.
fn get(url: &str) -> Option<String> {
    let out = curl().args(["--max-time", "20", url]).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

fn curl() -> Command {
    let mut c = Command::new("curl");
    c.args(["-fsSL", "--retry", "2", "--connect-timeout", "15", "--max-filesize", MAX_BYTES, "-A", concat!("rivet-shell/", env!("CARGO_PKG_VERSION"))]).stdin(Stdio::null()).stderr(Stdio::null());
    c
}

fn no_curl(e: std::io::Error) -> String {
    if e.kind() == std::io::ErrorKind::NotFound { t!("plugin-store-install-curl-to-download-plugins").into() } else { t!("plugin-store-couldnt-run-curl", e = e.to_string()) }
}

/// Is this plugin one the person installed (in their folder), so it can be removed or updated?
pub fn removable(m: &Manifest) -> bool {
    !m.official && m.dir.parent() == Some(user_dir().as_path())
}

/// A folder to work in, inside the plugins folder so the finished plugin moves into place in
/// one step. Its name starts with a dot and the unpacked files go a level down, so a plugin
/// half unpacked is never taken for one that's installed.
struct Staging(PathBuf);

impl Staging {
    fn new() -> Result<Staging, String> {
        let dir = user_dir().join(format!(".installing-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("unpacked")).map_err(|e| format!("couldn't make {}: {e}", dir.display()))?;
        Ok(Staging(dir))
    }
}

impl Drop for Staging {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Install a plugin from the list: the archive of the release chosen for it is downloaded and
/// must match the checksum pinned in the list, and hold the version the list names. The plugin
/// as it is once installed (off until it's turned on).
pub fn install(l: &Listing) -> Result<Manifest, String> {
    if l.download.is_empty() {
        return Err(t!("plugin-store-no-release", name = l.name.as_str()));
    }
    let stage = Staging::new()?;
    let file = stage.0.join("download.tar.gz");
    download(&l.download, &file)?;
    if sha256(&file)? != l.sha256 {
        return Err(t!("plugin-store-the-download-doesnt-match-the-plugin-list-so-not").into());
    }
    place(&stage, &file, Some((&l.id, &l.version)))
}

/// Install from an archive on this computer, a plugin's folder, or an address: for a plugin
/// that isn't in the list (nothing is checked against a checksum, since there is none).
pub fn install_from(source: &str) -> Result<Manifest, String> {
    let stage = Staging::new()?;
    if source.starts_with("https://") || source.starts_with("http://") {
        let file = stage.0.join("download.tar.gz");
        download(source, &file)?;
        return place(&stage, &file, None);
    }
    let path = PathBuf::from(source);
    if path.is_dir() {
        // A folder: copied as it is, under its own name.
        let id = path.canonicalize().ok().and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase())).unwrap_or_default();
        let to = stage.0.join("unpacked").join(&id);
        copy_dir(&path, &to)?;
        return finish(&stage, &to, &id, None);
    }
    if !path.is_file() {
        return Err(t!("plugin-store-not-a-source", source = source));
    }
    place(&stage, &path, None)
}

fn download(url: &str, to: &Path) -> Result<(), String> {
    let status = curl().arg("--max-time").arg("120").arg("-o").arg(to).arg(url).stdout(Stdio::null()).status().map_err(no_curl)?;
    if status.success() { Ok(()) } else { Err(t!("plugin-store-the-download-failed-check-your-connection-and-tr").into()) }
}

fn sha256(file: &Path) -> Result<String, String> {
    let out = Command::new("sha256sum").arg(file).stdin(Stdio::null()).output().map_err(|e| format!("couldn't run sha256sum: {e}"))?;
    Ok(String::from_utf8_lossy(&out.stdout).split_whitespace().next().unwrap_or("").to_lowercase())
}

/// A path inside an archive that stays inside the folder it's unpacked in.
fn stays_inside(p: &Path) -> bool {
    p.components().all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
}

/// Unpack an archive in the staging folder and install the plugin in it. `listed` is the
/// listing's id and version; without one the id is the name of the folder in the archive, or of
/// the archive.
fn place(stage: &Staging, archive: &Path, listed: Option<(&str, &str)>) -> Result<Manifest, String> {
    let bad = || t!("plugin-store-not-a-plugin-file").to_string();
    // Its names are read first: nothing is unpacked from an archive that reaches outside.
    let names = Command::new("tar").arg("-tzf").arg(archive).stdin(Stdio::null()).stderr(Stdio::null()).output().map_err(|e| format!("couldn't run tar: {e}"))?;
    let names = String::from_utf8_lossy(&names.stdout).into_owned();
    if names.trim().is_empty() || !names.lines().all(|n| stays_inside(Path::new(n))) {
        return Err(bad());
    }
    let into = stage.0.join("unpacked");
    let ok = Command::new("tar").arg("-xzf").arg(archive).arg("-C").arg(&into).args(["--no-same-owner", "--no-same-permissions"]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success());
    if !ok {
        return Err(bad());
    }
    // The plugin: the archive's own top, or the one folder in it.
    let (root, name) = if into.join("plugin.conf").is_file() {
        let stem = archive.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
        (into.clone(), stem.split('.').next().unwrap_or("").to_string())
    } else {
        let inner = std::fs::read_dir(&into).map_err(|e| e.to_string())?.flatten().map(|e| e.path()).find(|p| p.join("plugin.conf").is_file()).ok_or_else(bad)?;
        let name = inner.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
        (inner, name)
    };
    match listed {
        Some((id, version)) => finish(stage, &root, id, Some(version)),
        None => finish(stage, &root, &name, None),
    }
}

/// Check the unpacked plugin and move it into the plugins folder as `id`, in place of the one
/// that's there. `version`, from the list, is the one its plugin.conf must name.
fn finish(stage: &Staging, root: &Path, id: &str, version: Option<&str>) -> Result<Manifest, String> {
    if !valid_id(id) {
        return Err(t!("plugin-store-bad-folder-name", id = id));
    }
    check_tree(root)?;
    let text = std::fs::read_to_string(root.join("plugin.conf")).map_err(|_| t!("plugin-store-no-plugin-conf").to_string())?;
    let Some(m) = Manifest::parse(id, root, false, &text) else {
        return Err(t!("plugin-store-its-plugin-conf-doesnt-say-which-program-to-run").into());
    };
    if version.is_some_and(|v| v != m.version) {
        return Err(t!("plugin-store-the-download-doesnt-match-the-plugin-list-so-not").into());
    }
    // One of the shell's own would hide it: the shell's folders are looked in first.
    if let Some(own) = found().into_iter().find(|m| m.id == id && !removable(m) && m.dir != root) {
        return Err(t!("plugin-store-already-here", name = own.name.as_str(), folder = own.dir.display().to_string()));
    }
    let to = user_dir().join(id);
    if to.symlink_metadata().is_ok() {
        std::fs::rename(&to, stage.0.join("before")).map_err(|e| format!("couldn't replace {}: {e}", to.display()))?;
    }
    std::fs::rename(root, &to).map_err(|e| t!("plugin-store-couldnt-put-the-plugin-in", dir = to.display().to_string(), e = e.to_string()))?;
    Manifest::parse(id, &to, false, &text).ok_or_else(|| t!("plugin-store-the-plugin-didnt-install").to_string())
}

/// Nothing in a plugin's folder may point outside it: links are followed when it runs.
fn check_tree(dir: &Path) -> Result<(), String> {
    for e in std::fs::read_dir(dir).map_err(|e| e.to_string())?.flatten() {
        let (path, kind) = (e.path(), e.file_type().map_err(|e| e.to_string())?);
        if kind.is_symlink() {
            let target = std::fs::read_link(&path).map_err(|e| e.to_string())?;
            if !target.components().all(|c| matches!(c, Component::Normal(_) | Component::CurDir)) {
                return Err(t!("plugin-store-that-plugin-has-a-link-to-somewhere-outside-its").into());
            }
        } else if kind.is_dir() {
            check_tree(&path)?;
        } else if !kind.is_file() {
            return Err(t!("plugin-store-that-plugin-has-something-in-it-that-isnt-a-file").into());
        }
    }
    Ok(())
}

fn copy_dir(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|e| e.to_string())?;
    for e in std::fs::read_dir(from).map_err(|e| format!("couldn't read {}: {e}", from.display()))?.flatten() {
        let (src, dst, kind) = (e.path(), to.join(e.file_name()), e.file_type().map_err(|e| e.to_string())?);
        if kind.is_dir() {
            copy_dir(&src, &dst)?;
        } else if kind.is_symlink() {
            let target = std::fs::read_link(&src).map_err(|e| e.to_string())?;
            std::os::unix::fs::symlink(target, &dst).map_err(|e| e.to_string())?;
        } else {
            // `copy` keeps the file's permissions, so a script stays runnable.
            std::fs::copy(&src, &dst).map_err(|e| format!("couldn't copy {}: {e}", src.display()))?;
        }
    }
    Ok(())
}

/// Take a plugin out of the person's folder. Its settings stay in the settings file, so
/// installing it again finds them.
pub fn remove(id: &str) -> Result<(), String> {
    if !valid_id(id) {
        return Err(t!("plugin-store-no-plugin-called", id = id));
    }
    let dir = user_dir().join(id);
    let meta = dir.symlink_metadata().map_err(|_| t!("plugin-store-no-plugin-called-in", id = id, dir = user_dir().display().to_string()))?;
    // A link (a plugin being written somewhere else): only the link goes.
    let done = if meta.is_dir() { std::fs::remove_dir_all(&dir) } else { std::fs::remove_file(&dir) };
    done.map_err(|e| format!("couldn't remove {}: {e}", dir.display()))
}

/// The listing a newer version of this installed plugin is in. Versions are compared as text:
/// the release chosen from the list is the authority, so anything other than it is behind it.
pub fn update<'a>(m: &Manifest, list: &'a [Listing]) -> Option<&'a Listing> {
    list.iter().find(|l| l.id == m.id && removable(m) && !l.version.is_empty() && l.version != m.version)
}

/// Sample listings, for screenshots.
pub fn sample() -> Vec<Listing> {
    let l = |id: &str, name: &str, description: &str, author: &str, version: &str| {
        let r = Release { version: version.into(), download: format!("https://example.org/{id}-{version}.tar.gz"), sha256: "0".repeat(64), min_version: String::new() };
        Listing { id: id.into(), name: name.into(), description: description.into(), author: author.into(), homepage: format!("https://example.org/{id}"), version: r.version.clone(), download: r.download.clone(), sha256: r.sha256.clone(), releases: vec![r], ..Default::default() }
    };
    vec![l("weather", t!("plugin-store-weather"), t!("plugin-store-todays-forecast-on-the-panel-and-the-week-in-its"), "Sam Rivera", "1.2"), l("pomodoro", t!("plugin-store-pomodoro"), t!("plugin-store-a-work-timer-on-the-panel-that-tells-you-when-to"), "Kit Okafor", "0.4")]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sum(c: char) -> String {
        c.to_string().repeat(64)
    }

    #[test]
    fn listings_that_cant_be_used_are_left_out() {
        let text = format!(
            r#"{{"plugins":[
            {{"id":"weather","name":"Weather","homepage":"javascript:alert(1)","releases":[{{"version":"1.1","download":"https://x.org/w-1.1.tar.gz","sha256":"{a}"}}]}},
            {{"id":"old","name":"Old","release":"https://x.org/release.json"}},
            {{"id":"none","name":"None","releases":[]}},
            {{"id":"plain","name":"Plain","releases":[{{"version":"1","download":"http://x.org/p.tar.gz","sha256":"{a}"}}]}},
            {{"id":"here","name":"Here","releases":[{{"version":"1","download":"file:///tmp/h.tar.gz","sha256":"{a}"}}]}},
            {{"id":"../up","name":"Up","releases":[{{"version":"1","download":"https://x.org/u.tar.gz","sha256":"{a}"}}]}},
            {{"id":"weather","name":"Twice","releases":[{{"version":"1","download":"https://x.org/t.tar.gz","sha256":"{a}"}}]}}
            ]}}"#,
            a = sum('a')
        );
        let list = parse(&text, false).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!((list[0].id.as_str(), list[0].homepage.as_str(), list[0].releases.len()), ("weather", "", 1));
        // A list on this computer may point at files here.
        assert_eq!(parse(&text, true).unwrap().len(), 2);
        assert!(parse("<html>", false).is_err());
        assert!(valid_id("disk-space_2") && !valid_id("Disk") && !valid_id(".hidden") && !valid_id("a/b") && !valid_id(""));
    }

    #[test]
    fn official_listings_and_the_app_they_need() {
        let text = format!(
            r#"{{"plugins":[
            {{"id":"ftp","name":"FTP","homepage":"https://github.com/rivetsoft/plugins/tree/main/shell/plugins/ftp","requires":{{"program":"rivet-ftp","name":"Rivet FTP"}},"releases":[{{"version":"1.1","download":"https://x.org/f.tar.gz","sha256":"{a}","min_version":"0.7.0"}}]}},
            {{"id":"notes","name":"Not Ours","homepage":"https://github.com/rivetsoft/plugins/tree/main/shell/plugins/ftp","releases":[{{"version":"1","download":"https://x.org/n.tar.gz","sha256":"{a}"}}]}},
            {{"id":"odd","name":"Odd","requires":{{"program":"/bin/sh"}},"releases":[{{"version":"1","download":"https://x.org/o.tar.gz","sha256":"{a}"}}]}}
            ]}}"#,
            a = sum('a')
        );
        let list = parse(&text, false).unwrap();
        let ftp = list.iter().find(|l| l.id == "ftp").unwrap();
        assert!(ftp.official);
        assert_eq!(ftp.requires.as_ref().map(|r| (r.program.as_str(), r.name.as_str())), Some(("rivet-ftp", "Rivet FTP")));
        // Only its own folder makes a listing official.
        assert!(!list.iter().find(|l| l.id == "notes").unwrap().official);
        assert!(list.iter().find(|l| l.id == "odd").unwrap().requires.is_none());
    }

    #[test]
    fn releases_that_cant_be_used_are_skipped() {
        let text = format!(
            r#"{{"plugins":[{{"id":"w","name":"W","releases":[
            {{"version":"1.4","download":"https://x.org/w.zip","sha256":"{a}"}},
            {{"version":"1.3","download":"https://x.org/w-1.3.tar.gz","sha256":"abc"}},
            {{"version":"1.2","download":"https://x.org/w-1.2.tar.gz","sha256":"{a}","min_version":"soon"}},
            {{"version":"","download":"https://x.org/w.tar.gz","sha256":"{a}"}},
            {{"version":"1.1","download":"https://x.org/w-1.1.tar.gz","sha256":"{big}","min_version":"0.6"}},
            {{"version":"1.1","download":"https://x.org/again.tar.gz","sha256":"{a}"}},
            {{"version":"1.0","download":"https://x.org/w-1.0.tar.gz","sha256":"{a}"}}
            ]}}]}}"#,
            a = sum('a'),
            big = sum('B')
        );
        let list = parse(&text, false).unwrap();
        let versions: Vec<&str> = list[0].releases.iter().map(|r| r.version.as_str()).collect();
        assert_eq!(versions, ["1.1", "1.0"]);
        assert_eq!((list[0].releases[0].sha256.as_str(), list[0].releases[0].min_version.as_str()), (sum('b').as_str(), "0.6"));
    }

    #[test]
    fn versions_compare_as_numbers() {
        assert!(at_most("0.6.0", "0.6.0") && at_most("0.6", "0.6.0") && at_most("0.6.0", "0.6"));
        assert!(at_most("0.6.9", "0.7.0") && at_most("0.9", "0.10") && at_most("0.7.0", "0.7.0-alpha.1"));
        assert!(!at_most("0.7.0", "0.6.0") && !at_most("1", "0.99.99") && !at_most("0.10", "0.9"));
        assert!(!at_most("x", "1.0") && !at_most("1..0", "2.0"));
    }

    fn listing() -> Listing {
        let r = |v: &str, min: &str| Release { version: v.into(), download: format!("https://x.org/w-{v}.tar.gz"), sha256: sum('a'), min_version: min.into() };
        Listing { id: "weather".into(), name: "Weather".into(), releases: vec![r("1.2", "0.8.0"), r("1.1", "0.7"), r("1.0", "")], ..Default::default() }
    }

    #[test]
    fn the_newest_release_the_shell_runs_is_chosen() {
        let l = listing();
        assert_eq!(choose(&l, "0.8.1", &[]).map(|r| r.version.as_str()), Some("1.2"));
        assert_eq!(choose(&l, "0.7.0", &[]).map(|r| r.version.as_str()), Some("1.1"));
        assert_eq!(choose(&l, "0.6.0", &[]).map(|r| r.version.as_str()), Some("1.0"));
        let only_new = Listing { releases: l.releases[..1].to_vec(), ..l.clone() };
        assert!(choose(&only_new, "0.7.9", &[]).is_none());
        let list = chosen(vec![l.clone(), only_new], "0.7.0", &[]);
        assert_eq!(list.len(), 1);
        assert_eq!((list[0].version.as_str(), list[0].download.as_str()), ("1.1", "https://x.org/w-1.1.tar.gz"));
    }

    #[test]
    fn revoked_releases_are_never_chosen() {
        let l = listing();
        let one = Revocation { id: "weather".into(), versions: vec!["1.2".into()], reason: "It sent your location away.".into() };
        assert_eq!(choose(&l, "0.9", std::slice::from_ref(&one)).map(|r| r.version.as_str()), Some("1.1"));
        let all = Revocation { versions: Vec::new(), ..one.clone() };
        assert!(choose(&l, "0.9", std::slice::from_ref(&all)).is_none());
        let other = Revocation { id: "clock".into(), ..all };
        assert_eq!(choose(&l, "0.9", &[other]).map(|r| r.version.as_str()), Some("1.2"));
    }

    #[test]
    fn revocations() {
        let text = r#"{"revoked":[
            {"id":"weather","versions":["1.0"],"reason":"It sent your location to an address it didn't name."},
            {"id":"clock","reason":"It deleted files."},
            {"id":"clock2","versions":[],"reason":"It deleted files."},
            {"id":"quiet","versions":["1"]},
            {"id":"Bad Id","reason":"x"}
            ]}"#;
        let list = parse_revoked(text).unwrap();
        assert_eq!(list.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["weather", "clock", "clock2"]);
        assert!(list[0].covers("weather", "1.0") && !list[0].covers("weather", "1.1") && !list[0].covers("clock", "1.0"));
        assert!(list[1].covers("clock", "anything") && list[2].covers("clock2", "3"));
        assert!(parse_revoked("<html>").is_err());
        // Only a plugin the person installed is turned off; the shell's own never are.
        let mine = Manifest { id: "weather".into(), version: "1.0".into(), dir: user_dir().join("weather"), ..Default::default() };
        assert_eq!(revoked_why(&mine, &list), Some("It sent your location to an address it didn't name."));
        assert_eq!(revoked_why(&Manifest { version: "1.1".into(), ..mine.clone() }, &list), None);
        assert_eq!(revoked_why(&Manifest { official: true, ..mine.clone() }, &list), None);
        assert_eq!(revoked_why(&Manifest { dir: PathBuf::from("/usr/share/rivet-shell/plugins/weather"), ..mine }, &list), None);
    }

    /// The copy of the list Rivet Shell 0.6.0 and earlier read (made in rivetsoft/plugins from its
    /// pinned releases): every listing in it must be one those shells would show, and none may
    /// take the name of a plugin that comes with the shell.
    #[test]
    fn the_list_for_older_shells_is_sound() {
        let raw: serde_json::Value = serde_json::from_str(include_str!("../../../plugins/registry.json")).unwrap();
        let own = concat!(env!("CARGO_MANIFEST_DIR"), "/data/plugins");
        for l in raw["plugins"].as_array().unwrap() {
            let f = |k: &str| l[k].as_str().unwrap_or("");
            assert!(valid_id(f("id")) && !f("name").is_empty(), "{l} needs a valid id and a name");
            assert!(!Path::new(own).join(f("id")).exists(), "{} is the id of a plugin that comes with the shell", f("id"));
            assert!(f("release").starts_with("https://raw.githubusercontent.com/rivetsoft/plugins/main/shell/v1/"), "{} should point at its pinned release file", f("id"));
            assert!(!f("description").is_empty() && !f("author").is_empty() && f("homepage").starts_with("https://"), "{} needs a description, author and homepage", f("id"));
        }
    }

    #[test]
    fn archives_stay_in_their_folder() {
        assert!(stays_inside(Path::new("weather/plugin.conf")) && stays_inside(Path::new("./plugin.conf")));
        assert!(!stays_inside(Path::new("../x")) && !stays_inside(Path::new("/etc/x")) && !stays_inside(Path::new("a/../../x")));
    }

    #[test]
    fn links_out_of_a_plugin_are_refused() {
        let dir = std::env::temp_dir().join(format!("rivet-shell-store-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("lib")).unwrap();
        std::fs::write(dir.join("plugin.conf"), "exec=./a.sh\n").unwrap();
        std::os::unix::fs::symlink("lib", dir.join("inside")).unwrap();
        assert!(check_tree(&dir).is_ok());
        std::os::unix::fs::symlink("/etc/passwd", dir.join("lib/out")).unwrap();
        assert!(check_tree(&dir).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
